// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads the programs of the console's graphics processor. Source: AMD, Sea Islands Series Instruction Set Architecture, 1.3.

/// Where a value comes from or goes to, as the instruction words number it: 0-103 scalar, 106 VCC, 124 M0, 126 EXEC,
/// 128-208 whole numbers, 240-247 fractions, 255 the word that follows, 256 and more vector registers.
pub type Reg = u16;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    Sop2(u8), Sopk(u8), Sop1(u8), Sopc(u8), Sopp(u8),
    /// what one of several programs in one leaves for the next (`shade::strip`): 0 and 1 a point's numbers, written and read; 2 and 3 those of the corners
    Lap(u8),
    /// scalar load: number, `at`: first register of the address or description; `imm` in bytes, or `src[0]`
    Smrd(u8),
    Vop2(u8), Vop1(u8), Vopc(u8), Vop3(u16),
    /// channel and attribute in imm
    Interp(u8),
    /// dst: data, src: address, src2: offset; `at`: description, `imm`: offset
    Buffer(u8), Typed(u8), Image(u8), Share(u8), Export(u8), Flat(u8),
}
#[derive(Clone, Copy, Debug)]
pub struct Ins { pub place: u32, pub what: Do, pub dst: Reg, pub src: [Reg; 3], pub at: Reg, pub at2: Reg, pub imm: u32, pub lit: u32, pub flags: u32, /** where the condition of a compare or a carry goes */ pub carry: Reg }
pub const NEG: u32 = 0; // three bits
pub const ABS: u32 = 3; // three bits
pub const CLAMP: u32 = 1 << 6;
pub const OMOD: u32 = 7; // two bits
pub const OFFEN: u32 = 1 << 12;
pub const IDXEN: u32 = 1 << 13;
pub const GLC: u32 = 1 << 14;
pub const DA: u32 = 1 << 15;
pub const COMPRESSED: u32 = 1 << 10;
pub const LAST: u32 = 1 << 11;
pub const VCC: Reg = 106;
pub const EXEC: Reg = 126;
pub const SECOND: Reg = 80;

