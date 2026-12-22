# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `base62`

Copyright (c) 2015 François Bernier, and the authors of [fbernier/base62](https://github.com/fbernier/base62), among
them Chai T. Rex, under the [MIT](licenses/base62/LICENSE) license.

| Files | Follow |
|:--|:--|
| `base62/src/lib.rt` | The interface of version 2.3.0: `encode`, `encode_alternative`, `encode_buf`, `encode_alternative_buf`, `encode_bytes`, `encode_alternative_bytes`, `decode`, `decode_alternative` and `digit_count`, `DecodeError` and `EncodeError` with their messages, the two alphabets, the order in which texts are checked, and the bound `u128::MAX / 62 ^ 12` on the first ten digits of a number of 22 |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Proofs and files from other ports

The shape of `tests/vector_test`, `bench`, `example` and the documents, the planted bugs, the proof that a text of
ASCII is UTF-8, and the lemmas about lists made by `gen`, about the first byte that isn't a digit and about the digits
of a number (`horner-below`, `horner-ext`) are adapted from
[data-encoding-rattle](https://github.com/jiayaoqijia/data-encoding-rattle), which took them from
[bech32-rattle](https://github.com/jiayaoqijia/bech32-rattle), [base32-rattle](https://github.com/jiayaoqijia/base32-rattle)
and [hex-rattle](https://github.com/jiayaoqijia/hex-rattle). Writing the digits of a number from the last follows
[itoa-rattle](https://github.com/jiayaoqijia/itoa-rattle). They are under the same license and have the same authors.

## The definition

`base62/specs/Lib.antt` follows the crate for the alphabets, the zeros in front and the order of the errors. It copies
no text from it.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
