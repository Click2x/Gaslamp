// SPDX-License-Identifier: GPL-3.0-or-later
//! The system functions that are written. What a function does not do yet, it says; none pretends success in silence.
use crate::{ajm, arena::{self, arena, Arena, Kind}, audio, events as e, files as f, gnm, gpu, link::Linked, memory, thread, threads as t, video as v};
use std::{collections::HashMap, sync::{Condvar, Mutex, OnceLock}, time::{Duration, Instant, SystemTime}};

pub const EPERM: i32 = 1;
pub const EDEADLK: i32 = 11;
pub const EBUSY: i32 = 16;
pub const EINVAL: i32 = 22;
/// The kernel's own functions give an error as this plus its number.
pub fn sce(e: i32) -> i32 { if e == 0 { 0 } else { 0x8002_0000u32 as i32 + e } }

pub struct World { pub linked: Linked, pub began: Instant, pub slot: u32, /** the title's folder, only read */ pub folder: std::path::PathBuf }
pub static WORLD: OnceLock<World> = OnceLock::new();
pub fn world() -> &'static World { WORLD.get().expect("nothing runs yet") }

// ---- the program about itself

extern "sysv64" fn proc_param() -> u64 {
    let m = &world().linked.modules[0];
    m.image.first(0x6100_0001).map_or(0, |s| m.block.base + s.addr)
}
pub extern "sysv64" fn error_place() -> *mut i32 {
    thread_local!(static E: std::cell::Cell<i32> = const { std::cell::Cell::new(0) });
    E.with(|e| e.as_ptr())
}
#[repr(C)]
struct ThreadData { module: u64, offset: u64 }
extern "sysv64" fn tls_get_addr(at: *const ThreadData) -> u64 {
    let at = unsafe { &*at };
    let m = world().linked.modules.iter().find(|m| m.tls == at.module && at.module != 0).expect("thread data of a module that is not there");
    thread::pointer(world().slot) - m.tls_offset + at.offset
}
extern "sysv64" fn stack_broken() -> ! { println!("CRASH the title found its own stack damaged"); std::process::exit(3) }

/// What the C library hands over for later: its memory functions, and what to call when a thread ends.
pub static KEPT: Mutex<[u64; 4]> = Mutex::new([0; 4]);
extern "sysv64" fn keep_heap(table: u64) { KEPT.lock().unwrap()[0] = table; }
extern "sysv64" fn keep_thread_end(f: u64) { KEPT.lock().unwrap()[1] = f; }
extern "sysv64" fn keep_exit_count(f: u64) { KEPT.lock().unwrap()[2] = f; }
extern "sysv64" fn keep_exit_report(f: u64) { KEPT.lock().unwrap()[3] = f; }

/// Said once: something that is not done as the title expects.
pub fn note(what: &'static str) {
    static SAID: Mutex<Vec<&str>> = Mutex::new(vec![]);
    let mut s = SAID.lock().unwrap();
    if !s.contains(&what) { s.push(what); println!("NOTE  {what}"); }
}
/// What the title writes to its console, or to a file.
extern "sysv64" fn write(to: i32, at: *const u8, n: u64) -> i64 {
    if !(1..=2).contains(&to) { return f::p_write(to, at, n); }
    for line in String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(at, n as usize) }).lines() { println!("SAYS  {line}"); }
    n as i64
}
extern "sysv64" fn k_write(to: i32, at: *const u8, n: u64) -> i64 { if (1..=2).contains(&to) { write(to, at, n) } else { f::k_write(to, at, n) } }
/// The way of the ordinary functions: -1, and the number is kept for the thread.
pub fn posix(e: i32) -> i32 { if e == 0 { 0 } else { unsafe { *error_place() = e }; -1 } }
extern "sysv64" fn page_size() -> i32 { memory::PAGE as i32 }
extern "sysv64" fn process_id() -> i32 { std::process::id() as i32 }

// ---- time

