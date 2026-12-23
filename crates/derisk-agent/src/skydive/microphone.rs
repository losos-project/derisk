//! The microphone while the person has it on: `pw-record`, cut into
//! utterances and transcribed on this computer.

use std::{
    io::Read,
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

use derisk_skydive::PromptSource;

use crate::skydive::{
    events::SkydiveEvent,
    local::LocalHttp,
    vad::{FRAME_SAMPLES, VadConfig, VadSegmenter},
    voice::{LocalWhisperClient, SttConfig, VoiceTranscriber, resolve_stt_endpoint},
};

/// The microphone behind the pill's button. What is said into it comes out
/// as [`SkydiveEvent::UserPrompt`].
pub struct Microphone {
    events: mpsc::Sender<SkydiveEvent>,
    recorder: Option<Recorder>,
}

/// A running `pw-record`, ended when this is dropped.
struct Recorder {
    child: Child,
    wanted: Arc<AtomicBool>,
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.wanted.store(false, Ordering::SeqCst);
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Microphone {
    /// A microphone that is off.
    #[must_use]
    pub fn new(events: mpsc::Sender<SkydiveEvent>) -> Self {
        Self {
            events,
            recorder: None,
        }
    }

    /// Turns it on or off. What was being said when it is turned off still
    /// counts.
    pub fn listen(&mut self, on: bool) {
        self.recorder = None;
        if on {
            match self.record() {
                Ok(recorder) => self.recorder = Some(recorder),
                Err(message) => {
                    let _ = self.events.send(SkydiveEvent::MicrophoneFailed { message });
                }
            }
        }
    }

    fn record(&self) -> Result<Recorder, String> {
        let mut child = Command::new("pw-record")
            .args(["--format=s16", "--rate=16000", "--channels=1", "-"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("The microphone needs pw-record: {e}"))?;
        let sound = child.stdout.take().ok_or("pw-record says nothing")?;
        let wanted = Arc::new(AtomicBool::new(true));
        let (events, still) = (self.events.clone(), Arc::clone(&wanted));
        std::thread::spawn(move || {
            let heard = Self::transcribe(sound, &events);
            let message = match heard {
                Err(message) => message,
                Ok(()) if still.load(Ordering::SeqCst) => {
                    "The microphone stopped working".to_owned()
                }
                Ok(()) => return,
            };
            let _ = events.send(SkydiveEvent::MicrophoneFailed { message });
        });
        Ok(Recorder { child, wanted })
    }

    fn transcribe(sound: impl Read, events: &mpsc::Sender<SkydiveEvent>) -> Result<(), String> {
        let endpoint = resolve_stt_endpoint(&SttConfig::from_env(), LocalHttp::answers)?;
        let whisper = LocalWhisperClient::new(endpoint);
        Self::pump(sound, VadConfig::default(), &whisper, events)
    }

    /// Cuts `sound`, 16 kHz mono PCM16, into utterances until it ends, and
    /// sends what `stt` makes of each.
    pub fn pump(
        mut sound: impl Read,
        config: VadConfig,
        stt: &impl VoiceTranscriber,
        events: &mpsc::Sender<SkydiveEvent>,
    ) -> Result<(), String> {
        let mut vad = VadSegmenter::new(config);
        let mut raw = [0u8; FRAME_SAMPLES * 2];
        let mut more = true;
        while more {
            more = sound.read_exact(&mut raw).is_ok();
            let utterance = if more {
                let (samples, _) = raw.as_chunks::<2>();
                let frame: Vec<i16> = samples.iter().map(|&b| i16::from_le_bytes(b)).collect();
                vad.push_frame(&frame)
            } else {
                vad.flush()
            };
            let Some(utterance) = utterance else {
                continue;
            };
            let text = stt.transcribe_pcm16(&utterance)?;
            if !text.is_empty() {
                let source = PromptSource::Voice;
                let _ = events.send(SkydiveEvent::UserPrompt { text, source });
            }
        }
        Ok(())
    }
}
