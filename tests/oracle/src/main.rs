// Copyright 2026 The hyperloglogplus-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `hyperloglogplus` 0.4.1 gives for each case of `tests/vector_test/src/cases.rs`, one
//! line for each case.

use std::hash::{BuildHasher, Hasher};
use std::io::Write;

use hyperloglogplus::{HyperLogLog, HyperLogLogPlus};

#[path = "../../vector_test/src/cases.rs"]
mod cases;

// A hasher that gives back the `u64` it was given, so that the cases give the hashes.
pub struct Pass(u64);

impl Hasher for Pass {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, _bytes: &[u8]) {
        panic!("the cases hash only u64");
    }

    fn write_u64(&mut self, number: u64) {
        self.0 = number;
    }
}

#[derive(Clone)]
pub struct PassState;

impl BuildHasher for PassState {
    type Hasher = Pass;

    fn build_hasher(&self) -> Pass {
        Pass(0)
    }
}

pub struct Sketch {
    inner: HyperLogLogPlus<u64, PassState>,
}

impl Sketch {
    pub fn new(precision: u8) -> Option<Sketch> {
        HyperLogLogPlus::new(precision, PassState).ok().map(|inner| Sketch { inner })
    }

    pub fn insert(&mut self, hash: u64) {
        self.inner.insert(&hash);
    }

    pub fn count(&mut self) -> f64 {
        self.inner.count()
    }

    pub fn merge(&mut self, other: &Sketch) -> bool {
        self.inner.merge(&other.inner).is_ok()
    }
}

fn main() {
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    for number in 0..cases::GROUPS {
        for line in cases::group(number) {
            writeln!(out, "{}", line).unwrap();
        }
    }
}
