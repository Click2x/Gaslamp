// SPDX-License-Identifier: GPL-3.0-or-later
//! Our own upscaling over time. For each picture the camera is moved by a part of a point; this program puts the last pictures
//! together into one with more points, just before the title draws its menus over it. Where something was one picture ago follows
//! from the depth and from numbers the title makes for its own blur in motion. What cannot be found there is taken from the
//! newest picture alone. After published papers: Karis 2014 (gathering over time), Salvi 2016 (limits from mean and spread).
use crate::pen::{Pen, V};

/// The title's program that works out where each point was one picture ago (first bytes to last, FNV-1a over its words).
pub const MOVES: u64 = 0xe67aca729bc58c12;
/// Where its numbers begin among the words it loads, and how many we take.
pub const FROM: usize = 16;
pub const MANY: usize = 32;

/// The numbers the program is given, in this order.
#[repr(C)]
pub struct Given { pub color: u32, pub depth: u32, pub moved: u32, pub before: u32, pub keep: u32, pub out: u32, pub sampler: u32, pub fresh: f32, pub shift: [f32; 2], pub from: [f32; 2], pub to: [f32; 2], pub title: [f32; MANY] }

/// How the camera is moved for picture `n`, in points: Halton's row, evenly spread over one point.
pub fn shift(n: u32) -> [f32; 2] {
    let row = |mut k: u32, base: u32| { let (mut f, mut x) = (1.0, 0.0); while k > 0 { f /= base as f32; x += f * (k % base) as f32; k /= base; } x - 0.5 };
    [row(n % 32 + 1, 2), row(n % 32 + 1, 3)]
}

/// Brightness and two colour differences; mixing and limiting works better there.
fn split<'a>(p: &'a Pen, c: V<'a>) -> V<'a> { let (r, g, b) = (c.at(0), c.at(1), c.at(2)); p.all(&[r * 0.25 + g * 0.5 + b * 0.25, (r - b) * 0.5, g * 0.5 - (r + b) * 0.25]) }
fn join<'a>(p: &'a Pen, c: V<'a>) -> V<'a> { let (y, o, g) = (c.at(0), c.at(1), c.at(2)); p.all(&[y + o - g, y + g, y - o - g]) }

