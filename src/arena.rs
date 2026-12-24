// SPDX-License-Identifier: GPL-3.0-or-later
//! The title's memory. All of it lies in one block of Windows (a section); addresses are only windows into it. So the same bytes
//! can stand at two places, and a part can be taken away while the rest keeps what it holds.
//! "Direct" memory is a place in the block the title chooses itself; "flexible" memory is chosen here.
use crate::{image::Res, memory::PAGE};
use std::{collections::BTreeMap, sync::{Mutex, OnceLock}};

pub const DIRECT: u64 = 5 << 30;
pub const FLEXIBLE: u64 = 1 << 30;
/// The pages of the title's range, and the block's page for all that is not there: empty, with one more behind it.
pub const PAGES: u32 = (SPAN / PAGE) as u32;
pub const NOWHERE: u32 = ((DIRECT + FLEXIBLE) / PAGE) as u32;
pub const WHOLE: u64 = DIRECT + FLEXIBLE + 0x1_0000;
/// How many addresses the title may use, and below which: the graphics chip of the console sees 40 bits.
const SPAN: u64 = 0x20_0000_0000;
const BELOW: u64 = 0x100_0000_0000;
const EACCES: i32 = 13;
const EINVAL: i32 = 22;
const ENOMEM: i32 = 12;
const EAGAIN: i32 = 35;
pub const FIXED: i32 = 0x10;
pub const KEEP_OTHERS: i32 = 0x80;

#[link(name = "kernelbase", kind = "raw-dylib")]
extern "system" {
    fn CreateFileMappingW(file: isize, safety: u64, protect: u32, high: u32, low: u32, name: u64) -> u64;
    fn CloseHandle(h: u64) -> i32;
    fn VirtualAlloc2(process: u64, at: u64, size: usize, how: u32, protect: u32, more: u64, n: u32) -> u64;
    fn MapViewOfFile3(section: u64, process: u64, at: u64, offset: u64, size: usize, how: u32, protect: u32, more: u64, n: u32) -> u64;
    fn UnmapViewOfFile2(process: u64, at: u64, flags: u32) -> i32;
    fn VirtualFree(at: u64, size: usize, how: u32) -> i32;
    fn VirtualProtect(at: u64, size: usize, protect: u32, old: *mut u32) -> i32;
}
const ME: u64 = u64::MAX; // this process

/// Goes up whenever a page is put somewhere else: before and after.
pub static CHANGES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind { Reserved, Flexible, Direct }
#[derive(Clone, Debug)]
pub struct Area { pub size: u64, pub kind: Kind, /** place in the block */ pub offset: u64, pub protect: i32, pub memory_type: i32, pub name: String }

pub struct Arena {
    section: u64,
    /// for the graphics card: the block's page behind each page of the range, and the whole block in one piece
    table: &'static [std::sync::atomic::AtomicU32],
    pub from: u64,
    to: u64,
    pub areas: BTreeMap<u64, Area>,
    /// what Windows holds open for us, as one piece each: free addresses and reserved ones
    holes: BTreeMap<u64, u64>,
    /// parts of the block that are taken: size and type
    pub taken: BTreeMap<u64, (u64, i32)>,
    /// where only a part of an area is protected in another way: from, to, how; the last one counts
    parts: Vec<(u64, u64, i32)>,
}

pub fn arena() -> &'static Mutex<Arena> {
    static A: OnceLock<Mutex<Arena>> = OnceLock::new();
    // Windows puts things of its own at places that change with each start: the first free range will do
    A.get_or_init(|| Mutex::new((0x10_0000_0000..BELOW - SPAN).step_by(0x4_0000_0000).find_map(|from| Arena::new(from, from + SPAN).ok())
        .unwrap_or_else(|| { println!("STOP  Windows has no free range of addresses for the title's memory"); std::process::exit(1) })))
}

fn whole(n: u64) -> bool { n % PAGE == 0 }

