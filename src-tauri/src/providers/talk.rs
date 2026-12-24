//! Chatting through a command line program and the account it is signed in to, so a program can use the
//! user's plan without a key. The programs answer in words only: every tool they have is off, and they run
//! in an empty folder.

use super::run;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdout};

/// Longer without a word, and it has hung.
const SILENCE: Duration = Duration::from_secs(300);
const PERSONA: &str = "You are a helpful assistant in a chat window. Answer in the language of the user's \
    last message. You have no tools and cannot see files on this computer.";
/// A key in NOAH's environment would be used, and paid for, instead of the account.
const KEYS: [&str; 8] = [
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
    "OPENAI_API_KEY",
    "OPENAI_BASE_URL",
    "CODEX_API_KEY",
    "GEMINI_API_KEY",
    "GOOGLE_API_KEY",
];

/// The programs whose way of answering was tried: see docs/PROVIDERS.md.
pub fn can(id: &str) -> bool {
    matches!(id, "claude" | "codex" | "antigravity")
}

/// Models worth offering besides the program's own choice. Antigravity lists its own.
pub fn models(id: &str) -> &'static [(&'static str, &'static str)] {
    match id {
        "claude" => &[("opus", "Opus"), ("sonnet", "Sonnet"), ("haiku", "Haiku")],
        _ => &[],
    }
}

/// Reads `agy models`: an id and a name in each line, with a tab between.
pub fn listed_models(said: &str) -> Vec<(String, String)> {
    said.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(id, name)| (id.trim().to_string(), name.trim().to_string()))
        .filter(|(id, name)| is_model(id) && !name.is_empty())
        .collect()
}

/// A model goes on a command line, so it must not look like anything else there.
pub fn is_model(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_alphanumeric())
        && name.len() <= 100
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.:/[]".contains(c))
}

fn args(id: &str, model: Option<&str>) -> Vec<String> {
    let mut args: Vec<&str> = match id {
        "claude" => vec![
            "-p",
            "--output-format",
            "stream-json",
            "--verbose",
            "--include-partial-messages",
            "--restricted",
            "--safe-mode",
            "--permission-prompts",
            "none",
            "--no-session-persistence",
            "--system-prompt",
            PERSONA,
            "--tools",
            "",
        ],
        "codex" => vec![
            "exec",
            "--json",
            "--skip-git-repo-check",
            "--ephemeral",
            "--ignore-user-config",
            "--sandbox",
            "read-only",
            "--config",
            "mcp_servers={}",
        ],
        _ => vec![
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--disable-slash-commands",
        ],
    };
    if id == "codex" {
        for feature in [
            "shell_tool",
            "unified_exec",
            "apps",
            "code_mode_host",
            "browser_use",
            "computer_use",
            "image_generation",
            "in_app_browser",
        ] {
            args.extend(["--disable", feature]);
        }
    }
    let settings = json!({ "permissions": { "deny": [
        "unsandboxed(*)", "mcp(*)", "read_url(*)", "execute_url(*)", "write_file(*)", "command(*)", "read_file(*)",
    ] } })
    .to_string();
    if id == "antigravity" {
        args.extend(["--settings", &settings]);
    }
    if let Some(model) = model {
        args.extend(["--model", model]);
    }
    if id == "codex" {
        // Reads the prompt from its input.
        args.push("-");
    }
    args.into_iter().map(String::from).collect()
}

/// What one message says. None for a picture or a sound, which these programs do not get from us.
fn words(content: &Value) -> Option<String> {
    match content {
        Value::String(text) => Some(text.clone()),
        Value::Array(parts) => parts
            .iter()
            .map(|part| (part["type"] == "text").then(|| part["text"].as_str())?)
            .collect::<Option<Vec<_>>>()
            .map(|parts| parts.join("\n")),
        _ => None,
    }
}

/// One text out of a conversation in OpenAI's format: these programs take a single message. None when
/// there is nothing to answer.
pub fn prompt(messages: &Value) -> Option<String> {
    let messages: Vec<(&str, String)> = messages
        .as_array()?
        .iter()
        .map(|message| Some((message["role"].as_str()?, words(&message["content"])?)))
        .collect::<Option<_>>()?;
    let (told, said): (Vec<_>, Vec<_>) = messages
        .into_iter()
        .partition(|(role, _)| matches!(*role, "system" | "developer"));
    let (last, before) = said.split_last()?;
    if last.0 != "user" || last.1.trim().is_empty() {
        return None;
    }
    let mut prompt = String::new();
    for (_, text) in told {
        prompt.push_str(&format!("<instructions>\n{text}\n</instructions>\n\n"));
    }
    if !before.is_empty() {
        prompt.push_str("The conversation so far:\n\n");
        for (role, text) in before {
            prompt.push_str(&format!("<{role}>\n{text}\n</{role}>\n\n"));
        }
        prompt.push_str("Answer this new message, without tags:\n\n");
    }
    prompt.push_str(&last.1);
    Some(prompt)
}

