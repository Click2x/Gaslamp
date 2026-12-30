// SPDX-License-Identifier: GPL-3.0-or-later
//! Our own upscaling over time. For each picture the camera is moved by a part of a point; this program puts the last pictures
//! together into one with more points, just before the title draws its menus over it. Where something was one picture ago follows
//! from the depth and from numbers the title makes for its own blur in motion. What cannot be found there is taken from the
//! newest picture alone. After published papers: Karis 2014 (gathering over time), Salvi 2016 (limits from mean and spread).
use crate::{pen::{Pen, V}, rays::Camera};

/// The title's program that works out where each point was one picture ago (first bytes to last, FNV-1a over its words).
pub const MOVES: u64 = 0xe67aca729bc58c12;
/// Where its numbers begin among the words it loads, and how many we take.
pub const FROM: usize = 16;
pub const MANY: usize = 32;

/// The numbers the program is given, in this order.
#[repr(C)]
pub struct Given { pub color: u32, pub depth: u32, pub moved: u32, pub before: u32, pub keep: u32, pub out: u32, pub sampler: u32, pub fresh: f32, pub shift: [f32; 2], pub from: [f32; 2], pub to: [f32; 2], pub title: [f32; MANY], /** only for `program(true)`: where the motion goes */ pub flow: u32, /** how far away what was seen lay one picture ago, and where this picture's goes */ pub far_before: u32, pub far_now: u32 }

/// The title's matrix (from its eighth number on) carries a point of the last picture into this one, or this one's into the next:
/// for a blur both are as good. We ask where a point was, so it is turned round. Seen in fast turns: the title's own direction put
/// the background twice as far off as no movement at all, the other one on its place.
pub fn back(mut t: [f32; MANY]) -> [f32; MANY] {
    let mut m = [[0f64; 8]; 4];
    for r in 0..4 { for c in 0..4 { m[r][c] = t[8 + 4 * r + c] as f64; } m[r][4 + r] = 1.0; }
    for k in 0..4 {
        let best = (k..4).max_by(|a, b| m[*a][k].abs().total_cmp(&m[*b][k].abs())).unwrap();
        m.swap(k, best);
        let by = m[k][k];
        // no way back: all zeros, and nothing of the last picture is used
        if !(by.abs() > 1e-9) { t[8..24].fill(0.0); return t; }
        for v in &mut m[k] { *v /= by; }
        let row = m[k];
        for (r, line) in m.iter_mut().enumerate() { if r != k { let much = line[k]; for (v, w) in line.iter_mut().zip(row) { *v -= much * w; } } }
    }
    for r in 0..4 { for c in 0..4 { t[8 + 4 * r + c] = m[r][4 + c] as f32; } }
    t
}

/// The same way back, but from where the two cameras stand and look. The title's matrix is made of large numbers and so is rounded: with
/// the camera at rest it still was 0.7 of a point off, picture after picture, and what was kept got softer each time.
pub fn between(mut t: [f32; MANY], now: &Camera, old: &Camera) -> [f32; MANY] {
    let f = |x: f32| x as f64;
    // both turn the world into what the camera sees: back out of the new one, then into the old one. Checked against the title's
    // own matrix in a fast turn: the same to four digits
    let (turn, step) = now.to(old);
    let (turn, step) = (|r: usize, c: usize| turn[r][c], |r: usize| step[r]);
    // the program multiplies with (x * far, y * far, depth * far, far); a plain 1 is made of the last two
    let one = [0.0, 0.0, -f(t[6]) / f(t[5]), f(t[4]) / f(t[5])];
    let row = |r: usize, open: f64| -> [f64; 4] { let mut v = [turn(r, 0) * f(now.open[0]), turn(r, 1) * f(now.open[1]), 0.0, turn(r, 2)]; for k in 0..4 { v[k] = (v[k] + step(r) * one[k]) * open; } v };
    let far = row(2, 1.0);
    let depth: [f64; 4] = std::array::from_fn(|k| (f(t[4]) * far[k] - f(t[5]) * one[k]) / f(t[6]));
    for (r, v) in [row(0, 1.0 / f(old.open[0])), row(1, 1.0 / f(old.open[1])), depth, far].into_iter().enumerate() { for k in 0..4 { t[8 + 4 * r + k] = v[k] as f32; } }
    t
}

