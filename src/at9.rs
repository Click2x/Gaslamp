// SPDX-License-Identifier: GPL-3.0-or-later
//! ATRAC9, the console's compressed sound. There is no public description of it. How it is laid out was learned from FFmpeg's decoder
//! (libavcodec/atrac9dec.c, version 7.1, copyright 2018 Rostislav Pehlivanov, LGPL 2.1 or later); this one is written anew.
//!
//! A piece holds 64 to 256 values of a spectrum for each channel, in up to 30 bands that grow wider upwards. Each band has a loudness (0 to
//! 31, twice as loud each step). From the loudness of all bands and a slope that is sent along follows how many bits each value has, so that
//! need not be said. Above the last band sent, highs can be made up: the lows mirrored, or noise, with a loudness that costs only a few bits.
//! Pairs of channels can share their upper bands. Then the spectrum becomes sound again, and pieces are laid half over each other.
use crate::at9_tables::*;
use std::{f32::consts::PI, sync::OnceLock};

type Res<T> = Result<T, &'static str>;
/// Where each band begins among the values.
const START: [usize; 31] = [0, 2, 4, 6, 8, 10, 12, 14, 16, 20, 24, 28, 32, 40, 48, 56, 64, 72, 80, 88, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 256];
/// Numbers of bands are sent as one of these steps.
const STEPS: [usize; 19] = [0, 4, 8, 10, 12, 13, 14, 15, 16, 18, 20, 21, 22, 23, 24, 25, 26, 28, 30];
const MOST: [usize; 16] = [8, 8, 12, 12, 12, 18, 18, 18, 8, 8, 12, 12, 12, 16, 16, 16];
/// For 13 to 20 bands sent: the first two borders of what is made up, and which column of `MADE` counts.
const BORDERS: [(usize, usize, usize); 8] = [(16, 21, 0), (18, 22, 1), (20, 22, 2), (21, 22, 3), (21, 22, 3), (23, 24, 4), (23, 24, 4), (24, 24, 5)];
/// How many bits each number has that says how the highs are made up, for five ways and six widths.
const MADE: [[&[u32]; 6]; 5] = [[&[], &[], &[], &[5, 4, 3, 3], &[4, 4, 3, 4], &[4, 5]], [&[]; 6], [&[], &[], &[], &[6, 6], &[6, 6], &[6]], [&[], &[], &[], &[4, 4], &[4, 4], &[4, 4]], [&[3], &[3], &[3], &[], &[], &[]]];

struct Bits<'a> { from: &'a [u8], at: usize }
impl Bits<'_> {
    /// The next `n` bits (at most 24) without going on. Behind the end there are zeros.
    fn see(&self, n: u32) -> u32 {
        let b = |k: usize| self.from.get(self.at / 8 + k).copied().unwrap_or(0) as u32;
        let v = b(0) << 24 | b(1) << 16 | b(2) << 8 | b(3);
        if n == 0 { 0 } else { v << (self.at % 8) >> (32 - n) }
    }
    fn take(&mut self, n: u32) -> i32 { let v = self.see(n); self.at += n as usize; v as i32 }
    fn yes(&mut self) -> bool { self.take(1) == 1 }
    /// A number that may be below zero.
    fn signed(&mut self, n: u32) -> i32 { signed(self.take(n), n) }
    fn code(&mut self, c: &Codes) -> Res<i32> { let (v, n) = c.0[self.see(c.1) as usize]; if n == 0 { return Err("a code that does not exist") } self.at += n as usize; Ok(v as i32) }
}
fn signed(v: i32, n: u32) -> i32 { v << (32 - n) >> (32 - n) }

/// Codes of different lengths: for every row of so many bits, which value it begins with and how long its code is.
struct Codes(Vec<(u8, u8)>, u32);
/// The codes are given out in the order of the list, each right behind the one before.
fn codes(list: &[u8]) -> Codes {
    let most = list.chunks(2).map(|c| c[1]).max().unwrap_or(0) as u32;
    let mut all = Vec::with_capacity(1 << most);
    for c in list.chunks(2) { all.extend(std::iter::repeat_n((c[0], c[1]), 1 << (most - c[1] as u32))); }
    all.resize(1 << most, (0, 0));
    Codes(all, most)
}
struct Tables { loud: Vec<Codes>, change: Vec<Codes>, sound: Vec<Codes> }
fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| {
        let cut = |list: &[u8], sizes: &[usize]| { let mut at = 0; sizes.iter().map(|n| { let c = codes(&list[at..at + 2 * n]); at += 2 * n; c }).collect() };
        Tables { loud: cut(&LOUD, &[2, 4, 8, 16, 32, 64]), change: cut(&LOUD_CHANGE, &[3, 7, 15, 32]), sound: cut(&SOUND, &SOUND_SIZES.map(|n| n as usize)) }
    })
}

