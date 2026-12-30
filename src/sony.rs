// SPDX-License-Identifier: GPL-3.0-or-later
//! Controllers that Windows does not offer through XInput: DualSense and DualShock 4, by cable or Bluetooth. They send small
//! messages by themselves; we only listen. No shaking and no light yet.
use std::{sync::{atomic::{AtomicBool, Ordering::Relaxed}, Mutex}, time::Duration};

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Guid([u32; 4]);
#[repr(C)]
struct Found { size: u32, class: Guid, flags: u32, more: u64 }
#[repr(C)]
struct Who { size: u32, maker: u16, product: u16, version: u16 }
#[link(name = "hid", kind = "raw-dylib")]
extern "system" { fn HidD_GetHidGuid(g: *mut Guid); fn HidD_GetAttributes(h: u64, a: *mut Who) -> u8; }
#[link(name = "setupapi", kind = "raw-dylib")]
extern "system" {
    fn SetupDiGetClassDevsW(g: *const Guid, e: u64, w: u64, flags: u32) -> u64;
    fn SetupDiEnumDeviceInterfaces(l: u64, d: u64, g: *const Guid, n: u32, out: *mut Found) -> i32;
    fn SetupDiGetDeviceInterfaceDetailW(l: u64, f: *const Found, out: *mut u32, size: u32, need: *mut u32, d: u64) -> i32;
    fn SetupDiDestroyDeviceInfoList(l: u64) -> i32;
}
#[link(name = "kernel32")]
extern "system" { fn CreateFileW(n: *const u16, how: u32, share: u32, s: u64, make: u32, flags: u32, t: u64) -> u64; fn ReadFile(h: u64, to: *mut u8, n: u32, got: *mut u32, o: u64) -> i32; fn CloseHandle(h: u64) -> i32; }

