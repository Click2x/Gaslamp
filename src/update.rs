// SPDX-License-Identifier: GPL-3.0-or-later
//! Update in the launcher. The first press looks, the second one installs; without a press nothing is asked of the internet, and nothing
//! about this PC or its user is sent. There are no ready programs to fetch: what is new comes with git from one fixed address and is built
//! here. It only ever goes forward from what is there. A folder with work of its own, on another branch or with another history is left
//! as it is, and so are saves, folder.txt and looks.txt. If the build fails, the source goes back and the old program stays.
use std::{path::{Path, PathBuf}, process::{Command, Stdio}};

pub const SOURCE: &str = "https://github.com/Click2x/Gaslamp.git";
const PAGE: &str = "github.com/Click2x/Gaslamp";
/// What was fetched stands under a name of its own, so no branch of the folder is touched by looking.
const NEW: &str = "refs/gaslamp/new";
/// Stands there from the moment the source goes forward until the program is built: it holds the version before.
const UNFINISHED: &str = "target/update-unfinished";

#[derive(Debug, PartialEq)]
pub enum Look { Newest, /** how many changes, and the first lines of the newest */ New(u32, Vec<String>), /** the last update was cut off before the program was built */ CutOff }

fn quiet(program: &Path, at: &Path) -> Command {
    use std::os::windows::process::CommandExt;
    let mut c = Command::new(program);
    c.current_dir(at).stdin(Stdio::null()).creation_flags(0x0800_0000); // no black window
    c
}
/// Whether it went well, what it said, and its complaint.
fn git(at: &Path, words: &[&str]) -> Result<(bool, String, String), String> {
    let mut c = quiet(Path::new("git"), at);
    // it never asks for a name or a password, starts nothing the folder has set up, and gives up on a line that is dead
    c.env("GIT_TERMINAL_PROMPT", "0").env("LC_ALL", "C").env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_INDEX_FILE");
    c.args(["-c", "credential.helper=", "-c", "core.hooksPath=NUL", "-c", "http.lowSpeedLimit=100", "-c", "http.lowSpeedTime=20", "-c", "gc.auto=0"]).args(words);
    let o = c.output().map_err(|_| format!("Updating needs Git, which is not installed. By hand: {PAGE}"))?;
    let text = |b: &[u8]| String::from_utf8_lossy(b).trim_end().to_string();
    Ok((o.status.success(), text(&o.stdout), text(&o.stderr)))
}
/// One that has to go well.
fn sure(at: &Path, words: &[&str]) -> Result<String, String> {
    let (good, out, bad) = git(at, words)?;
    if good { Ok(out) } else { Err(format!("Git says: {}", bad.lines().next().unwrap_or("nothing"))) }
}
fn is(at: &Path, words: &[&str]) -> Result<bool, String> { git(at, words).map(|r| r.0) }

/// Only a plain copy of the public source may be updated.
fn plain(at: &Path) -> Result<(), String> {
    let (good, inner, _) = git(at, &["rev-parse", "--show-prefix"])?;
    if !good || !inner.is_empty() { return Err(format!("This folder was not fetched with Git, so it cannot update itself. The newest is at {PAGE}")); }
    if git(at, &["symbolic-ref", "--short", "-q", "HEAD"])?.1 != "main" { return Err("Not updated: this folder is not on the branch main.".into()); }
    // the launcher itself writes looks.txt, so that one may differ
    let changed = sure(at, &["status", "--porcelain", "--untracked-files=no", "--", ".", ":(exclude)looks.txt"])?;
    if let Some(l) = changed.lines().next() { return Err(format!("Not updated: this folder has changes of its own ({}).", l.get(3..).unwrap_or(l))); }
    Ok(())
}

/// Asks the source whether there is something new. Fetches it, but changes no file of the folder.
pub fn look(at: &Path, source: &str) -> Result<Look, String> {
    plain(at)?;
    let (good, _, bad) = git(at, &["fetch", "--quiet", "--no-tags", "--no-write-fetch-head", source, &format!("+refs/heads/main:{NEW}")])?;
    if !good {
        let away = ["resolve host", "connect", "timed out", "Timeout", "too slow", "reset", "not appear to be a git"].iter().any(|w| bad.contains(w));
        return Err(if away { format!("{PAGE} does not answer. Is there internet?") } else { format!("Git says: {}", bad.lines().next().unwrap_or("nothing")) });
    }
    if at.join(UNFINISHED).is_file() { return Ok(Look::CutOff); }
    if sure(at, &["rev-parse", "HEAD"])? == sure(at, &["rev-parse", NEW])? { return Ok(Look::Newest); }
    if !is(at, &["merge-base", "--is-ancestor", "HEAD", NEW])? { return Err("Not updated: this folder has versions of its own that the public one does not have.".into()); }
    let range = format!("HEAD..{NEW}");
    let many = sure(at, &["rev-list", "--count", &range])?.parse().unwrap_or(1);
    Ok(Look::New(many, sure(at, &["log", "--format=%s", "-n", "3", &range])?.lines().map(String::from).collect()))
}

