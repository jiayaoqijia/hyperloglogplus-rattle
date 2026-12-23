// Copyright 2026 The hyperloglogplus-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

use core::hash::FoldState;
use hyperloglogplus::HyperLogLogPlus;

// A sketch, as the cases use it. The cases give the hashes themselves.
pub struct Sketch {
    inner: HyperLogLogPlus<FoldState>,
}

impl Sketch {
    pub fn new(precision: u8) -> Option<Sketch> {
        match HyperLogLogPlus::new(precision, FoldState) {
            Ok(inner) => Some(Sketch { inner: inner }),
            Err(_) => None,
        }
    }

    pub fn insert(&mut self, hash: u64) {
        self.inner.insert_hash(hash);
    }

    pub fn count(&mut self) -> f64 {
        self.inner.count()
    }

    pub fn merge(&mut self, other: &Sketch) -> bool {
        self.inner.merge(&other.inner).is_ok()
    }
}

fn main() {
    times::all();
}
