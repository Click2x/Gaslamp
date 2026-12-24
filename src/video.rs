// SPDX-License-Identifier: GPL-3.0-or-later
//! The way to the screen: the title registers its pictures and says which one to show next. A clock ticks 60 times a second,
//! as the television would; at a tick the next picture takes its place.
use crate::{events::{Queue, VIDEO}, threads::text};
use std::{collections::VecDeque, sync::{Condvar, Mutex}, time::{Duration, Instant}};

const BAD_VALUE: i32 = 0x8029_0001u32 as i32;
const BAD_PLACE: i32 = 0x8029_0002u32 as i32;
const FULL: i32 = 0x8029_0012u32 as i32;
const BAD_INDEX: i32 = 0x8029_000au32 as i32;
const BAD_HANDLE: i32 = 0x8029_000bu32 as i32;
const HANDLE: i32 = 1;

/// How the pictures lie in memory, as the title says it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Form { pub format: u32, pub tiled: u32, pub shape: u32, pub width: u32, pub height: u32, pub pitch: u32, pub option: u32, pub room: [u32; 3] }
#[derive(Clone, Copy, Debug)]
pub struct Picture { pub at: u64, pub form: Form }

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Status { count: u64, time: u64, tsc: u64, arg: i64, asked: u64, room: u64, in_graphics: i32, waiting: i32, now: i32, more: u32 }
struct State { open: bool, every: u32, pictures: [Option<Picture>; 16], next: VecDeque<(i32, i64, u64)>, status: Status, tell: Vec<&'static Queue> }
static STATE: Mutex<State> = Mutex::new(State { open: false, every: 1, pictures: [None; 16], next: VecDeque::new(), tell: vec![],
    status: Status { count: 0, time: 0, tsc: 0, arg: -1, asked: 0, room: 0, in_graphics: 0, waiting: 0, now: -1, more: 0 } });
static SHOWN: Condvar = Condvar::new();

fn now() -> u64 { crate::ours::passed().as_micros() as u64 }
fn tsc() -> u64 { unsafe { std::arch::x86_64::_rdtsc() } }

/// The screen's clock. It never gives up its beat: a late tick does not move the ones after it.
fn clock() {
    let mut at = Instant::now();
    let mut n = 0u32;
    loop {
        n += 1;
        let k = crate::ours::speed();
        at += Duration::from_nanos(1_001_000_000 / 60 / k as u64);
        std::thread::sleep(at.saturating_duration_since(Instant::now()));
        let mut s = STATE.lock().unwrap();
        if n % s.every != 0 { continue; }
        let Some((i, arg, asked)) = s.next.pop_front() else { continue };
        s.status = Status { count: s.status.count + 1, time: now(), tsc: tsc(), arg, asked, waiting: s.next.len() as i32, now: i, ..s.status };
        let data = (arg << 16) | ((s.status.count as i64 & 15) << 12) | (now() as i64 & 0xfff);
        let (tell, picture) = (s.tell.clone(), usize::try_from(i).ok().and_then(|i| s.pictures[i]));
        drop(s);
        if let Some(p) = picture { crate::gpu::show(p); }
        for q in tell { q.tell(6, VIDEO, data); }
        SHOWN.notify_all();
    }
}

pub extern "sysv64" fn open(_user: i32, _kind: i32, _index: i32, _with: u64) -> i32 {
    let mut s = STATE.lock().unwrap();
    if s.open { return 0x8029_0009u32 as i32; }
    s.open = true;
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| { std::thread::spawn(clock); });
    HANDLE
}
pub extern "sysv64" fn close(h: i32) -> i32 { if h != HANDLE { return BAD_HANDLE; } let mut s = STATE.lock().unwrap(); s.open = false; s.pictures = [None; 16]; s.tell.clear(); 0 }
/// 0: each tick, 1: each second one, 2: each third one.
pub extern "sysv64" fn rate(h: i32, r: i32) -> i32 { if h != HANDLE { return BAD_HANDLE; } if !(0..3).contains(&r) { return BAD_VALUE; } STATE.lock().unwrap().every = r as u32 + 1; 0 }
pub extern "sysv64" fn add_event(q: *const Queue, h: i32, with: u64) -> i32 {
    if h != HANDLE { return BAD_HANDLE; }
    if q.is_null() { return 0x8029_000cu32 as i32; }
    let q: &'static Queue = unsafe { &*q };
    q.add(6, VIDEO, with);
    STATE.lock().unwrap().tell.push(q);
    0
}
pub extern "sysv64" fn form(out: *mut Form, format: u32, tiled: u32, shape: u32, width: u32, height: u32, pitch: u32) { unsafe { *out = Form { format, tiled, shape, width, height, pitch, ..Default::default() } } }
pub extern "sysv64" fn register(h: i32, first: i32, at: *const u64, n: i32, form: *const Form) -> i32 {
    if h != HANDLE { return BAD_HANDLE; }
    if at.is_null() || form.is_null() { return BAD_PLACE; }
    if first < 0 || n < 1 || first + n > 16 { return BAD_VALUE; }
    let form = unsafe { *form };
    println!("      {n} pictures for the screen from number {first}: {form:x?}");
    let mut s = STATE.lock().unwrap();
    for i in 0..n { s.pictures[(first + i) as usize] = Some(Picture { at: unsafe { *at.add(i as usize) }, form }); }
    first
}
pub fn flip(h: i32, index: i32, arg: i64) -> i32 {
    if h != HANDLE { return BAD_HANDLE; }
    let mut s = STATE.lock().unwrap();
    if index != -1 && !usize::try_from(index).is_ok_and(|i| s.pictures.get(i).is_some_and(Option::is_some)) { return BAD_INDEX; }
    if s.next.len() >= 16 { return FULL; }
    s.next.push_back((index, arg, tsc()));
    s.status.waiting = s.next.len() as i32;
    0
}
pub extern "sysv64" fn submit(h: i32, index: i32, _mode: u32, arg: i64) -> i32 { flip(h, index, arg) }
pub extern "sysv64" fn status(h: i32, out: *mut u8) -> i32 {
    if h != HANDLE { return BAD_HANDLE; }
    let s = STATE.lock().unwrap().status;
    unsafe { (out as *mut Status).write(s) };
    0
}
/// For the graphics processor: comes back when a picture is neither on the screen nor waiting for it.
pub fn wait_free(index: i32) {
    let mut s = STATE.lock().unwrap();
    let end = Instant::now() + Duration::from_secs(2);
    while s.next.iter().any(|x| x.0 == index) || s.status.now == index {
        if s.next.is_empty() && s.status.now == index || Instant::now() > end { break; } // nothing else comes: waiting would never end
        s = SHOWN.wait_timeout(s, Duration::from_millis(50)).unwrap().0;
    }
}
/// How many pictures were shown.
pub fn shown() -> u64 { STATE.lock().unwrap().status.count }
pub fn pictures() -> [Option<Picture>; 16] { STATE.lock().unwrap().pictures }
#[allow(dead_code)] pub fn name(at: *const u8) -> String { text(at) }
