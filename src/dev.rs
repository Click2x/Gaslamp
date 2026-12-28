// SPDX-License-Identifier: GPL-3.0-or-later
//! The makers' own test switches, which the title still has but never turns on. While playing: F5 their free camera (it flies, then
//! stands still while you play on, then it is off), F6 you cannot die, F7 enemies stand still, F8 stamina, bullets and the rest do not
//! run out. What is on is written at the bottom of the picture (`meter`). Nothing of it is kept: the next start is as ever.
//! BB_DEV="GameData.PlayerNoDead=1 GameData.AllNoAttack=1": the title still asks for its makers' own switches by name, and gets what it is
//! told here; the others as ever. BB_DEV=? only lists what it asks for. For tests; only our copy in memory is changed.
use std::{collections::HashMap, sync::{atomic::{AtomicU32, AtomicU64, Ordering::Relaxed}, Mutex, OnceLock}, time::Instant};

/// The function that is asked (version 1.0), and how it begins: seventeen bytes that can stand anywhere.
const ASK: usize = 0x20ebcc0;
const BEGINS: [u8; 17] = [0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x53, 0x48, 0x83, 0xec, 0x58];
#[link(name = "kernel32")]
extern "system" { fn VirtualAlloc(at: u64, size: usize, how: u32, protect: u32) -> *mut u8; }
type Asked = unsafe extern "sysv64" fn(u64, *const u64, u32) -> u32;
static BEFORE: OnceLock<Asked> = OnceLock::new();
static SET: OnceLock<HashMap<String, bool>> = OnceLock::new();
static SEEN: Mutex<Vec<String>> = Mutex::new(vec![]);

fn read(s: &str) -> HashMap<String, bool> { s.split_whitespace().filter_map(|w| w.split_once('=')).map(|(k, v)| (k.to_string(), v != "0")).collect() }
/// Its text: short ones (up to seven letters) stand in the object, longer ones elsewhere.
unsafe fn name(o: *const u64) -> String { unsafe {
    let (n, room) = (*o.add(3) as usize, *o.add(4));
    if n > 200 { return String::new(); }
    let at = if room >= 8 { *o.add(1) as *const u16 } else { o.add(1) as *const u16 };
    String::from_utf16_lossy(std::slice::from_raw_parts(at, n))
} }
unsafe extern "sysv64" fn asked(list: u64, what: *const u64, otherwise: u32) -> u32 { unsafe {
    let name = name(what);
    let was = BEFORE.get().unwrap()(list, what, otherwise) & 0xff;
    let now = SET.get().unwrap().get(&name).map_or(was, |v| *v as u32);
    let mut seen = SEEN.lock().unwrap();
    if !seen.contains(&name) { println!("DEV   {name}: {}{}", was, if now != was { format!(", now {now}") } else { String::new() }); seen.push(name); }
    now
} }
fn jump(to: u64) -> [u8; 12] { let mut c = [0x48, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xe0]; c[2..10].copy_from_slice(&to.to_le_bytes()); c }
/// The step of the title's camera for each picture (its parameter: the camera's object), and how it begins.
const STEP: usize = 0x1572900;
const STEP_BEGINS: [u8; 15] = [0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x53, 0x48, 0x83, 0xec, 0x20];
/// In that object: the camera of the game and the makers' own, and which of them is seen: 0 the game's, 1 theirs, flown by their own
/// code, any other number theirs, standing still. We fly it ourselves, so that the hunter does not walk along.
const GAMES: usize = 0x10;
const THEIRS: usize = 0xd0;
const SEEN_IS: usize = 0xc4;
/// The switches lie side by side, a byte for each: what F6, F7 and F8 set.
const CANNOT_DIE: &[usize] = &[0x553e888];
const STILL: &[usize] = &[0x553e893, 0x553e894]; // no attacks, no steps; the player is left out by the title itself
const ENDLESS: &[usize] = &[0x553e88a, 0x553e88b, 0x553e88c, 0x553e88d]; // stamina, magic, arrows, magic's quantity
const KEYS: [(&[usize], &str); 4] = [(&[], ""), (CANNOT_DIE, "F6 You cannot die"), (STILL, "F7 Enemies stand still"), (ENDLESS, "F8 Nothing runs out")];

type Step = unsafe extern "sysv64" fn(u64);
static STEPS: OnceLock<Step> = OnceLock::new();
/// Where the title lies in memory; none when it is another version.
static BASE: AtomicU64 = AtomicU64::new(0);
/// Bit 1 to 3: F6 to F8. And the camera: 0 off, 1 flies, 2 stands still.
static ON: AtomicU32 = AtomicU32::new(0);
static CAMERA: AtomicU32 = AtomicU32::new(0);
/// What the controller does while the camera flies.
static HANDS: Mutex<(u32, [u8; 4], [u8; 2])> = Mutex::new((0, [128; 4], [0; 2]));
struct Flight { at: Instant, side: f32 }
static FLIGHT: Mutex<Option<Flight>> = Mutex::new(None);
/// What is held on the controller right now, whoever gets it.
static HELD: AtomicU32 = AtomicU32::new(0);

