// SPDX-License-Identifier: GPL-3.0-or-later
//! The graphics card through Vulkan: device, memory, one line of commands. The title's whole memory is given to the card as it
//! is, so nothing needs to be copied for programs that read or write it.
use crate::vk::{self, *};
use crate::mirror::{Mirror, PAGE, SLAB};
use std::{ffi::CStr, sync::atomic::Ordering::Relaxed};

#[link(name = "vulkan-1", kind = "raw-dylib")]
extern "system" { fn vkGetInstanceProcAddr(instance: u64, name: *const u8) -> u64; fn vkCreateInstance(i: *const InstanceCreateInfo, a: *const AllocationCallbacks, out: *mut u64) -> i32; }

pub type Res<T> = Result<T, String>;
pub fn ok(r: i32, what: &str) -> Res<()> { if r >= 0 { Ok(()) } else { Err(format!("Vulkan: {what} answers {r}")) } }
/// Structures point to each other by plain numbers here.
pub fn at<T: ?Sized>(x: &T) -> u64 { x as *const T as *const u8 as u64 }

pub const IMAGES: u32 = 16384;
/// No more than this for pictures, in bytes, and no more than half of what the card has.
const PICTURES: u64 = 10 << 30;
pub const SAMPLERS: u32 = 1024;
pub const STORES: u32 = 4096;
/// Our own numbers for the programs, vertex numbers and pictures on their way: used from the front until the card has done all.
use std::sync::Mutex;
const OWN: u64 = 256 << 20;
/// So often can work be handed over before we have to wait for the card.
const LINES: usize = 160;
#[derive(Default)]
struct Other { own: Piece, near: Piece, lines: Vec<u64>, fronts: Vec<u64>, fences: [u64; 2], /** how many pictures were handed over without a wait */ sent: u64 }
/// How many of those are done; all bits set when the card is lost.
static DONE: (Mutex<u64>, std::sync::Condvar) = (Mutex::new(0), std::sync::Condvar::new());
/// The same number to look at without holding anybody up: it is asked thousands of times in a picture.
static DONE_NOW: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Does this on a thread of its own when all handed over before it is done.
pub fn after(what: impl FnOnce() + Send + 'static) {
    type What = Box<dyn FnOnce() + Send>;
    static LINE: std::sync::OnceLock<Mutex<std::sync::mpsc::Sender<What>>> = std::sync::OnceLock::new();
    let line = LINE.get_or_init(|| { let (s, r) = std::sync::mpsc::channel::<What>(); std::thread::spawn(move || for w in r { w(); }); Mutex::new(s) });
    let _ = line.lock().unwrap().send(Box::new(what));
}
/// Held while something is sent to the card: both queues may be the same one.
pub static QUEUE: std::sync::Mutex<()> = std::sync::Mutex::new(());
/// What one stretch of work hands to the card. Mostly 2 MB; on arrival, when no shape is known to stay as it is, more than 8.
const NEAR: u64 = 16 << 20;
/// With more in it than this, the card is waited for before the next draw.
const NEAR_FULL: u64 = 12 << 20;
/// And tables go in only up to here: the rest is for the numbers a draw cannot do without.
const NEAR_LAST: u64 = 15 << 20;
/// So many marks of the card's clock between two waits.
const MARKS: u32 = 16384;

