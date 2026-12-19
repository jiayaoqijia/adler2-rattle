<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">adler2-rattle</h1>

<p align="center">
  <strong>The Adler-32 checksum, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/oyvindln/adler2"><code>adler2</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20adler2%202.0.1-44%2C680%20cases-blue" alt="tested against adler2 2.0.1: 44,680 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/oyvindln/adler2"><img src="https://img.shields.io/badge/port%20of-adler2-dea584?logo=rust&amp;logoColor=white" alt="port of: adler2" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

Adler-32 is the checksum at the end of each zlib stream, and so of the compressed data in every PNG file.
[RFC 1950](https://www.rfc-editor.org/rfc/rfc1950) defines it with two sums and two remainders for each byte. Fast code
adds several bytes at once and leaves out nearly all remainders, and it is right only if no sum overflows in between.
Here that is proved.

```rust
use adler2::{adler32_slice, Adler32};

assert!(adler32_slice(b"Wikipedia") == 0x11e6_0398);

let mut sum = Adler32::new();
sum.write_slice(b"Wiki");
sum.write_slice(b"pedia");
assert!(sum.checksum() == 0x11e6_0398);
```

| Claim | Basis |
|:--|:--|
| Each function gives the checksum of RFC 1950, and nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| It gives the same checksums as the Rust crate, in 44,680 cases | **Tested** |
| It is 1.5 to 2.4 times as fast as the Rust crate on 1 KiB and more, with AVX2 in both | **Measured**, on one machine |

Adler-32 finds accidents, not attacks: anyone can make two texts with the same checksum.

**Related work.** Rattle's own repository already has a proved Adler-32 of a slice, for its [zlib
example](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/zlib). It is
[derived from the same crate](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/third_party/adler2),
and has a second version in AVX-512 machine code. If that one function is all you need, take it from there. This
repository was written without it, and has the crate's whole interface: checksums in pieces, from a reader and as a
`Hasher`.

## Features

