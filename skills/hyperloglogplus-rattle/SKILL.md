---
name: hyperloglogplus-rattle
description: "Use hyperloglogplus-rattle, HyperLogLog++ for Rattle. Use when Rattle code (.rt files) needs an estimate of the number of distinct items in a stream (users, IPs, keys) in a few kilobytes, a merge of such sketches, or the register and rank of a hash; when porting Rust code that uses the `hyperloglogplus` crate; or when a proof has to say what the sparse code of a hash gives back. The accuracy of the estimate is not proved."
license: GPL-3.0-only
---

# hyperloglogplus-rattle

`HyperLogLogPlus` of the Rust crate `hyperloglogplus`: a sketch of 2^p registers of six bits, with a sparse form for
small sets, that estimates how many distinct items were added. It is proved that the sparse code of each hash gives
back its register and rank, that the parts keep their shape, and that nothing panics. The estimate is tested against
the crate, not proved.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `hyperloglogplus-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/hyperloglogplus-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "hyperloglogplus_rattle")
   local_path_override(module_name = "hyperloglogplus_rattle", path = "../hyperloglogplus-rattle")
   ```

3. Add `"@hyperloglogplus_rattle//hyperloglogplus"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use core::hash::{BuildHasherDefault, DefaultHasher};
use hyperloglogplus::HyperLogLogPlus;

let builder = BuildHasherDefault::<DefaultHasher>::new();      // SipHash
let mut sketch = match HyperLogLogPlus::new(14, builder) {     // precision 4 to 18
    Ok(sketch) => sketch,
    Err(_) => panic!("14 is a valid precision"),
};
sketch.insert(&user_id);          // any R: Hash, hashed by the builder's hasher
sketch.insert_hash(h);            // or a hash of 64 bits of your own
let n = sketch.count();           // f64; takes &mut self, as it merges the pending codes
sketch.merge(&other)?;            // Err(IncompatiblePrecision) if the precisions differ
```

- The builder is any `B: BuildHasher + Drop` whose hashes spread their bits evenly. Use SipHash, as above. Don't use
  `FoldState`, the default of Rattle's maps: for numbers it nearly doubles the estimate.
- Rattle's hashers give other hashes than Rust's, so the counts differ from those of a Rust program unless you pass the
  same hashes through `insert_hash`.
- **Missing**: `HyperLogLogPF`, serde, `insert_any` and the trait `HyperLogLog`. Don't write a stand-in that claims a
  proof.
- Precision 14 takes about 13 KiB and gives an error near 0.8%; each step up doubles the memory.

## Prove with it

The definitions are in `Rattle.hyperloglogplus.specs`:

| Function | Contract |
|:--|:--|
| `new(p, b)` | `result ≡ Err types.InvalidPrecision` exactly when `p < 4` or `18 < p`; on `Ok`, every register's content is 0 |
| `insert_hash(h)` | The content of register `index p h` becomes `max` of what it was and `rank p h`; every other stays |
| `insert(v)` | The same, for some hash `h < 2^64`: the one that the builder's hasher gives |
| `merge(other)` | `result ≡ Err types.IncompatiblePrecision` exactly when the precisions differ, and then nothing changes; on `Ok`, each register's content is the `max` of both |
| `count()` | The content stays as it was |
| `precision()`, `is_sparse()` | The precision, and whether it has no registers yet |
| `dense_parts(h, p)` | `(index p h, rank p h)`: the first p bits, and 1 + the leading zeros of the rest |
| `encode_hash(h, p)` | `encoded p h`, the sparse code |
| `decode_hash(c, p)` | For every `h < 2^64` with `c ≡ encoded p h`: `(rank p h, index p h)` |
| `RegistersPlus::get`, `set_greater`, `zeros` | `field buf j`, the larger value in one register, `zeros_in buf 0 count` |

The content of a sketch is, for each register i, the greatest rank among all that it holds for i, in its registers or
in its sparse codes: `elim s.registers [ None ↦ specs.sparse_rank s.precision s.sparse.buf s.tmpset i | Some r ↦
specs.dense_rank s.precision r.buf i ]`. `specs.sketch_of p hs` is the content after `new` and the hashes `hs`, and
`proofs/Theorems.antt` proves that it doesn't depend on their order or on repeats, and that the sketch of `xs ++ ys` is
the `max` of the two. Nothing says how close `count` is.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
