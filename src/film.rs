// SPDX-License-Identifier: GPL-3.0-or-later
//! Films. They are plain MP4 files with H.264 pictures and AAC sound; Windows itself can read those (Media Foundation), so we ask it for the
//! pictures and the sound and hand them to the title when their time has come. In test runs films are over at once unless BB_FILM=1.
use crate::{ours::note, threads::text};
use std::{collections::VecDeque, ffi::c_void, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, Ordering::SeqCst}, Arc, Condvar, Mutex, OnceLock}, time::{Duration, Instant}};

type P = *mut c_void;
type Id = [u32; 4];
/// The names Windows gives its things, as four words.
const fn id(a: u32, b: u16, c: u16, d: [u8; 8]) -> Id { [a, b as u32 | (c as u32) << 16, u32::from_le_bytes([d[0], d[1], d[2], d[3]]), u32::from_le_bytes([d[4], d[5], d[6], d[7]])] }
const MAJOR: Id = id(0x48eba18e, 0xf8c9, 0x4687, [0xbf, 0x11, 0x0a, 0x74, 0xc9, 0xf9, 0x6a, 0x8f]);
const MINOR: Id = id(0xf7e34c9a, 0x42e8, 0x4714, [0xb7, 0x4b, 0xcb, 0x29, 0xd7, 0x2c, 0x35, 0xe5]);
const SIZE: Id = id(0x1652c33d, 0xd6b2, 0x4012, [0xb8, 0x34, 0x72, 0x03, 0x08, 0x49, 0xa3, 0x7d]);
const CHANNELS: Id = id(0x37e48bf5, 0x645e, 0x4c5b, [0x89, 0xde, 0xad, 0xa9, 0xe2, 0x9b, 0x69, 0x6a]);
const RATE: Id = id(0x5faeeae7, 0x0290, 0x4c31, [0x9e, 0x8a, 0xc5, 0x34, 0xf6, 0x8d, 0x9d, 0xba]);
const BITS: Id = id(0xf2deb57f, 0x40fa, 0x4764, [0xaa, 0x33, 0xed, 0x4f, 0x2d, 0x1f, 0xf6, 0x69]);
const LONG: Id = id(0x6c990d33, 0xbb8e, 0x477a, [0x85, 0x98, 0x0d, 0x5d, 0x96, 0xfc, 0xd8, 0x8a]);
const fn kind(four: u32) -> Id { id(four, 0, 0x10, [0x80, 0, 0, 0xaa, 0, 0x38, 0x9b, 0x71]) }
const PICTURES: Id = kind(u32::from_le_bytes(*b"vids"));
const SOUND: Id = kind(u32::from_le_bytes(*b"auds"));
const NV12: Id = kind(u32::from_le_bytes(*b"NV12"));
const PCM: Id = kind(1);

#[link(name = "kernel32")]
extern "system" { fn LoadLibraryA(name: *const u8) -> u64; fn GetProcAddress(m: u64, name: *const u8) -> Option<extern "system" fn()>; }
#[link(name = "ole32")]
extern "system" { fn CoInitializeEx(none: u64, how: u32) -> i32; }

/// Something of Windows' that counts who holds it. Its functions are called by their number.
struct Thing(P);
unsafe impl Send for Thing {}
impl Drop for Thing { fn drop(&mut self) { if !self.0.is_null() { let f: extern "system" fn(P) -> u32 = unsafe { std::mem::transmute(self.at(2)) }; f(self.0); } } }
type Res<T> = Result<T, String>;
fn well(r: i32, what: &str) -> Res<()> { if r < 0 { Err(format!("{what}: {r:#x}")) } else { Ok(()) } }
/// Calls function number N of a thing with these arguments.
macro_rules! ask { ($t:expr, $n:literal, $what:literal $(, $a:expr => $k:ty)*) => {{ let t: &Thing = &$t; let f: extern "system" fn(P $(, $k)*) -> i32 = unsafe { std::mem::transmute(t.at($n)) }; well(f(t.0 $(, $a)*), $what) }} }
impl Thing {
    fn at(&self, n: usize) -> *const c_void { unsafe { *(*(self.0 as *const *const *const c_void)).add(n) } }
    fn number(&self, what: &Id) -> Res<u32> { let mut v = 0; ask!(self, 7, "a number", what => *const Id, &mut v => *mut u32)?; Ok(v) }
    fn long(&self, what: &Id) -> Res<u64> { let mut v = 0; ask!(self, 8, "a long number", what => *const Id, &mut v => *mut u64)?; Ok(v) }
    fn name(&self, what: &Id) -> Res<Id> { let mut v = [0; 4]; ask!(self, 10, "a name", what => *const Id, &mut v => *mut Id)?; Ok(v) }
}

