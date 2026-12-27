//! Wet, puddled and mirrored roads read the normal maps of their layers inside branches, where the
//! gradients of a pixel's neighbours are not defined: bright and dark specks under headlights and street
//! lamps. Here the gradients are taken at the join before the branches, and each layer is read with them.
//!
//! Adapted from Coroq 1.5.1 (`coroq-shader/src/emit/bitcode/opt/road.rs`), Copyright (C) 2026 the Coroq
//! contributors, GPL-3.0-or-later. Theirs looks at every program; here only the ones in [`ROADS`] are, so that
//! the shader cache keeps every other one. Not taken: their own samplers for one road's relief.

use crate::det::HashMap;

use super::super::{Attr, Cast, Module, Op, V};

/// The programs of the title with this shape, sorted: the ones it changes of the 19,056 the shader baker finds in
/// the game's files and in the pipelines our runs made.
const ROADS: &[u64] = &[
    0x0746_f240_954d_3125,
    0x1359_95ff_ecbc_861a,
    0x149e_9a12_03ec_ddb3,
    0x17f0_5cc0_a2ff_4316,
    0x1dd9_6b17_7b71_fda2,
    0x2af2_776a_4074_8f7f,
    0x3c42_417f_3375_057e,
    0x419e_bf0b_f457_bb1c,
    0x4963_85b7_a540_0d0e,
    0x52c5_4614_953c_faf4,
    0x5bfc_2711_d761_4aac,
    0x64d9_a8c6_5c92_7eaf,
    0x6687_e330_10d0_4fa8,
    0x67e0_5575_327a_87af,
    0x6b6d_b9f1_a526_daeb,
    0x6de7_0414_a201_c811,
    0x6e9e_6af0_7741_8e4b,
    0x6fa6_7c6b_b8d4_2ea3,
    0x7302_48aa_a698_7cc1,
    0x811d_ef3a_36d9_1267,
    0x89a4_90ad_57e1_8211,
    0xb6b2_c652_37da_725c,
    0xb77b_6edd_733f_b420,
    0xb99b_21da_73f6_267e,
    0xbba9_63a7_3239_297d,
    0xd4f7_cbbb_f181_e452,
    0xe5b2_121a_02f4_f741,
    0xec61_eb0b_02eb_d410,
    0xf583_acad_6877_a928,
    0xf6f8_ce9d_dc56_4d30,
];

/// On unless `LARP_ROAD_GRADIENTS=0`.
fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_ROAD_GRADIENTS").is_ok_and(|v| v.trim() == "0"))
}

pub(in crate::emit) fn affected(hash: u64) -> bool {
    ROADS.binary_search(&hash).is_ok() && on()
}

/// Whether block `a` is on every way to `b`. (This and `made_by` are here again so that the shared sources, and
/// with them the key of every other program, stay as they are.)
fn dominates(idom: &[usize], a: usize, mut b: usize) -> bool {
    for _ in 0..=idom.len() {
        if a == b {
            return true;
        }
        match idom.get(b) {
            Some(&up) if up != b => b = up,
            _ => return false,
        }
    }
    false
}

impl Module {
    fn made_by(&self, x: V) -> Option<&Op> {
        match x {
            V::Inst(id) => Some(&self.insts[id as usize].op),
            _ => None,
        }
    }

    fn bits_of(&self, x: V) -> V {
        match self.made_by(x) {
            Some(&Op::Cast(Cast::Bitcast, bits)) => bits,
            _ => x,
        }
    }

