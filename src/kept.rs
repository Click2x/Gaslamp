// SPDX-License-Identifier: GPL-3.0-or-later
//! What was translated is kept. On the way into a place the title brings along some 150 programs within a second; each has to be translated
//! and given to the card's driver, and until then objects are missing. So `play` writes down each finished program, and what it was drawn
//! with, in cache/programs.bin, and the next start makes all of them on threads beside while the logos are shown.
//! The file belongs to this very build of ours and to these settings: with another one it is begun anew. It is made from the title's
//! programs, so it stays on this PC (cache/ is in no repository). BB_KEPT=file|0; BB_KEPT_CHECK=1 translates all the same and compares.
use crate::{ahead::Job, gfx::{at, Gfx}, shade::{Ask, Stage}, vk::*};
use std::{collections::{HashMap, HashSet}, fs, io::Write, path::PathBuf, sync::mpsc::{channel, Receiver, Sender}, time::Instant};

/// A program by what it says and what it was asked for, not by where it lies.
pub type Id = [u64; 2];
/// The file is begun anew when it has grown larger than this: enough for some twenty places.
const MOST: usize = 256 << 20;
const PROGRAM: u32 = 1;
const DRAW: u32 = 2;
const COMPUTE: u32 = 3;

/// Two sums that have nothing to do with each other.
pub fn sum(from: Id, words: impl Iterator<Item = u32>) -> Id {
    words.fold(from, |[a, b], w| [(a ^ w as u64).wrapping_mul(0x100_0000_01b3), (b.rotate_left(23) ^ w as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15).wrapping_add(1)])
}
pub const NEW: Id = [0xcbf2_9ce4_8422_2325, 0x243f_6a88_85a3_08d3];
/// The title's words of all parts of a program.
pub fn code(parts: &[(u64, Vec<u32>)]) -> Id { parts.iter().fold(NEW, |s, (_, w)| sum(s, std::iter::once(w.len() as u32).chain(w.iter().copied()))) }
pub fn id(code: Id, ask: &Ask) -> Id {
    // named one by one, so that a new field cannot be forgotten
    let Ask { stage, user, groups, locals, size, discs, rectangle, both_ways, record, inputs, attributes, targets, depth, big, forms } = ask;
    let mut w = vec![match stage { Stage::Vertex => 0, Stage::Pixel => 1, Stage::Compute => 2 }, *user, *groups, *locals, size[0], size[1], size[2], *discs, *rectangle as u32, *both_ways as u32, *record as u32, *inputs, *depth as u32, *big as u32];
    w.extend(targets.iter().map(|t| *t as u32));
    w.push(attributes.len() as u32); w.extend(attributes);
    w.push(forms.len() as u32); w.extend(forms);
    sum(code, w.into_iter())
}
fn two(x: u64) -> [u32; 2] { [x as u32, (x >> 32) as u32] }
fn one(w: &[u32]) -> u64 { w[0] as u64 | (w[1] as u64) << 32 }

/// A record: its kind, how many words follow, a sum of them, and they.
fn record(kind: u32, body: &[u32]) -> Vec<u32> { let mut o = vec![kind, body.len() as u32]; o.extend(two(sum([NEW[0] ^ kind as u64, NEW[1]], body.iter().copied())[1])); o.extend(body); o }
/// All whole records from the front, and how many words they take. The last one may have been cut off by the end of a session.
fn records(w: &[u32]) -> (Vec<(u32, &[u32])>, usize) {
    let (mut o, mut i) = (vec![], 0);
    while let Some(head) = w.get(i..i + 4) {
        let Some(body) = w.get(i + 4..i + 4 + head[1] as usize) else { break };
        if !matches!(head[0], PROGRAM | DRAW | COMPUTE) || record(head[0], body)[2..4] != head[2..4] { break; }
        o.push((head[0], body)); i += 4 + body.len();
    }
    (o, i)
}

