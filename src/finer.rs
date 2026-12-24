// SPDX-License-Identifier: GPL-3.0-or-later
//! An experiment, off unless asked for: finer pictures in place of the title's own, from a folder of the player's.
//! `BB_TEXTURES_OUT=folder` keeps the title's pressed pictures there, each under the sum of its bytes; `tools/finer.py` makes finer ones of
//! them; `BB_TEXTURES=folder` shows those. All of it stays on the player's computer: they are the title's pictures still.
use std::{collections::HashMap, path::PathBuf, sync::OnceLock};

fn folder(name: &str) -> Option<PathBuf> { std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from) }
pub fn out() -> Option<&'static PathBuf> { static F: OnceLock<Option<PathBuf>> = OnceLock::new(); F.get_or_init(|| { let f = folder("BB_TEXTURES_OUT")?; std::fs::create_dir_all(&f).ok()?; Some(f) }).as_ref() }
/// The finer pictures there are, by the sum of the title's.
fn list() -> &'static HashMap<u64, PathBuf> {
    static L: OnceLock<HashMap<u64, PathBuf>> = OnceLock::new();
    L.get_or_init(|| {
        let mut m = HashMap::new();
        for e in folder("BB_TEXTURES").and_then(|f| std::fs::read_dir(f).ok()).into_iter().flatten().flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "fine") { if let Some(k) = p.file_stem().and_then(|s| u64::from_str_radix(s.to_str()?, 16).ok()) { m.insert(k, p); } }
        }
        if folder("BB_TEXTURES").is_some() { println!("GPU   finer pictures: {}", m.len()); }
        m
    })
}
pub fn known(sum: u64) -> bool { list().contains_key(&sum) }

/// Four bytes for each point, all levels one behind the other.
#[derive(Debug, PartialEq)]
pub struct Fine { pub width: u32, pub height: u32, pub levels: u32, pub points: Vec<u8> }
pub fn read(sum: u64) -> Option<Fine> { parse(std::fs::read(list().get(&sum)?).ok()?) }
fn parse(mut b: Vec<u8>) -> Option<Fine> {
    let n = |k: usize| Some(u32::from_le_bytes(b.get(4 * k..4 * k + 4)?.try_into().ok()?));
    let (width, height, levels) = (n(0)?, n(1)?, n(2)?);
    if width == 0 || height == 0 || width > 8192 || height > 8192 || levels == 0 || levels > width.max(height).ilog2() + 1 { return None; }
    if b.len() - 12 != (0..levels).map(|l| size(width, height, l)).sum::<usize>() { return None; }
    b.drain(..12);
    Some(Fine { width, height, levels, points: b })
}
pub fn size(width: u32, height: u32, level: u32) -> usize { (width >> level).max(1) as usize * (height >> level).max(1) as usize * 4 }

#[test]
fn a_finer_picture_is_whole_or_not_taken() {
    let file = |w: u32, h: u32, l: u32, n: usize| [w.to_le_bytes().to_vec(), h.to_le_bytes().to_vec(), l.to_le_bytes().to_vec(), vec![7; n]].concat();
    assert_eq!(parse(file(4, 2, 3, 32 + 8 + 4)).map(|f| (f.width, f.height, f.levels, f.points.len())), Some((4, 2, 3, 44)));
    assert_eq!((parse(file(4, 2, 3, 43)), parse(file(4, 2, 4, 48)), parse(file(0, 2, 1, 0)), parse(vec![1; 5])), (None, None, None, None));
}
