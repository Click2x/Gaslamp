// SPDX-License-Identifier: GPL-3.0-or-later
//! Reading ahead. A slow hard disk needs nearly a minute for the first way into a place: over a thousand small files. So `play` writes
//! down which parts of the title's files it read (names and places only, cache/early.txt), and the next time the launcher and the game
//! read those before they are asked for. Windows keeps them in memory that nobody uses, and gives that back when another program wants it.
use std::{collections::{HashMap, HashSet}, fs, io::Write, os::windows::fs::FileExt, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed}, Mutex, OnceLock}, time::{Duration, Instant}};

/// Parts are counted in steps of this many bytes.
const STEP: u64 = 256 << 10;
/// The most that is remembered, in steps: 4 GB.
const MOST: usize = 16 << 10;
/// What was read in this time after the start is wanted at every start.
const START: Duration = Duration::from_secs(40);
const READERS: usize = 4;

type Part = (String, u64);
/// So many new parts in a row that nobody expected: the player went somewhere else, and the disk is the title's alone.
const ELSEWHERE: u32 = 48;
/// For each part of this session, whether it belongs to the start, and its number in the order of the last reading.
struct Read { began: Instant, parts: HashMap<String, HashMap<u64, (bool, u64)>>, count: u64, new: bool, /** what the last session wanted, and how many parts in a row were not in that */ wanted: HashMap<String, HashSet<u64>>, others: u32 }
static READ: OnceLock<Mutex<Read>> = OnceLock::new();
static STOP: AtomicBool = AtomicBool::new(false);

/// BB_EARLY=file for a run; `play` and the launcher have their own.
fn list() -> Option<PathBuf> {
    match std::env::var_os("BB_EARLY") { Some(f) if f == "0" => None, Some(f) => Some(f.into()), None => matches!(std::env::args().nth(1).as_deref(), None | Some("play" | "launch")).then(|| "cache/early.txt".into()) }
}

/// The title reads `n` bytes from `place` on.
pub fn note(name: &str, place: u64, n: u64) {
    let Some(r) = READ.get() else { return };
    if n == 0 { return; }
    let mut r = r.lock().unwrap();
    let start = r.began.elapsed() < START;
    let r = &mut *r;
    if !r.parts.contains_key(name) { r.parts.insert(name.into(), HashMap::new()); }
    let file = r.parts.get_mut(name).unwrap();
    for s in place / STEP..=(place + n - 1) / STEP {
        r.count += 1;
        if !file.contains_key(&s) {
            r.new = true;
            r.others = if r.wanted.get(name).is_some_and(|w| w.contains(&s)) { 0 } else { r.others + 1 };
            if r.others == ELSEWHERE && !r.wanted.is_empty() { STOP.store(true, Relaxed); }
        }
        file.entry(s).or_insert((start, 0)).1 = r.count;
    }
}
fn known(p: &Part) -> bool { READ.get().is_some_and(|r| r.lock().unwrap().parts.get(&p.0).is_some_and(|f| f.contains_key(&p.1))) }

/// What the next session will want, the most likely first: the start in its order, then what was read last (the place where the player
/// stopped), then what older sessions wanted. A file is kept together and forwards: a disk reads backwards many times slower.
fn order(now: &HashMap<String, HashMap<u64, (bool, u64)>>, old: Vec<Part>, most: usize) -> Vec<Part> {
    let mut l: Vec<(bool, u64, Part)> = now.iter().flat_map(|(n, f)| {
        let first = f.values().filter(|v| v.0).map(|v| v.1).min().unwrap_or(0);
        let last = f.values().filter(|v| !v.0).map(|v| v.1).max().unwrap_or(0);
        f.iter().map(move |(s, (start, _))| (!start, if *start { first } else { u64::MAX - last }, (n.clone(), *s)))
    }).collect();
    l.sort();
    let old = old.into_iter().filter(|(n, s)| !now.get(n).is_some_and(|f| f.contains_key(s)));
    l.into_iter().map(|x| x.2).chain(old).take(most).collect()
}
/// A line is the first step, how many follow each other, and the file.
fn write(l: &[Part]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < l.len() {
        let n = (1..).take_while(|n| l.get(i + n).is_some_and(|p| p.0 == l[i].0 && p.1 == l[i].1 + *n as u64)).count() + 1;
        out += &format!("{} {n} {}\n", l[i].1, l[i].0);
        i += n;
    }
    out
}
/// What one reader takes at a time: parts that follow each other in a file, up to 4 MB.
fn pieces(l: &[Part]) -> Vec<&[Part]> { l.chunk_by(|a, b| a.0 == b.0 && a.1 + 1 == b.1).flat_map(|c| c.chunks(16)).collect() }
fn parse(t: &str) -> Vec<Part> {
    let mut out = vec![];
    for l in t.lines() {
        let mut w = l.splitn(3, ' ');
        let (Some(s), Some(n), Some(f)) = (w.next().and_then(|s| s.parse::<u64>().ok()), w.next().and_then(|s| s.parse::<u64>().ok()), w.next()) else { continue };
        if s < 1 << 24 { out.extend((s..s + n.min(MOST as u64)).map(|s| (f.to_string(), s))); }
        if out.len() >= MOST { out.truncate(MOST); break; }
    }
    out
}