/// The title's time since its start. BB_FAST="4:420" lets it run four times as fast until 420 pictures were shown, or
/// until a moment as in BB_SHOTS ("8:name.fsb+2"): for test runs that only want to get past the logos.
pub fn passed() -> Duration {
    let (t, k) = (world().began.elapsed(), fast().0);
    if k == 1 { return t; }
    match SLOW.get() { Some(s) => *s * k + t.saturating_sub(*s), None => t * k }
}
static SLOW: OnceLock<Duration> = OnceLock::new();
fn fast() -> &'static (u32, Option<crate::pad::Press>) {
    static F: OnceLock<(u32, Option<crate::pad::Press>)> = OnceLock::new();
    F.get_or_init(|| std::env::var("BB_FAST").ok().and_then(|v| { let (k, n) = v.split_once(':')?; Some((k.parse().ok().filter(|k| (1..=8).contains(k))?, Some(crate::pad::moment(&if n.parse::<u64>().is_ok() { format!("p{n}") } else { n.into() })?))) }).unwrap_or((1, None)))
}
/// How many times as fast the screen's clock ticks now.
pub fn speed() -> u32 {
    let (k, until) = (fast().0, &fast().1);
    if k > 1 && until.as_ref().is_some_and(|p| crate::pad::since(p).is_some()) { SLOW.get_or_init(|| world().began.elapsed()); }
    if SLOW.get().is_some() { 1 } else { k }
}
/// The same, without looking at the pictures.
pub fn pace() -> u32 { if SLOW.get().is_some() { 1 } else { fast().0 } }
extern "sysv64" fn process_time() -> u64 { passed().as_micros() as u64 }
extern "sysv64" fn process_counter() -> u64 { passed().as_nanos() as u64 }
extern "sysv64" fn counter_frequency() -> u64 { 1_000_000_000 }
fn clock(id: i32, out: *mut t::Time) -> i32 {
    let d = match id {
        0 | 9 | 10 | 13 => SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap() + passed().saturating_sub(world().began.elapsed()),
        4..=8 | 11 | 12 => passed(),
        n => { println!("NOTE  a clock that is not written yet was asked for: {n}"); return EINVAL; }
    };
    unsafe { *out = t::Time { seconds: d.as_secs() as i64, rest: d.subsec_nanos() as i64 } };
    0
}
extern "sysv64" fn clock_get(id: i32, out: *mut t::Time) -> i32 { posix(clock(id, out)) }
extern "sysv64" fn k_clock_get(id: i32, out: *mut t::Time) -> i32 { sce(clock(id, out)) }
extern "sysv64" fn time_of_day(out: *mut t::Time) -> i32 { clock(0, out); unsafe { (*out).rest /= 1000 }; 0 }
extern "sysv64" fn time_zone(out: *mut [i32; 2]) -> i32 { let (west, summer) = crate::services::zone(); unsafe { *out = [west, summer as i32] }; 0 }
extern "sysv64" fn ticks() -> u64 { let more = passed().saturating_sub(world().began.elapsed()); unsafe { std::arch::x86_64::_rdtsc() + more.as_micros() as u64 * 3600 } } // near enough: only a run with BB_FAST adds anything
extern "sysv64" fn sleep(s: u32) -> i32 { std::thread::sleep(Duration::from_secs(s as u64)); 0 }
extern "sysv64" fn usleep(us: u32) -> i32 { std::thread::sleep(Duration::from_micros(us as u64) / pace()); 0 }

// ---- locks. The title keeps a pointer; 0 stands for one that was never set up, 1 for one that also watches for mistakes.

const PLAIN: i32 = 3;
const RECURSIVE: i32 = 2;
pub struct Lock { kind: i32, state: Mutex<(u64, u32)>, free: Condvar } // who holds it, how often
struct Attr { kind: i32 }

pub fn me() -> u64 { thread::pointer(world().slot) }

/// The object behind a pointer the title keeps, made when it is first used.
pub fn made<T>(at: *mut *mut T, new: impl FnOnce(u64) -> T) -> &'static T {
    static ONE: Mutex<()> = Mutex::new(());
    let there = unsafe { std::sync::atomic::AtomicU64::from_ptr(at as *mut u64) }.load(std::sync::atomic::Ordering::Acquire);
    if there >= 16 { return unsafe { &*(there as *const T) }; }
    let _one = ONE.lock().unwrap();
    unsafe {
        if (*at as u64) < 16 { *at = Box::into_raw(Box::new(new(*at as u64))); }
        &**at
    }
}
fn lock(at: *mut *mut Lock) -> &'static Lock { made(at, |k| Lock { kind: if k == 1 { 4 } else { 1 }, state: Mutex::new((0, 0)), free: Condvar::new() }) }

extern "sysv64" fn attr_init(at: *mut *mut Attr) -> i32 { unsafe { *at = Box::into_raw(Box::new(Attr { kind: 1 })) }; 0 }
extern "sysv64" fn attr_kind(at: *mut *mut Attr, kind: i32) -> i32 { if !(1..=4).contains(&kind) { return EINVAL; } unsafe { (**at).kind = kind }; 0 }
extern "sysv64" fn attr_destroy(at: *mut *mut Attr) -> i32 { unsafe { drop(Box::from_raw(*at)); *at = std::ptr::null_mut() }; 0 }
extern "sysv64" fn lock_init(at: *mut *mut Lock, attr: *const *const Attr) -> i32 {
    let kind = unsafe { if attr.is_null() || (*attr).is_null() { 1 } else { (**attr).kind } };
    unsafe { *at = Box::into_raw(Box::new(Lock { kind, state: Mutex::new((0, 0)), free: Condvar::new() })) };
    0
}
extern "sysv64" fn lock_destroy(at: *mut *mut Lock) -> i32 {
    unsafe {
        if *at as u64 >= 16 {
            if (**at).state.lock().unwrap().1 != 0 { return EBUSY; }
            drop(Box::from_raw(*at));
        }
        *at = std::ptr::null_mut();
    }
    0
}
extern "sysv64" fn leave(code: i32) -> ! { println!("END   the title ends itself with {code}"); crate::saves::quiet(Duration::from_secs(4)); std::process::exit(5) }
extern "sysv64" fn raised(code: u32, with: u64) -> ! { println!("CRASH the title gives up by itself: code {code:#x}, {with:#x}"); crate::run::show_here(); crate::saves::quiet(Duration::from_secs(4)); std::process::exit(3) }
extern "sysv64" fn nanosleep(t: *const t::Time, left: *mut t::Time) -> i32 {
    unsafe { std::thread::sleep(Duration::new((*t).seconds.max(0) as u64, (*t).rest.clamp(0, 999_999_999) as u32) / pace()); if !left.is_null() { *left = t::Time { seconds: 0, rest: 0 } } }
    0
}
/// Tries for some microseconds.
extern "sysv64" fn lock_take_us(at: *mut *mut Lock, us: u32) -> i32 { t::within(us, || take(at, false)) }