/// The instructions up to the end, or up to the return from a part that was called.
pub fn read(code: impl Fn(usize) -> u32) -> Result<Vec<Ins>, String> {
    let (mut o, mut i, mut far) = (vec![], 0usize, 0usize);
    loop {
        if i > 0x8000 { return Err("a graphics program has no end".into()); }
        let (x, y) = (code(i), code(i + 1));
        let mut n = Ins { place: i as u32, what: Do::Sopp(0), dst: 0, src: [0; 3], at: 0, at2: 0, imm: 0, lit: y, flags: 0, carry: VCC };
        let mut k = 1;
        let r = |x: u32, by: u32, m: u32| (x >> by & m) as Reg;
        let mut scalar = |v: Reg| { if v == 255 { k = 2; } v };
        if x >> 23 == 0x17f { n.what = Do::Sopp((x >> 16 & 127) as u8); n.imm = x & 0xffff; }
        else if x >> 23 == 0x17e { n.what = Do::Sopc((x >> 16 & 127) as u8); n.src = [scalar(r(x, 0, 255)), scalar(r(x, 8, 255)), 0]; }
        else if x >> 23 == 0x17d { n.what = Do::Sop1((x >> 8 & 255) as u8); n.dst = r(x, 16, 127); n.src[0] = scalar(r(x, 0, 255)); }
        else if x >> 28 == 0xb { n.what = Do::Sopk((x >> 23 & 31) as u8); n.dst = r(x, 16, 127); n.imm = x as u16 as i16 as i32 as u32; if x >> 23 & 31 == 21 { k = 2; } }
        else if x >> 30 == 2 { n.what = Do::Sop2((x >> 23 & 127) as u8); n.dst = r(x, 16, 127); n.src = [scalar(r(x, 0, 255)), scalar(r(x, 8, 255)), 0]; }
        else if x >> 27 == 0x18 {
            n.what = Do::Smrd((x >> 22 & 31) as u8); n.dst = r(x, 15, 127); n.at = r(x, 9, 63) * 2;
            if x >> 8 & 1 == 1 { n.imm = (x & 255) * 4; n.src[0] = 128; } else if x & 255 == 255 { n.imm = y.wrapping_mul(4); n.src[0] = 128; k = 2; } else { n.src[0] = r(x, 0, 255); }
        }
        else if x >> 25 == 0x3f { n.what = Do::Vop1((x >> 9 & 255) as u8); n.dst = r(x, 17, 255); n.src[0] = scalar(r(x, 0, 511)); }
        else if x >> 25 == 0x3e { n.what = Do::Vopc((x >> 17 & 255) as u8); n.dst = VCC; n.src = [scalar(r(x, 0, 511)), r(x, 9, 255) + 256, 0]; }
        else if x >> 31 == 0 {
            let op = (x >> 25 & 63) as u8;
            n.what = Do::Vop2(op); n.dst = r(x, 17, 255); n.src = [scalar(r(x, 0, 511)), r(x, 9, 255) + 256, VCC]; if op == 1 || op == 2 { n.src[1] = r(x, 9, 255); } // the number of a lane is a scalar
            if op == 0x20 || op == 0x21 { k = 2; }
        }
        else if x >> 26 == 0x32 { n.what = Do::Interp((x >> 16 & 3) as u8); n.dst = r(x, 18, 255); n.src[0] = r(x, 0, 255); n.imm = x >> 8 & 0xff; }
        else {
            k = 2;
            match x >> 26 {
                0x34 => {
                    let op = x >> 17 & 511;
                    let carries = matches!(op, 0x125..=0x12a | 0x16d | 0x16e | 0x176 | 0x177);
                    n.what = match op { 0..=0xff => Do::Vopc(op as u8), 0x100..=0x13f => Do::Vop2((op - 0x100) as u8), 0x180.. => Do::Vop1((op - 0x180) as u8), _ => Do::Vop3(op as u16) };
                    n.dst = r(x, 0, 255); n.src = [r(y, 0, 511), r(y, 9, 511), r(y, 18, 511)];
                    n.flags = y >> 29 | (y >> 27 & 3) << OMOD;
                    if carries { n.carry = r(x, 8, 127); } else { n.flags |= (x >> 8 & 7) << ABS | (x >> 11 & 1) << 6; }
                }
                f @ (0x38 | 0x3a) => {
                    n.what = if f == 0x38 { Do::Buffer((x >> 18 & 127) as u8) } else { Do::Typed((x >> 16 & 7) as u8) };
                    n.dst = r(y, 8, 255); n.src = [r(y, 0, 255), r(y, 24, 255), 0]; n.at = r(y, 16, 31) * 4; n.imm = x & 0xfff;
                    n.flags = x & (OFFEN | IDXEN | GLC);
                    if f == 0x3a { n.lit = x >> 19 & 127; } // data form, number form
                }
                0x3c => { n.what = Do::Image((x >> 18 & 127) as u8); n.dst = r(y, 8, 255); n.src[0] = r(y, 0, 255); n.at = r(y, 16, 31) * 4; n.at2 = r(y, 21, 31) * 4; n.imm = x >> 8 & 15; n.flags = (x >> 14 & 1) << 15 | (x >> 13 & 1) << 14; }
                0x3e => { n.what = Do::Export((x >> 4 & 63) as u8); n.imm = x & 15; n.lit = y; n.flags = x & (COMPRESSED | LAST | 1 << 12); }
                0x36 => { n.what = Do::Share((x >> 18 & 255) as u8); n.dst = r(y, 24, 255); n.src = [r(y, 0, 255), r(y, 8, 255), r(y, 16, 255)]; n.imm = x & 0xffff; n.flags = (x >> 17 & 1) << 1; }
                0x37 => { n.what = Do::Flat((x >> 18 & 127) as u8); n.dst = r(y, 24, 255); n.src = [r(y, 0, 255), r(y, 8, 255), 0]; }
                _ => return Err(format!("a word that is no graphics instruction: {x:#x} at {:#x}", i * 4)),
            }
        }
        if let Do::Sopp(2 | 4..=9) = n.what { far = far.max(target(&n) as usize); }
        let end = matches!(n.what, Do::Sopp(1)) || matches!(n.what, Do::Sop1(0x20));
        o.push(n);
        i += k;
        if end && i > far { return Ok(o); }
    }
}
/// Where a jump leads.
pub fn target(n: &Ins) -> u32 { (n.place as i32 + 1 + n.imm as u16 as i16 as i32).max(0) as u32 }

