// SPDX-License-Identifier: GPL-3.0-or-later
//! What the title shows in the corners while one plays: health and breath, what is at hand, blood echoes. It draws them over the
//! finished scene, and with `upscale` they lie on a layer of their own (`between`). So they can go away while nothing happens and come
//! back when they are needed (`hud=1`), and what is at hand and the echoes can stand in the lower corners (`hud=2`), of a wide picture too (`hud=3`). See docs/looks.md.
//! `compass=1` lays a compass over the top, with a mark where the hunter fell last; `between` draws it.
use std::{sync::{atomic::{AtomicU32, Ordering::Relaxed}, Mutex}, time::Instant};

/// One piece, in points of the picture: where the title draws it, how far it moves, how much of it shows, and whether it moves at all.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece { pub from: [f32; 4], pub by: [f32; 2], pub show: f32, pub moves: f32 }
const NONE: Piece = Piece { from: [0.0; 4], by: [0.0; 2], show: 1.0, moves: 0.0 };
/// For the programs of `between`: the pieces, and how much shows of all that lies over the scene.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hud { pub pieces: [Piece; 3], pub all: f32, pub compass: Compass }
/// The middle of the picture across and how many points one of the title's 1080 rows has; where one looks, clockwise from the north; how much of
/// it shows; the mark, clockwise from where one looks, and whether there is one; how far one turned since the last picture; and whether the
/// picture has red and blue the other way round.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Compass { pub middle: f32, pub scale: f32, pub looks: f32, pub show: f32, pub mark: f32, pub marked: f32, pub turned: f32, pub swapped: f32 }
impl Hud {
    /// The same for the picture halfway between the last one and this.
    pub fn halfway(mut self) -> Hud { let c = &mut self.compass; c.looks -= c.turned / 2.0; c.mark += c.turned / 2.0; self }
}

/// In the title's own 1920 by 1080: the bars, which grow to the right with the hunter; bottles, bullets and the thing at hand; echoes and insight.
const BARS: [f32; 4] = [96.0, 54.0, 860.0, 95.0];
const ITEMS: [f32; 4] = [96.0, 95.0, 640.0, 226.0];
const ECHOES: [f32; 4] = [1560.0, 54.0, 1810.0, 210.0];
/// How far down the last two go for `hud=2`.
const DOWN: [f32; 2] = [800.0, 846.0];

/// What the hunter has: health and breath, each now and at most.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Has { pub health: i32, pub most: i32, pub breath: i32, pub deep: i32 }
/// Seconds all stays after the last reason, and how long coming and going take.
const STAYS: f32 = 5.0;
const COMES: f32 = 0.12;
const GOES: f32 = 0.7;
/// Buttons that use what is shown: the arrows, both hands, item, bottle, the touch pad, and the right stick, which fixes on a foe.
const WAKES: u32 = crate::pad::PAD | crate::pad::LEFT | crate::pad::RIGHT | 0x10 | 0x20 | 0x40 | 0x80 | 0x100 | 0x200 | 0x400 | 0x800 | 0x1000 | 0x8000 | 4;

