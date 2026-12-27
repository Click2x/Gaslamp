// SPDX-License-Identifier: GPL-3.0-or-later
//! Turns a program of the console's graphics processor into one for Vulkan. Each lane of the console becomes one run of the
//! program here: a mask register holds all ones or nothing, for this lane alone. All memory is reached through one table that
//! says where the title's pages lie, so a program may follow any address as it does on the console.
use crate::{gcn::{self, *}, ops::*, spirv::{Build, Id}};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stage { Vertex, Pixel, Compute }
/// All that changes the result besides the code itself.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Ask {
    pub stage: Stage,
    pub user: u32,
    /// compute: which group numbers (3 bits), how many local numbers; group size
    pub groups: u32, pub locals: u32, pub size: [u32; 3],
    /// vertex: several programs in one, that make more of each point: 1 a disc (`disc`), from 3 on a strip of up to so many corners (`strip`)
    pub discs: u32,
    /// vertex: three corners make a rectangle; depth runs from -1
    pub rectangle: bool, pub both_ways: bool,
    /// vertex: it also writes down where each corner went, for `rays`; pixel: its lamps ask with a ray whether they reach the point
    pub record: bool,
    /// vertex: places the pixel program reads that this one does not write; they are filled with 0. pixel: inputs that are there; for each attribute its settings; for each target the kind of numbers (0 none, 1 fractions, 2 whole, 3 whole with sign)
    pub inputs: u32, pub attributes: Vec<u32>, pub targets: [u8; 8], pub depth: bool,
    /// pixel: the targets have more points than the title knows of
    pub big: u8,
    /// for each need of the code: a buffer's form, or a picture's kind
    pub forms: Vec<u32>,
}
/// Picture forms: bits 0-3 type as in the description (9 = 2D ...), bits 4-5 numbers (0 fractions, 1 whole, 2 whole with sign), bit 8 it has more points than the title knows of
pub const BIG: u32 = 1 << 8;
pub const TABLE_SHIFT: u32 = 14;
/// The number of the first page of the title's range.
pub static FIRST: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub struct Shader { pub words: Vec<u32>, #[allow(dead_code)] pub notes: Vec<String> }

/// What goes from corners to points: the places a program writes, or the ones it names for reading.
pub fn passes(code: &[Ins], stage: Stage) -> u32 { code.iter().fold(0, |m, n| match n.what { Do::Export(to @ 32..=63) if stage == Stage::Vertex => m | 1 << (to - 32), Do::Interp(1..) if stage == Stage::Pixel && n.imm < 128 => m | 1 << (n.imm >> 2), _ => m }) }
/// The places that are then truly read: each may be set to another one, or to a fixed number. Beyond the settings it is the one it names.
pub fn reads(names: u32, set: &[u32]) -> u32 { (0..32).filter(|k| names >> k & 1 == 1).map(|k| set.get(k as usize).copied().unwrap_or(k)).filter(|a| a >> 5 & 1 == 0).fold(0, |m, a| m | 1 << (a & 31)) }
struct Make<'a> { /** what one of several programs leaves for the next */ lap: Option<Id>, lap2: Option<Id>, /** which corner of a strip this is, the last one of its triangle, and how many were made */ strip: Option<(Id, Id, Id)>, /** for each part of a way to a lamp: the instruction, the lamp's scalar, where the part and the point's own place are kept */ ways: Vec<(u32, Reg, [Id; 2])>, /** for each lamp: the instruction that fades it, and those places */ fades: Vec<(u32, [Id; 6])>, /** the point's place on the target */ spot: Option<Id>, b: Build, ask: &'a Ask, s: Vec<Option<Id>>, v: Vec<Option<Id>>, scc: Id, u: Id, f: Id, i: Id, bo: Id, void: Id, long: Id, read: Id, write: Id, /** where a word lies on the card; only if a program counts in memory */ find: Option<Id>, /** the buffer now read is a copy on the card */ near: bool, /** lanes that hold scalars put aside: which there are, and our variables for them */ lanes: std::collections::HashSet<(Reg, Reg)>, asides: std::collections::HashMap<(Reg, Reg), Id>, push: Id, out: Vec<Option<Id>>, colors: Vec<Option<Id>>, depth_out: Option<Id>, inputs: Vec<(u32, bool, Id)>, pictures: Vec<(u32, Id, Id)>, sampler: Option<Id>, notes: Vec<String>, group: Option<Id>, flat_ij: Vec<u16> }

type Res<T> = Result<T, String>;
/// How many times as many points a large picture has, across and down.
fn times(level: u8) -> [f32; 2] { crate::looks::scale(level) }

/// `code`: with what fetches the vertices already in its place. The number of needs is that of `gcn::needs` on the same code.
pub fn make(code: &[Ins], which: &[[usize; 2]], ask: &Ask) -> Res<Shader> {
    let mut needs = vec![CapabilityShader, CapabilityInt64, CapabilityPhysicalStorageBufferAddresses, CapabilityRuntimeDescriptorArray, CapabilitySampled1D, CapabilityImage1D, CapabilityStorageImageWriteWithoutFormat, CapabilityStorageImageReadWithoutFormat, CapabilityImageQuery, CapabilityImageGatherExtended, CapabilityDemoteToHelperInvocation];
    if ask.stage == Stage::Pixel && code.iter().any(|n| matches!(n.what, Do::Share(53))) { needs.extend([CapabilityGroupNonUniform, CapabilityGroupNonUniformQuad]); }
    let lamps = if ask.stage == Stage::Pixel && ask.record { needs.push(CapabilityRayQueryKHR); gcn::lamps(code) } else { vec![] };
    let mut b = Build::new(&needs, if lamps.is_empty() { &[] } else { &["SPV_KHR_ray_query"] });
    let (u, f, i, bo, void, long) = (b.u32(), b.f32(), b.i32(), b.bool(), b.void(), b.u64());
    // the numbers pushed with each draw: table of pages, start of the memory, our own numbers for this program
    // and, if corners are written down: where to, the number of the first, how many; for lamps: what rays search, a number that changes, how large a lamp is
    let block = if ask.record { b.block(&[(long, 0), (long, 8), (long, 16), (long, 24), (long, 32), if ask.stage == Stage::Pixel { (f, 40) } else { (u, 40) }, if ask.stage == Stage::Pixel { (f, 44) } else { (u, 44) }], true) } else { b.block(&[(long, 0), (long, 8), (long, 16), (long, 24)], true) };
    let push = b.global(StorageClassPushConstant, block, &[]);
    let (read, write, find) = memory(&mut b, code.iter().any(|n| matches!(n.what, Do::Buffer(48..=59) | Do::Share(61 | 62))));
    let mut m = Make { lap: None, lap2: None, strip: None, ways: vec![], fades: vec![], b, ask, s: vec![None; 128], v: vec![None; 256], scc: 0, u, f, i, bo, void, long, read, write, push, find, near: false, asides: Default::default(), lanes: code.iter().filter(|n| n.what == Do::Vop2(2)).map(|n| (n.dst, n.src[1])).collect(), out: vec![None; 64], colors: vec![None; 8], depth_out: None, spot: None, inputs: vec![], pictures: vec![], sampler: None, notes: vec![], group: None, flat_ij: vec![] };
    for l in &lamps {
        let slot: [Id; 6] = std::array::from_fn(|_| m.b.local(f, None));
        for (k, w) in l.way.iter().enumerate() { m.ways.push((code[*w].place, l.base + k as Reg, [slot[k], slot[k + 3]])); }
        m.fades.push((code[l.fade].place, slot));
    }
    let body = m.b.id();
    m.scc = m.b.local(u, None);
    let vertex = if ask.stage == Stage::Vertex { Some(m.b.id()) } else { None };
    m.start(vertex)?;
    m.all(code, which)?;
    m.b.act(Return, &[]);
    let take: Vec<(Id, Id)> = vertex.map(|v| (u, v)).into_iter().collect();
    m.b.close(body, void, &take);
    let main = m.b.id();
    m.frame(body);
    m.b.act(Return, &[]);
    m.b.close(main, void, &[]);
    let size;
    let (model, modes): (u32, Vec<&[u32]>) = match ask.stage {
        Stage::Vertex => (ExecutionModelVertex, vec![]),
        Stage::Pixel => (ExecutionModelFragment, if m.depth_out.is_some() { vec![&[ExecutionModeOriginUpperLeft], &[ExecutionModeDepthReplacing]] } else { vec![&[ExecutionModeOriginUpperLeft]] }),
        Stage::Compute => { size = [ExecutionModeLocalSize, ask.size[0].max(1), ask.size[1].max(1), ask.size[2].max(1)]; (ExecutionModelGLCompute, vec![&size]) }
    };
    Ok(Shader { words: m.b.finish(model, main, &modes), notes: m.notes })
}

/// Two functions: a word of the title's memory, read and written. Their first parameter is the table's address.
fn memory(b: &mut Build, counts: bool) -> (Id, Id, Option<Id>) {
    let (u, long, void) = (b.u32(), b.u64(), b.void());
    let word = b.block(&[(u, 0)], true);
    let p = b.ptr(StorageClassPhysicalStorageBuffer, word);
    let pu = b.ptr(StorageClassPhysicalStorageBuffer, u);
    let zero = b.c(0);
    let mut one = |writes: bool, only: bool| {
        let id = b.id();
        let a: Vec<Id> = (0..if writes && !only { 5 } else { 4 }).map(|_| b.id()).collect(); // table, memory, low, high, value
        // the page's number: 40 bits of address, pages of 16 KB; 
        let (c14, c18, ff, c14m, two) = (b.c(TABLE_SHIFT), b.c(32 - TABLE_SHIFT), b.c(0xff), b.c(0x3ffc), b.cl(4));
        let lo = b.op(ShiftRightLogical, u, &[a[2], c14]);
        let hi = b.op(BitwiseAnd, u, &[a[3], ff]);
        let hi = b.op(ShiftLeftLogical, u, &[hi, c18]);
        let page = b.op(BitwiseOr, u, &[hi, lo]);
        // the table covers the title's range; one place behind it stands for all other addresses
        let (first, last) = (b.c(FIRST.load(std::sync::atomic::Ordering::Relaxed)), b.c(crate::arena::PAGES));
        let page = b.op(ISub, u, &[page, first]);
        let page = b.ext(u, GUMin, &[page, last]);
        let wide = b.op(UConvert, long, &[page]);
        let at = b.op(IMul, long, &[wide, two]);
        let at = b.op(IAdd, long, &[a[0], at]);
        let e = b.op(ConvertUToPtr, p, &[at]);
        let e = b.op(AccessChain, pu, &[e, zero]);
        let e = b.op(Load, u, &[e, 2, 4]);
        // what is not there leads to an empty page for reading and to another, never read, for writing
        let e = if writes { let (no, one, bo) = (b.c(crate::arena::NOWHERE), b.c(1), b.bool()); let is = b.op(IEqual, bo, &[e, no]); let other = b.op(IAdd, u, &[no, one]); b.op(Select, u, &[is, other, e]) } else { e };
        let e = b.op(UConvert, long, &[e]);
        let s = b.cl(1 << TABLE_SHIFT);
        let e = b.op(IMul, long, &[e, s]);
        let off = b.op(BitwiseAnd, u, &[a[2], c14m]);
        let off = b.op(UConvert, long, &[off]);
        let at = b.op(IAdd, long, &[a[1], e]);
        let at = b.op(IAdd, long, &[at, off]);
        let q = if only { 0 } else { let q = b.op(ConvertUToPtr, p, &[at]); b.op(AccessChain, pu, &[q, zero]) };
        if only { b.act(ReturnValue, &[at]); } else if writes { b.act(Store, &[q, a[4], 2, 4]); b.act(Return, &[]); } else { let v = b.op(Load, u, &[q, 2, 4]); b.act(ReturnValue, &[v]); }
        let take: Vec<(Id, Id)> = a.iter().enumerate().map(|(k, i)| (if k < 2 { long } else { u }, *i)).collect();
        b.close(id, if only { long } else if writes { void } else { u }, &take);
        id
    };
    (one(false, false), one(true, false), counts.then(|| one(true, true)))
}

impl Make<'_> {
    // ---- small helpers
    fn c(&mut self, v: u32) -> Id { self.b.c(v) }
    fn cf(&mut self, v: f32) -> Id { self.b.cf(v) }
    fn uf(&mut self, v: Id) -> Id { self.b.op(Bitcast, self.f, &[v]) }
    fn fu(&mut self, v: Id) -> Id { self.b.op(Bitcast, self.u, &[v]) }
    fn iu(&mut self, v: Id) -> Id { self.b.op(Bitcast, self.u, &[v]) }
    fn ui(&mut self, v: Id) -> Id { self.b.op(Bitcast, self.i, &[v]) }
    fn u2(&mut self, op: u32, a: Id, b: Id) -> Id { self.b.op(op, self.u, &[a, b]) }
    fn f2(&mut self, op: u32, a: Id, b: Id) -> Id { self.b.op(op, self.f, &[a, b]) }
    fn b2(&mut self, op: u32, a: Id, b: Id) -> Id { self.b.op(op, self.bo, &[a, b]) }
    fn e(&mut self, what: u32, a: &[Id]) -> Id { self.b.ext(self.f, what, a) }
    fn pick(&mut self, c: Id, a: Id, b: Id) -> Id { self.b.op(Select, self.u, &[c, a, b]) }
    fn mask(&mut self, c: Id) -> Id { let (a, b) = (self.c(u32::MAX), self.c(0)); self.pick(c, a, b) }
    fn bit(&mut self, c: Id) -> Id { let (a, b) = (self.c(1), self.c(0)); self.pick(c, a, b) }
    fn any(&mut self, v: Id) -> Id { let z = self.c(0); self.b2(INotEqual, v, z) }
    fn field(&mut self, v: Id, at: u32, n: u32) -> Id { let (a, n) = (self.c(at), self.c(n)); self.b.op(BitFieldUExtract, self.u, &[v, a, n]) }
    fn note(&mut self, s: &str) { if !self.notes.iter().any(|n| n == s) { self.notes.push(s.into()); } }

    // ---- registers
    fn sv(&mut self, r: usize) -> Id { if self.s[r].is_none() { let z = self.c(0); let v = self.b.local(self.u, Some(z)); self.s[r] = Some(v); } self.s[r].unwrap() }
    fn vv(&mut self, r: usize) -> Id { let r = r & 255; if self.v[r].is_none() { let z = self.c(0); let v = self.b.local(self.u, Some(z)); self.v[r] = Some(v); } self.v[r].unwrap() }
    fn set_s(&mut self, r: Reg, v: Id) { let p = self.sv(r as usize & 127); self.b.store(p, v); }
    fn get(&mut self, r: Reg, lit: u32) -> Id {
        match r {
            0..=127 => { let p = self.sv(r as usize); self.b.load(self.u, p) }
            128..=192 => self.c(r as u32 - 128),
            193..=208 => self.c((192 - r as i32) as u32),
            240..=247 => self.c([0.5f32, -0.5, 1.0, -1.0, 2.0, -2.0, 4.0, -4.0][r as usize - 240].to_bits()),
            251 => { let v = self.get(VCC, 0); let z = self.c(0); let e = self.b2(IEqual, v, z); self.bit(e) }
            252 => { let v = self.get(EXEC, 0); let z = self.c(0); let e = self.b2(IEqual, v, z); self.bit(e) }
            253 => self.b.load(self.u, self.scc),
            255 => self.c(lit),
            256.. => { let p = self.vv(r as usize - 256); self.b.load(self.u, p) }
            _ => { self.note(&format!("an operand that is not known: {r}")); self.c(0) }
        }
    }
    /// The two halves of a 64-bit operand.
    fn get2(&mut self, r: Reg, lit: u32) -> (Id, Id) {
        match r { 0..=126 | 256.. => (self.get(r, lit), self.get(r + 1, lit)), 193..=208 => (self.get(r, lit), self.c(u32::MAX)), _ => (self.get(r, lit), self.c(0)) }
    }
    fn active(&mut self) -> Id { let e = self.get(EXEC, 0); self.any(e) }
    fn set_v(&mut self, r: usize, v: Id) {
        let p = self.vv(r);
        let old = self.b.load(self.u, p);
        let e = self.active();
        let v = self.pick(e, v, old);
        self.b.store(p, v);
    }
    fn set_mask(&mut self, r: Reg, c: Id) { let e = self.active(); let c = self.b2(LogicalAnd, c, e); let v = self.mask(c); self.set_s(r, v); self.set_s(r + 1, v); }
    fn set_scc(&mut self, c: Id) { let v = self.bit(c); let p = self.scc; self.b.store(p, v); }
    fn pushed(&mut self, k: u32) -> Id { let p = self.b.ptr(StorageClassPushConstant, self.long); let k = self.c(k); let push = self.push; let p = self.b.op(AccessChain, p, &[push, k]); self.b.load(self.long, p) }
    /// A word of our own numbers for this program: 16 registers the title set, then one for each need, then further ones.
    fn own(&mut self, k: u32) -> Id {
        // where programs are merged, the first one's own 16 stand behind those of the main one
        let k = if self.ask.discs > 0 && k >= 16 { k + 16 } else { k };
        self.given(k)
    }
    fn given(&mut self, k: u32) -> Id {
        let base = self.pushed(if self.ask.stage == Stage::Pixel { 3 } else { 2 });
        let o = self.b.cl(4 * k as u64);
        let at = self.b.op(IAdd, self.long, &[base, o]);
        self.straight(at)
    }
    /// A word at an address of the card itself.
    fn straight(&mut self, at: Id) -> Id {
        let block = if let Some(g) = self.group { g } else { let g = self.b.block(&[(self.u, 0)], true); self.group = Some(g); g };
        let (p, pu, z) = (self.b.ptr(StorageClassPhysicalStorageBuffer, block), self.b.ptr(StorageClassPhysicalStorageBuffer, self.u), self.c(0));
        let q = self.b.op(ConvertUToPtr, p, &[at]);
        let q = self.b.op(AccessChain, pu, &[q, z]);
        self.b.op(Load, self.u, &[q, 2, 4])
    }
    fn word(&mut self, lo: Id, hi: Id) -> Id {
        if self.near {
            let v2 = self.b.vec(self.u, 2); let v = self.b.op(CompositeConstruct, v2, &[lo, hi]); let at = self.b.op(Bitcast, self.long, &[v]);
            return self.straight(at);
        }
        let (t, m) = (self.pushed(0), self.pushed(1)); let f = self.read; self.b.op(FunctionCall, self.u, &[f, t, m, lo, hi])
    }
    fn put_word(&mut self, lo: Id, hi: Id, v: Id) { let (t, m) = (self.pushed(0), self.pushed(1)); let f = self.write; self.b.op(FunctionCall, self.void, &[f, t, m, lo, hi, v]); }
    fn add64(&mut self, lo: Id, hi: Id, by: Id) -> (Id, Id) {
        let p = self.b.pair();
        let r = self.b.op(IAddCarry, p, &[lo, by]);
        let (l, c) = (self.b.op(CompositeExtract, self.u, &[r, 0]), self.b.op(CompositeExtract, self.u, &[r, 1]));
        (l, self.u2(IAdd, hi, c))
    }

    // ---- what the registers hold at the start
    fn start(&mut self, vertex: Option<Id>) -> Res<()> {
        // the first of merged programs finds its lists by its own numbers, not by those of the main one
        if self.ask.discs > 0 { for k in 0..16 { let v = self.given(16 + k); self.set_s(k as Reg, v); } }
        else { for k in 0..self.ask.user.min(16) { let v = self.own(k); self.set_s(k as Reg, v); } }
        let all = self.c(u32::MAX);
        self.set_s(EXEC, all); self.set_s(EXEC + 1, all);
        let v3 = self.b.vec(self.u, 3);
        match self.ask.stage {
            Stage::Vertex => {
                let mut v = vertex.unwrap();
                let mut nth = None;
                if self.ask.discs > 0 {
                    for k in 0..self.ask.user.min(16) { let v = self.own(k); self.set_s(gcn::SECOND + k as Reg, v); }
                    let (n, three, twelve) = (self.c(corners(self.ask.discs)), self.c(3), self.c(12));
                    let corner = self.u2(UMod, v, n);
                    v = self.u2(UDiv, v, n);
                    // when the card counts them itself, each point is a copy of its corners (`draw::counted`)
                    let copy = self.b.global(StorageClassInput, self.i, &[&[DecorationBuiltIn, BuiltInInstanceIndex]]);
                    let copy = self.b.load(self.i, copy); let copy = self.iu(copy);
                    v = self.u2(IAdd, v, copy); nth = Some(copy);
                    let p = self.vv(253); self.b.store(p, v);
                    let (t, j) = (self.u2(UDiv, corner, three), self.u2(UMod, corner, three));
                    if self.ask.discs > 1 {
                        // each three neighbours of the strip are a triangle; every other one goes round the other way
                        let (one, two) = (self.c(1), self.c(2));
                        let odd = self.u2(BitwiseAnd, t, one); let odd = self.any(odd); let not = self.any(j);
                        let turned = self.u2(ISub, three, j); let turned = self.pick(not, turned, j); let j = self.pick(odd, turned, j);
                        let zero = self.c(0);
                        let (corner, last, made) = (self.u2(IAdd, t, j), self.u2(IAdd, t, two), self.b.local(self.u, Some(zero)));
                        self.strip = Some((corner, last, made));
                    }
                    // corner 0 of each triangle is the middle; the others go round the square, three steps to a side
                    let (zero, one, two) = (self.c(0), self.c(1), self.c(2));
                    let last = self.b2(IEqual, j, two); let more = self.pick(last, one, zero);
                    let k = self.u2(IAdd, t, more); let k = self.u2(UMod, k, twelve);
                    let (side, step) = (self.u2(UDiv, k, three), self.u2(UMod, k, three));
                    let step = self.b.op(ConvertUToF, self.f, &[step]); let third = self.cf(1.0 / 3.0); let way = self.f2(FMul, step, third);
                    let (none, full, half) = (self.cf(0.0), self.cf(1.0), self.cf(0.5));
                    let back = self.f2(FSub, full, way);
                    let is: [Id; 3] = [zero, one, two].map(|s| self.b2(IEqual, side, s));
                    let middle = self.b2(IEqual, j, zero);
                    for (r, [a, b, c, d]) in [(254, [way, full, back, none]), (255, [none, way, full, back])] {
                        let mut x = d;
                        for (i, y) in [(2, c), (1, b), (0, a)] { x = self.b.op(Select, self.f, &[is[i], y, x]); }
                        let x = self.b.op(Select, self.f, &[middle, half, x]);
                        let x = self.fu(x); let p = self.vv(r); self.b.store(p, x);
                    }
                }
                let p = self.vv(0); self.b.store(p, v);
                let n = if nth.is_some() { self.c(0) } else {
                    let n = self.b.global(StorageClassInput, self.i, &[&[DecorationBuiltIn, BuiltInInstanceIndex]]);
                    let n = self.b.load(self.i, n); self.iu(n)
                };
                let p = self.vv(3); self.b.store(p, n);
            }
            Stage::Compute => {
                let g = self.b.global(StorageClassInput, v3, &[&[DecorationBuiltIn, BuiltInWorkgroupId]]);
                let g = self.b.load(v3, g);
                let mut at = self.ask.user as Reg;
                for k in 0..3 { if self.ask.groups >> k & 1 == 1 { let x = self.b.op(CompositeExtract, self.u, &[g, k]); self.set_s(at, x); at += 1; } }
                let l = self.b.global(StorageClassInput, v3, &[&[DecorationBuiltIn, BuiltInLocalInvocationId]]);
                let l = self.b.load(v3, l);
                for k in 0..=self.ask.locals.min(2) { let x = self.b.op(CompositeExtract, self.u, &[l, k]); let p = self.vv(k as usize); self.b.store(p, x); }
            }
            Stage::Pixel => {
                let mut at = 0usize;
                for k in 0..16u32 {
                    let words = [2, 2, 2, 3, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1][k as usize];
                    if self.ask.inputs >> k & 1 == 0 { continue; }
                    if (4..7).contains(&k) { self.flat_ij.push(at as u16); }
                    if (8..12).contains(&k) {
                        let p = self.spot();
                        let mut x = self.b.op(CompositeExtract, self.f, &[p, k - 8]);
                        if self.ask.big > 0 && k < 10 { let s = self.cf(1.0 / times(self.ask.big)[k as usize - 8]); x = self.f2(FMul, x, s); }
                        if k == 11 { let one = self.cf(1.0); x = self.f2(FDiv, one, x); }
                        let x = self.fu(x); let p = self.vv(at); self.b.store(p, x);
                    } else if k == 12 {
                        let p = self.b.global(StorageClassInput, self.bo, &[&[DecorationBuiltIn, BuiltInFrontFacing]]);
                        let x = self.b.load(self.bo, p); let x = self.mask(x); let p = self.vv(at); self.b.store(p, x);
                    } else if k > 12 { self.note("an input of a pixel program that is not written yet"); }
                    at += words;
                }
            }
        }
        Ok(())
    }

    /// The outer function: calls the program and hands its results over.
    fn frame(&mut self, body: Id) {
        if self.ask.stage != Stage::Vertex { let v = self.void; self.b.op(FunctionCall, v, &[body]); return; }
        let v4 = self.b.vec(self.f, 4);
        let n = self.b.global(StorageClassInput, self.i, &[&[DecorationBuiltIn, BuiltInVertexIndex]]);
        let n = self.b.load(self.i, n); let n = self.iu(n);
        let position = self.b.global(StorageClassOutput, v4, &[&[DecorationBuiltIn, BuiltInPosition], &[DecorationInvariant]]);
        let used: Vec<(usize, Id)> = (0..64).filter_map(|k| self.out[k].map(|o| (k, o))).collect();
        let to: Vec<Id> = used.iter().map(|(k, _)| match k { 12 => position, 13..=15 => 0, _ => self.b.global(StorageClassOutput, v4, &[&[DecorationLocation, *k as u32 - 32]]) }).collect();
        for k in 0..32usize {
            if self.ask.inputs >> k & 1 == 0 || self.out[32 + k].is_some() { continue; }
            let (o, zero) = (self.b.global(StorageClassOutput, v4, &[&[DecorationLocation, k as u32]]), self.cf(0.0));
            let zero = self.b.op(CompositeConstruct, v4, &[zero; 4]);
            self.b.store(o, zero);
        }
        let void = self.void;
        if self.ask.rectangle {
            // the fourth corner lies opposite of the first: second + third - first
            let (zero, one, two) = (self.c(0), self.c(1), self.c(2));
            let mut parts = vec![];
            for corner in [zero, one, two] { self.b.op(FunctionCall, void, &[body, corner]); parts.push(used.iter().map(|(_, o)| self.b.load(v4, *o)).collect::<Vec<_>>()); }
            // which of the three this one is, or the fourth
            let is: Vec<Id> = [zero, one, two].iter().map(|c| self.b2(IEqual, n, *c)).collect();
            let b4 = self.b.vec(self.bo, 4);
            for (j, (_, o)) in used.iter().enumerate() {
                let s = self.b.op(FAdd, v4, &[parts[1][j], parts[2][j]]);
                let mut x = self.b.op(FSub, v4, &[s, parts[0][j]]);
                for c in 0..3 { let w = self.b.op(CompositeConstruct, b4, &[is[c]; 4]); x = self.b.op(Select, v4, &[w, parts[c][j], x]); }
                self.b.store(*o, x);
            }
        } else { self.b.op(FunctionCall, void, &[body, n]); }
        for ((k, o), to) in used.iter().zip(&to) {
            if *to == 0 { continue; }
            let mut x = self.b.load(v4, *o);
            if *k == 12 && self.ask.record { self.record(n, x); }
            if *k == 12 && self.ask.both_ways {
                let (z, w) = (self.b.op(CompositeExtract, self.f, &[x, 2]), self.b.op(CompositeExtract, self.f, &[x, 3]));
                let s = self.f2(FAdd, z, w); let h = self.cf(0.5); let z = self.f2(FMul, s, h);
                x = self.b.op(CompositeInsert, v4, &[z, x, 2]);
            }
            self.b.store(*to, x);
        }
    }

    /// Writes down where a corner went: across, down and how far away.
    fn record(&mut self, n: Id, x: Id) {
        let to = self.pushed(4);
        let word = |m: &mut Self, k: u32| { let p = m.b.ptr(StorageClassPushConstant, m.u); let k = m.c(k); let push = m.push; let p = m.b.op(AccessChain, p, &[push, k]); m.b.load(m.u, p) };
        let (first, many) = (word(self, 5), word(self, 6));
        let slot = self.u2(ISub, n, first);
        let inside = self.b2(ULessThan, slot, many);
        let (f, u, long) = (self.f, self.u, self.long);
        self.b.when(inside, |b| {
            let block = b.block(&[(f, 0), (f, 4), (f, 8)], true);
            let (p, one) = (b.ptr(StorageClassPhysicalStorageBuffer, block), b.ptr(StorageClassPhysicalStorageBuffer, f));
            let step = b.c(12); let o = b.op(IMul, u, &[slot, step]); let o = b.op(UConvert, long, &[o]);
            let at = b.op(IAdd, long, &[to, o]); let at = b.op(ConvertUToPtr, p, &[at]);
            for (k, part) in [0, 1, 3].into_iter().enumerate() { let v = b.op(CompositeExtract, f, &[x, part]); let k = b.c(k as u32); let q = b.op(AccessChain, one, &[at, k]); b.act(Store, &[q, v, 2, 4]); }
        });
    }

    // ---- the run of the program
    fn all(&mut self, code: &[Ins], which: &[[usize; 2]]) -> Res<()> {
        // a jump forward over instructions that no lane would do changes nothing: each of them looks at the mask itself.
        // Not so if there is another jump among them: then it may be the only way out of a loop
        let jumps = |a: u32, b: u32| code.iter().any(|m| m.place > a && m.place < b && matches!(m.what, Do::Sopp(1 | 2 | 4..=9)));
        let real = |n: &Ins| match n.what { Do::Sopp(8) => target(n) <= n.place || jumps(n.place, target(n)), Do::Sopp(2 | 4..=7 | 9) => true, _ => false };
        if !code.iter().any(real) {
            for (n, w) in code.iter().zip(which) { if matches!(n.what, Do::Sopp(1)) { break; } self.one(n, *w).map_err(|e| format!("{e} at {:#x}", n.place * 4))?; }
            return Ok(());
        }
        let mut starts: Vec<u32> = vec![code[0].place];
        for (k, n) in code.iter().enumerate() { if real(n) { starts.push(target(n)); if let Some(m) = code.get(k + 1) { starts.push(m.place); } } if matches!(n.what, Do::Sopp(1)) { if let Some(m) = code.get(k + 1) { starts.push(m.place); } } }
        starts.sort(); starts.dedup();
        starts.retain(|s| code.iter().any(|n| n.place == *s));
        let (first, end) = (self.c(starts[0]), self.c(u32::MAX));
        let pc = self.b.local(self.u, None);
        self.b.store(pc, first);
        let l: Vec<Id> = (0..6).map(|_| self.b.id()).collect(); // head, choice, after the choice, again, over, other
        self.b.act(Branch, &[l[0]]);
        self.b.label(l[0]);
        self.b.act(LoopMerge, &[l[4], l[3], 0]); self.b.act(Branch, &[l[1]]);
        self.b.label(l[1]);
        let at = self.b.load(self.u, pc);
        let labels: Vec<Id> = starts.iter().map(|_| self.b.id()).collect();
        self.b.act(SelectionMerge, &[l[2], 0]);
        let mut w = vec![at, l[5]]; for (s, l) in starts.iter().zip(&labels) { w.push(*s); w.push(*l); }
        self.b.act(Switch, &w);
        self.b.label(l[5]); self.b.store(pc, end); self.b.act(Branch, &[l[2]]);
        for (j, s) in starts.iter().enumerate() {
            self.b.label(labels[j]);
            let stop = starts.get(j + 1).copied().unwrap_or(u32::MAX);
            let mut next = self.c(stop);
            for (n, w) in code.iter().zip(which).filter(|(n, _)| n.place >= *s && n.place < stop) {
                if matches!(n.what, Do::Sopp(1)) { next = end; break; }
                if real(n) {
                    let to = self.c(target(n));
                    let Do::Sopp(op) = n.what else { unreachable!() };
                    let of = match op { 4 | 5 => 253, 6 | 7 => VCC, _ => EXEC };
                    next = if op == 2 { to } else { let v = self.get(of, 0); let z = self.c(0); let c = self.b2(if op & 1 == 1 { INotEqual } else { IEqual }, v, z); self.pick(c, to, next) };
                    break;
                }
                self.one(n, *w).map_err(|e| format!("{e} at {:#x}", n.place * 4))?;
            }
            self.b.store(pc, next);
            self.b.act(Branch, &[l[2]]);
        }
        self.b.label(l[2]); self.b.act(Branch, &[l[3]]);
        self.b.label(l[3]);
        let at = self.b.load(self.u, pc);
        let more = self.b2(INotEqual, at, end);
        self.b.act(BranchConditional, &[more, l[0], l[4]]);
        self.b.label(l[4]);
        Ok(())
    }

    fn one(&mut self, n: &Ins, w: [usize; 2]) -> Res<()> {
        self.plain(n, w)?;
        for k in 0..self.ways.len() {
            let (place, s, to) = self.ways[k];
            if place != n.place { continue; }
            let way = self.get(256 + (n.dst & 255), 0); let way = self.uf(way);
            let lamp = self.get(s, 0); let lamp = self.uf(lamp);
            let here = self.f2(FSub, lamp, way);
            self.b.store(to[0], way); self.b.store(to[1], here);
        }
        for k in 0..self.fades.len() { let (place, slot) = self.fades[k]; if place == n.place { self.shadow(n.dst, slot); } }
        Ok(())
    }
    /// What fades a lamp with the distance runs from 0 at the lamp to 1 at its reach. Where something stands between, it is made 1.
    fn shadow(&mut self, dst: Reg, slot: [Id; 6]) {
        let fade = self.get(256 + (dst & 255), 0); let fade = self.uf(fade);
        // nor at the very edge of its reach, where so little light is left that a shadow could not be seen
        let turn = { let p = self.b.ptr(StorageClassPushConstant, self.f); let k = self.c(5); let push = self.push; let p = self.b.op(AccessChain, p, &[push, k]); self.b.load(self.f, p) };
        // whole numbers on top of the turn say that the card is late: then that edge begins sooner
        let edge = { let (all, step) = (self.cf(0.93), self.cf(-0.13)); let n = self.e(GFloor, &[turn]); let n = self.f2(FMul, n, step); self.f2(FAdd, all, n) };
        let (near, on) = (self.b2(FOrdLessThan, fade, edge), self.active());
        let near = self.b2(LogicalAnd, near, on);
        let kept = self.b.local(self.f, None);
        self.b.store(kept, fade);
        let (world, size) = (self.pushed(4), { let p = self.b.ptr(StorageClassPushConstant, self.f); let k = self.c(6); let push = self.push; let p = self.b.op(AccessChain, p, &[push, k]); self.b.load(self.f, p) });
        let spot = self.spot();
        let (f, u, bo) = (self.f, self.u, self.bo);
        self.b.when(near, |b| {
            let v3 = b.vec(f, 3);
            let at: Vec<Id> = slot.iter().map(|p| b.load(f, *p)).collect();
            let (way, here) = (b.op(CompositeConstruct, v3, &at[..3]), b.op(CompositeConstruct, v3, &at[3..]));
            // a place on the lamp, another for each point and picture: soft edges, once several pictures come together
            let (x, y) = (b.op(CompositeExtract, f, &[spot, 0]), b.op(CompositeExtract, f, &[spot, 1]));
            let part = |b: &mut Build, kx: f32, ky: f32, plus: f32| {
                let (kx, ky, plus, big, half, two) = (b.cf(kx), b.cf(ky), b.cf(plus), b.cf(52.982_918), b.cf(0.5), b.cf(2.0));
                let (p, q) = (b.op(FMul, f, &[x, kx]), b.op(FMul, f, &[y, ky]));
                let s = b.op(FAdd, f, &[p, q]); let s = b.ext(f, GFract, &[s]); let s = b.op(FMul, f, &[s, big]);
                let t = b.op(FAdd, f, &[turn, plus]); let s = b.op(FAdd, f, &[s, t]); let s = b.ext(f, GFract, &[s]);
                let s = b.op(FSub, f, &[s, half]); let s = b.op(FMul, f, &[s, two]); b.op(FMul, f, &[s, size])
            };
            // (interleaved gradient noise, Jimenez 2014)
            let off = [part(b, 0.067_110_56, 0.005_837_15, 0.0), part(b, 0.005_837_15, 0.067_110_56, 0.37), part(b, 0.052_35, 0.041_97, 0.71)];
            let off = b.op(CompositeConstruct, v3, &off);
            let way = b.op(FAdd, v3, &[way, off]);
            let long = b.ext(f, GLength, &[way]);
            let least = b.cf(1e-3); let long = b.ext(f, GNMax, &[long, least]);
            let dir = b.op(CompositeConstruct, v3, &[long; 3]); let dir = b.op(FDiv, v3, &[way, dir]);
            // off the surface, more so far away; and not into the lamp's own body
            let z = at[5]; let (k, k0, body) = (b.cf(0.002), b.cf(0.02), b.cf(0.45));
            let start = b.op(FMul, f, &[z, k]); let start = b.op(FAdd, f, &[start, k0]);
            let end = b.op(FSub, f, &[long, body]);
            let room = b.op(FOrdLessThan, bo, &[start, end]);
            b.when(room, |b| {
                let (kind, query) = (b.kind(TypeAccelerationStructureKHR, &[]), b.kind(TypeRayQueryKHR, &[]));
                let q = b.local(query, None);
                let w = b.op(ConvertUToAccelerationStructureKHR, kind, &[world]);
                let (flags, mask) = (b.c(1 | 4), b.c(0xff)); // all is solid, and the first thing met is enough
                b.act(RayQueryInitializeKHR, &[q, w, flags, mask, here, start, dir, end]);
                b.op(RayQueryProceedKHR, bo, &[q]);
                let last = b.ci(1); let (what, none) = (b.op(RayQueryGetIntersectionTypeKHR, u, &[q, last]), b.c(0));
                let hit = b.op(INotEqual, bo, &[what, none]);
                // not all of the light goes: many lamps were placed to brighten a corner from behind furniture, and it would be black
                let (keep, lost) = (b.cf(0.6), b.cf(0.4)); let dim = b.op(FMul, f, &[fade, keep]); let dim = b.op(FAdd, f, &[dim, lost]);
                let v = b.op(Select, f, &[hit, dim, fade]);
                b.store(kept, v);
            });
        });
        let v = self.b.load(self.f, kept); let v = self.fu(v);
        self.set_v(dst as usize, v);
    }
    fn plain(&mut self, n: &Ins, w: [usize; 2]) -> Res<()> {
        match n.what {
            Do::Sopp(0 | 10 | 12..=15 | 19..=22 | 1 | 8) => Ok(()),
            Do::Sopp(16) => {
                // one more corner is done, the strip ends here and another may begin, or both
                if let (Some((_, last, made)), 2) = (self.strip, n.imm & 15) {
                    let e = self.active(); let (one, zero) = (self.c(1), self.c(0));
                    if n.imm & 0x20 != 0 { let was = self.b.load(self.u, made); let more = self.pick(e, one, zero); let now = self.u2(IAdd, was, more); self.b.store(made, now); }
                    if n.imm & 0x10 != 0 {
                        // our triangle has corners on both sides of the end: there is none, however many corners still come
                        let was = self.b.load(self.u, made); let left = self.u2(ISub, last, was);
                        let across = self.b2(ULessThanEqual, left, one); let across = self.pick(across, one, zero); let across = self.pick(e, across, zero); let across = self.any(across);
                        let never = self.c(0x8000_0000); let now = self.pick(across, never, was);
                        self.b.store(made, now);
                    }
                }
                Ok(())
            }
            Do::Lap(way) => {
                let (corner, last, made) = self.strip.ok_or("numbers for a strip outside of one")?;
                let many = self.ask.discs;
                let array = |m: &mut Self, corners: bool, n: u32| { let old = if corners { m.lap2 } else { m.lap }; old.unwrap_or_else(|| { let t = m.b.array(m.u, Some(n), None); let a = m.b.local(t, None); if corners { m.lap2 = Some(a) } else { m.lap = Some(a) }; a }) };
                let (all, room) = if way < 2 { (array(self, false, 64), 64) } else { (array(self, true, 33), 33) };
                let k = self.c(n.imm);
                let v = if n.flags & OFFEN != 0 { self.get(n.src[0] + 256, 0) } else { self.c(0) };
                let far = self.get(n.src[1], n.lit);
                let mut ours = None;
                let i = match way {
                    // the console keeps 64 points side by side: from one number to the next it is 4 bytes when written, 256 when read
                    0 => { let two = self.c(2); self.u2(ShiftRightLogical, k, two) }
                    1 => { let i = self.u2(IAdd, far, k); let i = self.u2(IAdd, i, v); let e = self.c(8); self.u2(ShiftRightLogical, i, e) }
                    // the title's program makes all corners each time, but this run is for one: only that is kept. With room for all 40 of them
                    // (5 KB for each lane) the driver put 780 MB of the card aside, for as many lanes as can run at once
                    2 => {
                        let i = self.u2(IAdd, v, k); let two = self.c(2); let i = self.u2(ShiftRightLogical, i, two);
                        let m = self.c(many); let which = self.u2(UMod, i, m); ours = Some(self.b2(IEqual, which, corner)); self.u2(UDiv, i, m)
                    }
                    _ => { let i = self.u2(IAdd, far, k); let s = self.c(64 * many); self.u2(UDiv, i, s) }
                };
                let most = self.c(room - 1);
                let i = self.b.ext(self.u, GUMin, &[i, most]);
                let p = self.b.ptr(StorageClassFunction, self.u); let p = self.b.op(AccessChain, p, &[all, i]);
                if way & 1 == 0 {
                    let new = self.get(n.dst + 256, 0); let e = self.active(); let e = match ours { Some(o) => self.b2(LogicalAnd, e, o), None => e };
                    let old = self.b.load(self.u, p); let x = self.pick(e, new, old); self.b.store(p, x);
                } else {
                    let mut x = self.b.load(self.u, p);
                    // a triangle that was not made is nothing: all its corners are 0
                    if way == 3 { let made = self.b.load(self.u, made); let there = self.b2(SLessThan, last, made); let zero = self.c(0); x = self.pick(there, x, zero); }
                    self.set_v(n.dst as usize, x);
                }
                Ok(())
            }
            Do::Sop1(0x20 | 0x21) => Ok(()), // the call that fetches vertices, already in its place, and its way back
            Do::Sop1(op) => self.sop1(op, n),
            Do::Sop2(op) => self.sop2(op, n),
            Do::Sopk(op) => {
                let k = self.c(n.imm);
                let d = self.get(n.dst, 0);
                match op {
                    0 => self.set_s(n.dst, k),
                    2 => { let s = self.get(253, 0); let s = self.any(s); let v = self.pick(s, k, d); self.set_s(n.dst, v); }
                    3..=14 => { let k = if op >= 9 { self.c(n.imm & 0xffff) } else { k }; let c = self.b2(SCMP[op as usize - 3], d, k); self.set_scc(c); }
                    15 => { let v = self.u2(IAdd, d, k); self.set_s(n.dst, v); }
                    16 => { let v = self.u2(IMul, d, k); self.set_s(n.dst, v); }
                    19 | 21 => {}
                    _ => return Err(format!("scalar operation with a number, {op}")),
                }
                Ok(())
            }
            Do::Sopc(op) => {
                let (a, b) = (self.get(n.src[0], n.lit), self.get(n.src[1], n.lit));
                let c = match op {
                    0..=11 => self.b2(SCMP[op as usize], a, b),
                    12 | 13 => { let x = self.u2(ShiftRightLogical, a, b); let one = self.c(1); let x = self.u2(BitwiseAnd, x, one); let k = self.c(op as u32 - 12); self.b2(IEqual, x, k) }
                    _ => return Err(format!("scalar compare {op}")),
                };
                self.set_scc(c);
                Ok(())
            }
            Do::Smrd(op) => {
                let count = 1u32 << (op & 7);
                if w[0] != usize::MAX {
                    let first = 16 + 2 * self.ask.forms.len() as u32 + w[0] as u32;
                    let got: Vec<Id> = (0..count).map(|k| self.own(first + k)).collect();
                    for (k, v) in got.into_iter().enumerate() { self.set_s(n.dst + k as Reg, v); }
                    return Ok(());
                }
                self.near = false;
                if op > 12 || op == 5 || op == 6 || op == 7 { return if op == 31 || op == 29 { Ok(()) } else { Err(format!("scalar load {op}")) }; }
                let (lo, hi) = (self.get(n.at, 0), self.get(n.at + 1, 0));
                let four = self.c(!3); let lo = self.u2(BitwiseAnd, lo, four);
                let off = self.get(n.src[0], n.lit);
                let mut got = vec![];
                for k in 0..count { let i = self.c(n.imm + 4 * k); let o = self.u2(IAdd, off, i); let (l, h) = self.add64(lo, hi, o); got.push(self.word(l, h)); }
                for (k, v) in got.into_iter().enumerate() { self.set_s(n.dst + k as Reg, v); }
                Ok(())
            }
            Do::Vopc(op) => self.compare(op, n),
            Do::Vop1(op) => self.vop1(op, n),
            Do::Vop2(op) => self.vop2(op, n),
            Do::Vop3(op) => self.vop3(op, n),
            Do::Interp(op) => {
                if op == 0 { return Ok(()); }
                let (at, part) = (n.imm >> 2, n.imm & 3);
                let set = self.ask.attributes.get(at as usize).copied().unwrap_or(at);
                if set >> 5 & 1 == 1 { let v = self.cf(match (set >> 8 & 3, part) { (0, _) | (1, 0..=2) | (2, 3) => 0.0, _ => 1.0 }); let v = self.fu(v); self.set_v(n.dst as usize, v); return Ok(()); }
                let (place, flat) = (set & 31, set >> 10 & 1 == 1 || op == 2);
                let straight = !flat && self.flat_ij.iter().any(|r| n.src[0] == *r || n.src[0] == *r + 1);
                let var = match self.inputs.iter().find(|x| x.0 == place) { Some(x) => x.2, None => {
                    let v4 = self.b.vec(self.f, 4);
                    let mut m: Vec<&[u32]> = vec![]; let l = [DecorationLocation, place]; m.push(&l);
                    if flat { m.push(&[DecorationFlat]); } else if straight { m.push(&[DecorationNoPerspective]); }
                    let v = self.b.global(StorageClassInput, v4, &m); self.inputs.push((place, flat, v)); v
                } };
                let (p, k) = (self.b.ptr(StorageClassInput, self.f), self.c(part));
                let p = self.b.op(AccessChain, p, &[var, k]);
                let v = self.b.load(self.f, p); let v = self.fu(v);
                self.set_v(n.dst as usize, v);
                Ok(())
            }
            Do::Export(to) => self.export(to, n),
            Do::Buffer(op) => self.buffer(op, n, w[0]),
            Do::Typed(op) => self.typed(op, n, w[0], n.lit & 15, n.lit >> 4 & 7),
            Do::Image(op) => self.image(op, n, w),
            Do::Share(53) if self.ask.stage == Stage::Pixel => self.neighbours(n),
            // what the first of two programs leaves for the second: 32 words, for this corner alone
            Do::Share(op @ (13 | 14 | 54 | 55)) if self.ask.discs == 1 && n.flags & 2 == 0 => {
                let at = self.get(n.src[0] + 256, 0);
                let array = if let Some(a) = self.lap { a } else { let t = self.b.array(self.u, Some(32), None); let a = self.b.local(t, None); self.lap = Some(a); a };
                let offs = if op == 13 || op == 54 { vec![n.imm] } else { vec![4 * (n.imm & 255), 4 * (n.imm >> 8)] };
                for (k, o) in offs.into_iter().enumerate() {
                    let (o, two, most) = (self.c(o), self.c(2), self.c(31));
                    let i = self.u2(IAdd, at, o); let i = self.u2(ShiftRightLogical, i, two); let i = self.u2(BitwiseAnd, i, most);
                    let p = self.b.ptr(StorageClassFunction, self.u); let p = self.b.op(AccessChain, p, &[array, i]);
                    if op < 50 { let v = self.get(n.src[1 + k] + 256, 0); self.b.store(p, v); } else { let v = self.b.load(self.u, p); self.set_v(n.dst as usize + k, v); }
                }
                Ok(())
            }
            // one counter for all: a lane takes one off, or adds one, and gets what stood there before; a count of the lanes before it is always none here
            Do::Share(op @ (61 | 62)) if n.flags & 2 != 0 && crate::ours::small() != 0 => {
                let find = self.find.ok_or("counting in memory was not foreseen")?;
                let base = self.get(124, 0);
                let (k, off) = (self.c(16), self.c((crate::ours::small() as u32).wrapping_add(n.imm)));
                let base = self.u2(ShiftRightLogical, base, k);
                let (lo, hi) = (self.u2(IAdd, base, off), self.c((crate::ours::small() >> 32) as u32));
                let before = self.b.local(self.u, None);
                let none = self.c(0); self.b.store(before, none);
                let c = self.active();
                self.guarded(c, |m| {
                    let (t, start) = (m.pushed(0), m.pushed(1));
                    let at = m.b.op(FunctionCall, m.long, &[find, t, start, lo, hi]);
                    let pu = m.b.ptr(StorageClassPhysicalStorageBuffer, m.u);
                    let word = m.b.block(&[(m.u, 0)], true); let p = m.b.ptr(StorageClassPhysicalStorageBuffer, word);
                    let (zero, one) = (m.c(0), m.c(1));
                    let q = m.b.op(ConvertUToPtr, p, &[at]); let q = m.b.op(AccessChain, pu, &[q, zero]);
                    let was = m.b.op(if op == 61 { AtomicISub } else { AtomicIAdd }, m.u, &[q, one, zero, one]);
                    m.b.store(before, was);
                });
                let was = self.b.load(self.u, before); self.set_v(n.dst as usize, was);
                Ok(())
            }
            Do::Share(op) => Err(format!("shared small memory, {op}")),
            Do::Flat(op) => Err(format!("a flat access, {op}")),
            Do::Sopp(op) => Err(format!("a control operation, {op}")),
        }
    }

    fn sop1(&mut self, op: u8, n: &Ins) -> Res<()> {
        if matches!(op, 4 | 6 | 8 | 10 | 0x24..=0x2b) {
            let (a, b) = self.get2(n.src[0], n.lit);
            let x = [a, b];
            let mut out = [0; 2];
            for k in 0..2 {
                let e = if op >= 0x24 { self.get(EXEC + k as Reg, 0) } else { 0 };
                out[k] = match op {
                    4 | 10 => x[k],
                    6 => { let s = self.get(253, 0); let s = self.any(s); let d = self.get(n.dst + k as Reg, 0); self.pick(s, x[k], d) }
                    8 => self.b.op(Not, self.u, &[x[k]]),
                    _ => self.join(op - 0x24, x[k], e),
                };
                if op >= 0x24 { let e = self.get(EXEC + k as Reg, 0); out[k] = { let new = out[k]; self.set_s(n.dst + k as Reg, e); new }; }
            }
            let to = if op >= 0x24 { EXEC } else { n.dst };
            self.set_s(to, out[0]); self.set_s(to + 1, out[1]);
            if op >= 8 { let o = self.u2(BitwiseOr, out[0], out[1]); let c = self.any(o); self.set_scc(c); }
            return Ok(());
        }
        let a = self.get(n.src[0], n.lit);
        let v = match op {
            3 => a,
            5 => { let s = self.get(253, 0); let s = self.any(s); let d = self.get(n.dst, 0); self.pick(s, a, d) }
            7 => self.b.op(Not, self.u, &[a]),
            9 => a,
            11 => self.b.op(BitReverse, self.u, &[a]),
            13 | 15 => { let x = if op == 13 { self.b.op(Not, self.u, &[a]) } else { a }; self.b.op(BitCount, self.u, &[x]) }
            17 | 19 => { let x = if op == 17 { self.b.op(Not, self.u, &[a]) } else { a }; self.b.ext(self.u, GFindILsb, &[x]) }
            20 => { let (l, h) = self.get2(n.src[0], n.lit); let (fl, fh) = (self.b.ext(self.u, GFindILsb, &[l]), self.b.ext(self.u, GFindILsb, &[h])); let t = self.c(32); let fh = self.u2(IAdd, fh, t); let c = self.any(l); self.pick(c, fl, fh) }
            16 => { let (l, h) = self.get2(n.src[0], n.lit); let (l, h) = (self.b.op(BitCount, self.u, &[l]), self.b.op(BitCount, self.u, &[h])); self.u2(IAdd, l, h) }
            21 => { let m = self.b.ext(self.u, GFindUMsb, &[a]); let k = self.c(31); let r = self.u2(ISub, k, m); let c = self.any(a); let no = self.c(u32::MAX); self.pick(c, r, no) }
            25 | 26 => { let (z, w) = (self.c(0), self.c(if op == 25 { 8 } else { 16 })); let x = self.ui(a); let x = self.b.op(BitFieldSExtract, self.i, &[x, z, w]); self.iu(x) }
            27 | 29 => { let d = self.get(n.dst, 0); let (one, m) = (self.c(1), self.c(31)); let a = self.u2(BitwiseAnd, a, m); let m = self.u2(ShiftLeftLogical, one, a); if op == 29 { self.u2(BitwiseOr, d, m) } else { let m = self.b.op(Not, self.u, &[m]); self.u2(BitwiseAnd, d, m) } }
            31 => return Err("a program that asks where it is".into()),
            0x34 => { let x = self.ui(a); let x = self.b.ext(self.i, GSAbs, &[x]); self.iu(x) }
            _ => return Err(format!("scalar operation with one operand, {op}")),
        };
        self.set_s(n.dst, v);
        if matches!(op, 7 | 9 | 13 | 15 | 16 | 0x34) { let c = self.any(v); self.set_scc(c); }
        Ok(())
    }
    /// and, or, xor, and-not, or-not, nand, nor, xnor
    fn join(&mut self, op: u8, a: Id, b: Id) -> Id {
        let b = if op == 3 || op == 4 { self.b.op(Not, self.u, &[b]) } else { b };
        let r = self.u2(match op { 0 | 3 | 5 => BitwiseAnd, 1 | 4 | 6 => BitwiseOr, _ => BitwiseXor }, a, b);
        if op >= 5 { self.b.op(Not, self.u, &[r]) } else { r }
    }
    fn sop2(&mut self, op: u8, n: &Ins) -> Res<()> {
        if matches!(op, 11 | 15 | 17 | 19 | 21 | 23 | 25 | 27 | 29) {
            let (a, b) = (self.get2(n.src[0], n.lit), self.get2(n.src[1], n.lit));
            let s = if op == 11 { let s = self.get(253, 0); Some(self.any(s)) } else { None };
            let (l, h) = if let Some(s) = s { (self.pick(s, a.0, b.0), self.pick(s, a.1, b.1)) } else { (self.join((op - 15) / 2, a.0, b.0), self.join((op - 15) / 2, a.1, b.1)) };
            self.set_s(n.dst, l); self.set_s(n.dst + 1, h);
            if op != 11 { let o = self.u2(BitwiseOr, l, h); let c = self.any(o); self.set_scc(c); }
            return Ok(());
        }
        if matches!(op, 31 | 33 | 35 | 37 | 41) {
            let (l, h) = self.get2(n.src[0], n.lit);
            let by = self.get(n.src[1], n.lit);
            let v2 = self.b.vec(self.u, 2);
            let x = self.b.op(CompositeConstruct, v2, &[l, h]); let x = self.b.op(Bitcast, self.long, &[x]);
            let m = self.c(63); let s = self.u2(BitwiseAnd, by, m);
            let r = match op {
                31 => self.b.op(ShiftLeftLogical, self.long, &[x, s]), 33 => self.b.op(ShiftRightLogical, self.long, &[x, s]), 35 => self.b.op(ShiftRightArithmetic, self.long, &[x, s]),
                37 => { let a = self.get(n.src[0], n.lit); let a = self.u2(BitwiseAnd, a, m); let one = self.b.cl(1); let p = self.b.op(ShiftLeftLogical, self.long, &[one, a]); let p = self.b.op(ISub, self.long, &[p, one]); self.b.op(ShiftLeftLogical, self.long, &[p, s]) }
                _ => { let w = self.field(by, 16, 7); let x = self.b.op(ShiftRightLogical, self.long, &[x, s]); let one = self.b.cl(1); let p = self.b.op(ShiftLeftLogical, self.long, &[one, w]); let p = self.b.op(ISub, self.long, &[p, one]); self.b.op(BitwiseAnd, self.long, &[x, p]) }
            };
            let r = self.b.op(Bitcast, v2, &[r]);
            let (l, h) = (self.b.op(CompositeExtract, self.u, &[r, 0]), self.b.op(CompositeExtract, self.u, &[r, 1]));
            self.set_s(n.dst, l); self.set_s(n.dst + 1, h);
            if op != 37 { let o = self.u2(BitwiseOr, l, h); let c = self.any(o); self.set_scc(c); }
            return Ok(());
        }
        let (a, b) = (self.get(n.src[0], n.lit), self.get(n.src[1], n.lit));
        let mut scc = None;
        let v = match op {
            0 | 4 => { let mut b = b; let mut c0 = None; if op == 4 { let s = self.get(253, 0); let (x, c) = self.carry(IAddCarry, b, s); b = x; c0 = Some(c); } let (r, mut c) = self.carry(IAddCarry, a, b); if let Some(k) = c0 { c = self.u2(BitwiseOr, c, k); } scc = Some(self.any(c)); r }
            1 | 5 => { let mut b = b; let mut c0 = None; if op == 5 { let s = self.get(253, 0); let (x, c) = self.carry(IAddCarry, b, s); b = x; c0 = Some(c); } let (r, mut c) = self.carry(ISubBorrow, a, b); if let Some(k) = c0 { c = self.u2(BitwiseOr, c, k); } scc = Some(self.any(c)); r }
            2 | 3 => { // carry here means that the sign ran over
                let r = self.u2(if op == 2 { IAdd } else { ISub }, a, b);
                let (x, y) = (self.u2(BitwiseXor, a, r), self.u2(BitwiseXor, if op == 2 { b } else { a }, if op == 2 { r } else { b }));
                let x = self.u2(BitwiseAnd, x, y); let z = self.b.ci(0); let x = self.ui(x); scc = Some(self.b2(SLessThan, x, z)); r }
            6..=9 => { let c = self.b2([SLessThan, ULessThan, SGreaterThan, UGreaterThan][op as usize - 6], a, b); scc = Some(c); self.pick(c, a, b) }
            10 => { let s = self.get(253, 0); let s = self.any(s); self.pick(s, a, b) }
            14 | 16 | 18 | 20 | 22 | 24 | 26 | 28 => self.join((op - 14) / 2, a, b),
            30 | 32 | 34 => { let m = self.c(31); let s = self.u2(BitwiseAnd, b, m); self.u2([ShiftLeftLogical, ShiftRightLogical, ShiftRightArithmetic][(op as usize - 30) / 2], a, s) }
            36 => self.bfm(a, b),
            38 => self.u2(IMul, a, b),
            39 | 40 => { let (at, w) = (self.field(b, 0, 5), self.field(b, 16, 7)); let t = self.c(32); let room = self.u2(ISub, t, at); let w = self.b.ext(self.u, GUMin, &[w, room]);
                if op == 39 { self.b.op(BitFieldUExtract, self.u, &[a, at, w]) } else { let x = self.ui(a); let x = self.b.op(BitFieldSExtract, self.i, &[x, at, w]); self.iu(x) } }
            44 => { let d = self.u2(ISub, a, b); let d = self.ui(d); let d = self.b.ext(self.i, GSAbs, &[d]); self.iu(d) }
            _ => return Err(format!("scalar operation with two operands, {op}")),
        };
        self.set_s(n.dst, v);
        if let Some(c) = scc { self.set_scc(c); } else if !matches!(op, 10 | 36 | 38) { let c = self.any(v); self.set_scc(c); }
        Ok(())
    }
    fn carry(&mut self, op: u32, a: Id, b: Id) -> (Id, Id) { let p = self.b.pair(); let r = self.b.op(op, p, &[a, b]); (self.b.op(CompositeExtract, self.u, &[r, 0]), self.b.op(CompositeExtract, self.u, &[r, 1])) }
    fn bfm(&mut self, a: Id, b: Id) -> Id { let (m, one) = (self.c(31), self.c(1)); let (a, b) = (self.u2(BitwiseAnd, a, m), self.u2(BitwiseAnd, b, m)); let p = self.u2(ShiftLeftLogical, one, a); let p = self.u2(ISub, p, one); self.u2(ShiftLeftLogical, p, b) }

    // ---- vector operations
    fn num(&mut self, n: &Ins, k: usize) -> Id { let v = self.get(n.src[k], n.lit); self.signed(n, k, v) }
    fn signed(&mut self, n: &Ins, k: usize, v: Id) -> Id {
        let mut x = self.uf(v);
        if n.flags >> (ABS + k as u32) & 1 == 1 { x = self.e(GFAbs, &[x]); }
        if n.flags >> (NEG + k as u32) & 1 == 1 { x = self.b.op(FNegate, self.f, &[x]); }
        x
    }
    fn whole(&mut self, n: &Ins, k: usize) -> Id { self.get(n.src[k], n.lit) }
    /// Writes a fraction, with the changes the instruction asks for.
    fn out_f(&mut self, n: &Ins, mut x: Id) {
        let o = n.flags >> OMOD & 3;
        if o != 0 { let k = self.cf([1.0, 2.0, 4.0, 0.5][o as usize]); x = self.f2(FMul, x, k); }
        if n.flags & CLAMP != 0 { let (z, one) = (self.cf(0.0), self.cf(1.0)); x = self.e(GNClamp, &[x, z, one]); }
        let v = self.fu(x);
        self.set_v(n.dst as usize, v);
    }
    fn out(&mut self, n: &Ins, v: Id) { self.set_v(n.dst as usize, v); }
    /// A product in which nothing times anything is nothing.
    fn legacy(&mut self, a: Id, b: Id) -> Id { let z = self.cf(0.0); let (x, y) = (self.b2(FOrdEqual, a, z), self.b2(FOrdEqual, b, z)); let c = self.b2(LogicalOr, x, y); let p = self.f2(FMul, a, b); self.b.op(Select, self.f, &[c, z, p]) }
    fn low24(&mut self, v: Id, sign: bool) -> Id { let (z, w) = (self.c(0), self.c(24)); if sign { let x = self.ui(v); let x = self.b.op(BitFieldSExtract, self.i, &[x, z, w]); self.iu(x) } else { self.field(v, 0, 24) } }
    fn high(&mut self, sign: bool, a: Id, b: Id) -> Id { let p = self.b.pair(); let r = self.b.op(if sign { SMulExtended } else { UMulExtended }, p, &[a, b]); self.b.op(CompositeExtract, self.u, &[r, 1]) }

    fn compare(&mut self, op: u8, n: &Ins) -> Res<()> {
        let kind = op >> 4;
        let c = if kind < 2 {
            let (a, b) = (self.num(n, 0), self.num(n, 1));
            match op & 15 {
                0 => self.b.kind_false(self.bo), 15 => self.b.kind_true(self.bo),
                7 | 8 => { let (x, y) = (self.b.op(IsNan, self.bo, &[a]), self.b.op(IsNan, self.bo, &[b])); let o = self.b2(LogicalOr, x, y); if op & 15 == 8 { o } else { self.b.op(LogicalNot, self.bo, &[o]) } }
                k => self.b2([0, FOrdLessThan, FOrdEqual, FOrdLessThanEqual, FOrdGreaterThan, FOrdNotEqual, FOrdGreaterThanEqual, 0, 0, FUnordLessThan, FUnordEqual, FUnordLessThanEqual, FUnordGreaterThan, FUnordNotEqual, FUnordGreaterThanEqual, 0][k as usize], a, b),
            }
        } else if op == 0x88 || op == 0x98 { return Err("a compare by kind of number".into()); }
        else if matches!(kind, 8 | 9 | 12 | 13) {
            let (a, b) = (self.whole(n, 0), self.whole(n, 1));
            let s = kind < 12;
            match op & 7 {
                0 => self.b.kind_false(self.bo), 7 => self.b.kind_true(self.bo),
                k => self.b2([[0, ULessThan, IEqual, ULessThanEqual, UGreaterThan, INotEqual, UGreaterThanEqual], [0, SLessThan, IEqual, SLessThanEqual, SGreaterThan, INotEqual, SGreaterThanEqual]][s as usize][k as usize], a, b),
            }
        } else { return Err(format!("vector compare {op:#x}")); };
        self.set_mask(n.dst, c);
        if kind & 1 == 1 { self.set_mask(EXEC, c); }
        Ok(())
    }

    fn vop1(&mut self, op: u8, n: &Ins) -> Res<()> {
        match op {
            0 | 65 => return Ok(()),
            1 => { let v = if n.flags != 0 { let x = self.num(n, 0); self.out_f(n, x); return Ok(()); } else { self.whole(n, 0) }; self.out(n, v); return Ok(()); }
            2 => { let v = self.whole(n, 0); self.set_s(n.dst, v); return Ok(()); }
            5 | 6 | 17..=20 | 55..=59 | 11 | 14 => {
                let a = self.whole(n, 0);
                let x = match op {
                    5 => { let i = self.ui(a); self.b.op(ConvertSToF, self.f, &[i]) }
                    6 => self.b.op(ConvertUToF, self.f, &[a]),
                    11 => { let v2 = self.b.vec(self.f, 2); let r = self.b.ext(v2, GUnpackHalf2x16, &[a]); self.b.op(CompositeExtract, self.f, &[r, 0]) }
                    14 => { let (z, w) = (self.c(0), self.c(4)); let i = self.ui(a); let i = self.b.op(BitFieldSExtract, self.i, &[i, z, w]); let x = self.b.op(ConvertSToF, self.f, &[i]); let k = self.cf(1.0 / 16.0); self.f2(FMul, x, k) }
                    17..=20 => { let b = self.field(a, 8 * (op as u32 - 17), 8); self.b.op(ConvertUToF, self.f, &[b]) }
                    _ => {
                        let v = match op {
                            55 => self.b.op(Not, self.u, &[a]), 56 => self.b.op(BitReverse, self.u, &[a]), 58 => self.b.ext(self.u, GFindILsb, &[a]),
                            _ => { let m = if op == 57 { self.b.ext(self.u, GFindUMsb, &[a]) } else { let i = self.ui(a); let m = self.b.ext(self.i, GFindSMsb, &[i]); self.iu(m) }; let k = self.c(31); let r = self.u2(ISub, k, m); let no = self.c(u32::MAX); let c = self.b2(INotEqual, m, no); self.pick(c, r, no) }
                        };
                        self.out(n, v); return Ok(());
                    }
                };
                self.out_f(n, x);
                return Ok(());
            }
            _ => {}
        }
        let a = self.num(n, 0);
        let x = match op {
            7 => { let v = self.to_u(a); self.out(n, v); return Ok(()); }
            8 | 12 | 13 => { let x = match op { 8 => a, 12 => { let h = self.cf(0.5); let x = self.f2(FAdd, a, h); self.e(GFloor, &[x]) } _ => self.e(GFloor, &[a]) }; let (l, h) = (self.cf(-2147483648.0), self.cf(2147483520.0)); let x = self.e(GNClamp, &[x, l, h]); let i = self.b.op(ConvertFToS, self.i, &[x]); let v = self.iu(i); self.out(n, v); return Ok(()); }
            10 => { let z = self.cf(0.0); let v2 = self.b.vec(self.f, 2); let p = self.b.op(CompositeConstruct, v2, &[a, z]); let v = self.b.ext(self.u, GPackHalf2x16, &[p]); self.out(n, v); return Ok(()); }
            32 => self.e(GFract, &[a]), 33 => self.e(GTrunc, &[a]), 34 => self.e(GCeil, &[a]), 35 => self.e(GRoundEven, &[a]), 36 => self.e(GFloor, &[a]),
            37 | 70 => self.e(GExp2, &[a]),
            38 | 39 | 69 => { let x = self.e(GLog2, &[a]); if op == 38 { self.limit(x) } else { x } }
            40..=43 => { let one = self.cf(1.0); let x = self.f2(FDiv, one, a); match op { 40 => self.limit(x), 41 => self.none_for_zero(a, x), _ => x } }
            44..=46 => { let x = self.e(GInverseSqrt, &[a]); match op { 44 => self.limit(x), 45 => self.none_for_zero(a, x), _ => x } }
            51 => self.e(GSqrt, &[a]),
            53 | 54 => { let k = self.cf(std::f32::consts::TAU); let x = self.f2(FMul, a, k); self.e(if op == 53 { GSin } else { GCos }, &[x]) }
            63 | 64 => { let s = { let (f, i) = (self.f, self.i); self.b.kind(TypeStruct, &[f, i]) }; let r = self.b.ext(s, GFrexpStruct, &[a]); if op == 64 { self.b.op(CompositeExtract, self.f, &[r, 0]) } else { let i = self.b.op(CompositeExtract, self.i, &[r, 1]); let v = self.iu(i); self.out(n, v); return Ok(()); } }
            _ => return Err(format!("vector operation with one operand, {op}")),
        };
        self.out_f(n, x);
        Ok(())
    }
    fn limit(&mut self, x: Id) -> Id { let (l, h) = (self.cf(-f32::MAX), self.cf(f32::MAX)); self.e(GNClamp, &[x, l, h]) }
    fn none_for_zero(&mut self, a: Id, x: Id) -> Id { let z = self.cf(0.0); let c = self.b2(FOrdEqual, a, z); self.b.op(Select, self.f, &[c, z, x]) }
    fn to_u(&mut self, a: Id) -> Id { let (l, h) = (self.cf(0.0), self.cf(4294967040.0)); let x = self.e(GNClamp, &[a, l, h]); self.b.op(ConvertFToU, self.u, &[x]) }

    fn aside(&mut self, v: Reg, lane: Reg) -> Id {
        if let Some(p) = self.asides.get(&(v, lane)) { return *p; }
        let p = self.b.local(self.u, None); self.asides.insert((v, lane), p); p
    }
    fn vop2(&mut self, op: u8, n: &Ins) -> Res<()> {
        let v = match op {
            0 => { let m = self.get(n.src[2], 0); let c = self.any(m); let (a, b) = if n.flags & 0x3f != 0 { let (a, b) = (self.num(n, 0), self.num(n, 1)); (self.fu(a), self.fu(b)) } else { (self.whole(n, 0), self.whole(n, 1)) }; self.pick(c, b, a) }
            // scalars that are put aside in the lanes of a vector register: each such place is a value of its own
            2 if (128..192).contains(&n.src[1]) => { let v = self.get(n.src[0], n.lit); let p = self.aside(n.dst, n.src[1]); self.b.store(p, v); return Ok(()); }
            1 if n.src[0] >= 256 && self.lanes.contains(&(n.src[0] - 256, n.src[1])) => { let p = self.aside(n.src[0] - 256, n.src[1]); let v = self.b.load(self.u, p); self.set_s(n.dst, v); return Ok(()); }
            1 => { self.note("one lane is asked for its value: its own is given"); let v = self.whole(n, 0); self.set_s(n.dst, v); return Ok(()); }
            3..=8 | 13..=16 | 31..=33 => {
                let (a, b) = (self.num(n, 0), self.num(n, 1));
                let x = match op {
                    3 => self.f2(FAdd, a, b), 4 => self.f2(FSub, a, b), 5 => self.f2(FSub, b, a),
                    7 => self.legacy(a, b), 8 => self.f2(FMul, a, b),
                    13 | 15 => self.e(GNMin, &[a, b]), 14 | 16 => self.e(GNMax, &[a, b]),
                    6 | 31 => { let d = self.get(n.dst + 256, 0); let d = self.uf(d); let p = if op == 6 { self.legacy(a, b) } else { self.f2(FMul, a, b) }; self.f2(FAdd, p, d) }
                    32 => { let k = self.cf(f32::from_bits(n.lit)); let p = self.f2(FMul, a, k); self.f2(FAdd, p, b) }
                    _ => { let k = self.cf(f32::from_bits(n.lit)); let p = self.f2(FMul, a, b); self.f2(FAdd, p, k) }
                };
                self.out_f(n, x);
                return Ok(());
            }
            43 => { let a = self.num(n, 0); let b = self.whole(n, 1); let b = self.ui(b); let x = self.e(GLdexp, &[a, b]); self.out_f(n, x); return Ok(()); }
            45..=47 => {
                let (mut a, mut b) = (self.num(n, 0), self.num(n, 1));
                // small numbers are rounded towards nothing there: the brightest that fits stays that, and only what is without end is so afterwards.
                // Rounded to the nearest, a very bright point would have no end, and black or white squares around it
                if op == 47 { for x in [&mut a, &mut b] {
                    let (high, low, most) = (self.cf(65504.0), self.cf(-65504.0), self.cf(f32::MAX));
                    let c = self.e(GNClamp, &[*x, low, high]); let far = self.e(GFAbs, &[*x]);
                    let fits = self.b.op(FOrdLessThanEqual, self.bo, &[far, most]);
                    *x = self.b.op(Select, self.f, &[fits, c, *x]);
                } }
                let v2 = self.b.vec(self.f, 2); let p = self.b.op(CompositeConstruct, v2, &[a, b]);
                self.b.ext(self.u, [GPackSnorm2x16, GPackUnorm2x16, GPackHalf2x16][op as usize - 45], &[p])
            }
            _ => {
                let (a, b) = (self.whole(n, 0), self.whole(n, 1));
                let m = self.c(31);
                match op {
                    9 | 11 => { let (a, b) = (self.low24(a, op == 9), self.low24(b, op == 9)); self.u2(IMul, a, b) }
                    10 | 12 => { let (a, b) = (self.low24(a, op == 10), self.low24(b, op == 10)); self.high(op == 10, a, b) }
                    17 => self.imin(GSMin, a, b), 18 => self.imin(GSMax, a, b), 19 => self.b.ext(self.u, GUMin, &[a, b]), 20 => self.b.ext(self.u, GUMax, &[a, b]),
                    21..=26 => { let (x, s) = if op & 1 == 1 { (a, b) } else { (b, a) }; let s = self.u2(BitwiseAnd, s, m); self.u2([ShiftRightLogical, ShiftRightArithmetic, ShiftLeftLogical][(op as usize - 21) / 2], x, s) }
                    27 => self.u2(BitwiseAnd, a, b), 28 => self.u2(BitwiseOr, a, b), 29 => self.u2(BitwiseXor, a, b),
                    30 => self.bfm(a, b),
                    34 => { let c = self.b.op(BitCount, self.u, &[a]); self.u2(IAdd, c, b) }
                    35 | 36 => { self.note("a count of lanes before this one: always none"); b }
                    37..=42 => {
                        let (x, mut y) = if op == 39 || op == 42 { (b, a) } else { (a, b) };
                        let mut before = None;
                        if op >= 40 { let c = self.get(n.src[2], 0); let c = self.any(c); let c = self.bit(c); let (s, k) = self.carry(IAddCarry, y, c); y = s; before = Some(k); }
                        let (r, mut c) = self.carry(if op == 37 || op == 40 { IAddCarry } else { ISubBorrow }, x, y);
                        if let Some(k) = before { c = self.u2(BitwiseOr, c, k); }
                        self.out(n, r);
                        let c = self.any(c); self.set_mask(n.carry, c);
                        return Ok(());
                    }
                    48 | 49 => { // too large a number becomes the largest
                        let mut fit = |x: Id| if op == 48 { let k = self.c(0xffff); self.b.ext(self.u, GUMin, &[x, k]) } else { let (i, l, h) = (self.ui(x), self.b.ci(-32768), self.b.ci(32767)); let i = self.b.ext(self.i, GSClamp, &[i, l, h]); self.iu(i) };
                        let (a, b) = (fit(a), fit(b));
                        let (lo, hi, k) = (self.field(a, 0, 16), self.field(b, 0, 16), self.c(16)); let h = self.u2(ShiftLeftLogical, hi, k); self.u2(BitwiseOr, lo, h) }
                    _ => return Err(format!("vector operation with two operands, {op}")),
                }
            }
        };
        self.out(n, v);
        Ok(())
    }
    fn imin(&mut self, op: u32, a: Id, b: Id) -> Id { let (a, b) = (self.ui(a), self.ui(b)); let x = self.b.ext(self.i, op, &[a, b]); self.iu(x) }

    fn vop3(&mut self, op: u16, n: &Ins) -> Res<()> {
        match op {
            0x140 | 0x141 | 0x14b | 0x144..=0x147 | 0x151 | 0x154 | 0x157 | 0x15f | 0x16f => {
                let (a, b, c) = (self.num(n, 0), self.num(n, 1), self.num(n, 2));
                let x = match op {
                    0x140 => { let p = self.legacy(a, b); self.f2(FAdd, p, c) }
                    0x141 => { let p = self.f2(FMul, a, b); self.f2(FAdd, p, c) }
                    0x14b | 0x16f => self.e(GFma, &[a, b, c]),
                    0x151 => { let x = self.e(GNMin, &[a, b]); self.e(GNMin, &[x, c]) }
                    0x154 => { let x = self.e(GNMax, &[a, b]); self.e(GNMax, &[x, c]) }
                    0x157 => { let (l, h) = (self.e(GNMin, &[a, b]), self.e(GNMax, &[a, b])); let h = self.e(GNMin, &[h, c]); self.e(GNMax, &[l, h]) }
                    0x15f => self.f2(FDiv, c, b),
                    _ => self.cube(op - 0x144, a, b, c),
                };
                self.out_f(n, x);
                return Ok(());
            }
            _ => {}
        }
        if let 0x161..=0x163 = op { // shifts of 64 bits
            let long = self.long;
            let s = self.whole(n, 1); let k = self.c(63); let s = self.u2(BitwiseAnd, s, k);
            let lo = self.whole(n, 0);
            let hi = match n.src[0] { 0..=127 | 256.. => self.get(n.src[0] + 1, 0), 193..=208 => self.c(u32::MAX), _ => self.c(0) };
            let (l, h) = (self.b.op(UConvert, long, &[lo]), self.b.op(UConvert, long, &[hi]));
            let up = self.c(32); let h = self.b.op(ShiftLeftLogical, long, &[h, up]); let x = self.b.op(BitwiseOr, long, &[l, h]);
            let x = self.b.op([ShiftLeftLogical, ShiftRightLogical, ShiftRightArithmetic][op as usize - 0x161], long, &[x, s]);
            let h = self.b.op(ShiftRightLogical, long, &[x, up]);
            let (l, h) = (self.b.op(UConvert, self.u, &[x]), self.b.op(UConvert, self.u, &[h]));
            self.set_v(n.dst as usize, l); self.set_v(n.dst as usize + 1, h);
            return Ok(());
        }
        if op == 0x15e { // a fraction as a byte, put into a word
            let a = self.num(n, 0); let (b, c) = (self.whole(n, 1), self.whole(n, 2));
            let (l, h) = (self.cf(0.0), self.cf(255.0)); let x = self.e(GNClamp, &[a, l, h]); let x = self.b.op(ConvertFToU, self.u, &[x]);
            let (three, eight) = (self.c(3), self.c(8)); let s = self.u2(BitwiseAnd, b, three); let s = self.u2(IMul, s, eight);
            let v = self.b.op(BitFieldInsert, self.u, &[c, x, s, eight]); self.out(n, v); return Ok(());
        }
        if matches!(op, 0x176 | 0x177) || (0x161..=0x168).contains(&op) { return Err(format!("vector operation with three operands, {op:#x}")); }
        let (a, b, c) = (self.whole(n, 0), self.whole(n, 1), self.whole(n, 2));
        let v = match op {
            0x142 | 0x143 => { let (a, b) = (self.low24(a, op == 0x142), self.low24(b, op == 0x142)); let p = self.u2(IMul, a, b); self.u2(IAdd, p, c) }
            0x148 | 0x149 => { let (at, w) = (self.field(b, 0, 5), self.field(c, 0, 5)); let t = self.c(32); let room = self.u2(ISub, t, at); let w = self.b.ext(self.u, GUMin, &[w, room]); if op == 0x148 { self.b.op(BitFieldUExtract, self.u, &[a, at, w]) } else { let x = self.ui(a); let x = self.b.op(BitFieldSExtract, self.i, &[x, at, w]); self.iu(x) } }
            0x14a => { let x = self.u2(BitwiseAnd, a, b); let na = self.b.op(Not, self.u, &[a]); let y = self.u2(BitwiseAnd, na, c); self.u2(BitwiseOr, x, y) }
            0x14e | 0x14f => { let m = self.c(if op == 0x14e { 31 } else { 3 }); let s = self.u2(BitwiseAnd, c, m); let s = if op == 0x14f { let e = self.c(8); self.u2(IMul, s, e) } else { s };
                let v2 = self.b.vec(self.u, 2); let x = self.b.op(CompositeConstruct, v2, &[b, a]); let x = self.b.op(Bitcast, self.long, &[x]); let x = self.b.op(ShiftRightLogical, self.long, &[x, s]); self.b.op(UConvert, self.u, &[x]) }
            0x152 => { let x = self.imin(GSMin, a, b); self.imin(GSMin, x, c) } 0x155 => { let x = self.imin(GSMax, a, b); self.imin(GSMax, x, c) }
            0x153 => { let x = self.b.ext(self.u, GUMin, &[a, b]); self.b.ext(self.u, GUMin, &[x, c]) } 0x156 => { let x = self.b.ext(self.u, GUMax, &[a, b]); self.b.ext(self.u, GUMax, &[x, c]) }
            0x158 => { let (l, h) = (self.imin(GSMin, a, b), self.imin(GSMax, a, b)); let h = self.imin(GSMin, h, c); self.imin(GSMax, l, h) }
            0x159 => { let (l, h) = (self.b.ext(self.u, GUMin, &[a, b]), self.b.ext(self.u, GUMax, &[a, b])); let h = self.b.ext(self.u, GUMin, &[h, c]); self.b.ext(self.u, GUMax, &[l, h]) }
            0x15d => { let (l, h) = (self.b.ext(self.u, GUMin, &[a, b]), self.b.ext(self.u, GUMax, &[a, b])); let d = self.u2(ISub, h, l); self.u2(IAdd, d, c) }
            0x169 | 0x16b => self.u2(IMul, a, b),
            0x16a => self.high(false, a, b), 0x16c => self.high(true, a, b),
            _ => return Err(format!("vector operation with three operands, {op:#x}")),
        };
        self.out(n, v);
        Ok(())
    }
    /// The side of a cube a direction meets, and where: 0 side, 1 across, 2 down, 3 twice the longest part.
    fn cube(&mut self, what: u16, x: Id, y: Id, z: Id) -> Id {
        let (ax, ay, az) = (self.e(GFAbs, &[x]), self.e(GFAbs, &[y]), self.e(GFAbs, &[z]));
        let (a, b) = (self.b2(FOrdGreaterThanEqual, az, ax), self.b2(FOrdGreaterThanEqual, az, ay));
        let on_z = self.b2(LogicalAnd, a, b);
        let on_y = self.b2(FOrdGreaterThanEqual, ay, ax);
        let zero = self.cf(0.0);
        let (nx, ny, nz) = (self.b2(FOrdLessThan, x, zero), self.b2(FOrdLessThan, y, zero), self.b2(FOrdLessThan, z, zero));
        let f = self.f;
        let minus = |m: &mut Self, v: Id| m.b.op(FNegate, f, &[v]);
        let sel = |m: &mut Self, c: Id, a: Id, b: Id| m.b.op(Select, f, &[c, a, b]);
        let (mx, mz, my) = (minus(self, x), minus(self, z), minus(self, y));
        let (vx, vy, vz) = match what {
            0 => { let k: Vec<Id> = (0..6).map(|k| self.cf(k as f32)).collect(); (sel(self, nx, k[1], k[0]), sel(self, ny, k[3], k[2]), sel(self, nz, k[5], k[4])) }
            1 => (sel(self, nx, z, mz), x, sel(self, nz, mx, x)),
            2 => (my, sel(self, ny, mz, z), my),
            _ => { let t = self.cf(2.0); (self.f2(FMul, x, t), self.f2(FMul, y, t), self.f2(FMul, z, t)) }
        };
        let r = sel(self, on_y, vy, vx);
        sel(self, on_z, vz, r)
    }

    fn export(&mut self, to: u8, n: &Ins) -> Res<()> {
        let v4 = self.b.vec(self.f, 4);
        let mut part = [0; 4];
        for k in 0..4 {
            let r = (n.lit >> (8 * k) & 255) as usize;
            part[k as usize] = if n.imm >> k & 1 == 0 { self.cf(0.0) } else if n.flags & COMPRESSED != 0 {
                let r = (n.lit >> (8 * (k / 2)) & 255) as Reg + 256;
                let x = self.get(r, 0);
                match self.ask.targets.get(to as usize).copied().unwrap_or(1) {
                    t @ (2 | 3) => { let v = if t == 2 { self.field(x, 16 * (k % 2), 16) } else { let (a, w) = (self.c(16 * (k % 2)), self.c(16)); let i = self.ui(x); let i = self.b.op(BitFieldSExtract, self.i, &[i, a, w]); self.iu(i) }; self.uf(v) }
                    _ => { let v2 = self.b.vec(self.f, 2); let p = self.b.ext(v2, GUnpackHalf2x16, &[x]); self.b.op(CompositeExtract, self.f, &[p, k % 2]) }
                }
            } else { let x = self.get(r as Reg + 256, 0); self.uf(x) };
        }
        match self.ask.stage {
            Stage::Vertex if (12..=15).contains(&to) || (32..64).contains(&to) => {
                let v = self.b.op(CompositeConstruct, v4, &part);
                let o = match self.out[to as usize] { Some(o) => o, None => { let o = self.b.global(StorageClassPrivate, v4, &[]); self.out[to as usize] = Some(o); o } };
                self.b.store(o, v);
            }
            Stage::Pixel => {
                // lanes that were put out draw nothing; which ones is only settled at the last result
                if n.flags & LAST != 0 {
                    let e = self.active(); let off = self.b.op(LogicalNot, self.bo, &[e]);
                    self.b.when(off, |b| b.act(DemoteToHelperInvocation, &[]));
                }
                if to < 8 {
                    let kind = self.ask.targets[to as usize];
                    if kind == 0 { return Ok(()); }
                    let of = [self.f, self.f, self.u, self.i, self.f][kind as usize];
                    let t = self.b.vec(of, 4);
                    // a layer of floats that stands for a picture of eight bits: that one would take nothing beyond 0 and 1
                    if kind == 4 { let (zero, one) = (self.cf(0.0), self.cf(1.0)); for p in &mut part { *p = self.e(GNClamp, &[*p, zero, one]); } }
                    if matches!(kind, 2 | 3) { for p in &mut part { *p = self.b.op(Bitcast, of, &[*p]); } }
                    let o = match self.colors[to as usize] { Some(o) => o, None => { let o = self.b.global(StorageClassOutput, t, &[&[DecorationLocation, to as u32]]); self.colors[to as usize] = Some(o); o } };
                    let v = self.b.op(CompositeConstruct, t, &part);
                    self.b.store(o, v);
                } else if to == 8 && self.ask.depth && n.imm & 1 == 1 {
                    let o = match self.depth_out { Some(o) => o, None => { let o = self.b.global(StorageClassOutput, self.f, &[&[DecorationBuiltIn, BuiltInFragDepth]]); self.depth_out = Some(o); o } };
                    self.b.store(o, part[0]);
                }
            }
            _ => return Err(format!("a result for {to} in a {:?} program", self.ask.stage)),
        }
        Ok(())
    }

    // ---- memory with a form
    /// The address of a piece of a buffer, and whether it lies inside.
    fn place(&mut self, n: &Ins, form: u32, need: usize) -> (Id, Id, Id) {
        let (d0, d1, d2) = (self.get(n.at, 0), self.get(n.at + 1, 0), self.get(n.at + 2, 0));
        let mut v = n.src[0] + 256;
        let index = if n.flags & IDXEN != 0 { v += 1; self.get(v - 1, 0) } else { self.c(0) };
        let off = if n.flags & OFFEN != 0 { self.get(v, 0) } else { self.c(0) };
        let k = self.c(n.imm);
        let off = self.u2(IAdd, off, k);
        let stride = self.field(d1, 16, 14);
        let s = self.get(n.src[1], n.lit);
        // the count is in pieces, or in bytes when the pieces have no size
        let (inside_i, inside_o) = (self.b2(ULessThan, index, d2), self.b2(ULessThan, off, d2));
        let has = self.any(stride);
        let inside = self.b.op(Select, self.bo, &[has, inside_i, inside_o]);
        let at = if form >> 31 & 1 == 1 {
            // pieces stand interleaved: groups of `many` with `size` bytes of each in turn
            let (many, size) = (8 << (form >> 21 & 3), 2 << (form >> 19 & 3));
            let (cm, cs) = (self.c(many), self.c(size));
            let (group, in_group) = (self.u2(UDiv, index, cm), self.b.op(UMod, self.u, &[index, cm]));
            let (part, in_part) = (self.u2(UDiv, off, cs), self.b.op(UMod, self.u, &[off, cs]));
            let a = self.u2(IMul, group, stride); let b = self.u2(IMul, part, cs); let a = self.u2(IAdd, a, b); let a = self.u2(IMul, a, cm);
            let b = self.u2(IMul, in_group, cs); let a = self.u2(IAdd, a, b); self.u2(IAdd, a, in_part)
        } else { let a = self.u2(IMul, index, stride); self.u2(IAdd, a, off) };
        self.near = form >> 23 & 3 != 0;
        if form >> 24 & 1 == 1 {
            // the whole buffer lies in one piece: our numbers say where, on the card itself or in the title's memory
            let size = { let a = self.u2(IMul, stride, d2); self.b.op(Select, self.u, &[has, a, d2]) };
            let at = self.u2(IAdd, at, s); let at = self.b.ext(self.u, GUMin, &[at, size]);
            let (lo, hi) = (self.own(16 + need as u32), self.own(16 + (self.ask.forms.len() + need) as u32));
            let (lo, hi) = self.add64(lo, hi, at);
            return (lo, hi, inside);
        }
        if self.near {
            // a copy of the whole buffer lies in the card's own memory, so far from our numbers for this program; behind it is some room
            let size = { let a = self.u2(IMul, stride, d2); self.b.op(Select, self.u, &[has, a, d2]) };
            let at = self.u2(IAdd, at, s); let at = self.b.ext(self.u, GUMin, &[at, size]);
            let far = self.own(16 + need as u32); let far = self.ui(far);
            let far = self.b.op(SConvert, self.long, &[far]);
            let base = self.pushed(if self.ask.stage == Stage::Pixel { 3 } else { 2 });
            let base = self.b.op(IAdd, self.long, &[base, far]);
            let v2 = self.b.vec(self.u, 2); let v = self.b.op(Bitcast, v2, &[base]);
            let (lo, hi) = (self.b.op(CompositeExtract, self.u, &[v, 0]), self.b.op(CompositeExtract, self.u, &[v, 1]));
            let (lo, hi) = self.add64(lo, hi, at);
            return (lo, hi, inside);
        }
        let hi = self.field(d1, 0, 16);
        let (lo, hi) = self.add64(d0, hi, s);
        let (lo, hi) = self.add64(lo, hi, at);
        (lo, hi, inside)
    }
    fn buffer(&mut self, op: u8, n: &Ins, need: usize) -> Res<()> {
        let form = self.ask.forms.get(need).copied().unwrap_or(0);
        match op {
            0..=7 => self.typed(op, n, need, form >> 15 & 15, form >> 12 & 7),
            8..=11 => {
                let (lo, hi, inside) = self.place(n, form, need);
                let w = self.word(lo, hi);
                let (three, eight) = (self.c(3), self.c(8)); let s = self.u2(BitwiseAnd, lo, three); let s = self.u2(IMul, s, eight);
                let width = self.c(if op < 10 { 8 } else { 16 });
                let v = if op & 1 == 1 { let i = self.ui(w); let i = self.b.op(BitFieldSExtract, self.i, &[i, s, width]); self.iu(i) } else { self.b.op(BitFieldUExtract, self.u, &[w, s, width]) };
                let z = self.c(0); let v = self.pick(inside, v, z);
                self.set_v(n.dst as usize, v);
                Ok(())
            }
            12..=15 => { let count = [1, 2, 4, 3][op as usize - 12]; let (lo, hi, inside) = self.place(n, form, need); let mut got = vec![]; for k in 0..count { let o = self.c(4 * k); let (l, h) = self.add64(lo, hi, o); let v = self.word(l, h); let z = self.c(0); got.push(self.pick(inside, v, z)); } for (k, v) in got.into_iter().enumerate() { self.set_v(n.dst as usize + k, v); } Ok(()) }
            28..=31 => {
                let count = [1, 2, 4, 3][op as usize - 28];
                let (lo, hi, inside) = self.place(n, form, need);
                let vals: Vec<Id> = (0..count).map(|k| self.get(n.dst + 256 + k as Reg, 0)).collect();
                let e = self.active(); let c = self.b2(LogicalAnd, e, inside);
                self.guarded(c, |m| for (k, v) in vals.iter().enumerate() { let o = m.c(4 * k as u32); let (l, h) = m.add64(lo, hi, o); m.put_word(l, h, *v); });
                Ok(())
            }
            48..=51 | 53..=59 => {
                // counting in memory: all lanes one after the other, each may get what stood there before
                let (lo, hi, inside) = self.place(n, form, need);
                let v = self.get(n.dst + 256, 0);
                let e = self.active(); let c = self.b2(LogicalAnd, e, inside);
                let before = self.b.local(self.u, None);
                let none = self.c(0); self.b.store(before, none);
                let find = self.find.ok_or("counting in memory was not foreseen")?;
                let (dst, d1) = (n.dst, n.dst + 257);
                self.guarded(c, |m| {
                    let (t, start) = (m.pushed(0), m.pushed(1));
                    let at = m.b.op(FunctionCall, m.long, &[find, t, start, lo, hi]);
                    let pu = m.b.ptr(StorageClassPhysicalStorageBuffer, m.u);
                    let word = m.b.block(&[(m.u, 0)], true); let p = m.b.ptr(StorageClassPhysicalStorageBuffer, word);
                    let zero = m.c(0); let one = m.c(1); // reach: the whole card
                    let q = m.b.op(ConvertUToPtr, p, &[at]); let q = m.b.op(AccessChain, pu, &[q, zero]);
                    let was = if op == 49 { let want = m.get(d1, 0); m.b.op(AtomicCompareExchange, m.u, &[q, one, zero, zero, v, want]) } else {
                        let what = [AtomicExchange, 0, AtomicIAdd, AtomicISub, 0, AtomicSMin, AtomicUMin, AtomicSMax, AtomicUMax, AtomicAnd, AtomicOr, AtomicXor][op as usize - 48];
                        m.b.op(what, m.u, &[q, one, zero, v]) };
                    m.b.store(before, was);
                });
                if n.flags & GLC != 0 { let was = self.b.load(self.u, before); self.set_v(dst as usize, was); }
                Ok(())
            }
            _ => Err(format!("a buffer operation, {op}")),
        }
    }
    /// Values of the other lanes of a square of two by two points. `imm` says for each of the four from which one it takes.
    fn neighbours(&mut self, n: &Ins) -> Res<()> {
        let from: Vec<u32> = if n.imm >> 15 & 1 == 1 { (0..4).map(|k| n.imm >> (2 * k) & 3).collect() } else {
            let (and, or, xor) = (n.imm & 31, n.imm >> 5 & 31, n.imm >> 10 & 31);
            if and >> 2 != 7 || or >> 2 != 0 || xor >> 2 != 0 { return Err(format!("an exchange between points further apart, {:x}", n.imm)); }
            (0..4).map(|k| ((k & and) | or) ^ xor).collect()
        };
        let v = self.get(n.src[0] + 256, 0);
        let three = self.c(3); // reach: a subgroup
        let mut all = [None; 4];
        for k in &from { if all[*k as usize].is_none() { let i = self.c(*k); all[*k as usize] = Some(self.b.op(GroupNonUniformQuadBroadcast, self.u, &[three, v, i])); } }
        let mut got = all[from[0] as usize].unwrap();
        if from.iter().any(|k| *k != from[0]) {
            // which of the four this one is: each hands out its place on the screen's grid
            let me = self.corner();
            for k in 1..4u32 { let i = self.c(k); let is = self.b2(IEqual, me, i); got = self.pick(is, all[from[k as usize] as usize].unwrap(), got); }
        }
        self.set_v(n.dst as usize, got);
        Ok(())
    }
    /// The point's place on the target, in the target's own points.
    fn spot(&mut self) -> Id {
        let v4 = self.b.vec(self.f, 4);
        let g = match self.spot { Some(g) => g, None => { let g = self.b.global(StorageClassInput, v4, &[&[DecorationBuiltIn, BuiltInFragCoord]]); self.spot = Some(g); g } };
        self.b.load(v4, g)
    }
    /// 0 to 3: which point of its square this is, from its place on the screen.
    fn corner(&mut self) -> Id {
        let p = self.spot();
        let one = self.c(1);
        let mut part = |k: u32| { let x = self.b.op(CompositeExtract, self.f, &[p, k]); let x = self.b.op(ConvertFToU, self.u, &[x]); self.b.op(BitwiseAnd, self.u, &[x, one]) };
        let (x, y) = (part(0), part(1));
        let y = self.u2(ShiftLeftLogical, y, one);
        self.u2(BitwiseOr, x, y)
    }
    fn guarded(&mut self, c: Id, f: impl FnOnce(&mut Self)) {
        let (a, b) = (self.b.id(), self.b.id());
        self.b.act(SelectionMerge, &[b, 0]); self.b.act(BranchConditional, &[c, a, b]);
        self.b.label(a); f(self); self.b.act(Branch, &[b]); self.b.label(b);
    }
    fn typed(&mut self, op: u8, n: &Ins, need: usize, data: u32, number: u32) -> Res<()> {
        let form = self.ask.forms.get(need).copied().unwrap_or(0);
        let (count, stores) = ((op & 3) as usize + 1, op >= 4);
        let sizes: &[u32] = match data { 1 => &[8], 2 => &[16], 3 => &[8, 8], 4 => &[32], 5 => &[16, 16], 6 => &[11, 11, 10], 7 => &[10, 11, 11], 8 => &[2, 10, 10, 10], 9 => &[10, 10, 10, 2], 10 => &[8; 4], 11 => &[32, 32], 12 => &[16; 4], 13 => &[32; 3], 14 => &[32; 4],
            0 => { if !stores { for k in 0..count { let z = self.c(0); self.set_v(n.dst as usize + k, z); } } return Ok(()); } _ => return Err(format!("a buffer of form {data}")) };
        let (lo, hi, inside) = self.place(n, form, need);
        // an instruction that names the form itself takes the parts as they come; the list's own order of them is for the others
        let own = matches!(n.what, Do::Typed(_));
        let choice = |k: usize| if own { 4 + k as u32 } else { form >> (3 * k) & 7 };
        let total: u32 = sizes.iter().sum();
        if stores {
            // which of the values becomes which part: the other way round
            let mut parts = vec![];
            for (j, bits) in sizes.iter().enumerate() {
                let k = (0..4).find(|k| choice(*k) == j as u32 + 4).unwrap_or(j);
                parts.push(if k < count { let v = self.get(n.dst + 256 + k as Reg, 0); self.encode(v, *bits, number)? } else { self.c(0) });
            }
            let mut words: Vec<Id> = vec![];
            let mut at = 0;
            for (p, bits) in parts.iter().zip(sizes) {
                if at % 32 == 0 { words.push(*p); } else { let (o, w) = (self.c(at % 32), self.c(*bits)); let last = words.pop().unwrap(); words.push(self.b.op(BitFieldInsert, self.u, &[last, *p, o, w])); }
                at += bits;
            }
            let e = self.active(); let c = self.b2(LogicalAnd, e, inside);
            self.guarded(c, |m| {
                if total < 32 { // only a part of a word; two lanes may write the same word, one of them would be lost
                    m.note("a store of less than a word is not safe between lanes");
                    let (three, eight) = (m.c(3), m.c(8)); let s = m.u2(BitwiseAnd, lo, three); let s = m.u2(IMul, s, eight);
                    let old = m.word(lo, hi); let w = m.c(total); let v = m.b.op(BitFieldInsert, m.u, &[old, words[0], s, w]); m.put_word(lo, hi, v);
                } else { for (k, v) in words.iter().enumerate() { let o = m.c(4 * k as u32); let (l, h) = m.add64(lo, hi, o); m.put_word(l, h, *v); } }
            });
            return Ok(());
        }
        let mut raw = vec![];
        for k in 0..total.div_ceil(32) { let o = self.c(4 * k); let (l, h) = self.add64(lo, hi, o); raw.push(self.word(l, h)); }
        if total < 32 { let (three, eight) = (self.c(3), self.c(8)); let s = self.u2(BitwiseAnd, lo, three); let s = self.u2(IMul, s, eight); raw[0] = self.u2(ShiftRightLogical, raw[0], s); }
        let (mut at, mut parts) = (0, vec![]);
        for bits in sizes {
            let v = if *bits == 32 { raw[at as usize / 32] } else { self.field(raw[at as usize / 32], at % 32, *bits) };
            parts.push(self.decode(v, *bits, number)?);
            at += bits;
        }
        let one = if number == 4 || number == 5 { self.c(1) } else { self.c(1f32.to_bits()) };
        for k in 0..count {
            let v = match choice(k) { 0 => self.c(0), 1 => one, c @ 4.. => match parts.get(c as usize - 4) { Some(p) => *p, None if c == 7 => one, None => self.c(0) }, _ => self.c(0) };
            let z = self.c(0);
            let v = self.pick(inside, v, z);
            self.set_v(n.dst as usize + k, v);
        }
        Ok(())
    }
    fn decode(&mut self, v: Id, bits: u32, number: u32) -> Res<Id> {
        let full = if bits == 32 { u32::MAX } else { (1 << bits) - 1 };
        let sign = |m: &mut Self, v: Id| { if bits == 32 { return m.ui(v); } let (z, w) = (m.c(0), m.c(bits)); let i = m.ui(v); m.b.op(BitFieldSExtract, m.i, &[i, z, w]) };
        Ok(match number {
            0 => { let x = self.b.op(ConvertUToF, self.f, &[v]); let k = self.cf(1.0 / full as f32); let x = self.f2(FMul, x, k); self.fu(x) }
            1 | 6 => { let i = sign(self, v); let x = self.b.op(ConvertSToF, self.f, &[i]); let k = self.cf(1.0 / (full >> 1) as f32); let x = self.f2(FMul, x, k); let l = self.cf(-1.0); let x = self.e(GFMax, &[x, l]); self.fu(x) }
            2 => { let x = self.b.op(ConvertUToF, self.f, &[v]); self.fu(x) }
            3 => { let i = sign(self, v); let x = self.b.op(ConvertSToF, self.f, &[i]); self.fu(x) }
            4 => v,
            5 => { let i = sign(self, v); self.iu(i) }
            7 => match bits {
                32 => v,
                16 => { let v2 = self.b.vec(self.f, 2); let r = self.b.ext(v2, GUnpackHalf2x16, &[v]); let x = self.b.op(CompositeExtract, self.f, &[r, 0]); self.fu(x) }
                // small fractions without a sign: the same as halves with fewer digits
                10 | 11 => { let s = self.c(if bits == 11 { 4 } else { 5 }); let v = self.u2(ShiftLeftLogical, v, s); let v2 = self.b.vec(self.f, 2); let r = self.b.ext(v2, GUnpackHalf2x16, &[v]); let x = self.b.op(CompositeExtract, self.f, &[r, 0]); self.fu(x) }
                _ => return Err(format!("a fraction of {bits} bits")),
            },
            _ => return Err(format!("numbers of kind {number}")),
        })
    }
    fn encode(&mut self, v: Id, bits: u32, number: u32) -> Res<Id> {
        let full = if bits == 32 { u32::MAX } else { (1 << bits) - 1 };
        Ok(match number {
            0 | 1 => { let x = self.uf(v); let (l, h) = (self.cf(if number == 0 { 0.0 } else { -1.0 }), self.cf(1.0)); let x = self.e(GNClamp, &[x, l, h]); let k = self.cf(if number == 0 { full } else { full >> 1 } as f32); let x = self.f2(FMul, x, k); let x = self.e(GRoundEven, &[x]);
                if number == 0 { self.b.op(ConvertFToU, self.u, &[x]) } else { let i = self.b.op(ConvertFToS, self.i, &[x]); let i = self.iu(i); if bits < 32 { self.field(i, 0, bits) } else { i } } }
            4 | 5 => if bits < 32 { self.field(v, 0, bits) } else { v },
            7 if bits == 32 => v,
            7 => { let x = self.uf(v); let z = self.cf(0.0); let v2 = self.b.vec(self.f, 2); let p = self.b.op(CompositeConstruct, v2, &[x, z]); let r = self.b.ext(self.u, GPackHalf2x16, &[p]); if bits == 16 { r } else { let s = self.c(if bits == 11 { 4 } else { 5 }); let r = self.u2(ShiftRightLogical, r, s); self.field(r, 0, bits) } }
            _ => return Err(format!("storing numbers of kind {number}")),
        })
    }

    // ---- pictures
    /// A length of a picture with more points, as the title knows it.
    fn shorter(&mut self, x: Id, down: bool, level: u8) -> Id { let [w, h] = crate::looks::screen(level); let (a, b) = if down { (self.c(1080), self.c(h)) } else { (self.c(1920), self.c(w)) }; let x = self.u2(IMul, x, a); self.u2(UDiv, x, b) }
    /// All points of a larger picture that one point of the title stands for. What is outside for the title
    /// stays outside.
    fn covered(&mut self, c: &[Id], t: Id, level: u8) -> Vec<Id> {
        let half = self.cf(0.5);
        let mut rows: Vec<Vec<Id>> = vec![];
        for (x, s) in c[..2].iter().zip(times(level)) {
            let many = s.ceil() as u32;
            let s = self.cf(s);
            let edge = |m: &mut Self, more: u32| { let n = m.c(more); let x = m.u2(IAdd, *x, n); let x = m.b.op(ConvertUToF, m.f, &[x]); let x = m.f2(FMul, x, s); let x = m.f2(FSub, x, half); let x = m.e(GCeil, &[x]); m.b.op(ConvertFToU, m.u, &[x]) };
            let (from, to) = (edge(self, 0), edge(self, 1));
            let one = self.c(1);
            let last = self.u2(ISub, to, one);
            rows.push((0..many).map(|n| { let n = self.c(n); let x = self.u2(IAdd, from, n); self.b.ext(self.u, GUMin, &[x, last]) }).collect());
        }
        let mut out = vec![];
        for y in &rows[1] { for x in &rows[0] { let mut p = c.to_vec(); (p[0], p[1]) = (*x, *y); out.push(self.b.op(CompositeConstruct, t, &p)); } }
        out
    }
    /// A place the title names in its own points, in a picture that has more of them. A pixel program most often means its own
    /// place or one beside it: so its true place counts, and only the way from there is stretched.
    fn finer(&mut self, picture: Id, c: &[Id], t: Id, level: u8) -> Id {
        let zero = self.c(0);
        let two = self.b.vec(self.u, c.len() as u32);
        let size = self.b.op(ImageQuerySizeLod, two, &[picture, zero]);
        let me = (self.ask.big == level).then(|| self.spot());
        let mut to = c.to_vec();
        for k in 0..2 {
            let s = self.cf(times(level)[k]);
            let x = self.b.op(ConvertSToF, self.f, &[c[k]]);
            let x = if let Some(me) = me {
                let real = self.b.op(CompositeExtract, self.f, &[me, k as u32]);
                let d = self.cf(1.0 / times(level)[k]); let own = self.f2(FMul, real, d); let own = self.e(GFloor, &[own]);
                let way = self.f2(FSub, x, own); let half = self.cf(0.5); let way = self.f2(FMul, way, s); let way = self.f2(FAdd, way, half); let way = self.e(GFloor, &[way]);
                let real = self.e(GFloor, &[real]);
                self.f2(FAdd, real, way)
            } else { let half = self.cf(0.5); let x = self.f2(FAdd, x, half); self.f2(FMul, x, s) };
            let x = self.b.op(ConvertFToS, self.i, &[x]); let x = self.iu(x);
            // what was inside stays inside; what was outside reads nothing, as before
            let n = self.b.op(CompositeExtract, self.u, &[size, k as u32]); let one = self.c(1); let last = self.u2(ISub, n, one);
            let n = self.shorter(n, k == 1, level); let inside = self.b2(ULessThan, c[k], n);
            let x = { let i = self.ui(x); let z = self.ui(zero); let i = self.b.ext(self.i, GSMax, &[i, z]); self.iu(i) };
            let x = self.b.ext(self.u, GUMin, &[x, last]);
            let out = self.c(1 << 20);
            to[k] = self.pick(inside, x, out);
        }
        self.b.op(CompositeConstruct, t, &to)
    }
    fn image(&mut self, op: u8, n: &Ins, w: [usize; 2]) -> Res<()> {
        let form = self.ask.forms.get(w[0]).copied().unwrap_or(9);
        let stores = op == 8 || op == 9;
        let (ty, numbers) = (form & 15, form >> 4 & 3);
        // how it is bound: type, layers, how many coordinates without the layer. A cube is six layers.
        // One row (8, 12) is a flat picture one point high here: `flat` puts the missing place in.
        let flat = ty == 8 || ty == 12;
        let level = (form / BIG & 3) as u8; let big = level > 0;
        let (dim, layers, across) = match ty { 8 => (1, 0, 1), 12 => (1, 1, 1), 10 => (2, 0, 3), 11 | 13 => (1, 1, 2), 9 => (1, 0, 2), _ => return Err(format!("a picture of type {ty}")) };
        let of = [self.f, self.u, self.i][numbers as usize];
        let v4 = self.b.vec(of, 4);
        let key = dim | layers << 2 | numbers << 3 | (stores as u32) << 5;
        let (kind, list) = match self.pictures.iter().find(|p| p.0 == key) { Some(p) => (p.1, p.2), None => {
            let kind = self.b.kind(TypeImage, &[of, dim, 0, layers, 0, if stores { 2 } else { 1 }, 0]);
            let all = self.b.array(kind, None, None);
            let g = self.b.global(StorageClassUniformConstant, all, &[&[DecorationDescriptorSet, 0], &[DecorationBinding, if stores { 2 } else { 0 }]]);
            self.pictures.push((key, kind, g)); (kind, g)
        } };
        let p = self.b.ptr(StorageClassUniformConstant, kind);
        let index = self.own(16 + w[0] as u32);
        let p = self.b.op(AccessChain, p, &[list, index]);
        let picture = self.b.load(kind, p);
        let mut at = n.src[0] + 256;
        let mut next = |m: &mut Self| { at += 1; m.get(at - 1, 0) };
        let gives = |m: &mut Self, r: Id, chosen: &[u32]| { for (k, c) in chosen.iter().enumerate() { let x = m.b.op(CompositeExtract, of, &[r, *c]); let x = if of == m.u { x } else { m.b.op(Bitcast, m.u, &[x]) }; m.set_v(n.dst as usize + k, x); } };
        let chosen: Vec<u32> = (0..4).filter(|k| n.imm >> k & 1 == 1).collect();
        match op {
            0 | 1 | 8 | 9 => {
                let mut c: Vec<Id> = (0..across).map(|_| next(self)).collect();
                if flat { let z = self.c(0); c.push(z); }
                if layers == 1 { c.push(if n.flags & DA != 0 { next(self) } else { self.c(0) }); }
                let lod = if op == 1 || op == 9 { Some(next(self)) } else { None };
                let t = self.b.vec(self.u, c.len() as u32);
                let all = c;
                let c = if all.len() == 1 { all[0] } else { self.b.op(CompositeConstruct, t, &all) };
                if stores {
                    let mut x = vec![];
                    let mut from = n.dst + 256;
                    for k in 0..4 { x.push(if n.imm >> k & 1 == 1 { from += 1; let v = self.get(from - 1, 0); if of == self.u { v } else { self.b.op(Bitcast, of, &[v]) } } else { let z = self.c(0); if of == self.u { z } else { self.b.op(Bitcast, of, &[z]) } }); }
                    let x = self.b.op(CompositeConstruct, v4, &x);
                    let places = if big { self.covered(&all, t, level) } else { vec![c] };
                    let e = self.active();
                    self.b.when(e, |b| for c in places { b.act(ImageWrite, &[picture, c, x]); });
                } else { let l = match lod { Some(l) => l, None => self.c(0) }; let c = if big { self.finer(picture, &all, t, level) } else { c }; let r = self.b.op(ImageFetch, v4, &[picture, c, 2, l]); gives(self, r, &chosen); }
                Ok(())
            }
            14 => {
                let l = next(self); let count = across + layers + flat as u32; let t = self.b.vec(self.u, count);
                let r = self.b.op(ImageQuerySizeLod, t, &[picture, l]); let levels = self.b.op(ImageQueryLevels, self.u, &[picture]);
                for (k, c) in chosen.iter().enumerate() { let c = &if flat && *c == 1 && layers == 1 { 2 } else if flat && *c == 2 { 9 } else { *c }; let x = if *c == 3 { levels } else if *c < count { if count == 1 { r } else { let x = self.b.op(CompositeExtract, self.u, &[r, *c]); if big && *c < 2 { self.shorter(x, *c == 1, level) } else { x } } } else { self.c(1) }; self.set_v(n.dst as usize + k, x); }
                Ok(())
            }
            32..=95 | 104..=111 => {
                let gather = (64..96).contains(&op);
                let (how, compares, offset) = if op >= 104 { (2, op >> 1 & 1 == 1, op >> 2 & 1 == 1) } else { (op & 7, op >> 3 & 1 == 1, op >> 4 & 1 == 1) };
                let off = if offset { Some(next(self)) } else { None };
                let bias = if how == 5 || how == 6 { let b = next(self); Some(self.uf(b)) } else { None };
                let compare = if compares { let c = next(self); Some(self.uf(c)) } else { None };
                let slopes = if how == 2 || how == 3 { let s: Vec<Id> = (0..2 * across).map(|_| { let x = next(self); self.uf(x) }).collect(); Some(s) } else { None };
                let mut c: Vec<Id> = (0..across).map(|_| { let x = next(self); self.uf(x) }).collect();
                if ty == 11 { let one = self.cf(-1.0); for x in &mut c { *x = self.f2(FAdd, *x, one); } }
                if flat { let h = self.cf(0.5); c.push(h); }
                if layers == 1 { c.push(if ty == 11 || n.flags & DA != 0 { let x = next(self); self.uf(x) } else { self.cf(0.0) }); }
                let lod = match how { 4 => { let x = next(self); Some(self.uf(x)) } 7 => Some(self.cf(0.0)), _ => None };
                let t = self.b.vec(self.f, c.len() as u32);
                if let Some(o) = off { // six bits each, in steps of the picture: added to the place itself
                    let l = self.c(0); let count = across + layers + flat as u32; let ti = self.b.vec(self.u, count);
                    let size = self.b.op(ImageQuerySizeLod, ti, &[picture, l]);
                    for k in 0..across { let (a, w) = (self.c(8 * k), self.c(6)); let i = self.ui(o); let i = self.b.op(BitFieldSExtract, self.i, &[i, a, w]); let x = self.b.op(ConvertSToF, self.f, &[i]); let s = if count == 1 { size } else { self.b.op(CompositeExtract, self.u, &[size, k]) }; let s = if big { self.shorter(s, k == 1, level) } else { s }; let s = self.b.op(ConvertUToF, self.f, &[s]); let x = self.f2(FDiv, x, s); c[k as usize] = self.f2(FAdd, c[k as usize], x); }
                }
                let at = if c.len() == 1 { c[0] } else { self.b.op(CompositeConstruct, t, &c) };
                let (st, sampler) = (self.b.kind(TypeSampler, &[]), self.sampler);
                let list = match sampler { Some(s) => s, None => { let all = self.b.array(st, None, None); let g = self.b.global(StorageClassUniformConstant, all, &[&[DecorationDescriptorSet, 0], &[DecorationBinding, 1]]); self.sampler = Some(g); g } };
                let p = self.b.ptr(StorageClassUniformConstant, st);
                let index = self.own(16 + w[1] as u32);
                let p = self.b.op(AccessChain, p, &[list, index]);
                let s = self.b.load(st, p);
                let both = self.b.kind(TypeSampledImage, &[kind]);
                let both = self.b.op(SampledImage, both, &[picture, s]);
                if gather {
                    let part = self.c(chosen.first().copied().unwrap_or(0));
                    let r = if let Some(d) = compare { self.b.op(ImageDrefGather, v4, &[both, at, d]) } else { self.b.op(ImageGather, v4, &[both, at, part]) };
                    gives(self, r, &[0, 1, 2, 3]);
                    return Ok(());
                }
                let mut more: Vec<u32> = vec![];
                let explicit = lod.is_some() || slopes.is_some() || self.ask.stage != Stage::Pixel;
                if let Some(l) = lod { more = vec![2, l]; } else if let Some(s) = &slopes {
                    let g = self.b.vec(self.f, across + flat as u32);
                    let (x, y) = if flat { let z = self.cf(0.0); (self.b.op(CompositeConstruct, g, &[s[0], z]), self.b.op(CompositeConstruct, g, &[s[1], z])) } else { (self.b.op(CompositeConstruct, g, &s[..across as usize]), self.b.op(CompositeConstruct, g, &s[across as usize..])) };
                    more = vec![4, x, y];
                } else if explicit { let z = self.cf(0.0); more = vec![2, z]; } else if let Some(b) = bias { more = vec![1, b]; }
                let mut words = vec![both, at]; words.extend(compare); words.extend(more);
                let code = match (compare.is_some(), explicit) { (false, false) => ImageSampleImplicitLod, (false, true) => ImageSampleExplicitLod, (true, false) => ImageSampleDrefImplicitLod, _ => ImageSampleDrefExplicitLod };
                if compare.is_some() { let r = self.b.op(code, self.f, &words); let r = self.fu(r); for k in 0..chosen.len() { self.set_v(n.dst as usize + k, r); } } else { let r = self.b.op(code, v4, &words); gives(self, r, &chosen); }
                Ok(())
            }
            _ => Err(format!("a picture operation, {op}")),
        }
    }
}
const SCMP: [u32; 12] = [IEqual, INotEqual, SGreaterThan, SGreaterThanEqual, SLessThan, SLessThanEqual, IEqual, INotEqual, UGreaterThan, UGreaterThanEqual, ULessThan, ULessThanEqual];
impl Build {
    fn kind_true(&mut self, bo: Id) -> Id { let z = self.c(0); self.op(IEqual, bo, &[z, z]) }
    fn kind_false(&mut self, bo: Id) -> Id { let z = self.c(0); self.op(INotEqual, bo, &[z, z]) }
}

