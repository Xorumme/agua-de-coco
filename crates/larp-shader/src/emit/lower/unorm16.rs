//! Programs that read a 16-bit number from an image of 65535 steps (`image_load`, times 65535, to an integer)
//! get one less for some of them where the image keeps 24 bits, as the ones made of a 16-bit depth with a
//! stencil do here: the wrong material, such as distant windows and lamps all of one colour. A 64th of a step
//! before the conversion gives every number back.
//!
//! Adapted from Coroq 1.5.1 (`coroq-shader/src/emit/lower.rs`, `converts_unorm16`), Copyright (C) 2026 the
//! Coroq contributors, GPL-3.0-or-later. Theirs looks at every program; here only the ones in [`PROGRAMS`]
//! are, so that the shader cache keeps every other one.

use crate::det::HashMap;

use super::{Fields, Inst, Operand, Program, Reg, Value};

const STEPS: f32 = 65535.0;
pub(super) const MARGIN: f32 = 1.0 / 64.0;

/// The programs of the title with this shape, sorted, of the ones the shader baker finds in the game's files and
/// in the pipelines our runs made.
const PROGRAMS: &[u64] = &[0x98d6_4e44_9af3_9d03, 0xa09d_cf11_2c93_45a7, 0xb611_cae9_27f4_1d36];

/// On unless `LARP_UNORM16_MARGIN=0`.
fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_UNORM16_MARGIN").is_ok_and(|v| v.trim() == "0"))
}

pub(in crate::emit) fn affected(hash: u64) -> bool {
    PROGRAMS.binary_search(&hash).is_ok() && on()
}

/// Whether `inst`, a float to unsigned conversion, takes an image's value times 65535.
pub(super) fn converts(p: &Program, def_block: &HashMap<Value, usize>, inst: &Inst) -> bool {
    let made = |by: &Inst, operand: &Operand| {
        let &Operand::Vector { reg, .. } = operand else { return None };
        let value = by.read(Reg::V(reg))?;
        let &block = def_block.get(&value)?;
        p.blocks[block].insts.iter().find(|i| i.writes.iter().any(|w| w.1 == value))
    };
    let Fields::Valu(convert) = &inst.fields else { return false };
    let Some(product) = convert.src.first().and_then(|operand| made(inst, operand)) else { return false };
    let Fields::Valu(factors) = &product.fields else { return false };
    let factors = factors.src.iter().take(2);
    matches!(product.name(), "v_mul_f32" | "v_mul_legacy_f32")
        && factors.clone().any(|f| *f == Operand::Literal(STEPS.to_bits()))
        && factors.clone().any(|f| made(product, f).is_some_and(|i| i.name().starts_with("image_load")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn converted(words: &[u32]) -> bool {
        let code: Vec<u8> = words.iter().chain(&[0xBF81_0000]).flat_map(|w| w.to_le_bytes()).collect();
        let p = crate::ir::build(&code, false, 8).expect("built");
        let mut def_block = HashMap::default();
        for (b, block) in p.blocks.iter().enumerate() {
            for inst in &block.insts {
                def_block.extend(inst.writes.iter().map(|w| (w.1, b)));
            }
        }
        let inst = p.blocks.iter().flat_map(|b| &b.insts).find(|i| i.name() == "v_cvt_u32_f32").expect("a conversion");
        converts(&p, &def_block, inst)
    }

    const LOAD: [u32; 2] = [0xF000_0108, 0x0002_0200];
    const FETCH: [u32; 2] = [0xE030_2000, 0x8002_0200];
    const BY_65535: [u32; 2] = [0x1004_04FF, 0x477F_FF00];
    const BY_255: [u32; 2] = [0x1004_04FF, 0x437F_0000];
    const CONVERT: u32 = 0x7E04_0F02;

    #[test]
    fn a_16_bit_step_read_from_an_image_is_told_from_the_rest() {
        assert!(converted(&[LOAD[0], LOAD[1], BY_65535[0], BY_65535[1], CONVERT]));
        assert!(!converted(&[LOAD[0], LOAD[1], BY_255[0], BY_255[1], CONVERT]));
        assert!(!converted(&[FETCH[0], FETCH[1], BY_65535[0], BY_65535[1], CONVERT]));
        assert!(!converted(&[LOAD[0], LOAD[1], CONVERT]));
        assert!(!converted(&[BY_65535[0], BY_65535[1], CONVERT]));
    }

    #[test]
    fn the_margin_gives_back_every_step_a_24_bit_target_holds() {
        const HELD: f64 = ((1 << 24) - 1) as f64;
        let read = |step: u32| ((f64::from(step) / 65535.0 * HELD).round() / HELD) as f32 * STEPS;
        assert!((0..=65535).any(|step| read(step) as u32 != step));
        for step in 0..=65535 {
            assert_eq!((read(step) + MARGIN) as u32, step);
            assert_eq!((step as f32 / STEPS * STEPS + MARGIN) as u32, step);
        }
    }

    #[test]
    fn the_programs_are_sorted_for_the_search() {
        assert!(PROGRAMS.is_sorted());
    }
}
