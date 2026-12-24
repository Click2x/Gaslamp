// SPDX-License-Identifier: GPL-3.0-or-later
//! The console's decoder for compressed sound. The title packs jobs one behind the other and starts them as a batch. Here
//! the counting is done (bytes read, samples made, start and end cut off); `at9.rs` makes the sound.
use crate::{at9::Decoder, ours::note};
use std::{collections::HashMap, sync::Mutex};

const NO_MEMBER: i32 = 0x8093_0003u32 as i32;
const BAD: i32 = 0x8093_0005u32 as i32;
const BAD_BATCH: i32 = 0x8093_0011u32 as i32;
const AT9: u32 = 1;

/// How a stream is cut into pieces, read from its four bytes of settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape { pub block: u32, pub parts: u32, pub samples: u32, pub channels: u32, pub rate: u32, /** both as they stand in the settings */ pub rate_step: u32, pub layout: u32 }
impl Shape { pub fn decoder(&self) -> Option<Decoder> { Decoder::new(self.rate_step as usize, self.layout as usize, self.samples as usize) } }
pub fn shape(c: [u8; 4]) -> Option<Shape> {
    const RATE: [u32; 16] = [11025, 12000, 16000, 22050, 24000, 32000, 44100, 48000, 44100, 48000, 64000, 88200, 96000, 128000, 176400, 192000];
    const POWER: [u32; 16] = [6, 6, 7, 7, 7, 8, 8, 8, 6, 6, 7, 7, 7, 8, 8, 8];
    let v = u32::from_be_bytes(c);
    let (rate, channels, part, parts) = (v >> 20 & 15, v >> 17 & 7, (v >> 5 & 0x7ff) + 1, 1 << (v >> 3 & 3));
    if v >> 24 != 0xfe || v >> 16 & 1 != 0 { return None; }
    Some(Shape { block: part * parts, parts, samples: 1 << POWER[rate as usize], channels: *[1, 2, 2, 6, 8, 4].get(channels as usize)?, rate: RATE[rate as usize], rate_step: rate, layout: channels })
}

#[derive(Default, Clone)]
struct Stream { shape: Option<Shape>, decoder: Option<Decoder>, /** one block of sound */ sound: Vec<f32>, wrong: u64, total: u32, skip: u32, made: u64, cut: u32, /** since the start, for `busy` */ jobs: u64, read: u64, given: u64, rounds: u32, last: (u64, u64, u64, u32, u32) }
static STREAMS: Mutex<(u32, Option<HashMap<u32, Stream>>)> = Mutex::new((0, None));

impl Stream {
    fn reset(&mut self) { self.made = 0; self.cut = self.skip; if let Some(d) = &mut self.decoder { d.reset(); } }
    /// Goes through whole blocks while there is room for what they give. Returns bytes read, bytes made, pieces done.
    fn run(&mut self, input: &[u8], out: &mut [u8], many: bool) -> (u32, u32, u32) {
        let Some(s) = self.shape else { return (0, 0, 0) };
        // the sound says how many channels it has; the title makes its decoders for two, also for sounds with one. Counted as two,
        // a piece never fits, nothing is ever given, and the title asks again for good while it holds a lock
        let one = (s.channels * 2) as usize;
        let (mut read, mut made, mut pieces) = (0, 0, 0);
        while read + s.block as usize <= input.len() {
            let whole = s.samples * s.parts;
            let cut = self.cut.min(whole);
            let mut give = whole - cut;
            if self.total != 0 { give = give.min((self.total as u64 - self.made) as u32); }
            if made + give as usize * one > out.len() { break; }
            let from = &input[read..read + s.block as usize];
            match self.decoder.as_mut().map(|d| d.block(from, s.parts as usize, &mut self.sound)) {
                Some(Ok(())) => {}
                // a block that is wrong is silent, and the next ones do not build on it
                r => { if let Some(Err(e)) = r { if self.wrong == 0 { println!("NOTE  a sound that could not be decoded: {e}"); } } self.wrong += 1; self.sound.fill(0.0); if let Some(d) = &mut self.decoder { d.reset(); } }
            }
            for (to, v) in out[made..made + give as usize * one].chunks_exact_mut(2).zip(&self.sound[(cut * s.channels) as usize..]) { to.copy_from_slice(&((v * 32768.0).round() as i16).to_le_bytes()); }
            read += s.block as usize; made += give as usize * one; pieces += s.parts;
            self.cut -= cut; self.made += give as u64;
            if self.total != 0 && self.made == self.total as u64 { self.reset(); self.rounds += 1; break; } // the sound is over: from the start again
            if !many { break; }
        }
        (read as u32, made as u32, pieces)
    }
}

