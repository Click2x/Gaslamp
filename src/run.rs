// SPDX-License-Identifier: GPL-3.0-or-later
//! Runs the title's code, up to the first function that is not ours yet. Everything it can reach outside itself is in `ours`.
use crate::{image::Res, link::Linked, names, ours::{World, WORLD}, threads};
use std::time::{Duration, Instant};

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> u64;
    fn TerminateProcess(process: u64, code: u32) -> i32;
    fn AddVectoredExceptionHandler(first: u32, f: extern "system" fn(*const Pointers) -> i32) -> *const u8;
}
#[link(name = "winmm")]
extern "system" { fn timeBeginPeriod(ms: u32) -> u32; }
#[repr(C)]
struct Pointers { record: *const Record, context: *const u8 }
#[repr(C)]
struct Record { code: u32, flags: u32, next: u64, address: u64, count: u32, info: [u64; 15] }

// Every stub comes here with its number in r11d; the caller's address is on top of the stack.
std::arch::global_asm!(
    ".globl bbport_stub_end", "bbport_stub_end:",
    "push rbp", "mov rbp, rsp", "and rsp, -16",
    "mov r8, rsi", "mov r9, rdx", "mov rcx, rdi", // its first three arguments
    "mov edi, r11d", "mov rsi, [rbp + 8]", "mov rdx, r8", "xchg rdx, rcx", "mov r8, r9",
    "call {0}", "ud2",
    sym missing);
extern "C" { fn bbport_stub_end(); }
pub fn end() -> u64 { bbport_stub_end as *const () as u64 }

fn place(at: u64) -> String {
    let Some(w) = WORLD.get() else { return format!("{at:#x}") };
    let (names, block) = &w.linked.no_data;
    if at >= block.base && at < block.base + block.size { return names.get(((at - block.base) / crate::memory::PAGE) as usize).map_or("?".into(), |n| format!("the missing data {} of {}", n.hash, n.library)); }
    match w.linked.modules.iter().find(|m| at >= m.block.base && at < m.block.base + m.block.size) {
        Some(m) => format!("{}+{:#x}", m.name, at - m.block.base),
        None => { let own = place as *const () as u64; if at.abs_diff(own) < 1 << 21 { format!("our own code ({:#x} from the start of place(), outside the title)", at as i64 - own as i64) } else { format!("{at:#x} (outside the title)") } }
    }
}

extern "sysv64" fn missing(number: u32, from: u64, a: u64, b: u64, c: u64) -> ! {
    let (l, known) = (&WORLD.get().unwrap().linked, names::known());
    let n = &l.missing[number as usize];
    println!("GAP   {} ({}, {}) with {a:#x}, {b:#x}, {c:#x}, called from {}", known.get(&n.hash).unwrap_or(&"name not known"), n.library, n.hash, place(from));
    crate::saves::quiet(Duration::from_secs(4));
    std::process::exit(2)
}

extern "system" fn broken(p: *const Pointers) -> i32 {
    let r = unsafe { &*(*p).record };
    if r.code >> 30 != 3 || r.code == 0xe06d7363 { return 0; } // only what ends a program
    if !threads::known() && !place(r.address).starts_with("our") { return 0; } // Windows and graphics drivers catch their own
    let what = if r.code == 0xc0000005 { format!(" ({} {})", ["reading", "writing"].get(r.info[0] as usize).unwrap_or(&"running"), if place(r.info[1]).starts_with("the missing") { place(r.info[1]) } else { format!("{:#x}", r.info[1]) }) } else { String::new() };
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock(); // the first one ends the run; another thread's would only mix in
    println!("CRASH {:#x}{what} at {} in thread {:?}", r.code, place(r.address), threads::my_name());
    // the title's calls that led there; r[16]: the registers' names as Windows orders them
    let c = unsafe { std::slice::from_raw_parts((*p).context as *const u64, 32) };
    let names = ["rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi", "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15"];
    println!("      {}", names.iter().zip(&c[15..31]).map(|(n, v)| format!("{n} {v:x}")).collect::<Vec<_>>().join(", "));
    let stack: Vec<u64> = threads::rest_of_stack(c[19]);
    show_calls(stack.iter().copied(), 12);
    crate::saves::quiet(Duration::from_secs(4)); // another thread may be writing one
    std::process::exit(3)
}

/// A call that would come back to `at`: which of our functions it went to, "" for another one, None when there is no call.
fn call_before(at: u64) -> Option<&'static str> {
    let l = &WORLD.get()?.linked;
    let inside = |a: u64, n: u64| l.modules.iter().any(|m| m.image.loaded().any(|s| s.flags & 1 != 0 && a >= m.block.base + s.addr && a.checked_add(n).is_some_and(|e| e <= m.block.base + s.addr + s.stored)));
    if !inside(at.wrapping_sub(7), 7) { return None; }
    let b = unsafe { std::slice::from_raw_parts((at - 7) as *const u8, 7) };
    if b[2] == 0xe8 {
        let to = at.wrapping_add_signed(i32::from_le_bytes([b[3], b[4], b[5], b[6]]) as i64);
        if !inside(to, 6) { return None; }
        let t = unsafe { std::slice::from_raw_parts(to as *const u8, 6) };
        if t[..2] != [0xff, 0x25] { return Some(""); }
        let slot = (to + 6).wrapping_add_signed(i32::from_le_bytes([t[2], t[3], t[4], t[5]]) as i64);
        if !l.modules.iter().any(|m| slot >= m.block.base && slot + 8 <= m.block.base + m.block.size) { return Some(""); }
        let f = unsafe { (slot as *const u64).read_unaligned() };
        return Some(crate::ours::all().iter().find(|(_, a)| **a == f).map_or("", |(n, _)| n));
    }
    // a call through a register or memory: FF /2 in its lengths
    (2..=7).any(|n| b[7 - n] == 0xff && b[8 - n] >> 3 & 7 == 2).then_some("")
}

