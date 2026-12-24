// SPDX-License-Identifier: GPL-3.0-or-later
//! Made-up programs only.
use crate::{image::{id, Image}, link::link};

struct Made { symbols: Vec<(&'static str, u16, u64)>, relocs: Vec<(u64, u32, u32, i64)>, libraries: Vec<(u64, bool, &'static str)>, tls: u64 }

/// One segment to run at 0, one to write at 0x4000 (with thread data at its start), then the lists.
fn elf(m: &Made) -> Vec<u8> {
    let mut strings = vec![0u8];
    let mut say = |s: &str| { let at = strings.len(); strings.extend(s.as_bytes()); strings.push(0); at as u64 };
    let mut dynamic: Vec<(u64, u64)> = m.libraries.iter().map(|&(i, out, n)| (if out { 0x61000013 } else { 0x61000015 }, i << 48 | say(n))).collect();
    let mut symbols = vec![0u8; 24];
    for &(n, section, value) in &m.symbols {
        symbols.extend((say(n) as u32).to_le_bytes()); symbols.extend([if n == "maybe" { 0x20 } else { 0x12 }, 0]); symbols.extend(section.to_le_bytes());
        symbols.extend(value.to_le_bytes()); symbols.extend(8u64.to_le_bytes());
    }
    let mut relocs = vec![];
    for &(at, kind, symbol, add) in &m.relocs { relocs.extend(at.to_le_bytes()); relocs.extend(((symbol as u64) << 32 | kind as u64).to_le_bytes()); relocs.extend(add.to_le_bytes()); }
    let (s, r) = (strings.len() as u64, symbols.len() as u64);
    dynamic.extend([(0x61000035, 0), (0x61000039, s), (0x6100003f, r), (0x6100002f, s + r), (0x61000031, relocs.len() as u64), (0, 0)]);
    let lists = [strings, symbols, relocs].concat();
    let dynamic: Vec<u8> = dynamic.iter().flat_map(|(a, b)| [a.to_le_bytes(), b.to_le_bytes()].concat()).collect();
    let data = [vec![0xc3; 16], vec![7; 256], dynamic, lists];
    let kinds = [(1u32, 5u32, 0u64, 16u64), (1, 6, 0x4000, 512), (2, 6, 0, 0), (0x61000000, 4, 0, 0), (7, 4, 0x4000, m.tls)];
    let mut out = b"\x7fELF\x02\x01\x01".to_vec(); out.resize(16, 0);
    out.extend([0x10, 0xfe, 62, 0, 1, 0, 0, 0]); out.extend(4u64.to_le_bytes()); out.extend(64u64.to_le_bytes()); out.extend([0; 14]); out.extend([56, 0, 5, 0, 0, 0, 0, 0]);
    out.resize(64, 0);
    let mut at = 64 + 56 * 5u64;
    for (i, (kind, flags, addr, size)) in kinds.into_iter().enumerate() {
        let n = data.get(i).map_or(0, |d| d.len() as u64);
        out.extend(kind.to_le_bytes()); out.extend(flags.to_le_bytes());
        for v in [at, addr, addr, n, if i == 2 || i == 3 { n } else { size }, 16] { out.extend(v.to_le_bytes()); }
        at += n;
    }
    out.extend(data.concat());
    out
}

/// The same in a wrapper, `flags` on its first part.
fn wrapped(e: &[u8], flags: u64) -> Vec<u8> {
    let mut out = vec![0x4f, 0x15, 0x3d, 0x1d]; out.resize(0x18, 0); out.extend([4, 0]); out.resize(0x20, 0);
    let table = 64 + 56 * 5usize;
    for i in 0..4usize {
        let p = 64 + 56 * i;
        let (file, n) = (u64::from_le_bytes(e[p + 8..p + 16].try_into().unwrap()), u64::from_le_bytes(e[p + 32..p + 40].try_into().unwrap()));
        for v in [0x800 | (i as u64) << 20 | if i == 0 { flags } else { 0 }, file + 0x20 + 32 * 4, n, n] { out.extend(v.to_le_bytes()); }
    }
    assert!(e.len() > table);
    out.extend(e);
    out
}