/// A job as we keep it in the title's own buffer. The title leaves 64 bytes for one that sets, 80 for one that decodes.
#[repr(C)]
#[derive(Clone, Copy)]
struct Job { mark: u32, stream: u32, flags: u64, input: u64, input_size: u64, side: u64, side_size: u64, out: u64, out_size: u64 }
const SETS: u32 = 0x5345_5453;
const RUNS: u32 = 0x5255_4e53;

pub extern "sysv64" fn control(at: *mut u8, stream: u32, flags: u64, input: u64, input_size: u64, side: u64, side_size: u64, _from: u64) -> u64 {
    let j = Job { mark: SETS, stream, flags, input, input_size, side, side_size, out: 0, out_size: 0 };
    unsafe { std::ptr::copy_nonoverlapping(&j as *const Job as *const u8, at, 48) };
    at as u64 + 64
}
pub extern "sysv64" fn run(at: *mut u8, stream: u32, flags: u64, input: u64, input_size: u64, out: u64, out_size: u64, side: u64, side_size: u64, _from: u64) -> u64 {
    unsafe { (at as *mut Job).write_unaligned(Job { mark: RUNS, stream, flags, input, input_size, side, side_size, out, out_size }) };
    at as u64 + 80
}

fn bytes<'a>(at: u64, n: u64) -> &'a [u8] { if at == 0 || n == 0 { &[] } else { unsafe { std::slice::from_raw_parts(at as *const u8, n as usize) } } }

fn work(j: &Job, s: &mut Stream) {
    let mut say: Vec<u8> = vec![0; 8]; // result and the decoder's own result
    let input = bytes(j.input, j.input_size);
    if j.mark == SETS {
        if j.flags & 0x4000 != 0 {
            s.shape = input.get(..4).and_then(|c| shape(c.try_into().unwrap()));
            if s.shape.is_none() { note("sound with settings that we cannot read"); say[0] = 2; }
            s.decoder = s.shape.and_then(|x| x.decoder());
            s.sound = vec![0.0; s.shape.map_or(0, |x| (x.samples * x.parts * x.channels) as usize)];
            (s.total, s.skip) = (0, 0);
        } else if j.flags >> 45 & 1 != 0 && input.len() >= 8 {
            s.total = u32::from_le_bytes(input[..4].try_into().unwrap());
            s.skip = u16::from_le_bytes([input[4], input[5]]) as u32;
        }
        if j.flags & 0x2000 != 0 { s.reset(); }
    } else {
        let room: &mut [u8] = if j.out == 0 || j.out_size == 0 { &mut [] } else { unsafe { std::slice::from_raw_parts_mut(j.out as *mut u8, j.out_size as usize) } };
        let (read, made, pieces) = s.run(input, room, j.flags & 0x1000 != 0);
        s.jobs += 1; s.read += read as u64; s.given += made as u64; s.last = (j.flags, j.input_size, j.out_size, read, made);
        if j.flags >> 47 & 1 != 0 { say.extend(read.to_le_bytes()); say.extend(made.to_le_bytes()); say.extend(s.made.to_le_bytes()); }
        if j.flags & 0x800 != 0 {
            let x = s.shape.unwrap_or(Shape { block: 0, parts: 0, samples: 0, channels: 0, rate: 0, rate_step: 0, layout: 0 });
            for v in [x.block, x.parts, x.block, x.samples] { say.extend(v.to_le_bytes()); }
        }
        if j.flags & 0x1000 != 0 { say.extend(pieces.to_le_bytes()); say.extend([0; 4]); }
    }
    if j.side != 0 {
        if say.len() as u64 > j.side_size { note("a sound job left less room for the answer than we expect"); }
        unsafe { std::ptr::copy_nonoverlapping(say.as_ptr(), j.side as *mut u8, say.len().min(j.side_size as usize)) };
    }
}

