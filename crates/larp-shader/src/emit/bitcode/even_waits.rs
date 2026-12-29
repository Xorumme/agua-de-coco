//! A compute group of several console waves whose waves skip group barriers unequally: a wave with nothing to do goes
//! around some of its waits, the others then meet it at the wrong place, and what they exchange through group memory is
//! read too early or too late. (Direct3D leaves a group whose threads do not reach the same barriers undefined.) The
//! shorter way is given the waits it lacks; nothing else of the program changes.
//!
//! Adapted from Coroq 1.5.1 (`coroq-shader/src/emit/bitcode/meetings.rs`, `COROQ_EVEN_WAITS`), Copyright (C) 2026 the
//! Coroq contributors, GPL-3.0-or-later. Theirs looks at every program; here only the ones in [`UNEVEN`] are, so that
//! the shader cache keeps every other one.

use super::{Bin, Const, Module, Op, Term, TypeDef, V, for_each_operand, successors};

/// The programs it changes, sorted, of those the shader baker finds.
const UNEVEN: &[u64] = &[0x0c02_8454_b585_43f0, 0xb0d5_ffa0_801b_7450, 0xeab9_6ed5_d168_4967];

/// On unless `LARP_EVEN_WAITS=0`.
fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_EVEN_WAITS").is_ok_and(|v| v.trim() == "0"))
}

pub(in crate::emit) fn affected(hash: u64) -> bool {
    UNEVEN.binary_search(&hash).is_ok() && on()
}

const GROUP_SPACE: u32 = 3;
const BARRIER: i64 = 80;
const WAIT: i64 = 1;
const ANNOTATE: i64 = 216;
const UAV: i64 = 1 << 12;
const THREAD_ID: i64 = 93;
const THREAD_ID_IN_GROUP: i64 = 95;
const FLAT_THREAD_ID: i64 = 96;
const WAVE_IS_FIRST_LANE: i64 = 110;
const WAVE_LANE_INDEX: i64 = 111;
const WAVE_BALLOT: i64 = 116;
const WAVE_READ_AT: i64 = 117;
const WAVE_ACTIVE_OP: i64 = 119;
const WAVE_ACTIVE_BIT: i64 = 120;
const WAVE_PREFIX_OP: i64 = 121;
const WAVE_ALL_BIT_COUNT: i64 = 135;
const WAVE_PREFIX_BIT_COUNT: i64 = 136;
const CONSOLE_WAVE: u32 = 64;
const SYNC_MODE: u32 = 1 | 8;
const LOADS: [i64; 3] = [66, 68, 139];
const UPDATE_COUNTER: i64 = 70;
const ATOMIC_BIN_OP: i64 = 78;
const ATOMIC_COMPARE_EXCHANGE: i64 = 79;
const RAY_QUERY: std::ops::RangeInclusive<i64> = 179..=215;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Count {
    Any,
    Is(usize),
    Apart,
}

impl Count {
    fn with(self, other: Count) -> Count {
        match (self, other) {
            (Count::Any, x) | (x, Count::Any) => x,
            (a, b) if a == b => a,
            _ => Count::Apart,
        }
    }
}

struct Waits {
    of: Vec<usize>,
    next: Vec<Vec<usize>>,
    ipdom: Vec<usize>,
}

struct Group<'m> {
    of: Vec<usize>,
    next: Vec<Vec<usize>>,
    spread: Spread<'m>,
}

struct Spread<'m> {
    m: &'m Module,
    threads: u32,
    rpo: Vec<usize>,
    preds: Vec<Vec<usize>>,
    ipdom: Vec<usize>,
    home: Vec<usize>,
    uses: Vec<Vec<u32>>,
    tests: Vec<Vec<usize>>,
    varies: Vec<bool>,
    work: Vec<u32>,
    paths: Vec<Option<Vec<bool>>>,
}

impl Module {
    pub(in crate::emit) fn even_syncs(&mut self, threads: u32) -> usize {
        let mut added = 0;
        for _ in 0..self.blocks.len() {
            let Some((from, to, syncs)) = self.uneven(threads) else { break };
            self.sync_between(from, to, syncs);
            added += syncs;
        }
        added
    }