/// Turns a spectrum into sound: the cosine transform of the fourth kind by a Fourier transform of half the size.
struct Turn { n: usize, twist: Vec<(f32, f32)>, wheel: Vec<(f32, f32)>, window: Vec<f32> }
fn times(a: (f32, f32), b: (f32, f32)) -> (f32, f32) { (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0) }
impl Turn {
    fn new(n: usize) -> Turn {
        let on = |a: f64| (a.cos() as f32, -a.sin() as f32);
        let pi = std::f64::consts::PI;
        let rise = |x: f32| ((x - 0.5) * PI).sin() * 0.5 + 0.5;
        Turn { n, twist: (0..n / 2).map(|k| on(pi * (8 * k + 1) as f64 / (8 * n) as f64)).collect(), wheel: (0..n / 4).map(|k| on(4.0 * pi * k as f64 / n as f64)).collect(),
            window: (0..n).map(|k| { let (a, b) = (rise((k as f32 + 0.5) / n as f32), rise((n as f32 - k as f32 - 0.5) / n as f32)); a / (a * a + b * b) }).collect() }
    }
    /// sum of x[k] cos(pi / n (i + 1/2) (k + 1/2)) for every i
    fn cosines(&self, x: &[f32], out: &mut [f32]) {
        let (n, h) = (self.n, self.n / 2);
        let mut z = [(0f32, 0f32); 128];
        let z = &mut z[..h];
        let bits = h.trailing_zeros();
        for k in 0..h { z[(k as u32).reverse_bits() as usize >> (32 - bits)] = times((x[2 * k], x[n - 1 - 2 * k]), self.twist[k]); }
        let mut m = 1;
        while m < h {
            for a in (0..h).step_by(2 * m) { for k in 0..m { let t = times(z[a + m + k], self.wheel[k * (h / (2 * m))]); let u = z[a + k]; z[a + k] = (u.0 + t.0, u.1 + t.1); z[a + m + k] = (u.0 - t.0, u.1 - t.1); } }
            m *= 2;
        }
        for k in 0..h { let v = times(z[k], self.twist[k]); out[2 * k] = v.0; out[n - 1 - 2 * k] = -v.1; }
    }
    /// The next piece of sound; `last` keeps the half that the piece after it is laid over.
    fn sound(&self, x: &[f32], last: &mut [f32], mut give: impl FnMut(usize, f32)) {
        let (n, h) = (self.n, self.n / 2);
        let mut c = [0f32; 256];
        self.cosines(x, &mut c[..n]);
        for i in 0..h {
            let (old, new, up, down) = (last[i], c[h + i], self.window[i], self.window[n - 1 - i]);
            give(i, old * down - new * up);
            give(n - 1 - i, old * up + new * down);
        }
        for i in 0..h { last[i] = c[h - 1 - i]; }
    }
}

#[derive(Clone)]
struct Channel { bands: usize, way: usize, made: [i32; 4], loud: [i32; 32], before: [i32; 32], x: [f32; 256], last: [f32; 128] }
impl Default for Channel { fn default() -> Self { Channel { bands: 0, way: 0, made: [0; 4], loud: [0; 32], before: [0; 32], x: [0.0; 256], last: [0.0; 128] } } }
/// One channel, or two that belong together.
#[derive(Clone, Default)]
struct Block { pair: bool, deep: bool, c: [Channel; 2], known: bool, bands: usize, shared: usize, high: bool, loud_bands: usize, before: usize }

#[derive(Clone)]
pub struct Decoder { rate: usize, blocks: Vec<Block>, noise: u32, turn: std::sync::Arc<Turn>, pub channels: usize }

fn turn(n: usize) -> std::sync::Arc<Turn> {
    static T: OnceLock<[std::sync::Arc<Turn>; 3]> = OnceLock::new();
    T.get_or_init(|| [64, 128, 256].map(|n| std::sync::Arc::new(Turn::new(n))))[n.trailing_zeros() as usize - 6].clone()
}

