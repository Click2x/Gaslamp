// SPDX-License-Identifier: GPL-3.0-or-later
//! Event queues: something happens (a picture is shown, the graphics processor is done) and a thread that waits is told.
use crate::{memory::keep_low, ours::{note, sce, EINVAL}, threads::ETIMEDOUT};
use std::{sync::{Condvar, Mutex}, time::{Duration, Instant}};

pub const VIDEO: i16 = -13;
pub const GRAPHICS: i16 = -14;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event { pub id: u64, pub kind: i16, pub flags: u16, pub count: u32, pub data: i64, pub with: u64 }
#[derive(Default)]
pub struct Queue { on: Mutex<Vec<(Event, bool)>>, news: Condvar }

pub extern "sysv64" fn create(out: *mut *const Queue, _name: *const u8) -> i32 { unsafe { *out = keep_low(Queue::default()) }; 0 }
pub extern "sysv64" fn delete(q: *const Queue) -> i32 { if q.is_null() { return sce(9); } unsafe { &*q }.on.lock().unwrap().clear(); 0 } // kept: a source may still tell it something
impl Queue {
    pub fn add(&self, id: u64, kind: i16, with: u64) {
        let mut on = self.on.lock().unwrap();
        on.retain(|(e, _)| (e.id, e.kind) != (id, kind));
        on.push((Event { id, kind, flags: 0x20, count: 0, data: 0, with }, false));
    }
    pub fn remove(&self, id: u64, kind: i16) { self.on.lock().unwrap().retain(|(e, _)| (e.id, e.kind) != (id, kind)); }
    /// Told again before anybody looked: one event, with the number of times.
    pub fn tell(&self, id: u64, kind: i16, data: i64) {
        for (e, new) in self.on.lock().unwrap().iter_mut().filter(|(e, _)| (e.id, e.kind) == (id, kind)) { e.count = if *new { e.count + 1 } else { 1 }; e.data = data; *new = true; }
        self.news.notify_all();
    }
    pub fn wait(&self, most: usize, until: Option<Instant>) -> Vec<Event> {
        let mut on = self.on.lock().unwrap();
        loop {
            let got: Vec<Event> = on.iter_mut().filter(|x| x.1).take(most).map(|x| { x.1 = false; x.0 }).collect();
            if !got.is_empty() { return got; }
            match until {
                None => on = self.news.wait(on).unwrap(),
                Some(t) => { let left = t.saturating_duration_since(Instant::now()); if left.is_zero() { return vec![]; } on = self.news.wait_timeout(on, left).unwrap().0; }
            }
        }
    }
}
pub extern "sysv64" fn wait(q: *const Queue, out: *mut Event, most: i32, n: *mut i32, us: *const u32) -> i32 {
    if q.is_null() { return sce(9); }
    if out.is_null() || most < 1 { return sce(EINVAL); }
    let until = if us.is_null() { None } else { Some(Instant::now() + Duration::from_micros(unsafe { *us } as u64)) };
    let got = unsafe { &*q }.wait(most as usize, until);
    for (i, e) in got.iter().enumerate() { unsafe { out.add(i).write(*e) } }
    if !n.is_null() { unsafe { *n = got.len() as i32 } }
    if got.is_empty() { sce(ETIMEDOUT) } else { 0 }
}

// ---- the graphics processor's news

static GRAPHICS_TO: Mutex<Vec<(&'static Queue, u64)>> = Mutex::new(vec![]);
pub extern "sysv64" fn graphics_add(q: *const Queue, id: u64, with: u64) -> i32 {
    if q.is_null() { return sce(9); }
    let q: &'static Queue = unsafe { &*q };
    q.add(id, GRAPHICS, with);
    GRAPHICS_TO.lock().unwrap().push((q, id));
    0
}
pub extern "sysv64" fn graphics_remove(q: *const Queue, id: u64) -> i32 {
    if q.is_null() { return sce(9); }
    unsafe { &*q }.remove(id, GRAPHICS);
    GRAPHICS_TO.lock().unwrap().retain(|(a, b)| !(std::ptr::eq(*a, q) && *b == id));
    0
}
pub fn graphics(id: u64) { for (q, i) in GRAPHICS_TO.lock().unwrap().iter() { if *i == id { q.tell(id, GRAPHICS, id as i64); } } }
pub extern "sysv64" fn event_type(e: *const Event) -> i32 { note("the kind of a graphics event is given as its number"); unsafe { (*e).id as i32 } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn events_are_counted_and_taken_once() {
        let mut q = std::ptr::null();
        create(&mut q, std::ptr::null());
        let (mut e, mut n, us) = ([Event { id: 9, kind: 9, flags: 9, count: 9, data: 9, with: 9 }; 2], 9, 2000);
        assert_eq!((size_of::<Event>(), q as u64 >> 40), (32, 0));
        unsafe { &*q }.add(7, VIDEO, 5);
        unsafe { &*q }.tell(8, VIDEO, 1);
        assert_eq!((wait(q, e.as_mut_ptr(), 2, &mut n, &us), n), (sce(ETIMEDOUT), 0));
        unsafe { &*q }.tell(7, VIDEO, 1); unsafe { &*q }.tell(7, VIDEO, 3);
        assert_eq!((wait(q, e.as_mut_ptr(), 2, &mut n, std::ptr::null()), n, e[0]), (0, 1, Event { id: 7, kind: VIDEO, flags: 0x20, count: 2, data: 3, with: 5 }));
        assert_eq!(wait(q, e.as_mut_ptr(), 2, &mut n, &us), sce(ETIMEDOUT));
    }
}
