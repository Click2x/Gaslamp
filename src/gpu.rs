// SPDX-License-Identifier: GPL-3.0-or-later
//! The front of the graphics processor: reads the title's command buffers in order, keeps the registers, does the writes and
//! waits that keep both sides in step, and hands draws and compute work on. Commands and registers are AMD's documented ones.
//! There is one thread for the picture queue and one for each compute queue, as they may wait for each other.
use crate::{events, gnm, ours::note, video};
use std::{collections::{BTreeMap, HashMap}, sync::{atomic::{AtomicU64, Ordering}, mpsc::{channel, Sender}, Mutex, OnceLock}, time::{Duration, Instant}};

pub struct Regs { pub context: [u32; 0x400], pub sh: [u32; 0x400], pub user: Box<[u32; 0x4000]>, pub index: Index }
#[derive(Clone, Copy, Default, Debug)]
pub struct Index { /** where sizes stand that the card made itself: for draws, for compute work */ pub sizes: [u64; 2], pub at: u64, pub size: u32, pub kind: u32, pub instances: u32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Work { Draw { count: u32, first: u32, indexed: bool }, Dispatch { groups: [u32; 3], start: u32 } }

impl Regs {
    fn new() -> Regs { let mut r = Regs { context: [0; 0x400], sh: [0; 0x400], user: Box::new([0; 0x4000]), index: Index::default() }; r.reset(); r }
    /// The state a frame begins with, where it is not zero.
    fn reset(&mut self) {
        self.context = [0; 0x400];
        for (r, v) in [(0x0d, 0x4000_4000), (0x80 + 1, 0x8000_0000), (0x80 + 2, 0x4000_4000), (0x90, 0x8000_0000), (0x91, 0x4000_4000), (0x83, 0xffff), (0x8e, 0xf), (0x8f, 0xf), (0x2dc, 0xaa00),
            (0x2fa, 0x3f80_0000), (0x2fb, 0x3f80_0000), (0x2fc, 0x3f80_0000), (0x2fd, 0x3f80_0000), (0x30e, u32::MAX), (0x30f, u32::MAX), (0x202, 0xcc_0010), (0x204, 0x9_0000), (0x280, 0x0008_0008), (0x282, 8)] { self.context[r] = v; }
        for i in 0..16 { self.context[0x94 + 2 * i] = 0x8000_0000; self.context[0x95 + 2 * i] = 0x4000_4000; self.context[0xb5 + 2 * i] = 0x3f80_0000; }
        self.index.instances = 1;
    }
    fn set(&mut self, op: u32, body: &[u32]) {
        let first = (body[0] & 0xffff) as usize;
        let to: &mut [u32] = match op { 0x69 => &mut self.context, 0x76 => &mut self.sh, 0x79 => &mut self.user[..], _ => return };
        match to.get_mut(first..first + body.len() - 1) { Some(t) => t.copy_from_slice(&body[1..]), None => note("registers outside the known range were set") }
    }
}

enum Job { Run { draw: (u64, u32), constant: Option<(u64, u32)>, flip: Option<(i32, i32, i64)> }, Ring { from: u64, words: u32, done: u64, now: u32 } }

/// Some counters for the report at the end of a run.
pub static COUNTS: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());
pub fn count(what: impl Into<std::borrow::Cow<'static, str>>) {
    match what.into() {
        // fixed texts are known by their place: nothing is copied or compared
        // and lie in a table that nobody has to be let into
        std::borrow::Cow::Borrowed(s) => {
            let (p, n) = (s.as_ptr() as usize, s.len());
            let first = (p ^ n << 20).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 52;
            for k in 0..QUICK.len() {
                let x = &QUICK[(first + k) % QUICK.len()];
                let is = x.get_or_init(|| (s, AtomicU64::new(0)));
                if is.0.as_ptr() as usize == p && is.0.len() == n { is.1.fetch_add(1, Ordering::Relaxed); return; }
            }
        }
        std::borrow::Cow::Owned(s) => *COUNTS.lock().unwrap().entry(s).or_insert(0) += 1,
    }
}
static QUICK: [std::sync::OnceLock<(&'static str, AtomicU64)>; 4096] = [const { std::sync::OnceLock::new() }; 4096];
fn quick() -> impl Iterator<Item = (&'static str, u64)> { QUICK.iter().filter_map(|x| x.get()).map(|x| (x.0, x.1.load(Ordering::Relaxed))) }
fn counted() -> BTreeMap<String, u64> { let mut o = COUNTS.lock().unwrap().clone(); for (k, v) in quick() { *o.entry(k.to_string()).or_insert(0) += v; } o }
pub fn add(what: &'static str, n: u64) { *COUNTS.lock().unwrap().entry(what.into()).or_insert(0) += n; }
/// The largest a number has been, for the same report.
pub fn most(what: &'static str, n: u64) { let mut c = COUNTS.lock().unwrap(); let x = c.entry(what.into()).or_insert(0); *x = (*x).max(n as _); }
/// Time in thousandths of a second, for the same report: it runs until it is dropped. What runs inside is counted twice.
pub struct Took(&'static str, std::time::Instant);
pub fn took(what: &'static str) -> Took { let now = Instant::now(); OPEN.lock().unwrap().push((what, now)); Took(what, now) }
/// What runs at this moment, for the report: a step that hangs shows itself here.
static OPEN: Mutex<Vec<(&str, Instant)>> = Mutex::new(vec![]);
static TIMES: Mutex<BTreeMap<&str, (u64, u64)>> = Mutex::new(BTreeMap::new());
impl Drop for Took { fn drop(&mut self) { let mut o = OPEN.lock().unwrap(); if let Some(i) = o.iter().rposition(|x| x.0 == self.0) { o.remove(i); } drop(o); let mut t = TIMES.lock().unwrap(); let e = t.entry(self.0).or_insert((0, 0)); e.0 += self.1.elapsed().as_micros() as u64; e.1 += 1; } }
/// One of the times below in microseconds, and one of the counters, up to now.
pub fn time_of(what: &str) -> u64 { TIMES.lock().unwrap().get(what).map_or(0, |v| v.0) }
pub fn count_of(what: &str) -> u64 { quick().filter(|x| x.0 == what).map(|x| x.1).sum::<u64>() + COUNTS.lock().unwrap().get(what).copied().unwrap_or(0) }
/// Counters and microseconds up to now, for BB_PACE.
pub fn so_far() -> BTreeMap<String, u64> { let mut o = counted(); for (k, v) in TIMES.lock().unwrap().iter() { o.insert(format!("us {k}"), v.0); } o }
/// BB_PACE: what a picture was made of that was ready later than 36 ms after the one before (`LATE`), by the longest parts.
fn late() {
    static ON: OnceLock<bool> = OnceLock::new();
    if !*ON.get_or_init(|| std::env::var_os("BB_PACE").is_some()) { return; }
    static LAST: Mutex<Option<(Instant, BTreeMap<String, u64>)>> = Mutex::new(None);
    let (now, all, mut last) = (Instant::now(), so_far(), LAST.lock().unwrap());
    if let Some((then, was)) = &*last { let ms = (now - *then).as_secs_f64() * 1e3; if ms > 36.0 {
        let mut d: Vec<(&str, u64)> = all.iter().filter_map(|(k, v)| Some((k.as_str(), v - was.get(k).unwrap_or(&0))).filter(|d| d.1 > if d.0.starts_with("us ") { 700 } else { 0 })).collect();
        d.sort_by_key(|x| std::cmp::Reverse(x.1));
        let few = ["pictures made", "pictures taken from memory", "blocks copied to the mirror", "programs made", "pipelines made", "drawn", "KB read from files"];
        println!("LATE  picture {} after {ms:.1} ms: {} | {}", video::shown(), d.iter().filter(|x| x.0.starts_with("us ")).map(|x| format!("{} {:.1}", &x.0[3..], x.1 as f64 / 1e3)).collect::<Vec<_>>().join(", "), d.iter().filter(|x| few.contains(&x.0)).map(|x| format!("{} {}", x.0, x.1)).collect::<Vec<_>>().join(", "));
    } }
    *last = Some((now, all));
}
/// Where each queue stands: for the same report.
static AT: Mutex<BTreeMap<u32, String>> = Mutex::new(BTreeMap::new());
pub fn report() {
    let at = AT.lock().unwrap();
    if at.is_empty() { return; }
    for (q, s) in at.iter() { println!("GPU   queue {q}: {s}"); }
    for (what, since) in OPEN.lock().unwrap().iter() { println!("GPU   in the middle of: {what}, for {} ms", since.elapsed().as_millis()); }
    println!("GPU   {}", counted().iter().map(|(n, c)| format!("{n} {c}")).collect::<Vec<_>>().join(", "));
    println!("GPU   ms: {}", TIMES.lock().unwrap().iter().map(|(n, t)| format!("{n} {} ({} times)", t.0 / 1000, t.1)).collect::<Vec<_>>().join(", "));
}

fn count_all(count: u32, many: u32) { if count > 0 && many > 0 { self::count("draws of a size the card made") } }
fn clock() -> u64 { crate::ours::passed().as_nanos() as u64 / 10 } // 100 MHz
fn word(at: u64) -> u32 { unsafe { (at as *const u32).read_volatile() } }
fn put32(at: u64, v: u32) { std::sync::atomic::fence(Ordering::SeqCst); unsafe { (at as *mut u32).write_volatile(v) } }
fn put64(at: u64, v: u64) { std::sync::atomic::fence(Ordering::SeqCst); unsafe { (at as *mut u64).write_volatile(v) } }
fn address(lo: u32, hi: u32) -> u64 { (hi as u64 & 0xffff) << 32 | lo as u64 }

/// The second reader, for constants. It runs only as far as the first one needs it.
#[derive(Default)]
struct Constants { body: Vec<u32>, at: usize, ram: Vec<u8>, ahead: i64 }

struct Queue { number: u32, regs: Regs, constants: Constants, trace: Option<std::fs::File>, said: Option<String> }

impl Queue {
    fn say(&self, s: String) { AT.lock().unwrap().insert(self.number, s); }
    fn log(&mut self, s: impl FnOnce() -> String) { if let Some(f) = &mut self.trace { use std::io::Write; let _ = writeln!(f, "{}", s()); } }

    fn until(&mut self, what: &str, mut ready: impl FnMut() -> bool) {
        let began = Instant::now();
        let mut told = false;
        while !ready() {
            let t = began.elapsed();
            if t > Duration::from_millis(100) && !told { told = true; self.say(format!("waits {what}")); }
            if t < Duration::from_micros(50) { std::hint::spin_loop() } else { std::thread::sleep(Duration::from_micros(100)) }
        }
        if told { self.say("goes on".into()); }
    }

    /// At the end of all work so far: a value, or the time, is written, and perhaps an event is told.
    fn done(&mut self, at: u64, data: u64, what: u32, tell: u32, event: u64) {
        if tell == 0 && match what { 0 => true, 1 => crate::draw::sign(at, &[data as u32]), 2 => crate::draw::sign(at, &[data as u32, (data >> 32) as u32]), 3 | 4 => { let c = clock(); crate::draw::sign(at, &[c as u32, (c >> 32) as u32]) } _ => false } { return; }
        crate::draw::finish_for("waits: a sign the card cannot write");
        match what { 0 => {} 1 => put32(at, data as u32), 2 => put64(at, data), 3 | 4 => put64(at, clock()), _ => note("a kind of end mark that is not written yet") }
        if tell != 0 { events::graphics(event); }
    }

    fn constants_until(&mut self, need: i64) {
        while self.constants.ahead < need && self.constants.at < self.constants.body.len() {
            let c = &mut self.constants;
            let h = c.body[c.at];
            if h >> 30 != 3 { c.at += 1; continue; }
            let (op, n) = (h >> 8 & 0xff, (h >> 16 & 0x3fff) as usize + 1);
            let Some(b) = c.body.get(c.at + 1..c.at + 1 + n) else { note("a constant command runs over its end"); c.at = c.body.len(); return };
            if c.ram.is_empty() { c.ram.resize(0xc000, 0); }
            let at = (b[0] & 0xffff) as usize;
            if crate::draw::stepping() && matches!(op, 0x80 | 0x81 | 0x83) { println!("STEP    constants {op:x} at {at:x}: {b:x?}"); }
            match op {
                0x10 => {}
                0x80 => { let (from, len) = (address(b[1], b[2]) , (b[1 + 2] & 0x7fff) as usize * 4); let _ = (from, len, at); note("constants are loaded from memory: not written yet"); }
                0x81 => { let len = (n - 1) * 4; if at + len <= c.ram.len() { unsafe { std::ptr::copy_nonoverlapping(b[1..].as_ptr() as *const u8, c.ram[at..].as_mut_ptr(), len) } } }
                0x83 => { let len = (b[1] & 0x7fff) as usize * 4; if at + len <= c.ram.len() { unsafe { std::ptr::copy_nonoverlapping(c.ram[at..].as_ptr(), address(b[2], b[3]) as *mut u8, len) } } }
                0x84 => c.ahead += 1,
                0x88 => {}
                0x86 | 0x85 => {}
                _ => note("a constant command that is not written yet"),
            }
            c.at += 1 + n;
        }
    }

    fn run(&mut self, from: u64, words: u32) { let body = unsafe { std::slice::from_raw_parts(from as *const u32, words as usize) }; self.read(body, 0); }
    fn read(&mut self, body: &[u32], depth: u32) {
        let mut at = 0;
        while at < body.len() {
            let h = body[at];
            match h >> 30 {
                2 => { at += 1; continue; }
                3 => {}
                _ => { println!("NOTE  graphics queue {}: a word that is no command, {h:#x} at {:#x}; the rest of this buffer is left out. Word {at} of {}, before it {:x?}", self.number, &body[at] as *const u32 as u64, body.len(), &body[at.saturating_sub(24)..at]); return; }
            }
            let (op, n) = (h >> 8 & 0xff, (h >> 16 & 0x3fff) as usize + 1);
            let Some(b) = body.get(at + 1..at + 1 + n) else { note("a graphics command runs over the end of its buffer"); return };
            self.command(op, b, h, depth);
            at += 1 + n;
        }
    }

    fn command(&mut self, op: u32, b: &[u32], h: u32, depth: u32) {
        if self.trace.is_some() { self.log(|| format!("{:indent$}{:02x} {}", "", op, b.iter().take(24).map(|v| format!("{v:x}")).collect::<Vec<_>>().join(" "), indent = depth as usize * 2)); }
        match op {
            0x10 if b[0] == gnm::OURS && b.len() > 1 => match b[1] {
                gnm::RESET => self.regs.reset(),
                gnm::RESET_COMPUTE => {}
                gnm::WAIT_PICTURE if b.len() > 3 => { let i = b[3] as i32; self.say(format!("waits for picture {i}")); video::wait_free(i); self.say("goes on".into()); }
                gnm::MARK => { let s: Vec<u8> = b[2..].iter().flat_map(|w| w.to_le_bytes()).take_while(|c| *c != 0).collect(); self.said = Some(String::from_utf8_lossy(&s).into_owned()); }
                _ => {}
            },
            0x10 => {} // marks of the title for its own tools
            0x68 | 0x69 | 0x76 | 0x79 => self.regs.set(op, b),
            0x13 => self.regs.index.size = b[0],
            0x26 => self.regs.index.at = address(b[0], b[1]),
            0x2a => self.regs.index.kind = b[0],
            0x2f => self.regs.index.instances = b[0].max(1),
            0x27 => { self.regs.index.size = b[0]; self.regs.index.at = address(b[1], b[2]); self.work(Work::Draw { count: b[3], first: 0, indexed: true }) }
            0x35 => self.work(Work::Draw { count: b[2], first: b[1], indexed: true }),
            0x2d => self.work(Work::Draw { count: b[0], first: 0, indexed: false }),
            0x15 => self.work(Work::Dispatch { groups: [b[0], b[1], b[2]], start: b[3] }),
            0x11 => if b[0] & 15 == 1 && b.len() > 2 { self.regs.index.sizes[(h >> 1 & 1) as usize] = address(b[1], b[2]); },
            // the size of the work was written by work before it: that must be done first
            0x24 | 0x25 if b.len() > 3 => {
                let at = self.regs.index.sizes[0] + b[0] as u64;
                // where the card only copies them there, they are known already
                let known = crate::draw::known(at);
                // only how many points there are comes from the card (sparks, dust): then it takes that number itself, and nobody waits
                if known.is_none() && op == 0x24 && crate::draw::writing(at, 4) && !crate::draw::writing(at + 4, 12) && [1, 2, 3].map(|k| word(at + 4 * k)) == [1, 0, 0] {
                    let kept = [b[1], b[2]].map(|r| { let r = (r & 0xffff) as usize; (r, (r != 0 && r < 0x400).then(|| self.regs.sh[r])) });
                    for (r, v) in kept { if v.is_some() { self.regs.sh[r] = 0; } }
                    let before = std::mem::replace(&mut self.regs.index.instances, 1);
                    let done = crate::draw::counted(&self.regs, at);
                    self.regs.index.instances = before;
                    if done { return; }
                    for (r, v) in kept { if let Some(v) = v { self.regs.sh[r] = v; } }
                }
                let v: [u32; 5] = known.unwrap_or_else(|| {
                    crate::draw::finish_if(at, 20, "waits: the size of a draw");
                    std::array::from_fn(|k| word(at + 4 * k as u64))
                });
                crate::draw::late_size(at, &v, op, &self.regs);
                let (count, many, first) = (v[0], v[1], v[2]);
                count_all(count, many);
                let (base, start) = if op == 0x25 { (v[3], v[4]) } else { (first, v[3]) };
                for (r, v) in [(b[1], base), (b[2], start)] { let r = (r & 0xffff) as usize; if r != 0 && r < 0x400 { self.regs.sh[r] = v; } }
                if count == 0 || many == 0 { return; }
                let before = std::mem::replace(&mut self.regs.index.instances, many);
                self.work(Work::Draw { count, first: if op == 0x25 { first } else { 0 }, indexed: op == 0x25 });
                self.regs.index.instances = before;
            }
            0x16 if b.len() > 1 => {
                let (at, start) = if b.len() > 2 { (address(b[0], b[1]), b[2]) } else { (self.regs.index.sizes[1] + b[0] as u64, b[1]) };
                // written by work before it: the card reads it itself, in its turn
                if crate::draw::writing(at, 12) && crate::draw::measured(&self.regs, at) { count("compute"); return; }
                crate::draw::finish_if(at, 12, "waits: the size of compute work");
                let groups = std::array::from_fn(|k| word(at + 4 * k as u64));
                if groups.contains(&0) { return; }
                self.work(Work::Dispatch { groups, start });
            }
            0x24 | 0x25 | 0x2c | 0x38 => { note("draws whose numbers the graphics processor makes itself are left out"); count("draws left out") }
            0x16 => { note("compute work whose size the graphics processor makes itself is left out"); count("compute left out") }
            0x3f | 0x33 if depth < 4 => { let (from, n) = (address(b[0], b[1]), b[2] & 0xf_ffff); if from != 0 && n != 0 { let body = unsafe { std::slice::from_raw_parts(from as *const u32, n as usize) }; self.read(body, depth + 1); } }
            0x37 => self.write_data(b),
            0x3c => {
                let (at, want, mask) = (address(b[1] & !3, b[2]), b[3], b[4]);
                if b[0] >> 4 & 1 == 0 { note("a wait for a register of the graphics processor is left out"); return; }
                let f = b[0] & 7;
                let fits = |v: u32| { let v = v & mask; match f { 1 => v < want, 2 => v <= want, 3 => v == want, 4 => v != want, 5 => v >= want, 6 => v > want, _ => true } };
                if f == 5 && want == 0 || f == 0 { count("waits for anything at all"); return; }
                // a sign that the work before it gives itself: the card keeps that order without us
                if crate::draw::signed(at).is_some_and(fits) { count("waits the card keeps itself"); return; }
                // it is there already, and no waiting work writes it
                if fits(word(at)) && !crate::draw::writing(at, 4) { count("waits for what is there already"); return; }
                if crate::draw::watched() { println!("WAIT  picture {} at {at:#x}: {:#x}, wanted {want:#x} mask {mask:#x} f {f}, sign {:x?}, writing {}: {}", video::shown(), word(at), crate::draw::signed(at), crate::draw::writing(at, 4), crate::draw::writer(at)); }
                crate::draw::finish_for("waits: for a word in memory");
                self.until(&format!("until {:#x} {} {want:#x} (mask {mask:#x}), now {:#x}", at, ["is anything", "<", "<=", "==", "!=", ">=", ">", "?"][f as usize], word(at)),
                    || fits(word(at)));
            }
            0x40 => self.copy_data(b),
            0x46 => self.event(b),
            0x47 => self.done(address(b[1], b[2]), b[3] as u64 | (b[4] as u64) << 32, b[2] >> 29, b[2] >> 24 & 3, 0x40),
            0x48 if b[2] >> 29 == 2 && crate::draw::sign(address(b[1], b[2]), &b[3..4]) => {}
            0x48 => { crate::draw::finish_for("waits: a write at the end of compute work"); match b[2] >> 29 { 2 => put32(address(b[1], b[2]), b[3]), 1 => { let (at, from, n) = (address(b[1], b[2]), crate::ours::small() + 4 * (b[3] & 0x3fff) as u64, 4 * (b[3] >> 16) as usize); unsafe { std::ptr::copy(from as *const u8, at as *mut u8, n) }; crate::draw::written(at, n as u64); } 0 => { note("a counter that is written at the end is left out") } _ => {} } }
            0x49 => self.done(address(b[2], b[3]), b[4] as u64 | (b[5] as u64) << 32, b[1] >> 29, b[1] >> 24 & 7, (self.number as u64).max(1) - 1),
            0x50 => self.dma(b),
            0x84 | 0x85 => if op == 0x85 { self.constants.ahead -= 1 },
            0x86 => { self.constants_until(1); if self.constants.ahead < 1 { note("the constants were not ready in time"); } }
            0x20 => if b[1] >> 16 & 7 != 0 { note("draws that depend on a result are always drawn") },
            0x22 => { note("commands that depend on a result are always run") }
            0x12 | 0x28 | 0x42 | 0x43 | 0x58 | 0x59 | 0x4a | 0x78 | 0x88 => {} // caches, order: nothing to do, all is done in order
            _ => { note("a graphics command that is not written yet was left out"); count(format!("command {op:x} left out ({} words)", b.len())); let _ = h; }
        }
    }

    fn work(&mut self, w: Work) {
        count(match w { Work::Draw { .. } => "draws", _ => "compute" });
        self.log(|| format!("  -> {w:?}"));
        if self.trace.is_some() { if let Work::Dispatch { .. } = w {
            let u = &self.regs.sh[0x240..0x250]; // what the program is given; a buffer in it is shown with its first words
            let at = |i: usize| address(u[i], u[i + 1] & 0xff);
            let s = format!("     given {u:x?}; at 12: {}", if at(12) > 0x10_0000_0000 && at(12) < 0x12_0000_0000 { format!("{:x?}", (0..12).map(|k| word(at(12) + 4 * k)).collect::<Vec<_>>()) } else { String::new() });
            self.log(|| s);
        } }
        crate::draw::work(&self.regs, w, self.said.take());
    }
    fn write_data(&mut self, b: &[u32]) {
        let (to, body) = (address(b[1], b[2]), &b[3..]);
        match b[0] >> 8 & 15 {
            1 | 2 | 5 if b[0] >> 16 & 1 == 0 && crate::draw::sign(to, body) => {}
            1 | 2 | 5 => { crate::draw::finish_for("waits: a write"); for (i, v) in body.iter().enumerate() { put32(to + if b[0] >> 16 & 1 != 0 { 0 } else { 4 * i as u64 }, *v); } }
            _ => note("a write to the graphics processor's own registers is left out"),
        }
    }
    fn copy_data(&mut self, b: &[u32]) {
        let (from, to, wide) = (address(b[1], b[2]), address(b[3], b[4]), b[0] >> 16 & 1 != 0);
        if let 1 | 2 = b[0] & 15 { crate::draw::finish_if(from, 8, "waits: a copy of a word"); }
        let v = match b[0] & 15 { 1 | 2 => if wide { word(from) as u64 | (word(from + 4) as u64) << 32 } else { word(from) as u64 }, 5 => b[1] as u64 | (b[2] as u64) << 32, 9 => clock(), _ => return note("a copy from the graphics processor's own registers is left out") };
        match b[0] >> 8 & 15 { 1 | 2 | 5 => if wide { put64(to, v) } else { put32(to, v as u32) }, _ => note("a copy to the graphics processor's own registers is left out") }
    }
    fn event(&mut self, b: &[u32]) {
        if b[0] >> 8 & 15 != 1 || b.len() < 3 { return; } // caches
        // how much of a draw was seen: eight counters, each with a sign that it is ready. All say "seen".
        static SEEN: AtomicU64 = AtomicU64::new(0); static NOT: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); // BB_UNSEEN=1: all say "not seen", to find what the title asks it for
        note("the question what was seen of a draw is always answered with yes");
        let (at, n) = (address(b[1] & !7, b[2]), SEEN.fetch_add(if *NOT.get_or_init(|| std::env::var_os("BB_UNSEEN").is_some()) { 0 } else { 1000 }, Ordering::Relaxed)); crate::gpu::count("questions what was seen");
        if at < 0x1_0000_0000 { count("questions without a place for the answer"); static ONCE: std::sync::Once = std::sync::Once::new(); ONCE.call_once(|| println!("NOTE  graphics: a question what was seen, with no place for the answer: {b:x?}")); return; }
        // in the order of the card's work: the title lets the card empty the place first
        for i in 0..8 { let v = 1 << 63 | n; if !crate::draw::sign(at + 16 * i, &[v as u32, (v >> 32) as u32]) { put64(at + 16 * i, v); } }
    }
    fn dma(&mut self, b: &[u32]) {
        let (from, to, n) = (address(b[1], b[2]), address(b[3], b[4]), (b[5] & 0x1f_ffff) as usize);
        let (to_kind, from_kind) = (b[0] >> 20 & 3, b[0] >> 29 & 3);
        let small = |kind: u32, at: u64| if kind == 1 { crate::ours::small() + (at & 0xffff) } else { at };
        let (from, to) = (small(from_kind, from), small(to_kind, to));
        let from_kind = if from_kind == 1 { 0 } else { from_kind };
        if (from.min(to) & 0xffff) + n as u64 > 0x1_0000 && (b[0] >> 20 & 3 == 1 || b[0] >> 29 & 3 == 1) { return note("a copy over the end of the shared small memory"); }
        if b[5] >> 26 & 3 != 0 || to == 0 { return; }
        if from_kind == 2 { if crate::draw::blank(to, n as u64, b[1]) { return; } } else if (from_kind == 0 || from_kind == 3) && crate::draw::carry(from, to, n as u64) { return; }
        crate::draw::wanted(to, n as u64); if from_kind != 2 { crate::draw::wanted(from, n as u64); }
        crate::draw::finish_for("waits: a copy that is not in one piece");
        if from_kind == 2 { for i in 0..n / 4 { put32(to + 4 * i as u64, b[1]); } } else if from_kind == 0 || from_kind == 3 { unsafe { std::ptr::copy(from as *const u8, to as *mut u8, n) } }
        crate::draw::written(to, n as u64);
    }
}

fn thread(number: u32, jobs: std::sync::mpsc::Receiver<Job>) {
    let trace = std::env::var("BB_TRACE").ok().and_then(|p| std::fs::File::create(format!("{p}.{number}")).ok());
    let mut q = Queue { number, regs: Regs::new(), constants: Constants::default(), trace, said: None };
    q.say("has nothing to do".into());
    if number == 0 { crate::watch::me(); }
    loop {
        let Ok(job) = ({ let _t = took("waiting for the title's commands"); jobs.recv() }) else { return };
        q.say("works".into());
        match job {
            Job::Run { draw, constant, flip } => {
                if let Some((at, n)) = constant {
                    q.constants_until(i64::MAX);
                    let ram = std::mem::take(&mut q.constants.ram);
                    q.constants = Constants { body: unsafe { std::slice::from_raw_parts(at as *const u32, n as usize) }.to_vec(), ram, ..Default::default() };
                }
                q.log(|| format!("== buffer {:#x}, {} words; constants {constant:x?}; flip {flip:?}", draw.0, draw.1));
                q.run(draw.0, draw.1);
                if let Some((h, i, arg)) = flip { let on = crate::draw::turn_over(); crate::draw::flipped(); count("pictures"); crate::meter::own(); late(); if (if on { video::flip_after(h, i, arg) } else { video::flip(h, i, arg) }) != 0 { note("a picture could not be put in the line for the screen"); } }
                let mut n = LEFT.0.lock().unwrap();
                *n -= 1;
                if *n == 0 { crate::draw::flush(); LEFT.1.notify_all(); }
            }
            Job::Ring { from, words, done, now } => { q.log(|| format!("== ring {from:#x}, {words} words")); q.run(from, words); crate::draw::finish_for("waits: the end of a ring"); put32(done, now); }
        }
        q.say("has nothing to do".into());
    }
}
extern "system" { fn GetCurrentThread() -> isize; fn SetThreadPriority(thread: isize, how: i32) -> i32; }
/// The thread that draws goes before the work of other programs: at 60 pictures a second it is busy nearly all the time, and all else waits for it.
fn queue(number: u32) -> Sender<Job> {
    static ALL: Mutex<Option<HashMap<u32, Sender<Job>>>> = Mutex::new(None);
    ALL.lock().unwrap().get_or_insert_default().entry(number).or_insert_with(|| { let (s, r) = channel(); std::thread::spawn(move || { unsafe { SetThreadPriority(GetCurrentThread(), 2) }; thread(number, r) }); s }).clone()
}

// ---- what the title calls

pub extern "sysv64" fn submit(n: u32, draw: *const u64, draw_size: *const u32, constant: *const u64, constant_size: *const u32) -> i32 { submit_and_flip(n, draw, draw_size, constant, constant_size, 0, 0, 0, 0) }
pub extern "sysv64" fn submit_and_flip(n: u32, draw: *const u64, draw_size: *const u32, constant: *const u64, constant_size: *const u32, handle: i32, index: i32, _mode: i32, arg: i64) -> i32 {
    let q = queue(0);
    for i in 0..n as usize {
        let (d, dn) = unsafe { (*draw.add(i), *draw_size.add(i) / 4) };
        let c = if constant.is_null() || constant_size.is_null() { None } else { unsafe { Some((*constant.add(i), *constant_size.add(i) / 4)) }.filter(|c| c.0 != 0 && c.1 != 0) };
        if d == 0 || dn == 0 { return 0x80d1_1000u32 as i32; }
        *LEFT.0.lock().unwrap() += 1;
        let _ = q.send(Job::Run { draw: (d, dn), constant: c, flip: (handle != 0 && i + 1 == n as usize).then_some((handle, index, arg)) });
    }
    0
}
/// The title says that all of a picture is handed over. It then writes the next one's commands into the same memory without
/// looking whether they were read, so this comes back when all of them are done (or after five seconds: then something hangs).
pub extern "sysv64" fn frame_over() -> i32 {
    let left = LEFT.0.lock().unwrap();
    let _ = LEFT.1.wait_timeout_while(left, std::time::Duration::from_secs(5), |n| *n > 0).unwrap();
    0
}
/// How much handed over work of queue 0 is not done.
static LEFT: (Mutex<u32>, std::sync::Condvar) = (Mutex::new(0), std::sync::Condvar::new());
pub extern "sysv64" fn allowed() -> i32 { 1 }
pub extern "sysv64" fn no() -> i32 { 0 }
pub extern "sysv64" fn nothing() {}
/// A place the console keeps for the edges of finely divided surfaces. The title takes it as a wish only.
pub extern "sysv64" fn edges_place() -> u64 { 0xf_f000_0000 }

struct Ring { from: u64, words: u32, done: u64, at: u32 }
static RINGS: OnceLock<Mutex<HashMap<u32, Ring>>> = OnceLock::new();
fn rings() -> &'static Mutex<HashMap<u32, Ring>> { RINGS.get_or_init(Default::default) }
/// A compute queue: a ring of commands in the title's memory, and a place where we write how far we are.
pub extern "sysv64" fn ring(pipe: u32, slot: u32, from: u64, words: u32, done: u64) -> i32 {
    if pipe > 6 || slot > 7 || from == 0 || done == 0 || !words.is_power_of_two() { return 0x80d1_7000u32 as i32; }
    let number = 1 + pipe * 8 + slot;
    println!("      compute queue {number}: {words} words at {from:#x}");
    put32(done, 0);
    rings().lock().unwrap().insert(number, Ring { from, words, done, at: 0 });
    number as i32
}
pub extern "sysv64" fn ring_priority(pipe: u32, slot: u32, from: u64, words: u32, done: u64, _priority: u32) -> i32 { ring(pipe, slot, from, words, done) }
pub extern "sysv64" fn ring_end(number: u32) -> i32 { rings().lock().unwrap().remove(&number); 0 }
/// There is news in the ring, up to this word.
pub extern "sysv64" fn ding(number: u32, to: u32) {
    let mut all = rings().lock().unwrap();
    let Some(r) = all.get_mut(&number) else { return note("news for a compute queue that is not there") };
    let q = queue(number);
    if to < r.at { let _ = q.send(Job::Ring { from: r.from + 4 * r.at as u64, words: r.words - r.at, done: r.done, now: 0 }); r.at = 0; }
    if to > r.at { let _ = q.send(Job::Ring { from: r.from + 4 * r.at as u64, words: to - r.at, done: r.done, now: if to == r.words { 0 } else { to } }); }
    r.at = to % r.words;
}
/// The screen's clock shows a picture.
pub fn show(p: video::Picture, n: u64) { count("shown"); crate::draw::show(p, n); }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn commands_write_wait_and_set_registers() {
        let mut m = [0u32; 8];
        let at = m.as_mut_ptr() as u64;
        let (lo, hi) = (at as u32, (at >> 32) as u32);
        let mut q = Queue { number: 0, regs: Regs::new(), constants: Constants { body: vec![0xc002_8100, 16, 77, 78, 0xc003_8300, 16, 2, lo + 16, hi, 0xc000_8400, 0], ..Default::default() }, trace: None, said: None };
        q.read(&[0xc002_6900, 0x10, 5, 6, 0x8000_0000, 0xc003_3700, 0x500, lo, hi, 9, // two registers, a word that does nothing, a write
            0xc005_3c00, 0x13, lo, hi, 9, u32::MAX, 10, 0xc004_4700, 0x514, lo + 8, hi & 0xffff | 2 << 29, 3, 4, 0xc000_8600, 1, 0xc000_8500, 0], 0);
        assert_eq!((m, q.regs.context[0x10], q.regs.context[0x11], q.constants.ahead), ([9, 0, 3, 4, 77, 78, 0, 0], 5, 6, 0));
    }
}
