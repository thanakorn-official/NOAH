//! The door for the other programs: a small web server on this PC only. They find its address and pass in
//! `service.json`, use the user's providers through it, and never see a key.

use super::talk::{self, Talk};
use super::{Providers, Speaker, api};
use crate::{Problem, hub};
use axum::body::{Body, Bytes};
use axum::extract::{DefaultBodyLimit, Path as At, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::StreamExt;
use noah_kit::files;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;
use tauri::{AppHandle, Manager};
use tokio::net::TcpListener;

const LARGEST: usize = 32 * 1024 * 1024;

/// A request that went wrong, in the shape OpenAI's programs know.
fn refuse(status: StatusCode, message: &str) -> Response {
    (
        status,
        Json(json!({ "error": { "message": message, "type": "noah" } })),
    )
        .into_response()
}

async fn with_pass(State(pass): State<Arc<str>>, request: Request, next: Next) -> Response {
    let given = request.headers().get(header::AUTHORIZATION);
    let given = given.and_then(|value| value.to_str().ok()?.strip_prefix("Bearer "));
    if given != Some(&*pass) {
        return refuse(
            StatusCode::UNAUTHORIZED,
            "the pass in NOAH's service.json is needed",
        );
    }
    next.run(request).await
}

/// `{"data":[{"id":"openrouter/meta/llama","name":"OpenRouter meta/llama"}]}`: the chosen model of every
/// API, the default first, then the programs with an account.
async fn models(providers: &Providers) -> Value {
    let apis: Vec<_> = (super::lock(&providers.apis).iter())
        .filter_map(|api| {
            let model = api.model.as_ref()?;
            Some((
                format!("{}/{model}", api.id),
                format!("{} {model}", api.name),
            ))
        })
        .collect();
    let all = apis.into_iter().chain(providers.spoken_models().await);
    let data: Vec<_> = all
        .map(|(id, name)| {
            let owner = id.split('/').next();
            json!({ "id": id, "object": "model", "owned_by": owner, "name": name })
        })
        .collect();
    json!({ "object": "list", "data": data })
}

/// Lets a program with an account answer, in OpenAI's format.
async fn talk_to(speaker: Speaker, model: Option<String>, body: &Value, folder: &Path) -> Response {
    let Some(prompt) = talk::prompt(&body["messages"]) else {
        return refuse(
            StatusCode::BAD_REQUEST,
            "this provider takes text only, and the last message must be the user's",
        );
    };
    let started = Talk::start(speaker.id, &speaker.exe, folder, model.as_deref(), &prompt).await;
    let Ok(mut talk) = started else {
        return refuse(StatusCode::BAD_GATEWAY, "the provider did not start");
    };
    // An answer that fails before its first word can still say so with its status.
    let first = match talk.next().await {
        Ok(first) => first.unwrap_or_default(),
        Err(why) => return refuse(StatusCode::BAD_GATEWAY, &why),
    };
    let name = model.map_or(speaker.id.to_string(), |model| {
        format!("{}/{model}", speaker.id)
    });
    if body["stream"] != true {
        let mut answer = first;
        loop {
            match talk.next().await {
                Ok(Some(more)) => answer.push_str(&more),
                Ok(None) => break,
                Err(why) => return refuse(StatusCode::BAD_GATEWAY, &why),
            }
        }
        let message = json!({ "role": "assistant", "content": answer });
        let choice = json!({ "index": 0, "message": message, "finish_reason": "stop" });
        return Json(
            json!({ "id": "noah", "object": "chat.completion", "model": name, "choices": [choice] }),
        )
        .into_response();
    }
    let piece = move |delta: Value, end: Option<&str>| {
        let choice = json!({ "index": 0, "delta": delta, "finish_reason": end });
        format!(
            "data: {}\n\n",
            json!({ "id": "noah", "object": "chat.completion.chunk", "model": name, "choices": [choice] })
        )
    };
    let begin = piece(json!({ "role": "assistant", "content": first }), None);
    let rest = futures_util::stream::unfold(Some((talk, piece)), |state| async move {
        let (mut talk, piece) = state?;
        Some(match talk.next().await {
            Ok(Some(more)) => (piece(json!({ "content": more }), None), Some((talk, piece))),
            Ok(None) => (piece(json!({}), Some("stop")) + "data: [DONE]\n\n", None),
            Err(why) => {
                let error = json!({ "error": { "message": why, "type": "noah" } });
                (format!("data: {error}\n\n"), None)
            }
        })
    });
    let all = futures_util::stream::once(async { begin }).chain(rest);
    let body = Body::from_stream(all.map(Ok::<_, std::convert::Infallible>));
    ([(header::CONTENT_TYPE, "text/event-stream")], body).into_response()
}

/// Passes a chat on to its provider with the user's key, and the answer back as it comes.
async fn chat(providers: &Providers, body: &[u8], folder: &Path) -> Response {
    let Ok(mut body) = serde_json::from_slice::<Value>(body) else {
        return refuse(StatusCode::BAD_REQUEST, "the request is not JSON");
    };
    if !body.is_object() {
        return refuse(StatusCode::BAD_REQUEST, "the request is not a JSON object");
    }
    let asked = body["model"].as_str().unwrap_or_default();
    let Some((api, model)) = providers.route(asked) else {
        if let Some((speaker, model)) = providers.speaker(asked) {
            return talk_to(speaker, model, &body, folder).await;
        }
        return refuse(
            StatusCode::NOT_FOUND,
            "connect this provider and choose its model in NOAH",
        );
    };
    body["model"] = model.into();
    let mut ask = providers
        .http
        .post(format!("{}/chat/completions", api.url))
        .json(&body);
    let key = api::key(&api.id);
    if !key.is_empty() {
        ask = ask.bearer_auth(key);
    }
    let Ok(answer) = ask.send().await else {
        return refuse(StatusCode::BAD_GATEWAY, "the provider did not answer");
    };
    let mut headers = HeaderMap::new();
    if let Some(kind) = answer.headers().get(header::CONTENT_TYPE) {
        headers.insert(header::CONTENT_TYPE, kind.clone());
    }
    (
        answer.status(),
        headers,
        Body::from_stream(answer.bytes_stream()),
    )
        .into_response()
}

/// Opens an installed program, as a click in NOAH does.
async fn open(At(id): At<String>) -> Response {
    let opened = tauri::async_runtime::spawn_blocking(move || hub::open(&id)).await;
    match opened.unwrap_or(Err(Problem::OpenFailed)) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(Problem::NotInstalled) => {
            refuse(StatusCode::NOT_FOUND, "this program is not installed")
        }
        Err(_) => refuse(
            StatusCode::INTERNAL_SERVER_ERROR,
            "this program did not open",
        ),
    }
}

