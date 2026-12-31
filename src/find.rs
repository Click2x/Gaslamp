// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds the owner's own copy of the game on this PC, and says what is wrong with one that will not do. It only reads: nothing is copied,
//! moved or changed, and nothing leaves the PC. What is still encrypted is named as such and left alone.
use std::{collections::VecDeque, path::{Path, PathBuf}, sync::{atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed}, mpsc, Arc}, time::{Duration, Instant}};

/// What the game loads from while it plays.
const NEEDS: [&str; 19] = ["action", "chr", "event", "facegen", "map", "menu", "movie", "msg", "mtd", "obj", "other", "param", "paramdef", "parts", "remo", "script", "sfx", "shader", "sound"];
const DATA: &str = "dvdroot_ps4";
/// Deeper than this nobody keeps a game.
const DEEP: usize = 9;

#[derive(Debug, PartialEq)]
pub enum Verdict { /** it will do; what should be said about it */ Good(String), /** the game, but not usable */ Bad(String), /** something else */ Other }

/// One word of a param.sfo: a table of names, and beside it what each one holds.
fn word(b: &[u8], name: &str) -> Option<String> {
    let u16_ = |a: usize| Some(u16::from_le_bytes(b.get(a..a + 2)?.try_into().ok()?) as usize);
    let u32_ = |a: usize| Some(u32::from_le_bytes(b.get(a..a + 4)?.try_into().ok()?) as usize);
    if b.get(..4)? != b"\0PSF" { return None; }
    let (names, values, count) = (u32_(8)?, u32_(12)?, u32_(16)?);
    let text = |a: usize| { let t = b.get(a..)?; Some(String::from_utf8_lossy(&t[..t.iter().position(|c| *c == 0)?]).into_owned()) };
    (0..count.min(256)).map(|i| 20 + 16 * i).find(|a| u16_(*a).and_then(|n| text(names.checked_add(n)?)).as_deref() == Some(name))
        .and_then(|a| text(values.checked_add(u32_(a + 12)?)?))
}

/// Looks at a folder with an eboot.bin in it.
pub fn judge(at: &Path) -> Verdict {
    let (program, data) = (at.join("eboot.bin"), at.join(DATA));
    let about = std::fs::read(at.join("sce_sys/param.sfo")).unwrap_or_default();
    let title = word(&about, "TITLE").unwrap_or_default();
    // other games of the studio have a folder of that name too, so the title counts where there is one
    if !program.is_file() || !if title.is_empty() { data.is_dir() } else { title.starts_with("Bloodborne") } { return Verdict::Other; }
    let gone: Vec<&str> = NEEDS.iter().copied().filter(|n| std::fs::read_dir(data.join(n)).map_or(true, |mut d| d.next().is_none())).collect();
    if !gone.is_empty() { return Verdict::Bad(format!("This copy is not whole: {DATA} lacks {}{}. Unpack it again.", gone[..gone.len().min(3)].join(", "), if gone.len() > 3 { " and more" } else { "" })); }
    for f in std::iter::once(program).chain(crate::WITH.iter().map(|n| at.join("sce_module").join(n))) {
        if let Err(e) = crate::open(&f) {
            let name = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
            return Verdict::Bad(if !f.is_file() { format!("This copy is not whole: {name} is missing.") } else if e.contains("encrypted") { format!("This copy is still encrypted ({name}). Gaslamp cannot open it.") } else { format!("{name} cannot be read. {e}") });
        }
    }
    Verdict::Good(match word(&about, "APP_VER") {
        Some(v) if v != "01.00" => format!("Found, but it is version {}. Only 1.00 is tested, so it may not run.", v.trim_start_matches('0')),
        Some(_) => String::new(),
        None => "Found, but it does not say its version. Only 1.00 is tested.".into(),
    })
}

/// Folders that hold no game, and those only Windows looks into. A link to a folder is not followed: it may lead round in a circle.
fn skipped(name: &str) -> bool {
    name.starts_with(['$', '.']) || ["windows", "windows.old", "programdata", "system volume information", "recovery", "appdata", "node_modules", "winsxs", "target"].contains(&name.to_lowercase().as_str())
}
/// What sounds like it is looked into first.
fn likely(name: &str) -> bool { let n = name.to_lowercase(); ["blood", "cusa", "ps4", "dump", "game", "bb"].iter().any(|w| n.contains(w)) }

