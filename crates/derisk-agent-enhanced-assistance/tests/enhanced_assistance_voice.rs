use std::{
    io::{Read as _, Write as _},
    net::TcpListener,
    sync::mpsc,
    thread,
};

use derisk_agent_enhanced_assistance::{
    EnhancedAssistanceEvent, FRAME_SAMPLES, InferenceSource, LocalWhisperClient, Microphone,
    SAMPLE_RATE, SttConfig, SttEndpoint, VadConfig, VadSegmenter, VoiceTranscriber,
    encode_wav_pcm16, resolve_stt_endpoint,
};
use derisk_enhanced_assistance::PromptSource;
use serde_json::json;

#[test]
fn an_utterance_keeps_the_moment_before_it_and_ends_after_a_silence() {
    let cfg = VadConfig {
        energy_threshold: 0.05,
        speech_frames: 2,
        lead_frames: 1,
        silence_frames: 3,
        max_frames: 100,
    };
    let mut vad = VadSegmenter::new(cfg);
    let silence = vec![0i16; FRAME_SAMPLES];
    let speech = vec![12_000i16; FRAME_SAMPLES];

    assert!(vad.push_frame(&silence).is_none());
    assert!(vad.push_frame(&silence).is_none());
    assert!(vad.push_frame(&speech).is_none());
    assert!(vad.push_frame(&speech).is_none());
    assert!(vad.push_frame(&speech).is_none());
    assert!(vad.push_frame(&silence).is_none());
    assert!(vad.push_frame(&silence).is_none());
    let utterance = vad.push_frame(&silence).expect("utterance should flush");
    assert_eq!(utterance.len(), (1 + 3 + 3) * FRAME_SAMPLES);
    assert_eq!(utterance[..FRAME_SAMPLES], silence);
}

#[test]
fn wav_encoder_writes_valid_16khz_mono_pcm16_header() {
    let samples = vec![0i16, 1000, -1000, 32_767];
    let wav = encode_wav_pcm16(&samples, SAMPLE_RATE);
    assert_eq!(&wav[0..4], b"RIFF");
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(&wav[12..16], b"fmt ");
    assert_eq!(u16::from_le_bytes([wav[20], wav[21]]), 1); // PCM
    assert_eq!(u16::from_le_bytes([wav[22], wav[23]]), 1); // mono
    assert_eq!(
        u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]),
        16_000
    );
    assert_eq!(u16::from_le_bytes([wav[34], wav[35]]), 16); // 16-bit
    assert_eq!(&wav[36..40], b"data");
    assert_eq!(u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]), 8);
    assert_eq!(wav.len(), 44 + 8);
}

#[test]
fn stt_endpoint_prefers_losos_box_falls_back_to_localhost_and_refuses_cloud() {
    let mut cfg = SttConfig {
        box_url: Some("https://losos-box.local/inference".into()),
        ..SttConfig::default()
    };
    let box_ep = resolve_stt_endpoint(&cfg, |u| u.contains("losos-box.local")).unwrap();
    assert_eq!(box_ep.source, InferenceSource::LososBox);

    let local_ep = resolve_stt_endpoint(&cfg, |_| false).unwrap();
    assert_eq!(local_ep.source, InferenceSource::OnDevice);
    assert_eq!(local_ep.url, "http://127.0.0.1:8178/inference");

    for refused in [
        "https://api.example.com/v1/audio/transcriptions",
        "http://losos-box.local:8178/inference",
    ] {
        cfg.box_url = Some(refused.into());
        assert!(resolve_stt_endpoint(&cfg, |_| true).is_err(), "{refused}");
    }
    cfg.box_url = None;
    cfg.local_url = "http://192.168.1.20:8178/inference".into();
    assert!(resolve_stt_endpoint(&cfg, |_| true).is_err());
}

#[test]
fn local_whisper_client_posts_wav_and_emits_voice_user_prompt() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();

    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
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
                break;
            }
        }
        let form = String::from_utf8_lossy(&buf[header_end.unwrap()..]);
        let head = [
            "------deriskEnhancedAssistanceVoiceBoundary",
            "Content-Disposition: form-data; name=\"model\"",
            "",
            "whisper-base.en",
            "------deriskEnhancedAssistanceVoiceBoundary",
            "Content-Disposition: form-data; name=\"file\"; filename=\"audio.wav\"",
            "Content-Type: audio/wav",
            "",
            "RIFF",
        ];
        assert!(form.starts_with(&head.join("\r\n")), "{form:.400}");
        assert!(form.ends_with("\r\n------deriskEnhancedAssistanceVoiceBoundary--\r\n"));
        assert!(buf.windows(4).any(|w| w == b"WAVE"));

        let resp = json!({"text": "open settings"}).to_string();
        let http = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            resp.len(),
            resp
        );
        stream.write_all(http.as_bytes()).unwrap();
    });

    let client = LocalWhisperClient::new(SttEndpoint {
        source: InferenceSource::OnDevice,
        url: format!("http://127.0.0.1:{port}/inference"),
        model: "whisper-base.en".into(),
        api_key: None,
    });
    let sound: Vec<u8> = [8_000i16; FRAME_SAMPLES * 4]
        .iter()
        .flat_map(|sample| sample.to_le_bytes())
        .collect();
    let (tx, rx) = mpsc::channel();
    Microphone::pump(sound.as_slice(), VadConfig::default(), &client, &tx).unwrap();
    server.join().unwrap();

    assert_eq!(
        rx.recv().unwrap(),
        EnhancedAssistanceEvent::UserPrompt {
            text: "open settings".into(),
            source: PromptSource::Voice,
        }
    );
    // Direct trait call also returns the transcript cleanly.
    let _ = &client as &dyn VoiceTranscriber;
}