/// The settings of a draw, as numbers. What belongs to this session (the device, the programs' handles) is not among them.
pub fn settings(key: &[u32], j: &Job) -> Vec<u32> {
    let mut o = vec![key.len() as u32]; o.extend(key);
    o.extend([j.gives, j.depth, j.assembly.topology, j.assembly.primitive_restart_enable]);
    let r = &j.raster; o.extend([r.depth_clamp_enable, r.polygon_mode, r.cull_mode, r.front_face, r.depth_bias_enable]);
    let d = &j.deep; o.extend([d.depth_test_enable, d.depth_write_enable, d.depth_compare_op, d.stencil_test_enable]);
    for s in [&d.front, &d.back] { o.extend([s.fail_op, s.pass_op, s.depth_fail_op, s.compare_op]); }
    o.push(j.blends.len() as u32);
    for b in &j.blends { o.extend([b.blend_enable, b.src_color_blend_factor, b.dst_color_blend_factor, b.color_blend_op, b.src_alpha_blend_factor, b.dst_alpha_blend_factor, b.alpha_blend_op, b.color_write_mask]); }
    o.push(j.forms.len() as u32); o.extend(&j.forms);
    o
}
/// The way back; `j` gives what belongs to this session.
fn unsettle(w: &[u32], j: &Job) -> Option<(Vec<u32>, Job)> {
    let mut w = w.iter().copied();
    let mut n = || w.next();
    let key = (0..n()?).map(|_| n()).collect::<Option<Vec<u32>>>()?;
    let mut j = Job { blends: vec![], forms: vec![], ..j.clone() };
    (j.gives, j.depth, j.assembly.topology, j.assembly.primitive_restart_enable) = (n()?, n()?, n()?, n()?);
    let r = &mut j.raster; (r.depth_clamp_enable, r.polygon_mode, r.cull_mode, r.front_face, r.depth_bias_enable, r.line_width) = (n()?, n()?, n()?, n()?, n()?, 1.0);
    let d = &mut j.deep; (d.depth_test_enable, d.depth_write_enable, d.depth_compare_op, d.stencil_test_enable) = (n()?, n()?, n()?, n()?);
    for s in [&mut d.front, &mut d.back] { (s.fail_op, s.pass_op, s.depth_fail_op, s.compare_op) = (n()?, n()?, n()?, n()?); }
    for _ in 0..n()? { j.blends.push(PipelineColorBlendAttachmentState { blend_enable: n()?, src_color_blend_factor: n()?, dst_color_blend_factor: n()?, color_blend_op: n()?, src_alpha_blend_factor: n()?, dst_alpha_blend_factor: n()?, alpha_blend_op: n()?, color_write_mask: n()? }); }
    for _ in 0..n()? { j.forms.push(n()?); }
    if n().is_some() { return None; }
    Some((key, j))
}

enum Found { Programs(HashMap<Id, (u64, u64)>), Pipe(Vec<u32>, u64) }
/// What the drawing thread holds of all this.
#[derive(Default)]
pub struct Kept { to: Option<Sender<Vec<u32>>>, from: Option<Receiver<Found>>, /** by what they are: the program, and a sum of its words */ programs: HashMap<Id, (u64, u64)>, /** the other way round */ ids: HashMap<u64, Id>, check: bool }

fn file() -> Option<PathBuf> { match std::env::var_os("BB_KEPT") { Some(f) if f == "0" => None, Some(f) => Some(f.into()), None => (std::env::args().nth(1).as_deref() == Some("play")).then(|| "cache/programs.bin".into()) } }
/// What the file belongs to: this build, the settings, what the card can do, and where the title's memory begins.
fn owner(g: &Gfx) -> Id {
    let us = std::env::current_exe().and_then(fs::read).unwrap_or_default();
    let s = sum(NEW, us.chunks(4).map(|c| c.iter().fold(0, |w, b| w << 8 | *b as u32)));
    let s = sum(s, crate::looks::text().bytes().map(u32::from));
    sum(s, [us.len() as u32, g.rays as u32, crate::shade::FIRST.load(std::sync::atomic::Ordering::Relaxed)].into_iter())
}