    fn uneven(&self, threads: u32) -> Option<(usize, usize, usize)> {
        let Group { of, next, spread } = self.group(threads)?;
        let rpo = &spread.rpo;
        let waits = Waits::left(of, &next, rpo);
        let fewer = |b: usize| {
            let &[x, y] = &waits.next[b][..] else { return None };
            let count = |to| waits.until(to, waits.ipdom[b], &mut vec![None; waits.next.len()]);
            match (count(x), count(y)) {
                (Count::Is(m), Count::Is(n)) if m != n => Some((b, if m < n { x } else { y }, m.abs_diff(n))),
                _ => None,
            }
        };
        rpo.iter().find_map(|&b| {
            let on = spread.paths[b].as_ref()?;
            let loops = |&x: &usize| on[x] && waits.of[x] != 0 && waits.turns(x, waits.ipdom[b]);
            if waits.after(b) != Count::Apart || rpo.iter().any(loops) {
                return None;
            }
            fewer(b).or_else(|| rpo.iter().rev().filter(|&&x| on[x]).find_map(|&x| fewer(x)))
        })
    }

    fn sync_between(&mut self, from: usize, to: usize, syncs: usize) {
        let sync = self.blocks.iter().flat_map(|b| &b.body).find_map(|&i| match &self.insts[i as usize].op {
            Op::Call(f, args) if self.group_sync(i) => Some((*f, args[0])),
            _ => None,
        });
        let (Some((f, code)), Some(Term::CondBr(c, x, y))) = (sync, self.blocks[from].term) else { return };
        let between = self.new_block();
        let mode = self.i32(SYNC_MODE);
        for _ in 0..syncs {
            self.call(between, V::Func(f), vec![code, mode]);
        }
        self.terminate(between, Term::Br(to));
        for p in self.blocks[to].phis.clone() {
            if let Op::Phi(edges) = &mut self.insts[p as usize].op {
                edges.iter_mut().filter(|e| e.1 == from).for_each(|e| e.1 = between);
            }
        }
        let [x, y] = [x, y].map(|b| if b == to { between } else { b });
        self.terminate(from, Term::CondBr(c, x, y));
    }

