// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws and compute work on the PC's graphics card: takes the console's registers as they are at a draw and does the same with
//! Vulkan. Programs go through `shade`, memory is shared, pictures are kept on the card and taken from memory when they changed.
use crate::{arena, gcn::{self, From, Need, Use}, gfx::{self, at, ok, Gfx}, gpu::{count, took, Regs, Work}, looks::{MORE, MOST}, ours::note, pad::{due_at, moment, since, Press}, shade::{self, Ask, Stage}, tile::{self, Order}, video::Picture, vk::*};
use std::{collections::HashSet, sync::{Arc, atomic::{AtomicBool, AtomicU32, Ordering}, Mutex}};

type Res<T> = Result<T, String>;
/// Tables that are asked many thousand times for each picture: a quick mix of the key is enough, nobody chooses keys against us.
#[derive(Default, Clone, Copy)]
struct Mix(u64);
impl std::hash::Hasher for Mix {
    fn write(&mut self, b: &[u8]) { let mut c = b.chunks_exact(8); for w in &mut c { self.write_u64(u64::from_le_bytes(w.try_into().unwrap())); } let mut last = [0; 8]; last[..c.remainder().len()].copy_from_slice(c.remainder()); if !c.remainder().is_empty() { self.write_u64(u64::from_le_bytes(last)); } }
    fn write_u8(&mut self, v: u8) { self.write_u64(v as u64); }
    fn write_u32(&mut self, v: u32) { self.write_u64(v as u64); }
    fn write_u64(&mut self, v: u64) { self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x9e37_79b9_7f4a_7c15); }
    fn write_usize(&mut self, v: usize) { self.write_u64(v as u64); }
    fn finish(&self) -> u64 { self.0 ^ self.0 >> 32 }
}
type HashMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<Mix>>;

/// What a copy or a fill of the card brings to its place.
enum Brings { From(u64), Words([u32; 2]) }
/// Two words over and over, from `from` bytes behind their beginning.
fn pattern(out: &mut [u8], from: u64, w: [u32; 2]) {
    let two: Vec<u8> = w.iter().flat_map(|w| w.to_le_bytes()).collect();
    for (k, b) in out.iter_mut().enumerate() { *b = two[(from as usize + k) & 7]; }
}
/// Whether all that waits to be written within these `n` bytes is known. No two of the known places lie over each other.
fn covered(waits: impl Iterator<Item = (u64, u64)>, known: &[(u64, u64)], a: u64, n: u64) -> bool {
    let both = |x: (u64, u64), y: (u64, u64)| (x.0.max(y.0), (x.0 + x.1).min(y.0 + y.1).saturating_sub(x.0.max(y.0)));
    waits.map(|w| both(w, (a, n))).filter(|w| w.1 > 0).all(|w| known.iter().map(|k| both(w, *k).1).sum::<u64>() == w.1)
}
/// A picture on the card.
struct Pic {
    at: u64, bytes: u64, width: u32, height: u32, depth: u32, layers: u32, levels: u32, format: u32, order: Option<Order>, pitch: u32,
    image: u64, memory: (gfx::Place, u64), views: HashMap<(u32, u32, u32, u32, u32, u32), (u64, u32)>,
    /// how many levels the image has; more than `levels` where a program will likely make the smaller ones next
    room: u32,
    /// the title draws into it or a program writes it: what is in memory is older
    drawn: bool,
    /// a program wrote the memory it stands for
    stale: bool, looked: u64, sum: u64,
    /// drawn into since the last wait
    fresh: u64,
    /// for depth: the small memory beside it. When the title fills that, all of the depth counts as cleared
    beside: u64, wipe: bool,
    /// its memory was filled with these two words, over and over, and not touched since
    filled: Option<[u32; 2]>,
    /// draws go into it
    targeted: bool,
    /// the picture in which it was last drawn into or read
    used: u64,
    /// it has more points on the card than the title knows of (`looks`); width and height are the title's
    big: u8,
    /// how often in a row its memory was found unchanged, and what a few places of it held: calm ones are looked at whole more seldom
    calm: u32, few: u64,
    /// a finer picture shown in its place (`finer`), and the sum of the bytes that is for
    fine: Option<(u64, usize)>,
    /// it was laid aside once and needed again: it stays
    stays: bool,
}
/// A drawn picture nobody looked at for a while, in the PC's memory. It comes back when the title names it again.
struct Laid { at: u64, bytes: u64, width: u32, height: u32, format: u32, order: Option<Order>, pitch: u32, targeted: bool, filled: Option<[u32; 2]>, used: u64, piece: gfx::Piece, size: u64 }
/// After how many pictures without use, from what size on, and how much of them at most.
const IDLE: u64 = 45;
const LAID_FROM: u64 = 1 << 20;
const LAID_MOST: u64 = 512 << 20;
/// For our own upscaling (`upscale`).
#[derive(Default)]
struct Up {
    /// from the title's program that works out movement: depth, movement of things, its numbers; and in which picture
    moved: Option<(usize, usize, [f32; crate::upscale::MANY], u64)>,
    /// where the last picture was drawn that menus may come over
    last: u64,
    /// the upscaling ran for the picture that is being drawn, and for the one before
    done: bool, steady: bool, /** in which picture that last came about */ ended: u64,
    /// which part of a point the camera is moved by
    n: u32,
    /// the pictures gathered so far, old and new, and the program (the last two: how far away all was)
    kept: Option<([usize; 2], u64, [usize; 2])>,
    /// pictures in their other size, by where they stand for
    twins: Vec<(u64, usize)>,
    /// for the pictures in between: the layer for menus
    layer: Option<Layer>,
    /// ours, by where the title's shown picture lies that they come before
    between: Vec<Ours>,
    /// the title's last draw of a picture runs once more, for ours
    second: bool, /** and then again for its own */ again: bool,
    /// for BB_FLOW: the numbers of the last upscaling
    title: Vec<f32>,
    /// the camera of the picture being drawn, and of the one upscaled last
    eye: Option<crate::rays::Camera>, eye_before: Option<crate::rays::Camera>,
    /// a draw that multiplies runs once more, onto the tint
    tint: bool,
}
/// A picture in between, and the place of the title's that follows it.
struct Ours { at: u64, pic: usize, /** made, and not given to the window yet */ waits: bool, /** the window has it */ given: bool }
/// Menus are drawn onto a picture of their own; the scene below stays as it is. Newest last in each pair.
struct Layer { /** the menus draw with red and blue the other way round than we write the picture */ turned: Option<bool>, /** the picture of the title that waits for scene and layer to be put together */ open: Option<usize>, pic: usize, /** what the scene's colours are multiplied with first */ tint: usize, scenes: [usize; 2], flows: [usize; 2], /** the motion for the picture in between, without single wrong points */ calm: usize, /** the small map of the motion, and what is around each of its fields */ map: [usize; 2], /** the programs that make it */ maps: [u64; 2], /** between the last two scenes there is something */ good: bool, over: u64, halfway: u64, steady: u64, /** what of the corners shows, and whether that is worked out for this picture already */ hud: crate::hud::Hud, told: bool }
/// What a program uses, as found when it was read; shared, so that a draw takes it along with one look.
struct Facts { needs: Vec<Need>, /** where a need's words begin, if they stand one after the other */ runs: Vec<Option<u32>>, fixed: Vec<gcn::Fixed>, /** which of the needs it writes */ writes: Vec<usize>, /** which of the needs are only read at the number of the corner */ corners: Vec<bool>, /** where each lamp's place and colour are among the fixed words */ lamps: Vec<(usize, usize)> }
struct Code { /** its name for `kept` */ sum: crate::kept::Id, /** a pixel program that lights with lamps */ lamps: bool, ins: Arc<Vec<gcn::Ins>>, which: Arc<Vec<[usize; 2]>>, /** translations that a thread beside works on */ coming: HashMap<Ask, std::sync::mpsc::Receiver<Res<shade::Shader>>>, facts: Arc<Facts>, words: Vec<(u64, Vec<u32>)>, number: usize, made: HashMap<Ask, Option<u64>>, /** in which picture it was last compared with memory */ seen: u64, /** something in it is not written yet, whatever it is asked with */ hopeless: bool, /** which of the title's programs it is that ours lean on */ known: Known, /** what goes from vertex to pixel: the places it writes, or those it reads */ passes: u32 }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Known { Other, /** works out where each point was one picture ago */ Moves, /** the shade in corners */ Shade, /** the same, with that of the picture before mixed in */ ShadeMixed, /** the first light, with a place for reflections */ First, /** puts the scene together */ Whole, /** smears what moves fast */ Smear, /** softens edges of the finished scene */ Soften, /** pulls the colours apart at the sides */ Fringe }
struct Bound { module: u64, code: usize, own: u64, pictures: Vec<usize>, known: Known, /** its lamps send rays */ lamps: bool, /** the places that go from corners to points */ passes: u32 }

/// Memory that waiting work writes, to be found quickly: small pieces by stretches of 256 bytes, others by pages of 4 KB, each with
/// a chain of the pieces in it; very large ones aside.
/// In front of it a coarse map with one bit for each 64 KB: most questions end there.
#[derive(Default)]
struct Waiting { small: Chains<8>, all: Chains<12>, wide: Vec<(u64, u64)>, coarse: Vec<u64> }
/// 2^17 bits: 8 GB, then it begins again from the front; two places that share a bit only cost a second look.
const COARSE: u64 = 1 << 17;
#[derive(Default)]
struct Chains<const BY: u32> { list: Vec<(u64, u64, u32)>, first: HashMap<u64, u32> }
impl<const BY: u32> Chains<BY> {
    fn add(&mut self, a: u64, n: u64) {
        for p in a >> BY..=(a + n - 1) >> BY {
            let e = self.first.entry(p).or_insert(0);
            if *e != 0 { let x = self.list[*e as usize - 1]; if x.0 <= a && a + n <= x.0 + x.1 { continue; } } // the same again
            self.list.push((a, n, *e)); *e = self.list.len() as u32;
        }
    }
    fn has(&self, a: u64, n: u64) -> bool {
        if self.list.is_empty() { return false; }
        let (from, to) = (a >> BY, (a + n - 1) >> BY);
        if to - from > self.list.len() as u64 { return self.list.iter().any(|(q, m, _)| a < q + m && *q < a + n); }
        (from..=to).any(|p| { let mut k = self.first.get(&p).copied().unwrap_or(0); while k != 0 { let (q, m, next) = self.list[k as usize - 1]; if a < q + m && q < a + n { return true; } k = next; } false })
    }
}
impl Waiting {
    fn add(&mut self, a: u64, n: u64) {
        if self.coarse.is_empty() { self.coarse = vec![0; COARSE as usize / 64]; }
        if (1..=0x100_0000).contains(&n) { for b in a >> 16..=(a + n - 1) >> 16 { let b = b % COARSE; self.coarse[b as usize / 64] |= 1 << (b % 64); } }
        match n { 0 => {} 1..=0x400 => self.small.add(a, n), 0x401..=0x100_0000 => self.all.add(a, n), _ => self.wide.push((a, n)) }
    }
    fn has(&self, a: u64, n: u64) -> bool {
        if n == 0 || self.coarse.is_empty() { return false; }
        if self.wide.iter().any(|(p, k)| a < p + k && *p < a + n) { return true; }
        let (from, to) = (a >> 16, (a + n - 1) >> 16);
        if to - from < 256 && !(from..=to).any(|b| { let b = b % COARSE; self.coarse[b as usize / 64] >> (b % 64) & 1 == 1 }) { return false; }
        self.small.has(a, n) || self.all.has(a, n)
    }
    fn clear(&mut self) { self.small.list.clear(); self.small.first.clear(); self.all.list.clear(); self.all.first.clear(); self.wide.clear(); self.coarse.fill(0); }
    fn each(&self) -> impl Iterator<Item = (u64, u64)> + '_ { self.small.list.iter().chain(&self.all.list).map(|x| (x.0, x.1)).chain(self.wide.iter().copied()) }
}
#[test]
fn waiting_writes_are_found() {
    let mut w = Waiting::default();
    w.add(0x1000, 0x10); w.add(0x1100, 0x2000); w.add(1 << 32, 64 << 20);
    assert!(w.has(0x100f, 1) && !w.has(0x1010, 0xf0) && w.has(0x1010, 0xf1) && w.has(0x30ff, 4) && !w.has(0x3100, 4) && w.has((1 << 32) + 5, 1));
    // over an edge of 64 KB, and two places that share a bit of the coarse map
    w.add(0x1_fff0, 0x20); assert!(w.has(0x2_0000, 4) && w.has(0x1_0000, 0x2_0000) && !w.has(0x2_0010, 4) && !w.has((COARSE << 16) + 0x2_0000, 4));
    w.clear(); assert!(!w.has(0x1000, 0x3000) && !w.has(0x2_0000, 4));
    assert!(!Waiting::default().has(0, 8));
}
/// What was last set for draws.
#[derive(Clone, Copy)]
struct Set { pipe: u64, view: [u32; 6], cut: [u32; 4], blend: [u32; 4], stencil: [u32; 2], bias: [u32; 3], /** only points between these depths are drawn */ between: Option<[u32; 2]> }
/// What tells a solid object from others and from itself one picture ago: its own small tables (where it stands now and stood before, or
/// how its bones lie), and the lists its corners come from. All that it has in common with the others, such as the camera, is left out.
#[derive(Default)]
struct Stand { own: u64, tables: u32, /** place, step and number of each list, and the sum of what is in it */ lists: Vec<(u64, u32, u32, u64)>, moves: bool, /** where the table lies that all share */ all: u64 }
impl Stand {
    /// Nothing for one whose place is not known, or whose corners the card itself makes.
    fn done(self) -> Option<u64> { (!self.moves && self.tables > 0 && !self.lists.is_empty()).then(|| self.lists.iter().fold(self.own, |h, l| [l.0, l.1 as u64, l.2 as u64, l.3].iter().fold(h, |h, x| woven(h, *x)))) }
}
fn woven(h: u64, x: u64) -> u64 { let v = (h ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15); v ^ v >> 29 }
/// The table of 54 rows that all objects of a picture share: the camera and the like.
const EVERYONES: (u32, u32) = (16, 54);
/// A block of the title's memory of 64 KB, for the mirror on the card.
#[derive(Clone, Copy, Default)]
struct Block { /** where it stood in `asked_for` */ turn: u32, sum: u64, few: u64, /** the picture it was last looked at in, and the one in which all of it was */ looked: u64, whole: u64, /** so often in a row unchanged */ calm: u16, /** not looked at again for so many pictures, as it changed so often */ rest: u16, changed: u8, /** the card has it */ there: bool, /** it changed before where the few places do not see it */ sly: bool }
const BLOCK: u64 = 1 << 16;
/// The layer for menus. Finer than the title's own target, as its colours are multiplied once more; and it may go below nothing, as some
/// effects take light away that is only there once the scene is.
const LAYER: u32 = FORMAT_R16G16B16A16_SFLOAT;
/// Its tint may also make brighter.
const TINT: u32 = FORMAT_R16G16B16A16_SFLOAT;
/// The title's small program that fills memory with four words, by the sum of its words.
const SISTER: u64 = 0x086e_1caf_bc33_3a51;
pub struct State {
    /// our window, when there is one
    screen: bool,
    g: Gfx, table: &'static [AtomicU32], from: u64,
    /** what was translated in earlier sessions */ kept: crate::kept::Kept, /** of a draw with two programs before the points: where the first one lies */ first: u64, /** and where the last of three */ third: u64, pics: Vec<Pic>, /** which of them lie over a page of 64 KB */ over: HashMap<u64, Vec<usize>>, /** those with a small memory beside them */ besides: Vec<usize>, /** goes up when what was drawn before is finished for what follows */ stretch: u64, /** which of them lie at an address, in the order they were made */ by: HashMap<u64, Vec<usize>>, codes: HashMap<(u64, u64), Code>, samplers: HashMap<[u32; 4], u32>, pipes: HashMap<Vec<u32>, crate::ahead::Pipe>, patience: crate::ahead::Patience, /** programs for points by what else belongs to their draws, and the last one that was translated */ families: HashMap<Vec<u32>, Arc<Mutex<crate::ahead::Family>>>, newest: Option<(u64, Ask)>, frame: u64,
    /// pictures that were replaced by another size, and in which picture of the title
    /// whether what is drawn now may come a picture later, and that this happened because its program is still being translated
    can_wait: bool, not_yet: bool,
    /// programs for points: the sum of our words
    sums: HashMap<u64, crate::kept::Id>,
    /// the card was waited for since the last draw began
    waited: bool,
    /// how long the card kept us waiting, in ms, the mean of the last pictures; up to which picture it gets less to do; when the last one was handed over; and up to
    /// which picture it gets still less
    late: (f32, u64, Option<std::time::Instant>, u64),
    /// only for BB_ODD: the small picture on the card, the last ones, how many were odd
    small: (Option<usize>, std::collections::VecDeque<(u64, Vec<u8>)>, u32),
    /// only for BB_SURE: what the blocks of the mirror held when they were copied
    shadow: HashMap<u64, Vec<u8>>,
    /// threads that look at still blocks ahead of us, and the blocks asked for in this picture
    scout: crate::scout::Scout, asked_before: Vec<u32>, asked_for: Vec<u32>,
    gone: Vec<(usize, u64)>,
    /// drawn pictures in the PC's memory, those of the card that go there next, and their room once it is not needed
    /** for rays: what names the solid object just bound */ stand: Option<u64>, /** and the sum of what the title says of the camera it is drawn for, 0 if not known */ eye: u64, laid: Vec<Laid>, to_lay: Vec<usize>, laid_old: Vec<(gfx::Piece, u64)>,
    /// how many corners the shape has that is drawn now
    corners: u32,
    /// its list of numbers: where, whether they are whole words, and what is added to each; and how many corners those reach, once that is asked
    shape: Option<(u64, bool, i64)>, reached: Option<Option<u64>>,
    inside: Option<Vec<u32>>, said: HashSet<String>, asked: Option<(Stage, u64)>,
    shot: Option<(String, Vec<Press>)>,
    /// memory that compute work writes and that is not finished yet
    /// larger copies and fills of the card since the last wait: to where, how much, from where or with which words. A picture that
    /// lies there need not wait for them
    brought: Vec<(u64, u64, Brings)>,
    /// where textures are put in rows
    in_rows: Vec<u8>, /** the most of our own numbers one stretch of work had */ fullest: u64,
    pending: Waiting, /** and what the picture before writes, while the card is still at it */ pending_old: Waiting, signs_old: Signs, /** what small copies of the card bring, by pages of 4 KB: place, words, picture. While the card has not done them yet, memory does not show it */ told: HashMap<u64, Vec<(u64, Arc<[u32]>, u64)>>, /** for BB_LATE: place, how much, the line of this file, picture */ wrote_by: Vec<(u64, u64, u32, u64)>, looked: Vec<(u64, u64, u64, u64)>, /** what the line that is being written writes, and which one that is */ fresh: (Waiting, u64),
    /// BB_RACE=1, a test: what the card reads straight from the title's memory, and a sum of it as it was: of this picture and of the one before
    reads: HashMap<(u64, u64, u64), u64>,
    /// fills of memory that were put off: from, how much, with which two words in turn
    owed: Vec<(u64, u64, [u32; 2])>,
    /// large fills that were done and where nothing was written since: the same one again changes nothing
    done: Vec<(u64, u64, [u32; 2])>,
    /// buffers that lie in `near` now
    copies: HashMap<(u64, u64), (u32, u64)>, /** how often waiting work was written down */ wrote: u64,
    /// the list `bind` builds a draw's numbers in
    room: Vec<u32>, /** and the one for `draw`'s key */ key: Vec<u32>,
    /// the mirror of the title's memory on the card, block by block; and what was found out for a buffer in this picture
    last: Option<(u64, Set)>, blocks: Vec<Block>, still: HashMap<(u64, u64), (u64, u32, u32, u64)>, turn: u32,
    /// from a block on: up to where all were found good, and for which `stamp`; looked at in a few places, and in full. The title's
    /// lists lie over each other: without this the same blocks were asked a hundred times in each picture
    good: [Vec<(u32, u32)>; 2], /** a new one for each picture, and when a good block is good no more */ stamp: (u32, u64),
    /// work since the last time some was handed over
    since: u32,
    /// words the card will write as signs, in the order of its work
    signs: Signs,
    /// the copies in the title's memory since the card's last stop
    row: Vec<BufferCopy>,
    /// small copies put off: to where, and what (`due_now`). No two of them lie over each other
    due: Vec<(u64, Arc<[u32]>)>, /** how often a place was copied to: the picture, times in it, times in the one before */ often: HashMap<(u64, u64), (u64, u32, u32)>,
    /// signs that are written at the next break: place in the title's memory, and the word
    later: std::collections::BTreeMap<u64, u32>,
    /// our own stretch into the window: for which sizes and form, for how many pictures that has held, picture and program
    /// the draw at hand is one of the menus' (their depth runs to both sides of one half)
    flat: bool,
    /// where the card finds how many points it draws
    sized: Option<u64>,
    /// and it lies over the whole picture; and its pixel program looks at no picture: a fade, or what darkens the scene behind a menu
    covers: bool, bare: bool,
    stretches: (((u32, u32), (u32, u32), u32), u32, Option<(usize, u64)>),
    up: Up,
    /// for rays: what they search, the camera of the picture, and how many corners each list of numbers names
    lights: crate::fog::Lamps, fog: Option<crate::fog::Fog>, /** the scene that lit air still has to go into */ airless: Option<usize>,
    rays: crate::rays::Rays, camera: Option<crate::rays::Camera>, /** the depth of this picture's scene */ behind: Option<(usize, u64)>, counted: HashMap<(u64, u32), u32>,
    /// for BB_STEPS: the number of the step and the targets it draws into
    step: (u32, Vec<u32>),
}
static STATE: Mutex<Option<Result<Box<State>, ()>>> = Mutex::new(None);

fn show_here_once() { println!("{}", std::backtrace::Backtrace::force_capture().to_string().lines().filter(|l| l.contains("bb_port")).skip(2).take(5).map(|l| l.trim()).collect::<Vec<_>>().join(" < ")); }
/// Sets the card up, which takes seconds: called on its own thread while the title loads its first files.
pub fn ready() { with(|_| Ok(())); }
fn with(f: impl FnOnce(&mut State) -> Res<()>) {
    let mut s = STATE.lock().unwrap();
    let s = s.get_or_insert_with(|| if std::env::var("BB_DRAW").is_ok_and(|v| v == "0") { Err(()) } else { State::new().map_err(|e| println!("NOTE  no pictures: {e}")) });
    if let Ok(s) = s { if let Err(e) = f(s) { let what = s.asked.take(); s.say(&match what { Some((w, a)) => format!("{w:?} program {a:x}: {e}"), None => e }); } }
}
pub fn work(r: &Regs, w: Work, _name: Option<String>) { let _t = took(match w { Work::Dispatch { .. } => "all of compute", _ => "all of drawing" }); with(|s| {
    let slow = SLOW_ON.load(Ordering::Relaxed);
    if slow { s.finish()?; }
    let began = std::time::Instant::now();
    s.since += if matches!(w, Work::Dispatch { .. }) { 8 } else { 1 };
    if s.since > if crate::looks::looks().pace == 60 { 240 } else { 60 } { s.since = 0; s.close(); s.g.send()?; count("handed over in between"); }
    if CARD_ON.load(Ordering::Relaxed) {
        s.next()?; s.g.begin()?;
        let f = s.frame;
        s.g.mark(|| match w { Work::Dispatch { groups, .. } => format!("{f} compute {:x} groups {groups:?}", r.sh[0x20c]), Work::Draw { count, .. } => format!("{f} pixel {:x} vertex {:x} target {:x} size {:x} depth {:x} corners {} times {}", r.sh[8], r.sh[0x48], r.context[0x318], r.context[0x319], r.context[0x12], count, r.index.instances) });
    }
    let done = match w { Work::Dispatch { groups, .. } => s.compute(r, groups, None), Work::Draw { count, first, indexed } => s.draw(r, count, first, indexed) };
    if std::mem::take(&mut s.not_yet) && done.is_err() { s.asked = None; left_out(); } else { done?; }
    if stepping() { s.stepped(r, &w)?; }
    if slow { let made = began.elapsed(); s.finish()?; println!("SLOW  {} made {:.2} ms, with the card {:.2} ms: {w:?} pixel {:x} vertex {:x} compute {:x} target {:x} size {:x}", s.frame, made.as_secs_f64() * 1e3, began.elapsed().as_secs_f64() * 1e3, r.sh[8], r.sh[0x48], r.sh[0x20c], r.context[0x318], r.context[0x319]); }
    Ok(())
}) }
/// BB_SLOW=p900, or a moment as in BB_KEYS: from then on each draw is finished on its own and its time is written down.
static SLOW_ON: AtomicBool = AtomicBool::new(false);
static CARD_ON: AtomicBool = AtomicBool::new(false);
/// Whether BB_CARD looks at this picture: then each wait for a word in memory is told as well.
pub fn watched() -> bool { CARD_ON.load(Ordering::Relaxed) }
/// BB_CARD_MANY=30: how many pictures BB_CARD looks at, six if nothing is said.
fn card_many() -> u32 { static N: std::sync::OnceLock<u32> = std::sync::OnceLock::new(); *N.get_or_init(|| std::env::var("BB_CARD_MANY").ok().and_then(|v| v.parse().ok()).unwrap_or(6)) }
/// BB_CARD=MOMENT: six pictures from there on, how long the card itself takes for each piece.
fn card_from() -> Option<&'static Press> { static N: std::sync::OnceLock<Option<Press>> = std::sync::OnceLock::new(); N.get_or_init(|| moment(&std::env::var("BB_CARD").ok()?)).as_ref() }
fn slow_from() -> Option<&'static Press> { static N: std::sync::OnceLock<Option<Press>> = std::sync::OnceLock::new(); N.get_or_init(|| moment(&std::env::var("BB_SLOW").ok()?)).as_ref() }
fn c_user(r: &Regs) -> Vec<u32> { r.sh[0x240..0x250].to_vec() }
/// How many levels a picture that a program writes may get: all down to one point, for those whose sides are powers of two. Pictures of the screen's size are not.
fn chain(t: &Told) -> u32 { if t.depth == 1 && t.width.is_power_of_two() && t.height.is_power_of_two() { t.width.max(t.height).ilog2() + 1 } else { 1 } }
/// BB_SOFTEN=1: the title softens edges also before our upscaling, which does that itself and better; to compare.
fn softened() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var_os("BB_SOFTEN").is_some()) }
/// BB_GROWN=1: tells each picture that had to be made anew with more layers or levels.
pub fn growing() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var_os("BB_GROWN").is_some()) }
/// BB_STEPS=moment: of that one picture every target is saved each time the title goes on to another one, with a line for each draw.
/// From one finished picture to the next, once the moment has come. The screen's clock counts pictures elsewhere, in the middle of one.
pub fn stepping() -> bool { STEPS.load(Ordering::Relaxed) == 1 }
static STEPS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// The title has handed over a whole picture.
pub fn flipped() {
    crate::looks::turn();
    // Counted here, where the work for the next picture begins, and not when the screen shows this one: that is a little later, and at full
    // speed the title had by then sent the first draws of the next. All that was looked at for this picture was still taken as good for them,
    // though the title had just written there: matrices of another object, a wall across the whole screen, 4 to 14 times in 40 seconds.
    if let Some(Ok(s)) = &mut *STATE.lock().unwrap() { s.frame += 1; }
    // looked up once for each picture: the list of opened files is long
    SLOW_ON.store(slow_from().is_some_and(|p| since(p).is_some()), Ordering::Relaxed);
    CARD_ON.store(card_from().is_some_and(|p| since(p).is_some_and(|n| n < card_many() as _)), Ordering::Relaxed);
    // BB_ALL=moment: every large picture that draws go into, as it stands on the card at that moment, once
    static ALL: std::sync::OnceLock<Option<Press>> = std::sync::OnceLock::new();
    static DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if ALL.get_or_init(|| moment(&std::env::var("BB_ALL").ok()?)).as_ref().is_some_and(|p| since(p).is_some()) && !DONE.swap(true, Ordering::Relaxed) {
        if let Some(Ok(s)) = &mut *STATE.lock().unwrap() {
            let folder = s.shot.as_ref().map_or("logs".into(), |s| s.0.clone());
            let list: Vec<usize> = (0..s.pics.len()).filter(|k| { let p = &s.pics[*k]; p.targeted && p.at > 1 && p.width >= 640 }).collect();
            for k in list { let (at, w, h, f) = { let p = &s.pics[k]; (p.at, p.width, p.height, p.format) }; if let Err(e) = s.save(k, &format!("{folder}/all{k:04}_{at:x}_{w}x{h}_{f}.png")) { println!("ALL   not saved: {e}"); } }
        }
    }
    // BB_ROOMS=moment: what takes the card's memory at that moment, once
    static ROOMS: std::sync::OnceLock<Option<Press>> = std::sync::OnceLock::new();
    static TOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if ROOMS.get_or_init(|| moment(&std::env::var("BB_ROOMS").ok()?)).as_ref().is_some_and(|p| since(p).is_some()) && !TOLD.swap(true, Ordering::Relaxed) {
        if let Some(Ok(s)) = &mut *STATE.lock().unwrap() { s.rooms(); }
    }
    // and from the start: when the driver takes more beside what we ask it for
    if ROOMS.get().is_some_and(|r| r.is_some()) { if let Some(Ok(s)) = &*STATE.lock().unwrap() {
        static MORE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let (n, may) = s.g.budget();
        let more = n.saturating_sub(Gfx::taken()) >> 20;
        if more.abs_diff(MORE.load(Ordering::Relaxed)) >= 8 { println!("ROOMS picture {}: the driver takes {more} MB beside ours, all {} MB of {}, {} programs in use", s.frame, n >> 20, may >> 20, s.pipes.len()); MORE.store(more, Ordering::Relaxed); }
    } }
    match STEPS.load(Ordering::Relaxed) { 0 if steps_at().is_some_and(|p| since(p).is_some()) => STEPS.store(1, Ordering::Relaxed), 1 => STEPS.store(2, Ordering::Relaxed), _ => {} }
}
/// Whether a shape reaches all four sides of the picture. `rows` turn x and y into places, `w` has a corner in every four words, x and y first.
fn covers(rows: &[f32], w: &[u32]) -> bool {
    let place = |r: &[f32], c: &[u32]| r[0] * fl(c[0]) + r[1] * fl(c[1]) + r[3];
    let all: Vec<[f32; 2]> = w.chunks_exact(4).map(|c| [place(&rows[..4], c), place(&rows[4..8], c)]).collect();
    all.iter().flatten().all(|v| v.abs() < 3.0) && [0, 1].iter().all(|k| all.iter().any(|p| p[*k] < -0.99) && all.iter().any(|p| p[*k] > 0.99))
}
/// BB_MENUS=1: of every 16th picture, how the menus are drawn
fn menus_told() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var_os("BB_MENUS").is_some()) && crate::video::shown() % 16 == 0 }
fn steps_at() -> Option<&'static Press> { static N: std::sync::OnceLock<Option<Press>> = std::sync::OnceLock::new(); N.get_or_init(|| moment(&std::env::var("BB_STEPS").ok()?)).as_ref() }
/// Comes back when everything so far is done and its results are in the title's memory.
pub fn finish() { if let Some(Ok(s)) = &mut *STATE.lock().unwrap() { if let Err(e) = s.finish() { s.say(&e); } } }
/// The same, and counts for the report why it was needed, if there was anything to wait for.
pub fn finish_for(why: &'static str) { if STATE.lock().unwrap().as_ref().is_some_and(|s| s.as_ref().is_ok_and(|s| s.g.open)) { count(why); let _t = took(why); finish(); return; } finish(); }
/// The words the card will write as signs, by their place. Each of the 500 small copies of a picture asks for its words whether one of them
/// is a sign, and almost never one is: which pages of 4 KB have any is known, and most questions end there.
#[derive(Default)]
struct Signs { all: HashMap<u64, u32>, pages: HashMap<u64, ()> }
impl Signs {
    fn insert(&mut self, a: u64, w: u32) { self.pages.insert(a >> 12, ()); self.all.insert(a, w); }
    fn get(&self, a: &u64) -> Option<&u32> { self.all.get(a) }
    fn clear(&mut self) { self.all.clear(); self.pages.clear(); }
    /// Whether a page of this stretch may have one.
    fn near(&self, a: u64, n: u64) -> bool { n > 0 && !self.all.is_empty() && (n >> 12 > self.pages.len() as u64 || (a >> 12..=(a + n - 1) >> 12).any(|p| self.pages.contains_key(&p))) }
    fn within(&self, a: u64, n: u64) -> bool { self.near(a, n) && if n / 4 > self.all.len() as u64 { self.all.keys().any(|k| *k >= a && *k < a + n) } else { (a.next_multiple_of(4)..a + n).step_by(4).any(|k| self.all.contains_key(&k)) } }
    fn forget(&mut self, a: u64, n: u64) {
        if !self.near(a, n) { return; }
        if n / 4 > self.all.len() as u64 { self.all.retain(|s, _| *s < a || *s >= a + n); return; }
        for k in (a.next_multiple_of(4)..a + n).step_by(4) { self.all.remove(&k); }
    }
}
#[test]
fn signs_are_forgotten() {
    let all = || { let mut s = Signs::default(); for k in 0..10u64 { s.insert(0x100 + 4 * k, k as u32); } s.insert(0x5000, 10); s };
    let left = |a, n| { let mut m = all(); let had = m.within(a, n); m.forget(a, n); assert!(!m.within(a, n)); let mut v: Vec<u32> = m.all.into_values().collect(); v.sort_unstable(); assert_eq!(had, v.len() < 11); v };
    assert_eq!(left(0x104, 8), [0, 3, 4, 5, 6, 7, 8, 9, 10]); assert_eq!(left(0x102, 3), [0, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    assert_eq!(left(0x104, 0x1000), [0, 10]); assert_eq!(left(0x80, 0x80), [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    assert_eq!(left(0x2000, 0x100), [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]); assert_eq!(left(0x4ffe, 0x10), [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]); assert_eq!(left(0, 1 << 40), []);
    assert!(!all().within(0x104, 0));
}
/// Words to be written when all work so far is done. While work waits to be sent, the card writes them itself, in order, and
/// nobody has to stop for it. `false`: nothing waits, or it cannot be done so; the caller finishes and writes.
pub fn sign(at: u64, words: &[u32]) -> bool {
    let mut s = STATE.lock().unwrap();
    let Some(Ok(s)) = &mut *s else { return false };
    if !s.g.open || at % 4 != 0 || words.is_empty() || words.len() > 64 { return false; }
    let n = 4 * words.len() as u64;
    let Some(place) = s.there(at, n) else { return false };
    if let Err(e) = s.due_now(at, n) { s.say(&e); }
    // drawing need not stop for it: they are written together at the next break
    for (k, w) in words.iter().enumerate() { s.later.insert(place + 4 * k as u64, *w); s.signs.insert(at + 4 * k as u64, *w); }
    s.writes(at, n);
    s.touched(at, n);
    count("signs written by the card");
    true
}
/// What a word will be once the work that waits to be sent is done, if that work writes it as a sign.
pub fn signed(at: u64) -> Option<u32> { if let Some(Ok(s)) = &*STATE.lock().unwrap() { s.signs.get(&at).copied().or_else(|| if s.g.behind() { s.signs_old.get(&at).copied() } else { None }) } else { None } }
/// Someone outside is about to read or write there.
pub fn wanted(at: u64, n: u64) { if let Some(Ok(s)) = &mut *STATE.lock().unwrap() { if let Err(e) = s.settle(at, n) { s.say(&e); } } }
/// A copy, or one word written all over, in the order of the card's work. False when nothing waits or it cannot be done so: the caller finishes and does it.
pub fn carry(from: u64, to: u64, n: u64) -> bool { if let Some(Ok(s)) = &mut *STATE.lock().unwrap() { s.g.open && s.carry(&[(from, to, n)]).unwrap_or(false) } else { false } }
pub fn blank(to: u64, n: u64, word: u32) -> bool { if let Some(Ok(s)) = &mut *STATE.lock().unwrap() { s.g.open && to % 4 == 0 && n % 4 == 0 && n > 0 && s.blank(to, n, [word; 2]).unwrap_or(false) } else { false } }
/// Compute work whose size work before it writes: the card reads it itself. False when that cannot be done so.
pub fn measured(r: &Regs, at: u64) -> bool {
    let mut done = false;
    let _t = took("all of compute");
    with(|s| {
        let Some(p) = s.there(at, 12).filter(|_| at % 4 == 0) else { return Ok(()) };
        let a = ((r.sh[0x20c] as u64) << 8 | (r.sh[0x20d] as u64 & 0xff) << 40) & 0xff_ffff_ffff;
        // the title's small programs for memory are done in another way, and that needs the size
        if [(12, 0x80fc_c2ca_35a7_6c37), (19, 0xa0ab_731e_a857_a3ac), (13, SISTER), (26, 0x7692_4985_57c1_5fea)].iter().any(|(n, h)| s.sum(a, *n) == *h) || stepping() { return Ok(()); }
        done = true;
        s.due_now(at, 12)?;
        count("compute work whose size the card made");
        s.since += 8;
        s.compute(r, [1; 3], Some(p))
    });
    done
}
/// A draw of points, each with corners of its own, whose number the card has made: it reads that itself. False when it cannot be done so.
pub fn counted(r: &Regs, at: u64) -> bool {
    let mut done = false;
    let _t = took("all of drawing");
    with(|s| {
        if s.there(at, 16).is_none() || at % 4 != 0 || stepping() || points_as_strips(r) == 0 || r.user[0x102].max(r.context[0x102]) != 0 { return Ok(()); }
        s.since += 1;
        s.sized = Some(at);
        let drawn = s.draw(r, 1, 0, false);
        // taken by the draw itself; if it still stands there, nothing was drawn for a reason that has nothing to do with the number
        s.sized = None;
        done = true;
        if std::mem::take(&mut s.not_yet) && drawn.is_err() { s.asked = None; left_out(); return Ok(()); }
        drawn
    });
    done
}
/// How many corners a third program makes of each point, or 0: from points, into strips, up to 64 corners.
fn points_as_strips(r: &Regs) -> u32 { let c = &r.context; if c[0x2d5] & 0x7f == 0x30 && r.user[0x242] == 1 && c[0x29b] & 63 == 2 && (3..=64).contains(&c[0x2ce]) { c[0x2ce] } else { 0 } }
/// Whether waiting work may still write there.
pub fn writing(at: u64, n: u64) -> bool { STATE.lock().unwrap().as_ref().is_some_and(|s| s.as_ref().is_ok_and(|s| s.g.open && (s.busy(at, n) || s.signs.within(at, n) || s.g.behind() && s.signs_old.within(at, n)))) }
/// For a look: what waiting work writes there.
pub fn writer(at: u64) -> String { STATE.lock().unwrap().as_ref().and_then(|s| s.as_ref().ok()).map_or(String::new(), |s| format!("{:x?} of {}", s.pending.each().filter(|p| p.0 <= at && at < p.0 + p.1).collect::<Vec<_>>(), s.pending.each().count())) }
/// Five words that waiting work writes, if they are known before it is done.
pub fn known(at: u64) -> Option<[u32; 5]> { let s = STATE.lock().unwrap(); let s = s.as_ref()?.as_ref().ok()?; let mut v = [0; 5]; (s.g.open && s.busy(at, 20) && s.told(at, 5).is_some_and(|t| { v.copy_from_slice(t); true })).then_some(v) }
/// For BB_LATE: a draw whose size came from the card, and what wrote it.
pub fn late_size(at: u64, v: &[u32; 5], op: u32, r: &Regs) {
    if !asks_late() { return; }
    if let Some(Ok(s)) = &*STATE.lock().unwrap() {
        let who: Vec<_> = (0..5).map(|k| s.wrote_by.iter().rev().find(|w| w.0 < at + 4 * k + 4 && at + 4 * k < w.0 + w.1).map(|w| (w.0, w.1, w.2, s.frame - w.3))).collect();
        println!("SIZE? picture {} op {op:x} at {at:x} {v:?} pixel {:x} vertex {:x} blend {:x} prim {:x} index {:x}+{} kind {:x}, written by {who:?}", s.frame, r.sh[8], r.sh[0x48], r.context[0x1e0], r.user[0x242], r.index.at, r.index.size, r.index.kind);
    }
}
/// Finishes only if waiting work may still write there.
pub fn finish_if(at: u64, n: u64, why: &'static str) { if writing(at, n) { finish_for(why); } }
/// The title's memory was changed by a copy.
pub fn written(at: u64, n: u64) { if let Some(Ok(s)) = &mut *STATE.lock().unwrap() { s.touched(at, n); } }
/// The title gives a finished picture away. Made ready here, the window can show it later without asking the drawing for anything.
pub fn hand(p: &Picture) -> Option<crate::screen::Handed> { let mut out = None; if let Some(Ok(s)) = &mut *STATE.lock().unwrap() { if s.screen { match s.hand(p) { Ok(h) => out = Some(h), Err(e) => s.say(&e) } } } out }
/// The end of a picture: the card goes on with it while the next is written. False when it was waited for instead.
pub fn turn_over() -> bool {
    let done = if let Some(Ok(s)) = &mut *STATE.lock().unwrap() { s.turn_over().unwrap_or_else(|e| { s.say(&e); false }) } else { false };
    if !done { finish_for("waits: a picture is done"); }
    done
}
/// All that is written so far goes to the card; nobody waits.
pub fn flush() { if let Some(Ok(s)) = &mut *STATE.lock().unwrap() { if s.g.open && (s.since > 0 || !s.later.is_empty() || !s.due.is_empty()) { if let Err(e) = s.due_now(0, u64::MAX) { s.say(&e); } s.close(); s.since = 0; if let Err(e) = s.g.send() { s.say(&e); } } } }
/// The bookkeeping for a picture that was just shown.
pub fn show(p: Picture, n: u64) { if let Some(Ok(s)) = &mut *STATE.lock().unwrap() { for (k, p) in s.kept.done() { s.pipes.entry(k).or_insert(crate::ahead::Pipe::Ready(p)); } if let Err(e) = s.spare() { s.say(&e); } if let Err(e) = s.lay_aside() { s.say(&e); } if let Err(e) = s.shoot(p.at, n) { s.say(&e); } } }

/// Forms of pictures: the console's data and number form, and what stands for them here; bytes of a piece, points along its side.
fn format(data: u32, number: u32) -> Option<(u32, u32, u32)> {
    let f = |v: [u32; 6], n: u32| Some((match number { 0 => v[0], 1 | 6 => v[1], 4 => v[2], 5 => v[3], 7 => v[4], 9 => v[5], _ => return None }, n, 1)).filter(|x| x.0 != 0);
    let b = |a: u32, c: u32, n: u32| Some((if number == 9 { c } else { a }, n, 4));
    match data {
        1 => f([FORMAT_R8_UNORM, FORMAT_R8_SNORM, FORMAT_R8_UINT, FORMAT_R8_SINT, 0, FORMAT_R8_SRGB], 1),
        2 => f([FORMAT_R16_UNORM, FORMAT_R16_SNORM, FORMAT_R16_UINT, FORMAT_R16_SINT, FORMAT_R16_SFLOAT, 0], 2),
        3 => f([FORMAT_R8G8_UNORM, FORMAT_R8G8_SNORM, FORMAT_R8G8_UINT, FORMAT_R8G8_SINT, 0, FORMAT_R8G8_SRGB], 2),
        4 => f([0, 0, FORMAT_R32_UINT, FORMAT_R32_SINT, FORMAT_R32_SFLOAT, 0], 4),
        5 => f([FORMAT_R16G16_UNORM, FORMAT_R16G16_SNORM, FORMAT_R16G16_UINT, FORMAT_R16G16_SINT, FORMAT_R16G16_SFLOAT, 0], 4),
        6 | 7 => Some((FORMAT_B10G11R11_UFLOAT_PACK32, 4, 1)),
        8 | 9 => f([FORMAT_A2B10G10R10_UNORM_PACK32, FORMAT_A2B10G10R10_SNORM_PACK32, FORMAT_A2B10G10R10_UINT_PACK32, 0, 0, 0], 4),
        10 => f([FORMAT_R8G8B8A8_UNORM, FORMAT_R8G8B8A8_SNORM, FORMAT_R8G8B8A8_UINT, FORMAT_R8G8B8A8_SINT, 0, FORMAT_R8G8B8A8_SRGB], 4),
        11 => f([0, 0, FORMAT_R32G32_UINT, FORMAT_R32G32_SINT, FORMAT_R32G32_SFLOAT, 0], 8),
        12 => f([FORMAT_R16G16B16A16_UNORM, FORMAT_R16G16B16A16_SNORM, FORMAT_R16G16B16A16_UINT, FORMAT_R16G16B16A16_SINT, FORMAT_R16G16B16A16_SFLOAT, 0], 8),
        14 => f([0, 0, FORMAT_R32G32B32A32_UINT, FORMAT_R32G32B32A32_SINT, FORMAT_R32G32B32A32_SFLOAT, 0], 16),
        16 => Some((FORMAT_B5G6R5_UNORM_PACK16, 2, 1)), 17 => Some((FORMAT_A1R5G5B5_UNORM_PACK16, 2, 1)),
        34 => Some((FORMAT_E5B9G9R9_UFLOAT_PACK32, 4, 1)),
        35 => b(FORMAT_BC1_RGBA_UNORM_BLOCK, FORMAT_BC1_RGBA_SRGB_BLOCK, 8), 36 => b(FORMAT_BC2_UNORM_BLOCK, FORMAT_BC2_SRGB_BLOCK, 16), 37 => b(FORMAT_BC3_UNORM_BLOCK, FORMAT_BC3_SRGB_BLOCK, 16),
        38 => Some((if number == 1 { FORMAT_BC4_SNORM_BLOCK } else { FORMAT_BC4_UNORM_BLOCK }, 8, 4)), 39 => Some((if number == 1 { FORMAT_BC5_SNORM_BLOCK } else { FORMAT_BC5_UNORM_BLOCK }, 16, 4)),
        40 => Some((if number == 1 { FORMAT_BC6H_SFLOAT_BLOCK } else { FORMAT_BC6H_UFLOAT_BLOCK }, 16, 4)), 41 => b(FORMAT_BC7_UNORM_BLOCK, FORMAT_BC7_SRGB_BLOCK, 16),
        _ => None,
    }
}
/// The size on the card of a picture the title knows as so large.
fn points(w: u32, h: u32, big: u8) -> (u32, u32) { if big > 0 { crate::looks::larger(w, h, big) } else { (w, h) } }
fn wants_more(w: u32, h: u32) -> bool { crate::looks::more() && crate::looks::of_screen(w, h) }
/// BB_LEFT=PICTURE: the twelve pictures from the first one on, after that number, in which more than four draws were left out are saved like those of BB_SHOTS.
static LEFT: Mutex<(u32, u32)> = Mutex::new((0, 0));
fn left_out() { count("draws left out: their program is still being made"); LEFT.lock().unwrap().0 += 1; }
fn left_to_show() -> bool {
    static FROM: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    let Some(from) = *FROM.get_or_init(|| std::env::var("BB_LEFT").ok()?.parse().ok()) else { return false };
    let mut l = LEFT.lock().unwrap();
    let many = std::mem::take(&mut l.0);
    if l.1 > 0 { l.1 += 1; } else if many > 4 && crate::video::shown() > from { l.1 = 1; println!("LEFT  {many} draws in picture {}", crate::video::shown()); }
    (1..=12).contains(&l.1)
}
/// BB_ROOMS also tells of every picture of 2 MB and more when it is made and when it goes.
/// BB_LATE=1: tells, for each program that is given settings the card still writes, what writes them.
fn asks_late() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var_os("BB_LATE").is_some()) }
fn racing() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var_os("BB_RACE").is_some()) }
fn told_rooms() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var_os("BB_ROOMS").is_some()) }
/// After how many pictures without use a drawn one is laid aside, and whether one that was needed again stays. BB_LAY=0: none are, to compare;
/// BB_LAY=3: after three already, and again and again; every other one comes back at once and is compared.
fn lies_after() -> (u64, bool) { static N: std::sync::OnceLock<(u64, bool)> = std::sync::OnceLock::new(); *N.get_or_init(|| std::env::var("BB_LAY").ok().and_then(|v| v.parse().ok()).map_or((IDLE, true), |n| (n, false))) }
/// All of a plain picture, to or from a buffer with its rows one after the other.
fn plain_copy(width: u32, height: u32) -> BufferImageCopy { BufferImageCopy { image_subresource: ImageSubresourceLayers { aspect_mask: IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() }, image_extent: Extent3D { width, height, depth: 1 }, ..Default::default() } }
/// BB_SURE=1: answers about still memory are compared with all of it at that moment, and counted.
fn test_sure() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var_os("BB_SURE").is_some()) }
/// BB_PACE: whether a picture took long enough on its way to the card to be named.
fn slow_picture(started: std::time::Instant) -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var_os("BB_PACE").is_some()) && started.elapsed().as_micros() > { static LEAST: std::sync::OnceLock<u128> = std::sync::OnceLock::new(); *LEAST.get_or_init(|| std::env::var("BB_TEX").ok().and_then(|v| v.parse().ok()).unwrap_or(2000)) } }
fn pressed(f: u32) -> bool { (FORMAT_BC1_RGB_UNORM_BLOCK..=FORMAT_BC7_SRGB_BLOCK).contains(&f) }
fn kind_of(number: u32) -> u32 { match number { 4 => 1, 5 => 2, _ => 0 } }
fn fl(v: u32) -> f32 { f32::from_bits(v) }