/// Whether both carry five places of the picture to nearly the same spot, near and far: a check on cameras read from the wrong numbers.
pub fn alike(a: &[f32; MANY], b: &[f32; MANY]) -> bool {
    let see = |t: &[f32; MANY], x: f32, y: f32, far: f32| { let p = [x * far, y * far, (t[4] * far - t[5]) / t[6], far]; let row = |r: usize| (0..4).map(|k| t[8 + 4 * r + k] as f64 * p[k] as f64).sum::<f64>(); [row(0) / row(3), row(1) / row(3)] };
    [(0.0, 0.0), (0.5, 0.5), (-0.5, 0.5), (0.5, -0.5), (-0.5, -0.5)].iter().all(|(x, y)| [3.0, 30.0].iter().all(|far| { let (p, q) = (see(a, *x, *y, *far), see(b, *x, *y, *far)); (0..2).all(|k| (p[k] - q[k]).abs() < 0.01) }))
}

/// How the camera is moved for picture `n`, in points: Halton's row, evenly spread over one point.
pub fn shift(n: u32) -> [f32; 2] {
    let row = |mut k: u32, base: u32| { let (mut f, mut x) = (1.0, 0.0); while k > 0 { f /= base as f32; x += f * (k % base) as f32; k /= base; } x - 0.5 };
    [row(n % 32 + 1, 2), row(n % 32 + 1, 3)]
}

/// Brightness and two colour differences; mixing and limiting works better there.
fn split<'a>(p: &'a Pen, c: V<'a>) -> V<'a> { let (r, g, b) = (c.at(0), c.at(1), c.at(2)); p.all(&[r * 0.25 + g * 0.5 + b * 0.25, (r - b) * 0.5, g * 0.5 - (r + b) * 0.25]) }
fn join<'a>(p: &'a Pen, c: V<'a>) -> V<'a> { let (y, o, g) = (c.at(0), c.at(1), c.at(2)); p.all(&[y + o - g, y + g, y - o - g]) }