fn set(k: usize, on: bool) { let b = BASE.load(Relaxed); if b != 0 { for a in KEYS[k].0 { unsafe { ((b + *a as u64) as *mut u8).write_volatile(on as u8) } } } }
/// F5 to F8, as 0 to 3.
pub fn key(k: usize) {
    if BASE.load(Relaxed) == 0 { return; }
    if k == 0 { CAMERA.store((CAMERA.load(Relaxed) + 1) % 3, Relaxed); } else { ON.fetch_xor(1 << k, Relaxed); }
    println!("DEV   F{}: camera {}, switches {:#x}", k + 5, CAMERA.load(Relaxed), ON.load(Relaxed));
}
/// The same for runs that follow a plan: "NAME+30:f5".
pub fn planned(keys: u32) { static WAS: AtomicU32 = AtomicU32::new(0); let was = WAS.swap(keys, Relaxed); let new = keys & !was; for k in 0..4 { if new & 1 << k != 0 { key(k) } } if new & 16 != 0 { crate::launch::studio(); } }
/// While the camera flies the controller is ours and the title sees nothing pressed. Where there is no camera to fly, as in the first
/// menu, the title keeps it.
pub fn takes(h: &(u32, [u8; 4], [u8; 2])) -> bool { HELD.store(h.0, Relaxed); let flies = CAMERA.load(Relaxed) == 1 && FLIGHT.lock().unwrap().as_ref().is_some_and(|f| f.at.elapsed().as_secs_f32() < 0.5); *HANDS.lock().unwrap() = if flies { *h } else { (0, [128; 4], [0; 2]) }; flies }
/// The map viewer (BB_VIEW=1): the hunter is loaded without anyone pressing anything, foes stand still, the camera flies, and the arrows
/// go from place to place. The studio's own had been emptied. `STOP` is where in the list one is, and 0 where the hunter was loaded.
static VIEW: AtomicU32 = AtomicU32::new(0);
static STOP: AtomicU32 = AtomicU32::new(0);
/// Which stop the arrows lead to: right and left the next and the one before, down and up the first of the next area and of the one before.
fn turn(areas: &[usize], stop: usize, new: u32) -> usize {
    let n = areas.len();
    if new & 0x20 != 0 { return stop % n + 1; }
    if new & 0x80 != 0 { return if stop < 2 { n } else { stop - 1 }; }
    if stop == 0 { return if new & 0x40 != 0 { 1 } else if new & 0x10 != 0 { turn(areas, 1, new) } else { 0 }; }
    let here = areas[stop - 1];
    if new & 0x40 != 0 { return areas.iter().position(|a| *a > here).map_or(1, |k| k + 1); }
    if new & 0x10 != 0 { let to = areas.iter().rfind(|a| **a < here).unwrap_or(&areas[n - 1]); return areas.iter().position(|a| a == to).unwrap() + 1; }
    stop
}
/// For tests, BB_PICK=3,-1: goes down to line 3 of the first menu that BB_OPEN opens and presses cross there, in the second one up by 1.
fn pick() -> u32 {
    static PICKS: OnceLock<Vec<i32>> = OnceLock::new();
    static AT: Mutex<(usize, bool)> = Mutex::new((0, false));
    let picks = PICKS.get_or_init(|| std::env::var("BB_PICK").unwrap_or_default().split(',').filter_map(|p| p.parse().ok()).collect());
    if picks.is_empty() { return 0; }
    let w = *WANT.lock().unwrap();
    let mut at = AT.lock().unwrap();
    if w.1 != 3 { if at.1 { *at = (at.0 + 1, false); } return 0; }
    at.1 = true;
    let (Some(n), Some(t)) = (picks.get(at.0), w.2.map(|t| t.elapsed().as_secs_f32() - 0.6)) else { return 0 };
    if t < 0.0 || t % 0.3 > 0.14 { return 0; }
    match ((t / 0.3) as u32).cmp(&(n.unsigned_abs() + 1)) { std::cmp::Ordering::Less => if (t / 0.3) as u32 == n.unsigned_abs() { 0 } else if *n < 0 { 0x10 } else { 0x40 }, std::cmp::Ordering::Equal => 0x4000, _ => 0 }
}
/// What the viewer presses to get past the title: cross, now and then, until the hunter is there. Only when there is one to load.
pub fn presses(now: f32) -> u32 {
    static CAN: OnceLock<bool> = OnceLock::new();
    static SINCE: Mutex<f32> = Mutex::new(0.0);
    if !SHUT.load(Relaxed) { *SINCE.lock().unwrap() = 0.0; } else {
        // circle; and when that only brought up a question or a notice: the answer at the left, and cross
        let mut s = SINCE.lock().unwrap();
        if *s == 0.0 { *s = now; }
        let t = now - *s;
        return if t % 0.6 > 0.12 { 0 } else if t < 2.0 { 0x2000 } else { [0x80, 0x4000, 0x2000][(t / 0.6) as usize % 3] };
    }
    if WHO.load(Relaxed) != 0 { let p = pick(); if p != 0 { return p; } }
    if VIEW.load(Relaxed) == 0 || WHO.load(Relaxed) != 0 || STOP.load(Relaxed) != 0 { return 0; }
    let can = *CAN.get_or_init(|| std::env::var_os("BB_SAVES").is_some_and(|s| std::path::Path::new(&s).join("SPRJ0005/userdata0000").is_file()));
    if can && (4.0..90.0).contains(&now) && now % 0.6 < 0.12 { 0x4000 } else { 0 }
}
/// What is on, for the picture: at most two lines.
pub fn says() -> Option<[String; 2]> {
    if menus() { return (WHO.load(Relaxed) == 0).then(|| ["Menu viewer  loads your hunter".into(), String::new()]); }
    if VIEW.load(Relaxed) != 0 {
        let p = crate::studio::places();
        let stop = STOP.load(Relaxed) as usize;
        let at = match stop.checked_sub(1).and_then(|k| p.get(k)) { Some(x) => format!("Map viewer  {stop} of {}   {}: {}", p.len(), x.1, x.2), None => "Map viewer  where your hunter was".into() };
        return Some(if WHO.load(Relaxed) == 0 && stop == 0 { ["Map viewer  loads your hunter".into(), String::new()] }
            else if CAMERA.load(Relaxed) == 1 { [at, "Arrows: next place and area   Sticks fly, L2 R2 down and up, L1 slow, R1 fast   F5 walk".into()] }
            else if WAY.lock().unwrap().is_some() { [at, "On the way".into()] }
            else { [at, "F5 fly".into()] });
    }
    let (c, on) = (CAMERA.load(Relaxed), ON.load(Relaxed));
    if c == 0 && on == 0 { return None; }
    let camera = ["", "F5 Free camera: L2 R2 down and up, L1 slow, R1 fast", "F5 The camera stays here, you play on"][c as usize].to_string();
    let rest = (1..4).filter(|k| on >> k & 1 != 0).map(|k| KEYS[k].1).collect::<Vec<_>>().join("   ");
    Some(if c == 0 { [rest, String::new()] } else { [camera, rest] })
}