#[derive(Clone, Copy, Default)]
pub struct Piece { pub buffer: u64, #[allow(dead_code)] pub memory: u64, pub seen: u64, pub card: u64 }

/// A block of the card's memory for many pictures; the pieces of it that are free, in order, none of them touching.
pub struct Shared { memory: u64, kind: u32, free: Vec<(u64, u64)> }
pub const SHARED: u64 = 32 << 20;
/// Larger pictures have memory of their own.
const LARGEST: u64 = 8 << 20;
/// All we took of the card's own memory, in bytes.
static TAKEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Where a picture lies on the card.
#[derive(Clone, Copy, Default)]
pub struct Place { memory: u64, at: u64, shared: bool }
impl Shared {
    /// A block that is all free, for others than pictures.
    pub fn new() -> Shared { Shared { memory: 0, kind: 0, free: vec![(0, SHARED)] } }
    pub fn empty(&self) -> bool { self.free == [(0, SHARED)] }
    pub fn take(&mut self, size: u64, step: u64) -> Option<u64> {
        // the smallest gap that is large enough
        let (_, k, at) = self.free.iter().enumerate().filter_map(|(k, (a, n))| { let at = a.next_multiple_of(step); (at + size <= a + n).then_some((*n, k, at)) }).min()?;
        let (a, n) = self.free[k];
        let left = [(a, at - a), (at + size, a + n - at - size)];
        self.free.splice(k..=k, left.into_iter().filter(|x| x.1 > 0));
        Some(at)
    }
    pub fn give(&mut self, at: u64, size: u64) {
        let k = self.free.partition_point(|x| x.0 < at);
        self.free.insert(k, (at, size));
        if self.free.get(k + 1).is_some_and(|x| x.0 == at + size) { self.free[k].1 += self.free.remove(k + 1).1; }
        if k > 0 && self.free[k - 1].0 + self.free[k - 1].1 == at { self.free[k - 1].1 += self.free.remove(k).1; }
    }
}
#[test]
fn pieces_of_a_block_never_overlap_and_come_back() {
    let mut b = Shared { memory: 1, kind: 0, free: vec![(0, SHARED)] };
    let (mut held, mut r): (Vec<(u64, u64)>, u64) = (vec![], 7);
    for _ in 0..20_000 {
        r = r.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
        let x = r >> 33;
        if x % 5 < 3 {
            let (size, step) = ((x >> 3) % (SHARED / 8) + 1, 1 << (10 + x % 7));
            if let Some(at) = b.take(size, step) { assert!(at % step == 0 && at + size <= SHARED && held.iter().all(|h| at + size <= h.0 || h.0 + h.1 <= at)); held.push((at, size)); }
        } else if !held.is_empty() { let (at, n) = held.swap_remove(x as usize % held.len()); b.give(at, n); }
        assert_eq!(b.free.iter().chain(&held).map(|x| x.1).sum::<u64>(), SHARED);
        assert!(b.free.windows(2).all(|w| w[0].0 + w[0].1 < w[1].0));
    }
    for (at, n) in held { b.give(at, n); }
    assert!(b.empty());
}

pub struct Gfx {
    /** puts textures in rows meanwhile */ pub crew: crate::crew::Crew,
    pub c: Calls, pub device: u64, #[allow(dead_code)] pub instance: u64, #[allow(dead_code)] pub physical: u64, pub queue: u64, /** for showing; the same one if the card has no other */ pub window: u64, #[allow(dead_code)] pub family: u32, kinds: PhysicalDeviceMemoryProperties,
    /// the card can send rays, and is set up for it
    pub rays: bool,
    /// the card can sort points out by their depth before any program runs for them
    pub bounds: bool,
    pub set: u64, pub layout: u64, pub cache: u64,
    /** for each line another one, done before it: copies the line's draws turn out to need while it is written; and whether it is begun */ fronts: Vec<u64>, front: bool, /** what the picture before uses while the card is still at it */ other: Other, /** the line that is written now */ now: u64, /** nothing was written since the last stop of the card */ stopped: std::cell::Cell<bool>, /** the lines of commands that are taken in turn, and which one is written now */ lines: [u64; LINES], turn: usize, /** goes up with each line begun: nothing that was set before holds in it */ pub line: u64, fence: u64, pub open: bool, dead: bool,
    pub own: Piece, pub used: u64, /** the same on the card itself, if it lets us write there: for the numbers of each draw */ pub near: Piece, pub used_near: u64, /** the card's own copy of the title's memory, as far as it stays the same: shapes, for example. The same places as in `title` */ pub still: Piece, /** how that is given memory only where it is used */ pub mirror: Option<Mirror>, /** the sign that this was done, how often it was, and up to where the card was waited for since */ given: (u64, u64, u64),
    /// the title's memory: one buffer over the block; the table of its pages
    pub title: Piece, pub table: Piece, /** a copy was written whose stop is still to come: what follows must stop first (`barrier`) */ pub owes: std::cell::Cell<bool>,
    next: [u32; 3],
    /// places in the set that were given back; what all pictures take on the card, in bytes
    free: [Vec<u32>; 3], /** large pieces of the card's memory that many pictures share */ blocks: Vec<Shared>, pub held: u64,/** the most for pictures on this card */ pub many: u64, /** and that a new one did not fit into that */ pub short: bool,
    /// for BB_CARD: the card's own clock, and what began at each of its marks
    clock: (u64, f32), marks: Vec<String>, last: u64,
}
const ALL: MemoryAllocateFlagsInfo = MemoryAllocateFlagsInfo { s_type: STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO, p_next: 0, flags: MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT, device_mask: 0 };
/// More uses for buffers that rays need; only set when the card was opened with them.
static MORE_USES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
fn uses() -> u32 { USES | MORE_USES.load(std::sync::atomic::Ordering::Relaxed) }
const USES: u32 = BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT | BUFFER_USAGE_STORAGE_BUFFER_BIT | BUFFER_USAGE_INDEX_BUFFER_BIT | BUFFER_USAGE_INDIRECT_BUFFER_BIT | BUFFER_USAGE_TRANSFER_SRC_BIT | BUFFER_USAGE_TRANSFER_DST_BIT;

impl Gfx {
    /// `title`: the title's memory in one piece, `table`: where its pages lie.
    pub fn new(title: (u64, u64), table: (u64, u64)) -> Res<Gfx> { unsafe {
        let app = ApplicationInfo { api_version: 1 << 22 | 3 << 12, ..Default::default() };
        let exts = [c"VK_KHR_surface".as_ptr(), c"VK_KHR_win32_surface".as_ptr()];
        let i = InstanceCreateInfo { p_application_info: at(&app), enabled_extension_count: 2, pp_enabled_extension_names: exts.as_ptr() as u64, ..Default::default() };
        let mut instance = 0;
        ok(vkCreateInstance(&i, std::ptr::null(), &mut instance), "the start")?;
        let c = Calls::new(|n: &CStr| match vkGetInstanceProcAddr(instance, n.as_ptr() as *const u8) { 0 if n.to_string_lossy().contains("AccelerationStructure") => 1, a => a })?;
        let (mut n, mut list) = (8u32, [0u64; 8]);
        ok((c.enumerate_physical_devices)(instance, &mut n, list.as_mut_ptr()), "the list of cards")?;
        // a card of its own before one inside the processor
        let physical = *list[..n as usize].iter().max_by_key(|d| { let mut p: PhysicalDeviceProperties = Default::default(); (c.get_physical_device_properties)(**d, &mut p); (p.device_type == PHYSICAL_DEVICE_TYPE_DISCRETE_GPU) as u32 }).ok_or("no graphics card")?;
        let mut p: PhysicalDeviceProperties = Default::default();
        (c.get_physical_device_properties)(physical, &mut p);
        println!("GPU   {}", CStr::from_ptr(p.device_name.as_ptr() as *const _).to_string_lossy());
        let (mut n, mut fam) = (16u32, [QueueFamilyProperties::default(); 16]);
        (c.get_physical_device_queue_family_properties)(physical, &mut n, fam.as_mut_ptr());
        let family = fam[..n as usize].iter().position(|f| f.queue_flags & 7 == 7).ok_or("the card has no queue for all work")? as u32;
        // the window gets a queue of its own, if there is one: it must not wait until a drawing is written down
        let many = fam[family as usize].queue_count.min(2);
        let ranks = [0.5f32, 1.0];
        let q = DeviceQueueCreateInfo { queue_family_index: family, queue_count: many, p_queue_priorities: at(&ranks[..]), ..Default::default() };
        let mut border = PhysicalDeviceCustomBorderColorFeaturesEXT { custom_border_colors: 1, custom_border_color_without_format: 1, ..Default::default() };
        let mut f13 = PhysicalDeviceVulkan13Features { p_next: &mut border as *mut _ as u64, synchronization2: 1, dynamic_rendering: 1, shader_demote_to_helper_invocation: 1, maintenance4: 1, ..Default::default() };
        let mut f12 = PhysicalDeviceVulkan12Features { p_next: &mut f13 as *mut _ as u64, buffer_device_address: 1, host_query_reset: 1, descriptor_indexing: 1, runtime_descriptor_array: 1, descriptor_binding_partially_bound: 1, descriptor_binding_sampled_image_update_after_bind: 1, descriptor_binding_storage_image_update_after_bind: 1, descriptor_binding_update_unused_while_pending: 1, shader_sampled_image_array_non_uniform_indexing: 1, sampler_mirror_clamp_to_edge: 1, timeline_semaphore: 1, ..Default::default() };
        // rays, only when they are wanted
        let mut wanted = crate::looks::looks().rays > 0;
        let query = PhysicalDeviceRayQueryFeaturesKHR { p_next: &mut f12 as *mut _ as u64, ray_query: 1, ..Default::default() };
        let world = PhysicalDeviceAccelerationStructureFeaturesKHR { p_next: at(&query), acceleration_structure: 1, ..Default::default() };
        let mut f11 = PhysicalDeviceVulkan11Features { p_next: if wanted { at(&world) } else { &mut f12 as *mut _ as u64 }, ..Default::default() };
        let mut can = PhysicalDeviceFeatures::default();
        (c.get_physical_device_features)(physical, &mut can);
        let sparse = can.sparse_binding & can.sparse_residency_buffer & (fam[family as usize].queue_flags & QUEUE_SPARSE_BINDING_BIT != 0) as u32;
        let features = PhysicalDeviceFeatures { sparse_binding: sparse, sparse_residency_buffer: sparse, depth_bounds: can.depth_bounds, robust_buffer_access: 0, full_draw_index_uint32: 1, independent_blend: 1, dual_src_blend: 1, depth_clamp: 1, depth_bias_clamp: 1, fill_mode_non_solid: 1, sampler_anisotropy: 1, texture_compression_bc: 1, shader_int64: 1, shader_image_gather_extended: 1, shader_storage_image_read_without_format: 1, shader_storage_image_write_without_format: 1, vertex_pipeline_stores_and_atomics: 1, fragment_stores_and_atomics: 1, shader_sampled_image_array_dynamic_indexing: 1, shader_storage_image_array_dynamic_indexing: 1, image_cube_array: 1, ..Default::default() };
        let exts = [c"VK_EXT_external_memory_host".as_ptr(), c"VK_KHR_swapchain".as_ptr(), c"VK_EXT_custom_border_color".as_ptr(), c"VK_EXT_memory_budget".as_ptr(), c"VK_KHR_acceleration_structure".as_ptr(), c"VK_KHR_ray_query".as_ptr(), c"VK_KHR_deferred_host_operations".as_ptr()];
        let mut i = DeviceCreateInfo { p_next: at(&f11), queue_create_info_count: 1, p_queue_create_infos: at(&q), enabled_extension_count: if wanted { 7 } else { 4 }, pp_enabled_extension_names: exts.as_ptr() as u64, p_enabled_features: at(&features), ..Default::default() };
        let mut device = 0;
        if wanted && (c.create_device)(physical, &i, std::ptr::null(), &mut device) != SUCCESS { wanted = false; println!("NOTE  looks: this card or its driver has no rays; the picture is drawn without them"); f11.p_next = &mut f12 as *mut _ as u64; i.p_next = at(&f11); i.enabled_extension_count = 4; }
        if !wanted { ok((c.create_device)(physical, &i, std::ptr::null(), &mut device), "opening the card")?; }
        if wanted { MORE_USES.store(BUFFER_USAGE_ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_BIT_KHR | BUFFER_USAGE_ACCELERATION_STRUCTURE_STORAGE_BIT_KHR, std::sync::atomic::Ordering::Relaxed); }
        let (mut queue, mut window) = (0, 0);
        (c.get_device_queue)(device, family, 0, &mut queue);
        (c.get_device_queue)(device, family, many - 1, &mut window);
        let mut kinds = Default::default();
        (c.get_physical_device_memory_properties)(physical, &mut kinds);
        // BB_ROOM=8192: as if the card had only so many MB, for tests
        if let Some(mb) = std::env::var("BB_ROOM").ok().and_then(|v| v.parse::<u64>().ok()) { for h in &mut kinds.memory_heaps { if h.flags & MEMORY_HEAP_DEVICE_LOCAL_BIT != 0 { h.size = h.size.min(mb << 20); } } }

        // one set of everything the programs can choose from
        let binds: Vec<DescriptorSetLayoutBinding> = [(DESCRIPTOR_TYPE_SAMPLED_IMAGE, IMAGES), (DESCRIPTOR_TYPE_SAMPLER, SAMPLERS), (DESCRIPTOR_TYPE_STORAGE_IMAGE, STORES)].iter().enumerate().map(|(k, (t, n))| DescriptorSetLayoutBinding { binding: k as u32, descriptor_type: *t, descriptor_count: *n, stage_flags: SHADER_STAGE_ALL, ..Default::default() }).collect();
        let flags = [DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT | DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT | DESCRIPTOR_BINDING_UPDATE_UNUSED_WHILE_PENDING_BIT; 3];
        let more = DescriptorSetLayoutBindingFlagsCreateInfo { binding_count: 3, p_binding_flags: at(&flags), ..Default::default() };
        let i = DescriptorSetLayoutCreateInfo { p_next: at(&more), flags: DESCRIPTOR_SET_LAYOUT_CREATE_UPDATE_AFTER_BIND_POOL_BIT, binding_count: 3, p_bindings: at(&binds[..]), ..Default::default() };
        let mut set_layout = 0;
        ok((c.create_descriptor_set_layout)(device, &i, std::ptr::null(), &mut set_layout), "the layout of the set")?;
        let sizes = [DescriptorPoolSize { type_: DESCRIPTOR_TYPE_SAMPLED_IMAGE, descriptor_count: IMAGES }, DescriptorPoolSize { type_: DESCRIPTOR_TYPE_SAMPLER, descriptor_count: SAMPLERS }, DescriptorPoolSize { type_: DESCRIPTOR_TYPE_STORAGE_IMAGE, descriptor_count: STORES }];
        let i = DescriptorPoolCreateInfo { flags: DESCRIPTOR_POOL_CREATE_UPDATE_AFTER_BIND_BIT, max_sets: 1, pool_size_count: 3, p_pool_sizes: at(&sizes), ..Default::default() };
        let mut pool = 0;
        ok((c.create_descriptor_pool)(device, &i, std::ptr::null(), &mut pool), "the pool")?;
        let i = DescriptorSetAllocateInfo { descriptor_pool: pool, descriptor_set_count: 1, p_set_layouts: at(&set_layout), ..Default::default() };
        let mut set = 0;
        ok((c.allocate_descriptor_sets)(device, &i, &mut set), "the set")?;
        let range = PushConstantRange { stage_flags: SHADER_STAGE_ALL, offset: 0, size: 48 };
        let i = PipelineLayoutCreateInfo { set_layout_count: 1, p_set_layouts: at(&set_layout), push_constant_range_count: 1, p_push_constant_ranges: at(&range), ..Default::default() };
        let mut layout = 0;
        ok((c.create_pipeline_layout)(device, &i, std::ptr::null(), &mut layout), "the layout")?;
        let mut cache = 0;
        ok((c.create_pipeline_cache)(device, &Default::default(), std::ptr::null(), &mut cache), "the store of programs")?;

        let i = CommandPoolCreateInfo { flags: COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT, queue_family_index: family, ..Default::default() };
        let mut pool = 0;
        ok((c.create_command_pool)(device, &i, std::ptr::null(), &mut pool), "the pool of commands")?;
        let i = CommandBufferAllocateInfo { command_pool: pool, level: COMMAND_BUFFER_LEVEL_PRIMARY, command_buffer_count: 1, ..Default::default() };
        let i = CommandBufferAllocateInfo { command_buffer_count: LINES as u32, ..i };
        let mut lines = [0; LINES];
        ok((c.allocate_command_buffers)(device, &i, lines.as_mut_ptr()), "commands")?;
        let mut fence = 0;
        ok((c.create_fence)(device, &Default::default(), std::ptr::null(), &mut fence), "the sign that all is done")?;
        let mut other = Other::default();
        for f in &mut other.fences { ok((c.create_fence)(device, &Default::default(), std::ptr::null(), f), "the sign that a picture is done")?; }
        let mut more = [0; LINES];
        ok((c.allocate_command_buffers)(device, &i, more.as_mut_ptr()), "commands")?;
        other.lines = more.to_vec();
        let mut fronts = vec![0; 2 * LINES];
        ok((c.allocate_command_buffers)(device, &CommandBufferAllocateInfo { command_buffer_count: 2 * LINES as u32, ..i }, fronts.as_mut_ptr()), "commands")?;
        other.fronts = fronts.split_off(LINES);
        let mut clock = 0;
        if std::env::var_os("BB_CARD").is_some() {
            ok((c.create_query_pool)(device, &QueryPoolCreateInfo { query_type: QUERY_TYPE_TIMESTAMP, query_count: MARKS, ..Default::default() }, std::ptr::null(), &mut clock), "the card's clock")?;
            (c.reset_query_pool)(device, clock, 0, MARKS);
        }
        let mut g = Gfx { crew: Default::default(), owes: Default::default(), bounds: can.depth_bounds == 1, rays: wanted, clock: (clock, p.limits.timestamp_period), marks: vec![], last: 0, c, device, instance, physical, queue, window, family, kinds, set, layout, cache, now: lines[0], stopped: Default::default(), lines, fronts, front: false, other, turn: 0, line: 0, fence, open: false, dead: false, own: Piece::default(), used: 0, near: Piece::default(), used_near: 0, still: Piece::default(), mirror: None, given: (0, 0, 0), title: Piece::default(), table: Piece::default(), next: [0; 3], free: Default::default(), blocks: vec![], held: 0, many: PICTURES, short: false };
        g.own = g.buffer(OWN, true)?;
        g.near = g.buffer_of(NEAR, MEMORY_PROPERTY_DEVICE_LOCAL_BIT | MEMORY_PROPERTY_HOST_VISIBLE_BIT | MEMORY_PROPERTY_HOST_COHERENT_BIT).or_else(|_| g.buffer(NEAR, true))?;
        let card = (0..g.kinds.memory_heap_count as usize).filter(|k| g.kinds.memory_heaps[*k].flags & MEMORY_HEAP_DEVICE_LOCAL_BIT != 0).map(|k| g.kinds.memory_heaps[k].size).max().unwrap_or(0);
        // a mirror of the title's memory on the card. BB_STILL=0: none, BB_STILL=1: with memory for all of it, as before 26 Dec 2026
        let how = std::env::var("BB_STILL").unwrap_or_default();
        if how != "0" && sparse != 0 && how != "1" { match g.sparse(title.1) { Ok(p) => { g.still = p; g.mirror = Some(Mirror::new(title.1, card / 4)); } Err(e) => println!("NOTE  no mirror in parts: {e}") } }
        if how != "0" && g.still.card == 0 && card >= 11 << 30 { match g.buffer_of(title.1, MEMORY_PROPERTY_DEVICE_LOCAL_BIT) { Ok(p) => g.still = p, Err(e) => println!("NOTE  no mirror of the title's memory on the card: {e}") } }
        g.many = if card == 0 { PICTURES } else { (card / 16 * 9).min(PICTURES) };
        g.title = g.import(title.0, title.1)?;
        g.table = g.import(table.0, table.1)?;
        Ok(g)
    } }