pub extern "sysv64" fn batch_start(_with: u32, at: *const u8, size: u64, _priority: i32, _wrong: u64, out: *mut u32) -> i32 {
    let mut all = STREAMS.lock().unwrap();
    let mut done = 0;
    while done < size {
        let mark = unsafe { (at.add(done as usize) as *const u32).read_unaligned() };
        let length = match mark { SETS => 64, RUNS => 80, _ => return BAD_BATCH };
        if done + length > size { return BAD_BATCH; }
        let mut j = Job { mark: 0, stream: 0, flags: 0, input: 0, input_size: 0, side: 0, side_size: 0, out: 0, out_size: 0 };
        unsafe { std::ptr::copy_nonoverlapping(at.add(done as usize), &mut j as *mut Job as *mut u8, if mark == SETS { 48 } else { 64 }) };
        match all.1.as_mut().and_then(|m| m.get_mut(&j.stream)) { Some(s) => work(&j, s), None => return BAD_BATCH }
        done += length;
    }
    all.0 = all.0 % 0x7fff_0000 + 1;
    unsafe { *out = all.0 };
    0
}
/// Every batch is done before its start comes back.
pub extern "sysv64" fn batch_wait(_with: u32, _batch: u32, _ms: u32, _wrong: u64) -> i32 { 0 }
pub extern "sysv64" fn batch_cancel(_with: u32, _batch: u32) -> i32 { 0 }
pub extern "sysv64" fn error_dump(_batch: u64, _wrong: u64) -> i32 { println!("NOTE  the title reports a wrong batch of sound jobs"); 0 }

/// The streams that did the most so far, for a run that is stuck.
pub fn busy() {
    let Ok(all) = STREAMS.try_lock() else { println!("SOUND the decoder itself is at work"); return };
    let mut l: Vec<_> = all.1.iter().flatten().collect();
    l.sort_by_key(|(_, s)| std::cmp::Reverse(s.jobs));
    for (k, s) in l.iter().take(3) { println!("SOUND stream {k:x}: {} jobs, {} KB read, {} KB given, {} times to its end, {} of {} samples, the last job (flags, room in, room out, read, given) {:x?}, {:?}", s.jobs, s.read >> 10, s.given >> 10, s.rounds, s.made, s.total, s.last, s.shape); }
}