    fn group(&self, threads: u32) -> Option<Group<'_>> {
        let (rpo, preds, _) = self.analyze();
        let mut of = vec![0usize; self.blocks.len()];
        for &b in &rpo {
            of[b] = self.blocks[b].body.iter().filter(|&&i| self.group_sync(i)).count();
        }
        if of.iter().all(|&k| k == 0) {
            return None;
        }
        let next = self.blocks.iter().map(|b| successors(b.term).to_vec()).collect();
        Some(Group { of, next, spread: self.spread(threads, rpo, preds) })
    }

    fn spread(&self, threads: u32, rpo: Vec<usize>, preds: Vec<Vec<usize>>) -> Spread<'_> {
        let (n, count) = (self.blocks.len(), self.insts.len());
        let next: Vec<Vec<usize>> = self.blocks.iter().map(|b| successors(b.term).to_vec()).collect();
        let back = backward(&next, &rpo, |b| next[b].is_empty());
        let mut s = Spread {
            m: self,
            threads,
            rpo,
            preds,
            ipdom: idoms(&back, n),
            home: vec![usize::MAX; count],
            uses: vec![Vec::new(); count],
            tests: vec![Vec::new(); count],
            varies: vec![false; count],
            work: Vec::new(),
            paths: vec![None; n],
        };
        for b in s.rpo.clone() {
            for &i in self.blocks[b].phis.iter().chain(&self.blocks[b].body) {
                s.home[i as usize] = b;
                if threads > CONSOLE_WAVE
                    && let Some(value) = self.halves_traded(&self.blocks[b].body, i)
                {
                    if let V::Inst(x) = value {
                        s.uses[x as usize].push(i);
                    }
                    continue;
                }
                let mut k = 0;
                for_each_operand(&self.insts[i as usize].op, |v| {
                    let lane = self.dx_code(i) == Some(WAVE_READ_AT) && k == 2;
                    k += 1;
                    if let V::Inst(x) = v
                        && !lane
                    {
                        s.uses[x as usize].push(i);
                    }
                });
            }
            if let Some(Term::CondBr(V::Inst(c), t, f)) = self.blocks[b].term
                && t != f
            {
                s.tests[c as usize].push(b);
            }
        }
        for b in s.rpo.clone() {
            for &i in &self.blocks[b].body {
                if s.of_a_lane(i) {
                    s.mark(i);
                }
            }
        }
        while let Some(i) = s.work.pop() {
            for u in std::mem::take(&mut s.uses[i as usize]) {
                s.mark(u);
            }
            for b in std::mem::take(&mut s.tests[i as usize]) {
                s.part(b);
            }
        }
        s
    }

    fn halves_traded(&self, body: &[u32], load: u32) -> Option<V> {
        let Op::Load(from) = self.insts[load as usize].op else { return None };
        let slot = self.place_of(from)?;
        let at = body.iter().position(|&i| i == load)?;
        let (to, value) = body[..at].iter().rev().find_map(|&i| match self.insts[i as usize].op {
            Op::Store(to, value) if self.space_of(to) == Some(GROUP_SPACE) => Some((to, value)),
            _ => None,
        })?;
        let parts = |v: V| match v {
            V::Inst(i) => match self.insts[i as usize].op {
                Op::Bin(op, a, b, _) => Some((op, a, b)),
                _ => None,
            },
            _ => None,
        };
        let (Bin::Add, own, half) = parts(self.place_of(to)?)? else { return None };
        if slot != own && !matches!(parts(slot), Some((Bin::Add, x, one)) if x == own && self.int_value(one) == Some(1)) {
            return None;
        }
        let is = |v: V, op: Bin, k: i64| parts(v).and_then(|(o, x, y)| (o == op && self.int_value(y) == Some(k)).then_some(x));
        let (Bin::Add, _, pair) = parts(own)? else { return None };
        let lane = is(is(pair, Bin::Shl, 1)?, Bin::LShr, 6)?;
        (is(is(half, Bin::LShr, 5)?, Bin::And, 63)? == lane).then_some(value)
    }

    fn place_of(&self, ptr: V) -> Option<V> {
        let V::Inst(i) = ptr else { return None };
        match &self.insts[i as usize].op {
            Op::Gep(_, _, at) if self.space_of(ptr) == Some(GROUP_SPACE) => at.last().copied(),
            _ => None,
        }
    }

    fn group_sync(&self, i: u32) -> bool {
        self.dx_code(i) == Some(BARRIER) && self.barrier_waits(i)
    }
}

fn backward(next: &[Vec<usize>], rpo: &[usize], ends: impl Fn(usize) -> bool) -> Vec<Vec<usize>> {
    let n = next.len();
    let mut back: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
    for &b in rpo {
        if ends(b) {
            back[n].push(b);
        }
        for &t in &next[b] {
            back[t].push(b);
        }
    }
    back
}

impl Waits {
    fn left(of: Vec<usize>, next: &[Vec<usize>], rpo: &[usize]) -> Self {
        let mut on: Vec<bool> = of.iter().map(|&k| k != 0).collect();
        let mut more = true;
        while std::mem::take(&mut more) {
            for &b in rpo.iter().rev() {
                if !on[b] && next[b].iter().any(|&t| on[t]) {
                    on[b] = true;
                    more = true;
                }
            }
        }
        let live: Vec<usize> = rpo.iter().copied().filter(|&b| on[b]).collect();
        let left: Vec<Vec<usize>> = (0..next.len())
            .map(|b| if on[b] { next[b].iter().copied().filter(|&t| on[t]).collect() } else { Vec::new() })
            .collect();
        let back = backward(&left, &live, |b| left[b].is_empty() || left[b].len() < next[b].len());
        let ipdom = idoms(&back, next.len());
        Self { of, next: left, ipdom }
    }

    fn after(&self, b: usize) -> Count {
        let stop = self.ipdom[b];
        let mut seen = vec![None; self.next.len()];
        self.next[b].iter().fold(Count::Any, |k, &t| k.with(self.until(t, stop, &mut seen)))
    }

