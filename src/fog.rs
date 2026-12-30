// SPDX-License-Identifier: GPL-3.0-or-later
//! Air that the lamps light up. The title's programs for light are given each lamp's place, reach and colour; the same lamps are
//! taken here, and for each second point across and down one of them is picked by chance, the more it lights the way there the more
//! often, and one place on that way. A ray says whether the lamp reaches that place, so what stands before a lamp throws a shadow into
//! the air. Neighbours and the pictures before are brought together, then it is added to the scene.
//! Not a law of nature but the title's own: a lamp fades with (1 - distance / reach) squared.
use crate::pen::{Pen, V};

/// So many lamps count, the brightest of the picture.
pub const MANY: usize = 32;
/// Way in the air ends here, for points far away and for the sky.
const END: f32 = 60.0;

/// A lamp as the title's light has it: where it is, as the camera sees it, one over its reach squared, and its colour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Lamp { pub place: [f32; 3], pub reach: f32, pub color: [f32; 3], pub none: f32 }
impl Lamp {
    fn weight(&self) -> f32 { let c = self.color; (c[0] * 0.3 + c[1] * 0.6 + c[2] * 0.1) / self.reach.max(1e-6).sqrt() }
    fn sound(&self) -> bool { self.place.iter().chain(&self.color).all(|v| v.is_finite()) && self.reach.is_finite() && self.reach > 1e-6 && self.color.iter().all(|v| *v >= 0.0) && self.weight() > 0.0 }
    /// The faint grey light the title hangs on the player, so that they are never black: no lamp anybody could see.
    fn player(&self) -> bool { self.color[0] == self.color[1] && self.color[1] == self.color[2] && self.color[0] <= 0.5 && self.place[0].abs() < 2.0 && self.place[2] < 7.0 }
    /// How much of it hangs in the air, 0 to 1. The title's lamps reach 15 at most in the places looked at. What reaches much farther was put there
    /// to brighten a wall or a whole scene and is seen on nothing nearby: the film at Cainhurst has one of 40 before the castle, and all of it shone.
    /// And what is faint but reaches over a whole room colours its dark walls, without a lamp to be seen: in the air it lay like a blue veil over
    /// everything. Real lamps are strong (8 and more) or small (the hunters' lanterns, 2 metres).
    fn hangs(&self) -> f32 {
        let (far, strong) = (1.0 / self.reach.sqrt(), self.color.iter().fold(0f32, |m, c| m.max(*c)));
        let lamp = ((strong - 2.0) / 5.0).clamp(0.1, 1.0).max(((4.5 - far) / 2.0).clamp(0.0, 1.0));
        ((24.0 - far) / 8.0).clamp(0.0, 1.0) * lamp
    }
    /// Whether any of it can be before the camera.
    fn seen(&self) -> bool { self.place[2] + 1.0 / self.reach.sqrt() > 0.0 }
}
/// The lamps of one picture. The title draws its light in pieces of the screen, so the same lamp comes many times.
#[derive(Default)]
pub struct Lamps { list: Vec<Lamp>, pictures: u64 }
impl Lamps {
    pub fn add(&mut self, mut l: Lamp) {
        if !l.sound() { return; }
        let k = l.hangs();
        l.color = l.color.map(|c| c * k);
        if l.sound() && l.seen() && !l.player() && !self.list.contains(&l) && self.list.len() < 1024 { self.list.push(l); }
    }
    /// All of them, the brightest first; the next picture begins with none.
    pub fn take(&mut self) -> ([Lamp; MANY], usize) {
        let mut l = std::mem::take(&mut self.list);
        // BB_LAMPS=1: all of them, once in a while
        static ASKED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        self.pictures += 1;
        if self.pictures % 60 == 0 && *ASKED.get_or_init(|| std::env::var("BB_LAMPS").is_ok()) { for x in &l { println!("LAMP  {} at {:.1?} reaches {:.1}, {:.1?}", self.pictures, x.place, 1.0 / x.reach.sqrt(), x.color); } }
        let near = |x: &Lamp| x.weight() * (-(x.place.iter().map(|v| v * v).sum::<f32>().sqrt() - 1.0 / x.reach.sqrt()).max(0.0) * 0.02).exp();
        l.sort_by(|a, b| near(b).total_cmp(&near(a)));
        (std::array::from_fn(|k| l.get(k).copied().unwrap_or_default()), l.len())
    }
}