struct Doors { kind: extern "system" fn(*mut P) -> i32, reader: extern "system" fn(*const u16, P, *mut P) -> i32 }
/// Windows without its media parts exists; then there are no films, but all else runs.
fn doors() -> Option<&'static Doors> {
    static D: OnceLock<Option<Doors>> = OnceLock::new();
    D.get_or_init(|| unsafe {
        let (a, b) = (LoadLibraryA(c"mfplat.dll".as_ptr() as _), LoadLibraryA(c"mfreadwrite.dll".as_ptr() as _));
        if a == 0 || b == 0 { return None; }
        let start: extern "system" fn(u32, u32) -> i32 = std::mem::transmute(GetProcAddress(a, c"MFStartup".as_ptr() as _)?);
        if start(0x2_0070, 0) < 0 { return None; }
        Some(Doors { kind: std::mem::transmute(GetProcAddress(a, c"MFCreateMediaType".as_ptr() as _)?), reader: std::mem::transmute(GetProcAddress(b, c"MFCreateSourceReaderFromURL".as_ptr() as _)?) })
    }).as_ref()
}

/// One of the streams in a film.
#[derive(Clone, Debug, PartialEq)]
pub enum Line { Pictures { width: u32, height: u32 }, Sound { channels: u32, rate: u32 }, Other }
struct Reader(Thing);
impl Reader {
    fn open(file: &Path) -> Res<Reader> {
        use std::os::windows::ffi::OsStrExt;
        unsafe { CoInitializeEx(0, 0) };
        let d = doors().ok_or("this Windows has no media parts")?;
        let name: Vec<u16> = file.as_os_str().encode_wide().chain([0]).collect();
        let mut p = std::ptr::null_mut();
        well((d.reader)(name.as_ptr(), std::ptr::null_mut(), &mut p), "opening")?;
        Ok(Reader(Thing(p)))
    }
    /// The streams in the order they have in the file, each with its place in Windows' own list. Windows may turn the order round and does
    /// not say so, and the title counts languages by it. So the lengths of the first pieces are compared with the lists in the file.
    fn lines(&self, file: &Path) -> Vec<(u32, Line)> {
        let found = self.found();
        let mut l: Vec<(u32, Line)> = (0..).zip(found.iter().cloned()).collect();
        if found.iter().filter(|l| matches!(l, Line::Sound { .. })).count() < 2 { return l; }
        let r = self.first(&found).and_then(|have| Ok(order(&tracks(file).map_err(|e| e.to_string())?, &have)));
        match r { Ok(Some(o)) => l.sort_by_key(|x| o[x.0 as usize]), r => println!("NOTE  the languages of a film may be mixed up: {:?}", r.err()) }
        l
    }
    /// The lengths of the first pieces of each sound, as they lie in the file. Nothing for pictures.
    fn first(&self, found: &[Line]) -> Res<Vec<Vec<u32>>> {
        let mut have = vec![vec![]; found.len()];
        for (n, l) in found.iter().enumerate() { ask!(self.0, 4, "choosing", n as u32 => u32, matches!(l, Line::Sound { .. }) as i32 => i32)?; }
        for _ in 0..200 * found.len() {
            let (mut which, mut flags, mut time, mut p) = (0u32, 0u32, 0i64, std::ptr::null_mut());
            ask!(self.0, 9, "reading", 0xffff_fffe => u32, 0 => u32, &mut which => *mut u32, &mut flags => *mut u32, &mut time => *mut i64, &mut p => *mut P)?;
            let s = Thing(p);
            if s.0.is_null() { if flags & 3 != 0 { break; } continue; }
            let mut n = 0u32;
            ask!(s, 45, "a length", &mut n => *mut u32)?;
            if let Some(h) = have.get_mut(which as usize) { h.push(n); }
        }
        Ok(have)
    }
    fn found(&self) -> Vec<Line> {
        (0..64u32).map_while(|n| {
            let mut p = std::ptr::null_mut();
            ask!(self.0, 5, "a stream", n => u32, 0 => u32, &mut p => *mut P).ok()?;
            let t = Thing(p);
            Some(match t.name(&MAJOR) {
                Ok(PICTURES) => t.long(&SIZE).map_or(Line::Other, |s| Line::Pictures { width: (s >> 32) as u32, height: s as u32 }),
                Ok(SOUND) => t.number(&CHANNELS).and_then(|c| Ok(Line::Sound { channels: c, rate: t.number(&RATE)? })).unwrap_or(Line::Other),
                _ => Line::Other,
            })
        }).collect()
    }
    fn lasts(&self) -> Duration {
        let mut v = [0u64; 3]; // a kind and its value
        if ask!(self.0, 12, "how long", u32::MAX => u32, &LONG => *const Id, &mut v => *mut [u64; 3]).is_err() { return Duration::ZERO; }
        Duration::from_nanos(v[1].saturating_mul(100))
    }
    /// Only this stream from now on, as plain pictures (NV12) or plain samples (16 bits).
    fn only(&self, n: u32, line: &Line) -> Res<()> {
        ask!(self.0, 4, "leaving out", 0xffff_fffe => u32, 0 => i32)?;
        ask!(self.0, 4, "choosing", n => u32, 1 => i32)?;
        let mut p = std::ptr::null_mut();
        well((doors().unwrap().kind)(&mut p), "a kind")?;
        let t = Thing(p);
        let (major, minor) = if matches!(line, Line::Pictures { .. }) { (PICTURES, NV12) } else { (SOUND, PCM) };
        ask!(t, 24, "setting", &MAJOR => *const Id, &major => *const Id)?;
        ask!(t, 24, "setting", &MINOR => *const Id, &minor => *const Id)?;
        if let Line::Sound { .. } = line { ask!(t, 21, "setting", &BITS => *const Id, 16 => u32)?; }
        ask!(self.0, 7, "decoding", n => u32, std::ptr::null_mut() => *mut u32, t.0 => P)
    }
    /// How large the pictures that come out are: their rows are often made up to a multiple of 16.
    fn size(&self, n: u32) -> Res<(u32, u32)> { let mut p = std::ptr::null_mut(); ask!(self.0, 6, "the kind now", n => u32, &mut p => *mut P)?; let s = Thing(p).long(&SIZE)?; Ok(((s >> 32) as u32, s as u32)) }
    /// The next piece and its time; nothing at the end.
    fn next(&self, n: u32) -> Res<Option<(Duration, Vec<u8>)>> {
        loop {
            let (mut which, mut flags, mut time, mut p) = (0u32, 0u32, 0i64, std::ptr::null_mut());
            ask!(self.0, 9, "reading", n => u32, 0 => u32, &mut which => *mut u32, &mut flags => *mut u32, &mut time => *mut i64, &mut p => *mut P)?;
            let s = Thing(p);
            if flags & 1 != 0 { return Err("the film cannot be read on".into()); }
            if s.0.is_null() { if flags & 2 != 0 { return Ok(None); } continue; }
            let mut b = std::ptr::null_mut();
            ask!(s, 41, "one piece", &mut b => *mut P)?;
            let b = Thing(b);
            let (mut at, mut size) = (std::ptr::null(), 0u32);
            ask!(b, 3, "looking in", &mut at => *mut *const u8, std::ptr::null_mut() => *mut u32, &mut size => *mut u32)?;
            let v = unsafe { std::slice::from_raw_parts(at, size as usize) }.to_vec();
            ask!(b, 4, "closing")?;
            return Ok(Some((Duration::from_nanos(time.max(0) as u64 * 100), v)));
        }
    }
}