    fn until(&self, b: usize, stop: usize, seen: &mut Vec<Option<Count>>) -> Count {
        if b == stop {
            return Count::Is(0);
        }
        if let Some(k) = seen[b] {
            return k;
        }
        seen[b] = Some(Count::Any);
        if self.of[b] != 0 && self.turns(b, stop) {
            seen[b] = Some(Count::Apart);
            return Count::Apart;
        }
        let rest = match &self.next[b][..] {
            [] => Count::Is(0),
            next => next.iter().fold(Count::Any, |k, &t| k.with(self.until(t, stop, seen))),
        };
        let k = match rest {
            Count::Is(k) => Count::Is(k + self.of[b]),
            other => other,
        };
        seen[b] = Some(k);
        k
    }

    fn turns(&self, b: usize, stop: usize) -> bool {
        let mut on = vec![false; self.next.len()];
        let mut stack = self.next[b].clone();
        while let Some(x) = stack.pop() {
            if x == b {
                return true;
            }
            if x != stop && !std::mem::replace(&mut on[x], true) {
                stack.extend(self.next[x].iter().copied());
            }
        }
        false
    }
}

impl Spread<'_> {
    fn of_a_lane(&self, i: u32) -> bool {
        match (self.m.dx_code(i), &self.m.insts[i as usize].op) {
            (
                Some(
                    THREAD_ID | THREAD_ID_IN_GROUP | FLAT_THREAD_ID | WAVE_IS_FIRST_LANE | WAVE_LANE_INDEX | WAVE_PREFIX_OP
                    | WAVE_PREFIX_BIT_COUNT | UPDATE_COUNTER | ATOMIC_BIN_OP | ATOMIC_COMPARE_EXCHANGE,
                ),
                _,
            ) => true,
            (Some(code), Op::Call(_, args)) if LOADS.contains(&code) => !self.m.read_only(args[1]),
            (Some(code), _) => RAY_QUERY.contains(&code),
            (None, Op::AtomicRmw(..) | Op::CmpXchg(..)) => true,
            (None, &Op::Load(p)) => self.m.space_of(p) != Some(GROUP_SPACE),
            _ => false,
        }
    }

    fn one_console_wave(&self, i: u32) -> bool {
        let Op::Bin(Bin::LShr, V::Inst(x), k, _) = self.m.insts[i as usize].op else { return false };
        let lane = |v: V| matches!(v, V::Inst(x) if self.m.dx_code(x) == Some(WAVE_LANE_INDEX));
        let in_group = match self.m.insts[x as usize].op {
            Op::Bin(Bin::Add, a, b, _) => lane(a) || lane(b),
            _ => self.m.dx_code(x) == Some(FLAT_THREAD_ID),
        };
        in_group && self.m.int_value(k).is_some_and(|k| (0..32).contains(&k) && self.threads <= 1 << k)
    }

    fn mark(&mut self, i: u32) {
        if !self.varies[i as usize] && !self.one_console_wave(i) {
            self.varies[i as usize] = true;
            self.work.push(i);
        }
    }

    fn part(&mut self, b: usize) {
        if self.paths[b].is_some() {
            return;
        }
        let m = self.m;
        let stop = self.ipdom[b];
        let mut on = vec![false; m.blocks.len()];
        let mut stack: Vec<usize> = successors(m.blocks[b].term).to_vec();
        while let Some(x) = stack.pop() {
            if x != stop && !on[x] {
                on[x] = true;
                stack.extend(successors(m.blocks[x].term).iter().copied());
            }
        }
        self.paths[b] = Some(on.clone());
        let turns = on[b];
        for x in self.joins(b, &on) {
            for &i in &m.blocks[x].phis {
                let Op::Phi(edges) = &m.insts[i as usize].op else { continue };
                let mut values = edges.iter().filter(|&&(_, p)| p == b || on[p]).map(|&(v, _)| v);
                let first = values.next();
                if values.any(|v| Some(v) != first) {
                    self.mark(i);
                }
            }
        }
        for x in (0..on.len()).filter(|&x| on[x]) {
            for &i in &m.blocks[x].body {
                if matches!(m.dx_code(i), Some(WAVE_BALLOT | WAVE_ACTIVE_OP | WAVE_ACTIVE_BIT | WAVE_ALL_BIT_COUNT)) {
                    self.mark(i);
                }
            }
            if !turns {
                continue;
            }
            for &i in m.blocks[x].phis.iter().chain(&m.blocks[x].body) {
                let outside: Vec<u32> = self.uses[i as usize].iter().copied().filter(|&u| !on[self.home[u as usize]]).collect();
                for u in outside {
                    self.mark(u);
                }
                let tested: Vec<usize> = self.tests[i as usize].iter().copied().filter(|&t| !on[t]).collect();
                for t in tested {
                    self.part(t);
                }
            }
        }
    }

    fn joins(&self, b: usize, on: &[bool]) -> Vec<usize> {
        let within: Vec<usize> = self.rpo.iter().copied().filter(|&x| on[x] || x == self.ipdom[b]).collect();
        let mut way: Vec<Option<usize>> = vec![None; on.len()];
        let come = |x: usize, way: &[Option<usize>]| {
            let mut ways = self.preds[x].iter().filter_map(|&p| if p == b { Some(x) } else { way[p].filter(|_| on[p]) });
            let first = ways.next();
            (first, ways.any(|w| Some(w) != first))
        };
        for _ in 0..=within.len() {
            let mut more = false;
            for &x in &within {
                let (first, meet) = come(x, &way);
                let new = if meet { Some(x) } else { first };
                more |= std::mem::replace(&mut way[x], new) != new;
            }
            if !more {
                return within.into_iter().filter(|&x| come(x, &way).1).collect();
            }
        }
        within
    }
}