/// One step of the flight: the three directions and the place, from the sticks and the time that went by. `side` is 1 when the
/// first direction points right as the title counts, else -1.
fn fly(m: &mut [[f32; 4]; 4], side: f32, h: &(u32, [u8; 4], [u8; 2]), t: f32) {
    let push = |v: u8| { let x = (v as f32 - 128.0) / 127.0; if x.abs() < 0.12 { 0.0 } else { x.clamp(-1.0, 1.0) } };
    let [x, y, turn, tilt] = h.1.map(push);
    let speed = t * if h.0 & 0x400 != 0 { 1.5 } else if h.0 & 0x800 != 0 { 30.0 } else { 7.0 };
    let f = m[2];
    let yaw = f[0].atan2(f[2]) + side * turn * 1.8 * t;
    let pitch = (f[1].clamp(-1.0, 1.0).asin() - tilt * 1.4 * t).clamp(-1.5, 1.5);
    let ((sy, cy), (sp, cp)) = (yaw.sin_cos(), pitch.sin_cos());
    let (f, r) = ([cp * sy, sp, cp * cy], [side * cy, 0.0, -side * sy]);
    let u = [side * (f[1] * r[2] - f[2] * r[1]), side * (f[2] * r[0] - f[0] * r[2]), side * (f[0] * r[1] - f[1] * r[0])];
    let rise = (h.2[1] as f32 - h.2[0] as f32) / 255.0;
    for k in 0..3 { m[0][k] = r[k]; m[1][k] = u[k]; m[2][k] = f[k]; m[3][k] += (r[k] * x - f[k] * y + if k == 1 { rise } else { 0.0 }) * speed; }
}
/// Which menu the pause button opens is a setting the studio left (`MenuMan.IngameTop`): empty, or the name of any of forty menus. The
/// title asks for it with an empty text for when it is not set; `NAME` stands there instead. (`Asks`: the place in the title.)
const ASKS: usize = 0x1bafb21;
const ASKS_REST: [u8; 13] = [0x48, 0x8d, 0xbd, 0xd0, 0xfe, 0xff, 0xff, 0x48, 0x89, 0xde, 0x4c, 0x89, 0xfa];
const MENUS: usize = 0x5562870; // the menus of the game: at +0xa88 the one that is open
const MENU_MAN: usize = 0x5562878; // at +0x54 a 7 asks for the pause menu
static NAME: AtomicU64 = AtomicU64::new(0);
/// The menu viewer: whether it runs, what was asked for and how far that is (0 nothing, 1 asked, 2 told, 3 open), and since when.
pub fn menus() -> bool { VIEW.load(Relaxed) == 2 }
static WANT: Mutex<(&str, u32, Option<Instant>)> = Mutex::new(("", 0, None));
/// For tests: the menus to open, one after the other (BB_OPEN), and whether the one that is open is to be closed.
static TRY: Mutex<Vec<&'static str>> = Mutex::new(vec![]);
static SHUT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// How many seconds each stays open in such a test (BB_STAY).
fn stay() -> f32 { static S: OnceLock<f32> = OnceLock::new(); *S.get_or_init(|| std::env::var("BB_STAY").ok().and_then(|s| s.parse().ok()).unwrap_or(1.8)) }
pub fn menu(name: &'static str) { *WANT.lock().unwrap() = (name, 1, Some(Instant::now())); }
fn name_it(name: &str) { let p = NAME.load(Relaxed) as *mut u16; if !p.is_null() { let w: Vec<u16> = name.encode_utf16().take(60).chain([0]).collect(); unsafe { std::ptr::copy_nonoverlapping(w.as_ptr(), p, w.len()) } } }
/// Each picture: opens the menu that was asked for, and sees when it was closed.
unsafe fn ask() { unsafe {
    let base = BASE.load(Relaxed);
    let (all, man) = (*((base + MENUS as u64) as *const u64), *((base + MENU_MAN as u64) as *const u64));
    if all == 0 || man == 0 || NAME.load(Relaxed) == 0 { return; }
    let open = *((all + 0xa88) as *const u64) != 0;
    let mut w = WANT.lock().unwrap();
    let t = w.2.map_or(0.0, |t| t.elapsed().as_secs_f32());
    let mut over = false;
    match w.1 {
        1 if !open && t > 0.3 => { name_it(w.0); *((man + 0x54) as *mut u32) = 7; w.1 = 2; w.2 = Some(Instant::now()); }
        2 if open => { println!("DEV   menu {}: open", w.0); w.1 = 3; w.2 = Some(Instant::now()); }
        2 if t > 2.0 => { println!("DEV   menu {}: does not open", w.0); over = true; }
        3 if !open => { println!("DEV   menu {}: closed after {t:.1} s", w.0); over = true; }
        3 if t > stay() && !TRY.lock().unwrap().is_empty() => SHUT.store(true, Relaxed),
        0 => { static FIRST: std::sync::Once = std::sync::Once::new(); FIRST.call_once(|| over = menus() || !TRY.lock().unwrap().is_empty()); }
        _ => {}
    }
    if !over { return; }
    name_it(""); SHUT.store(false, Relaxed); *w = ("", 0, None);
    let mut t = TRY.lock().unwrap();
    if !t.is_empty() { let next = t.remove(0); if !next.is_empty() || !t.is_empty() { *w = (next, 1, Some(Instant::now())); } return; }
    drop((t, w));
    if menus() && !crate::launch::open() { crate::launch::studio(); }
} }
/// The viewer's part of each picture.
fn view() {
    static WAS: AtomicU32 = AtomicU32::new(0);
    static TOURS: OnceLock<Option<u32>> = OnceLock::new();
    static LAST: AtomicU64 = AtomicU64::new(0);
    if WHO.load(Relaxed) == 0 || CAMERA.load(Relaxed) == 2 { if CAMERA.load(Relaxed) == 2 { CAMERA.store(0, Relaxed); } return; } // F5 only flies or walks here
    let way = WAY.lock().unwrap().map(|w| w.3.map_or(0.0, |b| b.elapsed().as_secs_f32()));
    // it flies from the start and again at each arrival, a moment after the hunter stands there
    let who = WHO.load(Relaxed);
    if LAST.load(Relaxed) != who && way.is_none_or(|t| t > 1.0) { LAST.store(who, Relaxed); CAMERA.store(1, Relaxed); }
    let held = if CAMERA.load(Relaxed) == 1 { HANDS.lock().unwrap().0 & 0xf0 } else { 0 };
    let mut new = held & !WAS.swap(held, Relaxed);
    if let (Some(from), None, 0) = (*TOURS.get_or_init(|| std::env::var("BB_TOUR").ok()?.parse::<u32>().ok()), way, PLACE.load(Relaxed)) {
        // for tests: on to the next place by itself, once it has flown here for a while
        static FLOWN: Mutex<Option<Instant>> = Mutex::new(None);
        let mut f = FLOWN.lock().unwrap();
        if CAMERA.load(Relaxed) != 1 || FLIGHT.lock().unwrap().is_none() { *f = None; }
        else if f.get_or_insert_with(Instant::now).elapsed().as_secs_f32() > 1.5 { println!("DEV   the map viewer flies at {}", STOP.load(Relaxed)); if STOP.load(Relaxed) == 0 { STOP.store(from, Relaxed); } new = 0x20; *f = None; }
    }
    if new == 0 || way.is_some() || PLACE.load(Relaxed) != 0 { return; }
    let p = crate::studio::places();
    let stop = turn(&p.iter().map(|x| x.0).collect::<Vec<_>>(), STOP.load(Relaxed) as usize, new);
    if stop > 0 { STOP.store(stop as u32, Relaxed); go(p[stop - 1].3); }
}
unsafe extern "sysv64" fn step(o: u64) { unsafe {
    // only here are they set, so that two threads never disagree; again and again, as the title may set them anew while loading
    static WAS: AtomicU32 = AtomicU32::new(0);
    let on = ON.load(Relaxed); let was = WAS.swap(on, Relaxed);
    for k in 1..4 { if (on | was) >> k & 1 != 0 { set(k, on >> k & 1 != 0) } }
    if VIEW.load(Relaxed) == 1 { view(); }
    if WHO.load(Relaxed) != 0 { ask(); }
    let want = CAMERA.load(Relaxed);
    let (seen, games, theirs) = ((o + SEEN_IS as u64) as *mut u32, *((o + GAMES as u64) as *const u64), *((o + THEIRS as u64) as *const u64));
    let mut flight = FLIGHT.lock().unwrap();
    if want == 0 || games == 0 || theirs == 0 { if flight.take().is_some() { *seen = 0; } }
    else {
        let m = &mut *((theirs + 0x10) as *mut [[f32; 4]; 4]);
        // it sets off from where the game's camera stands; also after a loading screen, with a new object
        if flight.is_none() || *seen == 0 {
            std::ptr::copy_nonoverlapping((games + 0x10) as *const u8, (theirs + 0x10) as *mut u8, 0x50);
            let (r, f) = (m[0], m[2]);
            *flight = Some(Flight { at: Instant::now(), side: if r[0] * f[2] - r[2] * f[0] < 0.0 { -1.0 } else { 1.0 } });
        }
        let g = flight.as_mut().unwrap();
        let t = g.at.elapsed().as_secs_f32().min(0.1);
        g.at = Instant::now();
        if want == 1 { fly(m, g.side, &HANDS.lock().unwrap(), t); }
        *seen = 2;
    }
    drop(flight);
    travel(o);
    STEPS.get().unwrap()(o);
} }

/// The makers had a start menu before the title. What made it is gone, but not what its lines opened. The title is opened in one
/// place, from `TITLE_AT` to `TITLE_END`: room is made, the step is built there and handed to the game's own step, as its child 7.
/// We do the same with whichever was chosen.
const TITLE_AT: usize = 0x201c2a1;
const TITLE_END: usize = 0x201c2e6;
const TITLE_BEGINS: [u8; 14] = [0x4d, 0x8d, 0xbe, 0x80, 0x02, 0x00, 0x00, 0x48, 0x8d, 0x05, 0x59, 0x41, 0x52, 0x03];
const ROOM: usize = 0x5540408;
const HAND_OVER: usize = 0x204f940;
/// Its name for BB_BOOT, what the function that builds it is, the room it needs and in which steps, and its second parameter. As the
/// lines of the old menu had them.
pub const BOOTS: [(&str, usize, usize, usize, u32); 10] = [
    ("title", 0x19dff90, 0xf0, 8, 0),
    ("model", 0x199e550, 0x530, 16, 1),
    ("menu", 0x2057a40, 0x140, 8, 0),
    ("dungeon", 0x19663d0, 0xf0, 8, 0),
    ("gamescom", 0x19d8340, 0x170, 8, 1),
    ("tgs", 0x19dbf30, 0x170, 8, 1),
    ("beta", 0x19d3f20, 0x160, 8, 1),
    ("move", 0x19c1a90, 0xf0, 8, 1),
    ("remote", 0x19c1a90, 0xf0, 8, 0),
    ("module", 0x19be340, 0x260, 8, 1),
];
/// The two functions with which test tools write: (theirs, where, the text), and (theirs, where, how far beside it, the text).
const WRITES: [(usize, [u8; 12]); 2] = [
    (0xf5e040, [0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x53, 0x49]),
    (0xf5e0a0, [0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54]),
];
unsafe fn heard(at: *const [f32; 2], t: *const u16) { unsafe {
    if t.is_null() || at.is_null() { return; }
    let n = (0..300).find(|k| *t.add(*k) == 0).unwrap_or(300);
    let s = String::from_utf16_lossy(std::slice::from_raw_parts(t, n));
    static SAID: Mutex<Vec<String>> = Mutex::new(vec![]);
    let mut said = SAID.lock().unwrap();
    if said.len() < 300 && !said.contains(&s) { println!("DEV   writes at {:.0} {:.0}: {s}", (*at)[0], (*at)[1]); said.push(s.clone()); }
    drop(said);
    crate::words::say((*at)[0], (*at)[1], s);
} }
unsafe extern "sysv64" fn writes(_o: u64, at: *const [f32; 2], t: *const u16) { unsafe { heard(at, t) } }
unsafe extern "sysv64" fn writes_beside(_o: u64, at: *const [f32; 2], by: *const [f32; 2], t: *const u16) { unsafe { let a = if by.is_null() { *at } else { [(*at)[0] + (*by)[0], (*at)[1] + (*by)[1]] }; heard(&a, t) } }
/// Two of the demo starts are built by functions whose end is missing: where it should be stands an instruction that stops the program.
/// All they had left to do was to go back. The last thing they clear is clear already, as we clear the room before.
const ENDS: [usize; 2] = [0x19d8530, 0x19d4101];
const END_BEGINS: [u8; 13] = [0x48, 0xc7, 0x83, 0, 0x01, 0, 0, 0, 0, 0, 0, 0x0f, 0x0b]; // the fourth is another in each
const GO_BACK: [u8; 13] = [0x48, 0x8d, 0x65, 0xe0, 0x5b, 0x41, 0x5c, 0x41, 0x5e, 0x41, 0x5f, 0x5d, 0xc3];
/// The menu viewer throws its two loaders away once they are done, but the title still has them on its list and falls over them.
/// So it only goes on, and they stay. When its menu is closed, or not loaded yet, it would end, and the title would still call it:
/// it begins again instead (its next step, at 0x5c, is set to the first).
const CLOSED: usize = 0x205866b;
const LOADERS: usize = 0x2058528;
/// The lists the test tools choose from were left off the disc. This one is ours: a line is a name, a
/// tab and words for it. Its program knows two names more, for the ways of the foes; they want sample files that are not on the disc.
pub fn list(path: &str) -> Option<&'static str> {
    path.eq_ignore_ascii_case("/app0/dvdroot_ps4/testdata/moduletest.textlist")
        .then_some("module_havokBehavior\tmovements\n")
}
/// A menu takes presses only in a picture in which its owner said that one is open; the title forgets it after each. All starts say so,
/// the menu viewer does not, so its menu heard nothing. We say it before its step.
const LOOKS: usize = 0x20585a0;
const LOOKS_BEGINS: [u8; 12] = [0x55, 0x48, 0x89, 0xe5, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54];
const HEARS: usize = 0x5562880;
type Looks = unsafe extern "sysv64" fn(u64, u64);
static LOOK: OnceLock<Looks> = OnceLock::new();
unsafe extern "sysv64" fn looks(o: u64, t: u64) { unsafe {
    let base = BASE.load(Relaxed);
    *((base + HEARS as u64) as *mut u8) = 1;
    LOOK.get().unwrap()(o, t);
    static WAS: Mutex<[u64; 5]> = Mutex::new([0; 5]);
    let (all, man) = (*((base + MENUS as u64) as *const u64), *((base + MENU_MAN as u64) as *const u64));
    let now = [*((o + 0x120) as *const u64), *((o + 0x128) as *const u64), all, if all != 0 { *((all + 0xa88) as *const u64) } else { 0 }, if man != 0 { *((man + 0x58) as *const u32) as u64 } else { 0 }];
    // its second line goes dark at circle but never says that it is over, so the list never came back: a second later we end it
    static LEFT: Mutex<Option<(Instant, u64)>> = Mutex::new(None);
    let mut left = LEFT.lock().unwrap();
    if left.is_none() && now[1] != 0 && HELD.load(Relaxed) & 0x2000 != 0 { *left = Some((Instant::now(), now[1])); }
    if let Some((_, job)) = left.filter(|l| l.0.elapsed().as_secs_f32() > 1.0) {
        if now[1] == job { println!("DEV   the studio's viewer begins again"); *((o + 0x128) as *mut u64) = 0; *((o + 0x5c) as *mut u32) = 0; }
        *left = None;
    }
    let mut was = WAS.lock().unwrap();
    if *was != now { println!("DEV   the studio's viewer: {now:x?}"); *was = now; }
} }
fn mend(program: &mut [u8]) {
    if let Some(own) = before(program, LOOKS, &LOOKS_BEGINS, looks as *const () as u64) { let _ = LOOK.set(unsafe { std::mem::transmute::<*mut u8, Looks>(own) }); } else { println!("NOTE  the menu viewer could not be mended"); }
    if program.get(LOADERS..LOADERS + 5) == Some(&[0xff, 0x4b, 0x10, 0x75, 0x27]) { program[LOADERS..LOADERS + 2].copy_from_slice(&[0xeb, 0x50]); }
    if program.get(CLOSED..CLOSED + 8) == Some(&[0x4c, 0x89, 0xff, 0xe8, 0xad, 0x36, 0, 0]) { program[CLOSED..CLOSED + 8].copy_from_slice(&[0x41, 0xc7, 0x47, 0x5c, 0, 0, 0, 0]); }
    for at in ENDS {
        let Some(p) = program.get_mut(at..at + 13) else { continue };
        if (0..13).all(|k| k == 3 || p[k] == END_BEGINS[k]) { p.copy_from_slice(&GO_BACK); } else { println!("NOTE  a demo start could not be mended"); }
    }
    for ((at, begins), ours) in WRITES.iter().zip([writes as *const () as u64, writes_beside as *const () as u64]) {
        if program.get(*at..at + 12) == Some(begins) { program[*at..at + 12].copy_from_slice(&jump(ours)); } else { println!("NOTE  the text of the test tools could not be taken"); }
    }
}
/// Only the first time: after that the title comes, as ever.
static BOOT: AtomicU32 = AtomicU32::new(0);
unsafe extern "sysv64" fn title(parent: u64) { unsafe {
    let base = BASE.load(Relaxed);
    let (name, build, size, step, how) = BOOTS[BOOT.swap(0, Relaxed) as usize];
    println!("DEV   opens: {name}");
    let room = *((base + ROOM as u64) as *const u64);
    let get: unsafe extern "sysv64" fn(u64, usize, usize) -> u64 = std::mem::transmute(*((*(room as *const u64) + 0x58) as *const u64));
    let child = get(room, size, step);
    if child != 0 { std::ptr::write_bytes(child as *mut u8, 0, size); let f: unsafe extern "sysv64" fn(u64, u32) -> u64 = std::mem::transmute(base + build as u64); f(child, how); }
    let f: unsafe extern "sysv64" fn(u64, u32, u64) = std::mem::transmute(base + HAND_OVER as u64);
    f(parent + 0x280, 7, child);
} }

