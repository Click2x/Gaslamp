// SPDX-License-Identifier: GPL-3.0-or-later
//! For programs of our own on the card: numbers that are added and multiplied as in ordinary Rust, written down as SPIR-V.
//! Such a program is a compute program over blocks of 8 by 8 points. It is pushed the address of its numbers.
use crate::{ops::*, spirv::{Build, Id}};
use std::{cell::RefCell, ops::{Add, Div, Mul, Neg, Sub}};

pub struct Pen { b: RefCell<Build>, f: Id, u: Id, i: Id, bo: Id, main: Id, given: Id, word: Id, me: Id, reads: (Id, Id), samplers: (Id, Id), writes: (Id, Id), query: std::cell::Cell<Id> }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind { F, U, I, B }
/// One to four numbers.
#[derive(Clone, Copy)]
pub struct V<'a> { pub p: &'a Pen, id: Id, n: u32, k: Kind }

impl Pen {
    /// `rays`: it sends rays, which only some cards can do.
    pub fn new(rays: bool) -> Pen {
        let mut can = vec![CapabilityShader, CapabilityInt64, CapabilityPhysicalStorageBufferAddresses, CapabilityRuntimeDescriptorArray, CapabilityStorageImageWriteWithoutFormat];
        if rays { can.push(CapabilityRayQueryKHR); }
        let mut b = Build::new(&can, if rays { &["SPV_KHR_ray_query"] } else { &[] });
        let (u, i, f, bo, l) = (b.u32(), b.i32(), b.f32(), b.bool(), b.u64());
        let u3 = b.vec(u, 3);
        let block = b.block(&[(l, 0)], true);
        let push = b.global(StorageClassPushConstant, block, &[]);
        let kinds = { let r = b.kind(TypeImage, &[f, 1, 0, 0, 0, 1, 0]); let s = b.kind(TypeSampler, &[]); let w = b.kind(TypeImage, &[f, 1, 0, 0, 0, 2, 0]); (r, s, w) };
        let mut list = |kind: Id, binding: u32| { let all = b.array(kind, None, None); (kind, b.global(StorageClassUniformConstant, all, &[&[DecorationDescriptorSet, 0], &[DecorationBinding, binding]])) };
        let (reads, samplers, writes) = (list(kinds.0, 0), list(kinds.1, 1), list(kinds.2, 2));
        let me = b.global(StorageClassInput, u3, &[&[DecorationBuiltIn, BuiltInGlobalInvocationId]]);
        let one = b.block(&[(f, 0)], true);
        let word = b.ptr(StorageClassPhysicalStorageBuffer, one);
        let main = b.id();
        let p = b.ptr(StorageClassPushConstant, l); let zero = b.c(0); let p = b.op(AccessChain, p, &[push, zero]); let given = b.load(l, p);
        let me = b.load(u3, me);
        Pen { b: RefCell::new(b), f, u, i, bo, main, given, word, me, reads, samplers, writes, query: Default::default() }
    }
    fn ty(&self, k: Kind, n: u32) -> Id { let t = match k { Kind::F => self.f, Kind::U => self.u, Kind::I => self.i, Kind::B => self.bo }; self.b.borrow_mut().vec(t, n) }
    fn v(&self, k: Kind, n: u32, id: Id) -> V<'_> { V { p: self, id, n, k } }
    fn op(&self, op: u32, k: Kind, n: u32, words: &[Id]) -> V<'_> { let t = self.ty(k, n); let id = self.b.borrow_mut().op(op, t, words); self.v(k, n, id) }
    fn ext(&self, op: u32, k: Kind, n: u32, words: &[Id]) -> V<'_> { let t = self.ty(k, n); let id = self.b.borrow_mut().ext(t, op, words); self.v(k, n, id) }
    pub fn num(&self, x: f32) -> V<'_> { let id = self.b.borrow_mut().cf(x); self.v(Kind::F, 1, id) }
    pub fn whole(&self, x: i32) -> V<'_> { let id = self.b.borrow_mut().ci(x); self.v(Kind::I, 1, id) }
    /// Several numbers as one.
    pub fn all<'a>(&'a self, v: &[V<'a>]) -> V<'a> { let ids: Vec<Id> = v.iter().map(|v| v.id).collect(); self.op(CompositeConstruct, v[0].k, v.iter().map(|v| v.n).sum(), &ids) }
    pub fn two(&self, x: f32, y: f32) -> V<'_> { self.all(&[self.num(x), self.num(y)]) }
    /// The point this run is for.
    pub fn spot(&self) -> V<'_> { let v = self.v(Kind::U, 3, self.me); self.all(&[v.at(0), v.at(1)]) }
    /// A number the program was given.
    pub fn given(&self, k: u32) -> V<'_> {
        let mut b = self.b.borrow_mut();
        let (l, o) = (b.u64(), b.cl(4 * k as u64));
        let at = b.op(IAdd, l, &[self.given, o]); let at = b.op(ConvertUToPtr, self.word, &[at]);
        let (p, zero) = (b.ptr(StorageClassPhysicalStorageBuffer, self.f), b.c(0)); let p = b.op(AccessChain, p, &[at, zero]);
        let id = b.op(Load, self.f, &[p, 2, 4]);
        self.v(Kind::F, 1, id)
    }
    pub fn given_many(&self, k: u32, n: u32) -> V<'_> { let v: Vec<V> = (0..n).map(|j| self.given(k + j)).collect(); self.all(&v) }
    /// Two given words as one address.
    pub fn given_long(&self, k: u32) -> V<'_> {
        let mut b = self.b.borrow_mut();
        let (l, o) = (b.u64(), b.cl(4 * k as u64));
        let at = b.op(IAdd, l, &[self.given, o]);
        let two = b.block(&[(l, 0)], true); let p = b.ptr(StorageClassPhysicalStorageBuffer, two);
        let at = b.op(ConvertUToPtr, p, &[at]);
        let (p, zero) = (b.ptr(StorageClassPhysicalStorageBuffer, l), b.c(0)); let p = b.op(AccessChain, p, &[at, zero]);
        let id = b.op(Load, l, &[p, 2, 8]);
        self.v(Kind::U, 1, id)
    }
    /// A ray through what `rays::Rays` built: whether it meets anything between the two distances, and how far away.
    pub fn ray<'a>(&'a self, world: V<'a>, from: V<'a>, least: V<'a>, way: V<'a>, most: V<'a>) -> (V<'a>, V<'a>) {
        let mut b = self.b.borrow_mut();
        let (kind, query) = (b.kind(TypeAccelerationStructureKHR, &[]), b.kind(TypeRayQueryKHR, &[]));
        let known = self.query.get();
        let q = if known != 0 { known } else { let q = b.local(query, None); self.query.set(q); q };
        let w = b.op(ConvertUToAccelerationStructureKHR, kind, &[world.id]);
        let (flags, mask) = (b.c(1), b.c(0xff)); // everything is solid: one step finds the nearest
        b.act(RayQueryInitializeKHR, &[q, w, flags, mask, from.id, least.id, way.id, most.id]);
        b.op(RayQueryProceedKHR, self.bo, &[q]);
        let one = b.ci(1);
        let (what, none) = (b.op(RayQueryGetIntersectionTypeKHR, self.u, &[q, one]), b.c(0));
        let hit = b.op(INotEqual, self.bo, &[what, none]);
        // how far is only known where something was met
        let far = b.local(self.f, None);
        b.store(far, most.id);
        b.when(hit, |b| { let t = b.op(RayQueryGetIntersectionTKHR, self.f, &[q, one]); b.store(far, t); });
        let t = b.load(self.f, far);
        drop(b);
        (self.v(Kind::B, 1, hit), self.v(Kind::F, 1, t))
    }
    fn pick(&self, (kind, all): (Id, Id), k: V) -> Id { let mut b = self.b.borrow_mut(); let k = b.op(Bitcast, self.u, &[k.id]); let p = b.ptr(StorageClassUniformConstant, kind); let p = b.op(AccessChain, p, &[all, k]); b.load(kind, p) }
    /// One point of a picture; its place in whole numbers.
    pub fn fetch<'a>(&'a self, picture: V<'a>, at: V<'a>) -> V<'a> { let i = self.pick(self.reads, picture); let zero = self.whole(0); self.op(ImageFetch, Kind::F, 4, &[i, at.id, 2, zero.id]) }
    /// A picture at a place from 0 to 1, mixed as the sampler says.
    pub fn sample<'a>(&'a self, picture: V<'a>, sampler: V<'a>, at: V<'a>) -> V<'a> {
        let (i, s) = (self.pick(self.reads, picture), self.pick(self.samplers, sampler));
        let x = { let mut b = self.b.borrow_mut(); let t = b.kind(TypeSampledImage, &[self.reads.0]); b.op(SampledImage, t, &[i, s]) };
        let zero = self.num(0.0); self.op(ImageSampleExplicitLod, Kind::F, 4, &[x, at.id, 2, zero.id])
    }
    /// One of two ways to numbers, and only that one is gone. What is made inside must not be used outside, except the result.
    pub fn either<'a>(&'a self, cond: V<'a>, yes: impl FnOnce() -> V<'a>, no: impl FnOnce() -> V<'a>, n: u32) -> V<'a> {
        let t = self.ty(Kind::F, n);
        let (keep, a, e, m) = { let mut b = self.b.borrow_mut(); let k = b.local(t, None); (k, b.id(), b.id(), b.id()) };
        { let mut b = self.b.borrow_mut(); b.act(SelectionMerge, &[m, 0]); b.act(BranchConditional, &[cond.id, a, e]); b.label(a); }
        let x = yes(); assert!(x.n == n && x.k == Kind::F);
        { let mut b = self.b.borrow_mut(); b.store(keep, x.id); b.act(Branch, &[m]); b.label(e); }
        let x = no(); assert!(x.n == n && x.k == Kind::F);
        { let mut b = self.b.borrow_mut(); b.store(keep, x.id); b.act(Branch, &[m]); b.label(m); }
        let id = self.b.borrow_mut().load(t, keep);
        self.v(Kind::F, n, id)
    }
    pub fn write(&self, picture: V, at: V, value: V) { let i = self.pick(self.writes, picture); self.b.borrow_mut().act(ImageWrite, &[i, at.id, value.id]); }
    pub fn done(self) -> Vec<u32> { let mut b = self.b.into_inner(); let void = b.void(); b.act(Return, &[]); b.close(self.main, void, &[]); b.finish(ExecutionModelGLCompute, self.main, &[&[ExecutionModeLocalSize, 8, 8, 1]]) }
}
impl<'a> V<'a> {
    pub fn at(self, k: u32) -> V<'a> { if self.n == 1 { self } else { self.p.op(CompositeExtract, self.k, 1, &[self.id, k]) } }
    /// One number made into as many as `n`.
    fn wide(self, n: u32) -> V<'a> { if self.n == n { self } else { assert_eq!(self.n, 1); self.p.op(CompositeConstruct, self.k, n, &vec![self.id; n as usize]) } }
    fn with(self, o: V<'a>, f: u32, i: u32) -> V<'a> { let n = self.n.max(o.n); let (a, b) = (self.wide(n), o.wide(n)); assert_eq!(a.k, b.k); self.p.op(if a.k == Kind::F { f } else { i }, a.k, n, &[a.id, b.id]) }
    fn ext(self, op: u32, more: &[V<'a>]) -> V<'a> { let mut w = vec![self.id]; w.extend(more.iter().map(|m| m.wide(self.n).id)); self.p.ext(op, self.k, self.n, &w) }
    pub fn min(self, o: V<'a>) -> V<'a> { self.ext(if self.k == Kind::F { GFMin } else { GSMin }, &[o]) }
    pub fn max(self, o: V<'a>) -> V<'a> { self.ext(if self.k == Kind::F { GFMax } else { GSMax }, &[o]) }
    pub fn clamp(self, a: V<'a>, b: V<'a>) -> V<'a> { self.max(a).min(b) }
    pub fn floor(self) -> V<'a> { self.ext(GFloor, &[]) }
    pub fn abs(self) -> V<'a> { self.ext(GFAbs, &[]) }
    pub fn sqrt(self) -> V<'a> { self.ext(GSqrt, &[]) }
    pub fn sin(self) -> V<'a> { self.ext(GSin, &[]) }
    pub fn cos(self) -> V<'a> { self.ext(GCos, &[]) }
    pub fn ln(self) -> V<'a> { self.ext(GLog, &[]) }
    pub fn exp(self) -> V<'a> { self.ext(GExp, &[]) }
    pub fn dot(self, o: V<'a>) -> V<'a> { self.p.op(Dot, Kind::F, 1, &[self.id, o.id]) }
    /// From this to `o` by the part `t`.
    pub fn mix(self, o: V<'a>, t: V<'a>) -> V<'a> { self + (o - self) * t }
    pub fn less(self, o: V<'a>) -> V<'a> { assert_eq!((self.n, o.n), (1, 1)); self.p.op(if self.k == Kind::F { FOrdLessThan } else { SLessThan }, Kind::B, 1, &[self.id, o.id]) }
    pub fn and(self, o: V<'a>) -> V<'a> { self.p.op(LogicalAnd, Kind::B, 1, &[self.id, o.id]) }
    /// `a` where this holds, else `b`.
    pub fn choose(self, a: V<'a>, b: V<'a>) -> V<'a> { let c = self.wide(a.n); self.p.op(Select, a.k, a.n, &[c.id, a.id, b.id]) }
    pub fn to_whole(self) -> V<'a> { self.p.op(if self.k == Kind::F { ConvertFToS } else { Bitcast }, Kind::I, self.n, &[self.id]) }
    pub fn to_num(self) -> V<'a> { self.p.op(if self.k == Kind::U { ConvertUToF } else { ConvertSToF }, Kind::F, self.n, &[self.id]) }
}
impl<'a> Add for V<'a> { type Output = V<'a>; fn add(self, o: V<'a>) -> V<'a> { self.with(o, FAdd, IAdd) } }
impl<'a> Sub for V<'a> { type Output = V<'a>; fn sub(self, o: V<'a>) -> V<'a> { self.with(o, FSub, ISub) } }
impl<'a> Mul for V<'a> { type Output = V<'a>; fn mul(self, o: V<'a>) -> V<'a> { self.with(o, FMul, IMul) } }
impl<'a> Div for V<'a> { type Output = V<'a>; fn div(self, o: V<'a>) -> V<'a> { self.with(o, FDiv, UDiv) } }
impl<'a> Add<f32> for V<'a> { type Output = V<'a>; fn add(self, o: f32) -> V<'a> { self + self.p.num(o) } }
impl<'a> Sub<f32> for V<'a> { type Output = V<'a>; fn sub(self, o: f32) -> V<'a> { self - self.p.num(o) } }
impl<'a> Mul<f32> for V<'a> { type Output = V<'a>; fn mul(self, o: f32) -> V<'a> { self * self.p.num(o) } }
impl<'a> Div<f32> for V<'a> { type Output = V<'a>; fn div(self, o: f32) -> V<'a> { self / self.p.num(o) } }
impl<'a> Neg for V<'a> { type Output = V<'a>; fn neg(self) -> V<'a> { self * -1.0 } }