fn user() -> Made {
    Made { symbols: vec![("aaaaaaaaaaa#B#A", 0, 0), ("bbbbbbbbbbb#B#A", 0, 0), ("own", 1, 8), ("", 0, 0), ("maybe", 0, 0)], tls: 40, libraries: vec![(1, false, "libOther")],
        relocs: vec![(0x4000, 7, 1, 0), (0x4008, 7, 2, 0), (0x4010, 1, 3, 2), (0x4018, 8, 0, 0x4000), (0x4020, 16, 0, 0), (0x4028, 18, 3, 0), (0x4030, 16, 4, 0), (0x4038, 7, 5, 0)] }
}
fn giver() -> Made { Made { symbols: vec![("aaaaaaaaaaa#C#A", 1, 4)], relocs: vec![], libraries: vec![(2, true, "libOther")], tls: 0 } }

fn word(at: u64) -> u64 { unsafe { *(at as *const u64) } }

#[test]
fn programs_are_connected_and_the_rest_leads_to_named_stubs() {
    let base = 0x20_0000_0000;
    let l = link(vec![("user".into(), Image::read(wrapped(&elf(&user()), 0)).unwrap()), ("giver".into(), Image::read(elf(&giver())).unwrap())], base, 5, 0x1234, &Default::default()).unwrap();
    let (data, other) = (base + 0x4000, l.modules[1].block.base);
    assert_eq!(word(data), other + 4); // by hash and library, whatever number each gives the library
    assert_eq!((l.missing.len(), l.missing[0].hash.as_str(), l.missing[0].library.as_str()), (1, "bbbbbbbbbbb", "libOther"));
    assert_eq!(word(data + 8), l.stubs.base);
    assert_eq!((word(data + 16), word(data + 24), word(data + 32)), (base + 10, base + 0x4000, 1));
    assert_eq!(word(data + 40), 8u64.wrapping_sub(48)); // 40 bytes of thread data, rounded up to 16, below the pointer
    assert_eq!(word(data + 48), 1); // a nameless symbol stands for the module itself
    assert_eq!(word(data + 56), 0); // an optional one that nobody has
    let stub = unsafe { std::slice::from_raw_parts(l.stubs.base as *const u8, 20) };
    assert_eq!((&stub[..6], &stub[12..20]), (&[0x41, 0xbb, 0, 0, 0, 0][..], &0x1234u64.to_le_bytes()[..]));
    assert_eq!(l.between, 1);
}

#[test]
fn encrypted_and_packed_parts_are_refused() {
    for (flag, word) in [(2, "encrypted"), (8, "packed")] {
        assert!(Image::read(wrapped(&elf(&user()), flag)).err().unwrap().contains(word));
    }
}

#[test]
fn damaged_files_end_in_an_error_not_a_crash() {
    for e in [elf(&user()), wrapped(&elf(&user()), 0)] {
        for n in 0..e.len() { if let Ok(i) = Image::read(e[..n].to_vec()) { for s in i.loaded() { let _ = i.bytes(s); } } }
        for at in (0..e.len() - 8).step_by(4) {
            let mut b = e.clone();
            b[at..at + 4].fill(0xff);
            if let Ok(i) = Image::read(b) { if i.span() < 1 << 24 { let _ = link(vec![("x".into(), i)], 0x30_0000_0000, 5, 0, &Default::default()); } }
        }
    }
}

#[test]
fn unknown_relocations_stop() {
    let mut m = user();
    m.relocs = vec![(0x4000, 99, 0, 0)];
    assert!(link(vec![("x".into(), Image::read(elf(&m)).unwrap())], 0x40_0000_0000, 5, 0, &Default::default()).err().unwrap().contains("kind 99"));
}

