// SPDX-License-Identifier: GPL-3.0-or-later
//! Our own way from the finished picture to the window's size: each point is mixed from four by four around it with the weights of
//! Keys' cubic (1981), or, when the window is smaller, from as many as fall on it. Clean lines instead of soft or jagged ones.
use crate::{ops::*, spirv::{Build, Id}};

/// The program for one pair of sizes. It is pushed two numbers: which picture it reads and which it writes.
pub fn program(from: (u32, u32), to: (u32, u32)) -> Vec<u32> {
    let mut b = Build::new(&[CapabilityShader, CapabilityInt64, CapabilityPhysicalStorageBufferAddresses, CapabilityRuntimeDescriptorArray, CapabilityStorageImageWriteWithoutFormat], &[]);
    let (u, i, f, void) = (b.u32(), b.i32(), b.f32(), b.void());
    let (v2, i2, u3, f4) = (b.vec(u, 2), b.vec(i, 2), b.vec(u, 3), b.vec(f, 4));
    let block = b.block(&[(u, 0), (u, 4)], true);
    let push = b.global(StorageClassPushConstant, block, &[]);
    let list = |b: &mut Build, sampled: u32, binding: u32| { let kind = b.kind(TypeImage, &[f, 1, 0, 0, 0, sampled, 0]); let all = b.array(kind, None, None); (kind, b.global(StorageClassUniformConstant, all, &[&[DecorationDescriptorSet, 0], &[DecorationBinding, binding]])) };
    let (reads, writes) = (list(&mut b, 1, 0), list(&mut b, 2, 2));
    let me = b.global(StorageClassInput, u3, &[&[DecorationBuiltIn, BuiltInGlobalInvocationId]]);
    let main = b.id();
    let pick = |b: &mut Build, k: u32, (kind, all): (Id, Id)| { let p = b.ptr(StorageClassPushConstant, u); let k = b.c(k); let p = b.op(AccessChain, p, &[push, k]); let k = b.load(u, p); let p = b.ptr(StorageClassUniformConstant, kind); let p = b.op(AccessChain, p, &[all, k]); b.load(kind, p) };
    let (from_, to_) = (pick(&mut b, 0, reads), pick(&mut b, 1, writes));
    let me = b.load(u3, me);
    // for each direction: the places and how much each counts
    let mut lines: Vec<Vec<(Id, Id)>> = vec![];
    let mut spot = vec![];
    for (k, (n, m)) in [(from.0, to.0), (from.1, to.1)].into_iter().enumerate() {
        let x = b.op(CompositeExtract, u, &[me, k as u32]);
        spot.push(x);
        let x = b.op(ConvertUToF, f, &[x]);
        let step = n as f32 / m as f32;
        let wide = step.max(1.0);
        let (s, o) = (b.cf(step), b.cf(0.5 * step - 0.5));
        let x = b.op(FMul, f, &[x, s]); let x = b.op(FAdd, f, &[x, o]);
        let low = b.ext(f, GFloor, &[x]);
        let half = (2.0 * wide).ceil() as i32;
        let mut line = vec![];
        for j in 1 - half..=half {
            let j = b.cf(j as f32);
            let at = b.op(FAdd, f, &[low, j]);
            let d = b.op(FSub, f, &[x, at]); let d = b.ext(f, GFAbs, &[d]); let w = b.cf(1.0 / wide); let d = b.op(FMul, f, &[d, w]);
            let w = weight(&mut b, f, d);
            let (zero, last) = (b.cf(0.0), b.cf(n as f32 - 1.0));
            let at = b.ext(f, GFClamp, &[at, zero, last]);
            line.push((b.op(ConvertFToS, i, &[at]), w));
        }
        let mut sum = line[0].1;
        for (_, w) in &line[1..] { sum = b.op(FAdd, f, &[sum, *w]); }
        for l in &mut line { l.1 = b.op(FDiv, f, &[l.1, sum]); }
        lines.push(line);
    }
    let zero = b.ci(0);
    let mut out: Option<Id> = None;
    let mut near = vec![];
    let mid = |l: &[(Id, Id)], k: usize| k + 1 == l.len() / 2 || k == l.len() / 2;
    for (ky, (y, wy)) in lines[1].iter().enumerate() {
        let mut row: Option<Id> = None;
        for (kx, (x, wx)) in lines[0].iter().enumerate() {
            let c = b.op(CompositeConstruct, i2, &[*x, *y]);
            let v = b.op(ImageFetch, f4, &[from_, c, 2, zero]);
            if mid(&lines[1], ky) && mid(&lines[0], kx) { near.push(v); }
            let v = b.op(VectorTimesScalar, f4, &[v, *wx]);
            row = Some(match row { Some(r) => b.op(FAdd, f4, &[r, v]), None => v });
        }
        let v = b.op(VectorTimesScalar, f4, &[row.unwrap(), *wy]);
        out = Some(match out { Some(o) => b.op(FAdd, f4, &[o, v]), None => v });
    }
    // never brighter or darker than the four nearest: no pale lines beside dark ones
    let (mut low, mut high) = (near[0], near[0]);
    for n in &near[1..] { low = b.ext(f4, GFMin, &[low, *n]); high = b.ext(f4, GFMax, &[high, *n]); }
    let mut out = out.unwrap();
    if from.0 <= to.0 { out = b.ext(f4, GFClamp, &[out, low, high]); }
    let c = b.op(CompositeConstruct, v2, &[spot[0], spot[1]]);
    b.act(ImageWrite, &[to_, c, out]);
    b.act(Return, &[]);
    b.close(main, void, &[]);
    b.finish(ExecutionModelGLCompute, main, &[&[ExecutionModeLocalSize, 8, 8, 1]])
}
/// Keys' cubic for a distance of 0 or more.
fn weight(b: &mut Build, f: Id, d: Id) -> Id {
    let bo = b.bool();
    let mut line = |c: [f32; 4]| { let mut v = b.cf(c[0]); for c in &c[1..] { v = b.op(FMul, f, &[v, d]); let c = b.cf(*c); v = b.op(FAdd, f, &[v, c]); } v };
    let (near, far) = (line([1.5, -2.5, 0.0, 1.0]), line([-0.5, 2.5, -4.0, 2.0]));
    let (one, two, zero) = (b.cf(1.0), b.cf(2.0), b.cf(0.0));
    let is = b.op(FOrdLessThan, bo, &[d, two]); let far = b.op(Select, f, &[is, far, zero]);
    let is = b.op(FOrdLessThan, bo, &[d, one]); b.op(Select, f, &[is, near, far])
}

#[cfg(test)]
mod tests {
    /// The programs land in target/, for the SDK's spirv-val to look at.
    #[test]
    fn programs_for_larger_and_smaller_windows() {
        for (k, (from, to)) in [((1920, 1080), (3840, 2160)), ((3840, 2160), (1536, 864)), ((2560, 1440), (2560, 1080))].into_iter().enumerate() {
            let w = super::program(from, to);
            assert!(w[0] == 0x0723_0203 && w.len() > 500);
            std::fs::write(format!("{}/target/stretch{k}.spv", env!("CARGO_MANIFEST_DIR")), w.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
    }
}