fn input(id: &str, prompt: &str) -> String {
    if id == "antigravity" {
        // It has no option for a persona.
        let content = format!("<instructions>\n{PERSONA}\n</instructions>\n\n{prompt}");
        format!(
            "{}\n",
            json!({ "event": "user", "message": { "content": content } })
        )
    } else {
        prompt.to_string()
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Said {
    Words(String),
    Failed(String),
    Done,
}

/// What a line of the program's output means for the chat.
fn understand(id: &str, line: &str) -> Option<Said> {
    let event: Value = serde_json::from_str(line).ok()?;
    let text = |value: &Value| {
        value
            .as_str()
            .filter(|text| !text.is_empty())
            .map(String::from)
    };
    let or_unknown = |text: Option<String>| Said::Failed(text.unwrap_or_else(|| "error".into()));
    match id {
        "claude" => match event["type"].as_str()? {
            "stream_event" => {
                let delta = &event["event"]["delta"];
                (delta["type"] == "text_delta")
                    .then(|| text(&delta["text"]))?
                    .map(Said::Words)
            }
            "result" if event["is_error"] == true => Some(or_unknown(text(&event["result"]))),
            "result" => Some(Said::Done),
            _ => None,
        },
        "codex" => match event["type"].as_str()? {
            "item.completed" if event["item"]["type"] == "agent_message" => {
                text(&event["item"]["text"]).map(Said::Words)
            }
            "turn.completed" => Some(Said::Done),
            // "error" also reports a connection it tries again, so only this one is the end.
            "turn.failed" => Some(or_unknown(text(&event["error"]["message"]))),
            _ => None,
        },
        _ => {
            let update = &event["step_update"];
            if update["step_type"] == "agent_response" {
                return text(&update["text_delta"]).map(Said::Words);
            }
            let result = (event["event"] == "result").then_some(&event["result"])?;
            Some(if result["status"] == "SUCCESS" {
                Said::Done
            } else {
                or_unknown(text(&result["error"]).or_else(|| text(&result["status"])))
            })
        }
    }
}

/// An answer on its way. The program ends when this is dropped, as when the user stops the answer.
pub struct Talk {
    id: String,
    lines: Lines<BufReader<ChildStdout>>,
    any: bool,
    over: bool,
    _child: Child,
}

impl Talk {
    pub async fn start(
        id: &str,
        exe: &Path,
        folder: &Path,
        model: Option<&str>,
        prompt: &str,
    ) -> std::io::Result<Self> {
        std::fs::create_dir_all(folder)?;
        let args = args(id, model);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let mut command = run::quiet(exe, &args);
        // What it says about its own work nobody reads, and a full pipe would stop it.
        command
            .current_dir(folder)
            .stdin(Stdio::piped())
            .stderr(Stdio::null());
        for key in KEYS {
            command.env_remove(key);
        }
        let mut child = command.spawn()?;
        let missing = || std::io::Error::other("no pipe");
        let mut stdin = child.stdin.take().ok_or_else(missing)?;
        let stdout = child.stdout.take().ok_or_else(missing)?;
        let input = input(id, prompt);
        // Beside the reading: a long prompt does not fit in the pipe at once.
        tokio::spawn(async move {
            let _ = stdin.write_all(input.as_bytes()).await;
        });
        Ok(Self {
            id: id.into(),
            lines: BufReader::new(stdout).lines(),
            any: false,
            over: false,
            _child: child,
        })
    }

    /// The next words, or none at the end. An error is what the program gave as its reason.
    pub async fn next(&mut self) -> Result<Option<String>, String> {
        while !self.over {
            let line = tokio::time::timeout(SILENCE, self.lines.next_line()).await;
            let said = match line {
                Err(_) => Some(Said::Failed("no answer for five minutes".into())),
                Ok(Ok(Some(line))) => understand(&self.id, &line),
                // It ended without saying that it is done.
                Ok(_) if self.any => Some(Said::Done),
                Ok(_) => Some(Said::Failed("the program ended without an answer".into())),
            };
            match said {
                Some(Said::Words(text)) => {
                    // Codex sends whole messages, which would run into each other.
                    let gap = self.any && self.id == "codex";
                    self.any = true;
                    return Ok(Some(if gap { format!("\n\n{text}") } else { text }));
                }
                Some(Said::Failed(why)) => {
                    self.over = true;
                    return Err(why.chars().take(500).collect());
                }
                Some(Said::Done) => self.over = true,
                None => {}
            }
        }
        Ok(None)
    }
}

/// Where the programs run: an empty folder of NOAH's.
pub fn folder(data: &Path) -> PathBuf {
    data.join("chat")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_conversation_becomes_one_text() {
        let one = json!([{ "role": "user", "content": "Hi" }]);
        assert_eq!(prompt(&one).as_deref(), Some("Hi"));
        let more = json!([
            { "role": "system", "content": "Be brief." },
            { "role": "user", "content": "Hi" },
            { "role": "assistant", "content": "Hello" },
            { "role": "user", "content": [{ "type": "text", "text": "Bye" }] },
        ]);
        assert_eq!(
            prompt(&more).unwrap(),
            "<instructions>\nBe brief.\n</instructions>\n\nThe conversation so far:\n\n<user>\nHi\n</user>\n\n\
             <assistant>\nHello\n</assistant>\n\nAnswer this new message, without tags:\n\nBye"
        );
        for nothing in [
            json!([]),
            json!(null),
            json!([{ "role": "user", "content": " " }]),
            json!([{ "role": "assistant", "content": "x" }]),
            json!([{ "role": "user", "content": [{ "type": "image_url" }] }]),
        ] {
            assert_eq!(prompt(&nothing), None, "{nothing}");
        }
    }

    #[test]
    fn every_program_is_understood() {
        let words = |text: &str| Some(Said::Words(text.into()));
        let failed = |text: &str| Some(Said::Failed(text.into()));
        for (id, line, wanted) in [
            (
                "claude",
                r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"Hi"}}}"#,
                words("Hi"),
            ),
            (
                "claude",
                r#"{"type":"stream_event","event":{"delta":{"type":"thinking_delta","thinking":"hm"}}}"#,
                None,
            ),
            (
                "claude",
                r#"{"type":"result","is_error":true,"result":"limit reached"}"#,
                failed("limit reached"),
            ),
            (
                "claude",
                r#"{"type":"result","is_error":false,"result":"Hi"}"#,
                Some(Said::Done),
            ),
            (
                "codex",
                r#"{"type":"item.completed","item":{"type":"agent_message","text":"Hi"}}"#,
                words("Hi"),
            ),
            (
                "codex",
                r#"{"type":"item.completed","item":{"type":"reasoning","text":"hm"}}"#,
                None,
            ),
            (
                "codex",
                r#"{"type":"error","message":"Reconnecting 1/5"}"#,
                None,
            ),
            (
                "codex",
                r#"{"type":"turn.failed","error":{"message":"usage limit"}}"#,
                failed("usage limit"),
            ),
            (
                "antigravity",
                r#"{"step_update":{"step_type":"agent_response","text_delta":"Hi"}}"#,
                words("Hi"),
            ),
            (
                "antigravity",
                r#"{"event":"result","result":{"status":"SUCCESS"}}"#,
                Some(Said::Done),
            ),
            (
                "antigravity",
                r#"{"event":"result","result":{"status":"ERROR"}}"#,
                failed("ERROR"),
            ),
            ("claude", "not json", None),
        ] {
            assert_eq!(understand(id, line), wanted, "{line}");
        }
    }

    #[test]
    fn tools_are_off_and_a_model_cannot_be_an_option() {
        let claude = args("claude", Some("haiku"));
        let at = claude.iter().position(|arg| arg == "--tools").unwrap();
        assert_eq!(claude[at + 1], "");
        assert_eq!(claude.last().unwrap(), "haiku");
        let codex = args("codex", None);
        assert!(
            codex
                .windows(2)
                .any(|two| two == ["--disable", "shell_tool"])
        );
        assert!(
            codex
                .windows(2)
                .any(|two| two == ["--sandbox", "read-only"])
        );
        assert_eq!(codex.last().unwrap(), "-");
        assert!(
            args("antigravity", None)
                .iter()
                .any(|arg| arg.contains("command(*)"))
        );
        assert!(is_model("claude-opus-5-6[1m]") && is_model("meta/llama:free"));
        for wrong in ["", "--mcp-config", "a b", "a\"b"] {
            assert!(!is_model(wrong), "{wrong}");
        }
        let listed = listed_models("Fetching...\nfast-1\tFast (Low)\n");
        assert_eq!(listed, [("fast-1".into(), "Fast (Low)".into())]);
    }

    /// `cmd /c type` stands in for a program that answers.
    #[tokio::test]
    async fn an_answer_comes_in_pieces_and_ends() {
        let dir = tempfile::tempdir().unwrap();
        let talk = |lines: &str| {
            std::fs::write(dir.path().join("said.txt"), lines).unwrap();
            let mut child = run::quiet(
                Path::new(r"C:\Windows\System32\cmd.exe"),
                &["/c", "type", "said.txt"],
            )
            .current_dir(dir.path())
            .spawn()
            .unwrap();
            Talk {
                id: "codex".into(),
                lines: BufReader::new(child.stdout.take().unwrap()).lines(),
                any: false,
                over: false,
                _child: child,
            }
        };
        let message = |text: &str| {
            format!(
                r#"{{"type":"item.completed","item":{{"type":"agent_message","text":"{text}"}}}}"#
            )
        };
        let mut two = talk(&format!("{}\n{}\n", message("One"), message("Two")));
        assert_eq!(two.next().await, Ok(Some("One".into())));
        assert_eq!(two.next().await, Ok(Some("\n\nTwo".into())));
        assert_eq!(two.next().await, Ok(None));
        assert_eq!(two.next().await, Ok(None));
        let mut silent = talk("noise\n");
        assert!(silent.next().await.is_err());
        assert_eq!(silent.next().await, Ok(None));
    }
}
