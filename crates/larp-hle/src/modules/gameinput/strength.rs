//! How strong a PlayStation pad vibrates (F10's DualSense Vibration Strength,
//! `controls.ds_vibration`, `LARP_DS_VIBRATION` in percent): the haptic sounds
//! and the title's motor effects alike, over USB and Bluetooth. 100 is the
//! title's own level, 0 is off, and above 100 weak effects get stronger while
//! full stays full.
//!
//! Ported from VODKA (`gameinput/haptics/usb.rs`, GPL-3.0-or-later).

use std::sync::atomic::{AtomicU32, Ordering};

/// Louder than this the levels made stronger bend.
const KNEE: f32 = 0.5;
/// What of the way to a new strength a sample goes (10 ms), and what of a peak
/// is kept to the next one (100 ms).
const GLIDE: f32 = 1.0 / 480.0;
const HOLD: f32 = 1.0 - 1.0 / 4800.0;
/// The strongest, in percent.
const MOST: f32 = 1000.0;

static NOW: AtomicU32 = AtomicU32::new(1.0f32.to_bits());

/// The strength now: 1 for the title's own.
pub(super) fn now() -> f32 {
    f32::from_bits(NOW.load(Ordering::Relaxed))
}

fn from_percent(raw: Option<&str>) -> f32 {
    let percent = raw.and_then(|v| v.trim().trim_end_matches('%').parse::<f32>().ok()).filter(|v| v.is_finite());
    percent.map_or(1.0, |v| v.clamp(0.0, MOST) / 100.0)
}

/// Sets the strength from a percentage; the title's own for none or for
/// anything that is not a number.
pub(crate) fn set(raw: Option<&str>) {
    NOW.store(from_percent(raw).to_bits(), Ordering::Relaxed);
}

/// The level `x` (0 to 1) made `strength` times stronger: exact up to
/// [`KNEE`], bent from there so that full stays full and what was apart stays
/// apart. At 1 and below it is `x * strength`.
fn level(x: f32, strength: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if strength <= 1.0 || x * strength <= KNEE {
        return x * strength.max(0.0);
    }
    let from = KNEE / strength;
    let part = (x - from) / (1.0 - from);
    let slope = (strength - KNEE) / (1.0 - KNEE);
    KNEE + (1.0 - KNEE) * slope * part / (1.0 + (slope - 1.0) * part)
}

/// The motors' speeds as strong as the setting says.
pub(super) fn motors((low, high): (u16, u16), strength: f32) -> (u16, u16) {
    if strength == 1.0 {
        return (low, high);
    }
    let one = |speed: u16| (level(f32::from(speed) / 65535.0, strength) * 65535.0).round() as u16;
    (one(low), one(high))
}

/// Makes the haptics stronger or weaker by turning each channel up or down as
/// a whole, by how loud it has just been: the waves keep their shape, where
/// cutting off their tops would distort them.
pub(super) struct Strength {
    now: f32,
    peak: [f32; 2],
}

impl Strength {
    pub(super) fn new(strength: f32) -> Self {
        Self { now: strength, peak: [0.0; 2] }
    }