fn take(at: *mut *mut Lock, wait: bool) -> i32 {
    let l = lock(at);
    let mut s = l.state.lock().unwrap();
    if s.1 > 0 && s.0 == me() {
        if l.kind == RECURSIVE { s.1 += 1; return 0; }
        if !wait { return EBUSY; }
        if l.kind != PLAIN { return EDEADLK; }
    }
    while s.1 > 0 {
        if !wait { return EBUSY; }
        s = l.free.wait(s).unwrap();
    }
    *s = (me(), 1);
    0
}
/// For waiting on a sign: gives a lock back however often it is held, and takes it as often again.
pub fn give_all(at: *mut *mut Lock) -> Option<u32> {
    let l = lock(at);
    let mut s = l.state.lock().unwrap();
    if s.1 == 0 || s.0 != me() { return None; }
    let n = std::mem::take(&mut s.1);
    l.free.notify_one();
    Some(n)
}
pub fn again(at: *mut *mut Lock, times: u32) { take(at, true); lock(at).state.lock().unwrap().1 = times; }
extern "sysv64" fn lock_take(at: *mut *mut Lock) -> i32 { take(at, true) }
extern "sysv64" fn lock_try(at: *mut *mut Lock) -> i32 { take(at, false) }
extern "sysv64" fn lock_give(at: *mut *mut Lock) -> i32 {
    let l = lock(at);
    let mut s = l.state.lock().unwrap();
    if s.1 == 0 || s.0 != me() { return EPERM; }
    s.1 -= 1;
    if s.1 == 0 { l.free.notify_one(); }
    0
}

// ---- modules of the system. Their functions are ours, so there is nothing to load; a function that is missing still says so.

extern "sysv64" fn module_load(id: u16) -> i32 { println!("      asks for system module {id:#x}"); 0 }
extern "sysv64" fn module_unload(_id: u16) -> i32 { 0 }

// ---- what belongs to the title besides its folder: nothing yet

/// Clears the answer the title gets about how it was started: 4 bytes of room, 4 of marks, 32 of room.
extern "sysv64" fn content_start(_with: u64, out: *mut [u32; 10]) -> i32 { if !out.is_null() { unsafe { *out = [0; 10] } } 0 }

/// A number out of param.sfo: a head, then for each entry where its name and its value lie. The title tells its editions apart
/// by the first of its own numbers; which button confirms hangs on it.
pub fn sheet_number(b: &[u8], name: &str) -> Option<u32> {
    let word = |a: usize| b.get(a..a + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()));
    if b.get(..4)? != b"\0PSF" { return None; }
    let (names, values, n) = (word(8)? as usize, word(12)? as usize, word(16)? as usize);
    (0..n.min(1000)).map(|i| 20 + 16 * i).find_map(|e| {
        let (a, v) = (names + (word(e)? & 0xffff) as usize, values + word(e + 12)? as usize);
        let known = b.get(a..)?.strip_prefix(name.as_bytes())?.first() == Some(&0) && word(e)? >> 16 == 0x404;
        if known { word(v) } else { None }
    })
}
extern "sysv64" fn content_number(which: u32, out: *mut i32) -> i32 {
    match which {
        0 => unsafe { *out = 3 }, // the full version, no trial
        1..=4 => {
            static FILE: OnceLock<Vec<u8>> = OnceLock::new();
            let b = FILE.get_or_init(|| std::fs::read(world().folder.join("sce_sys/param.sfo")).unwrap_or_else(|e| { println!("NOTE  param.sfo cannot be read, the title's start numbers are 0: {e}"); vec![] }));
            unsafe { *out = sheet_number(b, &format!("USER_DEFINED_PARAM_{which}")).unwrap_or(0) as i32 }
        }
        _ => return 0x80D9_0002u32 as i32,
    }
    0
}

// ---- the user: one, always the same, signed in at the console and nowhere else

