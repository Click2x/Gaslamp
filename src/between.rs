// SPDX-License-Identifier: GPL-3.0-or-later
//! Pictures of our own between two of the title's. The title draws 30 a second; from the last two scenes and from what we know of
//! how each point moved, the one halfway is worked out. What the title draws over the finished scene (bars, menus, letters) is
//! kept on a layer of its own and laid over both, so it never bends with the scene. See docs/framegen.md.
use crate::pen::{Pen, V};

/// Numbers for `over`: the scene, the layer and its tint, and where to write.
#[repr(C)]
pub struct Over { pub now: u32, pub layer: u32, pub out: u32, pub tint: u32, pub hud: crate::hud::Hud }
/// Numbers for `halfway`. `flow` is what the upscaling writes: where a point was one picture ago, how far away it is.
#[repr(C)]
pub struct Halfway { pub now: u32, pub layer: u32, pub out: u32, pub before: u32, pub flow: u32, pub flow_before: u32, pub sampler: u32, pub size: [f32; 2], pub tint: u32, pub around: u32, pub hud: crate::hud::Hud }

/// The layer holds colour that is added, and in its fourth part how much of the scene still shows; the tint what each of the
/// scene's colours is multiplied with.
/// From word `hud` on stand the pieces that fade or move (`hud::Hud`).
fn lay<'a>(p: &'a Pen, scene: V<'a>, layer: V<'a>, tint: V<'a>, at: V<'a>, hud: u32) -> V<'a> {
    let (zero, one) = (p.num(0.0), p.num(1.0));
    let (mut l, mut t, spot) = (p.fetch(layer, at), three(p, p.fetch(tint, at)), at.to_num() + 0.5);
    let inside = |q: V<'a>, b: V<'a>| b.at(0).less(q.at(0)).and(q.at(0).less(b.at(2))).and(b.at(1).less(q.at(1))).and(q.at(1).less(b.at(3)));
    // what lies just beside a piece: nothing, or the dark the title fades to. Where that covers the scene, as a loading picture does, all stays
    let open = |v: V<'a>| (v.at(3) * 20.0).clamp(zero, one);
    for k in 0..3 {
        let o = hud + 8 * k;
        let (from, by, show, moves) = (p.given_many(o, 4), p.given_many(o + 4, 2), p.given(o + 6), p.given(o + 7));
        let beside = p.all(&[from.at(0), from.at(1)]).to_whole() - p.all(&[p.whole(4), p.whole(4)]);
        let gone = p.num(0.5).less(moves).choose(one, one - show);
        let (was, colour) = (l, t);
        t = p.either(inside(spot, from), || colour.mix(three(p, p.fetch(tint, beside)), gone * open(p.fetch(layer, beside))), || colour, 3);
        l = p.either(inside(spot, from), || { let b = p.fetch(layer, beside); was.mix(b, gone * open(b)) }, || was, 4);
        let (was, there) = (l, spot - by);
        l = p.either(p.num(0.5).less(moves).and(inside(there, from)), || {
            let (b, m) = (p.fetch(layer, beside), p.fetch(layer, there.floor().to_whole()));
            let show = show * open(b);
            // laid over what is there; the dark of a fade is in both and counts once
            let shows = (m.at(3) / b.at(3).max(p.num(1e-3))).clamp(zero, one);
            p.all(&[three(p, m) * show + three(p, was) * one.mix(shows, show), was.at(3) * one.mix(shows, show)])
        }, || was, 4);
    }
    let all = p.given(hud + 24);
    compass(p, (scene * p.all(&[one, one, one]).mix(t, all) * one.mix(l.at(3), all) + three(p, l) * all).clamp(zero, one), layer, spot, hud + 25, all)
}
/// The strokes of N, E, S and W, each from one point to another, in the title's rows.
const LETTERS: [&[[f32; 4]]; 4] = [
    &[[-4.5, 7.0, -4.5, -7.0], [-4.5, -7.0, 4.5, 7.0], [4.5, 7.0, 4.5, -7.0]],
    &[[-3.5, -7.0, -3.5, 7.0], [-3.5, -7.0, 4.0, -7.0], [-3.5, 0.0, 2.5, 0.0], [-3.5, 7.0, 4.0, 7.0]],
    &[[4.0, -4.8, 1.6, -7.0], [1.6, -7.0, -1.6, -7.0], [-1.6, -7.0, -4.0, -4.6], [-4.0, -4.6, -3.2, -1.8], [-3.2, -1.8, 3.2, 1.8], [3.2, 1.8, 4.0, 4.6], [4.0, 4.6, 1.6, 7.0], [1.6, 7.0, -1.6, 7.0], [-1.6, 7.0, -4.0, 4.8]],
    &[[-7.0, -7.0, -3.5, 7.0], [-3.5, 7.0, 0.0, -5.0], [0.0, -5.0, 3.5, 7.0], [3.5, 7.0, 7.0, -7.0]]];
