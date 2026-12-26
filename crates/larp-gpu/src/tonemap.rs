//! Own tone mapping: which curve runs on the finished picture, and its ceiling.
//!
//! The curve itself lives in `planes.rs` (`correct_scene`), where the picture
//! arrives in PQ and `pq_to_nits` turns it into nits: a curve applied there
//! works on real light levels, so its ceiling means something.
//!
//! Without a curve an HDR present shows the title's picture as it comes, so
//! anything brighter than the panel goes to flat white. Both curves here keep
//! black at black (their first term is linear near zero) and roll the
//! highlights instead of clipping them.

use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};

/// No curve: the title's picture is shown as it comes.
pub const OFF: u8 = 0;
/// Narkowicz's ACES fit: firm contrast, rich colour.
pub const ACES: u8 = 1;
/// Extended Reinhard: neutral, never clips, flatter.
pub const REINHARD: u8 = 2;

static MODE: AtomicU8 = AtomicU8::new(OFF);
/// The curve's ceiling in nits, as bits: 950 suits a 950-nit panel.
static PEAK: AtomicU32 = AtomicU32::new(950.0f32.to_bits());

/// 0 off, 1 ACES, 2 Reinhard.
pub fn ask(mode: u8) {
    MODE.store(mode.min(REINHARD), Ordering::Relaxed);
}

pub fn mode() -> u8 {
    MODE.load(Ordering::Relaxed)
}

pub fn ask_peak(nits: f32) {
    if nits.is_finite() {
        PEAK.store(nits.clamp(80.0, 10_000.0).to_bits(), Ordering::Relaxed);
    }
}

pub fn peak() -> f32 {
    f32::from_bits(PEAK.load(Ordering::Relaxed))
}

/// Whether a curve runs at all.
pub fn asking() -> bool {
    mode() != OFF
}

pub fn status() -> String {
    match mode() {
        ACES => format!("Curva ACES com teto de {:.0} nits.", peak()),
        REINHARD => format!("Curva Reinhard com teto de {:.0} nits.", peak()),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_and_peak_hold_within_bounds() {
        ask(9);
        assert_eq!(mode(), REINHARD);
        ask(ACES);
        assert_eq!(mode(), ACES);
        ask_peak(50.0);
        assert_eq!(peak(), 80.0);
        ask_peak(50_000.0);
        assert_eq!(peak(), 10_000.0);
        ask_peak(f32::NAN);
        assert_eq!(peak(), 10_000.0);
        ask_peak(950.0);
        assert_eq!(peak(), 950.0);
        ask(OFF);
        assert!(!asking());
        assert_eq!(status(), "");
    }
}
