//! Waits of the title's compute programs that the translation left out, by program and by the offset of the
//! instruction they come before.
//!
//! - Two programs sort very distant scenery by level of detail and mark the end of each list. The group that does
//!   it runs here in two halves with nothing between them: when the first is ahead, the second reads a count the
//!   first has already replaced, and up to 16 objects of a level are missing for one frame. The halves meet.
//! - A few programs wait for what they have written to arrive before they read it again (`s_waitcnt_vscnt` with no
//!   group barrier beside it), and the translation drops waits. The barrier is what a host has for that.
//!
//! Adapted from Coroq 1.5.1 (`coroq-shader/src/emit/store_waits.rs` and `HALVES_MEET` of `emit/by_hash.rs`),
//! Copyright (C) 2026 the Coroq contributors, GPL-3.0-or-later. Theirs looks at every program; here only the ones
//! in [`WAITS`] are, so that the shader cache keeps every other one.

/// DXIL's barrier: 1 the group meets, 2 views (every group), 8 shared memory. Every lane gets to all of these
/// waits together, so the group can meet there.
const MEET: u32 = 1 | 2 | 8;

/// By program, sorted: the offset of the instruction the wait comes before, and the barrier's mode.
const WAITS: &[(u64, &[(usize, u32)])] = &[
    (0x038b_dace_6570_bb21, &[(0x1eb4, MEET), (0x20d4, MEET)]),
    (0x1c4b_3c05_47e3_e6fa, &[(0x4f34, MEET)]),
    (0x508b_d37c_5156_bbe2, &[(0x1eb4, MEET), (0x20d4, MEET)]),
    (0x651c_3e09_4924_61e5, &[(0x2714, MEET)]),
    (0x66da_3d56_8c61_9708, &[(0x610, MEET), (0x638, MEET)]),
    (0x6798_8243_e32a_d516, &[(0x484c, MEET)]),
    (0x6d3b_a582_b26a_ca9e, &[(0x78, MEET), (0xd0, MEET), (0x128, MEET), (0x180, MEET), (0x1d8, MEET)]),
    (0x9809_b8d9_65b0_4935, &[(0x324, MEET)]),
    (0xa2f1_004f_8d6d_7aad, &[(0x304, MEET)]),
    (0xa808_75c4_2562_d595, &[(0x4854, MEET)]),
    (0xbdf4_38d5_731d_36cc, &[(0x304, MEET)]),
];

/// On unless `LARP_STORE_WAITS=0`.
fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_STORE_WAITS").is_ok_and(|v| v.trim() == "0"))
}

fn of(hash: u64) -> &'static [(usize, u32)] {
    match WAITS.binary_search_by_key(&hash, |w| w.0) {
        Ok(i) if on() => WAITS[i].1,
        _ => &[],
    }
}

pub(in crate::emit) fn affected(hash: u64) -> bool {
    !of(hash).is_empty()
}

/// The barrier's mode before the instruction at `offset`, if one belongs there.
pub(super) fn before(hash: u64, offset: usize) -> Option<u32> {
    of(hash).iter().find(|w| w.0 == offset).map(|w| w.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_programs_are_sorted_and_only_they_wait() {
        assert!(WAITS.is_sorted_by(|a, b| a.0 < b.0));
        for &(hash, waits) in WAITS {
            assert_eq!(affected(hash), on());
            assert!(!affected(hash ^ 1));
            for &(offset, mode) in waits {
                assert!(mode == MEET, "{hash:016x}");
                assert_eq!(before(hash, offset), on().then_some(mode));
                assert_eq!(before(hash, offset + 1), None);
            }
        }
    }
}