#[repr(C)]
pub struct Given {
    pub world: [u32; 2], pub open: [f32; 2], pub far: [f32; 2], pub size: [f32; 2], pub shift: [f32; 2], // 0
    pub depth: u32, pub mid: u32, pub mid_read: u32, pub before: u32, pub out: u32, pub out_read: u32, pub scene: u32, pub scene_out: u32, // 10
    pub sampler: u32, pub turn_by: f32, pub thick: f32, pub carry: f32, // 18
    pub old_turn: [[f32; 3]; 3], pub old_place: [f32; 3], pub old_open: [f32; 2], // 22, 31, 34
    pub lamps: [Lamp; MANY], // 36
}
const LAMPS: u32 = 36;

fn sound<'a>(p: &'a Pen, v: V<'a>) -> V<'a> { v.abs().less(p.num(1e6)).choose(v, p.num(0.0)) }
fn three<'a>(p: &'a Pen, v: V<'a>) -> V<'a> { p.all(&[v.at(0), v.at(1), v.at(2)]) }
fn fract(v: V<'_>) -> V<'_> { v - v.floor() }
fn far<'a>(p: &'a Pen, d: V<'a>) -> V<'a> { p.num(1.0) / (d * p.given(4) + p.given(5)) }
/// Where the point lies, as the camera sees it. `me` counts points of `size`.
fn place<'a>(p: &'a Pen, me: V<'a>, w: V<'a>) -> V<'a> {
    let at = (me + 0.5 - p.given_many(8, 2)) / p.given_many(6, 2);
    p.all(&[(at.at(0) * 2.0 - 1.0) * w * p.given(2), (p.num(1.0) - at.at(1) * 2.0) * w * p.given(3), w])
}

pub fn trace() -> Vec<u32> {
    let pen = Pen::new(true);
    { let p = &pen;
    let (one, zero) = (p.num(1.0), p.num(0.0));
    let me = p.spot();
    let w = far(p, p.fetch(p.given(10), (me.to_whole()) * p.all(&[p.whole(2), p.whole(2)])).at(0)).abs().min(p.num(1e4));
    let here = place(p, me.to_num(), w);
    let long = here.dot(here).sqrt().max(p.num(1e-3));
    let dir = here / long;
    let end = long.min(p.num(END));
    let (px, py) = (me.at(0).to_num(), me.at(1).to_num());
    // (interleaved gradient noise, Jimenez 2014, moved on for each picture)
    let noise = |a: f32, b: f32| fract(fract(px * a + py * b) * 52.982_918);
    let r1 = fract(noise(0.067_110_56, 0.005_837_15) + p.given(19));
    let r2 = fract(noise(0.005_837_15, 0.067_110_56) + p.given(19) * 1.324_718);
    let mut all = zero;
    let mut best: [V; 11] = [zero; 11]; // place, reach, colour, begin and length of the way through its light, middle, share
    for k in 0..MANY as u32 {
        let g = |j: u32| p.given(LAMPS + 8 * k + j);
        let (l, reach) = (p.all(&[g(0), g(1), g(2)]), g(3));
        let on = zero.less(reach);
        let reach = reach.max(p.num(1e-6));
        let mid = l.dot(dir);
        let aside = (l.dot(l) - mid * mid).max(zero);
        let half = (one / reach - aside).max(zero).sqrt();
        let a = (mid - half).max(zero);
        let way = ((mid + half).min(end) - a).max(zero);
        let near = mid.max(a).min(a + way) - mid;
        let fade = (one - ((aside + near * near) * reach).sqrt()).max(zero);
        let light = (g(4) * 0.3 + g(5) * 0.6 + g(6) * 0.1) * way * fade * fade * (-a * 0.02).exp();
        let light = on.choose(sound(p, light), zero);
        all = all + light;
        // one of them stays, by its share of all so far
        let mine = (fract(r1 + k as f32 * 0.618_034) * all).less(light);
        for (b, v) in best.iter_mut().zip([g(0), g(1), g(2), reach, g(4), g(5), g(6), a, way, mid, light]) { *b = mine.choose(v, *b); }
    }
    let [lx, ly, lz, reach, r, g, b, a, way, mid, light] = best;
    let l = p.all(&[lx, ly, lz]);
    let t = a + way * r2;
    let aside = (l.dot(l) - mid * mid).max(zero);
    let fade = (one - ((aside + (t - mid) * (t - mid)) * reach).sqrt()).max(zero);
    let at = dir * t;
    let to = l - at;
    let gap = to.dot(to).sqrt().max(p.num(1e-3));
    // the lamp's own body does not count
    let some = zero.less(light);
    let reach_ = some.choose((gap - 0.45).max(zero), zero);
    let (hit, _) = p.ray(p.given_long(0), at, zero, to / gap, reach_);
    let part = hit.choose(zero, way * fade * fade * (-t * 0.02).exp() * all / light.max(p.num(1e-6)) * p.given(20));
    let part = some.choose(sound(p, part), zero);
    p.write(p.given(11), me, p.all(&[r * part, g * part, b * part, w]));
    }
    pen.done()
}

