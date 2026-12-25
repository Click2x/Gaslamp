// SPDX-License-Identifier: GPL-3.0-or-later
//! Pictures of our own between two of the title's. The title draws 30 a second; from the last two scenes and from what we know of
//! how each point moved, the one halfway is worked out. What the title draws over the finished scene (bars, menus, letters) is
//! kept on a layer of its own and laid over both, so it never bends with the scene. See docs/framegen.md.
use crate::pen::{Pen, V};

/// Numbers for `over`: the scene, the layer and its tint, and where to write.
#[repr(C)]
pub struct Over { pub now: u32, pub layer: u32, pub out: u32, pub tint: u32 }
/// Numbers for `halfway`. `flow` is what the upscaling writes: where a point was one picture ago, how far away it is.
#[repr(C)]
pub struct Halfway { pub now: u32, pub layer: u32, pub out: u32, pub before: u32, pub flow: u32, pub flow_before: u32, pub sampler: u32, pub size: [f32; 2], pub tint: u32 }

/// The layer holds colour that is added, and in its fourth part how much of the scene still shows; the tint what each of the
/// scene's colours is multiplied with.
fn lay<'a>(p: &'a Pen, scene: V<'a>, layer: V<'a>, tint: V<'a>, at: V<'a>) -> V<'a> { let l = p.fetch(layer, at); (scene * three(p, p.fetch(tint, at)) * l.at(3) + three(p, l)).clamp(p.num(0.0), p.num(1.0)) }
fn three<'a>(p: &'a Pen, v: V<'a>) -> V<'a> { p.all(&[v.at(0), v.at(1), v.at(2)]) }

/// The scene with the layer over it, as the title would have drawn it.
pub fn over() -> Vec<u32> {
    let pen = Pen::new(false);
    { let p = &pen;
    let me = p.spot();
    let at = me.to_whole();
    p.write(p.given(2), me, p.all(&[lay(p, three(p, p.fetch(p.given(0), at)), p.given(1), p.given(3), at), p.num(1.0)])); }
    pen.done()
}

/// Catmull and Rom's cubic from nine mixed looks; `at` from 0 to 1. A plain mixed look would make every second picture softer.
fn cubic<'a>(p: &'a Pen, picture: V<'a>, sampler: V<'a>, at: V<'a>, size: V<'a>) -> V<'a> {
    let q = at * size;
    let c = (q - 0.5).floor() + 0.5;
    let f = q - c;
    let (w0, w1, w2, w3) = (f * (f * (f * -0.5 + 1.0) - 0.5), f * f * (f * 1.5 - 2.5) + 1.0, f * (f * (f * -1.5 + 2.0) + 0.5), f * f * (f * 0.5 - 0.5));
    let w12 = w1 + w2;
    let (t0, t12, t3) = ((c - 1.0) / size, (c + w2 / w12) / size, (c + 2.0) / size);
    let mut all: Option<V> = None;
    for (ty, wy) in [(t0, w0), (t12, w12), (t3, w3)] { for (tx, wx) in [(t0, w0), (t12, w12), (t3, w3)] {
        let v = three(p, p.sample(picture, sampler, p.all(&[tx.at(0), ty.at(1)]))) * (wx.at(0) * wy.at(1));
        all = Some(match all { Some(a) => a + v, None => v });
    } }
    all.unwrap().clamp(p.num(0.0), p.num(1.0))
}

