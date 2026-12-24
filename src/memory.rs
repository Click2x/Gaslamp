// SPDX-License-Identifier: GPL-3.0-or-later
//! Memory from Windows, at the place we ask for or not at all.
use crate::image::Res;

#[link(name = "kernel32")]
extern "system" {
    fn VirtualAlloc(at: *mut u8, size: usize, how: u32, protect: u32) -> *mut u8;
    fn VirtualProtect(at: u64, size: usize, protect: u32, old: *mut u32) -> i32;
    fn VirtualFree(at: u64, size: usize, how: u32) -> i32;
}

pub const PAGE: u64 = 0x4000; // the console's page; Windows' 0x1000 divides it

pub struct Block { pub base: u64, pub size: u64 }

#[link(name = "kernelbase", kind = "raw-dylib")]
extern "system" {
    fn VirtualAlloc2(process: u64, at: u64, size: usize, how: u32, protect: u32, more: u64, n: u32) -> u64;
}

/// Keeps a value for ever at an address of at most 40 bits. The console has no longer ones, and the title counts on it: its
/// own lock keeps the owner's thread in 40 bits and other things in the rest.
pub fn keep_low<T>(value: T) -> &'static T {
    let at = low(size_of::<T>() as u64, align_of::<T>() as u64) as *mut T;
    unsafe { at.write(value); &*at }
}
/// Zeroed room at such an address, never given back.
pub fn low(size: u64, align: u64) -> u64 {
    static ROOM: std::sync::Mutex<(u64, u64)> = std::sync::Mutex::new((0, 0));
    const CHUNK: u64 = 0x1_0000;
    let mut room = ROOM.lock().unwrap();
    let mut at = room.0.div_ceil(align) * align;
    if at + size > room.1 {
        let limits = [0u64, 0xff_ffff_ffff, 0]; // lowest, highest, alignment
        let more = [1u64, limits.as_ptr() as u64]; // 1: these are limits
        let n = size.max(CHUNK).div_ceil(CHUNK) * CHUNK;
        at = unsafe { VirtualAlloc2(u64::MAX, 0, n as usize, 0x3000, 4, more.as_ptr() as u64, 1) };
        assert!(at != 0, "Windows has no low address left");
        room.1 = at + n;
    }
    room.0 = at + size;
    at
}

impl Block {
    /// Fresh memory, zeroed, readable and writable, not executable.
    pub fn new(base: u64, size: u64) -> Res<Block> {
        let size = size.div_ceil(PAGE) * PAGE;
        let got = unsafe { VirtualAlloc(base as *mut u8, size as usize, 0x3000, 0x04) } as u64;
        if got == base && base != 0 { Ok(Block { base, size }) } else { Err(format!("Windows does not give {size:#x} bytes at {base:#x}")) }
    }
    pub fn slice(&mut self) -> &mut [u8] { unsafe { std::slice::from_raw_parts_mut(self.base as *mut u8, self.size as usize) } }
    pub fn write(&mut self, at: u64, b: &[u8]) -> Res<()> {
        let at = at as usize;
        at.checked_add(b.len()).and_then(|end| self.slice().get_mut(at..end)).ok_or(format!("a write at {at:#x} lies outside"))?.copy_from_slice(b);
        Ok(())
    }
    /// flags as in the program's own table: 1 run, 2 write, 4 read
    pub fn protect(&self, at: u64, size: u64, flags: u32) -> Res<()> {
        let protect = match flags & 7 { 0 => 0x01, 4 => 0x02, 2 | 6 => 0x04, 1 => 0x10, 5 => 0x20, _ => return Err("memory that can be written and run: refused".into()) };
        if at.checked_add(size).map_or(true, |end| end > self.size) { return Err("protection outside the block".into()); }
        let mut old = 0;
        if unsafe { VirtualProtect(self.base + at, size as usize, protect, &mut old) } == 0 { return Err(format!("Windows refuses the protection at {at:#x}")); }
        Ok(())
    }
}

impl Drop for Block { fn drop(&mut self) { unsafe { VirtualFree(self.base, 0, 0x8000); } } }
