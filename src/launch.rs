// SPDX-License-Identifier: GPL-3.0-or-later
//! The launcher: a window with the settings of looks.txt, the game's folder, and Play. It writes looks.txt and folder.txt, which can
//! still be changed by hand; what it does not know there it leaves alone. Keys: arrows, Enter, Esc. The game runs as a program of its own;
//! when it ends, the launcher comes back and says how. The same page is the menu in the game: F1, or both sticks pressed. `launch FILE.png` only draws the window into a picture.
use std::{path::{Path, PathBuf}, sync::{atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}, Mutex}};

type Set = &'static [(&'static str, Option<&'static str>)];
struct Row { name: &'static str, help: &'static str, choices: &'static [(&'static str, Set)] }
/// `None` is what the title itself does. width=wide stands for the width that suits the height.
const ROWS: [Row; 18] = [
    Row { name: "Sharpness", help: "How many rows of points the scene has. The console drew 1080.", choices: &[
        ("Original, 1080 rows", &[("height", None), ("upscale", None), ("filter", None), ("stretch", None)]),
        ("Sharp, 1440 rows", &[("height", Some("1440")), ("upscale", None), ("filter", Some("16")), ("stretch", Some("1"))]),
        ("Sharper, 1440 made into 4K", &[("height", Some("1440")), ("upscale", Some("2160")), ("filter", Some("16")), ("stretch", Some("1"))]),
        ("Full 4K, for very fast cards", &[("height", Some("2160")), ("upscale", None), ("filter", Some("16")), ("stretch", Some("1"))])] },
    Row { name: "Ray tracing", help: "Real light rays for shade in corners, shadows from lamps, reflections. Needs a card that can do it.", choices: &[
        ("Off", &[("rays", None)]), ("Shade in corners", &[("rays", Some("1"))]), ("Shade and shadows", &[("rays", Some("2"))]), ("All, reflections too", &[("rays", Some("3"))])] },
    Row { name: "Fog in the light", help: "Light hangs in the air around lamps. Goes together with all ray tracing.", choices: &[
        ("Off", &[("fog", None)]), ("Thin", &[("fog", Some("15"))]), ("Medium", &[("fog", Some("30"))]), ("Thick", &[("fog", Some("60"))])] },
    Row { name: "Movement blur", help: "The console smears what moves fast. Off is clearer when you turn the camera.", choices: &[
        ("As on the console", &[("smear", None)]), ("Off", &[("smear", Some("0"))])] },
    Row { name: "Colour fringes", help: "The console pulls colours apart towards the sides, like a cheap lens. Off is cleaner.", choices: &[
        ("As on the console", &[("fringe", None)]), ("Off", &[("fringe", Some("0"))])] },
    Row { name: "Shape", help: "A wide picture shows more at both sides. Only for wide screens.", choices: &[
        ("Normal, 16:9", &[("width", None)]), ("Wide, 21:9", &[("width", Some("wide"))])] },
    Row { name: "Pictures per second", help: "The game itself at 60 needs a fast card and processor. Or every second picture is ours: ragged in fast turns, needs 4K upscaling.", choices: &[
        ("30, as in the original", &[("frames", None), ("pace", None)]), ("60, every second one ours", &[("frames", Some("60")), ("pace", None)]), ("60, the game itself", &[("frames", None), ("pace", Some("60"))])] },
    Row { name: "Health and items", help: "They can go away while nothing happens and come back when you need them. Needs 4K upscaling.", choices: &[
        ("As on the console", &[("hud", None)]), ("Only when needed", &[("hud", Some("1"))]), ("Needed, items below", &[("hud", Some("2"))]), ("The same, at the edges of 21:9", &[("hud", Some("3"))])] },
    Row { name: "Pause", help: "The original never stops. With this the game stands still while this menu is open.", choices: &[
        ("Off", &[("pause", None)]), ("While this menu is open", &[("pause", Some("1"))])] },
    Row { name: "Field of view", help: "How much the camera sees to all sides. Wider shows more and makes the hunter smaller.", choices: &[
        ("As on the console", &[("view", None)]), ("A little wider", &[("view", Some("10"))]), ("Wider", &[("view", Some("20"))]), ("Widest", &[("view", Some("30"))])] },
    Row { name: "Mouse", help: "It turns the camera. Left strikes, with Shift hard, right shoots, the wheel changes items, pressed it fixes on a foe.", choices: &[
        ("Off", &[("mouse", None)]), ("Slow", &[("mouse", Some("15"))]), ("Medium", &[("mouse", Some("25"))]), ("Fast", &[("mouse", Some("40"))])] },
    Row { name: "Buttons in hints", help: "The original's pictures of buttons are small and soft. These are drawn anew, for what you play with.", choices: &[
        ("As on the console", &[("icons", None)]), ("PlayStation, sharp", &[("icons", Some("1"))]), ("Xbox", &[("icons", Some("2"))]), ("Keyboard and mouse", &[("icons", Some("3"))])] },
    Row { name: "Start", help: "The makers' names stand for four seconds each before the title appears.", choices: &[
        ("As on the console", &[("logos", None)]), ("Straight to the title", &[("logos", Some("0"))])] },
    Row { name: "Screen", help: "F11 or Alt+Enter changes it while you play.", choices: &[
        ("Window", &[("full", None)]), ("Whole screen", &[("full", Some("1"))])] },
    Row { name: "Numbers on screen", help: "How fast the game runs, at the bottom of the picture. F2 changes it while you play.", choices: &[
        ("Off", &[("numbers", None)]), ("Pictures per second", &[("numbers", Some("1"))]), ("Everything", &[("numbers", Some("2"))])] },
    Row { name: "Compass", help: "At the top, with a red mark where you fell and lost your echoes. It fades with health and items. Needs 4K upscaling.", choices: &[
        ("Off", &[("compass", None)]), ("At the top", &[("compass", Some("1"))])] },
    Row { name: "Attack buttons", help: "On a controller: the shoulder buttons and the triggers change places. The hints on screen show the new ones.", choices: &[
        ("As on the console", &[("triggers", None)]), ("On the triggers", &[("triggers", Some("1"))])] },
    // all at once: this one stands above the others, beside the words "How it looks"
    Row { name: "", help: "Sets the rows below in one go; each can still be changed. Remaster needs a fast card that can trace rays. A mix of your own is kept in looks-mine.txt.", choices: &[
        ("As on the console", &[("height", None), ("upscale", None), ("filter", None), ("stretch", None), ("rays", None), ("fog", None), ("smear", None), ("fringe", None), ("frames", None), ("pace", None), ("hud", None), ("compass", None), ("pause", None), ("view", None), ("icons", None), ("logos", None)]),
        ("Remaster", &[("height", Some("1440")), ("upscale", Some("2160")), ("filter", Some("16")), ("stretch", Some("1")), ("rays", Some("3")), ("fog", Some("30")), ("smear", Some("0")), ("fringe", Some("0")), ("hud", Some("1")), ("compass", Some("1")), ("pause", Some("1")), ("icons", Some("1")), ("logos", Some("0")), ("frames", None), ("pace", None)]),
        ("Remaster at a real 60", &[("height", Some("1440")), ("upscale", Some("2160")), ("filter", Some("16")), ("stretch", Some("1")), ("rays", Some("3")), ("fog", Some("30")), ("smear", Some("0")), ("fringe", Some("0")), ("hud", Some("1")), ("compass", Some("1")), ("pause", Some("1")), ("icons", Some("1")), ("logos", Some("0")), ("frames", None), ("pace", Some("60"))])] },
];
const COMPASS: usize = 15;
const TRIGGERS: usize = 16;
const WHOLE: usize = 17;
/// The part so many steps below this one, as they stand on the page.
fn below(at: usize, by: i32, last: usize) -> usize {
    let seen = match at { WHOLE => 0, a if a < WHOLE => a + 1, a => a } as i32;
    match (seen + by).clamp(0, last as i32) as usize { 0 => WHOLE, s if s <= WHOLE => s - 1, s => s }
}

