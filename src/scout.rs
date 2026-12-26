// SPDX-License-Identifier: GPL-3.0-or-later
//! Looks ahead at the title's memory. Whether a block of it is still the same is asked thousands of times in each picture, and the
//! drawing thread waited for the memory each time. At the start of a picture these threads look at the blocks of the picture before
//! that have been still for long; what they have not reached yet, the drawing thread looks at itself as always.
use std::sync::{atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering::*}, mpsc::{sync_channel, SyncSender}, Arc};

/// What was found in a block, and for which picture. The lowest bit of `when`: all of the block was read.
#[derive(Default)]
struct Found { when: AtomicU32, few: AtomicU64, sum: AtomicU64 }
/// The blocks of one picture; each thread takes the next few.
struct Round { when: u32, list: Vec<(u32, bool)>, next: AtomicUsize }
pub struct Scout { found: Arc<Vec<Found>>, threads: Vec<SyncSender<Arc<Round>>> }

const THREADS: usize = 3;
const FEW: usize = 32;

impl Scout {
    /// `look`: what a block holds, by its number: a few places of it, and all of it only if asked.
    pub fn new(blocks: usize, look: impl Fn(u32, bool) -> (u64, u64) + Send + Copy + 'static) -> Scout {
        let found: Arc<Vec<Found>> = Arc::new((0..blocks).map(|_| Found::default()).collect());
        let threads = if blocks == 0 { 0 } else { THREADS };
        Scout { threads: (0..threads).map(|_| {
            let (to, from) = sync_channel::<Arc<Round>>(1);
            let found = found.clone();
            std::thread::spawn(move || for r in from { loop {
                let k = r.next.fetch_add(FEW, Relaxed);
                if k >= r.list.len() { break; }
                for &(b, all) in &r.list[k..r.list.len().min(k + FEW)] {
                    let f = &found[b as usize];
                    let (few, sum) = look(b, all);
                    // should a slow thread of the last picture write here too, what it brings is one picture old: no more than that
                    f.when.store(0, Relaxed); std::sync::atomic::fence(Release);
                    f.few.store(few, Relaxed); f.sum.store(sum, Relaxed);
                    f.when.store(r.when << 1 | all as u32, Release);
                }
            } });
            to
        }).collect(), found }
    }
    /// A new picture: these blocks will likely be asked for. A thread that is still busy with the last one is left alone.
    pub fn go(&self, when: u32, list: Vec<(u32, bool)>) {
        if list.is_empty() || self.threads.is_empty() { return; }
        let r = Arc::new(Round { when, list, next: AtomicUsize::new(0) });
        for t in &self.threads { let _ = t.try_send(r.clone()); }
    }
    /// What was found in this block for this picture: a few places, and all of it if that was asked for.
    pub fn found(&self, b: u32, when: u32) -> Option<(u64, Option<u64>)> {
        let f = self.found.get(b as usize)?;
        let w = f.when.load(Acquire);
        if w >> 1 != when & 0x7fff_ffff || w == 0 { return None; }
        let (few, sum) = (f.few.load(Relaxed), f.sum.load(Relaxed));
        std::sync::atomic::fence(Acquire);
        (f.when.load(Relaxed) == w).then_some((few, (w & 1 == 1).then_some(sum)))
    }
}
#[test]
fn what_scouts_find_belongs_to_its_picture() {
    let s = Scout::new(1000, |b, all| (b as u64 * 3, if all { b as u64 * 7 } else { 0 }));
    for when in 1..200u32 {
        s.go(when, (0..900).map(|b| (b, b % 32 == when % 32)).collect());
        let t = std::time::Instant::now(); let mut seen = 0;
        while seen < 900 && t.elapsed().as_secs() < 5 { seen = 0; for b in 0..900 { if let Some((few, sum)) = s.found(b, when) { assert!(few == b as u64 * 3 && sum == (b % 32 == when % 32).then_some(b as u64 * 7)); seen += 1; } } }
        assert!(seen == 900 && s.found(950, when).is_none() && s.found(5, when + 1).is_none());
    }
}