/// The tracks of an MP4 file: whether it is sound, and how long each of its first pieces is.
fn tracks(file: &Path) -> std::io::Result<Vec<(bool, Vec<u32>)>> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(file)?;
    let (mut at, end) = (0, f.metadata()?.len());
    while at + 16 <= end {
        f.seek(SeekFrom::Start(at))?;
        let mut h = [0; 16];
        f.read_exact(&mut h)?;
        let n = match be(&h) { 1 => u64::from_be_bytes(h[8..].try_into().unwrap()), 0 => end - at, n => n as u64 };
        if &h[4..8] == b"moov" && n < 64 << 20 {
            let mut v = vec![0; n as usize];
            f.seek(SeekFrom::Start(at))?;
            f.read_exact(&mut v)?;
            return Ok(boxes(&v[8..]).filter(|b| b.0 == b"trak").map(|(_, t)| {
                let kind = inside(t, &[b"mdia", b"hdlr"]).and_then(|h| h.get(8..12)).unwrap_or(&[]);
                let list = inside(t, &[b"mdia", b"minf", b"stbl", b"stsz"]).unwrap_or(&[]);
                (kind == b"soun", list.get(12..).unwrap_or(&[]).chunks_exact(4).take(400).map(be).collect())
            }).collect());
        }
        if n < 8 { break; }
        at += n;
    }
    Ok(vec![])
}
fn be(b: &[u8]) -> u32 { u32::from_be_bytes([b[0], b[1], b[2], b[3]]) }
/// The boxes side by side in a piece of the file: name and content.
fn boxes(mut v: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    std::iter::from_fn(move || { if v.len() < 8 { return None; } let n = be(v) as usize; if n < 8 || n > v.len() { return None; } let (a, rest) = v.split_at(n); v = rest; Some((&a[4..8], &a[8..])) })
}
fn inside<'a>(v: &'a [u8], way: &[&[u8; 4]]) -> Option<&'a [u8]> { way.iter().try_fold(v, |v, name| boxes(v).find(|b| b.0 == *name).map(|b| b.1)) }
/// For each of Windows' streams its place in the file, or nothing if that is not sure.
fn order(file: &[(bool, Vec<u32>)], have: &[Vec<u32>]) -> Option<Vec<usize>> {
    if file.len() != have.len() { return None; }
    let mut free: Vec<usize> = (0..file.len()).collect();
    let mut out = vec![usize::MAX; have.len()];
    for (n, h) in have.iter().enumerate().filter(|(_, h)| !h.is_empty()) {
        let k = free.iter().position(|k| file[*k].0 && file[*k].1.iter().zip(h).all(|(a, b)| a == b))?;
        out[n] = free.remove(k);
    }
    // what is no sound takes the places that are left
    for (n, _) in have.iter().enumerate().filter(|(_, h)| h.is_empty()) { let k = free.iter().position(|k| !file[*k].0)?; out[n] = free.remove(k); }
    Some(out)
}