/// Whether what the hunter has is by itself a reason to show it.
fn needs(h: Has) -> bool { h.health * 5 < h.most * 2 || h.breath < h.deep }
/// The place of the hunter and the map it is on, as the title numbers it.
pub type Place = ([f32; 3], u32);
struct Now { has: Option<Has>, menu: bool, reason: Instant, last: Instant, show: f32, at: Option<Place>, fell: Option<Place>, looked: f32, turned: Instant, compass: f32 }
static NOW: Mutex<Option<Now>> = Mutex::new(None);
fn with<T>(f: impl FnOnce(&mut Now) -> T) -> T { let mut n = NOW.lock().unwrap(); let t = Instant::now(); f(n.get_or_insert(Now { has: None, menu: false, reason: t, last: t, show: 1.0, at: None, fell: None, looked: 0.0, turned: t, compass: 1.0 })) }
/// Each step of the game: what the hunter has, if there is one, whether a menu of the title is open, and where the hunter is.
pub fn tick(has: Option<Has>, menu: bool, at: Option<Place>) {
    with(|n| {
        if has != n.has || menu || has.is_none_or(needs) { n.reason = Instant::now(); }
        let was = n.fell;
        n.fell = fell(n.fell, n.has, has, at);
        // for tests: BB_FELL=x,y,z, a mark there from the start
        static TEST: std::sync::OnceLock<Option<[f32; 3]>> = std::sync::OnceLock::new();
        if let (Some(m), None, Some(at)) = (TEST.get_or_init(|| { let v: Vec<f32> = std::env::var("BB_FELL").ok()?.split(',').filter_map(|v| v.parse().ok()).collect(); v.try_into().ok() }), n.has, at) { n.fell = Some((*m, at.1)); }
        if n.fell != was { println!("HUD   {}", if n.fell.is_some() { "the hunter fell: the compass marks it" } else { "the hunter is back where they fell" }); }
        (n.has, n.menu, n.at) = (has, menu, at);
    });
}
/// How near one has to come to the place for its mark to go.
const BACK: f32 = 3.0;
/// The mark: set where the hunter falls, taken away when they come there again.
fn fell(mark: Option<Place>, was: Option<Has>, has: Option<Has>, at: Option<Place>) -> Option<Place> {
    let (Some(h), Some(at)) = (has, at) else { return mark };
    if h.most > 0 && h.health <= 0 { return if was.is_some_and(|w| w.health > 0) { Some(at) } else { mark }; }
    mark.filter(|m| !same(m.1, at.1) || (0..3).map(|k| (m.0[k] - at.0[k]).powi(2)).sum::<f32>() > BACK * BACK)
}
/// Whether two parts of maps lie beside each other: those of one area share their numbers for places.
fn same(a: u32, b: u32) -> bool { a >> 24 == b >> 24 }
/// The camera of the last picture: its rows turn what the world has into right, up and ahead. And how many pictures came since.
static SIGHT: Mutex<Option<([[f32; 3]; 3], u32)>> = Mutex::new(None);
pub fn sees(turn: [[f32; 3]; 3]) { if crate::looks::looks().compass { *SIGHT.lock().unwrap() = Some((turn, 0)); } }
/// Where a camera looks, clockwise from the north, which is where the third number of a place grows.
fn looks(turn: &[[f32; 3]; 3]) -> f32 {
    let (r, f) = (turn[0], turn[2]);
    // some titles count places the other way round: towards the right hand is always clockwise
    f[0].atan2(f[2]) * if f[2] * r[0] - f[0] * r[2] < 0.0 { -1.0 } else { 1.0 }
}
/// Where a place lies, clockwise from where the camera looks.
fn towards(turn: &[[f32; 3]; 3], from: [f32; 3], to: [f32; 3]) -> f32 {
    let on = |a: [f32; 3]| a[0] * (to[0] - from[0]) + a[2] * (to[2] - from[2]);
    on(turn[0]).atan2(on(turn[2]))
}
/// Seconds the compass stays after the camera turned, and how much of a turn between two pictures counts.
const LOOKS: f32 = 2.0;
const TURNS: f32 = 0.004;
/// What goes to the title from the controller.
pub fn pressed(buttons: u32) { if buttons & WAKES != 0 { with(|n| n.reason = Instant::now()); } }
/// One step of coming or going, over `t` seconds.
fn next(show: f32, wanted: bool, t: f32) -> f32 { if wanted { (show + t / COMES).min(1.0) } else { (show - t / GOES).max(0.0) } }

/// Photo mode: nothing at all lies over the scene.
pub static BARE: AtomicU32 = AtomicU32::new(0);
/// Whether the layer is needed for this, also without pictures in between.
pub fn wanted() -> bool { crate::looks::looks().hud > 0 || crate::looks::looks().compass || BARE.load(Relaxed) != 0 }