/// Half its width, how far below the upper edge its middle lies, and how far apart two degrees are, in the title's rows.
const WIDE: f32 = 300.0;
const BELOW: f32 = 44.0;
const DEGREE: f32 = 4.0;
/// The compass (`hud::Compass`, from word `o` on), drawn from distances to its strokes, so that it is sharp at any size. It shows only while the
/// title shows the hunter's bars: not in films, not when they are switched off.
fn compass<'a>(p: &'a Pen, under: V<'a>, layer: V<'a>, spot: V<'a>, o: u32, all: V<'a>) -> V<'a> {
    let (zero, one, half) = (p.num(0.0), p.num(1.0), p.num(0.5));
    let (middle, scale, show) = (p.given(o), p.given(o + 1), p.given(o + 3));
    let (x, y) = ((spot.at(0) - middle) / scale, spot.at(1) / scale - BELOW);
    let here = x.abs().less(p.num(WIDE + 12.0)).and(y.abs().less(p.num(26.0))).and(p.num(0.003).less(show * all));
    p.either(here, || {
        let title = |a: f32, b: f32| p.fetch(layer, p.all(&[middle + scale * (a - 960.0), scale * b]).floor().to_whole());
        // the dark end of the bar of health, against what lies beside it: a film that comes out of the dark darkens both
        let there = ((title(84.0, 44.0).at(3) * 0.8 - title(130.0, 75.0).at(3)) * 4.0).clamp(zero, one);
        let long = |a: V<'a>, b: V<'a>| (a * a + b * b).sqrt();
        // every 15 degrees something: a letter, a long stroke or a short one
        let step = (p.given(o + 2) * (180.0 / std::f32::consts::PI) + x / DEGREE) / 15.0;
        let k = (step + 0.5).floor();
        let off = (step - k) * (15.0 * DEGREE);
        let k = k - (k / 24.0).floor() * 24.0;
        let third = k - (k / 3.0).floor() * 3.0;
        let sixth = k - (k / 6.0).floor() * 6.0;
        let letter = sixth.less(half);
        let top = letter.choose(p.num(9.0), third.less(half).choose(p.num(3.0), p.num(7.5)));
        let mut d = long(off, (top - y).max(y - 12.0).max(zero)).min(long((x.abs() - WIDE).max(zero), y - 12.0)) - 0.55;
        let which = k / 6.0;
        for (n, l) in LETTERS.iter().enumerate() {
            let mut near = p.num(99.0);
            for s in l.iter() {
                let (ax, ay, bx, by) = (off - s[0], y + 3.0 - s[1], s[2] - s[0], s[3] - s[1]);
                let t = ((ax * bx + ay * by) / (bx * bx + by * by)).clamp(zero, one);
                near = near.min(long(ax - t * bx, ay - t * by));
            }
            d = letter.and((which - n as f32).abs().less(half)).choose(d.min(near - 0.85), d);
        }
        // where one looks: a small arrow from below
        d = d.min(((x.abs() - (y - 14.5) * 0.75) * 0.8).max(y - 19.5));
        let fade = ((p.num(WIDE) - x.abs()) / 80.0).clamp(zero, one);
        let colour = |r: f32, g: f32, b: f32| half.less(p.given(o + 7)).choose(p.all(&[p.num(b), p.num(g), p.num(r)]), p.all(&[p.num(r), p.num(g), p.num(b)]));
        let ink = |d: V<'a>| (half - d * scale).clamp(zero, one);
        let soft = |d: V<'a>| { let s = (one - d / 5.0).clamp(zero, one); s * s * 0.6 };
        let shows = show * all * there;
        let c = under * (one - soft(d) * fade * shows);
        let c = c.mix(colour(0.93, 0.89, 0.80), ink(d) * fade * shows);
        // where the hunter fell: a red drop on the line, at its end when it lies farther round
        let at = (p.given(o + 4) * (180.0 / std::f32::consts::PI * DEGREE)).clamp(p.num(-WIDE), p.num(WIDE));
        let (mx, my) = (x - at, y - 13.0);
        let round = long(mx, my) - 4.6;
        let tip = ((mx.abs() - (my + 12.0) * 0.52) * 0.88).max(my).max(p.num(-12.0) - my);
        let m = round.min(tip);
        let shows = shows * p.given(o + 5);
        let c = c * (one - soft(m) * shows);
        let c = c.mix(colour(0.95, 0.80, 0.72), ink(m - 1.0) * shows);
        c.mix(colour(0.72, 0.05, 0.05), ink(m) * shows)
    }, || under, 3)
}
fn three<'a>(p: &'a Pen, v: V<'a>) -> V<'a> { p.all(&[v.at(0), v.at(1), v.at(2)]) }

