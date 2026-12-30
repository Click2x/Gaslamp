// SPDX-License-Identifier: GPL-3.0-or-later
//! Rays through the picture's own world. While the title draws its objects, its programs also write down where each corner went
//! (`Ask::record`): everything it draws for this picture, people with bones too, as triangles, with nothing known about the objects.
//! What the title does not draw, such as things behind the camera, no ray can find. Corners are kept as the camera's x, y and
//! distance; one stretch across and down, which the title's own numbers give, makes true lengths of that.
use crate::{gfx::{self, at, ok, Gfx, Piece}, pen::{Pen, V}, vk::*};

use std::collections::HashMap;
type Res<T> = Result<T, String>;
/// Room for corners: 12 bytes each.
const ROOM: u64 = 96 << 20;

/// The title's program for the shade in corners (as `upscale::MOVES`), and where, among the words it loads, the camera's numbers stand.
pub const SHADE: u64 = 0x0420_d7ba_85cf_8362;
/// The same with the shade of the picture before mixed in: the Hunter's Dream and the Lecture Building have this one. It loads four more words
/// before the camera's turn, and reads the same two pictures first.
pub const SHADE_MIXED: u64 = 0x0348_5c76_54b9_65a8;
/// Its first program of light: it reads, one after the other, gloss, depth, direction, mirror colour, shade, the light of the surroundings, and
/// a picture of reflections. In the rooms seen so far that last one is a single empty point; ours goes there, and the title weighs it by its own law.
pub const FIRST: u64 = 0x4bf9_0cb4_7d81_b9e3;
/// Which of the things it needs that picture is.
pub const SLOT: usize = 9;
/// The program that puts light, fog and all solid things together: what is seen in a mirror is taken from there, one picture later.
pub const WHOLE: u64 = 0x98d05afdcbce38f7;
pub const CAMERA: usize = 8;
pub const TURN: usize = 48;
pub const TURN_MIXED: usize = 52;

/// What the camera is: how wide it opens across and down, two numbers that make a distance of a depth, and which way it looks.
#[derive(Clone, Copy, Default, Debug)]
pub struct Camera { pub open: [f32; 2], pub far: [f32; 2], /** where the world's middle lies, as the camera sees it */ pub place: [f32; 3], /** its rows turn what the world has into what the camera sees */ pub turn: [[f32; 3]; 3] }
impl Camera {
    /// The turn and then the step from what this camera sees to what `old` saw. Worked out finely: the places are large numbers.
    pub fn to(&self, old: &Camera) -> ([[f64; 3]; 3], [f64; 3]) {
        let f = |x: f32| x as f64;
        let same = self.turn == old.turn;
        let turn: [[f64; 3]; 3] = std::array::from_fn(|r| std::array::from_fn(|c| if same { (r == c) as u32 as f64 } else { (0..3).map(|k| f(old.turn[r][k]) * f(self.turn[c][k])).sum() }));
        (turn, std::array::from_fn(|r| f(old.place[r]) - (0..3).map(|k| turn[r][k] * f(self.place[k])).sum::<f64>()))
    }
    /// From the numbers of the program for the corners' shade.
    pub fn from(n: &[f32], turn: usize) -> Option<Camera> {
        let m = n.get(CAMERA..CAMERA + 16)?;
        let t = n.get(turn..turn + 12)?;
        let row = |k: usize| [t[4 * k], t[4 * k + 1], t[4 * k + 2]];
        let long = |r: [f32; 3]| (r.iter().map(|x| x * x).sum::<f32>() - 1.0).abs() < 0.01;
        // the camera must be a plain one, or nothing is known
        (m[0] > 0.0 && m[5] > 0.0 && (m[11] - 1.0).abs() < 1e-3 && m[14] < 0.0 && (0..3).all(|k| long(row(k)))).then(|| Camera { open: [m[0], m[5]], far: [m[14], m[15]], place: [t[3], t[7], t[11]], turn: [row(0), row(1), row(2)] })
    }
}