    fn kind(&self, bits: u32, want: u32) -> Res<u32> { (0..self.kinds.memory_type_count).find(|k| bits >> k & 1 == 1 && self.kinds.memory_types[*k as usize].property_flags & want == want).ok_or("no memory of that kind on the card".into()) }
    fn address(&self, b: u64) -> u64 { let i = BufferDeviceAddressInfo { buffer: b, ..Default::default() }; unsafe { (self.c.get_buffer_device_address)(self.device, &i) } }
    pub fn buffer(&self, size: u64, seen: bool) -> Res<Piece> { self.buffer_of(size, if seen { MEMORY_PROPERTY_HOST_VISIBLE_BIT | MEMORY_PROPERTY_HOST_COHERENT_BIT | MEMORY_PROPERTY_HOST_CACHED_BIT } else { MEMORY_PROPERTY_DEVICE_LOCAL_BIT }) }
    fn buffer_of(&self, size: u64, want: u32) -> Res<Piece> { unsafe {
        let seen = want & MEMORY_PROPERTY_HOST_VISIBLE_BIT != 0;
        let i = BufferCreateInfo { size, usage: uses(), ..Default::default() };
        let mut p = Piece::default();
        ok((self.c.create_buffer)(self.device, &i, std::ptr::null(), &mut p.buffer), "a buffer")?;
        let mut r = MemoryRequirements::default();
        (self.c.get_buffer_memory_requirements)(self.device, p.buffer, &mut r);
        let kind = self.kind(r.memory_type_bits, want)?;
        p.memory = self.memory(r.size, kind, at(&ALL), "memory")?;
        ok((self.c.bind_buffer_memory)(self.device, p.buffer, p.memory, 0), "memory for a buffer")?;
        if seen { ok((self.c.map_memory)(self.device, p.memory, 0, size, 0, &mut p.seen as *mut u64 as *mut _), "a view of memory")?; }
        p.card = self.address(p.buffer);
        Ok(p)
    } }
    /// All memory of the card comes from here, so that we know how much it is.
    fn memory(&self, size: u64, kind: u32, more: u64, what: &str) -> Res<u64> {
        let i = MemoryAllocateInfo { p_next: more, allocation_size: size, memory_type_index: kind, ..Default::default() };
        let mut m = 0;
        ok(unsafe { (self.c.allocate_memory)(self.device, &i, std::ptr::null(), &mut m) }, what)?;
        if self.kinds.memory_types[kind as usize].property_flags & MEMORY_PROPERTY_DEVICE_LOCAL_BIT != 0 { let n = TAKEN.fetch_add(size, Relaxed) + size; crate::gpu::most("MB of the card taken at most", n >> 20); }
        Ok(m)
    }
    fn give(&self, memory: u64, size: u64) { TAKEN.fetch_sub(size, Relaxed); unsafe { (self.c.free_memory)(self.device, memory, std::ptr::null()) }; }
    /// A buffer that has no memory yet: `Mirror` says where some is needed.
    fn sparse(&mut self, size: u64) -> Res<Piece> { unsafe {
        let i = BufferCreateInfo { flags: BUFFER_CREATE_SPARSE_BINDING_BIT | BUFFER_CREATE_SPARSE_RESIDENCY_BIT, size: size.next_multiple_of(PAGE), usage: uses(), ..Default::default() };
        let mut p = Piece::default();
        ok((self.c.create_buffer)(self.device, &i, std::ptr::null(), &mut p.buffer), "a buffer in parts")?;
        let mut r = MemoryRequirements::default();
        (self.c.get_buffer_memory_requirements)(self.device, p.buffer, &mut r);
        if r.alignment > PAGE { return Err(format!("the card wants parts of {} bytes", r.alignment)); }
        p.memory = self.kind(r.memory_type_bits, MEMORY_PROPERTY_DEVICE_LOCAL_BIT)? as u64; // no memory of its own: which kind it takes
        let t = SemaphoreTypeCreateInfo { semaphore_type: SEMAPHORE_TYPE_TIMELINE, ..Default::default() };
        ok((self.c.create_semaphore)(self.device, &SemaphoreCreateInfo { p_next: at(&t), ..Default::default() }, std::ptr::null(), &mut self.given.0), "a sign for the parts")?;
        p.card = self.address(p.buffer);
        Ok(p)
    } }
    /// Whether the mirror may be written at this place; it gets memory there if it has none.
    pub fn want(&mut self, at_: u64, now: u64) -> bool {
        let Some(mut m) = self.mirror.take() else { return true };
        let yes = m.want(at_, now, || self.memory(SLAB, self.still.memory as u32, at(&ALL), "memory for the mirror").map_err(|e| println!("NOTE  {e}")).ok());
        crate::gpu::most("MB of the mirror at most", m.held() >> 20);
        self.mirror = Some(m); yes
    }
    /// Takes memory of the mirror back that was not used for so many pictures: which pages have none any more.
    pub fn thin(&self) -> bool { self.mirror.as_ref().is_some_and(|m| m.thin()) }
    pub fn rest(&mut self, now: u64, age: u64) -> Vec<u64> {
        let behind = self.behind();
        let Some(m) = &mut self.mirror else { return vec![] };
        let (gone, back) = m.rest(now, age, !self.open && !behind);
        for b in back { self.give(b, SLAB); }
        gone
    }
    /// Tells the card where the mirror's parts lie now. The work sent next waits for that.
    fn settle(&mut self) -> Res<()> { unsafe {
        let Some(m) = &mut self.mirror else { return Ok(()) };
        if m.changes.is_empty() { return Ok(()); }
        let _t = crate::gpu::took("telling the card where the mirror lies");
        let mut binds: Vec<SparseMemoryBind> = vec![];
        // the card may do them in any order: only the last word on each page counts
        let last: std::collections::BTreeMap<u32, Option<(u64, u64)>> = m.changes.drain(..).map(|c| (c.page, c.to)).collect();
        for (page, to) in last {
            let (memory, at) = to.unwrap_or((0, 0));
            let from = page as u64 * PAGE;
            match binds.last_mut() {
                Some(b) if b.memory == memory && b.resource_offset + b.size == from && (memory == 0 || b.memory_offset + b.size == at) => b.size += PAGE,
                _ => binds.push(SparseMemoryBind { resource_offset: from, size: PAGE, memory, memory_offset: at, flags: 0 }),
            }
        }
        self.given.1 += 1;
        let t = TimelineSemaphoreSubmitInfo { signal_semaphore_value_count: 1, p_signal_semaphore_values: at(&self.given.1), ..Default::default() };
        let b = SparseBufferMemoryBindInfo { buffer: self.still.buffer, bind_count: binds.len() as u32, p_binds: at(&binds[..]) };
        let i = BindSparseInfo { p_next: at(&t), buffer_bind_count: 1, p_buffer_binds: at(&b), signal_semaphore_count: 1, p_signal_semaphores: at(&self.given.0), ..Default::default() };
        let _q = QUEUE.lock().unwrap();
        ok((self.c.queue_bind_sparse)(self.queue, 1, &i, 0), "the places of the mirror")
    } }
    /// Gives a buffer of `buffer` back; the card must be done with it.
    pub fn drop_buffer(&self, p: Piece, size: u64) {
        let mut r = MemoryRequirements::default();
        unsafe { (self.c.get_buffer_memory_requirements)(self.device, p.buffer, &mut r); (self.c.destroy_buffer)(self.device, p.buffer, std::ptr::null()); }
        self.give(p.memory, r.size.max(size));
    }
    /// Room for a picture in the PC's own memory, and giving it back. Not counted as the card's.
    pub fn aside(&self, size: u64) -> Res<Piece> { self.buffer_of(size, MEMORY_PROPERTY_HOST_VISIBLE_BIT | MEMORY_PROPERTY_HOST_COHERENT_BIT | MEMORY_PROPERTY_HOST_CACHED_BIT) }
    pub fn drop_aside(&self, p: Piece) { unsafe { (self.c.destroy_buffer)(self.device, p.buffer, std::ptr::null()); (self.c.free_memory)(self.device, p.memory, std::ptr::null()); } }
    /// Gives the card memory that is already there.
    fn import(&self, from: u64, size: u64) -> Res<Piece> { unsafe {
        const HOST: u32 = EXTERNAL_MEMORY_HANDLE_TYPE_HOST_ALLOCATION_BIT_EXT;
        let size = size.next_multiple_of(0x1000);
        let e = ExternalMemoryBufferCreateInfo { handle_types: HOST, ..Default::default() };
        let i = BufferCreateInfo { p_next: at(&e), size, usage: uses(), ..Default::default() };
        let mut p = Piece { seen: from, ..Default::default() };
        ok((self.c.create_buffer)(self.device, &i, std::ptr::null(), &mut p.buffer), "a buffer over the title's memory")?;
        let mut r = MemoryRequirements::default();
        (self.c.get_buffer_memory_requirements)(self.device, p.buffer, &mut r);
        let mut h = MemoryHostPointerPropertiesEXT::default();
        ok((self.c.get_memory_host_pointer_properties_ext)(self.device, HOST, from as *const _, &mut h), "a look at the title's memory")?;
        let kind = self.kind(r.memory_type_bits & h.memory_type_bits, 0)?;
        let host = ImportMemoryHostPointerInfoEXT { p_next: at(&ALL), handle_type: HOST, p_host_pointer: from, ..Default::default() };
        let i = MemoryAllocateInfo { p_next: at(&host), allocation_size: size, memory_type_index: kind, ..Default::default() };
        ok((self.c.allocate_memory)(self.device, &i, std::ptr::null(), &mut p.memory), "the title's memory for the card")?;
        ok((self.c.bind_buffer_memory)(self.device, p.buffer, p.memory, 0), "the title's memory in a buffer")?;
        p.card = self.address(p.buffer);
        Ok(p)
    } }

