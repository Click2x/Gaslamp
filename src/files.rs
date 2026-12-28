// SPDX-License-Identifier: GPL-3.0-or-later
//! Files. The title sees its own folder as /app0 and can only read it. Its saves are in a folder of ours, shown as
//! /savedata0 while the title has a save open: the only place where anything is written, made or deleted.
use crate::{ours::{posix, sce, world, EINVAL}, threads::{text, Time}};
use std::{fs, os::windows::fs::FileExt, path::{Path, PathBuf}, sync::{Arc, Mutex}, time::UNIX_EPOCH};

const ENOENT: i32 = 2;
const EIO: i32 = 5;
const EBADF: i32 = 9;
const EISDIR: i32 = 21;
const EROFS: i32 = 30;

struct Open { name: String, file: Option<fs::File>, info: Info, place: Mutex<u64>, entries: Vec<(String, bool)>, write: bool, end: bool }
impl Open { fn size(&self) -> u64 { if self.write { self.file.as_ref().and_then(|f| f.metadata().ok()).map_or(0, |m| m.len()) } else { self.info.size } } }
#[derive(Clone, Copy)]
struct Info { size: u64, folder: bool, changed: i64 }
static OPEN: Mutex<Vec<Option<Arc<Open>>>> = Mutex::new(vec![]);
const FIRST: i32 = 3;

/// The save that is open: its folder, and whether it may be changed.
pub static SAVE: Mutex<Option<(PathBuf, bool)>> = Mutex::new(None);

/// A name that means something else to Windows than a file: a device, or an ending that Windows would leave out.
fn odd(p: &str) -> bool {
    let stem = p.split('.').next().unwrap_or("").trim_end().to_ascii_lowercase();
    p.contains([':', '\\', '*', '?', '"', '<', '>', '|']) || p.ends_with(['.', ' ']) || p.bytes().any(|b| b < 32)
        || matches!(&stem[..], "con" | "prn" | "aux" | "nul" | "conin$" | "conout$") || (stem.len() == 4 && (stem.starts_with("com") || stem.starts_with("lpt")) && stem.as_bytes()[3].is_ascii_digit())
}
/// The real place of a title's path, or nothing: other mounts, and whatever would lead out of the folder.
pub fn real(root: &Path, mount: &str, path: &str) -> Option<PathBuf> {
    let rest = path.strip_prefix(mount).filter(|r| r.is_empty() || r.starts_with('/'))?;
    let mut out = vec![];
    for part in rest.split('/') {
        match part {
            "" | "." => {}
            ".." => { out.pop()?; }
            p if odd(p) => return None,
            p => out.push(p),
        }
    }
    Some(out.iter().fold(root.to_path_buf(), |a, p| a.join(p)))
}
fn find(path: *const u8) -> Result<PathBuf, i32> {
    let p = text(path);
    if let Some(l) = crate::dev::list(&p) {
        let to = std::path::Path::new("cache").join("testlist.txt");
        fs::create_dir_all("cache").and_then(|_| fs::write(&to, l)).map_err(why)?;
        return Ok(to);
    }
    let r = real(&world().folder, "/app0", &p).or_else(|| real(&SAVE.lock().unwrap().as_ref()?.0, "/savedata0", &p));
    if r.is_none() { println!("FILE  not there for us: {p}"); }
    r.ok_or(ENOENT)
}
/// The same for a place that shall be changed: only in an open save that may be changed, and never the save's folder itself.
fn find_to_change(path: *const u8) -> Result<PathBuf, i32> {
    let (p, save) = (text(path), SAVE.lock().unwrap().clone());
    let r = save.filter(|s| s.1).and_then(|s| real(&s.0, "/savedata0", &p).filter(|r| *r != s.0));
    if r.is_none() { println!("FILE  only for reading: {p}"); }
    let r = r.ok_or(EROFS)?;
    let save = SAVE.lock().unwrap().clone().ok_or(EROFS)?.0;
    crate::saves::before(&save, &r).map_err(|e| { let e = why(e); crate::saves::failed(e); e })?;
    Ok(r)
}
pub fn why(e: std::io::Error) -> i32 { use std::io::ErrorKind as K; match e.kind() { K::NotFound => ENOENT, K::AlreadyExists => 17, K::DirectoryNotEmpty => 66, K::NotADirectory => 20, K::PermissionDenied => 13, K::StorageFull => 28, _ => EIO } }
fn info(m: &fs::Metadata) -> Info {
    Info { size: m.len(), folder: m.is_dir(), changed: m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64) }
}

