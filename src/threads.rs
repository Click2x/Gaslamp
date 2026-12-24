// SPDX-License-Identifier: GPL-3.0-or-later
//! Threads of the title and how they wait for each other. Plain functions give an error number; `ours` also lists them under
//! the kernel's names, where errors look different.
use crate::ours::{again, give_all, made, note, world, Lock, EBUSY, EINVAL, EPERM};
use std::{cell::{Cell, RefCell}, sync::{Condvar, Mutex}, time::{Duration, Instant, SystemTime}};

pub const ETIMEDOUT: i32 = 60;
const ESRCH: i32 = 3;
const EAGAIN: i32 = 35;

#[link(name = "kernel32")]
#[allow(improper_ctypes)] // only our own two sides see it
extern "system" {
    fn CreateThread(safety: u64, stack: usize, f: extern "system" fn(*mut Begin) -> u32, with: *mut Begin, flags: u32, id: *mut u32) -> u64;
    fn CloseHandle(h: u64) -> i32;
    fn ExitThread(code: u32) -> !;
    fn SuspendThread(h: u64) -> u32;
    fn ResumeThread(h: u64) -> u32;
    fn GetThreadContext(h: u64, c: *mut Context) -> i32;
}

/// What Windows tells about a stopped thread; we ask for its place and its stack only.
#[repr(C, align(16))]
struct Context([u64; 154]);

