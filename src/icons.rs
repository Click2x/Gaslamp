// SPDX-License-Identifier: GPL-3.0-or-later
//! The buttons in the hints of the title's menus, drawn anew. The title's own are 32 points wide and soft on a large screen. `icons=1`: the same
//! ones, sharp; `icons=2`: an Xbox controller's; `icons=3`: keyboard and mouse, as `pad` reads them. They are shown through `finer` in place of the
//! title's, which are known by the sum of their bytes. Nothing here is taken from a picture of the title; the letters are the PC's own font.
use crate::{finer::Fine, launch::*};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Is { Cross, Circle, Square, Triangle, L1, L2, L3, R1, R2, R3, Left, Right, Pad(u8), Options, TouchLeft, TouchRight }
use Is::*;
/// The sums of the title's own.
const THEIRS: [(u64, Is); 20] = [
    (0x04997d50064384d1, Cross), (0xeb88442f7089affd, L1), (0xde78e236575d6df3, L2), (0xd18d66eb535ec551, L3),
    (0x57ae0b718daed625, Left), (0xe9d0e81c908d5899, Pad(2)), (0xc63ee2602c3bc6b7, Pad(12)), (0xc5caa7b06937feab, Pad(1)),
    (0x806365cc69f65049, Pad(3)), (0x6d483568ca8765b5, Pad(15)), (0x7598636225c905b9, Circle), (0x729bb2623cbe5c39, R1),
    (0x68daac4714406be1, R2), (0x7a86651cae05f41d, R3), (0x0af39b01cc1df279, Right), (0xb22213954c623d5d, Square),
    (0x4059f9a5aacb3cbf, Triangle), (0x756cf95b31244165, Options), (0xeb335b2d271bef97, TouchLeft), (0xbe40becfea71fe1f, TouchRight),
];
fn is(sum: u64) -> Option<Is> { THEIRS.iter().find(|t| t.0 == sum).map(|t| t.1) }
/// Which way they are drawn now: 0 for the title's own, and for whatever is no such picture.
pub fn way(sum: u64) -> u64 {
    let l = crate::looks::looks();
    let Some(i) = is(sum).filter(|_| l.icons > 0) else { return 0 };
    // in a menu the mouse chooses, says yes and no; what it does outside is done with the keys there
    let mouse = l.mouse > 0 && !(matches!(i, R1 | L2 | R3 | Right) && crate::dev::in_menu());
    l.icons as u64 | (mouse as u64) << 4 | ((l.triggers && l.icons < 3) as u64) << 5
}
pub fn fine(sum: u64) -> Option<Fine> { let w = way(sum); if w == 0 { return None; } let i = is(sum)?; Some(levels(draw(if w & 32 != 0 { other(i) } else { i }, w as u32 & 15, w & 16 != 0))) }

/// What to press for it when shoulder buttons and triggers have changed places.
fn other(i: Is) -> Is { match i { L1 => L2, L2 => L1, R1 => R2, R2 => R1, i => i } }

