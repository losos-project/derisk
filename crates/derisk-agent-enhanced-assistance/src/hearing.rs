//! Writing down what is said while it is being said.

use derisk_words::t;
use std::{
    io::Read,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

use derisk_enhanced_assistance::PromptSource;

use crate::{
    events::EnhancedAssistanceEvent,
    vad::{FRAME_SAMPLES, VadConfig, VadSegmenter},
    voice::VoiceTranscriber,
};

/// Something to write down.
enum Sound {
    /// What was said so far of what is still being said.
    SoFar(Vec<i16>),
    /// All of it.
    Whole(Vec<i16>),
}

/// Listens on one thread and writes down on another, so that a slow
/// recognizer never makes it miss a word.
pub(super) struct Hearing<'a, T> {
    pub(super) stt: &'a T,
    pub(super) events: &'a mpsc::Sender<EnhancedAssistanceEvent>,
    /// Whether the recognizer is at work.
    pub(super) busy: AtomicBool,
}

impl<T: VoiceTranscriber + Sync> Hearing<'_, T> {
    /// How much more has to be said before it is written down again: 0.6 s.
    const MORE: usize = 30 * FRAME_SAMPLES;

    /// Hears `sound`, 16 kHz mono PCM16, to its end.
    pub(super) fn follow(&self, sound: impl Read, config: VadConfig) -> Result<(), String> {
        let (say, said) = mpsc::channel();
        std::thread::scope(|scope| {
            let writer = scope.spawn(|| self.write_down(said));
            self.listen(sound, config, &say);
            drop(say);
            let ended = writer.join();
            ended.unwrap_or_else(|_| Err(t!("Speech recognition broke").to_owned()))
        })
    }

    fn listen(&self, mut sound: impl Read, config: VadConfig, say: &mpsc::Sender<Sound>) {
        let mut vad = VadSegmenter::new(config);
        let mut raw = [0u8; FRAME_SAMPLES * 2];
        let mut heard = 0;
        while sound.read_exact(&mut raw).is_ok() {
            let (samples, _) = raw.as_chunks::<2>();
            let frame: Vec<i16> = samples.iter().map(|&b| i16::from_le_bytes(b)).collect();
            let sound = if let Some(utterance) = vad.push_frame(&frame) {
                heard = 0;
                Sound::Whole(utterance)
            } else {
                let so_far = vad.so_far();
                if so_far.len() < heard + Self::MORE || self.busy.swap(true, Ordering::SeqCst) {
                    continue;
                }
                heard = so_far.len();
                Sound::SoFar(so_far.to_vec())
            };
            if say.send(sound).is_err() {
                return;
            }
        }
        if let Some(utterance) = vad.flush() {
            let _ = say.send(Sound::Whole(utterance));
        }
    }

    fn write_down(&self, said: mpsc::Receiver<Sound>) -> Result<(), String> {
        for sound in said {
            let (samples, whole) = match sound {
                Sound::SoFar(samples) => (samples, false),
                Sound::Whole(samples) => (samples, true),
            };
            self.busy.store(true, Ordering::SeqCst);
            let text = self.stt.transcribe_pcm16(&samples)?;
            self.busy.store(false, Ordering::SeqCst);
            if text.is_empty() {
                continue;
            }
            let _ = self.events.send(if whole {
                let source = PromptSource::Voice;
                EnhancedAssistanceEvent::UserPrompt { text, source }
            } else {
                EnhancedAssistanceEvent::Hearing { text }
            });
        }
        Ok(())
    }
}
