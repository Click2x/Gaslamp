// SPDX-License-Identifier: GPL-3.0-or-later
//! Sound output. Each port takes a piece of sound and comes back when the piece before it would have been played, so the
//! title's sound threads keep real time. All ports are mixed into two channels and played by Windows (`waveOut`).
use crate::ours::note;
use std::{collections::VecDeque, io::Write, sync::{Mutex, OnceLock}, time::{Duration, Instant}};

const NO_PORT: i32 = 0x8026_0003u32 as i32;
const BAD_SIZE: i32 = 0x8026_0006u32 as i32;
const FULL: i32 = 0x8026_0007u32 as i32;

/// Pieces of sound go to Windows in blocks of so many samples (10 ms), so many of them on the way at once.
const BLOCK: usize = 480;
const BLOCKS: usize = 4;
/// So much lies ready before a port begins to play, and is kept ready after that: 30 ms, or two and a half pieces if those are large.
/// Windows may give two blocks back at once: with 21 ms a busy scene left holes of 32 samples in the title's own sound, about one in two seconds.
/// The sound of a film comes in pieces of 1024: with only one of them ready it ran dry each second and slipped behind the picture.
const READY: usize = 3 * BLOCK;
/// More than this is never kept; the oldest goes.
const MOST: usize = 4800;

struct Port { kind: i32, format: u32, samples: u32, piece: Duration, free: Instant, /** how loud each channel is */ loud: [f32; 8], waiting: VecDeque<[f32; 2]>, playing: bool }
/// Channels and whether the numbers are broken ones, for each of the eight forms.
fn form(f: u32) -> (usize, bool) { match f & 0xff { 0 => (1, false), 1 => (2, false), 2 | 6 => (8, false), 3 => (1, true), 4 => (2, true), _ => (8, true) } }
/// Up to eight speakers made into two: front left and right, middle, the deep one, then the pairs at the sides and behind.
/// The middle and the pairs come with 0.7 of their loudness, the deep one is left out, as is usual.
fn two(c: &[f32], loud: &[f32; 8]) -> [f32; 2] {
    let v = |k: usize| c[k] * loud[k];
    match c.len() { 1 => [v(0); 2], 2 => [v(0), v(1)], _ => { const L: f32 = std::f32::consts::FRAC_1_SQRT_2; [v(0) + L * (v(2) + v(4) + v(6)), v(1) + L * (v(2) + v(5) + v(7))] } }
}
impl Port {
    fn ready(&self) -> usize { READY.max(self.samples as usize * 5 / 2) }
    fn take(&mut self, from: *const u8) {
        let (n, broken) = form(self.format);
        for k in 0..self.samples as usize {
            let mut c = [0f32; 8];
            for (i, c) in c[..n].iter_mut().enumerate() { unsafe { *c = if broken { (from as *const f32).add(k * n + i).read_unaligned() } else { (from as *const i16).add(k * n + i).read_unaligned() as f32 / 32768.0 } }; }
            self.waiting.push_back(two(&c[..n], &self.loud));
        }
        while self.waiting.len() > MOST { self.waiting.pop_front(); }
    }
    /// The card's clock and ours are never quite the same. A piece lasts up to 0.4 % longer or shorter, so that about as much as wished lies ready.
    fn lasts(&self) -> Duration { self.piece.mul_f64(1.0 + 0.004 * (self.waiting.len() as f64 / self.ready() as f64 - 1.0).clamp(-1.0, 1.0)) }
    /// Adds the next block to what the others gave. One that ran dry begins again when enough lies ready.
    fn give(&mut self, to: &mut [[f32; 2]]) {
        if !self.playing && self.waiting.len() < self.ready().max(to.len()) { return; }
        self.playing = true;
        for t in to { let Some(x) = self.waiting.pop_front() else { self.playing = false; crate::gpu::count("sound ran dry"); return }; t[0] += x[0]; t[1] += x[1]; }
    }
}
/// Quiet sounds stay as they are; from 0.8 on they bend towards 1 instead of being cut off.
fn whole(x: f32) -> i16 { let a = x.abs(); let a = if a > 0.8 { 0.8 + 0.2 * ((a - 0.8) / 0.2).tanh() } else { a }; (a.copysign(x) * 32767.0) as i16 }