/// Points across; the drawing itself counts in thirty-seconds of it, as the title's do.
const WIDE: usize = 128;
type C = [f32; 3];
const DARK: C = [44.0, 44.0, 46.0];
const EDGE: C = [120.0, 120.0, 122.0];
const GOLD: C = [214.0, 180.0, 128.0];
struct Sheet { p: Vec<[f32; 4]> }
impl Sheet {
    /// `far` gives how far a place is outside of the shape.
    fn put(&mut self, c: C, far: impl Fn(f32, f32) -> f32) {
        let k = WIDE as f32 / 32.0;
        for y in 0..WIDE { for x in 0..WIDE {
            let a = (0.5 - far((x as f32 + 0.5) / k, (y as f32 + 0.5) / k) * k).clamp(0.0, 1.0);
            self.lay(x, y, c, a);
        } }
    }
    fn lay(&mut self, x: usize, y: usize, c: C, a: f32) {
        if a <= 0.0 { return; }
        let d = &mut self.p[y * WIDE + x];
        let all = a + d[3] * (1.0 - a);
        for i in 0..3 { d[i] = (c[i] * a + d[i] * d[3] * (1.0 - a)) / all; }
        d[3] = all;
    }
    fn disc(&mut self) { self.put(EDGE, |x, y| ring(x, y, 13.3)); self.put(DARK, |x, y| ring(x, y, 12.5)); }
    fn block(&mut self, b: [f32; 4], r: f32) { self.put(EDGE, |x, y| boxed(x, y, b, r)); self.put(DARK, |x, y| boxed(x, y, [b[0] + 0.8, b[1] + 0.8, b[2] - 1.6, b[3] - 1.6], r - 0.6)); }
    fn line(&mut self, c: C, a: [f32; 2], b: [f32; 2], w: f32) { self.put(c, |x, y| along(x, y, a, b) - w); }
    /// Letters in the middle of a box, as high as asked for but never wider than it.
    fn text(&mut self, t: &str, b: [f32; 4], high: f32, c: C) {
        let k = WIDE as f32 / 32.0;
        let Some((w, h, m)) = letters(t, (high * k * 1.38) as i32) else { return };
        let s = (b[2] * k / w as f32).min(1.0);
        let (ox, oy) = ((b[0] + b[2] / 2.0) * k - w as f32 * s / 2.0, (b[1] + b[3] / 2.0) * k - h as f32 / 2.0);
        for y in 0..h { let to = oy.round() as i32 + y as i32; if !(0..WIDE as i32).contains(&to) { continue; }
            for x in 0..WIDE { let from = (x as f32 + 0.5 - ox) / s - 0.5; if from <= -1.0 || from >= w as f32 { continue; }
                let at = |i: i32| if (0..w as i32).contains(&i) { m[y * w + i as usize] as f32 / 255.0 } else { 0.0 };
                let i = from.floor(); let a = at(i as i32) * (1.0 - (from - i)) + at(i as i32 + 1) * (from - i);
                self.lay(x, to as usize, c, a); } }
    }
}
fn ring(x: f32, y: f32, r: f32) -> f32 { (x - 16.0).hypot(y - 16.0) - r }
fn boxed(x: f32, y: f32, b: [f32; 4], r: f32) -> f32 {
    let (dx, dy) = ((x - b[0] - b[2] / 2.0).abs() - b[2] / 2.0 + r, (y - b[1] - b[3] / 2.0).abs() - b[3] / 2.0 + r);
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r
}
fn along(x: f32, y: f32, a: [f32; 2], b: [f32; 2]) -> f32 {
    let (px, py, bx, by) = (x - a[0], y - a[1], b[0] - a[0], b[1] - a[1]);
    let t = ((px * bx + py * by) / (bx * bx + by * by).max(1e-6)).clamp(0.0, 1.0);
    (px - bx * t).hypot(py - by * t)
}
#[link(name = "gdi32")]
extern "system" { fn DeleteObject(o: u64) -> i32; fn DeleteDC(dc: u64) -> i32; }
/// White letters on black, only as large as they are: width, height, how much of each point is covered.
fn letters(t: &str, high: i32) -> Option<(usize, usize, Vec<u8>)> { unsafe {
    let (w, h) = (high * (t.len() as i32 + 1), high * 2);
    let dc = CreateCompatibleDC(0);
    let mut dots = std::ptr::null_mut();
    let map = CreateDIBSection(dc, &Info { size: 40, w, h: -h, planes: 1, bits: 32, rest: [0; 7] }, 0, &mut dots, 0, 0);
    if map == 0 || dots.is_null() { DeleteObject(map); DeleteDC(dc); return None; }
    let was = SelectObject(dc, map); SetBkMode(dc, 1); SetTextColor(dc, 0xff_ffff);
    let font = CreateFontW(-high, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 4, 0, wide("Segoe UI").as_ptr());
    let before = SelectObject(dc, font);
    DrawTextW(dc, wide(t).as_ptr(), -1, &mut Rect { left: 0, top: 0, right: w, bottom: h }, 0x825);
    GdiFlush();
    let all: Vec<u8> = std::slice::from_raw_parts(dots, (w * h) as usize).iter().map(|v| (v & 255) as u8).collect();
    SelectObject(dc, before); SelectObject(dc, was); DeleteObject(font); DeleteObject(map); DeleteDC(dc);
    let (w, h) = (w as usize, h as usize);
    let on = |x: usize, y: usize| all[y * w + x] > 20;
    let xs: Vec<usize> = (0..w).filter(|x| (0..h).any(|y| on(*x, y))).collect();
    let ys: Vec<usize> = (0..h).filter(|y| (0..w).any(|x| on(x, *y))).collect();
    let (x0, x1, y0, y1) = (*xs.first()?, *xs.last()?, *ys.first()?, *ys.last()?);
    Some((x1 - x0 + 1, y1 - y0 + 1, (y0..=y1).flat_map(|y| all[y * w + x0..=y * w + x1].to_vec()).collect()))
} }

