# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `hyperloglogplus`

The Rust crate `hyperloglogplus` 0.4.1 is by Anastasios (Tasos) Bakogiannis, as its license says, under the
[MIT license](licenses/hyperloglogplus/LICENSE.txt). Its source is in
[tabac/hyperloglog.rs](https://github.com/tabac/hyperloglog.rs).

| Files | Follow |
|:--|:--|
| `hyperloglogplus/src/sketch.rt` | The crate's `HyperLogLogPlus`: `new`, `insert`, `merge`, `count`, the codes of the sparse form, and the merge of the pending codes into the sparse list |
| `hyperloglogplus/src/registers.rt` | The crate's `RegistersPlus`, registers of six bits |
| `hyperloglogplus/src/encoding.rt` | The crate's `DifIntVec`, a list of varints of differences |
| `hyperloglogplus/src/estimate.rt` | The crate's linear counting, raw estimate and correction of the bias |
| `hyperloglogplus/src/constants.rt` | The crate's tables: the thresholds, the raw estimates and the biases at each precision |

The tables are those of the paper "HyperLogLog in Practice: Algorithmic Engineering of a State of The Art Cardinality
Estimation Algorithm" by Stefan Heule, Marc Nunkesser and Alexander Hall (EDBT 2013), as the crate gives them.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it.

## Rattle's standard library

The proofs cite lemmas of Rattle's standard library and of AnTT's library on numbers, bits and lists, under the Apache
License 2.0. They copy no text from them. `core::hash::FoldState` and `DefaultHasher`, which the tests and the example
use as builders, are part of that library.

## The random numbers of the tests and benchmarks

`tests/vector_test/src/cases.rs` and `bench/src/times.rs` have SplitMix64 by Guy Steele, Doug Lea and Christine Flood,
which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