// ---- looks.txt
fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> { text.lines().map(|l| l.split('#').next().unwrap()).flat_map(str::split_whitespace).filter_map(|w| w.split_once('=')).filter(|w| w.0 == key).last().map(|w| w.1) }
/// What a setting is, in the words of ROWS.
fn chosen<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    match (key, value(text, key)) { ("smear" | "fringe" | "logos", Some("0")) => Some("0"), ("smear" | "fringe" | "logos", _) => None, (_, None | Some("0")) | ("height", Some("1080")) | ("frames" | "pace", Some("30")) => None, ("width", Some(_)) => Some("wide"), (_, v) => v }
}
fn choice(text: &str, row: &Row) -> Option<usize> { row.choices.iter().position(|c| c.1.iter().all(|(k, v)| chosen(text, k) == *v)) }
/// Writes one setting into the text and leaves the rest, remarks too, as it stands. A line of a setting that is switched off stays as a remark.
fn put(text: &str, key: &str, v: Option<&str>) -> String {
    let (mut out, mut done, start) = (String::new(), false, format!("{key}="));
    let words = |l: &str| l.split_whitespace().any(|w| w.starts_with(&start));
    let active = text.lines().any(|l| words(l.split('#').next().unwrap()));
    for l in text.lines() {
        let (own, asleep) = (l.split('#').next().unwrap(), l.trim_start().strip_prefix('#').map(str::trim_start));
        let line = match (words(own), v) {
            (true, None) if own.split_whitespace().count() == 1 => format!("# {l}"),
            (true, _) => {
                let i = own.split_inclusive(char::is_whitespace).scan(0, |at, w| { let i = *at; *at += w.len(); Some((i, w)) }).find(|(_, w)| w.starts_with(&start)).map_or(0, |x| x.0);
                let end = i + own[i..].find(char::is_whitespace).unwrap_or(own.len() - i);
                if done { format!("{}{}", &l[..i], &l[end..]) } else { done = true; format!("{}{}{}", &l[..i], v.map_or(String::new(), |v| format!("{start}{v}")), &l[end..]) }
            }
            (false, Some(v)) if !active && !done && asleep.is_some_and(|a| a.starts_with(&start)) => {
                done = true;
                let a = asleep.unwrap();
                format!("{start}{v}{}", &a[a.find(char::is_whitespace).unwrap_or(a.len())..])
            }
            _ => l.to_string(),
        };
        out += &line; out += "\n";
    }
    if let (false, Some(v)) = (done, v) { out += &format!("{start}{v}\n"); }
    out
}
fn choose(text: &str, row: usize, to: usize) -> String {
    let mut t = text.to_string();
    let mut set = |s: Set| for (k, v) in s { t = put(&t, k, *v); };
    set(ROWS[row].choices[to].1);
    // what needs another one takes it along
    match row { 2 if to > 0 => set(ROWS[1].choices[3].1), 1 if to < 3 => set(ROWS[2].choices[0].1), 6 if to == 1 => set(ROWS[0].choices[2].1), TRIGGERS if to > 0 && chosen(text, "icons").is_none() => set(ROWS[11].choices[1].1), 7 | COMPASS if to > 0 && chosen(text, "upscale").is_none() => set(ROWS[0].choices[2].1), 0 if to != 2 => { set(ROWS[7].choices[0].1); set(ROWS[COMPASS].choices[0].1); if chosen(text, "frames").is_some() { set(ROWS[6].choices[0].1) } } _ => {} }
    if chosen(&t, "width").is_some() { let w = match value(&t, "height") { Some("1440") => "3440", Some("2160") => "5120", _ => "2560" }; t = put(&t, "width", Some(w)); }
    t
}

// ---- what is drawn by ourselves: the lamp of tools/art/icon.py, and boxes with round corners
type Rgb = [f32; 3];
struct Page { w: usize, h: usize, s: f32, dots: *mut u32 }
impl Page {
    fn mix(&mut self, x: usize, y: usize, c: Rgb, a: f32) {
        if x >= self.w || y >= self.h || a <= 0.0 { return; }
        let p = unsafe { &mut *self.dots.add(y * self.w + x) };
        let a = a.min(1.0);
        *p = (0..3).fold(0, |v, k| { let old = (*p >> (16 - 8 * k) & 255) as f32; v | ((old + (c[k] - old) * a + 0.5) as u32).min(255) << (16 - 8 * k) });
    }
    fn round(&mut self, b: Box4, r: f32, c: Rgb, a: f32) {
        let [x, y, w, h] = b.map(|v| v * self.s); let r = r * self.s;
        for j in y as usize..(y + h).ceil() as usize { for i in x as usize..(x + w).ceil() as usize {
            let (dx, dy) = ((i as f32 + 0.5 - x - w / 2.0).abs() - w / 2.0 + r, (j as f32 + 0.5 - y - h / 2.0).abs() - h / 2.0 + r);
            let d = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r;
            self.mix(i, j, c, a * (0.5 - d).clamp(0.0, 1.0));
        } }
    }
    fn art(&mut self) {
        let inside = |p: (f32, f32), q: &[(f32, f32)]| { let n = q.len(); (0..n).all(|i| { let (a, b) = (q[i], q[(i + 1) % n]); (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0) >= 0.0 }) };
        let near = |p: (f32, f32), a: (f32, f32), b: (f32, f32), w: f32| { let (d, e) = ((b.0 - a.0, b.1 - a.1), (p.0 - a.0, p.1 - a.1)); let t = ((d.0 * e.0 + d.1 * e.1) / (d.0 * d.0 + d.1 * d.1)).clamp(0.0, 1.0); (e.0 - d.0 * t).hypot(e.1 - d.1 * t) < w };
        let glow = |p: (f32, f32), x: f32, y: f32, r: f32, c: Rgb, n: f32| { let v = (1.0 - (p.0 - x).hypot(p.1 - y) / r).max(0.0).powf(n); c.map(|c| c * v) };
        let add = |a: Rgb, b: Rgb| [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
        const IRON: Rgb = [13.0, 15.0, 21.0];
        let dot = |p: (f32, f32), down: f32| -> Rgb {
            let night = [30.0 - 20.0 * down, 42.0 - 28.0 * down, 66.0 - 40.0 * down];
            let mut c = add(add(night, glow(p, 512.0, 430.0, 1500.0, [150.0, 78.0, 26.0], 2.6)), glow(p, 512.0, 430.0, 420.0, [235.0, 150.0, 56.0], 1.7));
            if inside(p, &[(322.0, 292.0), (702.0, 292.0), (618.0, 660.0), (406.0, 660.0)]) {
                c = add([214.0, 120.0, 34.0], glow(p, 512.0, 520.0, 300.0, [120.0, 118.0, 90.0], 1.0));
                let flame = ((p.0 - 512.0) / 56.0).hypot((p.1 - 545.0) / 74.0) < 1.0 || inside(p, &[(512.0, 352.0), (560.0, 505.0), (464.0, 505.0)]);
                if flame { c = [255.0, 244.0, 206.0]; }
            }
            let iron = inside(p, &[(486.0, 690.0), (538.0, 690.0), (560.0, 2000.0), (464.0, 2000.0)]) || inside(p, &[(428.0, 704.0), (596.0, 704.0), (596.0, 736.0), (428.0, 736.0)])
                || near(p, (322.0, 292.0), (406.0, 660.0), 13.0) || near(p, (702.0, 292.0), (618.0, 660.0), 13.0) || near(p, (448.0, 292.0), (470.0, 660.0), 5.5) || near(p, (576.0, 292.0), (554.0, 660.0), 5.5)
                || inside(p, &[(376.0, 648.0), (648.0, 648.0), (648.0, 692.0), (376.0, 692.0)]) || inside(p, &[(384.0, 176.0), (640.0, 176.0), (762.0, 300.0), (262.0, 300.0)])
                || inside(p, &[(246.0, 284.0), (778.0, 284.0), (778.0, 322.0), (246.0, 322.0)]) || inside(p, &[(464.0, 112.0), (560.0, 112.0), (592.0, 180.0), (432.0, 180.0)])
                || (p.0 - 512.0).hypot(p.1 - 86.0) < 26.0;
            if iron { c = if p.1 > 317.0 && p.1 < 322.0 && p.0 > 262.0 && p.0 < 762.0 { [92.0, 62.0, 38.0] } else { IRON }; }
            c
        };
        for y in 0..self.h { for x in 0..self.w {
            let mut c = [0.0; 3];
            for (a, b) in [(0.17, 0.5), (0.5, 0.17), (0.5, 0.83), (0.83, 0.5)] {
                let (u, v) = ((x as f32 + a) / self.s, (y as f32 + b) / self.s);
                c = add(c, dot(((u - 185.0) * 2.05 + 512.0, (v - 250.0) * 2.05 + 430.0), v / (self.h as f32 / self.s)).map(|v| v.min(255.0) / 4.0));
            }
            if x as f32 >= 370.0 * self.s { c = [0, 1, 2].map(|k| c[k] * 0.4 + [6.0, 7.2, 10.8][k]); } // behind the settings
            // a little noise, so that the slow change of the night shows no steps
            let n = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77);
            let n = (n ^ n >> 15).wrapping_mul(0x2c1b_3c6d); let n = (n ^ n >> 12) & 1023;
            unsafe { *self.dots.add(y * self.w + x) = 0; }
            self.mix(x, y, c.map(|v| (v + n as f32 / 1023.0 - 0.5).max(0.0)), 1.0);
        } }
    }
}