/// Whether anything is to be heard: always in `play`, in a test run only with BB_SOUND=1. BB_HEAR=file keeps what is played, as plain samples (two channels, 48000 a second).
fn sounding() -> bool { static ON: OnceLock<bool> = OnceLock::new(); *ON.get_or_init(|| aloud() || std::env::var_os("BB_HEAR").is_some()) }
fn aloud() -> bool { std::env::args().nth(1).as_deref() == Some("play") || std::env::var("BB_SOUND").is_ok_and(|v| v == "1") }

#[link(name = "winmm")]
unsafe extern "system" {
    fn waveOutOpen(out: *mut u64, device: u32, form: *const Wave, call: u64, given: u64, how: u32) -> u32;
    fn waveOutPrepareHeader(w: u64, h: *mut Header, size: u32) -> u32;
    fn waveOutUnprepareHeader(w: u64, h: *mut Header, size: u32) -> u32;
    fn waveOutWrite(w: u64, h: *mut Header, size: u32) -> u32;
    fn waveOutReset(w: u64) -> u32;
    fn waveOutClose(w: u64) -> u32;
}
#[repr(C, packed)]
struct Wave { tag: u16, channels: u16, rate: u32, bytes: u32, align: u16, bits: u16, more: u16 }
#[repr(C)]
struct Header { data: *mut u8, length: u32, recorded: u32, user: u64, flags: u32, loops: u32, next: u64, reserved: u64 }

/// Windows' place for sound, with the blocks that are on their way. The one for whatever the user has chosen (device -1).
struct Out { w: u64, blocks: Vec<(Box<Header>, Box<[[i16; 2]]>)>, next: usize }
impl Out {
    fn new() -> Option<Out> {
        let f = Wave { tag: 1, channels: 2, rate: 48000, bytes: 192_000, align: 4, bits: 16, more: 0 };
        let mut w = 0;
        if unsafe { waveOutOpen(&mut w, u32::MAX, &f, 0, 0, 0) } != 0 { return None; }
        let blocks = (0..BLOCKS).map(|_| {
            let mut b = vec![[0i16; 2]; BLOCK].into_boxed_slice();
            let mut h = Box::new(Header { data: b.as_mut_ptr() as *mut u8, length: 4 * BLOCK as u32, recorded: 0, user: 0, flags: 0, loops: 0, next: 0, reserved: 0 });
            unsafe { waveOutPrepareHeader(w, &mut *h, size_of::<Header>() as u32) };
            (h, b)
        }).collect();
        Some(Out { w, blocks, next: 0 })
    }
    /// Whether the next block has been played (or was never given).
    fn room(&self) -> bool { unsafe { (&raw const self.blocks[self.next].0.flags).read_volatile() & 0x10 == 0 } }
    fn write(&mut self, x: &[[i16; 2]]) -> bool {
        let (h, b) = &mut self.blocks[self.next];
        b.copy_from_slice(x);
        self.next = (self.next + 1) % BLOCKS;
        unsafe { waveOutWrite(self.w, &mut **h, size_of::<Header>() as u32) == 0 }
    }
}
impl Drop for Out { fn drop(&mut self) { unsafe { waveOutReset(self.w); for (h, _) in &mut self.blocks { waveOutUnprepareHeader(self.w, &mut **h, size_of::<Header>() as u32); } waveOutClose(self.w); } } }

