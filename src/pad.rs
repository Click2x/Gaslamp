// SPDX-License-Identifier: GPL-3.0-or-later
//! The controller: a PC controller through XInput, a DualSense or DualShock 4 (sony.rs), or the keyboard, all only while our window is in front. BB_KEYS presses buttons at
//! set times for runs that nobody plays, e.g. BB_KEYS="5:options 8:cross 9.5:down"; with a p before it the number counts shown pictures: "p450:down".
//! "NAME#2+30:up" is 30 pictures after the second time a file with NAME in its name was opened, "p800/22<NAME:cross" is every 22
//! pictures from 800 on until such a file is opened. "NAME+40:forward*20" holds it for 20 pictures; without a number it is 5. Files are the surest clock: loading takes longer one time than another.
use std::{collections::HashMap, sync::{atomic::{AtomicU32, AtomicU64, Ordering}, Mutex, OnceLock}, time::{Duration, Instant}};

#[link(name = "xinput1_4", kind = "raw-dylib")]
extern "system" { fn XInputGetState(n: u32, out: *mut XState) -> u32; fn XInputSetState(n: u32, v: *const [u16; 2]) -> u32; }
#[link(name = "user32")]
extern "system" { fn GetAsyncKeyState(key: i32) -> i16; fn GetForegroundWindow() -> u64; }
#[repr(C)]
#[derive(Default)]
struct XState { packet: u32, buttons: u16, l2: u8, r2: u8, lx: i16, ly: i16, rx: i16, ry: i16 }

/// Our window, when there is one.
pub static WINDOW: AtomicU64 = AtomicU64::new(0);

#[repr(C)]
struct Info { density: f32, touch: [u16; 2], dead: [u8; 2], kind: u8, times: u8, there: u8, class: i32, room: [u8; 8] }
#[repr(C)]
struct State { buttons: u32, sticks: [u8; 4], pulls: [u8; 2], turn: [f32; 4], push: [f32; 3], spin: [f32; 3], touch: [u32; 6], there: u8, time: u64, more: [u8; 16], times: u8, room: [u8; 15] }

/// The touch pad pressed, nobody says where; and where somebody does, its right and its left half. The title asks for the finger's place:
/// left are the gestures and "Controls", right what the hunter carries on them.
pub const PAD: u32 = 0x10_0000;
pub const RIGHT: u32 = 0x20_0000;
pub const LEFT: u32 = 0x40_0000;
const NAMES: [(&str, u32); 25] = [("mouse", 1 << 31), ("f1", 1 << 30), ("f3", 1 << 29), ("f4", 1 << 28), ("f5", 1 << 24), ("f6", 1 << 25), ("f7", 1 << 26), ("f8", 1 << 27), ("l3", 2), ("r3", 4), ("options", 8), ("up", 0x10), ("right", 0x20), ("down", 0x40), ("left", 0x80), ("l2", 0x100), ("r2", 0x200), ("l1", 0x400), ("r1", 0x800),
    ("triangle", 0x1000), ("circle", 0x2000), ("cross", 0x4000), ("square", 0x8000), ("touch", LEFT), ("touchright", RIGHT)];