/// Numbers for `steady`: the motion as the upscaling chose it, where the steadied one goes, and the size.
#[repr(C)]
pub struct Steady { pub flow: u32, pub out: u32, pub size: [f32; 2] }
/// On the hunter each point chose for itself whether it goes with the camera or stays, and single points chose wrongly: flecks. Here they
/// go with most of those around them on the same thing. Only for the picture in between; the upscaling keeps its own choice.
pub fn steady() -> Vec<u32> {
    let pen = Pen::new(false);
    { let p = &pen;
    let (flow, out, size) = (p.given(0), p.given(1), p.given_many(2, 2));
    let me = p.spot();
    let at = me.to_whole();
    let (zero, one, half) = (p.num(0.0), p.num(1.0), p.num(0.5));
    let (none, last) = (p.all(&[p.whole(0), p.whole(0)]), (size - 1.0).to_whole());
    let step = size.at(1) / 2160.0;
    let own = p.fetch(flow, at);
    fn way<'a>(p: &'a Pen, m: V<'a>) -> V<'a> { p.all(&[m.at(0), m.at(1)]) }
    // two rings around it; who is not on the same thing, or stands much nearer or farther, has no voice
    let mut all = vec![(way(p, own), one)];
    for (ring, r) in [90.0f32, 45.0].into_iter().enumerate() { for k in 0..6 {
        let a = (k as f32 + ring as f32 * 0.4) * std::f32::consts::FRAC_PI_3;
        let m = p.fetch(flow, (me.to_num() + p.two(r * a.cos(), r * a.sin()) * step).to_whole().max(none).min(last));
        let same = half.less(m.at(3)).and((m.at(2) - own.at(2)).abs().less(own.at(2) * 0.25));
        all.push((way(p, m), same.choose(one, zero)));
    } }
    fn like<'a>(a: V<'a>, b: V<'a>, size: V<'a>) -> V<'a> { let d = (a - b) * size; d.dot(d).sqrt().less(size.at(1) / 2160.0 * 24.0) }
    // itself and the outer ring stand for election
    let mut best: Option<(V, V)> = None;
    let mut mine = one;
    for &(a, counts) in &all[..7] {
        let mut votes = zero;
        for &(b, voice) in &all { votes = votes + like(a, b, size).choose(voice, zero); }
        let votes = votes * counts;
        best = Some(match best { None => { mine = votes; (votes, a) }, Some((v, w)) => { let more = v.less(votes); (more.choose(votes, v), more.choose(a, w)) } });
    }
    let (votes, won) = best.unwrap();
    let (mut sum, mut n) = (p.two(0.0, 0.0), zero);
    for &(a, voice) in &all { let k = like(a, won, size).choose(voice, zero); sum = sum + a * k; n = n + k; }
    let to = half.less(own.at(3)).and((mine + 1.0).less(votes)).choose(sum / n.max(one), way(p, own));
    p.write(out, me, p.all(&[to.at(0), to.at(1), own.at(2), own.at(3)])); }
    pen.done()
}

