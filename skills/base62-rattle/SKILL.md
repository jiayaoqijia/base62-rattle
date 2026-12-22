---
name: base62-rattle
description: "Use base62-rattle, proved base 62 for Rattle, with the interface of the Rust crate `base62`: encode, encode_buf, encode_bytes and decode of a u128, in the standard alphabet 0-9A-Za-z and the alternative 0-9a-zA-Z, with the crate's errors. Use when Rattle code (.rt files) writes or reads base 62, such as short ids or links, when porting Rust code that uses the `base62` crate, or when a proof has to say what such a text stands for, which texts are refused, or that an id reads back."
license: GPL-3.0-only
---

# base62-rattle

Base 62 of numbers up to 128 bits, as the Rust crate `base62` 2.3.0 writes and reads it. Its contracts are proved, and
so is the round trip, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `base62-rattle`. If there is none, clone `https://github.com/jiayaoqijia/base62-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "base62_rattle")
   local_path_override(module_name = "base62_rattle", path = "../base62-rattle")
   ```

3. Add `"@base62_rattle//base62"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
let name = base62::encode(id as u128);           // a String, "LZ" for 1337
let back = base62::decode(name.as_bytes());     // Ok(u128), or Err(DecodeError)
let mut buf = [0u8; 22];                         // 22 bytes hold every number
let len = base62::encode_bytes(n, &mut buf);    // Ok(digits), or Err(EncodeError::BufferTooSmall)
```

- **Numbers are `u128`, texts are `&[u8]`.** The crate takes any `T: Into<u128>` and `T: AsRef<[u8]>`; here write
  `x as u128` and `s.as_bytes()`.
- **`DecodeError`** is `EmptyInput`, `ArithmeticOverflow`, or `InvalidBase62Byte(byte, index)`, where the index counts
  the zeros in front too.
- Each function has an `_alternative` twin, with a to z before A to Z.
- There is no `Buffer`, no `encode_fmt` and no `encode_io`.

## Prove with it

`Rattle.base62.specs` has the definitions, on lists of bytes. `alt` is `false` for the standard alphabet and `true`
for the alternative one.

| Word | Meaning |
|:--|:--|
| `encode alt n` | The text of `n` |
| `count n` | Its length: the number of digits, 1 for 0, at most 22 below `2 ^ 128` |
| `encode_bytes n room` | What `encode_bytes` returns for a buffer of `room` bytes |
| `decode alt t` | `Ok` of the number of the text `t`, or `Err` of the crate's error |
| `zeros t`, `number alt t s n`, `first_bad alt t s n` | The zeros in front, the number of `n` digits from `s`, the first of them that isn't a digit |

`base62::encode(n)` gives `result ≡ specs.encode false n`, `base62::decode(t)` gives
`result ≡ specs.decode false t.now`, and `encode_bytes` also says `take k buf.new ≡ specs.encode false n` and
`drop k buf.new ≡ drop k buf.old` for `Ok k`, and `buf.new ≡ buf.old` for an error.

`Rattle.base62.specs.RoundTrip` has the laws for callers:

- `decode-encode alt n lt`: with `lt : n < 2 ^ 128`, `decode alt (encode alt n) ≡ Ok n`. The example's proof shows how
  to use it with the facts of the two calls: rewrite with `as_bytes`'s `same` and with `encode`'s ensures, then
  `decode-encode`.
- `count-props n lt`: `1 ≤ count n ≤ 22`, `n < 62 ^ count n`, and `count n ≡ 1` or `62 ^ (count n - 1) ≤ n`.

## Don't

- Don't take the time of a call as independent of the data. It isn't proved, and the code branches on the characters.
- Don't take the messages of the errors from the contracts: they are tested against the crate, not proved.