const USER: i32 = 1;
extern "sysv64" fn user_start(_with: u64) -> i32 { 0 }
extern "sysv64" fn user_first(out: *mut i32) -> i32 { unsafe { *out = USER }; 0 }
extern "sysv64" fn user_list(out: *mut [i32; 4]) -> i32 { unsafe { *out = [USER, -1, -1, -1] }; 0 }
extern "sysv64" fn user_name(_id: i32, out: *mut u8, size: u64) -> i32 {
    let name = b"Hunter\0";
    if size < name.len() as u64 { return 0x8096_0005u32 as i32; }
    unsafe { std::ptr::copy_nonoverlapping(name.as_ptr(), out, name.len()) };
    0
}
/// First: the user has signed in. After that nothing new.
extern "sysv64" fn user_event(out: *mut [i32; 2]) -> i32 {
    static TOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if TOLD.swap(true, std::sync::atomic::Ordering::SeqCst) { return 0x8096_0007u32 as i32; }
    unsafe { *out = [0, USER] };
    0
}
/// The console's settings: language 1 (English, US), then date, time, zone, summer time, and which button confirms (1: the cross).
extern "sysv64" fn setting(which: i32, out: *mut i32) -> i32 {
    unsafe { *out = match which { 1 => 1, 2 => 1, 3 => 1, 4 => 0, 5 => 0, 7 => 0, 1000 => 1, n => { println!("NOTE  a console setting that we do not know was asked for: {n}"); 0 } } };
    0
}
extern "sysv64" fn done() -> i32 { 0 }
/// Setting up the online service: taken note of. Its callbacks are never called, for there is no connection.
extern "sysv64" fn offline() -> i32 { note("online: set up, always offline"); 0 }
/// A setting for later web requests. It gets a number; a request itself is not written, so it would say so.
extern "sysv64" fn web_thing() -> i32 { static N: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(1); N.fetch_add(1, std::sync::atomic::Ordering::SeqCst) }
extern "sysv64" fn web_waiter(_web: i32, out: *mut u64) -> i32 { unsafe { *out = web_thing() as u64 }; 0 }
/// Waits for news of web requests. There are none, so it waits its time (microseconds, below 0: for ever).
extern "sysv64" fn web_wait(_waiter: u64, _news: u64, _most: i32, us: i32) -> i32 {
    if us < 0 { loop { std::thread::sleep(std::time::Duration::from_secs(3600)) } }
    std::thread::sleep(std::time::Duration::from_micros(us as u64));
    0
}
/// 1: signed out.
extern "sysv64" fn np_state(_user: i32, out: *mut i32) -> i32 { unsafe { *out = 1 }; 0 }
/// No signals are ever sent, so none is held back. The C library asks before each setjmp.
extern "sysv64" fn signal_mask(_how: i32, _set: u64, old: *mut [u32; 4]) -> i32 { if !old.is_null() { unsafe { *old = [0; 4] } } 0 }
/// Services that say they are ready and do nothing yet. The functions that use them are missing and say so when they are called.
extern "sysv64" fn empty_service() -> i32 { note("services were set up that do nothing yet: dialogs, network, mouse"); 0 }
/// The network's own way: a number for the thing made.
extern "sysv64" fn empty_number() -> i32 { note("services were set up that do nothing yet: dialogs, network, mouse"); 1 }

// ---- memory

fn number(r: Result<(), i32>) -> i32 { sce(r.err().unwrap_or(0)) }
fn put(at: *mut u64, r: Result<u64, i32>) -> i32 { number(r.map(|v| unsafe { *at = v })) }
fn mem() -> std::sync::MutexGuard<'static, Arena> { arena().lock().unwrap() }
/// The console's small memory that all graphics programs share, 64 KB. Ours lies at the end of the title's range, where copies and
/// counting work as anywhere else.
pub fn small() -> u64 {
    static AT: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *AT.get_or_init(|| { let mut m = mem(); let at = m.end() - 0x1_0000; m.map(at, 0x1_0000, 0, arena::FIXED | arena::KEEP_OTHERS, Kind::Flexible, 0, 3, "shared small memory").unwrap_or_else(|e| { println!("NOTE  no room for the shared small memory: {e}"); 0 }) })
}