pub fn halfway() -> Vec<u32> {
    let pen = Pen::new(false);
    { let p = &pen;
    let (now, layer, out, before, flow, flow_before, linear) = (p.given(0), p.given(1), p.given(2), p.given(3), p.given(4), p.given(5), p.given(6));
    let size = p.given_many(7, 2);
    let me = p.spot();
    let place = (me.to_num() + 0.5) / size;
    let (zero, one) = (p.num(0.0), p.num(1.0));
    let last = (size - 1.0).to_whole();
    let none = p.all(&[p.whole(0), p.whole(0)]);
    // the motion at the nearest point; nothing is mixed, or edges would get a motion that nobody has
    fn motion<'a>(p: &'a Pen, flow: V<'a>, at: V<'a>, size: V<'a>, none: V<'a>, last: V<'a>) -> V<'a> { p.fetch(flow, (at * size).floor().to_whole().max(none).min(last)) }
    fn way<'a>(p: &'a Pen, m: V<'a>) -> V<'a> { p.all(&[m.at(0), m.at(1)]) }
    // which point of the new picture passes here halfway? Motions from around are tried; of those that lead here the nearest thing wins
    let step = size.at(1) / 2160.0;
    let mut best: Option<(V, V)> = None; // how bad, and the motion found
    // in a fast turn what stands before the ground is as far off as the ground moves: so also half of its way there and back
    let ground = way(p, motion(p, flow, place, size, none, last)) * 0.5;
    let near = [(0.0, 0.0), (10.0, 0.0), (-10.0, 0.0), (0.0, 10.0), (0.0, -10.0), (28.0, 28.0), (-28.0, 28.0), (28.0, -28.0), (-28.0, -28.0), (64.0, 0.0), (-64.0, 0.0)];
    for from in near.map(|(x, y)| place + p.two(x, y) * step / size).into_iter().chain([place + ground, place - ground]) {
        let mut m = motion(p, flow, from, size, none, last);
        for _ in 0..3 { m = motion(p, flow, place - way(p, m) * 0.5, size, none, last); }
        let from = place - way(p, m) * 0.5;
        let m = motion(p, flow, from, size, none, last);
        let miss = (from + way(p, m) * 0.5 - place) * size;
        let miss = miss.dot(miss).sqrt();
        let far = m.at(2).max(zero);
        let bad = miss.less(p.num(1.5)).choose(far / (far + 1.0), one + miss);
        best = Some(match best { None => (bad, m), Some((b, w)) => { let better = bad.less(b); (better.choose(bad, b), better.choose(m, w)) } });
    }
    let (bad, m) = best.unwrap();
    let (at_now, at_old) = (place - way(p, m) * 0.5, place + way(p, m) * 0.5);
    let new = cubic(p, now, linear, at_now, size);
    let old = cubic(p, before, linear, at_old, size);
    // in the old picture something nearer may have stood in front of it, or it was outside
    let there = motion(p, flow_before, at_old, size, none, last).at(2);
    fn inside<'a>(p: &'a Pen, a: V<'a>) -> V<'a> { let (zero, one) = (p.num(0.0), p.num(1.0)); zero.less(a.at(0)).and(a.at(0).less(one)).and(zero.less(a.at(1))).and(a.at(1).less(one)) }
    let seen = (m.at(2) * 0.9 - 0.1).less(there).and(inside(p, at_old));
    let off = (new - old).abs();
    let off = off.at(0).max(off.at(1)).max(off.at(2));
    // where both differ much the motion is not to be trusted: one picture alone gives no double lines
    let trust = (one - (off - 0.08) * 6.0).clamp(zero, one);
    let mixed = new.mix(old, seen.choose(trust * 0.5, zero));
    // what leaves the picture is beyond the edge of the new one already: there is nothing but its last row, pulled out into streaks
    let mixed = inside(p, at_now).choose(mixed, inside(p, at_old).choose(old, new));
    // nothing of the new picture leads here: it was only to be seen in the old one, and goes on as it went
    let w = motion(p, flow_before, place, size, none, last);
    let w = motion(p, flow_before, place + way(p, w) * 0.5, size, none, last);
    // right after a jump that motion is the jump itself: then as this place moves now, if that is no jump too
    fn most<'a>(m: V<'a>) -> V<'a> { m.at(0).abs().max(m.at(1).abs()) }
    let w = p.num(0.15).less(most(w)).and(most(ground).less(p.num(0.075))).choose(ground * 2.0, way(p, w));
    let gone = cubic(p, before, linear, place + w * 0.5, size);
    let scene = p.num(3.0).less(bad).choose(gone, mixed);
    // the camera went through a board: for one picture it fills the view, a hand from the eye. Nothing sensible lies between that and
    // the next, so the last picture stays. Looked for at a few places; the hunter, who may be that close, does not count
    let (mut close, mut wide) = (zero, zero);
    for (k, f) in [flow, flow_before].into_iter().enumerate() { for x in 0..5 { for y in 0..4 {
        let m = motion(p, f, p.two((x as f32 + 0.5) / 5.0, (y as f32 + 0.5) / 4.0), size, none, last);
        close = close + m.at(3).less(p.num(0.5)).and(zero.less(m.at(2))).and(m.at(2).less(p.num(0.4))).choose(one, zero);
        // and a jump that `jumped` does not see, because it knows no distances: many places move by more than a quarter of the picture
        if k == 0 { wide = wide + p.num(0.25).less(most(m)).choose(one, zero); }
    } } }
    let stays = three(p, p.fetch(before, me.to_whole()));
    let scene = p.num(7.5).less(wide).choose(stays, p.num(1.5).less(close).choose(stays, scene));
    p.write(out, me, p.all(&[lay(p, scene, layer, p.given(9), me.to_whole()), one]));
    }
    pen.done()
}

/// Whether the camera jumped: then there is nothing between the two pictures. `t` are the title's numbers as `upscale` takes them.
pub fn jumped(t: &[f32]) -> bool {
    let moved = |x: f32, y: f32, far: f32| {
        let d = (t[4] - t[5] / far) / t[6];
        let row = |k: usize| t[8 + 4 * k] * x * far + t[9 + 4 * k] * y * far + t[10 + 4 * k] * d * far + t[11 + 4 * k] * far;
        let w = row(3);
        // more than a quarter of the picture in a thirtieth of a second
        !(w > 1e-3) || !((row(0) / w - x).abs() < 0.5 && (row(1) / w - y).abs() < 0.5)
    };
    [(0.0, 0.0), (0.5, 0.5), (-0.5, 0.5), (0.5, -0.5), (-0.5, -0.5)].into_iter().filter(|(x, y)| moved(*x, *y, 8.0)).count() >= 3
}