fn open(path: *const u8, flags: i32, _mode: u32) -> Result<i64, i32> {
    let change = flags & 3 != 0 || flags & (0x200 | 0x400) != 0;
    let p = if change { find_to_change(path)? } else { find(path)? };
    if change && !p.is_dir() {
        let mut o = fs::OpenOptions::new();
        o.read(true).write(true).create(flags & 0x200 != 0).create_new(flags & 0xa00 == 0xa00).truncate(flags & 0x400 != 0);
        let file = o.open(&p).map_err(why)?;
        println!("FILE  opened to write: {}", text(path));
        let m = file.metadata().map_err(why)?;
        return keep(Open { name: String::new(), file: Some(file), info: info(&m), place: Mutex::new(0), entries: vec![], write: true, end: flags & 8 != 0 });
    }
    let m = fs::metadata(&p).map_err(|_| { println!("FILE  not found: {}", text(path)); ENOENT })?;
    let mut entries = vec![];
    if m.is_dir() {
        if change { return Err(EISDIR); }
        entries = vec![(".".into(), true), ("..".into(), true)];
        for e in fs::read_dir(&p).map_err(|_| EIO)?.flatten() { entries.push((e.file_name().to_string_lossy().into_owned(), e.path().is_dir())); }
    } else if flags & 0x2_0000 != 0 { return Err(20); }
    let file = if m.is_dir() { None } else { Some(fs::File::open(&p).map_err(|_| EIO)?) };
    println!("FILE  opened: {} after {:.1} s, picture {}", text(path), world().began.elapsed().as_secs_f64(), crate::video::shown());
    crate::pad::opened(&text(path));
    keep(Open { name: text(path), file, info: info(&m), place: Mutex::new(0), entries, write: false, end: false })
}
fn keep(new: Open) -> Result<i64, i32> {
    let mut o = OPEN.lock().unwrap();
    let i = o.iter().position(Option::is_none).unwrap_or(o.len());
    if i == o.len() { o.push(Some(Arc::new(new))) } else { o[i] = Some(Arc::new(new)) }
    Ok(i as i64 + FIRST as i64)
}
fn get(n: i32) -> Result<Arc<Open>, i32> { OPEN.lock().unwrap().get(n.wrapping_sub(FIRST) as usize).cloned().flatten().ok_or(EBADF) }
fn close(n: i32) -> Result<i64, i32> { OPEN.lock().unwrap().get_mut(n.wrapping_sub(FIRST) as usize).and_then(Option::take).map(|_| 0).ok_or(EBADF) }

fn read_at(o: &Open, to: *mut u8, n: u64, place: u64) -> Result<u64, i32> {
    let _t = crate::gpu::took("reading files");
    let f = o.file.as_ref().ok_or(EISDIR)?;
    if !o.write && place < o.info.size { crate::early::note(&o.name, place, n.min(o.info.size - place)); }
    let mut done = 0;
    while done < n {
        // Windows checks the place itself and says so when it may not be written
        let part = unsafe { std::slice::from_raw_parts_mut(to.add(done as usize), (n - done).min(1 << 30) as usize) };
        match f.seek_read(part, place + done) { Ok(0) => break, Ok(k) => done += k as u64, Err(e) if e.raw_os_error() == Some(38) => break, Err(_) => return Err(EIO) }
    }
    if !o.write && done > 0 { crate::english::file(&o.name, unsafe { std::slice::from_raw_parts_mut(to, done as usize) }); }
    crate::gpu::add("KB read from files", done >> 10);
    Ok(done)
}
fn read(n: i32, to: *mut u8, size: u64) -> Result<i64, i32> {
    let o = get(n)?;
    let mut place = o.place.lock().unwrap();
    let k = read_at(&o, to, size, *place)?;
    *place += k;
    Ok(k as i64)
}
fn pread(n: i32, to: *mut u8, size: u64, place: i64) -> Result<i64, i32> { if place < 0 { return Err(EINVAL); } read_at(&*get(n)?, to, size, place as u64).map(|k| k as i64) }
fn seek(n: i32, by: i64, from: i32) -> Result<i64, i32> {
    let o = get(n)?;
    let mut place = o.place.lock().unwrap();
    let base = match from { 0 => 0, 1 => *place as i64, 2 => o.size() as i64, _ => return Err(EINVAL) };
    let new = base.checked_add(by).filter(|v| *v >= 0).ok_or(EINVAL)?;
    *place = new as u64;
    Ok(new)
}

