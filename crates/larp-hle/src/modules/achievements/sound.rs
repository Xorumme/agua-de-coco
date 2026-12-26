// Adapted from VODKA v0.8.0 / larp-more-better v0.7.0, GPL-3.0-or-later (862f596).
//! The unlock chime: bells made here, note by note, so the package carries no
//! recording. A player who wants another sound puts a 16-bit PCM WAV at
//! `<data>/achievement-sound.wav` (or in the title's own folder there).

use std::f32::consts::TAU;
use std::path::Path;

use super::AchievementTier;

pub const SAMPLE_RATE: u32 = 44_100;
const MAX_OVERRIDE_WAV_BYTES: usize = 4 * 1024 * 1024;
/// The loudest sample at 100%, so the chime sits over the game without clipping.
const PEAK: f32 = 0.62;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChimeKind {
    Standard,
    Rare,
    Final,
}

impl ChimeKind {
    pub const fn for_tier(tier: AchievementTier) -> Self {
        match tier {
            AchievementTier::Platinum => Self::Final,
            _ if tier.is_rare() => Self::Rare,
            _ => Self::Standard,
        }
    }

    /// `(start in seconds, frequency in Hz, strength)` of each bell.
    const fn bells(self) -> &'static [(f32, f32, f32)] {
        match self {
            // A soft open fifth, then two bright bells close together.
            Self::Standard => &[
                (0.00, 440.00, 0.30), (0.00, 659.26, 0.26),
                (0.00, 1108.73, 0.62), (0.13, 1661.22, 1.00),
            ],
            Self::Rare => &[
                (0.00, 440.00, 0.30), (0.00, 659.26, 0.26),
                (0.00, 1108.73, 0.62), (0.12, 1318.51, 0.72), (0.24, 1661.22, 0.84), (0.38, 2217.46, 1.00),
            ],
            Self::Final => &[
                (0.00, 220.00, 0.34), (0.00, 440.00, 0.30), (0.00, 659.26, 0.26),
                (0.00, 880.00, 0.60), (0.12, 1108.73, 0.64), (0.24, 1318.51, 0.70), (0.36, 1661.22, 0.78),
                (0.52, 1760.00, 0.86), (0.72, 2217.46, 1.00), (0.72, 1318.51, 0.55),
            ],
        }
    }

    const fn seconds(self) -> f32 {
        match self {
            Self::Standard => 1.5,
            Self::Rare => 1.9,
            Self::Final => 2.8,
        }
    }
}

/// Builds a complete RIFF/WAVE 44.1 kHz 16-bit mono PCM buffer in memory.
pub fn synthesize_chime_wav(kind: ChimeKind, volume: u8) -> Vec<u8> {
    // A struck bell: overtones off the harmonic series that die faster the
    // higher they are. (ratio, strength, decay per second)
    const PARTIALS: [(f32, f32, f32); 4] =
        [(1.0, 1.0, 3.4), (2.0, 0.34, 5.6), (2.76, 0.20, 9.0), (5.40, 0.07, 18.0)];
    let seconds = kind.seconds();
    let count = (SAMPLE_RATE as f32 * seconds) as usize;
    let mut wave = vec![0.0_f32; count];
    for &(start, frequency, strength) in kind.bells() {
        let first = (start * SAMPLE_RATE as f32) as usize;
        for (i, sample) in wave[first..].iter_mut().enumerate() {
            let t = i as f32 / SAMPLE_RATE as f32;
            // Four milliseconds of attack keep the strike free of clicks.
            let attack = (t / 0.004).min(1.0);
            for (ratio, level, decay) in PARTIALS {
                *sample += (TAU * frequency * ratio * t).sin() * level * strength * attack * (-decay * t).exp();
            }
        }
    }
    let loudest = wave.iter().fold(f32::EPSILON, |peak, s| peak.max(s.abs()));
    let gain = f32::from(volume.min(100)) / 100.0 * PEAK / loudest;
    let fade = 0.08 * SAMPLE_RATE as f32;
    let pcm: Vec<i16> = wave.iter().enumerate()
        .map(|(i, s)| (s * gain * ((count - i) as f32 / fade).min(1.0) * f32::from(i16::MAX)).round() as i16)
        .collect();
    encode_pcm16_wav(&pcm, SAMPLE_RATE, 1)
}

