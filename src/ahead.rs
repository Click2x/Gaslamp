// SPDX-License-Identifier: GPL-3.0-or-later
//! Drawing programs without a stop. The card's driver takes 50 to 150 ms to make one the first time it ever sees it, and a picture has 33;
//! from then on it keeps it on the disk and needs 1 to 5. (One made without care, `DISABLE_OPTIMIZATION`, takes it just as long: measured.)
//! So threads beside make them. A picture waits a moment, which is enough for all that the driver knows; an object of the scene whose
//! program takes longer comes some pictures later instead of holding everything up. All else waits until its program is there.
use crate::{gcn::{self, From, Need, Use}, gfx::{at, ok}, shade::{self, Ask}, vk::*};
use std::{collections::{HashMap, HashSet}, sync::{atomic::{AtomicU64, Ordering}, mpsc::{channel, Receiver, Sender}, Arc, Mutex, OnceLock}, time::{Duration, Instant}};

type Res<T> = Result<T, String>;
/// Threads that make them.
const HANDS: usize = 4;
/// How long one picture waits for all its objects' programs together.
const MOMENT: Duration = Duration::from_millis(3);

/// All that a drawing program is made of, held by itself so that another thread can take it.
pub struct Job {
    pub c: Calls, pub device: u64, pub cache: u64, pub layout: u64, /** programs for corners and points */ pub vertex: u64, /** the places that the first writes */ pub gives: u32, pub pixel: Option<u64>,
    pub assembly: PipelineInputAssemblyStateCreateInfo, pub raster: PipelineRasterizationStateCreateInfo, pub deep: PipelineDepthStencilStateCreateInfo,
    pub blends: Vec<PipelineColorBlendAttachmentState>, pub forms: Vec<u32>, pub depth: u32,
}
impl Clone for Job { fn clone(&self) -> Job { Job { blends: self.blends.clone(), forms: self.forms.clone(), ..*self } } }
impl Job {
    /// The same for a program that only calculates.
    pub fn compute(&self, module: u64) -> Res<u64> {
        let i = ComputePipelineCreateInfo { stage: PipelineShaderStageCreateInfo { stage: SHADER_STAGE_COMPUTE_BIT, module, p_name: c"main".as_ptr() as u64, ..Default::default() }, layout: self.layout, base_pipeline_index: -1, ..Default::default() };
        let mut p = 0;
        ok(unsafe { (self.c.create_compute_pipelines)(self.device, self.cache, 1, &i, std::ptr::null(), &mut p) }, "a compute program")?;
        Ok(p)
    }
    pub fn make(&self) -> Res<u64> {
        let main = c"main".as_ptr() as u64;
        let mut stages = vec![PipelineShaderStageCreateInfo { stage: SHADER_STAGE_VERTEX_BIT, module: self.vertex, p_name: main, ..Default::default() }];
        if let Some(p) = self.pixel { stages.push(PipelineShaderStageCreateInfo { stage: SHADER_STAGE_FRAGMENT_BIT, module: p, p_name: main, ..Default::default() }); }
        let vertex = PipelineVertexInputStateCreateInfo::default();
        let port = PipelineViewportStateCreateInfo { viewport_count: 1, scissor_count: 1, ..Default::default() };
        let samples = PipelineMultisampleStateCreateInfo { rasterization_samples: 1, ..Default::default() };
        let blend = PipelineColorBlendStateCreateInfo { attachment_count: self.blends.len() as u32, p_attachments: at(&self.blends[..]), ..Default::default() };
        let moving = [DYNAMIC_STATE_VIEWPORT, DYNAMIC_STATE_SCISSOR, DYNAMIC_STATE_BLEND_CONSTANTS, DYNAMIC_STATE_STENCIL_REFERENCE, DYNAMIC_STATE_STENCIL_COMPARE_MASK, DYNAMIC_STATE_STENCIL_WRITE_MASK, DYNAMIC_STATE_DEPTH_BIAS, DYNAMIC_STATE_DEPTH_BOUNDS, DYNAMIC_STATE_DEPTH_BOUNDS_TEST_ENABLE];
        let dynamic = PipelineDynamicStateCreateInfo { dynamic_state_count: moving.len() as u32, p_dynamic_states: at(&moving), ..Default::default() };
        let to = PipelineRenderingCreateInfo { color_attachment_count: self.forms.len() as u32, p_color_attachment_formats: at(&self.forms[..]), depth_attachment_format: self.depth, stencil_attachment_format: if crate::gfx::aspect(self.depth) & IMAGE_ASPECT_STENCIL_BIT != 0 { self.depth } else { FORMAT_UNDEFINED }, ..Default::default() };
        let i = GraphicsPipelineCreateInfo { p_next: at(&to), stage_count: stages.len() as u32, p_stages: at(&stages[..]), p_vertex_input_state: at(&vertex), p_input_assembly_state: at(&self.assembly), p_viewport_state: at(&port), p_rasterization_state: at(&self.raster), p_multisample_state: at(&samples), p_depth_stencil_state: at(&self.deep), p_color_blend_state: at(&blend), p_dynamic_state: at(&dynamic), layout: self.layout, base_pipeline_index: -1, ..Default::default() };
        let mut out = 0;
        ok(unsafe { (self.c.create_graphics_pipelines)(self.device, self.cache, 1, &i, std::ptr::null(), &mut out) }, "a drawing program")?;
        Ok(out)
    }
}

