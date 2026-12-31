// SPDX-License-Identifier: GPL-3.0-or-later
//! Copies the owner's own copy of the game into a folder of Gaslamp's, if they want that, so that theirs can be put away. Theirs is only
//! read. What is not finished lies in a folder ending in .part, and goes on from there the next time; only a copy that was read back and
//! compared gets its real name.
use std::{collections::HashMap, fs, io::{Read, Write}, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, AtomicU64, Ordering::Relaxed}, mpsc, Arc}, time::Duration};

/// What stays free on the disk beside the copy.
const SPARE: u64 = 2 << 30;
const PIECE: usize = 4 << 20;

/// How far it is: bytes copied, then bytes read back. Stopped from outside.
#[derive(Default)]
pub struct Progress { pub all: AtomicU64, pub copied: AtomicU64, pub checked: AtomicU64, pub stop: AtomicBool }

#[derive(Clone, Debug, PartialEq)]
pub struct Place { pub at: PathBuf, pub free: u64 }
impl Place { pub fn fits(&self, size: u64) -> bool { self.free >= size.saturating_add(SPARE) } }

/// Every file below a folder, as a way from there, with its size.
pub fn files(at: &Path) -> Result<Vec<(PathBuf, u64)>, String> {
    let (mut found, mut next) = (vec![], vec![PathBuf::new()]);
    while let Some(d) = next.pop() {
        for e in fs::read_dir(at.join(&d)).map_err(|e| format!("{}: {e}", at.join(&d).display()))? {
            let e = e.map_err(|e| e.to_string())?;
            let (kind, way) = (e.file_type().map_err(|e| e.to_string())?, d.join(e.file_name()));
            if kind.is_dir() { next.push(way); } else if kind.is_file() { found.push((way, e.metadata().map_err(|e| e.to_string())?.len())); }
        }
    }
    found.sort();
    Ok(found)
}

pub fn free(at: &Path) -> Option<u64> {
    #[link(name = "kernel32")]
    extern "system" { fn GetDiskFreeSpaceExW(p: *const u16, mine: *mut u64, all: *mut u64, free: *mut u64) -> i32; }
    let there = at.ancestors().find(|p| p.is_dir())?;
    let (mut mine, mut all, mut free) = (0, 0, 0);
    (unsafe { GetDiskFreeSpaceExW(crate::launch::wide(&there.to_string_lossy()).as_ptr(), &mut mine, &mut all, &mut free) } != 0).then_some(mine)
}

/// A folder of ours for each disk built in. Program Files itself belongs to the administrator; Windows has a place for each user beside it.
pub fn places() -> Vec<Place> {
    let own = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let (to, from) = mpsc::channel();
    let mut n = 0;
    for (k, d) in crate::find::disks().into_iter().enumerate() {
        let at = match &own { Some(o) if o.starts_with(&d) => o.join("Programs/Gaslamp/game".replace('/', "\\")), _ => d.join("Gaslamp\\game") };
        let to = to.clone(); n += 1;
        std::thread::spawn(move || { let _ = to.send((k, free(&at).map(|free| Place { at, free }))); });
    }
    // a disk that does not answer is not one to copy to
    let mut all: Vec<_> = (0..n).map_while(|_| from.recv_timeout(Duration::from_secs(3)).ok()).filter_map(|(k, p)| Some((k, p?))).collect();
    all.sort_by_key(|p| p.0);
    all.into_iter().map(|p| p.1).collect()
}

fn mix(h: u64, b: &[u8]) -> u64 { b.chunks(8).fold(h, |h, c| { let mut w = [0; 8]; w[..c.len()].copy_from_slice(c); (h ^ u64::from_le_bytes(w)).wrapping_mul(0x9e37_79b1_85eb_ca87).rotate_left(29) }) }
/// Reads a file to its end, giving each piece on; its sum.
fn read(at: &Path, p: &Progress, mut each: impl FnMut(&[u8]) -> Result<(), String>) -> Result<u64, String> {
    let bad = |e: std::io::Error| format!("{}: {e}", at.display());
    let (mut f, mut b, mut h) = (fs::File::open(at).map_err(bad)?, vec![0u8; PIECE], 1);
    loop {
        if p.stop.load(Relaxed) { return Err("Stopped. The next time it goes on from here.".into()); }
        let mut n = 0; // whole pieces, so that the sum does not depend on how the disk gives them
        while n < PIECE { match f.read(&mut b[n..]).map_err(bad)? { 0 => break, k => n += k } }
        if n == 0 { return Ok(h); }
        h = mix(h, &b[..n]);
        each(&b[..n])?;
    }
}