/// `flow`: it also writes down where each point was one picture ago and how far away it is, for the pictures in between.
pub fn program(flow: bool) -> Vec<u32> {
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
    let (mut across, mut down) = (None::<V>, None::<V>);
    let (mut sum, mut weight, mut mean, mut square, mut low, mut high, mut near) = (None::<V>, None::<V>, None::<V>, None::<V>, None::<V>, None::<V>, None::<V>);

    let mut near_at: Option<V> = None; // where the nearest of them is

    fn put<'a>(s: &mut Option<V<'a>>, v: V<'a>, f: impl Fn(V<'a>, V<'a>) -> V<'a>) { *s = Some(match *s { Some(s) => f(s, v), None => v }); }

    for y in -1..=1 { for x in -1..=1 {
        let at = mid + p.two(x as f32, y as f32);
        let way = (at + 0.5 - shift - here) * ratio;
        let at = at.to_whole().max(p.all(&[zero, zero])).min(last);
        let c = split(p, p.fetch(color, at));
        let w = (way.dot(way) * -4.0).exp();
        put(&mut sum, c * w, |a, b| a + b); put(&mut weight, w, |a, b| a + b);
        put(&mut mean, c, |a, b| a + b); put(&mut square, c * c, |a, b| a + b);
        put(&mut low, c, |a, b| a.min(b)); put(&mut high, c, |a, b| a.max(b));
        put(&mut across, c.at(0) * x as f32, |a, b| a + b); put(&mut down, c.at(0) * y as f32, |a, b| a + b);
        let d = p.fetch(depth, at).at(0);
        near_at = Some(match (near, near_at) { (Some(n), Some(a)) => d.less(n).choose(at.to_num(), a), _ => at.to_num() });
        put(&mut near, d, |a, b| a.min(b));
    } }
    let (sum, weight, mean, square, low, high, near) = (sum.unwrap(), weight.unwrap(), mean.unwrap() / 9.0, square.unwrap() / 9.0, low.unwrap(), high.unwrap(), near.unwrap());
    let now = sum / weight.max(p.num(1e-5));

    // where it was one picture ago, the way the title works it out, but not rounded
    let (x, y) = (place.at(0) * 2.0 - 1.0, p.num(1.0) - place.at(1) * 2.0);
    let d = (title(2) * (title(0) * near + title(1)) + title(3)).clamp(p.num(0.0), p.num(1.0));
    let far = -title(5) / (d * title(6) - title(4));
    // behind the camera is nothing: a number below 0 is the sky, farther than all
    let away = p.num(0.0).less(far).choose(far.min(p.num(60000.0)), p.num(60000.0));
    let there = p.all(&[x * far, y * far, d * far, far]);
    let row = |k: u32| p.given_many(14 + 8 + 4 * k, 4).dot(there);
    let w = row(3).max(p.num(1e-3));
    let camera = p.all(&[row(0) / w - x, row(1) / w - y]);
    // things that move by themselves: the title keeps that only in 256 steps, so it is good for fast movement. It says where they go.
    // What it keeps is four times as long as the way was (measured on an axe that swings, 26 Dec 2026), and sideways it counts in parts of a
    // picture of 16 to 9, however wide ours is
    let wide = (crate::looks::shape() * 9.0 / 16.0).max(1.0);
    let m = p.sample(moved, linear, place);
    let own = p.all(&[(p.num(1.0) - m.at(0) * 2.0) * title(24) * (0.25 / wide), (p.num(1.0) - m.at(1) * 2.0) * title(25) * 0.25]);
    let quick = p.num(0.004).less(own.dot(own).sqrt());
    let own = quick.choose(own, p.two(0.0, 0.0));
    let alone = m.at(3).clamp(p.num(0.0), p.num(1.0));
    // what it says is often far off here, for cloth nearly always: the camera's movement, that one and none at all are tried,
    // and what brings the last picture's surroundings closest to the new ones is taken
    let turn = p.two(0.5, -0.5);
    let still = p.two(0.0, 0.0);
    fn light<'a>(p: &'a Pen, c: V<'a>) -> V<'a> { c.dot(p.all(&[p.num(0.25), p.num(0.5), p.num(0.25), p.num(0.0)])) }
    let (mut by_own, mut by_camera, mut by_none, mut lit_was, mut lit) = (None::<V>, None::<V>, None::<V>, None::<V>, None::<V>);
    // two rings of six around the point; smaller ones leave ragged edges
    let around = |far: f32, turned: f32| (0..6).map(move |k| { let a = (k as f32 + turned) * std::f32::consts::FRAC_PI_3; (far * a.cos(), far * a.sin()) });
    // only what belongs to the thing has a voice: half the surroundings of a thin weapon are ground, which goes with the camera, and along
    // its edges the camera's movement won. Those points stood still while the weapon went on: it had double edges and holes
    let mut voices = p.num(0.0);
    for (k, (x, y)) in [(0.0, 0.0)].into_iter().chain(around(10.0, 0.2)).chain(around(24.0, 0.7)).enumerate() {
        let by = p.two(x, y) / 2160.0 * to.at(1) / to;
        let new = light(p, p.sample(color, linear, place + shift / from + by));
        let voice = if k == 0 { p.num(1.0) } else { p.sample(moved, linear, place + by).at(3).clamp(p.num(0.0), p.num(1.0)).max(p.num(1.0) - alone) };
        voices = voices + voice;
        for (n, (sum, way)) in [(&mut by_own, own), (&mut by_camera, camera), (&mut by_none, still)].into_iter().enumerate() {
            let old = light(p, p.sample(before, linear, place + by + way * turn));
            put(sum, (old - new).abs() * voice, |a, b| a + b);
            if n == 1 && k < 7 { put(&mut lit_was, old, |a, b| a + b); put(&mut lit, new, |a, b| a + b); }
        }
    }
    // and where it leads there must have been something as far away: a blade that flashes looks like the fog behind it, but is not
    let [by_own, by_camera, by_none] = [(by_own, own), (by_camera, camera), (by_none, still)].map(|(v, way)| {
        let at = ((place + way * turn) * to).to_whole().max(p.all(&[zero, zero])).min((to - 1.0).to_whole());
        let f = p.fetch(p.given(15 + MANY as u32), at).at(0);
        v.unwrap() * 13.0 / voices + (away * 0.25).less((f - away).abs()).choose(alone * 4.0, p.num(0.0))
    });
    // where all fit alike, in the dark or on plain cloth, the camera's is taken: it has no steps
    let (best, least) = { let other = quick.choose(by_none * 2.0 + 0.05, by_none).less(by_own); (other.choose(still, own), other.choose(by_none, by_own)) };
    // but what the title says is fast goes as it says, unless the camera's fits twice as well: a weapon in fog looks alike everywhere
    let other = quick.choose(p.num(1.0), p.num(0.0)) * (by_camera * 2.0 + 0.05 - least) + (p.num(1.0) - quick.choose(p.num(1.0), p.num(0.0))) * (by_camera - least * 1.15 - 0.014);
    let other = p.num(0.0).less(other);
    let own = other.choose(best, camera);
    // how sure that is, from 0 to 1: in fog and on plain wood all fit alike
    // the top of a swing goes farther than the title can write down, or turns on the way: nothing fits then, and `halfway` is told by a 2
    let full = p.num(0.49).less((m.at(0) - 0.5).abs().max((m.at(1) - 0.5).abs()));
    let far_off = p.num(0.05).less(own.dot(own).sqrt()).choose(p.num(1.0), p.num(0.0)) * p.num(0.07 * 13.0).less(other.choose(least, by_camera)).choose(p.num(1.0), p.num(0.0));
    let lost = p.num(0.5).less(full.choose(p.num(1.0), far_off));
    let sure = ((by_camera - least).abs() / (by_camera + least + 0.02)).clamp(p.num(0.0), p.num(1.0));
    // how well that fits, against how lively the place is: about 0.2 where the hunter stands, 0.9 where he walks. Limbs and cloth in
    // movement are never found exactly, and mixing them all the same took the stripes and the buckle off him
    let lively = (square - mean * mean).at(0).max(p.num(0.0)).sqrt() + 0.01;
    let match_ = ((p.num(0.6) - other.choose(least, by_camera) / 13.0 / lively) / 0.4).clamp(p.num(0.0), p.num(1.0));
    let way = camera.mix(own, alone) * turn;
    let was = place + way;
    // something else may have stood there: the hunter, say, who then went on. Its distance tells, against the one this point had by the camera
    // alone, or keeps when it goes along with the camera. Without this, what moves leaves see-through copies of itself behind
    let spot = was * to;
    let edge = (to - 1.0).to_whole();
    let mut off_far: Option<V> = None;
    // two points around it; one when the new picture has no more points than the old: that is as far
    let reach = ratio.less(p.num(1.001)).choose(p.num(1.0), p.num(2.0));
    for (x, y) in [(0.0, 0.0), (-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let f = p.fetch(p.given(15 + MANY as u32), (spot + p.two(x, y) * reach).to_whole().max(p.all(&[zero, zero])).min(edge)).at(0);
        let (a, b) = ((f - w).abs() / w, (f - away).abs() / away);
        put(&mut off_far, a.min(a.mix(b, alone)), |a, b| a.min(b));
    }
    let same = p.num(1.0) - ((off_far.unwrap() - 0.04) / 0.06).clamp(p.num(0.0), p.num(1.0));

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

    // the old colour must be possible in the new picture's surroundings; wider limits for what only the camera moves, as that is found exactly
    let wide = p.num(2.25).mix(p.num(1.0), alone);
    let spread = (square - mean * mean).max(p.num(0.0)).sqrt() * wide;
    let (low, high) = ((mean - spread).max(low), (mean + spread).min(high));
    let fits = old.clamp(low.min(high), high.max(low));
    let off = (old - fits).abs();
    let off = (off.at(0) + off.at(1) + off.at(2)) / (spread.at(0) + 0.02);
    // how much it counts: as many pictures as are in it, fewer where it did not fit or something moves by itself
    let inside = p.num(0.0).less(was.at(0)).and(was.at(0).less(one)).and(p.num(0.0).less(was.at(1))).and(was.at(1).less(one)).and(fresh.less(p.num(0.5)));
    // a shadow that goes over the ground: all around is darker or brighter than it was, so less of the old counts
    let (lit_was, lit) = (lit_was.unwrap() / 7.0, lit.unwrap() / 7.0);
    let changed = (((lit_was - lit).abs() / (lit + 0.01) - 0.06) / 0.14).clamp(p.num(0.0), one);
    let most = p.num(14.0).mix(p.num(3.0), changed).mix(match_ * 3.0, alone);
    let much = inside.choose((much * 16.0).min(most) * (one / (one + off * 0.5)) * same, p.num(0.0));
    let weight = weight.clamp(p.num(0.0), one);
    // where hardly anything old counts, in fast turns above all, one picture alone shows its edges as steps: there the mean along the edge is taken
    // direction and strength of the edge are taken between points: from whole points of the smaller picture they jump, and the edge gets teeth
    let look = |x: f32, y: f32| split(p, p.sample(color, linear, place + (shift + p.two(x, y)) / from));
    let (nw, ne, sw, se) = (look(-0.7, -0.7), look(0.7, -0.7), look(-0.7, 0.7), look(0.7, 0.7));
    let soft = (nw + ne + sw + se) / 4.0;
    let (gx, gy) = (((ne + se - nw - sw) * 1.5).at(0), ((sw + se - nw - ne) * 1.5).at(0));
    let few = (one - much / 3.0).clamp(p.num(0.0), one);
    let middle = look(0.0, 0.0);
    let now = now.mix(middle, few);
    // a point with no new one close by would else be made of the old picture nearly alone, also where that is known to be wrong: a comb along the edge
    let weight = weight.max(few);
    let steep = (gx * gx + gy * gy).sqrt();
    let along = p.all(&[-gy, gx]) / steep.max(p.num(1e-4)) / from;
    let mut line: Option<V> = None;
    for k in [-1.5, -0.5, 0.5, 1.5] { put(&mut line, split(p, p.sample(color, linear, place + shift / from + along * k)), |a, b| a + b); }
    let edge = ((steep / (soft.at(0) + 0.03) - 0.5) / 1.5).clamp(p.num(0.0), one);
    let now = now.mix(line.unwrap() / 4.0, edge * few);
    let total = much + weight;
    let new = fits.mix(now, weight / total.max(p.num(1e-4)));
    // what is shown gets back the bite that mixing takes: away from the mean around it, but never beyond what is there. The kept picture stays as it is
    let sharp = (new + (new - mean)).clamp(low.min(high), high.max(low));
    let (new, sharp) = (join(p, new).clamp(p.num(0.0), one), join(p, sharp).clamp(p.num(0.0), one));
    p.write(keep, me, p.all(&[new, total.min(p.num(16.0)) / 16.0]));
    p.write(out, me, p.all(&[sharp, one]));
    p.write(p.given(16 + MANY as u32), me, p.all(&[away, away, away, one]));
    // for the pictures in between nothing is mixed: at the edge of what moves by itself a mixture would be a movement that nobody has. The
    // distance is that of the nearest point around, so whether it moves by itself is asked there too
    if flow {
        let alone = p.num(0.5).less(p.sample(moved, linear, (near_at.unwrap() + 0.5) / from).at(3));
        p.write(p.given(14 + MANY as u32), me, p.all(&[alone.choose(own, camera) * turn, away, alone.choose(lost.choose(p.num(2.0), sure * 0.4 + 0.6), p.num(0.0))]));
    }
    }
    pen.done()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_way_back_undoes_the_way_there() {
        // numbers of the title from a fast turn
        let m = [0.9886f32, -0.0003, -2.3427, 2.1281, 0.001, 1.0, 0.0016, -0.0016, 0.1055, -0.0001, 2.1171, -1.1293, 0.1055, -0.0001, 1.1177, -0.1294];
        let mut t = [7f32; super::MANY];
        t[8..24].copy_from_slice(&m);
        let b = super::back(t);
        for r in 0..4 { for c in 0..4 { let sum: f32 = (0..4).map(|k| m[4 * r + k] * b[8 + 4 * k + c]).sum(); assert!((sum - (r == c) as u32 as f32).abs() < 1e-3, "{sum}"); } }
        assert!(b[..8] == t[..8] && b[24..] == t[24..]);
        t[8..24].fill(1.0);
        assert!(super::back(t)[8..24] == [0.0; 16] && crate::between::jumped(&super::back(t)));
    }
    #[test]
    fn a_camera_at_rest_moves_nothing_and_a_step_moves_what_is_near() {
        use crate::rays::Camera;
        let mut t = [0f32; super::MANY];
        (t[4], t[5], t[6]) = (3000.0, 150.2012, 2999.95);
        let (s, c) = 0.3f32.sin_cos();
        let now = Camera { open: [0.8, 0.45], far: [-0.05, 1.0], place: [-812.3, 40.1, 913.7], turn: [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]] };
        let see = |t: &[f32], x: f64, y: f64, far: f64| { let p = [x * far, y * far, (t[4] as f64 * far - t[5] as f64) / t[6] as f64, far]; let row = |r: usize| (0..4).map(|k| t[8 + 4 * r + k] as f64 * p[k]).sum::<f64>(); [row(0) / row(3), row(1) / row(3)] };
        let still = super::between(t, &now, &now);
        for far in [0.5, 5.0, 400.0] { let [x, y] = see(&still, 0.4, -0.7, far); assert!((x - 0.4).abs() < 1e-5 && (y + 0.7).abs() < 1e-5, "{x} {y}"); }
        // the old camera stood half a step to the left of the new one: what is 5 away was seen farther right
        let old = Camera { place: [now.place[0] + 0.5, now.place[1], now.place[2]], ..now };
        let [x, y] = see(&super::between(t, &now, &old), 0.4, -0.7, 5.0);
        assert!((x - (0.4 + 0.5 / 0.8 / 5.0)).abs() < 1e-3 && (y + 0.7).abs() < 1e-3, "{x} {y}");
        // numbers of a fast turn, and the title's own matrix for it, which is rounded
        let old = Camera { open: [0.70029, 0.39391], far: [0.0; 2], place: [70.0402, 37.5555, -281.27292], turn: [[0.87691, 0.0, 0.48066], [-0.00266, 0.99998, 0.00484], [-0.48065, -0.00552, 0.87689]] };
        let now = Camera { place: [111.66179, 37.63155, -267.53021], turn: [[0.93933, 0.0, 0.34303], [-0.00189, 0.99998, 0.00519], [-0.34302, -0.00552, 0.93931]], ..old };
        let mut rough = t;
        rough[8..24].copy_from_slice(&[0.98858, 0.00047, 1.80176, -1.58618, -0.00148, 1.0, -0.00134, 0.00122, -0.10553, -0.00002, 0.37646, 0.61133, -0.10553, -0.00002, -0.62354, 1.61182]);
        assert!(super::alike(&super::between(t, &now, &old), &rough) && !super::alike(&super::between(t, &old, &now), &rough));
    }
    #[test]
    fn program_and_shifts() {
        for (n, w) in [("", super::program(false)), ("-flow", super::program(true))] { std::fs::write(format!("{}/target/upscale{n}.spv", env!("CARGO_MANIFEST_DIR")), w.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>()).unwrap(); }
        let all: Vec<[f32; 2]> = (0..32).map(super::shift).collect();
        for k in 0..2 { let sum: f32 = all.iter().map(|s| s[k]).sum(); assert!(sum.abs() < 1.5 && all.iter().all(|s| s[k].abs() <= 0.5), "{sum}"); }
    }
}