/// The scene with the layer over it, as the title would have drawn it.
pub fn over() -> Vec<u32> {
    let pen = Pen::new(false);
    { let p = &pen;
    let me = p.spot();
    let at = me.to_whole();
    p.write(p.given(2), me, p.all(&[lay(p, three(p, p.fetch(p.given(0), at)), p.given(1), p.given(3), at, 4), p.num(1.0)])); }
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

/// How many points wide and high one field of the small map is.
pub const FIELD: u32 = 32;
/// Numbers for `fields`.
#[repr(C)]
pub struct Fields { pub flow: u32, pub out: u32, pub size: [f32; 2] }
/// A small map of the motion: for each field how far neighbours in it move apart, in points, and whether there is something in it
/// whose way is not known.
pub fn fields() -> Vec<u32> {
    let pen = Pen::new(false);
    { let p = &pen;
    let (flow, out, size) = (p.given(0), p.given(1), p.given_many(2, 2));
    let (none, last) = (p.all(&[p.whole(0), p.whole(0)]), (size - 1.0).to_whole());
    let (zero, one) = (p.num(0.0), p.num(1.0));
    let corner = p.spot().to_num() * FIELD as f32;
    let all: Vec<V> = (0..81).map(|k| p.fetch(flow, (corner + p.two((k % 9) as f32 * 4.0 + 1.0, (k / 9) as f32 * 4.0 + 1.0)).to_whole().max(none).min(last))).collect();
    // and more roughly in the fields around as well: `around` asks only every third field for what goes far
    let wide: Vec<V> = (0..81).map(|k| p.fetch(flow, (corner + p.two((k % 9) as f32 * 12.0 - 32.0, (k / 9) as f32 * 12.0 - 32.0)).to_whole().max(none).min(last))).collect();
    let (mut jump, mut far, mut lost, mut most) = (zero, zero, zero, zero);
    fn apart<'a>(size: V<'a>, a: V<'a>, b: V<'a>) -> V<'a> { ((a.at(0) - b.at(0)) * size.at(0)).abs().max(((a.at(1) - b.at(1)) * size.at(1)).abs()) }
    for k in 0..81 {
        for o in [1, 9] { if if o == 1 { k % 9 < 8 } else { k < 72 } {
            jump = jump.max(apart(size, all[k], all[k + o]));
            far = far.max(apart(size, wide[k], wide[k + o]));
        } }
        most = most.max(apart(size, wide[k], p.two(0.0, 0.0)));
        lost = lost + p.num(1.5).less(wide[k].at(3)).choose(one, zero);
    }
    p.write(out, p.spot(), p.all(&[jump, p.num(8.5).less(lost).choose(one, zero), far, most])); }
    pen.done()
}
/// Numbers for `around`: the small map, where its answer goes, both motions, their size and the map's.
#[repr(C)]
pub struct Around { pub fields: u32, pub out: u32, pub flow: u32, pub flow_before: u32, pub size: [f32; 2], pub many: [f32; 2], pub sampler: u32 }
/// For each field: whether things that move apart may meet in it, whether something near has a way nobody knows, and whether the
/// last picture is to stay as a whole.
pub fn around() -> Vec<u32> {
    let pen = Pen::new(false);
    { let p = &pen;
    let (fields, out, size, many) = (p.given(0), p.given(1), p.given_many(4, 2), p.given_many(6, 2));
    let (none, last, end) = (p.all(&[p.whole(0), p.whole(0)]), (many - 1.0).to_whole(), (size - 1.0).to_whole());
    let (zero, one, half) = (p.num(0.0), p.num(1.0), p.num(0.5));
    let me = p.spot().to_num();
    let (mut busy, mut lost) = (zero, zero);
    // in a fast turn the first look goes half the ground's way, and what it meets there must be of one kind too
    let most = p.fetch(fields, p.spot().to_whole()).at(3);
    let close = (-7i32..=7).flat_map(|y| (-7i32..=7).map(move |x| (x, y)));
    let far = (-7i32..=7).flat_map(|y| (-7i32..=7).map(move |x| (3 * x, 3 * y)));
    for (k, (x, y)) in close.chain(far).enumerate() {
        let f = p.fetch(fields, (me + p.two(x as f32, y as f32)).to_whole().max(none).min(last));
        // a thing halfway on its way is at most half of it from where it was; what is around it is looked at too
        let away = ((x.abs().max(y.abs()) - 1) * FIELD as i32) as f32;
        let jump = if k < 225 { f.at(0) } else { f.at(2) };
        let meets = p.num(1.5).less(jump).and(p.num(away).less(jump.max(most) * 0.6 + 64.0));
        busy = meets.choose(one, busy);
    }
    // far enough for a whole attacker, and without gaps: each look mixes four fields
    for k in 0..29 * 29 {
        let at = (me + p.two((k % 29 * 2 - 28) as f32, (k / 29 * 2 - 28) as f32)) / many;
        lost = lost.max(p.sample(fields, p.given(8), at).at(1));
    }
    let lost = p.num(0.1).less(lost).choose(one, zero);
    // in a fast turn the border of such a place would be a seam across the picture: then all of it is shown as it is
    let lost = p.either(p.num(12.0).less(most).and(lost.less(half)), || {
        let mut any = zero;
        // each look mixes four fields: 81 by 34 leave none out up to 5184 points by 2176
        for k in 0..81 * 34 { any = any.max(p.sample(fields, p.given(8), p.two(((k % 81) as f32 + 0.5) / 81.0, ((k / 81) as f32 + 0.5) / 34.0)).at(1)); }
        p.num(0.1).less(any).choose(one, zero)
    }, || lost, 1);
    // the camera went through a board: for one picture it fills the view, a hand from the eye. Nothing sensible lies between that and
    // the next, so the last picture stays. Looked for at a few places; the hunter, who may be that close, does not count
    let (mut close, mut wide, mut fast, mut slow) = (zero, zero, zero, zero);
    for k in 0..2 { for x in 0..5 { for y in 0..4 {
        let m = p.fetch(p.given(2 + k), (p.two((x as f32 + 0.5) / 5.0, (y as f32 + 0.5) / 4.0) * size).floor().to_whole().max(none).min(end));
        close = close + m.at(3).less(half).and(zero.less(m.at(2))).and(m.at(2).less(p.num(0.4))).choose(one, zero);
        // and a jump that `jumped` does not see, because it knows no distances: many places move by more than a quarter of the picture
        if k == 0 {
            let goes = m.at(0).abs().max(m.at(1).abs());
            wide = wide + p.num(0.25).less(goes).choose(one, zero);
            fast = fast + p.num(0.035).less(goes).choose(one, zero);
            slow = slow + goes.less(p.num(0.0175)).choose(one, zero);
        }
    } } }
    let stays = p.num(7.5).less(wide).choose(one, p.num(1.5).less(close).choose(one, zero));
    // the camera swings round something near: much of the picture stands, much of it races past behind. What comes into sight there is in
    // neither picture halfway, and would be torn: then the new one is shown as it is
    let lost = lost.max(p.num(4.5).less(fast.min(slow)).choose(one, zero));
    p.write(out, p.spot(), p.all(&[busy, lost, stays, zero])); }
    pen.done()
}

