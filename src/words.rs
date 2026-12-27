// SPDX-License-Identifier: GPL-3.0-or-later
//! What the studio's test tools write on the screen. They did it with a font of their own that is not in the game folder; without it
//! they fall. So `dev` takes the lines from them before they are drawn, and here they go over the picture, in a font of the PC.
use std::sync::{atomic::{AtomicU64, Ordering::Relaxed}, Mutex};
use crate::{launch::GdiFlush, meter::Board};

const SIZE: (usize, usize) = (900, 1000);
const LINE: usize = 19;
const LARGEST: f32 = 1.5;
const HALF: u64 = (SIZE.0 as f32 * LARGEST) as u64 * (SIZE.1 as f32 * LARGEST) as u64 * 4;
pub const MOST: u64 = 2 * HALF;

struct Said { x: f32, y: f32, t: String }
/// The picture they belong to, what has come for it, and the last whole one.
static NOW: Mutex<(u64, Vec<Said>, Vec<String>)> = Mutex::new((0, vec![], vec![]));
/// How often the whole one changed.
static SEEN: AtomicU64 = AtomicU64::new(0);
/// Their Japanese words, in English; and two misspellings of theirs.
const ENGLISH: [(&str, &str); 24] = [
    (" <モデルビューア>", ""), (" <キャラリスト>", ": CHARACTERS"), (" <オブジェリスト>", ": THINGS"), (" <パーツリスト(武器)>", ": WEAPONS"), (" <パーツリスト(防具)>", ": CLOTHES"),
    (" <天球リスト>", ""), (" <テキストリストリスト>", ""), (" <読み込みテスト>", ""), ("天球を無効化", "no sky"), ("開発名不明", "no name"),
    ("アニメID", "movement "), ("アニメ数", "movements "), ("(完全使いまわし>元", "(all borrowed from "), ("(HKXのみ使いまわし>元", "(bones borrowed from "), ("(TAEデータのみ>HKXデータがありません)", "(only times, no bones)"),
    ("リソースなし", "nothing to load"), ("VIERER", "VIEWER"), ("OpenSlectModelMenu", "OpenSelectModelMenu"), ("グリッド半径", "grid "), ("○", "circle"), ("△", "triangle"), ("×", "cross"), ("□", "square"), ("\u{3000}", " "),
];
fn english(mut t: String) -> String { for (a, b) in ENGLISH { if t.contains(a) { t = t.replace(a, b); } } t }
/// One piece of text of the picture being made.
pub fn say(x: f32, y: f32, t: String) {
    let t = english(t);
    let n = crate::video::shown();
    let mut l = NOW.lock().unwrap();
    if l.0 != n { l.0 = n; let l = &mut *l; let new = lines(std::mem::take(&mut l.1)); if new != l.2 { l.2 = new; SEEN.fetch_add(1, Relaxed); } }
    if l.1.len() < 400 && !t.trim().is_empty() { l.1.push(Said { x, y, t }); }
}
/// Pieces of the same height make one line, from left to right.
fn lines(mut l: Vec<Said>) -> Vec<String> {
    l.sort_by(|a, b| (a.y, a.x).partial_cmp(&(b.y, b.x)).unwrap_or(std::cmp::Ordering::Equal));
    let mut out: Vec<(f32, String)> = vec![];
    for s in l { for (k, t) in s.t.lines().enumerate() { match out.last_mut() { Some(o) if k == 0 && (o.0 - s.y).abs() < 4.0 => { o.1.push_str("   "); o.1.push_str(t); } _ => out.push((s.y, t.into())) } } }
    out.into_iter().map(|o| o.1).collect()
}
static BOARD: Mutex<(Option<Board>, u64, u64)> = Mutex::new((None, 0, 0));
/// As `meter::panel`: where it begins in `to`, its width and height, how long a row is. For the upper left corner.
pub fn panel(window: (u32, u32), to: *mut u8) -> Option<(u64, [u32; 3])> {
    let seen = SEEN.load(Relaxed);
    if seen == 0 { return None; }
    let l = { let n = NOW.lock().unwrap(); if crate::video::shown().saturating_sub(n.0) > 30 { return None; } n.2.clone() };
    if l.is_empty() { return None; }
    let s = (window.1 as f32 / 1080.0).clamp(0.75, LARGEST);
    let mut held = BOARD.lock().unwrap();
    if held.0.as_ref().is_none_or(|b| b.s != s) { *held = (Board::new(s, SIZE), 0, 0); }
    let (board, was, half) = &mut *held;
    let b = board.as_mut()?;
    let few = &l[..l.len().min((SIZE.1 - 12) / LINE)];
    // a letter is about half as wide as high, a Japanese one twice that
    let wide = few.iter().map(|t| t.chars().map(|c| if c as u32 > 0x2e80 { 15 } else { 8 }).sum::<usize>()).max().unwrap_or(0);
    let (w, h) = (((wide + 28).min(SIZE.0) as f32 * s) as usize, ((few.len() * LINE + 12) as f32 * s) as usize);
    if w + 40 > window.0 as usize || h + 40 > window.1 as usize { return None; }
    if *was != seen {
        (*was, *half) = (seen, *half ^ 1);
        b.clear();
        for (k, t) in few.iter().enumerate() { b.text(t, 1, 12.0, (6 + k * LINE) as f32, 0xece2ce); }
        unsafe { GdiFlush(); std::ptr::copy_nonoverlapping(b.dots as *const u8, to.add((*half * HALF) as usize), b.w * h * 4); }
    }
    Some((*half * HALF, [w as u32, h as u32, b.w as u32]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pieces_make_lines() {
        let s = |x, y, t: &str| Said { x, y, t: t.into() };
        assert_eq!(lines(vec![s(50.0, 20.0, "two"), s(0.0, 40.0, "three\nfour"), s(0.0, 21.0, "one"), s(0.0, 60.0, "five")]), ["two   one", "three", "four", "five"]);
        assert_eq!(english("001: c1001  < 開発名不明(c1001) >".into()), "001: c1001  < no name(c1001) >");
        assert_eq!(MOST, 2 * 1350 * 1500 * 4);
    }
}