/// Encodes 16-bit PCM samples into a canonical RIFF/WAVE header + data chunk.
pub fn encode_pcm16_wav(samples: &[i16], sample_rate: u32, channels: u16) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36u32.saturating_add(data_bytes);
    let byte_rate = sample_rate.saturating_mul(u32::from(channels) * 2);
    let block_align = channels.saturating_mul(2);

    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM fmt chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // WAVE_FORMAT_PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

/// Validates that `wav` is a self-contained RIFF/WAVE image whose RIFF payload and
/// all chunks (including `fmt ` and `data`) stay strictly within `wav.len()`, so
/// `PlaySoundW(SND_MEMORY)` can never read past the allocation.
pub fn validate_wav_bounds(wav: &[u8]) -> bool {
    if wav.len() < 44 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return false;
    }
    let riff_size = u32::from_le_bytes([wav[4], wav[5], wav[6], wav[7]]) as usize;
    let Some(riff_end) = riff_size.checked_add(8) else {
        return false;
    };
    if riff_end < 12 || riff_end > wav.len() {
        return false;
    }

    let mut found_fmt = false;
    let mut found_data = false;
    let mut pos = 12usize;
    while pos < riff_end {
        let Some(body_start) = pos.checked_add(8) else {
            return false;
        };
        if body_start > riff_end {
            return false;
        }
        let id = &wav[pos..pos + 4];
        let size =
            u32::from_le_bytes([wav[pos + 4], wav[pos + 5], wav[pos + 6], wav[pos + 7]]) as usize;
        let Some(body_end) = body_start.checked_add(size) else {
            return false;
        };
        if body_end > riff_end {
            return false;
        }
        if id == b"fmt " {
            if size < 16 {
                return false;
            }
            found_fmt = true;
        } else if id == b"data" {
            found_data = true;
        }
        let pad = size & 1;
        let Some(next) = body_end.checked_add(pad) else {
            return false;
        };
        pos = if next <= riff_end { next } else { body_end };
    }
    found_fmt && found_data
}

/// Loads an optional user `.wav` override and scales its 16-bit PCM payload by `volume`.
/// Returns `None` if the file is absent, oversized, truncated, or not a valid RIFF/WAVE file.
pub fn load_override_wav(path: &Path, volume: u8) -> Option<Vec<u8>> {
    let meta = std::fs::metadata(path).ok()?;
    if meta.len() == 0 || meta.len() as usize > MAX_OVERRIDE_WAV_BYTES {
        return None;
    }
    let mut bytes = std::fs::read(path).ok()?;
    if bytes.len() > MAX_OVERRIDE_WAV_BYTES || !validate_wav_bounds(&bytes) {
        return None;
    }
    scale_pcm16_wav_in_place(&mut bytes, volume);
    Some(bytes)
}

/// Scales the `data` chunk of an uncompressed 16-bit PCM WAV buffer in place.
fn scale_pcm16_wav_in_place(wav: &mut [u8], volume: u8) {
    if !validate_wav_bounds(wav) {
        return;
    }
    let riff_size = u32::from_le_bytes([wav[4], wav[5], wav[6], wav[7]]) as usize;
    let riff_end = riff_size + 8;
    let scale = f32::from(volume.min(100)) / 100.0;
    let mut is_pcm16 = false;
    let mut pos = 12usize;
    while pos + 8 <= riff_end {
        let id = &wav[pos..pos + 4];
        let size =
            u32::from_le_bytes([wav[pos + 4], wav[pos + 5], wav[pos + 6], wav[pos + 7]]) as usize;
        let body_start = pos + 8;
        let body_end = body_start + size;
        if id == b"fmt " && size >= 16 {
            let fmt = u16::from_le_bytes([wav[body_start], wav[body_start + 1]]);
            let bits = u16::from_le_bytes([wav[body_start + 14], wav[body_start + 15]]);
            is_pcm16 = fmt == 1 && bits == 16;
        } else if id == b"data" && is_pcm16 {
            let mut i = body_start;
            while i + 1 < body_end {
                let sample = i16::from_le_bytes([wav[i], wav[i + 1]]);
                let scaled = (f32::from(sample) * scale)
                    .clamp(f32::from(i16::MIN), f32::from(i16::MAX))
                    .round() as i16;
                let le = scaled.to_le_bytes();
                wav[i] = le[0];
                wav[i + 1] = le[1];
                i += 2;
            }
            return;
        }
        let next = body_end + (size & 1);
        pos = if next <= riff_end { next } else { body_end };
    }
}