    pub(super) fn road_normal_gradients(&mut self) -> bool {
        let Some(&sample) = self.func_ids.get("dx.op.sample.f32") else {
            return false;
        };
        let reached = self.reached();
        let mut joins = HashMap::default();
        let mut channels = HashMap::<u32, u32>::default();
        for (block, b) in self.blocks.iter().enumerate().filter(|(b, _)| reached[*b]) {
            joins.extend(b.phis.iter().map(|&id| (V::Inst(id), block)));
            for &id in &b.body {
                if let Op::Extract(V::Inst(read), channel) = self.insts[id as usize].op {
                    *channels.entry(read).or_default() |= 1 << channel;
                }
            }
        }

        let mut sites = Vec::new();
        for (block, b) in self.blocks.iter().enumerate().filter(|(b, _)| reached[*b]) {
            for (at, &id) in b.body.iter().enumerate() {
                let Op::Call(f, args) = &self.insts[id as usize].op else {
                    continue;
                };
                if *f != sample || args.len() != 11 || channels.get(&id) != Some(&3) {
                    continue;
                }
                let chosen = [args[3], args[4]].map(|x| self.made_by(self.bits_of(x)));
                let [Some(&Op::Select(cond, u, s)), Some(&Op::Select(other, v, t))] = chosen else {
                    continue;
                };
                let uv = [u, v, s, t].map(|x| self.bits_of(x));
                let Some(&join) = joins.get(&uv[0]) else {
                    continue;
                };
                if cond == other && uv.iter().all(|x| joins.get(x) == Some(&join)) {
                    sites.push((block, at, id, cond, join, uv));
                }
            }
        }
        let Some(&(.., join, uv)) = sites.first() else {
            return false;
        };
        let tree = self.dominator_tree();
        if !sites.iter().all(|&(block, .., j, pairs)| {
            j == join && pairs == uv && block != join && dominates(&tree.idom, join, block)
        }) {
            return false;
        }

        let float = self.float();
        let uv = uv.map(|x| if self.type_of(x) == float { x } else { self.cast(join, Cast::Bitcast, x, float) });
        let gradients =
            [85, 86].map(|fine| uv.map(|x| self.emit_dx_op(join, "unary.f32", Attr::ReadNone, float, fine, &[x])));
        let undef = self.undef(float);
        for &(block, at, id, cond, ..) in sites.iter().rev() {
            let rest = self.blocks[block].body.split_off(at);
            let axes = gradients.map(|[u, v, s, t]| {
                let x = self.select(block, cond, u, s);
                [x, self.select(block, cond, v, t), undef]
            });
            let Op::Call(_, args) = &self.insts[id as usize].op else {
                unreachable!()
            };
            let mut args = args[1..].to_vec();
            args.splice(9..9, axes.into_iter().flatten());
            let ret = self.insts[id as usize].ty;
            let V::Inst(read) = self.emit_dx_op(block, "sampleGrad.f32", Attr::ReadOnly, ret, 63, &args) else {
                unreachable!()
            };
            self.blocks[block].body.pop();
            self.insts[id as usize].op = self.insts[read as usize].op.clone();
            self.blocks[block].body.extend(rest);
        }
        self.drop_unused_functions();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::super::{Term, Ty, pred};

    const SAMPLER: u32 = 75;

    struct Road {
        m: Module,
        join: usize,
        layers: Vec<usize>,
    }

    fn annotated(m: &mut Module, block: usize, made: V) -> V {
        let int = m.int(32);
        let properties = m.named_struct("dx.types.ResourceProperties", vec![int, int]);
        let kind = [m.i32(14), m.i32(0)];
        let kind = m.aggregate(properties, &kind);
        m.emit_dx_op(block, "annotateHandle", Attr::ReadNone, m.type_of(made), 216, &[made, kind])
    }

    fn handle(m: &mut Module, block: usize, slot: V) -> V {
        let int = m.int(32);
        let handle = m.named_struct("dx.types.Handle", vec![int]);
        let (sampler, uniform) = (m.bool(true), m.bool(false));
        let made = m.emit_dx_op(block, "createHandleFromHeap", Attr::ReadNone, handle, 218, &[slot, sampler, uniform]);
        annotated(m, block, made)
    }

    fn texel(m: &mut Module) -> Ty {
        let (float, int) = (m.float(), m.int(32));
        m.named_struct("dx.types.ResRet.f32", vec![float, float, float, float, int])
    }

    fn called<'a>(m: &'a Module, name: &str, value: V) -> Option<&'a [V]> {
        match m.made_by(value)? {
            Op::Call(f, args) if m.func_ids.get(name) == Some(f) => Some(&args[1..]),
            _ => None,
        }
    }

    fn slot_of(m: &Module, read: &[V]) -> Option<i64> {
        let made = called(m, "dx.op.annotateHandle", read[2])?[0];
        m.int_value(called(m, "dx.op.createHandleFromHeap", made)?[0])
    }

    fn road(layers: usize, integers: bool) -> Road {
        let mut m = Module::default();
        let [entry, near, far, join] = [(); 4].map(|_| m.new_block());
        let (float, int) = (m.float(), m.int(32));
        let varying = m.global("varying", float, 3);
        let depth = m.load(entry, varying);
        let half = m.f32(0.5f32.to_bits());
        let close = m.cmp(entry, pred::OGT, depth, half);
        m.terminate(entry, Term::CondBr(close, near, far));
        m.terminate(near, Term::Br(join));
        m.terminate(far, Term::Br(join));
        let (part, there) = if integers {
            (m.cast(entry, Cast::Bitcast, depth, int), m.i32(0.5f32.to_bits()))
        } else {
            (depth, half)
        };
        let [u, v, s, t] = [(); 4].map(|_| {
            let joined = m.phi(join, m.type_of(part));
            m.set_phi(joined, vec![(part, near), (there, far)]);
            joined
        });
        let ret = texel(&mut m);
        let (zero, none, unread) = (m.i32(0), m.undef(float), m.undef(int));
        let slot = m.i32(SAMPLER);
        let sampler = handle(&mut m, entry, slot);
        let mut from = join;
        let layers = (0..layers)
            .map(|_| {
                let [layer, next] = [(); 2].map(|_| m.new_block());
                let shown = m.cmp(from, pred::OGT, depth, half);
                m.terminate(from, Term::CondBr(shown, layer, next));
                let [x, y] = [(u, s), (v, t)].map(|(a, b)| {
                    let chosen = m.select(layer, close, a, b);
                    if integers { m.cast(layer, Cast::Bitcast, chosen, float) } else { chosen }
                });
                let args = [zero, sampler, x, y, none, none, unread, unread, unread, none];
                let read = m.emit_dx_op(layer, "sample.f32", Attr::ReadOnly, ret, 60, &args);
                for channel in 0..2 {
                    let value = m.extract(layer, read, channel);
                    m.store(layer, varying, value);
                }
                m.terminate(layer, Term::Br(next));
                from = next;
                layer
            })
            .collect();
        m.terminate(from, Term::Ret);
        Road { m, join, layers }
    }

    fn calls(m: &Module, block: usize, name: &str) -> Vec<Vec<V>> {
        let Some(&f) = m.func_ids.get(name) else {
            return Vec::new();
        };
        m.blocks[block]
            .body
            .iter()
            .filter_map(|&id| match &m.insts[id as usize].op {
                Op::Call(g, args) if *g == f => Some(args.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn every_road_shape_reads_its_layers_with_the_gradients_of_their_join() {
        for (count, integers) in [(2, false), (4, false), (2, true), (4, true)] {
            let Road { mut m, join, layers } = road(count, integers);
            assert!(m.road_normal_gradients());
            assert_eq!(calls(&m, join, "dx.op.unary.f32").len(), 8);
            for &layer in &layers {
                assert!(calls(&m, layer, "dx.op.sample.f32").is_empty());
                let reads = calls(&m, layer, "dx.op.sampleGrad.f32");
                assert_eq!(reads.iter().map(Vec::len).collect::<Vec<_>>(), [17]);
                assert_eq!(slot_of(&m, &reads[0]), Some(SAMPLER.into()));
            }
            assert!(!m.func_ids.contains_key("dx.op.sample.f32"));
            assert!(!m.road_normal_gradients(), "a second pass");
        }
    }

    #[test]
    fn a_layer_read_before_the_branches_keeps_every_read_as_it_is() {
        let Road { mut m, join, layers } = road(4, true);
        let moved = std::mem::take(&mut m.blocks[layers[0]].body);
        m.blocks[join].body.splice(0..0, moved);
        assert!(!m.road_normal_gradients());
        assert!(calls(&m, join, "dx.op.unary.f32").is_empty());
        assert_eq!(calls(&m, join, "dx.op.sample.f32").len(), 1);
    }


    #[test]
    fn the_roads_are_sorted() {
        assert!(ROADS.is_sorted());
    }
}
