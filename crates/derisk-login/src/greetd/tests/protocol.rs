//! What goes over the socket.

use super::{super::protocol::MAX_MESSAGE, *};

#[test]
fn frames_requests_like_greetd() {
    let mut buf = Vec::new();
    write_request(&mut buf, &Request::CancelSession).unwrap();
    let body = br#"{"type":"cancel_session"}"#;
    assert_eq!(&buf[..4], &u32::try_from(body.len()).unwrap().to_ne_bytes());
    assert_eq!(&buf[4..], body);

    let json = |r: &Request| serde_json::to_value(r).unwrap();
    assert_eq!(
        json(&Request::PostAuthMessageResponse { response: None }),
        serde_json::json!({"type": "post_auth_message_response", "response": null})
    );
    assert_eq!(
        json(&Request::StartSession {
            cmd: vec!["a".into()],
            env: vec![]
        }),
        serde_json::json!({"type": "start_session", "cmd": ["a"], "env": []})
    );
}

#[test]
fn reads_greetd_responses() {
    let mut framed = Vec::new();
    let body =
        br#"{"type":"auth_message","auth_message_type":"secret","auth_message":"Password: "}"#;
    framed.extend(u32::try_from(body.len()).unwrap().to_ne_bytes());
    framed.extend(body);
    assert_eq!(read_response(&mut &framed[..]).unwrap(), secret());

    let mut huge = (MAX_MESSAGE + 1).to_ne_bytes().to_vec();
    huge.extend(b"{}");
    assert!(read_response(&mut &huge[..]).is_err());
}

#[test]
fn server_side_round_trips() {
    let mut wire = Vec::new();
    let request = Request::StartSession {
        cmd: vec!["derisk".into(), "session".into()],
        env: vec!["A=b".into()],
    };
    write_request(&mut wire, &request).unwrap();
    assert_eq!(read_request(&mut &wire[..]).unwrap(), request);

    let mut wire = Vec::new();
    write_response(&mut wire, &auth_error()).unwrap();
    assert_eq!(read_response(&mut &wire[..]).unwrap(), auth_error());
}