/// Every thread of the title, for the report at the end of a run: itself, its handle, the upper end of its stack.
static ALL: Mutex<Vec<(&'static Thread, u64, u64)>> = Mutex::new(vec![]);

/// Where each thread that still runs stands: its name, and its stack from the newest entry on. Stops each for a moment.
pub fn stacks() -> Vec<(String, Vec<u64>)> {
    let all = ALL.lock().unwrap().clone();
    let mut out = vec![];
    for (t, h, top) in all {
        if t.state.try_lock().is_ok_and(|s| s.0) { continue; }
        let mut copy: Vec<u64> = Vec::with_capacity(4096);
        let t_size = t.stack;
        let mut c = Box::new(Context([0; 154]));
        c.0[6] = 0x10_0001; // place and stack pointer
        // between stop and go nothing here may take memory or a lock: the stopped thread may hold it
        unsafe {
            if SuspendThread(h) == u32::MAX { continue; }
            if GetThreadContext(h, &mut *c) != 0 {
                copy.push(c.0[31]);
                let mut at = c.0[19];
                let near = top.saturating_sub(at) <= t_size; // a stack of the title's own is not walked
                while near && at < top && copy.len() < 4096 { copy.push((at as *const u64).read()); at += 8; }
            }
            ResumeThread(h);
        }
        out.push((t.name.try_lock().map(|n| n.clone()).unwrap_or_default(), copy));
    }
    out
}

/// This thread's stack from a place on, 4096 entries at most.
pub fn rest_of_stack(from: u64) -> Vec<u64> {
    let top = CURRENT.get().and_then(|t| ALL.try_lock().ok()?.iter().find(|x| std::ptr::eq(x.0, t)).map(|x| x.2)).unwrap_or(0);
    if top.saturating_sub(from) > CURRENT.get().map_or(0, |t| t.stack) { return vec![]; }
    (from & !7..top).step_by(8).take(4096).map(|a| unsafe { (a as *const u64).read() }).collect()
}

#[derive(Clone)]
pub struct Attr { stack: u64, detached: bool, cores: u64, priority: i32, policy: i32, inherit: i32 }
impl Attr { fn new() -> Attr { Attr { stack: 0x10_0000, detached: false, cores: 0x7f, priority: 700, policy: 1, inherit: 4 } } }

pub struct Thread { stack: u64, state: Mutex<(bool, u64)>, over: Condvar, attr: Mutex<Attr>, name: Mutex<String> }
type Entry = extern "sysv64" fn(u64) -> u64;
#[repr(C)]
struct Begin { thread: &'static Thread, run: Box<dyn FnOnce() -> u64> }

thread_local! {
    static CURRENT: Cell<Option<&'static Thread>> = const { Cell::new(None) };
    static VALUES: RefCell<Vec<u64>> = const { RefCell::new(vec![]) };
}

/// The whole stack is there from the start: the title's code does not touch it page by page, as Windows expects.
/// `known` hears of the thread before it runs: the new one may ask for itself where its maker keeps it.
pub fn start(attr: Attr, name: String, run: Box<dyn FnOnce() -> u64>, known: impl FnOnce(&'static Thread)) -> Result<&'static Thread, i32> {
    let stack = attr.stack as usize + (256 << 10); // room for our own functions
    let thread: &'static Thread = crate::memory::keep_low(Thread { stack: stack as u64, state: Mutex::new((false, 0)), over: Condvar::new(), attr: Mutex::new(attr), name: Mutex::new(name) });
    // it waits until it is on the list, for it notes its stack there
    let h = unsafe { CreateThread(0, stack, begin, Box::into_raw(Box::new(Begin { thread, run })), 4, std::ptr::null_mut()) };
    if h == 0 { return Err(EAGAIN); }
    ALL.lock().unwrap().push((thread, h, 0));
    known(thread);
    unsafe { ResumeThread(h) };
    Ok(thread)
}
pub fn main_attr() -> Attr { Attr { stack: 8 << 20, ..Attr::new() } }
pub fn wait_for(t: &Thread) -> u64 {
    let mut s = t.state.lock().unwrap();
    while !s.0 { s = t.over.wait(s).unwrap(); }
    s.1
}

extern "system" fn begin(b: *mut Begin) -> u32 {
    let b = unsafe { Box::from_raw(b) };
    CURRENT.set(Some(b.thread));
    let here = &raw const b as u64 & !7;
    for x in ALL.lock().unwrap().iter_mut().filter(|x| std::ptr::eq(x.0, b.thread)) { x.2 = here; }
    crate::arena::arena(); // before anything else can take its place
    if let Err(e) = crate::thread::enter(&world().linked, world().slot) { println!("STOP  {e}"); std::process::exit(1); }
    let mode = 0x37fu16; // long numbers with all their digits, as on the console; Windows starts with fewer
    unsafe { std::arch::asm!("fldcw [{}]", in(reg) &mode, options(nostack, readonly)) };
    let result = (b.run)();
    finish(result)
}
fn finish(result: u64) -> ! {
    let ends = crate::ours::KEPT.lock().unwrap()[1];
    if ends != 0 { let f: extern "sysv64" fn() = unsafe { std::mem::transmute(ends) }; f(); }
    for _ in 0..4 { // a value's end function may set another value
        let left: Vec<(u64, u64)> = VALUES.with_borrow_mut(|v| v.iter_mut().zip(KEYS.lock().unwrap().iter()).filter(|(v, k)| **v != 0 && k.is_some_and(|f| f != 0)).map(|(v, k)| (std::mem::take(v), k.unwrap())).collect());
        if left.is_empty() { break; }
        for (v, f) in left { let f: extern "sysv64" fn(u64) = unsafe { std::mem::transmute(f) }; f(v); }
    }
    let t = CURRENT.get().unwrap();
    let mut all = ALL.lock().unwrap();
    if let Some(i) = all.iter().position(|x| std::ptr::eq(x.0, t)) { unsafe { CloseHandle(all.remove(i).1) }; }
    drop(all);
    *t.state.lock().unwrap() = (true, result);
    t.over.notify_all();
    unsafe { ExitThread(0) }
}
/// Whether the calling thread is one of the title's.
pub fn my_name() -> String { CURRENT.try_with(|c| c.get().and_then(|t| t.name.try_lock().ok().map(|n| n.clone()))).ok().flatten().unwrap_or_default() }
pub fn known() -> bool { CURRENT.try_with(|c| c.get().is_some()).unwrap_or(false) }
fn current() -> &'static Thread { CURRENT.get().expect("a thread that is none of the title's") }

pub fn text(at: *const u8) -> String { if at.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(at as *const i8) }.to_string_lossy().into_owned() } }

pub extern "sysv64" fn create_named(out: *mut *const Thread, attr: *const *const Attr, f: Entry, with: u64, name: *const u8) -> i32 {
    let mut attr = unsafe { if attr.is_null() || (*attr).is_null() { Attr::new() } else { (**attr).clone() } };
    if attr.inherit == 4 { attr.priority = current().attr.lock().unwrap().priority; }
    start(attr, text(name), Box::new(move || f(with)), |t| unsafe { *out = t }).err().unwrap_or(0)
}
pub extern "sysv64" fn create(out: *mut *const Thread, attr: *const *const Attr, f: Entry, with: u64) -> i32 { create_named(out, attr, f, with, std::ptr::null()) }
pub extern "sysv64" fn exit(result: u64) -> ! { finish(result) }
pub extern "sysv64" fn join(t: *const Thread, out: *mut u64) -> i32 {
    if t.is_null() { return ESRCH; }
    let r = wait_for(unsafe { &*t });
    if !out.is_null() { unsafe { *out = r } }
    0
}
pub extern "sysv64" fn detach(t: *const Thread) -> i32 { if t.is_null() { return ESRCH; } unsafe { (*t).attr.lock().unwrap().detached = true }; 0 }
pub extern "sysv64" fn this() -> *const Thread { current() }
pub extern "sysv64" fn equal(a: u64, b: u64) -> i32 { (a == b) as i32 }
pub extern "sysv64" fn give_way() { std::thread::yield_now() }
pub extern "sysv64" fn give_way_int() -> i32 { std::thread::yield_now(); 0 }
pub extern "sysv64" fn rename(t: *const Thread, name: *const u8) -> i32 { if t.is_null() { return ESRCH; } unsafe { *(*t).name.lock().unwrap() = text(name) }; 0 }
pub extern "sysv64" fn get_priority(t: *const Thread, out: *mut i32) -> i32 { if t.is_null() { return ESRCH; } unsafe { *out = (*t).attr.lock().unwrap().priority }; 0 }
pub extern "sysv64" fn set_priority(t: *const Thread, p: i32) -> i32 { if t.is_null() { return ESRCH; } note("thread priorities are kept but not used"); unsafe { (*t).attr.lock().unwrap().priority = p }; 0 }
pub extern "sysv64" fn get_cores(t: *const Thread, out: *mut u64) -> i32 { if t.is_null() { return ESRCH; } unsafe { *out = (*t).attr.lock().unwrap().cores }; 0 }
pub extern "sysv64" fn set_cores(t: *const Thread, cores: u64) -> i32 { if t.is_null() { return ESRCH; } note("the choice of processor cores is kept but not used"); unsafe { (*t).attr.lock().unwrap().cores = cores }; 0 }

// ---- what a thread shall be like

pub extern "sysv64" fn attr_init(at: *mut *mut Attr) -> i32 { unsafe { *at = Box::into_raw(Box::new(Attr::new())) }; 0 }
pub extern "sysv64" fn attr_destroy(at: *mut *mut Attr) -> i32 { unsafe { if (*at).is_null() { return EINVAL; } drop(Box::from_raw(*at)); *at = std::ptr::null_mut() }; 0 }
pub extern "sysv64" fn attr_of(t: *const Thread, at: *mut *mut Attr) -> i32 { if t.is_null() { return ESRCH; } unsafe { **at = (*t).attr.lock().unwrap().clone() }; 0 }
pub extern "sysv64" fn attr_stack(at: *mut *mut Attr, n: u64) -> i32 { if !(0x4000..=1 << 30).contains(&n) { return EINVAL; } unsafe { (**at).stack = n }; 0 }
pub extern "sysv64" fn attr_detached(at: *mut *mut Attr, n: i32) -> i32 { unsafe { (**at).detached = n == 1 }; 0 }
pub extern "sysv64" fn attr_cores(at: *mut *mut Attr, n: u64) -> i32 { unsafe { (**at).cores = n }; 0 }
pub extern "sysv64" fn attr_get_cores(at: *const *const Attr, out: *mut u64) -> i32 { unsafe { *out = (**at).cores }; 0 }
pub extern "sysv64" fn attr_priority(at: *mut *mut Attr, n: *const i32) -> i32 { unsafe { (**at).priority = *n }; 0 }
pub extern "sysv64" fn attr_policy(at: *mut *mut Attr, n: i32) -> i32 { unsafe { (**at).policy = n }; 0 }
pub extern "sysv64" fn attr_inherit(at: *mut *mut Attr, n: i32) -> i32 { unsafe { (**at).inherit = n }; 0 }

// ---- one value for each thread under a key

static KEYS: Mutex<Vec<Option<u64>>> = Mutex::new(vec![]); // the function that ends a value, 0 for none
pub extern "sysv64" fn key_create(out: *mut u32, end: u64) -> i32 { let mut k = KEYS.lock().unwrap(); k.push(Some(end)); unsafe { *out = k.len() as u32 - 1 }; 0 }
pub extern "sysv64" fn key_delete(key: u32) -> i32 { match KEYS.lock().unwrap().get_mut(key as usize) { Some(k @ Some(_)) => { *k = None; 0 } _ => EINVAL } }
pub extern "sysv64" fn key_get(key: u32) -> u64 { VALUES.with_borrow(|v| v.get(key as usize).copied().unwrap_or(0)) }
pub extern "sysv64" fn key_set(key: u32, value: u64) -> i32 {
    if !matches!(KEYS.lock().unwrap().get(key as usize), Some(Some(_))) { return EINVAL; }
    VALUES.with_borrow_mut(|v| { if v.len() <= key as usize { v.resize(key as usize + 1, 0); } v[key as usize] = value; });
    0
}

pub extern "sysv64" fn once(at: *mut i32, f: extern "sysv64" fn()) -> i32 {
    static STATE: Mutex<()> = Mutex::new(());
    static OVER: Condvar = Condvar::new();
    let mut g = STATE.lock().unwrap();
    loop {
        match unsafe { at.read_volatile() } { 1 => return 0, 0 => break, _ => g = OVER.wait(g).unwrap() }
    }
    unsafe { at.write_volatile(2) };
    drop(g);
    f();
    let _g = STATE.lock().unwrap();
    unsafe { at.write_volatile(1) };
    OVER.notify_all();
    0
}

// ---- waiting for a sign. Every waiter wakes at each sign: allowed, and none is ever missed.

pub struct Sign { count: Mutex<u64>, wake: Condvar }
fn sign(at: *mut *mut Sign) -> &'static Sign { made(at, |_| Sign { count: Mutex::new(0), wake: Condvar::new() }) }
pub extern "sysv64" fn sign_init(at: *mut *mut Sign, _attr: u64) -> i32 { unsafe { *at = std::ptr::null_mut() }; sign(at); 0 }
pub extern "sysv64" fn sign_destroy(at: *mut *mut Sign) -> i32 { unsafe { *at = std::ptr::null_mut() }; 0 } // kept: somebody may still be leaving it
pub extern "sysv64" fn sign_give(at: *mut *mut Sign) -> i32 { let s = sign(at); *s.count.lock().unwrap() += 1; s.wake.notify_all(); 0 }
fn sign_until(at: *mut *mut Sign, lock: *mut *mut Lock, end: Option<Instant>) -> i32 {
    let s = sign(at);
    let mut n = s.count.lock().unwrap();
    let before = *n;
    let Some(times) = give_all(lock) else { return EPERM };
    let mut result = 0;
    while *n == before {
        match end {
            None => n = s.wake.wait(n).unwrap(),
            Some(end) => {
                let left = end.saturating_duration_since(Instant::now());
                if left.is_zero() { result = ETIMEDOUT; break; }
                n = s.wake.wait_timeout(n, left).unwrap().0;
            }
        }
    }
    drop(n);
    again(lock, times);
    result
}
pub extern "sysv64" fn sign_wait(at: *mut *mut Sign, lock: *mut *mut Lock) -> i32 { sign_until(at, lock, None) }
pub extern "sysv64" fn sign_wait_us(at: *mut *mut Sign, lock: *mut *mut Lock, us: u32) -> i32 { sign_until(at, lock, Some(Instant::now() + Duration::from_micros(us as u64))) }
#[repr(C)]
pub struct Time { pub seconds: i64, pub rest: i64 }
pub extern "sysv64" fn sign_wait_till(at: *mut *mut Sign, lock: *mut *mut Lock, till: *const Time) -> i32 {
    let till = unsafe { Duration::new((*till).seconds.max(0) as u64, (*till).rest.clamp(0, 999_999_999) as u32) };
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap();
    sign_until(at, lock, Some(Instant::now() + till.saturating_sub(now)))
}

// ---- many may read, one may write

pub struct Shared { state: Mutex<(u64, u32)>, free: Condvar } // the writer, the number of readers
fn shared(at: *mut *mut Shared) -> &'static Shared { made(at, |_| Shared { state: Mutex::new((0, 0)), free: Condvar::new() }) }
pub extern "sysv64" fn shared_init(at: *mut *mut Shared, _attr: u64, _name: u64) -> i32 { unsafe { *at = std::ptr::null_mut() }; shared(at); 0 }
pub extern "sysv64" fn shared_destroy(at: *mut *mut Shared) -> i32 { unsafe { *at = std::ptr::null_mut() }; 0 }
fn shared_take(at: *mut *mut Shared, write: bool, wait: bool) -> i32 {
    let l = shared(at);
    let mut s = l.state.lock().unwrap();
    while s.0 != 0 || write && s.1 > 0 {
        if s.0 == crate::ours::me() { return crate::ours::EDEADLK; }
        if !wait { return EBUSY; }
        s = l.free.wait(s).unwrap();
    }
    if write { s.0 = crate::ours::me() } else { s.1 += 1 }
    0
}
pub extern "sysv64" fn shared_read(at: *mut *mut Shared) -> i32 { shared_take(at, false, true) }
pub extern "sysv64" fn shared_write(at: *mut *mut Shared) -> i32 { shared_take(at, true, true) }
pub extern "sysv64" fn shared_try_read(at: *mut *mut Shared) -> i32 { shared_take(at, false, false) }
pub extern "sysv64" fn shared_try_write(at: *mut *mut Shared) -> i32 { shared_take(at, true, false) }
/// Tries again until the time is over; the title does this seldom.
pub fn within(us: u32, mut f: impl FnMut() -> i32) -> i32 {
    let end = Instant::now() + Duration::from_micros(us as u64);
    loop { match f() { EBUSY if Instant::now() < end => std::thread::sleep(Duration::from_micros(200)), EBUSY => return ETIMEDOUT, r => return r } }
}
pub extern "sysv64" fn shared_read_us(at: *mut *mut Shared, us: u32) -> i32 { within(us, || shared_take(at, false, false)) }
pub extern "sysv64" fn shared_write_us(at: *mut *mut Shared, us: u32) -> i32 { within(us, || shared_take(at, true, false)) }
pub extern "sysv64" fn shared_give(at: *mut *mut Shared) -> i32 {
    let l = shared(at);
    let mut s = l.state.lock().unwrap();
    if s.0 == crate::ours::me() { s.0 = 0 } else if s.1 > 0 { s.1 -= 1 } else { return EPERM; }
    l.free.notify_all();
    0
}

// ---- a count that is waited for

/// Below 0: it was deleted.
pub struct Count { now: Mutex<i32>, most: i32, more: Condvar }
pub extern "sysv64" fn count_create(out: *mut *const Count, _name: u64, _attr: u32, first: i32, most: i32, _more: u64) -> i32 {
    if first < 0 || most < 1 || first > most { return EINVAL; }
    unsafe { *out = crate::memory::keep_low(Count { now: Mutex::new(first), most, more: Condvar::new() }) };
    0
}
pub extern "sysv64" fn count_delete(c: *const Count) -> i32 { if c.is_null() { return ESRCH; } let c = unsafe { &*c }; *c.now.lock().unwrap() = -1; c.more.notify_all(); 0 }
pub extern "sysv64" fn count_give(c: *const Count, n: i32) -> i32 {
    let c = unsafe { &*c };
    let mut now = c.now.lock().unwrap();
    if *now < 0 { return ESRCH; }
    if n < 1 || *now + n > c.most { return EINVAL; }
    *now += n;
    c.more.notify_all();
    0
}
pub extern "sysv64" fn count_poll(c: *const Count, n: i32) -> i32 { let mut now = unsafe { &*c }.now.lock().unwrap(); if *now < n { EBUSY } else { *now -= n; 0 } }
pub extern "sysv64" fn count_wait(c: *const Count, n: i32, us: *mut u32) -> i32 {
    let c = unsafe { &*c };
    if n < 1 || n > c.most { return EINVAL; }
    let end = if us.is_null() { None } else { Some(Instant::now() + Duration::from_micros(unsafe { *us } as u64)) };
    let mut now = c.now.lock().unwrap();
    while *now < n {
        if *now < 0 { return 13; } // deleted while somebody waits
        match end {
            None => now = c.more.wait(now).unwrap(),
            Some(end) => {
                let left = end.saturating_duration_since(Instant::now());
                if left.is_zero() { unsafe { *us = 0 }; return ETIMEDOUT; }
                now = c.more.wait_timeout(now, left).unwrap().0;
            }
        }
    }
    *now -= n;
    if let Some(end) = end { unsafe { *us = end.saturating_duration_since(Instant::now()).as_micros() as u32 } }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_and_shared_locks() {
        let mut c = std::ptr::null();
        assert_eq!((count_create(&mut c, 0, 0, 1, 2, 0), count_poll(c, 1), count_poll(c, 1)), (0, 0, EBUSY));
        let mut us = 2000;
        assert_eq!((count_wait(c, 1, &mut us), us, count_give(c, 3), count_give(c, 2), count_wait(c, 2, std::ptr::null_mut())), (ETIMEDOUT, 0, EINVAL, 0, 0));
    }
    #[test]
    fn kept_values_have_short_addresses() {
        let all: Vec<&[u64; 100]> = (0..200).map(|i| crate::memory::keep_low([i; 100])).collect();
        assert!(all.iter().enumerate().all(|(i, v)| (*v as *const _ as u64) < 1 << 40 && v[0] == i as u64 && v[99] == i as u64));
    }
    #[test]
    fn once_is_once() {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        extern "sysv64" fn f() { std::thread::sleep(Duration::from_millis(5)); N.fetch_add(1, std::sync::atomic::Ordering::SeqCst); }
        let mut state = 0i32;
        let at = &mut state as *mut i32 as u64;
        std::thread::scope(|s| for _ in 0..4 { s.spawn(move || { once(at as *mut i32, f); assert_eq!(N.load(std::sync::atomic::Ordering::SeqCst), 1); }); });
    }
}
