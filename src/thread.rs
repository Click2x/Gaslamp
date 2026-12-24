// SPDX-License-Identifier: GPL-3.0-or-later
//! Thread data. The title reads its thread pointer from fs:[0]; Windows keeps a slot for each thread that can be read from gs
//! with an instruction of the same nine bytes. So each place is changed where it stands, in memory only.
use crate::{image::{Res, TLS}, link::Linked};

#[link(name = "kernel32")]
extern "system" {
    fn TlsAlloc() -> u32;
    fn TlsGetValue(slot: u32) -> u64;
    fn TlsSetValue(slot: u32, value: u64) -> i32;
}

/// Where the first 64 slots lie, counted from gs.
const SLOTS: u32 = 0x1480;

/// The calling thread's pointer, 0 when it is none of the title's.
pub fn pointer(slot: u32) -> u64 { unsafe { TlsGetValue(slot) } }

pub fn slot() -> Res<u32> {
    match unsafe { TlsAlloc() } { n if n < 64 => Ok(n), _ => Err("Windows has no fast thread slot left".into()) }
}

/// mov register, fs:[0]
pub fn is_read(w: &[u8]) -> bool {
    w.len() >= 9 && w[0] == 0x64 && matches!(w[1], 0x48 | 0x4c) && w[2] == 0x8b && w[3] & 0xc7 == 4 && w[4..9] == [0x25, 0, 0, 0, 0]
}

/// Changes every such place to mov register, gs:[slot]; how many there were.
pub fn change(code: &mut [u8], slot: u32) -> usize {
    let (mut at, mut n) = (0, 0);
    while at + 9 <= code.len() {
        if is_read(&code[at..at + 9]) {
            code[at] = 0x65;
            code[at + 5..at + 9].copy_from_slice(&(SLOTS + 8 * slot).to_le_bytes());
            n += 1;
            at += 9;
        } else { at += 1; }
    }
    n
}

/// Makes the calling thread one of the title's: its own copy of each module's thread data, just below the thread pointer.
/// The memory stays until the program ends.
pub fn enter(l: &Linked, slot: u32) -> Res<u64> {
    let below = l.modules.iter().map(|m| m.tls_offset).max().unwrap_or(0).div_ceil(64) * 64;
    let pointer = crate::memory::low(below + 256, 64) + below;
    for m in &l.modules {
        if let Some(s) = m.image.first(TLS) {
            let b = m.image.bytes(s)?;
            if s.stored > s.size { return Err(format!("{}: more thread data than its size", m.name)); }
            unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), (pointer - m.tls_offset) as *mut u8, b.len()); }
        }
    }
    unsafe {
        *(pointer as *mut u64) = pointer; // the pointer's first word is itself
        if TlsSetValue(slot, pointer) == 0 { return Err("Windows refuses the thread slot".into()); }
    }
    Ok(pointer)
}

