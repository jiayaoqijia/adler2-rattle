# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `adler2`

Copyright (C) Jonas Schievink, under the [0BSD](licenses/adler2/LICENSE-0BSD), [MIT](licenses/adler2/LICENSE-MIT) or
[Apache-2.0](licenses/adler2/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `adler2/src/lib.rt` | The interface of version 2.0.1, in its `src/lib.rs`: the names, the signatures and what each function does |
| `adler2/src/sums.rt` | The idea of its `src/algo.rs`: several sums side by side, and a remainder only once in a while |
| `adler2/proofs/Examples.antt` | Three known checksums of its tests and documentation |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Rattle's own Adler-32

Rattle's repository has [one too](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/third_party/adler2).
Nothing here comes from it.

## The definition

`adler2/specs/Lib.antt` follows sections 2.2 and 9 of [RFC 1950](https://www.rfc-editor.org/rfc/rfc1950), by P. Deutsch
and J-L. Gailly. It copies no text or code from there.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