/// Sticks pushed all the way: which of the four directions of movement, and where to.
const STICKS: [(&str, usize, u8); 8] = [("goleft", 0, 0), ("goright", 0, 255), ("forward", 1, 0), ("backward", 1, 255), ("lookleft", 2, 0), ("lookright", 2, 255), ("lookup", 3, 0), ("lookdown", 3, 255)];
/// When a button goes down, in seconds or in shown pictures.
#[derive(Clone, Debug, PartialEq)]
enum When { Seconds(f32), Picture(u64), After(String, usize, u64) }
/// A button, when, and perhaps again and again: every so many pictures, until something else happens.
pub struct Press { button: u32, stick: Option<(usize, u8)>, long: u64, from: When, every: u64, until: Option<When> }
fn when(s: &str) -> Option<When> {
    if let Ok(t) = s.parse() { return Some(When::Seconds(t)); }
    if let Some(n) = s.strip_prefix('p').and_then(|n| n.parse().ok()) { return Some(When::Picture(n)); }
    let (name, more) = s.split_once('+').unwrap_or((s, "0"));
    let (name, nth) = name.split_once('#').unwrap_or((name, "1"));
    Some(When::After(name.into(), nth.parse().ok()?, more.parse().ok()?))
}
fn press(w: &str) -> Option<Press> {
    let (t, b) = w.split_once(':')?;
    let (b, long) = match b.split_once('*') { Some((b, n)) => (b, n.parse().ok()?), None => (b, 5) };
    if let Some(s) = STICKS.iter().find(|s| s.0 == b) { return Some(Press { stick: Some((s.1, s.2)), long, ..moment(t)? }); }
    Some(Press { button: NAMES.iter().find(|n| n.0 == b)?.1, long, ..moment(t)? })
}
/// The same way to say when, without a button: for pictures to save (BB_SHOTS) and pictures to time (BB_SLOW).
pub fn moment(t: &str) -> Option<Press> {
    let (t, until) = match t.split_once('<') { Some((t, u)) => (t, Some(when(u)?)), None => (t, None) };
    let (t, every) = match t.split_once('/') { Some((t, n)) => (t, n.parse().ok()?), None => (t, 0) };
    Some(Press { button: 0, stick: None, long: 5, from: when(t)?, every, until })
}
/// The files the title has opened, with the number of the picture then shown.
static OPENED: Mutex<Vec<(String, u64)>> = Mutex::new(vec![]);
/// How many pictures were shown since that moment, when it has come.
pub fn since(p: &Press) -> Option<u64> { picture(&p.from, &OPENED.lock().unwrap()).and_then(|n| crate::video::beats().0.checked_sub(n)) }
/// Whether picture `now` is one of those.
pub fn due_at(p: &Press, now: u64) -> bool {
    let (now, by) = if twice() == 1 { (now, 1) } else { crate::video::beats() };
    let opened = OPENED.lock().unwrap();
    let past = picture(&p.from, &opened).and_then(|n| now.checked_sub(n));
    past.is_some_and(|n| if p.every > 0 { n % (p.every * twice()) < by } else { n < by }) && !p.until.as_ref().and_then(|u| picture(u, &opened)).is_some_and(|u| now >= u)
}
pub fn opened(name: &str) { static ASKED: OnceLock<bool> = OnceLock::new(); if *ASKED.get_or_init(|| ["BB_KEYS", "BB_SHOTS", "BB_SLOW", "BB_FAST", "BB_ALL", "BB_STEPS", "BB_WATCH", "BB_GATHER"].iter().any(|v| std::env::var_os(v).is_some())) { OPENED.lock().unwrap().push((name.into(), crate::video::beats().0)); } }
/// Plans count pictures of a game at 30: at 60 two sixtieths make one.
fn twice() -> u64 { (crate::looks::looks().pace / 30) as u64 }
fn picture(w: &When, opened: &[(String, u64)]) -> Option<u64> { match w { When::Seconds(_) => None, When::Picture(n) => Some(*n), When::After(name, nth, more) => Some(opened.iter().filter(|o| o.0.contains(name.as_str())).nth(nth - 1)?.1 + more * twice()) } }
fn plan() -> &'static [Press] {
    static PLAN: OnceLock<Vec<Press>> = OnceLock::new();
    PLAN.get_or_init(|| std::env::var("BB_KEYS").unwrap_or_default().split_whitespace().filter_map(|w| { let p = press(w); if p.is_none() { println!("NOTE  BB_KEYS: {w} is not understood"); } p }).collect())
}
fn down(p: &Press, now: f32, shown: u64, opened: &[(String, u64)]) -> bool {
    if let When::Seconds(t) = p.from { return (t..t + 0.15).contains(&now); }
    let Some(past) = picture(&p.from, opened).and_then(|from| shown.checked_sub(from)) else { return false };
    if p.until.as_ref().and_then(|u| picture(u, opened)).is_some_and(|u| shown >= u) { return false; }
    (if p.every > 0 { past % (p.every * twice()) } else { past }) < p.long * twice()
}
fn planned(now: f32, shown: u64) -> (u32, [u8; 4]) {
    let mut sticks = [128; 4];
    if plan().is_empty() { return (0, sticks); }
    let opened = OPENED.lock().unwrap();
    let mut buttons = 0;
    for p in plan().iter().filter(|p| down(p, now, shown, &opened)) { buttons |= p.button; if let Some((i, v)) = p.stick { sticks[i] = v; } }
    (buttons, sticks)
}