/// All folders below this one that hold an eboot.bin, the near and the likely ones first. `tell` gets each; it says whether to go on.
fn walk(root: &Path, stop: &AtomicBool, seen: &AtomicUsize, mut tell: impl FnMut(PathBuf) -> bool) {
    let mut next: [VecDeque<(PathBuf, usize)>; 2] = [VecDeque::from([(root.to_path_buf(), 0)]), VecDeque::new()];
    while let Some((at, deep)) = next[0].pop_front().or_else(|| next[1].pop_front()) {
        if stop.load(Relaxed) { return; }
        seen.fetch_add(1, Relaxed);
        let Ok(list) = std::fs::read_dir(&at) else { continue };
        let (mut program, mut inner) = (false, vec![]);
        for e in list.flatten() {
            let (Ok(kind), name) = (e.file_type(), e.file_name().to_string_lossy().into_owned()) else { continue };
            if kind.is_dir() && deep < DEEP && !skipped(&name) { inner.push((likely(&name), e.path())); } else if name.eq_ignore_ascii_case("eboot.bin") { program = true; }
        }
        // a game's own folders hold no other game
        if program { if !tell(at) { return; } continue; }
        for (l, p) in inner { next[!l as usize].push_back((p, deep + 1)); }
    }
}

/// The disks of this PC and what is plugged in; not the network, and no CD.
pub fn disks() -> Vec<PathBuf> {
    #[link(name = "kernel32")]
    extern "system" { fn GetLogicalDrives() -> u32; fn GetDriveTypeW(p: *const u16) -> u32; }
    let all = unsafe { GetLogicalDrives() };
    (0..26u8).filter(|k| all >> k & 1 == 1).map(|k| format!("{}:\\", (b'A' + k) as char))
        .filter(|p| matches!(unsafe { GetDriveTypeW(p.encode_utf16().chain([0]).collect::<Vec<_>>().as_ptr()) }, 2 | 3)).map(PathBuf::from).collect()
}

/// The first copy below these folders that will do. If there is none: what was wrong with the last one found, if any was.
/// Each disk has a thread of its own, so a slow or a dying one holds up nothing: when time is up it is left alone.
pub fn search(roots: Vec<PathBuf>, time: Duration, tell: impl Fn(usize)) -> Result<(PathBuf, String), String> {
    let (to, from) = mpsc::channel();
    let (stop, seen, until) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicUsize::new(0)), Instant::now() + time);
    for r in roots {
        let (to, stop, seen) = (to.clone(), stop.clone(), seen.clone());
        std::thread::spawn(move || walk(&r, &stop, &seen, |p| { let v = judge(&p); v == Verdict::Other || to.send((p, v)).is_ok() }));
    }
    drop(to);
    let mut wrong = None;
    let found = loop {
        match from.recv_timeout(Duration::from_millis(250)) {
            Ok((p, Verdict::Good(note))) => break Some((p, note)),
            Ok((p, Verdict::Bad(why))) => wrong = Some(format!("{}: {why}", p.display())),
            Ok(_) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break None,
            Err(_) if Instant::now() > until => break None,
            Err(_) => tell(seen.load(Relaxed)),
        }
    };
    stop.store(true, Relaxed);
    found.ok_or_else(|| wrong.unwrap_or_else(|| "No unpacked copy was found on this PC. If you have one, press Choose and show its folder.".into()))
}

