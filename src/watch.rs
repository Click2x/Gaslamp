// SPDX-License-Identifier: GPL-3.0-or-later
//! BB_WATCH=MOMENT (or MOMENT<MOMENT, from the one to the other): from then on, notes a thousand times a second where the drawing thread stands. The report lists our own
//! functions by how often they were found, at the top (itself) and anywhere on the stack (with all it calls).
use std::{collections::{HashMap, HashSet}, sync::{Mutex, OnceLock}, time::Duration};
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentThreadId() -> u32;
    fn OpenThread(access: u32, inherit: i32, id: u32) -> u64;
    fn SuspendThread(h: u64) -> u32;
    fn ResumeThread(h: u64) -> u32;
    fn GetThreadContext(h: u64, c: *mut Context) -> i32;
    fn GetModuleHandleW(name: *const u16) -> u64;
    fn GetCurrentProcess() -> u64;
}
#[link(name = "dbghelp", kind = "raw-dylib")]
extern "system" {
    fn SymInitializeW(process: u64, path: *const u16, all: i32) -> i32;
    fn SymAddrIncludeInlineTrace(process: u64, at: u64) -> u32;
    fn SymQueryInlineTrace(process: u64, start: u64, start_context: u32, start_return: u64, at: u64, context: *mut u32, frame: *mut u32) -> i32;
    fn SymGetLineFromInlineContextW(process: u64, at: u64, context: u32, module: u64, more: *mut u32, line: *mut Line) -> i32;
    fn SymFromAddr(process: u64, at: u64, more: *mut u64, info: *mut u64) -> i32;
}
#[repr(C)]
struct Line { size: u32, key: u64, number: u32, file: *const u16, at: u64 }
#[repr(C, align(16))]
struct Context([u64; 154]);
static FOUND: Mutex<Vec<Vec<u64>>> = Mutex::new(vec![]);