/// Numbers for `steady`: the motion as the upscaling chose it, where the steadied one goes, and the size.
#[repr(C)]
pub struct Steady { pub flow: u32, pub out: u32, pub size: [f32; 2], pub around: u32 }
/// On the hunter each point chose for itself whether it goes with the camera or stays, and single points chose wrongly: flecks. Here they
/// go with most of those around them on the same thing. Only for the picture in between; the upscaling keeps its own choice.
pub fn steady() -> Vec<u32> {
    let pen = Pen::new(false);
    { let p = &pen;
    let (flow, out, size) = (p.given(0), p.given(1), p.given_many(2, 2));
    let me = p.spot();
    let at = me.to_whole();
    let (zero, half) = (p.num(0.0), p.num(0.5));
    let field = p.fetch(p.given(4), (me.to_num() / FIELD as f32).floor().to_whole());
    let (none, last) = (p.all(&[p.whole(0), p.whole(0)]), (size - 1.0).to_whole());
    let step = size.at(1) / 2160.0;
    let own = p.fetch(flow, at);
    fn way<'a>(p: &'a Pen, m: V<'a>) -> V<'a> { p.all(&[m.at(0), m.at(1)]) }
    // where all goes the same way there is nothing to vote about
    let to = p.either(half.less(field.at(0)), || {
    // three rings around it; who is not on the same thing, or stands much nearer or farther, has no voice
    // who is sure of its motion has more of a voice; the smallest ring is for what is thin, a weapon or an arm
    fn sure<'a>(m: V<'a>) -> V<'a> { let k = m.at(3); k.p.num(1.5).less(k).choose(k.p.num(0.1), (k - 0.6) * 2.5 + 0.1) }
    let mut all = vec![(way(p, own), sure(own))];
    for (ring, r) in [90.0f32, 45.0, 16.0].into_iter().enumerate() { for k in 0..6 {
        let a = (k as f32 + ring as f32 * 0.4) * std::f32::consts::FRAC_PI_3;
        let m = p.fetch(flow, (me.to_num() + p.two(r * a.cos(), r * a.sin()) * step).to_whole().max(none).min(last));
        let same = half.less(m.at(3)).and((m.at(2) - own.at(2)).abs().less(own.at(2) * 0.25));
        all.push((way(p, m), same.choose(sure(m), zero)));
    } }
    fn like<'a>(a: V<'a>, b: V<'a>, size: V<'a>) -> V<'a> { let d = (a - b) * size; d.dot(d).sqrt().less(size.at(1) / 2160.0 * 24.0) }
    // itself, the outer and the smallest ring stand for election
    let mut best: Option<(V, V)> = None;
    let mut mine = zero;
    for &(a, counts) in all[..7].iter().chain(&all[13..]) {
        let mut votes = zero;
        for &(b, voice) in &all { votes = votes + like(a, b, size).choose(voice, zero); }
        let votes = zero.less(counts).choose(votes, zero);
        best = Some(match best { None => { mine = votes; (votes, a) }, Some((v, w)) => { let more = v.less(votes); (more.choose(votes, v), more.choose(a, w)) } });
    }
    let (votes, won) = best.unwrap();
    let (mut sum, mut n) = (p.two(0.0, 0.0), zero);
    for &(a, voice) in &all { let k = like(a, won, size).choose(voice, zero); sum = sum + a * k; n = n + k; }
    half.less(own.at(3)).and((mine * 1.1).less(votes)).choose(sum / n.max(p.num(0.01)), way(p, own))
    }, || way(p, own), 2);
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
    let half = p.num(0.5);
    let field = p.fetch(p.given(10), (me.to_num() / FIELD as f32).floor().to_whole());
    // around something whose way is not known the new picture is shown as it is: one weapon in one piece, half a step early, instead of shreds
    let scene = p.either(half.less(field.at(1).max(field.at(2))), || half.less(field.at(2)).choose(three(p, p.fetch(before, me.to_whole())), three(p, p.fetch(now, me.to_whole()))), || {
    // in a fast turn what stands before the ground is as far off as the ground moves: so also half of its way there and back
    let ground = way(p, motion(p, flow, place, size, none, last)) * 0.5;
    let near = [(0.0, 0.0), (10.0, 0.0), (-10.0, 0.0), (0.0, 10.0), (0.0, -10.0), (28.0, 28.0), (-28.0, 28.0), (28.0, -28.0), (-28.0, -28.0), (64.0, 0.0), (-64.0, 0.0), (0.0, 64.0), (0.0, -64.0)];
    // a weapon in full swing goes 300 points and more from one picture to the next: it is looked for farther out as well
    let far = [(140.0, 0.0), (-140.0, 0.0), (0.0, 140.0), (0.0, -140.0), (99.0, 99.0), (-99.0, 99.0), (99.0, -99.0), (-99.0, -99.0)];
    let tries = near.into_iter().enumerate().map(|(k, x)| (x, if k == 0 { 2 } else { 1 })).chain(far.map(|x| (x, 1))).map(|((x, y), n)| (place + p.two(x, y) * step / size, n)).chain([(place + ground, 2), (place - ground, 2)]);
    let tries: Vec<(V, i32)> = tries.collect();
    // where all goes the same way the first try is right
    fn look<'a>(p: &'a Pen, tries: &[(V<'a>, i32)], flow: V<'a>, place: V<'a>, size: V<'a>, none: V<'a>, last: V<'a>) -> V<'a> {
    let (zero, one) = (p.num(0.0), p.num(1.0));
    let mut best: Option<(V, V)> = None; // how bad, and the motion found
    for &(from, times) in tries {
        let mut m = motion(p, flow, from, size, none, last);
        for _ in 0..times { m = motion(p, flow, place - way(p, m) * 0.5, size, none, last); }
        let from = place - way(p, m) * 0.5;
        let m = motion(p, flow, from, size, none, last);
        let miss = (from + way(p, m) * 0.5 - place) * size;
        let miss = miss.dot(miss).sqrt();
        let far = m.at(2).max(zero);
        let bad = miss.less(p.num(1.5)).choose(far / (far + 1.0), one + miss);
        best = Some(match best { None => (bad, m), Some((b, w)) => { let better = bad.less(b); (better.choose(bad, b), better.choose(m, w)) } });
    }
    let (bad, m) = best.unwrap();
    p.all(&[m.at(0), m.at(1), m.at(2), bad])
    }
    let m = p.either(half.less(field.at(0)), || look(p, &tries, flow, place, size, none, last), || look(p, &tries[..1], flow, place, size, none, last), 4);
    let bad = m.at(3);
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
    // How much is much depends on how bright it is there: in fog a weapon that swings differs little from what is behind it, and with one
    // limit for all it stood there twice, half to be seen through
    let bright = new.at(0).max(new.at(1)).max(new.at(2)).max(old.at(0).max(old.at(1)).max(old.at(2)));
    let limit = bright * 0.04 + 0.01;
    let trust = (p.num(2.0) - off / limit).clamp(zero, one);
    let mixed = new.mix(old, seen.choose(trust * 0.5, zero));
    // what leaves the picture is beyond the edge of the new one already: there is nothing but its last row, pulled out into streaks
    let mixed = inside(p, at_now).choose(mixed, inside(p, at_old).choose(old, new));
    p.either(p.num(3.0).less(bad), || {
    // nothing of the new picture leads here: it was only to be seen in the old one, and goes on as it went
    let w = motion(p, flow_before, place, size, none, last);
    let w = motion(p, flow_before, place + way(p, w) * 0.5, size, none, last);
    // right after a jump that motion is the jump itself: then as this place moves now, if that is no jump too
    fn most<'a>(m: V<'a>) -> V<'a> { m.at(0).abs().max(m.at(1).abs()) }
    let w = p.num(0.15).less(most(w)).and(most(ground).less(p.num(0.075))).choose(ground * 2.0, way(p, w));
    let gone = cubic(p, before, linear, place + w * 0.5, size);
    // a thing that moves by itself and still is there was found above: what is left of it here is a scrap in a wrong place
    let gone = half.less(motion(p, flow_before, place + w * 0.5, size, none, last).at(3)).choose(three(p, p.fetch(now, me.to_whole())), gone);
    // light that hangs there before and after, a flame above all, was there in between too
    let lit = three(p, p.fetch(before, me.to_whole())).min(three(p, p.fetch(now, me.to_whole())));
    gone.max(lit)
    }, || mixed, 3)
    }, 3);
    p.write(out, me, p.all(&[lay(p, scene, layer, p.given(9), me.to_whole(), 11), one]));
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
pub struct Mix { /** what its own colour is multiplied with */ pub own: u32, /** what is there */ pub there: u32, /** and the part of the scene that shows */ pub shows: u32, /** its colour is taken away and not added */ pub minus: bool, /** what its colour is multiplied with on the tint */ pub on_tint: u32, /** it only multiplies what is there: the same goes onto the tint */ pub tints: bool }
/// Nothing when the scene below would have to be known for it. `b` is the title's word for mixing.
pub fn blend(b: u32) -> Option<Mix> {
    use crate::vk::*;
    let plain = |own, there| Some(Mix { own, there, shows: there, minus: b >> 30 & 1 == 1 && b >> 5 & 7 == 4, on_tint: BLEND_FACTOR_ZERO, tints: false });
    if b >> 30 & 1 == 0 { return plain(BLEND_FACTOR_ONE, BLEND_FACTOR_ZERO); }
    if !matches!(b >> 5 & 7, 0 | 4) { return None; }
    // own colour times what is there, or nothing of its own but its colour as the measure of what stays
    let tint = |own, there| Some(Mix { own, there, shows: BLEND_FACTOR_ONE, minus: false, on_tint: own, tints: true });
    if b >> 5 & 7 == 0 { match (b & 31, b >> 8 & 31) {
        // brighter, but never over white: the scene is multiplied with what is left to white. The title draws it when the hunter is hit
        (9, 1) => return Some(Mix { own: BLEND_FACTOR_ONE, there: BLEND_FACTOR_ONE_MINUS_SRC_COLOR, shows: BLEND_FACTOR_ONE, minus: false, on_tint: BLEND_FACTOR_ZERO, tints: true }),
        (8, 0) => return tint(BLEND_FACTOR_DST_COLOR, BLEND_FACTOR_ZERO),
        (8, 1) => return tint(BLEND_FACTOR_DST_COLOR, BLEND_FACTOR_ONE),
        (8, 5) => return tint(BLEND_FACTOR_DST_COLOR, BLEND_FACTOR_ONE_MINUS_SRC_ALPHA),
        (0, 2) => return tint(BLEND_FACTOR_ZERO, BLEND_FACTOR_SRC_COLOR),
        (0, 3) => return tint(BLEND_FACTOR_ZERO, BLEND_FACTOR_ONE_MINUS_SRC_COLOR),
        _ => {}
    } }
    let own = match b & 31 { 0 => BLEND_FACTOR_ZERO, 1 => BLEND_FACTOR_ONE, 4 => BLEND_FACTOR_SRC_ALPHA, 5 => BLEND_FACTOR_ONE_MINUS_SRC_ALPHA, _ => return None };
    let there = match b >> 8 & 31 { 0 => BLEND_FACTOR_ZERO, 1 => BLEND_FACTOR_ONE, 5 => BLEND_FACTOR_ONE_MINUS_SRC_ALPHA, _ => return None };
    plain(own, there)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn programs() { for (n, w) in [("over", over()), ("halfway", halfway()), ("steady", steady()), ("fields", fields()), ("around", around())] { std::fs::write(format!("{}/target/between-{n}.spv", env!("CARGO_MANIFEST_DIR")), w.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>()).unwrap(); } }
    #[test]
    fn a_layer_gives_what_drawing_on_the_scene_gives() {
        use crate::vk::*;
        // the title's two ways, one after the other, on the scene itself and on the layer
        let part = |f: u32, c: f32, a: f32, there: f32| match f { BLEND_FACTOR_ZERO => 0.0, BLEND_FACTOR_ONE => 1.0, BLEND_FACTOR_SRC_ALPHA => a, BLEND_FACTOR_ONE_MINUS_SRC_ALPHA => 1.0 - a, BLEND_FACTOR_DST_COLOR => there, BLEND_FACTOR_SRC_COLOR => c, BLEND_FACTOR_ONE_MINUS_SRC_COLOR => 1.0 - c, _ => panic!() };
        let mix = |m: Mix, there: f32, c: f32, a: f32| (if m.minus { -c } else { c }) * part(m.own, c, a, there) + there * part(m.there, c, a, there);
        let (mut scene, mut layer, mut shows, mut tint) = (0.6f32, 0.0f32, 1.0f32, 1.0f32);
        let below = scene;
        for (b, c, a) in [(0x4000_0508u32, 0.3, 0.6), (0x4000_0504, 0.9, 0.3), (0x4000_0104, 0.2, 0.5), (0x4000_0508, 0.2, 0.7), (0x4000_0504, 0.1, 0.8), (0x4000_0200, 0.8, 0.1), (0x4000_0300, 0.3, 0.1), (0x4000_0109, 0.3, 0.9), (0x4000_0184, 0.2, 0.5), (0x4000_0504, 1.0, 0.25)] {
            let m = blend(b).unwrap();
            (scene, layer, shows) = (mix(m, scene, c, a), mix(m, layer, c, a), shows * part(m.shows, c, a, shows));
            if m.tints { tint = mix(Mix { own: m.on_tint, ..m }, tint, c, a); }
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