/// Where a scalar register's value comes from, as far as it can be followed: what the title set, or memory it points to.
#[derive(Clone, Debug, PartialEq)]
pub enum From { Unknown, User(u16), Value(u32), /** address: its two halves, mask of the upper one, bytes further */ Memory(Box<(From, From, u32)>, u32) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Use { Buffer, Image, Store, Sampler }
#[derive(Clone, Debug)]
pub struct Need { pub kind: Use, pub from: Vec<From> }

/// Words a program loads from a place that is known before it runs: they are handed to it with our own numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct Fixed { pub base: Box<(From, From, u32)>, pub off: u32, pub words: u32, /** where they begin among all such words */ pub slot: u32 }
fn known(f: &From) -> bool { match f { From::Unknown => false, From::Memory(b, _) => known(&b.0) && known(&b.1), _ => true } }

/// Which buffers a vertex program only reads at the number of the corner, as that came in (vector register 0).
pub fn by_corner(code: &[Ins], which: &[[usize; 2]], count: usize) -> Vec<bool> {
    let mut o = vec![None; count];
    let mut fresh = true;
    for (n, w) in code.iter().zip(which) {
        match n.what {
            Do::Buffer(_) | Do::Typed(_) => { if let Some(x) = o.get_mut(w[0]) { let fits = fresh && matches!(n.what, Do::Buffer(0..=3) | Do::Typed(0..=3)) && n.flags & (IDXEN | OFFEN) == IDXEN && n.src[0] == 0 && n.src[1] == 128 && n.imm < 256; *x = Some(x.unwrap_or(true) && fits); } fresh &= n.dst != 0; }
            Do::Smrd(_) | Do::Sop1(_) | Do::Sop2(_) | Do::Sopk(_) => {}
            Do::Sopp(2 | 4..=9) => fresh = false,
            Do::Sopp(_) => {}
            // whatever else may write it, whichever way its numbers are kept
            _ => fresh &= n.dst != 0,
        }
    }
    o.into_iter().map(|x| x == Some(true)).collect()
}
/// Follows the scalar registers and finds each description of a buffer, picture or sampler that is used. `which[i]`: the
/// places in the list for instruction i; for a load of fixed words their slot.
pub fn needs(code: &[Ins]) -> (Vec<Need>, Vec<[usize; 2]>, Vec<Fixed>) { needs_of(code, false) }
/// The same for two programs in one (`shade::disc`): what the second one is given stands from `SECOND` on.
pub fn needs_of(code: &[Ins], two: bool) -> (Vec<Need>, Vec<[usize; 2]>, Vec<Fixed>) {
    let mut fixed: Vec<Fixed> = vec![];
    let mut aside: std::collections::HashMap<(Reg, Reg), (From, bool)> = Default::default(); // scalars put aside in lanes of vector registers
    // Registers are followed from top to bottom. Where ways of the program meet, one may hold another value than that: then it is
    // not sure, and nothing is loaded for the program with it.
    let mut sure = vec![true; 128];
    let mut meet: Vec<(u32, Vec<From>, Vec<bool>)> = vec![];
    let jump = |n: &Ins| matches!(n.what, Do::Sopp(2 | 4..=9));
    let written = |n: &Ins| -> std::ops::Range<usize> { let d = n.dst as usize; let k = match n.what { Do::Smrd(op) => 1usize << (op & 7).min(4), Do::Sop1(_) | Do::Sop2(_) => 2, Do::Sopk(_) | Do::Vop1(2) | Do::Vop2(1) => 1, Do::Vopc(_) => 2, _ => 0 }; if d < 128 { d..(d + k).min(128) } else { 0..0 } };
    let mut now: Vec<From> = (0..128).map(|i| if i < 16 || two && (SECOND..SECOND + 16).contains(&i) { From::User(i) } else { From::Unknown }).collect();
    let (mut list, mut which): (Vec<Need>, Vec<[usize; 2]>) = (vec![], vec![]);
    let get = |now: &[From], r: Reg, lit: u32| match r { 0..=127 => now[r as usize].clone(), 128..=192 => From::Value(r as u32 - 128), 193..=208 => From::Value((192 - r as i32) as u32), 255 => From::Value(lit), _ => From::Unknown };
    // Behind a jump that is always taken, and behind an end, nothing arrives from above: what holds there is what held where it is jumped from.
    // Read on from above, the second half of an if and else took a register that only the first half had written over: the place of the bones
    // of one picture ago was not found, and cape and straps of the hunter were see-through in the title's blur.
    let mut over = false;
    for n in code {
        if over { if let Some(m) = meet.iter().find(|m| m.0 == n.place) { (now, sure) = (m.1.clone(), m.2.clone()); } }
        over = matches!(n.what, Do::Sopp(1 | 2));
        for (_, f, s) in meet.iter().filter(|m| m.0 == n.place) { for r in 0..128 { if !s[r] || f[r] != now[r] { sure[r] = false; } } }
        for b in code.iter().filter(|b| b.place >= n.place && jump(b) && target(b) == n.place) { for m in code.iter().filter(|m| m.place >= n.place && m.place <= b.place) { for r in written(m) { sure[r] = false; } } }
        if jump(n) && target(n) > n.place { meet.push((target(n), now.clone(), sure.clone())); }
        let from_sure = match n.what { Do::Smrd(_) => sure[n.at as usize & 127] && sure[(n.at as usize + 1) & 127] && (n.src[0] > 127 || sure[n.src[0] as usize]), Do::Sop1(3 | 4) => n.src[0] > 126 || sure[n.src[0] as usize] && (n.what == Do::Sop1(3) || sure[n.src[0] as usize + 1]), _ => true };
        for r in written(n) { sure[r] = from_sure; }
        let mut w = [usize::MAX; 2];
        let mut need = |now: &[From], kind: Use, at: Reg, words: usize| {
            let from: Vec<From> = (0..words).map(|i| now.get(at as usize + i).cloned().unwrap_or(From::Unknown)).collect();
            list.iter().position(|x: &Need| x.kind == kind && x.from == from).unwrap_or_else(|| { list.push(Need { kind, from }); list.len() - 1 })
        };
        match n.what {
            Do::Smrd(op @ (0..=4 | 8..=12)) => {
                let words = 1u16 << (op & 7);
                let mask = if op >= 8 { 0xffff } else { u32::MAX };
                let base = Box::new((now[n.at as usize].clone(), now[n.at as usize + 1].clone(), mask));
                let far = match get(&now, n.src[0], n.lit) { From::Value(v) => Some(v), _ => None };
                if let Some(v) = far { if from_sure && known(&base.0) && known(&base.1) {
                    let (off, words) = (v.wrapping_add(n.imm), words as u32);
                    let slot = fixed.iter().find(|f: &&Fixed| f.base == base && f.off == off && f.words == words).map(|f| f.slot);
                    let next = fixed.last().map_or(0, |f| f.slot + f.words);
                    if slot.is_none() { fixed.push(Fixed { base: base.clone(), off, words, slot: next }); }
                    w[0] = slot.unwrap_or(next) as usize;
                } }
                for i in 0..words.min(128 - n.dst) { now[(n.dst + i) as usize] = match far { Some(v) => From::Memory(base.clone(), v + n.imm + 4 * i as u32), None => From::Unknown }; }
            }
            Do::Sop1(3) => now[n.dst as usize] = get(&now, n.src[0], n.lit),
            Do::Sop1(4) => for i in 0..2 { now[(n.dst + i) as usize & 127] = if n.src[0] < 127 { now[(n.src[0] + i) as usize].clone() } else { From::Unknown }; },
            Do::Sop1(_) | Do::Sop2(_) => { now[n.dst as usize] = From::Unknown; if n.dst < 127 && wide(n.what) { now[n.dst as usize + 1] = From::Unknown; } }
            Do::Sopk(0) => now[n.dst as usize] = From::Value(n.imm),
            Do::Sopk(2 | 15 | 16) => now[n.dst as usize] = From::Unknown,
            Do::Vop2(2) => { aside.insert((n.dst, n.src[1]), (get(&now, n.src[0], n.lit), n.src[0] > 127 || sure[n.src[0] as usize])); }
            Do::Vop2(1) if n.dst < 128 => { let v = aside.get(&(n.src[0].wrapping_sub(256), n.src[1])).cloned().unwrap_or((From::Unknown, false)); sure[n.dst as usize] = v.1; now[n.dst as usize] = v.0; }
            Do::Vop1(2) | Do::Vop2(1) => if n.dst < 128 { now[n.dst as usize] = From::Unknown },
            Do::Vopc(_) => if n.dst < 127 { now[n.dst as usize] = From::Unknown; now[n.dst as usize + 1] = From::Unknown; },
            Do::Buffer(0..=64) | Do::Typed(_) => w[0] = need(&now, Use::Buffer, n.at, 4),
            Do::Image(op) => {
                w[0] = need(&now, if op == 8 || op == 9 || (15..=31).contains(&op) { Use::Store } else { Use::Image }, n.at, 8);
                if op >= 32 { w[1] = need(&now, Use::Sampler, n.at2, 4); }
            }
            _ => {}
        }
        which.push(w);
    }
    (list, which, fixed)
}
fn wide(w: Do) -> bool { match w { Do::Sop2(o) => matches!(o, 11 | 15 | 17 | 19 | 21 | 23 | 25 | 27 | 29 | 31 | 33 | 35 | 37 | 41 | 42), Do::Sop1(o) => matches!(o, 4 | 6 | 8 | 10 | 12 | 28 | 30 | 31 | 33 | 36..=43 | 45), _ => false } }

/// The value behind it, now. `read` reads the title's memory, 0 where there is none.
pub fn value(f: &From, user: &[u32], read: &impl Fn(u64) -> u32) -> Option<u32> {
    Some(match f {
        From::Unknown => return None,
        From::User(i) => user[*i as usize],
        From::Value(v) => *v,
        From::Memory(b, off) => { let at = ((value(&b.1, user, read)? & b.2) as u64) << 32 | value(&b.0, user, read)? as u64; read((at & !3) + *off as u64) }
    })
}

/// A lamp in a program that lights: where the way from the point to the lamp is worked out (instruction and register of each part),
/// and the instruction that fades it with the distance: distance times distance times one over reach times reach, held between 0 and 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp { pub way: [usize; 3], pub fade: usize, pub base: Reg }
/// Finds them by their pattern: a record of four scalars, place and one over reach squared. All four come from one load, and nothing wrote to them
/// since: other programs hold a gloss times 16 between 0 and 1 with a number that lies behind three used ones, and the cobwebs of the Lecture
/// Building shone where that was made 1.
pub fn lamps(code: &[Ins]) -> Vec<Lamp> {
    let (mut last, mut found): (std::collections::HashMap<Reg, usize>, Vec<Lamp>) = Default::default();
    let scalar = |r: Reg| r < 104;
    let mut from = [usize::MAX; 104]; // which instruction wrote each scalar last
    for (k, n) in code.iter().enumerate() {
        let many = match n.what { Do::Smrd(op) => 1 << (op & 7).min(4), Do::Sop1(_) | Do::Sop2(_) => 1 + wide(n.what) as usize, Do::Sopk(o) if !(3..=14).contains(&o) => 1, _ => 0 };
        for r in from.iter_mut().skip(n.dst as usize).take(many) { *r = k; }
        match n.what {
            // scalar minus something, or something times a number plus scalar
            Do::Vop3(0x140 | 0x141 | 0x14b) if scalar(n.src[2]) => { last.insert(n.src[2], k); }
            Do::Vop2(4) if scalar(n.src[0]) => { last.insert(n.src[0], k); }
            Do::Vop2(5) if scalar(n.src[1]) => { last.insert(n.src[1], k); }
            Do::Vop2(7 | 8) if n.flags & CLAMP != 0 => {
                let r = if scalar(n.src[0]) { n.src[0] } else { n.src[1] };
                if !scalar(r) || r < 3 { continue; }
                let load = from[r as usize];
                if load == usize::MAX || !matches!(code[load].what, Do::Smrd(_)) || from[r as usize - 3..r as usize].iter().any(|f| *f != load) { continue; }
                if let (Some(x), Some(y), Some(z)) = (last.get(&(r - 3)), last.get(&(r - 2)), last.get(&(r - 1))) { if [x, y, z].iter().any(|x| **x < load) { continue; } found.push(Lamp { way: [*x, *y, *z], fade: k, base: r - 3 }); }
            }
            _ => {}
        }
    }
    found
}

/// Where a program's lamps stand among the words loaded for it: place and one over reach squared, then the colour.
pub fn lamps_given(code: &[Ins], which: &[[usize; 2]], fixed: &[Fixed]) -> Vec<(usize, usize)> {
    lamps(code).iter().filter_map(|l| {
        let (n, w) = code.iter().zip(which).take(l.fade).rev().find(|(n, _)| matches!(n.what, Do::Smrd(op) if n.dst <= l.base && l.base + 4 <= n.dst + (1 << (op & 7).min(4))))?;
        let f = fixed.iter().find(|f| f.slot as usize == w[0])?;
        let off = f.off + 4 * (l.base - n.dst) as u32;
        let c = fixed.iter().find(|c| c.base == f.base && c.off <= off + 16 && off + 28 <= c.off + 4 * c.words)?;
        Some(((f.slot + (off - f.off) / 4) as usize, (c.slot + (off + 16 - c.off) / 4) as usize))
    }).collect()
}

#[cfg(test)]
mod lamp_tests {
    use super::*;
    /// Over the programs a run kept with BB_LOOK=logs/look2; without them nothing is looked at.
    #[test]
    fn the_other_half_of_an_if() {
        // if: s0..s7 are loaded over, and past the end; else: a list is loaded from what s6 held before all this
        let code = [0xbf85_0002u32, 0xc0c0_0700, 0xbf82_0003, 0xc080_070c, 0xebf32000, 0x80001c00, 0xbf81_0000];
        let (list, _, _) = needs(&read(|i| code.get(i).copied().unwrap_or(0xbf81_0000)).unwrap());
        let From::Memory(base, off) = &list[0].from[0] else { panic!("{list:?}") };
        assert!(base.0 == From::User(6) && base.1 == From::User(7) && *off == 0x30, "{list:?}");
    }
    #[test]
    fn lists_read_at_the_number_of_the_corner() {
        // list s4 at v0; list s8 at v1; then v0 is written; list s12 at v0
        let code = [0xe000_2000u32, 0x8001_0400, 0xe000_2000, 0x8002_0501, 0x7e00_0280, 0xe000_2000, 0x8003_0600, 0xbf81_0000];
        let code = read(|i| code.get(i).copied().unwrap_or(0xbf81_0000)).unwrap();
        let (list, which, _) = needs(&code);
        assert_eq!(list.iter().map(|n| n.from[0].clone()).collect::<Vec<_>>(), [From::User(4), From::User(8), From::User(12)]);
        assert_eq!(by_corner(&code, &which, 3), [true, false, false]);
    }
    #[test]
    fn a_lamp_comes_from_one_load() {
        // four words into s4..s7; the way: s4..s6 minus v1; v2 times s7, held between 0 and 1. Then the same after s7 was written over
        let way = [0x0802_0204u32, 0x0802_0205, 0x0802_0206];
        let fade = [0xd210_0802u32, 0x0000_0f02];
        let load = 0xc282_0100u32;
        let all = |over: bool| { let mut c = vec![load]; c.extend(way); if over { c.push(0xbe87_0390); } c.extend(fade); lamps(&read(|i| c.get(i).copied().unwrap_or(0xbf81_0000)).unwrap()) };
        assert_eq!((all(false).iter().map(|l| (l.base, l.way, l.fade)).collect::<Vec<_>>(), all(true).len()), (vec![(4, [1, 2, 3], 4)], 0));
    }
    #[test]
    fn lamps_of_kept_programs() {
        let Ok(all) = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/logs/look2")) else { return };
        for e in all.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if !name.starts_with("Pixel_10d1c") || !name.ends_with(".bin") { continue; }
            let b = std::fs::read(e.path()).unwrap();
            let Ok(code) = read(|i| b.get(4 * i..4 * i + 4).map_or(0xbf81_0000, |w| u32::from_le_bytes(w.try_into().unwrap()))) else { continue };
            let (_, which, fixed) = needs(&code);
            assert_eq!(lamps_given(&code, &which, &fixed).len(), lamps(&code).len(), "{name}");
            let clamps = code.iter().filter(|n| matches!(n.what, Do::Vop2(7 | 8)) && n.flags & CLAMP != 0).count();
            println!("LAMPS {name} {} of {clamps} clamped, scalars {:?}", lamps(&code).len(), lamps(&code).iter().map(|l| l.base).collect::<Vec<_>>());
        }
    }
}