struct Store { piece: Piece, size: u64, handle: u64, card: u64 }
/// An object that stands still is made ready for rays once, as the camera of that picture saw it, and then moved along with the camera.
/// The key names all that says where its corners go, but for the camera: one that moves has another key in each picture.
struct Thing { used: u64, /** in which list, and in how many pictures in a row it was drawn */ list: u64, times: u32, made: Option<Made> }
struct Made { handle: u64, card: u64, block: usize, at: u64, size: u64, triangles: u32, camera: Camera }
struct Block { piece: Piece, size: u64, room: gfx::Shared }
/// Smaller objects are made anew each time, all together.
const SMALL: u32 = 64;
/// A still object not drawn for so many pictures goes.
const AGE: u64 = 60;
/// How much room to work on is taken at once for still objects; those that need more come after each other.
const WORK: u64 = 24 << 20;
/// BB_AGAIN=1, a test: the corners of kept objects are written down again in each picture all the same, and compared with those kept.
#[derive(Default)]
struct Check { /** key, place in the list of corners, how many */ asked: Vec<(u64, u64, u32)>, had: HashMap<u64, (Camera, Vec<[f32; 3]>)>, camera: Camera, said: u32 }
fn checked() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var_os("BB_AGAIN").is_some()) }
impl Check {
    /// `used` bytes of corners lie at `seen`. What nobody wrote is 0.
    fn look(&mut self, seen: u64, used: u64, built: bool) {
        let all = unsafe { std::slice::from_raw_parts_mut(seen as *mut [f32; 3], (used / 12) as usize) };
        for (k, at, n) in self.asked.drain(..) {
            let now = &all[(at / 12) as usize..][..n as usize];
            if !built { continue; }
            if now.iter().all(|c| *c == [0.0; 3]) { crate::gpu::count("kept objects not drawn this time"); continue; }
            let Some((then, had)) = self.had.get(&k) else { self.had.insert(k, (self.camera, now.to_vec())); continue };
            let (rows, open) = (moved(then, &self.camera), self.camera.open);
            let mut worst = 0f32;
            for (a, b) in had.iter().zip(now) {
                if *b == [0.0; 3] && *a == [0.0; 3] { continue; }
                let x: [f32; 3] = std::array::from_fn(|r| (0..3).map(|c| rows[r][c] * a[c]).sum::<f32>() + rows[r][3]);
                let y = [b[0] * open[0], b[1] * open[1], b[2]];
                let far = (0..3).map(|r| (x[r] - y[r]).abs()).fold(0.0, f32::max) / y.iter().fold(10.0, |m: f32, v| m.max(v.abs())) * 10.0;
                worst = worst.max(if far.is_nan() { f32::MAX } else { far });
            }
            crate::gpu::count("kept objects compared");
            if worst > 0.03 { crate::gpu::count("kept objects in the WRONG place"); self.said += 1; if self.said <= 60 { println!("WRONG  kept object {k:x}, {n} corners: {worst} away"); } }
        }
        all.fill([0.0; 3]);
        if self.had.len() > 6000 { self.had.clear(); }
    }
}
#[derive(Default)]
pub struct Rays {
    check: Check, /** the camera of the list */ eye: u64,
    points: Option<Piece>, used: u64,
    /// what moves, or may
    shapes: Vec<AccelerationStructureGeometryKHR>, ranges: Vec<AccelerationStructureBuildRangeInfoKHR>,
    things: HashMap<u64, Thing>,
    /// still ones of this picture that are there already, and those that are made for the first time
    there: Vec<u64>, new: Vec<(u64, AccelerationStructureGeometryKHR, AccelerationStructureBuildRangeInfoKHR)>,
    blocks: Vec<Block>, /** a structure, its block, place and size, and since which picture it is not needed */ left: Vec<(u64, usize, u64, u64, u64)>,
    /// the list was turned into what rays search: the next object begins a new one
    built: bool,
    /// in which picture the list was begun, and in which it was made into that. The count of pictures may go on in the middle of one, so one more is no fault
    begun: u64, made: u64, /** the lists so far, by which two of them are told apart where the count of pictures cannot */ list: u64,
    /// how many times it was made: once for each picture, so this tells pictures apart where the count of pictures cannot
    pub scenes: u64,
    low: Option<Store>, top: Option<Store>, scratch: Option<(Piece, u64)>,
    /// smaller ones from before, until the card is done with them: a buffer, its size, what lies in it, and since which picture
    old: Vec<(Piece, u64, u64, u64)>,
    /// where the finished structure lies on the card
    pub ready: Option<u64>,
    pub shade: Option<(u64, u64, usize)>,
    pub mirror: Option<Mirror>,
}
/// For reflections: our programs; the finished scene of the last picture with its distances; rays' first answer; the picture for the title.
pub struct Mirror { pub trace: u64, pub smooth: u64, pub keep: u64, pub scene: usize, pub mid: usize, /** this picture's answer and the one before, in turns */ pub out: [usize; 2], /** the camera of that scene, and in which picture it was kept */ pub camera: Camera, pub kept: u64, /** for which of `Rays::scenes` the answer was made */ pub ready: u64 }
/// What becomes of an object that rays are to find: its corners are to be written there, or it is there already, or there is no room.
pub enum Added { Write(u64), There, Full }

/// The place of a thing made under `then` for the camera `now`, as three rows of four; its corners are across, down and distance.
fn moved(then: &Camera, now: &Camera) -> [[f32; 4]; 3] {
    let (turn, step) = then.to(now);
    let open = [then.open[0] as f64, then.open[1] as f64, 1.0];
    std::array::from_fn(|r| std::array::from_fn(|c| if c < 3 { turn[r][c] * open[c] } else { step[r] } as f32))
}

type Shape = AccelerationStructureGeometryKHR;
fn info(kind: u32, shapes: *const Shape, n: usize, how: u32) -> AccelerationStructureBuildGeometryInfoKHR { AccelerationStructureBuildGeometryInfoKHR { type_: kind, flags: how, mode: BUILD_ACCELERATION_STRUCTURE_MODE_BUILD_KHR, geometry_count: n as u32, p_geometries: shapes as u64, ..Default::default() } }
fn need(g: &Gfx, i: &AccelerationStructureBuildGeometryInfoKHR, counts: &[u32]) -> AccelerationStructureBuildSizesInfoKHR { let mut s = AccelerationStructureBuildSizesInfoKHR::default(); unsafe { (g.c.get_acceleration_structure_build_sizes_khr)(g.device, ACCELERATION_STRUCTURE_BUILD_TYPE_DEVICE_KHR, i, counts.as_ptr(), &mut s) }; s }
fn structure(g: &Gfx, buffer: u64, offset: u64, size: u64, kind: u32) -> Res<(u64, u64)> {
    let i = AccelerationStructureCreateInfoKHR { buffer, offset, size, type_: kind, ..Default::default() };
    let mut handle = 0;
    ok(unsafe { (g.c.create_acceleration_structure_khr)(g.device, &i, std::ptr::null(), &mut handle) }, "room for what rays search")?;
    let i = AccelerationStructureDeviceAddressInfoKHR { acceleration_structure: handle, ..Default::default() };
    Ok((handle, unsafe { (g.c.get_acceleration_structure_device_address_khr)(g.device, &i) }))
}

