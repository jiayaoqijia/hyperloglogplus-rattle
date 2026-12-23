// Copyright 2026 The hyperloglogplus-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Goes over the cases and compares each line with that of the file named on the command line, which tests/oracle
// wrote.

mod cases;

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

// The two cases where the Rust crate's count is one unit in the last place from this one. Both are linear counting
// with the quotient 512/354 = 8192/5664, whose logarithm the crate takes with glibc's `log`, which gives the float
// above the nearest one, and this port with `ln_nearest`, which gives the nearest. Each pair is this port's line, then
// the crate's. Any other difference fails.
const KNOWN: [(&str, &str); 2] = [
    ("stream 9 2 3595 4640851828827552573", "stream 9 2 3595 4640851828827552574"),
    (
        "merge 13 90000 7 true 4658866227337034557 4659927360138512948",
        "merge 13 90000 7 true 4658866227337034558 4659927360138512948",
    ),
];

fn is_known(ours: &str, theirs: &[u8]) -> bool {
    let mut k = 0;
    while k < KNOWN.len() {
        if ours == KNOWN[k].0 && theirs == KNOWN[k].1.as_bytes() {
            return true;
        }
        k += 1;
    }
    false
}

// The end of the line that starts at `from`.
fn line_end(data: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < data.len() && data[i] != b'\n' {
        i += 1;
    }
    i
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed = 0;
    let mut known = 0;
    let mut failed = 0;
    let mut from = 0;
    for number in 0..cases::GROUPS {
        let lines = cases::group(number);
        let mut wrong = 0;
        for line in &lines {
            let end = line_end(&data, from);
            if from < data.len() && line.as_bytes() == &data[from..end] {
                passed += 1;
            } else if from < data.len() && is_known(line, &data[from..end]) {
                known += 1;
                println!("known: {}", line);
            } else {
                failed += 1;
                wrong += 1;
                if wrong <= 3 {
                    println!("wrong: {}", line);
                    if from < data.len() {
                        println!("   not: {}", String::from_utf8_lossy(&data[from..end]));
                    }
                }
            }
            from = end + 1;
        }
        println!("{:<10} {:>8} cases, {} wrong", cases::NAMES[number], lines.len(), wrong);
    }
    if from < data.len() {
        println!("the file has more lines than there are cases");
        failed += 1;
    }
    println!("vector_test: {} passed, {} known differences of glibc's log, {} failed", passed, known, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
