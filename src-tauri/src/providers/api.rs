//! Providers reached over the web, or on this PC, that speak OpenAI's chat format. Their keys are kept in
//! Windows' Credential Manager and never go back to the window.

use crate::Problem;
use reqwest::{Client, StatusCode, Url};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::net::IpAddr;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

const KEYS: &str = "NOAH AI provider";
const LIMIT: Duration = Duration::from_secs(20);

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub url: String,
    /// Where to make a key; none for a server on this PC, which needs no key.
    pub key_page: Option<String>,
}

pub fn presets() -> &'static [Preset] {
    static PRESETS: LazyLock<Vec<Preset>> =
        LazyLock::new(|| serde_json::from_str(include_str!("presets.json")).expect("presets.json"));
    &PRESETS
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Api {
    pub id: String,
    pub name: String,
    pub url: String,
    /// The model used when a program does not ask for one.
    #[serde(default)]
    pub model: Option<String>,
}

/// Cleans up the address a user typed. A key only travels encrypted, or inside this PC or home network.
pub fn address(text: &str) -> Result<String, Problem> {
    let text = text.trim().trim_end_matches('/');
    let text = text.strip_suffix("/chat/completions").unwrap_or(text);
    let url = Url::parse(text).map_err(|_| Problem::BadAddress)?;
    let host = url.host_str().ok_or(Problem::BadAddress)?;
    let near = match host.trim_matches(['[', ']']).parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) => ip.is_loopback() || ip.is_private(),
        Ok(IpAddr::V6(ip)) => ip.is_loopback() || ip.is_unique_local(),
        Err(_) => host == "localhost" || host.ends_with(".local"),
    };
    let safe = url.scheme() == "https" || (url.scheme() == "http" && near);
    let plain = url.username().is_empty() && url.password().is_none() && url.query().is_none();
    if !safe || !plain || url.fragment().is_some() {
        return Err(Problem::BadAddress);
    }
    Ok(url.as_str().trim_end_matches('/').to_string())
}

/// An id for a provider with an address of the user's own.
pub fn new_id(name: &str, taken: &[Api]) -> String {
    let word: String = name
        .to_lowercase()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect();
    let word = format!("my-{}", if word.is_empty() { "api" } else { &word });
    let free = |id: &String| !taken.iter().any(|api| api.id == *id);
    std::iter::once(word.clone())
        .chain((2..).map(|n| format!("{word}-{n}")))
        .find(free)
        .unwrap_or(word)
}

/// The models a provider offers. The key was refused, or nobody answered, if this fails.
pub async fn models(http: &Client, url: &str, key: &str) -> Result<Vec<String>, Problem> {
    let mut ask = http.get(format!("{url}/models")).timeout(LIMIT);
    if !key.is_empty() {
        ask = ask.bearer_auth(key);
        if url.starts_with("https://api.anthropic.com/") {
            ask = ask
                .header("x-api-key", key)
                .header("anthropic-version", "2023-06-01");
        }
    }
    let answer = ask.send().await.map_err(|_| Problem::NoAnswer)?;
    match answer.status() {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => return Err(Problem::BadKey),
        // Google and xAI answer a wrong key this way.
        StatusCode::BAD_REQUEST => return Err(Problem::BadKey),
        // Some servers chat without listing their models.
        StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED => return Ok(Vec::new()),
        status if !status.is_success() => return Err(Problem::NoAnswer),
        _ => {}
    }
    let list: Value = answer.json().await.map_err(|_| Problem::NotAnApi)?;
    let list = list["data"].as_array().ok_or(Problem::NotAnApi)?;
    let mut names: Vec<String> = list
        .iter()
        .filter_map(|model| model["id"].as_str().map(String::from))
        .collect();
    names.sort_unstable();
    names.dedup();
    Ok(names)
}