// ---- Windows
type Box4 = [f32; 4];
#[repr(C)]
struct Class { size: u32, style: u32, f: extern "system" fn(u64, u32, u64, i64) -> i64, more: [i32; 2], instance: u64, icon: u64, cursor: u64, brush: u64, menu: u64, name: *const u16, small: u64 }
#[repr(C)]
#[derive(Default)]
pub struct Rect { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }
#[repr(C)]
pub struct Info { pub size: u32, pub w: i32, pub h: i32, pub planes: u16, pub bits: u16, pub rest: [u32; 7] }
#[repr(C)]
struct Browse { owner: u64, root: u64, name: *mut u16, title: *const u16, flags: u32, call: u64, with: u64, image: i32 }
#[link(name = "user32")]
extern "system" {
    fn SetProcessDpiAwarenessContext(v: isize) -> i32; fn GetDpiForSystem() -> u32;
    fn RegisterClassExW(c: *const Class) -> u16;
    fn CreateWindowExW(more: u32, class: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: u64, menu: u64, instance: u64, with: u64) -> u64;
    fn AdjustWindowRectEx(r: *mut Rect, style: u32, menu: i32, more: u32) -> i32;
    fn DefWindowProcW(w: u64, m: u32, a: u64, b: i64) -> i64; fn GetMessageW(m: *mut [u64; 6], w: u64, from: u32, to: u32) -> i32; fn DispatchMessageW(m: *const [u64; 6]) -> i64;
    fn PostQuitMessage(code: i32); fn PostMessageW(w: u64, m: u32, a: u64, b: i64) -> i32;
    fn ShowWindow(w: u64, how: i32) -> i32; fn SetForegroundWindow(w: u64) -> i32; fn InvalidateRect(w: u64, r: *const Rect, clear: i32) -> i32;
    fn BeginPaint(w: u64, p: *mut [u64; 10]) -> u64; fn EndPaint(w: u64, p: *const [u64; 10]) -> i32;
    fn LoadCursorW(i: u64, name: u64) -> u64; fn SetCursor(c: u64) -> u64; fn LoadImageW(i: u64, name: u64, kind: u32, w: i32, h: i32, how: u32) -> u64; fn GetSystemMetrics(n: i32) -> i32;
    pub fn DrawTextW(dc: u64, t: *const u16, n: i32, r: *mut Rect, how: u32) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(dc: u64) -> u64; pub fn CreateDIBSection(dc: u64, i: *const Info, how: u32, dots: *mut *mut u32, from: u64, at: u32) -> u64;
    pub fn SelectObject(dc: u64, o: u64) -> u64; fn BitBlt(to: u64, x: i32, y: i32, w: i32, h: i32, from: u64, fx: i32, fy: i32, how: u32) -> i32; pub fn GdiFlush() -> i32;
    pub fn CreateFontW(h: i32, w: i32, a: i32, b: i32, weight: i32, i: u32, u: u32, s: u32, set: u32, p: u32, c: u32, q: u32, f: u32, name: *const u16) -> u64;
    pub fn SetBkMode(dc: u64, m: i32) -> i32; pub fn SetTextColor(dc: u64, c: u32) -> u32;
}
#[link(name = "kernel32")]
extern "system" { fn GetModuleHandleW(n: *const u16) -> u64; fn FreeConsole() -> i32; fn GetLocalTime(t: *mut [u16; 8]); }
#[link(name = "shell32")]
extern "system" { fn SHBrowseForFolderW(b: *const Browse) -> u64; fn SHGetPathFromIDListW(i: u64, to: *mut u16) -> i32; }
#[link(name = "ole32")]
extern "system" { fn OleInitialize(none: u64) -> i32; fn CoTaskMemFree(p: u64); }

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
const SIZE: (f32, f32) = (1000.0, 640.0);
const ENDED: u32 = 0x8001;
const AMBER: Rgb = [240.0, 170.0, 72.0];
const PALE: Rgb = [236.0, 226.0, 206.0];
const QUIET: Rgb = [158.0, 160.0, 170.0];
/// The parts that can be clicked: a row (its left arrow, its right one), the folder, Play, Update. In this order they are also gone through with the keys.
const FOLDER: usize = ROWS.len();
const PLAY: usize = FOLDER + 1;
const UPDATE: usize = PLAY + 1;
/// The button that opens the developer page (`studio`), and what can be seen of that page: so many lines, from there on.
const STUDIO: usize = UPDATE + 1;
/// The button that looks for the game on this PC (`find`).
const FIND: usize = STUDIO + 1;
/// The button that opens the page where the game is copied into a folder of ours (`bring`).
const COPY: usize = FIND + 1;
/// That page: the game's folder, its size, where it could go, the line chosen (the last one: play from where it is), and a copy under way.
struct Bring { from: PathBuf, size: u64, places: Vec<crate::bring::Place>, row: usize, goes: Option<std::sync::Arc<crate::bring::Progress>> }
/// A folder as it is shown: without the way through the user's own folder, whose name is nobody's business on a stream.
fn shown(p: &Path) -> String {
    match std::env::var_os("USERPROFILE").and_then(|u| p.strip_prefix(u).ok()) { Some(r) => format!("{}\\\u{2026}\\{}", p.components().next().map_or(String::new(), |c| c.as_os_str().to_string_lossy().into_owned()), r.display()), None => p.display().to_string() }
}
fn gb(n: u64) -> String { format!("{:.1} GB", n as f64 / (1u64 << 30) as f64) }
const LINES: usize = 13;
fn line(k: usize) -> Box4 { [400.0, 96.0 + 30.0 * k as f32, 560.0, 27.0] }
const TOLD: u32 = 0x8002;
/// How far an update is: nothing asked yet, it looks, something is there to install, it builds.
#[derive(Clone, Copy, PartialEq)]
enum Up { Idle, Looks, Ready, Builds }
fn place(part: usize) -> Box4 { match part { FIND => [696.0, 508.0, 82.0, 34.0], COPY => [787.0, 508.0, 82.0, 34.0], FOLDER => [878.0, 508.0, 82.0, 34.0], PLAY => [760.0, 566.0, 200.0, 50.0], UPDATE => [850.0, 34.0, 110.0, 30.0], STUDIO => [728.0, 34.0, 114.0, 30.0], WHOLE => [620.0, 80.0, 340.0, 20.4], r => [620.0, 104.0 + 20.0 * r as f32, 340.0, 18.6] } }

struct Launch { page: Page, dc: u64, back: Vec<u32>, fonts: [u64; 5], looks: String, folder: String, at: usize, says: (String, bool), playing: bool, /** it looks for the game */ finds: bool, bring: Option<Bring>, up: Up, /** the first lines of what is new */ news: String, /** the developer page: whether it is open, the line chosen, the first one seen */ dev: bool, row: usize, top: usize, /** the menu in the running game */ inside: bool }
unsafe impl Send for Launch {}
static IT: Mutex<Option<Launch>> = Mutex::new(None);