extern "sysv64" fn map_flexible_named(at: *mut u64, size: u64, protect: i32, flags: i32, name: *const u8) -> i32 {
    put(at, mem().map(unsafe { *at }, size, 0, flags, Kind::Flexible, 0, protect, &t::text(name)))
}
extern "sysv64" fn map_flexible(at: *mut u64, size: u64, protect: i32, flags: i32) -> i32 { map_flexible_named(at, size, protect, flags, std::ptr::null()) }
extern "sysv64" fn direct_size() -> u64 { arena::DIRECT }
extern "sysv64" fn direct_take(from: u64, to: u64, size: u64, align: u64, memory_type: i32, out: *mut u64) -> i32 { put(out, mem().allocate(from, to, size, align, memory_type)) }
extern "sysv64" fn direct_give(offset: u64, size: u64) -> i32 { number(mem().release(offset, size)) }
extern "sysv64" fn direct_type(offset: u64, kind: *mut i32, from: *mut u64, to: *mut u64) -> i32 {
    match mem().taken.range(..=offset).next_back() {
        Some((s, (n, k))) if offset < s + n && *s < arena::DIRECT => { unsafe { *kind = *k; *from = *s; *to = s + n }; 0 }
        _ => sce(2),
    }
}
extern "sysv64" fn map_direct_named(at: *mut u64, size: u64, protect: i32, flags: i32, offset: u64, align: u64, name: *const u8) -> i32 {
    put(at, mem().map(unsafe { *at }, size, align, flags, Kind::Direct, offset, protect, &t::text(name)))
}
extern "sysv64" fn map_direct(at: *mut u64, size: u64, protect: i32, flags: i32, offset: u64, align: u64) -> i32 { map_direct_named(at, size, protect, flags, offset, align, std::ptr::null()) }
extern "sysv64" fn reserve(at: *mut u64, size: u64, flags: i32, align: u64) -> i32 { put(at, mem().map(unsafe { *at }, size, align, flags, Kind::Reserved, 0, 0, "")) }
extern "sysv64" fn unmap(at: u64, size: u64) -> i32 { number(mem().unmap(at, size)) }
extern "sysv64" fn protect(at: u64, size: u64, p: i32) -> i32 { number(mem().protect(at, size, p)) }
extern "sysv64" fn protection(at: u64, from: *mut u64, to: *mut u64, p: *mut i32) -> i32 {
    let Some((a, b, how)) = mem().protection(at) else { return sce(13) };
    unsafe { if !from.is_null() { *from = a } if !to.is_null() { *to = b } if !p.is_null() { *p = how } }
    0
}
#[repr(C)]
struct AreaInfo { from: u64, to: u64, offset: u64, protect: i32, memory_type: i32, bits: u8, name: [u8; 32] }
extern "sysv64" fn area_info(at: u64, flags: i32, out: *mut AreaInfo, size: u64) -> i32 {
    if size < std::mem::size_of::<AreaInfo>() as u64 { return sce(EINVAL); }
    let m = mem();
    let Some((s, x)) = m.at(at).or_else(|| if flags & 1 != 0 { m.areas.range(at..).next().map(|(s, x)| (*s, x)) } else { None }) else { return sce(13) };
    let bits = match x.kind { Kind::Flexible => 1 | 16, Kind::Direct => 2 | 16, Kind::Reserved => 0 };
    let mut name = [0; 32];
    for (to, b) in name[..31].iter_mut().zip(x.name.bytes()) { *to = b; }
    unsafe { *out = AreaInfo { from: s, to: s + x.size, offset: if x.kind == Kind::Direct { x.offset } else { 0 }, protect: x.protect, memory_type: x.memory_type, bits, name } };
    0
}
/// Several of the above in one call; it says how many went well.
#[repr(C)]
struct Step { at: u64, offset: u64, size: u64, protect: u8, memory_type: u8, _room: u16, what: i32 }
extern "sysv64" fn steps(list: *const Step, n: i32, done: *mut i32) -> i32 {
    let mut m = mem();
    let mut result = 0;
    let mut i = 0;
    while i < n {
        let s = unsafe { &*list.add(i as usize) };
        let r = match s.what {
            0 => m.map(s.at, s.size, 0, arena::FIXED, Kind::Direct, s.offset, s.protect as i32, "").map(|_| ()),
            1 => m.unmap(s.at, s.size),
            2 => m.protect(s.at, s.size, s.protect as i32),
            3 => m.map(s.at, s.size, 0, arena::FIXED, Kind::Flexible, 0, s.protect as i32, "").map(|_| ()),
            _ => { note("a step on several memory areas that is not written yet"); Err(EINVAL) }
        };
        if r.is_err() { result = number(r); break; }
        i += 1;
    }
    if !done.is_null() { unsafe { *done = i } }
    result
}

// ---- the same function under the kernel's own name gives its errors in the kernel's way

