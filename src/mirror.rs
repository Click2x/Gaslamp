// SPDX-License-Identifier: GPL-3.0-or-later
//! Memory of the card for the mirror of the title's memory. The mirror has the same places as the title's 6 GB, so that lists keep their
//! shape, but only the parts that are used get memory: about a sixth of it in a street. Vulkan calls that a sparse buffer.
//! This part only keeps the books; `gfx.rs` hands the changes to the card before the work that needs them.
use std::collections::BTreeSet;

/// The mirror is given memory in pieces of this size.
pub const PAGE: u64 = 256 << 10;
/// And the card is asked for so much at once. With 64 MB a few pages that stayed in use held most of it back.
pub const SLAB: u64 = 16 << 20;
const EACH: u32 = (SLAB / PAGE) as u32;

/// A change for the card: this page now lies there (which memory, where in it), or nowhere.
pub struct Change { pub page: u32, pub to: Option<(u64, u64)> }

pub struct Mirror {
    /// where each page lies (0: nowhere), and in which picture it was last used
    pages: Vec<(u32, u64)>,
    slabs: Vec<u64>,
    /// places that are free, and those that become free with the next change
    free: BTreeSet<u32>,
    pub changes: Vec<Change>,
    /// no more memory than this, in bytes; and whether something did not fit lately
    most: u64, tight: bool,
    /// slabs given up at the last look: the card has taken everything out of them by the next one
    old: Vec<u64>,
}
impl Mirror {
    pub fn new(size: u64, most: u64) -> Mirror { Mirror { pages: vec![(0, 0); size.div_ceil(PAGE) as usize], slabs: vec![], free: BTreeSet::new(), changes: vec![], most, tight: false, old: vec![] } }
    /// How much of the card it holds.
    pub fn held(&self) -> u64 { self.slabs.iter().filter(|s| **s != 0).count() as u64 * SLAB }
    pub fn pages(&self) -> u64 { self.pages.iter().filter(|p| p.0 != 0).count() as u64 * PAGE }
    /// Memory for the page this byte lies in. No, when there is none left. `more` asks the card for another slab.
    pub fn want(&mut self, at: u64, now: u64, more: impl FnOnce() -> Option<u64>) -> bool {
        let page = (at / PAGE) as usize;
        if self.pages[page].0 != 0 { self.pages[page].1 = now; return true; }
        if self.free.is_empty() {
            let slab = if self.held() + SLAB <= self.most { more() } else { None };
            let Some(slab) = slab else { self.tight = true; return false };
            let k = self.slabs.iter().position(|s| *s == 0).unwrap_or_else(|| { self.slabs.push(0); self.slabs.len() - 1 });
            self.slabs[k] = slab;
            self.free.extend((0..EACH).map(|n| k as u32 * EACH + n));
        }
        // the front ones first, so that the last slabs become empty
        let slot = self.free.pop_first().unwrap();
        self.pages[page] = (slot + 1, now);
        self.changes.push(Change { page: page as u32, to: Some((self.slabs[(slot / EACH) as usize], (slot % EACH) as u64 * PAGE)) });
        true
    }
    pub fn used(&mut self, at: u64, size: u64, now: u64) { for p in at / PAGE..=(at + size - 1) / PAGE { self.pages[p as usize].1 = now; } }
    /// Takes back what was not used for so many pictures, sooner when there is not enough. Which pages went, and which memory the card may have back.
    /// `done`: the card has no work left, so pages that were used just now may move too.
    /// Whether there are slabs with few pages whose pages fit into the others.
    pub fn thin(&self) -> bool {
        if std::env::var_os("BB_STIR").is_some() { return true; }
        let mut on = vec![0u32; self.slabs.len()];
        for p in self.pages.iter().filter(|p| p.0 != 0) { on[((p.0 - 1) / EACH) as usize] += 1; }
        let least = (0..on.len()).filter(|k| self.slabs[*k] != 0 && on[*k] > 0).map(|k| on[k]).min().unwrap_or(EACH);
        least <= EACH / 2 && self.free.len() as u32 >= 3 * EACH
    }
    pub fn rest(&mut self, now: u64, age: u64, done: bool) -> (Vec<u64>, Vec<u64>) {
        let age = if std::mem::take(&mut self.tight) { age / 8 } else { age };
        let mut gone = vec![];
        for (k, p) in self.pages.iter_mut().enumerate() {
            if p.0 != 0 && p.1 + age < now {
                self.free.insert(p.0 - 1); p.0 = 0; gone.push(k as u64 * PAGE);
                self.changes.push(Change { page: k as u32, to: None });
            }
        }
        // A few pages that stay in use hold a whole slab. Those of the two emptiest go too, where the others have room enough for them:
        // they are copied anew when they are used next, and then lie with the rest.
        let mut on = vec![0u32; self.slabs.len()];
        for p in self.pages.iter().filter(|p| p.0 != 0) { on[((p.0 - 1) / EACH) as usize] += 1; }
        let mut thin: Vec<usize> = (0..on.len()).filter(|k| self.slabs[*k] != 0 && on[*k] > 0 && on[*k] <= EACH / 2).collect();
        thin.sort_by_key(|k| on[*k]);
        let mut room = self.free.len() as u32;
        thin.truncate(if done { 2 } else { 0 });
        thin.retain(|k| { let own = EACH - on[*k]; let fits = room >= own + on[*k] + 2 * EACH; if fits { room -= own + on[*k]; } fits });
        // BB_STIR=1, for tests: two move at every look, needed or not
        static STIR: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if done && *STIR.get_or_init(|| std::env::var_os("BB_STIR").is_some()) && !on.is_empty() { thin = (0..2).map(|k| (now / 32 * 2 + k) as usize % on.len()).filter(|k| on[*k] > 0).collect(); }
        if !thin.is_empty() { crate::gpu::count("looks that moved pages of the mirror together"); for (k, p) in self.pages.iter_mut().enumerate() {
            if p.0 != 0 && thin.contains(&(((p.0 - 1) / EACH) as usize)) {
                self.free.insert(p.0 - 1); p.0 = 0; gone.push(k as u64 * PAGE);
                self.changes.push(Change { page: k as u32, to: None });
            }
        } }
        // one empty slab stays, as with the blocks for pictures
        let empty: Vec<usize> = (0..self.slabs.len()).filter(|k| self.slabs[*k] != 0 && self.free.range(*k as u32 * EACH..(*k as u32 + 1) * EACH).count() == EACH as usize).skip(1).collect();
        let back = std::mem::take(&mut self.old);
        for k in empty { for n in 0..EACH { self.free.remove(&(k as u32 * EACH + n)); } self.old.push(std::mem::take(&mut self.slabs[k])); }
        (gone, back)
    }
}
#[test]
fn pages_never_share_memory() {
    let (mut m, mut asked, mut given) = (Mirror::new(6 << 30, 20 * SLAB), 0u64, vec![]);
    // what the card would have after all changes
    let mut card: std::collections::HashMap<u32, (u64, u64)> = Default::default();
    let mut r = 9u64;
    for now in 1..4000u64 {
        for _ in 0..20 {
            r = r.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
            let at = (if now % 1000 < 500 { (r >> 33) % 1200 } else { 2000 + (r >> 33) % 100 }) * PAGE + 5;
            m.want(at, now, || { asked += 1; given.push(asked); Some(asked) });
        }
        if now % 32 == 0 {
            let (_, back) = m.rest(now, 60, now % 64 == 0);
            // nothing the card still has in place lies in memory that goes back
            for b in back { assert!(card.values().all(|c| c.0 != b)); given.retain(|g| *g != b); }
        }
        for c in m.changes.drain(..) { match c.to { Some(t) => { card.insert(c.page, t); } None => { card.remove(&c.page); } } }
        let mut all: Vec<_> = card.values().collect(); let n = all.len(); all.sort(); all.dedup();
        assert!(all.len() == n && card.values().all(|c| given.contains(&c.0) && c.1 < SLAB) && m.held() <= 20 * SLAB);
        assert!(m.pages.iter().enumerate().all(|(k, p)| (p.0 != 0) == card.contains_key(&(k as u32))));
    }
    // pages that stay in use here and there do not hold all of it
    let mut m = Mirror::new(6 << 30, 40 * SLAB);
    for p in 0..EACH as u64 * 20 { assert!(m.want(p * PAGE, 1, || Some(p + 1))); }
    for now in 2..2000u64 { for p in (0..20).map(|k| k * EACH as u64 + 7) { m.want(p * PAGE, now, || Some(now + 10_000)); } if now % 32 == 0 { m.rest(now, 60, true); } m.changes.clear(); }
    assert!(m.pages() == 20 * PAGE && m.held() <= 4 * SLAB, "{}", m.held() / SLAB);
    // after each change of place most of it went back and was asked for anew
    assert!(asked > 30, "{asked}");
}
