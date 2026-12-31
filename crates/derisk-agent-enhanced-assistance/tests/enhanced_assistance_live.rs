//! What reaches the person and the model while things still happen.

use std::{
    io::{Read as _, Write as _},
    net::{TcpListener, TcpStream},
    sync::mpsc,
    thread,
    time::Duration,
};

use derisk_agent_enhanced_assistance::{
    EnhancedAssistanceEvent, EnhancedAssistanceStep, FRAME_SAMPLES, InferenceSource, LocalEndpoint,
    Microphone, Next, Observation, OpenAiCompatVlm, VadConfig, VlmClient, VoiceTranscriber,
};
use derisk_enhanced_assistance::{EnhancedAssistanceMode, PromptSource};
use serde_json::{Value, json};

const PATIENCE: Duration = Duration::from_secs(10);

fn seen(film: &[&str]) -> Observation {
    Observation {
        screenshot_png_base64: "Tm93".into(),
        film: film.iter().map(|&one| one.to_owned()).collect(),
        width: 1000,
        height: 1000,
        tree_summary: String::new(),
        mode: EnhancedAssistanceMode::Act,
        goal: "Goal".into(),
        instructions: "Use Danube".into(),
        history: Vec::new(),
    }
}

fn vlm(listener: &TcpListener) -> OpenAiCompatVlm {
    OpenAiCompatVlm::new(LocalEndpoint {
        source: InferenceSource::OnDevice,
        base_url: format!("http://{}/v1", listener.local_addr().unwrap()),
        model: "m".into(),
        api_key: None,
    })
}

/// Reads the question's head, and as much of its body as is there.
fn question(stream: &mut TcpStream) {
    let mut some = vec![0; 65536];
    assert!(stream.read(&mut some).unwrap() > 0);
}

#[test]
fn a_step_is_taken_while_the_model_still_writes_and_dropping_the_reply_hangs_up() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let thought = vlm(&listener).think(&seen(&[]));
    let (mut stream, _) = listener.accept().unwrap();
    question(&mut stream);
    let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\n";
    stream.write_all(head.as_bytes()).unwrap();
    for piece in ["{\"steps\":[{\"step\":\"overlay_", "clear\"},{\"step\":"] {
        let said = json!({"choices": [{"delta": {"content": piece}}]});
        write!(stream, "data: {said}\n\n").unwrap();
    }
    assert_eq!(
        thought.next(PATIENCE),
        Next::Step(EnhancedAssistanceStep::OverlayClear)
    );
    assert_eq!(thought.next(Duration::from_millis(50)), Next::NotYet);

    drop(thought);
    stream.set_read_timeout(Some(PATIENCE)).unwrap();
    let mut rest = Vec::new();
    let ended = stream.read_to_end(&mut rest);
    let timed_out = |e: &std::io::Error| e.kind() == std::io::ErrorKind::WouldBlock;
    assert!(!ended.is_err_and(|e| timed_out(&e)), "still connected");
}

#[test]
fn the_model_gets_the_film_before_the_picture_and_the_persons_wishes() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let vlm = vlm(&listener);
    let asked = vlm.build_payload(&seen(&["T25l", "VHdv"]));
    let said = asked["messages"][1]["content"].as_array().unwrap();
    let pictures: Vec<&Value> = said.iter().map(|part| &part["image_url"]["url"]).collect();
    let url = |png: &str| json!(format!("data:image/png;base64,{png}"));
    assert_eq!(pictures[..3], [&url("T25l"), &url("VHdv"), &url("Tm93")]);
    let told = |asked: &Value| asked["messages"][0]["content"].as_str().unwrap().to_owned();
    assert!(told(&asked).contains("The last picture is the screen now"));
    assert!(told(&asked).ends_with("Use Danube"));
    assert!(!told(&vlm.build_payload(&seen(&[]))).contains("The last picture"));
}

/// Says how much it was given to hear.
struct Counter;

impl VoiceTranscriber for Counter {
    fn transcribe_pcm16(&self, samples: &[i16]) -> Result<String, String> {
        Ok(format!("{} frames", samples.len() / FRAME_SAMPLES))
    }
}

#[test]
fn words_show_up_while_they_are_said() {
    let (ear, mut mouth) = std::io::pipe().unwrap();
    let (events, heard) = mpsc::channel();
    let listening = thread::spawn(move || {
        Microphone::pump(ear, VadConfig::default(), &Counter, &events).unwrap();
    });
    let frames = |n: usize| -> Vec<u8> {
        std::iter::repeat_n(8_000i16.to_le_bytes(), n * FRAME_SAMPLES)
            .flatten()
            .collect()
    };
    mouth.write_all(&frames(40)).unwrap();
    let first = heard.recv_timeout(PATIENCE).unwrap();
    let text = "30 frames".to_owned();
    assert_eq!(
        first,
        EnhancedAssistanceEvent::Hearing { text },
        "before they stop"
    );

    mouth.write_all(&frames(5)).unwrap();
    drop(mouth);
    listening.join().unwrap();
    let last = heard.iter().last().unwrap();
    let (text, source) = ("45 frames".to_owned(), PromptSource::Voice);
    assert_eq!(last, EnhancedAssistanceEvent::UserPrompt { text, source });
}