- **Proved from the RFC's definition**, for slices of every length, for pieces and for readers.
- **No `unsafe`**: the code uses Rattle's portable SIMD types.
- **The interface of the Rust crate**, without [two details](#what-is-missing).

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

# This repository, beside it
git clone https://github.com/jiayaoqijia/adler2-rattle.git
cd adler2-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/adler2.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/adler2.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take half a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "adler2_rattle")
local_path_override(module_name = "adler2_rattle", path = "../adler2-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@adler2_rattle//adler2",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the whole definition
that the contracts rest on, from [`adler2/specs/Lib.antt`](adler2/specs/Lib.antt). It takes a byte at a time, as the
sample code of the RFC does:

```
steps s1 s2 [] = (s1, s2)
steps s1 s2 (byte ∷ rest) = steps ((s1 + byte) % 65521) ((s2 + (s1 + byte) % 65521) % 65521) rest

packed sums = sums.1 * 65536 + sums.0

update sum bytes = packed (steps (sum % 65536 % 65521) (sum / 65536 % 65521) bytes)

adler32 bytes = update 1 bytes
```

```mermaid
flowchart LR
    src["<b>adler2/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>adler2/specs</b><br/>the checksum of RFC 1950"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>adler2/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `adler32_slice` | The result is `adler32` of the bytes |
| `Adler32::new`, `default` | The checksum is 1, that of no bytes |
| `Adler32::from_checksum`, `checksum` | They give back the number, whatever it is |
| `Adler32::write_slice` | The checksum becomes `update` of the old one and the bytes |
| `Hasher for Adler32` | `finish` gives the checksum of all bytes that were written, however they were cut |
| `adler32` | If it gives a checksum, it's that of the bytes which the reader showed until it showed none. An error is the reader's own |

[`adler2/specs/Lemmas.antt`](adler2/specs/Lemmas.antt) has laws for callers, such as that a checksum taken in pieces is
the checksum of the whole. [`example`](example) uses it for a message in two parts.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`adler2/src/lib.rt`](adler2/src/lib.rt), and the definition above.
  The proof checker also computes [four known checksums](adler2/proofs/Examples.antt) from it.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

### What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 129 | 67 | 512 |

That is four lines of proof for each line of code. Most of them are about the eight lanes: what they hold after each
group of bytes, and that they don't overflow. A reader can skip them, since the build checks them.

## Design

Of the two sums, `s1` adds the bytes, and `s2` adds up every value that `s1` takes. So in `s2`, each byte counts as
often as there are bytes from it to the end. The code keeps both for eight lanes, and works them out at the end of a
chunk:

```mermaid
flowchart LR
    bytes["44,416 bytes<br/>in groups of 8"] --> ones["<b>ones</b>, 8 lanes<br/>ones += group"]
    ones --> twos["<b>twos</b>, 8 lanes<br/>twos += ones"]
    ones --> first["s1 += sum of ones"]
    twos --> second["s2 += 44,416 · old s1<br/>+ 8 · sum of twos<br/>− sum of lane number · ones"]
    ones --> second
    first --> rem["both % 65521"]
    second --> rem
    rem -- "next chunk" --> bytes
    classDef simd fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class ones,twos simd
    class rem done
```

A lane of `twos` grows fastest. After `n` groups of the byte 255 it holds 255 · n · (n + 1) / 2, which fits into 32 bits
up to 5,803 groups. A chunk is 5,552 groups, so there is room. The Rust crate does the same with four lanes.

## API

| Part | Available |
|:--|:--|
| Functions | `adler32_slice`, `adler32` for a reader |
| `Adler32` | `new`, `from_checksum`, `write_slice`, `checksum`, `Default`, `Clone`, `Copy`, `Debug`, `Hasher` |

### What is missing

- `from_checksum` isn't a `const fn`, and there is no `no_std` build.
- `adler32` takes its reader by value, as in the Rust crate, and here its type has to be `Drop`. A `&mut` to a reader is.

## Use it with an AI model

[`skills/adler2-rattle`](skills/adler2-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/adler2-rattle
/plugin install adler2-rattle@adler2-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/adler2-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Check the Adler-32 at the end of this zlib stream, and prove that a wrong one is refused.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`adler2/src`](adler2/src) | The code, with its contracts |
| [`adler2/specs`](adler2/specs) | The definition of the checksum, and laws for callers |
| [`adler2/proofs`](adler2/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 44,680 checksums, and compares each with that of the Rust crate 2.0.1. A quarter each are for
slices, for pieces that go on from any 32-bit number, for a reader with a buffer of random size, and for the `Hasher`.
The lengths are all up to 520, those around one, two and three chunks of either library, 1 MiB, 3,000,001 and 1,500
random ones. The bytes are random, all 0, all 255, all high or counting up. The [quickstart](#quickstart) has the
commands.

<details>
<summary><b>Ten planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a chunk is so long that a lane overflows
- the second remainder is by 65536
- the second sum is added before the first
- a lane counts once too often
- bytes are read as signed numbers
- the sum from before the chunk counts too rarely
- the halves of the checksum are swapped
- the sum starts at 0
- some of the last bytes are left out
- the last byte that a reader shows isn't marked as read, so it would count twice

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

One call of `adler32_slice`, and the lower the better. `Rust` is `adler2` 2.0.1, compiled by rustc 1.97 with LTO. A
Rattle program always needs a processor with AVX2, and Rust's default is any x86-64, so there is a column for each.

| Length | This crate | Rust, with AVX2 | Rust, as it comes |
|:--|--:|--:|--:|
| 8 bytes | 17.5 ns | **16.6 ns** | 16.7 ns |
| 64 bytes | **22.9 ns** | 26.4 ns | 36.4 ns |
| 1 KiB | **91 ns** | 202 ns | 375 ns |
| 16 KiB | **1.19 µs** | 2.87 µs | 5.70 µs |
| 1 MiB | **82 µs** | 126 µs | 201 µs |

These are the best of seven runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
For 1 MiB it's 12.7 GB/s here, and 8.3 in Rust with AVX2. Rattle's own function gives 16.5 on the same machine without
its AVX-512 version, and is about 1.3 times as fast as this one from 1 KiB on. `bazel run //bench` and
`cargo run --release` in `bench/rust` time the same source. For AVX2 in Rust, set `RUSTFLAGS="-C target-feature=+avx2"`.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `adler2` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //adler2:adler2.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/adler2-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

adler2-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`adler2`](https://github.com/oyvindln/adler2), copyright (C) Jonas Schievink, which is under the
0BSD, MIT or Apache-2.0 license, as you choose. Its authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md)
says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