impl Module {
    fn barrier_waits(&self, i: u32) -> bool {
        let Op::Call(_, args) = &self.insts[i as usize].op else { return true };
        args.get(1).and_then(|&m| self.int_value(m)).is_none_or(|mode| mode & WAIT != 0)
    }

    fn space_of(&self, ptr: V) -> Option<u32> {
        match &self.types[self.type_of(ptr).0 as usize] {
            TypeDef::Ptr(_, space) => Some(*space),
            _ => None,
        }
    }

    /// A handle annotated as a view that is only read.
    fn read_only(&self, handle: V) -> bool {
        let V::Inst(i) = handle else { return false };
        let (Some(ANNOTATE), Op::Call(_, args)) = (self.dx_code(i), &self.insts[i as usize].op) else { return false };
        let Some(&V::Const(p)) = args.get(2) else { return false };
        let Const::Aggregate(fields) = &self.consts[p as usize].1 else { return false };
        fields.first().and_then(|&kind| self.int_value(V::Const(kind))).is_some_and(|kind| kind & UAV == 0)
    }
}

fn idoms(succ: &[Vec<usize>], root: usize) -> Vec<usize> {
    let n = succ.len();
    let mut seen = vec![false; n];
    let mut post = Vec::new();
    let mut stack = vec![(root, 0usize)];
    seen[root] = true;
    while let Some(top) = stack.last_mut() {
        let (b, k) = *top;
        top.1 += 1;
        match succ[b].get(k) {
            Some(&s) if !seen[s] => {
                seen[s] = true;
                stack.push((s, 0));
            }
            Some(_) => {}
            None => {
                post.push(b);
                stack.pop();
            }
        }
    }
    post.reverse();
    let rpo = post;
    let mut order = vec![usize::MAX; n];
    for (i, &b) in rpo.iter().enumerate() {
        order[b] = i;
    }
    let mut preds = vec![Vec::new(); n];
    for &b in &rpo {
        for &s in &succ[b] {
            preds[s].push(b);
        }
    }
    let mut idom = vec![usize::MAX; n];
    idom[root] = root;
    let mut changed = true;
    while changed {
        changed = false;
        for &b in rpo.iter().skip(1) {
            let mut new = usize::MAX;
            for &p in &preds[b] {
                if idom[p] == usize::MAX {
                    continue;
                }
                new = if new == usize::MAX {
                    p
                } else {
                    let (mut x, mut y) = (p, new);
                    while x != y {
                        while order[x] > order[y] {
                            x = idom[x];
                        }
                        while order[y] > order[x] {
                            y = idom[y];
                        }
                    }
                    x
                };
            }
            if new != idom[b] {
                idom[b] = new;
                changed = true;
            }
        }
    }
    idom
}

