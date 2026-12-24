// SPDX-License-Identifier: GPL-3.0-or-later
//! Windows then keeps its own things below 8 GB, so the title's memory lies at the same place in each run. Programs for the
//! graphics card hold that place as a number; when it changes, the card's driver has to make all of them anew.
fn main() { println!("cargo:rustc-link-arg-bins=/HIGHENTROPYVA:NO"); println!("cargo:rerun-if-changed=build.rs"); }
