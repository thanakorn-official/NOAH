//! The program the AIs start, against a service that only looks like NOAH's.
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc;

struct Mcp {
    child: Child,
    to: ChildStdin,
    from: BufReader<ChildStdout>,
    count: u64,
}

impl Mcp {
    fn start(local: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_noah-mcp"))
            .arg("claude")
            .env("LOCALAPPDATA", local)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let (to, from) = (
            child.stdin.take().unwrap(),
            BufReader::new(child.stdout.take().unwrap()),
        );
        Self {
            child,
            to,
            from,
            count: 0,
        }
    }

    fn ask(&mut self, method: &str, params: Value) -> Value {
        self.count += 1;
        let ask = json!({ "jsonrpc": "2.0", "id": self.count, "method": method, "params": params });
        writeln!(self.to, "{ask}").unwrap();
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        let answer: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(answer["id"], self.count);
        answer
    }

    fn call(&mut self, args: Value) -> (String, bool) {
        let answer = self.ask(
            "tools/call",
            json!({ "name": "list_files", "arguments": args }),
        );
        let result = &answer["result"];
        (
            result["content"][0]["text"].as_str().unwrap().into(),
            result["isError"] == true,
        )
    }
}

impl Drop for Mcp {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Answers as many requests as there are answers, and passes on what was asked.
fn noah(local: &Path, pass: &str, answers: Vec<(u16, Value)>) -> mpsc::Receiver<String> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", listener.local_addr().unwrap());
    std::fs::create_dir_all(local.join("app.noah.hub")).unwrap();
    let found = json!({ "url": url, "token": pass });
    std::fs::write(local.join("app.noah.hub/service.json"), found.to_string()).unwrap();
    let (tell, told) = mpsc::channel();
    let pass = format!("Bearer {pass}");
    std::thread::spawn(move || {
        for (status, answer) in answers {
            let (mut stream, _) = listener.accept().unwrap();
            let mut asked = Vec::new();
            let mut part = [0; 4096];
            while !String::from_utf8_lossy(&asked).ends_with('}') {
                let length = stream.read(&mut part).unwrap();
                asked.extend(&part[..length]);
            }
            let asked = String::from_utf8(asked).unwrap();
            let status = if asked.contains(&pass) { status } else { 401 };
            let body = answer.to_string();
            write!(
                stream,
                "HTTP/1.1 {status} X\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
            tell.send(asked).unwrap();
        }
    });
    told
}

#[test]
fn it_starts_without_noah_and_finds_each_new_one() {
    let dir = tempfile::tempdir().unwrap();
    let mut mcp = Mcp::start(dir.path());
    let hello = mcp.ask(
        "initialize",
        json!({ "protocolVersion": "2025-06-18", "clientInfo": { "name": "x" } }),
    );
    assert_eq!(hello["result"]["protocolVersion"], "2025-06-18");
    writeln!(
        mcp.to,
        r#"{{"jsonrpc":"2.0","method":"notifications/initialized"}}"#
    )
    .unwrap();
    let tools = mcp.ask("tools/list", json!({}));
    assert_eq!(tools["result"]["tools"].as_array().unwrap().len(), 12);
    let (text, wrong) = mcp.call(json!({}));
    assert!(wrong && text.contains("open NOAH"), "{text}");

    let first = noah(
        dir.path(),
        "one",
        vec![
            (200, json!({ "entries": [] })),
            (422, json!({ "error": { "message": "no" } })),
        ],
    );
    assert_eq!(
        mcp.call(json!({ "path": "C:\\ก" })),
        (r#"{"entries":[]}"#.into(), false)
    );
    let asked = first.recv().unwrap();
    assert!(asked.starts_with("POST /v1/tools/list_files HTTP/1.1"));
    assert!(asked.contains("X-Noah-Client: claude\r\n") && asked.ends_with(r#"{"path":"C:\\ก"}"#));
    assert_eq!(mcp.call(json!({})), ("no".into(), true));

    // NOAH was closed and opened again: another port and another pass.
    let _second = noah(dir.path(), "two", vec![(200, json!(2)), (200, json!(3))]);
    assert_eq!(mcp.call(json!({})).0, "2");
    // The same port, but another pass.
    let file = dir.path().join("app.noah.hub/service.json");
    let found = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, found.replace("two", "three")).unwrap();
    assert_eq!(mcp.call(json!({})).0, "3");
}

#[test]
fn a_file_is_shown_as_it_is_and_nonsense_is_answered() {
    let dir = tempfile::tempdir().unwrap();
    let mut mcp = Mcp::start(dir.path());
    let _noah = noah(
        dir.path(),
        "one",
        vec![(200, json!({ "hash": "h", "text": "a \"b\"\n" }))],
    );
    let answer = mcp.ask(
        "tools/call",
        json!({ "name": "read_file", "arguments": {} }),
    );
    let content = &answer["result"]["content"];
    assert_eq!(
        (&content[0]["text"], &content[1]["text"]),
        (&json!(r#"{"hash":"h"}"#), &json!("a \"b\"\n"))
    );
    assert_eq!(
        mcp.ask("resources/list", json!({}))["error"]["code"],
        -32601
    );
    assert_eq!(
        mcp.ask("tools/call", json!({ "name": "../x" }))["result"]["isError"],
        true
    );
    writeln!(mcp.to, "nonsense").unwrap();
    let mut line = String::new();
    mcp.from.read_line(&mut line).unwrap();
    assert!(line.contains("-32700"));
}
