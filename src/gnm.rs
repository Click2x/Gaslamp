// SPDX-License-Identifier: GPL-3.0-or-later
//! The part of the graphics driver that writes commands into the title's own command buffer. Nearly all commands the title
//! writes itself; what is left are shaders, marks, the state at the start and the wait for a picture. All of them are in the
//! form AMD's documents describe, so one reader (`gpu`) serves both.
use crate::threads::text;

pub const SET_SH: u32 = 0x76;
pub const SET_CONTEXT: u32 = 0x69;
/// Our own commands, inside a NOP: a sign, what it is, its values.
pub const OURS: u32 = 0x6262_7074;
pub const RESET: u32 = 1;
pub const RESET_COMPUTE: u32 = 2;
pub const WAIT_PICTURE: u32 = 3;
pub const MARK: u32 = 4;
const TOO_SMALL: i32 = 0x80d1_10ffu32 as i32;

struct Room<'a> { room: &'a mut [u32], used: usize }
impl Room<'_> {
    fn put(&mut self, op: u32, body: &[u32]) { self.room[self.used] = 3 << 30 | (body.len() as u32 - 1) << 16 | op << 8; self.room[self.used + 1..][..body.len()].copy_from_slice(body); self.used += body.len() + 1; }
    fn set(&mut self, op: u32, first: u32, values: &[u32]) { let mut b = vec![first]; b.extend(values); self.put(op, &b); }
    /// The rest becomes one command that does nothing.
    fn fill(&mut self) { let n = self.room.len() - self.used; if n == 1 { self.room[self.used] = 2 << 30; } else if n > 1 { self.room[self.used..].fill(0); self.room[self.used] = 3 << 30 | (n as u32 - 2) << 16 | 0x10 << 8; } }
}
/// Fills the whole room the title leaves for a command.
fn write(at: *mut u32, n: u32, least: u32, f: impl FnOnce(&mut Room)) -> i32 {
    if at.is_null() || n < least { return TOO_SMALL; }
    let mut r = Room { room: unsafe { std::slice::from_raw_parts_mut(at, n as usize) }, used: 0 };
    f(&mut r);
    r.fill();
    0
}
fn own(r: &mut Room, what: u32, values: &[u32]) { let mut b = vec![OURS, what]; b.extend(values); r.put(0x10, &b); }

/// The title hands over a shader's registers in one table.
fn table<const N: usize>(at: *const [u32; N]) -> [u32; N] { if at.is_null() { [0; N] } else { unsafe { at.read_unaligned() } } }
/// The vertex fetch changes two fields of the first settings register.
fn changed(r1: u32, by: u32) -> u32 { if by == 0 { r1 } else { r1 & 0xfcff_fc3f | by } }

