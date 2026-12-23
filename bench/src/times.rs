// Copyright 2026 The hyperloglogplus-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the sketch. This file also compiles against the Rust crate `hyperloglogplus`, through `crate::Sketch`, with
// which it compares: see README.md. Each time is the best of several runs.

use crate::Sketch;
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 9;

fn report(name: &str, best: u64, items: usize) {
    let hundredths = best * 100 / items as u64;
    println!("{:<30} {:>9}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn mix(x: u64) -> u64 {
    let mut z = x.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn fresh(p: u8) -> Sketch {
    match Sketch::new(p) {
        Some(sketch) => sketch,
        None => panic!("a valid precision"),
    }
}

fn filled(p: u8, n: u64, seed: u64) -> Sketch {
    let mut sketch = fresh(p);
    let mut i = 0;
    while i < n {
        sketch.insert(mix(seed + i));
        i += 1;
    }
    sketch
}

// Adding `n` hashes to a new sketch of precision `p`, a time for each hash.
fn inserts(name: &str, p: u8, n: u64) {
    let mut best = u64::MAX;
    let mut run = 0;
    while run < RUNS {
        let mut sketch = fresh(p);
        let start = Instant::now();
        let mut i = 0;
        while i < n {
            sketch.insert(black_box(mix(i)));
            i += 1;
        }
        let took = start.elapsed().as_nanos() as u64;
        black_box(sketch.count());
        if took < best {
            best = took;
        }
        run += 1;
    }
    report(name, best, n as usize);
}

// One count of a sketch that holds `n` hashes.
fn counts(name: &str, p: u8, n: u64) {
    let mut sketch = filled(p, n, 1);
    black_box(sketch.count());
    let mut best = u64::MAX;
    let mut run = 0;
    while run < RUNS {
        let start = Instant::now();
        let mut k = 0;
        while k < 20 {
            black_box(sketch.count());
            k += 1;
        }
        let took = start.elapsed().as_nanos() as u64;
        if took < best {
            best = took;
        }
        run += 1;
    }
    report(name, best, 20);
}

// Merging a sketch of `n` hashes into another of `n`.
fn merges(name: &str, p: u8, n: u64) {
    let other = filled(p, n, 7);
    let mut best = u64::MAX;
    let mut run = 0;
    while run < RUNS {
        let mut sketch = filled(p, n, 3);
        let start = Instant::now();
        black_box(sketch.merge(&other));
        let took = start.elapsed().as_nanos() as u64;
        if took < best {
            best = took;
        }
        run += 1;
    }
    report(name, best, 1);
}

pub fn all() {
    inserts("insert, sparse (p 14, 2000)", 14, 2000);
    inserts("insert, to dense (p 14, 1e6)", 14, 1000000);
    inserts("insert, to dense (p 18, 1e6)", 18, 1000000);
    counts("count, sparse (p 14, 2000)", 14, 2000);
    counts("count, dense (p 14, 1e6)", 14, 1000000);
    counts("count, dense (p 18, 1e6)", 18, 1000000);
    merges("merge, dense (p 14, 1e5)", 14, 100000);
    merges("merge, sparse (p 14, 2000)", 14, 2000);
}