impl Launch {
    fn new(s: f32) -> Launch { unsafe {
        let (w, h) = ((SIZE.0 * s) as usize, (SIZE.1 * s) as usize);
        let dc = CreateCompatibleDC(0);
        let mut dots = std::ptr::null_mut();
        let map = CreateDIBSection(dc, &Info { size: 40, w: w as i32, h: -(h as i32), planes: 1, bits: 32, rest: [0; 7] }, 0, &mut dots, 0, 0);
        assert!(map != 0 && !dots.is_null(), "Windows gives no picture for the launcher");
        SelectObject(dc, map); SetBkMode(dc, 1);
        let font = |h: f32, weight: i32, name: &str| CreateFontW(-(h * s) as i32, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 4, 0, wide(name).as_ptr());
        let fonts = [font(46.0, 400, "Georgia"), font(15.0, 400, "Segoe UI"), font(16.0, 600, "Segoe UI"), font(13.0, 400, "Segoe UI"), font(22.0, 400, "Georgia")];
        let mut page = Page { w, h, s, dots };
        page.art();
        let back = std::slice::from_raw_parts(dots, w * h).to_vec();
        let read = |f: &str| std::fs::read_to_string(f).unwrap_or_default().trim_start_matches('\u{feff}').to_string();
        let folder = read("folder.txt").trim().to_string();
        Launch { page, dc, back, fonts, looks: read("looks.txt"), at: if folder.is_empty() { FIND } else { PLAY }, folder, says: (String::new(), false), playing: false, finds: false, bring: None, up: Up::Idle, news: String::new(), inside: false, dev: false, row: 1, top: 0 }
    } }
    fn text(&self, t: &str, font: usize, b: Box4, c: Rgb, how: u32) { unsafe {
        let v = b.map(|v| (v * self.page.s) as i32);
        SelectObject(self.dc, self.fonts[font]);
        SetTextColor(self.dc, c[0] as u32 | (c[1] as u32) << 8 | (c[2] as u32) << 16);
        DrawTextW(self.dc, wide(t).as_ptr(), -1, &mut Rect { left: v[0], top: v[1], right: v[0] + v[2], bottom: v[1] + v[3] }, how);
    } }
    fn draw(&mut self) {
        const LINE: u32 = 0x8924; // one line, in the middle of its height and a little over it where it must, the end of what is too long as dots; & is a plain letter
        unsafe { GdiFlush(); std::ptr::copy_nonoverlapping(self.back.as_ptr(), self.page.dots, self.back.len()); }
        if self.dev { return self.draw_dev(); }
        if self.bring.is_some() { return self.draw_bring(); }
        for p in 0..=COPY {
            let (b, here) = (place(p), p == self.at);
            if self.inside && (p == FOLDER || p >= UPDATE) { continue; }
            if here { self.page.round([b[0] - 1.5, b[1] - 1.5, b[2] + 3.0, b[3] + 3.0], 9.5, AMBER, if p == PLAY { 0.45 } else { 0.9 }); }
            if p == PLAY { self.page.round([b[0] + 1.5, b[1] + 1.5, b[2] - 3.0, b[3] - 3.0], 7.0, AMBER, if here { 1.0 } else { 0.8 }); } else { self.page.round(b, 8.0, [26.0, 30.0, 42.0], if here { 1.0 } else { 0.85 }); }
        }
        self.text("Gaslamp", 0, [398.0, 24.0, 400.0, 60.0], PALE, LINE);
        self.text("How it looks", 1, [400.0, 78.0, 210.0, 24.0], if self.at == WHOLE { AMBER } else { QUIET }, LINE);
        for (k, row) in ROWS.iter().enumerate() {
            let (b, now) = (place(k), choice(&self.looks, row));
            let (last, on) = (row.choices.len() - 1, now != Some(0));
            self.text(row.name, 2, [400.0, b[1], 210.0, b[3]], if k == self.at { AMBER } else { PALE }, LINE);
            self.text(now.map_or(if k == WHOLE { "Your own mix" } else { "Set by hand in looks.txt" }, |n| row.choices[n].0), 1, [b[0] + 40.0, b[1], b[2] - 80.0, b[3]], if on { PALE } else { QUIET }, LINE | 1);
            let dim = [70.0, 74.0, 88.0];
            self.text("\u{2039}", 4, [b[0], b[1] - 3.0, 40.0, b[3]], if now == Some(0) { dim } else { AMBER }, LINE | 1);
            self.text("\u{203a}", 4, [b[0] + b[2] - 40.0, b[1] - 3.0, 40.0, b[3]], if now == Some(last) { dim } else { AMBER }, LINE | 1);
        }
        let help = ROWS.get(self.at).map_or("", |r| r.help);
        let help = if self.news.is_empty() || self.at < FOLDER { if self.at == UPDATE { "Looks for a newer Gaslamp, only when you press it. Nothing is installed without a second press." } else if self.at == FIND { "Looks through the disks of this PC for your unpacked copy and checks that it is whole. It only reads." } else if self.at == COPY { "Copies the game into a folder of Gaslamp\u{2019}s own and plays from there. Your own copy is only read." } else if self.at == STUDIO { "What the studio left in the game: other starts, test switches, every place. It plays with a copy of your saves." } else { help } } else { &self.news };
        self.text(help, 3, [400.0, 446.0, 560.0, 48.0], QUIET, 0x810);
        if self.inside { self.text("F1, or both sticks pressed: the menu. F3, or triangle here: photo mode.", 3, [400.0, 520.0, 560.0, 24.0], QUIET, LINE); } else {
        let folder = shown(Path::new(&self.folder));
        self.text("Game folder", 2, [400.0, 496.0, 200.0, 24.0], if matches!(self.at, FOLDER | FIND | COPY) { AMBER } else { PALE }, LINE);
        self.text(if self.folder.is_empty() { "Your own unpacked copy, version 1.00" } else { &folder }, 3, [400.0, 520.0, 288.0, 24.0], QUIET, LINE);
        self.text(if self.finds { "Looking \u{2026}" } else { "Find it" }, 1, place(FIND), if self.finds { QUIET } else { PALE }, LINE | 1);
        self.text("Copy", 1, place(COPY), PALE, LINE | 1);
        self.text("Choose", 1, place(FOLDER), PALE, LINE | 1);
        self.text(match self.up { Up::Idle => "Update", Up::Looks => "Looking \u{2026}", Up::Ready => "Install", Up::Builds => "Building \u{2026}" }, 1, place(UPDATE), match self.up { Up::Ready => AMBER, Up::Idle => PALE, _ => QUIET }, LINE | 1);
        self.text("Developer", 1, place(STUDIO), PALE, LINE | 1);
        }
        self.text(if self.inside { "Go on" } else { "Play" }, 4, place(PLAY), [24.0, 18.0, 12.0], LINE | 1);
        let (says, bad) = &self.says;
        let hint = "The first minutes in a new place may stutter while the graphics driver prepares.";
        self.text(if self.inside && says.is_empty() { if crate::looks::looks().pause { "The game stands still." } else { "The game goes on behind this." } } else if says.is_empty() { hint } else { says }, 3, [400.0, 566.0, 340.0, 56.0], if *bad { [255.0, 140.0, 110.0] } else { QUIET }, 0x8810);
        unsafe { GdiFlush(); }
    }
    fn draw_bring(&mut self) {
        const LINE: u32 = 0x8924;
        let Some(it) = &self.bring else { return };
        use std::sync::atomic::Ordering::Relaxed;
        self.text("Copy the game", 0, [398.0, 40.0, 560.0, 60.0], PALE, LINE);
        self.text("Gaslamp can keep a copy of its own, so that you can put yours away. Yours is only read, never moved or changed.", 1, [400.0, 108.0, 560.0, 48.0], QUIET, 0x810);
        self.text(&format!("{}  \u{2022}  {}", gb(it.size), shown(&it.from)), 3, [400.0, 160.0, 560.0, 24.0], QUIET, LINE);
        if let Some(p) = &it.goes {
            let (all, copied, checked) = (p.all.load(Relaxed).max(1), p.copied.load(Relaxed), p.checked.load(Relaxed));
            let (what, n) = if checked == 0 && copied < all { ("Copying", copied) } else { ("Checking the copy", checked) };
            self.text(&format!("{what}: {} of {}", gb(n), gb(it.size)), 1, [400.0, 220.0, 560.0, 26.0], PALE, LINE);
            self.page.round([400.0, 252.0, 560.0, 14.0], 7.0, [26.0, 30.0, 42.0], 1.0);
            self.page.round([400.0, 252.0, (560.0 * n as f32 / all as f32).max(14.0), 14.0], 7.0, AMBER, 0.9);
            self.text("Esc stops it. What is there already stays, and the next time it goes on from there.", 3, [400.0, 280.0, 560.0, 24.0], QUIET, LINE);
        } else {
            for k in 0..=it.places.len() {
                let (b, here) = (Self::spot(k), k == it.row);
                if here { self.page.round([b[0] - 1.5, b[1] - 1.5, b[2] + 3.0, b[3] + 3.0], 9.5, AMBER, 0.9); }
                self.page.round(b, 8.0, [26.0, 30.0, 42.0], if here { 1.0 } else { 0.85 });
            }
            for k in 0..=it.places.len() {
                let b = Self::spot(k);
                let (words, right, good) = match it.places.get(k) { Some(p) => (format!("Copy to {}", shown(&p.at)), if p.fits(it.size) { format!("{} free", gb(p.free)) } else { format!("only {} free", gb(p.free)) }, p.fits(it.size)), None => ("Copy nothing, play from where it is".into(), String::new(), true) };
                self.text(&words, 1, [b[0] + 14.0, b[1], 400.0, b[3]], if good { PALE } else { QUIET }, LINE);
                self.text(&right, 1, [b[0] + 420.0, b[1], 126.0, b[3]], if good { AMBER } else { QUIET }, LINE | 2);
            }
            self.text("Up and down choose, Enter takes it, Esc goes back.", 3, [400.0, 520.0, 560.0, 24.0], QUIET, LINE);
        }
        let (says, bad) = &self.says;
        self.text(says, 3, [400.0, 556.0, 560.0, 60.0], if *bad { [255.0, 140.0, 110.0] } else { QUIET }, 0x8810);
        unsafe { GdiFlush(); }
    }
    fn spot(k: usize) -> Box4 { [400.0, 200.0 + 38.0 * k as f32, 560.0, 32.0] }
    /// A box to type in (`typed`).
    fn draw_words(&mut self, t: &[String; 2]) {
        const LINE: u32 = 0x8824;
        unsafe { GdiFlush(); std::ptr::copy_nonoverlapping(self.back.as_ptr(), self.page.dots, self.back.len()); }
        self.text(&t[0], 0, [398.0, 170.0, 560.0, 60.0], PALE, LINE);
        self.page.round([398.5, 258.5, 563.0, 63.0], 9.5, AMBER, 0.9);
        self.page.round([400.0, 260.0, 560.0, 60.0], 8.0, [26.0, 30.0, 42.0], 1.0);
        self.text(&format!("{}_", t[1]), 0, [418.0, 260.0, 524.0, 58.0], PALE, LINE);
        self.text("Type it and press Enter. Esc goes back.", 1, [400.0, 336.0, 560.0, 26.0], QUIET, LINE);
        self.text("With a controller: up and down change the letter, right adds one, left takes one away, cross when done.", 1, [400.0, 362.0, 560.0, 60.0], QUIET, 0x810);
        unsafe { GdiFlush(); }
    }
    fn draw_dev(&mut self) {
        const LINE: u32 = 0x8824;
        let all = crate::studio::lines(self.inside);
        self.row = self.row.min(all.len() - 1);
        self.top = self.top.clamp((self.row + 2).saturating_sub(LINES), self.row.saturating_sub(1)).min(all.len().saturating_sub(LINES));
        for (k, l) in all.iter().enumerate().skip(self.top).take(LINES) {
            let (b, here) = (line(k - self.top), k == self.row);
            if l.does == crate::studio::Does::Nothing { continue; }
            if here { self.page.round([b[0] - 1.5, b[1] - 1.5, b[2] + 3.0, b[3] + 3.0], 9.5, AMBER, 0.9); }
            self.page.round(b, 8.0, [26.0, 30.0, 42.0], if here { 1.0 } else { 0.85 });
        }
        self.text("Developer", 0, [398.0, 18.0, 400.0, 56.0], PALE, LINE);
        for (k, l) in all.iter().enumerate().skip(self.top).take(LINES) {
            let b = line(k - self.top);
            if l.does == crate::studio::Does::Nothing { self.text(l.name, 2, [b[0], b[1] + 3.0, b[2], b[3]], AMBER, LINE); continue; }
            self.text(l.name, 1, [b[0] + 14.0, b[1], 400.0, b[3]], PALE, LINE);
            self.text(crate::studio::state(l.does), 1, [b[0] + 420.0, b[1], 126.0, b[3]], AMBER, LINE | 2);
        }
        if self.top > 0 { self.text("\u{2039}", 4, [964.0, 92.0, 20.0, 30.0], AMBER, LINE | 1); }
        if self.top + LINES < all.len() { self.text("\u{203a}", 4, [964.0, 454.0, 20.0, 30.0], AMBER, LINE | 1); }
        let head = all[..self.row].iter().rposition(|l| l.does == crate::studio::Does::Nothing).map_or("", |h| all[h].note);
        let note = all[self.row].note;
        self.text(if note.is_empty() { head } else { note }, 3, [400.0, 494.0, 560.0, 24.0], QUIET, LINE);
        let how = if self.inside { "Up and down choose, left and right jump a part, cross does it, circle closes." } else { "Up and down choose, left and right jump a part, Enter starts, Esc goes back." };
        self.text(how, 3, [400.0, 520.0, 560.0, 24.0], QUIET, LINE);
        let (says, bad) = &self.says;
        let hint = match (self.inside, crate::studio::copied()) { (false, _) => "Plays with a copy of your saves (dev-saves), so nothing you do there touches the real ones. After a place is chosen, load your hunter; the way there begins by itself.", (true, true) => "This game plays with a copy of your saves.", _ => "Places are listed when the game is started with Developer in the launcher: then it plays with a copy of your saves." };
        self.text(if says.is_empty() { hint } else { says }, 3, [400.0, 556.0, 560.0, 60.0], if *bad { [255.0, 140.0, 110.0] } else { QUIET }, 0x8810);
        unsafe { GdiFlush(); }
    }
    fn walk(&mut self, by: i32, parts: bool) { let l = crate::studio::lines(self.inside); self.row = if parts { crate::studio::part(&l, self.row, by) } else { crate::studio::next(&l, self.row, by) }; }
    fn does(&self) -> crate::studio::Does { crate::studio::lines(self.inside).get(self.row).map_or(crate::studio::Does::Nothing, |l| l.does) }
    fn line_at(&self, x: f32, y: f32) -> Option<usize> {
        let l = crate::studio::lines(self.inside);
        (0..LINES).find(|k| { let b = line(*k); x >= b[0] && y >= b[1] && x < b[0] + b[2] && y < b[1] + b[3] }).map(|k| k + self.top).filter(|k| l.get(*k).is_some_and(|l| l.does != crate::studio::Does::Nothing))
    }
    fn step(&mut self, by: i32) {
        if self.at >= FOLDER { return; }
        let n = ROWS[self.at].choices.len() as i32;
        let to = choice(&self.looks, &ROWS[self.at]).map_or(if self.at == WHOLE && by > 0 { 1 } else { 0 }, |c| (c as i32 + by).clamp(0, n - 1));
        // settings made by hand are not lost with one press
        let mine = (self.at == WHOLE && choice(&self.looks, &ROWS[WHOLE]).is_none() && std::env::var_os("BB_LOOKS").is_none()).then(|| {
            // and the one kept before it stays too, unless it is the same
            if std::fs::read_to_string("looks-mine.txt").is_ok_and(|t| t != self.looks) { std::fs::rename("looks-mine.txt", "looks-mine-before.txt")?; }
            std::fs::write("looks-mine.txt", &self.looks)
        });
        if let Some(Err(e)) = mine { self.says = (format!("Your own mix cannot be kept in looks-mine.txt, so nothing was changed: {e}"), true); return; }
        self.looks = choose(&self.looks, self.at, to as usize);
        let now = !self.inside || crate::looks::change(&self.looks);
        if self.inside && std::env::var_os("BB_LOOKS").is_some() { return; } // a run with settings of its own does not write them down
        self.says = match std::fs::write("looks.txt", &self.looks) { Ok(()) if !now => ("Some of this counts from the next start.".into(), false), Ok(()) => Default::default(), Err(e) => (format!("looks.txt cannot be written: {e}"), true) };
    }
    /// This folder is the game from now on; the note says what is unusual about it.
    fn takes(&mut self, (p, note): (PathBuf, String)) {
        let p = p.to_string_lossy().into_owned();
        self.says = match std::fs::write("folder.txt", &p) { Ok(()) => { self.folder = p; self.at = PLAY; (if note.is_empty() { "Found and checked. Press Play.".into() } else { note }, false) } Err(e) => (format!("folder.txt cannot be written: {e}"), true) };
    }
    fn part(&self, x: f32, y: f32) -> Option<usize> { (0..=if self.inside { PLAY } else { COPY }).find(|p| { let b = place(*p); x >= b[0] && y >= b[1] && x < b[0] + b[2] && y < b[1] + b[3] }) }
}