    // ---- two pictures at once
    /// Hands over all of a picture and does not wait: what follows is written with other lines and into other buffers. Only one picture
    /// may be at work behind the one being written, so this first waits for the one before. The number `after` wants comes back.
    pub fn turn_over(&mut self) -> Res<u64> { unsafe {
        self.wait_sent()?;
        self.begin()?;
        if self.other.own.buffer == 0 { self.other.own = self.buffer(OWN, true)?; self.other.near = self.buffer_of(NEAR, MEMORY_PROPERTY_DEVICE_LOCAL_BIT | MEMORY_PROPERTY_HOST_VISIBLE_BIT | MEMORY_PROPERTY_HOST_COHERENT_BIT).or_else(|_| self.buffer(NEAR, true))?; }
        self.barrier();
        ok((self.c.end_command_buffer)(self.now), "the end of the commands")?;
        self.open = false;
        let (b, many) = self.both()?;
        self.settle()?;
        let w = SemaphoreSubmitInfo { semaphore: self.given.0, value: self.given.1, stage_mask: PIPELINE_STAGE_2_ALL_COMMANDS_BIT, ..Default::default() };
        let s = SubmitInfo2 { wait_semaphore_info_count: (self.given.1 > self.given.2) as u32, p_wait_semaphore_infos: at(&w), command_buffer_info_count: many, p_command_buffer_infos: at(&b), ..Default::default() };
        let n = self.other.sent + 1;
        let fence = self.other.fences[(n % 2) as usize];
        { let _q = QUEUE.lock().unwrap(); ok((self.c.queue_submit2)(self.queue, 1, &s, fence), "sending the commands")?; }
        self.other.sent = n; // only now: nobody would ever tell the end of one that was not taken
        let (c, device) = (self.c, self.device);
        after(move || {
            let r = (c.wait_for_fences)(device, 1, &fence, 1, 20_000_000_000);
            if r == 0 { (c.reset_fences)(device, 1, &fence); }
            *DONE.0.lock().unwrap() = if r == 0 { n } else { u64::MAX };
            DONE_NOW.store(if r == 0 { n } else { u64::MAX }, std::sync::atomic::Ordering::Release);
            DONE.1.notify_all();
        });
        std::mem::swap(&mut self.own, &mut self.other.own); std::mem::swap(&mut self.near, &mut self.other.near);
        for (a, b) in self.lines.iter_mut().zip(&mut self.other.lines) { std::mem::swap(a, b); }
        std::mem::swap(&mut self.fronts, &mut self.other.fronts);
        self.turn = 0; self.now = self.lines[0]; (self.used, self.used_near) = (0, 0);
        self.begin()?;
        Ok(n)
    } }
    /// Whether the picture before is still at work.
    pub fn behind(&self) -> bool { self.other.sent > 0 && DONE_NOW.load(std::sync::atomic::Ordering::Acquire) < self.other.sent }
    /// Comes back when the picture before is done.
    pub fn wait_sent(&mut self) -> Res<()> {
        let sent = self.other.sent;
        if sent == 0 { return Ok(()); }
        let d = DONE.1.wait_while(DONE.0.lock().unwrap(), |d| *d < sent).unwrap();
        if *d == u64::MAX { self.dead = true; return Err("Vulkan: the card is not done after 20 seconds, or lost".into()); }
        Ok(())
    }