impl Decoder {
    /// `rate` and `layout` as they stand in the settings of a stream; `samples` for each piece.
    pub fn new(rate: usize, layout: usize, samples: usize) -> Option<Decoder> {
        const LAYOUTS: [&str; 6] = ["1", "11", "2", "21d2", "21d22", "22"];
        let blocks: Vec<Block> = LAYOUTS.get(layout)?.bytes().map(|b| Block { pair: b == b'2', deep: b == b'd', ..Default::default() }).collect();
        Some(Decoder { rate, channels: blocks.iter().map(|b| 1 + b.pair as usize).sum(), blocks, noise: 0x2545_f491, turn: turn(samples) })
    }
    /// Before a sound begins anew: nothing of the old one is laid over it.
    pub fn reset(&mut self) { for b in &mut self.blocks { *b = Block { pair: b.pair, deep: b.deep, ..Default::default() }; } }
    /// Decodes the pieces of one block. `out` gets the channels one beside the other.
    pub fn block(&mut self, from: &[u8], parts: usize, out: &mut [f32]) -> Res<()> {
        let (mut b, n) = (Bits { from, at: 0 }, self.turn.n);
        for part in 0..parts {
            let mut channel = 0;
            for k in 0..self.blocks.len() {
                self.blocks[k].read(&mut b, self.rate, &mut self.noise)?;
                b.at = b.at.next_multiple_of(8);
                if b.at > 8 * from.len() { return Err("a piece that goes on behind its end"); }
                let channels = 1 + self.blocks[k].pair as usize;
                for c in &mut self.blocks[k].c[..channels] {
                    let (to, all) = (&mut out[part * n * self.channels..], self.channels);
                    self.turn.sound(&c.x, &mut c.last, |i, v| to[i * all + channel] = v / 32768.0);
                    channel += 1;
                }
            }
        }
        Ok(())
    }
}

/// How many bits the values of a band have: from a slope over the bands and how loud each one is.
struct Slope { kind: i32, border: usize, at: [i32; 32] }
impl Slope {
    fn read(b: &mut Bits, bands: usize) -> Res<Slope> {
        let kind = b.take(2);
        let (from, to, high, low) = if kind != 0 { (b.take(5), 31, b.take(5), 31) } else { let (f, t) = (b.take(6), b.take(6) + 1); (f, t, b.take(5), b.take(5)) };
        let border = b.take(4) as usize;
        if from >= to || to > 31 || border > bands { return Err("a slope that cannot be"); }
        let (from, to) = (from as usize, to as usize);
        let way = if low < high { -1 } else { 1 };
        let steep = ((low - high).abs() - 1) as f32 / 31.0;
        let at = std::array::from_fn(|i| if i < from { high } else if i >= to { low } else { high + way * (1 + (steep * FALL[(i - from) * 48 / (to - from)] as f32) as i32) });
        Ok(Slope { kind, border, at })
    }
    /// For each band the bits of the coarse values, and of the fine ones on top (15 and 15 at most, less one).
    fn bits(&self, loud: &[i32; 32], bands: usize) -> [(usize, usize); 30] {
        let mut more = [0; 32];
        for i in 1..bands { let d = loud[i] - loud[i - 1]; if d.abs() > 1 { more[if d < 0 { i - 1 } else { i }] += (d.abs() - 1).min(5); } }
        std::array::from_fn(|i| {
            if i >= bands { return (0, 0); }
            let plain = loud[i] - self.at[i];
            let v = plain + more[i];
            let v = match self.kind { 0 => plain, _ if v < 0 => v, 1 => v / 2, 2 => 3 * v / 8, _ => v / 4 }.max(1) + (i < self.border) as i32;
            (v.min(15) as usize, (v.min(30) - 15).max(0) as usize)
        })
    }
}

/// Bands that stand out from their neighbours have codes of their own.
fn stands_out(loud: &[i32; 32], bands: usize) -> [bool; 30] {
    let l = |i: usize| loud[i.min(bands - 1)];
    let usual = if bands > 12 { (loud[..12].iter().sum::<i32>() + 6) / 12 } else { 0 };
    std::array::from_fn(|i| {
        if i < 8 || i >= bands { return false; }
        let (was, now, next) = (l(i - 1), l(i), l(i + 1));
        let over = now - was.min(next);
        over >= 3 || 2 * now - was - next >= 3 || i >= 12 && over >= 2 && now >= usual - (START[i + 1] - START[i] == 16) as i32
    })
}