// ---- the menu in the game
static OPEN: AtomicBool = AtomicBool::new(false);
/// Goes up with each change of what is to be seen.
static SEEN: AtomicU32 = AtomicU32::new(0);
/// Something else that is drawn here has changed.
pub fn again() { SEEN.fetch_add(1, Relaxed); }
pub fn open() -> bool { OPEN.load(Relaxed) }
/// Whether what is open is the developer page.
static DEV: AtomicBool = AtomicBool::new(false);
pub fn toggle() { if !OPEN.fetch_xor(true, Relaxed) { DEV.store(false, Relaxed); } SEEN.fetch_add(1, Relaxed); }
/// F4: the developer page, also from the other one.
pub fn studio() { let was = DEV.swap(true, Relaxed); if open() && was { toggle(); } else { OPEN.store(true, Relaxed); SEEN.fetch_add(1, Relaxed); } }
/// F2: the next kind of numbers over the picture; kept as if chosen in the menu.
pub fn numbers() {
    let mut it = IT.lock().unwrap();
    let text = it.as_ref().filter(|i| i.inside).map_or_else(crate::looks::text, |i| i.looks.clone());
    let row = ROWS.iter().position(|r| r.choices[0].1[0].0 == "numbers").unwrap();
    let text = choose(&text, row, (crate::looks::looks().numbers as usize + 1) % ROWS[row].choices.len());
    crate::looks::change(&text);
    if std::env::var_os("BB_LOOKS").is_none() { let _ = std::fs::write("looks.txt", &text); }
    if let Some(i) = it.as_mut() { i.looks = text; }
    SEEN.fetch_add(1, Relaxed);
}
/// Every look at the controller passes here. True while the menu is open: then the title gets nothing of it.
pub fn buttons(b: u32) -> bool {
    static WAS: AtomicU32 = AtomicU32::new(0);
    static LET: AtomicBool = AtomicBool::new(false);
    let new = b & !WAS.swap(b, Relaxed);
    if crate::typed::on() { LET.store(true, Relaxed); crate::typed::buttons(new); return true; }
    if b & 6 == 6 && new & 6 != 0 { toggle(); LET.store(true, Relaxed); return true; }
    // what closed the menu is not to reach the title as well, until it is let go
    if !open() { if b == 0 { LET.store(false, Relaxed); } return LET.load(Relaxed); }
    LET.store(true, Relaxed);
    if new & 0x1000 != 0 && !DEV.load(Relaxed) { toggle(); crate::dev::photo(); return true; }
    if new & 0x60f0 == 0 { return true; }
    if new & 0x2000 != 0 { toggle(); return true; }
    let mut it = IT.lock().unwrap();
    let Some(it) = it.as_mut() else { return true };
    if DEV.load(Relaxed) {
        use crate::studio::Does;
        for (b, by, parts) in [(0x10, -1, false), (0x40, 1, false), (0x80, -1, true), (0x20, 1, true)] { if new & b != 0 { it.walk(by, parts); } }
        if new & 0x4000 != 0 { match it.does() {
            Does::Switch(k) => crate::dev::key(k),
            Does::Numbers => { std::thread::spawn(numbers); } // it needs what we hold here
            Does::Place(p) => { crate::dev::go(p); toggle(); }
            Does::Menu(m) => { crate::dev::menu(m); toggle(); }
            Does::Back => toggle(),
            _ => {}
        } }
        SEEN.fetch_add(1, Relaxed);
        return true;
    }
    let at = it.at.min(FOLDER); // here FOLDER stands for Go on
    if new & 0x10 != 0 { it.at = below(at, -1, FOLDER); }
    if new & 0x40 != 0 { it.at = below(at, 1, FOLDER); }
    if it.at >= FOLDER { it.at = PLAY; }
    if new & 0x80 != 0 { it.step(-1); }
    if new & 0x20 != 0 { it.step(1); }
    if new & 0x4000 != 0 { if it.at == PLAY { toggle(); } else { it.step(1); } }
    if new & 0xa0 != 0 && ROWS.get(it.at).is_some_and(|r| r.name == "Screen") { crate::screen::whole_screen(chosen(&it.looks, "full").is_some()); }
    SEEN.fetch_add(1, Relaxed);
    true
}
/// How many bytes the menu may have: at most twice the page across and down.
pub const MOST: u64 = (SIZE.0 * SIZE.1 * 16.0) as u64;
/// If the menu is open: its width and height, how wide the page is and how much of its left side stays away: the lamp, so that
/// the scene is seen while it changes. It is drawn into `to` when anything of it has changed.
pub fn panel(room: (u32, u32), to: Option<*mut u32>) -> Option<[u32; 4]> {
    static LAST: Mutex<(u32, u32, u32)> = Mutex::new((u32::MAX, 0, 0));
    let typed = crate::typed::shown();
    if !open() && typed.is_none() { return None; }
    let to = to?;
    let s = (room.1 as f32 * 0.72 / SIZE.1).min(room.0 as f32 * 0.94 / SIZE.0).min(2.0);
    if s < 0.3 { return None; }
    let mut it = IT.lock().unwrap();
    let it = it.get_or_insert_with(|| Launch::new(s));
    if it.page.s != s || !it.inside {
        let (looks, at) = if it.inside { (it.looks.clone(), it.at) } else { (crate::looks::text(), 0) };
        let new = Launch::new(s);
        *it = Launch { looks, at, inside: true, ..new };
        SEEN.fetch_add(1, Relaxed);
    }
    it.dev = DEV.load(Relaxed);
    let now = (SEEN.load(Relaxed), room.0, room.1);
    let mut last = LAST.lock().unwrap();
    if *last != now { *last = now; if let Some(t) = &typed { it.draw_words(t) } else { it.draw() } unsafe { std::ptr::copy_nonoverlapping(it.page.dots, to, it.page.w * it.page.h); } }
    let away = (it.page.w as f32 * 0.37) as u32;
    Some([it.page.w as u32 - away, it.page.h as u32, it.page.w as u32, away])
}