impl Arena {
    pub fn new(from: u64, to: u64) -> Res<Arena> {
        let all = WHOLE;
        // readable and writable; pages cost nothing until they are touched
        let section = unsafe { CreateFileMappingW(-1, 0, 0x04, (all >> 32) as u32, all as u32, 0) };
        if section == 0 { return Err("Windows does not give the title's memory".into()); }
        if unsafe { VirtualAlloc2(ME, from, (to - from) as usize, 0x2000 | 0x4_0000, 0x01, 0, 0) } != from { unsafe { CloseHandle(section) }; return Err(format!("the addresses from {from:#x} are not free")); }
        let room = unsafe { VirtualAlloc2(ME, 0, (PAGES as usize + 1) * 4, 0x3000, 0x04, 0, 0) };
        if room == 0 { return Err("Windows does not give the table of pages".into()); }
        let table = unsafe { std::slice::from_raw_parts(room as *const std::sync::atomic::AtomicU32, PAGES as usize + 1) };
        for t in table { t.store(NOWHERE, std::sync::atomic::Ordering::Relaxed); }
        Ok(Arena { section, table, from, to, areas: BTreeMap::new(), holes: [(from, to - from)].into(), taken: BTreeMap::new(), parts: vec![] })
    }

    /// The table, and a view of the whole block in one piece.
    pub fn for_card(&self) -> (&'static [std::sync::atomic::AtomicU32], u64) { (self.table, unsafe { MapViewOfFile3(self.section, ME, 0, 0, WHOLE as usize, 0, 0x04, 0, 0) }) }
    fn tell(&self, at: u64, size: u64, offset: Option<u64>) {
        CHANGES.fetch_add(1, std::sync::atomic::Ordering::Release);
        for k in 0..size.div_ceil(PAGE) { self.table[((at - self.from) / PAGE + k) as usize].store(offset.map_or(NOWHERE, |o| (o / PAGE + k) as u32), std::sync::atomic::Ordering::Release); }
        CHANGES.fetch_add(1, std::sync::atomic::Ordering::Release);
    }

    /// The area an address lies in.
    pub fn at(&self, a: u64) -> Option<(u64, &Area)> { self.areas.range(..=a).next_back().filter(|(s, x)| a < **s + x.size).map(|(s, x)| (*s, x)) }

    /// Where the title's range ends.
    pub fn end(&self) -> u64 { self.to }
    fn free_place(&self, want: u64, size: u64, align: u64) -> Option<u64> {
        let up = |a: u64| a.div_ceil(align) * align;
        let mut at = up(want.clamp(self.from, self.to));
        if let Some((s, x)) = self.at(at) { at = up(s + x.size); }
        for (s, x) in self.areas.range(at..) {
            if at + size <= *s { break; }
            at = up(s + x.size);
        }
        (at + size <= self.to).then_some(at)
    }

    /// Takes `size` bytes of the block between two places. For direct memory the title names the limits.
    pub fn take(&mut self, from: u64, to: u64, size: u64, align: u64, memory_type: i32) -> Option<u64> {
        let up = |a: u64| a.div_ceil(align) * align;
        let mut at = up(from);
        for (s, (n, _)) in &self.taken {
            if s + n <= at { continue; }
            if at + size <= *s { break; }
            at = up(s + n);
        }
        if at + size > to { return None; }
        self.taken.insert(at, (size, memory_type));
        Some(at)
    }

    /// Gives a part of the block back, also out of the middle.
    fn untake(&mut self, at: u64, size: u64) {
        let hit: Vec<_> = self.taken.range(..at + size).filter(|(s, (n, _))| **s + n > at).map(|(s, x)| (*s, *x)).collect();
        for (s, (n, t)) in hit {
            self.taken.remove(&s);
            if s < at { self.taken.insert(s, (at - s, t)); }
            if s + n > at + size { self.taken.insert(at + size, (s + n - at - size, t)); }
        }
    }

    fn windows_protect(p: i32) -> u32 { if p & 0x22 != 0 { 0x04 } else if p & 0x11 != 0 { 0x02 } else { 0x01 } }

    /// Shows a part of the block at an address that is a hole.
    fn show(&mut self, at: u64, offset: u64, size: u64, protect: i32) -> Result<(), i32> {
        let (hole, length) = self.holes.range(..=at).next_back().map(|(a, b)| (*a, *b)).filter(|(a, b)| at + size <= a + b).ok_or(ENOMEM)?;
        unsafe {
            if (hole, length) != (at, size) && VirtualFree(at, size as usize, 0x8000 | 2) == 0 { return Err(ENOMEM); }
            self.holes.remove(&hole);
            if hole < at { self.holes.insert(hole, at - hole); }
            if at + size < hole + length { self.holes.insert(at + size, hole + length - at - size); }
            if MapViewOfFile3(self.section, ME, at, offset, size as usize, 0x4000, 0x04, 0, 0) != at { self.join(at, size); return Err(ENOMEM); }
            self.tell(at, size, Some(offset));
            let mut old = 0;
            if Self::windows_protect(protect) != 0x04 { VirtualProtect(at, size as usize, Self::windows_protect(protect), &mut old); }
        }
        Ok(())
    }

    /// A new hole, joined with its neighbours.
    fn join(&mut self, at: u64, size: u64) {
        let (mut a, mut b) = (at, at + size);
        if let Some((s, n)) = self.holes.range(..at).next_back().map(|(s, n)| (*s, *n)).filter(|(s, n)| s + n == at) { self.holes.remove(&s); a = s; let _ = n; }
        if let Some(n) = self.holes.remove(&b) { b += n; }
        if (a, b) != (at, at + size) { unsafe { VirtualFree(a, (b - a) as usize, 0x8000 | 1); } }
        self.holes.insert(a, b - a);
    }

    /// Clears a range of addresses. An area that is only partly in it is shown again without that part; for that moment its
    /// rest is not there.
    fn clear(&mut self, at: u64, size: u64) -> Result<(), i32> {
        let end = at + size;
        let hit: Vec<(u64, Area)> = self.areas.range(..end).filter(|(s, x)| **s + x.size > at).map(|(s, x)| (*s, x.clone())).collect();
        for (s, x) in hit {
            if x.kind != Kind::Reserved && unsafe { UnmapViewOfFile2(ME, s, 2) } == 0 { return Err(EINVAL); }
            self.areas.remove(&s);
            self.tell(s, x.size, None);
            if x.kind != Kind::Reserved {
                self.join(s, x.size);
            }
            for (a, b) in [(s, at.max(s)), (end.min(s + x.size), s + x.size)] {
                if a < b {
                    let part = Area { size: b - a, offset: x.offset + if x.kind == Kind::Reserved { 0 } else { a - s }, ..x.clone() };
                    if x.kind != Kind::Reserved {
                        self.show(a, part.offset, part.size, part.protect)?;
                        for (pa, pb, p) in &self.parts {
                            let (pa, pb, mut old) = (a.max(*pa), b.min(*pb), 0);
                            if pa < pb { unsafe { VirtualProtect(pa, (pb - pa) as usize, Self::windows_protect(*p), &mut old); } }
                        }
                    }
                    self.areas.insert(a, part);
                }
            }
            if x.kind == Kind::Flexible { self.untake(x.offset + (at.max(s) - s), end.min(s + x.size) - at.max(s)); }
        }
        self.parts = std::mem::take(&mut self.parts).into_iter().flat_map(|(a, b, p)| [(a, b.min(at), p), (a.max(end), b, p)]).filter(|(a, b, _)| a < b).collect();
        Ok(())
    }

    /// `offset`: the place in the block for direct memory.
    pub fn map(&mut self, want: u64, size: u64, align: u64, flags: i32, kind: Kind, offset: u64, protect: i32, name: &str) -> Result<u64, i32> {
        if want.checked_add(size).is_none() || offset.checked_add(size).is_none() { return Err(EINVAL); }
        let align = align.max(PAGE);
        if size == 0 || !whole(size) || !whole(offset) || !align.is_power_of_two() || size > self.to - self.from { return Err(EINVAL); }
        if kind == Kind::Direct && (offset + size > DIRECT || self.part_not_taken(offset, size)) { return Err(EACCES); }
        if protect & 4 != 0 { return Err(EACCES); } // code of the title is only what its files bring
        let at = if flags & FIXED != 0 {
            if !whole(want) { return Err(EINVAL); }
            if want < self.from || want + size > self.to { crate::ours::note("the title wants memory at an address outside ours"); return Err(ENOMEM); }
            if flags & KEEP_OTHERS != 0 && self.areas.range(..want + size).any(|(s, x)| s + x.size > want && x.kind != Kind::Reserved) { return Err(ENOMEM); }
            self.clear(want, size)?;
            want
        } else { self.free_place(want, size, align).ok_or(ENOMEM)? };
        let offset = if kind == Kind::Flexible { self.take(DIRECT, DIRECT + FLEXIBLE, size, PAGE, 0).ok_or(ENOMEM)? } else { offset };
        if kind != Kind::Reserved {
            if kind == Kind::Flexible {
                // used before, perhaps: the title expects zeros
                self.show(at, offset, size, 3)?;
                unsafe { std::ptr::write_bytes(at as *mut u8, 0, size as usize) };
                let mut old = 0;
                unsafe { VirtualProtect(at, size as usize, Self::windows_protect(protect), &mut old) };
            } else { self.show(at, offset, size, protect)?; }
        }
        let memory_type = if kind == Kind::Direct { self.taken.range(..=offset).next_back().map_or(0, |x| x.1.1) } else { 0 };
        self.areas.insert(at, Area { size, kind, offset, protect, memory_type, name: name.into() });
        Ok(at)
    }
    fn part_not_taken(&self, offset: u64, size: u64) -> bool {
        let mut at = offset;
        for (s, (n, _)) in &self.taken { if *s <= at && at < s + n { at = s + n; } }
        at < offset + size
    }

    pub fn unmap(&mut self, at: u64, size: u64) -> Result<(), i32> {
        if !whole(at) || !whole(size) || size == 0 || at < self.from || at.checked_add(size).is_none_or(|e| e > self.to) { return Err(EINVAL); }
        self.clear(at, size)
    }

    /// Gives direct memory back; wherever it is still shown, it goes too.
    pub fn release(&mut self, offset: u64, size: u64) -> Result<(), i32> {
        if !whole(offset) || !whole(size) || offset + size > DIRECT { return Err(EINVAL); }
        let shown: Vec<(u64, u64)> = self.areas.iter().filter(|(_, x)| x.kind == Kind::Direct && x.offset < offset + size && x.offset + x.size > offset)
            .map(|(s, x)| { let a = x.offset.max(offset); (s + a - x.offset, (x.offset + x.size).min(offset + size) - a) }).collect();
        for (a, n) in shown { self.clear(a, n)?; }
        self.untake(offset, size);
        Ok(())
    }

    pub fn allocate(&mut self, from: u64, to: u64, size: u64, align: u64, memory_type: i32) -> Result<u64, i32> {
        let align = align.max(PAGE);
        if size == 0 || !whole(size) || !align.is_power_of_two() || from >= to { return Err(EINVAL); }
        self.take(from, to.min(DIRECT), size, align, memory_type).ok_or(EAGAIN)
    }

    pub fn protect(&mut self, at: u64, size: u64, protect: i32) -> Result<(), i32> {
        let (at, end) = (at / PAGE * PAGE, (at + size).div_ceil(PAGE) * PAGE);
        if protect & 4 != 0 { return Err(EACCES); }
        let hit: Vec<(u64, Area)> = self.areas.range(..end).filter(|(s, x)| **s + x.size > at && x.kind != Kind::Reserved).map(|(s, x)| (*s, x.clone())).collect();
        if hit.is_empty() { return Err(EINVAL); }
        for (s, x) in hit {
            let (a, b) = (s.max(at), (s + x.size).min(end));
            let mut old = 0;
            if unsafe { VirtualProtect(a, (b - a) as usize, Self::windows_protect(protect), &mut old) } == 0 { return Err(EINVAL); }
            if (a, b) == (s, s + x.size) { self.areas.get_mut(&s).unwrap().protect = protect; self.parts.retain(|(pa, pb, _)| *pb <= a || *pa >= b); }
            else { self.parts.push((a, b, protect)); }
        }
        Ok(())
    }
}

impl Arena {
    pub fn protection(&self, a: u64) -> Option<(u64, u64, i32)> {
        let (s, x) = self.at(a)?;
        Some(self.parts.iter().rev().find(|(pa, pb, _)| (*pa..*pb).contains(&a)).copied().unwrap_or((s, s + x.size, x.protect)))
    }
}

impl Drop for Arena {
    fn drop(&mut self) {
        let (from, size) = (self.from, self.to - self.from);
        let _ = self.clear(from, size);
        unsafe { VirtualFree(from, 0, 0x8000); CloseHandle(self.section); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const P: u64 = PAGE;
    fn w(a: u64, v: u64) { unsafe { (a as *mut u64).write_volatile(v) } }
    fn r(a: u64) -> u64 { unsafe { (a as *const u64).read_volatile() } }
    fn new(n: u64) -> (Arena, u64) { let from = 0x200_0000_0000 + n * 0x10_0000_0000; (Arena::new(from, from + 0x1000_0000).unwrap(), from) }

    #[test]
    fn the_same_bytes_at_two_places() {
        let (mut a, _) = new(0);
        let at = a.allocate(0, DIRECT, 3 * P, P, 3).unwrap();
        let x = a.map(0, 3 * P, 0, 0, Kind::Direct, at, 0x33, "").unwrap();
        let y = a.map(0, P, 0, 0, Kind::Direct, at + P, 3, "").unwrap(); // a page that is no multiple of Windows' 64 KB
        w(x + P, 77);
        assert_eq!((r(y), x == y), (77, false));
    }
    #[test]
    fn a_part_goes_and_the_rest_keeps_what_it_holds() {
        let (mut a, _) = new(1);
        let x = a.map(0, 4 * P, 0, 0, Kind::Flexible, 0, 3, "n").unwrap();
        for i in 0..4 { w(x + i * P, i + 1); }
        a.protect(x + 3 * P, P, 1).unwrap();
        a.unmap(x + P, P).unwrap();
        assert_eq!((r(x), r(x + 2 * P), r(x + 3 * P)), (1, 3, 4));
        assert_eq!((a.at(x + P).is_none(), a.at(x + 2 * P).unwrap().1.size, a.protection(x + 3 * P).unwrap().2), (true, 2 * P, 1));
        let y = a.map(x + P, P, 0, FIXED, Kind::Flexible, 0, 3, "").unwrap();
        assert_eq!((y, r(y)), (x + P, 0)); // the freed part of the block comes back as zeros
    }
    #[test]
    fn fixed_places_replace_or_refuse() {
        let (mut a, from) = new(2);
        let x = a.map(from + 16 * P, 4 * P, 0, FIXED, Kind::Reserved, 0, 0, "").unwrap();
        let y = a.map(x + P, P, 0, FIXED | KEEP_OTHERS, Kind::Flexible, 0, 3, "").unwrap(); // inside what was reserved
        assert_eq!(a.map(y, P, 0, FIXED | KEEP_OTHERS, Kind::Flexible, 0, 3, ""), Err(ENOMEM));
        w(y, 5);
        assert_eq!((a.map(y, P, 0, FIXED, Kind::Flexible, 0, 3, ""), r(y)), (Ok(y), 0));
        assert_eq!(a.areas.len(), 3);
        assert_eq!(a.map(0x1000_0000, P, 0, FIXED, Kind::Flexible, 0, 3, ""), Err(ENOMEM));
        assert_eq!(a.map(0, P + 1, 0, 0, Kind::Flexible, 0, 3, ""), Err(EINVAL));
        assert_eq!(a.map(0, P, 0, 0, Kind::Flexible, 0, 7, ""), Err(EACCES));
    }
    #[test]
    fn direct_memory_is_taken_and_given_back() {
        let (mut a, _) = new(3);
        let one = a.allocate(0, DIRECT, P, P, 0).unwrap();
        let two = a.allocate(0, DIRECT, 2 * P, 0x20_0000, 3).unwrap();
        assert_eq!((one, two), (0, 0x20_0000));
        assert_eq!(a.map(0, P, 0, 0, Kind::Direct, P, 3, ""), Err(EACCES)); // nobody has taken it
        let x = a.map(0, 2 * P, 0, 0, Kind::Direct, two, 3, "").unwrap();
        a.release(two, P).unwrap();
        assert_eq!((a.at(x).is_none(), a.at(x + P).is_some(), a.allocate(two, two + P, P, P, 0)), (true, true, Ok(two)));
        assert_eq!(a.allocate(0, P, P, P, 0), Err(EAGAIN));
        a.unmap(x + P, P).unwrap();
        assert_eq!(a.holes.len(), 1); // all addresses are one piece again
    }
}