/// A folder somebody pointed at: it, the one it lies in, or one below it.
pub fn near(at: &Path) -> Result<(PathBuf, String), String> {
    for p in at.ancestors().take(3) { match judge(p) { Verdict::Good(n) => return Ok((p.into(), n)), Verdict::Bad(why) => return Err(why), Verdict::Other => {} } }
    if at.parent().is_none() { return Err("That is a whole disk. Press Find it, or choose the folder itself.".into()); }
    search(vec![at.into()], Duration::from_secs(8), |_| {}).map_err(|e| if e.starts_with("No ") { "There is no unpacked copy of the game in that folder.".into() } else { e })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    fn sfo(all: &[(&str, &str)]) -> Vec<u8> {
        let (mut names, mut values, mut table) = (vec![], vec![], vec![]);
        for (n, v) in all {
            table.extend((names.len() as u16).to_le_bytes()); table.extend(0x204u16.to_le_bytes());
            for x in [v.len() as u32 + 1, v.len() as u32 + 1, values.len() as u32] { table.extend(x.to_le_bytes()); }
            names.extend(n.bytes().chain([0])); values.extend(v.bytes().chain([0]));
        }
        let k = 20 + table.len() as u32;
        [b"\0PSF".to_vec(), 0x101u32.to_le_bytes().to_vec(), k.to_le_bytes().to_vec(), (k + names.len() as u32).to_le_bytes().to_vec(), (all.len() as u32).to_le_bytes().to_vec(), table, names, values].concat()
    }
    /// The smallest program our reader takes.
    fn program() -> Vec<u8> { let mut b = vec![0u8; 64]; b[..6].copy_from_slice(b"\x7fELF\x02\x01"); b[18] = 62; b[52] = 64; b[54] = 56; b }
    pub fn copy_at(at: &Path, title: &str, version: &str) {
        for n in NEEDS { std::fs::create_dir_all(at.join(DATA).join(n)).unwrap(); std::fs::write(at.join(DATA).join(n).join("x"), "x").unwrap(); }
        for d in ["sce_sys", "sce_module"] { std::fs::create_dir_all(at.join(d)).unwrap(); }
        std::fs::write(at.join("sce_sys/param.sfo"), sfo(&[("APP_VER", version), ("TITLE", title)])).unwrap();
        std::fs::write(at.join("eboot.bin"), program()).unwrap();
        for n in crate::WITH { std::fs::write(at.join("sce_module").join(n), program()).unwrap(); }
    }
    #[test]
    fn the_right_copy_is_found_and_a_wrong_one_named() {
        let root = std::env::temp_dir().join(format!("gaslamp-find-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let go = || search(vec![root.clone()], Duration::from_secs(20), |_| {});
        let bad = |w: &str| { let e = go().unwrap_err(); assert!(e.contains(w), "{e}"); };
        std::fs::create_dir_all(&root).unwrap();
        bad("No unpacked copy");
        copy_at(&root.join("games/Other"), "Another Game", "01.00");
        bad("No unpacked copy");
        let mine = root.join("things/old disk/CUSA00000");
        copy_at(&mine, "Bloodborne\u{2122}", "01.00");
        let good = judge(&mine);
        assert!(matches!(&good, Verdict::Good(n) if n.is_empty()), "{good:?}");
        assert_eq!(go(), Ok((mine.clone(), String::new())));
        // whichever folder of it somebody points at
        for p in [mine.clone(), mine.join(DATA), mine.join(DATA).join("map"), root.join("things")] { assert_eq!(near(&p).map(|f| f.0), Ok(mine.clone()), "{}", p.display()); }
        assert!(near(&root.join("games")).is_err());
        std::fs::write(mine.join("sce_sys/param.sfo"), sfo(&[("APP_VER", "01.09"), ("TITLE", "Bloodborne")])).unwrap();
        assert!(go().unwrap().1.contains("version 1.09"));
        // still encrypted: a signed file whose first part says so
        let mut b = vec![0u8; 0x60]; b[..4].copy_from_slice(&[0x4f, 0x15, 0x3d, 0x1d]); b[0x18] = 1; b[0x20] = 2;
        std::fs::write(mine.join("eboot.bin"), b).unwrap();
        bad("still encrypted");
        std::fs::write(mine.join("eboot.bin"), "nothing").unwrap();
        bad("cannot be read");
        std::fs::write(mine.join("eboot.bin"), program()).unwrap();
        std::fs::remove_file(mine.join("sce_module/libc.prx")).unwrap();
        bad("libc.prx is missing");
        std::fs::remove_file(mine.join(DATA).join("map/x")).unwrap();
        bad("lacks map");
        assert!(["$Recycle.Bin", "Windows", ".git"].iter().all(|n| skipped(n)) && !skipped("Games") && likely("CUSA00207") && word(b"\0PSF\xff\xff", "TITLE").is_none());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
