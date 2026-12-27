// SPDX-License-Identifier: GPL-3.0-or-later
//! Numbers over the running game: how many pictures a second, how evenly they come, and what the card and the PC are busy with.
//! `numbers=1` is the counter alone, `numbers=2` all of it; F2 goes from one to the next. It is written anew four times a second and
//! only laid over what goes into the window: pictures the game sees or we keep for tests do not have it.
use std::{collections::VecDeque, sync::{atomic::{AtomicU64, Ordering::Relaxed}, Mutex}, time::{Duration, Instant}};
use crate::launch::{wide, CreateCompatibleDC, CreateDIBSection, CreateFontW, DrawTextW, GdiFlush, Info, Rect, SelectObject, SetBkMode, SetTextColor};

/// In points of a window 1080 rows high.
const SIZE: (usize, usize) = (400, 284);
const FULL: usize = 236;
/// A line about a test switch that is on (`dev`), below the others.
const LINE: usize = 22;
const SMALL: (usize, usize) = (304, 34);
/// Room for two of them at the largest: one is written while the card may still read the other.
const LARGEST: f32 = 2.0;
const HALF: u64 = (SIZE.0 * SIZE.1 * 4 * 4) as u64;
pub const MOST: u64 = 2 * HALF;
const BACK: u32 = 0x10131c;
const PALE: u32 = 0xece2ce;
const QUIET: u32 = 0xa8a49a;
const AMBER: u32 = 0xf0aa48;
/// How far back the bars and "the slowest" go.
const BARS: usize = 190;

/// When the last pictures came: the game's own, and all that went into the window.
static OWN: Mutex<VecDeque<Instant>> = Mutex::new(VecDeque::new());
static ALL: Mutex<VecDeque<Instant>> = Mutex::new(VecDeque::new());
/// The card's memory: what we use of it and what we may use, in bytes, as last asked.
static CARD: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

fn note(q: &Mutex<VecDeque<Instant>>) { let mut q = q.lock().unwrap(); q.push_back(Instant::now()); while q.len() > BARS + 1 { q.pop_front(); } }
/// The game has finished a picture.
pub fn own() { if crate::looks::looks().numbers > 0 { note(&OWN); } }
/// A picture went into the window.
pub fn put() { if crate::looks::looks().numbers > 0 { note(&ALL); } }
pub fn card(uses: u64, may: u64) { CARD[0].store(uses, Relaxed); CARD[1].store(may, Relaxed); }

/// How many a second, from the last second of `t`; none when nothing has come for that long.
fn rate(t: &VecDeque<Instant>, now: Instant) -> f64 {
    let last: Vec<&Instant> = t.iter().filter(|x| now.saturating_duration_since(**x) < Duration::from_secs(1)).collect();
    match last[..] { [a, .., b] if *b > *a => (last.len() - 1) as f64 / (*b - *a).as_secs_f64(), _ => 0.0 }
}
/// The milliseconds between them.
fn steps(t: &VecDeque<Instant>) -> Vec<f32> { t.iter().zip(t.iter().skip(1)).map(|(a, b)| (*b - *a).as_secs_f32() * 1e3).collect() }

pub struct Board { pub s: f32, pub w: usize, h: usize, dc: u64, map: u64, fonts: [u64; 2], pub dots: *mut u32, at: Option<Instant>, level: u32, says: usize, half: u64, was: (Instant, usize, u64, u64) }
unsafe impl Send for Board {}
static BOARD: Mutex<Option<Board>> = Mutex::new(None);
#[link(name = "gdi32")]
extern "system" { fn DeleteObject(o: u64) -> i32; fn DeleteDC(dc: u64) -> i32; }
#[link(name = "kernel32")]
extern "system" { fn K32GetProcessMemoryInfo(p: u64, c: *mut [usize; 9], n: u32) -> i32; fn GetCurrentProcess() -> u64; }
impl Drop for Board { fn drop(&mut self) { unsafe { DeleteDC(self.dc); for o in [self.map, self.fonts[0], self.fonts[1]] { DeleteObject(o); } } } }