/// The code with the part that fetches vertices put in the place of its call. `call(register)` gives that part's address.
pub fn whole(read: impl Fn(u64) -> u32, at: u64, call: impl Fn(Reg) -> Option<u64>) -> Res<Vec<Ins>> {
    let code = gcn::read(|i| read(at + 4 * i as u64))?;
    let Some(k) = code.iter().position(|n| n.what == Do::Sop1(0x21)) else { return Ok(code) };
    let from = call(code[k].src[0]).filter(|a| *a != 0).ok_or("a program calls a part that is not there")?;
    let part = gcn::read(|i| read(from + 4 * i as u64))?;
    if part.iter().any(|n| matches!(n.what, Do::Sopp(2 | 4..=9))) { return Err("the fetch of vertices has jumps".into()); }
    let mut o = code[..k].to_vec();
    o.extend(part.into_iter().filter(|n| !matches!(n.what, Do::Sop1(0x20) | Do::Sopp(1))).map(|mut n| { n.place = code[k].place; n }));
    o.extend_from_slice(&code[k + 1..]);
    Ok(o)
}

/// The title's soft discs (smoke, mist, glow): for the console each is one point that is divided into twelve triangles round a
/// middle. The division is always the same, so no special way of the card is needed: for each corner the first program fetches the
/// point and leaves it in a small memory of its own, and the second one goes on from there with the corner's place on a square.
pub fn disc(first: Vec<Ins>, second: Vec<Ins>) -> Res<Vec<Ins>> {
    if first.iter().any(|n| matches!(n.what, Do::Sopp(2 | 4..=9))) { return Err("the first of two programs has jumps".into()); }
    let mut o: Vec<Ins> = first.into_iter().filter(|n| n.what != Do::Sopp(1)).collect();
    let from = o.iter().map(|n| n.place).max().unwrap_or(0) + 1;
    let one = |place, what, dst, src| Ins { place, what, dst, src: [src, 0, 0], at: 0, at2: 0, imm: 0, lit: 0, flags: 0, carry: gcn::VCC };
    o.extend((0..16).map(|k| one(from + k, Do::Sop1(3), k as Reg, gcn::SECOND + k as Reg)));
    // across and down on the square, the number of the point in its group and among all
    o.extend([(0, 256 + 254), (1, 256 + 255), (2, 128), (3, 256 + 253)].into_iter().zip(16..).map(|((d, s), k)| one(from + k, Do::Vop1(1), d, s)));
    o.extend(second.into_iter().map(|mut n| { n.place += from + 32; n }));
    Ok(o)
}
/// The title's sparks and trails: a point goes through a program that makes a strip, or several, of up to so many corners of it, and a third one
/// hands those on. Here too all run one after the other, for each corner of each triangle.
pub fn strip(first: Vec<Ins>, second: Vec<Ins>, third: Vec<Ins>) -> Res<Vec<Ins>> {
    let turn = |c: Vec<Ins>, from: u8, to: u8| -> Res<Vec<Ins>> {
        if c.iter().rposition(|n| n.what == Do::Sopp(1)) != c.iter().position(|n| n.what == Do::Sopp(1)) { return Err("a program for strips with several ends".into()); }
        Ok(c.into_iter().map(|mut n| { match n.what { Do::Buffer(12) => n.what = Do::Lap(from), Do::Buffer(28) => n.what = Do::Lap(to), Do::Sopp(1) => n.what = Do::Sopp(0), _ => {} } n }).collect())
    };
    let first = turn(first, 1, 0)?;
    if first.iter().any(|n| matches!(n.what, Do::Sopp(2 | 4..=9))) { return Err("the first of three programs has jumps".into()); }
    let mut o = first;
    let one = |place, what, dst, src| Ins { place, what, dst, src: [src, 0, 0], at: 0, at2: 0, imm: 0, lit: 0, flags: 0, carry: gcn::VCC };
    let from = o.iter().map(|n| n.place).max().unwrap_or(0) + 1;
    o.extend((0..16).map(|k| one(from + k, Do::Sop1(3), k as Reg, gcn::SECOND + k as Reg)));
    o.extend((0..8).map(|k| one(from + 16 + k, Do::Vop1(1), k as Reg, 128)));
    o.extend(turn(second, 1, 2)?.into_iter().map(|mut n| { n.place += from + 32; n }));
    let from = o.iter().map(|n| n.place).max().unwrap_or(0) + 1;
    o.push(one(from, Do::Sop1(3), 2, 128));
    // where the console keeps the corners does not matter here
    o.extend(turn(third, 3, 3)?.into_iter().filter(|n| !matches!(n.what, Do::Smrd(_))).map(|mut n| { n.place += from + 1; n }));
    Ok(o)
}
/// How many corners are drawn for each point.
pub fn corners(discs: u32) -> u32 { match discs { 0 => 1, 1 => 36, n => 3 * (n - 2) } }