/// As the console's system lays it out.
#[repr(C)]
pub struct Stat { device: u32, number: u32, mode: u16, links: u16, user: u32, group: u32, raw: u32, used: Time, changed: Time, state: Time, size: i64, blocks: i64, block: u32, flags: u32, version: u32, room: i32, born: Time }
fn fill(out: *mut Stat, i: Info) -> Result<i64, i32> {
    let t = || Time { seconds: i.changed, rest: 0 };
    let s = Stat { device: 1, number: 1, mode: if i.folder { 0o040555 } else { 0o100444 }, links: 1, user: 0, group: 0, raw: 0, used: t(), changed: t(), state: t(),
        size: i.size as i64, blocks: i.size.div_ceil(512) as i64, block: 0x4000, flags: 0, version: 0, room: 0, born: t() };
    unsafe { out.write(s) };
    Ok(0)
}
fn stat(path: *const u8, out: *mut Stat) -> Result<i64, i32> { fill(out, info(&fs::metadata(find(path)?).map_err(|_| ENOENT)?)) }
fn fstat(n: i32, out: *mut Stat) -> Result<i64, i32> { let o = get(n)?; fill(out, Info { size: o.size(), ..o.info }) }

/// Names in a folder, as many as fit: number, length of the entry, kind, length of the name, name.
fn entries(n: i32, to: *mut u8, size: u64, place: *mut i64) -> Result<i64, i32> {
    let o = get(n)?;
    if !o.info.folder { return Err(EINVAL); }
    let mut at = o.place.lock().unwrap();
    if !place.is_null() { unsafe { *place = *at as i64 } }
    let mut out: Vec<u8> = vec![];
    while let Some((name, folder)) = o.entries.get(*at as usize) {
        let length = (8 + name.len() + 1).div_ceil(4) * 4;
        if out.len() + length > size as usize { break; }
        let start = out.len();
        out.extend((*at as u32 + 1).to_le_bytes()); out.extend((length as u16).to_le_bytes());
        out.extend([if *folder { 4 } else { 8 }, name.len() as u8]); out.extend(name.as_bytes());
        out.resize(start + length, 0);
        *at += 1;
    }
    if out.is_empty() && (*at as usize) < o.entries.len() { return Err(EINVAL); }
    unsafe { std::ptr::copy_nonoverlapping(out.as_ptr(), to, out.len()) };
    Ok(out.len() as i64)
}
fn write_at(o: &Open, from: *const u8, n: u64, place: u64) -> Result<u64, i32> {
    let f = o.file.as_ref().filter(|_| o.write).ok_or(EBADF)?;
    let mut done = 0;
    while done < n {
        let part = unsafe { std::slice::from_raw_parts(from.add(done as usize), (n - done).min(1 << 30) as usize) };
        // BB_CUT=3: the program dies in the middle of the third write into a save, to see what the next start makes of it
        static CUT: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        static WRITES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let cut = *CUT.get_or_init(|| std::env::var("BB_CUT").ok().and_then(|n| n.parse().ok()).unwrap_or(0));
        if cut > 0 && WRITES.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1 == cut {
            let _ = f.seek_write(&part[..part.len() / 2], place + done);
            println!("SAVE  cut off after {} of {n} bytes at {place}", part.len() / 2);
            std::process::abort();
        }
        // BB_FULL=1: as if the disk were full
        static FULL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let r = if *FULL.get_or_init(|| std::env::var_os("BB_FULL").is_some()) { Err(28) } else { f.seek_write(part, place + done).map_err(why) };
        done += r.inspect_err(|e| crate::saves::failed(*e))? as u64;
    }
    Ok(n)
}
fn write(n: i32, from: *const u8, size: u64) -> Result<i64, i32> {
    let o = get(n)?;
    let mut place = o.place.lock().unwrap();
    if o.end { *place = o.size(); }
    *place += write_at(&o, from, size, *place)?;
    Ok(size as i64)
}
fn pwrite(n: i32, from: *const u8, size: u64, place: i64) -> Result<i64, i32> { if place < 0 { return Err(EINVAL); } write_at(&*get(n)?, from, size, place as u64).map(|k| k as i64) }
fn cut(n: i32, size: i64) -> Result<i64, i32> { let o = get(n)?; o.file.as_ref().filter(|_| o.write && size >= 0).ok_or(EINVAL)?.set_len(size as u64).map_err(why)?; Ok(0) }
fn cut_path(path: *const u8, size: i64) -> Result<i64, i32> { let f = fs::OpenOptions::new().write(true).open(find_to_change(path)?).map_err(why)?; f.set_len(size.max(0) as u64).map_err(why)?; Ok(0) }
fn mkdir(path: *const u8, _mode: u32) -> Result<i64, i32> { fs::create_dir(find_to_change(path)?).map_err(why)?; Ok(0) }
fn rmdir(path: *const u8) -> Result<i64, i32> { fs::remove_dir(find_to_change(path)?).map_err(why)?; Ok(0) }
fn unlink(path: *const u8) -> Result<i64, i32> { fs::remove_file(find_to_change(path)?).map_err(why)?; Ok(0) }
fn rename(from: *const u8, to: *const u8) -> Result<i64, i32> { fs::rename(find_to_change(from)?, find_to_change(to)?).map_err(why)?; Ok(0) }
fn sync(n: i32) -> Result<i64, i32> { let o = get(n)?; if o.write { if let Some(f) = &o.file { f.sync_all().map_err(why)?; } } Ok(0) }