/// A program to draw with, or where it will come from.
pub enum Pipe { Ready(u64), Coming(Receiver<Res<u64>>) }
/// How much of its moment the picture has left, and which picture that is.
#[derive(Default)]
pub struct Patience { picture: u64, used: Duration }

impl Pipe {
    /// Gives the work to the threads.
    pub fn new(job: Job) -> Pipe { Pipe::from(move || job.make()) }
    /// The same for anything the driver is to make.
    pub fn from(make: impl FnOnce() -> Res<u64> + Send + 'static) -> Pipe { Pipe::by(0, make) }
    /// For what may take many seconds and nobody waits for. It has threads of its own: four such programs at once once held all the others,
    /// and every drawing program behind them came 7 to 9 seconds late.
    pub fn slowly(make: impl FnOnce() -> Res<u64> + Send + 'static) -> Pipe { Pipe::by(2, make) }
    fn by(who: usize, make: impl FnOnce() -> Res<u64> + Send + 'static) -> Pipe {
        let (to, answer) = channel();
        // should no thread be left, asking for the answer says so
        let _ = hands(who).lock().unwrap().send(Box::new(move || {
            let t = Instant::now();
            let made = make();
            if t.elapsed() > MOMENT { crate::gpu::count("programs new to the driver"); }
            let _ = to.send(made);
        }));
        Pipe::Coming(answer)
    }
    /// The program, if it is there already; nothing is waited for.
    pub fn ready(&mut self) -> Res<Option<u64>> {
        if let Pipe::Coming(answer) = self { match answer.try_recv() { Ok(p) => *self = Pipe::Ready(p?), Err(std::sync::mpsc::TryRecvError::Empty) => return Ok(None), Err(_) => return Err("a program that nobody makes any more".into()) } }
        let Pipe::Ready(p) = self else { unreachable!() };
        Ok(Some(*p))
    }
    /// The program, if it is there. `late`: the draw may be left out for now; then only what is left of the picture's moment is waited.
    pub fn get(&mut self, late: bool, picture: u64, had: &mut Patience) -> Res<Option<u64>> {
        let Pipe::Coming(answer) = self else { let Pipe::Ready(p) = self else { unreachable!() }; return Ok(Some(*p)) };
        let made = if late { had.wait(picture, answer) } else {
            if had.picture != picture { *had = Patience { picture, used: Duration::ZERO }; }
            let t = Instant::now();
            let made = answer.recv().map_err(|_| std::sync::mpsc::RecvTimeoutError::Disconnected);
            had.used += t.elapsed();
            made
        };
        match made {
            Ok(p) => { let p = p?; *self = Pipe::Ready(p); Ok(Some(p)) }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Ok(None),
            Err(_) => Err("a drawing program that nobody makes any more".into()),
        }
    }
}

/// Programs that lie beside each other in memory are often one family: the title's light, say, has forty for its mixtures of lamps, takes each
/// up when it first needs it, and none can be left out for a while. So the first ones tell what the things they use look like, and
/// its neighbours that use nothing else are made as well, before anybody asks. When that changes (larger pictures, rays), all are made anew.
/// What is made waits in `STOCK` until a draw asks for just that. (It was thrown away before, as the driver remembers it; but for the large ones
/// with rays it still took 10 to 19 ms the second time.) A wrong guess costs some work beside and changes nothing.
#[derive(Default)]
pub struct Family { known: Vec<(Use, Vec<From>, u32)>, /** its lamps send rays */ rays: bool, last: Option<Ask>, members: Vec<Arc<Member>>, made: Arc<Mutex<HashSet<(u64, Ask)>>>, turn: Arc<AtomicU64> }
struct Member { place: u64, code: Vec<gcn::Ins>, which: Vec<[usize; 2]>, needs: Vec<Need>, lamps: bool, /** the places it reads */ passes: u32 }
/// Drawing programs made ahead, by all they are made of: the program for corners, the sum of our words for points, and the settings.
static STOCK: Mutex<Option<HashMap<Vec<u32>, u64>>> = Mutex::new(None);
fn name(job: &Job, points: crate::kept::Id) -> Vec<u32> {
    let mut o = crate::kept::settings(&[], job);
    for x in [job.vertex, points[0], points[1]] { o.extend([x as u32, (x >> 32) as u32]); }
    o
}
/// One that was made ahead, if it is just that. It belongs to who asked from then on.
pub fn stocked(job: &Job, points: crate::kept::Id) -> Option<u64> { STOCK.lock().unwrap().as_mut()?.remove(&name(job, points)) }
/// Every program of the title for points begins with this word (all 332 in our own dump), at a place that divides by 256.
const BEGINS: u32 = 0xbeeb_03ff;
/// How far on both sides neighbours are looked for, in bytes.
pub const AROUND: u64 = 256 << 10;

/// The programs in a piece of memory that begins at `start`.
fn members(memory: &[u8], start: u64) -> Vec<Arc<Member>> {
    let mut o = vec![];
    for k in (0..memory.len().saturating_sub(4)).step_by(256) {
        if memory[k..k + 4] != BEGINS.to_le_bytes() { continue; }
        let place = start + k as u64;
        let word = |i: usize| memory.get(k + 4 * i..k + 4 * i + 4).map_or(0xbf81_0000, |w| u32::from_le_bytes(w.try_into().unwrap()));
        let Ok(code) = shade::whole(|x| word(((x - place) / 4) as usize), place, |_| None) else { continue };
        let (needs, which, _) = gcn::needs(&code);
        let lamps = !gcn::lamps(&code).is_empty();
        o.push(Arc::new(Member { passes: shade::passes(&code, shade::Stage::Pixel), place, code, which, needs, lamps }));
    }
    o
}
impl Family {
    /// The program at `a` was made as `ask`; `memory` is what lies around it, from `start` on.
    pub fn met(&mut self, a: u64, ask: &Ask, memory: &[u8], start: u64, job: &Job) {
        if !self.members.iter().any(|m| m.place == a) { self.members = members(memory, start); }
        let Some(me) = self.members.iter().find(|m| m.place == a).cloned() else { return };
        let new = self.made.lock().unwrap().insert((a, ask.clone()));
        // BB_GROWN=1: whether the guess was right
        if crate::draw::growing() {
            println!("GUESS {a:x}: {}", if new { "not made before" } else { "right" });
            if new { match self.last.clone().and_then(|l| self.guess(&l, &me)) {
                None => println!("GUESS   nothing could be guessed: {} things needed, not known {:?}", me.needs.len(), me.needs.iter().filter(|n| !self.known.iter().any(|k| k.0 == n.kind && k.1 == n.from)).map(|n| (&n.kind, &n.from)).collect::<Vec<_>>()),
                Some(g) => println!("GUESS   the same {}; forms {:x?} for {:x?}, rays {} for {}, the rest the same {}", g == *ask, g.forms, ask.forms, g.record, ask.record, Ask { forms: vec![], record: false, ..g.clone() } == Ask { forms: vec![], record: false, ..ask.clone() }),
            } }
        }
        if !self.learn(&me, ask) { return; }
        // what is still to be made as it was before is not needed any more
        let turn = self.turn.fetch_add(1, Ordering::Relaxed) + 1;
        for m in &self.members {
            let Some(ask) = self.guess(ask, m) else { continue };
            if shade::reads(m.passes, &ask.attributes) & !job.gives != 0 { continue; } // it belongs to other corners
            if self.made.lock().unwrap().contains(&(m.place, ask.clone())) { continue; }
            let (m, job, made, now) = (m.clone(), job.clone(), self.made.clone(), self.turn.clone());
            hands(1).lock().unwrap().send(Box::new(move || {
                if now.load(Ordering::Relaxed) != turn { return; }
                let Ok(s) = shade::make(&m.code, &m.which, &ask) else { return };
                let i = ShaderModuleCreateInfo { code_size: s.words.len() * 4, p_code: at(&s.words[..]), ..Default::default() };
                let mut x = 0;
                if unsafe { (job.c.create_shader_module)(job.device, &i, std::ptr::null(), &mut x) } != SUCCESS { return; }
                let job = Job { pixel: Some(x), ..job };
                let Ok(p) = job.make() else { return };
                STOCK.lock().unwrap().get_or_insert_default().insert(name(&job, crate::kept::sum(crate::kept::NEW, s.words.iter().copied())), p);
                made.lock().unwrap().insert((m.place, ask)); crate::gpu::count("neighbours made ahead");
            })).ok();
        }
    }
    /// Keeps what this one says about all of them. Whether that is anything new.
    fn learn(&mut self, me: &Member, ask: &Ask) -> bool {
        let mut new = false;
        for (n, f) in me.needs.iter().zip(&ask.forms) { match self.known.iter_mut().find(|k| k.0 == n.kind && k.1 == n.from) { Some(k) => { new |= k.2 != *f; k.2 = *f; } None => { new = true; self.known.push((n.kind, n.from.clone(), *f)); } } }
        if me.lamps { new |= self.rays != ask.record; self.rays = ask.record; }
        let all = Ask { record: false, forms: vec![], ..ask.clone() };
        new |= self.last.as_ref() != Some(&all);
        self.last = Some(all);
        new
    }
    /// The form of something it needs; of one never met, that of the nearest one in the same table: a lamp's shadow looks like the next lamp's.
    fn form(&self, n: &Need) -> Option<u32> {
        if let Some(k) = self.known.iter().find(|k| k.0 == n.kind && k.1 == n.from) { return Some(k.2); }
        let Some(From::Memory(table, at)) = n.from.first() else { return None };
        self.known.iter().filter(|k| k.0 == n.kind).filter_map(|k| match k.1.first() { Some(From::Memory(t, a)) if t == table => Some((a.abs_diff(*at), k.2)), _ => None }).min_by_key(|x| x.0).map(|x| x.1)
    }
    /// What a neighbour would be asked for, if all it needs is known.
    fn guess(&self, ask: &Ask, m: &Member) -> Option<Ask> {
        if m.needs.len() < 4 { return None; }
        let forms = m.needs.iter().map(|n| self.form(n)).collect::<Option<Vec<u32>>>()?;
        Some(Ask { forms, record: self.rays && m.lamps, ..ask.clone() })
    }
}
/// Work that a draw waits for, though not always long: the answer comes to who asked.
pub fn asked<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Receiver<T> {
    let (to, answer) = channel();
    let _ = hands(0).lock().unwrap().send(Box::new(move || { let _ = to.send(work()); }));
    answer
}
impl Patience {
    /// An answer, if it comes in what is left of the picture's moment.
    pub fn wait<T>(&mut self, picture: u64, answer: &Receiver<T>) -> Result<T, std::sync::mpsc::RecvTimeoutError> {
        if self.picture != picture { *self = Patience { picture, used: Duration::ZERO }; }
        let t = Instant::now();
        let got = answer.recv_timeout(MOMENT.saturating_sub(self.used));
        self.used += t.elapsed();
        got
    }
}
/// Work that nobody waits for.
pub fn beside(work: impl FnOnce() + Send + 'static) { let _ = hands(1).lock().unwrap().send(Box::new(work)); }
type Work = Box<dyn FnOnce() + Send>;
/// Threads for work beside: 0 what a draw waits for, 1 what may be needed later, 2 what takes very long.
fn hands(which: usize) -> &'static Mutex<Sender<Work>> {
    static ALL: [OnceLock<Mutex<Sender<Work>>>; 3] = [const { OnceLock::new() }; 3];
    ALL[which].get_or_init(|| {
        let (to, from) = channel::<Work>();
        let from = Arc::new(Mutex::new(from));
        for _ in 0..HANDS {
            let from = from.clone();
            std::thread::spawn(move || loop { let next = from.lock().unwrap().recv(); match next { Ok(work) => work(), Err(_) => return } });
        }
        Mutex::new(to)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_program_from_the_threads() {
        let (go, wait) = channel::<()>();
        let mut p = Pipe::from(move || { wait.recv().unwrap(); Ok(5) });
        assert_eq!(p.ready(), Ok(None));
        go.send(()).unwrap();
        let t = Instant::now();
        while p.ready() == Ok(None) { assert!(t.elapsed().as_secs() < 5); std::thread::yield_now(); }
        assert_eq!(p.ready(), Ok(Some(5)));
    }
    #[test]
    fn slow_ones_do_not_hold_up_the_others() {
        let (go, wait) = channel::<()>();
        let wait = Arc::new(Mutex::new(wait));
        let mut slow: Vec<Pipe> = (0..2 * HANDS).map(|_| { let w = wait.clone(); Pipe::slowly(move || { w.lock().unwrap().recv().unwrap(); Ok(1) }) }).collect();
        let Pipe::Coming(quick) = Pipe::from(|| Ok(2)) else { unreachable!() };
        assert_eq!(quick.recv_timeout(Duration::from_secs(5)), Ok(Ok(2)));
        assert!(slow.iter_mut().all(|p| p.ready() == Ok(None)));
        for _ in &slow { go.send(()).unwrap(); }
    }
    #[test]
    fn a_picture_waits_only_a_moment() {
        let (to, answer) = channel();
        let mut p = Pipe::Coming(answer);
        let mut had = Patience::default();
        // the best of five: a busy PC may hold up one of them
        let best = (0..5).map(|_| {
            had = Patience::default();
            let t = Instant::now();
            for _ in 0..50 { assert_eq!(p.get(true, 1, &mut had), Ok(None)); }
            t.elapsed()
        }).min().unwrap();
        assert!(best >= MOMENT && best < MOMENT * 20, "once for all of them, not for each");
        to.send(Ok(7)).unwrap();
        // it is taken as soon as it is there, also when the moment is over
        assert_eq!(p.get(true, 1, &mut had), Ok(Some(7)));
        drop(to);
        assert_eq!(p.get(false, 2, &mut had), Ok(Some(7)));
    }
    #[test]
    fn a_neighbour_is_only_guessed_when_all_it_needs_is_known() {
        let need = |k, n| Need { kind: k, from: vec![From::User(n), From::User(n + 1)] };
        let ask = Ask { stage: shade::Stage::Pixel, user: 16, groups: 0, locals: 0, size: [0; 3], discs: 0, rectangle: false, both_ways: false, record: true, inputs: 1, attributes: vec![], targets: [1; 8], depth: false, big: 1, forms: vec![10, 11, 12, 13, 14] };
        let member = |lamps, needs: &[Need]| Member { place: 0, code: vec![], which: vec![], needs: needs.to_vec(), lamps, passes: 0 };
        let all: Vec<Need> = (0..5).map(|k| need(if k == 4 { Use::Sampler } else { Use::Image }, 2 * k)).collect();
        let turned: Vec<Need> = all.iter().rev().cloned().collect();
        let mut f = Family::default();
        assert!(f.learn(&member(true, &all), &ask) && !f.learn(&member(true, &all), &ask));
        let g = f.guess(&ask, &member(true, &turned)).unwrap();
        assert!(g.forms == [14, 13, 12, 11, 10] && g.record);
        assert!(f.guess(&ask, &member(true, &[turned, vec![need(Use::Image, 8)]].concat())).is_none(), "the same place, but as a picture");
        // one without lamps says nothing about rays, and gets none
        assert!(!f.learn(&member(false, &all), &Ask { record: false, ..ask.clone() }) && !f.guess(&ask, &member(false, &all)).unwrap().record);
        assert!(f.learn(&member(true, &all), &Ask { forms: vec![20, 11, 12, 13, 14], ..ask.clone() }) && f.guess(&ask, &member(true, &all)).unwrap().forms[0] == 20);
    }
}