macro_rules! kernel { ($($new:ident = $($old:ident)::+ ($($a:ident: $t:ty),*);)*) => { $(extern "sysv64" fn $new($($a: $t),*) -> i32 { sce($($old)::+($($a),*)) })* } }
kernel! {
    k_attr_init = attr_init(at: *mut *mut Attr);
    k_attr_kind = attr_kind(at: *mut *mut Attr, kind: i32);
    k_attr_destroy = attr_destroy(at: *mut *mut Attr);
    k_lock_init = lock_init(at: *mut *mut Lock, attr: *const *const Attr);
    k_lock_destroy = lock_destroy(at: *mut *mut Lock);
    k_lock_take = lock_take(at: *mut *mut Lock);
    k_lock_try = lock_try(at: *mut *mut Lock);
    k_lock_take_us = lock_take_us(at: *mut *mut Lock, us: u32);
    k_shared_read_us = t::shared_read_us(at: *mut *mut t::Shared, us: u32);
    k_shared_write_us = t::shared_write_us(at: *mut *mut t::Shared, us: u32);
    k_lock_give = lock_give(at: *mut *mut Lock);
    k_create = t::create_named(out: *mut *const t::Thread, attr: *const *const t::Attr, f: extern "sysv64" fn(u64) -> u64, with: u64, name: *const u8);
    k_join = t::join(th: *const t::Thread, out: *mut u64);
    k_detach = t::detach(th: *const t::Thread);
    k_rename = t::rename(th: *const t::Thread, name: *const u8);
    k_get_priority = t::get_priority(th: *const t::Thread, out: *mut i32);
    k_set_priority = t::set_priority(th: *const t::Thread, p: i32);
    k_get_cores = t::get_cores(th: *const t::Thread, out: *mut u64);
    k_set_cores = t::set_cores(th: *const t::Thread, c: u64);
    k_tattr_init = t::attr_init(at: *mut *mut t::Attr);
    k_tattr_destroy = t::attr_destroy(at: *mut *mut t::Attr);
    k_tattr_of = t::attr_of(th: *const t::Thread, at: *mut *mut t::Attr);
    k_tattr_stack = t::attr_stack(at: *mut *mut t::Attr, n: u64);
    k_tattr_detached = t::attr_detached(at: *mut *mut t::Attr, n: i32);
    k_tattr_cores = t::attr_cores(at: *mut *mut t::Attr, n: u64);
    k_tattr_get_cores = t::attr_get_cores(at: *const *const t::Attr, out: *mut u64);
    k_tattr_priority = t::attr_priority(at: *mut *mut t::Attr, n: *const i32);
    k_tattr_policy = t::attr_policy(at: *mut *mut t::Attr, n: i32);
    k_tattr_inherit = t::attr_inherit(at: *mut *mut t::Attr, n: i32);
    k_key_create = t::key_create(out: *mut u32, end: u64);
    k_key_delete = t::key_delete(key: u32);
    k_key_set = t::key_set(key: u32, value: u64);
    k_once = t::once(at: *mut i32, f: extern "sysv64" fn());
    k_sign_init = t::sign_init(at: *mut *mut t::Sign, attr: u64);
    k_sign_destroy = t::sign_destroy(at: *mut *mut t::Sign);
    k_sign_give = t::sign_give(at: *mut *mut t::Sign);
    k_sign_wait = t::sign_wait(at: *mut *mut t::Sign, l: *mut *mut Lock);
    k_sign_wait_us = t::sign_wait_us(at: *mut *mut t::Sign, l: *mut *mut Lock, us: u32);
    k_shared_init = t::shared_init(at: *mut *mut t::Shared, a: u64, n: u64);
    k_shared_destroy = t::shared_destroy(at: *mut *mut t::Shared);
    k_shared_read = t::shared_read(at: *mut *mut t::Shared);
    k_shared_write = t::shared_write(at: *mut *mut t::Shared);
    k_shared_try_read = t::shared_try_read(at: *mut *mut t::Shared);
    k_shared_try_write = t::shared_try_write(at: *mut *mut t::Shared);
    k_shared_give = t::shared_give(at: *mut *mut t::Shared);
    k_count_create = t::count_create(out: *mut *const t::Count, name: u64, attr: u32, first: i32, most: i32, more: u64);
    k_count_delete = t::count_delete(c: *const t::Count);
    k_count_give = t::count_give(c: *const t::Count, n: i32);
    k_count_poll = t::count_poll(c: *const t::Count, n: i32);
    k_count_wait = t::count_wait(c: *const t::Count, n: i32, us: *mut u32);
}

