//! "Sign in with Onde" against the real binary: an editor without terminal auth signs in through
//! the browser, with the test playing both the editor and the browser against a stub of Onde.

use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, Mutex},
};

use ed_acp_testkit::{Env, Raw, registry_validator_initialize, temp_dir};
use serde_json::{Value, json};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

/// The agent binary, which the testkit starts with `--acp`.
const AGENT: &str = env!("CARGO_BIN_EXE_splitfire-agent");
/// The agent's `LlmEnv` prefix.
const PREFIX: &str = "SPLITFIRE";

const KEY: &str = "app-1:signed-in-secret";

/// An isolated home and data dir, with no key and no provider in the environment.
fn signed_out(home: &Path, base_url: &str) -> Env {
    let mut environment = Env {
        bin: AGENT.into(),
        prefix: PREFIX,
        vars: Vec::new(),
    };
    let home = home.display().to_string();
    environment.set("HOME", home.clone());
    environment.set("PATH", home.clone());
    environment.set(&format!("{PREFIX}_DATA_DIR"), home);
    environment.set(&format!("{PREFIX}_BASE_URL"), base_url);
    environment.set(&format!("{PREFIX}_MCP_DEMUCS"), "off");
    environment.set("ONDE_WEB_URL", "https://connect.example.test");
    // The developer's own variables must not decide what these tests see.
    for name in ["ONDE_API_KEY", "OPENAI_API_KEY", "SPLITFIRE_PROVIDER"] {
        environment.unset(name);
    }
    environment
}

/// `Authorization` by path.
type Seen = Arc<Mutex<HashMap<String, String>>>;

#[tokio::test]
async fn an_editor_without_terminal_auth_signs_in_through_the_browser() {
    let home = temp_dir("sign-in-home");
    let work = temp_dir("sign-in-work");
    let (onde, seen) = onde_stub().await;
    let mut agent = Raw::spawn(&signed_out(&home, &onde));

    // What Android Studio sends: no terminal, no terminal auth, URL elicitation.
    let hello = agent
        .ok(
            "initialize",
            json!({ "protocolVersion": 1, "clientCapabilities": {
                "fs": { "readTextFile": true, "writeTextFile": true }, "terminal": false,
                "auth": {}, "elicitation": { "form": {}, "url": {} } } }),
        )
        .await;
    assert_eq!(hello["authMethods"][0]["id"], "onde", "{hello}");
    let new_session = json!({ "cwd": work, "mcpServers": [] });
    let refused = agent
        .call("session/new", new_session.clone())
        .await
        .expect_err("not signed in yet");
    assert_eq!(refused["code"], -32000);

    let signed_in = sign_in_as_the_editor(&mut agent).await;

    assert!(signed_in.get("error").is_none(), "{signed_in}");
    let stored = std::fs::read_to_string(home.join("env")).expect("stored sign-in");
    assert!(stored.contains(&format!("ONDE_API_KEY={KEY}")), "{stored}");
    let session = agent.new_session(&work, json!([])).await;
    assert_eq!(
        agent.text_prompt(&session, "hi").await["stopReason"],
        "end_turn"
    );
    let sent = seen.lock().expect("seen").clone();
    assert_eq!(
        sent.get("/v1/chat/completions").map(String::as_str),
        Some(format!("Bearer {KEY}").as_str()),
        "{sent:?}"
    );

    agent.ok("logout", json!({})).await;
    assert!(!home.join("env").exists());
    let refused = agent
        .call("session/new", new_session)
        .await
        .expect_err("signed out");
    assert_eq!(refused["code"], -32000);
    agent.finish().await;
}

#[tokio::test]
async fn a_rejected_environment_key_is_an_error_not_a_browser_sign_in() {
    let home = temp_dir("sign-in-home");
    // Nothing listens here, so the key cannot be checked.
    let mut environment = signed_out(&home, "http://127.0.0.1:1/v1");
    environment.set("ONDE_API_KEY", "app-1:rejected-secret");
    let mut agent = Raw::spawn(&environment);
    agent.initialize().await;
    let refused = agent
        .call("authenticate", json!({ "methodId": "onde" }))
        .await
        .expect_err("the key cannot be checked");
    assert!(refused.to_string().contains("ONDE_API_KEY"), "{refused}");
    assert!(!home.join("env").exists());
    agent.finish().await;
}

#[tokio::test]
async fn the_registry_validator_sees_an_auth_method() {
    let home = temp_dir("sign-in-home");
    let mut agent = Raw::spawn(&signed_out(&home, "http://127.0.0.1:1/v1"));
    let hello = agent
        .ok("initialize", registry_validator_initialize())
        .await;
    assert_eq!(hello["authMethods"][0]["id"], "onde", "{hello}");
    // An agent method is the default type, so it carries no `type` field.
    assert!(hello["authMethods"][0].get("type").is_none(), "{hello}");
    agent.finish().await;
}