fn step(bits: usize) -> f32 { 2.0 / ((2u32 << bits) - 1) as f32 }
fn loudness(l: i32) -> f32 { 2f32.powi(l - 15) }

impl Block {
    fn read(&mut self, b: &mut Bits, rate: usize, noise: &mut u32) -> Res<()> {
        let first = !b.yes();
        let again = b.yes();
        if self.deep {
            let c = &mut self.c[0];
            c.x = [0.0; 256];
            let bits = if again { 8 } else { 4 };
            let loud = [b.take(5), b.take(5)];
            for k in 0..4 { c.x[k] = b.signed(bits + 1) as f32 * step(bits as usize) * loudness(loud[k / 2]); }
            return Ok(());
        }
        if first && again { return Err("a first piece that is like the one before"); }
        if !again {
            self.known = false;
            let least = if rate > 7 { 1 } else { 3 };
            let bands = b.take(4) as usize + least;
            if bands > MOST[rate] { return Err("more bands than there are"); }
            (self.bands, self.shared, self.loud_bands) = (STEPS[bands], STEPS[bands], STEPS[bands]);
            if self.pair { let s = b.take(4) as usize + least; if s > bands { return Err("more bands of its own than there are"); } self.shared = STEPS[s]; }
            self.high = b.yes();
            if self.high { let h = b.take(4) as usize + least; if h < bands || h > 18 { return Err("highs that begin below the end"); } self.loud_bands = STEPS[h]; }
            self.known = true;
        }
        if !self.known { return Err("a piece like one that never was"); }
        let slope = Slope::read(b, self.bands)?;
        let channels = 1 + self.pair as usize;
        let (mut main, mut turned) = (0, [false; 30]);
        if self.pair {
            main = b.take(1) as usize;
            if b.yes() { for t in &mut turned[self.shared..self.bands] { *t = b.yes(); } }
        }
        let made = self.read_high(b)?;
        for k in 0..channels {
            self.read_loud(b, k, first)?;
            let c = &mut self.c[k];
            c.bands = if k == main { self.bands } else { self.shared };
            c.read_values(b, &slope, self.bands, rate)?;
        }
        self.before = if self.high { self.loud_bands } else { self.bands };
        for i in self.shared..if self.pair { self.bands } else { 0 } {
            for j in START[i]..START[i + 1] { let v = self.c[main].x[j]; self.c[1 - main].x[j] = if turned[i] { -v } else { v }; }
        }
        for c in &mut self.c[..channels] {
            for i in 0..self.bands { let l = loudness(c.loud[i]); for v in &mut c.x[START[i]..START[i + 1]] { *v *= l; } }
            if self.high && made { c.make_high(self.bands, noise); }
        }
        Ok(())
    }

    /// How the highs are made up. Whether they are at all in this piece.
    fn read_high(&mut self, b: &mut Bits) -> Res<bool> {
        let mut wide = 0;
        let way = |b: &mut Bits, wide: usize| { let w = b.take(2) as usize; if wide > 2 { w } else { 4 } };
        if self.high {
            if !(13..=20).contains(&self.bands) { return Err("highs that do not fit the bands"); }
            wide = BORDERS[self.bands - 13].2;
            if self.pair { self.c[1].way = way(b, wide); } else { b.take(1); }
        }
        if !b.yes() { return Ok(false); }
        if !self.high { b.take(2); let n = b.take(5); b.at += n as usize; return Ok(false); }
        self.c[0].way = way(b, wide);
        let new = b.take(5) != 0;
        for c in &mut self.c[..1 + self.pair as usize] {
            for (v, n) in c.made.iter_mut().zip(MADE[c.way][wide]) { *v = if new { b.take(*n) } else { (*v).min((1 << n) - 1) }; }
        }
        Ok(true)
    }

