//! On-demand PipeWire `pw-record` capture feeding VAD and local Whisper STT.

use std::{
    io::Read as _,
    process::{Child, Command, Stdio},
    sync::mpsc,
};

use derisk_skydive::PromptSource;

use crate::skydive::{
    events::SkydiveEvent,
    vad::{FRAME_SAMPLES, VadConfig, VadSegmenter},
    voice::VoiceTranscriber,
};

/// Captures 16 kHz mono PCM16 audio via PipeWire's `pw-record` on demand.
pub struct PipeWireCapture {
    child: Child,
}

impl PipeWireCapture {
    /// Spawns `pw-record --format=s16 --rate=16000 --channels=1 -`.
    pub fn start() -> Result<Self, String> {
        let child = Command::new("pw-record")
            .args(["--format=s16", "--rate=16000", "--channels=1", "-"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("spawning pw-record: {e}"))?;
        Ok(Self { child })
    }

    /// Reads frames through `VadSegmenter`, transcribes utterances via `stt`,
    /// and forwards non-empty transcripts as `SkydiveEvent::UserPrompt`.
    pub fn pump_events<T: VoiceTranscriber>(
        mut self,
        vad_cfg: VadConfig,
        stt: &T,
        tx: &mpsc::Sender<SkydiveEvent>,
    ) -> Result<(), String> {
        let Some(mut stdout) = self.child.stdout.take() else {
            return Err("pw-record stdout unavailable".into());
        };
        let mut vad = VadSegmenter::new(vad_cfg);
        let mut raw = [0u8; FRAME_SAMPLES * 2];
        while stdout.read_exact(&mut raw).is_ok() {
            let frame: Vec<i16> = raw
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&b| i16::from_le_bytes(b))
                .collect();
            if let Some(utterance) = vad.push_frame(&frame) {
                emit_transcript(&utterance, stt, tx)?;
            }
        }
        if let Some(utterance) = vad.flush() {
            emit_transcript(&utterance, stt, tx)?;
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        Ok(())
    }
}

/// Transcribes `utterance` and forwards non-empty text as a Voice prompt event.
pub fn emit_transcript<T: VoiceTranscriber>(
    utterance: &[i16],
    stt: &T,
    tx: &mpsc::Sender<SkydiveEvent>,
) -> Result<(), String> {
    let text = stt.transcribe_pcm16(utterance)?;
    if !text.is_empty() {
        let _ = tx.send(SkydiveEvent::UserPrompt {
            text,
            source: PromptSource::Voice,
        });
    }
    Ok(())
}