/// How a draw's colour goes onto the layer, in Vulkan's numbers.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mix { /** what its own colour is multiplied with */ pub own: u32, /** what is there */ pub there: u32, /** and the part of the scene that shows */ pub shows: u32, /** it only multiplies what is there: the same goes onto the tint */ pub tints: bool }
/// Nothing when the scene below would have to be known for it. `b` is the title's word for mixing.
pub fn blend(b: u32) -> Option<Mix> {
    use crate::vk::*;
    let plain = |own, there| Some(Mix { own, there, shows: there, tints: false });
    if b >> 30 & 1 == 0 { return plain(BLEND_FACTOR_ONE, BLEND_FACTOR_ZERO); }
    if b >> 5 & 7 != 0 { return None; }
    // own colour times what is there, or nothing of its own but its colour as the measure of what stays
    let tint = |own, there| Some(Mix { own, there, shows: BLEND_FACTOR_ONE, tints: true });
    match (b & 31, b >> 8 & 31) {
        (8, 0) => return tint(BLEND_FACTOR_DST_COLOR, BLEND_FACTOR_ZERO),
        (8, 1) => return tint(BLEND_FACTOR_DST_COLOR, BLEND_FACTOR_ONE),
        (8, 5) => return tint(BLEND_FACTOR_DST_COLOR, BLEND_FACTOR_ONE_MINUS_SRC_ALPHA),
        (0, 2) => return tint(BLEND_FACTOR_ZERO, BLEND_FACTOR_SRC_COLOR),
        (0, 3) => return tint(BLEND_FACTOR_ZERO, BLEND_FACTOR_ONE_MINUS_SRC_COLOR),
        _ => {}
    }
    let own = match b & 31 { 0 => BLEND_FACTOR_ZERO, 1 => BLEND_FACTOR_ONE, 4 => BLEND_FACTOR_SRC_ALPHA, 5 => BLEND_FACTOR_ONE_MINUS_SRC_ALPHA, _ => return None };
    let there = match b >> 8 & 31 { 0 => BLEND_FACTOR_ZERO, 1 => BLEND_FACTOR_ONE, 5 => BLEND_FACTOR_ONE_MINUS_SRC_ALPHA, _ => return None };
    plain(own, there)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn programs() { for (n, w) in [("over", over()), ("halfway", halfway()), ("steady", steady())] { std::fs::write(format!("{}/target/between-{n}.spv", env!("CARGO_MANIFEST_DIR")), w.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>()).unwrap(); } }
    #[test]
    fn a_layer_gives_what_drawing_on_the_scene_gives() {
        use crate::vk::*;
        // the title's two ways, one after the other, on the scene itself and on the layer
        let part = |f: u32, c: f32, a: f32, there: f32| match f { BLEND_FACTOR_ZERO => 0.0, BLEND_FACTOR_ONE => 1.0, BLEND_FACTOR_SRC_ALPHA => a, BLEND_FACTOR_ONE_MINUS_SRC_ALPHA => 1.0 - a, BLEND_FACTOR_DST_COLOR => there, BLEND_FACTOR_SRC_COLOR => c, BLEND_FACTOR_ONE_MINUS_SRC_COLOR => 1.0 - c, _ => panic!() };
        let mix = |m: Mix, there: f32, c: f32, a: f32| c * part(m.own, c, a, there) + there * part(m.there, c, a, there);
        let (mut scene, mut layer, mut shows, mut tint) = (0.6f32, 0.0f32, 1.0f32, 1.0f32);
        let below = scene;
        for (b, c, a) in [(0x4000_0508u32, 0.3, 0.6), (0x4000_0504, 0.9, 0.3), (0x4000_0104, 0.2, 0.5), (0x4000_0508, 0.2, 0.7), (0x4000_0504, 0.1, 0.8), (0x4000_0200, 0.8, 0.1), (0x4000_0300, 0.3, 0.1), (0x4000_0504, 1.0, 0.25)] {
            let m = blend(b).unwrap();
            (scene, layer, shows) = (mix(m, scene, c, a), mix(m, layer, c, a), shows * part(m.shows, c, a, shows));
            if m.tints { tint = mix(m, tint, c, a); }
        }
        assert!((below * tint * shows + layer - scene).abs() < 1e-6 && tint < 0.5 && shows > 0.0);
        // without mixing, nothing of the scene shows any more
        assert_eq!((blend(0).unwrap().shows, blend(0x4000_0802), blend(0x4000_0524)), (BLEND_FACTOR_ZERO, None, None));
    }
    #[test]
    fn a_jump_of_the_camera_is_seen() {
        // numbers that make the depth d = 1 - 1/far, and a camera that stands still
        let mut t = [0f32; 32];
        (t[4], t[5], t[6]) = (1.0, 1.0, 1.0);
        for k in 0..4 { t[8 + 5 * k] = 1.0; }
        assert!(!jumped(&t));
        t[11] = 0.1; assert!(!jumped(&t));
        t[11] = 0.9; assert!(jumped(&t));
        t[11] = f32::NAN; assert!(jumped(&t));
    }
}