/// Pieces that are decoded and wait for their time.
#[derive(Default)]
struct Ready { pieces: VecDeque<(Duration, Vec<u8>)>, over: bool }
#[derive(Default)]
struct Queue { ready: Mutex<Ready>, taken: Condvar }
/// The film's own clock, which can stand still.
#[derive(Default)]
struct Clock { since: Option<Instant>, before: Duration, stands: bool }
impl Clock { fn now(&self) -> Duration { self.before + self.since.map_or(Duration::ZERO, |t| t.elapsed()) } }

/// A film that is being shown.
pub struct Show { file: PathBuf, pub lines: Vec<Line>, /** where each is in Windows' list */ places: Vec<u32>, pub lasts: Duration, chosen: Mutex<Vec<u32>>, pictures: Queue, sound: Queue, clock: Mutex<Clock>, begun: AtomicBool, end: AtomicBool, pub again: AtomicBool, last: Mutex<Duration> }
/// So many pictures (3 MB each) and pieces of sound (21 ms each) are made ahead.
const AHEAD: (usize, usize) = (8, 24);
/// The title asks as often as pictures come, a little earlier one time and later another. So a picture may come half its time early, and is
/// left out only when it is later than the next one should be; otherwise some are lost whenever the title asks just at the border.
const EARLY: Duration = Duration::from_millis(16);
const LATE: Duration = Duration::from_millis(40);
/// Sound first waits in our own output until enough lies ready, about as long as this. The first picture stands for that time, so that
/// both are in step after it.
const LEAD: Duration = Duration::from_millis(64);
/// And so sound is handed over that much before its time, and three pieces more, or the output runs dry now and then.
const SOUND_EARLY: Duration = Duration::from_millis(128);
impl Show {
    pub fn open(file: PathBuf) -> Res<Arc<Show>> {
        let r = Reader::open(&file)?;
        let (places, lines): (Vec<u32>, Vec<Line>) = r.lines(&file).into_iter().unzip();
        if !lines.iter().any(|l| matches!(l, Line::Pictures { .. })) { return Err("no pictures in it".into()); }
        Ok(Arc::new(Show { file, lasts: r.lasts(), lines, places, chosen: Default::default(), pictures: Default::default(), sound: Default::default(), clock: Default::default(), begun: false.into(), end: false.into(), again: false.into(), last: Default::default() }))
    }
    pub fn choose(&self, n: u32) { let mut c = self.chosen.lock().unwrap(); if !c.contains(&n) { c.push(n); } }
    pub fn start(self: &Arc<Show>) {
        if self.begun.swap(true, SeqCst) { return; }
        let chosen = self.chosen.lock().unwrap().clone();
        let mut sound = false;
        for (n, l) in self.lines.iter().enumerate().filter(|(n, _)| chosen.contains(&(*n as u32))) {
            if *l == Line::Other { continue; }
            sound |= matches!(l, Line::Sound { .. });
            let (me, n, l) = (self.clone(), self.places[n], l.clone());
            std::thread::spawn(move || {
                let q = if matches!(l, Line::Sound { .. }) { &me.sound } else { &me.pictures };
                if let Err(e) = me.read(n, &l, q) { println!("NOTE  film: {e}"); }
                q.ready.lock().unwrap().over = true;
            });
        }
        if !sound { self.sound.ready.lock().unwrap().over = true; }
    }
    fn read(&self, n: u32, l: &Line, q: &Queue) -> Res<()> {
        let (piece, most) = match l { Line::Sound { channels, .. } => (2048 * *channels as usize, AHEAD.1), _ => (0, AHEAD.0) };
        let mut from = Duration::ZERO;
        loop {
            let r = Reader::open(&self.file)?;
            r.only(n, l)?;
            let (mut size, mut left, mut left_at) = (None, vec![], Duration::ZERO);
            while let Some((t, v)) = r.next(n)? {
                match l {
                    Line::Pictures { width, height } => {
                        let (w, h) = match size { Some(s) => s, None => *size.insert(r.size(n)?) };
                        self.give(q, most, from + t, plain(&v, (w as usize, h as usize), (*width as usize, *height as usize)).ok_or("a picture with another size than expected")?);
                    }
                    Line::Sound { channels, rate } => {
                        // pieces of 1024 samples, as they are in the file
                        if left.is_empty() { left_at = t; }
                        left.extend(v);
                        while left.len() >= piece { let rest = left.split_off(piece); self.give(q, most, from + left_at, std::mem::replace(&mut left, rest)); left_at += Duration::from_nanos((piece / (2 * *channels as usize)) as u64 * 1_000_000_000 / *rate as u64); }
                    }
                    Line::Other => {}
                }
                if self.end.load(SeqCst) { return Ok(()); }
            }
            if !self.again.load(SeqCst) { return Ok(()); }
            from += self.lasts;
        }
    }
    fn give(&self, q: &Queue, most: usize, t: Duration, v: Vec<u8>) {
        let mut r = q.ready.lock().unwrap();
        while r.pieces.len() >= most && !self.end.load(SeqCst) { r = q.taken.wait_timeout(r, Duration::from_millis(50)).unwrap().0; }
        r.pieces.push_back((t, v));
    }
    /// The picture that is due, once; ones that are much too late are left out. The film's clock begins with the first one.
    pub fn picture(&self) -> Option<(Duration, Vec<u8>)> {
        let mut r = self.pictures.ready.lock().unwrap();
        r.pieces.front()?;
        let now = { let mut c = self.clock.lock().unwrap(); if c.since.is_none() && !c.stands { c.since = Some(Instant::now() + LEAD); println!("      film: its clock begins, {:.3} s of sound were played before", crate::audio::played()); } c.now() };
        while r.pieces.len() > 1 && r.pieces[0].0 + LATE <= now { r.pieces.pop_front(); crate::gpu::count("pictures of a film left out"); }
        let out = r.pieces.pop_front_if(|p| p.0 <= now + EARLY);
        self.pictures.taken.notify_all();
        if let Some(p) = &out { *self.last.lock().unwrap() = p.0; }
        out
    }
    /// The next piece of sound, if it is due. The title asks again and again without a pause, so a "no" takes a moment.
    pub fn sound(&self) -> Option<(Duration, Vec<u8>)> {
        let now = { let c = self.clock.lock().unwrap(); c.since.map(|_| c.now() + SOUND_EARLY) };
        let mut r = self.sound.ready.lock().unwrap();
        let out = now.and_then(|now| r.pieces.pop_front_if(|p| p.0 <= now));
        drop(r);
        self.sound.taken.notify_all();
        if out.is_none() { std::thread::sleep(Duration::from_millis(1)); }
        out
    }
    pub fn now(&self) -> Duration { self.clock.lock().unwrap().now() }
    pub fn pause(&self, on: bool) { let mut c = self.clock.lock().unwrap(); if on { c.before = c.now(); c.since = None; } else if c.stands { c.since = Some(Instant::now()); } c.stands = on; }
    /// Until the last picture has been seen for as long as one lasts.
    pub fn on(&self) -> bool {
        if self.end.load(SeqCst) { return false; }
        if !self.begun.load(SeqCst) { return false; }
        let done = |q: &Queue| { let r = q.ready.lock().unwrap(); r.over && r.pieces.is_empty() };
        !(done(&self.pictures) && self.now() >= *self.last.lock().unwrap() + Duration::from_millis(33))
    }
    pub fn stop(&self) { self.end.store(true, SeqCst); self.pictures.taken.notify_all(); self.sound.taken.notify_all(); }
}
/// The rows that are to be seen, brightness and then colour, without what the decoder added at the right and below.
fn plain(v: &[u8], (w, h): (usize, usize), (width, height): (usize, usize)) -> Option<Vec<u8>> {
    if width > w || height > h || v.len() < w * h * 3 / 2 { return None; }
    let rows = (0..height).chain(h..h + height / 2);
    let mut o = Vec::with_capacity(width * height * 3 / 2);
    for y in rows { o.extend(&v[y * w..y * w + width]); }
    Some(o)
}