pub fn program() -> Vec<u32> {
    let pen = Pen::new(false);
    { let p = &pen;
    let (color, depth, moved, before, keep, out, linear, fresh) = (p.given(0), p.given(1), p.given(2), p.given(3), p.given(4), p.given(5), p.given(6), p.given(7));
    let (shift, from, to) = (p.given_many(8, 2), p.given_many(10, 2), p.given_many(12, 2));
    let title = |k: u32| p.given(14 + k);
    let me = p.spot();
    let place = (me.to_num() + 0.5) / to;                    // of this point, from 0 to 1
    let ratio = to.at(0) / from.at(0);
    // the points of the new picture around it. A point's middle shows what lies `shift` before it
    let here = place * from;
    let mid = (here + shift).floor();
    let last = (from - 1.0).to_whole();
    let zero = p.whole(0);
    let (mut sum, mut weight, mut mean, mut square, mut low, mut high, mut near) = (None::<V>, None::<V>, None::<V>, None::<V>, None::<V>, None::<V>, None::<V>);

    fn put<'a>(s: &mut Option<V<'a>>, v: V<'a>, f: impl Fn(V<'a>, V<'a>) -> V<'a>) { *s = Some(match *s { Some(s) => f(s, v), None => v }); }

    for y in -1..=1 { for x in -1..=1 {
        let at = mid + p.two(x as f32, y as f32);
        let way = (at + 0.5 - shift - here) * ratio;
        let at = at.to_whole().max(p.all(&[zero, zero])).min(last);
        let c = split(p, p.fetch(color, at));
        let w = (way.dot(way) * -2.29).exp();
        put(&mut sum, c * w, |a, b| a + b); put(&mut weight, w, |a, b| a + b);
        put(&mut mean, c, |a, b| a + b); put(&mut square, c * c, |a, b| a + b);
        put(&mut low, c, |a, b| a.min(b)); put(&mut high, c, |a, b| a.max(b));
        put(&mut near, p.fetch(depth, at).at(0), |a, b| a.min(b));
    } }
    let (sum, weight, mean, square, low, high, near) = (sum.unwrap(), weight.unwrap(), mean.unwrap() / 9.0, square.unwrap() / 9.0, low.unwrap(), high.unwrap(), near.unwrap());
    let now = sum / weight.max(p.num(1e-5));

    // where it was one picture ago, the way the title works it out, but not rounded
    let (x, y) = (place.at(0) * 2.0 - 1.0, p.num(1.0) - place.at(1) * 2.0);
    let d = (title(2) * (title(0) * near + title(1)) + title(3)).clamp(p.num(0.0), p.num(1.0));
    let far = -title(5) / (d * title(6) - title(4));
    let there = p.all(&[x * far, y * far, d * far, far]);
    let row = |k: u32| p.given_many(14 + 8 + 4 * k, 4).dot(there);
    let w = row(3).max(p.num(1e-3));
    let camera = p.all(&[row(0) / w - x, row(1) / w - y]);
    // things that move by themselves: the title keeps that only in 256 steps, so it is good for fast movement
    let m = p.sample(moved, linear, place);
    let own = p.all(&[(m.at(0) * 2.0 - 1.0) * title(24), (m.at(1) * 2.0 - 1.0) * title(25)]);
    let quick = p.num(0.012).less(own.dot(own).sqrt());
    let own = quick.choose(own, p.two(0.0, 0.0));
    let alone = m.at(3).clamp(p.num(0.0), p.num(1.0));
    let way = camera.mix(own, alone) * p.two(0.5, -0.5);
    let was = place + way;

    // the picture kept so far, there: Catmull and Rom's cubic from nine mixed looks
    let q = was * to;
    let c = (q - 0.5).floor() + 0.5;
    let f = q - c;
    let one = p.num(1.0);
    let w0 = f * (f * (f * -0.5 + 1.0) - 0.5);
    let w1 = f * f * (f * 1.5 - 2.5) + 1.0;
    let w2 = f * (f * (f * -1.5 + 2.0) + 0.5);
    let w3 = f * f * (f * 0.5 - 0.5);
    let w12 = w1 + w2;
    let (t0, t12, t3) = ((c - 1.0) / to, (c + w2 / w12) / to, (c + 2.0) / to);
    let mut old: Option<V> = None;
    for (ty, wy) in [(t0, w0), (t12, w12), (t3, w3)] { for (tx, wx) in [(t0, w0), (t12, w12), (t3, w3)] { put(&mut old, p.sample(before, linear, p.all(&[tx.at(0), ty.at(1)])) * (wx.at(0) * wy.at(1)), |a, b| a + b); } }
    let old = old.unwrap();
    let much = p.sample(before, linear, was).at(3);
    let old = split(p, old);

    // the old colour must be possible in the new picture's surroundings; wider limits where nothing moves
    let far = (way * to).dot(way * to).sqrt();
    let wide = p.num(1.0).mix(p.num(2.25), (one - far * 4.0).clamp(p.num(0.0), one) * (one - alone));
    let spread = (square - mean * mean).max(p.num(0.0)).sqrt() * wide;
    let (low, high) = ((mean - spread).max(low), (mean + spread).min(high));
    let fits = old.clamp(low.min(high), high.max(low));
    let off = (old - fits).abs();
    let off = (off.at(0) + off.at(1) + off.at(2)) / (spread.at(0) + 0.02);
    // how much it counts: as many pictures as are in it, fewer where it did not fit or something moves by itself
    let inside = p.num(0.0).less(was.at(0)).and(was.at(0).less(one)).and(p.num(0.0).less(was.at(1))).and(was.at(1).less(one)).and(fresh.less(p.num(0.5)));
    let most = p.num(14.0).mix(p.num(3.0), alone);
    let much = inside.choose((much * 16.0).min(most) * (one / (one + off * 0.5)), p.num(0.0));
    let weight = weight.clamp(p.num(0.0), one);
    let total = much + weight;
    let new = fits.mix(now, weight / total.max(p.num(1e-4)));
    // what is shown gets back the bite that mixing takes: away from the mean around it, but never beyond what is there. The kept picture stays as it is
    let sharp = (new + (new - mean) * 0.5).clamp(low.min(high), high.max(low));
    let (new, sharp) = (join(p, new).clamp(p.num(0.0), one), join(p, sharp).clamp(p.num(0.0), one));
    p.write(keep, me, p.all(&[new, total.min(p.num(16.0)) / 16.0]));
    p.write(out, me, p.all(&[sharp, one]));
    }
    pen.done()
}

#[cfg(test)]
mod tests {
    #[test]
    fn program_and_shifts() {
        let w = super::program();
        std::fs::write(format!("{}/target/upscale.spv", env!("CARGO_MANIFEST_DIR")), w.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        let all: Vec<[f32; 2]> = (0..32).map(super::shift).collect();
        for k in 0..2 { let sum: f32 = all.iter().map(|s| s[k]).sum(); assert!(sum.abs() < 1.5 && all.iter().all(|s| s[k].abs() <= 0.5), "{sum}"); }
    }
}