pub extern "sysv64" fn ps(at: *mut u32, n: u32, regs: *const [u32; 12]) -> i32 {
    let t = table(regs);
    write(at, n, 40, |r| {
        r.set(SET_SH, 0x008, &t[..4]); r.set(SET_CONTEXT, 0x1c4, &t[4..6]); r.set(SET_CONTEXT, 0x1b3, &t[6..8]); r.set(SET_CONTEXT, 0x1b6, &t[8..9]);
        r.set(SET_CONTEXT, 0x1b8, &t[9..10]); r.set(SET_CONTEXT, 0x203, &t[10..11]); r.set(SET_CONTEXT, 0x08f, &t[11..12]);
    })
}
pub extern "sysv64" fn vs(at: *mut u32, n: u32, regs: *const [u32; 7], by: u32) -> i32 {
    if regs.is_null() { return TOO_SMALL; }
    let t = table(regs);
    write(at, n, 29, |r| { r.set(SET_SH, 0x048, &[t[0], t[1], changed(t[2], by), t[3]]); r.set(SET_CONTEXT, 0x1b1, &t[4..5]); r.set(SET_CONTEXT, 0x1c3, &t[5..6]); r.set(SET_CONTEXT, 0x207, &t[6..7]); })
}
pub extern "sysv64" fn gs(at: *mut u32, n: u32, regs: *const [u32; 7]) -> i32 {
    let t = table(regs);
    write(at, n, 29, |r| { r.set(SET_SH, 0x088, &t[..4]); r.set(SET_CONTEXT, 0x2e5, &t[4..5]); r.set(SET_CONTEXT, 0x29b, &t[5..6]); r.set(SET_CONTEXT, 0x2e4, &t[6..7]); })
}
pub extern "sysv64" fn es(at: *mut u32, n: u32, regs: *const [u32; 4], by: u32) -> i32 { let t = table(regs); write(at, n, 20, |r| r.set(SET_SH, 0x0c8, &[t[0], t[1], changed(t[2], by), t[3]])) }
pub extern "sysv64" fn ls(at: *mut u32, n: u32, regs: *const [u32; 4], by: u32) -> i32 { let t = table(regs); write(at, n, 23, |r| r.set(SET_SH, 0x148, &[t[0], t[1], changed(t[2], by), t[3]])) }
pub extern "sysv64" fn hs(at: *mut u32, n: u32, regs: *const [u32; 7], with: u32) -> i32 {
    let t = table(regs);
    write(at, n, 30, |r| { r.set(SET_SH, 0x108, &t[..4]); r.set(SET_CONTEXT, 0x2db, &t[4..5]); r.set(SET_CONTEXT, 0x286, &t[5..7]); r.set(SET_CONTEXT, 0x2d6, &[with]); })
}
/// Place, two settings registers, threads in a group along x, y, z.
pub extern "sysv64" fn cs(at: *mut u32, n: u32, regs: *const [u32; 7]) -> i32 { let t = table(regs); write(at, n, 25, |r| { r.set(SET_SH, 0x207, &t[4..7]); r.set(SET_SH, 0x20c, &t[..2]); r.set(SET_SH, 0x212, &t[2..4]); }) }

fn start(at: *mut u32, n: u32, what: u32) -> u32 { if n < 0x100 { return 0; } write(at, 0x100, 0x100, |r| own(r, what, &[])); 0x100 }
/// These two give back how many words they wrote.
pub extern "sysv64" fn draw_start(at: *mut u32, n: u32) -> u32 { start(at, n, RESET) }
pub extern "sysv64" fn dispatch_start(at: *mut u32, n: u32) -> u32 { start(at, n, RESET_COMPUTE) }
pub extern "sysv64" fn wait_picture(at: *mut u32, n: u32, handle: i32, index: i32) -> i32 { write(at, n, 7, |r| own(r, WAIT_PICTURE, &[handle as u32, index as u32])) }
/// The title's own names for parts of a picture. Kept, as far as they fit: they tell us what we look at.
pub extern "sysv64" fn mark(at: *mut u32, n: u32, name: *const u8) -> i32 {
    let mut b = text(name).into_bytes();
    write(at, n, 2, |r| if n >= 5 { b.truncate((n as usize - 4) * 4); b.resize(b.len().div_ceil(4) * 4, 0); own(r, MARK, &b.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect::<Vec<_>>()) })
}
pub extern "sysv64" fn mark_color(at: *mut u32, n: u32, name: *const u8, _color: u32) -> i32 { mark(at, n, name) }
pub extern "sysv64" fn mark_end(at: *mut u32, n: u32) -> i32 { write(at, n, 2, |_| ()) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn commands_fill_their_room() {
        let mut b = [7u32; 41];
        let t: [u32; 12] = std::array::from_fn(|i| 100 + i as u32);
        assert_eq!(ps(b.as_mut_ptr(), 40, &t), 0);
        assert_eq!((b[..6].to_vec(), b[40]), (vec![0xc004_7600, 8, 100, 101, 102, 103], 7));
        let mut at = 0;
        while at < 40 { assert_eq!(b[at] >> 30, 3); at += (b[at] >> 16 & 0x3fff) as usize + 2; }
        assert_eq!(at, 40);
        assert_eq!((ps(b.as_mut_ptr(), 39, &t), changed(0xffff_ffff, 0x0100_0040), draw_start(b.as_mut_ptr(), 10)), (TOO_SMALL, 0xfdff_fc7f, 0));
        assert_eq!(mark(b.as_mut_ptr(), 6, c"sky and sea".as_ptr() as *const u8), 0);
        assert_eq!(b[..6], [0xc003_1000, OURS, MARK, u32::from_le_bytes(*b"sky "), u32::from_le_bytes(*b"and "), 2 << 30]);
    }
}
