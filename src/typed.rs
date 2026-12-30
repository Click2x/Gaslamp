// SPDX-License-Identifier: GPL-3.0-or-later
//! The title asks for words, such as the hunter's name. The console opened its own keyboard for it; here one types on the PC's, or, with only a
//! controller at hand, goes through the letters: up and down another one, right one more, left one less, cross when done. `launch` draws the box.
use std::sync::{atomic::{AtomicBool, Ordering::Relaxed}, Mutex};

struct Typing { text: Vec<u16>, most: usize, to: usize, asks: String, end: Option<bool> }
static NOW: Mutex<Option<Typing>> = Mutex::new(None);
static ON: AtomicBool = AtomicBool::new(false);
pub fn on() -> bool { ON.load(Relaxed) }
/// The letters a controller goes through.
const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 -'.";

unsafe fn words(p: *const u16, most: usize) -> Vec<u16> { if p.is_null() { return vec![]; } unsafe { (0..most).map(|k| *p.add(k)).take_while(|c| *c != 0).collect() } }
/// `with` is what the console's function is given: how many letters at most, where they go, and what is asked.
pub unsafe fn open(with: *const u8) { unsafe {
    let (most, to, asks) = ((with.add(0x24) as *const u32).read() as usize, (with.add(0x28) as *const *mut u16).read(), (with.add(0x48) as *const *const u16).read());
    // a run nobody plays has nobody to type
    let alone = crate::pad::WINDOW.load(Relaxed) == 0 || std::env::var_os("BB_KEYS").is_some() && std::env::var_os("BB_NAME").is_none();
    let text = if alone { "Hunter".encode_utf16().take(most).collect() } else { words(to, most) };
    let mut t = Typing { text, most, to: to as usize, asks: String::from_utf16_lossy(&words(asks, 60)), end: None };
    if alone { t.finish(true); }
    ON.store(!alone, Relaxed);
    *NOW.lock().unwrap() = Some(t);
    crate::launch::again();
} }
/// 1 while one types, 2 when it is over.
pub fn status() -> i32 { match NOW.lock().unwrap().as_ref() { None => 0, Some(t) => if t.end.is_some() { 2 } else { 1 } } }
/// 0: the words count, 1: given up.
pub fn result() -> u32 { NOW.lock().unwrap().as_ref().is_some_and(|t| t.end == Some(false)) as u32 }
pub fn close() { ON.store(false, Relaxed); *NOW.lock().unwrap() = None; crate::launch::again(); }

impl Typing {
    fn finish(&mut self, yes: bool) {
        if yes { for (k, c) in self.text.iter().chain([&0]).enumerate() { unsafe { *(self.to as *mut u16).add(k) = *c; } } }
        self.end = Some(yes);
    }
    /// A letter from the keyboard. True when that was the last one.
    fn letter(&mut self, c: u16) -> bool {
        match c {
            8 => { if self.text.pop().is_some_and(|c| (0xdc00..0xe000).contains(&c)) { self.text.pop(); } }
            13 => { if !self.text.iter().all(|c| *c == 32) { return true; } }
            0..32 | 127 => {}
            0xd800..0xdc00 if self.text.len() + 2 > self.most => {} // half of a letter that has no room
            0xdc00..0xe000 if !self.text.last().is_some_and(|c| (0xd800..0xdc00).contains(c)) => {}
            _ => if self.text.len() < self.most { self.text.push(c); }
        }
        false
    }
    /// The next letter in the row, in place of the last one.
    fn turn(&mut self, by: i32) {
        let l: Vec<u16> = LETTERS.encode_utf16().collect();
        if self.text.last().is_some_and(|c| (0xdc00..0xe000).contains(c)) { self.text.pop(); }
        let Some(c) = self.text.last_mut() else { if self.most > 0 { self.text.push(b'A' as u16); } return };
        let at = l.iter().position(|x| x == c).map_or(0, |k| (k as i32 + by).rem_euclid(l.len() as i32) as usize);
        *c = l[at];
    }
}
fn with(f: impl FnOnce(&mut Typing) -> Option<bool>) {
    let mut n = NOW.lock().unwrap();
    let Some(t) = n.as_mut().filter(|t| t.end.is_none()) else { return };
    if let Some(yes) = f(t) { t.finish(yes); ON.store(false, Relaxed); }
    drop(n);
    crate::launch::again();
}
/// The window's message 0x102. True when it was for us.
pub fn letter(c: u16) -> bool { if !on() { return false; } with(|t| t.letter(c).then_some(true)); true }
/// New presses on a controller.
pub fn buttons(new: u32) {
    if new & 0x60f0 == 0 { return; }
    with(|t| {
        if new & 0x10 != 0 { t.turn(1); }
        if new & 0x40 != 0 { t.turn(-1); }
        if new & 0x20 != 0 && t.text.len() < t.most { t.text.push(if t.text.is_empty() { b'A' } else { b'a' } as u16); }
        if new & 0x80 != 0 { t.letter(8); }
        if new & 0x4000 != 0 && t.letter(13) { return Some(true); }
        (new & 0x2000 != 0).then_some(false)
    });
}
/// For the box: what is asked, and the words so far.
pub fn shown() -> Option<[String; 2]> { if !on() { return None; } NOW.lock().unwrap().as_ref().map(|t| [if t.asks.trim().is_empty() { "Your hunter's name".into() } else { t.asks.clone() }, String::from_utf16_lossy(&t.text)]) }

#[test]
fn letters_come_and_go() {
    let mut room = [7u16; 8];
    let mut t = Typing { text: vec![], most: 4, to: room.as_mut_ptr() as usize, asks: String::new(), end: None };
    assert!(!t.letter(13), "nothing typed yet");
    for c in "Ann\u{8}\tnaX".encode_utf16() { assert!(!t.letter(c)); }
    assert_eq!(String::from_utf16_lossy(&t.text), "Anna");
    t.turn(1); assert_eq!(t.text[3], b'b' as u16); t.turn(-2); assert_eq!(t.text[3], b'Z' as u16);
    assert!(t.letter(13)); t.finish(true);
    assert_eq!((&room[..6], t.end), (&[65, 110, 110, 90, 0, 7][..], Some(true)));
}