/// One button for both halves of the pad: a short press is the left one, which so counts once it is let go; held, it is the right one.
#[derive(Clone, Copy, Default)]
struct Pressed { down: Option<Instant>, left: Option<Instant> }
impl Pressed {
    fn half(&mut self, b: u32, now: Instant) -> u32 {
        const HELD: Duration = Duration::from_millis(350);
        let rest = b & !(PAD | LEFT | RIGHT);
        if b & (LEFT | RIGHT) != 0 { *self = Self::default(); return rest | if b & RIGHT != 0 { RIGHT } else { LEFT }; }
        let since = |t: Instant| now.saturating_duration_since(t);
        if b & PAD != 0 { let t = *self.down.get_or_insert(now); self.left = None; return if since(t) >= HELD { rest | RIGHT } else { rest }; }
        if self.down.take().is_some_and(|t| since(t) < HELD) { self.left = Some(now); }
        // long enough that a slow picture sees it too
        if self.left.is_some_and(|t| since(t) < Duration::from_millis(120)) { rest | LEFT } else { self.left = None; rest }
    }
}
static PRESSED: Mutex<Pressed> = Mutex::new(Pressed { down: None, left: None });
/// The button and the finger as the console tells them: how many fingers, then for each its place, 1920 by 942, and a number.
fn finger(b: u32) -> (u32, [u32; 6]) {
    let x = match b & (LEFT | RIGHT) { 0 => return (b, [0; 6]), RIGHT => 1440, _ => 480 };
    (b & !(LEFT | RIGHT) | PAD, [1, 0, x | 471 << 16, 1, 0, 0])
}
/// Shoulder buttons and triggers change places. A trigger counts from where `hands` takes it for pressed.
fn changed((b, s, p): crate::sony::Hands) -> crate::sony::Hands {
    let mut to = b & !0xf00;
    for (i, (upper, lower)) in [(0x400, 0x100), (0x800, 0x200)].into_iter().enumerate() {
        if b & upper != 0 { to |= lower; }
        if b & lower != 0 || p[i] > 30 { to |= upper; }
    }
    (to, s, [0, 1].map(|i| if b & [0x400, 0x800][i] != 0 { 255 } else { 0 }))
}
/// Two controllers at once: all buttons count, and of each direction the one that is pushed further.
fn add(b: &mut u32, s: &mut [u8; 4], p: &mut [u8; 2], h: crate::sony::Hands) {
    *b |= h.0;
    for (s, n) in s.iter_mut().zip(h.1) { if n.abs_diff(128) > s.abs_diff(128) { *s = n; } }
    for (p, n) in p.iter_mut().zip(h.2) { *p = (*p).max(n); }
}
/// Sticks of these controllers do not come back to the middle by themselves; `dead` is how far off they may rest. The console's
/// do, and the title counts on it. From there on the way is even up to the edge.
fn stick(x: i16, y: i16, dead: f32) -> [u8; 2] {
    let (x, y) = (x as f32 / 32767.0, -(y as f32) / 32767.0);
    let far = x.hypot(y);
    if far <= dead { return [128; 2]; }
    let k = ((far - dead) / (1.0 - dead)).min(1.0) / far;
    [x, y].map(|v| (128.0 + v * k * 128.0).round().clamp(0.0, 255.0) as u8)
}
/// The same for Sony's own, which rest more exactly but not always.
fn rested(s: [u8; 4]) -> [u8; 4] {
    let far = |v: u8| ((v as i32 - 128) * 258).clamp(-32767, 32767) as i16;
    let ([a, b], [c, d]) = (stick(far(s[0]), -far(s[1]), 0.08), stick(far(s[2]), -far(s[3]), 0.08));
    [a, b, c, d]
}
/// The first controller of the four Windows knows, asked by a thread of its own: the title reads it with its first thread, and when
/// Windows once did not answer, the whole game would have stood still. So the title only takes what was heard last; what is older than
/// a quarter of a second counts as let go.
type Heard = Option<(crate::sony::Hands, Instant)>;
static NOW: Mutex<Heard> = Mutex::new(None);
/// When the title last wanted to know, in milliseconds of `BEGAN`: while another window is in front nobody asks.
static WANTED: AtomicU64 = AtomicU64::new(0);
static BEGAN: OnceLock<Instant> = OnceLock::new();
/// How it is to shake, and how often that was changed.
static SHAKE: Mutex<([u16; 2], u32)> = Mutex::new(([0; 2], 0));
static SHAKEN: AtomicU32 = AtomicU32::new(0);
fn fresh(h: Heard, now: Instant) -> Option<crate::sony::Hands> { h.filter(|h| now.saturating_duration_since(h.1).as_millis() < 250).map(|h| h.0) }
fn xbox() -> Option<crate::sony::Hands> {
    let began = BEGAN.get_or_init(|| { std::thread::spawn(listen); Instant::now() });
    WANTED.store(began.elapsed().as_millis() as u64, Ordering::Relaxed);
    fresh(*NOW.lock().unwrap(), Instant::now())
}
fn listen() {
    let (mut at, mut shaken) = (None, 0);
    loop {
        let wish = *SHAKE.lock().unwrap();
        if wish.1 != shaken { shaken = wish.1; if let Some(n) = at { unsafe { XInputSetState(n, &wish.0) }; } SHAKEN.store(shaken, Ordering::Release); }
        let wanted = BEGAN.get().is_some_and(|b| b.elapsed().as_millis() as u64 <= WANTED.load(Ordering::Relaxed) + 500);
        if !wanted { std::thread::sleep(Duration::from_millis(20)); continue; }
        let began = Instant::now();
        let ask = |n: u32| { let mut x = XState::default(); (unsafe { XInputGetState(n, &mut x) } == 0).then_some((n, x)) };
        let got = at.and_then(ask).or_else(|| (0..4).find_map(ask));
        let took = began.elapsed().as_millis();
        if took > 100 { println!("NOTE  Windows took {took} ms to answer for the controller"); }
        at = got.as_ref().map(|g| g.0);
        *NOW.lock().unwrap() = got.map(|g| (hands_of(&g.1), Instant::now()));
        // asking for one that is not there takes long, so that is done once a second; a wish to shake then waits for nobody
        for _ in 0..if at.is_some() { 1 } else { 250 } { std::thread::sleep(Duration::from_millis(if at.is_some() { 2 } else { 4 })); if at.is_none() && SHAKE.lock().unwrap().1 != shaken { break; } }
    }
}
fn hands_of(x: &XState) -> crate::sony::Hands {
    let mut b = 0;
    for (from, to) in [(1, 0x10), (2, 0x40), (4, 0x80), (8, 0x20), (0x10, 8), (0x20, 0x10_0000), (0x40, 2), (0x80, 4), (0x100, 0x400), (0x200, 0x800), (0x1000, 0x4000), (0x2000, 0x2000), (0x4000, 0x8000), (0x8000, 0x1000)] { if x.buttons & from != 0 { b |= to } }
    let ([lx, ly], [rx, ry]) = (stick(x.lx, x.ly, 0.24), stick(x.rx, x.ry, 0.265));
    (b, [lx, ly, rx, ry], [x.l2, x.r2])
}
/// Stops the shaking, at the end: waits until it is done, but not for long.
pub fn still() {
    shake_all([0, 0]);
    if BEGAN.get().is_none() { return; }
    let n = SHAKE.lock().unwrap().1;
    for _ in 0..50 { if SHAKEN.load(Ordering::Acquire) == n { return; } std::thread::sleep(Duration::from_millis(2)); }
}
fn shake_all(v: [u16; 2]) { let mut s = SHAKE.lock().unwrap(); *s = (v, s.1.wrapping_add(1)); }