/// Each once in the kernel's way of giving errors, once in the ordinary way.
macro_rules! both { ($($k:ident $p:ident = $f:ident($($a:ident: $t:ty),*);)*) => { $(
    #[allow(dead_code)] pub extern "sysv64" fn $k($($a: $t),*) -> i64 { $f($($a),*).unwrap_or_else(|e| sce(e) as i64) }
    #[allow(dead_code)] pub extern "sysv64" fn $p($($a: $t),*) -> i64 { $f($($a),*).unwrap_or_else(|e| posix(e) as i64) }
)* } }
both! {
    k_open p_open = open(path: *const u8, flags: i32, mode: u32);
    k_close p_close = close(n: i32);
    k_read p_read = read(n: i32, to: *mut u8, size: u64);
    k_pread p_pread = pread(n: i32, to: *mut u8, size: u64, place: i64);
    k_seek p_seek = seek(n: i32, by: i64, from: i32);
    k_stat p_stat = stat(path: *const u8, out: *mut Stat);
    k_fstat p_fstat = fstat(n: i32, out: *mut Stat);
    k_entries p_entries = entries(n: i32, to: *mut u8, size: u64, place: *mut i64);
    k_write p_write = write(n: i32, from: *const u8, size: u64);
    k_pwrite p_pwrite = pwrite(n: i32, from: *const u8, size: u64, place: i64);
    k_cut p_cut = cut(n: i32, size: i64);
    k_cut_path p_cut_path = cut_path(path: *const u8, size: i64);
    k_mkdir p_mkdir = mkdir(path: *const u8, mode: u32);
    k_rmdir p_rmdir = rmdir(path: *const u8);
    k_unlink p_unlink = unlink(path: *const u8);
    k_rename p_rename = rename(from: *const u8, to: *const u8);
    k_sync p_sync = sync(n: i32);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_way_out_of_the_folder() {
        let root = Path::new("R");
        let is = |p: &str, want: Option<&str>| assert_eq!(real(root, "/app0", p), want.map(|w| w.split('/').collect::<PathBuf>()), "{p}");
        is("/app0/a/b.bin", Some("R/a/b.bin")); is("/app0", Some("R")); is("/app0//a/./b", Some("R/a/b")); is("/app0/a/../b", Some("R/b"));
        for p in ["/app0/..", "/app0/../x", "/app0/a/../../x", "/app0x/a", "/savedata0/a", "C:/x", "/app0/C:/x", "/app0/..\\x", "a", "", "/app0/a/NUL.txt", "/app0/com1", "/app0/x.", "/app0/a ", "/app0/con"] { is(p, None); }
    }
    #[test]
    fn layouts() { assert_eq!((std::mem::size_of::<Stat>(), std::mem::offset_of!(Stat, size), std::mem::offset_of!(Stat, born)), (120, 72, 104)); }
}