pub extern "sysv64" fn initialize(_room: i64, out: *mut u32) -> i32 { unsafe { *out = 1 }; 0 }
pub extern "sysv64" fn finalize(_with: u32) -> i32 { 0 }
pub extern "sysv64" fn module(_with: u32, codec: u32, _room: i64) -> i32 { if codec == AT9 { 0 } else { println!("NOTE  a sound decoder that is not written: {codec}"); BAD } }
pub extern "sysv64" fn module_end(_with: u32, _codec: u32) -> i32 { 0 }
/// The marks hold the number of channels and the kind of sample; 16 whole bits is the only kind written.
pub extern "sysv64" fn create(_with: u32, codec: u32, flags: u64, out: *mut u32) -> i32 {
    if codec != AT9 || flags >> 7 & 7 != 0 { return BAD; }
    let mut all = STREAMS.lock().unwrap();
    let streams = all.1.get_or_insert_default();
    let Some(n) = (1..0x4000).map(|n| codec << 14 | n).find(|n| !streams.contains_key(n)) else { return BAD };
    streams.insert(n, Stream::default());
    unsafe { *out = n };
    0
}
pub extern "sysv64" fn destroy(_with: u32, n: u32) -> i32 { if STREAMS.lock().unwrap().1.as_mut().and_then(|m| m.remove(&n)).is_some() { 0 } else { NO_MEMBER } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_of_a_stream() {
        // 48000 a second, two channels, 192 bytes a piece, four pieces a block
        let v: u32 = 0xfe << 24 | 7 << 20 | 2 << 17 | 191 << 5 | 2 << 3;
        assert_eq!(shape(v.to_be_bytes()), Some(Shape { block: 768, parts: 4, samples: 256, channels: 2, rate: 48000, rate_step: 7, layout: 2 }));
        assert_eq!((shape([0; 4]), shape((v | 1 << 16).to_be_bytes()), shape((v | 7 << 17).to_be_bytes())), (None, None, None));
    }
    #[test]
    fn a_sound_with_one_channel_fits_its_room() {
        let mut s = Stream { shape: shape((0xfeu32 << 24 | 7 << 20 | 39 << 5 | 2 << 3).to_be_bytes()), total: 31744, skip: 256, sound: vec![0.0; 1024], ..Default::default() };
        s.reset();
        let mut out = [1u8; 2048];
        assert_eq!(s.run(&[1; 320], &mut out, true), (160, 1536, 4));
        assert_eq!(s.run(&[1; 320], &mut out, true), (160, 2048, 4));
    }
    #[test]
    fn a_batch_counts_right() {
        let settings = (0xfeu32 << 24 | 7 << 20 | 2 << 17 | 191 << 5 | 2 << 3).to_be_bytes();
        let (mut n, mut batch) = (0, 0);
        assert_eq!(create(1, 1, 0x411, &mut n), 0);
        let mut room = [0u64; 36];
        let at = room.as_mut_ptr() as *mut u8;
        let cut = [2500u64 | 100 << 32]; // 2500 samples in all, 100 left out at the start
        let input = [1u8; 768 * 4];
        let mut out = vec![1u8; 4 * 4096];
        let (mut set, mut info, mut cutting, mut side) = ([9u32; 2], [9u32; 6], [9u32; 2], [9u32; 8]);
        let mut p = control(at, n, 0x6001, settings.as_ptr() as u64, 8, set.as_mut_ptr() as u64, 8, 0);
        p = run(p as *mut u8, n, 0x801, 0, 0, 0, 0, info.as_mut_ptr() as u64, 24, 0);
        p = control(p as *mut u8, n, 0x2000_0000_2001, cut.as_ptr() as u64, 8, cutting.as_mut_ptr() as u64, 8, 0);
        p = run(p as *mut u8, n, 0x8000_0000_1001, input.as_ptr() as u64, input.len() as u64, out.as_mut_ptr() as u64, out.len() as u64, side.as_mut_ptr() as u64, 32, 0);
        assert_eq!(batch_start(1, at, p - at as u64, 0, 0, &mut batch), 0);
        assert_eq!((set, info, cutting), ([0; 2], [0, 0, 768, 4, 768, 256], [0; 2]));
        assert_eq!(side, [0, 0, 768 * 3, 2500 * 4, 0, 0, 12, 0]); // the third block ends the sound; the count starts again
        assert!(out[..10000].iter().all(|b| *b == 0) && out[10000..].iter().all(|b| *b == 1));
        assert_eq!((batch_start(1, [0u64; 8].as_ptr() as *const u8, 64, 0, 0, &mut batch), destroy(1, n), destroy(1, n)), (BAD_BATCH, 0, NO_MEMBER));
    }
}
