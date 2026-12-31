use std::{
    io::{BufRead as _, BufReader, Read as _, Write as _},
    net::TcpListener,
    os::unix::net::UnixListener,
    sync::{Arc, Mutex},
    thread::{self, JoinHandle},
};

use derisk_agent_enhanced_assistance::{
    EnhancedAssistanceRunner, InferenceSource, LocalEndpoint, LoopConfig, LoopOutcome,
    OpenAiCompatVlm, UnixDesktopClient,
};
use derisk_enhanced_assistance::EnhancedAssistanceMode;
use serde_json::{Value, json};

/// Every request something was sent, in order.
type Requests = Arc<Mutex<Vec<Value>>>;

/// A desktop on `listener` for one client, which writes down in `calls` what
/// it is asked.
fn serve_desktop(listener: UnixListener, calls: Requests) -> JoinHandle<()> {
    thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        for line in BufReader::new(&stream).lines().map_while(Result::ok) {
            let req: Value = serde_json::from_str(&line).unwrap();
            let method = req["method"].as_str().unwrap_or("").to_owned();
            calls.lock().unwrap().push(req);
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
    })
}

/// A model on `listener` that takes two looks to open Files, and writes down
/// in `requests` what it is asked.
fn serve_model(listener: TcpListener, requests: Requests) -> JoinHandle<()> {
    thread::spawn(move || {
        // First it is asked whether it has the model.
        let (mut stream, _) = listener.accept().unwrap();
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
            let (mut stream, _) = listener.accept().unwrap();
            let body = read_http_body(&mut stream);
            let request = serde_json::from_str(&body).unwrap();
            requests.lock().unwrap().push(request);
            answer(
                &mut stream,
                &json!({"choices": [{"message": {"content": reply_steps.to_string()}}]}),
            );
        }
    })
}

#[test]
fn full_observe_annotate_act_done_loop_over_local_http_and_unix_ipc() {
    let (calls, requests) = (Requests::default(), Requests::default());
    let dir = tempfile::tempdir().unwrap();
    let sock_path = dir.path().join("agent.sock");
    let unix_listener = UnixListener::bind(&sock_path).unwrap();
    let ipc_thread = serve_desktop(unix_listener, Arc::clone(&calls));
    let http_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = http_listener.local_addr().unwrap().port();
    let http_thread = serve_model(http_listener, Arc::clone(&requests));

    let endpoint = LocalEndpoint {
        source: InferenceSource::OnDevice,
        base_url: format!("http://127.0.0.1:{port}/v1"),
        model: "qwen3-vl:4b-instruct".into(),
        api_key: None,
    };
    let desktop = UnixDesktopClient::connect(&sock_path).unwrap();
    let mut runner = EnhancedAssistanceRunner::new(
        &desktop,
        OpenAiCompatVlm::new(endpoint),
        LoopConfig {
            max_steps: 4,
            mode: EnhancedAssistanceMode::Act,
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

    assert_calls(&calls.lock().unwrap());
    assert_requests(&requests.lock().unwrap());
}

/// The desktop was looked at twice, drawn on and clicked once.
fn assert_calls(calls: &[Value]) {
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
}

/// The model got the picture, and what is on it in words.
fn assert_requests(vlm_reqs: &[Value]) {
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