fn folder(w: u64) {
    let (mut path, title) = ([0u16; 1024], wide("The folder of your own copy, with eboot.bin in it"));
    let some = unsafe { OleInitialize(0); let i = SHBrowseForFolderW(&Browse { owner: w, root: 0, name: path.as_mut_ptr(), title: title.as_ptr(), flags: 0x241, call: 0, with: 0, image: 0 }); let r = i != 0 && SHGetPathFromIDListW(i, path.as_mut_ptr()) != 0; if i != 0 { CoTaskMemFree(i); } r };
    if !some { return; }
    let p = String::from_utf16_lossy(&path[..path.iter().position(|c| *c == 0).unwrap_or(0)]);
    let r = crate::find::near(Path::new(&p));
    let good = r.is_ok();
    { let mut it = IT.lock().unwrap(); let it = it.as_mut().unwrap(); match r { Ok(f) => it.takes(f), Err(e) => it.says = (e, true) } }
    if good { ask(w); }
}
/// Opens the page for copying: how large the game is and where it would fit is found out beside the window.
fn ask(w: u64) {
    let (from, note) = { let mut it = IT.lock().unwrap(); let it = it.as_mut().unwrap();
        if it.playing || it.finds { return; }
        if it.folder.is_empty() { it.at = FIND; it.says = ("First press Find it, or choose the folder of your own copy.".into(), true); return; }
        // what is unusual about the copy is still to be read there
        let note = std::mem::replace(&mut it.says, ("Looking how large it is \u{2026}".into(), false));
        it.finds = true;
        (PathBuf::from(it.folder.trim()), if note.0.starts_with("Found, but") { note } else { Default::default() }) };
    std::thread::spawn(move || {
        let r = crate::bring::files(&from).map(|l| (l.iter().map(|f| f.1).sum::<u64>(), crate::bring::places()));
        if let Some(it) = IT.lock().unwrap().as_mut() {
            it.finds = false;
            match r {
                Ok((_, places)) if places.iter().any(|p| p.at == from) => it.says = ("This is Gaslamp\u{2019}s own copy already.".into(), false),
                Ok((size, places)) => { it.says = note; it.bring = Some(Bring { row: places.iter().position(|p| p.fits(size)).unwrap_or(places.len()), from, size, places, goes: None }); }
                Err(e) => it.says = (e, true),
            }
        }
        unsafe { PostMessageW(w, TOLD, 0, 0); }
    });
}
/// The line chosen on that page.
fn bring(w: u64) {
    use std::sync::atomic::Ordering::Relaxed;
    let (from, to, p) = { let mut it = IT.lock().unwrap(); let it = it.as_mut().unwrap();
        let Some(b) = &mut it.bring else { return };
        if b.goes.is_some() { return; }
        let Some(to) = b.places.get(b.row) else { it.bring = None; it.at = PLAY; return };
        if !to.fits(b.size) { it.says = (format!("There is not enough room: it needs {} and a little more.", gb(b.size)), true); return; }
        let p = std::sync::Arc::new(crate::bring::Progress::default());
        b.goes = Some(p.clone()); it.says = Default::default();
        (b.from.clone(), to.at.clone(), p) };
    crate::early::stop();
    let (done, seen) = (std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)), p.clone());
    let end = done.clone();
    std::thread::spawn(move || while !end.load(Relaxed) { std::thread::sleep(std::time::Duration::from_millis(200)); unsafe { PostMessageW(w, TOLD, 0, 0); } });
    std::thread::spawn(move || {
        let r = crate::bring::copy(&from, &to, &seen);
        done.store(true, Relaxed);
        if let Some(it) = IT.lock().unwrap().as_mut() { match r {
            Ok(to) => { it.bring = None; it.takes((to, "Copied and checked. Press Play. Your own copy is where it was.".into())); }
            Err(e) => { if let Some(b) = &mut it.bring { b.goes = None; } it.says = (e.clone(), !e.starts_with("Stopped")); }
        } }
        unsafe { PostMessageW(w, TOLD, 0, 0); }
    });
}
/// Looks for the game on all disks, beside the window.
fn find(w: u64) {
    { let mut it = IT.lock().unwrap(); let it = it.as_mut().unwrap(); if it.finds || it.playing || it.bring.is_some() { return; } (it.finds, it.says) = (true, ("Looking for your copy \u{2026}".into(), false)); }
    std::thread::spawn(move || {
        let tell = |n: usize| { if let Some(it) = IT.lock().unwrap().as_mut() { it.says = (format!("Looking for your copy \u{2026} {n} folders so far."), false); } unsafe { PostMessageW(w, TOLD, 0, 0); } };
        let r = crate::find::search(crate::find::disks(), std::time::Duration::from_secs(180), tell);
        let good = r.is_ok();
        if let Some(it) = IT.lock().unwrap().as_mut() { it.finds = false; match r { Ok(f) => it.takes(f), Err(e) => it.says = (e, true) } }
        if good { ask(w); }
        unsafe { PostMessageW(w, TOLD, 0, 0); }
    });
}
fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? { let e = e?; let t = to.join(e.file_name()); if e.file_type()?.is_dir() { copy(&e.path(), &t)?; } else { std::fs::copy(e.path(), t)?; } }
    Ok(())
}
/// Starts the game as a program of its own; the saves are copied first, and it does not start if that fails.
fn start(what: crate::studio::Does) -> Result<std::process::Child, String> {
    use crate::studio::Does;
    let mut saves = std::env::var_os("BB_SAVES").map_or(PathBuf::from("play-saves"), PathBuf::from);
    let mut more: Vec<(&str, String)> = vec![];
    if what != Does::Nothing {
        // the developer page plays with a copy, made anew each time
        let own = PathBuf::from("dev-saves");
        if saves != own && own.is_dir() { std::fs::remove_dir_all(&own).map_err(|e| format!("The copy from before cannot be cleared: {e}"))?; }
        if saves != own && saves.is_dir() { copy(&saves, &own).map_err(|e| format!("The saves could not be copied: {e}"))?; }
        saves = own;
        more.push(("BB_STUDIO", "1".into()));
        match what { Does::Start(s) => more.push(("BB_BOOT", s.into())), Does::View => more.push(("BB_VIEW", "1".into())), Does::Menus => more.push(("BB_VIEW", "menus".into())), Does::Place(p) => more.push(("BB_GOTO", p.to_string())), _ => {} }
    }
    let t = unsafe { let mut t = [0u16; 8]; GetLocalTime(&mut t); format!("{}-{:02}-{:02}-{:02}{:02}{:02}", t[0], t[1], t[3], t[4], t[5], t[6]) };
    if what == Does::Nothing && saves.is_dir() { copy(&saves, &Path::new("play-saves-kept").join(t)).map_err(|e| format!("The saves could not be copied first: {e}"))?; }
    std::fs::create_dir_all("logs").map_err(|e| format!("logs: {e}"))?;
    let _ = std::fs::rename("logs/play.txt", "logs/play-before.txt");
    let log = std::fs::File::create("logs/play.txt").map_err(|e| format!("logs/play.txt: {e}"))?;
    let also = log.try_clone().map_err(|e| e.to_string())?;
    use std::os::windows::process::CommandExt;
    std::env::current_exe().and_then(|me| std::process::Command::new(me).arg("play").envs(more).env("BB_SAVES", &saves).stdin(std::process::Stdio::null()).stdout(log).stderr(also).creation_flags(0x0800_0000).spawn()).map_err(|e| format!("It does not start: {e}"))
}
fn play(w: u64, what: crate::studio::Does) {
    let mut it = IT.lock().unwrap(); let it = it.as_mut().unwrap();
    if it.playing { return; }
    if it.up == Up::Builds { it.says = ("The new version is being built. Play as soon as that is done.".into(), false); return; }
    if !Path::new(it.folder.trim()).join("eboot.bin").is_file() { it.at = FIND; it.says = ("First press Find it, or choose the folder of your own copy.".into(), true); return; }
    crate::early::stop();
    match start(what) {
        Err(e) => it.says = (e, true),
        Ok(mut c) => {
            (it.playing, it.says) = (true, ("The game is starting. This window comes back when it ends.".into(), false));
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(2));
                let early = c.try_wait().ok().flatten();
                if early.is_none() { unsafe { ShowWindow(w, 0) }; }
                let good = c.wait().is_ok_and(|s| s.success());
                let log = std::fs::read("logs/play.txt").map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
                let why = log.lines().rev().find(|l| ["STOP", "CRASH", "GAP"].iter().any(|k| l.starts_with(k))).unwrap_or("").to_string();
                { let mut it = IT.lock().unwrap(); let it = it.as_mut().unwrap(); it.playing = false; it.says = if good { Default::default() } else { (format!("It stopped by itself. {why}\nMore in logs\\play.txt"), true) }; }
                unsafe { PostMessageW(w, ENDED, 0, 0); }
            });
        }
    }
}
/// The first press looks, the second one installs. Both take a while and run beside the window.
fn update(w: u64) {
    use crate::update::{self as up, Look};
    let mut it = IT.lock().unwrap(); let it = it.as_mut().unwrap();
    if it.playing { it.says = ("First end the game, then update.".into(), true); return; }
    let installs = match it.up { Up::Idle => false, Up::Ready => true, _ => return };
    if installs {
        // Windows does not let a program that runs be replaced; Play.cmd starts a copy
        if std::env::current_exe().is_ok_and(|p| p.components().any(|c| c.as_os_str() == "target")) { it.says = ("Start Gaslamp with Play.cmd, then it can update.".into(), true); return; }
        crate::early::stop();
        (it.up, it.says) = (Up::Builds, ("The new version is being built. This takes some minutes.".into(), false));
    } else { (it.up, it.says, it.news) = (Up::Looks, Default::default(), String::new()); }
    std::thread::spawn(move || {
        let here = Path::new(".");
        let (next, says, news) = if installs { match up::install(here, up::cargo) {
            Ok(()) => (Up::Idle, ("Updated. Close this window and start Play.cmd again.".to_string(), false), String::new()),
            Err(e) => (Up::Idle, (e, true), String::new()),
        } } else { match up::look(here, up::SOURCE) {
            Ok(Look::Newest) => (Up::Idle, ("You have the newest version.".into(), false), String::new()),
            Ok(_) if up::builder().is_none() => (Up::Idle, ("There is something new, but building it needs Rust, which is not installed. See the readme.".into(), true), String::new()),
            Ok(Look::CutOff) => (Up::Ready, ("The last update was cut off. Press Install to finish it.".into(), false), String::new()),
            Ok(Look::New(n, lines)) => (Up::Ready, (format!("There is something new: {n} change{}. Press Install to fetch and build it.", if n == 1 { "" } else { "s" }), false),
                lines.iter().map(|l| if l.chars().count() > 84 { format!("\u{2022} {}\u{2026}", l.chars().take(83).collect::<String>()) } else { format!("\u{2022} {l}") }).collect::<Vec<_>>().join("\n")),
            Err(e) => (Up::Idle, (e, true), String::new()),
        } };
        if let Some(it) = IT.lock().unwrap().as_mut() { (it.up, it.says, it.news) = (next, says, news); }
        unsafe { PostMessageW(w, TOLD, 0, 0); }
    });
}
fn does(w: u64) {
    use crate::studio::Does;
    let what = IT.lock().unwrap().as_ref().unwrap().does();
    match what { Does::Back => IT.lock().unwrap().as_mut().unwrap().dev = false, Does::Start(_) | Does::View | Does::Menus | Does::Place(_) => play(w, what), _ => {} }
}
fn go(w: u64, part: usize) { match part { STUDIO => { let mut it = IT.lock().unwrap(); let it = it.as_mut().unwrap(); (it.dev, it.says) = (true, Default::default()); } FOLDER => folder(w), FIND => find(w), COPY => ask(w), PLAY => play(w, crate::studio::Does::Nothing), UPDATE => update(w), _ => IT.lock().unwrap().as_mut().unwrap().step(1) } }