/// Where the title's threads stand, newest first. Old entries that still lie on the stack can be among them.
fn where_all() {
    for (name, stack) in threads::stacks() {
        println!("AT    thread {name:?}");
        if stack.first().is_some_and(|a| !place(*a).contains("outside")) { println!("        {}", place(stack[0])); }
        // the title's first thread may be stuck in ours: the places in our own program, as far from `place` as they are
        if name == "main" { let own = place as *const () as u64; println!("        ours: {}", stack.iter().filter(|a| a.abs_diff(own) < 1 << 22).take(16).map(|a| format!("{:#x}", *a as i64 - own as i64)).collect::<Vec<_>>().join(" ")); }
        show_calls(stack.into_iter().skip(1), 10);
    }
}
/// The calls that led here.
pub fn show_here() { let here = 0u64; show_calls(threads::rest_of_stack(&here as *const u64 as u64).into_iter(), 12); }
fn show_calls(stack: impl Iterator<Item = u64>, most: usize) {
    for (at, to) in stack.filter_map(|at| call_before(at).map(|to| (at, to))).take(most) { println!("        {}{}", place(at), if to.is_empty() { String::new() } else { format!("  in {to}") }); }
}

extern "sysv64" fn at_exit() { println!("the title's exit function was called"); }

/// What the start code is given: a count, then that many names.
#[repr(C)]
struct Start { count: u64, names: [*const u8; 2] }

pub fn go(l: Linked, slot: u32, folder: &std::path::Path, seconds: Option<u64>, window: bool) -> Res<()> {
    if WORLD.set(World { linked: l, began: Instant::now(), slot, folder: folder.into() }).is_err() { return Err("it runs already".into()); }
    unsafe { AddVectoredExceptionHandler(1, broken); timeBeginPeriod(1); } // without the second, each short wait takes 15 ms
    std::panic::set_hook(Box::new(|p| { println!("CRASH in our own code: {p}"); show_here(); crate::saves::quiet(Duration::from_secs(4)); std::process::exit(3) }));
    // `play`, or BB_WINDOW=1 for a run with a limit
    if window || std::env::var_os("BB_WINDOW").is_some() { crate::screen::open(std::env::var_os("BB_KEYS").is_some())?; }
    std::thread::spawn(crate::draw::ready);
    crate::early::game(folder);
    // The limit is firm: the report below may have to wait for drawing that is under way, this does not.
    if let Some(seconds) = seconds { std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(seconds));
        eprintln!("TIME  {seconds} seconds are over; ended before the report was complete");
        // no tidying up, which could wait for the graphics card
        unsafe { TerminateProcess(GetCurrentProcess(), 4); }
    }); }
    // BB_PACE=1: how many pictures were shown, once a second
    if std::env::var_os("BB_PACE").is_some() { std::thread::spawn(|| { let (mut last, mut still) = (0, 0); let mut was = crate::gpu::so_far(); loop { std::thread::sleep(Duration::from_secs(1)); let n = crate::video::shown(); println!("PACE  {:.1} s: picture {n}, {} in a second", WORLD.get().unwrap().began.elapsed().as_secs_f32(), n - last);
        // stuck: where everything stands, a few times, to tell what is busy from what waits for good
        still = if n == last && n > 0 { still + 1 } else { 0 }; last = n;
        if (3..6).contains(&still) { println!("STILL no picture for {still} seconds"); where_all(); crate::ajm::busy(); }
        let now = crate::gpu::so_far(); println!("PACE  of it: {}", now.iter().filter_map(|(k, v)| { let d = v - was.get(k).unwrap_or(&0); (d > 0).then(|| format!("{k} {d}")) }).collect::<Vec<_>>().join(", ")); was = now; } }); }
    if let Some(seconds) = seconds { std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(seconds * 1000 - 600.min(seconds * 500)));
        crate::gpu::report();
        crate::watch::report();
        where_all();
        println!("TIME  {seconds} seconds are over; ended");
        // no tidying up here either: the driver may hold that up for many seconds
        let _ = std::io::Write::flush(&mut std::io::stdout());
        unsafe { TerminateProcess(GetCurrentProcess(), 4); }
    }); }
    let run = Box::new(|| {
        let l = &WORLD.get().unwrap().linked;
        for m in &l.modules[1..] {
            println!("      {} starts", m.name);
            let init: extern "sysv64" fn(u64, u64, u64) -> i32 = unsafe { std::mem::transmute(m.block.base + m.image.init) };
            println!("      {} is ready: {}", m.name, init(0, 0, 0));
        }
        let start = Start { count: 1, names: [c"eboot.bin".as_ptr() as *const u8, std::ptr::null()] };
        println!("      the title starts");
        let entry: extern "sysv64" fn(*const Start, extern "sysv64" fn()) = unsafe { std::mem::transmute(l.modules[0].block.base + l.modules[0].image.entry) };
        entry(&start, at_exit);
        println!("END   the title came back by itself");
        0
    });
    let title = threads::start(threads::main_attr(), "main".into(), run, |_| ()).map_err(|e| format!("Windows gives no thread: {e}"))?;
    threads::wait_for(title);
    Ok(())
}
