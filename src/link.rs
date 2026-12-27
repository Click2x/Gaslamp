// SPDX-License-Identifier: GPL-3.0-or-later
//! Puts programs into memory and connects them: to each other where one has what the other wants, to a named stub otherwise.
use crate::{image::{Image, Name, Res, TLS}, memory::Block};
use std::collections::{BTreeMap, HashMap};

/// Bytes of one stub: mov r11d, number; jmp [rip+0]; address of the common end.
const STUB: usize = 32;

pub struct Module { pub name: String, pub image: Image, pub block: Block, pub tls: u64, pub tls_offset: u64 }

pub struct Linked {
    pub modules: Vec<Module>,
    /// what nobody has yet; a stub's number is the place in this list
    pub missing: Vec<Name>,
    pub stubs: Block,
    /// data that nobody has: a page that cannot be touched for each, so that the first use says which it was
    pub no_data: (Vec<Name>, Block),
    pub done: BTreeMap<u32, usize>,
    pub between: usize,
    /// places that read the thread pointer and were changed
    pub changed: usize,
}

/// `slot`: the thread slot that takes the place of fs:[0]. `ours`: our functions by hash. `end`: where every stub leads, with its number in r11d.
pub fn link(programs: Vec<(String, Image)>, base: u64, slot: u32, end: u64, ours: &HashMap<String, u64>) -> Res<Linked> {
    let mut modules: Vec<Module> = vec![];
    let (mut at, mut tls_total) = (base, 0u64);
    for (i, (name, image)) in programs.into_iter().enumerate() {
        let mut block = Block::new(at, image.span()).map_err(|e| format!("{name}: {e}"))?;
        for s in image.loaded() {
            if s.stored > s.size { return Err(format!("{name}: a segment holds more than its size")); }
            block.write(s.addr, image.bytes(s)?).map_err(|e| format!("{name}: {e}"))?;
        }
        at = (at + block.size).div_ceil(0x100_0000) * 0x100_0000;
        // each module's thread data lies below the thread pointer, one after the other
        let (size, align) = image.first(TLS).map_or((0, 1), |s| (s.size, s.align.max(1)));
        if align > 64 || !align.is_power_of_two() || size > 1 << 24 { return Err(format!("{name}: thread data of an odd kind")); }
        if size > 0 { tls_total = (tls_total + size).div_ceil(align) * align; }
        modules.push(Module { name, image, block, tls: if size > 0 { i as u64 + 1 } else { 0 }, tls_offset: tls_total });
    }

    let mut have: HashMap<Name, (usize, u64)> = HashMap::new();
    for (i, m) in modules.iter().enumerate() {
        for s in m.image.symbols.iter().filter(|s| s.here) {
            if let Some(n) = &s.name { have.entry(n.clone()).or_insert((i, s.value)); }
        }
    }

    // the console has a second copy of the C library for its own modules; the title's one answers for it
    let twin: Vec<_> = have.iter().filter(|(n, _)| n.library == "libc").map(|(n, v)| (Name { library: "libSceLibcInternal".into(), ..n.clone() }, *v)).collect();
    for (n, v) in twin { have.entry(n).or_insert(v); }

    let mut missing: Vec<Name> = vec![];
    let mut no_data: Vec<Name> = vec![];
    let mut numbers: HashMap<Name, usize> = HashMap::new();
    for s in modules.iter().flat_map(|m| &m.image.symbols).filter(|s| !s.here) {
        if let Some(n) = &s.name {
            if s.data && !have.contains_key(n) && !ours.contains_key(&n.hash) { if !no_data.contains(n) { no_data.push(n.clone()); } continue; }
            if !have.contains_key(n) && !ours.contains_key(&n.hash) && !numbers.contains_key(n) { numbers.insert(n.clone(), missing.len()); missing.push(n.clone()); }
        }
    }
    let mut stubs = Block::new(at, (missing.len().max(1) * STUB) as u64)?;
    for i in 0..missing.len() {
        let mut code = vec![0x41, 0xbb];
        code.extend((i as u32).to_le_bytes());
        code.extend([0xff, 0x25, 0, 0, 0, 0]);
        code.extend(end.to_le_bytes());
        stubs.write((i * STUB) as u64, &code)?;
    }

    let no_data_at = Block::new((at + stubs.size).div_ceil(0x1_0000) * 0x1_0000, no_data.len().max(1) as u64 * crate::memory::PAGE)?;
    let bases: Vec<u64> = modules.iter().map(|m| m.block.base).collect();
    let threads: Vec<(u64, u64)> = modules.iter().map(|m| (m.tls, m.tls_offset)).collect();
    let (mut done, mut between) = (BTreeMap::new(), 0);
    for i in 0..modules.len() {
        let relocs = std::mem::take(&mut modules[i].image.relocs);
        for r in &relocs {
            let (mut owner, mut value) = (i, 0u64); // where the symbol lives: address inside its module
            let mut target = None;
            if r.symbol != 0 {
                let s = modules[i].image.symbols.get(r.symbol as usize).ok_or("a relocation names a symbol that is not there")?;
                match (&s.name, s.here) {
                    (_, true) => value = s.value,
                    (Some(n), false) => match have.get(n) {
                        Some(&(o, v)) => { owner = o; value = v; between += 1; }
                        None => target = Some(ours.get(&n.hash).copied().unwrap_or_else(|| match no_data.iter().position(|x| x == n) { Some(k) => no_data_at.base + k as u64 * crate::memory::PAGE, None => stubs.base + (numbers[n] * STUB) as u64 })),
                    },
                    (None, false) if r.kind == 16 => {} // the module itself: whose thread data it is
                    (None, false) if s.weak => target = Some(0),
                    (None, false) => return Err(format!("{}: symbol {} has neither name nor place", modules[i].name, r.symbol)),
                }
            }
            let address = target.unwrap_or(bases[owner].wrapping_add(value));
            let v = match r.kind {
                1 => address.wrapping_add_signed(r.add),
                6 | 7 => address,
                8 => bases[i].wrapping_add_signed(r.add),
                16 | 17 | 18 if target.is_some() => return Err("thread data that nobody has".into()),
                16 => threads[owner].0,
                17 => value.wrapping_add_signed(r.add),
                18 => value.wrapping_add_signed(r.add).wrapping_sub(threads[owner].1),
                k => return Err(format!("{}: relocation of kind {k} is not known", modules[i].name)),
            };
            modules[i].block.write(r.at, &v.to_le_bytes()).map_err(|e| format!("{}: {e}", modules[i].name))?;
            *done.entry(r.kind).or_insert(0) += 1;
        }
        modules[i].image.relocs = relocs;
    }

    let mut changed = 0;
    for m in &mut modules {
        for s in m.image.segments.iter().filter(|s| s.kind == crate::image::LOAD && s.flags & 1 != 0) {
            let part = s.addr as usize..(s.addr + s.stored) as usize;
            changed += crate::thread::change(m.block.slice().get_mut(part).ok_or("code outside its block")?, slot);
        }
    }
    crate::looks::widen(modules[0].block.slice());
    crate::dev::begin(modules[0].block.slice());
    for m in &modules {
        for s in m.image.loaded() { m.block.protect(s.addr, s.size, s.flags).map_err(|e| format!("{}: {e}", m.name))?; }
    }
    stubs.protect(0, stubs.size, 5)?;
    no_data_at.protect(0, no_data_at.size, 0)?;
    Ok(Linked { modules, missing, stubs, no_data: (no_data, no_data_at), done, between, changed })
}