    // ---- the line of commands
    /// Where the next command is written. Whoever asks writes something, so the next `barrier` is needed again.
    pub fn commands(&self) -> u64 { self.stopped.set(false); self.now }
    pub fn begin(&mut self) -> Res<()> { unsafe {
        if self.dead { return Err("the card has stopped answering; nothing more is drawn".into()); }
        if self.open { return Ok(()); }
        let i = CommandBufferBeginInfo { flags: COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT, ..Default::default() };
        ok((self.c.begin_command_buffer)(self.commands(), &i), "new commands")?;
        self.bind();
        self.open = true; self.line += 1;
        Ok(())
    } }
    /// Our set of everything, for the line that is being written.
    pub fn bind(&self) { for p in [PIPELINE_BIND_POINT_GRAPHICS, PIPELINE_BIND_POINT_COMPUTE] { unsafe { (self.c.cmd_bind_descriptor_sets)(self.commands(), p, self.layout, 0, 1, &self.set, 0, std::ptr::null()) }; } }
    /// Copies from the title's memory to `near`, done before all of the line that is being written.
    pub fn before(&mut self, c: &[BufferCopy]) -> Res<()> { unsafe {
        let line = std::mem::replace(&mut self.now, self.fronts[self.turn]);
        if !self.front {
            let r = (self.c.begin_command_buffer)(self.commands(), &CommandBufferBeginInfo { flags: COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT, ..Default::default() });
            if r != 0 { self.now = line; return ok(-1, "new commands for copies"); }
            self.front = true; self.barrier();
        }
        (self.c.cmd_copy_buffer)(self.commands(), self.title.buffer, self.near.buffer, c.len() as u32, c.as_ptr());
        self.now = line;
        Ok(())
    } }
    /// What is handed over: the line, and before it the copies it needs.
    fn both(&mut self) -> Res<([CommandBufferSubmitInfo; 2], u32)> {
        self.crew.finish();
        let one = |b: u64| CommandBufferSubmitInfo { command_buffer: b, ..Default::default() };
        if !std::mem::take(&mut self.front) { return Ok(([one(self.now), one(0)], 1)); }
        let line = std::mem::replace(&mut self.now, self.fronts[self.turn]);
        self.stopped.set(false); // that was said of the other line
        self.barrier();
        self.stopped.set(false);
        self.now = line;
        ok(unsafe { (self.c.end_command_buffer)(self.fronts[self.turn]) }, "the end of the copies")?;
        Ok(([one(self.fronts[self.turn]), one(line)], 2))
    }
    /// Notes when the card has done all before this; what follows is counted as `what` up to the next mark.
    pub fn mark(&mut self, what: impl FnOnce() -> String) {
        if self.clock.0 == 0 || !self.open || self.marks.len() >= MARKS as usize { return; }
        unsafe { (self.c.cmd_write_timestamp2)(self.now, PIPELINE_STAGE_2_ALL_COMMANDS_BIT, self.clock.0, self.marks.len() as u32) };
        self.marks.push(what());
    }
    /// After a wait: how long the card took for each piece.
    fn tell(&mut self) {
        let marks = std::mem::take(&mut self.marks);
        if marks.is_empty() { return; }
        let mut t = vec![0u64; marks.len()];
        let r = unsafe { (self.c.get_query_pool_results)(self.device, self.clock.0, 0, t.len() as u32, t.len() * 8, t.as_mut_ptr() as *mut _, 8, QUERY_RESULT_64_BIT) };
        unsafe { (self.c.reset_query_pool)(self.device, self.clock.0, 0, MARKS) };
        if r != 0 { return; }
        let us = |a: u64, b: u64| b.saturating_sub(a) as f32 * self.clock.1 / 1000.0;
        let mut o = String::new();
        if self.last != 0 { o += &format!("CARD  {:.1} us: nothing to do\n", us(self.last, t[0])); }
        for k in 0..t.len() - 1 { o += &format!("CARD  {:.1} us: {}\n", us(t[k], t[k + 1]), marks[k]); }
        print!("{o}");
        self.last = *t.last().unwrap();
    }
    /// Hands over what is written so far and goes on writing, so that the card works meanwhile. What `end` promises comes with `end` only.
    pub fn send(&mut self) -> Res<()> { unsafe {
        if !self.open || self.turn + 1 >= LINES { return Ok(()); }
        self.barrier();
        if !self.marks.is_empty() { self.mark(|| "nothing to do".into()); }
        ok((self.c.end_command_buffer)(self.now), "the end of the commands")?;
        self.open = false;
        let (b, many) = self.both()?;
        self.settle()?;
        let w = SemaphoreSubmitInfo { semaphore: self.given.0, value: self.given.1, stage_mask: PIPELINE_STAGE_2_ALL_COMMANDS_BIT, ..Default::default() };
        let s = SubmitInfo2 { wait_semaphore_info_count: (self.given.1 > self.given.2) as u32, p_wait_semaphore_infos: at(&w), command_buffer_info_count: many, p_command_buffer_infos: at(&b), ..Default::default() };
        { let _q = QUEUE.lock().unwrap(); ok((self.c.queue_submit2)(self.queue, 1, &s, 0), "sending the commands")?; }
        self.turn += 1; self.now = self.lines[self.turn];
        self.begin()?;
        if !self.marks.is_empty() { self.mark(|| "the start of a line".into()); }
        Ok(())
    } }
    /// Sends all commands and waits until they are done. Our own numbers stay: a draw in the making may need them. The caller sets `used` back.
    pub fn end(&mut self) -> Res<()> { unsafe {
        if !self.open { return Ok(()); }
        self.barrier();
        if !self.marks.is_empty() { self.mark(|| "nothing to do".into()); }
        ok((self.c.end_command_buffer)(self.now), "the end of the commands")?;
        self.open = false;
        let (b, many) = self.both()?;
        self.settle()?;
        let w = SemaphoreSubmitInfo { semaphore: self.given.0, value: self.given.1, stage_mask: PIPELINE_STAGE_2_ALL_COMMANDS_BIT, ..Default::default() };
        let s = SubmitInfo2 { wait_semaphore_info_count: (self.given.1 > self.given.2) as u32, p_wait_semaphore_infos: at(&w), command_buffer_info_count: many, p_command_buffer_infos: at(&b), ..Default::default() };
        { let _q = QUEUE.lock().unwrap(); ok((self.c.queue_submit2)(self.queue, 1, &s, self.fence), "sending the commands")?; }
        // "not yet" is no error to Vulkan. Nothing may be used again before the card is done, so after 20 seconds we stop for good.
        let r = (self.c.wait_for_fences)(self.device, 1, &self.fence, 1, 20_000_000_000);
        if r != 0 { self.dead = true; return Err(format!("Vulkan: the card is not done after 20 seconds, or lost (answer {r})")); }
        ok((self.c.reset_fences)(self.device, 1, &self.fence), "the sign")?;
        self.turn = 0; self.now = self.lines[0]; self.given.2 = self.given.1;
        self.wait_sent()?;
        self.tell();
        Ok(())
    } }
    /// Time to send everything, before the next draw.
    pub fn full(&self) -> bool { self.used > OWN / 2 || self.used_near > NEAR_FULL }
    /// Everything before is finished and seen by everything after.
    pub fn barrier(&self) {
        self.owes.set(false);
        if self.stopped.get() { crate::gpu::count("stops of the card that stood there already"); return; }
        crate::gpu::count("stops of the card"); unsafe {
        let m = MemoryBarrier2 { src_stage_mask: PIPELINE_STAGE_2_ALL_COMMANDS_BIT, src_access_mask: ACCESS_2_MEMORY_WRITE_BIT, dst_stage_mask: PIPELINE_STAGE_2_ALL_COMMANDS_BIT | PIPELINE_STAGE_2_HOST_BIT, dst_access_mask: ACCESS_2_MEMORY_READ_BIT | ACCESS_2_MEMORY_WRITE_BIT | ACCESS_2_HOST_READ_BIT, ..Default::default() };
        let d = DependencyInfo { memory_barrier_count: 1, p_memory_barriers: at(&m), ..Default::default() };
        (self.c.cmd_pipeline_barrier2)(self.now, &d);
        self.stopped.set(true);
    } }
    /// Room for our own data until the card is done: its place in `own`, or nothing when the commands must be sent first.
    pub fn room(&mut self, size: u64) -> Option<u64> { let a = self.used.next_multiple_of(256); if a + size > OWN { return None; } self.used = a + size; Some(a) }

