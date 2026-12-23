# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The sparse and the dense form agree.** The contracts are in [`hyperloglogplus/src`](hyperloglogplus/src), and the
definitions that they use in [`hyperloglogplus/specs/Lib.antt`](hyperloglogplus/specs/Lib.antt).

- `dense_parts` gives the register of a hash, its first p bits, and its rank, 1 + the leading zeros of the other 64 - p
  bits, at each precision p from 4 to 18.
- `encode_hash` gives the sparse code of a hash, as `encoded` defines it: the first 25 bits and a flag of 0 if the bits
  from p to 25 are not all 0, and else the first 25 bits, the rank of the last 39 bits and a flag of 1.
- `decode_hash` gives, for any hash whose code it is given, that hash's rank and register at precision p: exactly what
  `dense_parts` gives. So a sketch counts the same items whether they went through its sparse list or straight into
  its registers.

**A sketch holds what was added to it.** The content of a sketch is, for each register, the greatest rank among all
that it holds for that register: in its registers when it is dense, and else in the codes of its sparse list and its
pending codes, each code's rank and register taken by `decode_hash`'s arithmetic.

- `new` makes a sketch whose content is 0 for every register.
- `insert_hash h` raises the content of register `index p h` to `rank p h`, if that is greater, and leaves every other.
  `insert` does the same for some hash of 64 bits, the one that the builder's hasher gives.
- `merge` of two sketches of the same precision gives, for each register, the greater of their two contents. When the
  precisions differ it gives the error and changes nothing.
- `count`, and the steps that it and `insert_hash` take inside, keep the content: merging the pending codes into the
  sparse list, and turning the sparse list into registers.
- From these, in [`proofs/Theorems.antt`](hyperloglogplus/proofs/Theorems.antt): the content after a list of hashes
  doesn't depend on their order, a hash that comes again changes nothing, and the content after two lists one after
  the other is the greater of their contents, register by register, which is what `merge` gives.

**The parts keep their shape.**

- `RegistersPlus` holds 2^p registers of six bits, five to a word. `get` reads one, `set_greater` writes the larger of
  the old and the new value into one and leaves every other, and `zeros` is the number of registers at 0.
- `DifIntVec` is a list of varints of differences. `push` appends the varint of the difference from the last number,
  and `next` reads the number back with the place where the next one starts, for numbers of 32 bits.
- The sparse list of a sketch is always the varints of some list of numbers of 32 bits, and merging the pending codes
  into it keeps it so. Merging reads it in step with the sorted pending codes, and the bytes that it writes stay within
  five for each code.
- A sketch's precision stays from 4 to 18; its sizes are 2^p, 2^24 and 4 · 2^p / 5; its registers, when it is dense,
  are 2^p; its pending codes stay below a hundredth of 4 · 2^p / 5, and its sparse list, while it is sparse, below
  4 · 2^p / 5 bytes.
- `new` fails exactly for a precision outside 4 to 18, and `merge` exactly when the two precisions differ.

**Nothing panics, and every call ends.** No index is out of bounds, no shift goes past the width, no addition
overflows, and every loop has a measure that goes down. This holds for the estimates too.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is the estimate close to the true number? | Nothing here. The error of HyperLogLog is a statement about random hashes |
| Does `count` give the bits that the Rust crate gives? | The vector test compares the counts in every case. Linear counting, the raw estimate and the bias from the tables are proved only to be free of panics |
| Does the merge of the pending codes keep each code once, in order? | Tested. It is proved to keep the greatest rank of each register, and to give a well-formed list of varints of numbers of 32 bits, not that no code is kept twice. The sparse estimate counts the codes, so this matters to `count` only |
| Are the pending codes valid codes of hashes? | They are proved to be numbers of 32 bits only. The content gives a code whose rank would not fit a register the rank 0, as `to_registers` and `merge` pass over it. `insert_hash` adds only codes from `encode_hash`, which fit |
| Is a sketch with a `Vec` of pending codes the same as the crate's with a `HashSet`? | Argued in the README, and tested: the sparse list after a merge is the set of codes in both |
| `insert` with a hasher | Proved to add some hash of 64 bits. Which hash a value gets is the hasher's |
| `HyperLogLogPF`, serde, `insert_any` | Nothing: they are not in this port |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. `index`, `rank`
  and `encoded` in the specification are the part to read first.
- **Rattle's standard library**, whose contracts for `Vec`, the shifts and `leading_zeros`, `sort_unstable`,
  `binary_search_by`, `MaybeNan` and the casts say what they do.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