/// Copies the game from one folder to the other, reads it back, and says where it is now.
pub fn copy(from: &Path, to: &Path, p: &Arc<Progress>) -> Result<PathBuf, String> {
    let whole = |at: &Path| matches!(crate::find::judge(at), crate::find::Verdict::Good(_));
    if to.starts_with(from) || from.starts_with(to) { return Err("The copy cannot lie inside the game's own folder.".into()); }
    if to.exists() { return if whole(to) { Ok(to.into()) } else { Err(format!("{} is there already and is not a whole copy. Move it away first.", to.display())) }; }
    let list = files(from)?;
    let size: u64 = list.iter().map(|f| f.1).sum();
    p.all.store(size, Relaxed);
    let part = to.with_extension("part");
    fs::create_dir_all(&part).map_err(|e| format!("{}: {e}", part.display()))?;
    let there = |way: &Path, n: u64| fs::metadata(part.join(way)).is_ok_and(|m| m.is_file() && m.len() == n);
    let left: u64 = list.iter().filter(|(w, n)| !there(w, *n)).map(|f| f.1).sum();
    if free(&part).is_some_and(|f| f < left.saturating_add(SPARE)) { return Err(format!("There is not enough room on that disk: it needs {} GB.", (left + SPARE).div_ceil(1 << 30))); }
    let mut sums = HashMap::new();
    for (way, n) in &list {
        if !there(way, *n) {
            let to = part.join(way);
            let bad = |e: std::io::Error| format!("{}: {e}", to.display());
            if let Some(d) = to.parent() { fs::create_dir_all(d).map_err(bad)?; }
            let mut f = fs::File::create(&to).map_err(bad)?;
            sums.insert(way, read(&from.join(way), p, |b| { p.copied.fetch_add(b.len() as u64, Relaxed); f.write_all(b).map_err(bad) })?);
            f.sync_data().map_err(bad)?;
        } else { p.copied.fetch_add(*n, Relaxed); }
    }
    for (way, n) in &list {
        // one that was there from the last time is compared with the one it came from
        let was = match sums.get(way) { Some(s) => *s, None => read(&from.join(way), p, |_| Ok(()))? };
        if !there(way, *n) || read(&part.join(way), p, |b| { p.checked.fetch_add(b.len() as u64, Relaxed); Ok(()) })? != was {
            let _ = fs::remove_file(part.join(way));
            return Err(format!("{} did not arrive as it was. Press Copy again; if it stays so, the disk may be failing.", way.display()));
        }
    }
    if !whole(&part) { return Err("The copy is not whole.".into()); }
    fs::rename(&part, to).map_err(|e| format!("{}: {e}", to.display()))?;
    Ok(to.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_copy_is_whole_or_has_no_name() {
        let root = std::env::temp_dir().join(format!("gaslamp-bring-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (from, to) = (root.join("mine"), root.join("disk/Gaslamp/game"));
        crate::find::tests::copy_at(&from, "Bloodborne", "01.00");
        let big: Vec<u8> = (0..PIECE + 12345).map(|k| (k * k >> 7) as u8).collect();
        fs::write(from.join("dvdroot_ps4/map/big"), &big).unwrap();
        let before = files(&from).unwrap();
        // stopped at once: nothing with the real name
        let p = Arc::new(Progress::default()); p.stop.store(true, Relaxed);
        assert!(copy(&from, &to, &p).unwrap_err().starts_with("Stopped") && !to.exists());
        // left behind by a run that was cut off: a file of the right size with something else in it
        let part = to.with_extension("part");
        fs::create_dir_all(part.join("dvdroot_ps4/map")).unwrap();
        fs::write(part.join("dvdroot_ps4/map/big"), vec![7; big.len()]).unwrap();
        assert!(copy(&from, &to, &Arc::default()).unwrap_err().contains("did not arrive") && !to.exists());
        let p = Arc::new(Progress::default());
        assert_eq!(copy(&from, &to, &p), Ok(to.clone()));
        let all = before.iter().map(|f| f.1).sum::<u64>();
        assert_eq!([&p.all, &p.copied, &p.checked].map(|v| v.load(Relaxed)), [all; 3]);
        assert!(!part.exists() && files(&from).unwrap() == before && files(&to).unwrap() == before && fs::read(to.join("dvdroot_ps4/map/big")).unwrap() == big);
        assert_eq!(copy(&from, &to, &Arc::default()), Ok(to.clone()), "there already");
        assert!(copy(&from, &from.join("sce_sys/x"), &Arc::default()).is_err());
        fs::remove_file(to.join("eboot.bin")).unwrap();
        assert!(copy(&from, &to, &Arc::default()).unwrap_err().contains("not a whole copy"));
        assert!(!Place { at: to, free: SPARE + 9 }.fits(10) && Place { at: from, free: SPARE + 10 }.fits(10));
        fs::remove_dir_all(&root).unwrap();
    }
}
