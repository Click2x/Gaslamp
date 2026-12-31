// SPDX-License-Identifier: GPL-3.0-or-later
//! What we draw better than the original, as the player set it: looks.txt beside Play.cmd (only `play` reads it), or BB_LOOKS="height=1440 filter=16" for one run
//! (BB_LOOKS="" is the original). Without either, all is as the title asks for it. width=3440 beside height=1440 is a wide picture:
//! the title's camera then sees more at the sides, menus stay in shape in the middle.
use std::sync::{atomic::{AtomicPtr, Ordering}, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Looks {
    /// how many rows a picture of screen size is drawn with; the title's own are 1080. In steps of 180, so that half of it stays whole
    pub height: u32,
    /// and with how many points in a row; the title's own are 1920. Without it the shape stays 16 to 9
    pub width: u32,
    /// from how many places along a slanted surface a texture is taken, at least; 0: as the title says
    pub filter: u32,
    /// the finished picture goes into the window in our own, clean way
    pub stretch: bool,
    /// how many rows the picture has after our own upscaling over time, before the menus are drawn over it; 0: without it
    pub upscale: u32,
    /// rays: 1 for the shade in corners, 2 for shadows of the lamps too, 3 for reflections too
    pub rays: u32,
    /// how many pictures a second are shown: 30, the title's own, or 60 with ours in between. Needs `upscale`, which knows how things move
    pub frames: u32,
    /// The game itself runs at 60 (`pace=60`), with nothing of ours in between
    pub pace: u32,
    /// how thick the air is that lamps light up: 0 to 100, 0 is the title's own. Needs `rays=3`
    pub fog: u32,
    /// the game begins on the whole screen
    pub full: bool,
    /// what moves fast is smeared, as the title does it
    pub smear: bool,
    /// red, green and blue drift apart towards the sides, as through a cheap lens; so the title does it
    pub fringe: bool,
    /// numbers over the running game: 1 the pictures per second, 2 much more (`meter`)
    pub numbers: u32,
    /// health, items and echoes in the corners: 0 as the title has them, 1 they go away while nothing happens, 2 and items and echoes stand below, 3 and all goes out to the sides of a wide picture. Needs `upscale`
    pub hud: u32,
    /// a compass at the top, with a mark where the hunter fell last. Needs `upscale`
    pub compass: bool,
    /// the shoulder buttons and the triggers of a controller change places: the blows lie on the triggers
    pub triggers: bool,
    /// the game stands still while our menu is open
    pub pause: bool,
    /// the mouse turns the camera (`mouse`)
    pub mouse: u32,
    /// the camera sees so many hundredths more to all sides (`view`)
    pub view: u32,
    /// the makers' names are shown before the title
    pub logos: bool,
    /// the buttons in the hints: 0 the title's own, 1 those but sharp, 2 an Xbox controller's, 3 keyboard and mouse
    pub icons: u32,
}
const ORIGINAL: Looks = Looks { height: 1080, width: 1920, filter: 0, stretch: false, upscale: 0, rays: 0, frames: 30, pace: 30, fog: 0, full: false, smear: true, fringe: true, numbers: 0, hud: 0, compass: false, triggers: false, pause: false, mouse: 0, view: 0, logos: true, icons: 0 };
/// The title's programs for that, and for soft edges in the finished scene (as `upscale::MOVES`).
pub const SMEAR: u64 = 0xf36e_5b34_d991_e017;
/// Its sister, which reads the same number at the same place: Yahar'gul, the woods, the nightmare and others have this one.
pub const SMEAR_TOO: u64 = 0x0959_9fa0_25c5_7a47;
pub const SOFTEN: u64 = 0x71f0_24b3_9a37_a0a0;
/// The one for corners that lays the picture over itself three times, once for each colour, each a little narrower.
pub const FRINGE: u64 = 0x88be_cc84_16c9_ee8e;
/// The same for the cathedral and what lies above it, in five smaller steps from red to blue: two more places after the three.
pub const FRINGE_TOO: u64 = 0x2504_3b47_5b70_4a52;
/// Where its places stand among its numbers, in words: four rows of four each. Red is the first.
pub const FRINGES: [u32; 5] = [0x380, 0x390, 0x3a0, 0x3b0, 0x3c0];
/// Gives green and blue the size of red. Only where the three differ in nothing but size: the same program could also serve for something else.
pub fn together(red: [u32; 16], other: [u32; 16]) -> Option<[u32; 16]> {
    let wide = |m: &[u32; 16]| [f32::from_bits(m[0]), f32::from_bits(m[5])];
    let (a, b) = (wide(&red), wide(&other));
    let near = (0..2).all(|k| a[k] == 1.0 && (0.9..=1.0).contains(&b[k])) && a != b;
    // what is narrower is so round the middle: half of what is missing lies on each side
    let round = [(3, 0), (7, 1)].iter().all(|&(k, n)| f32::from_bits(red[k]) == 0.0 && (f32::from_bits(other[k]) - (1.0 - b[n]) / 2.0).abs() < 1e-4);
    (near && round).then_some(red)
}

pub fn read(s: &str) -> (Looks, Vec<String>) {
    let (mut l, mut odd, mut width) = (ORIGINAL, vec![], None);
    for w in s.lines().map(|x| x.split('#').next().unwrap()).flat_map(str::split_whitespace) {
        match w.split_once('=').and_then(|(k, v)| Some((k, v.parse::<u32>().ok()?))) {
            Some(("height", v)) if (1080..=2160).contains(&v) && v % 180 == 0 => l.height = v,
            Some(("width", v)) if v % 2 == 0 => width = Some(v),
            Some(("filter", v)) if matches!(v, 0 | 2 | 4 | 8 | 16) => l.filter = v,
            Some(("stretch", v)) if v < 2 => l.stretch = v == 1,
            Some(("upscale", v)) if v == 0 || (1080..=2160).contains(&v) && v % 180 == 0 => l.upscale = v,
            Some(("rays", v)) if v < 4 => l.rays = v,
            Some(("frames", v)) if v == 30 || v == 60 => l.frames = v,
            Some(("pace", v)) if v == 30 || v == 60 => l.pace = v,
            Some(("fog", v)) if v <= 100 => l.fog = v,
            Some(("full", v)) if v < 2 => l.full = v == 1,
            Some(("smear", v)) if v < 2 => l.smear = v == 1,
            Some(("fringe", v)) if v < 2 => l.fringe = v == 1,
            Some(("numbers", v)) if v < 3 => l.numbers = v,
            Some(("hud", v)) if v < 4 => l.hud = v,
            Some(("compass", v)) if v < 2 => l.compass = v == 1,
            Some(("triggers", v)) if v < 2 => l.triggers = v == 1,
            Some(("pause", v)) if v < 2 => l.pause = v == 1,
            Some(("view", v)) if v <= 40 => l.view = v,
            Some(("mouse", v)) if v <= 100 => l.mouse = v,
            Some(("icons", v)) if v < 4 => l.icons = v,
            Some(("logos", v)) if v < 2 => l.logos = v == 1,
            _ => odd.push(w.to_string()),
        }
    }
    let plain = l.height * 16 / 9;
    l.width = width.unwrap_or(plain);
    // up to twice as wide as 16 to 9
    if !(plain..=2 * plain).contains(&l.width) { odd.push(format!("width={} beside height={}", l.width, l.height)); l.width = plain; }
    if l.upscale > 0 && l.upscale < l.height { odd.push(format!("upscale={} below height={}", l.upscale, l.height)); l.upscale = 0; }
    if l.hud > 0 && l.upscale == 0 { odd.push(format!("hud={} without upscale", l.hud)); l.hud = 0; }
    if l.compass && l.upscale == 0 { odd.push("compass=1 without upscale".into()); l.compass = false; }
    if l.frames > 30 && l.upscale == 0 { odd.push(format!("frames={} without upscale", l.frames)); l.frames = 30; }
    if l.pace > 30 && l.frames > 30 { odd.push(format!("frames={} beside pace={}", l.frames, l.pace)); l.frames = 30; }
    if l.fog > 0 && l.rays < 3 { odd.push(format!("fog={} without rays=3", l.fog)); l.fog = 0; }
    (l, odd)
}
/// The settings as text: BB_LOOKS, or for `play` looks.txt.
pub fn text() -> String { std::env::var("BB_LOOKS").ok().or_else(|| std::fs::read_to_string("looks.txt").ok().filter(|_| std::env::args().nth(1).as_deref() == Some("play"))).unwrap_or_default() }
static NOW: AtomicPtr<Looks> = AtomicPtr::new(std::ptr::null_mut());
static NEXT: AtomicPtr<Looks> = AtomicPtr::new(std::ptr::null_mut());
pub fn looks() -> &'static Looks {
    if let Some(l) = unsafe { NOW.load(Ordering::Acquire).as_ref() } { return l; }
    static FIRST: OnceLock<Looks> = OnceLock::new();
    FIRST.get_or_init(|| {
        let (l, odd) = read(&text());
        for w in odd { println!("NOTE  looks: {w} is not understood"); }
        if l != ORIGINAL { println!("      {l:?}"); }
        l
    })
}
/// The menu in the game: other settings from the next picture on, as far as that goes without a new start. Whether all of them count now.
pub fn change(text: &str) -> bool {
    let (was, l) = (*looks(), read(text).0);
    // without rays at the start the card was not made ready for them; and the shade in corners cannot be handed back to the title
    let rays = was.rays > 0 && l.rays > 0;
    let now = Looks { numbers: l.numbers, hud: if was.upscale > 0 { l.hud } else { 0 }, compass: l.compass && was.upscale > 0, triggers: l.triggers, pause: l.pause, mouse: l.mouse, view: l.view, icons: l.icons, smear: l.smear, fringe: l.fringe, full: l.full, rays: if rays { l.rays } else { was.rays }, fog: if rays { l.fog } else { was.fog }, ..was };
    NEXT.store(Box::into_raw(Box::new(now)), Ordering::Release); // a few bytes for each press, never given back: others may still read the old ones
    now == l
}
/// Between two pictures.
pub fn turn() { let n = NEXT.swap(std::ptr::null_mut(), Ordering::AcqRel); if !n.is_null() { println!("      the menu: {:?}", unsafe { &*n }); NOW.store(n, Ordering::Release); } }
/// Pictures of the screen come in three sizes. The title's own; MORE: as many points as the scene is drawn with; MOST: as many as
/// it has after the upscaling, for the menus and what is shown.
pub const MORE: u8 = 1;
pub const MOST: u8 = 2;
/// Whether pictures of the screen are anything else than the title knows them.
pub fn more() -> bool { let l = looks(); (l.width, l.height) != (1920, 1080) || l.upscale > 0 || l.rays > 0 }
fn size(level: u8) -> (u32, u32) { let l = looks(); match level { 0 => (1920, 1080), MOST if l.upscale > 0 => (l.width * l.upscale / l.height, l.upscale), _ => (l.width, l.height) } }
/// How much larger, across and down, a picture of this level is.
pub fn scale(level: u8) -> [f32; 2] { let (w, h) = size(level); [w as f32 / 1920.0, h as f32 / 1080.0] }
/// The points of such a picture, for a whole screen of the title.
pub fn screen(level: u8) -> [u32; 2] { let (w, h) = size(level); [w, h] }
/// A size in points of the title, in points of a picture of this level.
pub fn larger(w: u32, h: u32, level: u8) -> (u32, u32) { let (a, b) = size(level); ((w * a).div_ceil(1920), (h * b).div_ceil(1080)) }
/// How wide the picture is for its height.
pub fn shape() -> f32 { let l = looks(); l.width as f32 / l.height as f32 }
/// For a wide picture: where the part of 16 to 9 in its middle begins, and how wide it is.
pub fn middle(level: u8) -> Option<(f32, f32)> { let (a, b) = size(level); let w = b * 16 / 9; (a > w).then_some(((a - w) as f32 / 2.0, w as f32)) }