extern "system" fn message(w: u64, m: u32, a: u64, b: i64) -> i64 {
    let again = || unsafe { InvalidateRect(w, std::ptr::null(), 0); };
    let point = || { let it = IT.lock().unwrap(); let it = it.as_ref().unwrap(); let (x, y) = ((b & 0xffff) as i16 as f32 / it.page.s, (b >> 16 & 0xffff) as i16 as f32 / it.page.s); (it.part(x, y), x) };
    match m {
        0x0f => unsafe {
            let mut p = [0u64; 10];
            let dc = BeginPaint(w, &mut p);
            if let Some(it) = IT.lock().unwrap().as_mut() { it.draw(); BitBlt(dc, 0, 0, it.page.w as i32, it.page.h as i32, it.dc, 0, 0, 0x00cc_0020); }
            EndPaint(w, &p);
            0
        },
        0x14 => 1,
        0x200 | 0x201 | 0x20a | 0x100 if IT.lock().unwrap().as_ref().unwrap().dev => {
            let (_, x) = point();
            let mut act = false;
            { let mut it = IT.lock().unwrap(); let it = it.as_mut().unwrap();
              let here = it.line_at(x, (b >> 16 & 0xffff) as i16 as f32 / it.page.s);
              match m {
                0x200 => { unsafe { SetCursor(LoadCursorW(0, if here.is_some() { 32649 } else { 32512 })); } return 0; }
                0x201 => if let Some(k) = here { it.row = k; act = true; },
                0x20a => for _ in 0..3 { it.walk(if (a >> 16) as i16 > 0 { -1 } else { 1 }, false); },
                _ => match a { 0x26 => it.walk(-1, false), 0x28 => it.walk(1, false), 0x25 => it.walk(-1, true), 0x27 => it.walk(1, true), 0x0d => act = true, 0x1b => it.dev = false, _ => {} },
              } }
            if act { does(w); }
            again();
            0
        }
        0x200 | 0x201 | 0x100 if IT.lock().unwrap().as_ref().unwrap().bring.is_some() => {
            let (_, x) = point();
            let mut act = false;
            { let mut it = IT.lock().unwrap(); let it = it.as_mut().unwrap(); let y = (b >> 16 & 0xffff) as i16 as f32 / it.page.s;
              let b = it.bring.as_mut().unwrap();
              let last = b.places.len();
              let here = (0..=last).find(|k| { let p = Launch::spot(*k); b.goes.is_none() && x >= p[0] && y >= p[1] && x < p[0] + p[2] && y < p[1] + p[3] });
              match (m, a) {
                (0x200, _) => { unsafe { SetCursor(LoadCursorW(0, if here.is_some() { 32649 } else { 32512 })); } match here { Some(k) if k != b.row => b.row = k, _ => return 0 } }
                (0x201, _) => if let Some(k) = here { b.row = k; act = true; },
                (_, 0x26) => b.row = b.row.saturating_sub(1),
                (_, 0x28) => b.row = (b.row + 1).min(last),
                (_, 0x0d) => act = true,
                (_, 0x1b) => match &b.goes { Some(p) => p.stop.store(true, std::sync::atomic::Ordering::Relaxed), None => { it.bring = None; it.says = Default::default(); } },
                _ => {}
              } }
            if act { bring(w); }
            again();
            0
        }
        0x200 => { // the mouse goes over a part
            let (p, _) = point();
            unsafe { SetCursor(LoadCursorW(0, if p.is_some() { 32649 } else { 32512 })); }
            let moved = p.is_some_and(|p| { let mut it = IT.lock().unwrap(); let it = it.as_mut().unwrap(); std::mem::replace(&mut it.at, p) != p });
            if moved { again(); }
            0
        }
        0x201 => {
            let (p, x) = point();
            if let Some(p) = p {
                IT.lock().unwrap().as_mut().unwrap().at = p;
                if p < FOLDER { let b = place(p); IT.lock().unwrap().as_mut().unwrap().step(if x < b[0] + b[2] / 2.0 { -1 } else { 1 }); } else { go(w, p); }
                again();
            }
            0
        }
        0x100 => {
            let at = IT.lock().unwrap().as_ref().unwrap().at;
            let to = |p: usize| IT.lock().unwrap().as_mut().unwrap().at = p;
            match a { 0x26 => to(below(at, -1, COPY)), 0x28 => to(below(at, 1, COPY)), 0x25 => IT.lock().unwrap().as_mut().unwrap().step(-1), 0x27 => IT.lock().unwrap().as_mut().unwrap().step(1), 0x0d => go(w, at), 0x1b => unsafe { PostQuitMessage(0) }, _ => {} }
            again();
            0
        }
        ENDED => { unsafe { ShowWindow(w, 5); SetForegroundWindow(w); } again(); 0 }
        TOLD => { again(); 0 }
        2 => { unsafe { PostQuitMessage(0) }; 0 }
        _ => unsafe { DefWindowProcW(w, m, a, b) },
    }
}
/// The folder all our files are in: the first from the program upwards that holds looks.txt or Play.cmd, else the program's own.
fn home() {
    let here = |p: &Path| p.join("looks.txt").is_file() || p.join("Play.cmd").is_file();
    if here(Path::new(".")) { return; }
    if let Ok(me) = std::env::current_exe() { let up: Vec<&Path> = me.ancestors().skip(1).take(4).collect(); if let Some(p) = up.iter().find(|p| here(p)).or(up.first()) { let _ = std::env::set_current_dir(p); } }
}
pub fn go_on(picture: Option<&str>) -> Result<(), String> {
    home(); crate::update::settings_back(Path::new("."));
    if let Some(f) = picture {
        let mut it = Launch::new(1.6);
        it.dev = std::env::var_os("BB_STUDIO").is_some();
        (it.at, it.folder) = (1, "D:/Games/my own copy".into()); // nobody's real folder in a picture that is shown around
        it.draw();
        let dots = unsafe { std::slice::from_raw_parts(it.page.dots, it.page.w * it.page.h) };
        let rows: Vec<u8> = dots.chunks(it.page.w).flat_map(|r| std::iter::once(0).chain(r.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]))).collect();
        return std::fs::write(f, crate::draw::png(it.page.w as u32, it.page.h as u32, &rows)).map_err(|e| format!("{f}: {e}"));
    }
    unsafe {
        FreeConsole();
        SetProcessDpiAwarenessContext(-4);
        let s = (GetDpiForSystem() as f32 / 96.0).min(GetSystemMetrics(1) as f32 * 0.88 / SIZE.1);
        *IT.lock().unwrap() = Some(Launch::new(s));
        let (instance, name) = (GetModuleHandleW(std::ptr::null()), wide("gaslamp-launcher"));
        let icon = |n: i32| LoadImageW(instance, 1, 1, GetSystemMetrics(n), GetSystemMetrics(n), 0);
        RegisterClassExW(&Class { size: size_of::<Class>() as u32, style: 0, f: message, more: [0; 2], instance, icon: icon(11), cursor: 0, brush: 0, menu: 0, name: name.as_ptr(), small: icon(49) });
        const STYLE: u32 = 0x00ca_0000; // a frame that keeps its size
        let mut r = Rect { left: 0, top: 0, right: (SIZE.0 * s) as i32, bottom: (SIZE.1 * s) as i32 };
        AdjustWindowRectEx(&mut r, STYLE, 0, 0);
        let (cx, cy) = (r.right - r.left, r.bottom - r.top);
        let w = CreateWindowExW(0, name.as_ptr(), wide("Gaslamp").as_ptr(), STYLE, (GetSystemMetrics(0) - cx) / 2, (GetSystemMetrics(1) - cy) / 2, cx, cy, 0, 0, instance, 0);
        if w == 0 { return Err("Windows gives no window".into()); }
        ShowWindow(w, 5); SetForegroundWindow(w);
        crate::early::launcher(&IT.lock().unwrap().as_ref().unwrap().folder);
        let mut m = [0u64; 6];
        while GetMessageW(&mut m, 0, 0, 0) > 0 { DispatchMessageW(&m); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_into_the_text() {
        let t = "# How it looks\nheight=1440     # rows\nupscale=2160    # ours\nfilter=16\nstretch=1\nrays=3          # rays\n# frames=60     # experiment\n# width=3440    # wide\n";
        let now = |t: &str| ROWS.iter().map(|r| choice(t, r)).collect::<Vec<_>>();
        let row = |k: usize, v: [usize; 16]| -> Vec<Option<usize>> { v.map(Some).into_iter().chain([Some(0), (k < 2).then_some(k)]).collect() };
        assert_eq!(now(t), row(9, [2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
        let a = choose(t, 6, 1);
        assert!(a.contains("\nframes=60     # experiment\n") && now(&a)[6] == Some(1), "{a}");
        let a = choose(&a, 0, 0); // without upscaling there are no pictures in between
        assert_eq!(now(&a), row(9, [0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), "{a}");
        assert_eq!(now(&choose(&a, 0, 2)), now(t));
        let a = choose(&choose(t, 5, 1), 0, 3);
        assert!(value(&a, "width") == Some("5120") && now(&a)[5] == Some(1), "{a}");
        let a = choose(&choose(t, 1, 0), 2, 2); // fog brings all rays with it, and they take it away again
        assert_eq!(now(&a)[1..3], [Some(3), Some(2)], "{a}");
        assert_eq!(now(&choose(&a, 1, 1))[1..3], [Some(1), Some(0)]);
        assert_eq!(put("height=1440 filter=16 # x\n", "height", Some("2160")), "height=2160 filter=16 # x\n");
        assert_eq!(now(""), [Some(0); 18]);
        let mut way = vec![WHOLE]; while way.len() < 20 { way.push(below(*way.last().unwrap(), 1, FOLDER)); }
        assert_eq!(way[..3], [WHOLE, 0, 1]); assert_eq!(way[17..], [16, FOLDER, FOLDER]); assert!(way[1..19].iter().zip(&way).all(|(b, a)| below(*b, -1, FOLDER) == *a));
        for (k, pace) in [(1, 0), (2, 2)] { let a = now(&choose("frames=60", WHOLE, k)); assert_eq!((a[WHOLE], a[6]), (Some(k), Some(pace))); }
        // all at once and back, and what it does not name stays
        let a = choose("mouse=25\nnumbers=1\n", WHOLE, 1);
        assert_eq!(now(&a), row(1, [2, 3, 2, 1, 1, 0, 0, 1, 1, 0, 2, 1, 1, 0, 1, 1]), "{a}");
        assert_eq!(now(&choose(&a, WHOLE, 0)), row(0, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 1, 0]));
        assert_eq!((now(&choose(&a, 0, 1))[COMPASS], now(&choose("", COMPASS, 1))[0]), (Some(0), Some(2)), "the compass needs a layer of its own too");
        assert_eq!(now(&choose("", TRIGGERS, 1))[11..17], [1, 0, 0, 0, 0, 1].map(Some), "the hints show where the buttons went");
        let a = choose("height=1440\n", 6, 2);
        assert!(a.contains("pace=60") && !a.contains("upscale") && now(&choose(&a, 0, 3))[6] == Some(2) && now(&choose(&a, 6, 1))[6] == Some(1) && now(&choose(&a, 6, 0))[6] == Some(0), "{a}");
        let a = choose(t, 3, 1);
        assert!(a.contains("smear=0") && now(&a)[3] == Some(1) && now(&choose(&a, 3, 0)) == now(t), "{a}");
        let a = choose(t, 4, 1);
        assert!(a.contains("fringe=0") && now(&a)[4] == Some(1) && now(&choose(&a, 4, 0)) == now(t), "{a}");
        let a = choose("", 7, 2); // what lies over the scene can only be moved where it has a layer of its own
        assert_eq!((now(&a)[0], now(&a)[7], now(&choose(&a, 0, 1))[7]), (Some(2), Some(2), Some(0)), "{a}");
        assert_eq!(now("height=1800")[0], None);
        assert_eq!(now(&choose("", 0, 2))[0], Some(2));
    }
}
