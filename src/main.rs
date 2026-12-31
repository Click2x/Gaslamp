// SPDX-License-Identifier: GPL-3.0-or-later
//! `check` loads the title's program and shows what it needs; nothing of it is run. `run` runs it to the first gap, for a minute at most; `play`
//! opens a window and has no limit. Without a word: the launcher.
mod ahead; mod early; mod kept; mod finer; mod fog;
mod ajm;
mod at9; mod at9_tables;
mod arena;
mod audio;
mod between;
mod dev; mod draw;
mod english; mod events;
mod files; mod film;
mod gnm;
mod gcn;
mod find; mod bring;
mod gfx;
mod gpu;
mod hud; mod icons;
mod image;
mod launch;
mod update;
mod link;
mod looks;
mod memory; mod meter; mod mouse; mod studio; mod words; mod mirror;
mod names;
mod ops;
mod ours;
mod pad;
mod run;
mod saves;
mod scout;
mod crew;
mod screen;
mod shade;
mod sony;
mod spirv;
mod stretch;
mod pen;
mod rays;
mod upscale;
mod services;
mod thread;
mod threads;
mod tile; mod typed;
mod video;
mod vk;
mod watch;
#[cfg(test)]
mod tests;

use image::{Image, Res};
use std::{collections::BTreeMap, path::Path};

const BASE: u64 = 0x8_0000_0000;
/// Modules that came with the title and that it uses as they are.
const WITH: [&str; 2] = ["libc.prx", "libSceFios2.prx"];

fn open(p: &Path) -> Res<Image> {
    let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    Image::read(std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?).map_err(|e| format!("{name}: {e}"))
}

fn load(folder: &Path) -> Res<(link::Linked, u32)> {
    let mut programs = vec![("eboot.bin".to_string(), open(&folder.join("eboot.bin"))?)];
    for n in WITH { programs.push((n.into(), open(&folder.join("sce_module").join(n))?)); }
    let slot = thread::slot()?;
    let ours = ours::all().into_iter().map(|(n, at)| (names::hash(n), at)).collect();
    Ok((link::link(programs, BASE, slot, run::end(), &ours)?, slot))
}

fn check(folder: &Path) -> Res<()> {
    let (l, _) = load(folder)?;
    for m in &l.modules {
        println!("{:<16} at {:#x}, {:>4} MB, {} symbols, {} relocations, thread data {} bytes", m.name, m.block.base, m.block.size >> 20,
            m.image.symbols.len(), m.image.relocs.len(), m.image.first(image::TLS).map_or(0, |s| s.size));
    }
    println!("entry at {:#x}", l.modules[0].block.base + l.modules[0].image.entry);
    println!("relocations by kind: {:?}; {} of them lead from one module to another", l.done, l.between);
    println!("places that read the thread pointer, changed for Windows: {}", l.changed);
    let known = names::known();
    println!("names known for {} of the missing functions", l.missing.iter().filter(|n| known.contains_key(&n.hash)).count());
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for n in &l.missing { *by.entry(&n.library).or_insert(0) += 1; }
    let mut by: Vec<_> = by.into_iter().collect();
    by.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!("still to be written: {} functions from {} libraries (stubs at {:#x})", l.missing.len(), by.len(), l.stubs.base);
    if !l.no_data.0.is_empty() { println!("data that is missing: {}", l.no_data.0.iter().map(|n| format!("{} ({}, {})", known.get(&n.hash).unwrap_or(&"?"), n.library, n.hash)).collect::<Vec<_>>().join(", ")); }
    println!("  {}", by.iter().map(|(n, c)| format!("{n} {c}")).collect::<Vec<_>>().join(", "));
    println!("PASS  loaded and connected; nothing was run");
    Ok(())
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let r = match a.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["check", folder] => check(Path::new(folder)),
        ["run", folder, ref seconds @ ..] if seconds.len() < 2 => {
            let seconds = seconds.first().map_or(Some(20), |s| s.parse().ok().filter(|n| (1..=60).contains(n)));
            seconds.ok_or("the seconds: 1 to 60".into()).and_then(|n| load(Path::new(folder)).and_then(|(l, slot)| run::go(l, slot, Path::new(folder), Some(n), false)))
        }
        ["play", ref folder @ ..] if folder.len() < 2 => {
            // BB_LIMIT=55: ends by itself after that many seconds, for tests of `play`
            let limit = std::env::var("BB_LIMIT").ok().and_then(|v| v.parse().ok());
            // without a folder: the one named in folder.txt
            let folder = match folder.first() { Some(f) => Ok(f.to_string()), None => std::fs::read_to_string("folder.txt").map(|s| s.trim_start_matches('\u{feff}').trim().to_string()).map_err(|e| format!("folder.txt: {e}")) };
            folder.and_then(|f| load(Path::new(&f)).and_then(|(l, slot)| run::go(l, slot, Path::new(&f), limit, true)))
        }
        ["gaps", folder] => load(Path::new(folder)).map(|(l, _)| {
            let known = names::known();
            for m in &l.modules {
                println!("{}", m.name);
                for s in m.image.symbols.iter().filter(|s| !s.here) {
                    if let Some(n) = s.name.as_ref().filter(|n| l.missing.contains(n)) { println!("  {:<20} {} {}", n.library, n.hash, known.get(&n.hash).unwrap_or(&"?")); }
                }
            }
        }),
        ["shaders", folder] => shade::offline(folder),
        ["film", from, ref more @ ..] => film::file(from, more),
        ["at9", settings, from, to] => at9::file(settings, from, to),
        // the search of the launcher, on all disks or below the folders named
        ["find", ref below @ ..] => find::search(if below.is_empty() { find::disks() } else { below.iter().map(Into::into).collect() }, std::time::Duration::from_secs(180), |_| {}).map(|(p, note)| println!("PASS  {} {note}", p.display())),
        ["copy", from, to] => bring::copy(Path::new(from), Path::new(to), &Default::default()).map(|p| println!("PASS  {}", p.display())),
        [] | ["launch"] => launch::go_on(None),
        ["launch", picture] => launch::go_on(Some(picture)),
        _ => Err("usage: bb-port (the launcher) or bb-port check | gaps | run | play <folder with eboot.bin>; find [folders]; copy <folder> <new folder>; shaders <folder with kept programs>; at9 <settings> <in> <out>; film <file> [stream out]".into()),
    };
    if let Err(e) = r { eprintln!("STOP  {e}"); std::process::exit(1); }
}
