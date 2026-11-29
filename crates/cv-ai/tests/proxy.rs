//! A server on this computer is reached directly, whatever `ALL_PROXY`, `HTTPS_PROXY` or
//! `HTTP_PROXY` say: the CV text and the key must not pass through another host. A remote
//! address still takes the proxy, which shows the variables are really in effect.
//!
//! Its own test binary (own process), because it sets proxy variables for the whole process.
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

use craft_ai_core::SecretString;
use cv_ai::chat::{Backend, ChatEvent, History, run_turn};
use cv_ai::providers::{Endpoint, Service, complete, test_connection};

/// Answers every request with `body` and records each request line («GET /v1/models HTTP/1.1»).
fn listener(body: &'static str) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream.try_clone().expect("clone"));
            let mut line = String::new();
            reader.read_line(&mut line).ok();
            let mut length = 0usize;
            loop {
                let mut h = String::new();
                reader.read_line(&mut h).ok();
                let h = h.trim_end().to_string();
                if h.is_empty() {
                    break;
                }
                if let Some((k, v)) = h.split_once(':')
                    && k.eq_ignore_ascii_case("content-length")
                {
                    length = v.trim().parse().unwrap_or(0);
                }
            }
            let mut buf = vec![0; length];
            reader.read_exact(&mut buf).ok();
            log.lock().expect("lock").push(line.trim_end().to_string());
            let mut stream = stream;
            let _ = write!(stream, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
        }
    });
    (port, seen)
}

const MODELS: &str = r#"{"data":[{"id":"qwen3:8b"}]}"#;
const ANSWER: &str = r#"{"choices":[{"finish_reason":"stop","message":{"role":"assistant","content":"{\"ok\":true}"}}]}"#;

fn chat(endpoint: Endpoint) -> Vec<ChatEvent> {
    let (events_tx, events_rx) = channel();
    let (tools_tx, _tools_rx) = channel::<cv_ai::chat::ToolRequest>();
    let stop = Arc::new(AtomicBool::new(false));
    let backend = Backend::Api { endpoint, model: "m".into() };
    run_turn(&backend, History::default(), "Hei", "system", &events_tx, &tools_tx, &stop);
    events_rx.try_iter().collect()
}

#[test]
fn local_calls_ignore_the_proxy_variables() {
    let (proxy_port, through_proxy) = listener(MODELS);
    let proxy = format!("http://127.0.0.1:{proxy_port}");
    // SAFETY: this test binary has this one test, so no other thread reads the environment
    // while it is changed.
    unsafe {
        for name in ["ALL_PROXY", "all_proxy", "HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy"] {
            std::env::set_var(name, &proxy);
        }
        for name in ["NO_PROXY", "no_proxy"] {
            std::env::remove_var(name);
        }
    }

    for host in ["localhost", "127.0.0.1"] {
        let (port, direct) = listener(MODELS);
        let endpoint = Endpoint { service: Service::Local, base_url: format!("http://{host}:{port}/v1"), key: SecretString::new("lokal-nokkel") };
        // «Test og koble til».
        assert_eq!(test_connection(&endpoint).expect("models"), vec!["qwen3:8b".to_string()], "{host}");
        assert_eq!(direct.lock().expect("lock").len(), 1, "{host}: the local server was not reached directly");
        let (answer_port, answered) = listener(ANSWER);
        let answering = Endpoint { base_url: format!("http://{host}:{answer_port}/v1"), ..endpoint };
        // The chat.
        let events = chat(answering.clone());
        assert!(events.iter().any(|e| matches!(e, ChatEvent::Done { .. })), "{host}: the chat did not finish: {events:?}");
        // Tailoring, translating and the other one-shot tasks (through craft-ai-openai).
        assert!(complete(&answering, "m", "system", "Hei").expect("answer").contains("ok"), "{host}");
        assert_eq!(answered.lock().expect("lock").len(), 2, "{host}: the chat and the one-shot task did not reach the local server directly");
        assert!(through_proxy.lock().expect("lock").is_empty(), "{host}: a local call went through the proxy: {:?}", through_proxy.lock().expect("lock"));
    }

    // A server on another computer keeps the proxy: the variables are really in effect.
    let elsewhere = Endpoint { service: Service::Local, base_url: "http://192.0.2.10:11434/v1".into(), key: SecretString::new("") };
    // The stand-in proxy does not forward anything; what counts is that the call came to it.
    let _ = test_connection(&elsewhere);
    let seen = through_proxy.lock().expect("lock").clone();
    assert!(seen.iter().any(|line| line.contains("192.0.2.10:11434")), "a remote call did not take the proxy: {seen:?}");
}
