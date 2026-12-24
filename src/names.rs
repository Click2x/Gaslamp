// SPDX-License-Identifier: GPL-3.0-or-later
//! The program asks for functions by a hash of their names. From a list of names we know, this finds which is meant.
use std::collections::HashMap;

pub fn sha1(message: &[u8]) -> [u8; 20] {
    let mut h = [0x67452301u32, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    let mut m = message.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 { m.push(0); }
    m.extend((message.len() as u64 * 8).to_be_bytes());
    for block in m.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..80 {
            w[i] = if i < 16 { u32::from_be_bytes(block[4 * i..4 * i + 4].try_into().unwrap()) } else { (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1) };
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, w) in w.iter().enumerate() {
            let (f, k) = match i / 20 { 0 => (b & c | !b & d, 0x5a827999), 1 => (b ^ c ^ d, 0x6ed9eba1), 2 => (b & c | b & d | c & d, 0x8f1bbcdc), _ => (b ^ c ^ d, 0xca62c1d6u32) };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*w);
            (e, d, c, b, a) = (d, c, b.rotate_left(30), a, t);
        }
        for (h, v) in h.iter_mut().zip([a, b, c, d, e]) { *h = h.wrapping_add(v); }
    }
    let mut out = [0; 20];
    for (o, h) in out.chunks_exact_mut(4).zip(h) { o.copy_from_slice(&h.to_be_bytes()); }
    out
}

/// The hash as it stands in a program: eight bytes of a SHA-1 over the name and a fixed ending, written in 64 signs.
pub fn hash(name: &str) -> String {
    const ENDING: [u8; 16] = [0x51, 0x8d, 0x64, 0xa6, 0x35, 0xde, 0xd8, 0xc1, 0xe6, 0xb0, 0x39, 0xb1, 0xc3, 0xe5, 0x52, 0x30];
    const SIGNS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+-";
    let s = sha1(&[name.as_bytes(), &ENDING].concat());
    let v = u64::from_le_bytes(s[..8].try_into().unwrap());
    let mut out: String = (0..10).map(|i| SIGNS[(v >> (58 - 6 * i) & 63) as usize] as char).collect();
    out.push(SIGNS[((v & 15) << 2) as usize] as char);
    out
}

pub fn known() -> HashMap<String, &'static str> { include_str!("names.txt").split_whitespace().map(|n| (hash(n), n)).collect() }
