// Copyright 2026 The hyperloglogplus-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the vector test, and what the sketch gives for them, as text. This file compiles against this library
// and against the Rust crate, through `crate::Sketch`, so what it writes says where they differ. Each count is written
// as the bits of its `f64`.

use crate::Sketch;

pub const GROUPS: usize = 4;

pub const NAMES: [&str; 4] = ["new", "stream", "merge", "mismatch"];

// How many values a stream adds, at most.
const LONGEST: usize = 100000;

struct Stream {
    state: u64,
}

impl Stream {
    fn new(seed: u64) -> Stream {
        Stream { state: seed }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        mix(self.state)
    }

    // A hash of one of five kinds: any, one of a few thousand, with many zeros on the left, with the 39 low bits
    // clear, or with many zeros on the right.
    fn hash(&mut self, kind: u64) -> u64 {
        let r = self.next();
        if kind == 0 {
            r
        } else if kind == 1 {
            mix(r % 3000)
        } else if kind == 2 {
            r >> (self.next() % 64)
        } else if kind == 3 {
            r & 0xffff_ff80_0000_0000
        } else {
            r << (self.next() % 64)
        }
    }
}

fn mix(x: u64) -> u64 {
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn show(x: f64) -> String {
    if x.is_nan() {
        String::from("nan")
    } else {
        format!("{}", x.to_bits())
    }
}

// A sketch of precision `p` with `n` values of a kind added.
fn filled(p: u8, kind: u64, seed: u64, n: usize) -> Sketch {
    let mut sketch = match Sketch::new(p) {
        Some(sketch) => sketch,
        None => panic!("precision {} is in range", p),
    };
    let mut stream = Stream::new(seed);
    let mut i = 0;
    while i < n {
        sketch.insert(stream.hash(kind));
        i += 1;
    }
    sketch
}

pub fn group(number: usize) -> Vec<String> {
    let mut lines = Vec::new();
    if number == 0 {
        let mut p: u32 = 0;
        while p < 256 {
            lines.push(format!("new {} {}", p, Sketch::new(p as u8).is_some()));
            p += 1;
        }
    } else if number == 1 {
        let mut p: u8 = 4;
        while p <= 18 {
            let mut kind = 0;
            while kind < 5 {
                let mut sketch = filled(p, kind, 1000 * p as u64 + kind, 0);
                let mut stream = Stream::new(77 + 1000 * p as u64 + kind);
                let mut added = 0;
                let mut next = 0;
                while next <= LONGEST {
                    while added < next {
                        sketch.insert(stream.hash(kind));
                        added += 1;
                    }
                    lines.push(format!("stream {} {} {} {}", p, kind, added, show(sketch.count())));
                    next = next * 3 / 2 + 1;
                }
                kind += 1;
            }
            p += 1;
        }
    } else if number == 2 {
        let sizes: [usize; 6] = [0, 7, 300, 2000, 20000, 90000];
        let mut p: u8 = 4;
        while p <= 18 {
            let mut a = 0;
            while a < 6 {
                let mut b = 0;
                while b < 6 {
                    let kind = ((a + b) % 5) as u64;
                    let mut left = filled(p, kind, 5 + a as u64 + 100 * p as u64, sizes[a]);
                    let right = filled(p, (kind + 1) % 5, 9 + b as u64 + 100 * p as u64, sizes[b]);
                    let ok = left.merge(&right);
                    let first = show(left.count());
                    let mut stream = Stream::new(3 + p as u64);
                    let mut i = 0;
                    while i < 500 {
                        left.insert(stream.hash(0));
                        i += 1;
                    }
                    lines.push(format!("merge {} {} {} {} {} {}", p, sizes[a], sizes[b], ok, first, show(left.count())));
                    b += 1;
                }
                a += 1;
            }
            p += 1;
        }
    } else {
        let mut p: u8 = 4;
        while p <= 18 {
            let mut q: u8 = 4;
            while q <= 18 {
                let mut left = filled(p, 0, 1, 50);
                let right = filled(q, 0, 2, 50);
                let ok = left.merge(&right);
                lines.push(format!("mismatch {} {} {} {}", p, q, ok, show(left.count())));
                q += 1;
            }
            p += 1;
        }
    }
    lines
}