#[test]
fn a_nameless_symbol_is_no_address() {
    let mut m = user();
    m.relocs = vec![(0x4000, 1, 4, 0)];
    assert!(link(vec![("x".into(), Image::read(elf(&m)).unwrap())], 0x50_0000_0000, 5, 0, &Default::default()).err().unwrap().contains("neither name nor place"));
}

#[test]
fn library_numbers() { assert_eq!((id("A"), id("B"), id("BA"), id("-"), id(""), id("*")), (Some(0), Some(1), Some(64), Some(63), None, None)); }

#[test]
fn thread_pointer_reads_are_changed_for_every_register() {
    let mut code = [&[0x90][..], &[0x64, 0x48, 0x8b, 0x04, 0x25, 0, 0, 0, 0], &[0x64, 0x4c, 0x8b, 0x3c, 0x25, 0, 0, 0, 0], &[0x64, 0x48, 0x8b, 0x04, 0x25, 8, 0, 0, 0]].concat();
    assert_eq!(crate::thread::change(&mut code, 5), 2);
    assert_eq!(code[1..19], [0x65, 0x48, 0x8b, 0x04, 0x25, 0xa8, 0x14, 0, 0, 0x65, 0x4c, 0x8b, 0x3c, 0x25, 0xa8, 0x14, 0, 0]);
    assert_eq!(code[19..], [0x64, 0x48, 0x8b, 0x04, 0x25, 8, 0, 0, 0]);
}

/// mov rax, fs:[0]; mov rax, [rax - 48]; ret - changed, then really run, in two threads with data of their own.
#[test]
fn each_thread_reads_its_own_data() {
    let slot = crate::thread::slot().unwrap();
    let mut file = elf(&user());
    let code = [0x64, 0x48, 0x8b, 0x04, 0x25, 0, 0, 0, 0, 0x48, 0x8b, 0x40, 0xd0, 0xc3];
    file[64 + 56 * 5..][..14].copy_from_slice(&code);
    let l = link(vec![("x".into(), Image::read(file).unwrap())], 0x60_0000_0000, slot, 0, &Default::default()).unwrap();
    assert_eq!(l.changed, 1);
    std::thread::scope(|s| for n in [1u64, 2] {
        let l = &l;
        s.spawn(move || {
            let pointer = crate::thread::enter(l, slot).unwrap();
            let read: extern "sysv64" fn() -> u64 = unsafe { std::mem::transmute(l.modules[0].block.base) };
            assert_eq!((pointer % 64, word(pointer), read()), (0, pointer, 0)); // zeroed: its file has no bytes for it
            unsafe { *((pointer - 48) as *mut u64) = n; }
            std::thread::sleep(std::time::Duration::from_millis(20));
            assert_eq!(read(), n);
        });
    });
}

#[test]
fn names_are_hashed() {
    let hex: String = crate::names::sha1(b"abc").iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, "a9993e364706816aba3e25717850c26c9cd0d89d");
    assert_eq!(crate::names::hash("x").len(), 11);
}

#[test]
fn numbers_of_the_sheet() {
    // made up: two entries, a text and a number whose name begins like another
    let mut b = b"\0PSF".to_vec();
    for v in [0x101u32, 52, 64, 2] { b.extend(v.to_le_bytes()); }
    for (name, kind, at) in [(0u16, 0x204u16, 0u32), (2, 0x404, 4)] { b.extend(name.to_le_bytes()); b.extend(kind.to_le_bytes()); b.extend(4u32.to_le_bytes()); b.extend(4u32.to_le_bytes()); b.extend(at.to_le_bytes()); }
    b.extend(b"T\0N_1\0\0\0\0\0\0\0"); b.extend(b"abc\0"); b.extend(13u32.to_le_bytes());
    let f = |n| crate::ours::sheet_number(&b, n);
    assert_eq!((f("N_1"), f("N_"), f("T"), f("X"), crate::ours::sheet_number(b"", "N_1")), (Some(13), None, None, None, None));
}