/// What a picture's description says.
struct Told { at: u64, data: u32, number: u32, width: u32, height: u32, depth: u32, layers: u32, base_layer: u32, base: u32, levels: u32, all_levels: u32, pitch: u32, mode: u32, ty: u32, choice: u32 }
fn told(d: &[u32]) -> Told {
    let ty = d[3] >> 28;
    let (last, first) = (d[5] >> 13 & 0x1fff, d[5] & 0x1fff);
    // some surroundings of six sides name 36 as their number of layers, but the next picture lies right after the sixth
    let last = if ty == 11 && first == 0 && last == 35 { count("surroundings with 36 layers taken as 6"); 5 } else { last };
    let many = matches!(ty, 11 | 12 | 13);
    let (b, l) = (d[3] >> 12 & 15, d[3] >> 16 & 15);
    Told { at: ((d[1] as u64 & 0xff) << 32 | d[0] as u64) << 8 & 0xff_ffff_ffff, data: d[1] >> 20 & 63, number: d[1] >> 26 & 15, width: (d[2] & 0x3fff) + 1, height: if ty == 8 || ty == 12 { 1 } else { (d[2] >> 14 & 0x3fff) + 1 }, depth: if ty == 10 { (d[4] & 0x1fff) + 1 } else { 1 },
        layers: if many { last.max(first) + 1 } else { 1 }, base_layer: if many { first } else { 0 }, base: b, levels: l.max(b) - b + 1, all_levels: l.max(b) + 1, pitch: (d[4] >> 13 & 0x3fff) + 1, mode: d[3] >> 20 & 31, ty, choice: d[3] & 0xfff }
}

impl State {
    fn new() -> Res<Box<State>> {
        let (table, view, from) = { let a = arena::arena().lock().unwrap(); let (t, v) = a.for_card(); (t, v, a.from) };
        if view == 0 { return Err("Windows shows the title's memory only once".into()); }
        shade::FIRST.store((from >> shade::TABLE_SHIFT) as u32, Ordering::Relaxed);
        let began = std::time::Instant::now();
        let g = Gfx::new((view, arena::WHOLE), (table.as_ptr() as u64, table.len() as u64 * 4))?;
        println!("      the graphics card is ready; that took {:.1} s", began.elapsed().as_secs_f32());
        let shot = std::env::var("BB_SHOT").ok().map(|f| { let _ = std::fs::create_dir_all(&f); let t: Vec<Press> = std::env::var("BB_SHOTS").unwrap_or_else(|_| "10 60 120 200 300 400 500".into()).split_whitespace().filter_map(|x| moment(&if x.parse::<u64>().is_ok() { format!("p{x}") } else { x.into() })).collect(); (f, t) });
        let window = crate::pad::WINDOW.load(Ordering::Relaxed);
        let screen = window != 0;
        if screen { crate::screen::begin(&g, window)?; }
        let blocks = vec![Block::default(); if g.still.card != 0 { (arena::WHOLE / BLOCK) as usize } else { 0 }];
        Ok(Box::new(State { brought: vec![], done: vec![], in_rows: vec![], fullest: 0, late: (0.0, 0, None, 0), sized: None, flat: false, covers: false, bare: false, pending_old: Waiting::default(), told: HashMap::default(), wrote_by: vec![], fresh: Default::default(), looked: vec![], signs_old: Signs::default(), reads: Default::default(), stand: None, eye: 0, laid: vec![], to_lay: vec![], laid_old: vec![], corners: 0, shape: None, reached: None, can_wait: false, not_yet: false, sums: HashMap::default(), waited: false, small: (None, Default::default(), 0), shadow: HashMap::default(), scout: crate::scout::Scout::new(blocks.len(), { let title = g.title.seen; move |b, all| { let m = unsafe { std::slice::from_raw_parts((title + b as u64 * BLOCK) as *const u8, BLOCK as usize) }; let few = spots(m); if all { Some(quick(m)) } else { std::hint::black_box(few); None } } }), asked_for: vec![], asked_before: vec![], kept: crate::kept::Kept::new(&g), first: 0, third: 0, screen, g, table, from, pics: vec![], codes: HashMap::default(), last: None, wrote: 0, room: vec![], key: vec![], good: [vec![(0, 0); blocks.len()], vec![(0, 0); blocks.len()]], stamp: (0, 0), blocks, still: HashMap::default(), turn: 0, by: HashMap::default(), samplers: HashMap::default(), pipes: HashMap::default(), patience: Default::default(), families: HashMap::default(), newest: None, frame: 0, gone: vec![], inside: None, said: HashSet::new(), asked: None, shot, pending: Waiting::default(), over: HashMap::default(), besides: vec![], later: Default::default(), up: Default::default(), rays: Default::default(), airless: None, lights: Default::default(), fog: None, camera: None, behind: None, counted: HashMap::default(), stretches: Default::default(), stretch: 1, signs: Signs::default(), row: vec![], due: vec![], often: HashMap::default(), since: 0, copies: HashMap::default(), owed: vec![], step: (0, vec![]) }))
    }
    fn say(&mut self, s: &str) { count("left out by the card's side"); if self.said.len() >= 400 { count("notes no longer printed"); } else if self.said.insert(s.to_string()) { println!("NOTE  picture: {s}"); } }

    /// Where an address lies in the block, and whether it is there at all.
    fn place(&self, a: u64) -> Option<u64> { let p = self.table.get((a.checked_sub(self.from)? / 0x4000) as usize)?.load(Ordering::Acquire); (p < arena::NOWHERE).then(|| p as u64 * 0x4000 + a % 0x4000) }
    /// Whether all of it is there, one after the other.
    fn there(&self, a: u64, n: u64) -> Option<u64> { let first = self.place(a)?; let mut k = 0x4000 - a % 0x4000; while k < n { if self.place(a + k)? != first + k { return None; } k += 0x4000; } Some(first) }
    fn word(&self, a: u64) -> u32 {
        if a & 3 != 0 { return 0; }
        match self.place(a & 0xff_ffff_ffff) { Some(p) => unsafe { ((self.g.title.seen + p) as *const u32).read_volatile() }, None => 0 }
    }
    /// The same for words one after the other: where they lie is looked up once for each stretch of 16 KB.
    fn words(&self, a: u64, to: &mut [u32]) {
        if a & 3 != 0 { to.fill(0); return; }
        let mut k = 0;
        while k < to.len() {
            let x = (a + 4 * k as u64) & 0xff_ffff_ffff;
            let n = (((0x4000 - x % 0x4000) / 4) as usize).min(to.len() - k);
            match self.place(x) { Some(p) => for (i, w) in to[k..k + n].iter_mut().enumerate() { *w = unsafe { ((self.g.title.seen + p) as *const u32).add(i).read_volatile() } }, None => to[k..k + n].fill(0) }
            k += n;
        }
    }
    fn part(&self, a: u64, n: u64) -> Option<&'static [u8]> { let p = self.there(a, n)?; Some(unsafe { std::slice::from_raw_parts((self.g.title.seen + p) as *const u8, n as usize) }) }

    /// Ends a stretch of draws, and writes the signs that waited for that.
    fn close(&mut self) {
        let inside = self.inside.take().is_some();
        if inside { unsafe { (self.g.c.cmd_end_rendering)(self.g.commands()) }; }
        if inside || !self.later.is_empty() || self.g.owes.get() { self.g.barrier(); }
        if self.later.is_empty() { return; }
        let mut run: (u64, Vec<u32>) = (0, vec![]);
        let write = |run: &(u64, Vec<u32>)| if !run.1.is_empty() { unsafe { (self.g.c.cmd_update_buffer)(self.g.commands(), self.g.title.buffer, run.0, 4 * run.1.len() as u64, run.1.as_ptr() as *const _) } };
        for (at, w) in std::mem::take(&mut self.later) {
            if run.0 + 4 * run.1.len() as u64 != at || run.1.len() == 16384 { write(&run); run = (at, vec![]); }
            run.1.push(w);
        }
        write(&run);
        self.g.barrier();
    }
    fn finish(&mut self) -> Res<()> { if !self.g.open { return Ok(()); } if stepping() { println!("STEP  waits for the card"); show_here_once(); } self.due_now(0, u64::MAX)?; self.close(); let _t = took("waiting for the card"); self.g.end()?; self.waited = true; self.since = 0; self.pending.clear(); self.signs.clear(); self.pending_old.clear(); self.signs_old.clear(); self.told.clear(); self.brought.clear(); self.reads.clear(); self.sweep(); Ok(()) }
    /// The end of a picture without a wait for the card. Nothing, if it has to be waited for: while something looks at single pieces of work.
    fn turn_over(&mut self) -> Res<bool> {
        static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if racing() && std::env::var_os("BB_WAIT").is_some() && self.g.open { self.close(); self.look_soon(); self.finish()?; self.look_now(); return Ok(false); }
        if *OFF.get_or_init(|| ["BB_WAIT", "BB_AGAIN", "BB_CARD", "BB_SLOW", "BB_STEPS"].iter().any(|v| std::env::var_os(v).is_some())) || !self.g.open { return Ok(false); }
        self.due_now(0, u64::MAX)?;
        self.close();
        let before = std::time::Instant::now();
        { let _t = took("waiting for the picture before"); self.g.wait_sent()?; }
        // the card does not keep up: for three seconds it gets less to do where that is seen least
        // A wait alone says little, there is one in any picture that takes the card 25 ms; it counts when the whole picture came late
        // (at 60 a second each picture has half the time, and three seconds are twice as many)
        let (due, many) = if crate::looks::looks().pace >= 60 { (0.0185, 2) } else { (0.035, 1) };
        let late = self.late.2.replace(std::time::Instant::now()).is_some_and(|l| l.elapsed().as_secs_f32() > due);
        self.late.0 = self.late.0 * 0.8 + if late { before.elapsed().as_secs_f32() * 200.0 } else { 0.0 };
        if self.late.0 > 3.0 {
            // still late although it was spared something: more
            if self.late.1 > self.frame { if self.late.1 < self.frame + 86 * many { self.late.3 = self.frame + 90 * many; } }
            // the first second all at once: what is late already must be caught up with
            else if self.late.1 <= self.frame { self.late.3 = self.frame + 30 * many; }
            (self.late.0, self.late.1) = (0.0, self.frame + 90 * many);
        }
        self.look_now(); self.look_soon(); self.g.turn_over()?;
        std::mem::swap(&mut self.pending, &mut self.pending_old); self.pending.clear();
        self.signs_old = std::mem::take(&mut self.signs);
        self.brought.clear();
        let now = self.frame; self.told.retain(|_, l| { l.retain(|t| t.2 == now); !l.is_empty() });
        self.copies.clear();
        (self.waited, self.since) = (false, 0);
        self.sweep();
        count("pictures handed over without a wait");
        Ok(true)
    }
    /// For BB_RACE: the card reads this straight from the title's memory.
    fn read(&mut self, a: u64, place: u64, n: u64) {
        if !racing() || self.busy(a, n) { return; }
        let at = self.g.title.seen;
        self.reads.entry((a, n, place)).or_insert_with(|| quick(unsafe { std::slice::from_raw_parts((at + (place & !3)) as *const u8, (n & !3) as usize) }));
    }
    /// For BB_RACE, at the end of a picture's commands: the card itself takes copies of what it read, once all else is done.
    fn look_soon(&mut self) {
        if !racing() { return; }
        // what the picture writes itself is no change from outside
        let all: Vec<_> = std::mem::take(&mut self.reads).into_iter().filter(|((a, n, _), _)| *n >= 32 && *n <= 1 << 20 && !self.pending.has(*a, *n)).collect();
        for ((a, n, place), sum) in all {
            let (from, n) = (place & !3, n & !3);
            let Some(to) = self.g.room(n) else { count("no room to look at all the card read"); break };
            unsafe { (self.g.c.cmd_copy_buffer)(self.g.commands(), self.g.title.buffer, self.g.own.buffer, 1, &BufferCopy { src_offset: from, dst_offset: to, size: n }) };
            self.looked.push((a, n, self.g.own.seen + to, sum));
        }
    }
    /// The card is done with that picture.
    fn look_now(&mut self) {
        for (a, n, seen, sum) in std::mem::take(&mut self.looked) {
            count("pieces the card read from the title's memory");
            if quick(unsafe { std::slice::from_raw_parts(seen as *const u8, n as usize) }) != sum { count("of them CHANGED before the card was done"); println!("RACE  {a:x} {n} bytes"); }
        }
    }