/// Puts `ours` before a function of the title that begins with `begins`; gives back a way to call the title's own.
fn before(program: &mut [u8], at: usize, begins: &[u8], ours: u64) -> Option<*mut u8> {
    if program.get(at..at + begins.len()) != Some(begins) { return None; }
    let next = program[at..].as_ptr() as u64 + begins.len() as u64;
    let own = unsafe { VirtualAlloc(0, 64, 0x3000, 0x40) };
    if own.is_null() { return None; }
    unsafe {
        std::ptr::copy_nonoverlapping(begins.as_ptr(), own, begins.len());
        std::ptr::copy_nonoverlapping(jump(next).as_ptr(), own.add(begins.len()), 12);
    }
    program[at..at + 12].copy_from_slice(&jump(ours));
    Some(own)
}
/// How a switch stands, in words.
pub fn state(k: usize) -> &'static str { if k == 0 { ["Off", "Flies", "Stays here"][CAMERA.load(Relaxed) as usize % 3] } else if ON.load(Relaxed) >> k & 1 != 0 { "On" } else { "Off" } }
/// Where to go next, by the number of a lantern, and how many pictures the hunter must have been there first.
static PLACE: AtomicU32 = AtomicU32::new(0);
static WAITS: AtomicU32 = AtomicU32::new(0);
/// `WarpNextStage_Bonfire`, which the title's scripts call: (nothing it looks at, the number). And where it keeps its people; at +0x60 the hunter.
const WARP: usize = 0x132e050;
const PEOPLE: usize = 0x553e878;
pub fn go(place: u32) { WAITS.store(3, Relaxed); PLACE.store(place, Relaxed); }
/// For tests: more places, each after the one before was reached; and since when, and whether, the way there runs.
static TOUR: Mutex<Vec<u32>> = Mutex::new(vec![]);
static WAY: Mutex<Option<(u32, Instant, bool, Option<Instant>)>> = Mutex::new(None);
/// The hunter we saw last. Arriving makes a new one, also where we never got to see that the old one was gone.
static WHO: AtomicU64 = AtomicU64::new(0);
/// What a gravestone calls with the number of a row in the title's table of places to come back to (`ReturnPointParam`: area, part of it,
/// where to stand, and the movement of standing up). Every lantern has a row, 2000 higher than its own number.
const RETURN: usize = 0x13cdf30;
fn row(lantern: u32) -> Option<u32> { (lantern % 1000 != 999).then_some(lantern + 2000) } // ..999: where a map sets one down by itself
/// Where the title notes what has happened (`SprjEventFlagMan`): one bit for each number, a thousand to a block, the blocks in a tree.
const HAPPENED: usize = 0x553b100;
/// What must have happened before one can be at a lantern. The hall of Cainhurst's queen has no floor until the scene with the crown was
/// seen; and the film with the coach is only for those who come by coach. By the numbers in the map's own script.
fn before_that(lantern: u32) -> &'static [u32] { match lantern { 2500951 => &[12500000, 12500810], 2500952 => &[12500000], _ => &[] } }
/// Which byte of its block, and which bit in it.
fn bit(number: u32) -> (u32, usize, u8) { (number / 1000, (number % 1000 / 8) as usize, 0x80 >> (number % 8)) }
unsafe fn happened(number: u32) -> bool { unsafe {
    let all = *((BASE.load(Relaxed) + HAPPENED as u64) as *const u64);
    if all == 0 || *((all + 0x1c) as *const u32) != 1000 { return false; }
    let (block, byte, mask) = bit(number);
    let head = *((all + 0x38) as *const u64);
    let mut n = *((head + 8) as *const u64);
    while *((n + 0x19) as *const u8) == 0 {
        let k = *((n + 0x20) as *const u32);
        if k == block {
            let at = match *((n + 0x28) as *const u32) { 1 => *((all + 0x28) as *const u64) + *((all + 0x20) as *const u32) as u64 * *((n + 0x30) as *const u32) as u64, 2 => *((n + 0x30) as *const u64), _ => return false };
            if at == 0 { return false; }
            *((at as *mut u8).add(byte)) |= mask;
            return true;
        }
        n = *((if k < block { n + 0x10 } else { n }) as *const u64);
    }
    false
} }
unsafe fn travel(o: u64) { unsafe {
    let base = BASE.load(Relaxed);
    let people = *((base + PEOPLE as u64) as *const u64);
    let there = people != 0 && *((people + 0x60) as *const u64) != 0;
    let who = if there { *((people + 0x60) as *const u64) } else { 0 };
    let other = WHO.swap(who, Relaxed) != who;
    let mut way = WAY.lock().unwrap();
    if let Some((to, since, left, back)) = way.as_mut() {
        if !there || other { *left = true; *back = None; }
        else if *left {
            // four seconds after the hunter is there again: where the camera stands tells whether it is the right place
            if back.get_or_insert_with(Instant::now).elapsed().as_secs_f32() > 4.0 {
                let c = *((o + GAMES as u64) as *const u64);
                let p = if c != 0 { *((c + 0x40) as *const [f32; 3]) } else { [0.0; 3] };
                println!("DEV   reached {to} after {:.1} s, camera at {:.1} {:.1} {:.1}", since.elapsed().as_secs_f32() - 4.0, p[0], p[1], p[2]);
                *way = None;
                let mut t = TOUR.lock().unwrap();
                if !t.is_empty() { let next = t.remove(0); drop(t); WAITS.store(1, Relaxed); PLACE.store(next, Relaxed); }
            }
        }
        else if since.elapsed().as_secs() > 20 { println!("DEV   {to}: nothing happens"); *way = None; let mut t = TOUR.lock().unwrap(); if !t.is_empty() { PLACE.store(t.remove(0), Relaxed); } }
        return;
    }
    // then every five seconds, for places that begin with a film: its camera stands elsewhere
    static TOLD: Mutex<Option<Instant>> = Mutex::new(None);
    static ASKED: OnceLock<bool> = OnceLock::new();
    if there && *ASKED.get_or_init(|| std::env::var_os("BB_GOTO").is_some()) {
        let mut told = TOLD.lock().unwrap();
        if told.get_or_insert_with(Instant::now).elapsed().as_secs() >= 5 {
            let c = *((o + GAMES as u64) as *const u64);
            if c != 0 { let p = *((c + 0x40) as *const [f32; 3]); println!("DEV   now at {:.1} {:.1} {:.1}", p[0], p[1], p[2]); }
            *told = Some(Instant::now());
        }
    }
    let place = PLACE.load(Relaxed);
    if place == 0 || !there { return; }
    let left = WAITS.load(Relaxed);
    if left > 0 { WAITS.store(left - 1, Relaxed); return; }
    PLACE.store(0, Relaxed); CAMERA.store(0, Relaxed);
    println!("DEV   goes to {place}");
    *way = Some((place, Instant::now(), false, None));
    drop(way);
    for n in before_that(place) { if !happened(*n) { println!("NOTE  {n} could not be noted as happened"); } }
    if let Some(k) = row(place) { let f: unsafe extern "sysv64" fn(u32) = std::mem::transmute(base + RETURN as u64); f(k) }
    else { let f: unsafe extern "sysv64" fn(u64, u32) = std::mem::transmute(base + WARP as u64); f(0, place) }
} }
pub fn begin(program: &mut [u8]) {
    let base = program.as_ptr() as u64;
    if program.get(ASK..ASK + 17) != Some(&BEGINS[..]) { println!("NOTE  another version of the title: its test switches are not known"); return; }
    if let Some(own) = before(program, STEP, &STEP_BEGINS, step as *const () as u64) { let _ = STEPS.set(unsafe { std::mem::transmute::<*mut u8, Step>(own) }); BASE.store(base, Relaxed); }
    if program.get(TITLE_AT..TITLE_AT + 14) == Some(&TITLE_BEGINS[..]) {
        // mov rdi, r14 (the game's step); call ours; jump behind it all
        let mut c = vec![0x4c, 0x89, 0xf7, 0x48, 0xb8]; c.extend((title as *const () as u64).to_le_bytes()); c.extend([0xff, 0xd0, 0xeb]);
        c.push((TITLE_END - TITLE_AT - c.len() - 1) as u8);
        program[TITLE_AT..TITLE_AT + c.len()].copy_from_slice(&c);
        if let Ok(b) = std::env::var("BB_BOOT") { match BOOTS.iter().position(|x| x.0 == b) { Some(k) => { BOOT.store(k as u32, Relaxed); if k > 0 { mend(program); } } None => println!("NOTE  BB_BOOT: {b} is not known") } }
    }
    if let Ok(v) = std::env::var("BB_VIEW") { VIEW.store(if v == "menus" { 2 } else { 1 }, Relaxed); ON.store(0b110, Relaxed); }
    if let Ok(t) = std::env::var("BB_OPEN") { VIEW.store(2, Relaxed); ON.store(0b110, Relaxed); *TRY.lock().unwrap() = t.leak().split(',').chain([""]).collect(); }
    if crate::studio::copied() {
        crate::english::begin(program);
        if program.get(ASKS + 7..ASKS + 20) == Some(&ASKS_REST[..]) {
            // mov rcx, our text; what stood there; ret. The text lies behind it
            let own = unsafe { VirtualAlloc(0, 256, 0x3000, 0x40) };
            if !own.is_null() {
                let text = own as u64 + 64;
                let mut c = vec![0x48, 0xb9]; c.extend(text.to_le_bytes()); c.extend(ASKS_REST); c.push(0xc3);
                unsafe { std::ptr::copy_nonoverlapping(c.as_ptr(), own, c.len()) };
                let mut to = vec![0x48, 0xb8]; to.extend((own as u64).to_le_bytes()); to.extend([0xff, 0xd0]); to.resize(20, 0x90);
                program[ASKS..ASKS + 20].copy_from_slice(&to);
                NAME.store(text, Relaxed);
            }
        } else { println!("NOTE  the menus cannot be chosen"); }
    }
    let mut all: Vec<u32> = std::env::var("BB_GOTO").unwrap_or_default().split(',').filter_map(|p| p.parse().ok()).collect();
    if !all.is_empty() { go(all.remove(0)); WAITS.store(60, Relaxed); *TOUR.lock().unwrap() = all; }
    let Ok(s) = std::env::var("BB_DEV") else { return };
    let _ = SET.set(read(&s));
    if let Some(own) = before(program, ASK, &BEGINS, asked as *const () as u64) { let _ = BEFORE.set(unsafe { std::mem::transmute::<*mut u8, Asked>(own) }); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_lantern_has_a_row() { assert_eq!([2100999, 2110950, 2800953, 3600952].map(row), [None, Some(2112950), Some(2802953), Some(3602952)]); }
    #[test]
    fn the_viewer_goes_round() {
        let a = [3, 3, 4, 7, 7, 7];
        assert_eq!([0, 1, 6].map(|s| turn(&a, s, 0x20)), [1, 2, 1]);
        assert_eq!([0, 1, 6].map(|s| turn(&a, s, 0x80)), [6, 6, 5]);
        assert_eq!([0, 2, 3, 5].map(|s| turn(&a, s, 0x40)), [1, 3, 4, 1]);
        assert_eq!([0, 2, 3, 5].map(|s| turn(&a, s, 0x10)), [4, 4, 1, 3]);
        assert_eq!(turn(&a, 4, 0), 4);
    }
    #[test]
    fn marks_have_their_bits() { assert_eq!([6005, 12500000, 12500810].map(bit), [(6, 0, 0x04), (12500, 0, 0x80), (12500, 101, 0x20)]); }
    #[test]
    fn switches_are_read_and_names_found() {
        let s = read("Game.IsPlaytestMode=1  GameData.AllNoHit=0 ?");
        assert_eq!((s.len(), s["Game.IsPlaytestMode"], s["GameData.AllNoHit"]), (2, true, false));
        let long: Vec<u16> = "GameData.AllNoHit".encode_utf16().collect();
        assert_eq!(unsafe { name([0, long.as_ptr() as u64, 0, 17, 31].as_ptr()) }, "GameData.AllNoHit");
        assert_eq!(unsafe { name([0, 0x0062_0061, 0, 2, 7].as_ptr()) }, "ab");
        assert_eq!(jump(0x1122)[..4], [0x48, 0xb8, 0x22, 0x11]);
    }    #[test]
    fn the_camera_flies_where_the_sticks_point() {
        let far = |a: [f32; 4], b: [f32; 4]| (0..3).map(|k| (a[k] - b[k]).abs()).fold(0.0, f32::max);
        for side in [1.0, -1.0] {
            let begin = [[side, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [5.0, 6.0, 7.0, 1.0]];
            let mut m = begin;
            fly(&mut m, side, &(0, [128; 4], [0; 2]), 0.1); // hands off: it stays
            assert!((0..4).all(|k| far(m[k], begin[k]) < 1e-5), "{m:?}");
            fly(&mut m, side, &(0, [128, 0, 128, 128], [0; 2]), 0.1); // forward
            assert!((m[3][2] - 7.7).abs() < 0.02 && m[3][3] == 1.0);
            fly(&mut m, side, &(0, [255, 128, 128, 128], [0, 255]), 0.1); // to its right, and up
            assert!((m[3][0] - 5.0 - side * 0.7).abs() < 0.01 && (m[3][1] - 6.7).abs() < 0.01);
            for _ in 0..40 { fly(&mut m, side, &(0, [128, 128, 255, 0], [0; 2]), 0.1); } // turning and looking up: never over the top, always square
            let dot = |a: [f32; 4], b: [f32; 4]| (0..3).map(|k| a[k] * b[k]).sum::<f32>();
            assert!(m[2][1] > 0.99 && m[1][1] > 0.0 && dot(m[0], m[1]).abs() < 1e-5 && dot(m[1], m[2]).abs() < 1e-5 && (dot(m[1], m[1]) - 1.0).abs() < 1e-5);
        }
    }
}
