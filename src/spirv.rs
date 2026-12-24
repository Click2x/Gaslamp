// SPDX-License-Identifier: GPL-3.0-or-later
//! Puts a SPIR-V module together: the form in which Vulkan takes programs.
use crate::ops::*;
use std::collections::HashMap;

pub type Id = u32;
#[derive(Default)]
pub struct Build {
    next: Id,
    head: Vec<u32>,
    marks: Vec<u32>,
    kinds: Vec<u32>,
    known: HashMap<Vec<u32>, Id>,
    /// the code of the function being written
    pub code: Vec<u32>,
    /// its variables, which must stand at its start
    pub vars: Vec<u32>,
    done: Vec<u32>,
    pub glsl: Id,
    pub seen: Vec<Id>,
}

fn put(to: &mut Vec<u32>, op: u32, words: &[u32]) { to.push((words.len() as u32 + 1) << 16 | op); to.extend(words); }
fn letters(s: &str) -> Vec<u32> { let mut b = s.as_bytes().to_vec(); b.push(0); while b.len() % 4 != 0 { b.push(0); } b.chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect() }

impl Build {
    pub fn new(needs: &[u32], more: &[&str]) -> Build {
        let mut b = Build { next: 1, ..Default::default() };
        for n in needs { put(&mut b.head, Capability, &[*n]); }
        for m in more { put(&mut b.head, Extension, &letters(m)); }
        b.glsl = b.id();
        let mut w = vec![b.glsl]; w.extend(letters("GLSL.std.450"));
        put(&mut b.head, ExtInstImport, &w);
        put(&mut b.head, MemoryModel, &[5348, 1]); // physical storage buffers, GLSL 450
        b
    }
    pub fn id(&mut self) -> Id { self.next += 1; self.next - 1 }
    /// A type or a constant, each only once.
    fn once(&mut self, op: u32, ty: Option<Id>, words: &[u32]) -> Id {
        let mut key = vec![op, ty.unwrap_or(0)]; key.extend(words);
        if let Some(i) = self.known.get(&key) { return *i; }
        let i = self.id();
        let mut w: Vec<u32> = ty.into_iter().collect(); w.push(i); w.extend(words);
        put(&mut self.kinds, op, &w);
        self.known.insert(key, i);
        i
    }
    pub fn void(&mut self) -> Id { self.once(TypeVoid, None, &[]) }
    pub fn bool(&mut self) -> Id { self.once(TypeBool, None, &[]) }
    pub fn u32(&mut self) -> Id { self.once(TypeInt, None, &[32, 0]) }
    pub fn i32(&mut self) -> Id { self.once(TypeInt, None, &[32, 1]) }
    pub fn u64(&mut self) -> Id { self.once(TypeInt, None, &[64, 0]) }
    pub fn f32(&mut self) -> Id { self.once(TypeFloat, None, &[32]) }
    pub fn vec(&mut self, of: Id, n: u32) -> Id { if n == 1 { of } else { self.once(TypeVector, None, &[of, n]) } }
    pub fn ptr(&mut self, class: u32, of: Id) -> Id { self.once(TypePointer, None, &[class, of]) }
    pub fn kind(&mut self, op: u32, words: &[u32]) -> Id { self.once(op, None, words) }
    pub fn pair(&mut self) -> Id { let u = self.u32(); self.once(TypeStruct, None, &[u, u]) }
    pub fn function(&mut self, back: Id, take: &[Id]) -> Id { let mut w = vec![back]; w.extend(take); self.once(TypeFunction, None, &w) }
    pub fn c(&mut self, v: u32) -> Id { let t = self.u32(); self.once(Constant, Some(t), &[v]) }
    pub fn ci(&mut self, v: i32) -> Id { let t = self.i32(); self.once(Constant, Some(t), &[v as u32]) }
    pub fn cl(&mut self, v: u64) -> Id { let t = self.u64(); self.once(Constant, Some(t), &[v as u32, (v >> 32) as u32]) }
    pub fn cf(&mut self, v: f32) -> Id { let t = self.f32(); self.once(Constant, Some(t), &[v.to_bits()]) }
    /// A structure that is laid out as said; each call makes a new one.
    pub fn block(&mut self, parts: &[(Id, u32)], block: bool) -> Id {
        let i = self.id();
        let mut w = vec![i]; w.extend(parts.iter().map(|p| p.0));
        put(&mut self.kinds, TypeStruct, &w);
        for (k, p) in parts.iter().enumerate() { put(&mut self.marks, MemberDecorate, &[i, k as u32, DecorationOffset, p.1]); }
        if block { self.mark(i, &[DecorationBlock]); }
        i
    }
    pub fn array(&mut self, of: Id, n: Option<u32>, step: Option<u32>) -> Id {
        let i = if let Some(n) = n { let n = self.c(n); let i = self.id(); put(&mut self.kinds, TypeArray, &[i, of, n]); i } else { let i = self.id(); put(&mut self.kinds, TypeRuntimeArray, &[i, of]); i };
        if let Some(s) = step { self.mark(i, &[DecorationArrayStride, s]); }
        i
    }
    pub fn mark(&mut self, id: Id, words: &[u32]) { let mut w = vec![id]; w.extend(words); put(&mut self.marks, Decorate, &w); }
    /// A variable of the whole module.
    pub fn global(&mut self, class: u32, of: Id, marks: &[&[u32]]) -> Id {
        let p = self.ptr(class, of);
        let i = self.id();
        put(&mut self.kinds, Variable, &[p, i, class]);
        for m in marks { self.mark(i, m); }
        self.seen.push(i);
        i
    }
    pub fn local(&mut self, of: Id, first: Option<Id>) -> Id {
        let p = self.ptr(StorageClassFunction, of);
        let i = self.id();
        let mut w = vec![p, i, StorageClassFunction]; w.extend(first);
        put(&mut self.vars, Variable, &w);
        i
    }
    /// An operation with a result.
    pub fn op(&mut self, op: u32, ty: Id, words: &[u32]) -> Id { let i = self.id(); let mut w = vec![ty, i]; w.extend(words); put(&mut self.code, op, &w); i }
    /// One without.
    pub fn act(&mut self, op: u32, words: &[u32]) { put(&mut self.code, op, words); }
    pub fn ext(&mut self, ty: Id, what: u32, words: &[u32]) -> Id { let mut w = vec![self.glsl, what]; w.extend(words); self.op(12, ty, &w) }
    pub fn load(&mut self, ty: Id, from: Id) -> Id { self.op(Load, ty, &[from]) }
    pub fn store(&mut self, to: Id, v: Id) { self.act(Store, &[to, v]); }
    pub fn label(&mut self, l: Id) { self.act(Label, &[l]); }
    /// Runs `f` only where `cond` holds.
    pub fn when(&mut self, cond: Id, f: impl FnOnce(&mut Build)) {
        let (a, b) = (self.id(), self.id());
        self.act(SelectionMerge, &[b, 0]); self.act(BranchConditional, &[cond, a, b]);
        self.label(a); f(self); self.act(Branch, &[b]); self.label(b);
    }
    /// Ends the function that is being written. `take`: its parameters' types and ids.
    pub fn close(&mut self, id: Id, back: Id, take: &[(Id, Id)]) {
        let kinds: Vec<Id> = take.iter().map(|t| t.0).collect();
        let f = self.function(back, &kinds);
        put(&mut self.done, Function, &[back, id, 0, f]);
        for (t, i) in take { put(&mut self.done, FunctionParameter, &[*t, *i]); }
        let l = self.id();
        put(&mut self.done, Label, &[l]);
        let (v, c) = (std::mem::take(&mut self.vars), std::mem::take(&mut self.code));
        self.done.extend(v); self.done.extend(c);
        put(&mut self.done, FunctionEnd, &[]);
    }
    pub fn finish(self, model: u32, entry: Id, modes: &[&[u32]]) -> Vec<u32> {
        let mut o = vec![0x0723_0203, 0x0001_0600, 0, self.next, 0];
        o.extend(self.head);
        let mut w = vec![model, entry]; w.extend(letters("main")); w.extend(self.seen);
        put(&mut o, EntryPoint, &w);
        for m in modes { let mut w = vec![entry]; w.extend(*m); put(&mut o, ExecutionMode, &w); }
        o.extend(self.marks); o.extend(self.kinds); o.extend(self.done);
        o
    }
}