/// The title's cameras begin as four numbers in its program: how far they open, the shape 16 to 9, the nearest and the farthest
/// they see. All places where the shape stands in the program (its first module, version 1.0), and what must stand there.
const CAMERAS: [usize; 27] = [0x14312a5, 0x1432e83, 0x14334f5, 0x1436252, 0x1436327, 0x14363b0, 0x143a35d, 0x144450c, 0x14462bc, 0x157038a, 0x157062a, 0x15708cc, 0x1570b67, 0x197409e,
    0x199eb04, 0x19a6172, 0x19ba4c8, 0x1a081e6, 0x1a08482, 0x1a0871f, 0x1a089bc, 0x1a08c59, 0x1d1456c, 0x1d16632, 0x1da8006, 0x1edcae3, 0x1edcd81];
/// Gives them the shape of a wide picture, so that the title itself also keeps what is seen at the sides. Nothing on the disk changes.
pub fn widen(program: &mut [u8]) {
    if middle(MORE).is_none() { return; }
    let was = (16.0f32 / 9.0).to_le_bytes();
    if CAMERAS.iter().any(|a| program.get(*a..*a + 4) != Some(&was[..])) { println!("NOTE  looks: this is another version of the title, its cameras stay as they are"); return; }
    for a in CAMERAS { program[a..a + 4].copy_from_slice(&shape().to_le_bytes()); }
}
/// Whether a picture that draws go into belongs to the screen: as wide as at least half of it, and of its shape. Its rows
/// may be known only up to whole tiles.
pub fn of_screen(width: u32, height: u32) -> bool { width >= 960 && (height * 16).abs_diff(width * 9) <= 64 * 16 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn colours_stay_together() {
        let place = |x: f32, y: f32, right: f32, down: f32| { let mut m = [0f32; 16]; (m[0], m[3], m[5], m[7], m[10], m[15]) = (x, right, y, down, 1.0, 1.0); m.map(f32::to_bits) };
        let red = place(1.0, 1.0, 0.0, 0.0);
        assert_eq!(together(red, place(0.994, 1.0, 0.003, 0.0)), Some(red));
        assert_eq!(together(red, red), None, "nothing to do");
        assert_eq!(together(red, place(1.0, 1.0, 0.003, 0.0)), None, "moved, not narrower: something else");
        assert_eq!(together(red, place(0.5, 0.5, 0.25, 0.25)), None, "far too small for a lens");
        assert_eq!(together(place(0.5, 1.0, 0.0, 0.0), place(0.994, 1.0, 0.003, 0.0)), None);
        assert!(!read("fringe=0").0.fringe && read("fringe=2").1.len() == 1);
    }
    #[test]
    fn settings_and_shapes() {
        assert_eq!(read("height=1440 # sharper\nfilter=16\n"), (Looks { height: 1440, width: 2560, filter: 16, stretch: false, upscale: 0, ..ORIGINAL }, vec![]));
        assert_eq!(read("width=3440 height=1440 stretch=1").0, Looks { height: 1440, width: 3440, filter: 0, stretch: true, upscale: 0, ..ORIGINAL });
        assert_eq!(read("height=1440 upscale=2160").0, Looks { height: 1440, width: 2560, filter: 0, stretch: false, upscale: 2160, ..ORIGINAL });
        assert_eq!(read("height=1440 upscale=1080").1, vec!["upscale=1080 below height=1440".to_string()]);
        assert_eq!(read("height=1440 upscale=2160 frames=60").0.frames, 60);
        assert_eq!((read("pace=60").0.pace, read("upscale=2160 pace=60 frames=60").0.frames), (60, 30));
        assert_eq!((read("upscale=2160 hud=2 pause=1").0.hud, read("hud=1").0.hud, read("pause=1").0.pause), (2, 0, true));
        assert_eq!((read("mouse=25 logos=0").0.mouse, read("mouse=25 logos=0").0.logos, read("mouse=101").1.len()), (25, false, 1));
        assert_eq!(read("frames=60"), (ORIGINAL, vec!["frames=60 without upscale".to_string()]));
        assert_eq!(read("width=1280"), (ORIGINAL, vec!["width=1280 beside height=1080".into()]));
        assert_eq!(read(" height=720 colour=9 filter"), (ORIGINAL, vec!["height=720".into(), "colour=9".into(), "filter".into()]));
        assert_eq!([(1920, 1080), (1920, 1088), (960, 540), (960, 576), (1024, 1024), (1176, 441), (480, 270), (2048, 1024)].map(|(w, h)| of_screen(w, h)), [true, true, true, true, false, false, false, false]);
    }
}
