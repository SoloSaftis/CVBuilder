//! The AI layer against a local stand-in server: no real keys, no network, no cost.
//! Each test checks what is sent (address, key header, safeguards) and how replies are read.
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use craft_ai_core::SecretString;
use cv_ai::providers::{AiFailure, Endpoint, Service, complete, parse_claude, test_connection};
use cv_ai::tasks;
use cv_core::Project;

#[derive(Clone, Debug, Default)]
struct Seen {
    path: String,
    headers: Vec<(String, String)>,
    body: String,
}

impl Seen {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
    fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.body).unwrap_or_default()
    }
}

/// Answers every request with `status` and `body`, and records what it received.
fn server(status: u16, body: &'static str) -> (String, Arc<Mutex<Vec<Seen>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://127.0.0.1:{}/v1", listener.local_addr().expect("addr").port());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream.try_clone().expect("clone"));
            let mut line = String::new();
            reader.read_line(&mut line).ok();
            let path = line.split_whitespace().nth(1).unwrap_or_default().to_string();
            let mut headers = Vec::new();
            let mut length = 0usize;
            loop {
                let mut h = String::new();
                reader.read_line(&mut h).ok();
                let h = h.trim_end().to_string();
                if h.is_empty() {
                    break;
                }
                if let Some((k, v)) = h.split_once(':') {
                    if k.eq_ignore_ascii_case("content-length") {
                        length = v.trim().parse().unwrap_or(0);
                    }
                    headers.push((k.trim().to_string(), v.trim().to_string()));
                }
            }
            let mut buf = vec![0; length];
            reader.read_exact(&mut buf).ok();
            log.lock().expect("lock").push(Seen { path, headers, body: String::from_utf8_lossy(&buf).into() });
            let mut stream = stream;
            let _ = write!(stream, "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
        }
    });
    (url, seen)
}

fn endpoint(service: Service, url: &str) -> Endpoint {
    Endpoint { service, base_url: url.to_string(), key: SecretString::new("test-key-123") }
}