#[repr(C)]
struct Memory { size: u32, load: u32, all: u64, free: u64, more: [u64; 5] }
#[link(name = "kernel32")]
extern "system" { fn GlobalMemoryStatusEx(m: *mut Memory) -> i32; }
/// A third of the memory that nobody uses, in steps.
fn room() -> usize { let mut m = Memory { size: 64, load: 0, all: 0, free: 0, more: [0; 5] }; if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 { 0 } else { (m.free / 3 / STEP) as usize } }

fn read(root: PathBuf, l: Vec<Part>) {
    if l.is_empty() { return; }
    let pieces = pieces(&l);
    let (began, next, bytes) = (Instant::now(), AtomicUsize::new(0), AtomicUsize::new(0));
    std::thread::scope(|s| for _ in 0..READERS { s.spawn(|| {
        let mut to = vec![0u8; STEP as usize];
        let mut last: Option<(&str, fs::File)> = None;
        while let Some(piece) = pieces.get(next.fetch_add(1, Relaxed)) { for p in piece.iter() {
            if STOP.load(Relaxed) { return; }
            if known(p) { continue; }
            if last.as_ref().is_none_or(|f| f.0 != p.0) { last = crate::files::real(&root, "/app0", &p.0).and_then(|f| fs::File::open(f).ok()).map(|f| (&p.0[..], f)); }
            if let Some((_, f)) = &last { bytes.fetch_add(f.seek_read(&mut to, p.1 * STEP).unwrap_or(0), Relaxed); }
        } }
    }); });
    // the launcher has no console any more: a failed line must not end it
    let _ = writeln!(std::io::stdout(), "EARLY  {} MB read in {:.1} s", bytes.load(Relaxed) >> 20, began.elapsed().as_secs_f64());
}
fn wanted(f: &Path) -> Vec<Part> { fs::read_to_string(f).map(|t| parse(&t)).unwrap_or_default() }

/// The launcher is open: read what the last session wanted.
pub fn launcher(root: &str) {
    let (Some(f), root) = (list(), PathBuf::from(root.trim())) else { return };
    STOP.store(false, Relaxed);
    std::thread::spawn(move || { let mut l = wanted(&f); l.truncate(room()); read(root, l) });
}
/// The game takes over.
pub fn stop() { STOP.store(true, Relaxed); }
/// The game starts: read ahead of it, and write down what it reads.
pub fn game(root: &Path) {
    let Some(f) = list() else { return };
    let (old, root) = (wanted(&f), root.to_path_buf());
    let mut all: HashMap<String, HashSet<u64>> = HashMap::new();
    for (n, s) in &old { all.entry(n.clone()).or_default().insert(*s); }
    let _ = READ.set(Mutex::new(Read { began: Instant::now(), parts: HashMap::new(), count: 0, new: false, wanted: all, others: 0 }));
    let mut l = old.clone();
    l.truncate(room());
    std::thread::spawn(move || read(root, l));
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(10));
        let now = { let mut r = READ.get().unwrap().lock().unwrap(); if !std::mem::take(&mut r.new) { continue; } r.parts.clone() };
        let new = f.with_extension("new");
        // written beside it first: the game may end at any moment
        let done = f.parent().map_or(Ok(()), fs::create_dir_all).and_then(|_| fs::write(&new, write(&order(&now, old.clone(), MOST)))).and_then(|_| fs::rename(&new, &f));
        if let Err(e) = done { println!("NOTE  {} cannot be written: {e}", f.display()); return; }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(n: &str, s: u64) -> Part { (n.into(), s) }
    #[test]
    fn the_start_then_the_last_place_then_older_ones() {
        let now = HashMap::from([("/app0/a b".to_string(), HashMap::from([(0, (true, 1)), (1, (true, 2))])), ("/app0/m".to_string(), HashMap::from([(8, (false, 5)), (7, (false, 3)), (9, (false, 4))])), ("/app0/k".to_string(), HashMap::from([(1, (false, 4))]))]);
        let l = order(&now, vec![p("/app0/m", 7), p("/app0/o", 5)], 9);
        assert_eq!(l, [p("/app0/a b", 0), p("/app0/a b", 1), p("/app0/m", 7), p("/app0/m", 8), p("/app0/m", 9), p("/app0/k", 1), p("/app0/o", 5)]);
        assert_eq!(pieces(&l).iter().map(|p| p.len()).collect::<Vec<_>>(), [2, 3, 1, 1]);
        assert_eq!(order(&now, vec![], 2).len(), 2);
        assert_eq!(write(&l).lines().next(), Some("0 2 /app0/a b"));
        assert_eq!(parse(&write(&l)), l);
    }
    #[test]
    fn a_broken_list_does_no_harm() {
        assert_eq!(parse("x 1 /a\n\n5\n3 1 /app0/b\n99999999999 1 /c\n"), [p("/app0/b", 3)]);
        assert_eq!(parse("0 18446744073709551615 /a").len(), MOST);
    }
}