/// What the title last asked for, and whether that rests: while another window is in front or our menu is open nothing shakes.
static ASKED: Mutex<([u16; 2], bool)> = Mutex::new(([0; 2], false));
fn rest(now: bool) { let mut a = ASKED.lock().unwrap(); if a.1 != now { a.1 = now; shake_all(if now { [0; 2] } else { a.0 }); } }
fn front() -> bool { let w = WINDOW.load(Ordering::Relaxed); w == 0 || unsafe { GetForegroundWindow() } == w }
fn read() -> (u32, [u8; 4], [u8; 2]) {
    let r = hands();
    // both sticks pressed: our own menu, which then keeps everything for itself
    let menu = crate::launch::buttons(r.0);
    rest(menu || !front() || crate::dev::photographs());
    if menu { crate::dev::takes(&(0, [128; 4], [0; 2])); } // the free camera hangs still meanwhile
    // photo mode keeps every button from the game, however late a picture is, and after it until all are let go: up on the arrows makes bullets of blood
    static PHOTO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let photo = crate::dev::photographs() || PHOTO.load(Ordering::Relaxed) && r.0 != 0;
    PHOTO.store(photo, Ordering::Relaxed);
    let none = menu || crate::dev::takes(&r) || photo;
    // what is taken from the game here was not let go: no short press of the touch pad
    if none || !front() { *PRESSED.lock().unwrap() = Pressed::default(); }
    if none { (0, [128; 4], [0; 2]) } else { crate::hud::pressed(r.0); r }
}
fn hands() -> (u32, [u8; 4], [u8; 2]) {
    let (mut b, mut s) = planned(crate::ours::world().began.elapsed().as_secs_f32(), crate::video::beats().0);
    if !plan().is_empty() { crate::dev::planned(b >> 24 & 0x7f); if b >> 31 != 0 { crate::mouse::push([30, 6]); } b &= 0xff_ffff; }
    b |= crate::dev::presses(crate::ours::world().began.elapsed().as_secs_f32());
    let mut p = [0u8; 2];
    let w = WINDOW.load(Ordering::Relaxed);
    let front = front();
    // real controllers stay out of runs that follow a plan, and of our title while another window is in front
    // BB_HANDS=1: a plan only opens the save, then somebody plays
    static HANDS: OnceLock<bool> = OnceLock::new();
    if (plan().is_empty() || *HANDS.get_or_init(|| std::env::var_os("BB_HANDS").is_some())) && front { for h in [xbox(), crate::sony::read().map(|(b, s, p)| (b, rested(s), p))].into_iter().flatten() { add(&mut b, &mut s, &mut p, if crate::looks::looks().triggers && !crate::dev::photographs() { changed(h) } else { h }); } }
    let key = |k: i32| unsafe { GetAsyncKeyState(k) } < 0;
    let typed = crate::typed::on(); // then they are letters
    if w != 0 && front && !typed && !key(0x12) { // with Alt held the keys are meant for Windows
        // W A S D walk, I J K L look, arrows choose, Enter: cross, Backspace: circle, E: square, Q: triangle, Tab: options, 1 2: L1 L2, 3 4: R1 R2, F R: the sticks pressed, T Y: touch pad, its left and its right half
        for (k, to) in [(0x26, 0x10), (0x28, 0x40), (0x25, 0x80), (0x27, 0x20), (0x0d, 0x4000), (0x08, 0x2000), (0x45, 0x8000), (0x51, 0x1000), (0x09, 8), (0x31, 0x400), (0x33, 0x800), (0x54, LEFT), (0x59, RIGHT), (0x46, 2), (0x52, 4)] { if key(k) { b |= to } }
        for (k, i) in [(0x32, 0), (0x34, 1)] { if key(k) { p[i] = 255 } }
        for (less, more, i) in [(0x41, 0x44, 0), (0x57, 0x53, 1), (0x4a, 0x4c, 2), (0x49, 0x4b, 3)] { if key(less) { s[i] = 0 } if key(more) { s[i] = 255 } }
    }
    // Shift: the strong blow in place of the quick one. Space gives way, and it and Esc go out of the title's menus
    let menu = crate::dev::in_menu();
    if !typed { b |= crate::mouse::buttons(key(0x10), menu); }
    if w != 0 && front && !typed && crate::looks::looks().mouse > 0 && (key(0x20) || menu && key(0x1b)) { b |= 0x2000; }
    if p[0] > 30 || b & 0x100 != 0 { b |= 0x100; p[0] = p[0].max(255 * (p[0] == 0) as u8); }
    if p[1] > 30 || b & 0x200 != 0 { b |= 0x200; p[1] = p[1].max(255 * (p[1] == 0) as u8); }
    (b, s, p)
}