#[test]
fn claude_request_carries_key_version_and_fallback_safeguard() {
    let (url, seen) = server(200, r#"{"stop_reason":"end_turn","content":[{"type":"text","text":"{\"summary\":\"Hei\"}"}]}"#);
    let text = complete(&endpoint(Service::Claude, &url), "claude-opus-5-5", "regler", "spørsmål").expect("reply");
    assert!(text.contains("Hei"));
    let request = seen.lock().expect("lock")[0].clone();
    assert_eq!(request.path, "/v1/messages");
    assert_eq!(request.header("x-api-key"), Some("test-key-123"));
    assert_eq!(request.header("anthropic-version"), Some("2026-10-21"));
    assert_eq!(request.header("anthropic-beta"), Some("server-side-fallback-2026-07-01"));
    let body = request.json();
    assert_eq!(body["model"], "claude-opus-5-5");
    assert_eq!(body["fallbacks"], "default");
    assert_eq!(body["system"], "regler");
}

#[test]
fn claude_refusal_and_bad_key_are_explained() {
    assert!(matches!(parse_claude(r#"{"stop_reason":"refusal","content":[]}"#), Err(AiFailure::Refused(_))));
    let (url, _) = server(401, r#"{"error":{"message":"invalid x-api-key test-key-123"}}"#);
    let error = complete(&endpoint(Service::Claude, &url), "claude-opus-5-5", "s", "u").expect_err("401");
    assert!(matches!(error, AiFailure::BadKey));
    assert!(!error.to_string().contains("test-key-123"), "the key never appears in a message");
}

#[test]
fn openai_compatible_services_send_a_bearer_key_and_ask_for_json() {
    let (url, seen) = server(200, r#"{"choices":[{"message":{"content":"{\"bullets\":[\"Ledet idriftsettelse av [tall] anlegg.\",\"Feilsøkte Modbus.\"]}"}}],"usage":{"prompt_tokens":3,"completion_tokens":2}}"#);
    let project = Project::example();
    let bullets = tasks::improve_bullets(&endpoint(Service::Grok, &url), "grok-4", &project, 0).expect("bullets");
    assert_eq!(bullets.len(), 2);
    let request = seen.lock().expect("lock")[0].clone();
    assert_eq!(request.path, "/v1/chat/completions");
    assert_eq!(request.header("authorization"), Some("Bearer test-key-123"));
    let body = request.json();
    assert_eq!(body["model"], "grok-4");
    assert_eq!(body["response_format"]["type"], "json_object");
    assert_eq!(body["messages"][0]["role"], "system", "the honesty rules go first");
    assert!(body["messages"][0]["content"].as_str().unwrap_or_default().contains("Finn aldri på fakta"));
}

#[test]
fn an_ai_number_placeholder_blocks_export_until_filled_in() {
    let mut project = Project::example();
    project.experience[0].bullets[0] = "Ledet idriftsettelse av [tall] anlegg.".into();
    assert!(cv_core::checks::blocking(&project).iter().any(|e| e.contains("[tall]")));
}

#[test]
fn model_list_puts_the_recommended_model_first() {
    let (url, _) = server(200, r#"{"data":[{"id":"claude-haiku-5-5"},{"id":"claude-opus-5-5"},{"id":"claude-sonnet-5-5"}]}"#);
    let models = test_connection(&endpoint(Service::Claude, &url)).expect("models");
    assert_eq!(models[0], "claude-opus-5-5");
}

#[test]
fn a_translation_that_drops_parts_is_rejected() {
    let (url, _) = server(200, r#"{"stop_reason":"end_turn","content":[{"type":"text","text":"{\"headline\":\"H\",\"summary\":\"S\",\"jobs\":[],\"skills\":[],\"education\":[],\"languages\":[]}"}]}"#);
    let project = Project::example();
    assert!(tasks::translate(&endpoint(Service::Claude, &url), "claude-opus-5-5", &project).is_err());
}

#[test]
fn a_local_server_needs_no_key_and_tool_capable_models_come_first() {
    let (url, seen) = server(200, r#"{"object":"list","data":[{"id":"phi3:mini"},{"id":"qwen3:8b"},{"id":"llama3.1:8b"}]}"#);
    let endpoint = Endpoint { service: Service::Local, base_url: url.clone(), key: SecretString::new("") };
    let models = test_connection(&endpoint).expect("models");
    assert_eq!(models[0], "qwen3:8b", "models good at tools first");
    let request = seen.lock().expect("lock")[0].clone();
    assert_eq!(request.path, "/v1/models");
    assert!(request.header("authorization").is_none(), "no key, no Authorization header");
    assert!(cv_ai::is_local_address("http://localhost:11434/v1") && cv_ai::is_local_address("http://127.0.0.1:1234/v1"));
    assert!(!cv_ai::is_local_address("http://192.168.1.20:11434/v1") && !cv_ai::is_local_address("https://api.openai.com/v1"));
    assert!(!Service::Local.needs_key() && Service::Claude.needs_key());
}

#[test]
fn an_unreachable_local_server_says_what_to_check() {
    let endpoint = Endpoint { service: Service::Local, base_url: "http://127.0.0.1:1/v1".into(), key: SecretString::new("") };
    let error = test_connection(&endpoint).expect_err("nothing listens on port 1").to_string();
    assert!(error.contains("Ollama") && error.contains("127.0.0.1:1"), "{error}");
}

#[test]
fn only_real_local_addresses_count_as_local() {
    use cv_ai::{endpoint_origin, is_local_address as local, is_unencrypted};
    for yes in ["http://localhost:11434/v1", "http://127.0.0.1:1234/v1", "http://127.5.6.7/v1", "http://[::1]:11434/v1", "http://LOCALHOST:8080/v1"] {
        assert!(local(yes), "{yes} should be local");
    }
    for no in ["http://localhost:x@evil.example/v1", "http://localhost@evil.example", "http://127.0.0.1.evil.example/v1", "http://localhost./v1", "http://.localhost/v1", "http://ollama.localhost/v1", "http://a.b.localhost:11434/v1", "", "not a url", "localhost:11434/v1", "ftp://localhost/", "http://192.168.1.20:11434/v1", "https://api.openai.com/v1", "http://[::2]/"] {
        assert!(!local(no), "{no} should not be local");
    }
    assert_eq!(endpoint_origin("HTTP://LocalHost:80/v1"), endpoint_origin("http://localhost/"));
    assert_ne!(endpoint_origin("http://192.168.1.20:11434/v1"), endpoint_origin("http://192.168.1.21:11434/v1"));
    assert_eq!(endpoint_origin("http://user:pw@example.com/"), None);
    for odd in [r"http://localhost\@evil.example/v1","http://[::ffff:127.0.0.1]/v1", "http://%6Cocalhost@evil.example/"] {
        assert!(!local(odd) || cv_ai::normalized_address(odd).is_some_and(|n| local(&n)), "{odd}");
    }
    assert!(local("http://127.1/v1") && !local("http://[::ffff:127.0.0.1]/v1"));
    assert_eq!(cv_ai::normalized_address(" HTTP://LocalHost:11434/v1/ ").as_deref(), Some("http://localhost:11434/v1"));
    assert_eq!(cv_ai::normalized_address("http://localhost:x@evil.example/v1"), None);
    assert_eq!(cv_ai::shown_origin("http://localhost:x@evil.example/v1").as_deref(), Some("http://evil.example"));
    assert!(is_unencrypted("http://192.168.1.20:11434/v1") && !is_unencrypted("https://example.com/v1") && !is_unencrypted("http://localhost:11434/v1"));
    // A name under .localhost may be looked up in ordinary DNS, so it is told as leaving.
    assert!(is_unencrypted("http://ollama.localhost/v1"));
}

/// A user name or password in an address is found, and taken out before the address is kept.
#[test]
fn user_names_and_passwords_are_found_and_taken_out() {
    use cv_ai::{has_userinfo, without_userinfo};
    for yes in ["http://user:secret@localhost:11434/v1", "http://user@192.168.1.20/v1", "http://:secret@localhost/v1", "http://localhost:x@evil.example/v1", "https://%6Cocalhost@evil.example/"] {
        assert!(has_userinfo(yes), "{yes} has a user name or password");
    }
    for no in ["http://localhost:11434/v1", "https://api.openai.com/v1", "http://[::1]:1234/v1", "", "not a url", r"http://localhost\@evil.example/v1"] {
        assert!(!has_userinfo(no), "{no} has no user name or password");
    }
    assert_eq!(without_userinfo(" http://user:secret@localhost:11434/v1/ "), "http://localhost:11434/v1");
    assert_eq!(without_userinfo("http://localhost:x@evil.example/v1"), "http://evil.example/v1");
    assert_eq!(without_userinfo("http://localhost:11434/v1"), "http://localhost:11434/v1");
    for odd in ["user:secret@localhost:11434/v1", "http://user:secret@/v1", "user:p@ss@host"] {
        assert!(!without_userinfo(odd).contains("secret") && !without_userinfo(odd).contains("p@ss"), "{odd} kept a password: {}", without_userinfo(odd));
    }
}

/// A failure message names where the address points, never a user name or password in it.
#[test]
fn messages_never_show_a_password_in_the_address() {
    let endpoint = Endpoint { service: Service::Local, base_url: "http://user:hemmelig@127.0.0.1:1/v1".into(), key: SecretString::new("") };
    let error = test_connection(&endpoint).expect_err("nothing listens on port 1").to_string();
    assert!(!error.contains("hemmelig") && !error.contains("user"), "{error}");
    assert!(error.contains("http://127.0.0.1:1"), "{error}");
}