/// Translates programs kept earlier (vs_, ps_, cs_ .bin), for a check without the title: their words go beside them as .spv.
pub fn offline(folder: &str) -> Res<()> {
    let (mut good, mut bad) = (0, 0);
    for e in std::fs::read_dir(folder).map_err(|e| e.to_string())?.flatten() {
        let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
        let stage = match &name.get(..3).unwrap_or("")[..] { "vs_" => Stage::Vertex, "ps_" => Stage::Pixel, "cs_" => Stage::Compute, _ => continue };
        if !name.ends_with(".bin") { continue; }
        let b = std::fs::read(&path).map_err(|e| e.to_string())?;
        let made = gcn::read(|i| b.get(4 * i..4 * i + 4).map_or(0xbf81_0000, |w| u32::from_le_bytes(w.try_into().unwrap()))).and_then(|code| {
            let (needs, which, _) = gcn::needs(&code);
            // all kinds of pictures and numbers a program may meet; an array program may refuse some
            for (v, (ty, numbers)) in [(9, 0), (9, 1), (9, 2), (8, 0), (10, 0), (11, 0), (12, 0), (13, 0)].into_iter().enumerate() {
                let (rectangle, both_ways) = (v == 1, v == 1);
                let ask = Ask { stage, user: 16, groups: 1, locals: 0, size: [64, 1, 1], discs: 0, rectangle, both_ways, record: false, inputs: 0x302, attributes: (0..8).collect(), targets: [1, 0, 0, 0, 0, 0, 0, 0], depth: false, big: 0, forms: needs.iter().map(|n| if n.kind == Use::Buffer { 0x7_7fac } else { ty | numbers << 4 }).collect() };
                let s = make(&code, &which, &ask)?;
                std::fs::write(path.with_extension(format!("{v}.spv")), s.words.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>()).map_err(|e| e.to_string())?;
            }
            Ok(())
        });
        match made { Ok(()) => good += 1, Err(e) => { bad += 1; println!("NOTE  {name}: {e}"); } }
    }
    println!("{}  {good} programs translated, {bad} not", if bad == 0 { "PASS" } else { "STOP" });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn read(w: &[u32]) -> Vec<Ins> { gcn::read(|i| w.get(i as usize).copied().unwrap_or(0xbf81_0000)).unwrap() }
    /// Three programs become one: what they leave for each other goes from hand to hand, and only the last end stays.
    #[test]
    fn three_programs_in_one() {
        let (store, load, end) = ([0xe070_4000, 0x8000_0100], [0xe030_4000, 0x8003_0100], 0xbf81_0000);
        let a = read(&[store[0], store[1], end]);
        let b = read(&[load[0], load[1], store[0], store[1], 0xbf90_0022, end]);
        let c = read(&[load[0], load[1], end]);
        let o = strip(a, b, c).unwrap();
        let laps: Vec<u8> = o.iter().filter_map(|n| if let Do::Lap(k) = n.what { Some(k) } else { None }).collect();
        assert_eq!(laps, [0, 1, 2, 3]);
        assert!(o.windows(2).all(|w| w[0].place < w[1].place), "places must go up");
        assert!(o.iter().any(|n| n.what == Do::Sopp(16) && n.imm & 0x3f == 0x22));
        assert!(strip(read(&[0xbf82_0000, end]), read(&[end]), read(&[end])).is_err(), "jumps in the first are not known");
    }
    /// The list's own order of its parts holds for reads that take their form from the list, not for those that name it.
    #[test]
    fn whose_order_of_parts() {
        let words = |code: [u32; 3], order: u32| {
            let code = read(&code);
            let (needs, which, _) = gcn::needs(&code);
            let ask = Ask { stage: Stage::Compute, user: 16, groups: 1, locals: 0, size: [64, 1, 1], discs: 0, rectangle: false, both_ways: false, record: false, inputs: 0, attributes: vec![], targets: [0; 8], depth: false, big: 0, forms: vec![order | 7 << 12 | 14 << 15; needs.len()] };
            make(&code, &which, &ask).unwrap().words
        };
        // four numbers: named by the instruction (dfmt 14, nfmt 7), then by the list
        let (named, listed) = ([0xebf3_2000, 0x8001_0100, 0xbf81_0000], [0xe00c_2000, 0x8001_0100, 0xbf81_0000]);
        assert!(words(named, 0o1004) == words(named, 0o7654));
        assert!(words(listed, 0o1004) != words(listed, 0o7654));
    }
    #[test]
    fn corners_for_each_point() { assert_eq!([0, 1, 4, 8].map(corners), [1, 36, 6, 18]); }
}
