// SPDX-License-Identifier: GPL-3.0-or-later
//! Sound output. Each port takes a piece of sound and comes back when the piece before it would have been played, so the
//! title's sound threads keep real time. Nothing is played yet.
use crate::ours::note;
use std::{sync::Mutex, time::{Duration, Instant}};

const NO_PORT: i32 = 0x8026_0003u32 as i32;
const BAD_SIZE: i32 = 0x8026_0006u32 as i32;
const FULL: i32 = 0x8026_0007u32 as i32;

#[derive(Clone, Copy)]
struct Port { kind: i32, format: u32, piece: Duration, free: Instant }
static PORTS: Mutex<Vec<Option<Port>>> = Mutex::new(vec![]);

pub extern "sysv64" fn open(_user: i32, kind: i32, _index: i32, samples: u32, rate: u32, format: u32) -> i32 {
    if samples == 0 || samples % 256 != 0 || samples > 2048 || rate != 48000 { return BAD_SIZE; }
    println!("      sound port: kind {kind}, {samples} samples a piece, form {:#x}", format & 0xff);
    note("sound output keeps time but plays nothing yet");
    let mut p = PORTS.lock().unwrap();
    let i = p.iter().position(Option::is_none).unwrap_or(p.len());
    if i == 25 { return FULL; }
    let new = Some(Port { kind, format, piece: Duration::from_nanos(samples as u64 * 1_000_000_000 / rate as u64), free: Instant::now() });
    if i == p.len() { p.push(new) } else { p[i] = new }
    i as i32 + 1
}
fn with<R>(port: i32, f: impl FnOnce(&mut Port) -> R) -> Result<R, i32> { PORTS.lock().unwrap().get_mut(port.wrapping_sub(1) as usize).and_then(Option::as_mut).map(f).ok_or(NO_PORT) }
/// One piece waits while another plays. Without a piece: waits until all is played.
pub extern "sysv64" fn output(port: i32, from: u64) -> i32 {
    let until = with(port, |p| {
        let now = Instant::now();
        let until = p.free.max(now);
        if from != 0 { p.free = until + p.piece; }
        until
    });
    match until { Ok(t) => { std::thread::sleep(t.saturating_duration_since(Instant::now())); 0 } Err(e) => e }
}
pub extern "sysv64" fn volume(port: i32, _channels: u32, _loud: *const i32) -> i32 { with(port, |_| ()).err().unwrap_or(0) }
pub extern "sysv64" fn close(port: i32) -> i32 { PORTS.lock().unwrap().get_mut(port.wrapping_sub(1) as usize).and_then(Option::take).map_or(NO_PORT, |_| 0) }
/// Where the port plays: 1 the main output (64 the controller's speaker), with its number of channels; then volume and room.
pub extern "sysv64" fn state(port: i32, out: *mut [u16; 16]) -> i32 {
    with(port, |p| {
        let mut s = [0u16; 16];
        s[0] = if p.kind == 4 { 64 } else { 1 };
        s[1] = if p.format & 0xff == 0 || p.format & 0xff == 3 { 1 } else { 2 };
        s[2] = 127;
        unsafe { *out = s }
    }).err().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_port_keeps_time() {
        let p = open(255, 0, 0, 256, 48000, 1);
        let began = Instant::now();
        for _ in 0..13 { assert_eq!(output(p, 1), 0); } // the first comes back at once
        output(p, 0);
        let took = began.elapsed().as_millis();
        assert!((68..140).contains(&took), "{took} ms for 13 pieces of 5.33");
        assert_eq!((close(p), close(p), output(p, 1), open(255, 0, 0, 100, 48000, 1)), (0, NO_PORT, NO_PORT, BAD_SIZE));
    }
}