    /// The card is done with everything: replaced pictures go. A draw in the making may still name those of this picture, so they stay a little.
    /// Long sessions: when pictures take much of the card, those that only stand for memory and were not used for 20 seconds go.
    /// They are read again from there if they are needed. BB_KEEP=600: already from so many MB on, and after 2 seconds, for tests.
    fn spare(&mut self) -> Res<()> {
        let short = std::mem::take(&mut self.g.short);
        if self.frame % 32 != 0 && !short { return Ok(()); }
        if short { count("looks for room because a picture did not fit"); }
        // lists not drawn for 20 seconds: looked up again when they come back
        let now = self.frame; self.still.retain(|_, s| s.0 + 600 >= now);
        // the same for the mirror of the title's memory
        // Windows moves memory of the card out to the PC when all programs together want more than there is, and then every picture waits.
        // So what is not needed goes sooner when that is near.
        let (n, may) = self.g.budget();
        crate::gpu::most("MB of the card in use at most, the driver's own included", n >> 20);
        crate::meter::card(n, may);
        let near = short || may > 0 && n + (may / 16).max(256 << 20) > may;
        if near { count("looks at the card's memory that found little left"); }
        // pages only move together when the card is done, and with two pictures at once it seldom is: now and then it is waited for
        if self.g.thin() && (near || self.frame % 256 == 0) { count("waits: to move the mirror's pages together"); self.finish()?; }
        let gone = self.g.rest(now, if near { 120 } else { 240 });
        if !gone.is_empty() { self.stamp.0 += 1; self.turn += 1; }
        for page in gone { count("parts of the mirror given back"); for b in page / BLOCK..(page + crate::mirror::PAGE) / BLOCK { if let Some(x) = self.blocks.get_mut(b as usize) { (x.there, x.calm) = (false, 0); } } }
        static LESS: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
        let (most, age) = match LESS.get_or_init(|| std::env::var("BB_KEEP").ok()?.parse().ok()) { Some(mb) => (mb << 20, 60), None if near => (0, if short { 15 } else { 120 }), None => (self.g.many / 5 * 3, 600) };
        // What was drawn is only on the card. It may go where the title has used the same memory for something else since: there
        // it is gone on the console too. The rest only when the card is nearly full, and after a minute.
        let soon = age.min(90);
        let idle: Vec<(usize, bool)> = (0..self.pics.len()).filter(|k| { let x = &self.pics[*k]; x.at > OURS && x.image != 0 && x.bytes > 0 && (x.drawn || x.targeted) && x.used + soon < now }).filter(|k| !self.on_screen(*k)).map(|k| {
            let x = &self.pics[k];
            (k, self.pics_over(x.at, x.bytes).into_iter().any(|q| { let y = &self.pics[q]; q != k && y.used > x.used + 2 && (y.drawn || y.targeted || y.looked != u64::MAX && y.looked > x.used) }))
        }).filter(|i: &(usize, bool)| i.1 || self.pics[i.0].used + age < now).collect();
        let mb = |over: bool| idle.iter().filter(|i| i.1 == over).map(|i| self.pics[i.0].memory.1).sum::<u64>() >> 20;
        crate::gpu::most("MB of drawn pictures long unused, their memory used anew, at most", mb(true));
        crate::gpu::most("MB of drawn pictures long unused, their memory not used since, at most", mb(false));
        // the first kind goes after 90 pictures: a new place needs the room while those of the one before still lie there
        let plenty = self.g.held < most && self.g.places() < gfx::IMAGES / 2;
        let full = !plenty && self.g.held > self.g.many / 20 * 17;
        for (p, over) in idle { if over || full && self.pics[p].used + 3 * age < now { self.replaced(p); count(if over { "drawn pictures given back, their memory used anew" } else { "drawn pictures given back, the card nearly full" }); } }
        // Many pictures are drawn once, on arrival, and never again. Nothing says so, and only the card has them: they are laid aside.
        // Those whose memory was used anew are gone on the console as well
        let gone: Vec<usize> = (0..self.laid.len()).rev().filter(|k| { let l = &self.laid[*k]; self.pics_over(l.at, l.bytes).into_iter().any(|q| { let y = &self.pics[q]; y.used > l.used + 2 && (y.drawn || y.targeted || y.looked != u64::MAX && y.looked > l.used) }) }).collect();
        for k in gone { let l = self.laid.remove(k); self.laid_old.push((l.piece, self.frame)); count("pictures laid aside whose memory was used anew"); }
        self.to_lay = if lies_after().0 > 0 { (0..self.pics.len()).filter(|k| self.may_lie(*k)).collect() } else { vec![] };
        // with plenty of room they stay longer, but not for ever: what a place left behind is of no use in the next. A few at a time
        let (age, some) = if plenty { (900, 64) } else { (age, usize::MAX) };
        let old: Vec<usize> = (0..self.pics.len()).filter(|k| { let x = &self.pics[*k]; x.at > OURS && x.image != 0 && !x.drawn && !x.targeted && x.beside == 0 && x.used.max(if x.looked == u64::MAX { 0 } else { x.looked }) + age < self.frame }).take(some).collect();
        for p in old { self.replaced(p); count("pictures given back unused"); }
        for p in self.left_behind() { count("screens left behind given back"); crate::gpu::add("MB of screens left behind given back", self.pics[p].memory.1 >> 20); self.replaced(p); }
        Ok(())
    }
    /// The title draws into one set of screens for as long as a place stays, and on arrival it sometimes takes new ones elsewhere in
    /// its memory. The old ones with more points than the title's can neither be laid aside nor are they ever drawn over: some 210 MB
    /// lay there until the end. One goes when it was not touched for 20 seconds and a newer one just like it is in use now. While
    /// nothing is drawn but a menu, none like it is in use, and all stay.
    fn left_behind(&self) -> Vec<usize> {
        let like = |x: &Pic| (x.width, x.height, x.depth, x.layers, x.levels, x.format, x.big);
        let live = |x: &Pic| x.at > OURS && x.image != 0 && x.big > 0 && (x.drawn || x.targeted);
        let in_use: Vec<_> = self.pics.iter().filter(|x| live(x) && x.used + 2 >= self.frame).map(|x| (like(x), x.at)).collect();
        (0..self.pics.len()).filter(|k| { let x = &self.pics[*k]; live(x) && x.used + 600 < self.frame && !self.on_screen(*k) && in_use.iter().any(|u| u.0 == like(x) && u.1 != x.at) }).collect()
    }
    /// For BB_ROOMS: what takes the card's memory.
    fn rooms(&self) {
        let mut kinds: std::collections::BTreeMap<String, (u64, u32, u64)> = Default::default();
        for x in self.pics.iter().filter(|x| x.image != 0) {
            let what = if x.at == OURS { "our own" } else if x.at == 1 { "replaced" } else if x.drawn || x.targeted { "drawn" } else { "textures" };
            let idle = self.frame - x.used.max(if x.looked == u64::MAX { 0 } else { x.looked });
            let large = if what == "textures" { String::new() } else { format!(" {}x{}x{}, {} layers, {} of {} levels, form {}, size {}", x.width, x.height, x.depth, x.layers, x.levels, x.room, x.format, x.big) };
            let k = kinds.entry(format!("{what}, {}{large}", if idle < 60 { "in use" } else if idle < 600 { "used in the last 20 s" } else { "older" })).or_default();
            *k = (k.0 + x.memory.1, k.1 + 1, k.2.max(idle));
        }
        let mut list: Vec<_> = kinds.into_iter().collect(); list.sort_by_key(|x| std::cmp::Reverse(x.1.0));
        println!("ROOMS picture {}: pictures {} MB, {}; {} MB of the mirror hold something", self.frame, self.g.held >> 20, self.g.rooms(), self.blocks.iter().filter(|b| b.there).count() >> 4);
        for (k, (n, many, _)) in list.iter().filter(|x| x.1.0 >> 20 > 0) { println!("ROOMS {:7.1} MB in {many}: {k}", *n as f64 / 1048576.0); }
    }
    fn sweep(&mut self) {
        let frame = self.frame;
        let (old, young): (Vec<_>, Vec<_>) = std::mem::take(&mut self.gone).into_iter().partition(|g| g.1 + 4 < frame);
        self.gone = young;
        for (p, _) in old {
            let x = &mut self.pics[p];
            let views = std::mem::take(&mut x.views);
            self.g.drop_image((std::mem::take(&mut x.image), x.memory.0, x.memory.1), views.into_iter().map(|(k, (v, n))| (v, (k.1 != 99).then_some((if k.1 >> 8 & 1 == 1 { 2 } else { 0 }, n)))));
            count("replaced pictures given back");
        }
        while let Some(k) = self.laid_old.iter().position(|o| o.1 + 4 < frame) { let (p, _) = self.laid_old.swap_remove(k); self.g.drop_aside(p); }
    }
    /// Before a draw: our own numbers may only be written over when the card is done with them, and never within a draw.
    /// Before a draw or a program. Once the card was waited for, the title may use its memory for other things: copies of its tables count no more.
    /// Not only when nothing is open: a fill put off, or the window's picture, may have begun the new stretch already. Then the
    /// tables of the last picture would be used for this one.
    fn next(&mut self) -> Res<()> {
        if self.g.full() { count(if self.g.used_near > self.g.used / 16 { "waits: our own numbers fill their room" } else { "waits: what goes to the card fills its room" }); self.finish()?; }
        if self.g.used_near > self.fullest { self.fullest = self.g.used_near; crate::gpu::most("KB of our own numbers at most", self.fullest >> 10); }
        if !self.g.open { self.g.used = 0; self.g.used_near = 0; self.copies.clear(); }
        else if self.waited && !self.copies.is_empty() { count("tables of the last picture, not to be used again"); self.copies.clear(); }
        self.waited = false;
        Ok(())
    }
    /// Fills that were put off, now that someone wants to read or change a part of that memory.
    fn settle(&mut self, a: u64, n: u64) -> Res<()> { self.due_now(a, n)?; self.fill_now(a, n) }
    /// Copies that were put off, now that the card itself is to find them in the title's memory.
    ///
    /// Before most draws the title has the card copy a small table to one of a few places, the same ones up to 46 times in a picture. Each
    /// copy ended the drawing and stopped the card twice, 500 times in a picture. But what is copied is known here (`told`), and a draw is
    /// handed it with its own numbers. So a copy waits, and is forgotten when the next one to the same place comes.
    fn due_now(&mut self, a: u64, n: u64) -> Res<()> {
        if self.due.is_empty() || n == 0 || n < 1 << 40 && !self.pending.has(a, n) { return Ok(()); }
        let end = a.saturating_add(n);
        if !self.due.iter().any(|(to, w)| a < to + 4 * w.len() as u64 && *to < end) { return Ok(()); }
        let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.due).into_iter().partition(|(to, w)| a < to + 4 * w.len() as u64 && *to < end);
        self.due = later;
        self.close(); self.g.begin()?; self.g.barrier();
        for (to, w) in now {
            let bytes = 4 * w.len() as u64;
            let Some(place) = self.there(to, bytes) else { continue };
            unsafe { (self.g.c.cmd_update_buffer)(self.g.commands(), self.g.title.buffer, place, bytes, w.as_ptr() as *const _) };
            count("copies put off, then done");
        }
        self.g.barrier();
        Ok(())
    }
    /// Whether the title copies to this place again and again: only such copies are put off.
    fn usual(&mut self, to: u64, n: u64) -> bool {
        if self.often.len() > 20000 { self.often.clear(); }
        let e = self.often.entry((to, n)).or_insert((self.frame, 0, 0));
        if e.0 != self.frame { *e = (self.frame, 0, if e.0 + 1 == self.frame { e.1 } else { 0 }); }
        e.1 += 1;
        e.1 >= 2 || e.2 >= 2
    }
    fn fill_now(&mut self, a: u64, n: u64) -> Res<()> {
        while let Some(i) = self.owed.iter().position(|o| a < o.0 + o.1 && o.0 < a + n) {
            let (to, n, word) = self.owed.swap_remove(i);
            let Some(place) = self.there(to, n) else { continue };
            self.close();
            self.g.begin()?;
            self.g.barrier();
            self.pour(place, n, word)?;
            self.g.barrier();
            self.writes(to, n);
            self.brought.push((to, n, Brings::Words(word)));
            count("fills caught up");
        }
        Ok(())
    }
    /// Fills the title's memory on the card's side. Two words in turn have no command of their own: the card copies a small piece again and
    /// again. Written word by word by a program, 5 MB took 22 ms of every picture in the upper ward.
    fn pour(&mut self, place: u64, n: u64, word: [u32; 2]) -> Res<()> {
        if word[0] == word[1] { unsafe { (self.g.c.cmd_fill_buffer)(self.g.commands(), self.g.title.buffer, place, n, word[0]) }; return Ok(()); }
        const PIECE: u64 = 64 << 10;
        let from = match self.g.room_near(PIECE) { Some(p) => p, None => { self.finish()?; self.g.begin()?; self.g.barrier(); self.g.room_near(PIECE).ok_or("no room for a fill")? } };
        let two = word[0] as u64 | (word[1] as u64) << 32;
        unsafe { std::slice::from_raw_parts_mut((self.g.near.seen + from) as *mut u64, PIECE as usize / 8) }.fill(two);
        let c: Vec<BufferCopy> = (0..n.div_ceil(PIECE)).map(|k| BufferCopy { src_offset: from, dst_offset: place + k * PIECE, size: (n - k * PIECE).min(PIECE) }).collect();
        unsafe { (self.g.c.cmd_copy_buffer)(self.g.commands(), self.g.near.buffer, self.g.title.buffer, c.len() as u32, c.as_ptr()) };
        count("fills with two words");
        Ok(())
    }
    /// A copy of a buffer in the card's own memory: where in `near`. One for each stretch of work; nothing when the card itself still writes it.
    fn near(&mut self, a: u64, n: u64) -> Option<u32> {
        if a & 3 != 0 { return None; }
        let had = self.copies.get(&(a, n)).copied();
        if let Some((p, w)) = had { if w == self.wrote { return Some(p); } }
        if self.busy(a, n) {
            // known all the same, if a copy brings it: then the draw gets it from us
            if n % 4 != 0 || n > 64 << 10 || self.told(a, n as usize / 4).is_none() { return None; }
            let p = self.g.room_table(n + 32)?;
            let t = self.told(a, n as usize / 4)?;
            unsafe { let to = (self.g.near.seen + p) as *mut u8; std::ptr::copy_nonoverlapping(t.as_ptr() as *const u8, to, n as usize); std::ptr::write_bytes(to.add(n as usize), 0, 32); }
            count("tables handed on before they are copied");
            self.copies.insert((a, n), (p as u32, self.wrote));
            return Some(p as u32);
        }
        if let Some((p, _)) = had { self.copies.insert((a, n), (p, self.wrote)); return Some(p); }
        let from = self.part(a, n)?;
        let p = self.g.room_table(n + 32)?;
        unsafe { let to = (self.g.near.seen + p) as *mut u8; std::ptr::copy_nonoverlapping(from.as_ptr(), to, n as usize); std::ptr::write_bytes(to.add(n as usize), 0, 32); }
        count("buffers copied to the card"); if n > 4096 { count("of these larger than 4 KB"); }
        self.copies.insert((a, n), (p as u32, self.wrote)); Some(p as u32)
    }
    /// A small list that changes: the title writes the next picture's there while the card is still at this one. So the card gets a copy.
    /// Nothing for a large one, or when the card writes it.
    fn mine(&mut self, a: u64, n: u64) -> Option<u64> {
        let p = if n <= 64 << 10 { self.near(a, n) } else { None };
        if p.is_none() { if let Err(e) = self.due_now(a, n) { self.say(&e); } }
        if let (None, Some(place)) = (p, self.there(a, n)) { self.read(a, place, n); }
        p.map(|p| p as u64)
    }
    /// The same for a table that the card itself wrote a moment ago, such as the title's grid of light: the card copies it, in its turn.
    /// Read from the title's memory by every point of the screen it cost up to 81 ms in a picture, now next to nothing.
    fn carried(&mut self, a: u64, n: u64) -> Res<Option<u32>> {
        self.due_now(a, n)?;
        if (a | n) & 3 != 0 { return Ok(None); }
        let Some(from) = self.there(a, n) else { return Ok(None) };
        let Some(p) = self.g.room_table(n + 32) else { return Ok(None) };
        self.close(); self.g.begin()?;
        unsafe { std::ptr::write_bytes((self.g.near.seen + p + n) as *mut u8, 0, 32); }
        self.g.barrier();
        unsafe { (self.g.c.cmd_copy_buffer)(self.g.commands(), self.g.title.buffer, self.g.near.buffer, 1, &BufferCopy { src_offset: from, dst_offset: p, size: n }) };
        self.g.barrier();
        count("tables the card copies for itself");
        self.copies.insert((a, n), (p as u32, self.wrote));
        Ok(Some(p as u32))
    }
    /// Where a buffer lies for the card when it is in one piece: in the mirror on the card if all of it stays the same, else in the title's memory.
    /// (offset, whether in the mirror)
    fn still(&mut self, a: u64, n: u64) -> Option<(u64, bool)> {
        if a & 3 != 0 || n == 0 || n > 512 << 20 { return None; }
        let changes = arena::CHANGES.load(Ordering::Acquire);
        // a list not used a moment ago may be new in a stretch that was still for long: the title loads into it while it plays. Then a few
        // places are not enough; what is old there would be drawn as a shape across the whole picture
        let known = self.still.get(&(a, n)).copied();
        let sure = known.is_none_or(|s| s.0 + 2 < self.frame);
        let place = match known {
            Some((frame, c, turn, p)) if c == changes => { if frame == self.frame && turn == self.turn { return Some((p >> 1, p & 1 == 1)); } p >> 1 }
            _ => self.there(a, n)?,
        };
        let mut all = !self.blocks.is_empty() && !self.busy(a, n);
        if all {
            let (first, last) = (place / BLOCK, (place + n - 1) / BLOCK);
            let mut new: Vec<(u64, u64)> = vec![];
            if self.stamp.1 != self.frame {
                // lists not used for two pictures are new again anyway (`sure`): forgotten, or a walk through the town gathers them without end
                if self.frame % 128 == 0 && self.still.len() > 4096 { let f = self.frame; self.still.retain(|_, s| s.0 + 2 >= f); }
                self.stamp = (self.stamp.0 + 1, self.frame);
                let (blocks, next) = (&self.blocks, self.frame + 1);
                std::mem::swap(&mut self.asked_for, &mut self.asked_before); self.asked_for.clear();
                // (one whose turn was missed, as the threads were still busy then, is read now and not eight pictures later)
                let list = self.asked_before.iter().copied().map(|b| { let x = &blocks[b as usize]; (b, !x.there || x.calm <= 16 || (next + b as u64) % 8 == 0 || self.scout.sum(b as u64).1 + 8 < next) }).collect();
                self.scout.go(next, list);
            }
            let now = self.stamp.0;
            let known = |s: &Self, b: u64| s.good[sure as usize..].iter().filter_map(|g| g.get(b as usize)).filter(|g| g.0 == now).map(|g| g.1 as u64).max().filter(|e| *e > b);
            let mut b = first;
            let _t = growing().then(|| took("looking at still memory")); // so short and so often that measuring it costs more than a little
            while b <= last {
                if let Some(end) = known(self, b) { b = end; continue; }
                // the places of the block after the next are asked for now: one look waits for memory eight times, and there are thousands
                if b + 2 <= last && sure { ahead(self.g.title.seen + (b + 2) * BLOCK); }
                match self.block(b, sure) { None => all = false, Some(false) => {} Some(true) => match new.last_mut() { Some(x) if x.1 == b => x.1 += 1, _ => new.push((b, b + 1)) } }
                b += 1;
            }
            if all && self.stamp.0 == now {
                let mut b = first;
                while b <= last { if let Some(end) = known(self, b) { b = end; } else { self.good[sure as usize][b as usize] = (now, last as u32 + 1); b += 1; } }
            }
            if !new.is_empty() {
                self.read(a, place, n);
                self.close(); self.g.begin().ok()?; self.g.barrier();
                let _t = growing().then(|| took("forgetting counted corners"));
                self.counted.retain(|(p, n), _| new.iter().all(|(from, to)| p + (n >> 1) as u64 * 4 <= from * BLOCK || *p >= to * BLOCK));
                for (from, to) in new {
                    if test_sure() { for b in from..to { let m = unsafe { std::slice::from_raw_parts((self.g.title.seen + b * BLOCK) as *const u8, BLOCK as usize) }; self.shadow.insert(b, m.to_vec()); } }
                    let c = BufferCopy { src_offset: from * BLOCK, dst_offset: from * BLOCK, size: (to - from) * BLOCK };
                    unsafe { (self.g.c.cmd_copy_buffer)(self.g.commands(), self.g.title.buffer, self.g.still.buffer, 1, &c) };
                    crate::gpu::add("blocks copied to the mirror", to - from);
                }
                self.g.barrier();
            }
        }
        if all && test_sure() && (a >> 4).wrapping_add(self.frame) % 3 == 0 { self.compared(a, place, n, sure); }
        if all { if let Some(m) = &mut self.g.mirror { m.used(place, n, self.frame); } }
        self.still.insert((a, n), (self.frame, changes, self.turn, place << 1 | all as u64));
        Some((place, all))
    }
    /// BB_SURE: whether what a draw is given of the mirror is what the title's memory holds at this moment.
    fn compared(&self, a: u64, place: u64, n: u64, sure: bool) {
        count("lists compared");
        for b in place / BLOCK..=(place + n - 1) / BLOCK {
            let (from, to) = (place.max(b * BLOCK), (place + n).min((b + 1) * BLOCK));
            let Some(copy) = self.shadow.get(&b) else { count("blocks nobody copied"); continue };
            let m = unsafe { std::slice::from_raw_parts((self.g.title.seen + from) as *const u8, (to - from) as usize) };
            let old = &copy[(from % BLOCK) as usize..(from % BLOCK + to - from) as usize];
            if m != old {
                count("LISTS THAT WERE TOO OLD");
                let x = &self.blocks[b as usize];
                println!("OLD   picture {} list {a:x}+{n:x} block {b:x}: {} of {} bytes differ, sure {sure}, calm {}, sly {}, looked {} whole {}", self.frame, m.iter().zip(old).filter(|(a, b)| a != b).count(), m.len(), x.calm, x.sly, x.looked, x.whole);
                return;
            }
        }
    }
    /// Whether the mirror has this block: no, yes, or yes once it is copied now.
    /// `sure`: all of it is to be looked at, not only a few places.
    fn block(&mut self, b: u64, sure: bool) -> Option<bool> {
        let frame = self.frame + 1;
        let x = self.blocks.get_mut(b as usize)?;
        let seen = self.g.title.seen; let real = || { let m = unsafe { std::slice::from_raw_parts((seen + b * BLOCK) as *const u8, BLOCK as usize) }; (spots(m), quick(m)) };
        if x.looked == frame && (!sure || !x.there || x.whole == frame) { let (there, few, sum) = (x.there, x.few, x.sum); if there && (frame + b) % 4 == 0 && test_sure() { let r = real(); count("blocks asked again"); if r.0 != few || r.1 != sum { count("changed since the first look"); } } return there.then_some(false); }
        let quiet = x.calm > 16;
        x.looked = frame;
        if x.rest > 0 { x.rest -= 1; return None; }
        // the picture before asked in much the same order: what comes after the next one is on its way while this one is looked at
        for k in 2..4 { if let Some(next) = self.asked_before.get(x.turn as usize + k) { ahead(self.g.title.seen + *next as u64 * BLOCK); } }
        x.turn = self.asked_for.len() as u32;
        self.asked_for.push(b as u32);
        let m = unsafe { std::slice::from_raw_parts((self.g.title.seen + b * BLOCK) as *const u8, BLOCK as usize) };
        let few = spots(m);
        // still for long: only a few places are looked at each time, all of it every 32nd time
        // (when a thread beside read all of it a moment ago, that is done)
        let (theirs, when) = self.scout.sum(b);
        // one that is new here is looked at whole in each picture; a thread beside may do that, if it did in this very picture
        let long = x.calm > if x.sly { 250 } else { 16 };
        if !sure && x.there && x.few == few && if long && when + 9 < frame { (frame + b) % 32 != 0 } else { theirs == x.sum && (long || !x.sly && when == frame) } {
            if !long { x.calm += 1; }
            if test_sure() { count("few places asked"); if quick(m) != x.sum { count("few places were not enough"); } }
            return Some(false);
        }
        // One the mirror does not have yet is only watched until it stays the same, and used from the title's memory till then. How old the sum is
        // does not matter there, so the threads beside read it: on arrival the objects of a place bring hundreds of such blocks into each picture,
        // and to read them all took this thread a quarter of its time. Copied is what stands there now; if that is newer, the next whole look tells
        let sum = if x.there || !self.scout.any() { x.whole = frame; count(if sure { "blocks read whole, a list is new" } else { "blocks read whole" }); quick(m) } else if when > x.whole { x.whole = when; theirs } else { return None };
        if sum == x.sum {
            (x.calm, x.few) = (x.calm.saturating_add(1), few);
            if x.there { return Some(false); }
            if x.calm < if x.changed == 0 { 1 } else { 2 } { return None; }
            // what is copied now is what the sum has to stand for from here on
            if self.scout.any() { let now = quick(m); x.whole = frame; if now != sum { (x.sum, x.calm) = (now, 0); return None; } }
            if !self.g.want(b * BLOCK, self.frame) { count("blocks the mirror had no room for"); return None; }
            (x.there, x.changed) = (true, 0);
            return Some(true);
        }
        if quiet && x.there && x.few == few { count(if sure { "changes in still memory found because a list was new" } else { "changes in still memory found late" }); }
        if x.sum != 0 { x.changed = (x.changed + 1).min(6); if x.changed > 2 { x.rest = 1 << x.changed; } }
        // it changed where the few places do not see it: such a block is looked at whole until it was still for very long
        x.sly = x.sum != 0 && x.few == few || x.sly && x.calm < 250;
        if x.there { self.stamp.0 += 1; }
        (x.sum, x.few, x.calm, x.there) = (sum, few, 0, false);
        None
    }
    /// The first picture at this address that fits.
    fn find(&self, a: u64, fits: impl Fn(&Pic) -> bool) -> Option<usize> { self.by.get(&a)?.iter().copied().find(|k| fits(&self.pics[*k])) }
    /// A picture was replaced: it stays for what already uses it, but is found no more.
    fn replaced(&mut self, p: usize) {
        if told_rooms() && self.pics[p].memory.1 >= 2 << 20 { let x = &self.pics[p]; println!("ROOMS - picture {}: {p} at {:x}, last used {}, {}", self.frame, x.at, x.used, if x.drawn || x.targeted { "drawn" } else { "texture" }); }
        let (a, n) = (self.pics[p].at, self.pics[p].bytes); if n > 0 { for page in a >> 16..=(a + n - 1) >> 16 { if let Some(l) = self.over.get_mut(&page) { l.retain(|k| *k != p); } } } let a = std::mem::replace(&mut self.pics[p].at, 1); if let Some(l) = self.by.get_mut(&a) { l.retain(|k| *k != p); } self.besides.retain(|k| *k != p); self.gone.push((p, self.frame));
    }
    /// Whether a drawn picture may be laid aside: a plain one with colours that nothing else goes with.
    fn may_lie(&self, p: usize) -> bool {
        let x = &self.pics[p];
        x.at > OURS && x.image != 0 && x.bytes > 0 && x.drawn && !x.stale && !(x.stays && lies_after().1) && x.big == 0 && x.beside == 0 && x.fine.is_none() && (x.depth, x.layers, x.levels, x.room) == (1, 1, 1, 1)
            && gfx::aspect(x.format) == IMAGE_ASPECT_COLOR_BIT && !pressed(x.format) && x.memory.1 >= LAID_FROM && x.used + lies_after().0 < self.frame && !self.on_screen(p)
    }
    /// One picture goes from the card to the PC's memory: one at a time, as room there takes a millisecond or more to get.
    fn lay_aside(&mut self) -> Res<()> {
        let Some(p) = self.to_lay.pop() else { return Ok(()) };
        if !self.may_lie(p) { return Ok(()); }
        let x = &self.pics[p];
        let (size, card) = (x.width as u64 * x.height as u64 * size_of_form(x.format) as u64, x.memory.1);
        if self.laid.iter().map(|l| l.size).sum::<u64>() + size > LAID_MOST { return Ok(()); }
        let _t = took("laying pictures aside");
        self.close();
        let piece = self.g.aside(size)?;
        self.g.begin()?; self.g.barrier();
        let x = &self.pics[p];
        unsafe { (self.g.c.cmd_copy_image_to_buffer)(self.g.commands(), x.image, IMAGE_LAYOUT_GENERAL, piece.buffer, 1, &plain_copy(x.width, x.height)) };
        self.g.barrier();
        self.laid.push(Laid { at: x.at, bytes: x.bytes, width: x.width, height: x.height, format: x.format, order: x.order, pitch: x.pitch, targeted: x.targeted, filled: x.filled, used: x.used, piece, size });
        self.replaced(p);
        count("drawn pictures laid aside"); crate::gpu::add("KB of drawn pictures laid aside", card >> 10);
        crate::gpu::most("MB of pictures laid aside at most", self.laid.iter().map(|l| l.size).sum::<u64>() >> 20);
        if !lies_after().1 && p % 2 == 0 { self.lay_test()?; }
        Ok(())
    }
    /// For BB_LAY=3: the one just laid aside comes back at once, is read once more, and both must be the same to the byte.
    fn lay_test(&mut self) -> Res<()> {
        let Some(l) = self.laid.last() else { return Ok(()) };
        let (a, size, form, w, h, piece) = (l.at, l.size, l.format, l.width, l.height, l.piece);
        self.back(a, None)?;
        let p = self.pics.iter().rposition(|x| x.at == a && x.format == form).ok_or("it did not come back")?;
        let again = self.g.aside(size)?;
        self.g.begin()?; self.g.barrier();
        unsafe { (self.g.c.cmd_copy_image_to_buffer)(self.g.commands(), self.pics[p].image, IMAGE_LAYOUT_GENERAL, again.buffer, 1, &plain_copy(w, h)) };
        self.g.barrier();
        self.finish()?; // what was laid aside is only given back some pictures later
        let of = |p: gfx::Piece| unsafe { std::slice::from_raw_parts(p.seen as *const u8, size as usize) };
        let (one, two) = (of(piece), of(again));
        count(if one != two { println!("WRONG a picture laid aside came back changed: {a:x} {w}x{h} form {form}"); "laid aside: came back CHANGED" } else if one.iter().all(|b| *b == one[0]) { "laid aside: came back the same, one value only" } else { "laid aside: came back the same" });
        self.g.drop_aside(again);
        Ok(())
    }
    /// Pictures laid aside that begin here, with points of this size, come back onto the card.
    fn back(&mut self, a: u64, size: Option<u32>) -> Res<()> {
        while let Some(k) = self.laid.iter().position(|l| l.at == a && size.is_none_or(|s| s == size_of_form(l.format))) {
            // first the room on the card: without it the picture stays where it is
            let l = &self.laid[k]; let (at_, w, h, form, order, pitch, bytes) = (l.at, l.width, l.height, l.format, l.order, l.pitch, l.bytes);
            let p = self.new_pic(at_, w, h, 1, 1, 1, form, order, pitch, bytes, 0)?;
            let l = self.laid.remove(k);
            self.g.begin()?; self.g.barrier();
            unsafe { (self.g.c.cmd_copy_buffer_to_image)(self.g.commands(), l.piece.buffer, self.pics[p].image, IMAGE_LAYOUT_GENERAL, 1, &plain_copy(l.width, l.height)) };
            self.g.barrier();
            let x = &mut self.pics[p];
            (x.drawn, x.stale, x.targeted, x.filled, x.stays) = (true, false, l.targeted, l.filled, true);
            self.laid_old.push((l.piece, self.frame));
            count("drawn pictures brought back");
        }
        Ok(())
    }
    /// Whether work that is not finished yet may write there.
    fn busy(&self, a: u64, n: u64) -> bool {
        self.pending.has(a, n) || self.g.behind() && self.pending_old.has(a, n)
    }
    /// What stands at `a` once the copies that wait are done, if they bring all of it.
    fn told(&self, a: u64, words: usize) -> Option<&[u32]> {
        let t = self.told.get(&(a >> 12))?.iter().find(|t| t.0 <= a && a + 4 * words as u64 <= t.0 + 4 * t.1.len() as u64)?;
        let k = (a - t.0) as usize / 4;
        Some(&t.1[k..k + words])
    }
    /// Words of the title as they will be when the card comes to the work that is written now. False: only the card will know them.
    fn soon(&self, a: u64, out: &mut [u32]) -> bool {
        let busy = self.busy(a, 4 * out.len() as u64);
        if busy { if let Some(t) = self.told(a, out.len()) { out.copy_from_slice(t); return true; } }
        self.words(a, out);
        !busy
    }
    /// Whether the line that is being written now writes there itself.
    fn line_writes(&self, a: u64, n: u64) -> bool { self.fresh.1 == self.g.line + !self.g.open as u64 && self.fresh.0.has(a, n) }
    /// Remembers that waiting work writes there.
    #[track_caller]
    fn writes(&mut self, a: u64, n: u64) {
        if asks_late() || growing() { let l = std::panic::Location::caller().line(); self.wrote_by.push((a, n, l, self.frame)); let f = self.frame; if self.wrote_by.len() > 40000 { self.wrote_by.retain(|w| w.3 + 1 >= f); } }
        self.pending.add(a, n); self.wrote += 1;
        self.done.retain(|d| a >= d.0 + d.1 || d.0 >= a + n);
        if !self.brought.is_empty() { self.brought.retain(|(to, m, b)| { let clear = |at: u64| a >= at + m || at >= a + n; clear(*to) && match b { Brings::From(f) => clear(*f), Brings::Words(_) => true } }); }
        if !self.told.is_empty() {
            if n > 1 << 20 { self.told.retain(|_, l| { l.retain(|t| t.0 + 4 * t.1.len() as u64 <= a || a + n <= t.0); !l.is_empty() }); }
            else if n > 0 { for page in a >> 12..=(a + n - 1) >> 12 { if let Some(l) = self.told.get_mut(&page) { l.retain(|t| t.0 + 4 * t.1.len() as u64 <= a || a + n <= t.0); } } }
        }
        let line = self.g.line + !self.g.open as u64;
        if self.fresh.1 != line { self.fresh.0.clear(); self.fresh.1 = line; }
        self.fresh.0.add(a, n);
        // what the card writes is not in the mirror
        if n <= 64 << 20 && !self.blocks.is_empty() { if let Some(p) = self.there(a, n.max(1)) { for b in p / BLOCK..=(p + n.max(1) - 1) / BLOCK { if let Some(x) = self.blocks.get_mut(b as usize) { if x.there { self.turn += 1; self.stamp.0 += 1; } (x.there, x.calm, x.sum, x.rest) = (false, 0, 0, 1); } } } }
    }
    /// Memory was written: pictures that stand for it are taken from there again.
    fn touched(&mut self, a: u64, n: u64) {
        self.done.retain(|d| a >= d.0 + d.1 || d.0 >= a + n);
        for k in self.pics_over(a, n) { let p = &mut self.pics[k]; p.stale = true; p.drawn = false; p.filled = None; }
        // what is laid aside is older than what was written now
        while let Some(k) = self.laid.iter().position(|l| l.at < a + n && a < l.at + l.bytes) { let l = self.laid.remove(k); self.laid_old.push((l.piece, self.frame)); count("pictures laid aside that were written over"); }
        for k in &self.besides { let p = &mut self.pics[*k]; if p.beside != 0 && a <= p.beside && p.beside < a + n { p.wipe = true; } }
    }
    /// The pictures that lie over a stretch of memory, in the order they were made.
    fn pics_over(&self, a: u64, n: u64) -> Vec<usize> {
        let mut o = vec![];
        if n == 0 { return o; }
        for page in a >> 16..=(a + n - 1) >> 16 { if let Some(l) = self.over.get(&page) { o.extend(l.iter().copied().filter(|k| { let p = &self.pics[*k]; a < p.at + p.bytes && p.at < a + n })); } }
        o.sort_unstable(); o.dedup(); o
    }

    // ---- programs
    fn code(&mut self, a: u64, stage: Stage, user: &[u32]) -> Res<(u64, u64)> {
        // the part that fetches vertices belongs to the program
        let fetch = if stage == Stage::Vertex { user[0] as u64 | (user[1] as u64 & 0xff) << 32 } else { 0 };
        let same = |s: &State, c: &Code| c.words.iter().all(|(a, w)| w.iter().enumerate().all(|(k, v)| s.word(a + 4 * k as u64) == *v));
        let name = if stage == Stage::Vertex && self.first != 0 { a | 1 } else { a };
        for key in [(name, 0), (name, fetch)] { if let Some(c) = self.codes.get(&key) { if c.seen == self.frame { return Ok(key); } if same(self, c) { let f = self.frame; self.codes.get_mut(&key).unwrap().seen = f; return Ok(key); } self.codes.remove(&key); } }
        let called = std::cell::Cell::new(0);
        let ins = shade::whole(|x| self.word(x), if name != a { self.first } else { a }, |r| { let v = user.get(r as usize)?; let h = user.get(r as usize + 1)?; let x = *v as u64 | (*h as u64 & 0xff) << 32; called.set(x); Some(x & !3) })?;
        // two programs in one: `a` is the second of them
        let more = |a: u64| gcn::read(|i| self.word(a + 4 * i as u64));
        let ins = if name == a { ins } else if self.third == 0 { shade::disc(ins, more(a)?)? } else { shade::strip(ins, more(a)?, more(self.third)?)? };
        let (needs, which, fixed) = gcn::needs_of(&ins, name != a);
        let writes = ins.iter().zip(&which).filter(|(n, _)| matches!(n.what, gcn::Do::Buffer(4..=7 | 24..=64) | gcn::Do::Typed(4..=7))).map(|(_, w)| w[0]).collect();
        let long = |s: &State, a: u64| -> Vec<u32> { let n = gcn::read(|i| s.word(a + 4 * i as u64)).map_or(0, |c| c.last().unwrap().place + 1); (0..n as u64).map(|k| s.word(a + 4 * k)).collect() };
        let mut words = vec![(a, long(self, a))];
        for a in [self.first, self.third] { if name != words[0].0 && a != 0 { words.push((a, long(self, a))); } }
        if called.get() != 0 { words.push((called.get() & !3, long(self, called.get() & !3))); }
        if let Ok(f) = std::env::var("BB_LOOK") { let _ = std::fs::create_dir_all(&f); for (a, w) in &words { let _ = std::fs::write(format!("{f}/{stage:?}_{a:x}.bin"), w.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>()); } }
        let key = (name, if called.get() != 0 { fetch } else { 0 });
        let runs = needs.iter().map(|n: &Need| match &n.from[0] { From::Memory(b, off) if n.from.iter().enumerate().all(|(i, f)| matches!(f, From::Memory(c, o) if c == b && *o == off + 4 * i as u32)) => Some(*off), _ => None }).collect();
        let number = self.codes.len() + self.pipes.len() * 1000;
        let lit = if stage == Stage::Pixel { gcn::lamps_given(&ins, &which, &fixed) } else { vec![] };
        let known = match words[0].1.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, w| (h ^ *w as u64).wrapping_mul(0x100_0000_01b3)) { crate::upscale::MOVES => Known::Moves, crate::rays::SHADE => Known::Shade, crate::rays::SHADE_MIXED => Known::ShadeMixed, crate::rays::FIRST => Known::First, crate::rays::WHOLE => Known::Whole, crate::looks::SMEAR | crate::looks::SMEAR_TOO => Known::Smear, crate::looks::SOFTEN => Known::Soften, crate::looks::FRINGE | crate::looks::FRINGE_TOO => Known::Fringe, _ => Known::Other };
        let passes = shade::passes(&ins, stage);
        let corners = if stage == Stage::Vertex && name == a { gcn::by_corner(&ins, &which, needs.len()) } else { vec![false; needs.len()] };
        self.codes.insert(key, Code { sum: crate::kept::code(&words), passes, known, lamps: stage == Stage::Pixel && !gcn::lamps(&ins).is_empty(), ins: Arc::new(ins), which: Arc::new(which), coming: HashMap::default(), facts: Arc::new(Facts { corners, needs, runs, fixed, writes, lamps: lit }), words, number, made: HashMap::default(), seen: self.frame, hopeless: false });
        Ok(key)
    }

    /// Gets a program ready: finds all it uses, translates it when it is new, and writes our numbers for it.
    fn bind(&mut self, a: u64, user: &[u32], mut ask: Ask) -> Res<(Bound, (u64, u64))> {
        let (vertex, gives, discs) = (ask.stage == Stage::Vertex, ask.inputs, ask.discs);
        self.asked = Some((ask.stage, a));
        let key = self.code(a, ask.stage, user)?;
        // nothing is changed for a program that then does not run
        if self.codes[&key].hopeless { return Err("cannot be translated yet".into()); }
        if ask.stage == Stage::Pixel { ask.record &= self.codes[&key].lamps; }
        let lamps = ask.stage == Stage::Pixel && ask.record;
        let facts = self.codes[&key].facts.clone();
        let Facts { needs, runs, fixed, writes, corners, lamps: lit } = &*facts;
        // for rays: where the object stands, from its own small tables, and which lists its corners come from
        let mut stand = (vertex && ask.record).then(Stand::default);
        // the same list is used again and again: nothing is asked of Windows for each draw
        let (mut own, mut pictures) = (std::mem::take(&mut self.room), Vec::with_capacity(needs.len()));
        own.clear(); own.resize(16 + 2 * needs.len(), 0);
        ask.forms.reserve_exact(needs.len());
        for (k, v) in user.iter().skip(if ask.discs > 0 { gcn::SECOND as usize } else { 0 }).take(16).enumerate() { own[k] = *v; }
        let mut close = vec![]; // numbers that say where a copy lies
        let wide = self.flat && crate::looks::middle(MOST).is_some();
        if wide && ask.stage == Stage::Pixel { self.bare = needs.is_empty(); }
        let mut points: Vec<Vec<u32>> = vec![]; // the lists the corners of a small shape may stand in
        for (k, n) in needs.iter().enumerate() {
            let get = |f: &From| gcn::value(f, user, &|a| self.word(a));
            let mut d = [0u32; 8];
            let mut known = 0;
            if let (Some(off), From::Memory(b, _)) = (runs[k], &n.from[0]) {
                // all its words stand one after the other: the way there is followed once
                if let (Some(lo), Some(hi)) = (get(&b.0), get(&b.1)) { let at = (((hi & b.2) as u64) << 32 | lo as u64 & !3) + off as u64; self.words(at, &mut d[..n.from.len()]); known = n.from.len(); }
            } else { for (w, f) in d.iter_mut().zip(&n.from) { match get(f) { Some(v) => *w = v, None => break } known += 1; } }
            if known < n.from.len() { if n.kind != Use::Buffer && known >= 4 { d[4..].fill(0); } else { return Err(format!("a {:?} whose description cannot be found before the program runs", n.kind)); } }
            match n.kind {
                Use::Buffer => { let mut mirrored = None; {
                        let (at, size) = ((d[1] as u64 & 0xff) << 32 | d[0] as u64, (d[2] as u64 * (d[1] >> 16 & 0x3fff).max(1) as u64).max(1));
                        if !self.owed.is_empty() { self.fill_now(at, size)?; }
                        // a copy that was put off: `near` hands on what it brings. Else the card needs it in its place
                        if !self.due.is_empty() && !((at | size) & 3 == 0 && size <= 64 << 10 && !writes.contains(&k) && self.busy(at, size) && self.told(at, size as usize / 4).is_some()) { self.due_now(at, size)?; }
                    } ask.forms.push(d[3] & 0x7_ffff | (d[3] >> 19 & 15) << 19 | (d[1] >> 31) << 31);
                    // tables that every point reads, such as lights: once over the slow way, not millions of times
                    let size = d[2] as u64 * match d[1] >> 16 & 0x3fff { 0 => 1, s => s as u64 };
                    if ask.stage == Stage::Pixel && (1..=128 << 10).contains(&size) && !writes.contains(&k) {
                        let at = (d[1] as u64 & 0xff) << 32 | d[0] as u64;
                        if let Some(p) = match self.near(at, size) { None => self.carried(at, size)?, p => p } { *ask.forms.last_mut().unwrap() |= 1 << 23; own[16 + k] = p; close.push(16 + k); }
                        else { count("tables read over the slow way"); if growing() { let b = (d[1] as u64 & 0xff) << 32 | d[0] as u64; println!("SLOWLY picture {}: program {a:x} reads {b:x}, {size} bytes; the card still writes there {}: {:x?}", self.frame, self.busy(b, size), self.pending.each().filter(|p| p.0 < b + size && b < p.0 + p.1).take(3).collect::<Vec<_>>()); } }
                    } else if size > 0 && !writes.contains(&k) {
                        // the title often says 6 MB for a shape of far less, and behind it may lie what changes in each picture. Then none of it
                        // counted as still, and Cainhurst read its large shapes from the title's memory 45 times in a picture
                        let step = (d[1] >> 16 & 0x3fff) as u64;
                        let size = if corners[k] && size > 64 << 10 && step > 0 && d[1] >> 31 == 0 { self.reach().map_or(size, |n| size.min((n * step).next_multiple_of(4))) } else { size };
                        let at = (d[1] as u64 & 0xff) << 32 | d[0] as u64;
                        if let Some((p, mirror)) = self.still(at, size) {
                            *ask.forms.last_mut().unwrap() |= 1 << 24;
                            let own_copy = if mirror { None } else { self.mine(at, size) };
                            if racing() && !mirror && size > 64 << 10 { println!("READS   {at:x}: {size} bytes by {step}, corners {}, {:?} {a:x}", corners[k], ask.stage); }
                            if mirror { mirrored = Some((p, size)); }
                            if growing() && !mirror && ask.stage == Stage::Pixel { println!("SLOWLY picture {}: program {a:x} reads a large one, {size} bytes", self.frame); }
                            let p = match own_copy { Some(q) => self.g.near.card + q, None => p + if mirror { self.g.still.card } else { self.g.title.card } };
                            (own[16 + k], own[16 + needs.len() + k]) = (p as u32, (p >> 32) as u32);
                        }
                    }
                    if let Some(s) = &mut stand { self.stands(s, &d, size, mirrored, writes.contains(&k)); }
                    if wide && vertex && d[1] >> 16 & 0x3fff == 16 && (48..=4096).contains(&size) {
                        let mut w = vec![0u32; (size / 4) as usize]; self.words((d[1] as u64 & 0xff) << 32 | d[0] as u64, &mut w); points.push(w);
                    }
                    if self.flat && ask.stage == Stage::Vertex && menus_told() {
                        let at = (d[1] as u64 & 0xff) << 32 | d[0] as u64;
                        let mut w = vec![0u32; (size.min(160) / 4) as usize]; self.words(at, &mut w);
                        println!("MENU    list {k}: {size} bytes by {}: {:?}", d[1] >> 16 & 0x3fff, w.iter().map(|w| fl(*w)).collect::<Vec<_>>());
                    }
                    if stepping() && ask.stage == Stage::Vertex {
                        let at = (d[1] as u64 & 0xff) << 32 | d[0] as u64;
                        let mut w = vec![0u32; (size.min(1 << 20) / 4) as usize]; self.words(at, &mut w);
                        let sum = w.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, w| (h ^ *w as u64).wrapping_mul(0x100_0000_01b3));
                        println!("STEP    Vertex reads list {k} (program {a:x}, given {:x?}, its words {:x?}): {at:x} {size} bytes by {}, {}{}, sum {sum:x}, begins {:?}", &user[..12.min(user.len())], &d[..4], d[1] >> 16 & 0x3fff, if ask.forms.last().unwrap() >> 24 & 1 == 0 { "the slow way".to_string() } else { match self.still.get(&(at, size)) { Some(x) if x.3 & 1 == 1 => "from the mirror".into(), Some(x) => { let (from, to) = ((x.3 >> 1) / BLOCK, ((x.3 >> 1) + size - 1) / BLOCK); let gone: Vec<_> = (from..=to).filter(|b| !self.blocks[*b as usize].there).collect(); format!("from the title's memory ({} of {} blocks are not in the mirror: {:?})", gone.len(), to - from + 1, gone.iter().take(4).map(|b| { let x = &self.blocks[*b as usize]; (*b, x.calm, x.rest, x.changed) }).collect::<Vec<_>>()) } None => "a way that is not known".into() } }, if self.busy(at, size.max(1)) { ", the card still writes there" } else { "" }, w.iter().take(if d[1] >> 16 & 0x3fff == 16 && size <= 1 << 14 { usize::MAX } else { 12 }).map(|w| fl(*w)).collect::<Vec<_>>());
                        if d[1] >> 16 & 0x3fff == 176 { println!("STEP    particles: {:x?}", w); }
                    } }
                Use::Sampler => { ask.forms.push(0); own[16 + k] = self.sampler([d[0], d[1], d[2], d[3]])?; }
                Use::Image | Use::Store => {
                    let t = told(&d);
                    let steps = stepping();
                    if t.at == 0 { ask.forms.push(9); own[16 + k] = self.empty()?; continue; }
                    let known = self.pics.len();
                    let (p, slot, kind) = self.picture(&t, n.kind == Use::Store)?;
                    if self.airless == Some(p) { count("lit air before something reads the scene"); self.air(p)?; }
                    if steps { let x = &self.pics[p]; println!("STEP    {:?} reads {k}: {:x} {}x{} form {}/{} type {} order {:?} parts {:o} levels {}..{} -> picture {p}{} form {} {}{}", ask.stage, t.at, t.width, t.height, t.data, t.number, t.ty, tile::order(t.mode), t.choice, t.base, t.all_levels, if p >= known { " (new)" } else { "" }, x.format, if x.drawn { "drawn" } else { "from memory" }, if x.sum == 1 { ", empty" } else { "" }); }
                    ask.forms.push(t.ty | kind << 4 | self.pics[p].big as u32 * shade::BIG);
                    own[16 + k] = slot;
                    pictures.push(p);
                }
            }
        }
        // the title's place for reflections, if it has none of its own there
        if self.codes[&key].known == Known::First && needs.len() > crate::rays::SLOT && pictures.len() > 6 && self.pics[pictures[6]].width == 1 {
            if let Some(out) = self.rays.mirror.as_ref().filter(|m| m.ready == self.rays.scenes && self.rays.world(self.frame).is_some()).map(|m| m.out[0]) { own[16 + crate::rays::SLOT] = self.view(out, FORMAT_R16G16B16A16_SFLOAT, 9, 0xfac, 0, 0, 1, false)?.1; }
        }
        // words it loads from fixed places: read here, once, and not by each point over the slow way to the title's memory
        let from = own.len();
        let mut late = false;
        for f in fixed {
            let get = |f: &From| gcn::value(f, user, &|a| self.word(a));
            let (Some(lo), Some(hi)) = (get(&f.base.0), get(&f.base.1)) else { return Err("a load whose place cannot be found".into()) };
            let at = (((hi & f.base.2) as u64) << 32 | lo as u64 & !3).wrapping_add(f.off as u64) & 0xff_ffff_ffff;
            own.resize(from + (f.slot + f.words) as usize, 0);
            if !self.soon(at, &mut own[from + f.slot as usize..from + (f.slot + f.words) as usize]) { late = true; self.due_now(at, 4 * f.words as u64)?; }
        }
        // BB_GIVEN=program: what one program is given, each time that changes
        static GIVEN: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
        let follow = *GIVEN.get_or_init(|| std::env::var("BB_GIVEN").ok().and_then(|v| u64::from_str_radix(&v, 16).ok())) == Some(a);
        if follow || ask.stage != Stage::Compute && stepping() {
            let all: Vec<String> = fixed.iter().filter(|f| f.base.2 == 0xffff || !follow || f.words < 16).map(|f| format!("{:x}:{:?}", f.off / 4, (0..f.words).map(|k| fl(own[from + (f.slot + k) as usize])).collect::<Vec<_>>())).collect();
            let line = format!("{:?} {a:x} is given {}{}", ask.stage, all.join(" "), if late { " (before the card made them)" } else { "" });
            static LAST: Mutex<String> = Mutex::new(String::new());
            let mut last = LAST.lock().unwrap();
            // BB_PEEK="5465ed0 6ac 944": numbers of the title behind a pointer in its first program, beside each such line
            let peek = std::env::var("BB_PEEK").ok().filter(|_| follow).map(|v| { let n: Vec<u64> = v.split_whitespace().filter_map(|x| u64::from_str_radix(x, 16).ok()).collect(); let b = crate::ours::world().linked.modules[0].block.base;
                n.split_first().map_or(vec![], |(p, r)| { let o = unsafe { ((b + p) as *const u64).read_volatile() }; if o < 0x1_0000 { vec![] } else { r.iter().map(|k| { let w = unsafe { ((o + k) as *const u32).read_volatile() }; format!("{k:x}={}/{w:x}", fl(w)) }).collect() } }) });
            let line = format!("{line} {}", peek.unwrap_or_default().join(" "));
            if !follow || *last != line { println!("STEP    picture {}: {line}", crate::video::shown()); *last = line; }
        }
        // the menus' shapes come with a colour and two rows that turn their numbers into places from -1 to 1
        if !points.is_empty() && !late { self.covers = fixed.iter().filter(|f| f.words == 16).any(|f| {
            let m: Vec<f32> = (0..16).map(|k| fl(own[from + (f.slot + k) as usize])).collect();
            points.iter().any(|w| covers(&m[8..], w))
        }); }
        if self.flat && ask.stage != Stage::Compute && menus_told() { println!("MENU    {:?} is given {}", ask.stage, fixed.iter().map(|f| format!("{:x}:{:?}", f.off / 4, (0..f.words.min(24)).map(|k| fl(own[from + (f.slot + k) as usize])).collect::<Vec<_>>())).collect::<Vec<_>>().join(" ")); }
        // When only the program itself wants them, the card copies them to it in its turn, and nobody stops. Not when we look at them as well
        let mut turned: Vec<(u64, u64, u64, u64)> = vec![];
        if late && !lamps && !follow && !stepping() && !matches!(self.codes[&key].known, Known::Moves | Known::Shade | Known::ShadeMixed | Known::Smear | Known::Soften | Known::Fringe) {
            let early = std::cell::Cell::new(true);
            for f in fixed {
                let get = |f: &From| gcn::value(f, user, &|a| { if self.busy(a, 4) { early.set(false); } self.word(a) }).unwrap_or(0);
                let (lo, hi) = (get(&f.base.0), get(&f.base.1));
                let at = (((hi & f.base.2) as u64) << 32 | lo as u64 & !3).wrapping_add(f.off as u64) & 0xff_ffff_ffff;
                let n = 4 * f.words as u64;
                if !self.busy(at, n) || self.told(at, f.words as usize).is_some() { continue; }
                if asks_late() { let who = self.wrote_by.iter().rev().find(|w| w.0 < at + n && at < w.0 + w.1).copied(); println!("LATE? {:?} {a:x} slot {} {n} bytes at {at:x} written by {:?}, {} pictures ago, now writing: {}", ask.stage, f.slot, who.map(|w| (w.0, w.1, w.2)), who.map_or(0, |w| self.frame - w.3), self.pending.has(at, n)); }
                match self.there(at, n) { Some(p) => turned.push((p, 4 * (from + f.slot as usize) as u64, n, at)), None => early.set(false) }
            }
            // what vertex programs take from the table that all share also tells which camera it is
            if let Some(st) = &mut stand { st.moves = true; }
            if early.get() {
                // the copies are done before this line: if it writes them itself, a new one begins here. After that one break there are no more
                let mut own_line = false;
                for t in &turned { own_line |= self.line_writes(t.3, t.2); }
                if own_line || !self.g.open { self.close(); self.g.begin()?; if own_line { self.g.send()?; self.since = 0; count("lines begun anew for settings"); } }
            }
            if early.get() && turned.iter().all(|t| !self.line_writes(t.3, t.2)) { late = false; count("settings the card hands on by itself"); } else { turned.clear(); }
        }
        if late {
            // work before this one writes them. One wait serves the hundreds of draws that use the same settings
            count(if vertex { "waits: for corners' settings the card makes" } else { "waits: for settings the card makes" }); if self.said.insert(format!("late {a:x}")) { println!("NOTE  waits for its settings: {:?} program {a:x}, {:?}, lamps {lamps}", ask.stage, self.codes[&key].known); } self.finish()?;
            for f in fixed {
                let get = |f: &From| gcn::value(f, user, &|a| self.word(a)).unwrap_or(0);
                let at = (((get(&f.base.1) & f.base.2) as u64) << 32 | get(&f.base.0) as u64 & !3).wrapping_add(f.off as u64) & 0xff_ffff_ffff;
                self.words(at, &mut own[from + f.slot as usize..from + (f.slot + f.words) as usize]);
            }
        }
        // what the program takes out of a table at a place known before belongs to the object too: such a table is not among its lists
        if let Some(s) = &mut stand {
            let get = |f: &From| gcn::value(f, user, &|a| self.word(a));
            for f in fixed.iter().filter(|f| f.base.2 == 0xffff) {
                let rows = match &f.base.1 { From::Memory(b, off) => get(&From::Memory(b.clone(), off + 4)), From::User(i) => user.get(*i as usize + 1).copied(), _ => None };
                let (Some(hi), Some(rows)) = (get(&f.base.1), rows) else { s.moves = true; continue };
                if (hi >> 16 & 0x3fff, rows) == EVERYONES { if let Some(lo) = get(&f.base.0) { s.all = (hi as u64 & 0xff) << 32 | lo as u64; } continue; }
                for w in &own[from + f.slot as usize..from + (f.slot + f.words) as usize] { s.own = woven(s.own, *w as u64); }
                s.own = woven(s.own, f.off as u64); s.tables += 1;
            }
        }
        if vertex {
            self.eye = stand.as_ref().filter(|s| s.all != 0).map_or(0, |s| { let mut w = [0u32; 216]; self.soon(s.all & !3, &mut w); w.iter().fold(1, |h, x| woven(h, *x as u64)) });
            self.stand = stand.and_then(|s| s.done());
        }
        let c = self.codes.get_mut(&key).unwrap();
        // two of the title's programs that take sharpness away do nothing when they are given another number: how fast something must be to be
        // smeared, and how far from a point its edge is looked for
        let other = match c.known {
            Known::Smear if !crate::looks::looks().smear => Some((0x2f2, f32::MAX)),
            Known::Soften if crate::looks::looks().upscale > 0 && !softened() => Some((8, 0.0)),
            _ => None
        };
        if let Some((k, v)) = other { for f in fixed.iter().filter(|f| f.base.2 == 0xffff && f.off / 4 == k) { own[from + f.slot as usize..from + (f.slot + f.words) as usize].fill(v.to_bits()); count("programs that take sharpness away, made to do nothing"); } }
        if c.known == Known::Fringe && !crate::looks::looks().fringe {
            let place = crate::looks::FRINGES.map(|o| fixed.iter().find(|f| f.base.2 == 0xffff && f.off / 4 == o && f.words == 16).map(|f| from + f.slot as usize));
            if let Some(red) = place[0] {
                let get = |own: &[u32], p: usize| -> [u32; 16] { own[p..p + 16].try_into().unwrap() };
                for p in place[1..].iter().flatten().copied() { if let Some(m) = crate::looks::together(get(&own, red), get(&own, p)) { own[p..p + 16].copy_from_slice(&m); count("colours kept together"); } }
            }
        }
        let module = if let Some(m) = c.made.get(&ask) { *m } else {
            let id = crate::kept::id(c.sum, &ask);
            let m = if let Some(m) = self.kept.find(id) { count("programs kept from before"); Some(m) } else {
            let _t = took("making programs");
            // an object of the scene may come a little later: a new street brings 40 programs at once, 30 ms on this thread
            let r = if self.can_wait {
                let answer = c.coming.entry(ask.clone()).or_insert_with(|| { let (ins, which, ask) = (c.ins.clone(), c.which.clone(), ask.clone()); crate::ahead::asked(move || shade::make(&ins, &which, &ask)) });
                match self.patience.wait(self.frame, answer) {
                    Ok(r) => { c.coming.remove(&ask); r }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => { self.not_yet = true; self.room = own; return Err("still being translated".into()); }
                    Err(_) => { c.coming.remove(&ask); shade::make(&c.ins, &c.which, &ask) }
                }
            } else { shade::make(&c.ins, &c.which, &ask) };
            count("programs made");
            let m = match r {
                Ok(s) => { if let Ok(f) = std::env::var("BB_LOOK") { let _ = std::fs::write(format!("{f}/{:?}_{a:x}_{}.spv", ask.stage, c.made.len()), s.words.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>()); }
                    for n in s.notes { if self.said.insert(n.clone()) { println!("NOTE  a graphics program: {n}"); } } let m = self.g.program(&s.words)?; if ask.stage == Stage::Pixel { self.sums.insert(m, crate::kept::sum(crate::kept::NEW, s.words.iter().copied())); } self.kept.made(id, m, &s.words); Some(m) }
                Err(e) => { c.made.insert(ask, None); c.hopeless = true; return Err(e); }
            }; m };
            if ask.stage == Stage::Pixel { self.newest = Some((a, ask.clone())); }
            c.made.insert(ask, m); m
        };
        let module = module.ok_or("cannot be translated yet")?;
        let number = c.number;
        let (known, passes) = (c.known, c.passes | if vertex { gives } else { 0 });
        let loaded = |k: usize| own.get(from + k).map_or(0.0, |w| fl(*w));
        if known == Known::Moves && crate::looks::looks().upscale > 0 && pictures.len() == 2 && own.len() >= from + crate::upscale::FROM + crate::upscale::MANY {
            self.up.moved = Some((pictures[0], pictures[1], crate::upscale::back(std::array::from_fn(|k| loaded(crate::upscale::FROM + k))), self.frame));
        }
        if matches!(known, Known::Shade | Known::ShadeMixed) && (self.g.rays || crate::looks::looks().upscale > 0) { let all: Vec<f32> = own[from..].iter().map(|w| fl(*w)).collect(); self.up.eye = crate::rays::Camera::from(&all, if known == Known::Shade { crate::rays::TURN } else { crate::rays::TURN_MIXED }); self.camera = self.up.eye.filter(|_| self.g.rays); if let Some(e) = self.up.eye { crate::hud::sees(e.turn); } if self.up.eye.is_none() && self.said.insert("camera".into()) { println!("NOTE  rays: the camera's numbers are not where they should be: {all:?}"); } }
        if lamps && crate::looks::looks().fog > 0 { for (at, color) in lit { let l = crate::fog::Lamp { place: [loaded(*at), loaded(at + 1), loaded(at + 2)], reach: loaded(at + 3), color: [loaded(*color), loaded(color + 1), loaded(color + 2)], none: 0.0 }; self.lights.add(l); } }
        self.g.begin()?;
        if discs > 0 { for t in &mut turned { t.1 += 64; } own.splice(16..16, (0..16).map(|k| user.get(k).copied().unwrap_or(0))); }
        let bytes = own.len() as u64 * 4;
        let place = self.g.room_near(bytes).ok_or("no room for our own numbers")?;
        for k in close { own[k] = own[k].wrapping_sub(place as u32); }
        unsafe { std::ptr::copy_nonoverlapping(own.as_ptr(), (self.g.near.seen + place) as *mut u32, own.len()) };
        if !turned.is_empty() {
            let c: Vec<BufferCopy> = turned.iter().map(|t| BufferCopy { src_offset: t.0, dst_offset: place + t.1, size: t.2 }).collect();
            self.g.before(&c)?;
        }
        self.room = own;
        self.asked = None;
        Ok((Bound { module, code: number, own: self.g.near.card + place, pictures, known, lamps, passes }, key))
    }

    /// One list or table of a solid object, for what tells it apart (`Stand`).
    fn stands(&self, s: &mut Stand, d: &[u32; 8], size: u64, mirrored: Option<(u64, u64)>, written: bool) {
        let (at, step) = ((d[1] as u64 & 0xff) << 32 | d[0] as u64, d[1] >> 16 & 0x3fff);
        if (step, d[2]) == EVERYONES { s.all = at; }
        if size == 0 || (step, d[2]) == EVERYONES { return; }
        if written { s.moves = true; return; }
        if size <= 4096 {
            if self.busy(at, size) { s.moves = true; return; }
            let mut w = [0u32; 1024]; let w = &mut w[..size.div_ceil(4) as usize];
            self.words(at, w);
            for x in w { s.own = woven(s.own, *x as u64); }
            s.own = woven(s.own, step as u64);
            s.tables += (step == 16) as u32;
            return;
        }
        let Some((p, n)) = mirrored else { s.moves = true; return };
        let sums = (p / BLOCK..=(p + n - 1) / BLOCK).fold(0, |h, b| woven(h, self.blocks.get(b as usize).map_or(0, |b| b.sum)));
        // place, direction and so on of a corner lie side by side: they are one list, whose first place tells which
        match s.lists.iter_mut().find(|l| (l.1, l.2) == (step, d[2]) && l.0.abs_diff(at) < step.max(1) as u64) { Some(l) => l.0 = l.0.min(at), None => s.lists.push((at, step, d[2], sums)) }
    }

    fn sampler(&mut self, d: [u32; 4]) -> Res<u32> {
        if let Some(s) = self.samplers.get(&d) { return Ok(*s); }
        let edge = |v: u32| match v & 7 { 0 => SAMPLER_ADDRESS_MODE_REPEAT, 1 => SAMPLER_ADDRESS_MODE_MIRRORED_REPEAT, 2 => SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE, 3 | 5 | 7 => SAMPLER_ADDRESS_MODE_MIRROR_CLAMP_TO_EDGE, _ => SAMPLER_ADDRESS_MODE_CLAMP_TO_BORDER };
        let (mag, min, mip) = (d[2] >> 20 & 3, d[2] >> 22 & 3, d[2] >> 26 & 3);
        let bias = ((d[2] & 0x3fff) as i32) << 18 >> 18;
        let compare = d[0] >> 12 & 7;
        // many shifted pictures together show more than one: textures are taken as for the size after the upscaling
        let l = crate::looks::looks();
        let finer = if l.upscale > 0 && mip > 0 && compare == 0 { (l.height as f32 / l.upscale as f32).log2() } else { 0.0 };
        let i = SamplerCreateInfo { mag_filter: mag & 1, min_filter: min & 1, mipmap_mode: (mip == 2) as u32, address_mode_u: edge(d[0]), address_mode_v: edge(d[0] >> 3), address_mode_w: edge(d[0] >> 6), mip_lod_bias: bias as f32 / 256.0 + finer,
            anisotropy_enable: (mag >= 2 || min >= 2) as u32, max_anisotropy: (1 << (d[0] >> 9 & 7)) as f32, compare_enable: (compare != 0) as u32, compare_op: compare, min_lod: (d[1] & 0xfff) as f32 / 256.0, max_lod: if mip == 0 { 0.0 } else { (d[1] >> 12 & 0xfff) as f32 / 256.0 },
            border_color: match d[3] >> 30 { 1 => BORDER_COLOR_FLOAT_OPAQUE_BLACK, 2 => BORDER_COLOR_FLOAT_OPAQUE_WHITE, _ => BORDER_COLOR_FLOAT_TRANSPARENT_BLACK }, ..Default::default() };
        let i = SamplerCreateInfo { max_lod: i.max_lod.max(i.min_lod), ..i };
        // surfaces seen at a slant stay sharp; only where the title mixes smoothly and has smaller copies to choose from
        let most = crate::looks::looks().filter as f32;
        let i = if most > i.max_anisotropy.max(1.0) && i.mag_filter == 1 && i.min_filter == 1 && i.max_lod > i.min_lod && compare == 0 { SamplerCreateInfo { anisotropy_enable: 1, max_anisotropy: most, ..i } } else { i };
        let mut s = 0;
        ok(unsafe { (self.g.c.create_sampler)(self.g.device, &i, std::ptr::null(), &mut s) }, "a sampler")?;
        let k = self.g.choose(1, s)?;
        self.samplers.insert(d, k);
        Ok(k)
    }
    /// A picture of nothing, for places where the title has set none.
    fn empty(&mut self) -> Res<u32> {
        let p = match self.find(0, |_| true) { Some(p) => p, None => { let p = self.new_pic(0, 1, 1, 1, 1, 1, FORMAT_R8G8B8A8_UNORM, None, 1, 0, 0)?; self.clear(p, [0.0; 4]); p } };
        self.view(p, FORMAT_R8G8B8A8_UNORM, 9, 0xfac, 0, 0, 1, false).map(|v| v.1)
    }

    // ---- pictures
    #[allow(clippy::too_many_arguments)]
    fn new_pic(&mut self, a: u64, width: u32, height: u32, depth: u32, layers: u32, levels: u32, format: u32, order: Option<Order>, pitch: u32, bytes: u64, big: u8) -> Res<usize> { self.roomy(a, width, height, depth, layers, levels, format, order, pitch, bytes, big, levels) }
    #[allow(clippy::too_many_arguments)]
    fn roomy(&mut self, a: u64, width: u32, height: u32, depth: u32, layers: u32, levels: u32, format: u32, order: Option<Order>, pitch: u32, bytes: u64, big: u8, room: u32) -> Res<usize> {
        let deep = gfx::aspect(format) != IMAGE_ASPECT_COLOR_BIT;
        let usage = IMAGE_USAGE_SAMPLED_BIT | IMAGE_USAGE_TRANSFER_SRC_BIT | IMAGE_USAGE_TRANSFER_DST_BIT | if deep { IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT } else if pressed(format) || format == FORMAT_E5B9G9R9_UFLOAT_PACK32 { 0 } else { IMAGE_USAGE_COLOR_ATTACHMENT_BIT | IMAGE_USAGE_STORAGE_BIT };
        let flags = if deep { 0 } else { IMAGE_CREATE_MUTABLE_FORMAT_BIT | IMAGE_CREATE_EXTENDED_USAGE_BIT };
        let ty = if depth > 1 { IMAGE_TYPE_3D } else { IMAGE_TYPE_2D };
        let i = ImageCreateInfo { flags, image_type: ty, format, extent: { let (width, height) = points(width, height, big); Extent3D { width, height, depth } }, mip_levels: room, array_layers: layers, samples: 1, tiling: IMAGE_TILING_OPTIMAL, usage, ..Default::default() };
        self.close();
        let (image, memory, size) = self.g.image(&i)?;
        count("pictures made");
        if told_rooms() && size >= 2 << 20 { println!("ROOMS + picture {}: {} at {a:x}, {width}x{height}x{depth}, {layers} layers, {room} levels, form {format}, size {big}, {:.1} MB", self.frame, self.pics.len(), size as f64 / 1048576.0); }
        self.by.entry(a).or_default().push(self.pics.len());
        if bytes > 0 { for page in a >> 16..=(a + bytes - 1) >> 16 { self.over.entry(page).or_default().push(self.pics.len()); } }
        self.pics.push(Pic { at: a, bytes, width, height, depth, layers, levels, format, order, pitch, image, room, memory: (memory, size), views: HashMap::default(), drawn: false, stale: true, looked: u64::MAX, sum: 0, fresh: 0, beside: 0, wipe: false, filled: None, targeted: false, used: self.frame, big, calm: 0, few: 0, fine: None, stays: false });
        Ok(self.pics.len() - 1)
    }
    fn clear(&mut self, p: usize, color: [f32; 4]) {
        self.close();
        let r = gfx::whole(IMAGE_ASPECT_COLOR_BIT);
        unsafe { (self.g.c.cmd_clear_color_image)(self.g.commands(), self.pics[p].image, IMAGE_LAYOUT_GENERAL, &ClearColorValue { float32: color }, 1, &r) };
        self.g.barrier();
    }
    /// A view: form, type as the title says it, order of the parts, first level, first layer. Gives the view and its number.
    #[allow(clippy::too_many_arguments)]
    fn view(&mut self, p: usize, form: u32, ty: u32, choice: u32, base: u32, layer: u32, levels: u32, store: bool) -> Res<(u64, u32)> {
        let key = (form, ty | (store as u32) << 8, choice, base, layer, levels);
        if let Some(v) = self.pics[p].views.get(&key) { return Ok(*v); }
        let _t = took("making views");
        let x = &self.pics[p];
        let part = |k: u32| match choice >> (3 * k) & 7 { 0 => COMPONENT_SWIZZLE_ZERO, 1 => COMPONENT_SWIZZLE_ONE, 4 => COMPONENT_SWIZZLE_R, 5 => COMPONENT_SWIZZLE_G, 6 => COMPONENT_SWIZZLE_B, 7 => COMPONENT_SWIZZLE_A, _ => COMPONENT_SWIZZLE_ZERO };
        let deep = gfx::aspect(x.format) != IMAGE_ASPECT_COLOR_BIT;
        let (vt, n) = match ty { 10 => (IMAGE_VIEW_TYPE_3D, 1), 11..=13 => (IMAGE_VIEW_TYPE_2D_ARRAY, x.layers.saturating_sub(layer).max(1)), _ => (IMAGE_VIEW_TYPE_2D, 1) };
        let use_ = ImageViewUsageCreateInfo { usage: if store { IMAGE_USAGE_STORAGE_BIT } else { IMAGE_USAGE_SAMPLED_BIT }, ..Default::default() };
        let i = ImageViewCreateInfo { p_next: at(&use_), image: x.image, view_type: vt, format: if deep { x.format } else if store { plain(form) } else { form }, components: if store { Default::default() } else { ComponentMapping { r: part(0), g: part(1), b: part(2), a: part(3) } },
            subresource_range: ImageSubresourceRange { aspect_mask: if deep { IMAGE_ASPECT_DEPTH_BIT } else { IMAGE_ASPECT_COLOR_BIT }, base_mip_level: base.min(x.levels - 1), level_count: if store { 1 } else { levels.min(x.levels - base.min(x.levels - 1)) }, base_array_layer: layer.min(x.layers - 1), layer_count: n }, ..Default::default() };
        let v = self.g.view(&i)?;
        let k = self.g.choose(if store { 2 } else { 0 }, v)?;
        self.pics[p].views.insert(key, (v, k));
        Ok((v, k))
    }
    /// The picture a description means: one that is on the card already, or a new one.
    fn picture(&mut self, t: &Told, store: bool) -> Res<(usize, u32, u32)> {
        let (form, size, side) = format(t.data, t.number).ok_or_else(|| format!("a picture of form {} with numbers {}", t.data, t.number))?;
        if !self.laid.is_empty() { self.back(t.at, Some(size))?; }
        // on the card already: drawn, or used before
        let near = |a: u32, b: u32| a.abs_diff(b) < 64;
        let hit = self.find(t.at, |p| if gfx::aspect(p.format) != IMAGE_ASPECT_COLOR_BIT { near(p.width, t.width) && !store && t.data != 1 } else { size_of_form(p.format) == size && family(p.format) == family(form) && p.depth == t.depth
            && p.levels >= t.all_levels && p.layers >= t.layers && if p.drawn { near(p.width, t.width) && near(p.height, t.height) } else { p.width == t.width && p.height == t.height && p.pitch == t.pitch } });
        // a target is only known by its room in memory, rounded up to whole tiles. What reads it names the true size, and
        // places in a picture are fractions of that: so it is made anew in that size, with what was drawn
        let hit = if let Some(p) = hit { if self.pics[p].drawn && (self.pics[p].width, self.pics[p].height) != (t.width, t.height) && self.pics[p].pitch == t.pitch { Some(self.cut(p, t.width, t.height)?) } else { Some(p) } } else if store { None } else {
            match self.find(t.at, |p| p.drawn && !p.stale && p.pitch == t.pitch && p.depth == 1 && t.depth == 1 && p.levels == 1 && t.all_levels == 1 && p.layers >= t.layers && t.width <= p.width && t.height <= p.height
                && if gfx::aspect(p.format) != IMAGE_ASPECT_COLOR_BIT { t.data != 1 && size == 4 || size == 2 && p.bytes < p.pitch as u64 * p.height as u64 * 4 } else { size_of_form(p.format) == size && family(p.format) == family(form) }) { Some(p) => Some(self.cut(p, t.width, t.height)?), None => None }
        };
        // the same picture, but it was made with fewer layers or levels: a program that fills one layer names only those up to it
        let small = if hit.is_some() { None } else { self.find(t.at, |p| gfx::aspect(p.format) == IMAGE_ASPECT_COLOR_BIT && size_of_form(p.format) == size && family(p.format) == family(form)
            && p.depth == t.depth && p.width == t.width && p.height == t.height && p.pitch == t.pitch && (p.levels < t.all_levels || p.layers < t.layers)) };
        // a program makes the smaller levels one after the other: there is room for them
        let next = small.filter(|p| { let x = &self.pics[*p]; store && x.drawn && !x.stale && x.layers >= t.layers && t.all_levels <= x.room && t.base >= x.levels });
        if let Some(p) = next { self.lengthen(p, t.all_levels, side, size)?; }
        let hit = match small { Some(p) if next.is_some() => Some(p), Some(p) => Some(self.grow(p, t.layers, t.all_levels, side, size)?), None => hit };
        let p = match hit { Some(p) => p, None => {
            let order = tile::order(t.mode);
            let all = tile::levels(order.unwrap_or(Order::Small { screen: false }), (t.width, t.height, t.pitch.max(t.width)), side, t.all_levels, size, (t.layers, t.depth)).1;
            self.roomy(t.at, t.width, t.height, t.depth, t.layers, t.all_levels, form, order, t.pitch, all, 0, if store { chain(t).max(t.all_levels) } else { t.all_levels })?
        } };

        self.pics[p].used = self.frame;
        if store { if let Err(e) = self.refresh(p) { self.say(&e); } let x = &mut self.pics[p]; x.drawn = true; x.stale = false; x.fresh = self.stretch; x.sum = 0; } else { self.refresh(p)?; }
        if !store && t.ty == 9 && t.base == 0 && pressed(form) { if let Some(q) = self.finer(p)? {
            let form = if srgb(form) { FORMAT_R8G8B8A8_SRGB } else { FORMAT_R8G8B8A8_UNORM };
            let v = self.view(q, form, 9, t.choice, 0, 0, self.pics[q].levels, false)?;
            return Ok((p, v.1, kind_of(t.number)));
        } }
        let v = self.view(p, form, t.ty, t.choice, t.base, t.base_layer, t.levels, store)?;
        Ok((p, v.1, kind_of(t.number)))
    }

    /// The finer picture for one of the title's, if the player has one. It is taken from the disk where it is first needed: an experiment.
    fn finer(&mut self, p: usize) -> Res<Option<usize>> {
        let x = &self.pics[p];
        let (sum, form, was, drawn) = (x.sum, x.format, x.fine, x.drawn);
        // a button in the hints may be drawn by us, in several ways
        let way = crate::icons::way(sum);
        if let Some((s, q)) = was { if s == sum.wrapping_add(way) { return Ok(Some(q)); } self.pics[p].fine = None; self.gone.push((q, self.frame)); }
        if sum == 0 || drawn || way == 0 && !crate::finer::known(sum) { return Ok(None); }
        let Some(f) = crate::icons::fine(sum).or_else(|| crate::finer::read(sum)) else { return Ok(None) };
        self.close(); self.g.begin()?;
        let Some(place) = self.g.room(f.points.len() as u64) else { return Ok(None) }; // another time
        let q = self.new_pic(OURS, f.width, f.height, 1, 1, f.levels, if srgb(form) { FORMAT_R8G8B8A8_SRGB } else { FORMAT_R8G8B8A8_UNORM }, None, f.width, 0, 0)?;
        self.g.begin()?;
        unsafe { std::ptr::copy_nonoverlapping(f.points.as_ptr(), (self.g.own.seen + place) as *mut u8, f.points.len()) };
        self.g.barrier();
        let mut at_ = place;
        for l in 0..f.levels {
            let c = BufferImageCopy { buffer_offset: at_, image_subresource: ImageSubresourceLayers { aspect_mask: IMAGE_ASPECT_COLOR_BIT, mip_level: l, base_array_layer: 0, layer_count: 1 }, image_offset: Default::default(), image_extent: Extent3D { width: (f.width >> l).max(1), height: (f.height >> l).max(1), depth: 1 }, ..Default::default() };
            unsafe { (self.g.c.cmd_copy_buffer_to_image)(self.g.commands(), self.g.own.buffer, self.pics[q].image, IMAGE_LAYOUT_GENERAL, 1, &c) };
            at_ += crate::finer::size(f.width, f.height, l) as u64;
        }
        self.g.barrier();
        count("finer pictures shown");
        self.pics[p].fine = Some((sum.wrapping_add(way), q));
        Ok(Some(q))
    }
    /// More levels for a picture that has room for them. The program at hand writes them, so nothing is taken from memory: that would
    /// mean to wait for the card, which wrote the level before a moment ago, and once for each level of each picture.
    fn lengthen(&mut self, p: usize, levels: u32, side: u32, size: u32) -> Res<()> {
        let x = &self.pics[p];
        let all = tile::levels(x.order.unwrap_or(Order::Small { screen: false }), (x.width, x.height, x.pitch.max(x.width)), side, levels, size, (x.layers, x.depth)).1;
        let (a, was, old, image) = (x.at, x.bytes, x.levels, x.image);
        let pages = |n: u64| if n > 0 { a >> 16..(a + n - 1 >> 16) + 1 } else { 0..0 };
        for page in pages(all) { if !pages(was).contains(&page) { self.over.entry(page).or_default().push(p); } }
        let x = &mut self.pics[p];
        (x.levels, x.bytes) = (levels, all.max(was));
        // where the program writes nothing there is at least nothing left of somebody else
        self.close(); self.g.begin()?;
        let r = ImageSubresourceRange { aspect_mask: IMAGE_ASPECT_COLOR_BIT, base_mip_level: old, level_count: levels - old, base_array_layer: 0, layer_count: !0 };
        unsafe { (self.g.c.cmd_clear_color_image)(self.g.commands(), image, IMAGE_LAYOUT_GENERAL, &ClearColorValue { float32: [0.0; 4] }, 1, &r) };
        self.g.barrier();
        count("levels added in place");
        Ok(())
    }
    /// Makes a drawn picture anew in another size.
    fn cut(&mut self, old: usize, width: u32, height: u32) -> Res<usize> { count("pictures cut to size"); self.anew(old, width, height, self.pics[old].big) }
    /// The same with more points, or with the title's own again.
    fn sized(&mut self, old: usize, big: u8) -> Res<usize> {
        count(match big { 0 => "pictures brought back to the title's points", _ => "pictures given another size" });
        self.whole(old)?;
        let x = &self.pics[old];
        let (targeted, small, size) = (x.targeted, x.big == 0 || big == 0, (x.width, x.height));
        if small { let p = self.anew(old, size.0, size.1, big)?; self.pics[p].targeted = targeted; return Ok(p); }
        // between the size of the scene and that of the menus some go there and back in every picture: both stay
        let p = self.twin(old, big)?;
        self.across(old, p, size)?;
        self.pics[p].targeted = targeted;
        Ok(p)
    }
    /// The same picture in its other size, now found in place of this one; what it holds is not taken along.
    fn twin(&mut self, old: usize, big: u8) -> Res<usize> {
        let x = &self.pics[old];
        let (a, w, h, form, order, pitch, bytes, beside, wipe) = (x.at, x.width, x.height, x.format, x.order, x.pitch, x.bytes, x.beside, x.wipe);
        let kept = self.up.twins.iter().position(|(at, k)| { let y = &self.pics[*k]; *at == a && (y.width, y.height, y.format, y.pitch, y.bytes, y.big) == (w, h, form, pitch, bytes, big) });
        let p = if let Some(k) = kept {
            let p = self.up.twins.swap_remove(k).1;
            self.pics[p].at = a;
            self.by.entry(a).or_default().push(p);
            if bytes > 0 { for page in a >> 16..=(a + bytes - 1) >> 16 { self.over.entry(page).or_default().push(p); } }
            p
        } else { self.new_pic(a, w, h, 1, 1, 1, form, order, pitch, bytes, big)? };
        self.replaced(old);
        self.gone.retain(|g| g.0 != old);
        self.up.twins.push((a, old));
        // so many are never needed at once: old ones go
        if self.up.twins.len() > 24 { let (_, k) = self.up.twins.remove(0); self.gone.push((k, self.frame)); }
        let x = &mut self.pics[p];
        (x.beside, x.wipe, x.sum, x.filled, x.drawn, x.stale, x.targeted) = (beside, wipe, 0, None, true, false, true); x.used = self.frame;
        if beside != 0 && !self.besides.contains(&p) { self.besides.push(p); }
        Ok(p)
    }
    fn anew(&mut self, old: usize, width: u32, height: u32, big: u8) -> Res<usize> {
        self.whole(old)?;
        let x = &self.pics[old];
        let (a, d, layers, levels, form, order, pitch, bytes, was) = (x.at, x.depth, x.layers, x.levels, x.format, x.order, x.pitch, x.bytes, (x.width, x.height));
        let (beside, wipe) = (x.beside, x.wipe);
        let p = self.new_pic(a, width, height, d, layers, levels, form, order, pitch, bytes, big)?;
        self.across(old, p, (was.0.min(width), was.1.min(height)))?;
        self.replaced(old); // as in `grow`
        let x = &mut self.pics[p];
        (x.beside, x.wipe) = (beside, wipe);
        if beside != 0 { self.besides.push(p); }
        Ok(p)
    }
    /// Copies one picture into another of the same form; the second then counts as drawn.
    fn across(&mut self, from: usize, to: usize, size: (u32, u32)) -> Res<()> {
        self.close();
        self.g.begin()?;
        self.g.barrier();
        let (x, y) = (&self.pics[from], &self.pics[to]);
        for n in 0..x.levels.min(y.levels) {
            let part = ImageSubresourceLayers { aspect_mask: gfx::aspect(x.format), mip_level: n, base_array_layer: 0, layer_count: x.layers.min(y.layers) };
            if x.big != y.big { self.stretched(from, to, size); break; }
            let size = points(size.0, size.1, x.big);
            let c = ImageCopy { src_subresource: part, dst_subresource: part, extent: Extent3D { width: (size.0 >> n).max(1), height: (size.1 >> n).max(1), depth: (x.depth >> n).max(1) }, ..Default::default() };
            unsafe { (self.g.c.cmd_copy_image)(self.g.commands(), x.image, IMAGE_LAYOUT_GENERAL, y.image, IMAGE_LAYOUT_GENERAL, 1, &c) };
        }
        self.g.barrier();
        let x = &mut self.pics[to];
        x.drawn = true; x.stale = false; x.wipe = false; x.filled = None; x.fresh = 0;
        Ok(())
    }

    /// Copies a flat picture into one with more or fewer points.
    fn stretched(&self, from: usize, to: usize, size: (u32, u32)) {
        let (x, y) = (&self.pics[from], &self.pics[to]);
        let part = ImageSubresourceLayers { aspect_mask: gfx::aspect(x.format), layer_count: 1, ..Default::default() };
        let all = |big| { let (w, h) = points(size.0, size.1, big); [Offset3D::default(), Offset3D { x: w as i32, y: h as i32, z: 1 }] };
        let b = ImageBlit { src_subresource: part, src_offsets: all(x.big), dst_subresource: part, dst_offsets: all(y.big) };
        // whole numbers and depth cannot be mixed
        let mixes = !matches!(x.format, FORMAT_D32_SFLOAT | FORMAT_D32_SFLOAT_S8_UINT | FORMAT_R8_UINT | FORMAT_R8_SINT | FORMAT_R16_UINT | FORMAT_R16_SINT | FORMAT_R8G8_UINT | FORMAT_R8G8_SINT | FORMAT_R32_UINT | FORMAT_R32_SINT | FORMAT_R16G16_UINT | FORMAT_R16G16_SINT | FORMAT_A2B10G10R10_UINT_PACK32 | FORMAT_R8G8B8A8_UINT | FORMAT_R8G8B8A8_SINT | FORMAT_R32G32_UINT | FORMAT_R32G32_SINT | FORMAT_R16G16B16A16_UINT | FORMAT_R16G16B16A16_SINT | FORMAT_R32G32B32A32_UINT | FORMAT_R32G32B32A32_SINT);
        unsafe { (self.g.c.cmd_blit_image)(self.g.commands(), x.image, IMAGE_LAYOUT_GENERAL, y.image, IMAGE_LAYOUT_GENERAL, 1, &b, if mixes { FILTER_LINEAR } else { FILTER_NEAREST }) };
    }

    /// Makes a picture anew with more layers or levels and takes along what programs have put into the old one.
    fn grow(&mut self, old: usize, layers: u32, levels: u32, side: u32, size: u32) -> Res<usize> {
        let old = if self.pics[old].big > 0 { self.sized(old, 0)? } else { old };
        let x = &self.pics[old];
        let (a, w, h, d, form, order, pitch, was, kept, image) = (x.at, x.width, x.height, x.depth, x.format, x.order, x.pitch, (x.layers, x.levels), x.drawn && !x.stale, x.image);
        let (layers, levels) = (layers.max(was.0), levels.max(was.1));
        let all = tile::levels(order.unwrap_or(Order::Small { screen: false }), (w, h, pitch.max(w)), side, levels, size, (layers, d)).1;
        let p = self.new_pic(a, w, h, d, layers, levels, form, order, pitch, all, 0)?;
        self.replaced(old); // no picture lies there (0 is the empty one), so it is found no more; what already uses it in this stretch of work keeps it
        if kept {
            // what programs wrote is only on the card: first memory for the new parts, then the old picture over it
            if let Err(e) = self.refresh(p) { self.say(&e); }
            self.close();
            self.g.begin()?;
            self.g.barrier();
            for n in 0..was.1 {
                let part = ImageSubresourceLayers { aspect_mask: gfx::aspect(form), mip_level: n, base_array_layer: 0, layer_count: was.0 };
                let c = ImageCopy { src_subresource: part, dst_subresource: part, extent: Extent3D { width: (w >> n).max(1), height: (h >> n).max(1), depth: (d >> n).max(1) }, ..Default::default() };
                unsafe { (self.g.c.cmd_copy_image)(self.g.commands(), image, IMAGE_LAYOUT_GENERAL, self.pics[p].image, IMAGE_LAYOUT_GENERAL, 1, &c) };
            }
            self.g.barrier();
            let x = &mut self.pics[p];
            x.drawn = true; x.stale = false; x.fresh = self.stretch;
        }
        let (beside, wipe, targeted) = { let x = &self.pics[old]; (x.beside, x.wipe, x.targeted) };
        { let x = &mut self.pics[p]; (x.beside, x.wipe, x.targeted) = (beside, wipe, targeted); }
        if beside != 0 { self.besides.push(p); }
        count("pictures grown");
        if growing() { println!("GROWN  picture {}: {w}x{h}x{d} form {form} layers {} to {layers}, levels {} to {levels}, {} KB, {}", self.frame, was.0, was.1, all >> 10, if kept { "copied over" } else { "from memory" }); }
        Ok(p)
    }

    /// What stands at `a` once the copies and fills that wait are done, when nothing else waits to write there.
    fn bring(&self, a: u64, n: u64) -> Option<Vec<u8>> {
        if self.g.behind() && self.pending_old.has(a, n) { return None; }
        let over: Vec<_> = self.brought.iter().filter(|(to, m, _)| *to < a + n && a < to + m).collect();
        if over.is_empty() || !covered(self.pending.each(), &over.iter().map(|o| (o.0, o.1)).collect::<Vec<_>>(), a, n) { return None; }
        let mut out = self.part(a, n)?.to_vec();
        for (to, m, what) in over {
            let (first, end) = (a.max(*to), (a + n).min(to + m));
            let part = &mut out[(first - a) as usize..(end - a) as usize];
            match what {
                Brings::From(from) => { if self.busy(*from, *m) { return None; } part.copy_from_slice(self.part(from + first - to, end - first)?); }
                Brings::Words(w) => pattern(part, first - to, *w),
            }
        }
        Some(out)
    }
    /// Brings what is in memory onto the card when it is newer.
    fn refresh(&mut self, p: usize) -> Res<()> {
        let x = &self.pics[p];
        if x.at == 0 || x.drawn && !x.stale || !x.stale && x.looked == self.frame { return Ok(()); }
        self.whole(p)?; // or what is put together later would cover what is taken from memory now
        let x = &self.pics[p];
        let (a, b) = (x.at, x.at + x.bytes);
        // two words that differ say nothing about a picture whose points are smaller than both together
        if self.pics[p].filled.is_some_and(|w| w[0] != w[1]) && size_of_form(self.pics[p].format) < 8 { self.pics[p].filled = None; }
        let filled = self.pics[p].filled;
        if filled.is_none() && !(self.owed.is_empty() && self.due.is_empty()) { self.settle(a, b - a)?; }
        if stepping() && filled.is_none() { if let Some((q, n)) = self.pending.each().find(|(p, n)| a < p + n && *p < b) { let x = &self.pics[p]; println!("WHY   {a:x}..{b:x} {}x{}x{} levels {} form {} drawn {} stale {} targeted {} written {q:x}+{n:x}", x.width, x.height, x.layers, x.levels, x.format, x.drawn, x.stale, x.targeted); } }
        let mut brought = None;
        if filled.is_none() && b > a && self.busy(a, b - a) {
            brought = self.bring(a, b - a);
            if brought.is_some() { count("pictures read where the card copies them from"); }
        }
        // BB_SURE=1: waits all the same, and compares
        if let (Some(v), true) = (&brought, test_sure()) { self.finish()?; let same = self.part(a, b - a).is_some_and(|m| m == &v[..]); println!("BROUGHT  picture {}: {a:x}, {} bytes, {}", self.frame, b - a, if same { "right" } else { "WRONG" }); }
        if filled.is_none() && b > a && brought.is_none() && self.busy(a, b - a) {
            count("waits: for a picture the card may still be writing");
            if growing() { let x = &self.pics[p]; let now = self.pending.each().find(|(q, n)| a < q + n && *q < b); let old = self.pending_old.each().find(|(q, n)| a < q + n && *q < b);
                println!("WAITS  picture {}: for {a:x}..{b:x}, {}x{}x{} levels {} form {} drawn {} stale {} targeted {}, looked at {}, written now {now:x?}, before {old:x?} by {:?}", self.frame, x.width, x.height, x.layers, x.levels, x.format, x.drawn, x.stale, x.targeted, x.looked, self.wrote_by.iter().rev().find(|w| a < w.0 + w.1 && w.0 < b).map(|w| (w.2, self.frame - w.3))); }
            self.finish()?;
        }
        let x = &self.pics[p];
        let frame = self.frame;
        let value = filled.map(|v| [v[0], v[1], v[0], v[1]].iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>());
        let m: &[u8] = if value.is_some() { &[] } else if let Some(v) = &brought { v } else { match self.part(x.at, x.bytes) { Some(m) => m, None => { let a = x.at; self.pics[p].stale = false; self.pics[p].looked = frame; return Err(format!("a picture at {a:x} whose memory is not there")) } } };
        let few = if value.is_some() { 0 } else { glance(m) };
        // the title draws letters into plain pictures when it needs them: those are looked at in full each time
        let plain_ = x.levels == 1 && !pressed(x.format) && x.bytes <= 8 << 20;
        let calm = value.is_none() && !plain_ && !x.stale && x.sum != 0 && x.few == few && (frame + p as u64) % (1 << x.calm.clamp(2, 5)) != 0;
        let sum = if value.is_some() { 0 } else if calm { x.sum } else { let _t = took("looking for changes"); look(m) };
        let x = &mut self.pics[p];
        x.few = few;
        if !calm { x.calm = if sum == x.sum { x.calm + 1 } else { 0 }; }
        x.looked = frame; x.stale = false; x.filled = None;
        if sum == x.sum && x.sum != 0 { return Ok(()); }
        x.sum = sum;
        let _t = took("pictures to the card"); let started = std::time::Instant::now();
        self.close();
        self.g.begin()?;
        if gfx::aspect(self.pics[p].format) != IMAGE_ASPECT_COLOR_BIT { return Ok(()); }
        let f = self.pics[p].format;
        let as_color = |value: Option<[u32; 2]>| match value {
            Some([0, 0]) if !pressed(f) => Some([0.0; 4]),
            Some([v, _]) if f == FORMAT_R16G16_SFLOAT => Some([from_half(v as u16), from_half((v >> 16) as u16), 0.0, 0.0]),
            Some([v, w]) if f == FORMAT_R16G16B16A16_SFLOAT => Some([from_half(v as u16), from_half((v >> 16) as u16), from_half(w as u16), from_half((w >> 16) as u16)]),
            // four bytes. For an sRGB picture Vulkan wants the value as light, not as it is stored
            Some([v, _]) if matches!(f, FORMAT_R8G8B8A8_UNORM | FORMAT_R8G8B8A8_SRGB | FORMAT_B8G8R8A8_UNORM | FORMAT_B8G8R8A8_SRGB) => {
                let part = |k: u32| { let c = (v >> (8 * k) & 0xff) as f32 / 255.0; if k == 3 || matches!(f, FORMAT_R8G8B8A8_UNORM | FORMAT_B8G8R8A8_UNORM) { c } else if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } };
                Some(if matches!(f, FORMAT_B8G8R8A8_UNORM | FORMAT_B8G8R8A8_SRGB) { [part(2), part(1), part(0), part(3)] } else { [part(0), part(1), part(2), part(3)] })
            }
            _ => None,
        };
        if let Some(c) = as_color(filled) {
            self.clear(p, c); count("pictures cleared");
            if slow_picture(started) { let x = &self.pics[p]; println!("TEX   {:.1} ms: cleared {}x{}x{} form {f} levels {} layers {}", started.elapsed().as_secs_f64() * 1e3, x.width, x.height, x.depth, x.levels, x.layers); }
            self.pics[p].used = self.frame;
            // the title often wipes a surface and only reads it in the next picture: ours is as good as its memory, until that is written again.
            // Without this the wipe had to be written there first, waited for, and read back: 20 ms
            if self.pics[p].targeted { self.pics[p].drawn = true; count("wiped surfaces kept"); }
            return Ok(());
        }
        // the same value everywhere: any order of tiles gives the same
        let first = match &value { Some(v) => &v[..], None => &m[..16.min(m.len())] };
        // (all of it against itself, 16 bytes on: that is one comparison and not one for each piece)
        let one = value.is_some() || m.len() >= 4096 && m[16..] == m[..m.len() - 16];
        // then the card wipes it by itself. Coming into a place, large surfaces nobody drew into yet were copied to it: 5 ms each
        let word = |k: usize| u32::from_le_bytes(first[k..k + 4].try_into().unwrap());
        let wiped = if !one || pressed(f) || first.len() < 16 || first[..8] != first[8..16] { None } else if first.iter().all(|b| *b == 0) { Some([0.0; 4]) }
            else if size_of_form(f) == 8 || word(0) == word(4) { as_color(Some([word(0), word(4)])) } else { None };
        if let Some(c) = wiped {
            self.clear(p, c); count("pictures of one value wiped");
            if slow_picture(started) { println!("TEX   {:.1} ms: wiped, KB {}", started.elapsed().as_secs_f64() * 1e3, m.len() >> 10); }
            return Ok(());
        }
        let x = &self.pics[p];
        let (size, side) = (size_of_form(x.format), if pressed(x.format) { 4 } else { 1 });
        let order = if one { Order::Rows } else { x.order.ok_or("a picture in an order that is not known")? };
        // (known before anything is prepared for it: a hundred such surfaces, which the card fills by itself, cost 30 ms in one picture)
        if matches!(order, Order::Large { .. }) { return Err(format!("a picture at {:x}, {}x{}, whose order of tiles is not written yet ({order:?})", x.at, x.width, x.height)); }
        let (levels, _) = tile::levels(order, (x.width, x.height, if one { x.width } else { x.pitch.max(x.width) }), side, x.levels, size, (x.layers, x.depth));
        let (depth, mut image, width, height, big) = (x.depth, x.image, x.width, x.height, x.big);
        let at_ = x.at;
        // into a picture with more points it goes over one with the title's
        let over = if big > 0 { let q = match self.find(1, |q| (q.width, q.height, q.format) == (width, height, f) && !q.targeted && q.bytes == 0) { Some(q) => q, None => self.new_pic(1, width, height, 1, 1, 1, f, None, width, 0, 0)? }; self.g.begin()?; self.g.barrier(); image = self.pics[q].image; Some(q) } else { None };
        // one piece of memory for all of them: new memory is only given page by page as it is written, which took as long as the work
        let mut table = std::mem::take(&mut self.in_rows);
        let copy = |s: &Self, place: u64, n: u32, k: u32| {
            let c = BufferImageCopy { buffer_offset: place, image_subresource: ImageSubresourceLayers { aspect_mask: IMAGE_ASPECT_COLOR_BIT, mip_level: n, base_array_layer: if depth > 1 { 0 } else { k }, layer_count: 1 }, image_offset: Offset3D { x: 0, y: 0, z: if depth > 1 { k as i32 } else { 0 } }, image_extent: Extent3D { width: (width >> n).max(1), height: (height >> n).max(1), depth: 1 }, ..Default::default() };
            unsafe { (s.g.c.cmd_copy_buffer_to_image)(s.g.commands(), s.g.own.buffer, image, IMAGE_LAYOUT_GENERAL, 1, &c) };
        };
        for (n, l) in levels.iter().enumerate() { for k in 0..l.slices {
            let len = (l.width * l.height * size) as usize;
            if !one && brought.is_none() && len >= crate::crew::FEW && crate::finer::out().is_none() {
                let a = (l.at + l.slice * k as u64) as usize;
                let place = match self.g.room(len as u64) { Some(p) => p, None => return Err("a picture is too large".into()) };
                // SAFETY: the title's memory stays, as does our own, and this room is only for this picture; `Gfx::both` waits for them
                if unsafe { self.g.crew.add(&m[a.min(m.len())..], order, l, size, (self.g.own.seen + place) as *mut u8) }.is_some() { copy(self, place, n as u32, k); continue; }
            }
            if table.len() < len { table.resize(len, 0); }
            let data = &mut table[..len];
            if one { for c in data.chunks_mut(first.len().max(1)) { c.copy_from_slice(&first[..c.len()]); } } else {
                let a = (l.at + l.slice * k as u64) as usize;
                tile::rows_into(&m[a.min(m.len())..], order, l, size, data).ok_or_else(|| format!("a picture at {at_:x}, {width}x{height}, whose order of tiles is not written yet ({order:?})"))? };
            // BB_TEXTURES_OUT: the largest level of each pressed picture, as it lies in the title's memory but in rows
            if n == 0 && k == 0 && depth == 1 && pressed(f) && width.min(height) >= 128 && l.slices == 1 { if let Some(o) = crate::finer::out() {
                let file = o.join(format!("{sum:016x}_{width}x{height}_{f}.raw"));
                if !file.exists() { let _ = std::fs::write(file, &*data); }
            } }
            let place = match self.g.room(data.len() as u64) { Some(p) => p, None => return Err("a picture is too large".into()) };
            unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), (self.g.own.seen + place) as *mut u8, data.len()) };
            copy(self, place, n as u32, k);
        } }
        self.in_rows = table;
        self.g.barrier();
        if slow_picture(started) { println!("TEX   {:.1} ms: {at_:x} {width}x{height}x{depth} form {f} levels {} layers {} KB {} one value {one} targeted {}", started.elapsed().as_secs_f64() * 1e3, levels.len(), levels[0].slices, m.len() >> 10, self.pics[p].targeted); }
        if let Some(q) = over { self.stretched(q, p, (width, height)); self.g.barrier(); count("pictures from memory given more points"); }
        count("pictures taken from memory");
        Ok(())
    }

    // ---- compute work
    /// A program's words as one number, to know it again.
    fn sum(&self, a: u64, words: u64) -> u64 { (0..words).fold(0xcbf2_9ce4_8422_2325u64, |h, k| (h ^ self.word(a + 4 * k) as u64).wrapping_mul(0x100_0000_01b3)) }
    /// A third small program scatters many short pieces of memory (corners of moving things). It names a place of up to 2 GB to
    /// write to; what it really writes stands in its list: for each group first word to, first word from, last word's number.
    fn regions(&self, a: u64, user: &[u32], groups: [u32; 3]) -> Option<Vec<(u64, u64)>> {
        if self.sum(a, 19) != 0xa0ab_731e_a857_a3ac { return None; }
        let place = |d: &[u32]| d[0] as u64 | (d[1] as u64 & 0xff) << 32;
        let (list, to) = (place(&user[8..12]), place(&user[12..16]));
        let mut out: Vec<(u64, u64)> = vec![];
        for g in 0..groups[0].min(user[10]) as u64 {
            let (first, last) = (self.word(list + 12 * g), self.word(list + 12 * g + 8).min(63));
            if first >= user[14] { continue; }
            let (a, n) = (to + 4 * first as u64, 4 * (last as u64 + 1));
            match out.last_mut() { Some(o) if o.0 + o.1 == a => o.1 += n, _ => out.push((a, n)) }
        }
        Some(out)
    }
    /// The card does the same in one go, without a program. False when anything about it is unusual.
    fn scatter(&mut self, a: u64, user: &[u32], groups: [u32; 3]) -> Res<bool> {
        if self.sum(a, 19) != 0xa0ab_731e_a857_a3ac || groups[1] != 1 || groups[2] != 1 { return Ok(false); }
        let place = |d: &[u32]| d[0] as u64 | (d[1] as u64 & 0xff) << 32;
        let (from, list, to) = (place(&user[4..8]), place(&user[8..12]), place(&user[12..16]));
        let plain = |d: &[u32]| d[1] >> 16 & 0x3fff == 4 && d[3] >> 15 & 15 == 4 && d[3] & 7 == 4 && d[1] >> 31 == 0;
        let count_ = groups[0].min(user[10]) as u64;
        if !plain(&user[4..8]) || !plain(&user[12..16]) || user[9] >> 16 & 0x3fff != 12 || count_ == 0 || self.busy(list, 12 * count_) { return Ok(false); }
        let mut parts: Vec<(u64, u64, u64)> = vec![]; // from, to, how much
        for g in 0..count_ {
            let [t, f, last] = std::array::from_fn(|k| self.word(list + 12 * g + 4 * k as u64) as u64);
            if t >= user[14] as u64 { continue; }
            let n = (last.min(63) + 1).min(user[14] as u64 - t);
            if f + n > user[6] as u64 { return Ok(false); }
            match parts.last_mut() { Some(p) if p.0 + p.2 == from + 4 * f && p.1 + p.2 == to + 4 * t => p.2 += 4 * n, _ => parts.push((from + 4 * f, to + 4 * t, 4 * n)) }
        }
        self.carry(&parts)
    }
    /// Copies pieces of the title's memory in the order of the card's work: from, to, how much.
    fn carry(&mut self, parts: &[(u64, u64, u64)]) -> Res<bool> {
        let mut c = Vec::with_capacity(parts.len());
        for (from, to, n) in parts {
            if (from | to | n) & 3 != 0 { return Ok(false); }
            let (Some(f), Some(t)) = (self.there(*from, *n), self.there(*to, *n)) else { return Ok(false) };
            c.push(BufferCopy { src_offset: f, dst_offset: t, size: *n });
        }
        if c.is_empty() { return Ok(true); }
        // no piece may be read that another one writes
        let ends = |k: fn(&BufferCopy) -> u64| (c.iter().map(k).min().unwrap(), c.iter().map(|x| k(x) + x.size).max().unwrap());
        let (f, t) = (ends(|x| x.src_offset), ends(|x| x.dst_offset));
        if f.0 < t.1 && t.0 < f.1 && c.iter().any(|x| c.iter().any(|y| x.src_offset < y.dst_offset + y.size && y.dst_offset < x.src_offset + x.size)) { return Ok(false); }
        if !self.owed.is_empty() { for (from, to, n) in parts { self.fill_now(*from, *n)?; self.fill_now(*to, *n)?; } }
        let mut brings: Vec<(u64, Arc<[u32]>)> = vec![];
        // those that come to the same places again and again are put off, if it is known what they bring (`due_now`)
        let single = parts.len() <= 64 && !racing() && parts.iter().enumerate().all(|(k, x)| parts[..k].iter().all(|y| x.1 + x.2 <= y.1 || y.1 + y.2 <= x.1));
        let mut waits = vec![];
        c.clear();
        for (from, to, n) in parts {
            let mut known = false;
            if *n <= 64 << 10 && *n > 0 { let mut w = vec![0u32; *n as usize / 4]; if self.soon(*from, &mut w) { brings.push((*to, w.into())); known = true; } }
            if known && single && *n <= 16 << 10 && self.usual(*to, *n) { waits.push(brings.last().unwrap().clone()); }
            else { self.due_now(*from, *n)?; self.due_now(*to, *n)?; c.push(BufferCopy { src_offset: self.there(*from, *n).unwrap(), dst_offset: self.there(*to, *n).unwrap(), size: *n }); }
        }
        if !c.is_empty() {
        // The title sends hundreds of small ones in a row. Those that have nothing to do with each other need not wait for each other: the
        // card stops once before the first, and once after the last (`Gfx::owes`)
        let apart = |a: (u64, u64), b: (u64, u64)| a.0 + a.1 <= b.0 || b.0 + b.1 <= a.0;
        let joins = self.g.open && self.g.owes.get() && self.row.len() + c.len() <= 64 && c.iter().all(|x| {
            let (from, to) = ((x.src_offset, x.size), (x.dst_offset, x.size));
            self.row.iter().all(|r| apart(from, (r.dst_offset, r.size)) && apart(to, (r.dst_offset, r.size)) && apart(to, (r.src_offset, r.size)))
                && [from, to].iter().all(|p| self.later.range(p.0.saturating_sub(3)..p.0 + p.1).next().is_none())
        });
        if joins { count("copies that need no stop of their own"); } else {
            let stopped = self.inside.is_some() || !self.later.is_empty() || self.g.owes.get();
            self.close(); self.g.begin()?; if !stopped { self.g.barrier(); }
            self.row.clear();
        }
        unsafe { (self.g.c.cmd_copy_buffer)(self.g.commands(), self.g.title.buffer, self.g.title.buffer, c.len() as u32, c.as_ptr()) };
        self.g.owes.set(true); self.row.extend_from_slice(&c);
        }
        for (to, w) in waits {
            self.g.begin()?;
            if let Some(k) = self.due.iter().position(|d| d.0 == to && d.1.len() == w.len()) { self.due.swap_remove(k); count("copies nobody needed in their place"); } else { self.due_now(to, 4 * w.len() as u64)?; }
            self.due.push((to, w));
        }
        for (_, to, n) in parts {
            self.writes(*to, *n);
            self.signs.forget(*to, *n); self.signs_old.forget(*to, *n);
            self.touched(*to, *n);
        }
        for (to, w) in brings { for page in to >> 12..=(to + 4 * w.len() as u64 - 1) >> 12 { self.told.entry(page).or_default().push((to, w.clone(), self.frame)); } }
        self.brought.extend(parts.iter().filter(|p| p.2 >= 4096).map(|(from, to, n)| (*to, *n, Brings::From(*from))));
        crate::gpu::add("pieces of memory copied by the card", parts.len() as u64);
        Ok(true)
    }
    /// Another small program of the title copies memory word by word. When a picture lies there that was drawn, only the card
    /// has it, so the picture is copied. True when this was such a copy and it is done.
    fn copy(&mut self, a: u64, user: &[u32], groups: [u32; 3]) -> Res<bool> {
        if groups[1] != 1 || groups[2] != 1 || self.sum(a, 12) != 0x80fc_c2ca_35a7_6c37 { return Ok(false); }
        let place = |d: &[u32]| (d[0] as u64 | (d[1] as u64 & 0xff) << 32, (d[1] >> 16 & 0x3fff) as u64 * d[2] as u64);
        let ((from, n), (to, m)) = (place(&user[4..8]), place(&user[8..12]));
        let n = n.min(m).min(groups[0] as u64 * 256);
        if !self.laid.is_empty() { self.back(from, None)?; }
        let Some(p) = self.find(from, |p| p.drawn && !p.stale) else { return Ok(false) };
        // (a copy of the scene is what the glass of lanterns looks through, and that is drawn over the scene next. The lit air waits for it)
        let x = &self.pics[p];
        let (order, bytes, w, h, d, layers, levels, form, pitch, big) = (x.order, x.bytes, x.width, x.height, x.depth, x.layers, x.levels, x.format, x.pitch, x.big);
        if n + n / 8 < bytes { self.say("a part of a drawn picture is copied as memory"); return Ok(false); }
        self.touched(to, n);
        // the copy may have been cut to its true size already
        // a copy moves plain memory: the order of the parts (RGBA or BGRA) may differ. The first one that fits is also the one a later reader finds
        let alike = |f: u32| f == form || gfx::aspect(f) == IMAGE_ASPECT_COLOR_BIT && gfx::aspect(form) == IMAGE_ASPECT_COLOR_BIT && family(f) == family(form) && size_of_form(f) == size_of_form(form);
        let q = match self.find(to, |q| (q.pitch, q.depth, q.layers, q.levels) == (pitch, d, layers, levels) && alike(q.format)) { Some(q) => q, None => self.new_pic(to, w, h, d, layers, levels, form, order, pitch, bytes, big)? };
        let q = if self.pics[q].big != big { self.sized(q, big)? } else { q };
        self.across(p, q, (w.min(self.pics[q].width), h.min(self.pics[q].height)))?;
        // some are only ever copied into, once in each picture: that is use as well, or they would be given back and made again
        for k in [p, q] { self.pics[k].used = self.frame; }
        count("pictures copied");
        Ok(true)
    }
    /// The title clears its pictures with a small program that fills memory with one value. The card has
    /// one command for that, and it is many times as fast. True when this was such a fill and it is done.
    fn fill(&mut self, a: u64, user: &[u32], groups: [u32; 3]) -> Res<bool> {
        let d = &user[4..8];
        if groups[1] != 1 || groups[2] != 1 { return Ok(false); }
        if self.sum(a, 13) == SISTER {
            // its sister: four whole words for each step, one step for each of 64 threads
            let from = user[8] as u64 | (user[9] as u64 & 0xff) << 32;
            let v: [u32; 4] = std::array::from_fn(|k| self.word(from + 4 * k as u64));
            let (to, n) = (d[0] as u64 | (d[1] as u64 & 0xff) << 32, 16 * (groups[0] as u64 * 64).min(d[2] as u64));
            if self.busy(from, 16) || v[..2] != v[2..] || d[1] >> 16 & 0x3fff != 16 || d[3] >> 15 & 15 != 14 || d[3] & 0xfff != 0xfac || n == 0 || to % 4 != 0 { return Ok(false); }
            return self.blank(to, n, [v[0], v[1]]);
        }
        if self.sum(a, 26) != 0x7692_4985_57c1_5fea { return Ok(false); }
        let from = user[8] as u64 | (user[9] as u64 & 0xff) << 32;
        let v: [u32; 4] = std::array::from_fn(|k| self.word(from + 4 * k as u64));
        let mut two = None;
        // the value as one word of memory (or two): nothing at all, or four bytes of which the first three are alike (so their order does not matter)
        let word = if v == [0; 4] { 0 } else if d[3] >> 12 & 0x7f == 10 << 3 && v[0] == v[1] && v[1] == v[2] && d[3] >> 9 & 7 == 7 {
            let byte = |v: u32| (fl(v).clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
            byte(v[3]) << 24 | byte(v[0]) * 0x01_0101
        } else if d[3] >> 12 & 0x7f == 10 << 3 && d[3] & 0xfff == 0xfac { // four bytes in their usual order
            (0..4).fold(0, |w, k| w | ((fl(v[k]).clamp(0.0, 1.0) * 255.0 + 0.5) as u32) << (8 * k))
        } else if d[3] & 63 == 0o54 && d[3] >> 12 & 0x7f == 5 << 3 | 7 { // two half-size floats, x and y in their usual order
            to_half(fl(v[0])) as u32 | (to_half(fl(v[1])) as u32) << 16
        } else if d[3] & 0xfff == 0xfac && d[3] >> 12 & 0x7f == 12 << 3 | 7 { // four half-size floats in their usual order
            two = Some((to_half(fl(v[2])) as u32) | (to_half(fl(v[3])) as u32) << 16);
            to_half(fl(v[0])) as u32 | (to_half(fl(v[1])) as u32) << 16
        } else { return Ok(false) };
        // 64 threads, each fills two steps
        let (to, n) = (d[0] as u64 | (d[1] as u64 & 0xff) << 32, (d[1] >> 16 & 0x3fff) as u64 * (groups[0] as u64 * 128).min(d[2] as u64));
        if n == 0 || to % 4 != 0 || n % if two.is_some() { 8 } else { 4 } != 0 { return Ok(false); }
        self.blank(to, n, [word, two.unwrap_or(word)])
    }
    /// Whether a stretch of the title's memory is full of these two words in turn.
    fn holds(&self, place: u64, n: u64, word: [u32; 2]) -> bool {
        if place % 8 != 0 || n % 8 != 0 { return false; }
        let (m, w) = (unsafe { std::slice::from_raw_parts((self.g.title.seen + place) as *const u64, (n / 8) as usize) }, word[0] as u64 | (word[1] as u64) << 32);
        m.chunks(512).all(|c| c.iter().fold(0, |a, v| a | (v ^ w)) == 0)
    }
    /// One word, or two in turn, written all over a stretch of memory.
    fn blank(&mut self, to: u64, n: u64, word: [u32; 2]) -> Res<bool> {
        let Some(place) = self.there(to, n) else { return Ok(false) };
        // exactly one layer of a picture that is drawn into, such as a side of a surrounding: only that one is cleared, on the card
        let here = self.pics_over(to, n);
        let one = here.iter().copied().find(|k| { let p = &self.pics[*k]; (word == [0, 0] || p.format == FORMAT_R16G16_SFLOAT && word[0] == word[1] || p.format == FORMAT_R16G16B16A16_SFLOAT) && p.targeted && p.drawn && !p.stale && p.layers > 1 && p.levels == 1 && p.depth == 1 && p.at <= to && gfx::aspect(p.format) == IMAGE_ASPECT_COLOR_BIT
            && [8, 64].iter().any(|k| n == (p.pitch as u64 * p.height.next_multiple_of(*k) as u64 * size_of_form(p.format) as u64).next_multiple_of(256)) && (to - p.at) % n == 0 && (to - p.at) / n < p.layers as u64 });
        if stepping() { println!("FILL  {to:x}+{n:x} word {word:x?} one {one:?}: {:?}", self.pics.iter().filter(|p| p.at < to + n && to < p.at + p.bytes).map(|p| (format!("{:x}", p.at), p.width, p.height, p.pitch, p.layers, p.format, p.targeted, p.drawn, p.stale)).collect::<Vec<_>>()); }
        // The title wipes 8 MB in each picture that nobody ever reads, and 192 KB several times: over the bus, 1.5 ms of the cathedral's 17. What
        // still holds just that is not written again. The title's own threads write without telling us, so it is looked at each time; only while
        // the card may still be busy with the fill before, that one counts
        let again = here.is_empty() && self.done.contains(&(to, n, word)) && (self.busy(to, n) || self.holds(place, n, word));
        self.touched(to, n);
        self.owed.retain(|o| o.0 < to || o.0 + o.1 > to + n);
        self.due.retain(|(o, w)| *o < to || o + 4 * w.len() as u64 > to + n);
        self.settle(to, n)?;
        if let Some(k) = one {
            let p = &mut self.pics[k]; (p.drawn, p.stale) = (true, false);
            let r = ImageSubresourceRange { aspect_mask: IMAGE_ASPECT_COLOR_BIT, level_count: 1, base_array_layer: ((to - p.at) / n) as u32, layer_count: 1, ..Default::default() };
            let image = p.image;
            self.close(); self.g.begin()?; self.g.barrier();
            unsafe { (self.g.c.cmd_clear_color_image)(self.g.commands(), image, IMAGE_LAYOUT_GENERAL, &ClearColorValue { float32: [from_half(word[0] as u16), from_half((word[0] >> 16) as u16), from_half(word[1] as u16), from_half((word[1] >> 16) as u16)] }, 1, &r) };
            self.g.barrier();
            self.owed.push((to, n, word)); count("single layers cleared");
            return Ok(true);
        }
        // memory that belongs to a picture on the card is seldom read by anyone: it is only filled when that happens
        if again { self.done.push((to, n, word)); count("fills of what is filled already"); }
        else if here.iter().map(|k| &self.pics[*k]).any(|p| p.targeted && p.at >= to && p.at + p.bytes <= to + n && p.bytes + p.bytes / 4 >= n) { self.owed.push((to, n, word)); count("fills put off"); } else {
            self.close();
            self.g.begin()?;
            self.pour(place, n, word)?;
            self.g.barrier();
            self.writes(to, n);
            self.brought.push((to, n, Brings::Words(word)));
            if n >= 128 << 10 { if self.done.len() >= 16 { self.done.remove(0); } self.done.push((to, n, word)); }
        }
        for k in here {
            let p = &mut self.pics[k];
            // The screen begins grey, and a menu such as the one that makes a hunter lies over all of it. In a wide picture the grey stood at its sides
            let grey = word == [0xff80_8080; 2] && p.format == FORMAT_R8G8B8A8_UNORM && crate::looks::of_screen(p.width, p.height) && crate::looks::shape() > 1.8;
            if to <= p.at && p.at + p.bytes <= to + n { p.filled = Some(if grey { [0xff00_0000; 2] } else { word }); }
        }
        count("fills");
        Ok(true)
    }
    fn compute(&mut self, r: &Regs, groups: [u32; 3], size_at: Option<u64>) -> Res<()> {
        self.next()?;
        let a = (r.sh[0x20c] as u64) << 8 | (r.sh[0x20d] as u64 & 0xff) << 40;
        let r2 = r.sh[0x213];
        let user = &r.sh[0x240..0x250];
        if size_at.is_none() && (self.fill(a & 0xff_ffff_ffff, user, groups)? || self.copy(a & 0xff_ffff_ffff, user, groups)? || self.scatter(a & 0xff_ffff_ffff, user, groups)?) { return Ok(()); }
        let ask = Ask { stage: Stage::Compute, user: r2 >> 1 & 31, groups: r2 >> 7 & 7, locals: r2 >> 11 & 3, size: [r.sh[0x207] & 0xffff, r.sh[0x208] & 0xffff, r.sh[0x209] & 0xffff], discs: 0, rectangle: false, both_ways: false, record: false, inputs: 0, attributes: vec![], targets: [0; 8], depth: false, big: 0, forms: vec![] };
        self.close();
        self.can_wait = false;
        let (b, key) = self.bind(a & 0xff_ffff_ffff, user, ask)?;
        if let Some(q) = self.open().filter(|q| b.pictures.contains(q)) { self.whole(q)?; return self.compute(r, groups, size_at); }
        // one that writes somewhere we cannot tell: all that was put off comes first
        if !self.due.is_empty() { let f = &self.codes[&key].facts; if f.writes.iter().any(|w| f.needs[*w].from.iter().any(|f| gcn::value(f, user, &|a| self.word(a)).is_none())) { self.due_now(0, u64::MAX)?; } }
        // The title's particles stand in two lists: large programs add new ones to the next list, or take each from this list, move it and put it
        // into the next if it lives on. One of them keeps the driver busy for 8 seconds the first time. Left out until then, particles only stand
        // still or come late: what is not taken stays in its list. The small program that sets the lists up always runs, and so does all else.
        let particles = { let c = &self.codes[&key].ins; c.len() > 1000 && c.iter().any(|n| matches!(n.what, gcn::Do::Share(61 | 62))) };
        let k = vec![0, b.module as u32, (b.module >> 32) as u32];
        if !self.pipes.contains_key(&k) {
            self.kept.computed(b.module);
            let (c, device, cache, layout, module) = (self.g.c, self.g.device, self.g.cache, self.g.layout, b.module);
            self.pipes.insert(k.clone(), (if particles { crate::ahead::Pipe::slowly } else { crate::ahead::Pipe::from })(move || {
                let i = ComputePipelineCreateInfo { stage: PipelineShaderStageCreateInfo { stage: SHADER_STAGE_COMPUTE_BIT, module, p_name: c"main".as_ptr() as u64, ..Default::default() }, layout, base_pipeline_index: -1, ..Default::default() };
                let (mut p, began) = (0, std::time::Instant::now());
                ok(unsafe { (c.create_compute_pipelines)(device, cache, 1, &i, std::ptr::null(), &mut p) }, "a compute program")?;
                if began.elapsed().as_millis() > 200 { println!("NOTE  the driver took {} ms for the compute program {:x}", began.elapsed().as_millis(), a & 0xff_ffff_ffff); }
                Ok(p)
            }));
        }
        let one = self.pipes.get_mut(&k).unwrap();
        let pipe = match one.ready()? { Some(p) => p, None if particles => { count("compute left out: its program is still being made"); return Ok(()) } None => { let _t = took("making compute programs"); one.get(false, self.frame, &mut self.patience)?.unwrap() } };
        let (g, push) = (&self.g, [self.g.table.card, self.g.title.card, b.own, 0u64]);
        unsafe {
            (g.c.cmd_bind_pipeline)(g.commands(), PIPELINE_BIND_POINT_COMPUTE, pipe);
            (g.c.cmd_push_constants)(g.commands(), g.layout, SHADER_STAGE_ALL, 0, 32, push.as_ptr() as *const _);
            match size_at { Some(p) => (g.c.cmd_dispatch_indirect)(g.commands(), g.title.buffer, p), None => (g.c.cmd_dispatch)(g.commands(), groups[0], groups[1], groups[2]) }
        }
        self.g.barrier();
        // the memory it writes
        let mut unknown = false;
        let c = &self.codes[&key];
        // (0, everything) when a place is not known before the program runs
        let out: Vec<(u64, u64)> = c.facts.writes.iter().map(|w| { let d: Vec<u32> = c.facts.needs[*w].from.iter().map(|f| gcn::value(f, user, &|a| self.word(a))).collect::<Option<_>>()?; let step = (d[1] >> 16 & 0x3fff) as u64; Some((d[0] as u64 | (d[1] as u64 & 0xff) << 32, d[2] as u64 * step.max(1))) }).collect::<Vec<Option<(u64, u64)>>>().into_iter().map(|x| x.unwrap_or_else(|| { unknown = true; (0, 0) })).filter(|x| x.1 != 0).collect();
        if unknown { self.writes(0, 1 << 40); self.signs.clear(); self.signs_old.clear(); }
        let out = if size_at.is_some() { out } else { self.regions(a & 0xff_ffff_ffff, user, groups).unwrap_or(out) };
        for (a, n) in out {
            if growing() && n >= 1 << 20 { println!("LARGE  picture {}: compute {:x} groups {groups:?} at {size_at:x?} may write {a:x}+{n:x}", self.frame, r.sh[0x20c]); }
            self.writes(a, n);
            self.signs.forget(a, n); self.signs_old.forget(a, n);
            // so large a place is only "somewhere behind this address": nothing that was drawn is given up for that
            if n > 64 << 20 { note("a program that may write more than 64 MB: drawn pictures there are kept as they are"); } else { self.touched(a, n); }
        }
        Ok(())
    }

    // ---- draws
    /// A picture of the screen that is drawn into gets more points, if that is asked for.
    fn enough(&mut self, p: usize) -> Res<usize> { let x = &self.pics[p]; if x.big == 0 && (x.layers, x.levels, x.depth) == (1, 1, 1) && wants_more(x.width, x.height) { self.sized(p, MORE) } else { Ok(p) } }
    /// With upscaling: which size a draw's targets have. The scene has MORE; menus, and what is shown, have MOST. In between ours runs.
    fn level(&mut self, colors: &mut [Option<(usize, u32)>; 8], depth: &mut Option<(usize, bool, u32)>, menu: bool) -> Res<()> {
        let first = colors[0].map(|x| x.0).filter(|p| self.pics[*p].big > 0);
        let shows = first.is_some_and(|p| { let a = self.pics[p].at; crate::video::pictures().iter().flatten().any(|x| x.at == a) });
        let own = |s: &Self| colors.iter().flatten().map(|x| x.0).chain(depth.map(|d| d.0)).all(|p| s.pics[p].big == MOST);
        let want = if menu || shows || self.up.done && own(self) { MOST } else { MORE };
        if want == MOST && !self.up.done && self.up.moved.is_some() {
            if let Some(p) = self.find(self.up.last, |p| p.big == MORE && p.targeted).filter(|p| shows || first == Some(*p)) {
                let q = self.upscale(p)?;
                for x in colors.iter_mut().flatten() { if x.0 == p { x.0 = q; } }
            }
        }
        for x in colors.iter_mut().flatten() { if ![0, want].contains(&self.pics[x.0].big) { x.0 = self.sized(x.0, want)?; } }
        if let Some(d) = depth { if ![0, want].contains(&self.pics[d.0].big) { d.0 = self.sized(d.0, want)?; } }
        if want == MORE { if let Some(x) = colors[0] { let y = &self.pics[x.0]; if y.big == MORE && (y.width, y.height) == (1920, 1080) && plain(y.format) == FORMAT_R8G8B8A8_UNORM { self.up.last = y.at; } } }
        // the title may draw into what it shows more than once; only the first of them ends a picture
        if shows { if self.up.done { (self.up.steady, self.up.ended) = (true, self.frame); self.up.n = self.up.n.wrapping_add(1); } else if self.up.ended + 1 < self.frame { self.up.steady = false; } self.up.done = false; self.up.moved = None; }
        Ok(())
    }
    /// Runs our upscaling on a finished picture of the scene; gives the larger one that now stands in its place.
    fn upscale(&mut self, p: usize) -> Res<usize> {
        let (depth, moved, rough, frame) = self.up.moved.take().unwrap();
        // the title's own numbers are rounded: a camera that stands still seems to move by most of a point. The cameras themselves are exact
        let eye = self.up.eye.take();
        let exact = eye.zip(std::mem::replace(&mut self.up.eye_before, eye)).map(|(now, old)| crate::upscale::between(rough, &now, &old)).filter(|t| crate::upscale::alike(t, &rough));
        count(if exact.is_some() { "upscaling: movement from the cameras" } else { "upscaling: movement from the title's rounded numbers" });
        let title = exact.unwrap_or(rough);
        self.up.done = true;
        if std::env::var_os("BB_FLOW").is_some() { self.up.title = title.to_vec(); }
        let q = self.twin(p, MOST)?;
        let [w, h] = crate::looks::screen(MOST);
        let mut fresh = !self.up.steady || frame + 1 < self.frame;
        if self.up.kept.is_none() {
            let mut two = [0; 2];
            let mut far = [0; 2];
            for (k, form) in two.iter_mut().map(|k| (k, FORMAT_R16G16B16A16_SFLOAT)).chain(far.iter_mut().map(|k| (k, FORMAT_R32_SFLOAT))) { *k = self.new_pic(OURS, w, h, 1, 1, 1, form, None, w, 0, 0)?; self.g.begin()?; self.clear(*k, [0.0; 4]); }
            let module = self.g.program(&crate::upscale::program(crate::looks::looks().frames > 30))?;
            let i = ComputePipelineCreateInfo { stage: PipelineShaderStageCreateInfo { stage: SHADER_STAGE_COMPUTE_BIT, module, p_name: c"main".as_ptr() as u64, ..Default::default() }, layout: self.g.layout, base_pipeline_index: -1, ..Default::default() };
            let mut pipe = 0;
            ok(unsafe { (self.g.c.create_compute_pipelines)(self.g.device, self.g.cache, 1, &i, std::ptr::null(), &mut pipe) }, "the upscaling")?;
            self.up.kept = Some((two, pipe, far));
            fresh = true;
        }
        let ([old, new], pipe, [far_old, far_new]) = self.up.kept.unwrap();
        self.up.kept = Some(([new, old], pipe, [far_new, far_old]));
        let look = |s: &mut Self, p: usize, store: bool| { let f = plain(s.pics[p].format); s.view(p, f, 9, 0xfac, 0, 0, 1, store).map(|v| v.1) };
        let whole = |v: [u32; 2]| v.map(|x| x as f32);
        // mixed between points, nothing beyond the edge
        let sampler = self.sampler([0o222, 0, 1 << 20 | 1 << 22, 0])?;
        let (mut out, mut flow) = (q, 0);
        if crate::looks::looks().frames > 30 || crate::hud::wanted() { let jumped = crate::between::jumped(&title); if jumped { count("between: the camera jumped"); } (out, flow) = self.layer(q, !fresh && !jumped && self.ease() & 8 == 0)?; }
        let given = crate::upscale::Given { color: look(self, p, false)?, depth: look(self, depth, false)?, moved: look(self, moved, false)?, before: look(self, old, false)?, keep: look(self, new, true)?, out: look(self, out, true)?, flow: if flow > 0 { look(self, flow, true)? } else { 0 }, far_before: look(self, far_old, false)?, far_now: look(self, far_new, true)?, sampler,
            fresh: fresh as u32 as f32, shift: if self.up.steady { crate::upscale::shift(self.up.n) } else { [0.0; 2] }, from: whole(crate::looks::screen(MORE)), to: whole([w, h]), title };
        self.close();
        self.next()?;
        self.g.begin()?;
        let n = std::mem::size_of_val(&given) as u64;
        if CARD_ON.load(Ordering::Relaxed) { self.g.mark(|| "our upscaling".into()); }
        let place = self.g.room_near(n).ok_or("no room for our own numbers")?;
        unsafe {
            std::ptr::copy_nonoverlapping(&given as *const _ as *const u8, (self.g.near.seen + place) as *mut u8, n as usize);
            self.g.barrier();
            let g = &self.g;
            let push = [g.near.card + place, 0u64, 0, 0];
            (g.c.cmd_bind_pipeline)(g.commands(), PIPELINE_BIND_POINT_COMPUTE, pipe);
            (g.c.cmd_push_constants)(g.commands(), g.layout, SHADER_STAGE_ALL, 0, 32, push.as_ptr() as *const _);
            (g.c.cmd_dispatch)(g.commands(), w.div_ceil(8), h.div_ceil(8), 1);
        }
        self.g.barrier();
        count("pictures upscaled");
        self.gather(&[("color", p), ("depth", depth), ("moved", moved), ("kept", new), ("out", out)], &given, &rough)?;
        Ok(q)
    }
    /// BB_GATHER="MOMENT": all that the upscaling was given and made of it, as plain bytes, to try others on it without the title.
    /// Moments as in BB_SHOTS. What it made (`kept`, `out`) is large and saved for every eighth picture only.
    fn gather(&mut self, all: &[(&str, usize)], given: &crate::upscale::Given, rough: &[f32]) -> Res<()> {
        let Some(name_) = self.gathers() else { return Ok(()) };
        let numbers: Vec<u8> = [given.fresh].into_iter().chain(given.shift).chain(given.from).chain(given.to).chain(given.title).chain(rough.iter().copied()).chain(self.up.eye_before.iter().flat_map(|c| c.open.into_iter().chain(c.place).chain(c.turn.into_iter().flatten()))).flat_map(|v| v.to_le_bytes()).collect();
        let _ = std::fs::write(format!("{name_}-given.raw"), numbers);
        for (name, p) in all {
            if ["kept", "out"].contains(name) && self.up.n % 8 != 0 { continue; }
            self.save(*p, &format!("{name_}-{name}.raw"))?;
        }
        Ok(())
    }
    /// How the files of BB_GATHER begin for the picture being drawn, if it is one of those.
    fn gathers(&self) -> Option<String> {
        static WHEN: std::sync::OnceLock<Vec<Press>> = std::sync::OnceLock::new();
        let when = WHEN.get_or_init(|| std::env::var("BB_GATHER").unwrap_or_default().split_whitespace().filter_map(moment).collect());
        if when.is_empty() || !when.iter().any(|t| due_at(t, crate::video::shown())) { return None; }
        let folder = format!("{}/gather", self.shot.as_ref()?.0);
        let _ = std::fs::create_dir_all(&folder);
        Some(format!("{folder}/{:05}", self.up.n))
    }
    /// Readies the layer for a new scene that will stand in `q`: gives the pictures the upscaling writes, scene and motion.
    fn layer(&mut self, q: usize, good: bool) -> Res<(usize, usize)> {
        let (w, h) = { let x = &self.pics[q]; (x.width, x.height) };
        if self.open().is_some_and(|o| o != q) { self.lay(false)?; } // nobody asked for the last one yet
        let new = !self.up.layer.as_ref().is_some_and(|l| (self.pics[l.pic].width, self.pics[l.pic].height) == (w, h));
        // without pictures in between only the scene, the layer and its tint are needed
        let ours = crate::looks::looks().frames > 30;
        if new {
            let mut pic = |f: u32| self.new_pic(OURS, w, h, 1, 1, 1, f, None, w, 0, MOST);
            let (a, tint, scene) = (pic(LAYER)?, pic(TINT)?, pic(FORMAT_R8G8B8A8_UNORM)?);
            let (calm, scenes, flows) = if ours { (pic(FORMAT_R16G16B16A16_SFLOAT)?, [scene, pic(FORMAT_R8G8B8A8_UNORM)?], [pic(FORMAT_R16G16B16A16_SFLOAT)?, pic(FORMAT_R16G16B16A16_SFLOAT)?]) } else { (0, [scene; 2], [0; 2]) };
            let mut pic = |f: u32| self.new_pic(OURS, w.div_ceil(crate::between::FIELD), h.div_ceil(crate::between::FIELD), 1, 1, 1, f, None, w.div_ceil(crate::between::FIELD), 0, MOST);
            let map = if ours { [pic(FORMAT_R16G16B16A16_SFLOAT)?, pic(FORMAT_R16G16B16A16_SFLOAT)?] } else { [0; 2] };
            let over = crate::rays::pipe(&self.g, &crate::between::over())?;
            let maps = if ours { [crate::rays::pipe(&self.g, &crate::between::fields())?, crate::rays::pipe(&self.g, &crate::between::around())?] } else { [0; 2] };
            let (halfway, steady) = if ours { (crate::rays::pipe(&self.g, &crate::between::halfway())?, crate::rays::pipe(&self.g, &crate::between::steady())?) } else { (0, 0) };
            if let Some(l) = self.up.layer.take() { let mut all: Vec<usize> = [l.pic, l.tint, l.calm].into_iter().chain(l.scenes).chain(l.flows).chain(l.map).filter(|k| *k > 0).collect(); all.sort(); all.dedup(); for k in all { self.gone.push((k, self.frame)); } }
            self.up.layer = Some(Layer { turned: None, open: None, pic: a, tint, scenes, flows, calm, map, maps, good: false, over, halfway, steady, hud: crate::hud::given((w, h)), told: false });
            println!("      the layer for menus is ready{}", if ours { ", with pictures in between" } else { "" });
        }
        let l = self.up.layer.as_mut().unwrap();
        l.scenes.swap(0, 1); l.flows.swap(0, 1);
        (l.open, l.good, l.turned, l.told) = (Some(q), good && !new && ours, None, false);
        let (a, tint, out) = (l.pic, l.tint, (l.scenes[1], l.flows[1]));
        self.g.begin()?;
        self.clear(a, [0.0, 0.0, 0.0, 1.0]);
        self.clear(tint, [1.0; 4]);
        Ok(out)
    }
    /// The picture whose scene and menus still lie apart.
    fn open(&self) -> Option<usize> { self.up.layer.as_ref().and_then(|l| l.open) }
    /// Somebody is about to use this picture: scene and menus are put together first, if they still lie apart.
    fn whole(&mut self, p: usize) -> Res<()> { if self.open() == Some(p) { self.lay(false)?; } Ok(()) }
    /// Puts the menus over the newest scene, or (`between`) over the one halfway to it, which leaves both apart as they are.
    fn lay(&mut self, between: bool) -> Res<()> {
        let l = self.up.layer.as_mut().unwrap();
        let Some(q) = l.open else { return Ok(()) };
        let (pic, tint, scenes, flows, calm, steady, pipe) = (l.pic, l.tint, l.scenes, l.flows, l.calm, l.steady, if between { l.halfway } else { l.over });
        let (map, maps) = (l.map, l.maps);
        // once a picture, so that ours in between has the same
        if !l.told { l.hud = crate::hud::given((crate::looks::screen(MOST)[0], crate::looks::screen(MOST)[1])); }
        l.told = between;
        let mut hud = if between { l.hud.halfway() } else { l.hud };
        hud.compass.swapped = (l.turned == Some(true)) as u32 as f32;
        // the layer holds what the menus' programs gave; the picture may keep red and blue the other way round
        let parts = if l.turned == Some(true) { 0xf2e } else { 0xfac };
        self.close();
        self.g.begin()?;
        let [w, h] = crate::looks::screen(MOST);
        let (now, layer, tint, out) = (self.look(scenes[1], false)?, self.view(pic, LAYER, 9, parts, 0, 0, 1, false)?.1, self.view(tint, TINT, 9, parts, 0, 0, 1, false)?.1, self.look(q, true)?);
        if CARD_ON.load(Ordering::Relaxed) { self.g.mark(|| if between { "between: the scene halfway".into() } else { "between: menus over the scene".into() }); }
        if between {
            let sampler = self.sampler([0o222, 0, 1 << 20 | 1 << 22, 0])?;
            let few = (w.div_ceil(crate::between::FIELD), h.div_ceil(crate::between::FIELD));
            let given = crate::between::Fields { flow: self.look(flows[1], false)?, out: self.look(map[0], true)?, size: [w as f32, h as f32] };
            crate::rays::run(&mut self.g, maps[0], &given, few)?;
            let given = crate::between::Around { fields: self.look(map[0], false)?, out: self.look(map[1], true)?, flow: self.look(flows[1], false)?, flow_before: self.look(flows[0], false)?, size: [w as f32, h as f32], many: [few.0 as f32, few.1 as f32], sampler };
            crate::rays::run(&mut self.g, maps[1], &given, few)?;
            let around = self.look(map[1], false)?;
            if CARD_ON.load(Ordering::Relaxed) { self.g.mark(|| "between: which way each goes".into()); }
            let given = crate::between::Steady { flow: self.look(flows[1], false)?, out: self.look(calm, true)?, size: [w as f32, h as f32], around };
            crate::rays::run(&mut self.g, steady, &given, (w, h))?;
            if CARD_ON.load(Ordering::Relaxed) { self.g.mark(|| "between: the scene halfway".into()); }
            let given = crate::between::Halfway { now, layer, out, before: self.look(scenes[0], false)?, flow: self.look(calm, false)?, flow_before: self.look(flows[0], false)?, sampler, size: [w as f32, h as f32], tint, around, hud };
            crate::rays::run(&mut self.g, pipe, &given, (w, h))?;
        } else {
            crate::rays::run(&mut self.g, pipe, &crate::between::Over { now, layer, out, tint, hud }, (w, h))?;
            self.up.layer.as_mut().unwrap().open = None;
        }
        Ok(())
    }
    /// The title's last draw just made our picture where its own will be: ours is taken aside.
    fn aside(&mut self, t: usize) -> Res<()> {
        let x = &self.pics[t];
        let (a, w, h, form, big) = (x.at, x.width, x.height, x.format, x.big);
        let kept = self.up.between.iter().position(|b| b.at == a).map(|k| self.up.between.swap_remove(k).pic);
        let p = match kept { Some(p) if { let y = &self.pics[p]; (y.width, y.height, y.format, y.big) == (w, h, form, big) } => p,
            old => { if let Some(p) = old { self.gone.push((p, self.frame)); } self.new_pic(OURS, w, h, 1, 1, 1, form, None, w, 0, big)? } };
        self.close();
        self.g.begin()?;
        self.g.barrier();
        let part = ImageSubresourceLayers { aspect_mask: IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() };
        let (width, height) = points(w, h, big);
        let c = ImageCopy { src_subresource: part, dst_subresource: part, extent: Extent3D { width, height, depth: 1 }, ..Default::default() };
        unsafe { (self.g.c.cmd_copy_image)(self.g.commands(), self.pics[t].image, IMAGE_LAYOUT_GENERAL, self.pics[p].image, IMAGE_LAYOUT_GENERAL, 1, &c) };
        self.g.barrier();
        self.up.between.push(Ours { at: a, pic: p, waits: true, given: false });
        count("pictures in between made");
        Ok(())
    }
    /// The picture for a colour target.
    fn target(&mut self, r: &Regs, k: usize) -> Res<(usize, u32, u32, u32)> {
        let c = &r.context[0x318 + 15 * k..0x327 + 15 * k];
        let info = c[4];
        let (data, number, swap) = (info >> 2 & 31, info >> 8 & 7, info >> 11 & 3);
        // numbers of kind 6 are sRGB here
        let number = if number == 6 { 9 } else { number };
        let (mut form, size, _) = format(data, number).ok_or_else(|| format!("a target of form {data} with numbers {number}"))?;
        form = match (form, swap) { (_, 0) => form, (FORMAT_R8G8B8A8_UNORM, 1) => FORMAT_B8G8R8A8_UNORM, (FORMAT_R8G8B8A8_SRGB, 1) => FORMAT_B8G8R8A8_SRGB, (FORMAT_A2B10G10R10_UNORM_PACK32, 1) => FORMAT_A2R10G10B10_UNORM_PACK32, (f, _) => { if self.said.insert(format!("swap {f} {swap}")) { println!("NOTE  picture: a target whose parts stand in another order ({f}, {swap}) is drawn without it"); } form } };
        // a picture may have several layers, for example the six sides of a surrounding: one of them is drawn into
        let layer = c[3] & 0x7ff;
        if c[3] >> 13 & 0x7ff != layer { return Err("a target that is several layers at once".into()); }
        let a = (c[0] as u64) << 8 & 0xff_ffff_ffff;
        let width = ((c[1] & 0x7ff) + 1) * 8;
        let rows = ((c[2] & 0x3f_ffff) + 1) * 64 / width;
        let used = r.context[0x110..0x114].iter().map(|v| fl(*v)).collect::<Vec<_>>();
        let high = (used[2].abs() * 2.0) as u32;
        let height = if high < rows && rows - high < 64 && high > 0 { high } else { rows };
        let fits = |h: u32| h <= rows && rows - h <= 128;
        if !self.laid.is_empty() { self.back(a, Some(size))?; }
        let p = match self.find(a, |p| size_of_form(p.format) == size && p.pitch == width && p.width <= width && fits(p.height) && p.depth == 1) { Some(p) => p, None => {
            let order = tile::order(c[5] & 31);
            self.new_pic(a, width, height, 1, 1, 1, form, order, width, width as u64 * rows as u64 * size as u64, wants_more(width, height) as u8)?
        } };
        let p = self.enough(p)?;
        if self.pics[p].stale || !self.pics[p].drawn { if let Err(e) = self.refresh(p) { self.say(&e); } }
        let p = if layer < self.pics[p].layers { p } else { self.grow(p, (layer + 1).next_multiple_of(6), 1, 1, size)? };
        let x = &mut self.pics[p];
        // the sum is that of memory it no longer shows: when the title fills that memory with the same again, it must be taken again
        x.drawn = true; x.stale = false; x.targeted = true; x.sum = 0; x.used = self.frame;
        Ok((p, form, kind_of(number), layer))
    }
    fn deep(&mut self, r: &Regs) -> Res<Option<(usize, bool, u32)>> {
        let (z, s) = (r.context[0x10], r.context[0x11]);
        if z & 3 == 0 && s & 1 == 0 { return Ok(None); }
        let layer = r.context[2] & 0x7ff;
        let a = (if z & 3 != 0 { r.context[0x12] } else { r.context[0x13] } as u64) << 8 & 0xff_ffff_ffff;
        let width = ((r.context[0x16] & 0x7ff) + 1) * 8;
        let rows = ((r.context[0x17] & 0x3f_ffff) + 1) * 64 / width;
        let high = (fl(r.context[0x111]).abs().max(fl(r.context[0x112]).abs()) * 2.0) as u32;
        let height = if high < rows && rows - high < 64 && high > 0 { high } else { rows };
        let fits = |h: u32| h <= rows && rows - h <= 128;
        let p = match self.find(a, |p| p.pitch == width && p.width <= width && fits(p.height) && if s & 1 == 0 { gfx::aspect(p.format) != IMAGE_ASPECT_COLOR_BIT } else { p.format == FORMAT_D32_SFLOAT_S8_UINT }) { Some(p) => p, None => {
            // marks beside the depth double what it takes on the card: only where the title has them (its shadows, 4096 by 4096, do not)
            let form = if s & 1 == 0 { FORMAT_D32_SFLOAT } else { FORMAT_D32_SFLOAT_S8_UINT };
            if s & 1 != 0 && self.find(a, |p| p.pitch == width && p.format == FORMAT_D32_SFLOAT && !p.stale).is_some() { count("depth drawn without marks and then used with them: begun anew"); }
            let p = self.new_pic(a, width, height, 1, 1, 1, form, None, width, width as u64 * rows as u64 * if z & 3 == 1 { 2 } else { 4 }, wants_more(width, height) as u8)?;
            self.pics[p].stale = false; self.pics[p].wipe = true; p
        } };
        let p = self.enough(p)?;
        let p = if layer < self.pics[p].layers { p } else { self.grow(p, (layer + 1).next_multiple_of(6), 1, 1, if z & 3 == 1 { 2 } else { 4 })? };
        { let x = &mut self.pics[p]; x.drawn = true; x.stale = false; x.used = self.frame; }
        // bit 29: the small memory beside the depth is in use
        if !self.besides.contains(&p) { self.besides.push(p); }
        self.pics[p].beside = if z >> 29 & 1 == 1 { (r.context[5] as u64) << 8 & 0xff_ffff_ffff } else { 0 };
        // or the title draws once over all of it with "clear" switched on
        if r.context[0] & 1 == 1 || self.pics[p].wipe {
            if stepping() { println!("STEP  depth {a:x} cleared to {}: control {:x}, filled {}", fl(r.context[0xb]), r.context[0], self.pics[p].wipe); }
            self.pics[p].wipe = false;
            self.close(); self.g.begin()?;
            let v = ClearDepthStencilValue { depth: fl(r.context[0xb]).clamp(0.0, 1.0), stencil: r.context[0xa] & 255 };
            let parts = gfx::aspect(self.pics[p].format);
            let a = if r.context[0] & 1 == 1 && self.pics[p].layers > 1 { ImageSubresourceRange { aspect_mask: parts, level_count: 1, base_array_layer: layer, layer_count: 1, ..Default::default() } } else { gfx::whole(parts) };
            unsafe { (self.g.c.cmd_clear_depth_stencil_image)(self.g.commands(), self.pics[p].image, IMAGE_LAYOUT_GENERAL, &v, 1, &a) };
            self.g.barrier();
        }
        Ok(Some((p, s & 1 != 0, layer)))
    }

    fn draw(&mut self, r: &Regs, count_: u32, first: u32, indexed: bool) -> Res<()> {
        let c = &r.context;
        if c[0x2d5] & 0x7f != 0 && stepping() {
            // surfaces divided finely: which programs, and what they are given
            println!("STEP    finely divided: stages {:x}, {count_} from {first}, by list {indexed}, copies {}, config {:x}, factors {:x}, instance base {:x}, targets {:x}", c[0x2d5], r.user[0x24d], c[0x2d6], c[0x2db], c[0x102], c[0x8e]);
            for (name, at) in [("Hull0", 0x148), ("Hull", 0x108), ("Before", 0xc8), ("Geometry", 0x88), ("Domain", 0x48), ("Point", 8)] {
                let a = ((r.sh[at] as u64) << 8 | (r.sh[at + 1] as u64 & 0xff) << 40) & 0xff_ffff_ffff;
                println!("STEP      {name} {a:x}, {:x} {:x}, given {:x?}", r.sh[at + 2], r.sh[at + 3], &r.sh[at + 4..at + 20]);
                if let Ok(f) = std::env::var("BB_LOOK") { let _ = std::fs::create_dir_all(&f); let _ = std::fs::write(format!("{f}/{name}_{a:x}.bin"), (0..6000).flat_map(|k| self.word(a + 4 * k).to_le_bytes()).collect::<Vec<u8>>()); }
            }
        }
        // soft discs: 4 for the kind of division it knows, one point each (`shade::disc`)
        // and points that a third program makes strips of (`shade::strip`): from points, into strips, up to 64 corners
        let kind = if c[0x2d5] & 0x7f == 0x45 && r.user[0x242] == 9 && c[0x2d6] >> 8 & 63 == 1 && c[0x2db] & 0x1f == 2 { 1 }
            else { points_as_strips(r) };
        let discs = kind > 0;
        let place = |k: usize| ((r.sh[k] as u64) << 8 | (r.sh[k + 1] as u64 & 0xff) << 40) & 0xff_ffff_ffff;
        (self.first, self.third) = match kind { 0 => (0, 0), 1 => (place(0x148), 0), _ => (place(0xc8), place(0x48)) };
        if c[0x2d5] & 0x7f != 0 && !discs { count("draws left out: a program for corners of an unknown kind"); return Err(format!("draws with more kinds of programs than two: {:x}, kind {}, makes shapes of kind {:x} with up to {} corners", c[0x2d5], r.user[0x242], c[0x29b], c[0x2ce])); }
        let mode = c[0x202] >> 4 & 7;
        if mode > 1 { return Ok(()); } // only tidies what the console keeps beside its pictures
        self.next()?;
        // of several programs the last but one that calculates: it has the settings of the scene
        let main = if kind > 1 { 0x88 } else { 0x48 };
        let va = (r.sh[main] as u64) << 8 | (r.sh[main + 1] as u64 & 0xff) << 40;
        let pa = (r.sh[8] as u64) << 8 | (r.sh[9] as u64 & 0xff) << 40;
        let mask = if mode == 1 && pa != 0 { c[0x8e] & c[0x8f] } else { 0 };
        let (dc, prim) = (c[0x200], if discs { 4 } else { r.user[0x242] });
        let has_depth = dc & 0x3 != 0 || dc & 1 != 0;
        if mask == 0 && !has_depth { return Ok(()); }
        let rectangle = prim == 0x11;
        if rectangle && (indexed || count_ != 3 || r.user[0x102].max(c[0x102]) != 0) { return Err("rectangles that are numbered or more than one".into()); }
        if c[0x206] != 0 && c[0x206] & 1 == 0 { return Err("corners that are given in points of the target".into()); }

        // targets first: a program may read what was drawn before
        let (mut colors, mut targets, mut layers) = ([None; 8], [0u8; 8], [0u32; 8]);
        for k in 0..8 { if mask >> (4 * k) & 15 != 0 && c[0x31c + 15 * k] >> 2 & 31 != 0 { let (p, f, n, l) = self.target(r, k)?; colors[k] = Some((p, f)); layers[k] = l; targets[k] = 1 + n as u8; } }
        let mut depth = if has_depth { self.deep(r)? } else { None };
        self.flat = (fl(c[0x113]), fl(c[0x114])) == (0.5, 0.5);
        (self.covers, self.bare) = (false, false);
        if self.flat && menus_told() { println!("MENU  picture {}: {count_} from {first} by list {indexed}, pixel {:x} vertex {:x} blend {:x} view {:?}", crate::video::shown(), r.sh[8], r.sh[main], c[0x1e0], (0x10f..0x115).map(|k| fl(c[k])).collect::<Vec<_>>()); }
        if crate::looks::looks().upscale > 0 { self.level(&mut colors, &mut depth, (fl(c[0x113]), fl(c[0x114])) == (0.5, 0.5))?; }
        // The title paints its sky, the clouds, the panes of lanterns and smoke over the scene once that is put together. What lies over lit air covers
        // it: a far tower before the sky stood out as a pale shape, panes and puffs of smoke were black holes in a bright haze. So the air waits
        // until something reads the finished scene (`bind`)
        // menus go onto a layer of their own, and the scene below stays free of them
        let mut mixed = None;
        if let Some(q) = self.open().filter(|q| colors.iter().flatten().any(|x| x.0 == *q)) {
            let blue = |f: u32| matches!(f, FORMAT_B8G8R8A8_UNORM | FORMAT_B8G8R8A8_SRGB);
            let turned = colors[0].is_some_and(|x| blue(x.1)) != blue(self.pics[q].format);
            let (l, tint, was) = { let l = self.up.layer.as_ref().unwrap(); (l.pic, l.tint, l.turned) };
            let alone = colors.iter().flatten().count() == 1 && colors[0].is_some_and(|x| x.0 == q && matches!(x.1, FORMAT_R8G8B8A8_UNORM | FORMAT_B8G8R8A8_UNORM)) && mask & 7 == 7 && was.is_none_or(|w| w == turned);
            // one that runs twice must leave nothing else behind: no depth, no marks beside it
            let twice = depth.is_none() || dc & 4 == 0 && dc & 1 == 0;
            match crate::between::blend(c[0x1e0]).filter(|m| alone && !self.on_screen(q) && (!m.tints || twice)) {
                Some(m) if self.up.tint => { colors[0] = Some((tint, TINT)); targets[0] = 4; mixed = Some(crate::between::Mix { own: m.on_tint, ..m }); }
                Some(m) => {
                    if was.is_none() { self.up.layer.as_mut().unwrap().turned = Some(turned); }
                    if m.tints {
                        self.up.tint = true;
                        let done = self.draw(r, count_, first, indexed);
                        self.up.tint = false;
                        done?;
                    }
                    colors[0] = Some((l, LAYER)); targets[0] = 4; mixed = Some(m); count("draws onto the layer for menus"); }
                None => { if self.said.insert(format!("layer {:x}", c[0x1e0])) { println!("NOTE  between: a draw needs the scene itself: mixing {:x}, mask {mask:x}, depth {dc:x}, alone {alone}, form {:?}", c[0x1e0], colors[0].map(|x| x.1)); } count("between: a draw that needs the scene itself"); self.lay(false)?; }
            }
        }
        // all targets of a draw have the same points
        let all: Vec<u8> = colors.iter().flatten().map(|x| x.0).chain(depth.map(|d| d.0)).map(|p| self.pics[p].big).collect();
        let mut big = all.first().copied().unwrap_or(0);
        if all.iter().any(|b| *b != big) {
            big = 0;
            for x in colors.iter_mut().flatten() { if self.pics[x.0].big > 0 { x.0 = self.sized(x.0, 0)?; } }
            if let Some(d) = &mut depth { if self.pics[d.0].big > 0 { d.0 = self.sized(d.0, 0)?; } }
        }
        if colors.iter().all(Option::is_none) && depth.is_none() { return Ok(()); }

        let ask = Ask { stage: Stage::Vertex, user: r.sh[main + 3] >> 1 & 31, groups: 0, locals: 0, size: [0; 3], discs: kind, rectangle, both_ways: c[0x204] >> 19 & 1 == 0, record: false, inputs: 0, attributes: vec![], targets: [0; 8], depth: false, big: 0, forms: vec![] };
        let vask = ask.clone();
        let mut given = [0u32; gcn::SECOND as usize + 16];
        if discs { let one = if kind == 1 { 0x14c } else { 0xcc }; given[..16].copy_from_slice(&r.sh[one..one + 16]); given[gcn::SECOND as usize..].copy_from_slice(&r.sh[main + 4..main + 20]); } else { given[..16].copy_from_slice(&r.sh[0x4c..0x5c]); }
        let given = &given[..if discs { given.len() } else { 16 }];
        // a solid object of the scene: rays are to find it too
        self.can_wait = big == MORE && indexed && depth.is_some();
        let solid = self.g.rays && !discs && big == MORE && indexed && prim == 4 && r.index.instances <= 1 && dc & 6 == 6 && c[0x203] & 0x40 == 0 && colors.iter().flatten().count() >= 4;
        // lamps ask what stands between
        let world = self.rays.world(self.frame).filter(|_| big == MORE && !solid && crate::looks::looks().rays >= 2);
        let p = if pa != 0 && (mask != 0 || c[0x203] & 0x41 != 0) {
            let n = (c[0x1b6] & 63) as usize;
            let (a, user) = (pa & 0xff_ffff_ffff, &r.sh[0xc..0x1c]);
            let ask = Ask { stage: Stage::Pixel, user: r.sh[0xb] >> 1 & 31, discs: 0, rectangle: false, both_ways: false, inputs: c[0x1b4], attributes: c[0x191..0x191 + n.min(32)].iter().map(|a| a & 0x73f).collect(), targets, depth: c[0x203] & 1 != 0, big, record: world.is_some(), ..ask };
            // reflections are worked out just before the first light, which takes them up; its own pictures say of what
            if crate::looks::looks().rays >= 3 && world.is_some() {
                let key = self.code(a, Stage::Pixel, user)?;
                if self.codes[&key].known == Known::First { let b = self.bind(a, user, ask.clone())?.0; if b.pictures.len() > 6 { self.behind = Some((b.pictures[1], self.frame)); self.reflect(b.pictures[0], b.pictures[1], b.pictures[2])?; } }
            }
            Some(self.bind(a, user, ask)?.0)
        } else { None };

        // some of the title's pixel programs read more than the vertex program hands over: that is 0
        let missing = if p.is_some() {
            let pixel = self.code(pa & 0xff_ffff_ffff, Stage::Pixel, &r.sh[0xc..0x1c])?;
            let vertex = self.code(va & 0xff_ffff_ffff, Stage::Vertex, given)?;
            shade::reads(self.codes[&pixel].passes, &c[0x191..0x191 + ((c[0x1b6] & 63) as usize).min(32)]) & !self.codes[&vertex].passes
        } else { 0 };
        if missing != 0 { count("draws whose pixel program may read more than it is given"); if stepping() { println!("STEP    read, but never written by the vertex program: places {missing:b}"); } }
        self.corners = count_;
        self.shape = (indexed && !discs && prim != 0x13).then(|| { let wide = r.index.kind & 3 == 1; (r.index.at + first as u64 * if wide { 4 } else { 2 }, wide, r.user[0x102].max(c[0x102]) as i32 as i64) });
        // without a list the corners are simply counted; not where the card itself counts them, or one draw does the work of many
        self.reached = (!indexed && !discs && !matches!(prim, 0x11 | 0x13) && self.sized.is_none()).then(|| u64::try_from(r.user[0x102].max(c[0x102]) as i32 as i64 + count_ as i64).ok());
        let (v, _) = self.bind(va & 0xff_ffff_ffff, given, Ask { record: solid, inputs: missing, ..vask })?;

        // a finished picture is read. If that is for the screen, the same draw makes ours first; then all begins anew, as what was bound may be gone
        if let Some(q) = self.open().filter(|q| !self.up.second && v.pictures.iter().chain(p.iter().flat_map(|p| &p.pictures)).any(|x| x == q)) {
            let to = colors[0].map(|x| x.0).filter(|t| self.on_screen(*t));
            if let Some(t) = to { self.lost(t); }
            // one that mixes would find ours below it when it runs for the title's own
            let covers = c[0x1e0] >> 30 & 1 == 0;
            if to.is_some() && !covers { count("between: the last draw mixes, no picture in between"); }
            if let (Some(t), true, true) = (to, covers, self.up.layer.as_ref().unwrap().good) {
                self.lay(true)?;
                self.up.second = true;
                let done = self.draw(r, count_, first, indexed);
                self.up.second = false;
                done?;
                self.aside(t)?;
            }
            self.whole(q)?;
            self.up.again = true;
            let done = self.draw(r, count_, first, indexed);
            self.up.again = false;
            return done;
        }
        // anything more that is drawn into a shown picture is missing in ours
        if !self.up.second && !self.up.again && self.up.between.iter().any(|b| b.waits) { if let Some(t) = colors[0].map(|x| x.0) { self.lost(t); } }

        // the pipeline
        let colors_n = colors.iter().rposition(Option::is_some).map_or(0, |k| k + 1);
        let deep = depth.map_or(FORMAT_UNDEFINED, |d| self.pics[d.0].format);
        let mut key = std::mem::take(&mut self.key); key.clear();
        key.extend([1, v.module as u32, (v.module >> 32) as u32, p.as_ref().map_or(0, |p| p.module as u32), p.as_ref().map_or(0, |p| (p.module >> 32) as u32), prim, mask, c[0x205] & 0x3fff, deep, if depth.is_some() { dc } else { 0 }, if depth.is_some() && dc & 1 != 0 { c[0x10b] } else { 0 }, c[0x204] >> 27 & 1, c[0x2a5] & 1, mixed.is_some() as u32]); // the way of mixing itself follows
        for k in 0..colors_n { key.push(colors[k].map_or(0, |x| x.1)); key.push(c[0x1e0 + k]); }
        key.push(mixed.is_some() as u32 + self.up.tint as u32); // layer and tint have one form, and mix differently
        if !self.pipes.contains_key(&key) {
            let job = self.pipe(r, &v, p.as_ref(), &colors[..colors_n], deep, mask, mixed)?;
            // what fills the picture and mixes several targets is the title's light: its other programs are made as well
            if let Some((a, ask)) = self.newest.take().filter(|n| big == MORE && !indexed && depth.is_some() && colors_n > 1 && p.is_some() && n.0 == pa & 0xff_ffff_ffff) {
                let start = a.saturating_sub(crate::ahead::AROUND);
                let one = [&key[..3], &key[5..]].concat();
                let f = self.families.entry(one).or_default().clone();
                if let Some(m) = self.part(start, 2 * crate::ahead::AROUND) {
                    // looking through all that lies around it takes some 60 ms: not here
                    let job = job.clone();
                    crate::ahead::beside(move || { let m = m.to_vec(); f.lock().unwrap().met(a, &ask, &m, start, &job); });
                }
            }
            count("pipelines made"); self.kept.drawn(&key, &job);
            let there = job.pixel.and_then(|p| self.sums.get(&p)).and_then(|s| crate::ahead::stocked(&job, *s));
            self.pipes.insert(key.clone(), match there { Some(p) => { count("pipelines made ahead and used"); crate::ahead::Pipe::Ready(p) } None => crate::ahead::Pipe::new(job) });
        }
        // an object of the scene may come a little later; what fills the whole picture, or is kept for later ones, may not
        let late = big == MORE && indexed && depth.is_some();
        let pipe = { let one = self.pipes.get_mut(&key).unwrap(); if let crate::ahead::Pipe::Ready(p) = one { Some(*p) } else { let _t = took("making pipelines"); let t = std::time::Instant::now(); let got = one.get(late, self.frame, &mut self.patience)?;
            if growing() && t.elapsed().as_millis() > 9 { println!("WAITED  picture {}: {} ms, late {late}, big {big}, indexed {indexed}, {count_} corners, shapes {prim}, targets {:?}, depth {:?}, pixel {pa:x} {:?}", self.frame, t.elapsed().as_millis(), colors[..colors_n].iter().flatten().map(|x| (self.pics[x.0].width, self.pics[x.0].height, x.1)).collect::<Vec<_>>(), depth.map(|d| self.pics[d.0].width), p.as_ref().map(|p| p.known)); }
            got } };
        let Some(pipe) = pipe else { self.key = key; left_out(); return Ok(()) };
        self.key = key;

        let still_index = if indexed && prim != 0x13 && !discs { let w = if r.index.kind & 3 == 1 { 4 } else { 2 }; let a = r.index.at + first as u64 * w; self.settle(a & !3, count_ as u64 * w + 4)?; self.still(a & !3, count_ as u64 * w + (a & 2)).map(|(p, m)| (p + (a & 2), m)) } else { None };

        let mut corners = (0u64, 0u32);
        // only lists that stay as they are: one that changes could name corners there is no room for
        if solid && !still_index.is_some_and(|s| s.1) { count("objects rays do not find: their list changes"); }
        if let (true, Some((p, true))) = (solid, still_index) {
            let wide = r.index.kind & 3 == 1;
            let n = { let _t = growing().then(|| took("counting corners")); self.corners(r.index.at + first as u64 * if wide { 4 } else { 2 }, p, count_, wide) };
            let _t = growing().then(|| took("handing objects to rays"));
            let card = p + self.g.still.card;
            // the numbers of its corners belong to it as well
            let key = self.stand.map(|k| { let (from, to) = (p / BLOCK, (p + count_ as u64 * if wide { 4 } else { 2 } - 1) / BLOCK);
                let k = (from..=to).fold(k, |h, b| woven(h, self.blocks.get(b as usize).map_or(0, |b| b.sum)));
                [r.index.at, first as u64, count_ as u64, wide as u64, r.user[0x102] as u64, c[0x102] as u64].iter().fold(k, |h, x| woven(h, *x)) });
            if key.is_none() { count("objects for rays that cannot be known again"); }
            match self.rays.add(&self.g, self.eye, key, card, wide, count_, n, self.frame) { crate::rays::Added::Write(to) => corners = (to, n), crate::rays::Added::There => {} crate::rays::Added::Full => count("objects rays do not find: no room") }
        }
        // where it is drawn. A picture that is read must not be one of the targets of the same stretch.
        let mut now: Vec<u32> = colors[..colors_n].iter().zip(&layers).map(|(x, l)| x.map_or(0, |x| x.0 as u32 + 1 | l << 20)).collect(); // picture, and above it the layer
        now.push(depth.map_or(0, |d| d.0 as u32 + 1 | d.2 << 20));
        let reads: Vec<usize> = v.pictures.iter().chain(p.iter().flat_map(|p| &p.pictures)).copied().collect();
        if self.inside.as_ref() != Some(&now) || reads.iter().any(|x| self.pics[*x].fresh == self.stretch) { self.close(); self.stretch += 1; }
        if reads.iter().any(|x| now.iter().any(|n| n & 0xf_ffff == *x as u32 + 1)) && self.said.insert("feedback".into()) { println!("NOTE  picture: a draw reads the picture it draws into; what it sees is not certain"); }
        self.g.begin()?;
        let (mut width, mut height) = (16384, 16384);
        // the count goes into a draw command of our own, beside the corners of one point. No copy is allowed while targets are open
        let own_size = match self.sized.take() { None => None, Some(at) => {
            self.due_now(at, 4)?; self.close(); self.g.begin()?;
            let (from, to) = (self.there(at, 4).ok_or("a count that is not in one piece")?, self.g.room_near(16).ok_or("no room for a count")?);
            unsafe { ((self.g.near.seen + to) as *mut [u32; 4]).write_volatile([shade::corners(kind), 0, 0, 0]); }
            self.g.barrier();
            let c = BufferCopy { src_offset: from, dst_offset: to + 4, size: 4 };
            unsafe { (self.g.c.cmd_copy_buffer)(self.g.commands(), self.g.title.buffer, self.g.near.buffer, 1, &c) };
            self.g.barrier();
            count("draws whose number of points the card took itself");
            Some(to)
        } };
        for x in colors.iter().flatten().map(|x| x.0).chain(depth.map(|d| d.0)) { width = width.min(self.pics[x].width); height = height.min(self.pics[x].height); }
        if self.inside.is_none() {
            let mut a = vec![];
            for (k, x) in colors[..colors_n].iter().enumerate() { a.push(match x { Some((p, f)) => { let v = self.target_view(*p, *f, layers[k])?; RenderingAttachmentInfo { image_view: v, image_layout: IMAGE_LAYOUT_GENERAL, load_op: ATTACHMENT_LOAD_OP_LOAD, store_op: ATTACHMENT_STORE_OP_STORE, ..Default::default() } } None => Default::default() }); }
            let d = match depth { Some((p, _, l)) => { let f = self.pics[p].format; let v = self.target_view(p, f, l)?; RenderingAttachmentInfo { image_view: v, image_layout: IMAGE_LAYOUT_GENERAL, load_op: ATTACHMENT_LOAD_OP_LOAD, store_op: ATTACHMENT_STORE_OP_STORE, ..Default::default() } } None => Default::default() };
            let i = RenderingInfo { render_area: Rect2D { offset: Offset2D { x: 0, y: 0 }, extent: { let (width, height) = points(width, height, big); Extent2D { width, height } } }, layer_count: 1, color_attachment_count: a.len() as u32, p_color_attachments: at(&a[..]), p_depth_attachment: if depth.is_some() { at(&d) } else { 0 }, p_stencil_attachment: if deep == FORMAT_D32_SFLOAT_S8_UINT { at(&d) } else { 0 }, ..Default::default() };
            self.g.barrier();
            unsafe { (self.g.c.cmd_begin_rendering)(self.g.commands(), &i) };
            self.inside = Some(now);
        }
        for x in colors.iter().flatten().map(|x| x.0).chain(depth.map(|d| d.0)) { self.pics[x].fresh = self.stretch; }

        // numbers of corners
        let quads = prim == 0x13;
        let base = r.user[0x102].max(c[0x102]) as i32 * shade::corners(kind) as i32;
        let mut index = None;
        if discs && indexed {
            let each = shade::corners(kind);
            let n = count_ * each;
            let place = self.g.room(n as u64 * 4).ok_or("no room for corners")?;
            let to = unsafe { std::slice::from_raw_parts_mut((self.g.own.seen + place) as *mut u32, n as usize) };
            for k in 0..count_ {
                let one = if r.index.kind & 3 == 0 { let a = r.index.at + 2 * (first + k) as u64; self.word(a & !3) >> (8 * (a & 2)) & 0xffff } else { self.word(r.index.at + 4 * (first + k) as u64) };
                for c in 0..each { to[(k * each + c) as usize] = one * each + c; }
            }
            index = Some((self.g.own.buffer, place, INDEX_TYPE_UINT32, n, 0));
        } else if quads {
            let n = count_ / 4;
            let place = self.g.room(n as u64 * 24).ok_or("no room for corners")?;
            let to = unsafe { std::slice::from_raw_parts_mut((self.g.own.seen + place) as *mut u32, n as usize * 6) };
            let one = |k: u32| if !indexed { k } else if r.index.kind & 3 == 0 { let a = r.index.at + 2 * (first + k) as u64; self.word(a & !3) >> (8 * (a & 2)) & 0xffff } else { self.word(r.index.at + 4 * (first + k) as u64) };
            for q in 0..n { for (j, k) in [0, 1, 2, 0, 2, 3].iter().enumerate() { to[(q * 6) as usize + j] = one(4 * q + k); } }
            index = Some((self.g.own.buffer, place, INDEX_TYPE_UINT32, n * 6, 0));
        } else if indexed {
            let wide = r.index.kind & 3 == 1;
            let a = r.index.at + first as u64 * if wide { 4 } else { 2 };
            let own_copy = if still_index.is_some_and(|s| s.1) { None } else { self.mine(a & !3, (count_ as u64 * if wide { 4 } else { 2 } + (a & 2)).next_multiple_of(4)) };
            let (buffer, place) = match still_index { _ if own_copy.is_some() => (self.g.near.buffer, own_copy.unwrap() + (a & 2)), Some((p, true)) => (self.g.still.buffer, p), Some((p, false)) => (self.g.title.buffer, p), None => (self.g.title.buffer, self.there(a, count_ as u64 * if wide { 4 } else { 2 }).ok_or("the numbers of corners are not in one piece in memory")?) };
            index = Some((buffer, place, if wide { INDEX_TYPE_UINT32 } else { INDEX_TYPE_UINT16 }, count_, 0));
        }
        let (g, push) = (&self.g, [self.g.table.card, self.g.title.card, v.own, p.as_ref().map_or(0, |p| p.own)]);
        let f = |k: usize| fl(c[k]);
        // scale and place of the picture on the target
        let (xs, xo, ys, yo, zs, zo) = (f(0x10f), f(0x110), f(0x111), f(0x112), f(0x113), f(0x114));
        let (near, far) = if c[0x204] >> 19 & 1 == 0 { (zo - zs, zo + zs) } else { (zo, zo + zs) };
        let view = if xs == 0.0 { Viewport { x: 0.0, y: 0.0, width: width as f32, height: height as f32, min_depth: 0.0, max_depth: 1.0 } } else { Viewport { x: xo - xs, y: yo - ys, width: 2.0 * xs, height: 2.0 * ys, min_depth: near.clamp(0.0, 1.0), max_depth: far.clamp(0.0, 1.0) } };
        let (mut x0, mut y0, mut x1, mut y1) = (0i32, 0i32, width as i32, height as i32);
        let w = if c[0x80] != 0 { (c[0x80] as i16 as i32, (c[0x80] >> 16) as i16 as i32) } else { (0, 0) };
        for (k, moves) in [(0x0c, false), (0x81, true), (0x90, true), (0x94, true)] {
            if k == 0x94 && c[0x292] & 2 == 0 { continue; }
            let (a, b) = (c[k], c[k + 1]);
            let o = if moves && a >> 31 == 0 { w } else { (0, 0) };
            if b & 0x7fff_7fff == 0 && k != 0x94 { continue; }
            x0 = x0.max((a & 0x7fff) as i32 + o.0); y0 = y0.max((a >> 16 & 0x7fff) as i32 + o.1); x1 = x1.min((b & 0x7fff) as i32 + o.0); y1 = y1.min((b >> 16 & 0x7fff) as i32 + o.1);
        }
        let mut view = view;
        let mut sides = 0.0;
        if big > 0 {
            let [mut sx, sy] = crate::looks::scale(big);
            // menus are the only draws whose depth runs to both sides of one half: in a wide picture they keep their shape, in its middle
            let aside = match crate::looks::middle(big) { Some((from, w)) if (zs, zo) == (0.5, 0.5) => if self.covers && self.bare { let all = 2.0 * from + w; sx = all * 1.006 / 1920.0; all * -0.003 } else { sx = w / 1920.0; if self.covers { sides = from; } from } _ => 0.0 };
            for v in [&mut view.x, &mut view.width] { *v *= sx; }
            for v in [&mut view.y, &mut view.height] { *v *= sy; }
            view.x += aside;
            if big == MORE && !rectangle && dc & 2 != 0 && (zs, zo) == (1.0, 0.0) && self.up.steady {
                let [w, h] = crate::looks::screen(MORE); let (a, b) = points(width, height, MORE);
                let s = crate::upscale::shift(self.up.n);
                view.x += s[0] * a as f32 / w as f32; view.y += s[1] * b as f32 / h as f32;
            }
            for v in [&mut x0, &mut x1] { *v = (*v as f32 * sx + aside).round() as i32; }
            for v in [&mut y0, &mut y1] { *v = (*v as f32 * sy).round() as i32; }
        }
        (x0, y0) = (x0.max(0), y0.max(0));
        let lamps_less = match self.ease() { e if e & 16 != 0 => 8.0, e if e & 4 != 0 => 1.0, _ => 0.0 };
        // The title may name two depths between which alone it draws, as for each of its lamps: the card sorts the other points out before any
        // program runs for them
        let between = (g.bounds && depth.is_some() && dc >> 3 & 1 == 1).then(|| [c[8], c[9]].map(|v| fl(v).clamp(0.0, 1.0).to_bits()));
        if between.is_some() { count("draws between two depths"); }
        let cut = Rect2D { offset: Offset2D { x: x0, y: y0 }, extent: Extent2D { width: (x1 - x0).max(0) as u32, height: (y1 - y0).max(0) as u32 } };
        unsafe {
            let b = g.commands();
            // only what changed since the last draw of this line of commands
            let v4 = [view.x, view.y, view.width, view.height, view.min_depth, view.max_depth].map(f32::to_bits);
            let c4 = [cut.offset.x as u32, cut.offset.y as u32, cut.extent.width, cut.extent.height];
            let now = Set { pipe, view: v4, cut: c4, blend: [c[0x105], c[0x106], c[0x107], c[0x108]], stencil: [c[0x10c], c[0x10d]], bias: [c[0x2e1], c[0x2df], c[0x2e0]], between };
            let was = std::mem::replace(&mut self.last, Some((g.line, now))).filter(|w| w.0 == g.line).map(|w| w.1);
            if was.as_ref().map(|w| w.pipe) != Some(pipe) { (g.c.cmd_bind_pipeline)(b, PIPELINE_BIND_POINT_GRAPHICS, pipe); }
            let mut push = [push[0], push[1], push[2], push[3], corners.0, base as u32 as u64 | (corners.1 as u64) << 32];
            let lamps = p.as_ref().is_some_and(|p| p.lamps);
            // one picture after another looks at another place of each lamp; without upscaling nothing brings them together, so edges are hard
            if let (true, Some(w)) = (lamps, world) { let soft = self.up.steady; push[4] = w; push[5] = if soft { (((self.up.n % 32) as f32 * 0.618_034).fract() + lamps_less).to_bits() as u64 | (0.1f32.to_bits() as u64) << 32 } else { 0 }; }
            (g.c.cmd_push_constants)(b, g.layout, SHADER_STAGE_ALL, 0, if solid || lamps { 48 } else { 32 }, push.as_ptr() as *const _);
            if was.as_ref().map(|w| w.view) != Some(v4) { (g.c.cmd_set_viewport)(b, 0, 1, &view); }
            if was.as_ref().map(|w| w.cut) != Some(c4) { (g.c.cmd_set_scissor)(b, 0, 1, &cut); }
            if was.as_ref().map(|w| w.between) != Some(between) { (g.c.cmd_set_depth_bounds_test_enable)(b, between.is_some() as u32); let [a, z] = between.unwrap_or([0, 1f32.to_bits()]).map(f32::from_bits); (g.c.cmd_set_depth_bounds)(b, a, z); }
            if was.as_ref().map(|w| w.blend) != Some(now.blend) { (g.c.cmd_set_blend_constants)(b, &[f(0x105), f(0x106), f(0x107), f(0x108)] as *const _ as *const f32); }
            if was.as_ref().map(|w| w.stencil) != Some(now.stencil) { for (side, k) in [(STENCIL_FACE_FRONT_BIT, 0x10c), (STENCIL_FACE_BACK_BIT, 0x10d)] { (g.c.cmd_set_stencil_reference)(b, side, c[k] & 255); (g.c.cmd_set_stencil_compare_mask)(b, side, c[k] >> 8 & 255); (g.c.cmd_set_stencil_write_mask)(b, side, c[k] >> 16 & 255); } }
            if was.as_ref().map(|w| w.bias) != Some(now.bias) { (g.c.cmd_set_depth_bias)(b, f(0x2e1), f(0x2df), f(0x2e0) / 16.0); }
            let many = r.index.instances.max(1);
            let draw = || match index {
                Some((i, place, ty, n, _)) => { (g.c.cmd_bind_index_buffer)(b, i, place, ty); (g.c.cmd_draw_indexed)(b, n, many, 0, base, 0); }
                None if own_size.is_some() => (g.c.cmd_draw_indirect)(b, g.near.buffer, own_size.unwrap(), 1, 16),
                None => (g.c.cmd_draw)(b, if rectangle { 4 } else { count_ * shade::corners(kind) }, many, base as u32, 0),
            };
            draw();
            // A menu's picture that covers the whole of 16:9 ends at the middle of a wide one, and beside it the scene behind would
            // be seen, as when a loading screen goes. Its outermost strips, a 25th of it, are drawn wide over the sides.
            if sides >= 1.0 {
                let wide = 25.0 * sides;
                let right = view.x + view.width;
                for (x, from) in [(0.0, 0.0), (right + sides - wide, right)] {
                    (g.c.cmd_set_viewport)(b, 0, 1, &Viewport { x, width: wide, ..view });
                    (g.c.cmd_set_scissor)(b, 0, 1, &Rect2D { offset: Offset2D { x: from.round() as i32, y: cut.offset.y }, extent: Extent2D { width: sides.round() as u32, height: cut.extent.height } });
                    draw();
                }
                self.last = None;
                count("menu pictures drawn over the sides too");
            }
        }
        count("drawn"); if discs { crate::gpu::add(if kind == 1 { "soft discs drawn" } else { "points drawn as strips" }, count_ as u64); }
        if let (Some(p), Some((to, _))) = (&p, colors[0]) { if matches!(p.known, Known::Shade | Known::ShadeMixed) && self.g.rays && p.pictures.len() >= 2 { let (depth, face) = (p.pictures[0], p.pictures[1]); self.shade(to, depth, face)?; }
            if p.known == Known::Whole && self.g.rays && crate::looks::looks().rays >= 3 { self.keep(to)?; if self.airless.is_some() { count("pictures whose lit air found no place"); } self.airless = (crate::looks::looks().fog > 0).then_some(to); } }
        let _ = (v.code, p.map(|p| p.code));
        Ok(())
    }
    /// Ours before this shown picture is not to be used: the title draws it anew, or something more into it.
    fn lost(&mut self, t: usize) { let a = self.pics[t].at; for b in &mut self.up.between { if b.at == a { (b.waits, b.given) = (false, false); } } }
    /// Whether the title has this picture shown.
    fn on_screen(&self, p: usize) -> bool { let a = self.pics[p].at; crate::video::pictures().iter().flatten().any(|x| x.at == a) }
    /// How many corners a list of their numbers names. It is known until that part of the mirror (`place`) is copied anew; a short one that
    /// changes all the time is looked at each time.
    fn reach(&mut self) -> Option<u64> {
        if let Some(n) = self.reached { return n; }
        let n = self.shape.and_then(|(a, wide, more)| {
            // only a list that stays as it is: what was counted then still holds
            let size = self.corners as u64 * if wide { 4 } else { 2 } + (a & 2);
            let (p, still) = self.still(a & !3, size)?;
            let key = (p + (a & 2), self.corners << 1 | wide as u32);
            if !still { if size > 16 << 10 || self.busy(a & !3, size) { return None; } self.counted.remove(&key); }
            let n = self.corners(a, p + (a & 2), self.corners, wide);
            if !still { self.counted.remove(&key); }
            u64::try_from(n as i64 + more).ok()
        });
        if racing() && n.is_none() { let s = self.shape.map(|(a, wide, more)| { let size = self.corners as u64 * if wide { 4 } else { 2 } + (a & 2); (a, wide, more, size, self.still(a & !3, size).map(|x| x.1), self.busy(a & !3, size)) }); println!("REACH unknown: {} corners, {s:x?}", self.corners); }
        self.reached = Some(n); n
    }
    /// The highest number in a list of corners, and one: so many corners it needs.
    fn corners(&mut self, a: u64, place: u64, count: u32, wide: bool) -> u32 {
        let key = (place, count << 1 | wide as u32);
        if let Some(n) = self.counted.get(&key) { return *n; }
        let mut words = vec![0u32; if wide { count as usize } else { count as usize / 2 + 2 }];
        self.words(a & !3, &mut words);
        let n = if wide { words.iter().max().copied().unwrap_or(0) } else { let skip = (a >> 1 & 1) as usize; words.iter().flat_map(|w| [w & 0xffff, w >> 16]).skip(skip).take(count as usize).max().unwrap_or(0) }.min(1 << 22) + 1;
        self.counted.insert(key, n);
        n
    }
    /// What the card is spared while it does not keep up. 1: rays for shade, 2: for reflections, 4: for what lamps hardly light, 8: pictures in between, 16, only
    /// to measure: all rays of the lamps. BB_EASE=number asks for it in every picture.
    fn ease(&self) -> u32 {
        static ASKED: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
        ASKED.get_or_init(|| std::env::var("BB_EASE").ok().and_then(|v| v.parse().ok())).unwrap_or(if self.late.3 > self.frame { 15 } else if self.late.1 > self.frame { 7 } else { 0 })
    }
    /// The shade in corners, worked out with rays, in place of the title's own that was just drawn into `to`.
    fn shade(&mut self, to: usize, depth: usize, face: usize) -> Res<()> {
        let Some(camera) = self.camera else { return Ok(()) };
        self.close(); self.next()?; self.g.begin()?;
        if CARD_ON.load(Ordering::Relaxed) { self.g.mark(|| "rays: what they search".into()); }
        let Some(world) = ({ let _t = growing().then(|| took("building for rays")); self.rays.build(&mut self.g, &camera, self.frame)? }) else { return Ok(()) };
        if CARD_ON.load(Ordering::Relaxed) { self.g.mark(|| "rays: shade in corners".into()); }
        let x = &self.pics[to];
        let (w, h) = points(x.width, x.height, x.big);
        if self.rays.shade.is_none() {
            let q = self.new_pic(OURS, w, h, 1, 1, 1, FORMAT_R16G16B16A16_SFLOAT, None, w, 0, 0)?;
            self.rays.shade = Some((crate::rays::pipe(&self.g, &crate::rays::shade(6))?, crate::rays::pipe(&self.g, &crate::rays::smooth())?, q));
            println!("      rays: {} triangles in {} objects", self.rays.triangles(), self.rays.objects());
        }
        let (trace, smooth, mid) = self.rays.shade.unwrap();
        // the directions are twice as fine as the shade; they are looked up by place, so only the others must fit
        if self.unlike("no shade in corners", (w, h), &[mid, depth]) { return Ok(()); }
        let look = |s: &mut Self, p: usize, store: bool| { let f = plain(s.pics[p].format); s.view(p, f, 9, 0xfac, 0, 0, 1, store).map(|v| v.1) };
        let full = crate::looks::screen(MORE);
        let shift = if self.up.steady { crate::upscale::shift(self.up.n) } else { [0.0; 2] };
        let sampler = self.sampler([0o222, 0, 1 << 20 | 1 << 22, 0])?;
        let given = crate::rays::Given { world: [world as u32, (world >> 32) as u32], open: camera.open, far: camera.far, size: [w as f32, h as f32], shift: [shift[0] * w as f32 / full[0] as f32, shift[1] * h as f32 / full[1] as f32],
            depth: look(self, depth, false)?, face: look(self, face, false)?, old: look(self, to, false)?, mid: look(self, mid, true)?, mid_read: look(self, mid, false)?, out: look(self, to, true)?, turn: camera.turn, sampler, reach: 1.5, strength: 0.65, half: if self.ease() & 1 != 0 { count("pictures with fewer rays, the card is late"); if self.ease() & 8 != 0 { count("pictures without one in between, the card is late"); } -1.0 } else { 15.0 } };
        self.close();
        crate::rays::run(&mut self.g, trace, &given, (w, h))?;
        if CARD_ON.load(Ordering::Relaxed) { self.g.mark(|| "rays: shade in corners, their mean".into()); }
        crate::rays::run(&mut self.g, smooth, &given, (w, h))?;
        count("pictures with shade from rays");
        if let Some(name) = self.gathers() {
            let numbers: Vec<u8> = camera.open.into_iter().chain(camera.far).chain(camera.place).chain(camera.turn.into_iter().flatten()).chain(shift).flat_map(|v| v.to_le_bytes()).collect();
            let _ = std::fs::write(format!("{name}-camera.raw"), numbers);
            for (k, p) in [("face", face), ("far", depth), ("shade", to)] { self.save(p, &format!("{name}-{k}.raw"))?; }
        }
        Ok(())
    }
    /// Numbers for the programs for reflections that all of them share.
    fn seen(&mut self, w: u32, h: u32, depth: usize) -> Res<crate::rays::Seen> {
        let c = self.camera.unwrap_or_default();
        let full = crate::looks::screen(MORE);
        let shift = if self.up.steady { crate::upscale::shift(self.up.n) } else { [0.0; 2] };
        let turn_by = ((self.frame % 64) as f32 * 0.618_034).fract();
        Ok(crate::rays::Seen { world: [0; 2], open: c.open, far: c.far, size: [w as f32, h as f32], shift: [shift[0] * w as f32 / full[0] as f32, shift[1] * h as f32 / full[1] as f32],
            depth: self.look(depth, false)?, face: 0, gloss: 0, scene: 0, mid: 0, mid_read: 0, out: 0, sampler: self.sampler([0o222, 0, 1 << 20 | 1 << 22, 0])?, turn_by, color: 0, turn: c.turn, place: c.place, old_turn: c.turn, old_place: c.place, old_open: c.open, before: 0, half: if self.ease() & 2 != 0 { 10.0 + (self.frame % 4) as f32 } else { (self.frame % 2) as f32 } })
    }
    /// Whether one of these pictures has another size than is needed. It is said once: what is left out must not go unseen.
    fn unlike(&mut self, what: &str, need: (u32, u32), all: &[usize]) -> bool {
        let sizes: Vec<_> = all.iter().map(|p| self.points(*p)).collect();
        if sizes.iter().all(|s| *s == need) { return false; }
        if self.said.insert(format!("{what} {need:?} {sizes:?}")) { println!("NOTE  rays: {what}: {need:?} is needed, there are {sizes:?}"); }
        true
    }
    fn points(&self, p: usize) -> (u32, u32) { let x = &self.pics[p]; points(x.width, x.height, x.big) }
    fn look(&mut self, p: usize, store: bool) -> Res<u32> { let f = plain(self.pics[p].format); self.view(p, f, 9, 0xfac, 0, 0, 1, store).map(|v| v.1) }
    /// Keeps the scene that was just put together, for the mirrors of the next picture.
    fn keep(&mut self, color: usize) -> Res<()> {
        let (Some(camera), Some((depth, _))) = (self.camera, self.behind.filter(|b| self.frame <= b.1 + 1)) else { return Ok(()) };
        let x = &self.pics[color];
        let (w, h) = points(x.width, x.height, x.big);
        self.close(); self.next()?; self.g.begin()?;
        if self.rays.mirror.is_none() {
            let pic = |s: &mut Self| s.new_pic(OURS, w, h, 1, 1, 1, FORMAT_R16G16B16A16_SFLOAT, None, w, 0, 0);
            let (scene, mid, out) = (pic(self)?, pic(self)?, [pic(self)?, pic(self)?]);
            self.g.begin()?;
            for k in out { self.clear(k, [0.0; 4]); }
            self.rays.mirror = Some(crate::rays::Mirror { trace: crate::rays::pipe(&self.g, &crate::rays::mirror())?, smooth: crate::rays::pipe(&self.g, &crate::rays::mirror_smooth())?, keep: crate::rays::pipe(&self.g, &crate::rays::keep())?, scene, mid, out, camera, kept: 0, ready: u64::MAX });
        }
        let (pipe, scene) = { let m = self.rays.mirror.as_ref().unwrap(); (m.keep, m.scene) };
        if self.unlike("the scene is not kept for reflections", (w, h), &[scene, depth]) { return Ok(()); }
        let given = crate::rays::Seen { color: self.look(color, false)?, mid: self.look(scene, true)?, ..self.seen(w, h, depth)? };
        crate::rays::run(&mut self.g, pipe, &given, (w, h))?;
        let frame = self.frame;
        let m = self.rays.mirror.as_mut().unwrap();
        (m.camera, m.kept) = (camera, frame);
        Ok(())
    }
    /// The air that lamps light up, into the scene that was just put together.
    fn air(&mut self, color: usize) -> Res<()> {
        self.airless = None;
        let (lamps, many) = self.lights.take();
        let (Some(camera), Some(world), Some((depth, _))) = (self.camera, self.rays.world(self.frame), self.behind.filter(|b| self.frame <= b.1 + 1)) else { return Ok(()) };
        let (w, h) = self.points(color);
        if self.unlike("no air", (w, h), &[depth]) { return Ok(()); }
        let (w2, h2) = (w.div_ceil(2), h.div_ceil(2));
        self.close(); self.next()?; self.g.begin()?;
        if self.fog.is_none() {
            let pic = |s: &mut Self| s.new_pic(OURS, w2, h2, 1, 1, 1, FORMAT_R16G16B16A16_SFLOAT, None, w2, 0, 0);
            let (mid, out) = (pic(self)?, [pic(self)?, pic(self)?]);
            self.g.begin()?;
            for k in out { self.clear(k, [0.0; 4]); }
            use crate::{fog, rays::pipe};
            self.fog = Some(fog::Fog { trace: pipe(&self.g, &fog::trace())?, smooth: pipe(&self.g, &fog::smooth())?, lay: pipe(&self.g, &fog::lay())?, mid, out, camera, made: 0 });
            println!("      fog: {many} lamps in the first picture, the brightest {:?}", &lamps[..many.min(3)]);
        }
        let f = self.fog.as_ref().unwrap();
        let (pipes, mid, [before, out], old, made) = ([f.trace, f.smooth, f.lay], f.mid, f.out, f.camera, f.made);
        if CARD_ON.load(Ordering::Relaxed) { self.g.mark(|| "rays: air".into()); }
        let s = self.seen(w2, h2, depth)?;
        let back = camera.to(&old);
        let given = crate::fog::Given { world: [world as u32, (world >> 32) as u32], open: s.open, far: s.far, size: s.size, shift: s.shift, depth: s.depth, mid: self.look(mid, true)?, mid_read: self.look(mid, false)?, before: self.look(before, false)?, out: self.look(out, true)?, out_read: self.look(out, false)?,
            scene: self.look(color, false)?, scene_out: self.look(color, true)?, sampler: s.sampler, turn_by: s.turn_by, thick: crate::looks::looks().fog as f32 * 0.0003 * crate::fog::swell(self.frame), carry: if made + 2 >= self.frame && made > 0 { 0.92 } else { 0.0 },
            old_turn: back.0.map(|r| r.map(|v| v as f32)), old_place: back.1.map(|v| v as f32), old_open: old.open, lamps };
        for (pipe, size) in pipes.into_iter().zip([(w2, h2), (w2, h2), (w, h)]) { crate::rays::run(&mut self.g, pipe, &given, size)?; }
        let frame = self.frame;
        let f = self.fog.as_mut().unwrap();
        (f.out, f.camera, f.made) = ([out, before], camera, frame);
        count("pictures with lit air");
        if let (true, Ok(f)) = (stepping(), std::env::var("BB_SHOT")) { self.save(out, &format!("{f}/air.png"))?; }
        Ok(())
    }
    /// Reflections of this picture, out of the last one.
    fn reflect(&mut self, gloss: usize, depth: usize, face: usize) -> Res<()> {
        let (frame, Some(world), Some(_)) = (self.frame, self.rays.world(self.frame), self.camera) else { return Ok(()) };
        let Some((trace, smooth, scene, mid, out, old)) = self.rays.mirror.as_ref().filter(|m| m.kept != 0 && m.kept + 2 >= frame && m.ready != self.rays.scenes).map(|m| (m.trace, m.smooth, m.scene, m.mid, m.out, m.camera)) else { return Ok(()) };
        let [before, out] = out;
        let (w, h) = (self.pics[out].width, self.pics[out].height);
        if self.unlike("no reflections", (w, h), &[gloss, depth, face]) { return Ok(()); }
        self.close(); self.next()?; self.g.begin()?;
        if CARD_ON.load(Ordering::Relaxed) { self.g.mark(|| "rays: reflections, the rays".into()); }
        let back = self.camera.unwrap_or_default().to(&old);
        let given = crate::rays::Seen { world: [world as u32, (world >> 32) as u32], face: self.look(face, false)?, gloss: self.look(gloss, false)?, scene: self.look(scene, false)?, mid: self.look(mid, true)?, mid_read: self.look(mid, false)?, out: self.look(out, true)?,
            old_turn: back.0.map(|r| r.map(|v| v as f32)), old_place: back.1.map(|v| v as f32), old_open: old.open, before: self.look(before, false)?, ..self.seen(w, h, depth)? };
        crate::rays::run(&mut self.g, trace, &given, (w, h))?;
        if CARD_ON.load(Ordering::Relaxed) { self.g.mark(|| "rays: reflections, their mean".into()); }
        crate::rays::run(&mut self.g, smooth, &given, (w, h))?;
        let scenes = self.rays.scenes;
        let m = self.rays.mirror.as_mut().unwrap();
        (m.ready, m.out) = (scenes, [out, before]);
        count("pictures with reflections from rays");
        if let (true, Ok(f)) = (stepping(), std::env::var("BB_SHOT")) { self.save(out, &format!("{f}/reflections.png"))?; self.save(scene, &format!("{f}/reflections-from.png"))?; }
        Ok(())
    }
    fn target_view(&mut self, p: usize, form: u32, layer: u32) -> Res<u64> {
        let key = (form, 99, 0, 0, layer, 1);
        if let Some(v) = self.pics[p].views.get(&key) { return Ok(v.0); }
        let deep = gfx::aspect(form);
        let use_ = ImageViewUsageCreateInfo { usage: if deep == IMAGE_ASPECT_COLOR_BIT { IMAGE_USAGE_COLOR_ATTACHMENT_BIT } else { IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT }, ..Default::default() };
        let v = self.g.view(&ImageViewCreateInfo { p_next: at(&use_), image: self.pics[p].image, view_type: IMAGE_VIEW_TYPE_2D, format: form, subresource_range: ImageSubresourceRange { aspect_mask: deep, level_count: 1, base_array_layer: layer, layer_count: 1, ..Default::default() }, ..Default::default() })?;
        self.pics[p].views.insert(key, (v, 0));
        Ok(v)
    }

    fn pipe(&mut self, r: &Regs, v: &Bound, p: Option<&Bound>, colors: &[Option<(usize, u32)>], depth: u32, mask: u32, mixed: Option<crate::between::Mix>) -> Res<crate::ahead::Job> {
        let c = &r.context;
        let (dc, sc, su, prim) = (c[0x200], c[0x10b], c[0x205], if c[0x2d5] & 0x7f != 0 { 4 } else { r.user[0x242] });
        let top = match prim { 1 => PRIMITIVE_TOPOLOGY_POINT_LIST, 2 => PRIMITIVE_TOPOLOGY_LINE_LIST, 3 => PRIMITIVE_TOPOLOGY_LINE_STRIP, 4 | 9 | 0x13 => PRIMITIVE_TOPOLOGY_TRIANGLE_LIST, 5 => PRIMITIVE_TOPOLOGY_TRIANGLE_FAN, 6 | 0x11 => PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP, _ => return Err(format!("shapes of kind {prim:#x}")) };
        let assembly = PipelineInputAssemblyStateCreateInfo { topology: top, primitive_restart_enable: (c[0x2a5] & 1 == 1 && matches!(prim, 3 | 5 | 6)) as u32, ..Default::default() };
        let raster = PipelineRasterizationStateCreateInfo { polygon_mode: if su >> 3 & 3 == 1 && su >> 5 & 7 == 1 { POLYGON_MODE_LINE } else { POLYGON_MODE_FILL }, cull_mode: if prim == 0x11 { 0 } else { su & 3 }, front_face: if su >> 2 & 1 == 0 { FRONT_FACE_COUNTER_CLOCKWISE } else { FRONT_FACE_CLOCKWISE }, depth_bias_enable: (su >> 11 & 3 != 0) as u32, depth_clamp_enable: (c[0x204] >> 27 & 1 == 1) as u32, line_width: 1.0, ..Default::default() };
        let act = |v: u32| match v & 15 { 0 => STENCIL_OP_KEEP, 1 => STENCIL_OP_ZERO, 2..=4 => STENCIL_OP_REPLACE, 5 => STENCIL_OP_INCREMENT_AND_CLAMP, 6 => STENCIL_OP_DECREMENT_AND_CLAMP, 7 => STENCIL_OP_INVERT, 8 => STENCIL_OP_INCREMENT_AND_WRAP, _ => STENCIL_OP_DECREMENT_AND_WRAP };
        let side = |o: u32, f: u32| StencilOpState { fail_op: act(sc >> o), pass_op: act(sc >> (o + 4)), depth_fail_op: act(sc >> (o + 8)), compare_op: dc >> f & 7, ..Default::default() };
        let front = side(0, 8);
        let deep = PipelineDepthStencilStateCreateInfo { depth_test_enable: dc >> 1 & 1, depth_write_enable: dc >> 2 & 1, depth_compare_op: dc >> 4 & 7, stencil_test_enable: dc & 1, front, back: if dc >> 7 & 1 == 1 { side(12, 20) } else { front }, ..Default::default() };
        let part = |v: u32| match v & 31 { 0 => BLEND_FACTOR_ZERO, 1 => BLEND_FACTOR_ONE, 2 => BLEND_FACTOR_SRC_COLOR, 3 => BLEND_FACTOR_ONE_MINUS_SRC_COLOR, 4 => BLEND_FACTOR_SRC_ALPHA, 5 => BLEND_FACTOR_ONE_MINUS_SRC_ALPHA, 6 => BLEND_FACTOR_DST_ALPHA, 7 => BLEND_FACTOR_ONE_MINUS_DST_ALPHA, 8 => BLEND_FACTOR_DST_COLOR, 9 => BLEND_FACTOR_ONE_MINUS_DST_COLOR, 10 => BLEND_FACTOR_SRC_ALPHA_SATURATE,
            13 => BLEND_FACTOR_CONSTANT_COLOR, 14 => BLEND_FACTOR_ONE_MINUS_CONSTANT_COLOR, 15 => BLEND_FACTOR_SRC1_COLOR, 16 => BLEND_FACTOR_ONE_MINUS_SRC1_COLOR, 17 => BLEND_FACTOR_SRC1_ALPHA, 18 => BLEND_FACTOR_ONE_MINUS_SRC1_ALPHA, 19 => BLEND_FACTOR_CONSTANT_ALPHA, _ => BLEND_FACTOR_ONE_MINUS_CONSTANT_ALPHA };
        let sum = |v: u32| match v & 7 { 0 => BLEND_OP_ADD, 1 => BLEND_OP_SUBTRACT, 2 => BLEND_OP_MIN, 3 => BLEND_OP_MAX, _ => BLEND_OP_REVERSE_SUBTRACT };
        let blends: Vec<PipelineColorBlendAttachmentState> = (0..colors.len()).map(|k| {
            let b = c[0x1e0 + k];
            let a = if b >> 29 & 1 == 1 { b >> 16 } else { b };
            // on the layer the fourth part keeps how much of the scene still shows
            if let (0, Some(m)) = (k, mixed) { return PipelineColorBlendAttachmentState { blend_enable: 1, src_color_blend_factor: m.own, color_blend_op: if m.minus { BLEND_OP_REVERSE_SUBTRACT } else { BLEND_OP_ADD }, dst_color_blend_factor: m.there, src_alpha_blend_factor: BLEND_FACTOR_ZERO, dst_alpha_blend_factor: m.shows, color_write_mask: 15, ..Default::default() }; }
            PipelineColorBlendAttachmentState { blend_enable: b >> 30 & 1, src_color_blend_factor: part(b), color_blend_op: sum(b >> 5), dst_color_blend_factor: part(b >> 8), src_alpha_blend_factor: part(a), alpha_blend_op: sum(a >> 5), dst_alpha_blend_factor: part(a >> 8), color_write_mask: mask >> (4 * k) & 15 }
        }).collect();
        let forms: Vec<u32> = colors.iter().map(|x| x.map_or(FORMAT_UNDEFINED, |x| x.1)).collect();
        Ok(crate::ahead::Job { c: self.g.c, device: self.g.device, cache: self.g.cache, layout: self.g.layout, gives: v.passes, vertex: v.module, pixel: p.map(|p| p.module), assembly, raster, deep, blends, forms, depth })
    }

    /// All the window needs to show a finished picture, and ours before it if there is one.
    fn hand(&mut self, p: &Picture) -> Res<crate::screen::Handed> {
        let ours = self.up.between.iter_mut().find(|b| b.at == p.at && b.waits).map(|b| { (b.waits, b.given) = (false, true); b.pic });
        let k = self.find(p.at, |_| true).ok_or("the picture for the screen was never drawn")?;
        let real = self.shown(k, p)?;
        Ok(crate::screen::Handed { real, between: match ours { Some(b) => Some(self.shown(b, p)?), None => None } })
    }
    fn shown(&mut self, k: usize, p: &Picture) -> Res<crate::screen::Shown> {
        let x = &self.pics[k];
        let (image, size, form) = (x.image, points(x.width.min(p.form.width), x.height.min(p.form.height), x.big), x.format);
        let own = if crate::looks::looks().stretch { self.stretch_to(k, size, form)? } else { None };
        Ok(crate::screen::Shown { image, size, form, own })
    }
    /// Our own stretch for this picture and the window as it is, once that has not changed for a while.
    fn stretch_to(&mut self, k: usize, from: (u32, u32), form: u32) -> Res<Option<crate::screen::Own>> {
        let Some(to) = crate::screen::size_for(from).filter(|t| *t != from) else { return Ok(None) };
        if self.stretches.0 != (from, to, form) { self.stretches = ((from, to, form), 0, None); }
        self.stretches.1 += 1;
        if self.stretches.1 < 20 { return Ok(None); }
        if self.stretches.2.is_none() {
            let q = match self.find(1, |q| q.targeted && (q.width, q.height, q.format) == (to.0, to.1, form)) { Some(q) => q, None => { let q = self.new_pic(1, to.0, to.1, 1, 1, 1, form, None, to.0, 0, 0)?; self.pics[q].targeted = true; q } };
            let module = self.g.program(&crate::stretch::program(from, to))?;
            let i = ComputePipelineCreateInfo { stage: PipelineShaderStageCreateInfo { stage: SHADER_STAGE_COMPUTE_BIT, module, p_name: c"main".as_ptr() as u64, ..Default::default() }, layout: self.g.layout, base_pipeline_index: -1, ..Default::default() };
            let mut pipe = 0;
            ok(unsafe { (self.g.c.create_compute_pipelines)(self.g.device, self.g.cache, 1, &i, std::ptr::null(), &mut pipe) }, "the stretch")?;
            self.stretches.2 = Some((q, pipe));
        }
        // the new picture's first commands stand in the line that is still being written: only later is it ready
        if self.stretches.1 < 26 { return Ok(None); }
        let (q, pipe) = self.stretches.2.unwrap();
        let (a, b) = (self.view(k, plain(form), 9, 0xfac, 0, 0, 1, false)?.1, self.view(q, form, 9, 0xfac, 0, 0, 1, true)?.1);
        Ok(Some(crate::screen::Own { pipe, push: [a, b], image: self.pics[q].image, size: to }))
    }
    /// Saves what is shown, for a look without a window: BB_SHOT=folder, BB_SHOTS="60 300" for which pictures, or any moment
    /// BB_KEYS knows, such as "NAME+30/60".
    fn shoot(&mut self, a: u64, n: u64) -> Res<()> {
        // photo mode; the button may come before the first picture without anything over it, so that one is let by
        if crate::dev::TAKES.load(Ordering::Relaxed) > 0 && self.find(a, |_| true).is_some() {
            crate::dev::TAKES.fetch_sub(1, Ordering::Relaxed);
            let (file, p) = (crate::dev::next_photo(), self.find(a, |_| true).unwrap());
            crate::dev::kept(match self.save(p, &file) { Ok(()) => format!("Kept as {file}"), Err(e) => format!("The picture could not be kept: {e}") });
        }
        self.odd(a, n)?;
        let folder = match &self.shot { Some((f, times)) if times.iter().any(|t| due_at(t, n)) || left_to_show() => f.clone(), _ => return Ok(()) };
        let file = format!("{folder}/{n:05}.png");
        let p = self.find(a, |_| true).ok_or("the picture for the screen was never drawn")?;
        self.save(p, &file)?;
        if let Some(b) = self.up.between.iter().find(|b| b.at == a && (b.waits || b.given)).map(|b| b.pic) { let folder = format!("{folder}/between"); let _ = std::fs::create_dir_all(&folder); self.save(b, &format!("{folder}/{n:05}.png"))?; }
        // BB_FLOW=1: also what ours is made from, as plain bytes: the last two scenes, and motion with distance (four half-size floats)
        if let (Some((scenes, flows, calm)), true) = (self.up.layer.as_ref().map(|l| (l.scenes, l.flows, l.calm)), std::env::var_os("BB_FLOW").is_some()) {
            let folder = format!("{folder}/flow"); let _ = std::fs::create_dir_all(&folder);
            let _ = std::fs::write(format!("{folder}/{n:05}-title.raw"), self.up.title.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>());
            for (k, p) in [("scene-before", scenes[0]), ("scene", scenes[1]), ("flow-before", flows[0]), ("flow", flows[1]), ("flow-calm", calm)] { self.save(p, &format!("{folder}/{n:05}-{k}.raw"))?; }
        }
        // and as our own stretch put it into the window
        if let (Some((q, _)), true) = (self.stretches.2, self.stretches.1 > 26) { let folder = format!("{folder}/window"); let _ = std::fs::create_dir_all(&folder); self.save(q, &format!("{folder}/{n:05}.png"))?; }
        Ok(())
    }
    /// BB_ODD=PICTURE: from that number on each picture is made small and compared with those around it. One that looks like neither the ones before nor those
    /// after, though these are alike, is told (`ODD`) and saved small. So a fault of a single picture is found among thousands.
    fn odd(&mut self, a: u64, n: u64) -> Res<()> {
        static FROM: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
        if n < *FROM.get_or_init(|| std::env::var("BB_ODD").ok().and_then(|v| v.parse().ok()).unwrap_or(u64::MAX)) { return Ok(()); }
        const W: u32 = 480; const H: u32 = 270;
        let Some(p) = self.find(a, |_| true) else { return Ok(()) };
        self.whole(p)?;
        let small = match self.small.0 { Some(k) => k, None => { let k = self.new_pic(1, W, H, 1, 1, 1, FORMAT_R8G8B8A8_UNORM, None, W, 0, 0)?; self.small.0 = Some(k); k } };
        self.close(); self.g.begin()?; self.g.barrier();
        let part = ImageSubresourceLayers { aspect_mask: IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() };
        let x = &self.pics[p]; let (w, h) = points(x.width, x.height, x.big);
        let b = ImageBlit { src_subresource: part, src_offsets: [Offset3D::default(), Offset3D { x: w as i32, y: h as i32, z: 1 }], dst_subresource: part, dst_offsets: [Offset3D::default(), Offset3D { x: W as i32, y: H as i32, z: 1 }] };
        unsafe { (self.g.c.cmd_blit_image)(self.g.commands(), x.image, IMAGE_LAYOUT_GENERAL, self.pics[small].image, IMAGE_LAYOUT_GENERAL, 1, &b, FILTER_LINEAR) };
        self.g.barrier();
        let place = self.g.room((W * H * 4) as u64).ok_or("no room")?;
        let c = BufferImageCopy { buffer_offset: place, image_subresource: part, image_extent: Extent3D { width: W, height: H, depth: 1 }, ..Default::default() };
        unsafe { (self.g.c.cmd_copy_image_to_buffer)(self.g.commands(), self.pics[small].image, IMAGE_LAYOUT_GENERAL, self.g.own.buffer, 1, &c) };
        let seen = self.g.own.seen + place;
        self.finish()?;
        let now = unsafe { std::slice::from_raw_parts(seen as *const u8, (W * H * 4) as usize) }.to_vec();
        let l = &mut self.small.1;
        l.push_back((n, now)); if l.len() > 9 { l.pop_front(); }
        let far = |a: &[u8], b: &[u8]| a.iter().zip(b).step_by(13).map(|(a, b)| a.abs_diff(*b) as u64).sum::<u64>() as f64 / (a.len() / 13) as f64;
        for gap in [1, 2, 4] {
            if l.len() <= 2 * gap { break; }
            let (a, m, b) = (&l[l.len() - 1 - 2 * gap], &l[l.len() - 1 - gap], &l[l.len() - 1]);
            let (x, y, z) = (far(&a.1, &m.1), far(&m.1, &b.1), far(&a.1, &b.1));
            if x.min(y) > 3.0 && x.min(y) > 2.5 * (z + 0.5) && self.small.2 < 40 {
                self.small.2 += 1;
                println!("ODD   picture {}: {x:.1} from {}, {y:.1} from {}, those {z:.1} from each other", m.0, a.0, b.0);
                if let Some((folder, _)) = &self.shot { let _ = std::fs::create_dir_all(format!("{folder}/odd"));
                    for (n, d) in [a, m, b] { let mut rows = vec![]; for r in d.chunks((W * 4) as usize) { rows.push(0); for q in r.chunks(4) { rows.extend(&q[..3]); } } let _ = std::fs::write(format!("{folder}/odd/{n:05}.png"), png(W, H, &rows)); } }
                break;
            }
        }
        Ok(())
    }
    fn stepped(&mut self, r: &Regs, w: &Work) -> Res<()> {
        let now = self.inside.clone().unwrap_or_default();
        if now != self.step.1 && !now.is_empty() {
            let before = std::mem::replace(&mut self.step.1, now.clone());
            let folder = self.shot.as_ref().map_or("logs".into(), |s| s.0.clone());
            let only: Option<Vec<u32>> = std::env::var("BB_FORM").ok().map(|v| v.split(',').filter_map(|n| n.parse().ok()).collect()); // BB_FORM=37,44: of the steps only pictures of these Vulkan forms
            for (k, p) in before.iter().enumerate().filter(|x| *x.1 != 0) { if only.as_ref().is_some_and(|f| !f.contains(&self.pics[(*p & 0xf_ffff) as usize - 1].format)) { continue; } if let Err(e) = self.save((*p & 0xf_ffff) as usize - 1, &format!("{folder}/step{:03}_{k}_{:x}.png", self.step.0, self.pics[(*p & 0xf_ffff) as usize - 1].at)) { println!("STEP  not saved: {e}"); } }
            self.step.0 += 1;
        }
        let c = &r.context;
        if let Work::Dispatch { .. } = w { println!("STEP  compute numbers {:x?}", &c_user(r)); }
        println!("STEP  {} {w:?} by pixel {:x} vertex {:x} compute {:x} targets {:x?} mask {:x} depth {:x} control {:x} z {:x}/{:x} s {:x}/{:x} blend {:x} cull {:x} view {:?}", self.step.0, r.sh[8], r.sh[0x48], r.sh[0x20c], now.iter().map(|p| if *p == 0 { 0 } else { self.pics[(*p & 0xf_ffff) as usize - 1].at }).collect::<Vec<_>>(),
            c[0x8e], c[0x200], c[0], c[0x10], c[0x12], c[0x11], c[0x13], c[0x1e0], c[0x205], (0x10f..0x115).map(|k| fl(c[k])).collect::<Vec<_>>());
        Ok(())
    }
    /// Any picture as a PNG. Those with more than eight bits are made as bright as fits, depth goes from its least to its greatest value.
    fn save(&mut self, p: usize, file: &str) -> Res<()> {
        self.whole(p)?;
        self.finish()?;
        self.g.used = 0;
        self.g.begin()?;
        let x = &self.pics[p];
        let ((w, h), image, f) = (points(x.width, x.height, x.big), x.image, x.format);
        let deep = gfx::aspect(f) != IMAGE_ASPECT_COLOR_BIT;
        let size = if deep { 4 } else { size_of_form(f) } as usize;
        if pressed(f) { return Err(format!("a picture of the form {f} cannot be saved yet")); }
        let place = self.g.room(w as u64 * h as u64 * size as u64).ok_or("no room")?;
        let c = BufferImageCopy { buffer_offset: place, image_subresource: ImageSubresourceLayers { aspect_mask: if deep { IMAGE_ASPECT_DEPTH_BIT } else { IMAGE_ASPECT_COLOR_BIT }, layer_count: 1, ..Default::default() }, image_extent: Extent3D { width: w, height: h, depth: 1 }, ..Default::default() };
        unsafe { (self.g.c.cmd_copy_image_to_buffer)(self.g.commands(), image, IMAGE_LAYOUT_GENERAL, self.g.own.buffer, 1, &c) };
        self.g.end()?;
        let m = unsafe { std::slice::from_raw_parts((self.g.own.seen + place) as *const u8, w as usize * h as usize * size) };
        if file.ends_with(".raw") { return std::fs::write(file, m).map_err(|e| format!("{file}: {e}")); }
        let half = |b: &[u8]| { let v = u16::from_le_bytes([b[0], b[1]]) as u32; let (e, k) = (v >> 10 & 31, v & 1023); let a = if e == 0 { k as f32 / 16_777_216.0 } else { f32::from_bits((e + 112) << 23 | k << 13) }; if v >> 15 != 0 { -a } else { a } };
        let small = |v: u32, bits: u32| { let (e, k) = (v >> bits & 31, v & ((1 << bits) - 1)); if e == 0 { k as f32 / (1u32 << (14 + bits)) as f32 } else { f32::from_bits((e + 112) << 23 | k << (23 - bits)) } };
        let whole = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        let light = |q: &[u8]| -> Option<[f32; 3]> { Some(match f {
            _ if deep => [f32::from_bits(whole(q)); 3],
            FORMAT_R16G16B16A16_SFLOAT => [half(q), half(&q[2..]), half(&q[4..])], FORMAT_R16G16_SFLOAT => [half(q), half(&q[2..]), 0.0], FORMAT_R16_SFLOAT => [half(q); 3], FORMAT_R32_SFLOAT => [f32::from_bits(whole(q)); 3],
            FORMAT_B10G11R11_UFLOAT_PACK32 => { let v = whole(q); [small(v & 0x7ff, 6), small(v >> 11 & 0x7ff, 6), small(v >> 22, 5)] }
            _ => return None }) };
        let mut rows = vec![];
        if m.chunks(size).next().and_then(light).is_some() {
            let v: Vec<[f32; 3]> = m.chunks(size).map(|q| light(q).unwrap()).collect();
            let mut all: Vec<f32> = v.iter().step_by(1 + v.len() / 100_000).flatten().copied().filter(|x| x.is_finite()).collect();
            all.sort_by(f32::total_cmp);
            let (least, most) = if all.is_empty() { (0.0, 1.0) } else { (if deep { all[0] } else { 0.0 }, all[(all.len() - 1) * if deep { 100 } else { 99 } / 100].max(1e-6)) };
            println!("      {file}: from {} to {}, shown up to {most}", all.first().unwrap_or(&0.0), all.last().unwrap_or(&0.0));
            for y in 0..h as usize { rows.push(0); for q in &v[y * w as usize..][..w as usize] { rows.extend(q.map(|x| (((x - least) / (most - least).max(1e-9)).clamp(0.0, 1.0).powf(if deep { 1.0 } else { 1.0 / 2.2 }) * 255.0) as u8)); } }
        } else {
            let blue = matches!(f, FORMAT_B8G8R8A8_UNORM | FORMAT_B8G8R8A8_SRGB);
            for y in 0..h as usize { rows.push(0); for q in m[y * w as usize * size..][..w as usize * size].chunks(size) { rows.extend(if size < 3 { [q[0]; 3] } else if blue { [q[2], q[1], q[0]] } else { [q[0], q[1], q[2]] }); } }
        }
        std::fs::write(file, png(w, h, &rows)).map_err(|e| e.to_string())?;
        println!("SHOT  {file} after {:.1} s", crate::ours::world().began.elapsed().as_secs_f32());
        Ok(())
    }
}
/// Where pictures that only our own programs use are listed. 1 is for scratch pictures that any draw may borrow.
const OURS: u64 = 2;
/// Whether a pressed form holds colours by the curve of sRGB.
fn srgb(f: u32) -> bool { matches!(f, FORMAT_BC1_RGB_SRGB_BLOCK | FORMAT_BC1_RGBA_SRGB_BLOCK | FORMAT_BC2_SRGB_BLOCK | FORMAT_BC3_SRGB_BLOCK | FORMAT_BC7_SRGB_BLOCK) }
/// The same form without the curve of sRGB: no card writes that from a program.
fn plain(f: u32) -> u32 { match f { FORMAT_R8_SRGB => FORMAT_R8_UNORM, FORMAT_R8G8_SRGB => FORMAT_R8G8_UNORM, FORMAT_R8G8B8A8_SRGB => FORMAT_R8G8B8A8_UNORM, FORMAT_B8G8R8A8_SRGB => FORMAT_B8G8R8A8_UNORM, f => f } }
/// Only views of the same family are allowed; the pressed forms stand in pairs in Vulkan's list.
fn family(f: u32) -> u32 { if pressed(f) { 1 + (f - FORMAT_BC1_RGB_UNORM_BLOCK) / 2 } else { 0 } }
/// A float of half the size, and back. Too small becomes nothing, too large infinite; the rest is rounded to the nearest.
fn to_half(f: f32) -> u16 {
    let (sign, a) = ((f.to_bits() >> 16 & 0x8000) as u16, f.abs());
    if a.is_nan() { return sign | 0x7e00; }
    if a >= 65520.0 { return sign | 0x7c00; }
    if a < 1.0 / 16384.0 { return sign | (a * 16777216.0).round_ties_even() as u16; }
    let e = (a.to_bits() >> 23) as i32 - 127;
    sign | (((e + 15) as u32 * 1024) + ((a / 2f32.powi(e) - 1.0) * 1024.0).round_ties_even() as u32) as u16
}
fn from_half(v: u16) -> f32 {
    let (e, m) = ((v >> 10 & 31) as i32, (v & 1023) as f32);
    let a = match e { 0 => m / 16777216.0, 31 if m == 0.0 => f32::INFINITY, 31 => f32::NAN, _ => (1.0 + m / 1024.0) * 2f32.powi(e - 15) };
    if v >> 15 == 1 { -a } else { a }
}
#[test]
fn halves() {
    for v in 0..=u16::MAX { if v >> 10 & 31 != 31 || v & 1023 == 0 { assert_eq!(to_half(from_half(v)), v); } }
    assert_eq!((to_half(1.0), to_half(-2.0), to_half(65504.0), to_half(1e6), to_half(0.1)), (0x3c00, 0xc000, 0x7bff, 0x7c00, 0x2e66));
}
fn size_of_form(f: u32) -> u32 {
    static ALL: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| (0..256).map(|f| size_of(f) as u8).collect()).get(f as usize).map_or_else(|| size_of(f), |s| *s as u32)
}
fn size_of(f: u32) -> u32 {
    match f { FORMAT_B8G8R8A8_UNORM | FORMAT_B8G8R8A8_SRGB | FORMAT_A2R10G10B10_UNORM_PACK32 | FORMAT_D32_SFLOAT => 4, FORMAT_D32_SFLOAT_S8_UINT => 4, _ => { for d in 1..42 { for n in [0, 1, 4, 5, 7, 9] { if let Some((x, s, _)) = format(d, n) { if x == f { return s; } } } } 4 } }
}
/// A quick look whether memory has changed: all of a piece up to 1 MB, every eighth part of a larger one.
fn look(m: &[u8]) -> u64 {
    if m.len() % 32 == 0 && m.len() <= 1 << 20 { return quick(m); }
    let step = if m.len() <= 1 << 20 { 8 } else { 64 };
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut k = 0;
    while k + 8 <= m.len() { h = (h ^ u64::from_le_bytes(m[k..k + 8].try_into().unwrap())).wrapping_mul(0x100_0000_01b3).rotate_left(23); k += step; }
    h | 1
}
/// The same at 64 places only.
/// All of a block, four words at a time.
/// Eight places of a block.
fn spot(k: usize) -> usize { k * 8192 + (k * 1160 & 0x1ff8) }
/// Asks the memory for them, without waiting. Nothing is read, so the place need not even be there.
fn ahead(block: u64) { for k in 0..8 { unsafe { std::arch::x86_64::_mm_prefetch::<{ std::arch::x86_64::_MM_HINT_T0 }>((block + spot(k) as u64) as *const i8) } } }
fn spots(m: &[u8]) -> u64 { (0..8).fold(1u64, |h, k| { let at = spot(k); (h ^ u64::from_le_bytes(m[at..at + 8].try_into().unwrap())).wrapping_mul(0x100_0000_01b3).rotate_left(23) }) }
fn quick(m: &[u8]) -> u64 {
    let mut h = [0xcbf2_9ce4_8422_2325u64, 0x9e37_79b9_7f4a_7c15, 0xc2b2_ae3d_27d4_eb4f, 0x1656_67b1_9e37_79f9];
    for c in m.chunks_exact(32) { for k in 0..4 { h[k] = (h[k] ^ u64::from_le_bytes(c[8 * k..8 * k + 8].try_into().unwrap())).wrapping_mul(0x9e37_79b1_85eb_ca87).rotate_left(29); } }
    h.iter().fold(1, |a: u64, b| (a ^ b).wrapping_mul(0x100_0000_01b3).rotate_left(23)) | 1
}
fn glance(m: &[u8]) -> u64 {
    let step = (m.len() / 64).max(8) & !7;
    (0..m.len() / step).filter_map(|k| m.get(k * step..k * step + 8)).fold(1, |h, w| (h ^ u64::from_le_bytes(w.try_into().unwrap())).wrapping_mul(0x100_0000_01b3).rotate_left(23))
}
/// A PNG without pressing: our own, as no library is used.
pub fn png(w: u32, h: u32, rows: &[u8]) -> Vec<u8> {
    let table: Vec<u32> = (0..256u32).map(|n| (0..8).fold(n, |c, _| if c & 1 == 1 { 0xedb8_8320 ^ c >> 1 } else { c >> 1 })).collect();
    let mut o = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut part = |name: &[u8], d: &[u8]| { o.extend((d.len() as u32).to_be_bytes()); let a = o.len(); o.extend(name); o.extend(d); let c = !o[a..].iter().fold(u32::MAX, |c, b| table[(c as u8 ^ b) as usize] ^ c >> 8); o.extend(c.to_be_bytes()); };
    let mut head = vec![]; head.extend(w.to_be_bytes()); head.extend(h.to_be_bytes()); head.extend([8, 2, 0, 0, 0]);
    part(b"IHDR", &head);
    let mut z = vec![0x78, 1];
    let n = rows.chunks(65535).count();
    for (k, c) in rows.chunks(65535).enumerate() { z.push((k + 1 == n) as u8); z.extend((c.len() as u16).to_le_bytes()); z.extend((!(c.len() as u16)).to_le_bytes()); z.extend(c); }
    let (mut a, mut b) = (1u32, 0u32);
    for c in rows.chunks(5552) { for v in c { a += *v as u32; b += a; } a %= 65521; b %= 65521; }
    z.extend((b << 16 | a).to_be_bytes());
    part(b"IDAT", &z);
    part(b"IEND", &[]);
    o
}