/// The programs of the Coroq's own tests of the same rule (`meetings_tests.rs`).
#[cfg(test)]
mod tests {
    use super::super::{Attr, Cast, Ty, pred};
    use super::*;

    const SYNC: u32 = 1 | 8;
    const WAVE_ANY: u32 = 113;
    const WAVE_READ_FIRST: u32 = 118;

    struct Program {
        m: Module,
        lds: V,
        lane: V,
        some: V,
    }

    fn op(m: &mut Module, b: usize, name: &str, code: u32, ret: Ty, args: &[V]) -> V {
        let mut types = vec![m.int(32)];
        types.extend(args.iter().map(|&a| m.type_of(a)));
        let ty = m.func_ty(ret, types);
        m.ptr(ty);
        let f = m.function(&format!("dx.op.{name}"), ty, Some(Attr::NoUnwind), false);
        let code = m.i32(code);
        m.call(b, f, [&[code], args].concat())
    }

    fn sync(m: &mut Module, b: usize) {
        let (void, mode) = (m.void(), m.i32(SYNC));
        op(m, b, "barrier", BARRIER as u32, void, &[mode]);
    }

    fn program() -> Program {
        let mut m = Module::default();
        let i32t = m.int(32);
        let arr = m.array(8, i32t);
        let lds = m.global("lds", arr, GROUP_SPACE);
        let entry = m.new_block();
        let lane = op(&mut m, entry, "waveGetLaneIndex", WAVE_LANE_INDEX as u32, i32t, &[]);
        let k = m.i32(16);
        let some = m.cmp(entry, pred::IULT, lane, k);
        Program { m, lds, lane, some }
    }

    fn any(p: &mut Program, b: usize) -> V {
        let i1t = p.m.int(1);
        op(&mut p.m, b, "waveAnyTrue", WAVE_ANY, i1t, &[p.some])
    }

    fn both_halves(p: &mut Program, b: usize, half: V) -> V {
        let i32t = p.m.int(32);
        let mine = any(p, b);
        let mine = p.m.cast(b, Cast::ZExt, mine, i32t);
        let cell = p.m.element(b, p.lds, half);
        p.m.store(b, cell, mine);
        sync(&mut p.m, b);
        let (k0, k1) = (p.m.i32(0), p.m.i32(1));
        let [x, y] = [k0, k1].map(|k| {
            let cell = p.m.element(b, p.lds, k);
            p.m.load(b, cell)
        });
        sync(&mut p.m, b);
        let either = p.m.bin(b, Bin::Or, x, y);
        p.m.cmp(b, pred::NE, either, k0)
    }

    fn last_sync(p: &mut Program, b: usize) {
        sync(&mut p.m, b);
        p.m.terminate(b, Term::Ret);
    }

    fn sync_when(p: &mut Program, b: usize, test: V) -> usize {
        let (under, join) = (p.m.new_block(), p.m.new_block());
        p.m.terminate(b, Term::CondBr(test, under, join));
        sync(&mut p.m, under);
        p.m.terminate(under, Term::Br(join));
        join
    }

    fn turns(p: &mut Program, from: usize, most: V, synced: bool) -> (usize, V) {
        let i32t = p.m.int(32);
        let (head, end) = (p.m.new_block(), p.m.new_block());
        p.m.terminate(from, Term::Br(head));
        let turn = p.m.phi(head, i32t);
        if synced {
            sync(&mut p.m, head);
        }
        let (k0, k1) = (p.m.i32(0), p.m.i32(1));
        let next = p.m.bin(head, Bin::Add, turn, k1);
        let more = p.m.cmp(head, pred::IULT, next, most);
        p.m.terminate(head, Term::CondBr(more, head, end));
        p.m.set_phi(turn, vec![(k0, from), (next, head)]);
        (end, next)
    }