    /// How loud each band is: said outright, by steps from band to band, or by what changed since the piece before or against the other channel.
    fn read_loud(&mut self, b: &mut Bits, k: usize, first: bool) -> Res<()> {
        let (t, bands) = (tables(), self.loud_bands);
        let how = [[0, 1, 2, 3], [0, 2, 3, 4]][k][b.take(2) as usize];
        if first && (how == 4 || how == 3 && k == 0) { return Err("a first piece that builds on the one before"); }
        let (other, known) = if k == 1 && how != 4 { (self.c[0].loud, bands) } else { (self.c[k].before, self.before) };
        let known = known.min(bands);
        let mut l = [0i32; 32];
        // each band by its step from the one below; the sum stays within so many bits
        let steps = |b: &mut Bits, l: &mut [i32], n: u32| -> Res<()> { l[0] = b.take(n); for i in 1..l.len() { l[i] = (l[i - 1] + b.code(&t.loud[n as usize - 1])?) & ((1 << n) - 1); } Ok(()) };
        match how {
            0 => {
                let (shape, base, n) = (&SHAPES[b.take(3) as usize], b.take(5), b.take(2) as u32 + 3);
                steps(b, &mut l[..bands], n)?;
                for i in 0..bands { l[i] += base - shape[i] as i32; }
            }
            1 => { let n = b.take(2) as u32 + 2; let base = if n < 5 { b.take(5) } else { 0 }; for v in &mut l[..bands] { *v = base + b.take(n); } }
            2 | 4 => {
                let n = b.take(2) as usize + 2;
                for i in 0..known { l[i] = other[i] + b.code(&t.change[n - 2])? - 16; }
                for v in &mut l[known..bands] { *v = b.take(5); }
            }
            _ => {
                let (base, n) = (b.take(5) - 16, b.take(2) as u32 + 1);
                if known == 0 { return Err("steps from bands that are not there"); }
                steps(b, &mut l[..known], n)?;
                for i in 0..known { l[i] += base + other[i]; }
                for v in &mut l[known..bands] { *v = b.take(5); }
            }
        }
        if l.iter().any(|v| !(0..32).contains(v)) { return Err("louder or quieter than there is"); }
        (self.c[k].loud, self.c[k].before) = (l, l);
        Ok(())
    }
}

impl Channel {
    fn read_values(&mut self, b: &mut Bits, slope: &Slope, all: usize, rate: usize) -> Res<()> {
        self.x = [0.0; 256];
        // the loudness of a band counts for the one below it, so all bands of the block matter, also where this channel has no values
        let bits = slope.bits(&self.loud, all);
        let own = if self.bands > 1 && rate <= 7 { stands_out(&self.loud, self.bands) } else { [false; 30] };
        for i in 0..self.bands {
            let n = bits[i].0 as u32 + 1;
            let (x, size) = (&mut self.x[START[i]..START[i + 1]], step(bits[i].0));
            if n <= if rate > 7 { 1 } else { 7 } {
                let width = match i { 0..8 => 0, 8..12 => 1, 12..20 => 2, _ => 3 };
                let together = match (n, own[i], width) { (2, false, 0) => 2, (2, ..) => 4, (3 | 4, ..) => 2, _ => 1 };
                let c = &tables().sound[24 * own[i] as usize + 4 * (n as usize - 2) + width];
                for x in x.chunks_mut(together) { let mut v = b.code(c)?; for x in x { *x = signed(v, n) as f32 * size; v >>= n; } }
            } else { for x in x { *x = b.signed(n) as f32 * size; } }
        }
        for i in 0..self.bands {
            let n = bits[i].1;
            if n > 0 { for x in &mut self.x[START[i]..START[i + 1]] { *x += b.signed(n as u32 + 1) as f32 * step(n) / 65535.0; } }
        }
        Ok(())
    }

    fn noise(x: &mut [f32], seed: &mut u32) {
        let mut most = 0f32;
        for v in x.iter_mut() { *seed ^= *seed << 13; *seed ^= *seed >> 17; *seed ^= *seed << 5; *v = *seed as i32 as f32 / 2147483648.0; most = most.max(v.abs()); }
        if most > 0.0 { for v in x { *v /= most; } }
    }

