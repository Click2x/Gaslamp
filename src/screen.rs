// SPDX-License-Identifier: GPL-3.0-or-later
//! Our window, and the way of a finished picture into it. The window has a thread of its own; pictures come from the screen's
//! clock. A picture is scaled to fit, with black beside it. F11 or Alt+Enter: the whole screen, and back. Closing the window
//! ends the program, but not in the middle of a save.
use crate::{gfx::{at, ok, whole, Gfx, Piece, Res, QUEUE}, pad::WINDOW, vk::*};
use std::{sync::{atomic::{AtomicBool, AtomicU64, Ordering::Relaxed}, mpsc, Mutex}, time::Duration};

#[repr(C)]
struct Class { size: u32, style: u32, f: extern "system" fn(u64, u32, u64, i64) -> i64, more: [i32; 2], instance: u64, icon: u64, cursor: u64, brush: u64, menu: u64, name: *const u16, small: u64 }
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)]
#[derive(Clone, Copy)]
struct Placement { size: u32, rest: [u32; 10] }
#[repr(C)]
struct Monitor { size: u32, all: Rect, work: Rect, flags: u32 }
#[link(name = "user32")]
extern "system" {
    fn SetProcessDpiAwarenessContext(v: isize) -> i32;
    fn RegisterClassExW(c: *const Class) -> u16;
    fn CreateWindowExW(more: u32, class: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: u64, menu: u64, instance: u64, with: u64) -> u64;
    fn FindWindowW(class: *const u16, name: *const u16) -> u64;
    fn AdjustWindowRectEx(r: *mut Rect, style: u32, menu: i32, more: u32) -> i32;
    fn DefWindowProcW(w: u64, m: u32, a: u64, b: i64) -> i64;
    fn GetMessageW(m: *mut [u64; 6], w: u64, from: u32, to: u32) -> i32;
    fn TranslateMessage(m: *const [u64; 6]) -> i32;
    fn DispatchMessageW(m: *const [u64; 6]) -> i64;
    fn ShowWindow(w: u64, how: i32) -> i32;
    fn SetForegroundWindow(w: u64) -> i32;
    fn SetWindowTextW(w: u64, t: *const u16) -> i32;
    fn PostMessageW(w: u64, m: u32, a: u64, b: i64) -> i32;
    fn SetTimer(w: u64, id: u64, ms: u32, f: u64) -> u64;
    fn LoadCursorW(i: u64, name: u64) -> u64;
    fn LoadImageW(i: u64, name: u64, kind: u32, w: i32, h: i32, how: u32) -> u64;
    fn GetSystemMetrics(n: i32) -> i32;
    fn GetForegroundWindow() -> u64;
    fn SetCursor(c: u64) -> u64;
    fn GetClientRect(w: u64, r: *mut Rect) -> i32;
    fn GetWindowPlacement(w: u64, p: *mut Placement) -> i32;
    fn SetWindowPlacement(w: u64, p: *const Placement) -> i32;
    fn SetWindowLongPtrW(w: u64, what: i32, v: i64) -> i64;
    fn SetWindowPos(w: u64, after: u64, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn MonitorFromWindow(w: u64, how: u32) -> u64;
    fn MonitorFromPoint(p: u64, how: u32) -> u64;
    fn GetMonitorInfoW(m: u64, i: *mut Monitor) -> i32;
}
#[link(name = "gdi32")]
extern "system" { fn GetStockObject(n: i32) -> u64; }
#[link(name = "kernel32")]
extern "system" { fn GetModuleHandleW(n: *const u16) -> u64; fn SetThreadExecutionState(f: u32) -> u32; fn GetCurrentProcess() -> u64; fn SetConsoleCtrlHandler(f: extern "system" fn(u32) -> i32, add: i32) -> i32; fn TerminateProcess(p: u64, code: u32) -> i32; }

const STYLE: u32 = 0x00cf_0000; // a plain window with a frame
const SEEN: u32 = 0x1000_0000;
fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
fn monitor(m: u64) -> Monitor { let mut i = Monitor { size: size_of::<Monitor>() as u32, all: Rect::default(), work: Rect { left: 0, top: 0, right: 1280, bottom: 720 }, flags: 0 }; unsafe { GetMonitorInfoW(m, &mut i) }; i }

/// Opens the window and comes back when it is there. `quiet`: it does not come to the front, for runs that nobody plays.
pub fn open(quiet: bool) -> Res<()> {
    if unsafe { FindWindowW(wide("bb-port").as_ptr(), std::ptr::null()) } != 0 { return Err("it runs already: two at once would write the same saves".into()); }
    let (tell, told) = mpsc::channel();
    std::thread::spawn(move || unsafe {
        SetConsoleCtrlHandler(told_to_end, 1);
        SetProcessDpiAwarenessContext(-4); // real points, not scaled ones
        let (instance, name) = (GetModuleHandleW(std::ptr::null()), wide("bb-port"));
        let icon = |n: i32| LoadImageW(instance, 1, 1, GetSystemMetrics(n), GetSystemMetrics(n), 0); // put into the program by build.rs
        RegisterClassExW(&Class { size: size_of::<Class>() as u32, style: 0, f: message, more: [0; 2], instance, icon: icon(11), cursor: LoadCursorW(0, 32512), brush: GetStockObject(4), menu: 0, name: name.as_ptr(), small: icon(49) });
        let mut frame = Rect::default();
        AdjustWindowRectEx(&mut frame, STYLE, 0, 0);
        let (fw, fh, work) = (frame.right - frame.left, frame.bottom - frame.top, monitor(MonitorFromPoint(0, 1)).work);
        let (room_w, room_h) = (work.right - work.left, work.bottom - work.top);
        // four fifths of the free screen at most, and never larger than the picture
        let looks = crate::looks::looks();
        let (lw, lh) = (looks.width as i32, looks.height as i32);
        let w = lw.min((room_w * 4 / 5 - fw).min((room_h * 9 / 10 - fh) * lw / lh)).max(320);
        let (cx, cy) = (w + fw, w * lh / lw + fh);
        let h = CreateWindowExW(0, name.as_ptr(), wide("Gaslamp").as_ptr(), STYLE, work.left + (room_w - cx) / 2, work.top + (room_h - cy) / 2, cx, cy, 0, 0, instance, 0);
        if h != 0 {
            SetTimer(h, 1, 1000, 0);
            SetTimer(h, 2, 100, 0); // whose the mouse is
            crate::mouse::begin(h);
            ShowWindow(h, if quiet { 4 } else { 5 });
            // BB_WINDOW=full: a run to be watched. It covers the whole screen, but what is typed still goes where it went before
            if quiet && std::env::var("BB_WINDOW").is_ok_and(|v| v == "full") { full(h); SetWindowPos(h, u64::MAX, 0, 0, 0, 0, 0x13); }
            if !quiet { if looks.full { full(h); } SetForegroundWindow(h); SetThreadExecutionState(0x8000_0003); } // the screen stays on while somebody plays with a controller
        }
        WINDOW.store(h, Relaxed);
        let _ = tell.send(h);
        if h == 0 { return; }
        let mut m = [0u64; 6];
        while GetMessageW(&mut m, 0, 0, 0) > 0 { TranslateMessage(&m); DispatchMessageW(&m); }
    });
    if told.recv().unwrap_or(0) == 0 { return Err("Windows gives no window".into()); }
    Ok(())
}
static FULL: AtomicBool = AtomicBool::new(false);
const WHOLE: u32 = 0x8002;
/// From another thread: the whole screen, or not.
pub fn whole_screen(yes: bool) { unsafe { PostMessageW(WINDOW.load(Relaxed), WHOLE, yes as u64, 0); } }
static BEFORE: Mutex<Placement> = Mutex::new(Placement { size: 44, rest: [0; 10] });
fn full(w: u64) { unsafe {
    let mut p = BEFORE.lock().unwrap();
    if FULL.fetch_xor(true, Relaxed) {
        SetWindowLongPtrW(w, -16, (STYLE | SEEN) as i64);
        SetWindowPlacement(w, &*p);
        SetWindowPos(w, 0, 0, 0, 0, 0, 0x227);
    } else {
        GetWindowPlacement(w, &mut *p);
        let m = monitor(MonitorFromWindow(w, 2)).all;
        SetWindowLongPtrW(w, -16, (0x8000_0000 | SEEN) as i64);
        SetWindowPos(w, 0, m.left, m.top, m.right - m.left, m.bottom - m.top, 0x220);
    }
} }
extern "system" fn message(w: u64, m: u32, a: u64, b: i64) -> i64 {
    match m {
        0x10 => { leave(); 0 }
        0x100 if a == 0x1b && crate::typed::on() => { crate::typed::buttons(0x2000); 0 }
        0x102 if crate::typed::letter(a as u16) => 0,
        0x100 if a == 0x7a => { if b >> 30 & 1 == 0 { full(w); } 0 }
        0x104 if a == 0x0d => { if b >> 30 & 1 == 0 { full(w); } 0 }
        0x106 if a == 0x0d => 0, // no sound for it
        0x100 if a == 0x70 || a == 0x1b && crate::launch::open() => { if b >> 30 & 1 == 0 { crate::launch::toggle(); } 0 } // F1: our menu; Esc closes it
        0x100 if a == 0x71 => { if b >> 30 & 1 == 0 { crate::launch::numbers(); } 0 } // F2: numbers over the picture
        0x100 if a == 0x72 => { if b >> 30 & 1 == 0 { crate::dev::photo(); } 0 } // F3: photo mode
        0x100 if a == 0x73 => { if b >> 30 & 1 == 0 { crate::launch::studio(); } 0 } // F4: our developer menu
        0x100 if (0x74..0x78).contains(&a) => { if b >> 30 & 1 == 0 { crate::dev::key(a as usize - 0x74); } 0 } // F5 to F8: the makers' test switches
        0xff => { crate::mouse::told(b as u64); unsafe { DefWindowProcW(w, m, a, b) } }
        0x113 if a == 2 => { crate::mouse::hold(w, crate::looks::looks().mouse > 0 && WINDOW.load(Relaxed) == w && unsafe { GetForegroundWindow() } == w && crate::dev::plays() && !crate::launch::open()); 0 }
        WHOLE => { if FULL.load(Relaxed) != (a != 0) { full(w); } 0 }
        0x112 if a & 0xfff0 == 0xf100 => 0, // Alt alone would open a menu we do not have, and everything would wait
        0x20 if (FULL.load(Relaxed) || crate::mouse::ours()) && b & 0xffff == 1 => { unsafe { SetCursor(0) }; 1 }
        0x113 => {
            static LAST: AtomicU64 = AtomicU64::new(0);
            let n = crate::video::shown();
            static LAST_PUT: AtomicU64 = AtomicU64::new(0);
            let put = PUT.load(Relaxed);
            let (own, all) = (n - LAST.swap(n, Relaxed).min(n), put - LAST_PUT.swap(put, Relaxed).min(put));
            let title = if LEAVING.load(Relaxed) { "Gaslamp: ending".into() } else if crate::looks::looks().frames > 30 { format!("Gaslamp: {own} pictures per second, {all} shown") } else { format!("Gaslamp: {own} pictures per second") };
            unsafe { SetWindowTextW(w, wide(&title).as_ptr()) };
            0
        }
        _ => unsafe { DefWindowProcW(w, m, a, b) },
    }
}
/// The black window with text is closed, or Ctrl+C: Windows leaves us five seconds.
extern "system" fn told_to_end(_why: u32) -> i32 { crate::saves::quiet(Duration::from_secs(4)); unsafe { TerminateProcess(GetCurrentProcess(), 0) } }
static LEAVING: AtomicBool = AtomicBool::new(false);
/// Ends the program. Saving is given time to come to its end, 30 seconds at most; then no new save can begin.
fn leave() {
    if LEAVING.swap(true, Relaxed) { return; }
    std::thread::spawn(|| {
        crate::saves::quiet(Duration::from_secs(30));
        crate::pad::still();
        println!("END   the window was closed after {:.1} s, picture {}", crate::ours::world().began.elapsed().as_secs_f32(), crate::video::shown());
        unsafe { TerminateProcess(GetCurrentProcess(), 0); }
    });
}

/// Where a picture of this shape goes in a window of that size: as large as fits, in the middle.
fn fit(pic: (u32, u32), room: (u32, u32)) -> [Offset3D; 2] {
    let (pw, ph, w, h) = (pic.0 as u64, pic.1 as u64, room.0 as u64, room.1 as u64);
    let (cw, ch) = if w * ph > h * pw { (h * pw / ph, h) } else { (w, w * ph / pw) };
    let (x, y) = ((w - cw) / 2, (h - ch) / 2);
    [Offset3D { x: x as i32, y: y as i32, z: 0 }, Offset3D { x: (x + cw.max(1)) as i32, y: (y + ch.max(1)) as i32, z: 1 }]
}

/// So many pictures can be on their way into the window.
const WAYS: usize = 3;
/// What of the card is needed to show pictures, beside everything else that is drawn.
struct Card { c: Calls, device: u64, physical: u64, queue: u64, /** the drawing sends to the same queue */ shared: bool, set: u64, layout: u64 }
/// A finished picture for the window.
#[derive(Clone, Copy)]
pub struct Shown { pub image: u64, pub size: (u32, u32), pub form: u32, pub own: Option<Own> }
/// The title's picture, and ours to be shown before it.
#[derive(Clone, Copy)]
pub struct Handed { pub real: Shown, pub between: Option<Shown> }
/// Our own stretch: the program, the numbers it is pushed, and the picture it writes.
#[derive(Clone, Copy)]
pub struct Own { pub pipe: u64, pub push: [u32; 2], pub image: u64, pub size: (u32, u32) }
struct Screen { g: Card, surface: u64, chain: u64, images: Vec<u64>, size: (u32, u32), form: u32, mode: u32, lines: [u64; WAYS], fences: [u64; WAYS], got: [u64; WAYS], ready: Vec<u64>, turn: usize, old: bool, was: Option<std::time::Instant>, /** the menu's points on their way to the card */ panel: Option<Piece>, /** and those of the numbers */ meter: Option<Piece>, /** and what the studio's test tools write, if one was asked for */ words: Option<Piece> }
impl Screen {
    fn new(g: &Gfx, window: u64) -> Res<Screen> { unsafe {
        let i = Win32SurfaceCreateInfoKHR { hinstance: GetModuleHandleW(std::ptr::null()), hwnd: window, ..Default::default() };
        let mut surface = 0;
        ok((g.c.create_win32_surface_khr)(g.instance, &i, std::ptr::null(), &mut surface), "a surface in the window")?;
        let mut can = 0;
        ok((g.c.get_physical_device_surface_support_khr)(g.physical, g.family, surface, &mut can), "a look at the window")?;
        if can == 0 { return Err("the card cannot show pictures in this window".into()); }
        let (mut n, mut modes) = (8, [0u32; 8]);
        ok((g.c.get_physical_device_surface_present_modes_khr)(g.physical, surface, &mut n, modes.as_mut_ptr()), "the ways to show pictures")?;
        // the newest picture at each beat of the screen, and nobody has to wait; the last one is always there. With pictures in
        // between each one counts: there they stand in line, or two that come close together would lose the first
        let mode = if crate::looks::looks().frames > 30 { PRESENT_MODE_FIFO_KHR } else { [PRESENT_MODE_MAILBOX_KHR, PRESENT_MODE_IMMEDIATE_KHR].into_iter().find(|m| modes[..n as usize].contains(m)).unwrap_or(PRESENT_MODE_FIFO_KHR) };
        let i = CommandPoolCreateInfo { flags: COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT, queue_family_index: g.family, ..Default::default() };
        let mut pool = 0;
        ok((g.c.create_command_pool)(g.device, &i, std::ptr::null(), &mut pool), "the window's commands")?;
        let i = CommandBufferAllocateInfo { command_pool: pool, level: COMMAND_BUFFER_LEVEL_PRIMARY, command_buffer_count: WAYS as u32, ..Default::default() };
        let mut s = Screen { g: Card { c: g.c, device: g.device, physical: g.physical, queue: g.window, shared: g.window == g.queue, set: g.set, layout: g.layout }, surface, chain: 0, images: vec![], size: (0, 0), form: 0, mode, lines: [0; WAYS], fences: [0; WAYS], got: [0; WAYS], ready: vec![], turn: 0, old: true, was: None, panel: g.buffer(crate::launch::MOST, true).ok(), meter: g.buffer(crate::meter::MOST, true).ok(), words: std::env::var_os("BB_BOOT").and_then(|_| g.buffer(crate::words::MOST, true).ok()) };
        ok((g.c.allocate_command_buffers)(g.device, &i, s.lines.as_mut_ptr()), "the window's commands")?;
        for k in 0..WAYS {
            ok((g.c.create_fence)(g.device, &FenceCreateInfo { flags: FENCE_CREATE_SIGNALED_BIT, ..Default::default() }, std::ptr::null(), &mut s.fences[k]), "a sign")?;
            s.got[k] = Self::sign(g)?;
        }
        Ok(s)
    } }
    fn sign(g: &Gfx) -> Res<u64> { let mut s = 0; ok(unsafe { (g.c.create_semaphore)(g.device, &Default::default(), std::ptr::null(), &mut s) }, "a sign")?; Ok(s) }
    /// The window has another size, or the pictures another form. False while there is nothing to show them in.
    fn renew(&mut self, form: u32) -> Res<bool> { unsafe {
        let g = &self.g;
        let mut c = SurfaceCapabilitiesKHR::default();
        ok((g.c.get_physical_device_surface_capabilities_khr)(g.physical, self.surface, &mut c), "the window's size")?;
        let size = (c.current_extent.width, c.current_extent.height);
        if size.0 == 0 || size.1 == 0 { return Ok(false); }
        let (mut n, mut forms) = (64, [SurfaceFormatKHR::default(); 64]);
        ok((g.c.get_physical_device_surface_formats_khr)(g.physical, self.surface, &mut n, forms.as_mut_ptr()), "the window's forms")?;
        if !forms[..n as usize].iter().any(|f| f.format == form && f.color_space == COLOR_SPACE_SRGB_NONLINEAR_KHR) { return Err(format!("the window does not take the form {form}")); }
        if c.supported_usage_flags & IMAGE_USAGE_TRANSFER_DST_BIT == 0 { return Err("nothing can be copied into the window".into()); }
        { let _q = g.shared.then(|| QUEUE.lock().unwrap()); ok((g.c.queue_wait_idle)(g.queue), "waiting before the window changes")?; }
        let most = if c.max_image_count == 0 { u32::MAX } else { c.max_image_count };
        let i = SwapchainCreateInfoKHR { surface: self.surface, min_image_count: (c.min_image_count + 1).max(3).min(most), image_format: form, image_color_space: COLOR_SPACE_SRGB_NONLINEAR_KHR, image_extent: c.current_extent, image_array_layers: 1, image_usage: IMAGE_USAGE_TRANSFER_DST_BIT, image_sharing_mode: SHARING_MODE_EXCLUSIVE,
            pre_transform: c.current_transform, composite_alpha: COMPOSITE_ALPHA_OPAQUE_BIT_KHR, present_mode: self.mode, clipped: 1, old_swapchain: self.chain, ..Default::default() };
        let mut chain = 0;
        let r = (g.c.create_swapchain_khr)(g.device, &i, std::ptr::null(), &mut chain);
        if self.chain != 0 { (g.c.destroy_swapchain_khr)(g.device, self.chain, std::ptr::null()); self.chain = 0; }
        ok(r, "pictures for the window")?;
        self.chain = chain;
        let mut n = 0;
        ok((g.c.get_swapchain_images_khr)(g.device, chain, &mut n, std::ptr::null_mut()), "the window's pictures")?;
        self.images = vec![0; n as usize];
        ok((g.c.get_swapchain_images_khr)(g.device, chain, &mut n, self.images.as_mut_ptr()), "the window's pictures")?;
        while self.ready.len() < n as usize { let mut s = 0; ok((g.c.create_semaphore)(g.device, &Default::default(), std::ptr::null(), &mut s), "a sign")?; self.ready.push(s); }
        (self.size, self.form, self.old) = (size, form, false);
        ROOM.store((size.0 as u64) << 32 | size.1 as u64, Relaxed);
        println!("      the window: {} by {}, form {form}, way {}, {n} pictures", size.0, size.1, self.mode);
        Ok(true)
    } }
    /// Copies a finished picture into the window. Never waits for the screen: a picture that finds no room is left out.
    /// Its commands are a line of their own, so the picture that is being drawn at this moment is not disturbed.
    fn show(&mut self, s: &Shown) -> Res<()> { unsafe {
        let (image, pic, form, own) = (s.image, s.size, s.form, s.own.as_ref());
        // the points go over as they are: the same curve on both sides
        let form = if matches!(form, FORMAT_R8G8B8A8_SRGB | FORMAT_B8G8R8A8_SRGB) { FORMAT_B8G8R8A8_SRGB } else { FORMAT_B8G8R8A8_UNORM };
        let mut r = Rect::default();
        GetClientRect(WINDOW.load(Relaxed), &mut r);
        if r.right <= 0 || r.bottom <= 0 { return Ok(()); } // made small
        if (self.old || form != self.form || self.size != (r.right as u32, r.bottom as u32)) && !self.renew(form)? { return Ok(()); }
        let g = &self.g;
        let k = self.turn;
        if (g.c.wait_for_fences)(g.device, 1, &self.fences[k], 1, 0) != 0 { crate::gpu::count("window: the card is behind, left out"); return Ok(()); }
        let mut n = 0;
        match (g.c.acquire_next_image_khr)(g.device, self.chain, 0, self.got[k], 0, &mut n) {
            NOT_READY | TIMEOUT => { crate::gpu::count("window: no room, left out"); return Ok(()); }
            ERROR_OUT_OF_DATE_KHR => { self.old = true; return Ok(()); }
            SUBOPTIMAL_KHR => self.old = true,
            r => ok(r, "the next place in the window")?,
        }
        let (l, to, ready) = (self.lines[k], self.images[n as usize], self.ready[n as usize]);
        ok((g.c.begin_command_buffer)(l, &CommandBufferBeginInfo { flags: COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT, ..Default::default() }), "the window's commands")?;
        let turn = |from: u32, into: u32, done: u64, next: u64| {
            let all = MemoryBarrier2 { src_stage_mask: PIPELINE_STAGE_2_ALL_COMMANDS_BIT, src_access_mask: ACCESS_2_MEMORY_WRITE_BIT, dst_stage_mask: PIPELINE_STAGE_2_ALL_COMMANDS_BIT, dst_access_mask: ACCESS_2_MEMORY_READ_BIT | ACCESS_2_MEMORY_WRITE_BIT, ..Default::default() };
            let b = ImageMemoryBarrier2 { src_stage_mask: PIPELINE_STAGE_2_ALL_COMMANDS_BIT, src_access_mask: done, dst_stage_mask: PIPELINE_STAGE_2_ALL_COMMANDS_BIT, dst_access_mask: next, old_layout: from, new_layout: into, image: to, subresource_range: whole(IMAGE_ASPECT_COLOR_BIT), src_queue_family_index: u32::MAX, dst_queue_family_index: u32::MAX, ..Default::default() };
            (g.c.cmd_pipeline_barrier2)(l, &DependencyInfo { memory_barrier_count: 1, p_memory_barriers: at(&all), image_memory_barrier_count: 1, p_image_memory_barriers: at(&b), ..Default::default() });
        };
        turn(IMAGE_LAYOUT_UNDEFINED, IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 0, ACCESS_2_TRANSFER_WRITE_BIT);
        let (image, pic) = if let Some(o) = own {
            (g.c.cmd_bind_pipeline)(l, PIPELINE_BIND_POINT_COMPUTE, o.pipe);
            (g.c.cmd_bind_descriptor_sets)(l, PIPELINE_BIND_POINT_COMPUTE, g.layout, 0, 1, &g.set, 0, std::ptr::null());
            (g.c.cmd_push_constants)(l, g.layout, SHADER_STAGE_ALL, 0, 8, o.push.as_ptr() as *const _);
            (g.c.cmd_dispatch)(l, o.size.0.div_ceil(8), o.size.1.div_ceil(8), 1);
            let all = MemoryBarrier2 { src_stage_mask: PIPELINE_STAGE_2_COMPUTE_SHADER_BIT, src_access_mask: ACCESS_2_MEMORY_WRITE_BIT, dst_stage_mask: PIPELINE_STAGE_2_ALL_COMMANDS_BIT, dst_access_mask: ACCESS_2_MEMORY_READ_BIT | ACCESS_2_MEMORY_WRITE_BIT, ..Default::default() };
            (g.c.cmd_pipeline_barrier2)(l, &DependencyInfo { memory_barrier_count: 1, p_memory_barriers: at(&all), ..Default::default() });
            (o.image, o.size)
        } else { (image, pic) };
        (g.c.cmd_clear_color_image)(l, to, IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, &ClearColorValue { float32: [0.0, 0.0, 0.0, 1.0] }, 1, &whole(IMAGE_ASPECT_COLOR_BIT));
        (g.c.cmd_pipeline_barrier2)(l, &DependencyInfo { memory_barrier_count: 1, p_memory_barriers: at(&MemoryBarrier2 { src_stage_mask: PIPELINE_STAGE_2_ALL_TRANSFER_BIT, src_access_mask: ACCESS_2_TRANSFER_WRITE_BIT, dst_stage_mask: PIPELINE_STAGE_2_ALL_TRANSFER_BIT, dst_access_mask: ACCESS_2_TRANSFER_WRITE_BIT, ..Default::default() }), ..Default::default() });
        let part = ImageSubresourceLayers { aspect_mask: IMAGE_ASPECT_COLOR_BIT, layer_count: 1, ..Default::default() };
        let b = ImageBlit { src_subresource: part, src_offsets: [Offset3D::default(), Offset3D { x: pic.0 as i32, y: pic.1 as i32, z: 1 }], dst_subresource: part, dst_offsets: fit(pic, self.size) };
        (g.c.cmd_blit_image)(l, image, IMAGE_LAYOUT_GENERAL, to, IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &b, FILTER_LINEAR);
        // the numbers, at the bottom in the middle
        if let Some((from, [w, h, row])) = self.meter.and_then(|p| crate::meter::panel(self.size, p.seen as *mut u8)) {
            (g.c.cmd_pipeline_barrier2)(l, &DependencyInfo { memory_barrier_count: 1, p_memory_barriers: at(&MemoryBarrier2 { src_stage_mask: PIPELINE_STAGE_2_ALL_TRANSFER_BIT, src_access_mask: ACCESS_2_TRANSFER_WRITE_BIT, dst_stage_mask: PIPELINE_STAGE_2_ALL_TRANSFER_BIT, dst_access_mask: ACCESS_2_TRANSFER_WRITE_BIT, ..Default::default() }), ..Default::default() });
            let gap = self.size.1 / if FULL.load(Relaxed) { 11 } else { 60 }; // over the whole screen there is room below for a bar of the desktop or a stream
            let b = BufferImageCopy { buffer_offset: from, buffer_row_length: row, image_subresource: part, image_offset: Offset3D { x: (self.size.0 - w) as i32 / 2, y: (self.size.1 - h - gap) as i32, z: 0 }, image_extent: Extent3D { width: w, height: h, depth: 1 }, ..Default::default() };
            (g.c.cmd_copy_buffer_to_image)(l, self.meter.unwrap().buffer, to, IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &b);
        }
        // the words of the studio's test tools, at the top left
        if let Some((from, [w, h, row])) = self.words.and_then(|p| crate::words::panel(self.size, p.seen as *mut u8)) {
            (g.c.cmd_pipeline_barrier2)(l, &DependencyInfo { memory_barrier_count: 1, p_memory_barriers: at(&MemoryBarrier2 { src_stage_mask: PIPELINE_STAGE_2_ALL_TRANSFER_BIT, src_access_mask: ACCESS_2_TRANSFER_WRITE_BIT, dst_stage_mask: PIPELINE_STAGE_2_ALL_TRANSFER_BIT, dst_access_mask: ACCESS_2_TRANSFER_WRITE_BIT, ..Default::default() }), ..Default::default() });
            let gap = (self.size.1 / 40) as i32;
            let b = BufferImageCopy { buffer_offset: from, buffer_row_length: row, image_subresource: part, image_offset: Offset3D { x: gap, y: gap, z: 0 }, image_extent: Extent3D { width: w, height: h, depth: 1 }, ..Default::default() };
            (g.c.cmd_copy_buffer_to_image)(l, self.words.unwrap().buffer, to, IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &b);
        }
        // our menu lies on top, at the right
        if let Some([w, h, row, away]) = crate::launch::panel(self.size, self.panel.map(|p| p.seen as *mut u32)).filter(|_| self.panel.is_some()) {
            (g.c.cmd_pipeline_barrier2)(l, &DependencyInfo { memory_barrier_count: 1, p_memory_barriers: at(&MemoryBarrier2 { src_stage_mask: PIPELINE_STAGE_2_ALL_TRANSFER_BIT, src_access_mask: ACCESS_2_TRANSFER_WRITE_BIT, dst_stage_mask: PIPELINE_STAGE_2_ALL_TRANSFER_BIT, dst_access_mask: ACCESS_2_TRANSFER_WRITE_BIT, ..Default::default() }), ..Default::default() });
            let b = BufferImageCopy { buffer_offset: away as u64 * 4, buffer_row_length: row, image_subresource: part, image_offset: Offset3D { x: (self.size.0 - w - (self.size.1 - h) / 4) as i32, y: (self.size.1 - h) as i32 / 2, z: 0 }, image_extent: Extent3D { width: w, height: h, depth: 1 }, ..Default::default() };
            (g.c.cmd_copy_buffer_to_image)(l, self.panel.unwrap().buffer, to, IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &b);
        }
        turn(IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, IMAGE_LAYOUT_PRESENT_SRC_KHR, ACCESS_2_TRANSFER_WRITE_BIT, 0);
        ok((g.c.end_command_buffer)(l), "the window's commands")?;
        let of = |s: u64| SemaphoreSubmitInfo { semaphore: s, stage_mask: PIPELINE_STAGE_2_ALL_COMMANDS_BIT, ..Default::default() };
        let (wait, tell, c) = (of(self.got[k]), of(ready), CommandBufferSubmitInfo { command_buffer: l, ..Default::default() });
        ok((g.c.reset_fences)(g.device, 1, &self.fences[k]), "a sign")?;
        let _q = g.shared.then(|| QUEUE.lock().unwrap());
        ok((g.c.queue_submit2)(g.queue, 1, &SubmitInfo2 { wait_semaphore_info_count: 1, p_wait_semaphore_infos: at(&wait), command_buffer_info_count: 1, p_command_buffer_infos: at(&c), signal_semaphore_info_count: 1, p_signal_semaphore_infos: at(&tell), ..Default::default() }, self.fences[k]), "a picture for the window")?;
        self.turn = (k + 1) % WAYS;
        match (g.c.queue_present_khr)(g.queue, &PresentInfoKHR { wait_semaphore_count: 1, p_wait_semaphores: at(&ready), swapchain_count: 1, p_swapchains: at(&self.chain), p_image_indices: at(&n), ..Default::default() }) {
            ERROR_OUT_OF_DATE_KHR | SUBOPTIMAL_KHR => self.old = true,
            r => { ok(r, "showing a picture")?; crate::gpu::count("window: shown"); self.beat(); }
        }
        Ok(())
    } }
    /// For the report: how evenly pictures follow each other.
    fn beat(&mut self) {
        PUT.fetch_add(1, Relaxed);
        crate::meter::put();
        let now = std::time::Instant::now();
        if let Some(w) = self.was.replace(now) { crate::gpu::count(match (now - w).as_micros() { 0..=12_999 => "window: next picture under 13 ms", 13_000..=20_999 => "window: next picture after 13 to 21 ms", 21_000..=29_999 => "window: next picture after 21 to 30 ms", 30_000..=37_999 => "window: next picture after 30 to 38 ms", _ => "window: next picture after more than 38 ms" }); }
    }
}
static SCREEN: Mutex<Option<Screen>> = Mutex::new(None);
/// The window's size as pictures last went into it, and how many did.
static ROOM: AtomicU64 = AtomicU64::new(0);
static PUT: AtomicU64 = AtomicU64::new(0);
/// Readies the way into the window; the card is set up.
pub fn begin(g: &Gfx, window: u64) -> Res<()> { *SCREEN.lock().unwrap() = Some(Screen::new(g, window)?); Ok(()) }
/// The size a picture of this shape gets in the window as it is now.
pub fn size_for(pic: (u32, u32)) -> Option<(u32, u32)> { let r = ROOM.load(Relaxed); let room = ((r >> 32) as u32, r as u32); if room.0 == 0 || room.1 == 0 { return None; } let [a, b] = fit(pic, room); Some(((b.x - a.x) as u32, (b.y - a.y) as u32)) }
/// Shows a finished picture. It needs nothing that the drawing holds, so it is on time whatever is drawn meanwhile.
pub fn show(s: &Shown) {
    static SAID: AtomicBool = AtomicBool::new(false);
    if let Some(x) = &mut *SCREEN.lock().unwrap() { if let Err(e) = x.show(s) { if !SAID.swap(true, Relaxed) { println!("NOTE  window: {e}"); } } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_picture_fits_into_the_window() {
        let f = |w, h| { let [a, b] = fit((1920, 1080), (w, h)); (a.x, a.y, b.x, b.y) };
        assert_eq!((f(1920, 1080), f(2560, 1080), f(1000, 1000)), ((0, 0, 1920, 1080), (320, 0, 2240, 1080), (0, 219, 1000, 781)));
        assert_eq!(f(1, 1), (0, 0, 1, 1));
        assert_eq!((size_of::<Class>(), size_of::<Placement>(), size_of::<Monitor>()), (80, 44, 40));
    }
}