/// Goes forward to what `look` found and builds it. `build` says whether the new program is there.
pub fn install(at: &Path, build: impl Fn(&Path) -> Result<(), String>) -> Result<(), String> {
    settings_back(at);
    plain(at)?;
    let mark = at.join(UNFINISHED);
    let now = sure(at, &["rev-parse", "HEAD"])?;
    // cut off last time: back to the version before belongs to that one
    let before = std::fs::read_to_string(&mark).ok().map(|t| t.trim().to_string()).filter(|t| t.len() == now.len()).unwrap_or(now);
    if !is(at, &["merge-base", "--is-ancestor", "HEAD", NEW])? { return Err("Not updated: this folder has versions of its own that the public one does not have.".into()); }
    std::fs::create_dir_all(at.join("target")).and_then(|_| std::fs::write(&mark, &before)).map_err(|e| format!("Not updated: {UNFINISHED} cannot be written: {e}"))?;
    let gone = forward(at, NEW, &["merge", "--ff-only", "--quiet", NEW]);
    if let Err(e) = gone { if sure(at, &["rev-parse", "HEAD"]).is_ok_and(|h| h == before) { let _ = std::fs::remove_file(&mark); } return Err(e); }
    if let Err(e) = build(at) {
        // the source as it was, so that it fits the program that stays, and the next press tries again
        forward(at, &before, &["reset", "--keep", "--quiet", &before]).map_err(|b| format!("{e} And the source could not go back: {b}"))?;
        let _ = std::fs::remove_file(&mark);
        return Err(format!("{e} The version you had stays."));
    }
    std::fs::remove_file(&mark).map_err(|e| format!("Built, but {UNFINISHED} cannot be removed: {e}"))
}
/// Your settings while the source moves; it is there afterwards only when that was cut off.
const KEPT: &str = "target/looks-kept.txt";
/// Puts them back then. The launcher does so first of all.
pub fn settings_back(at: &Path) { let kept = at.join(KEPT); if kept.is_file() && std::fs::copy(&kept, at.join("looks.txt")).is_ok() { let _ = std::fs::remove_file(kept); } }
/// Moves the source to another version. Your looks.txt stays word for word, also when that version brings another one.
fn forward(at: &Path, to: &str, words: &[&str]) -> Result<(), String> {
    let looks = at.join("looks.txt");
    let own = if is(at, &["diff", "--quiet", "HEAD", to, "--", "looks.txt"])? { None } else { std::fs::read(&looks).ok() };
    if let Some(t) = &own {
        std::fs::write(at.join(KEPT), t).map_err(|e| format!("Not updated: looks.txt cannot be kept safe: {e}"))?;
        sure(at, &["checkout", "--quiet", "HEAD", "--", "looks.txt"])?;
    }
    let done = sure(at, words).map(|_| ());
    if let Some(t) = own { std::fs::write(&looks, t).map_err(|e| format!("looks.txt cannot be written back ({e}); it is kept in target\\looks-kept.txt"))?; let _ = std::fs::remove_file(at.join(KEPT)); }
    done
}