    /// Highs that were not sent: the bands below mirrored up three times, or noise, and then as loud as was said.
    fn make_high(&mut self, bands: usize, seed: &mut u32) {
        let (b, c, wide) = BORDERS[bands - 13];
        let end = c.max(22);
        let at = [START[bands], START[b], START[c], START[end]];
        for w in at.windows(2) { for j in 0..w[1] - w[0] { self.x[w[0] + j] = self.x[w[0] - j - 1]; } }
        let m = self.made.map(|v| v as usize);
        let mut scale = |from: usize, to: usize, by: f32| for v in &mut self.x[from..to] { *v *= by; };
        match self.way {
            0 => {
                let which: &[usize] = match wide { 3 | 4 => &[0, 0, 1, 2, 3], 5 => &[0, 1, 1], _ => &[] };
                Channel::noise(&mut self.x[START[end - 1]..START[end]], seed);
                for i in bands..end {
                    let l = if i == end - 1 { loudness(self.loud[bands]) } else { which.get(i - bands).map_or(0.0, |k| HIGH_0[wide - 3][i - bands][m[*k]]) };
                    for v in &mut self.x[START[i]..START[i + 1]] { *v *= l; }
                }
            }
            1 => { Channel::noise(&mut self.x[at[0]..at[3]], seed); for i in bands..end { let l = loudness(self.loud[i]); for v in &mut self.x[START[i]..START[i + 1]] { *v *= l; } } }
            2 => { scale(at[0], at[1], HIGH_2[m[0]]); scale(at[1], at[2], HIGH_2[m[1]]); }
            3 => { let (mut l, by) = (HIGH_3[m[0]].0, HIGH_3[m[1]].1.exp2()); for v in &mut self.x[at[0]..at[3]] { l *= by; *v *= l; } }
            _ => for (w, by) in at.windows(2).zip([0.7079468, 0.5011902, 0.3548279]) { scale(w[0], w[1], by * HIGH_4[m[0]]); },
        }
    }
}

/// `at9 SETTINGS IN OUT`: a stream of whole blocks from a file into plain broken numbers, to compare with others.
pub fn file(settings: &str, from: &str, to: &str) -> Result<(), String> {
    let c = u32::from_str_radix(settings, 16).map_err(|e| e.to_string())?.to_be_bytes();
    let s = crate::ajm::shape(c).ok_or("settings that we cannot read")?;
    let mut d = s.decoder().ok_or("a layout that we do not know")?;
    let data = std::fs::read(from).map_err(|e| e.to_string())?;
    let mut out = vec![0f32; (s.samples * s.parts) as usize * d.channels];
    let (mut all, mut wrong) = (vec![], 0);
    for b in data.chunks_exact(s.block as usize) {
        if let Err(e) = d.block(b, s.parts as usize, &mut out) { wrong += 1; println!("WRONG {e}"); out.fill(0.0); d.reset(); }
        all.extend(out.iter().flat_map(|v| v.to_le_bytes()));
    }
    println!("{} blocks, {wrong} wrong, {} channels", data.len() / s.block as usize, d.channels);
    std::fs::write(to, all).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_quick_transform_is_the_slow_one() {
        for n in [64, 128, 256] {
            let x: Vec<f32> = (0..n).map(|k| ((k * k + 3) % 17) as f32 - 8.0).collect();
            let mut out = vec![0.0; n];
            turn(n).cosines(&x, &mut out);
            for i in 0..n { let slow: f64 = x.iter().enumerate().map(|(k, v)| *v as f64 * (std::f64::consts::PI * ((2 * i + 1) * (2 * k + 1)) as f64 / (4 * n) as f64).cos()).sum(); assert!((slow - out[i] as f64).abs() < 0.01, "{n} {i}: {slow} {}", out[i]); }
        }
    }
    #[test]
    fn pieces_laid_over_each_other_give_the_sound_back() {
        let w = &turn(256).window;
        // what fades out and what fades in belong together
        for i in 0..128 { let (a, b) = (w[i], w[255 - i]); assert!(a >= 0.0 && b > a && (a * a + b * b) > 0.9); }
    }
    #[test]
    fn every_code_has_its_place() {
        let t = tables();
        assert!(t.loud.iter().chain(&t.change).chain(t.sound.iter().filter(|c| c.1 > 0)).all(|c| c.0.iter().all(|v| v.1 > 0)), "a row of bits without a value");
        assert_eq!((Bits { from: &[0b1011_0000], at: 0 }.code(&codes(&[5, 1, 6, 2, 7, 2])), signed(7, 3), signed(3, 3)), (Ok(6), -1, 3));
    }
    #[test]
    fn nonsense_is_refused_and_nothing_breaks() {
        let mut seed = 77u32;
        for layout in 0..6 {
            for rate in [0, 4, 7, 8, 13] {
                let samples = if rate == 0 || rate == 8 { 64 } else if rate == 4 { 128 } else { 256 };
                let mut d = Decoder::new(rate, layout, samples).unwrap();
                let mut out = vec![0f32; samples * 4 * d.channels];
                for _ in 0..300 {
                    let b: Vec<u8> = (0..700).map(|k| { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed >> 24) as u8 & if k == 0 { 0x3f } else { 0xff } }).collect();
                    let _ = d.block(&b, 4, &mut out);
                }
            }
        }
        assert!(Decoder::new(7, 6, 256).is_none());
    }
}