/// The console's own numbers for the buttons, the four directions of the sticks, the two triggers.
pub type Hands = (u32, [u8; 4], [u8; 2]);
static NOW: Mutex<Option<Hands>> = Mutex::new(None);
pub fn read() -> Option<Hands> {
    static BEGUN: AtomicBool = AtomicBool::new(false);
    if !BEGUN.swap(true, Relaxed) { std::thread::spawn(|| loop { listen(); *NOW.lock().unwrap() = None; std::thread::sleep(Duration::from_secs(2)); }); }
    *NOW.lock().unwrap()
}
/// What one message says. The order differs: the DualSense by cable, or once something asked it for full messages, puts the triggers first.
fn hands(m: &[u8], new: bool, cable: bool) -> Option<Hands> {
    let (from, triggers_first) = match (m.first()?, new) { (1, true) => (1, cable), (1, false) => (1, false), (0x31, true) => (2, true), (0x11, false) => (3, false), _ => return None };
    let b = m.get(from..from + 10)?;
    let (keys, pulls) = if triggers_first { (&b[7..10], [b[4], b[5]]) } else { (&b[4..7], [b[7], b[8]]) };
    let mut o = [0x10, 0x30, 0x20, 0x60, 0x40, 0xc0, 0x80, 0x90].get((keys[0] & 15) as usize).copied().unwrap_or(0);
    for (k, bit, to) in [(0, 0x10, 0x8000), (0, 0x20, 0x4000), (0, 0x40, 0x2000), (0, 0x80, 0x1000), (1, 1, 0x400), (1, 2, 0x800), (1, 4, 0x100), (1, 8, 0x200), (1, 0x20, 8), (1, 0x40, 2), (1, 0x80, 4), (2, 2, 0x10_0000)] { if keys[k] & bit != 0 { o |= to; } }
    // where the finger lies, in the long messages: 12 bits across, 12 down, and a bit that says there is none
    // (short ones by Bluetooth are filled up with nothing, which would read as a finger at the left edge)
    if o & crate::pad::PAD != 0 && (cable || m[0] != 1) {
        if let Some(f) = m.get(from + if new { 32 } else { 34 }..).and_then(|f| f.get(..3)) {
            if f[0] & 0x80 == 0 { o = o & !crate::pad::PAD | if (f[1] as u32 | (f[2] as u32 & 15) << 8) >= 960 { crate::pad::RIGHT } else { crate::pad::LEFT }; }
        }
    }
    Some((o, [b[0], b[1], b[2], b[3]], pulls))
}
/// Finds one and listens until it is gone.
fn listen() { unsafe {
    let mut g = Guid::default();
    HidD_GetHidGuid(&mut g);
    let list = SetupDiGetClassDevsW(&g, 0, 0, 0x12);
    if list == u64::MAX { return; }
    let mut open = None;
    for n in 0.. {
        let mut f = Found { size: size_of::<Found>() as u32, class: g, flags: 0, more: 0 };
        if SetupDiEnumDeviceInterfaces(list, 0, &g, n, &mut f) == 0 { break; }
        let mut d = [0u32; 512]; d[0] = 8; // a size, then the name
        if SetupDiGetDeviceInterfaceDetailW(list, &f, d.as_mut_ptr(), 2048, std::ptr::null_mut(), 0) == 0 { continue; }
        let name = d.as_ptr().add(1) as *const u16;
        // first only a look, without the right to read: keyboards and mice are in this list too
        let h = CreateFileW(name, 0, 3, 0, 3, 0, 0);
        if h == u64::MAX { continue; }
        let mut w = Who { size: 12, maker: 0, product: 0, version: 0 };
        let ours = HidD_GetAttributes(h, &mut w) != 0 && w.maker == 0x54c && matches!(w.product, 0xce6 | 0xdf2 | 0x5c4 | 0x9cc | 0xba0);
        CloseHandle(h);
        if !ours { continue; }
        let h = CreateFileW(name, 0x8000_0000, 3, 0, 3, 0, 0);
        if h != u64::MAX { open = Some((h, matches!(w.product, 0xce6 | 0xdf2))); break; }
    }
    SetupDiDestroyDeviceInfoList(list);
    let Some((h, new)) = open else { return };
    println!("      a {} controller is there", if new { "DualSense" } else { "DualShock 4" });
    let (mut m, mut n) = ([0u8; 1024], 0);
    while ReadFile(h, m.as_mut_ptr(), 1024, &mut n, 0) != 0 { if let Some(x) = hands(&m[..n as usize], new, n == 64) { *NOW.lock().unwrap() = Some(x); } }
    CloseHandle(h);
    println!("      the controller is gone");
} }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn messages_of_the_controllers() {
        let long = |head: &[u8], n: usize| { let mut m = head.to_vec(); m.resize(n, 0); m };
        let want = Some((0x4000 | 0x30 | 0x200 | 8, [1, 2, 3, 4], [5, 6]));
        assert_eq!(hands(&long(&[1, 1, 2, 3, 4, 5, 6, 99, 0x21, 0x28, 0], 64), true, true), want); // DualSense, cable
        assert_eq!(hands(&long(&[1, 1, 2, 3, 4, 0x21, 0x28, 0, 5, 6], 78), true, false), want); // DualSense, Bluetooth, short
        assert_eq!(hands(&long(&[0x31, 7, 1, 2, 3, 4, 5, 6, 99, 0x21, 0x28, 0], 78), true, false), want); // Bluetooth, full
        assert_eq!(hands(&long(&[1, 1, 2, 3, 4, 0x21, 0x28, 0, 5, 6], 64), false, true), want); // DualShock 4, cable
        assert_eq!(hands(&long(&[0x11, 0, 0, 1, 2, 3, 4, 0x21, 0x28, 0, 5, 6], 78), false, false), want); // Bluetooth, full
        // the touch pad: no finger known, then one at 500 and one at 1500
        let pad = |f: [u8; 3]| { let mut m = long(&[1, 128, 128, 128, 128, 0, 0, 99, 8, 0, 2], 64); m[33..36].copy_from_slice(&f); hands(&m, true, true).unwrap().0 };
        assert_eq!(hands(&long(&[1, 128, 128, 128, 128, 8, 0, 2], 78), true, false).unwrap().0, crate::pad::PAD, "a short message does not say where");
        assert_eq!((pad([0x80, 0, 0]), pad([5, 0xf4, 0x31]), pad([5, 0xdc, 0x35])), (crate::pad::PAD, crate::pad::LEFT, crate::pad::RIGHT));
        assert_eq!((hands(&[], true, true), hands(&[1, 2], true, true), hands(&[9; 64], true, true)), (None, None, None));
        assert_eq!((size_of::<Found>(), size_of::<Who>()), (32, 12));
    }
}