#[tokio::test]
async fn a_stored_provider_other_than_onde_keeps_terminal_auth() {
    for provider in ["local", "openai"] {
        let home = temp_dir("sign-in-home");
        std::fs::write(home.join("env"), format!("SPLITFIRE_PROVIDER={provider}\n"))
            .expect("stored setup");
        let mut agent = Raw::spawn(&signed_out(&home, "http://127.0.0.1:1/v1"));
        let hello = agent
            .ok("initialize", registry_validator_initialize())
            .await;
        assert_eq!(
            hello["authMethods"][0]["id"], "terminal-setup",
            "{provider}: {hello}"
        );
        agent.finish().await;
    }
}

/// The editor's side of `authenticate`: accept the URL elicitation, then play the browser, which
/// onde-web would send back to the agent's loopback callback with a one-time code.
async fn sign_in_as_the_editor(agent: &mut Raw) -> Value {
    let id = agent.next_id;
    agent.next_id += 1;
    agent
        .send(
            json!({ "jsonrpc": "2.0", "id": id, "method": "authenticate",
                      "params": { "methodId": "onde" } }),
        )
        .await;
    loop {
        let message = agent.next_message().await;
        if message["method"] == "elicitation/create" {
            let url = message["params"]["url"]
                .as_str()
                .expect("a sign-in URL")
                .to_string();
            assert!(url.contains("/connect?redirect_uri="), "{url}");
            agent
                .send(json!({ "jsonrpc": "2.0", "id": message["id"],
                              "result": { "action": "accept" } }))
                .await;
            let query = |name: &str| {
                url.split(['?', '&'])
                    .find_map(|pair| pair.strip_prefix(&format!("{name}=")))
                    .map(|value| value.replace("%3A", ":").replace("%2F", "/"))
                    .expect("query value")
            };
            let callback = format!(
                "{}?code=one-time&state={}",
                query("redirect_uri"),
                query("state")
            );
            tokio::spawn(async move {
                let page = reqwest::get(callback).await.expect("callback").text().await;
                assert!(page.expect("page").contains("Connected"));
            });
        } else if message.get("method").is_none() && message["id"] == json!(id) {
            return message;
        } else {
            agent.notes.push(message);
        }
    }
}

/// onde-cloud's code exchange, model list and completions on one port.
async fn onde_stub() -> (String, Seen) {
    let seen = Seen::default();
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let address = listener.local_addr().expect("address");
    let recorded = Arc::clone(&seen);
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let seen = Arc::clone(&recorded);
            tokio::spawn(async move {
                let request = read_request(&mut socket).await;
                let path = request.split_whitespace().nth(1).unwrap_or_default();
                let authorization = request
                    .lines()
                    .find_map(|line| line.strip_prefix("authorization: "))
                    .unwrap_or_default();
                seen.lock()
                    .expect("seen")
                    .insert(path.to_string(), authorization.to_string());
                let (kind, body) = if path.ends_with("/cli/token") {
                    let grant = json!({ "key": KEY, "user_token": "unused",
                        "email": "someone@example.test", "app": { "id": "a", "name": "Laptop" },
                        "cloud_models": ["onde-balanced"] });
                    ("application/json", grant.to_string())
                } else if path.ends_with("/models") {
                    let models = json!({ "object": "list",
                        "data": [{ "id": "onde-balanced", "object": "model" }] });
                    ("application/json", models.to_string())
                } else {
                    let chunk = json!({ "choices": [{ "index": 0, "finish_reason": "stop",
                        "delta": { "content": "hello" } }] });
                    (
                        "text/event-stream",
                        format!("data: {chunk}\n\ndata: [DONE]\n\n"),
                    )
                };
                let response = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: {kind}\r\ncontent-length: {}\r\n\
                     connection: close\r\n\r\n{body}",
                    body.len()
                );
                socket.write_all(response.as_bytes()).await.expect("answer");
            });
        }
    });
    (format!("http://{address}/v1"), seen)
}

/// The head of a request, once its whole body has arrived.
async fn read_request(socket: &mut TcpStream) -> String {
    let mut bytes = Vec::new();
    let mut buffer = [0; 8192];
    loop {
        let read = socket.read(&mut buffer).await.expect("read");
        bytes.extend_from_slice(buffer.get(..read).unwrap_or_default());
        let text = String::from_utf8_lossy(&bytes).into_owned();
        if let Some((head, body)) = text.split_once("\r\n\r\n") {
            let length = head
                .lines()
                .find_map(|line| line.strip_prefix("content-length: "))
                .and_then(|length| length.parse::<usize>().ok())
                .unwrap_or(0);
            if body.len() >= length || read == 0 {
                return head.to_string();
            }
        }
        if read == 0 {
            return text;
        }
    }
}