/// Plays a synthesized (or overridden) unlock chime asynchronously on Windows.
/// Called on the achievement worker so synthesis and override I/O stay off the game thread.
pub fn play_chime(tier: AchievementTier, volume: u8, override_paths: &[&Path]) {
    if volume == 0 {
        return;
    }
    let wav = override_paths
        .iter()
        .find_map(|p| load_override_wav(p, volume))
        .unwrap_or_else(|| synthesize_chime_wav(ChimeKind::for_tier(tier), volume));
    play_wav_memory(wav);
}

#[cfg(windows)]
fn play_wav_memory(wav: Vec<u8>) {
    use std::sync::Mutex;
    use windows::Win32::Media::Audio::{
        PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT, SND_NOSTOP,
    };
    use windows::core::PCWSTR;

    static PLAYING: Mutex<Vec<u8>> = Mutex::new(Vec::new());

    let mut guard = PLAYING.lock().unwrap_or_else(|e| e.into_inner());
    if !validate_wav_bounds(&wav) {
        return;
    }
    // SAFETY: SND_NOSTOP refuses to interrupt an in-flight chime (including
    // another mod's). Keep the successful allocation alive until WinMM
    // accepts its replacement. Moving a Vec leaves its allocation in place.
    let started = unsafe {
        PlaySoundW(
            PCWSTR(wav.as_ptr().cast()),
            None,
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT | SND_NOSTOP,
        )
    };
    if started.as_bool() {
        *guard = wav;
    }
}