fn mix() -> Vec<[i16; 2]> {
    let mut all = [[0f32; 2]; BLOCK];
    for p in PORTS.lock().unwrap().iter_mut().flatten() { p.give(&mut all); }
    all.iter().map(|x| x.map(whole)).collect()
}
/// The thread that plays. Without a place for sound it goes on by the clock and tries again each second: headphones may come later.
fn player() {
    let mut keep = std::env::var_os("BB_HEAR").and_then(|f| std::fs::File::create(f).ok());
    let (mut out, mut asked, mut clock) = (None::<Out>, None::<Instant>, Instant::now());
    let mut wrote = Instant::now();
    loop {
        if out.is_none() && aloud() && asked.is_none_or(|t| t.elapsed().as_secs() >= 1) {
            out = Out::new(); asked = Some(Instant::now());
            if out.is_none() { note("Windows has no place for sound at the moment"); }
        }
        match &out { Some(o) => if !o.room() {
                // all blocks last 40 ms: when none comes back for so long the place for sound is gone without a word, and is asked for anew
                if wrote.elapsed().as_millis() > 500 { println!("NOTE  the place for sound does not answer any more"); out = None; clock = Instant::now(); }
                std::thread::sleep(Duration::from_millis(1)); continue;
            }, None => { clock += Duration::from_millis(10); std::thread::sleep(clock.saturating_duration_since(Instant::now())); } }
        let x = mix();
        wrote = Instant::now();
        PLAYED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if let Some(f) = &mut keep { let b: Vec<u8> = x.iter().flatten().flat_map(|v| v.to_le_bytes()).collect(); if f.write_all(&b).is_err() { keep = None; } }
        if out.as_mut().is_some_and(|o| !o.write(&x)) { out = None; clock = Instant::now(); }
    }
}
static PLAYED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// How many seconds of sound have gone out, silence included.
pub fn played() -> f32 { PLAYED.load(std::sync::atomic::Ordering::Relaxed) as f32 * BLOCK as f32 / 48000.0 }
static PORTS: Mutex<Vec<Option<Port>>> = Mutex::new(vec![]);

