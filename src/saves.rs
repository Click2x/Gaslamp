// SPDX-License-Identifier: GPL-3.0-or-later
//! Saves. Each is a folder below `saves` in the folder the program is started from (or BB_SAVES); while one is open the title
//! sees it as /savedata0. Nobody's real saves are read or touched: the title finds only what it made here itself.
use crate::{files, threads::text};
use std::{collections::HashMap, fs, path::PathBuf, sync::Mutex, time::UNIX_EPOCH};

const BAD: i32 = 0x809f_0000u32 as i32;
const NOT_OPEN: i32 = 0x809f_0004u32 as i32;
const EXISTS: i32 = 0x809f_0007u32 as i32;
const NOT_FOUND: i32 = 0x809f_0008u32 as i32;
const INTERNAL: i32 = 0x809f_000bu32 as i32;
const OPEN_ALREADY: i32 = 0x809f_0002u32 as i32;

fn root() -> PathBuf { std::env::var_os("BB_SAVES").map_or_else(|| "saves".into(), PathBuf::from) }
/// A save's name is one plain folder name.
fn folder(name: *const u8) -> Option<PathBuf> { let n = text(name); (!n.is_empty() && n.len() < 32 && !n.starts_with('.') && n.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-.@+".contains(&b)) && !n.ends_with('.')).then(|| root().join(n)) }

#[repr(C)]
struct Which { user: i32, title: *const u8, name: *const u8, sign: *const u8, blocks: u64, how: u32 }
#[repr(C)]
struct Opened { point: [u8; 16], needed: u64, new: u32, room: [u32; 9] }

extern "sysv64" fn done() -> i32 { 0 }
extern "sysv64" fn mount(w: *const Which, out: *mut Opened) -> i32 {
    let w = unsafe { &*w };
    let Some(f) = folder(w.name) else { println!("NOTE  a save with a name we do not take: {:?}", text(w.name)); return BAD };
    let mut save = files::SAVE.lock().unwrap();
    if save.is_some() { return OPEN_ALREADY; }
    let there = f.is_dir();
    if w.how & 4 != 0 && there { return EXISTS; }
    if w.how & (4 | 32) == 0 && !there { println!("SAVE  not there: {}", text(w.name)); return NOT_FOUND; }
    if !there { if let Err(e) = fs::create_dir_all(&f) { println!("NOTE  the save's folder cannot be made: {e}"); return INTERNAL; } }
    println!("SAVE  {}: {}{} after {:.1} s, picture {}", if there { "opened" } else { "made" }, text(w.name), if w.how & 2 != 0 { ", to write" } else { "" }, crate::ours::world().began.elapsed().as_secs_f32(), crate::video::shown());
    *save = Some((f, w.how & 2 != 0 || !there));
    let mut point = [0; 16];
    point[..10].copy_from_slice(b"/savedata0");
    unsafe { out.write(Opened { point, needed: 0, new: !there as u32, room: [0; 9] }) };
    0
}
/// When a save was closed last.
pub static CLOSED: Mutex<Option<std::time::Instant>> = Mutex::new(None);
extern "sysv64" fn unmount(_point: *const u8) -> i32 { let mut s = files::SAVE.lock().unwrap(); if s.take().is_some() { *CLOSED.lock().unwrap() = Some(std::time::Instant::now()); println!("SAVE  closed"); 0 } else { NOT_OPEN } }
extern "sysv64" fn delete(w: *const Which) -> i32 {
    let Some(f) = folder(unsafe { (*w).name }) else { return BAD };
    if !f.is_dir() { return NOT_FOUND; }
    println!("SAVE  the title deletes: {}", f.display());
    if fs::remove_dir_all(&f).is_ok() { 0 } else { INTERNAL }
}

/// `%` stands for anything, `_` for any one sign, as the title may write it.
fn fits(name: &[u8], like: &[u8]) -> bool {
    match (name, like) { (_, [b'%', rest @ ..]) => (0..=name.len()).any(|i| fits(&name[i..], rest)), ([n, a @ ..], [l, b @ ..]) if *l == b'_' || n == l => fits(a, b), ([], []) => true, _ => false }
}
#[repr(C)]
struct Found { hits: u32, names: *mut [u8; 32], room: u32, set: u32, params: *mut [u8; 0x530], infos: *mut [u64; 5] }
extern "sysv64" fn search(w: *const Which, out: *mut Found) -> i32 {
    let like = text(unsafe { (*w).name });
    let mut names: Vec<(String, u64)> = fs::read_dir(root()).into_iter().flatten().flatten().filter(|e| e.path().is_dir()).map(|e| (e.file_name().to_string_lossy().into_owned(), e.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs()))).filter(|(n, _)| n.len() < 32 && (like.is_empty() || fits(n.as_bytes(), like.as_bytes()))).collect();
    names.sort();
    let o = unsafe { &mut *out };
    o.hits = names.len() as u32;
    o.set = o.hits.min(if o.names.is_null() { 0 } else { o.room });
    for (i, (n, time)) in names.iter().take(o.set as usize).enumerate() {
        let mut b = [0; 32];
        b[..n.len()].copy_from_slice(n.as_bytes());
        unsafe {
            *o.names.add(i) = b;
            if !o.params.is_null() {
                let mut p = [0u8; 0x530];
                if let Ok(k) = fs::read(root().join(n).join("param.bin")) { let l = k.len().min(p.len()); p[..l].copy_from_slice(&k[..l]); }
                p[0x508..0x510].copy_from_slice(&time.to_le_bytes());
                *o.params.add(i) = p;
            }
            if !o.infos.is_null() { *o.infos.add(i) = [0x4000, 0x4000, 0, 0, 0]; }
        }
    }
    println!("SAVE  looked for {like:?}: {} there", o.hits);
    0
}
/// The words shown beside a save: all (0), title (1), second title (2), detail (3), a number (4). Kept beside its files.
extern "sysv64" fn set_param(_point: *const u8, what: u32, from: *const u8, size: u64) -> i32 {
    let Some((f, _)) = files::SAVE.lock().unwrap().clone() else { return NOT_OPEN };
    let Some(&(at, most)) = [(0, 0x530), (0, 0x80), (0x80, 0x80), (0x100, 0x400), (0x500, 4)].get(what as usize) else { return BAD };
    let mut p = fs::read(f.join("param.bin")).unwrap_or_default();
    p.resize(0x530, 0);
    let n = (size as usize).min(most);
    p[at..at + most].fill(0);
    unsafe { std::ptr::copy_nonoverlapping(from, p[at..].as_mut_ptr(), n) };
    if fs::write(f.join("param.bin"), p).is_ok() { 0 } else { INTERNAL }
}
extern "sysv64" fn icon(_point: *const u8, i: *const [u64; 3]) -> i32 {
    let Some((f, _)) = files::SAVE.lock().unwrap().clone() else { return NOT_OPEN };
    let [at, room, size] = unsafe { *i };
    if at == 0 { return BAD; }
    if fs::write(f.join("icon0.png"), unsafe { std::slice::from_raw_parts(at as *const u8, size.min(room) as usize) }).is_ok() { 0 } else { INTERNAL }
}

// ---- a small piece of memory that is kept without opening a save
static SMALL: Mutex<Option<Vec<u8>>> = Mutex::new(None);
/// Before the program ends: waits until no save is being written, then lets no new one begin. The title saves in several steps,
/// one right after the other, so it must have been quiet for a moment. Gives up after `most`. Never waits on a lock: after a
/// crash its owner may never let go of it.
pub fn quiet(most: std::time::Duration) {
    let began = std::time::Instant::now();
    loop {
        if let (Ok(save), Ok(closed), Ok(small)) = (files::SAVE.try_lock(), CLOSED.try_lock(), SMALL.try_lock()) {
            if save.is_none() && closed.is_none_or(|t| t.elapsed().as_millis() > 1500) { std::mem::forget((save, small)); return; }
        }
        if began.elapsed() > most { println!("NOTE  a save was still open or just written after {} seconds", most.as_secs()); return; }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}
fn small() -> PathBuf { root().join(".memory") }
extern "sysv64" fn small_setup(_user: i32, size: u64, _param: u64) -> i32 {
    if size == 0 || size > 1 << 25 { return BAD; }
    let mut m = fs::read(small()).unwrap_or_default();
    println!("SAVE  small memory of {size} bytes{}", if m.is_empty() { ", new" } else { "" });
    m.resize(size as usize, 0);
    *SMALL.lock().unwrap() = Some(m);
    0
}
extern "sysv64" fn small_get(_user: i32, to: *mut u8, size: u64, at: i64) -> i32 {
    match &*SMALL.lock().unwrap() { None => NOT_FOUND, Some(m) => match m.get(at as usize..(at as usize).saturating_add(size as usize)) { Some(p) => { unsafe { std::ptr::copy_nonoverlapping(p.as_ptr(), to, p.len()) }; 0 } None => BAD } }
}
extern "sysv64" fn small_set(_user: i32, from: *const u8, size: u64, at: i64) -> i32 {
    let mut m = SMALL.lock().unwrap();
    let Some(m) = &mut *m else { return NOT_FOUND };
    let Some(p) = m.get_mut(at as usize..(at as usize).saturating_add(size as usize)) else { return BAD };
    unsafe { std::ptr::copy_nonoverlapping(from, p.as_mut_ptr(), p.len()) };
    if fs::create_dir_all(root()).and_then(|_| fs::write(small(), &*m)).is_ok() { 0 } else { INTERNAL }
}

pub fn list(out: &mut HashMap<&'static str, u64>) {
    macro_rules! add { ($($n:ident $f:expr,)*) => { $(out.insert(stringify!($n), $f as *const () as u64);)* } }
    add![sceSaveDataInitialize done, sceSaveDataInitialize2 done, sceSaveDataInitialize3 done, sceSaveDataTerminate done, sceSaveDataMount mount, sceSaveDataUmount unmount, sceSaveDataDelete delete, sceSaveDataDirNameSearch search,
        sceSaveDataSetParam set_param, sceSaveDataSaveIcon icon, sceSaveDataSetupSaveDataMemory small_setup, sceSaveDataGetSaveDataMemory small_get, sceSaveDataSetSaveDataMemory small_set,];
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_of_saves() {
        assert!(fits(b"SPRJ0005", b"SPRJ%") && fits(b"SPRJ0005", b"SPRJ000_") && !fits(b"SPRJ0005", b"X%") && !fits(b"a", b""));
        for bad in [c"", c"..", c"a/b", c"a\\b", c"C:x", c".memory", c"a."] { assert!(folder(bad.as_ptr() as *const u8).is_none(), "{bad:?}"); }
        assert!(folder(c"SPRJ0005".as_ptr() as *const u8).unwrap().ends_with("SPRJ0005"));
        assert_eq!((size_of::<Which>(), size_of::<Opened>(), std::mem::offset_of!(Which, blocks), std::mem::offset_of!(Found, infos)), (48, 64, 0x20, 0x20));
    }
}
