# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function gives the Adler-32 checksum of RFC 1950.** This holds for every slice of bytes, every number to go on
from and every way to cut the bytes into pieces. The contracts are in [`adler2/src/lib.rt`](adler2/src/lib.rt), and
the checksum is defined in [`adler2/specs/Lib.antt`](adler2/specs/Lib.antt), a byte at a time as in the RFC.

**No sum overflows.** The code adds up to 44,416 bytes before it takes a remainder, and the proof shows that each lane
of 32 bits has room for that.

**They never panic, and always end.** The one exception is `adler32`, which reads from a reader. It panics if the
reader does, and it doesn't end if the reader doesn't.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 44,680 cases give the same checksums. The contracts say nothing of the crate |
| Do two texts with the same checksum have to be equal? | No, and it's easy to make two on purpose. Adler-32 finds accidents, not attacks |
| What does the reader give? | `adler32` says that the checksum is that of the bytes which the reader showed. Whether those are the ones in a file is up to the reader's own contract |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the checksum.** It is nine lines. [`adler2/proofs/Examples.antt`](adler2/proofs/Examples.antt) has
  four known checksums that the proof checker computes from it.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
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
- The last check was of a fresh clone, but with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