pub extern "sysv64" fn open(_user: i32, kind: i32, _index: i32, samples: u32, rate: u32, format: u32) -> i32 {
    if samples == 0 || samples % 256 != 0 || samples > 2048 || rate != 48000 { return BAD_SIZE; }
    println!("      sound port: kind {kind}, {samples} samples a piece, form {:#x}", format & 0xff);
    if sounding() { static ONCE: std::sync::Once = std::sync::Once::new(); ONCE.call_once(|| { std::thread::spawn(player); }); }
    let mut p = PORTS.lock().unwrap();
    let i = p.iter().position(Option::is_none).unwrap_or(p.len());
    if i == 25 { return FULL; }
    let new = Some(Port { kind, format, samples, loud: [1.0; 8], waiting: VecDeque::new(), playing: false, piece: Duration::from_nanos(samples as u64 * 1_000_000_000 / rate as u64), free: Instant::now() });
    if i == p.len() { p.push(new) } else { p[i] = new }
    i as i32 + 1
}
fn with<R>(port: i32, f: impl FnOnce(&mut Port) -> R) -> Result<R, i32> { PORTS.lock().unwrap().get_mut(port.wrapping_sub(1) as usize).and_then(Option::as_mut).map(f).ok_or(NO_PORT) }
/// One piece waits while another plays. Without a piece: waits until all is played.
pub extern "sysv64" fn output(port: i32, from: u64) -> i32 {
    let until = with(port, |p| {
        let now = Instant::now();
        let until = p.free.max(now);
        if from != 0 {
            if sounding() { p.take(from as *const u8); p.free = until + p.lasts(); } else { p.free = until + p.piece; }
        }
        until
    });
    match until { Ok(t) => { std::thread::sleep(t.saturating_duration_since(Instant::now())); 0 } Err(e) => e }
}
/// One number for each channel whose bit is set; 32768 leaves it as it is.
pub extern "sysv64" fn volume(port: i32, channels: u32, loud: *const i32) -> i32 {
    with(port, |p| if !loud.is_null() { for k in (0..8).filter(|k| channels >> k & 1 != 0) { p.loud[k] = (unsafe { loud.add(k).read_unaligned() } as f32 / 32768.0).clamp(0.0, 1.0); } }).err().unwrap_or(0)
}
pub extern "sysv64" fn close(port: i32) -> i32 { PORTS.lock().unwrap().get_mut(port.wrapping_sub(1) as usize).and_then(Option::take).map_or(NO_PORT, |_| 0) }
/// Where the port plays: 1 the main output (64 the controller's speaker), with its number of channels; then volume and room.
pub extern "sysv64" fn state(port: i32, out: *mut [u16; 16]) -> i32 {
    with(port, |p| {
        let mut s = [0u16; 16];
        s[0] = if p.kind == 4 { 64 } else { 1 };
        s[1] = if p.format & 0xff == 0 || p.format & 0xff == 3 { 1 } else { 2 };
        s[2] = 127;
        unsafe { *out = s }
    }).err().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn port(format: u32, samples: u32) -> Port { Port { kind: 0, format, samples, piece: Duration::from_millis(10), free: Instant::now(), loud: [1.0; 8], waiting: VecDeque::new(), playing: false } }
    #[test]
    fn eight_speakers_become_two() {
        let mut p = port(5, 2);
        p.loud[1] = 0.5;
        let x: [f32; 16] = [0.5, 0.5, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1, 0.0, 0.0, 0.2, 0.0, 0.0];
        p.take(x.as_ptr() as *const u8);
        assert_eq!(p.waiting[0], [0.5, 0.25]); // the deep one is left out
        assert!((p.waiting[1][0] - 0.0707).abs() < 1e-3 && (p.waiting[1][1] - 0.2121).abs() < 1e-3);
        let mut p = port(0, 1);
        p.take([-16384i16].as_ptr() as *const u8);
        assert_eq!(p.waiting[0], [-0.5; 2]);
        assert_eq!((whole(0.5), whole(-0.5), whole(0.0)), (16383, -16383, 0));
        assert!(whole(9.0) == 32767 && whole(0.9) > whole(0.85) && whole(0.9) < 29491);
    }
    #[test]
    fn a_port_plays_when_enough_lies_ready() {
        let (mut p, x) = (port(4, 256), [0.25f32; 512]);
        let two = |p: &mut Port| for _ in 0..2 { p.take(x.as_ptr() as *const u8); };
        let mut to = [[0f32; 2]; BLOCK];
        two(&mut p);
        p.give(&mut to);
        assert!(to[0] == [0.0; 2] && p.waiting.len() == 512 && p.lasts() < p.piece, "too little: it waits, and is asked for more a little faster");
        two(&mut p); two(&mut p); p.give(&mut to);
        assert!(to[BLOCK - 1] == [0.25; 2] && p.waiting.len() == 1536 - BLOCK);
        p.give(&mut to); p.give(&mut to); p.give(&mut to);
        assert!(!p.playing && p.waiting.is_empty());
        for _ in 0..20 { two(&mut p); }
        assert!(p.waiting.len() == MOST && p.lasts() > p.piece);
    }
    #[test]
    fn large_pieces_never_run_dry() {
        // a piece of 1024 every 1024 samples, now and then up to 10 ms late, blocks of 480 taken out: as a film does it
        let (mut p, x) = (port(4, 1024), [0.25f32; 2048]);
        let (mut next, mut began) = (0, false);
        for t in (0..48000 * 5).step_by(BLOCK) {
            while next + (next / 1024 % 3) * 240 <= t { p.take(x.as_ptr() as *const u8); next += 1024; }
            let mut to = [[0f32; 2]; BLOCK];
            p.give(&mut to);
            began |= p.playing;
            assert!(!began || to[BLOCK - 1] == [0.25; 2], "dry at {t}");
        }
        assert!(began);
    }
    #[test]
    fn a_port_keeps_time() {
        // never too fast; a busy PC may hold a test up, so of five tries one must be on time
        let tries: Vec<u128> = (0..5).map(|_| {
            let p = open(255, 0, 0, 256, 48000, 1);
            let began = Instant::now();
            for _ in 0..13 { assert_eq!(output(p, 1), 0); } // the first comes back at once
            output(p, 0);
            let took = began.elapsed().as_millis();
            assert_eq!(close(p), 0);
            took
        }).collect();
        assert!(tries.iter().all(|t| *t >= 68) && tries.iter().any(|t| *t < 140), "{tries:?} ms for 13 pieces of 5.33");
        let p = open(255, 0, 0, 256, 48000, 1);
        assert_eq!((close(p), close(p), output(p, 1), open(255, 0, 0, 100, 48000, 1)), (0, NO_PORT, NO_PORT, BAD_SIZE));
    }
}
