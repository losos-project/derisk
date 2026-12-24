use std::{
    io::{BufRead as _, BufReader, Read as _, Write as _},
    net::TcpListener,
    os::unix::net::UnixListener,
    sync::{Arc, Mutex},
    thread,
};

use derisk_agent::skydive::{
    EndpointConfig, InferenceSource, LocalEndpoint, LoopConfig, LoopOutcome, OpenAiCompatVlm,
    SkydiveRunner, UnixDesktopClient, resolve_endpoint,
};
use derisk_skydive::SkydiveMode;
use serde_json::{Value, json};

#[test]
fn endpoint_prefers_losos_box_and_falls_back_to_on_device_never_cloud() {
    let mut cfg = EndpointConfig {
        box_url: Some("http://losos-box.local:11434".into()),
        ..EndpointConfig::default()
    };
    let ep = resolve_endpoint(&cfg, |url| url.contains("losos-box.local")).unwrap();
    assert_eq!(ep.source, InferenceSource::LososBox);
    assert_eq!(ep.base_url, "http://losos-box.local:11434/v1");

    // Also when only something on another port of this computer answers.
    let fallback = resolve_endpoint(&cfg, |url| url.contains("127.0.0.1:8080")).unwrap();
    assert_eq!(fallback.source, InferenceSource::OnDevice);
    assert_eq!(fallback.base_url, "http://127.0.0.1:11434/v1");

    cfg.box_url = Some("https://api.example.com/v1".into());
    assert!(resolve_endpoint(&cfg, |_| true).is_err());
}

#[test]
fn full_observe_annotate_act_done_loop_over_local_http_and_unix_ipc() {
    let ipc_calls: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let ipc_calls_srv = Arc::clone(&ipc_calls);
    let dir = tempfile::tempdir().unwrap();
    let sock_path = dir.path().join("agent.sock");
    let unix_listener = UnixListener::bind(&sock_path).unwrap();

    let ipc_thread = thread::spawn(move || {
        let (stream, _) = unix_listener.accept().unwrap();
        for line in BufReader::new(&stream).lines().map_while(Result::ok) {
            let req: Value = serde_json::from_str(&line).unwrap();
            let method = req["method"].as_str().unwrap_or("").to_owned();
            ipc_calls_srv.lock().unwrap().push(req);
            let reply = match method.as_str() {
                "screenshot" => json!({"ok": true, "result": {
                    "width": 1280, "height": 800, "png_base64": "iVBORw0KGgo="
                }}),
                "tree" => json!({"ok": true, "result": {
                    "elements": [{"id": 7, "role": "button", "name": "Files", "center": [128, 80]}]
                }}),
                _ => json!({"ok": true, "result": {}}),
            };
            let mut writer = &stream;
            let _ = writeln!(writer, "{reply}");
        }
    });

    let vlm_requests: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let vlm_requests_srv = Arc::clone(&vlm_requests);
    let http_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = http_listener.local_addr().unwrap().port();

    let http_thread = thread::spawn(move || {
        // First it is asked whether it has the model.
        let (mut stream, _) = http_listener.accept().unwrap();
        read_http_body(&mut stream);
        answer(
            &mut stream,
            &json!({"data": [{"id": "qwen3-vl:4b-instruct"}]}),
        );
        let replies = [
            json!([
                {"step": "overlay_set", "primitives": [
                    {"kind": "circle", "x": 120.0, "y": 80.0, "radius": 20.0, "label": "Files"}
                ]},
                {"step": "click", "x": 100, "y": 500}
            ]),
            json!({"step": "done", "summary": "Opened Files"}),
        ];
        for reply_steps in replies {
            let (mut stream, _) = http_listener.accept().unwrap();
            let body = read_http_body(&mut stream);
            vlm_requests_srv
                .lock()
                .unwrap()
                .push(serde_json::from_str(&body).unwrap());
            answer(
                &mut stream,
                &json!({"choices": [{"message": {"content": reply_steps.to_string()}}]}),
            );
        }
    });

    let endpoint = LocalEndpoint {
        source: InferenceSource::OnDevice,
        base_url: format!("http://127.0.0.1:{port}/v1"),
        model: "qwen3-vl:4b-instruct".into(),
        api_key: None,
    };
    let desktop = UnixDesktopClient::connect(&sock_path).unwrap();
    let mut runner = SkydiveRunner::new(
        &desktop,
        OpenAiCompatVlm::new(endpoint),
        LoopConfig {
            max_steps: 4,
            mode: SkydiveMode::Act,
            ..LoopConfig::default()
        },
    );

    let outcome = runner.run("Open Files").unwrap();
    assert_eq!(
        outcome,
        LoopOutcome::Completed {
            summary: "Opened Files".into(),
            steps: 2
        }
    );
    drop(desktop);
    http_thread.join().unwrap();
    ipc_thread.join().unwrap();

    let calls = ipc_calls.lock().unwrap();
    let shots: Vec<&Value> = calls
        .iter()
        .filter(|c| c["method"] == "screenshot")
        .collect();
    assert_eq!(shots.len(), 2);
    assert_eq!(shots[0]["exclude_overlay"], json!(true));
    assert_eq!(shots[0]["inline"], json!(true));
    assert!(calls.iter().any(|c| c["method"] == "overlay_set"));
    let input = calls
        .iter()
        .find(|c| c["events"][0]["type"] == "click")
        .unwrap();
    assert_eq!(
        input["events"],
        json!([{"type": "click", "x": 128, "y": 400, "button": "left"}]),
        "a place on the model's scale lands on the screen"
    );

    let vlm_reqs = vlm_requests.lock().unwrap();
    let img_url = vlm_reqs[0]["messages"][1]["content"][0]["image_url"]["url"]
        .as_str()
        .unwrap();
    let prompt_text = vlm_reqs[0]["messages"][1]["content"][1]["text"]
        .as_str()
        .unwrap();
    assert_eq!(img_url, "data:image/png;base64,iVBORw0KGgo=");
    assert!(prompt_text.contains("#7 button \"Files\" at 100,100"));
    assert_eq!(vlm_reqs[0]["response_format"]["type"], "json_schema");
}

fn answer(stream: &mut std::net::TcpStream, reply: &Value) {
    let reply = reply.to_string();
    let http = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
        reply.len(),
    );
    stream.write_all(http.as_bytes()).unwrap();
}

fn read_http_body(stream: &mut std::net::TcpStream) -> String {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut header_end = None;
    let mut content_len = 0usize;
    loop {
        let n = stream.read(&mut chunk).unwrap();
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if header_end.is_none()
            && let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n")
        {
            header_end = Some(pos + 4);
            let headers = String::from_utf8_lossy(&buf[..pos]);
            for line in headers.lines() {
                if let Some((k, v)) = line.split_once(':')
                    && k.eq_ignore_ascii_case("content-length")
                {
                    content_len = v.trim().parse().unwrap_or(0);
                }
            }
        }
        if let Some(end) = header_end
            && buf.len() >= end + content_len
        {
            return String::from_utf8_lossy(&buf[end..end + content_len]).into_owned();
        }
    }
    String::new()
}
