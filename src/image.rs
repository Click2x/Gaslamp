// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads a program or module: the wrapper's plain table, the ELF headers, and the lists a loader needs. It changes nothing
//! and refuses encrypted parts; there is no code here that could open one.
use std::collections::HashMap;

pub type Res<T> = Result<T, String>;

pub fn num<const N: usize>(b: &[u8], at: usize) -> Res<[u8; N]> {
    at.checked_add(N).and_then(|end| b.get(at..end)).map(|s| s.try_into().unwrap()).ok_or(format!("{N} bytes at {at:#x} lie beyond the end"))
}
pub fn u16_at(b: &[u8], at: usize) -> Res<u16> { num(b, at).map(u16::from_le_bytes) }
pub fn u32_at(b: &[u8], at: usize) -> Res<u32> { num(b, at).map(u32::from_le_bytes) }
pub fn u64_at(b: &[u8], at: usize) -> Res<u64> { num(b, at).map(u64::from_le_bytes) }

#[derive(Clone, Debug, PartialEq)]
pub struct Segment { pub kind: u32, pub flags: u32, pub file: u64, pub addr: u64, pub stored: u64, pub size: u64, pub align: u64, data: usize }

pub const LOAD: u32 = 1;
pub const DYNAMIC: u32 = 2;
pub const TLS: u32 = 7;
pub const RELRO: u32 = 0x6100_0010;
const LISTS: u32 = 0x6100_0000;

/// A name that is imported or exported: the hash of its real name, and the library it belongs to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Name { pub hash: String, pub library: String }

#[derive(Clone, Debug)]
pub struct Symbol { pub name: Option<Name>, pub here: bool, /** may stay without an owner */ pub weak: bool, pub data: bool, pub value: u64 }

#[derive(Clone, Copy, Debug)]
pub struct Reloc { pub at: u64, pub kind: u32, pub symbol: u32, pub add: i64 }

pub struct Image {
    raw: Vec<u8>,
    pub entry: u64,
    /// a module's own start function
    pub init: u64,
    pub segments: Vec<Segment>,
    pub symbols: Vec<Symbol>,
    pub relocs: Vec<Reloc>,
}

impl Image {
    pub fn read(raw: Vec<u8>) -> Res<Image> {
        // where the ELF header begins, and for each of its segments where the bytes lie
        let (elf, parts) = if raw.starts_with(&[0x4f, 0x15, 0x3d, 0x1d]) {
            let n = u16_at(&raw, 0x18)? as usize;
            let mut parts = HashMap::new();
            for i in 0..n {
                let at = 0x20 + 32 * i;
                let (props, offset, stored, size) = (u64_at(&raw, at)?, u64_at(&raw, at + 8)?, u64_at(&raw, at + 16)?, u64_at(&raw, at + 24)?);
                if props & 2 != 0 { return Err("a part of it is encrypted: it is not opened here".into()); }
                if props & 8 != 0 || stored != size { return Err("a part of it is packed: not handled".into()); }
                if props & 0x800 != 0 { parts.insert((props >> 20 & 0xfff) as usize, (offset as usize, stored)); }
            }
            (0x20 + 32 * n, Some(parts))
        } else { (0, None) };
        if num::<4>(&raw, elf)? != *b"\x7fELF" || num::<2>(&raw, elf + 4)? != [2, 1] || u16_at(&raw, elf + 18)? != 62 {
            return Err("no 64-bit x86 program in it".into());
        }
        let entry = u64_at(&raw, elf + 24)?;
        let (table, count) = (u64_at(&raw, elf + 32)? as usize, u16_at(&raw, elf + 56)? as usize);
        let mut segments = vec![];
        for i in 0..count {
            let p = elf + table + 56 * i;
            let mut s = Segment { kind: u32_at(&raw, p)?, flags: u32_at(&raw, p + 4)?, file: u64_at(&raw, p + 8)?, addr: u64_at(&raw, p + 16)?,
                stored: u64_at(&raw, p + 32)?, size: u64_at(&raw, p + 40)?, align: u64_at(&raw, p + 48)?, data: usize::MAX };
            match &parts {
                None => s.data = s.file as usize,
                Some(m) => if let Some(&(at, stored)) = m.get(&i) {
                    if stored < s.stored { return Err(format!("segment {i} is not whole")); }
                    s.data = at;
                }
            }
            segments.push(s);
        }
        // a segment without a part of its own (such as the dynamic table) lies inside another one
        for i in 0..count {
            if segments[i].data == usize::MAX && segments[i].stored > 0 {
                let (from, to) = (segments[i].file, segments[i].file.saturating_add(segments[i].stored));
                if let Some(at) = segments.iter().filter(|o| o.data != usize::MAX).find(|o| o.file <= from && to <= o.file + o.stored).map(|o| o.data + (from - o.file) as usize) {
                    segments[i].data = at;
                }
            }
        }
        let mut image = Image { raw, entry, init: 0, segments, symbols: vec![], relocs: vec![] };
        image.lists()?;
        Ok(image)
    }

