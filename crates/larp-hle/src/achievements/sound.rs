//! The achievement sounds and their async Win32 playback.
//!
//! An electric piano for the common ones and a guitar for the rare, both ours, made by
//! `tools/achievement-sound/make.py`. `<data>/achievement-sound.wav` (or the one in
//! `<data>/<title_id>/`) takes the place of both.

use std::path::Path;

use larp_ingame_ui::achievements::AchievementTier;

const MAX_OVERRIDE_WAV_BYTES: usize = 4 * 1024 * 1024;
static UNLOCK: &[u8] = include_bytes!("unlock.wav");
static UNLOCK_RARE: &[u8] = include_bytes!("unlock-rare.wav");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChimeKind {
    Standard,
    Rare,
}

impl ChimeKind {
    pub const fn for_tier(tier: AchievementTier) -> Self {
        if tier.is_rare() {
            Self::Rare
        } else {
            Self::Standard
        }
    }
}

/// The sound of `kind` at `volume`, 0 to 100.
pub fn chime_wav(kind: ChimeKind, volume: u8) -> Vec<u8> {
    let mut wav = match kind {
        ChimeKind::Standard => UNLOCK,
        ChimeKind::Rare => UNLOCK_RARE,
    }
    .to_vec();
    scale_pcm16_wav_in_place(&mut wav, volume);
    wav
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

/// Plays the unlock chime asynchronously on Windows.
/// Never blocks the caller and safely stops any previous in-flight buffer before swapping.
pub fn play_chime(tier: AchievementTier, volume: u8, override_paths: &[&Path]) {
    if volume == 0 {
        return;
    }
    let wav = override_paths
        .iter()
        .find_map(|p| load_override_wav(p, volume))
        .unwrap_or_else(|| chime_wav(ChimeKind::for_tier(tier), volume));
    play_wav_memory(wav);
}

#[cfg(windows)]
fn play_wav_memory(wav: Vec<u8>) {
    use std::sync::Mutex;
    use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FLAGS, SND_MEMORY, SND_NODEFAULT};
    use windows::core::PCWSTR;

    static PLAYING: Mutex<Vec<u8>> = Mutex::new(Vec::new());

    let mut guard = PLAYING.lock().unwrap_or_else(|e| e.into_inner());
    // SAFETY: Passing NULL stops any previous async playback before freeing the old buffer.
    unsafe {
        let _ = PlaySoundW(PCWSTR::null(), None, SND_FLAGS(0));
    }
    *guard = wav;
    if !validate_wav_bounds(&guard) {
        return;
    }
    let ptr = guard.as_ptr().cast::<u16>();
    // SAFETY: `guard` stays stored in the static `PLAYING` buffer until the next
    // call stops playback first; `SND_MEMORY` tells WinMM `pszSound` points to a WAV image.
    unsafe {
        let _ = PlaySoundW(
            PCWSTR(ptr),
            None,
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

#[cfg(not(windows))]
fn play_wav_memory(_wav: Vec<u8>) {}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_RATE: u32 = 44_100;

    /// Encodes 16-bit PCM samples into a canonical RIFF/WAVE header + data chunk.
    fn encode_pcm16_wav(samples: &[i16], sample_rate: u32, channels: u16) -> Vec<u8> {
        let data = (samples.len() * 2) as u32;
        let align = channels * 2;
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + data).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&sample_rate.to_le_bytes());
        out.extend_from_slice(&(sample_rate * u32::from(align)).to_le_bytes());
        out.extend_from_slice(&align.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data.to_le_bytes());
        for s in samples {
            out.extend_from_slice(&s.to_le_bytes());
        }
        out
    }

    #[test]
    fn both_sounds_are_whole_stereo_files_that_follow_the_volume() {
        let peak = |wav: &[u8]| {
            wav[44..].chunks_exact(2).map(|c| i32::from(i16::from_le_bytes([c[0], c[1]])).abs()).max().unwrap()
        };
        for kind in [ChimeKind::Standard, ChimeKind::Rare] {
            let full = chime_wav(kind, 100);
            assert!(validate_wav_bounds(&full));
            assert_eq!(&full[36..40], b"data");
            assert_eq!(u16::from_le_bytes([full[22], full[23]]), 2);
            assert_eq!(u32::from_le_bytes([full[24], full[25], full[26], full[27]]), SAMPLE_RATE);
            assert!((12_000..31_000).contains(&peak(&full)), "{kind:?} is heard and never clips");
            assert!((peak(&chime_wav(kind, 50)) - peak(&full) / 2).abs() <= 1);
            assert_eq!(peak(&chime_wav(kind, 0)), 0);
        }
        assert!(chime_wav(ChimeKind::Rare, 100).len() > chime_wav(ChimeKind::Standard, 100).len());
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