extern "sysv64" fn done() -> i32 { 0 }
extern "sysv64" fn open(_user: i32, kind: i32, _index: i32, _with: u64) -> i32 { if kind == 0 { 1 } else { 0x8092_0008u32 as i32 } }
extern "sysv64" fn state(_h: i32, out: *mut State) -> i32 {
    let (buttons, sticks, pulls) = read();
    let (buttons, touch) = finger(PRESSED.lock().unwrap().half(buttons, Instant::now()));
    unsafe { out.write(State { buttons, sticks, pulls, turn: [0.0, 0.0, 0.0, 1.0], push: [0.0, 1.0, 0.0], spin: [0.0; 3], touch, there: 1, time: crate::ours::passed().as_micros() as u64, more: [0; 16], times: 1, room: [0; 15] }) };
    0
}
extern "sysv64" fn info(_h: i32, out: *mut Info) -> i32 { unsafe { out.write(Info { density: 44.86, touch: [1920, 942], dead: [2, 2], kind: 0, times: 1, there: 1, class: 0, room: [0; 8] }) }; 0 }
extern "sysv64" fn shake(_h: i32, v: *const [u8; 2]) -> i32 { let v = unsafe { *v }.map(|x| x as u16 * 257); let mut a = ASKED.lock().unwrap(); a.0 = v; if !a.1 { shake_all(v); } 0 }

