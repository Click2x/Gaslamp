// SPDX-License-Identifier: GPL-3.0-or-later
//! The mouse (`mouse=1`): it turns the camera itself, not the stick that would turn it, so that it goes as far as the hand does. Its buttons are
//! those of the controller: left the quick blow, with Shift the strong one, right the gun, the wheel, either way, the next item (up on the arrows is no item: it turns health into bullets), the wheel pressed fixes on a
//! foe, the ones at the side the other form of the weapon and the touch pad. While a menu of the title is open the wheel goes up and down, left is yes and right is no.
use std::sync::{atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering::Relaxed}, Mutex};
use std::time::Instant;

#[repr(C)]
struct Device { page: u16, usage: u16, flags: u32, window: u64 }
#[repr(C)]
#[derive(Default)]
struct Raw { kind: u32, size: u32, device: u64, with: u64, flags: u16, room: u16, buttons: u16, wheel: u16, raw: u32, x: i32, y: i32, more: u32 }
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
#[link(name = "user32")]
extern "system" {
    fn RegisterRawInputDevices(d: *const Device, n: u32, size: u32) -> i32;
    fn GetRawInputData(h: u64, what: u32, to: *mut Raw, size: *mut u32, head: u32) -> u32;
    fn ClipCursor(r: *const Rect) -> i32;
    fn GetClientRect(w: u64, r: *mut Rect) -> i32;
    fn ClientToScreen(w: u64, p: *mut Rect) -> i32;
}

static MOVED: [AtomicI32; 2] = [AtomicI32::new(0), AtomicI32::new(0)];
/// Bit 0 to 4: left, right, middle and the two at the side.
static HELD: AtomicU32 = AtomicU32::new(0);
/// Those that went down while a menu was open, or the other way round: the click that closes a menu must not become a shot. They count for
/// nothing until they are let go.
static STALE: AtomicU32 = AtomicU32::new(0);
static IN_MENU: AtomicBool = AtomicBool::new(false);
/// Which way the wheel was last turned (1 up, 2 down), and until when that counts as a press.
static WHEEL: Mutex<(u32, Option<Instant>)> = Mutex::new((0, None));
/// The mouse belongs to the game: its arrow is not seen and stays inside.
static OURS: AtomicBool = AtomicBool::new(false);
pub fn ours() -> bool { OURS.load(Relaxed) }

/// Asks Windows for the bare movement, once the window is there.
pub fn begin(window: u64) { if unsafe { RegisterRawInputDevices(&Device { page: 1, usage: 2, flags: 0, window }, 1, size_of::<Device>() as u32) } == 0 { println!("NOTE  Windows does not give the mouse's movement"); } }
/// How the buttons stand after what the mouse told: one bit for each going down, the next for it going up.
fn after(held: u32, told: u16) -> u32 { (0..5).fold(held, |h, k| match told >> (2 * k) & 3 { 0 => h, 1 => h | 1 << k, 2 => h & !(1 << k), _ => h }) }
/// The window's message 0xff.
pub fn told(h: u64) {
    let (mut r, mut n) = (Raw::default(), size_of::<Raw>() as u32);
    if unsafe { GetRawInputData(h, 0x1000_0003, &mut r, &mut n, 24) } != size_of::<Raw>() as u32 || r.kind != 0 || !ours() { return; }
    if r.flags & 1 == 0 { MOVED[0].fetch_add(r.x, Relaxed); MOVED[1].fetch_add(r.y, Relaxed); }
    HELD.store(after(HELD.load(Relaxed), r.buttons), Relaxed);
    if r.buttons & 0x400 != 0 { *WHEEL.lock().unwrap() = (if (r.wheel as i16) > 0 { 1 } else { 2 }, Some(Instant::now())); }
}
/// Several times a second, and when something may have changed: takes the mouse or lets it go.
pub fn hold(window: u64, yes: bool) {
    if OURS.swap(yes, Relaxed) != yes { HELD.store(0, Relaxed); for m in &MOVED { m.store(0, Relaxed); } if !yes { unsafe { ClipCursor(std::ptr::null()) }; } }
    // it stands still in the middle, unseen, so that no press lands on the window's edge; its bare movement is told all the same
    if yes { let (mut r, mut p) = (Rect::default(), Rect::default()); unsafe { if GetClientRect(window, &mut r) != 0 {
        (p.left, p.top) = (r.right / 2, r.bottom / 2);
        if ClientToScreen(window, &mut p) != 0 { ClipCursor(&Rect { left: p.left, top: p.top, right: p.left + 1, bottom: p.top + 1 }); }
    } } }
}
/// As if it had gone so far, for runs that follow a plan.
pub fn push(by: [i32; 2]) { for k in 0..2 { MOVED[k].fetch_add(by[k], Relaxed); } }
/// How far it went since the last time this was asked.
pub fn moved() -> [f32; 2] { [0, 1].map(|k| MOVED[k].swap(0, Relaxed) as f32) }
/// The buttons, as the controller's.
fn as_buttons(held: u32, wheel: u32, strong: bool, menu: bool) -> u32 {
    let on = |k: u32, b: u32| if held >> k & 1 != 0 { b } else { 0 };
    if menu { on(0, 0x4000) | on(1, 0x2000) | [0, 0x10, 0x40][wheel as usize] }
    else { on(0, if strong { 0x200 } else { 0x800 }) | on(1, 0x100) | on(2, 4) | on(3, 0x400) | on(4, 0x10_0000) | [0, 0x40, 0x40][wheel as usize] }
}
/// Which of the held ones still wait to be let go.
fn stale(were: u32, held: u32, changed: bool) -> u32 { if changed { held } else { were & held } }
pub fn buttons(strong: bool, menu: bool) -> u32 {
    if !ours() { return 0; }
    let held = HELD.load(Relaxed);
    let wait = stale(STALE.load(Relaxed), held, IN_MENU.swap(menu, Relaxed) != menu);
    STALE.store(wait, Relaxed);
    let w = WHEEL.lock().unwrap();
    as_buttons(held & !wait, if w.1.is_some_and(|t| t.elapsed().as_millis() < 70) { w.0 } else { 0 }, strong, menu)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buttons_and_wheel() {
        assert_eq!((size_of::<Raw>(), size_of::<Device>()), (48, 16));
        assert_eq!((after(0, 1), after(1, 2), after(1, 4), after(0b11, 8), after(5, 0x400)), (1, 0, 0b11, 1, 5));
        assert_eq!((as_buttons(1, 0, false, false), as_buttons(1, 0, true, false), as_buttons(1, 0, true, true), as_buttons(2, 2, false, true)), (0x800, 0x200, 0x4000, 0x2040));
        // a click that closes a menu: held on it is nothing, another button is, and once let go it counts again
        assert_eq!((stale(0, 1, false), stale(0, 1, true), stale(1, 3, false), stale(1, 2, false), stale(0, 1, false)), (0, 1, 1, 0, 0));
        assert_eq!((as_buttons(0, 1, false, false), as_buttons(0, 1, false, true)), (0x40, 0x10));
    }
}