impl Rays {
    /// Room for `n` corners of one object, whose numbers of corners lie at `index` on the card. `key` names it if it may stand still.
    /// `eye` tells one camera from another. All of a list must be seen by one: if a picture got no light (its program was not ready), its objects
    /// would otherwise stay in the list of the next one, and after a cut lie where that camera never saw them, still ones for good.
    pub fn add(&mut self, g: &Gfx, eye: u64, key: Option<u64>, index: u64, wide: bool, count: u32, n: u32, frame: u64) -> Added {
        // a list that nothing used (a loading screen, say) must not go on growing
        let other = eye != 0 && self.eye != 0 && eye != self.eye;
        if other && !self.built { crate::gpu::count("lists for rays left, as another picture began"); }
        if eye != 0 { self.eye = eye; }
        if self.built || other || self.begun + 1 < frame { if let Some(p) = self.points.filter(|_| checked()) { self.check.look(p.seen, self.used, self.built); } self.begun = frame; self.list += 1; self.built = false; self.used = 0; self.shapes.clear(); self.ranges.clear(); self.there.clear(); self.new.clear(); self.ready = None; }
        let mut still = None;
        if let Some(k) = key.filter(|_| count / 3 >= SMALL) {
            let list = self.list;
            let t = self.things.entry(k).or_insert(Thing { used: 0, list: 0, times: 0, made: None });
            // the very same thing drawn once more in this picture
            if t.list == list { return Added::There; }
            t.times = if t.list + 1 == list { t.times + 1 } else { 0 };
            (t.used, t.list) = (frame, list);
            if t.made.is_some() {
                self.there.push(k);
                if let Some(p) = self.points.filter(|_| checked() && self.used + n as u64 * 12 <= ROOM) { self.check.asked.push((k, self.used, n)); self.used += n as u64 * 12; return Added::Write(p.card + self.used - n as u64 * 12); }
                return Added::There;
            }
            if t.times >= 1 { still = Some(k); }
        }
        if self.points.is_none() { self.points = g.buffer(ROOM, checked()).ok(); }
        let Some(points) = self.points else { return Added::Full };
        let at_ = points.card + self.used;
        if self.used + n as u64 * 12 > ROOM || count < 3 { return Added::Full; }
        if let Some(k) = still.filter(|_| checked()) { self.check.asked.push((k, self.used, n)); }
        self.used += n as u64 * 12;
        let word = |a| DeviceOrHostAddressConstKHR { device_address: a };
        let t = AccelerationStructureGeometryTrianglesDataKHR { vertex_format: FORMAT_R32G32B32_SFLOAT, vertex_data: word(at_), vertex_stride: 12, max_vertex: n - 1, index_type: if wide { INDEX_TYPE_UINT32 } else { INDEX_TYPE_UINT16 }, index_data: word(index), ..Default::default() };
        let shape = AccelerationStructureGeometryKHR { geometry_type: GEOMETRY_TYPE_TRIANGLES_KHR, geometry: AccelerationStructureGeometryDataKHR { triangles: t }, flags: GEOMETRY_OPAQUE_BIT_KHR, ..Default::default() };
        let range = AccelerationStructureBuildRangeInfoKHR { primitive_count: count / 3, ..Default::default() };
        match still { Some(k) => self.new.push((k, shape, range)), None => { self.shapes.push(shape); self.ranges.push(range); } }
        Added::Write(at_)
    }
    /// What rays of this picture search, once it is built.
    pub fn world(&self, frame: u64) -> Option<u64> { self.ready.filter(|_| self.built && frame <= self.made + 1) }
    pub fn objects(&self) -> usize { self.shapes.len() + self.there.len() + self.new.len() }
    pub fn triangles(&self) -> u32 { self.ranges.iter().chain(self.new.iter().map(|x| &x.2)).map(|r| r.primitive_count).sum::<u32>() + self.there.iter().filter_map(|k| self.things.get(k)?.made.as_ref()).map(|m| m.triangles).sum::<u32>() }
    fn store(g: &Gfx, had: &mut Option<Store>, old: &mut Vec<(Piece, u64, u64, u64)>, now: u64, kind: u32, size: u64) -> Res<(u64, u64)> {
        if had.as_ref().is_none_or(|s| s.size < size) {
            let size = size + size / 4;
            let piece = g.buffer(size, false)?;
            let (handle, card) = structure(g, piece.buffer, 0, size, kind)?;
            if let Some(s) = had.take() { old.push((s.piece, s.size, s.handle, now)); }
            *had = Some(Store { piece, size, handle, card });
        }
        let s = had.as_ref().unwrap();
        Ok((s.handle, s.card))
    }
    /// Room for a still thing in one of the blocks; a very large one has a block of its own.
    fn room(&mut self, g: &Gfx, size: u64) -> Res<(usize, u64)> {
        if size <= gfx::SHARED / 4 {
            for (k, b) in self.blocks.iter_mut().enumerate().filter(|b| b.1.size == gfx::SHARED) { if let Some(a) = b.room.take(size, 256) { return Ok((k, a)); } }
        }
        let (all, own) = if size <= gfx::SHARED / 4 { (gfx::SHARED, false) } else { (size + (size == gfx::SHARED) as u64 * 256, true) };
        let mut b = Block { piece: g.buffer(all, false)?, size: all, room: gfx::Shared::new() };
        if !own { b.room.take(size, 256); }
        let k = match self.blocks.iter().position(|b| b.size == 0) { Some(k) => { self.blocks[k] = b; k } None => { self.blocks.push(b); self.blocks.len() - 1 } };
        Ok((k, 0))
    }
    /// What nobody needs any more, once the card is done with it: each picture ends with a wait for the card.
    fn tidy(&mut self, g: &Gfx, frame: u64) {
        self.old.retain(|o| { let stays = o.3 + 4 >= frame; if !stays { if o.2 != 0 { unsafe { (g.c.destroy_acceleration_structure_khr)(g.device, o.2, std::ptr::null()) }; } g.drop_buffer(o.0, o.1); } stays });
        let left = &mut self.left;
        self.things.retain(|_, t| { let stays = t.used + if t.made.is_some() { AGE } else { 4 } >= frame; if !stays { if let Some(m) = t.made.take() { left.push((m.handle, m.block, m.at, m.size, frame)); } } stays });
        let blocks = &mut self.blocks;
        self.left.retain(|l| { let stays = l.4 + 4 >= frame; if !stays {
            unsafe { (g.c.destroy_acceleration_structure_khr)(g.device, l.0, std::ptr::null()) };
            let b = &mut blocks[l.1];
            if b.size == gfx::SHARED { b.room.give(l.2, l.3); }
            if b.size != gfx::SHARED || b.room.empty() { g.drop_buffer(b.piece, b.size); b.size = 0; }
        } stays });
    }
    /// Makes what rays search out of all objects so far. The line of commands is open, and nothing is being drawn.
    pub fn build(&mut self, g: &mut Gfx, camera: &Camera, frame: u64) -> Res<Option<u64>> {
        if self.built { return Ok(self.world(frame)); }
        if self.objects() == 0 || self.begun + 1 < frame { return Ok(None); }
        (self.built, self.made) = (true, frame);
        self.scenes += 1;
        self.check.camera = *camera;
        self.tidy(g, frame);
        const LOW: u32 = ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL_KHR;
        const GOOD: u32 = BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_TRACE_BIT_KHR;
        let step = |n: u64| n.next_multiple_of(256);
        // what moves, all in one
        let counts: Vec<u32> = self.ranges.iter().map(|r| r.primitive_count).collect();
        let mut low = info(LOW, self.shapes.as_ptr(), self.shapes.len(), GOOD);
        let mut things: Vec<(u64, [[f32; 4]; 3])> = vec![];
        let mut work = 0;
        if !self.shapes.is_empty() {
            let a = need(g, &low, &counts);
            let (handle, card) = Self::store(g, &mut self.low, &mut self.old, frame, LOW, a.acceleration_structure_size)?;
            low.dst_acceleration_structure = handle;
            things.push((card, moved(camera, camera)));
            work = step(a.build_scratch_size);
            crate::gpu::most("MB rays search at most", a.acceleration_structure_size >> 20);
            crate::gpu::most("MB to work on while that is made at most", a.build_scratch_size >> 20);
        }
        for k in &self.there { if let Some(m) = self.things.get(k).and_then(|t| t.made.as_ref()) { things.push((m.card, moved(&m.camera, camera))); } }
        // still ones seen for the second time: each by itself, to be kept. In which turn, and where it works
        let new = std::mem::take(&mut self.new);
        let mut jobs: Vec<(AccelerationStructureBuildGeometryInfoKHR, usize, u64)> = vec![];
        let (mut turn, mut used) = (0, 0);
        for (k, shape, range) in &new {
            let mut i = info(LOW, shape, 1, GOOD);
            let a = need(g, &i, &[range.primitive_count]);
            let size = step(a.acceleration_structure_size);
            let (block, at_) = self.room(g, size)?;
            let (handle, card) = structure(g, self.blocks[block].piece.buffer, at_, size, LOW)?;
            i.dst_acceleration_structure = handle;
            let n = step(a.build_scratch_size);
            if used > 0 && used + n > WORK { turn += 1; used = 0; }
            jobs.push((i, turn, used));
            used += n; work = work.max(used);
            things.push((card, moved(camera, camera)));
            if let Some(t) = self.things.get_mut(k) { t.made = Some(Made { handle, card, block, at: at_, size, triangles: range.primitive_count, camera: *camera }); }
        }
        // one list of all, each stretched so that lengths are true, and where the camera sees it now
        let place = g.room_near(64 * things.len() as u64).ok_or("no room for our own numbers")?;
        for (k, (card, rows)) in things.iter().enumerate() {
            let mut one = [0u32; 16];
            for (w, x) in one.iter_mut().zip(rows.iter().flatten()) { *w = x.to_bits(); }
            one[12] = 0xff << 24; one[13] = 1 << 24; // both sides count (VK_GEOMETRY_INSTANCE_TRIANGLE_FACING_CULL_DISABLE_BIT_KHR)
            (one[14], one[15]) = (*card as u32, (*card >> 32) as u32);
            unsafe { std::ptr::copy_nonoverlapping(one.as_ptr(), (g.near.seen + place + 64 * k as u64) as *mut u32, 16) };
        }
        let shape = AccelerationStructureGeometryKHR { geometry_type: GEOMETRY_TYPE_INSTANCES_KHR, geometry: AccelerationStructureGeometryDataKHR { instances: AccelerationStructureGeometryInstancesDataKHR { data: DeviceOrHostAddressConstKHR { device_address: g.near.card + place }, ..Default::default() } }, flags: GEOMETRY_OPAQUE_BIT_KHR, ..Default::default() };
        let mut top = info(ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL_KHR, &shape, 1, GOOD);
        let b = need(g, &top, &[things.len() as u32]);
        let (handle2, card2) = Self::store(g, &mut self.top, &mut self.old, frame, ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL_KHR, b.acceleration_structure_size)?;
        let work = work.max(b.build_scratch_size) + 256;
        if self.scratch.as_ref().is_none_or(|s| s.1 < work) { let n = work + work / 4; if let Some(s) = self.scratch.take() { self.old.push((s.0, s.1, 0, frame)); } self.scratch = Some((g.buffer(n, false)?, n)); }
        let scratch = step(self.scratch.as_ref().unwrap().0.card);
        let at_ = |n: u64| DeviceOrHostAddressKHR { device_address: scratch + n };
        crate::gpu::most("thousand triangles for rays at most", self.triangles() as u64 / 1000);
        crate::gpu::most("KB of corners for rays at most", self.used >> 10);
        crate::gpu::most("MB of still objects kept for rays at most", self.blocks.iter().map(|b| b.size).sum::<u64>() >> 20);
        crate::gpu::add("thousand triangles made ready for rays", (counts.iter().sum::<u32>() + new.iter().map(|x| x.2.primitive_count).sum::<u32>()) as u64 / 1000);
        crate::gpu::add("objects made ready for rays", new.len() as u64);
        crate::gpu::add("objects rays know from before", self.there.len() as u64);
        (low.scratch_data, top.scratch_data) = (at_(0), at_(0));
        (top.dst_acceleration_structure, top.src_acceleration_structure) = (handle2, 0);
        for j in &mut jobs { j.0.scratch_data = at_(j.2); }
        g.barrier();
        unsafe {
            if !self.shapes.is_empty() { let r = self.ranges.as_ptr(); (g.c.cmd_build_acceleration_structures_khr)(g.commands(), 1, &low, &r as *const _ as *const _); g.barrier(); }
            for k in 0..=turn {
                let now: Vec<usize> = (0..jobs.len()).filter(|j| jobs[*j].1 == k).collect();
                if now.is_empty() { continue; }
                let infos: Vec<AccelerationStructureBuildGeometryInfoKHR> = now.iter().map(|j| jobs[*j].0).collect();
                let ranges: Vec<*const AccelerationStructureBuildRangeInfoKHR> = now.iter().map(|j| &new[*j].2 as *const _).collect();
                (g.c.cmd_build_acceleration_structures_khr)(g.commands(), infos.len() as u32, infos.as_ptr(), ranges.as_ptr() as *const _);
                g.barrier();
            }
            let one = AccelerationStructureBuildRangeInfoKHR { primitive_count: things.len() as u32, ..Default::default() };
            let r = &one as *const _; (g.c.cmd_build_acceleration_structures_khr)(g.commands(), 1, &top, &r as *const _ as *const _);
        }
        g.barrier();
        self.ready = Some(card2);
        Ok(self.ready)
    }
}