pub fn list(out: &mut HashMap<&'static str, u64>) {
    macro_rules! add { ($($n:ident $f:expr,)*) => { $(out.insert(stringify!($n), $f as *const () as u64);)* } }
    add![scePadInit done, scePadOpen open, scePadClose done, scePadReadState state, scePadGetControllerInformation info, scePadSetVibration shake, scePadResetOrientation done, scePadSetAngularVelocityDeadbandState done, scePadSetTiltCorrectionState done,];
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::offset_of;
    #[test]
    fn a_half_of_the_touch_pad() {
        let (t, mut p) = (Instant::now(), Pressed::default());
        let mut at = |ms: u64, b: u32| p.half(b, t + Duration::from_millis(ms));
        assert_eq!([at(0, PAD), at(100, PAD | 8), at(110, 0), at(200, 0), at(240, 0)], [0, 8, LEFT, LEFT, 0], "short: left, once let go");
        assert_eq!([at(1000, PAD), at(1349, PAD), at(1350, PAD), at(3000, PAD), at(3001, 0)], [0, 0, RIGHT, RIGHT, 0], "held: right, and no left after it");
        assert_eq!([at(4000, LEFT), at(4001, RIGHT | PAD), at(4002, 0)], [LEFT, RIGHT, 0], "who knows the place says it at once");
        assert_eq!((finger(8), finger(LEFT | 8).0, finger(RIGHT).1[2]), ((8, [0; 6]), PAD | 8, 1440 | 471 << 16));
    }
    #[test]
    fn shoulders_and_triggers_change_places() {
        let s = [128; 4];
        assert_eq!(changed((0x4800, s, [0, 0])), (0x4200, s, [0, 255]), "the upper one becomes a trigger pulled all the way");
        assert_eq!(changed((0, s, [31, 30])), (0x400, s, [0, 0]), "a trigger the upper one, but not one barely touched");
        assert_eq!(changed((0xf00, s, [200, 200])), (0xf00, s, [255, 255]));
    }
    #[test]
    fn layouts_as_the_title_reads_them() {
        assert_eq!((size_of::<State>(), offset_of!(State, turn), offset_of!(State, push), offset_of!(State, touch), offset_of!(State, there), offset_of!(State, time)), (0x78, 0xc, 0x1c, 0x34, 0x4c, 0x50));
        assert_eq!((size_of::<Info>(), offset_of!(Info, dead), offset_of!(Info, there), offset_of!(Info, class)), (28, 8, 12, 16));
    }
    #[test]
    fn sticks_at_rest_and_pushed() {
        assert_eq!((stick(0, 0, 0.24), stick(7000, -3000, 0.24), stick(i16::MIN, 0, 0.24), stick(0, i16::MAX, 0.24), stick(0, i16::MIN, 0.24)), ([128; 2], [128; 2], [0, 128], [128, 0], [128, 255]));
        assert!((130..136).contains(&stick(8800, 0, 0.24)[0]), "it begins gently");
        assert_eq!((rested([128, 128, 133, 122]), rested([0, 128, 128, 255]), rested([255, 128, 128, 0])), ([128; 4], [0, 128, 128, 255], [255, 128, 128, 0]));
        let (mut b, mut s, mut p) = (1, [128, 0, 128, 128], [0, 9]);
        add(&mut b, &mut s, &mut p, (2, [255, 100, 128, 130], [7, 3]));
        assert_eq!((b, s, p), (3, [255, 0, 128, 130], [7, 9]));
    }
    #[test]
    fn what_was_heard_long_ago_is_let_go() {
        let (h, t) = ((0x4000, [128; 4], [0, 0]), Instant::now());
        assert_eq!((fresh(Some((h, t)), t + Duration::from_millis(100)), fresh(Some((h, t)), t + Duration::from_millis(300)), fresh(None, t)), (Some(h), None, None));
    }
    #[test]
    fn a_plan_of_buttons() {
        let files = vec![("/a/one.x".to_string(), 100), ("/a/two.x".into(), 150), ("/a/one.x".into(), 200)];
        let at = |w: &str| { let p = press(w).unwrap(); (0..400).filter(|n| down(&p, 0.0, *n, &files)).collect::<Vec<u64>>() };
        assert_eq!(at("p7:cross"), [7, 8, 9, 10, 11]);
        assert_eq!(at("one.x#2+30:up"), [230, 231, 232, 233, 234]);
        assert_eq!(at("one.x/40<two.x:cross"), [100, 101, 102, 103, 104, 140, 141, 142, 143, 144]);
        assert_eq!(at("p7:forward*3"), [7, 8, 9]);
        assert_eq!((press("p7:forward*3").unwrap().stick, press("p7:lookright").unwrap().stick, press("p7:cross*2").unwrap().button), (Some((1, 0)), Some((2, 255)), 0x4000));
        assert!(at("three.x:cross").is_empty() && press("p7:nothing").is_none());
        let p = press("5.5:options").unwrap();
        assert_eq!((down(&p, 5.6, 0, &files), down(&p, 5.7, 0, &files), p.button), (true, false, 8));
    }
}