#[cfg(test)]
mod shapes {
    #[test]
    fn fills_and_what_covers_them() {
        let mut b = [0u8; 6];
        use super::{covered, pattern};
        pattern(&mut b, 14, [0x0403_0201, 0x0807_0605]);
        assert_eq!(b, [7, 8, 1, 2, 3, 4]);
        let known = [(100, 50), (150, 50)];
        assert!(covered([(90, 200)].into_iter(), &known, 100, 100)); // only what lies within counts
        assert!(covered([(0, 50)].into_iter(), &[], 100, 100));
        assert!(!covered([(90, 200)].into_iter(), &known, 100, 101));
        assert!(!covered([(120, 10), (99, 2)].into_iter(), &known, 99, 20));
    }
    /// The fade to black as it was seen: a black shape with the corners of the whole picture. One that ends before a side does not count.
    #[test]
    fn a_fade_covers_all() {
        let rows = [3.0536416e-5, 0.0, 0.0, 2.3841858e-7, 0.0, -3.0550975e-5, 0.0, -9.262562e-5f32];
        let list = |r: f32| [[-32733.0, -32707.0], [32748.0, -32736.0], [r, 29363.0], [2167.0, 32723.0f32]].iter().flat_map(|c| [c[0].to_bits(), c[1].to_bits(), 0xff00_0000, 0]).collect::<Vec<_>>();
        assert!(super::covers(&rows, &list(32746.0)));
        let mut small = list(32746.0); small[4] = 20000f32.to_bits(); small[8] = 20000f32.to_bits();
        assert!(!super::covers(&rows, &small));
        // the same list read one place too early is colours
        let mut off = list(32746.0); off.rotate_right(2);
        assert!(!super::covers(&rows, &off));
    }
}