/// Called by the thread to be watched, once.
pub fn me() {
    let Some(p) = std::env::var("BB_WATCH").ok() else { return };
    let (from, to) = p.split_once('<').map_or((p.as_str(), None), |(a, b)| (a, Some(b)));
    let (Some(p), end) = (crate::pad::moment(from), to.and_then(crate::pad::moment)) else { return };
    let h = unsafe { OpenThread(0x2 | 0x8 | 0x40, 0, GetCurrentThreadId()) };
    let here = 0u64; let top = &here as *const u64 as u64;
    std::thread::spawn(move || {
        let base = unsafe { GetModuleHandleW(std::ptr::null()) };
        let size = unsafe { ((base + ((base + 0x3c) as *const u32).read() as u64 + 0x50) as *const u32).read() } as u64;
        let mut c = Box::new(Context([0; 154]));
        loop {
            std::thread::sleep(Duration::from_millis(1));
            if crate::pad::since(&p).is_none() || end.as_ref().is_some_and(|e| crate::pad::since(e).is_some()) { continue; }
            let mut s: Vec<u64> = Vec::with_capacity(512);
            c.0[6] = 0x10_0001;
            unsafe { // nothing here may take memory or a lock while the thread stands still
                if SuspendThread(h) == u32::MAX { return; }
                if GetThreadContext(h, &mut *c) != 0 {
                    s.push(c.0[31]);
                    let mut at = c.0[19];
                    while at < top && top - at < 1 << 20 && s.len() < 512 { let v = (at as *const u64).read(); if v.wrapping_sub(base) < size { s.push(v); } at += 8; }
                }
                ResumeThread(h);
            }
            if let Ok(mut f) = FOUND.lock() { f.push(s); }
        }
    });
}
fn name(a: u64) -> String {
    static READY: OnceLock<()> = OnceLock::new();
    let p = unsafe { GetCurrentProcess() };
    READY.get_or_init(|| {
        // the list of our names lies beside the program
        let mut f: Vec<u16> = std::env::current_exe().ok().and_then(|f| Some(f.parent()?.to_string_lossy().encode_utf16().collect())).unwrap_or_default(); f.push(0);
        unsafe { SymInitializeW(p, f.as_ptr(), 1); }
    });
    let mut info = [0u64; 11 + 64]; // the head of 88 bytes, then the name
    info[0] = 88;
    let head = info.as_mut_ptr();
    unsafe {
        (head as *mut u32).add(20).write(500); // the longest name we take
        if SymFromAddr(p, a, std::ptr::null_mut(), head) == 0 { return "outside".into(); }
        let n = ((head as *const u32).add(19)).read() as usize;
        String::from_utf8_lossy(std::slice::from_raw_parts((head as *const u8).add(84), n.min(500))).into_owned()
    }
}
/// The line of our own source this address belongs to; what the language's own library put in there counts for the line that asked for it.
fn line(a: u64) -> Option<String> {
    let p = unsafe { GetCurrentProcess() };
    let n = unsafe { SymAddrIncludeInlineTrace(p, a) };
    let (mut context, mut frame) = (0, 0);
    if n > 0 && unsafe { SymQueryInlineTrace(p, a, 0, a, a, &mut context, &mut frame) } == 0 { return None; }
    for k in 0..=n {
        let (mut l, mut more) = (Line { size: 40, key: 0, number: 0, file: std::ptr::null(), at: 0 }, 0);
        if unsafe { SymGetLineFromInlineContextW(p, a, context + k, 0, &mut more, &mut l) } == 0 || l.file.is_null() { continue; }
        let mut m = 0; while unsafe { *l.file.add(m) } != 0 { m += 1; }
        let f = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(l.file, m) });
        if !f.contains("rustc") && !f.contains("library") { return Some(format!("{}:{}", f.rsplit(['\\', '/']).next().unwrap(), l.number)); }
    }
    None
}
pub fn report() {
    let Ok(f) = FOUND.lock() else { return };
    if f.is_empty() { return; }
    let _ = name(f[0][0]);
    let mut names: HashMap<u64, String> = HashMap::new();
    let (mut own, mut with): (HashMap<String, u32>, HashMap<String, u32>) = Default::default();
    for s in f.iter() {
        let mut seen = HashSet::new();
        for (k, a) in s.iter().enumerate() {
            let n = names.entry(*a).or_insert_with(|| name(*a)).clone();
            if k == 0 { *own.entry(n.clone()).or_default() += 1; }
            if seen.insert(n.clone()) { *with.entry(n).or_default() += 1; }
        }
    }
    // each moment counts for one line: where it stands, or the line that called something outside
    let base = unsafe { GetModuleHandleW(std::ptr::null()) };
    let mut lines: HashMap<String, (u32, u32)> = HashMap::new(); let mut known: HashMap<u64, Option<String>> = HashMap::new();
    for s in f.iter() {
        let inside = s[0].wrapping_sub(base) < 1 << 24;
        if let Some(l) = s.iter().enumerate().find_map(|(k, a)| if k == 0 && !inside { None } else { known.entry(*a).or_insert_with(|| line(a - (k > 0) as u64)).clone() }) { let e = lines.entry(l).or_default(); e.0 += 1; e.1 += !inside as u32; }
    }
    let mut v: Vec<_> = lines.into_iter().collect(); v.sort_by_key(|x| std::cmp::Reverse(x.1 .0));
    for (l, (c, out)) in v.into_iter().take(60) { println!("WATCH line {:5.1} % (outside {:4.1})  {l}", c as f32 * 100.0 / f.len() as f32, out as f32 * 100.0 / f.len() as f32); }
    for (what, m) in [("itself", own), ("with all it calls", with)] {
        let mut v: Vec<_> = m.into_iter().collect(); v.sort_by_key(|x| std::cmp::Reverse(x.1));
        for (n, c) in v.into_iter().take(28) { println!("WATCH {what}: {:5.1} %  {n}", c as f32 * 100.0 / f.len() as f32); }
    }
}