/// The real build, as the readme says it. What it says goes to logs/update.txt.
pub fn cargo(at: &Path) -> Result<(), String> {
    let log = std::fs::create_dir_all(at.join("logs")).and_then(|_| std::fs::File::create(at.join("logs/update.txt"))).map_err(|e| format!("logs\\update.txt: {e}."))?;
    let also = log.try_clone().map_err(|e| e.to_string())?;
    let good = quiet(&builder().ok_or("Building needs Rust, which is not installed.")?, at).args(["build", "--release", "--offline"]).env_remove("CARGO_TARGET_DIR").stdout(log).stderr(also).status().is_ok_and(|s| s.success());
    if good && at.join("target/release/bb-port.exe").is_file() { Ok(()) } else { Err("The new version could not be built, see logs\\update.txt.".into()) }
}
/// Where cargo is: on the way Windows looks, or where Rust's own installer puts it.
pub fn builder() -> Option<PathBuf> {
    let home = std::env::var_os("USERPROFILE").map(|h| Path::new(&h).join(".cargo/bin/cargo.exe"));
    [Some(PathBuf::from("cargo")), home].into_iter().flatten().find(|c| quiet(c, Path::new(".")).arg("--version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn say(at: &Path, words: &[&str]) -> String { let mut all = vec!["-c", "user.name=t", "-c", "user.email=t@t", "-c", "init.defaultBranch=main", "-c", "core.autocrlf=false"]; all.extend(words); sure(at, &all).unwrap() }
    fn commit(at: &Path, file: &str, text: &str, what: &str) { std::fs::write(at.join(file), text).unwrap(); say(at, &["add", "-A"]); say(at, &["commit", "-q", "-m", what]); }
    fn read(at: &Path, file: &str) -> String { std::fs::read_to_string(at.join(file)).unwrap() }

    #[test]
    fn it_goes_forward_and_loses_nothing() {
        let all = std::env::temp_dir().join(format!("gaslamp-update-{}", std::process::id()));
        std::fs::create_dir_all(all.join("far")).unwrap();
        let (far, near) = (all.join("far"), all.join("near"));
        let from = far.to_str().unwrap().to_string();
        say(&far, &["init", "-q"]);
        std::fs::write(far.join(".gitignore"), "target/\nplay-saves/\nfolder.txt\n").unwrap();
        std::fs::write(far.join("looks.txt"), "height=1440\n").unwrap();
        commit(&far, "a.txt", "1", "first");
        say(&all, &["clone", "-q", &from, "near"]);
        say(&near, &["config", "core.autocrlf", "false"]);
        std::fs::create_dir_all(near.join("play-saves")).unwrap();
        for (f, t) in [("play-saves/one", "save"), ("folder.txt", "D:/mine"), ("looks.txt", "height=2160\n")] { std::fs::write(near.join(f), t).unwrap(); }
        let kept = || assert_eq!(["play-saves/one", "folder.txt", "looks.txt"].map(|f| read(&near, f)), ["save", "D:/mine", "height=2160\n"]);
        let head = || say(&near, &["rev-parse", "HEAD"]);
        let first = head();

        assert_eq!(look(&near, &from), Ok(Look::Newest));
        // something new, which also brings another looks.txt; looking changes nothing
        std::fs::write(far.join("looks.txt"), "height=1080\n").unwrap();
        commit(&far, "a.txt", "2", "second");
        commit(&far, "b.txt", "x", "third");
        assert_eq!(look(&near, &from), Ok(Look::New(2, vec!["third".into(), "second".into()])));
        assert!(head() == first && read(&near, "a.txt") == "1"); kept();
        // no internet, or no such place
        assert!(look(&near, all.join("nowhere").to_str().unwrap()).unwrap_err().contains("does not answer"));
        // the build fails: all as before, and the next look finds the same
        let e = install(&near, |_| Err("No.".into())).unwrap_err();
        assert!(e.contains("stays") && head() == first && read(&near, "a.txt") == "1", "{e}"); kept();
        assert!(matches!(look(&near, &from), Ok(Look::New(2, _))));
        // cut off in the middle of the build: it is said, and finished with the next press
        let cut = std::panic::catch_unwind(|| install(&near, |_| std::panic::panic_any(())));
        assert!(cut.is_err() && look(&near, &from) == Ok(Look::CutOff)); kept();
        let e = install(&near, |_| Err("No.".into())).unwrap_err();
        assert!(head() == first, "{e}"); kept();
        // cut off while the source moved, with the settings of that version in place of yours
        std::fs::write(near.join(KEPT), "height=2160\n").unwrap(); std::fs::write(near.join("looks.txt"), "height=1440\n").unwrap();
        settings_back(&near); assert!(!near.join(KEPT).exists()); kept();
        // changes of its own, another branch, versions of its own
        std::fs::write(near.join("a.txt"), "mine").unwrap();
        for e in [look(&near, &from).map(|_| ()), install(&near, |_| Ok(()))] { assert!(e.unwrap_err().contains("a.txt")); }
        assert_eq!(read(&near, "a.txt"), "mine");
        say(&near, &["checkout", "-q", "--", "a.txt"]);
        say(&near, &["checkout", "-q", "-b", "other"]);
        assert!(look(&near, &from).unwrap_err().contains("branch"));
        say(&near, &["checkout", "-q", "main"]);
        // now it works
        assert_eq!(install(&near, |_| Ok(())), Ok(()));
        assert!(read(&near, "a.txt") == "2" && read(&near, "b.txt") == "x" && look(&near, &from) == Ok(Look::Newest)); kept();
        std::fs::write(near.join("c.txt"), "own").unwrap();
        say(&near, &["add", "c.txt"]); say(&near, &["commit", "-q", "-m", "own"]);
        let own = head();
        assert!(look(&near, &from).unwrap_err().contains("versions of its own") && install(&near, |_| Ok(())).is_err() && head() == own); kept();
        // a folder that Git does not know
        assert!(look(&all, &from).is_err());
        let _ = std::fs::remove_dir_all(&all);
    }
}