/// Neighbours as far away as this point, and the pictures before, held within what the neighbours show now.
pub fn smooth() -> Vec<u32> {
    let pen = Pen::new(false);
    { let p = &pen;
    let (one, zero) = (p.num(1.0), p.num(0.0));
    let me = p.spot().to_whole();
    let none = p.all(&[p.whole(0), p.whole(0)]);
    let last = p.given_many(6, 2).to_whole() - p.all(&[p.whole(1), p.whole(1)]);
    let own = p.fetch(p.given(12), me).at(3);
    let (mut sum, mut square, mut weight) = (p.all(&[zero; 3]), p.all(&[zero; 3]), p.num(1e-4));
    for y in -3..=3 { for x in -3..=3 {
        let c = p.fetch(p.given(12), (me + p.all(&[p.whole(x), p.whole(y)])).max(none).min(last));
        let k = (-((c.at(3) - own).abs() / own.max(p.num(0.1)) * 4.0) - (x * x + y * y) as f32 * 0.12).exp();
        let c = three(p, c);
        sum = sum + c * k; square = square + c * c * k; weight = weight + k;
    } }
    let mean = sum / weight;
    let spread = (square / weight - mean * mean).max(p.all(&[zero; 3])).sqrt();
    let here = place(p, p.spot().to_num(), own.min(p.num(END)));
    let old = |k: u32| here.at(0) * p.given(22 + 3 * k) + here.at(1) * p.given(23 + 3 * k) + here.at(2) * p.given(24 + 3 * k) + p.given(31 + k);
    let (ox, oy, oz) = (old(0), old(1), old(2).max(p.num(0.01)));
    let at = p.all(&[(ox / (oz * p.given(34)) + 1.0) * 0.5, (one - oy / (oz * p.given(35))) * 0.5]);
    let held = at.clamp(p.two(0.0, 0.0), p.two(1.0, 1.0));
    let off = (held - at).abs();
    // Something else stood there: the hunter, or what they swung. Its light would hang behind it in the fog as a second shape. To begin anew there
    // is no better: the light in the air changes all the time, the pictures before follow it slowly, and what was uncovered would be ahead of all
    // around it, a print of the weapon on the wall. So such a point goes on with what the air around it had, as far as it is as deep
    let (end, size) = (p.num(END), p.given_many(6, 2));
    let deep = oz.min(end);
    let near = (held * size - 0.5).floor();
    let mut same = (off.at(0) + off.at(1)).less(p.num(1e-6));
    for k in 0..4 {
        let there = p.fetch(p.given(13), (near + p.two((k % 2) as f32, (k / 2) as f32)).to_whole().max(none).min(last)).at(3).min(end);
        same = same.and((there - deep).abs().less(deep * 0.1 + 0.05));
    }
    let was = p.either(same, || { let c = p.sample(p.given(13), p.given(18), held); p.all(&[c.at(0), c.at(1), c.at(2), one]) }, || {
        let (mut sum, mut weight) = (p.all(&[zero; 3]), zero);
        for (ring, r) in [3.0f32, 8.0, 18.0, 36.0, 64.0].into_iter().enumerate() { for k in 0..8 {
            let a = (k as f32 + ring as f32 * 0.4) * std::f32::consts::FRAC_PI_4;
            let c = p.fetch(p.given(13), (held * size + p.two(r * a.cos(), r * a.sin()) * (size.at(1) / 720.0)).floor().to_whole().max(none).min(last));
            let k = ((c.at(3).min(end) - deep).abs() / (deep + 0.5) * -12.0).exp() / (r * r);
            sum = sum + three(p, c) * k; weight = weight + k;
        } }
        let c = sum / weight.max(p.num(1e-6));
        p.all(&[c.at(0), c.at(1), c.at(2), p.num(2e-5).less(weight).choose(one, zero)])
    }, 4);
    let keep = was.at(3) * p.given(21);
    let was = p.all(&[0, 1, 2].map(|k| sound(p, was.at(k))));
    // the mean of so many neighbours is good to about a sixth of their spread: what lies three times that away is old light, not chance
    let was = was.clamp((mean - spread * 0.5).max(p.all(&[zero; 3])), mean + spread * 0.5);
    let c = mean + (was - mean) * keep;
    p.write(p.given(14), p.spot(), p.all(&[c.at(0), c.at(1), c.at(2), own]));
    }
    pen.done()
}

