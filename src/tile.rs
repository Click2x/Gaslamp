// SPDX-License-Identifier: GPL-3.0-or-later
//! How pictures lie in the console's memory: in rows, or in tiles of 8 by 8. This puts them into rows for the graphics card.
//! Source for the order inside a tile: AMD's documents of the register "tile mode" and tests with the title's own pictures.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Order { Rows, /** tiles one after the other; for pictures only read, or for the screen */ Small { screen: bool }, /** tiles spread over the memory's channels */ Large { screen: bool, depth: bool } }

/// The 32 tile modes of the console, as far as they are known here.
pub fn order(mode: u32) -> Option<Order> {
    Some(match mode { 8 => Order::Rows, 0..=4 => Order::Large { screen: false, depth: true }, 5 => Order::Small { screen: false }, 9 => Order::Small { screen: true }, 10 | 11 => Order::Large { screen: true, depth: false }, 13 => Order::Small { screen: false }, 14 => Order::Large { screen: false, depth: false }, _ => return None })
}

/// The number of a piece inside its tile. `size`: bytes of a piece.
pub fn inside(x: u32, y: u32, size: u32, screen: bool) -> u32 {
    let (a, b) = (|k: u32| x >> k & 1, |k: u32| y >> k & 1);
    let bits = if !screen { [a(0), b(0), a(1), b(1), a(2), b(2)] } else { match size {
        1 => [a(0), a(1), a(2), b(1), b(0), b(2)], 2 => [a(0), a(1), a(2), b(0), b(1), b(2)], 4 => [a(0), a(1), b(0), a(2), b(1), b(2)], 8 => [a(0), b(0), a(1), a(2), b(1), b(2)], _ => [b(0), a(0), a(1), a(2), b(1), b(2)] } };
    bits.iter().enumerate().fold(0, |n, (k, v)| n | v << k)
}

/// One level of a picture. All in pieces: a piece is a point, or a block of a compressed picture.
#[derive(Clone, Copy, Debug)]
pub struct Level { pub at: u64, pub width: u32, pub height: u32, /** pieces from one row to the next in memory */ pub pitch: u32, pub rows: u32, /** slices of this level, and bytes from one to the next */ pub slices: u32, pub slice: u64 }

/// Where each level lies, and how large all is. Sizes in points; `side`: points along a piece. All slices of a level come before
/// the next level. Not yet seen with the title's own pictures: that slices are filled up to a power of two when there are levels.
pub fn levels(order: Order, (width, height, pitch): (u32, u32, u32), side: u32, count: u32, size: u32, (layers, depth): (u32, u32)) -> (Vec<Level>, u64) {
    let (mut o, mut at) = (vec![], 0u64);
    for k in 0..count {
        let (w, h) = ((width >> k).max(1).div_ceil(side), (height >> k).max(1).div_ceil(side));
        // smaller levels are made of the first one's size as a power of two
        let base = if k == 0 { pitch } else { (pitch.next_power_of_two() >> k).max(1) }.div_ceil(side);
        let tall = if k == 0 { h } else { (height.next_power_of_two() >> k).max(1).div_ceil(side) };
        let slices = if depth > 1 { (depth >> k).max(1) } else { layers };
        let held = if count > 1 { slices.next_power_of_two() } else { slices };
        let (p, r) = match order { Order::Rows => (base.next_multiple_of((64 / size).max(8)), tall), _ => (base.next_multiple_of(8), tall.next_multiple_of(8)) };
        let slice = (p as u64 * r as u64 * size as u64).next_multiple_of(256);
        o.push(Level { at, width: w, height: h, pitch: p, rows: r, slices, slice });
        at += slice * held as u64;
    }
    (o, at)
}

/// Puts one level into rows without gaps. Nothing when the memory is too short or the order is not written yet.
pub fn rows(from: &[u8], order: Order, l: &Level, size: u32) -> Option<Vec<u8>> {
    let n = size as usize;
    let mut out = vec![0u8; l.width as usize * l.height as usize * n];
    match order {
        Order::Rows => for y in 0..l.height as usize { let a = y * l.pitch as usize * n; out[y * l.width as usize * n..][..l.width as usize * n].copy_from_slice(from.get(a..a + l.width as usize * n)?); },
        Order::Small { screen } => {
            let place: Vec<usize> = (0..64).map(|k| inside(k & 7, k >> 3, size, screen) as usize * n).collect();
            for y in 0..l.height as usize {
                for x in 0..l.width as usize {
                    let tile = ((y >> 3) * (l.pitch as usize >> 3) + (x >> 3)) * 64 * n;
                    let a = tile + place[(y & 7) << 3 | x & 7];
                    out[(y * l.width as usize + x) * n..][..n].copy_from_slice(from.get(a..a + n)?);
                }
            }
        }
        Order::Large { .. } => return None,
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_tile_becomes_rows() {
        let l = Level { at: 0, width: 16, height: 8, pitch: 16, rows: 8, slices: 1, slice: 128 };
        let mut m = vec![0u8; 16 * 8];
        for y in 0..8u32 { for x in 0..16u32 { m[((x >> 3) * 64 + inside(x & 7, y, 1, false)) as usize] = (y * 16 + x) as u8; } }
        assert_eq!(rows(&m, Order::Small { screen: false }, &l, 1).unwrap(), (0..128).collect::<Vec<u8>>());
        let all: std::collections::HashSet<u32> = (0..64).map(|k| inside(k & 7, k >> 3, 4, true)).collect();
        assert_eq!((all.len(), inside(3, 5, 1, false)), (64, 0b100111));
        assert_eq!(levels(Order::Small { screen: false }, (1024, 1024, 1024), 4, 3, 16, (1, 1)).1, (65536 + 16384 + 4096) * 16);
        // a pressed picture whose size is no power of two: 25 blocks wide, then 13 (50 points), then 7 (25 points)
        let l = levels(Order::Small { screen: false }, (100, 100, 100), 4, 3, 16, (1, 1)).0;
        assert_eq!(l.iter().map(|l| l.width).collect::<Vec<_>>(), [25, 13, 7]);
        // a body of 16 by 16 by 16 has fewer slices in its smaller levels
        let (l, all) = levels(Order::Small { screen: false }, (16, 16, 16), 1, 2, 4, (1, 16));
        assert_eq!((l[1].at, l[1].slices, all), (16 * 1024, 8, 16 * 1024 + 8 * 256));
    }
}