/// What the program for the shade in corners is given.
#[repr(C)]
pub struct Given { pub world: [u32; 2], pub open: [f32; 2], pub far: [f32; 2], pub size: [f32; 2], pub shift: [f32; 2], pub depth: u32, pub face: u32, pub old: u32, pub mid: u32, pub mid_read: u32, pub out: u32, pub turn: [[f32; 3]; 3], pub sampler: u32, pub reach: f32, pub strength: f32, /** from this distance on half the rays do */ pub half: f32 }

/// Of a depth: how far away.
fn far<'a>(p: &'a Pen, d: V<'a>) -> V<'a> { p.num(1.0) / (d * p.given(4) + p.given(5)) }

/// First half: for every point some rays into the open half around its surface. How near they hit counts.
pub fn shade(rays: u32) -> Vec<u32> {
    let pen = Pen::new(true);
    { let p = &pen;
    let world = p.given_long(0);
    let me = p.spot();
    let at_ = me.to_whole();
    let size = p.given_many(6, 2);
    let d = p.fetch(p.given(10), at_).at(0);
    let w = far(p, d);
    let place = (me.to_num() + 0.5 - p.given_many(8, 2)) / size;
    let (x, y) = ((place.at(0) * 2.0 - 1.0) * w * p.given(2), (p.num(1.0) - place.at(1) * 2.0) * w * p.given(3));
    let here = p.all(&[x, y, w]);
    // the title keeps directions as the world has them; the rows of its numbers turn from the world's to the camera's
    let f = p.sample(p.given(11), p.given(14 + 11), (me.to_num() + 0.5) / size) * 2.0 - 1.0;
    let turn = |k: u32| (0..3).map(|r| f.at(r) * p.given(16 + 3 * k + r)).reduce(|a, b| a + b).unwrap();
    let n = p.all(&[turn(0), turn(1), turn(2)]);
    let n = n / n.dot(n).sqrt().max(p.num(1e-4));
    // two directions across the surface (Duff and others 2017)
    let s = p.num(0.0).less(n.at(2)).choose(p.num(1.0), p.num(-1.0));
    let a = p.num(-1.0) / (s + n.at(2));
    let b = n.at(0) * n.at(1) * a;
    let u = p.all(&[s * n.at(0) * n.at(0) * a + 1.0, s * b, -(s * n.at(0))]);
    let v = p.all(&[b, s + n.at(1) * n.at(1) * a, -n.at(1)]);
    // sixteen neighbours look sixteen ways; the second half brings them together
    fn spin(k: V<'_>) -> V<'_> { let q = k / 4.0; k - q.floor() * 4.0 }
    let (qx, qy) = (spin(me.at(0).to_num()), spin(me.at(1).to_num()));
    let turnby = (qx * 5.0 + qy * 3.0 + p.num(0.5)) / 16.0; // 0 to 1.6
    let ring = (qx * 3.0 + qy * 7.0) / 16.0; let ring = ring - ring.floor();
    let reach = p.given(26);
    let from = here + n * (w * 0.0015 + 0.004);
    // nothing for the empty sky. And half as many rays where the shade is a few points wide: sixteen neighbours still make 48 of them
    let light = p.either(d.less(p.num(0.99999)), || {
    let some = |which: &[u32]| {
    let mut dark = p.num(0.0);
    for &k in which {
        // each half of them covers the whole half ball by itself
        let turn_ = if k < rays / 2 { 2 * k } else { 2 * (k - rays / 2) + 1 };
        let part = (p.num(turn_ as f32) + ring + 0.03) / rays as f32;
        let out = part.sqrt();
        let round = (turnby + k as f32 * 0.618_034) * std::f32::consts::TAU;
        let way = u * (out * round.cos()) + v * (out * round.sin()) + n * (p.num(1.0) - part).max(p.num(0.0)).sqrt();
        let (hit, t) = p.ray(world, from, p.num(0.0), way, reach);
        let near = p.num(1.0) - t / reach;
        dark = dark + hit.choose(near.clamp(p.num(0.0), p.num(1.0)), p.num(0.0));
    }
    dark };
    // and only two while the card is late: the second and the second last of the six rings, whose mean is that of all
    let few = [rays / 2, rays / 2 - 1];
    let dark = p.either(p.given(28).less(p.num(0.0)), || some(&few) * (rays as f32 / 2.0), || p.either(p.given(28).less(w), || some(&(0..rays / 2).collect::<Vec<_>>()) * 2.0, || some(&(0..rays).collect::<Vec<_>>()), 1), 1);
    (p.num(1.0) - dark * p.given(27) / rays as f32).clamp(p.num(0.0), p.num(1.0))
    }, || p.num(1.0), 1);
    p.write(p.given(13), me, p.all(&[light, w, p.num(0.0), p.num(1.0)]));
    }
    pen.done()
}
/// Second half: the mean of four by four neighbours at the same distance, put where the title keeps its own shade; the rest of that picture stays.
pub fn smooth() -> Vec<u32> {
    let pen = Pen::new(true);
    { let p = &pen;
    let me = p.spot().to_whole();
    let last = p.given_many(6, 2).to_whole() - p.all(&[p.whole(1), p.whole(1)]);
    let zero = p.whole(0);
    let own = p.fetch(p.given(14), me).at(1);
    let (mut sum, mut weight) = (p.num(0.0), p.num(1e-4));
    for y in -2..2 { for x in -2..2 {
        let c = p.fetch(p.given(14), (me + p.all(&[p.whole(x), p.whole(y)])).max(p.all(&[zero, zero])).min(last));
        let off = (c.at(1) - own).abs() / own;
        let w = (off * -60.0).exp();
        sum = sum + c.at(0) * w; weight = weight + w;
    } }
    let old = p.fetch(p.given(12), me);
    p.write(p.given(15), p.spot(), p.all(&[sum / weight, old.at(1), old.at(2), old.at(3)]));
    }
    pen.done()
}
/// What the programs for reflections are given.
#[repr(C)]
pub struct Seen { pub world: [u32; 2], pub open: [f32; 2], pub far: [f32; 2], pub size: [f32; 2], pub shift: [f32; 2], pub depth: u32, pub face: u32, pub gloss: u32, pub scene: u32, pub mid: u32, pub mid_read: u32, pub out: u32, pub sampler: u32, pub turn_by: f32, pub color: u32, pub turn: [[f32; 3]; 3], pub place: [f32; 3], pub old_turn: [[f32; 3]; 3], pub old_place: [f32; 3], pub old_open: [f32; 2], pub before: u32, /** 0 and 1 in turn: which half of the points sends rays */ pub half: f32 }
/// What is no number becomes 0: these pictures are handed on from one to the next, and it would spread.
fn sound<'a>(p: &'a Pen, v: V<'a>) -> V<'a> { v.abs().less(p.num(1e6)).choose(v, p.num(0.0)) }
/// Keeps the finished scene, and how far away each point is.
pub fn keep() -> Vec<u32> {
    let pen = Pen::new(false);
    { let p = &pen;
    let me = p.spot().to_whole();
    let c = p.fetch(p.given(19), me);
    let w = far(p, p.fetch(p.given(10), me).at(0));
    // a single very bright point would sparkle in every mirror
    let most = p.num(16.0);
    let c = [0, 1, 2].map(|k| sound(p, c.at(k)).min(most));
    p.write(p.given(14), p.spot(), p.all(&[c[0], c[1], c[2], w]));
    }
    pen.done()
}
/// One ray for each point, thrown back from its surface; the duller it is, the more the rays spread. What it meets is looked up in the last
/// picture, if it could be seen there. If not, only that much is known: the light of the surroundings does not come from there.
pub fn mirror() -> Vec<u32> {
    let pen = Pen::new(true);
    { let p = &pen;
    let (one, zero) = (p.num(1.0), p.num(0.0));
    let me = p.spot();
    let at_ = me.to_whole();
    let size = p.given_many(6, 2);
    let d = p.fetch(p.given(10), at_).at(0);
    let w = far(p, d);
    let place = (me.to_num() + 0.5 - p.given_many(8, 2)) / size;
    let here = p.all(&[(place.at(0) * 2.0 - 1.0) * w * p.given(2), (one - place.at(1) * 2.0) * w * p.given(3), w]);
    let mid = (me.to_num() + 0.5) / size;
    let f = p.sample(p.given(11), p.given(17), mid) * 2.0 - 1.0;
    let turn = |k: u32| (0..3).map(|r| f.at(r) * p.given(20 + 3 * k + r)).reduce(|a, b| a + b).unwrap();
    let n = p.all(&[turn(0), turn(1), turn(2)]);
    let n = n / n.dot(n).sqrt().max(p.num(1e-4));
    let gloss = p.sample(p.given(12), p.given(17), mid).at(0);
    // very dull things keep the title's own
    let much = ((gloss - 0.12) / 0.1).clamp(zero, one);
    // most of a street is dull stone, and there is the sky: nothing to do there
    // where it is not a clear mirror, half of the points send a ray in one picture and the others in the next, two by two like a chess
    // board; those without say so with a share below 0. Neighbours and the pictures before fill it in
    // (one of four while the card is late: `half` is 10 and more then)
    let few = p.num(9.0).less(p.given(47));
    let every = few.choose(p.num(4.0), p.num(2.0));
    let field = (me.at(0).to_num() * 0.5).floor() + (me.at(1).to_num() * 0.5).floor() * few.choose(p.num(2.0), one) + p.given(47);
    let other = p.num(0.5).less(field - (field / every).floor() * every).and(gloss.less(p.num(0.75)));
    let todo = zero.less(much).and(d.less(p.num(0.99999)));
    let all = p.either(todo.and(p.num(0.5).less(other.choose(zero, one))), || {
    // two numbers, others for each point and picture (R2 sequence over interleaved gradient noise)
    fn fract(v: V<'_>) -> V<'_> { v - v.floor() }
    let (px, py) = (me.at(0).to_num(), me.at(1).to_num());
    let noise = |a: f32, b: f32| fract(fract(px * a + py * b) * 52.982_918);
    let r1 = fract(noise(0.067_110_56, 0.005_837_15) + p.given(18));
    let r2 = fract(noise(0.005_837_15, 0.067_110_56) + p.given(18) * 1.324_718);
    // the middle direction between coming and going, spread as the title's gloss says: 2 to the 13th at most
    let power = (gloss * (13.0 * std::f32::consts::LN_2)).exp();
    let up = ((r1 * 0.9 + 0.1).ln() / (power + 1.0)).exp();
    let out = (one - up * up).max(zero).sqrt();
    let round = r2 * std::f32::consts::TAU;
    let s = zero.less(n.at(2)).choose(one, p.num(-1.0));
    let a = p.num(-1.0) / (s + n.at(2));
    let b = n.at(0) * n.at(1) * a;
    let u = p.all(&[s * n.at(0) * n.at(0) * a + 1.0, s * b, -(s * n.at(0))]);
    let v = p.all(&[b, s + n.at(1) * n.at(1) * a, -n.at(1)]);
    let h = u * (out * round.cos()) + v * (out * round.sin()) + n * up;
    let look = here / here.dot(here).sqrt();
    let way = look - h * (look.dot(h) * 2.0);
    let good = zero.less(way.dot(n)).and(zero.less(much)).and(d.less(p.num(0.99999)));
    let from = here + n * (w * 0.0015 + 0.005);
    let reach = good.choose(p.num(60.0), p.num(0.0));
    let (hit, t) = p.ray(p.given_long(0), from, zero, way, reach);
    let q = from + way * t;
    // where that was in the last picture
    let old = |k: u32| q.at(0) * p.given(32 + 3 * k) + q.at(1) * p.given(33 + 3 * k) + q.at(2) * p.given(34 + 3 * k) + p.given(41 + k);
    let (ox, oy, oz) = (old(0), old(1), old(2).max(p.num(0.01)));
    let place = p.all(&[(ox / (oz * p.given(44)) + 1.0) * 0.5, (one - oy / (oz * p.given(45))) * 0.5]);
    let inside = [0, 1].map(|k| { let x = place.at(k); (x.min(one - x) * 20.0).clamp(zero, one) });
    let inside = inside[0] * inside[1];
    let c = p.sample(p.given(13), p.given(17), place.clamp(p.two(0.0, 0.0), p.two(1.0, 1.0)));
    let same = one - (((c.at(3) - oz).abs() / oz - 0.02) / 0.04).clamp(zero, one);
    let known = inside * same;
    let light = p.all(&[c.at(0), c.at(1), c.at(2)]) * known;
    let share = hit.and(good).choose(known.max(p.num(0.15)) * much, zero);
    p.all(&[light.at(0) * share, light.at(1) * share, light.at(2) * share, share])
    }, || p.all(&[zero, zero, zero, todo.and(other).choose(p.num(-1.0), zero)]), 4);
    p.write(p.given(14), me, all);
    }
    pen.done()
}
/// The mean of the neighbours that lie on the same surface, and of the pictures before: where this point was one picture ago, if it was seen.
pub fn mirror_smooth() -> Vec<u32> {
    let pen = Pen::new(false);
    { let p = &pen;
    let (one, zero) = (p.num(1.0), p.num(0.0));
    let me = p.spot().to_whole();
    let last = p.given_many(6, 2).to_whole() - p.all(&[p.whole(1), p.whole(1)]);
    let none = p.whole(0);
    let own = far(p, p.fetch(p.given(10), me).at(0));
    let face = p.fetch(p.given(11), me) * 2.0 - 1.0;
    let gloss = p.fetch(p.given(12), me).at(0);
    // the same point in the last picture
    let size = p.given_many(6, 2);
    let at_ = (p.spot().to_num() + 0.5 - p.given_many(8, 2)) / size;
    let here = [(at_.at(0) * 2.0 - 1.0) * own * p.given(2), (one - at_.at(1) * 2.0) * own * p.given(3), own];
    let old = |k: u32| here[0] * p.given(32 + 3 * k) + here[1] * p.given(33 + 3 * k) + here[2] * p.given(34 + 3 * k) + p.given(41 + k);
    let (ox, oy, oz) = (old(0), old(1), old(2).max(p.num(0.01)));
    let place = p.all(&[(ox / (oz * p.given(44)) + 1.0) * 0.5, (one - oy / (oz * p.given(45))) * 0.5]);
    let in_ = place.clamp(p.two(0.0, 0.0), p.two(1.0, 1.0));
    let moved = (in_ - place).abs();
    let was = p.sample(p.given(13), p.given(17), in_).at(3);
    let good = (moved.at(0) + moved.at(1)).less(p.num(1e-6)).and(((was - oz).abs() / oz).less(p.num(0.02)));
    let b = p.sample(p.given(46), p.given(17), in_);
    let b = p.all(&[sound(p, b.at(0) * b.at(3)), sound(p, b.at(1) * b.at(3)), sound(p, b.at(2) * b.at(3)), sound(p, b.at(3))]);
    // where neither a neighbour nor the last picture has any, there is none
    let seen: Vec<V> = (-2..=2).flat_map(|y| (-2..=2).map(move |x| (x, y))).map(|(x, y)| p.fetch(p.given(15), (me + p.all(&[p.whole(2 * x), p.whole(2 * y)])).max(p.all(&[none, none])).min(last))).collect();
    let any = seen.iter().fold(good.choose(b.at(3), zero), |a, c| a + c.at(3).max(zero));
    let c = p.either(zero.less(any), || {
    let (mut sum, mut weight) = (p.all(&[zero; 4]), p.num(1e-4));
    // a clear mirror stays sharp
    let wide = p.num(0.02) + gloss * gloss * 0.8;
    for y in -2..=2 { for x in -2..=2 {
        let at_ = (me + p.all(&[p.whole(2 * x), p.whole(2 * y)])).max(p.all(&[none, none])).min(last);
        let c = seen[((y + 2) * 5 + x + 2) as usize];
        let w = far(p, p.fetch(p.given(10), at_).at(0));
        let g = p.fetch(p.given(11), at_) * 2.0 - 1.0;
        let turned = one - (g.at(0) * face.at(0) + g.at(1) * face.at(1) + g.at(2) * face.at(2));
        let k = (-((w - own).abs() / own * 60.0) - turned.max(zero) * 8.0 - wide * ((x * x + y * y) as f32 * 2.0)).exp();
        let k = c.at(3).less(zero).choose(zero, k);
        sum = sum + c * k; weight = weight + k;
    } }
    sum / weight
    }, || p.all(&[zero; 4]), 4);
    let c = p.all(&[sound(p, c.at(0)), sound(p, c.at(1)), sound(p, c.at(2)), sound(p, c.at(3))]);
    let c = c + (b - c) * good.choose(p.num(0.92), zero);
    let share = c.at(3);
    let by = one / share.max(p.num(1e-3));
    p.write(p.given(16), p.spot(), p.all(&[c.at(0) * by, c.at(1) * by, c.at(2) * by, share]));
    }
    pen.done()
}
pub fn pipe(g: &Gfx, words: &[u32]) -> Res<u64> {
    let module = g.program(words)?;
    let i = ComputePipelineCreateInfo { stage: PipelineShaderStageCreateInfo { stage: SHADER_STAGE_COMPUTE_BIT, module, p_name: c"main".as_ptr() as u64, ..Default::default() }, layout: g.layout, base_pipeline_index: -1, ..Default::default() };
    let mut p = 0;
    ok(unsafe { (g.c.create_compute_pipelines)(g.device, g.cache, 1, &i, std::ptr::null(), &mut p) }, "a program of our own")?;
    Ok(p)
}
/// Runs a program of our own over so many points, with these numbers.
pub fn run<T>(g: &mut Gfx, pipe: u64, given: &T, size: (u32, u32)) -> Res<()> {
    let n = std::mem::size_of::<T>();
    let place = g.room_near(n as u64).ok_or("no room for our own numbers")?;
    let push = [g.near.card + place, 0u64, 0, 0];
    unsafe {
        std::ptr::copy_nonoverlapping(given as *const T as *const u8, (g.near.seen + place) as *mut u8, n);
        g.barrier();
        (g.c.cmd_bind_pipeline)(g.commands(), PIPELINE_BIND_POINT_COMPUTE, pipe);
        (g.c.cmd_push_constants)(g.commands(), g.layout, SHADER_STAGE_ALL, 0, 32, push.as_ptr() as *const _);
        (g.c.cmd_dispatch)(g.commands(), size.0.div_ceil(8), size.1.div_ceil(8), 1);
    }
    g.barrier();
    let _ = (at(&0), gfx::whole);
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_point_is_found_again_where_the_old_camera_saw_it() {
        use super::Camera;
        let old = Camera { place: [70.0402, 37.5555, -281.27292], turn: [[0.87691, 0.0, 0.48066], [-0.00266, 0.99998, 0.00484], [-0.48065, -0.00552, 0.87689]], ..Default::default() };
        let now = Camera { place: [111.66179, 37.63155, -267.53021], turn: [[0.93933, 0.0, 0.34303], [-0.00189, 0.99998, 0.00519], [-0.34302, -0.00552, 0.93931]], ..old };
        let sees = |c: &Camera, p: [f64; 3]| -> [f64; 3] { std::array::from_fn(|r| (0..3).map(|k| c.turn[r][k] as f64 * p[k]).sum::<f64>() + c.place[r] as f64) };
        let (turn, step) = now.to(&old);
        let point = [-190.0, -36.0, 215.0];
        let (a, b) = (sees(&now, point), sees(&old, point));
        for r in 0..3 { let x = (0..3).map(|k| turn[r][k] * a[k]).sum::<f64>() + step[r]; assert!((x - b[r]).abs() < 0.02, "{r}: {x} {}", b[r]); }
    }
    #[test]
    fn a_still_thing_lies_where_the_camera_now_sees_it() {
        use super::{moved, Camera};
        let then = Camera { open: [1.2, 0.7], place: [70.0402, 37.5555, -281.27292], turn: [[0.87691, 0.0, 0.48066], [-0.00266, 0.99998, 0.00484], [-0.48065, -0.00552, 0.87689]], ..Default::default() };
        let now = Camera { place: [71.0, 37.63155, -280.53021], turn: [[0.93933, 0.0, 0.34303], [-0.00189, 0.99998, 0.00519], [-0.34302, -0.00552, 0.93931]], ..then };
        let sees = |c: &Camera, p: [f64; 3]| -> [f64; 3] { std::array::from_fn(|r| (0..3).map(|k| c.turn[r][k] as f64 * p[k]).sum::<f64>() + c.place[r] as f64) };
        let point = [-190.0, -36.0, 215.0];
        // the corner as the title's program gave it: across and down in shares of the opening
        let a = sees(&then, point); let corner = [a[0] / 1.2f32 as f64, a[1] / 0.7f32 as f64, a[2]];
        let (rows, b) = (moved(&then, &now), sees(&now, point));
        for r in 0..3 { let x = (0..3).map(|k| rows[r][k] as f64 * corner[k]).sum::<f64>() + rows[r][3] as f64; assert!((x - b[r]).abs() < 0.02, "{r}: {x} {}", b[r]); }
    }
    #[test]
    fn programs() { for (n, w) in [("shade", super::shade(6)), ("smooth", super::smooth()), ("keep", super::keep()), ("mirror", super::mirror()), ("mirror-smooth", super::mirror_smooth())] { std::fs::write(format!("{}/target/rays-{n}.spv", env!("CARGO_MANIFEST_DIR")), w.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>()).unwrap(); } }
}