impl Kept {
    pub fn new(g: &Gfx) -> Kept {
        let Some(file) = file() else { return Kept::default() };
        let (to, new) = channel::<Vec<u32>>();
        let (give, from) = channel();
        let owner = owner(g);
        let base = Job { c: g.c, device: g.device, cache: g.cache, layout: g.layout, vertex: 0, gives: 0, pixel: None, assembly: Default::default(), raster: Default::default(), deep: Default::default(), blends: vec![], forms: vec![], depth: 0 };
        std::thread::spawn(move || keeper(file, owner, base, new, give));
        Kept { to: Some(to), from: Some(from), check: std::env::var_os("BB_KEPT_CHECK").is_some(), ..Default::default() }
    }
    /// Takes what the threads have finished; asked once for each picture. Each is a pipeline's key and the pipeline.
    pub fn done(&mut self) -> Vec<(Vec<u32>, u64)> {
        let mut o = vec![];
        while let Some(Ok(f)) = self.from.as_ref().map(|f| f.try_recv()) { match f {
            Found::Programs(p) => { self.ids.extend(p.iter().map(|(id, m)| (m.0, *id))); self.programs = p; }
            Found::Pipe(key, pipe) => o.push((key, pipe)),
        } }
        o
    }
    /// A program that was translated in an earlier session. `again`: only to compare with.
    pub fn find(&self, id: Id) -> Option<u64> { self.programs.get(&id).map(|p| p.0).filter(|_| !self.check) }
    pub fn made(&mut self, id: Id, module: u64, words: &[u32]) {
        let Some(to) = &self.to else { return };
        if let (true, Some(old)) = (self.check, self.programs.get(&id)) { crate::gpu::count(if old.1 == sum(NEW, words.iter().copied())[0] { "kept programs: the same" } else { "kept programs: NOT THE SAME" }); }
        self.ids.insert(module, id);
        let mut b = vec![]; for x in id { b.extend(two(x)); } b.extend(words);
        let _ = to.send(record(PROGRAM, &b));
    }
    /// `key` begins with a one and the two programs' handles; the rest is the same in each session.
    pub fn drawn(&self, key: &[u32], j: &Job) {
        let (Some(to), Some(v), p) = (&self.to, self.ids.get(&j.vertex), j.pixel.map(|p| self.ids.get(&p))) else { return };
        if p == Some(None) { return; }
        let mut b = vec![]; for x in v.iter().chain(p.flatten().unwrap_or(&[0; 2])) { b.extend(two(*x)); }
        b.extend(settings(&key[5..], j));
        let _ = to.send(record(DRAW, &b));
    }
    pub fn computed(&self, module: u64) {
        let (Some(to), Some(id)) = (&self.to, self.ids.get(&module)) else { return };
        let _ = to.send(record(COMPUTE, &id.map(two).concat()));
    }
}

