// SPDX-License-Identifier: GPL-3.0-or-later
//! Two things for the linker.
//! Windows keeps its own things below 8 GB when asked to, so the title's memory lies at the same place in each run. Programs for
//! the graphics card hold that place as a number; when it changes, the card's driver has to make all of them anew.
//! And our icon, tools/art/gaslamp.ico, put into the form that the linker takes for things inside a program.
fn main() {
    println!("cargo:rustc-link-arg-bins=/HIGHENTROPYVA:NO");
    let ico = std::fs::read("tools/art/gaslamp.ico").expect("tools/art/gaslamp.ico");
    let half = |at: usize| u16::from_le_bytes([ico[at], ico[at + 1]]);
    let word = |at: usize| u32::from_le_bytes(ico[at..at + 4].try_into().unwrap()) as usize;
    let mut res = vec![];
    let mut add = |kind: u16, id: u16, data: &[u8]| {
        for v in [data.len() as u32, 32, (kind as u32) << 16 | 0xffff, (id as u32) << 16 | 0xffff, 0, 0x0409_1030, 0, 0] { res.extend(v.to_le_bytes()); }
        res.extend(data);
        res.resize(res.len().next_multiple_of(4), 0);
    };
    add(0, 0, &[]); // each such file begins with an empty one
    let mut list = ico[..6].to_vec();
    for i in 0..half(4) as usize {
        let e = 6 + 16 * i;
        add(3, i as u16 + 1, &ico[word(e + 12)..][..word(e + 8)]);
        list.extend(&ico[e..e + 12]);
        list.extend((i as u16 + 1).to_le_bytes());
    }
    add(14, 1, &list);
    let out = std::env::var("OUT_DIR").unwrap() + "/gaslamp.res";
    std::fs::write(&out, res).unwrap();
    println!("cargo:rustc-link-arg-bins={out}");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=tools/art/gaslamp.ico");
}