impl Board {
    /// Of so many points, each `s` dots large.
    pub fn new(s: f32, size: (usize, usize)) -> Option<Board> { unsafe {
        let (w, h) = ((size.0 as f32 * s) as usize, (size.1 as f32 * s) as usize);
        let (dc, mut dots) = (CreateCompatibleDC(0), std::ptr::null_mut());
        let map = CreateDIBSection(dc, &Info { size: 40, w: w as i32, h: -(h as i32), planes: 1, bits: 32, rest: [0; 7] }, 0, &mut dots, 0, 0);
        if map == 0 || dots.is_null() { DeleteDC(dc); return None; }
        SelectObject(dc, map); SetBkMode(dc, 1);
        let font = |h: f32, weight: i32| CreateFontW(-(h * s) as i32, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 4, 0, wide("Segoe UI").as_ptr());
        Some(Board { s, w, h, dc, map, fonts: [font(18.0, 600), font(13.0, 400)], dots, at: None, level: 0, says: 0, half: 0, was: (Instant::now(), 0, 0, 0) })
    } }
    pub fn text(&self, t: &str, font: usize, x: f32, y: f32, c: u32) { unsafe {
        SelectObject(self.dc, self.fonts[font]);
        SetTextColor(self.dc, c >> 16 & 0xff | c & 0xff00 | (c & 0xff) << 16);
        DrawTextW(self.dc, wide(t).as_ptr(), -1, &mut Rect { left: (x * self.s) as i32, top: (y * self.s) as i32, right: self.w as i32, bottom: self.h as i32 }, 0x820); // one line, & is a plain letter
    } }
    fn fill(&mut self, b: [f32; 4], c: u32) {
        let v = b.map(|v| (v * self.s) as usize);
        for y in v[1]..(v[1] + v[3]).min(self.h) { for x in v[0]..(v[0] + v[2].max(1)).min(self.w) { unsafe { *self.dots.add(y * self.w + x) = c; } } }
    }
    pub fn clear(&mut self) { unsafe { GdiFlush(); std::slice::from_raw_parts_mut(self.dots, self.w * self.h).fill(BACK); } }
    fn draw(&mut self, window: (u32, u32), says: &[String]) {
        self.clear();
        for (k, t) in says.iter().enumerate() { self.text(t, 1, 12.0, (tall(self.level) + LINE * k + 2) as f32, AMBER); }
        if self.level == 0 { unsafe { GdiFlush(); } return; }
        let (now, l) = (Instant::now(), crate::looks::looks());
        let (own, all, t) = { let o = OWN.lock().unwrap(); let a = ALL.lock().unwrap(); (rate(&o, now), rate(&a, now), steps(&o)) };
        let first = if l.frames > 30 { format!("{all:.0} shown, {own:.1} the game's own") } else { format!("{own:.1} pictures a second") };
        self.text(&first, 0, 12.0, 4.0, if own < 28.5 { AMBER } else { PALE });
        if self.level > 1 {
            let mean = t.iter().sum::<f32>() / t.len().max(1) as f32;
            let slowest = t.iter().copied().fold(0.0, f32::max);
            self.text(&format!("{mean:.1} ms a picture, the slowest here {slowest:.1}"), 1, 12.0, 32.0, QUIET);
            // the bars: 60 rows are 66 ms, the line lies at the 33 a picture may take
            for (k, ms) in t.iter().rev().take(BARS).enumerate() { let h = (ms * 0.9).clamp(1.0, 60.0); self.fill([12.0 + (BARS - 1 - k) as f32 * 1.98, 114.0 - h, 1.5, h], if *ms > 36.0 { AMBER } else { 0x5f7f95 }); }
            self.fill([12.0, 114.0 - 30.0, 376.0, 1.0], 0x707480);
            // what was counted since the last time, for each picture
            let (n, waits, made) = (crate::video::shown() as usize, crate::gpu::time_of("waiting for the picture before"), crate::gpu::count_of("pipelines made"));
            let few = n.saturating_sub(self.was.1).max(1) as f64;
            let (wait, new) = (waits.saturating_sub(self.was.2) as f64 / 1e3 / few, made.saturating_sub(self.was.3));
            self.was = (now, n, waits, made);
            let gb = |b: u64| b as f64 / (1u64 << 30) as f64;
            let pc = unsafe { let mut c = [0usize; 9]; c[0] = 72; if K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, 72) != 0 { c[2] as u64 } else { 0 } };
            let (a, b) = (crate::looks::screen(crate::looks::MORE), crate::looks::screen(crate::looks::MOST));
            let size = if a == b { format!("Scene {} x {}, window {} x {}", a[0], a[1], window.0, window.1) } else { format!("Scene {} x {}, made into {} x {}, window {} x {}", a[0], a[1], b[0], b[1], window.0, window.1) };
            let lines = [
                format!("Waits {wait:.1} ms a picture for the graphics card{}", if wait > 3.0 && own < 28.5 { ": it is the limit" } else { "" }),
                format!("Graphics memory {:.1} of {:.1} GB, PC memory {:.1} GB", gb(CARD[0].load(Relaxed)), gb(CARD[1].load(Relaxed)), gb(pc)),
                size,
                format!("Rays {}, fog {}, filter {}, new programs {new}", ["off", "corners", "corners and shadows", "all"][l.rays.min(3) as usize], l.fog, l.filter),
                format!("Picture {n}"),
            ];
            for (k, t) in lines.iter().enumerate() { self.text(t, 1, 12.0, 122.0 + 21.0 * k as f32, if k == 0 && wait > 3.0 && own < 28.5 { PALE } else { QUIET }); }
        }
        unsafe { GdiFlush(); }
    }
}
fn tall(level: u32) -> usize { match level { 0 => 4, 1 => SMALL.1, _ => FULL } }
/// What lies in `to` for a window of this size: where it begins there in bytes, its width and height, how long a row is.
pub fn panel(window: (u32, u32), to: *mut u8) -> Option<(u64, [u32; 3])> {
    let level = crate::looks::looks().numbers;
    let says: Vec<String> = crate::dev::says().into_iter().flatten().filter(|t| !t.is_empty()).collect();
    if level == 0 && says.is_empty() { return None; }
    let s = (window.1 as f32 / 1080.0).clamp(0.75, LARGEST);
    let mut board = BOARD.lock().unwrap();
    if board.as_ref().is_none_or(|b| b.s != s) { *board = Board::new(s, SIZE); }
    let b = board.as_mut()?;
    let of = (if level > 1 || !says.is_empty() { SIZE.0 } else { SMALL.0 }, tall(level) + if says.is_empty() { 0 } else { LINE * says.len() + 4 });
    let (w, h) = ((of.0 as f32 * s) as usize, (of.1 as f32 * s) as usize);
    if w + 40 > window.0 as usize || h + 40 > window.1 as usize { return None; }
    if b.level != level || b.says != says.len() || b.at.is_none_or(|t| t.elapsed() > Duration::from_millis(250)) {
        (b.level, b.says, b.at, b.half) = (level, says.len(), Some(Instant::now()), b.half ^ 1);
        b.draw(window, &says);
        unsafe { std::ptr::copy_nonoverlapping(b.dots as *const u8, to.add((b.half * HALF) as usize), b.w * b.h * 4); }
    }
    Some((b.half * HALF, [w as u32, h as u32, b.w as u32]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_counter_counts_the_last_second() {
        let t = Instant::now();
        let at = |ms: &[u64]| ms.iter().map(|m| t + Duration::from_millis(*m)).collect::<VecDeque<_>>();
        let even: Vec<u64> = (0..61).map(|k| k * 50).collect();
        assert!((rate(&at(&even), t + Duration::from_millis(3000)) - 20.0).abs() < 0.01);
        assert_eq!(rate(&at(&even), t + Duration::from_millis(4500)), 0.0); // nothing comes any more
        assert_eq!((rate(&at(&[]), t), rate(&at(&[5]), t + Duration::from_millis(6))), (0.0, 0.0));
        assert_eq!(steps(&at(&[0, 33, 73])), [33.0, 40.0]);
        // the tallest has room, and both halves at the largest scale
        assert!(FULL + 2 * LINE + 4 <= SIZE.1);
        assert!((SIZE.0 as f32 * LARGEST) as u64 * (SIZE.1 as f32 * LARGEST) as u64 * 4 <= HALF && MOST == 2 * HALF);
    }
}