fn share(k: i32, v: V<'_>) -> V<'_> { if k == 1 { v } else { -v + 1.0 } }
/// Into the scene, over all its points: of the four nearest, those as far away count.
pub fn lay() -> Vec<u32> {
    let pen = Pen::new(false);
    { let p = &pen;
    let me = p.spot().to_whole();
    let own = far(p, p.fetch(p.given(10), me).at(0)).abs().min(p.num(1e4));
    let none = p.all(&[p.whole(0), p.whole(0)]);
    let last = p.given_many(6, 2).to_whole() - p.all(&[p.whole(1), p.whole(1)]);
    let at = p.spot().to_num() * 0.5 - 0.25;
    let low = at.floor();
    let part = at - low;
    let (mut sum, mut weight) = (p.all(&[p.num(0.0); 3]), p.num(1e-5));
    for y in 0..2 { for x in 0..2 {
        let c = p.fetch(p.given(15), (low.to_whole() + p.all(&[p.whole(x), p.whole(y)])).max(none).min(last));
        let k = (share(x, part.at(0)) * share(y, part.at(1)) + 0.02) * (-((c.at(3) - own).abs() / own.max(p.num(0.1)) * 8.0).min(p.num(12.0))).exp();
        sum = sum + three(p, c) * k; weight = weight + k;
    } }
    let f = sum / weight;
    let c = p.fetch(p.given(16), me);
    p.write(p.given(17), p.spot(), p.all(&[c.at(0) + f.at(0), c.at(1) + f.at(1), c.at(2) + f.at(2), c.at(3)]));
    }
    pen.done()
}

/// BB_HAZE=1, a test: the light in the air fades to less than half and comes back, again and again, 2.5 % each picture. What is late then shows.
pub fn swell(picture: u64) -> f32 {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ON.get_or_init(|| std::env::var_os("BB_HAZE").is_some()) { 0.4 + ((picture % 48) as f32 - 24.0).abs() / 40.0 } else { 1.0 }
}

/// Our programs and pictures for it.
pub struct Fog { pub trace: u64, pub smooth: u64, pub lay: u64, pub mid: usize, /** this picture's and the one before, in turns */ pub out: [usize; 2], pub camera: crate::rays::Camera, /** in which picture it was last made */ pub made: u64 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_lie_where_the_programs_look() {
        assert_eq!((std::mem::offset_of!(Given, depth), std::mem::offset_of!(Given, sampler), std::mem::offset_of!(Given, old_turn), std::mem::offset_of!(Given, old_open), std::mem::offset_of!(Given, lamps)), (40, 72, 88, 136, 4 * LAMPS as usize));
        assert_eq!(std::mem::size_of::<Lamp>(), 32);
        for (n, w) in [("trace", trace()), ("smooth", smooth()), ("lay", lay())] { std::fs::write(format!("{}/target/fog-{n}.spv", env!("CARGO_MANIFEST_DIR")), w.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>()).unwrap(); }
    }
    #[test]
    fn a_lamp_counts_once_and_the_brightest_come_first() {
        let l = |z: f32, c: f32| Lamp { place: [0.0, 0.0, z], reach: 0.01, color: [10.0 * c, 10.0 * c, 5.0 * c], none: 0.0 };
        let mut all = Lamps::default();
        for x in [l(5.0, 1.0), l(5.0, 1.0), l(6.0, 3.0), l(-20.0, 9.0), l(5.0, f32::NAN), l(5.0, 0.0)] { all.add(x); }
        let (first, n) = all.take();
        assert_eq!((n, first[0], first[1], first[2]), (2, l(6.0, 3.0), l(5.0, 1.0), Lamp::default()));
        assert_eq!(all.take().1, 0);
        // a lamp that lights a whole scene is no lamp in the air, and between the two nothing jumps
        for reach in [15.0f32, 20.0, 40.0] { all.add(Lamp { reach: 1.0 / (reach * reach), ..l(5.0, 1.0) }); }
        let (two, n) = all.take();
        assert_eq!(n, 2);
        assert!(two[..2].iter().all(|x| (x.color[0] - if x.reach > 0.004 { 10.0 } else { 5.0 }).abs() < 0.1));
        // measured in the title: a torch, a hunters' lantern, and the blue of a dark room
        let much = |reach: f32, color: [f32; 3]| Lamp { place: [0.0; 3], reach: 1.0 / (reach * reach), color, none: 0.0 }.hangs();
        assert_eq!((much(5.0, [12.0, 9.1, 6.9]), much(2.0, [3.6, 4.3, 6.4])), (1.0, 1.0));
        assert!(much(6.0, [0.6, 1.4, 3.0]) < 0.21 && much(15.0, [0.5, 0.9, 2.0]) < 0.11);
    }
}