/// Whether the address and key work, and the models there. Some providers show their models to anyone, so
/// the chat is asked too, with no message in it: nothing is written, and nothing is charged.
pub async fn check(http: &Client, url: &str, key: &str) -> Result<Vec<String>, Problem> {
    let models = models(http, url, key).await?;
    let model = models.first().map_or("noah-check", String::as_str);
    let mut ask = http.post(format!("{url}/chat/completions")).timeout(LIMIT);
    if !key.is_empty() {
        ask = ask.bearer_auth(key);
    }
    let ask = ask.json(&json!({ "model": model, "messages": [], "max_tokens": 1 }));
    match ask.send().await.map_err(|_| Problem::NoAnswer)?.status() {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(Problem::BadKey),
        StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED if models.is_empty() => {
            Err(Problem::NotAnApi)
        }
        _ => Ok(models),
    }
}

fn entry(id: &str) -> Result<keyring::Entry, Problem> {
    keyring::Entry::new(KEYS, id).map_err(|_| Problem::Disk)
}

/// One at a time: while Windows writes or removes a key, it can say that another one is not there.
static ONE_KEY: Mutex<()> = Mutex::new(());

/// The key of a provider; empty when it needs none.
pub fn key(id: &str) -> String {
    let _alone = super::lock(&ONE_KEY);
    entry(id)
        .ok()
        .and_then(|entry| entry.get_password().ok())
        .unwrap_or_default()
}

/// Whether Windows' Credential Manager has something under this name, whatever it is.
pub fn is_kept(target: &str) -> bool {
    let _alone = super::lock(&ONE_KEY);
    keyring::Entry::new_with_target(target, "", "")
        .is_ok_and(|entry| entry.get_attributes().is_ok())
}

/// Removes it again.
pub fn forget_kept(target: &str) -> Result<(), Problem> {
    let _alone = super::lock(&ONE_KEY);
    let entry = keyring::Entry::new_with_target(target, "", "").map_err(|_| Problem::Disk)?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err(Problem::Disk),
    }
}

pub fn keep_key(id: &str, key: &str) -> Result<(), Problem> {
    if key.is_empty() {
        return forget_key(id);
    }
    let _alone = super::lock(&ONE_KEY);
    entry(id)?.set_password(key).map_err(|_| Problem::Disk)
}

pub fn forget_key(id: &str) -> Result<(), Problem> {
    let _alone = super::lock(&ONE_KEY);
    match entry(id)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err(Problem::Disk),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_cleaned_and_a_key_never_travels_in_the_open() {
        for (typed, wanted) in [
            (
                " https://api.example.com/v1/ ",
                "https://api.example.com/v1",
            ),
            (
                "https://api.example.com/v1/chat/completions",
                "https://api.example.com/v1",
            ),
            ("http://localhost:11434/v1", "http://localhost:11434/v1"),
            ("http://192.168.1.20:8000/v1", "http://192.168.1.20:8000/v1"),
            ("http://[::1]:8000", "http://[::1]:8000"),
        ] {
            assert_eq!(address(typed).as_deref(), Ok(wanted));
        }
        for bad in [
            "",
            "api.example.com",
            "http://api.example.com/v1",
            "http://8.8.8.8/v1",
            "ftp://localhost",
            "https://me:secret@example.com",
            "https://example.com/v1?key=1",
            "http://localhost.example.com",
        ] {
            assert_eq!(address(bad), Err(Problem::BadAddress), "{bad}");
        }
    }

    #[test]
    fn every_preset_has_a_usable_address_and_its_own_id() {
        let mut ids: Vec<_> = presets().iter().map(|preset| &preset.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), presets().len());
        for preset in presets() {
            assert_eq!(address(&preset.url).as_ref(), Ok(&preset.url));
            assert!(!preset.id.starts_with("my-") && !preset.id.contains('/'));
        }
    }

    #[test]
    fn own_providers_get_ids_that_do_not_clash() {
        let api = |id: &str| Api {
            id: id.into(),
            name: String::new(),
            url: String::new(),
            model: None,
        };
        assert_eq!(new_id("My Server/2", &[]), "my-myserver2");
        assert_eq!(new_id("เซิร์ฟเวอร์", &[api("my-api")]), "my-api-2");
    }

    #[test]
    fn keys_are_kept_by_windows() {
        let id = format!("test-{}", std::process::id());
        keep_key(&id, "secret").unwrap();
        assert_eq!(key(&id), "secret");
        keep_key(&id, "").unwrap();
        assert_eq!(key(&id), "");
        forget_key(&id).unwrap();
    }
}
