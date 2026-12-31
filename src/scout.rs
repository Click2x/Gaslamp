// SPDX-License-Identifier: GPL-3.0-or-later
//! Fetches the title's memory ahead of the drawing thread. Whether a block of it is still the same is asked thousands of times in each
//! picture, and the drawing thread waited for the memory each time. At the start of a picture these threads read the places of the blocks
//! asked for in the picture before; they are then in the processor's own memory when the drawing thread looks.
//! They never say that a block is still the same: the title writes while a picture is drawn, so only a look at the moment of the draw
//! counts. But the drawing thread looks at a few places only, and they read every eighth block whole: `sum` lets it doubt.
//! (On 25 Dec 2026 their answers were used for an hour: 3 of 1.6 million were too old, and an object stood in front of the camera once.)
use std::sync::{atomic::{AtomicU64, AtomicUsize, Ordering::*}, mpsc::{sync_channel, SyncSender}, Arc};

/// The blocks of one picture; each thread takes the next few.
struct Round { when: u64, list: Vec<(u32, bool)>, next: AtomicUsize }
pub struct Scout { sums: Arc<Vec<[AtomicU64; 2]>>, threads: Vec<SyncSender<Arc<Round>>> }

const THREADS: usize = 3;
const FEW: usize = 32;

impl Scout {
    /// `look`: reads a block, by its number: a few places of it, or all of it, and then gives its sum.
    pub fn new(blocks: usize, look: impl Fn(u32, bool) -> Option<u64> + Send + Copy + 'static) -> Scout {
        let sums: Arc<Vec<[AtomicU64; 2]>> = Arc::new((0..blocks).map(|_| [AtomicU64::new(0), AtomicU64::new(0)]).collect());
        let threads = if blocks == 0 { 0 } else { THREADS };
        Scout { threads: (0..threads).map(|_| {
            let (to, from) = sync_channel::<Arc<Round>>(1);
            let sums = sums.clone();
            std::thread::spawn(move || for r in from { loop {
                let k = r.next.fetch_add(FEW, Relaxed);
                if k >= r.list.len() { break; }
                for &(b, all) in &r.list[k..r.list.len().min(k + FEW)] { if let Some(s) = look(b, all) { let o = &sums[b as usize]; o[0].store(s, Relaxed); o[1].store(r.when, Release); } }
            } });
            to
        }).collect(), sums }
    }
    /// What all of this block came to when one of them last read it whole, and for which picture that was; zeros when none has.
    pub fn sum(&self, b: u64) -> (u64, u64) { self.sums.get(b as usize).map_or((0, 0), |s| { let when = s[1].load(Acquire); (s[0].load(Relaxed), when) }) }
    pub fn any(&self) -> bool { !self.threads.is_empty() }
    /// A new picture: these blocks will likely be asked for. A thread that is still busy with the last one is left alone.
    pub fn go(&self, when: u64, list: Vec<(u32, bool)>) {
        if list.is_empty() || self.threads.is_empty() { return; }
        let r = Arc::new(Round { when, list, next: AtomicUsize::new(0) });
        for t in &self.threads { let _ = t.try_send(r.clone()); }
    }
}
#[test]
fn scouts_look_at_each_block_once() {
    static SEEN: [std::sync::atomic::AtomicU32; 900] = [const { std::sync::atomic::AtomicU32::new(0) }; 900];
    let s = Scout::new(1000, |b, all| { SEEN[b as usize].fetch_add(1 + all as u32, Relaxed); all.then_some(b as u64 + 1) });
    s.go(7, (0..900).map(|b| (b, b % 3 == 0)).collect());
    let t = std::time::Instant::now();
    while t.elapsed().as_secs() < 5 && !SEEN.iter().enumerate().all(|(b, n)| n.load(Relaxed) == 1 + (b % 3 == 0) as u32) { std::thread::yield_now(); }
    assert!([1, 950, 5000].iter().all(|b| s.sum(*b) == (0, 0)));
    while t.elapsed().as_secs() < 5 && s.sum(897).1 == 0 { std::thread::yield_now(); }
    assert!(s.sum(897) == (898, 7));
    assert!(SEEN.iter().enumerate().all(|(b, n)| n.load(Relaxed) == 1 + (b % 3 == 0) as u32));
}
