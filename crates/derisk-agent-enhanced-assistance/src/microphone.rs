//! The microphone while the person has it on: `pw-record`, cut into
//! utterances and transcribed on this computer.

use derisk_words::t;
use std::{
    io::Read,
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

use crate::{
    events::EnhancedAssistanceEvent,
    hearing::Hearing,
    local::LocalHttp,
    vad::VadConfig,
    voice::{LocalWhisperClient, SttConfig, VoiceTranscriber, resolve_stt_endpoint},
};

/// The microphone behind the pill's button. What is said into it comes out
/// as [`EnhancedAssistanceEvent::UserPrompt`].
pub struct Microphone {
    events: mpsc::Sender<EnhancedAssistanceEvent>,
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
    pub fn new(events: mpsc::Sender<EnhancedAssistanceEvent>) -> Self {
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
                    let _ = self
                        .events
                        .send(EnhancedAssistanceEvent::MicrophoneFailed { message });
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
            .map_err(|e| t!("The microphone needs pw-record: %{error}", error = e))?;
        let sound = child.stdout.take().ok_or(t!("pw-record says nothing"))?;
        let wanted = Arc::new(AtomicBool::new(true));
        let (events, still) = (self.events.clone(), Arc::clone(&wanted));
        std::thread::spawn(move || {
            let heard = Self::transcribe(sound, &events);
            let message = match heard {
                Err(message) => message,
                Ok(()) if still.load(Ordering::SeqCst) => {
                    t!("The microphone stopped working").to_owned()
                }
                Ok(()) => return,
            };
            let _ = events.send(EnhancedAssistanceEvent::MicrophoneFailed { message });
        });
        Ok(Recorder { child, wanted })
    }

    fn transcribe(
        sound: impl Read,
        events: &mpsc::Sender<EnhancedAssistanceEvent>,
    ) -> Result<(), String> {
        let endpoint = resolve_stt_endpoint(&SttConfig::from_env(), LocalHttp::answers)?;
        let whisper = LocalWhisperClient::new(endpoint);
        Self::pump(sound, VadConfig::default(), &whisper, events)
    }

    /// Cuts `sound`, 16 kHz mono PCM16, into utterances until it ends, and
    /// sends what `stt` makes of each, also while it is being said.
    ///
    /// # Errors
    /// When `stt` fails.
    pub fn pump(
        sound: impl Read,
        config: VadConfig,
        stt: &(impl VoiceTranscriber + Sync),
        events: &mpsc::Sender<EnhancedAssistanceEvent>,
    ) -> Result<(), String> {
        let hearing = Hearing {
            stt,
            events,
            busy: AtomicBool::new(false),
        };
        hearing.follow(sound, config)
    }
}
