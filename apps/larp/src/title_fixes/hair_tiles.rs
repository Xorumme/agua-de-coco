//! `LARP_HAIR_TILE_SHADOWS` (on; `0` turns it off): hair shadowed in the sun
//! while the title's ray-traced local shadows are at Low. From
//! larp-more-better v0.8.1 (`hair.rs`, GPL-3.0-or-later), via Tequila v0.7.0.
//!
//! The title sends a tile of the sun's shadows to its four hair programs only
//! where a box made around a character's hair lies, and makes the box when bit
//! 28 of the hair's draw flags is set. The bit is put together here from three
//! bytes that are set once, at the start, and only where `rt_local_shadows` is
//! above Low. At Low hair lit by the sun from behind or from the side glows
//! through its whole volume.
//!
//! Bit 28 is set whatever the three bytes say. The bytes stay as they are, and
//! with them the local lights' own shadows. The list of boxes is bounded: a box
//! too many is dropped.

use super::Site;

const SWITCH: &str = "LARP_HAIR_TILE_SHADOWS";

/// `cmp byte [rip+...], 0 ; je ; mov cl, [..c29] ; or cl, [..c28] ; mov eax, [rbp-10h] ;
/// movzx ecx, cl ; and ecx, 1 ; shl ecx, 1Ch ; jmp +5`: the bit from the three bytes. The
/// path without it follows, and both meet at +0x3b10cd (`and eax, 0xefffffff ; ... ; or eax, ecx`).
const BIT28: Site = Site {
    at: 0x3b_10a5,
    what: "the hair's shadow flag",
    bytes: &[
        0x80, 0x3d, 0x34, 0x9a, 0x9c, 0x08, 0x00, 0x74, 0x1a, 0x8a, 0x0d, 0x75, 0x8b, 0x9a, 0x08, 0x0a, 0x0d, 0x6e,
        0x8b, 0x9a, 0x08, 0x8b, 0x45, 0xf0, 0x0f, 0xb6, 0xc9, 0x83, 0xe1, 0x01, 0xc1, 0xe1, 0x1c, 0xeb, 0x05,
    ],
};
/// `mov eax, [rbp-10h] ; mov ecx, 10000000h ; jmp +3b10cd ; nop5`: over the `cmp`, `je` and
/// `mov cl`, whole instructions for whole instructions. The rest is never reached.
const SET: [u8; 15] = [0x8b, 0x45, 0xf0, 0xb9, 0x00, 0x00, 0x00, 0x10, 0xeb, 0x1e, 0x0f, 0x1f, 0x44, 0x00, 0x00];

/// # Safety
/// The image of `size` bytes at `base` is the supported title build, stays
/// mapped, and no title thread runs yet.
pub(super) unsafe fn install(base: usize, size: usize) {
    if !super::on(SWITCH) {
        tracing::info!("hair in the sun ({SWITCH}): left to the title");
        return;
    }
    // SAFETY: the caller's.
    let bad = unsafe { super::differing(base, size, &[&BIT28]) };
    if !bad.is_empty() {
        tracing::warn!("hair in the sun ({SWITCH}): left to the title, its bytes differ: {}", bad.join("; "));
        return;
    }
    // SAFETY: whole instructions, as many bytes, compared above; the title enters the block at
    // its first byte only, and nothing runs yet.
    match unsafe { larp_loader::patch(base + BIT28.at, &BIT28.bytes[..SET.len()], &SET) } {
        Ok(()) => tracing::info!("hair in the sun ({SWITCH}): its shadow tiles at any quality of local shadows"),
        Err(e) => tracing::warn!("hair in the sun ({SWITCH}): left to the title: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_instructions_give_way_and_the_jump_lands_where_both_paths_meet() {
        // cmp (7), je (2), mov cl (6).
        assert_eq!(SET.len(), 7 + 2 + 6);
        assert_eq!(BIT28.bytes[7..9], [0x74, 0x1a]);
        assert_eq!(BIT28.bytes[9..11], [0x8a, 0x0d]);
        // The title's own jump at the block's end, and ours.
        let end = BIT28.at + BIT28.bytes.len();
        assert_eq!(end + 5, 0x3b_10cd);
        assert_eq!(BIT28.at + 10 + usize::from(SET[9]), 0x3b_10cd);
        assert_eq!(SET[..3], BIT28.bytes[21..24]);
    }
}