    /// The next frame, towards `strength` without a step.
    pub(super) fn push(&mut self, frame: [f32; 2], strength: f32) -> [f32; 2] {
        self.now += (strength - self.now) * GLIDE;
        if (strength - self.now).abs() < 1e-4 {
            self.now = strength;
        }
        let mut out = frame;
        for (x, peak) in out.iter_mut().zip(&mut self.peak) {
            *peak = x.abs().max(*peak * HOLD);
            // Past full is brought down to full here too, not cut off later.
            if self.now != 1.0 || *peak > 1.0 {
                *x *= if *peak > 1e-9 { level(*peak, self.now) / *peak } else { self.now };
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEPS: [f32; 14] = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 3.25, 5.5, 7.75, 10.0];

    #[test]
    fn a_percentage_is_read_and_anything_else_is_the_titles_own() {
        for (raw, want) in [("0", 0.0), ("50", 0.5), (" 100% ", 1.0), ("325", 3.25), ("5000", 10.0), ("-3", 0.0)] {
            assert_eq!(from_percent(Some(raw)), want, "{raw}");
        }
        for raw in [None, Some(""), Some("default"), Some("NaN"), Some("inf")] {
            assert_eq!(from_percent(raw), 1.0, "{raw:?}");
        }
    }

    #[test]
    fn off_is_silent_and_the_titles_own_changes_nothing_at_all() {
        let mut off = Strength::new(0.0);
        assert_eq!((motors((65535, 300), 0.0), off.push([1.0, -0.5], 0.0)), ((0, 0), [0.0, 0.0]));
        let mut s = Strength::new(1.0);
        for i in 0..5000 {
            let x = (i as f32 * 0.031).sin() * if i % 700 < 300 { 1.0 } else { 0.02 };
            assert_eq!(s.push([x, -x], 1.0), [x, -x]);
        }
        for speeds in [(0, 0), (1, 65535), (12345, 300)] {
            assert_eq!(motors(speeds, 1.0), speeds);
        }
    }

    #[test]
    fn levels_rise_with_the_step_and_never_pass_full() {
        for pair in STEPS.windows(2) {
            for i in 1..=100 {
                let x = i as f32 / 100.0;
                let (weaker, stronger) = (level(x, pair[0]), level(x, pair[1]));
                assert!(stronger <= 1.0 && stronger >= weaker - 1e-6, "{x} at {pair:?}: {weaker} {stronger}");
                assert!(level(x, pair[1]) > level(x - 0.01, pair[1]), "{x} at {}", pair[1]);
            }
        }
        // Weak effects are exactly that much stronger, full stays full.
        assert!((level(0.1, 2.5) - 0.25).abs() < 1e-6 && (level(1.0, 2.5) - 1.0).abs() < 1e-6);
        assert!((level(1.0, 0.25) - 0.25).abs() < 1e-6);
        // No step where the bend begins or the strength passes 100%.
        assert!((level(0.2501, 2.0) - level(0.2499, 2.0)).abs() < 1e-3);
        assert!((level(0.9, 1.0001) - 0.9).abs() < 1e-3);
        assert_eq!(motors((0, 65535), 2.5), (0, 65535));
        assert_eq!(motors((20000, 65535), 0.5), (10000, 32768));
        assert!(motors((20000, 0), 2.0).0 > 30000);
    }

    /// How much of a steady tone of `x` at `strength` is not that tone.
    fn distortion(x: f64, strength: f32) -> (f64, f64) {
        let mut s = Strength::new(strength);
        let w = 2.0 * std::f64::consts::PI * 150.0 / 48_000.0;
        let out: Vec<f64> =
            (0..48_000).map(|i| f64::from(s.push([(x * (w * i as f64).sin()) as f32; 2], strength)[0])).collect();
        assert!(out.iter().all(|y| y.abs() <= 1.0));
        let tail = &out[24_000..];
        let n = tail.len() as f64;
        let part = |f: fn(f64) -> f64| {
            tail.iter().enumerate().map(|(i, y)| y * f(w * (i + 24_000) as f64)).sum::<f64>() * 2.0 / n
        };
        let tone = part(f64::sin).hypot(part(f64::cos));
        let all = tail.iter().map(|y| y * y).sum::<f64>() / n;
        (tone, ((all - tone * tone / 2.0).max(0.0) / all).sqrt())
    }

    #[test]
    fn strong_effects_are_limited_without_distortion() {
        for (x, strength) in [(1.0, 10.0), (0.3, 10.0), (0.1, 10.0), (1.0, 5.5), (0.3, 5.5), (0.6, 3.25), (0.9, 1.25)] {
            let (tone, rest) = distortion(x, strength);
            assert!(tone >= x * 0.98 && rest < 0.02, "{x} at {strength}: {tone:.3}, {:.2}% of it off", rest * 100.0);
        }
    }

    #[test]
    fn what_is_past_full_is_turned_down_and_not_cut_off() {
        for strength in [1.0, 4.0] {
            let mut s = Strength::new(strength);
            let w = std::f32::consts::TAU * 150.0 / 48_000.0;
            let out: Vec<f32> = (0..48_000).map(|i| s.push([2.5 * (w * i as f32).sin(); 2], strength)[0]).collect();
            assert!(out.iter().all(|y| y.abs() <= 1.0 + 1e-6));
            // A sine at full, its tops whole: its mean square is a half.
            let tail = &out[24_000..];
            let power = tail.iter().map(|y| y * y).sum::<f32>() / tail.len() as f32;
            assert!((power - 0.5).abs() < 0.02, "{power} at {strength}");
        }
    }

    #[test]
    fn a_new_strength_comes_without_a_click() {
        let mut s = Strength::new(0.25);
        let (mut last, mut most) = (0.0f32, 0f32);
        for i in 0..20_000 {
            let strength = if (5000..12_000).contains(&i) { 2.5 } else { 0.25 };
            let y = s.push([0.4; 2], strength)[0];
            if i > 0 {
                most = most.max((y - last).abs());
            }
            last = y;
        }
        assert!(most < 0.003, "{most}");
        assert!((last - 0.1).abs() < 1e-4, "{last}");
    }
}
