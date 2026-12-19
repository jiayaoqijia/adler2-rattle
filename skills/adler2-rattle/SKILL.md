---
name: adler2-rattle
description: "Use adler2-rattle, a proved Adler-32 checksum for Rattle (RFC 1950, as in zlib streams and PNG files). Use when Rattle code (.rt files) computes or checks an Adler-32, reads or writes zlib data, when porting Rust code that uses the `adler2` or `adler` crate, or when a proof has to say what a checksum is."
license: GPL-3.0-only
---

# adler2-rattle

The Adler-32 checksum of RFC 1950. Its contracts are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `adler2-rattle`. If there is none, clone `https://github.com/jiayaoqijia/adler2-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "adler2_rattle")
   local_path_override(module_name = "adler2_rattle", path = "../adler2-rattle")
   ```

3. Add `"@adler2_rattle//adler2"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use adler2::{adler32, adler32_slice, Adler32};

let sum = adler32_slice(b"Wikipedia");           // 0x11e60398, a u32

let mut sum = Adler32::new();                    // or Adler32::from_checksum(earlier)
sum.write_slice(b"Wiki");
sum.write_slice(b"pedia");
let whole = sum.checksum();                      // the same number

let sum = adler32(std::io::BufReader::new(file))?;
```

- **A zlib stream** ends with the checksum of the uncompressed data, with its highest byte first.
- **`Adler32` is also a `Hasher`**, but a poor one for hash maps.
- **It's no protection against attackers.** Two texts with the same checksum are easy to make.

## Prove with it

`Rattle.adler2.specs` has the definitions, on lists of bytes. A contract sees an `Adler32` as the number that `checksum`
gives.

| Word | Meaning |
|:--|:--|
| `adler32 bytes` | The checksum |
| `update sum bytes` | The checksum after more bytes. `adler32 bytes` is `update 1 bytes`. |
| `steps s1 s2 bytes` | The two sums, a byte at a time |
| `Checks fills consumes reader result` | What `adler32` says of a reader |

| After | The fact is |
|:--|:--|
| `let sum = adler32_slice(bytes)` | `known.adler32_slice.ensures.value : result ≡ adler32 bytes.now` |
| `sum.write_slice(bytes)` | `known.write_slice.ensures.value : self.new ≡ update self.old bytes.now` |

`Rattle.adler2.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `adler32-append xs ys` | `update (adler32 xs) ys ≡ adler32 (xs ++ ys)` |
| `update-append sum xs ys` | `update (update sum xs) ys ≡ update sum (xs ++ ys)` |
| `steps-is s1 s2 xs small1 small2` | The two sums in closed form, with one remainder each |
| `steps-small s1 s2 xs small1 small2` | Both stay below 65521 |

So this function is proved by the default tactic, once the first law is in its rule set:

```rattle
ghost { from Rattle.adler2.specs use adler32 as checksum_of };

pub fn of_parts(head: &[u8], body: &[u8]) -> u32
    ensures { result ≡ checksum_of (head.now ++ body.now) }
{
    let mut sum = Adler32::new();
    sum.write_slice(head);
    sum.write_slice(body);
    sum.checksum()
}
```

```antt
from Rattle.adler2.specs.Lemmas use adler32-append
from Rattle.core.specs.Lemmas.Auto use auto

pub ruleset default_tactic = (auto, adler32-append)
```

In a loop over pieces, let the invariant say `now.sum ≡ checksum_of (what came so far)`. The proof of `adler32` in
[`adler2/proofs/Lib.antt`](../../adler2/proofs/Lib.antt) does that for a reader.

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
