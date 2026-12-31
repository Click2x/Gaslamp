// SPDX-License-Identifier: GPL-3.0-or-later
//! Puts the title's textures in rows beside the drawing thread. Coming into a place, about two hundred of them are needed in one picture;
//! one after the other they held it up for 40 ms and more. The drawing thread writes down the command that copies a texture to the card and
//! leaves the bytes to these threads. They must lie there when the commands are handed over: `finish` is called before that, and helps.
//! The title may not change a texture before the card is done with the picture, so reading it a moment later gives the same.
use std::{collections::VecDeque, sync::{Arc, Condvar, Mutex}};
use crate::tile::{self, Level, Order};

const THREADS: usize = 3;
/// A piece of work is about this large. Less than `FEW` is not worth handing over.
const PIECE: usize = 256 << 10;
pub const FEW: usize = 4 << 10;

/// Part of a level: from where, how much there is, and where the rows go.
struct Job { from: usize, there: usize, order: Order, level: Level, size: u32, to: usize, len: usize }
#[derive(Default)]
struct Line { jobs: VecDeque<Job>, /** taken but not done */ busy: usize, over: bool }
#[derive(Default)]
struct Both { line: Mutex<Line>, more: Condvar, done: Condvar }
#[derive(Default)]
pub struct Crew { both: Arc<Both>, threads: Vec<std::thread::JoinHandle<()>>, handed: bool, table: Vec<u8> }

fn work(j: Job, table: &mut Vec<u8>) {
    if table.len() < j.len { table.resize(j.len, 0); }
    // SAFETY: `add` was promised that both stay until `finish` is over, and nobody else writes there
    let from = unsafe { std::slice::from_raw_parts(j.from as *const u8, j.there) };
    let rows = &mut table[..j.len];
    if tile::rows_into(from, j.order, &j.level, j.size, rows).is_none() { rows.fill(0); crate::gpu::count("pieces of textures that could not be put in rows"); }
    unsafe { std::ptr::copy_nonoverlapping(rows.as_ptr(), j.to as *mut u8, j.len) };
}

impl Crew {
    /// Hands over one level. Nothing when that is not for these threads: then the caller does it.
    /// # Safety
    /// `from` and the `level.width * level.height * size` bytes at `to` stay, and nobody else writes to them, until `finish` has come back.
    pub unsafe fn add(&mut self, from: &[u8], order: Order, level: &Level, size: u32, to: *mut u8) -> Option<()> {
        let n = size as usize;
        let row = level.width as usize * n;
        if row * (level.height as usize) < FEW || !matches!(n, 1 | 2 | 4 | 8 | 16) { return None; }
        // how many rows go together, and how many bytes they take in the title's memory
        let (step, tiles) = match order { Order::Rows => (1, level.pitch as usize * n), Order::Small { .. } => (8, (level.pitch as usize >> 3) * 64 * n), Order::Large { .. } => return None };
        if from.len() < (level.height as usize).div_ceil(step) * tiles { return None; }
        if self.threads.is_empty() { for _ in 0..THREADS { let b = self.both.clone(); self.threads.push(std::thread::spawn(move || {
            let mut table = vec![];
            let mut l = b.line.lock().unwrap();
            loop {
                if let Some(j) = l.jobs.pop_front() { l.busy += 1; drop(l); work(j, &mut table); l = b.line.lock().unwrap(); l.busy -= 1; if l.busy == 0 && l.jobs.is_empty() { b.done.notify_all(); } }
                else if l.over { return; } else { l = b.more.wait(l).unwrap(); }
            }
        })); } }
        let band = (PIECE / row.max(1)).max(1).next_multiple_of(step);
        let mut line = self.both.line.lock().unwrap();
        for y in (0..level.height as usize).step_by(band) {
            let high = band.min(level.height as usize - y);
            let part = &from[y / step * tiles..(y + high).div_ceil(step) * tiles];
            line.jobs.push_back(Job { from: part.as_ptr() as usize, there: part.len(), order, level: Level { at: 0, width: level.width, height: high as u32, pitch: level.pitch, rows: high.next_multiple_of(step) as u32, slices: 1, slice: 0 }, size, to: to as usize + y * row, len: high * row });
        }
        drop(line);
        self.handed = true;
        self.both.more.notify_all();
        Some(())
    }
    /// All that was handed over lies where it should.
    pub fn finish(&mut self) {
        if !std::mem::take(&mut self.handed) { return; }
        let _t = crate::gpu::took("waiting for textures in rows");
        let mut l = self.both.line.lock().unwrap();
        while let Some(j) = l.jobs.pop_back() { drop(l); work(j, &mut self.table); l = self.both.line.lock().unwrap(); }
        while l.busy > 0 { l = self.both.done.wait(l).unwrap(); }
    }
}
impl Drop for Crew { fn drop(&mut self) { self.both.line.lock().unwrap().over = true; self.both.more.notify_all(); for t in self.threads.drain(..) { let _ = t.join(); } } }

#[test]
fn a_crew_does_what_one_would() {
    let mut c = Crew::default();
    for round in 0..3 { for size in [1u32, 2, 4, 8, 16] { for (width, height, pitch) in [(1024, 1024, 1024), (700, 333, 704), (64, 9, 64)] { for order in [Order::Rows, Order::Small { screen: round == 1 }] {
        let l = Level { at: 0, width, height, pitch, rows: height.next_multiple_of(8), slices: 1, slice: 0 };
        let from: Vec<u8> = (0..(pitch * l.rows * size) as usize).map(|k| (k * 7919 >> 5) as u8).collect();
        let mut out = vec![0xaau8; (width * height * size) as usize + 16];
        let given = unsafe { c.add(&from, order, &l, size, out.as_mut_ptr()) }.is_some();
        assert_eq!(given, (width * height * size) as usize >= FEW);
        c.finish();
        if given { assert!(out[..out.len() - 16] == tile::rows(&from, order, &l, size).unwrap()[..], "{size} {width}x{height} {order:?}"); }
        assert!(out[out.len() - 16..] == [0xaa; 16]);
        assert!(unsafe { c.add(&from[..100], order, &l, size, out.as_mut_ptr()) }.is_none());
    } } } }
}
