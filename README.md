<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">hyperloglogplus-rattle</h1>

<p align="center">
  <strong>HyperLogLog++, the counter of distinct items, with its sparse and dense forms proved to agree</strong>
  <br />
  The Rust crate <a href="https://github.com/tabac/hyperloglog.rs"><code>hyperloglogplus</code></a>, in part, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20hyperloglogplus%200.4.1-3%2C121%20cases-blue" alt="tested against hyperloglogplus 0.4.1: 3,121 cases" /></a>
  <img src="https://img.shields.io/badge/port-partial-orange" alt="port: partial" />
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/tabac/hyperloglog.rs"><img src="https://img.shields.io/badge/port%20of-hyperloglogplus-dea584?logo=rust&amp;logoColor=white" alt="port of: hyperloglogplus" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!IMPORTANT]
> **This is a research project, and it isn't ready for production. It is a partial port.** Rattle is itself a research
> preview, and nobody has audited this code for security.
>
> Proved, for every hash: the register and the rank that the dense sketch takes from it, its sparse code, and that the
> code gives back exactly that register and rank. Proved of what a sketch holds, the greatest rank of each register:
> `new` holds 0 everywhere, `insert_hash` raises one register to its hash's rank, `merge` takes the greater of both
> sketches in each register, and `count` keeps it, in the sparse and the dense form; so the order of the items doesn't
> matter, a repeated item changes nothing, and a merge is the sketch of both sets together. Proved too: the packed
> registers, the varints, the sizes, and that nothing panics, overflows or runs for ever. `insert` is proved to add some
> hash of 64 bits, the hasher's. Only tested: the estimate itself. Linear counting, the raw estimate and the bias from
> the tables are proved only to be free of panics, and no accuracy is proved; that `count` gives the crate's bits, and
> that the merge of the pending codes keeps each code once, are tested: in 3,121 cases, two of which are one unit in
> the last place apart, where glibc's `log` misses the nearest float. Missing: the plain `HyperLogLogPF` of the crate, serialization
> with serde, and `insert_any`. The pending codes are a `Vec` here, not a `HashSet`. It runs on x86-64 Linux only. The
> rest is [missing](#what-is-missing).

How many distinct users, IPs or keys went through? An exact answer needs memory for each of them. HyperLogLog answers
with a few kilobytes and an error near 1%: it hashes each item, takes the first bits of the hash as a register and
keeps in that register the largest number of leading zeros seen in the rest. HyperLogLog++, from Google, adds a sparse
form for small sets, which keeps short codes of the hashes in a sorted list of varints and turns into the registers
when that list grows, and a correction of the bias from tables. The two forms have to agree, or the count jumps when
the sketch turns dense. Here it is proved that they do: the code of each hash gives back exactly the register and the
rank that the dense sketch would take, at each precision from 4 to 18.

```rust
let builder = BuildHasherDefault::<DefaultHasher>::new();   // SipHash, with fixed keys
let mut sketch = HyperLogLogPlus::new(14, builder)?;         // 2^14 registers, about 13 KiB
sketch.insert(&user_id);                                     // or insert_hash(h) for a hash of your own
let distinct = sketch.count();                               // an estimate, f64
sketch.merge(&other)?;                                       // the union of two sketches of the same precision
```

| Claim | Basis |
|:--|:--|
| A hash's register is its first p bits, and its rank 1 + the leading zeros of the rest, as the crate computes them | **Proved** |
| `encode_hash` gives the sparse code of a hash, and `decode_hash` gives back that hash's register and rank, for every hash and precision | **Proved** |
| `set_greater` keeps the larger of two values in one register of six bits and leaves the others; the count of zeros stays right | **Proved** |
| The list of varints reads back each number that was pushed, and the sparse list stays such a list through every merge | **Proved** |
| `new` fails exactly for a precision outside 4 to 18, and `merge` exactly for two precisions that differ | **Proved** |
| A new sketch holds 0 in each register; `insert_hash` raises the register of its hash to the hash's rank and leaves the others; `merge` keeps the greater of both sketches in each register; `count` changes nothing it holds | **Proved**, in both forms |
| The order of the items doesn't matter, an item that comes twice changes nothing, and a merge holds what one sketch of both sets holds | **Proved**, from the above |
| Nothing panics or overflows, and every call ends | **Proved** |
| `count` gives the bits of the Rust crate's estimate in 3,119 of 3,121 cases, of up to 100,000 items and merges of sketches; in two it is one unit in the last place apart, where glibc's `log` misses the nearest float | **Tested** |
| Inserting and merging take less time than in the Rust crate, and `count` of a dense sketch 1.4 times as long | **Measured**, on one machine |
| The plain `HyperLogLogPF`, serde, `insert_any` | **Missing** |

The Rust crate is widely used. On 23 December 2026, crates.io counted 14.07 million downloads of it and 17 crates that
depend on it. Among these are `cardinality-estimator`, `lance-encoding` and `xan`.

## Features

- **The two forms agree, proved.** The sparse code of a hash, decoded, is the register and the rank of the dense form,
  stated in [`hyperloglogplus/specs/Lib.antt`](hyperloglogplus/specs/Lib.antt) as arithmetic on the hash.
- **The crate's own code**: registers of six bits, five to a word of 32 bits; codes of 32 bits with a flag in the
  lowest bit; differences of sorted codes as varints; the bias tables of Heule, Nunkesser and Hall.
- **Exact sizes**: 2^p registers, a sparse list that turns dense past 4 · 2^p / 5 bytes, and pending codes below a
  hundredth of that, as in the crate.
- **No `unsafe`**, and no panics: the crate's `unwrap`s and indexing are proved to be safe, or guarded where the crate
  would panic on input that never comes.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it:

```bash
git clone https://github.com/jiayaoqijia/hyperloglogplus-rattle.git
cd hyperloglogplus-rattle
```

Check every proof, run the example, and compare with the Rust crate:

```bash
bazel build //...
bazel run //example

# Write what the Rust crate gives for each test case. This needs only Rust.
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/hyperloglogplus.txt

# Compare the proved program with it
bazel run //tests/vector_test -- $PWD/tests/vectors/hyperloglogplus.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about twelve minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "hyperloglogplus_rattle")
local_path_override(module_name = "hyperloglogplus_rattle", path = "../hyperloglogplus-rattle")
```

Then depend on the library in a `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@hyperloglogplus_rattle//hyperloglogplus",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts are in
[`hyperloglogplus/src`](hyperloglogplus/src), and the definitions that they use in
[`hyperloglogplus/specs/Lib.antt`](hyperloglogplus/specs/Lib.antt):

```rattle
pub fn dense_parts(hash: u64, p: u8) -> (usize, u32)
    requires { (4 ≤ p) × (p ≤ 18) }
    ensures { (result.0 ≡ specs.index p hash) × (result.1 ≡ specs.rank p hash) }

pub fn encode_hash(hash: u64, p: u8) -> u32
    requires { (4 ≤ p) × (p ≤ 18) }
    ensures { result ≡ specs.encoded p hash }

pub fn decode_hash(code: u32, p: u8) -> (u32, usize)
    requires { (4 ≤ p) × (p ≤ 18) }
    ensures {
        (h : ℕ) → h < 2 ^ 64 → code ≡ specs.encoded p h → (result.0 ≡ specs.rank p h) × (result.1 ≡ specs.index p h)
    }
```

The definitions say what the crate does with the bits, as numbers:

```
index p h = h / 2 ^ (64 - p)                                   -- the first p bits
rank_of w low = cond (eqb low 0) (w + 1) (w - log2 low)        -- 1 + the leading zeros of `low`, of w bits
rank p h = rank_of (64 - p) (h % 2 ^ (64 - p))
encoded p h = cond (eqb (h / 2 ^ 39 % 2 ^ (25 - p)) 0)         -- are the bits from p to 25 all 0?
                   (h / 2 ^ 39 * 128 + rank 25 h * 2 + 1)      --   then 25 bits, the rank at 25, and a flag
                   (h / 2 ^ 39 * 2)                            --   else the first 25 bits alone
```

What a sketch holds is, for each register i, the greatest rank among all that it holds for i. A dense sketch holds
`field words i`, its register. A sparse one holds codes, in its sparse list and among its pending codes, and each code
gives a register and a rank by `decode_hash`'s arithmetic. The contracts of `new`, `insert_hash`, `merge` and `count`
say what each does to it. `insert_hash`'s, with CONTENT standing for that function of the sketch:

```rattle
pub fn insert_hash(&mut self, hash: u64)
    ensures precision { self.new.precision ≡ self.old.precision }
    ensures content {
        (i : ℕ) → CONTENT(self.new) i
            ≡ cond (eqb i (specs.index self.old.precision hash))
                (max (CONTENT(self.old) i) (specs.rank self.old.precision hash))
                (CONTENT(self.old) i)
    }
```

From the contracts follow the theorems of [`proofs/Theorems.antt`](hyperloglogplus/proofs/Theorems.antt), about
`sketch_of p hs`, which holds what a new sketch holds once it is given the hashes `hs`:

```
sketch_of-moves  : Permᴰ xs ys → sketch_of p xs i ≡ sketch_of p ys i              -- the order doesn't matter
sketch_of-again  : sketch_of p (h ∷ h ∷ hs) i ≡ sketch_of p (h ∷ hs) i            -- nor does a repeat
sketch_of-append : sketch_of p (xs ++ ys) i ≡ max (sketch_of p xs i) (sketch_of p ys i)   -- what merge gives
```

```mermaid
flowchart LR
    src["<b>hyperloglogplus/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>hyperloglogplus/specs</b><br/>index, rank, codes, varints"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>hyperloglogplus/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Part | Promise |
|:--|:--|
| `dense_parts` | The register is the first p bits of the hash, and the rank is 1 + the leading zeros of the rest |
| `encode_hash` | The sparse code of the hash, by `encoded` |
| `decode_hash` | For any hash with that code, its register and rank at precision p: the sparse and the dense form agree |
| `RegistersPlus` | 2^p registers of six bits; `get` reads one, `set_greater` keeps the larger value in one and changes no other, `zeros` is the number at 0 |
| `DifIntVec` | `push` appends the varint of the difference from the last number, and `next` reads back that number and where the next one starts |
| The sparse list | Always the varints of a list of numbers of 32 bits; `merge_codes`, `settle` and `to_registers` keep it so, and `to_registers` makes 2^p registers |
| `HyperLogLogPlus` | Its precision stays from 4 to 18, its sizes are 2^p, 2^24 and 4 · 2^p / 5, its registers are 2^p when dense, and its pending codes and sparse list stay within the crate's bounds |
| `new`, `merge` | `new` gives `InvalidPrecision` exactly for a precision outside 4 to 18, and `merge` gives `IncompatiblePrecision` exactly when the precisions differ, and then changes nothing |
| What a sketch holds | For each register, the greatest rank of all that the sketch holds for it. `new` holds 0; `insert_hash h` raises register `index p h` to `rank p h`, if that is greater, and leaves every other; `insert` does that for some hash; `merge` gives the greater of both in each register; `count`, `settle`, `merge_codes` and `to_registers` keep it |
| `Theorems` | The content after a list of hashes doesn't depend on their order or on repeats, and that of two lists one after the other is the greater of their two, register by register |
| Everything | Nothing panics or overflows, no index is out of bounds, and every loop ends. This holds for the estimates too |

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`hyperloglogplus/src`](hyperloglogplus/src), and the definitions above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's
  [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The estimate itself is not proved: the proofs say nothing about how close `count` comes to the true number, nor that
it gives the crate's bits. The content says which ranks a sketch holds, not how many codes its sparse list keeps, and
the sparse estimate counts those codes: that no code is kept twice is tested. [SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `hyperloglogplus` | 1,193 | 230 | 2,237 |

The crate's tables, 5,688 numbers in 717 lines, are most of the code. Most of the proofs are about bits. The sparse code
needed facts at each of the fifteen precisions, which `omega` proves once a precision is a number: there it can divide
by the powers of two. On top of those, the rank of a code at precision 25 is shown to be the rank at p plus 25 - p when
the bits between are 0, and to come from the place of the highest bit of those bits otherwise. The registers needed
lemmas on a field of six bits in a word: that writing one leaves the others, and how the count of zeros moves. The
varints needed a step for each byte, for numbers of up to five bytes. The merge of the pending codes into the sparse
list has one invariant: what was written is the varints of some list, what is left to read is the varints of the rest,
and the bytes stay below five for each code taken.

What a sketch holds took most of the new proofs. The ranks of a list of codes are kept through the sort of the pending
codes, which gives only a permutation, by an induction on it; through the merge, by an invariant that what was written,
the code held back and what is left to read on both sides together hold what the two lists held; and through
`to_registers`, by one that the registers and the codes left to read hold what the list held. `merge` has five loops,
each with a clause of that kind.

## Design

**The code is the crate's.** A hash goes one of two ways:

```mermaid
flowchart LR
    h["hash of 64 bits"] --> dense{"dense?"}
    dense -- "yes" --> parts["register = first p bits<br/>rank = 1 + leading zeros"]
    parts --> reg["set_greater"]
    dense -- "no" --> code["encode_hash:<br/>a code of 32 bits"]
    code --> pending["pending codes"]
    pending -- "more than 1% of the<br/>dense size" --> merge["sort, merge into the<br/>sparse list of varints"]
    merge -- "list longer than<br/>the dense size" --> to["decode each code<br/>into registers"]
    to --> reg
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class parts,code,merge,to step
    class reg done
```

`count` merges the pending codes first. A sparse sketch counts by linear counting over 2^24 virtual registers, one for
each distinct code. A dense one uses linear counting while it is below the crate's threshold for its precision, and else
the raw estimate of HyperLogLog, less the bias that the tables give for it when it is below five times the number of
registers. The bias is interpolated between two points of the table, which `estimate_bias` finds with the same probes as
the `binary_search_by` of Rust's standard library, which the crate calls: the tables of precision 5 and 6 are not
sorted, so another search could find other points.

The floats are carried in `MaybeNan`, since the plain float operators of Rattle require that no NaN comes out, and
counts are converted to `f64` through `u32`, which every `f64` holds exactly; `2^r` is built from its bits. Each gives
the same `f64` as the crate.

## API

| Part | Available |
|:--|:--|
| `HyperLogLogPlus<B>` | `new`, `insert`, `insert_hash`, `count`, `merge`, `precision`, `is_sparse` |
| Its parts | `dense_parts`, `encode_hash`, `decode_hash`, `RegistersPlus`, `HyperLogLogError` |

### What is missing

- `HyperLogLogPF`, the crate's HyperLogLog without the sparse form and the bias tables, and its registers of five bits.
- Serialization with serde, which the crate always derives.
- `insert_any`, and the crate's type parameter `H` for the type of the items: `insert` here takes any `R: Hash`.
- The trait `HyperLogLog`: the methods are on the struct.

### What is different

- The pending codes are a `Vec`, deduplicated when they are merged into the sparse list, and not a `HashSet`. A code
  that comes twice is held twice until the next merge, so merges come sooner, but the sparse list after each merge,
  and the count, are the same: the list is the set of codes, and the sketch turns dense once its varints pass the same
  size. The tests compare the counts.
- `to_registers` and `merge` pass over a code whose rank would not fit in a register. No code from `encode_hash` is
  such, as `decode_hash` proves; the crate would panic on one.
- `estimate_bias` keeps the index of the table within the run of its precision, where the crate would panic. Only a NaN
  raw estimate could leave it, and the raw estimate is never a NaN.
- `insert` hashes with the builder's hasher, as the crate does. With a builder of Rattle's standard library the hashes,
  and so the counts, differ from those of Rust's. The hash has to spread its bits evenly: SipHash does, as
  `BuildHasherDefault<DefaultHasher>`, but `FoldState`, the default of Rattle's maps, doesn't for numbers, and with it
  the example counts 94,218 of 50,000 values.
- `linear_count` takes the logarithm with Rattle's `ln_nearest`, which gives the nearest float. The crate's `ln` is
  glibc's, which may miss it by one, as it does for 512/354: the two cases of the tests that differ.

## Use it with an AI model

[`skills/hyperloglogplus-rattle`](skills/hyperloglogplus-rattle/SKILL.md) is a skill for Claude Code and other tools
that read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each
part promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/hyperloglogplus-rattle
/plugin install hyperloglogplus-rattle@hyperloglogplus-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
mkdir -p ~/.claude/skills
cp -r skills/hyperloglogplus-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Count the distinct IP addresses in a log with a sketch of precision 14, and merge the sketches of two days.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`hyperloglogplus/src`](hyperloglogplus/src) | The code, with its contracts |
| [`hyperloglogplus/specs`](hyperloglogplus/specs) | The definitions of the register, the rank, the codes and the varints |
| [`hyperloglogplus/proofs`](hyperloglogplus/proofs) | The proofs |
| [`example`](example) | A count of distinct values, and a proof that a code keeps its register and rank, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes what the Rust crate gives |
| [`tests/vector_test`](tests/vector_test) | The test cases, and the proved program that compares |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The same [source](tests/vector_test/src/cases.rs) is compiled with the Rust crate and with this library. The Rust side
uses a hasher that gives back the hash it is given, so both sketches see the same hashes. The cases:

- `new` at each precision from 0 to 255;
- at each precision from 4 to 18, five streams of up to 100,000 hashes, counted after 0, 1, 2, 4, 7, … items, each
  half again: any hashes, hashes of 3,000 values that repeat, hashes with many zeros on the left, hashes with the 39
  low bits clear, and hashes with many zeros on the right;
- at each precision, merges of sketches of 0, 7, 300, 2,000, 20,000 and 90,000 items, sparse and dense, each counted
  after the merge and after 500 more items;
- merges of sketches of every two precisions, which fail when they differ.

Each case writes a line with the bits of the count, and the proved program compares its lines with those of the Rust
crate 0.4.1: 3,121 cases, with 27,420,360 hashes added in all. 3,119 give the same bits. The other two are one
unit in the last place apart, and both are the logarithm of 512/354, which glibc's `log`, and so the crate, rounds the
wrong way, and this port the right way. The test names these two in its source, and reports them as known; any other
difference fails it.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Twenty-three planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `dense_parts` sets the guard bit at `p - 5`, not `p - 1`
- `encode_hash` takes the long code when the bits from p to 25 are 0 or 1, not only 0
- `decode_hash` adds `24 - p` to the rank of a long code, not `25 - p`
- `RegistersPlus::get` reads the word of `index / 4`, and `set_greater` that of `(index + 1) / 5`
- `DifIntVec::push` counts each number twice, and `next` gives the place of the last byte, not of the next number
- `new` accepts the precision 19, and `merge` accepts two precisions when the first is the smaller
- `merge_codes` passes over a repeated code without going on to the next
- `to_registers` makes half the registers, and `insert_hash` merges only when the pending codes reach a tenth of the
  dense size, not a hundredth

Each was refused because a contract or a step was no longer proved: a goal stayed open, such as a bound of an index, the
end of a loop or the contract of `new`, or `omega` showed values at which a proof's step fails. Ten more were refused
too: the rank without its 1 and the guard bit at `p` in `dense_parts`, no flag in a long code, the register of a code
taken from bit 31, a mask of five bits in `get`, a shift by 5 and two ways to count the zeros wrong in `set_greater`,
`push` without the bit that says more follows, and `to_registers` that doesn't carry the last code on. They aren't
counted, because they were refused only where a proof named a step that was no longer there or had another type. The
sources were put back after each, and those are the ones that build.

Eleven more were planted against what a sketch holds:

- `insert_hash` adds nothing: rank 0 to a dense sketch, and a code of rank 0 to a sparse one
- `insert_hash` writes half the rank to a dense sketch, and the code of `hash >> 1` to a sparse one
- `new` always fails, and so does `merge`
- `merge` passes over the other's first pending code, halves the ranks that it reads from the other's sparse list, or
  halves those of the other's registers
- `to_registers` writes half the rank of each code
- `settle` forgets the pending codes, and `count` clears the sparse list

Six were refused by an open goal or by `omega` with values at which the step fails: both that always fail, `merge`
without the first code and with half the other's registers, `settle` and `count`. The other five were refused where a
proof of the content expected the rank and found the planted value, such as 0 for the rank of the hash. Four more were
refused but aren't counted, because only the name or the type of a step changed: `insert_hash` with an empty body,
`to_registers` that passes over a rank of 63, and `merge_codes` that drops a code or passes over a greater one.

</details>

## Benchmarks

The lower the better. `Rust` is `hyperloglogplus` 0.4.1, compiled by rustc 1.97 with LTO. Rattle always assumes a
processor with AVX2, and the last column lets rustc assume it too.

| Operation | This port | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `insert_hash`, a sketch of precision 14, the first 2,000 hashes, for each | 137 ns | 175 ns | 154 ns |
| `insert_hash`, precision 14, 10^6 hashes, for each | 8.36 ns | 9.71 ns | 9.09 ns |
| `insert_hash`, precision 18, 10^6 hashes, for each | 56.4 ns | 60.5 ns | 56.2 ns |
| `count`, sparse, precision 14, 2,000 hashes | 21.4 µs | 26.1 µs | 26.6 µs |
| `count`, dense, precision 14 | 33.6 µs | 24.3 µs | 24.3 µs |
| `count`, dense, precision 18 | 563 µs | 396 µs | 402 µs |
| `merge` of two dense sketches, precision 14 | 27.4 µs | 80.7 µs | 85.1 µs |
| `merge` of two sparse sketches of 2,000 hashes, precision 14 | 81.3 µs | 182 µs | 185 µs |

Inserting is a little faster here, and merging two to three times as fast. A `Vec` of pending codes takes less work than
a `HashSet`, and the crate reads the other sketch's registers through an iterator that it flattens, where this port
reads them by index; these are likely the reasons, but they weren't measured apart. `count` of a dense sketch takes
about 1.4 times as long. Most of it is the sum of 2^-r over the registers, with one division each in both, and here each
register is read by its own division by 5 and a check of its bounds. At precision 18 the registers take 205 KiB, more
than the first cache holds, which likely makes that `insert_hash` slow on both sides.

Measured on an Intel Xeon at 2.2 GHz that other programs used too. Each number is the least of 45 measurements, 9 in
each of 5 runs, with the three programs in turn. A sparse `count` merges the pending codes first, so it rewrites the
sparse list each time, in both.

`cargo run --release --manifest-path bench/rust/Cargo.toml` and `bazel run //bench` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, this code has had no security audit and has no users yet, and part of the crate is
missing.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `hyperloglogplus` there.

### Is the estimate proved to be accurate?

No. The error of HyperLogLog is a statement about random hashes, and nothing here is proved about it. What is proved is
that the sketch does what the crate's code does with the bits, that its two forms agree, and that each register holds
the greatest rank of the items that were added to it. The tests show that the
estimate has the crate's bits.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //hyperloglogplus:hyperloglogplus.dev` is faster than a build
and lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/hyperloglogplus-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

hyperloglogplus-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use,
study, change and share it. If you distribute a program that contains it, that program has to be under a compatible
license, with its source.

The code follows the Rust crate [`hyperloglogplus`](https://github.com/tabac/hyperloglog.rs) by Anastasios
Bakogiannis, which is under the MIT license, and its tables come from the paper of Stefan Heule, Marc Nunkesser and
Alexander Hall. The crate's author has no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from
where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