/// A thread of its own: makes what the file holds, then writes down what is new until the session ends.
fn keeper(file: PathBuf, owner: Id, base: Job, new: Receiver<Vec<u32>>, give: Sender<Found>) {
    let began = Instant::now();
    let head: Vec<u32> = std::iter::once(0x4c47_0001).chain(owner.into_iter().flat_map(two)).collect();
    let old: Vec<u32> = fs::read(&file).unwrap_or_default().chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
    let ours = old.len() * 4 < MOST && old.starts_with(&head);
    let (list, whole) = if ours { records(&old[head.len()..]) } else { (vec![], 0) };
    let mut there: HashSet<Id> = list.iter().map(|(k, b)| sum([*k as u64, NEW[1]], named(*k, b).iter().copied())).collect();
    let mut programs = HashMap::new();
    for (_, b) in list.iter().filter(|r| r.0 == PROGRAM && r.1.len() > 4) {
        let i = ShaderModuleCreateInfo { code_size: (b.len() - 4) * 4, p_code: at(&b[4..]), ..Default::default() };
        let mut m = 0;
        if unsafe { (base.c.create_shader_module)(base.device, &i, std::ptr::null(), &mut m) } == SUCCESS { programs.insert([one(b), one(&b[2..])], (m, sum(NEW, b[4..].iter().copied())[0])); }
    }
    let handles: HashMap<Id, u64> = programs.iter().map(|(k, m)| (*k, m.0)).collect();
    let _ = give.send(Found::Programs(programs));
    let find = |b: &[u32]| handles.get(&[one(b), one(&b[2..])]).copied();
    let mut pipes = 0;
    // the last ones first: that is the place where the player stopped. Those that only calculate wait: one of them can keep a thread for 16 s
    for (kind, b) in list.iter().rev().filter(|r| r.0 == DRAW).chain(list.iter().filter(|r| r.0 == COMPUTE)) {
        match *kind {
            COMPUTE if b.len() == 4 => { let Some(module) = find(b) else { continue }; let g = give.clone(); let j = base.clone(); pipes += 1;
                crate::ahead::beside(move || if let Ok(p) = j.compute(module) { let _ = g.send(Found::Pipe([&[0], &two(module)[..]].concat(), p)); }); }
            DRAW if b.len() > 8 => {
                let (Some(v), Some((rest, mut j))) = (find(b), unsettle(&b[8..], &base)) else { continue };
                let none = b[4..8] == [0; 4];
                let p = find(&b[4..]); if p.is_none() && !none { continue; }
                (j.vertex, j.pixel) = (v, p); pipes += 1;
                let key = [&[1], &two(v)[..], &two(p.unwrap_or(0)), &rest].concat();
                let g = give.clone();
                crate::ahead::beside(move || if let Ok(p) = j.make() { let _ = g.send(Found::Pipe(key, p)); });
            }
            _ => {}
        }
    }
    let many = handles.len();
    if many > 0 { crate::ahead::beside(move || println!("KEPT  {many} programs and {pipes} ways to use them were ready after {:.1} s", began.elapsed().as_secs_f64())); }
    // from here on it only grows; what was cut off at its end goes
    if let Some(d) = file.parent() { let _ = fs::create_dir_all(d); }
    let Ok(mut f) = fs::OpenOptions::new().write(true).create(true).truncate(!ours).open(&file) else { println!("NOTE  programs are not kept: {} cannot be written", file.display()); return };
    if ours { let end = (head.len() + whole) as u64 * 4; if f.set_len(end).is_err() || std::io::Seek::seek(&mut f, std::io::SeekFrom::Start(end)).is_err() { return; } } else if f.write_all(&bytes(&head)).is_err() { return; }
    drop(list); drop(old);
    while let Ok(r) = new.recv() {
        if there.insert(sum([r[0] as u64, NEW[1]], named(r[0], &r[4..]).iter().copied())) && f.write_all(&bytes(&r)).is_err() { return; }
    }
}
/// What tells a record from others of its kind: of a program only its name.
fn named(kind: u32, body: &[u32]) -> &[u32] { if kind == PROGRAM { &body[..body.len().min(4)] } else { body } }
fn bytes(w: &[u32]) -> Vec<u8> { w.iter().flat_map(|w| w.to_le_bytes()).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    fn ask() -> Ask { Ask { stage: Stage::Pixel, user: 16, groups: 0, locals: 0, size: [0; 3], discs: 0, rectangle: false, both_ways: false, record: true, inputs: 1, attributes: vec![1, 2], targets: [1; 8], depth: false, big: 1, forms: vec![10] } }
    #[test]
    fn only_whole_records_count() {
        let all = [record(PROGRAM, &[1, 2, 3, 4, 5]), record(DRAW, &[7; 9])].concat();
        assert_eq!(records(&all), (vec![(PROGRAM, &[1, 2, 3, 4, 5][..]), (DRAW, &[7; 9][..])], all.len()));
        assert_eq!(records(&all[..all.len() - 1]).1, 9, "the last one was cut off");
        for k in 0..all.len() { let mut bad = all.clone(); bad[k] ^= 1 << (k % 32); assert!(records(&bad).0.len() < 2, "word {k} is wrong"); }
        assert_eq!(records(&[]).1, 0);
    }
    #[test]
    fn names_tell_all_apart() {
        let c = code(&[(5, vec![1, 2]), (6, vec![3])]);
        assert_eq!(c, code(&[(50, vec![1, 2]), (60, vec![3])]), "where it lies does not matter");
        let a = ask();
        let others = [Ask { stage: Stage::Compute, ..a.clone() }, Ask { user: 15, ..a.clone() }, Ask { size: [0, 0, 1], ..a.clone() }, Ask { record: false, ..a.clone() }, Ask { targets: [1, 1, 1, 1, 1, 1, 1, 2], ..a.clone() }, Ask { depth: true, ..a.clone() }, Ask { big: 0, ..a.clone() }, Ask { attributes: vec![1], forms: vec![2, 10], ..a.clone() }];
        let mut all: HashSet<Id> = others.iter().map(|o| id(c, o)).collect();
        all.insert(id(c, &a)); all.insert(id(code(&[(5, vec![1]), (6, vec![2, 3])]), &a));
        assert_eq!(all.len(), others.len() + 2);
        assert_eq!(id(c, &a), id(c, &a.clone()));
    }
}