fn draw(i: Is, style: u32, mouse: bool) -> Sheet {
    let mut s = Sheet { p: vec![[0.0; 4]; WIDE * WIDE] };
    const KEY: [f32; 4] = [2.6, 2.6, 26.8, 26.8];
    const SHOULDER: [f32; 4] = [0.6, 6.0, 30.8, 20.4];
    let (inside, face) = ([6.0, 6.0, 20.0, 20.0], |s: &mut Sheet, t: &str, c: C| { s.disc(); s.text(t, [6.0, 6.0, 20.0, 20.0], 14.0, c); });
    let key = |s: &mut Sheet, t: &str| { s.block(KEY, 4.5); s.text(t, [5.4, 6.0, 21.2, 20.0], if t.len() > 1 { 8.5 } else { 14.0 }, GOLD); };
    // its left button, its right one or its wheel is lit
    let rat = |s: &mut Sheet, lit: u32| {
        let b = [7.0, 2.6, 18.0, 26.8];
        s.block(b, 8.8);
        let half = |x: f32, y: f32, right: bool| boxed(x, y, [b[0] + 0.8, b[1] + 0.8, b[2] - 1.6, b[3] - 1.6], 8.2).max(y - 13.5).max(if right { 16.6 - x } else { x - 15.4 });
        if lit < 2 { s.put(GOLD, |x, y| half(x, y, lit == 1)); }
        s.line(EDGE, [8.0, 14.0], [24.0, 14.0], 0.4); s.line(EDGE, [16.0, 4.0], [16.0, 13.5], 0.4);
        s.put(if lit == 2 { GOLD } else { EDGE }, |x, y| boxed(x, y, [14.2, 6.0, 3.6, 6.5], 1.8));
    };
    match (i, style) {
        (Pad(on), 1 | 2) => arms(&mut s, on, false),
        (Pad(on), _) => arms(&mut s, on, true),
        (Cross, 1) => { s.disc(); for (a, b) in [([10.2, 10.2], [21.8, 21.8]), ([21.8, 10.2], [10.2, 21.8])] { s.line([124.0, 162.0, 234.0], a, b, 1.15); } }
        (Circle, 1) => { s.disc(); s.put([236.0, 96.0, 92.0], |x, y| ring(x, y, 7.2).abs() - 1.15); }
        (Square, 1) => { s.disc(); s.put([214.0, 134.0, 200.0], |x, y| boxed(x, y, [9.9, 9.9, 12.2, 12.2], 0.3).abs() - 1.1); }
        (Triangle, 1) => { s.disc(); let t = [[16.0, 7.9], [23.4, 20.6], [8.6, 20.6]]; for k in 0..3 { s.line([92.0, 200.0, 146.0], t[k], t[(k + 1) % 3], 1.1); } }
        (Cross, 2) => face(&mut s, "A", [118.0, 196.0, 84.0]), (Circle, 2) => face(&mut s, "B", [228.0, 84.0, 74.0]),
        (Square, 2) => face(&mut s, "X", [84.0, 152.0, 232.0]), (Triangle, 2) => face(&mut s, "Y", [240.0, 196.0, 72.0]),
        (Cross, _) => { s.block([0.6, 5.0, 30.8, 22.0], 4.0); s.line(GOLD, [22.5, 10.5], [22.5, 17.0], 1.0); s.line(GOLD, [22.5, 17.0], [9.5, 17.0], 1.0); s.line(GOLD, [9.5, 17.0], [13.3, 13.2], 1.0); s.line(GOLD, [9.5, 17.0], [13.3, 20.8], 1.0); }
        (Circle, _) => { s.block([0.6, 6.0, 30.8, 20.4], 4.0); s.text(if mouse { "Space" } else { "Bksp" }, [3.0, 7.0, 26.0, 18.0], 7.0, GOLD); }
        (Square, _) => key(&mut s, "E"), (Triangle, _) => key(&mut s, "Q"),
        (L1 | L2 | R1 | R2, 1 | 2) => { let t = match (i, style) { (L1, 1) => "L1", (L2, 1) => "L2", (R1, 1) => "R1", (R2, 1) => "R2", (L1, _) => "LB", (L2, _) => "LT", (R1, _) => "RB", _ => "RT" }; s.block(SHOULDER, 4.0); s.text(t, [3.0, 7.0, 26.0, 18.0], 12.5, GOLD); }
        (R1, _) if mouse => rat(&mut s, 0), (L2, _) if mouse => rat(&mut s, 1), (R3, _) if mouse => rat(&mut s, 2),
        (L1, _) => key(&mut s, "1"), (L2, _) => key(&mut s, "2"), (R1, _) => key(&mut s, "3"), (R2, _) => key(&mut s, "4"),
        (L3 | R3, 1) => { s.disc(); s.text(if i == L3 { "L3" } else { "R3" }, inside, 11.0, GOLD); }
        (L3 | R3, 2) => { s.disc(); s.text(if i == L3 { "LS" } else { "RS" }, inside, 11.0, GOLD); for x in [9.0, 23.0] { let _ = x; } }
        (L3, _) => key(&mut s, "F"), (R3, _) => key(&mut s, "R"),
        (Left | Right, 1 | 2) => { s.disc(); s.text(if i == Left { "L" } else { "R" }, inside, 14.0, GOLD); }
        (Left, _) => { s.block([0.6, 5.0, 30.8, 22.0], 4.0); s.text("WASD", [3.0, 7.0, 26.0, 18.0], 8.0, GOLD); }
        (Right, _) => if mouse { rat(&mut s, 9) } else { s.block([0.6, 5.0, 30.8, 22.0], 4.0); s.text("IJKL", [3.0, 7.0, 26.0, 18.0], 8.0, GOLD); },
        (Options, 1) => { s.block([9.6, 2.4, 12.8, 27.2], 6.2); }
        (Options, 2) => { s.disc(); for y in [11.4, 16.0, 20.6] { s.line(GOLD, [10.8, y], [21.2, y], 0.9); } }
        (Options, _) => { s.block([0.6, 6.0, 30.8, 20.4], 4.0); s.text("Tab", [3.0, 7.0, 26.0, 18.0], 9.0, GOLD); }
        (TouchLeft | TouchRight, 2) => { s.disc(); s.put(GOLD, |x, y| boxed(x, y, [9.6, 9.6, 8.6, 7.6], 1.0).abs() - 0.7); s.put(DARK, |x, y| boxed(x, y, [13.0, 13.4, 9.6, 8.6], 1.0)); s.put(GOLD, |x, y| boxed(x, y, [13.8, 14.2, 8.6, 7.6], 1.0).abs() - 0.7); if i == TouchRight { s.line(GOLD, [11.5, 25.4], [20.5, 25.4], 0.9); } }
        (TouchLeft | TouchRight, 1) => {
            let (b, right) = ([0.6, 5.6, 30.8, 21.0], i == TouchRight);
            s.block(b, 3.5);
            s.put(GOLD, |x, y| boxed(x, y, [1.4, 6.4, 29.2, 19.4], 2.9).max(if right { 16.6 - x } else { x - 15.4 }));
            let m = if right { 23.6 } else { 8.4 };
            s.put(GOLD, |x, y| ((x - m).abs() * 0.8 + (y - 4.4) * 0.6).max(0.6 - y));
        }
        (TouchLeft, _) => key(&mut s, "T"), (TouchRight, _) => key(&mut s, "Y"),
    }
    s
}
/// The four arrows; bit 0 to 3 says which are lit: up, down, left, right. As keys, or as the cross of a controller.
fn arms(s: &mut Sheet, on: u8, keys: bool) {
    for (k, [dx, dy]) in [[0.0f32, -1.0f32], [0.0, 1.0], [-1.0, 0.0], [1.0, 0.0]].into_iter().enumerate() {
        let lit = on >> k & 1 != 0;
        if keys {
            // up above, the others in a row below, as on a keyboard
            let at = [[11.2, 5.4], [11.2, 16.4], [0.6, 16.4], [21.8, 16.4]][k];
            s.block([at[0], at[1], 9.6, 9.6], 2.0);
            let (x, y) = (at[0] + 4.8, at[1] + 4.8);
            let c = if lit { GOLD } else { [92.0, 92.0, 94.0] };
            for side in [-1.0, 1.0] { s.line(c, [x + dx * 1.6, y + dy * 1.6], [x - dx * 1.2 + dy * 2.6 * side, y - dy * 1.2 + dx * 2.6 * side], 0.7); }
        } else {
            // along the arm, from its outer end to the point near the middle
            let shape = |x: f32, y: f32, less: f32| { let (u, v) = ((x - 16.0) * dx + (y - 16.0) * dy, ((x - 16.0) * dy + (y - 16.0) * dx).abs()); (v - 4.0 + less).max(u - 15.2 + less).max((v - u + 3.4) * 0.707 + less) };
            s.put(if lit { [250.0, 224.0, 180.0] } else { EDGE }, |x, y| shape(x, y, 0.0));
            s.put(if lit { [196.0, 156.0, 96.0] } else { DARK }, |x, y| shape(x, y, 0.8));
        }
    }
}
/// All sizes down to 16 points, each the mean of four points of the one before.
fn levels(s: Sheet) -> Fine {
    let (mut p, mut w, mut n, mut points) = (s.p, WIDE, 0, vec![]);
    loop {
        points.extend(p.iter().flat_map(|c| [c[0], c[1], c[2], c[3] * 255.0].map(|v| v.round().clamp(0.0, 255.0) as u8)));
        n += 1;
        if w == 16 { break; }
        p = (0..w * w / 4).map(|k| { let (x, y) = (k % (w / 2) * 2, k / (w / 2) * 2); let all = [p[y * w + x], p[y * w + x + 1], p[y * w + w + x], p[y * w + w + x + 1]]; let a: f32 = all.iter().map(|c| c[3]).sum();
            let c = |i: usize| if a > 0.0 { all.iter().map(|c| c[i] * c[3]).sum::<f32>() / a } else { 0.0 }; [c(0), c(1), c(2), a / 4.0] }).collect();
        w /= 2;
    }
    Fine { width: WIDE as u32, height: WIDE as u32, levels: n, points }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// All of them on one sheet, target/icons.png, to look at.
    #[test]
    fn all_are_drawn() {
        let all: Vec<Is> = THEIRS.iter().map(|t| t.1).collect();
        let (w, h) = (all.len() * WIDE, 4 * WIDE);
        let mut rows = vec![0u8; (w * 3 + 1) * h];
        for (r, (style, mouse)) in [(1, false), (2, false), (3, false), (3, true)].into_iter().enumerate() { for (k, i) in all.iter().enumerate() {
            let f = levels(draw(*i, style, mouse));
            assert_eq!((f.levels, f.points.len()), (4, 4 * (128 * 128 + 64 * 64 + 32 * 32 + 16 * 16)));
            assert!(f.points[..4 * WIDE * WIDE].chunks(4).filter(|p| p[3] > 200).count() > 1500, "{i:?} {style}");
            for y in 0..WIDE { for x in 0..WIDE { let p = &f.points[4 * (y * WIDE + x)..]; for c in 0..3 { rows[(r * WIDE + y) * (w * 3 + 1) + 1 + 3 * (k * WIDE + x) + c] = ((p[c] as u32 * p[3] as u32 + [60, 70, 90][c] * (255 - p[3] as u32)) / 255) as u8; } } }
        } }
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/target/icons.png"), crate::draw::png(w as u32, h as u32, &rows)).unwrap();
    }
}