    pub fn bytes(&self, s: &Segment) -> Res<&[u8]> {
        if s.stored == 0 { return Ok(&[]); }
        s.data.checked_add(s.stored as usize).and_then(|end| self.raw.get(s.data..end)).ok_or(format!("segment at {:#x} has no bytes in the file", s.addr))
    }

    pub fn first(&self, kind: u32) -> Option<&Segment> { self.segments.iter().find(|s| s.kind == kind) }

    /// What is put into memory.
    pub fn loaded(&self) -> impl Iterator<Item = &Segment> { self.segments.iter().filter(|s| matches!(s.kind, LOAD | RELRO) && s.size > 0) }

    pub fn span(&self) -> u64 { self.loaded().map(|s| s.addr + s.size).max().unwrap_or(0) }

    fn lists(&mut self) -> Res<()> {
        let (Some(dynamic), Some(lists)) = (self.first(DYNAMIC), self.first(LISTS)) else { return Ok(()) };
        let (d, l) = (self.bytes(dynamic)?, self.bytes(lists)?);
        let mut one = HashMap::new();
        let mut libraries: HashMap<u64, u64> = HashMap::new();
        for e in d.chunks_exact(16) {
            let (tag, value) = (u64_at(e, 0)?, u64_at(e, 8)?);
            match tag {
                0 => break,
                0x6100_0013 | 0x6100_0015 => { libraries.insert(value >> 48, value & 0xffff_ffff); } // exports, imports
                _ => { one.insert(tag, value); }
            }
        }
        let get = |tag: u64| one.get(&tag).copied().unwrap_or(0) as usize;
        let strings = get(0x6100_0035);
        let text = |at: usize| -> Res<String> {
            let s = l.get(strings.saturating_add(at)..).ok_or("a name lies beyond the end")?;
            let n = s.iter().position(|&c| c == 0).ok_or("a name has no end")?;
            Ok(String::from_utf8_lossy(&s[..n]).into_owned())
        };
        let part = |at: usize, size: usize| at.checked_add(size).and_then(|end| l.get(at..end)).ok_or("a list lies beyond the end".to_string());
        let mut symbols = vec![];
        for e in part(get(0x6100_0039), get(0x6100_003f))?.chunks_exact(24) {
            let name = text(u32_at(e, 0)? as usize)?;
            let mut bits = name.split('#');
            let name = match (bits.next(), bits.next().and_then(id), bits.next()) {
                (Some(hash), Some(lib), Some(_)) => {
                    let at = libraries.get(&lib).ok_or(format!("library {lib} has no name"))?;
                    Some(Name { hash: hash.to_string(), library: text(*at as usize)? })
                }
                _ => None,
            };
            symbols.push(Symbol { name, here: u16_at(e, 6)? != 0, weak: e[4] >> 4 == 2, data: e[4] & 15 == 1, value: u64_at(e, 8)? });
        }
        let mut relocs = vec![];
        for (at, size) in [(0x6100_002f, 0x6100_0031), (0x6100_0029, 0x6100_002d)] {
            for e in part(get(at), get(size))?.chunks_exact(24) {
                let info = u64_at(e, 8)?;
                relocs.push(Reloc { at: u64_at(e, 0)?, kind: info as u32, symbol: (info >> 32) as u32, add: u64_at(e, 16)? as i64 });
            }
        }
        self.init = get(12) as u64;
        self.symbols = symbols;
        self.relocs = relocs;
        Ok(())
    }
}

/// Library numbers inside a name are written in 64 signs.
pub fn id(s: &str) -> Option<u64> {
    const SIGNS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+-";
    if s.is_empty() || s.len() > 10 { return None; }
    s.bytes().try_fold(0u64, |n, c| SIGNS.iter().position(|&x| x == c).map(|v| n << 6 | v as u64))
}