fn new_pass() -> Result<Arc<str>, getrandom::Error> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;
    Ok(bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
        .into())
}

/// Opens the door on a free port and writes down where it is.
pub fn start(app: &AppHandle, data: &Path) {
    let (app, file) = (app.clone(), data.join("service.json"));
    let folder: Arc<Path> = talk::folder(data).into();
    tauri::async_runtime::spawn(async move {
        let Ok(pass) = new_pass() else { return };
        let Ok(listener) = TcpListener::bind(("127.0.0.1", 0)).await else {
            return;
        };
        let Ok(address) = listener.local_addr() else {
            return;
        };
        let router = Router::new()
            .route(
                "/v1/usage",
                get(|State(app): State<AppHandle>| async move {
                    let providers = app.state::<Providers>();
                    providers.read_usage(&app, false).await;
                    Json(json!({ "providers": providers.usage() }))
                }),
            )
            .route(
                "/v1/models",
                get(|State(app): State<AppHandle>| async move {
                    let providers = app.state::<Providers>();
                    providers.look_once(&app).await;
                    Json(models(&providers).await)
                }),
            )
            .route(
                "/v1/chat/completions",
                post(
                    move |State(app): State<AppHandle>, body: Bytes| async move {
                        let providers = app.state::<Providers>();
                        providers.look_once(&app).await;
                        chat(&providers, &body, &folder).await
                    },
                ),
            )
            .route(
                "/v1/programs",
                get(|| async { Json(json!({ "programs": hub::openable() })) }),
            )
            .route("/v1/programs/{id}/open", post(open))
            .layer(DefaultBodyLimit::max(LARGEST))
            .layer(middleware::from_fn_with_state(pass.clone(), with_pass))
            .with_state(app);
        let found = json!({ "url": format!("http://{address}/v1"), "token": &*pass });
        if files::save(&file, &found).is_ok() {
            let _ = axum::serve(listener, router).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::tests::with;
    use super::*;
    use axum::body::to_bytes;

    async fn serve(router: Router) -> String {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, router).await });
        format!("http://{address}")
    }

    #[tokio::test]
    async fn a_chat_reaches_its_provider_with_the_key_and_the_real_model() {
        let upstream = Router::new().route(
            "/v1/chat/completions",
            post(|headers: HeaderMap, Json(body): Json<Value>| async move {
                let key = headers[header::AUTHORIZATION].to_str().unwrap().to_string();
                (
                    StatusCode::CREATED,
                    Json(json!({ "key": key, "body": body })),
                )
            }),
        );
        let url = serve(upstream).await + "/v1";
        let dir = tempfile::tempdir().unwrap();
        let id = format!("test-chat-{}", std::process::id());
        let providers = with(&[(&id, &url, Some("small"))], dir.path());
        api::keep_key(&id, "secret").unwrap();
        let answer = chat(&providers, br#"{"messages":[1],"stream":true}"#, dir.path()).await;
        api::forget_key(&id).unwrap();
        assert_eq!(answer.status(), StatusCode::CREATED);
        let said: Value =
            serde_json::from_slice(&to_bytes(answer.into_body(), 9999).await.unwrap()).unwrap();
        assert_eq!(
            said,
            json!({ "key": "Bearer secret", "body": { "model": "small", "messages": [1], "stream": true } })
        );
        for (body, status) in [("nope", 400), ("[]", 400), (r#"{"model":"other/x"}"#, 404)] {
            assert_eq!(
                chat(&providers, body.as_bytes(), dir.path()).await.status(),
                status
            );
        }
        assert_eq!(
            models(&providers).await["data"][0]["id"],
            format!("{id}/small")
        );
    }

    #[tokio::test]
    async fn only_programs_of_the_catalog_are_opened() {
        let url = serve(Router::new().route("/v1/programs/{id}/open", post(open))).await;
        let http = reqwest::Client::new();
        for id in ["nothing", "keeptang", "..%5C..%5Ccalc.exe"] {
            let answer = http
                .post(format!("{url}/v1/programs/{id}/open"))
                .send()
                .await;
            assert_eq!(answer.unwrap().status(), 404, "{id}");
        }
    }

    #[tokio::test]
    async fn nobody_comes_in_without_the_pass() {
        let pass = new_pass().unwrap();
        assert_eq!(pass.len(), 64);
        let router = Router::new()
            .route("/v1/x", get(|| async { "in" }))
            .layer(middleware::from_fn_with_state(pass.clone(), with_pass));
        let url = serve(router).await + "/v1/x";
        let http = reqwest::Client::new();
        assert_eq!(http.get(&url).send().await.unwrap().status(), 401);
        assert_eq!(
            http.get(&url)
                .bearer_auth("wrong")
                .send()
                .await
                .unwrap()
                .status(),
            401
        );
        assert_eq!(
            http.get(&url)
                .bearer_auth(&*pass)
                .send()
                .await
                .unwrap()
                .text()
                .await
                .unwrap(),
            "in"
        );
    }

    /// A provider that shows its models to anyone but wants a key for the chat, as OpenRouter does.
    #[tokio::test]
    async fn a_wrong_key_is_noticed_before_it_is_kept() {
        let upstream = Router::new()
            .route(
                "/v1/models",
                get(|| async { Json(json!({ "data": [{ "id": "b" }, { "id": "a" }] })) }),
            )
            .route(
                "/v1/chat/completions",
                post(|headers: HeaderMap| async move {
                    let right = headers
                        .get(header::AUTHORIZATION)
                        .is_some_and(|key| key == "Bearer right");
                    if right {
                        StatusCode::BAD_REQUEST
                    } else {
                        StatusCode::UNAUTHORIZED
                    }
                }),
            )
            .route("/page/models", get(|| async { "<html>" }));
        let url = serve(upstream).await;
        let http = reqwest::Client::new();
        let api = format!("{url}/v1");
        assert_eq!(
            api::check(&http, &api, "wrong").await,
            Err(crate::Problem::BadKey)
        );
        assert_eq!(
            api::check(&http, &api, "right").await,
            Ok(vec!["a".into(), "b".into()])
        );
        assert_eq!(
            api::check(&http, &format!("{url}/page"), "").await,
            Err(crate::Problem::NotAnApi)
        );
        assert_eq!(
            api::check(&http, &format!("{url}/none"), "").await,
            Err(crate::Problem::NotAnApi)
        );
        assert_eq!(
            api::check(&http, "http://127.0.0.1:9", "").await,
            Err(crate::Problem::NoAnswer)
        );
    }
}