    /// The same for a table, which can also be read elsewhere: the last piece stays free for what a draw cannot do without.
    pub fn room_table(&mut self, size: u64) -> Option<u64> { if self.used_near + size > NEAR_LAST { return None; } self.room_near(size) }
    pub fn room_near(&mut self, size: u64) -> Option<u64> { let a = self.used_near.next_multiple_of(64); if a + size > NEAR { return None; } self.used_near = a + size; Some(a) }

    // ---- pictures
    /// Room for a picture in one of the large blocks: which one, and where. Asking the driver for each picture by itself took long just
    /// when a new street comes with a hundred of them.
    fn shared(&mut self, kind: u32, size: u64, step: u64) -> Res<(u64, u64)> {
        // the fullest first, so that the others become empty and can go
        self.blocks.sort_by_cached_key(|b| b.free.iter().map(|x| x.1).sum::<u64>());
        for b in self.blocks.iter_mut().filter(|b| b.kind == kind) { if let Some(at) = b.take(size, step) { return Ok((b.memory, at)); } }
        let memory = self.memory(SHARED, kind, 0, "a block for pictures")?;
        crate::gpu::count("blocks for pictures");
        let mut b = Shared { memory, kind, free: vec![(0, SHARED)] };
        let at = b.take(size, step).ok_or("a picture larger than a block")?;
        self.blocks.push(b);
        Ok((memory, at))
    }
    /// The picture, its memory (nothing when it lies in a block), where in the block, and how large.
    pub fn image(&mut self, i: &ImageCreateInfo) -> Res<(u64, Place, u64)> { let _t = crate::gpu::took("making pictures"); unsafe {
        let mut image = 0;
        ok((self.c.create_image)(self.device, i, std::ptr::null(), &mut image), "a picture")?;
        let mut r = MemoryRequirements::default();
        (self.c.get_image_memory_requirements)(self.device, image, &mut r);
        // the PC's other programs need the card too. A little more is allowed until what is not used has gone (`State::spare`)
        if self.held + r.size > self.many { self.short = true; }
        if self.held + r.size > self.many / 4 * 5 { (self.c.destroy_image)(self.device, image, std::ptr::null()); return Err("the pictures take as much of the card as we allow them".into()); }
        let kind = self.kind(r.memory_type_bits, MEMORY_PROPERTY_DEVICE_LOCAL_BIT)?;
        let share = r.size <= LARGEST && aspect(i.format) == IMAGE_ASPECT_COLOR_BIT;
        let (memory, at_) = if share { self.shared(kind, r.size, r.alignment)? } else {
            (self.memory(r.size, kind, 0, "memory for a picture")?, 0)
        };
        ok((self.c.bind_image_memory)(self.device, image, memory, at_), "memory in a picture")?;
        // from now on it stays in the one general state
        let b = ImageMemoryBarrier2 { src_stage_mask: PIPELINE_STAGE_2_ALL_COMMANDS_BIT, dst_stage_mask: PIPELINE_STAGE_2_ALL_COMMANDS_BIT, dst_access_mask: ACCESS_2_MEMORY_READ_BIT | ACCESS_2_MEMORY_WRITE_BIT, new_layout: IMAGE_LAYOUT_GENERAL, image, subresource_range: whole(aspect(i.format)), src_queue_family_index: u32::MAX, dst_queue_family_index: u32::MAX, ..Default::default() };
        let d = DependencyInfo { image_memory_barrier_count: 1, p_image_memory_barriers: at(&b), ..Default::default() };
        self.begin()?;
        (self.c.cmd_pipeline_barrier2)(self.commands(), &d);
        // what lay in the block before must not show: some pictures are looked at before anything is put into them
        if share && !(FORMAT_BC1_RGB_UNORM_BLOCK..=FORMAT_BC7_SRGB_BLOCK).contains(&i.format) {
            (self.c.cmd_clear_color_image)(self.commands(), image, IMAGE_LAYOUT_GENERAL, &ClearColorValue { float32: [0.0; 4] }, 1, &whole(IMAGE_ASPECT_COLOR_BIT));
            self.barrier();
        }
        self.held += r.size;
        crate::gpu::most("MB of pictures at most", self.held >> 20);
        Ok((image, Place { memory, at: at_, shared: share }, r.size))
    } }
    /// Gives a picture back. Only when the card is done with everything that uses it. Views come with their place in the set, if they have one.
    pub fn drop_image(&mut self, (image, place, size): (u64, Place, u64), views: impl Iterator<Item = (u64, Option<(usize, u32)>)>) { unsafe {
        for (v, place) in views { (self.c.destroy_image_view)(self.device, v, std::ptr::null()); if let Some((binding, k)) = place { self.free[binding].push(k); } }
        (self.c.destroy_image)(self.device, image, std::ptr::null());
        if place.shared {
            if let Some(k) = self.blocks.iter().position(|b| b.memory == place.memory) {
                self.blocks[k].give(place.at, size);
                // one empty block stays for the next street, more go back
                if self.blocks.iter().filter(|b| b.empty()).count() > 1 { if let Some(k) = self.blocks.iter().rposition(|b| b.empty()) { let b = self.blocks.swap_remove(k); self.give(b.memory, SHARED); } }
            }
        } else { self.give(place.memory, size); }
        self.held -= size;
    } }
    /// What the driver says of the card's own memory, in bytes: what this program takes of it, all included, and how much it may take now.
    pub fn budget(&self) -> (u64, u64) {
        let b = PhysicalDeviceMemoryBudgetPropertiesEXT::default();
        let mut p = PhysicalDeviceMemoryProperties2 { p_next: at(&b), ..Default::default() };
        unsafe { (self.c.get_physical_device_memory_properties2)(self.physical, &mut p) };
        let b = unsafe { std::ptr::read_volatile(&b) };
        // BB_ROOM counts here too
        (0..self.kinds.memory_heap_count as usize).filter(|k| self.kinds.memory_heaps[*k].flags & MEMORY_HEAP_DEVICE_LOCAL_BIT != 0).map(|k| (b.heap_usage[k], b.heap_budget[k].min(self.kinds.memory_heaps[k].size))).max_by_key(|x| x.1).unwrap_or_default()
    }
    pub fn taken() -> u64 { TAKEN.load(Relaxed) }
    /// For BB_ROOMS: all we took, and how much of the blocks lies empty.
    pub fn rooms(&self) -> String {
        let free: u64 = self.blocks.iter().flat_map(|b| b.free.iter().map(|f| f.1)).sum();
        format!("{} blocks for them with {} MB free, the mirror {} MB ({} given out), all {} MB", self.blocks.len(), free >> 20, self.mirror.as_ref().map_or(self.still.card.min(1) * 6144, |m| m.held() >> 20), self.mirror.as_ref().map_or(0, |m| m.pages() >> 20), TAKEN.load(Relaxed) >> 20)
    }
    /// How many places for pictures are taken.
    pub fn places(&self) -> u32 { self.next[0] - self.free[0].len() as u32 }
    pub fn view(&self, i: &ImageViewCreateInfo) -> Res<u64> { let mut v = 0; ok(unsafe { (self.c.create_image_view)(self.device, i, std::ptr::null(), &mut v) }, "a view of a picture")?; Ok(v) }
    /// Puts a view or a sampler into the set; its number there.
    pub fn choose(&mut self, binding: u32, thing: u64) -> Res<u32> {
        let k = if let Some(k) = self.free[binding as usize].pop() { k } else {
            let k = self.next[binding as usize];
            if k >= [IMAGES, SAMPLERS, STORES][binding as usize] { return Err("the set of pictures is full".into()); }
            self.next[binding as usize] += 1; k
        };
        let i = if binding == 1 { DescriptorImageInfo { sampler: thing, ..Default::default() } } else { DescriptorImageInfo { image_view: thing, image_layout: IMAGE_LAYOUT_GENERAL, ..Default::default() } };
        let w = WriteDescriptorSet { dst_set: self.set, dst_binding: binding, dst_array_element: k, descriptor_count: 1, descriptor_type: [DESCRIPTOR_TYPE_SAMPLED_IMAGE, DESCRIPTOR_TYPE_SAMPLER, DESCRIPTOR_TYPE_STORAGE_IMAGE][binding as usize], p_image_info: at(&i), ..Default::default() };
        unsafe { (self.c.update_descriptor_sets)(self.device, 1, &w, 0, std::ptr::null()) };
        Ok(k)
    }
    pub fn program(&self, words: &[u32]) -> Res<u64> { let i = ShaderModuleCreateInfo { code_size: words.len() * 4, p_code: at(words), ..Default::default() }; let mut m = 0; ok(unsafe { (self.c.create_shader_module)(self.device, &i, std::ptr::null(), &mut m) }, "a program")?; Ok(m) }
}
pub fn aspect(format: u32) -> u32 { match format { vk::FORMAT_D32_SFLOAT | vk::FORMAT_D16_UNORM => IMAGE_ASPECT_DEPTH_BIT, vk::FORMAT_D32_SFLOAT_S8_UINT => IMAGE_ASPECT_DEPTH_BIT | IMAGE_ASPECT_STENCIL_BIT, _ => IMAGE_ASPECT_COLOR_BIT } }
pub fn whole(aspect: u32) -> ImageSubresourceRange { ImageSubresourceRange { aspect_mask: aspect, base_mip_level: 0, level_count: u32::MAX, base_array_layer: 0, layer_count: u32::MAX } }
