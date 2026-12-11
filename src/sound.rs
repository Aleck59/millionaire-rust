use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundCue {
    Start,
    Lock,
    Correct,
    Wrong,
    Lifeline,
    Victory,
}

#[cfg(windows)]
#[link(name = "winmm")]
extern "system" {
    fn PlaySoundW(psz_sound: *const u8, hmod: isize, fdw_sound: u32) -> i32;
}

#[cfg(windows)]
const SND_ASYNC: u32 = 0x0001;
#[cfg(windows)]
const SND_NODEFAULT: u32 = 0x0002;
#[cfg(windows)]
const SND_MEMORY: u32 = 0x0004;

/// Holds pre-synthesized in-memory WAV buffers so async Windows PlaySoundW
/// pointers remain valid for the entire lifetime of the application.
pub struct SoundEngine {
    pub enabled: bool,
    start_wav: Vec<u8>,
    lock_wav: Vec<u8>,
    correct_wav: Vec<u8>,
    wrong_wav: Vec<u8>,
    lifeline_wav: Vec<u8>,
    victory_wav: Vec<u8>,
}

impl SoundEngine {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            start_wav: synth_sequence(&[(261.63, 110), (329.63, 110), (392.00, 120), (523.25, 240)], 0.22),
            lock_wav: synth_sequence(&[(220.00, 90), (293.66, 160)], 0.20),
            correct_wav: synth_sequence(&[(523.25, 95), (659.25, 95), (783.99, 110), (1046.50, 230)], 0.22),
            wrong_wav: synth_sequence(&[(311.13, 160), (261.63, 170), (196.00, 320)], 0.24),
            lifeline_wav: synth_sequence(&[(392.00, 75), (493.88, 75), (587.33, 85), (783.99, 170)], 0.18),
            victory_wav: synth_sequence(
                &[(523.25, 110), (659.25, 110), (783.99, 110), (987.77, 130), (1046.50, 380)],
                0.24,
            ),
        }
    }

    pub fn play(&self, cue: SoundCue) {
        if !self.enabled {
            return;
        }
        #[cfg(windows)]
        {
            let buf = match cue {
                SoundCue::Start => &self.start_wav,
                SoundCue::Lock => &self.lock_wav,
                SoundCue::Correct => &self.correct_wav,
                SoundCue::Wrong => &self.wrong_wav,
                SoundCue::Lifeline => &self.lifeline_wav,
                SoundCue::Victory => &self.victory_wav,
            };
            unsafe {
                PlaySoundW(buf.as_ptr(), 0, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
            }
        }
        #[cfg(not(windows))]
        {
            let _ = cue;
        }
    }
}

/// Generates a valid 16-bit mono 44.1 kHz PCM WAV buffer from a sequence of (frequency_hz, duration_ms).
fn synth_sequence(notes: &[(f32, u32)], volume: f32) -> Vec<u8> {
    const SAMPLE_RATE: u32 = 44_100;
    let total_samples: usize = notes
        .iter()
        .map(|&(_, ms)| (SAMPLE_RATE as usize * ms as usize) / 1000)
        .sum();
    let data_bytes = (total_samples * 2) as u32;

    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    // RIFF header
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    // fmt chunk
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    wav.extend_from_slice(&1u16.to_le_bytes());  // PCM format
    wav.extend_from_slice(&1u16.to_le_bytes());  // Mono
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // Byte rate
    wav.extend_from_slice(&2u16.to_le_bytes());  // Block align
    wav.extend_from_slice(&16u16.to_le_bytes()); // Bits per sample
    // data chunk
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());

    for &(freq, ms) in notes {
        let count = (SAMPLE_RATE as usize * ms as usize) / 1000;
        let attack = (count / 12).max(1) as f32;
        let release = (count / 4).max(1) as f32;

        for i in 0..count {
            let t = i as f32 / SAMPLE_RATE as f32;
            let env = if (i as f32) < attack {
                i as f32 / attack
            } else if i > count.saturating_sub(release as usize) {
                (count - i) as f32 / release
            } else {
                1.0
            };

            // Warm tone: fundamental + subtle 2nd harmonic
            let wave = (TAU * freq * t).sin() * 0.78 + (TAU * freq * 2.0 * t).sin() * 0.22;
            let sample = (wave * env * volume * i16::MAX as f32) as i16;
            wav.extend_from_slice(&sample.to_le_bytes());
        }
    }

    wav
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_is_valid() {
        let wav = synth_sequence(&[(440.0, 100)], 0.2);
        assert!(wav.len() > 44);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
    }
}