    /// The waits `even_syncs` adds, with the ways into each block as its phis have them after it.
    fn evened(p: &mut Program) -> usize {
        let count = |m: &Module| m.blocks.iter().flat_map(|b| &b.body).filter(|&&i| m.group_sync(i)).count();
        let before = count(&p.m);
        let added = p.m.even_syncs(64);
        assert_eq!(count(&p.m), before + added);
        let (_, preds, _) = p.m.analyze();
        for (b, block) in p.m.blocks.iter().enumerate() {
            for &i in &block.phis {
                let Op::Phi(edges) = &p.m.insts[i as usize].op else { panic!("a phi") };
                let mut from: Vec<usize> = edges.iter().map(|e| e.1).collect();
                from.sort_unstable();
                let mut into = preds[b].clone();
                into.sort_unstable();
                assert_eq!(from, into, "the ways into block {b}");
            }
        }
        added
    }

    #[test]
    fn a_wave_that_leaves_syncs_out_is_given_as_many() {
        let mut p = program();
        let i32t = p.m.int(32);
        let test = any(&mut p, 0);
        let (under, join) = (p.m.new_block(), p.m.new_block());
        p.m.terminate(0, Term::CondBr(test, under, join));
        for _ in 0..4 {
            sync(&mut p.m, under);
        }
        p.m.terminate(under, Term::Br(join));
        let picked = p.m.phi(join, i32t);
        let [x, y] = [5, 6].map(|v| p.m.i32(v));
        p.m.set_phi(picked, vec![(x, under), (y, 0)]);
        last_sync(&mut p, join);
        assert_eq!(evened(&mut p), 4);
        assert_eq!(evened(&mut p), 0, "nothing is left to add");
    }

    #[test]
    fn a_test_the_two_waves_have_exchanged_is_one_choice() {
        let mut p = program();
        let k5 = p.m.i32(5);
        let half = p.m.bin(0, Bin::LShr, p.lane, k5);
        let test = both_halves(&mut p, 0, half);
        let end = sync_when(&mut p, 0, test);
        last_sync(&mut p, end);
        assert_eq!(evened(&mut p), 0);
    }

    #[test]
    fn a_wave_that_ends_is_not_held_for_the_syncs_of_the_others() {
        let mut p = program();
        let test = any(&mut p, 0);
        let (gone, on) = (p.m.new_block(), p.m.new_block());
        p.m.terminate(0, Term::CondBr(test, gone, on));
        p.m.terminate(gone, Term::Ret);
        sync(&mut p.m, on);
        last_sync(&mut p, on);
        assert_eq!(evened(&mut p), 0);
    }

    #[test]
    fn a_choice_of_the_whole_group_under_one_of_a_wave_is_evened_too() {
        let mut p = program();
        let k0 = p.m.i32(0);
        let cell = p.m.element(0, p.lds, k0);
        let read = p.m.load(0, cell);
        let whole = p.m.cmp(0, pred::NE, read, k0);
        let own = any(&mut p, 0);
        let (under, join) = (p.m.new_block(), p.m.new_block());
        p.m.terminate(0, Term::CondBr(own, under, join));
        sync(&mut p.m, under);
        let end = sync_when(&mut p, under, whole);
        p.m.terminate(end, Term::Br(join));
        last_sync(&mut p, join);
        assert_eq!(evened(&mut p), 3);
    }

    #[test]
    fn a_loop_that_turns_with_a_sync_is_left_as_it_is() {
        for own in [false, true] {
            let mut p = program();
            let i32t = p.m.int(32);
            let most = if own { op(&mut p.m, 0, "waveReadLaneFirst.i32", WAVE_READ_FIRST, i32t, &[p.lane]) } else { p.m.i32(3) };
            let (end, _) = turns(&mut p, 0, most, true);
            last_sync(&mut p, end);
            assert_eq!(evened(&mut p), 0, "own turns {own}");
        }
    }
}