fn pieces(hud: u32, show: f32, playing: bool, size: (f32, f32)) -> [Piece; 3] {
    if hud == 0 || !playing { return [NONE; 3]; }
    let s = size.1 / 1080.0;
    let left = (size.0 - 1920.0 * s) / 2.0;
    // for `hud=3` they go out to the sides of a wide picture
    let out = if hud == 3 { left } else { 0.0 };
    let piece = |b: [f32; 4], side: f32, down: f32| Piece { from: [left + b[0] * s, b[1] * s, left + b[2] * s, b[3] * s].map(f32::round), by: [(side * out).round(), (down * s).round()], show, moves: (down > 0.0 || out > 0.0) as u32 as f32 };
    let down = if hud >= 2 { DOWN } else { [0.0; 2] };
    [piece(BARS, -1.0, 0.0), piece(ITEMS, -1.0, down[0]), piece(ECHOES, 1.0, down[1])]
}
/// For the next picture, of this size.
pub fn given(size: (u32, u32)) -> Hud {
    let hud = crate::looks::looks().hud;
    let all = if BARE.load(Relaxed) != 0 { 0.0 } else { 1.0 };
    let sight = { let mut s = SIGHT.lock().unwrap(); if let Some(s) = s.as_mut() { s.1 += 1; } s.filter(|s| s.1 < 5) };
    with(|n| {
        let t = Instant::now();
        let (by, needed) = ((t - n.last).as_secs_f32(), n.reason.elapsed().as_secs_f32() < STAYS);
        n.show = next(n.show, needed, by);
        n.last = t;
        let playing = n.has.is_some() && !n.menu;
        let mut compass = Compass { middle: size.0 as f32 / 2.0, scale: size.1 as f32 / 1080.0, ..Default::default() };
        if let (true, Some((turn, _)), Some(at)) = (crate::looks::looks().compass && playing, sight, n.at) {
            use std::f32::consts::{PI, TAU};
            compass.looks = looks(&turn);
            compass.turned = (compass.looks - n.looked + PI).rem_euclid(TAU) - PI;
            n.looked = compass.looks;
            if compass.turned.abs() > TURNS { n.turned = t; }
            if compass.turned.abs() > 0.5 { compass.turned = 0.0; } // the camera jumped
            n.compass = next(n.compass, hud == 0 || needed || n.turned.elapsed().as_secs_f32() < LOOKS, by);
            compass.show = n.compass;
            if let Some(m) = n.fell.filter(|m| same(m.1, at.1) && n.has.is_some_and(|h| h.health > 0)) { (compass.mark, compass.marked) = (towards(&turn, at.0, m.0), 1.0); }
        }
        Hud { pieces: pieces(hud, n.show, playing, (size.0 as f32, size.1 as f32)), all, compass }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn when_it_is_needed() {
        let full = Has { health: 500, most: 500, breath: 90, deep: 90 };
        assert!(!needs(full) && !needs(Has { health: 300, ..full }) && needs(Has { health: 199, ..full }) && needs(Has { breath: 89, ..full }));
        assert_eq!((next(0.0, true, 1.0), next(1.0, false, 1.0), next(0.0, false, 0.1)), (1.0, 0.0, 0.0));
        assert!((next(1.0, false, GOES / 2.0) - 0.5).abs() < 1e-5);
    }
    #[test]
    fn where_it_stands() {
        assert_eq!(pieces(0, 0.0, true, (1920.0, 1080.0)), [NONE; 3]);
        assert_eq!(pieces(2, 0.0, false, (1920.0, 1080.0)), [NONE; 3], "a menu is open: all as the title has it");
        let p = pieces(2, 0.5, true, (5160.0, 2160.0));
        assert_eq!((p[1].from, p[1].by, p[1].moves), ([852.0, 190.0, 1940.0, 452.0], [0.0, 1600.0], 1.0), "in a wide picture it stays in the middle part");
        let p = pieces(3, 0.5, true, (5160.0, 2160.0));
        assert_eq!((p[0].from[0] + p[0].by[0], p[0].by[1], p[0].moves, p[1].by, p[2].by), (192.0, 0.0, 1.0, [-660.0, 1600.0], [660.0, 1692.0]), "and with 3 it goes out to its sides");
        assert_eq!(pieces(3, 0.5, true, (3840.0, 2160.0)), pieces(2, 0.5, true, (3840.0, 2160.0)));
        for p in pieces(2, 0.5, true, (1920.0, 1080.0)) { assert!(p.from[3] + p.by[1] <= 1062.0); }
        assert_eq!(std::mem::size_of::<Hud>(), 33 * 4);
    }
    #[test]
    fn the_compass() {
        use std::f32::consts::{FRAC_PI_2, PI};
        let near = |a: f32, b: f32| assert!((a - b).abs() < 1e-5, "{a} {b}");
        // north, and a quarter to the right hand, in a world whose first number grows to the right of its third, and in one the other way round
        for s in [1.0, -1.0] {
            let north = [[s, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
            let east = [[0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [s, 0.0, 0.0]];
            near(looks(&north), 0.0); near(looks(&east), FRAC_PI_2);
            near(towards(&north, [5.0, 0.0, 5.0], [5.0 + s, 9.0, 5.0]), FRAC_PI_2);
            near(towards(&east, [5.0, 0.0, 5.0], [5.0 + 2.0 * s, 9.0, 5.0]), 0.0);
            near(towards(&north, [0.0; 3], [0.0, 0.0, -1.0]).abs(), PI);
        }
        let h = Hud { pieces: [NONE; 3], all: 1.0, compass: Compass { looks: 1.0, mark: 0.5, turned: 0.2, ..Default::default() } }.halfway().compass;
        near(h.looks, 0.9); near(h.mark, 0.6);
    }
    #[test]
    fn where_the_hunter_fell() {
        let (well, dead) = (Some(Has { health: 9, most: 9, breath: 1, deep: 1 }), Some(Has { health: 0, most: 9, breath: 1, deep: 1 }));
        let at = |x: f32, map: u32| Some(([x, 0.0, 0.0], map));
        let m = fell(None, well, dead, at(50.0, 0x1801_0000));
        assert_eq!(m, at(50.0, 0x1801_0000));
        assert_eq!(fell(m, dead, dead, at(51.0, 0x1801_0000)), m, "it stays where it was set");
        assert_eq!((fell(m, dead, None, None), fell(m, None, well, at(0.0, 0x1801_0000)), fell(m, well, well, at(50.0, 0x1501_0000))), (m, m, m), "gone, far away, or on another map");
        assert_eq!(fell(m, well, well, at(52.0, 0x1800_0000)), None);
        assert_eq!(fell(m, well, dead, at(9.0, 0x1801_0000)), at(9.0, 0x1801_0000), "a new one takes its place");
    }
}
