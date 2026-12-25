//! Energy-based voice activity detection (VAD) and minimal 16 kHz mono
//! PCM16 RIFF/WAVE encoding for fully-local Whisper transcription.

use derisk_nearest::Nearest;

/// Standard sample rate for local Whisper models (16 kHz mono).
pub const SAMPLE_RATE: u32 = 16_000;
/// Number of PCM16 samples in one 20 ms frame at 16 kHz.
pub const FRAME_SAMPLES: usize = 320;

/// Tunable thresholds for energy-based utterance segmentation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VadConfig {
    /// Normalized RMS energy threshold in `0.0..=1.0` to count a frame as speech.
    pub energy_threshold: f32,
    /// Consecutive speech frames required to open an utterance.
    pub speech_frames: usize,
    /// Frames kept from before the speech, which a soft first sound is in.
    pub lead_frames: usize,
    /// Consecutive silent frames required to close and emit an utterance.
    /// Longer than the pause for breath within a sentence.
    pub silence_frames: usize,
    /// Maximum frames per utterance before forcing a flush.
    pub max_frames: usize,
}

impl Default for VadConfig {
    fn default() -> Self {
        Self {
            energy_threshold: 0.02,
            speech_frames: 3,
            lead_frames: 15,
            silence_frames: 45,
            max_frames: 750,
        }
    }
}

/// Computes normalized root-mean-square amplitude in `0.0..=1.0` for PCM16 audio.
#[must_use]
pub fn frame_rms(samples: &[i16]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum_sq: f64 = samples
        .iter()
        .map(|&s| {
            let norm = f64::from(s) / f64::from(i16::MAX);
            norm * norm
        })
        .sum();
    let count: f64 = samples.len().nearest();
    (sum_sq / count).sqrt().nearest()
}

/// Splits a stream of PCM16 frames into speech utterances.
#[derive(Clone, Debug)]
pub struct VadSegmenter {
    config: VadConfig,
    in_speech: bool,
    speech_run: usize,
    silence_run: usize,
    buffer: Vec<i16>,
}

impl VadSegmenter {
    /// Creates a new segmenter with `config`.
    #[must_use]
    pub fn new(config: VadConfig) -> Self {
        Self {
            config,
            in_speech: false,
            speech_run: 0,
            silence_run: 0,
            buffer: Vec::new(),
        }
    }

    /// Feeds one PCM16 frame and returns a completed utterance when speech ends.
    pub fn push_frame(&mut self, frame: &[i16]) -> Option<Vec<i16>> {
        let loud = frame_rms(frame) >= self.config.energy_threshold;
        self.speech_run = if loud { self.speech_run + 1 } else { 0 };
        self.silence_run = if loud { 0 } else { self.silence_run + 1 };
        self.buffer.extend_from_slice(frame);
        if !self.in_speech {
            self.in_speech = self.speech_run >= self.config.speech_frames;
            let kept = (self.config.lead_frames + self.speech_run) * FRAME_SAMPLES;
            self.buffer.drain(..self.buffer.len().saturating_sub(kept));
            return None;
        }
        let full = self.buffer.len() >= self.config.max_frames * FRAME_SAMPLES;
        if full || self.silence_run >= self.config.silence_frames {
            return self.take_utterance();
        }
        None
    }

    /// What was said so far of an utterance that goes on.
    #[must_use]
    pub fn so_far(&self) -> &[i16] {
        if self.in_speech { &self.buffer } else { &[] }
    }

    /// Flushes any active speech utterance at stream end.
    pub fn flush(&mut self) -> Option<Vec<i16>> {
        if self.in_speech {
            self.take_utterance()
        } else {
            self.reset();
            None
        }
    }

    fn take_utterance(&mut self) -> Option<Vec<i16>> {
        let out = std::mem::take(&mut self.buffer);
        self.reset();
        (!out.is_empty()).then_some(out)
    }

    fn reset(&mut self) {
        self.in_speech = false;
        self.speech_run = 0;
        self.silence_run = 0;
        self.buffer.clear();
    }
}

/// Encodes mono 16-bit signed PCM samples into a RIFF/WAVE byte buffer.
#[must_use]
pub fn encode_wav_pcm16(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let data_bytes = u32::try_from(samples.len() * 2).unwrap_or(u32::MAX);
    let riff_size = 36u32.saturating_add(data_bytes);
    let byte_rate = sample_rate.saturating_mul(2);
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &sample in samples {
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}