#[cfg(not(windows))]
fn play_wav_memory(_wav: Vec<u8>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesized_standard_and_rare_wav_have_valid_headers_and_volume_scaling() {
        let std_50 = synthesize_chime_wav(ChimeKind::Standard, 50);
        let std_100 = synthesize_chime_wav(ChimeKind::Standard, 100);
        let rare_80 = synthesize_chime_wav(ChimeKind::Rare, 80);
        let muted = synthesize_chime_wav(ChimeKind::Standard, 0);

        for wav in [&std_50, &std_100, &rare_80, &muted] {
            assert!(wav.len() > 44);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert_eq!(&wav[12..16], b"fmt ");
            assert_eq!(&wav[36..40], b"data");
            let sr = u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]);
            assert_eq!(sr, SAMPLE_RATE);
            let data_len = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as usize;
            assert_eq!(data_len + 44, wav.len());
        }
        assert!(rare_80.len() > std_50.len());

        let peak = |wav: &[u8]| -> i32 {
            wav[44..]
                .chunks_exact(2)
                .map(|c| i32::from(i16::from_le_bytes([c[0], c[1]])).abs())
                .max()
                .unwrap_or(0)
        };
        assert_eq!(peak(&muted), 0);
        assert!(peak(&std_50) > 500);
        assert!(peak(&std_100) > peak(&std_50));
        assert!(peak(&rare_80) > 500);
        // Nothing clips, however many bells ring together.
        for kind in [ChimeKind::Standard, ChimeKind::Rare, ChimeKind::Final] {
            let loudest = peak(&synthesize_chime_wav(kind, 100));
            assert!((15_000..=20_400).contains(&loudest), "{kind:?} {loudest}");
        }
    }

    #[test]
    #[ignore = "writes the three chimes to LARP_CHIMES_DIR, to listen to"]
    fn write_the_chimes() {
        let dir = std::path::PathBuf::from(std::env::var_os("LARP_CHIMES_DIR").unwrap());
        for kind in [ChimeKind::Standard, ChimeKind::Rare, ChimeKind::Final] {
            std::fs::write(dir.join(format!("{kind:?}.wav")), synthesize_chime_wav(kind, 100)).unwrap();
        }
    }

    #[test]
    fn override_wav_scales_in_place() {
        let mut wav = encode_pcm16_wav(&[10_000, -10_000, 4_000], SAMPLE_RATE, 1);
        scale_pcm16_wav_in_place(&mut wav, 50);
        let s0 = i16::from_le_bytes([wav[44], wav[45]]);
        let s1 = i16::from_le_bytes([wav[46], wav[47]]);
        let s2 = i16::from_le_bytes([wav[48], wav[49]]);
        assert_eq!((s0, s1, s2), (5_000, -5_000, 2_000));
    }

    #[test]
    fn validate_wav_bounds_rejects_lying_riff_and_data_sizes() {
        let valid = encode_pcm16_wav(&[1_000, -1_000, 2_000, -2_000], SAMPLE_RATE, 1);
        assert!(validate_wav_bounds(&valid));

        // Lying RIFF size past end of buffer.
        let mut bad_riff = valid.clone();
        let inflated = (bad_riff.len() as u32) + 64;
        bad_riff[4..8].copy_from_slice(&inflated.to_le_bytes());
        assert!(!validate_wav_bounds(&bad_riff));

        // Overflowing RIFF size (u32::MAX).
        let mut overflow_riff = valid.clone();
        overflow_riff[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(!validate_wav_bounds(&overflow_riff));

        // Lying data chunk size past end of buffer (even when RIFF size matches len).
        let mut bad_data = valid.clone();
        bad_data[40..44].copy_from_slice(&4096u32.to_le_bytes());
        assert!(!validate_wav_bounds(&bad_data));

        // Truncated file where RIFF & data headers claim more bytes than present.
        let mut truncated = valid.clone();
        truncated.truncate(valid.len() - 2);
        assert!(!validate_wav_bounds(&truncated));

        // Missing data chunk (only JUNK chunk after fmt).
        let mut no_data = valid.clone();
        no_data[36..40].copy_from_slice(b"JUNK");
        assert!(!validate_wav_bounds(&no_data));

        // Valid WAV with an odd-sized JUNK chunk before data.
        let mut with_junk = Vec::new();
        with_junk.extend_from_slice(b"RIFF");
        with_junk.extend_from_slice(&0u32.to_le_bytes()); // patched below
        with_junk.extend_from_slice(b"WAVE");
        with_junk.extend_from_slice(&valid[12..36]); // fmt chunk (24 bytes)
        with_junk.extend_from_slice(b"JUNK");
        with_junk.extend_from_slice(&3u32.to_le_bytes());
        with_junk.extend_from_slice(&[1, 2, 3, 0]); // 3-byte odd payload + 1 pad byte
        with_junk.extend_from_slice(&valid[36..]); // data chunk
        let riff_sz = (with_junk.len() - 8) as u32;
        with_junk[4..8].copy_from_slice(&riff_sz.to_le_bytes());
        assert!(validate_wav_bounds(&with_junk));

        // Verify load_override_wav rejects bad WAV on disk and accepts valid WAV.
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("larp-wav-bounds-{nonce}"));
        std::fs::create_dir_all(&dir).unwrap();
        let bad_path = dir.join("bad.wav");
        let good_path = dir.join("good.wav");
        std::fs::write(&bad_path, &bad_data).unwrap();
        std::fs::write(&good_path, &with_junk).unwrap();
        assert!(load_override_wav(&bad_path, 50).is_none());
        assert!(load_override_wav(&good_path, 50).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