// ---- the player as the title knows it. It hears through a function: 2 the film is known, 3 it plays, 1 it is over. It waits for these.
type Give = extern "sysv64" fn(u64, u32, u32) -> u64;
type Take = extern "sysv64" fn(u64, u64);
pub struct Film { with: u64, tell: Option<extern "sysv64" fn(u64, i32, i32, u64)>, rooms: [u64; 5], plays: Mutex<Option<Instant>>, show: Mutex<Option<Arc<Show>>>, again: AtomicBool, places: Mutex<Places>, /** what heard its reports may be gone */ closed: AtomicBool, /** the threads that report right now */ telling: Mutex<Vec<std::thread::ThreadId>> }
/// Memory of the title for pictures and sound: three and eight, used in turn.
#[derive(Default)]
struct Places { pictures: Vec<u64>, sound: Vec<u64>, picture: usize, piece: usize }
impl Film {
    fn say(&self, what: i32) {
        let me = std::thread::current().id();
        // seen together with the list, so `quiet` either finds us there or we find the film closed
        { let mut l = self.telling.lock().unwrap(); if self.closed.load(SeqCst) { println!("      film: report {what} not given, it was closed"); return; } l.push(me); }
        println!("      film: report {what}");
        if let Some(f) = self.tell { f(self.with, what, 0, 0) }
        let mut l = self.telling.lock().unwrap(); if let Some(k) = l.iter().position(|t| *t == me) { l.swap_remove(k); }
    }
    /// No report begins after this, and those of other threads are over (or stuck for a second: they may wait for the caller).
    fn quiet(&self) {
        { let _l = self.telling.lock().unwrap(); self.closed.store(true, SeqCst); }
        let (me, t) = (std::thread::current().id(), Instant::now());
        while self.telling.lock().unwrap().iter().any(|x| *x != me) && t.elapsed() < Duration::from_secs(1) { std::thread::sleep(Duration::from_millis(1)); }
    }
    fn show(&self) -> Option<Arc<Show>> { self.show.lock().unwrap().clone() }
    /// Asks the title for memory: `which` 1 for anything, 3 for what the card reads.
    fn room(&self, which: usize, size: u32) -> u64 { if self.rooms[which] == 0 { return 0; } let f: Give = unsafe { std::mem::transmute(self.rooms[which]) }; f(self.rooms[0], 256, size) }
    fn leave(&self) {
        let p = std::mem::take(&mut *self.places.lock().unwrap());
        for (l, which) in [(p.pictures, 4), (p.sound, 2)] { if self.rooms[which] != 0 { let f: Take = unsafe { std::mem::transmute(self.rooms[which]) }; for a in l { f(self.rooms[0], a); } } }
    }
}
fn wanted() -> bool { std::env::args().nth(1).as_deref() == Some("play") || std::env::var("BB_FILM").is_ok_and(|v| v == "1") }
/// The reports come from a thread of the player and a moment later, as on the console: the title is still busy with the call.
fn later(p: &'static Film, what: i32) { let _ = crate::threads::start(crate::threads::main_attr(), "film".into(), Box::new(move || { std::thread::sleep(Duration::from_millis(30)); p.say(what); 0 }), |_| ()); }
pub extern "sysv64" fn player(with: *const u64) -> u64 {
    let at = |k: usize| unsafe { *with.add(k) };
    let tell = if at(11) == 0 { None } else { Some(unsafe { std::mem::transmute::<u64, extern "sysv64" fn(u64, i32, i32, u64)>(at(11)) }) };
    crate::memory::keep_low(Film { with: at(10), tell, rooms: std::array::from_fn(at), plays: Mutex::new(None), show: Mutex::new(None), again: false.into(), places: Default::default(), closed: false.into(), telling: Default::default() }) as *const _ as u64
}
pub extern "sysv64" fn open(p: &'static Film, name: *const u8) -> i32 {
    let name = text(name);
    println!("FILE  opened: {name} after {:.1} s, picture {}", crate::ours::passed().as_secs_f32(), crate::video::shown());
    crate::pad::opened(&name);
    if wanted() {
        match crate::files::real(&crate::ours::world().folder, "/app0", &name).ok_or("not in the title's folder".to_string()).and_then(Show::open) {
            Ok(s) => { println!("      film: {:.1} s, {:?}", s.lasts.as_secs_f32(), s.lines); s.again.store(p.again.load(SeqCst), SeqCst); *p.show.lock().unwrap() = Some(s); }
            Err(e) => println!("NOTE  this film is not shown: {e}"),
        }
    } else { note("films are over at once in test runs (BB_FILM=1 shows them)"); }
    later(p, 2);
    0
}
pub extern "sysv64" fn again(p: &'static Film, on: u32) -> i32 { p.again.store(on & 0xff != 0, SeqCst); if let Some(s) = p.show() { s.again.store(on & 0xff != 0, SeqCst); } 0 }
pub extern "sysv64" fn choose(p: &'static Film, n: u32) -> i32 { if let Some(s) = p.show() { s.choose(n); } 0 }
pub extern "sysv64" fn start(p: &'static Film) -> i32 { if let Some(s) = p.show() { s.start(); } *p.plays.lock().unwrap() = Some(Instant::now()); later(p, 3); 0 }
pub extern "sysv64" fn stop(p: &'static Film) -> i32 { if let Some(s) = p.show() { s.stop(); } let played = p.plays.lock().unwrap().take().is_some(); if played { later(p, 1); } 0 }
pub extern "sysv64" fn close(p: &'static Film) -> i32 { println!("      film: closed"); p.quiet(); if let Some(s) = p.show.lock().unwrap().take() { s.stop(); } p.leave(); 0 }
pub extern "sysv64" fn pause(p: &'static Film) -> i32 { if let Some(s) = p.show() { s.pause(true); } 0 }
pub extern "sysv64" fn resume(p: &'static Film) -> i32 { if let Some(s) = p.show() { s.pause(false); } 0 }
pub extern "sysv64" fn active(p: &'static Film) -> bool {
    let began = *p.plays.lock().unwrap();
    let on = began.is_some_and(|t| p.show().map_or_else(|| t.elapsed() < Duration::from_millis(100), |s| s.on()));
    if began.is_some() && !on { stop(p); }
    on
}
pub extern "sysv64" fn time(p: &'static Film) -> u64 { p.show().map_or(0, |s| s.now().as_millis() as u64) }
#[repr(C)]
pub struct Stream { kind: u32, room: u32, about: [u32; 4], long: u64, from: u64 }
fn about(l: &Line) -> (u32, [u32; 4]) { match *l { Line::Pictures { width, height } => (0, [width, height, (width as f32 / height as f32).to_bits(), 0]), Line::Sound { channels, rate } => (1, [channels, rate, 2048 * channels, 0]), Line::Other => (2, [0; 4]) } }
/// Without a film to show: a picture of 1920 by 1080 and sound with two channels.
const NONE: [Line; 2] = [Line::Pictures { width: 1920, height: 1080 }, Line::Sound { channels: 2, rate: 48000 }];
pub extern "sysv64" fn streams(p: &'static Film) -> i32 { p.show().map_or(2, |s| s.lines.len() as i32) }
pub extern "sysv64" fn stream(p: &'static Film, n: u32, out: *mut Stream) -> i32 {
    let s = p.show();
    let Some(l) = s.as_ref().map_or(&NONE[..], |s| &s.lines).get(n as usize) else { return 0x806a_0001u32 as i32 };
    let (kind, about) = about(l);
    unsafe { out.write(Stream { kind, room: 0, about, long: s.map_or(100, |s| s.lasts.as_millis() as u64), from: 0 }) };
    0
}
/// A picture or a piece of sound as the title gets it. Behind a picture's size and shape stand what to cut off at its sides (nothing) and
/// how long a row is.
#[repr(C)]
pub struct Piece { data: u64, room: u64, time: u64, about: [u32; 4] }
#[repr(C)]
pub struct Picture { piece: Piece, every: u32, cut: [u32; 4], row: u32, bits: [u8; 2], full: u8, rest: [u8; 37] }
pub extern "sysv64" fn picture(p: &'static Film, out: *mut Picture) -> bool {
    let Some(s) = p.show() else { return false };
    let Some((t, mut v)) = s.picture() else { return false };
    let Some(l @ Line::Pictures { width, .. }) = s.lines.iter().find(|l| matches!(l, Line::Pictures { .. })) else { return false };
    let mut at = p.places.lock().unwrap();
    if at.pictures.is_empty() { at.pictures = (0..3).map(|_| p.room(3, v.len() as u32)).collect(); }
    if at.pictures.contains(&0) { note("the title has no memory for a film's pictures"); return false; }
    at.picture += 1;
    // the first dot is one step brighter in every other round: so whoever looks only here and there sees that the memory is new
    if at.picture / 3 % 2 == 1 { v[0] ^= 1; }
    let to = at.pictures[at.picture % 3];
    unsafe { std::ptr::copy_nonoverlapping(v.as_ptr(), to as *mut u8, v.len()) };
    let piece = Piece { data: to, room: 0, time: t.as_millis() as u64, about: about(l).1 };
    unsafe { out.write(Picture { piece, every: 0, cut: [0; 4], row: *width, bits: [8, 8], full: 0, rest: [0; 37] }) };
    true
}
pub extern "sysv64" fn sound(p: &'static Film, out: *mut Piece) -> bool {
    let Some(s) = p.show() else { std::thread::sleep(Duration::from_millis(1)); return false };
    let Some((t, v)) = s.sound() else { return false };
    let chosen = s.chosen.lock().unwrap().clone();
    let Some(l) = chosen.iter().filter_map(|n| s.lines.get(*n as usize)).find(|l| matches!(l, Line::Sound { .. })) else { return false };
    let mut at = p.places.lock().unwrap();
    if at.sound.is_empty() { at.sound = (0..8).map(|_| p.room(1, v.len() as u32)).collect(); }
    if at.sound.contains(&0) { note("the title has no memory for a film's sound"); return false; }
    at.piece += 1;
    let to = at.sound[at.piece % 8];
    unsafe { std::ptr::copy_nonoverlapping(v.as_ptr(), to as *mut u8, v.len()); out.write(Piece { data: to, room: 0, time: t.as_millis() as u64, about: about(l).1 }) };
    true
}

/// `film FILE [N OUT]`: what is in a film; or the first 300 pieces of stream N, plain, to compare with others.
pub fn file(from: &str, more: &[&str]) -> Result<(), String> {
    let file = Path::new(from);
    let r = Reader::open(file)?;
    let (places, lines): (Vec<u32>, Vec<Line>) = Reader::open(file)?.lines(file).into_iter().unzip();
    println!("{:.3} s", r.lasts().as_secs_f64());
    for (n, l) in lines.iter().enumerate() { println!("{n}: {l:?}"); }
    if let [n, to] = more {
        let n: u32 = n.parse().map_err(|_| "which stream?")?;
        let (l, n) = (lines.get(n as usize).ok_or("no such stream")?, *places.get(n as usize).unwrap_or(&n));
        r.only(n, l)?;
        let (mut all, mut k, t) = (vec![], 0, Instant::now());
        while let Some((_, v)) = r.next(n)? {
            match l { Line::Pictures { width, height } => { let (w, h) = r.size(n)?; let v = plain(&v, (w as usize, h as usize), (*width as usize, *height as usize)).ok_or("size")?; if k % 30 == 0 { all.extend(v); } } _ => all.extend(v) }
            k += 1;
            if k == 300 { break; }
        }
        println!("{k} pieces in {:.2} s", t.elapsed().as_secs_f32());
        std::fs::write(to, all).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_what_is_to_be_seen_of_a_picture() {
        // 6 by 4, of which 4 by 2 are seen: two rows of brightness, then one of colour
        let v: Vec<u8> = (0..36).collect();
        assert_eq!(plain(&v, (6, 4), (4, 2)), Some(vec![0, 1, 2, 3, 6, 7, 8, 9, 24, 25, 26, 27]));
        assert_eq!((plain(&v, (6, 4), (8, 2)), plain(&v[..30], (6, 4), (4, 2))), (None, None));
    }
    #[test]
    fn languages_in_the_order_of_the_file() {
        let file = [(false, vec![9, 9]), (true, vec![1, 2, 3]), (true, vec![1, 2, 4])];
        assert_eq!(order(&file, &[vec![1, 2, 4], vec![1, 2, 3], vec![]]), Some(vec![2, 1, 0]));
        assert_eq!((order(&file, &[vec![1, 2, 5], vec![1, 2, 3], vec![]]), order(&file, &[vec![]])), (None, None));
        let v = [&[0, 0, 0, 20][..], b"mdia", &[0, 0, 0, 12], b"hdlr", b"abcd", &[0, 0, 0, 99], b"bad!"].concat();
        assert_eq!((inside(&v, &[b"mdia", b"hdlr"]), boxes(&v).count(), inside(&v, &[b"minf"])), (Some(&b"abcd"[..]), 1, None));
    }
    #[test]
    fn a_closed_film_reports_nothing() {
        extern "sysv64" fn heard(with: u64, what: i32, _: i32, _: u64) { unsafe { &*(with as *const Mutex<Vec<i32>>) }.lock().unwrap().push(what); }
        let list: Mutex<Vec<i32>> = Default::default();
        let p = Film { with: &list as *const _ as u64, tell: Some(heard), rooms: [0; 5], plays: Mutex::new(None), show: Mutex::new(None), again: false.into(), places: Default::default(), closed: false.into(), telling: Default::default() };
        p.say(2); p.quiet(); p.say(1);
        assert_eq!((list.lock().unwrap().clone(), p.telling.lock().unwrap().len()), (vec![2], 0));
    }
    #[test]
    fn as_the_title_reads_it() {
        assert_eq!((size_of::<Picture>(), std::mem::offset_of!(Picture, cut), std::mem::offset_of!(Piece, about), size_of::<Stream>()), (104, 0x2c, 0x18, 40));
    }
    #[test]
    fn pictures_come_when_they_are_due() {
        let s = Show { file: PathBuf::new(), lines: vec![], places: vec![], lasts: Duration::ZERO, chosen: Default::default(), pictures: Default::default(), sound: Default::default(), clock: Default::default(), begun: true.into(), end: false.into(), again: false.into(), last: Default::default() };
        assert!(s.picture().is_none() && s.sound().is_none() && s.on());
        { let mut r = s.pictures.ready.lock().unwrap(); for ms in [0, 40, 10_000] { r.pieces.push_back((Duration::from_millis(ms), vec![ms as u8])); } r.over = true; }
        assert_eq!(s.picture().unwrap().0, Duration::ZERO);
        assert!(s.picture().is_none(), "the first one stands until the sound is there");
        assert!(s.clock.lock().unwrap().since.is_some());
        // the clock is set by hand: a PC with much to do sleeps longer than it was told, and then the picture is rightly left out
        *s.clock.lock().unwrap() = Clock { before: Duration::from_millis(45), since: None, stands: true };
        assert_eq!(s.picture().unwrap().0, Duration::from_millis(40));
        assert!(s.picture().is_none() && s.on());
        { let mut r = s.pictures.ready.lock().unwrap(); r.pieces.clear(); let t = s.now(); for k in [100, 60, 20] { r.pieces.push_back((t.saturating_sub(Duration::from_millis(k)), vec![k as u8])); } }
        assert_eq!(s.picture().map(|p| p.1), Some(vec![20]), "the two that are far too late are left out");
        s.pause(true);
        let t = s.now(); std::thread::sleep(Duration::from_millis(5)); assert_eq!(s.now(), t);
        s.pause(false); s.stop();
        assert!(!s.on());
    }
}