/// name -> address
pub fn all() -> HashMap<&'static str, u64> {
    static GUARD: u64 = 0x5bd1_e995_9e37_7900;
    static NAME: &std::ffi::CStr = c"eboot.bin";
    static NAME_AT: OnceLock<u64> = OnceLock::new();
    macro_rules! list { ($($n:ident $f:expr,)*) => { vec![$((stringify!($n), $f as *const () as u64)),*] } }
    let mut out: HashMap<_, _> = list![
        sceKernelGetProcParam proc_param, __error error_place, __tls_get_addr tls_get_addr, __stack_chk_fail stack_broken,
        _sceKernelRtldSetApplicationHeapAPI keep_heap, _sceKernelSetThreadDtors keep_thread_end, _sceKernelSetThreadAtexitCount keep_exit_count, _sceKernelSetThreadAtexitReport keep_exit_report,
        sceSysmoduleLoadModule module_load, sceSysmoduleUnloadModule module_unload, sceSysmoduleIsLoaded module_unload,
        sceAppContentInitialize content_start, sceAppContentAppParamGetInt content_number,
        sceUserServiceInitialize user_start, sceUserServiceGetInitialUser user_first, sceUserServiceGetLoginUserIdList user_list, sceUserServiceGetUserName user_name, sceUserServiceGetEvent user_event,
        sceSystemServiceParamGetInt setting, sceSystemServiceHideSplashScreen done,
        _sigprocmask signal_mask, sigprocmask signal_mask,
        sceHttpCreateEpoll web_waiter, sceHttpDestroyEpoll offline, sceHttpSetEpoll offline, sceHttpUnsetEpoll offline, sceHttpWaitRequest web_wait,
        sceNpGetState np_state,
        sceHttpCreateTemplate web_thing, sceHttpDeleteTemplate offline, sceHttpSetResolveTimeOut offline, sceHttpSetConnectTimeOut offline, sceHttpSetSendTimeOut offline,
        sceHttpSetRecvTimeOut offline, sceHttpSetResolveRetry offline, sceHttpSetNonblock offline, sceHttpSetAutoRedirect offline, sceHttpSetAuthEnabled offline, sceHttpSetCookieEnabled offline,
        sceHttpsSetSslCallback offline, sceHttpsDisableOption offline, sceHttpsEnableOption offline, sceHttpAddRequestHeader offline,
        sceNpSetContentRestriction offline, sceNpSetNpTitleId offline, sceNpRegisterStateCallback offline, sceNpRegisterPlusEventCallback offline, sceNpRegisterGamePresenceCallback offline,
        sceNpRegisterNpReachabilityStateCallback offline, sceNpCheckCallback offline, sceNetCtlCheckCallback offline,
        sceCommonDialogInitialize empty_service, sceMsgDialogInitialize empty_service, sceSaveDataDialogInitialize empty_service, sceNpProfileDialogInitialize empty_service, sceNpCommerceDialogInitialize empty_service,
        sceNetInit empty_service, sceNetCtlInit empty_service,
        sceNetPoolCreate empty_number, sceSslInit empty_number, sceHttpInit empty_number, sceAudioOutInit empty_service, sceMouseInit empty_service,
        sceKernelGetProcessTime process_time, sceKernelGetProcessTimeCounter process_counter, sceKernelGetProcessTimeCounterFrequency counter_frequency, sceKernelUsleep usleep,
        pthread_mutexattr_init attr_init, pthread_mutexattr_settype attr_kind, pthread_mutexattr_destroy attr_destroy,
        pthread_mutex_init lock_init, pthread_mutex_destroy lock_destroy, pthread_mutex_lock lock_take, pthread_mutex_trylock lock_try, pthread_mutex_unlock lock_give,
        scePthreadMutexattrInit k_attr_init, scePthreadMutexattrSettype k_attr_kind, scePthreadMutexattrDestroy k_attr_destroy,
        scePthreadMutexInit k_lock_init, scePthreadMutexDestroy k_lock_destroy, scePthreadMutexLock k_lock_take, scePthreadMutexTrylock k_lock_try, scePthreadMutexUnlock k_lock_give,
        pthread_create t::create, pthread_create_name_np t::create_named, pthread_join t::join, pthread_detach t::detach, pthread_exit t::exit, scePthreadExit t::exit, pthread_self t::this, scePthreadSelf t::this,
        pthread_equal t::equal, scePthreadEqual t::equal, scePthreadYield t::give_way, pthread_yield t::give_way, sched_yield t::give_way_int, pthread_once t::once,
        pthread_attr_init t::attr_init, pthread_attr_destroy t::attr_destroy, pthread_attr_setstacksize t::attr_stack, pthread_attr_setdetachstate t::attr_detached, pthread_attr_setschedparam t::attr_priority,
        pthread_key_create t::key_create, pthread_key_delete t::key_delete, pthread_getspecific t::key_get, scePthreadGetspecific t::key_get, pthread_setspecific t::key_set,
        pthread_cond_init t::sign_init, pthread_cond_destroy t::sign_destroy, pthread_cond_signal t::sign_give, pthread_cond_broadcast t::sign_give, pthread_cond_wait t::sign_wait, pthread_cond_timedwait t::sign_wait_till,
        clock_gettime clock_get, sceKernelClockGettime k_clock_get, gettimeofday time_of_day, sceKernelGettimeofday time_of_day, sceKernelGettimezone time_zone, sceKernelReadTsc ticks, sleep sleep, usleep usleep,
        _write write, write write, sceKernelWrite k_write, getpagesize page_size, getpid process_id,
        scePthreadCreate k_create, scePthreadJoin k_join, scePthreadDetach k_detach, scePthreadRename k_rename, scePthreadGetprio k_get_priority, scePthreadSetprio k_set_priority, scePthreadGetaffinity k_get_cores, scePthreadSetaffinity k_set_cores, scePthreadAttrInit k_tattr_init, scePthreadAttrDestroy k_tattr_destroy, scePthreadAttrGet k_tattr_of, scePthreadAttrSetstacksize k_tattr_stack, scePthreadAttrSetdetachstate k_tattr_detached, scePthreadAttrSetaffinity k_tattr_cores, scePthreadAttrGetaffinity k_tattr_get_cores, scePthreadAttrSetschedparam k_tattr_priority, scePthreadAttrSetschedpolicy k_tattr_policy, scePthreadAttrSetinheritsched k_tattr_inherit, scePthreadKeyCreate k_key_create, scePthreadKeyDelete k_key_delete, scePthreadSetspecific k_key_set, scePthreadOnce k_once, scePthreadCondInit k_sign_init, scePthreadCondDestroy k_sign_destroy, scePthreadCondSignal k_sign_give, scePthreadCondBroadcast k_sign_give, scePthreadCondWait k_sign_wait, scePthreadCondTimedwait k_sign_wait_us, scePthreadRwlockInit k_shared_init, scePthreadRwlockDestroy k_shared_destroy, scePthreadRwlockRdlock k_shared_read, scePthreadRwlockWrlock k_shared_write, scePthreadRwlockTryrdlock k_shared_try_read, scePthreadRwlockTrywrlock k_shared_try_write, scePthreadRwlockUnlock k_shared_give, sceKernelCreateSema k_count_create, sceKernelDeleteSema k_count_delete, sceKernelSignalSema k_count_give, sceKernelPollSema k_count_poll, sceKernelWaitSema k_count_wait,
        sceAjmInitialize ajm::initialize, sceAjmFinalize ajm::finalize, sceAjmModuleRegister ajm::module, sceAjmModuleUnregister ajm::module_end, sceAjmInstanceCreate ajm::create, sceAjmInstanceDestroy ajm::destroy,
        sceAjmBatchJobControlBufferRa ajm::control, sceAjmBatchJobRunBufferRa ajm::run, sceAjmBatchStartBuffer ajm::batch_start, sceAjmBatchWait ajm::batch_wait, sceAjmBatchCancel ajm::batch_cancel, sceAjmBatchErrorDump ajm::error_dump,
        sceAudioOutOpen audio::open, sceAudioOutOutput audio::output, sceAudioOutSetVolume audio::volume, sceAudioOutClose audio::close, sceAudioOutGetPortState audio::state,
        sceKernelCreateEqueue e::create, sceKernelDeleteEqueue e::delete, sceKernelWaitEqueue e::wait, sceGnmAddEqEvent e::graphics_add, sceGnmDeleteEqEvent e::graphics_remove, sceGnmGetEqEventType e::event_type,
        sceVideoOutOpen v::open, sceVideoOutClose v::close, sceVideoOutSetFlipRate v::rate, sceVideoOutAddFlipEvent v::add_event, sceVideoOutSetBufferAttribute v::form, sceVideoOutRegisterBuffers v::register,
        sceVideoOutSubmitFlip v::submit, sceVideoOutGetFlipStatus v::status,
        sceGnmDrawInitDefaultHardwareState200 gnm::draw_start, sceGnmDispatchInitDefaultHardwareState gnm::dispatch_start, sceGnmSetPsShader gnm::ps, sceGnmUpdatePsShader gnm::ps, sceGnmSetVsShader gnm::vs, sceGnmUpdateVsShader gnm::vs,
        sceGnmSetEsShader gnm::es, sceGnmSetHsShader gnm::hs, sceGnmUpdateHsShader gnm::hs, sceGnmSetLsShader gnm::ls, sceGnmSetCsShader gnm::cs, sceGnmSetGsShader gnm::gs, sceGnmUpdateGsShader gnm::gs,
        sceGnmInsertSetMarker gnm::mark, sceGnmInsertPushMarker gnm::mark, sceGnmInsertSetColorMarker gnm::mark_color, sceGnmInsertPushColorMarker gnm::mark_color, sceGnmInsertPopMarker gnm::mark_end, sceGnmInsertWaitFlipDone gnm::wait_picture,
        sceGnmSubmitCommandBuffers gpu::submit, sceGnmSubmitAndFlipCommandBuffers gpu::submit_and_flip, sceGnmSubmitDone gpu::frame_over, sceGnmValidateCommandBuffers gpu::no, sceGnmAreSubmitsAllowed gpu::allowed, sceGnmIsUserPaEnabled gpu::no, sceGnmFlushGarlic gpu::nothing,
        sceGnmGetTheTessellationFactorRingBufferBaseAddress gpu::edges_place, sceGnmMapComputeQueue gpu::ring, sceGnmMapComputeQueueWithPriority gpu::ring_priority, sceGnmUnmapComputeQueue gpu::ring_end, sceGnmDingDong gpu::ding,
        sceKernelMapFlexibleMemory map_flexible, sceKernelMapNamedFlexibleMemory map_flexible_named, sceKernelMunmap unmap, sceKernelReleaseFlexibleMemory unmap,
        sceKernelGetDirectMemorySize direct_size, sceKernelAllocateDirectMemory direct_take, sceKernelReleaseDirectMemory direct_give, sceKernelGetDirectMemoryType direct_type,
        sceKernelMapDirectMemory map_direct, sceKernelMapNamedDirectMemory map_direct_named, sceKernelReserveVirtualRange reserve, sceKernelMprotect protect,
        sceKernelQueryMemoryProtection protection, sceKernelVirtualQuery area_info, sceKernelBatchMap steps,
        sceKernelOpen f::k_open, sceKernelClose f::k_close, sceKernelRead f::k_read, _read f::p_read, read f::p_read, sceKernelPread f::k_pread, sceKernelLseek f::k_seek, lseek f::p_seek,
        sceKernelStat f::k_stat, stat f::p_stat, sceKernelFstat f::k_fstat, fstat f::p_fstat, sceKernelGetdirentries f::k_entries,
        sceKernelMkdir f::k_mkdir, mkdir f::p_mkdir, sceKernelRmdir f::k_rmdir, rmdir f::p_rmdir, sceKernelUnlink f::k_unlink, sceKernelRename f::k_rename, rename f::p_rename,
        sceKernelTruncate f::k_cut_path, sceKernelFtruncate f::k_cut, sceKernelPwrite f::k_pwrite, sceKernelFsync f::k_sync,
        scePthreadMutexTimedlock k_lock_take_us, scePthreadRwlockTimedrdlock k_shared_read_us, scePthreadRwlockTimedwrlock k_shared_write_us, nanosleep nanosleep, sceKernelMlock done, scePthreadMutexattrSetprotocol done, _exit leave,
        sceKernelDebugRaiseException raised, sceKernelDebugRaiseExceptionOnReleaseMode raised,
    ].into_iter().collect();
    crate::services::list(&mut out);
    crate::saves::list(&mut out);
    crate::pad::list(&mut out);
    // data, not functions
    out.insert("__stack_chk_guard", &GUARD as *const u64 as u64);
    out.insert("__progname", NAME_AT.get_or_init(|| NAME.as_ptr() as u64) as *const u64 as u64);
    out
}
