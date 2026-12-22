<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">base62-rattle</h1>

<p align="center">
  <strong>Base 62 of 128-bit numbers, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/fbernier/base62"><code>base62</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/round%20trip-proved-brightgreen" alt="round trip: proved" />
  <img src="https://img.shields.io/badge/unsafe-1%20call%2C%20proved-brightgreen" alt="unsafe: 1 call, proved" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20base62%202.3.0-394%2C647%20cases-blue" alt="tested against base62 2.3.0: 394,647 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/fbernier/base62"><img src="https://img.shields.io/badge/port%20of-base62-dea584?logo=rust&amp;logoColor=white" alt="port of: base62" /></a>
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

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** every function gives exactly what a short definition says, errors included, and every number below 2^128
> reads back from its text. **Only tested, not proved:** the messages of the errors (`Display`), and that the port gives the same results as the
> Rust crate, in 394,647 cases. **Neither proved nor tested:** that the time of a call doesn't depend on the data.
> **Limits:** it is 1.9 to 9.5 times slower than the Rust crate, most of all for 128-bit numbers. **Missing:** `Buffer`,
> `encode_fmt`, `encode_io` and their alternatives, and the generic `T: Into<u128>` and `T: AsRef<[u8]>` arguments: here
> numbers are `u128` and texts `&[u8]`. The [whole list](#what-is-missing) is below.

`base62` writes a number up to 128 bits in base 62, with the digits 0 to 9, A to Z and a to z, or with a to z before
A to Z in the alternative alphabet, as link shorteners and short ids do. It reads such a text back, and says why one
doesn't decode: it is empty, it has a byte that isn't a digit, at which place, or its number doesn't fit 128 bits.
This port has the same functions. It is proved that each gives exactly the text, the number or the error that a short
definition says, for every input, and that decoding what was encoded gives the number back.

```rust
assert!(base62::encode(1337) == "LZ");
assert!(base62::encode_alternative(1337) == "lz");
assert!(base62::decode(b"rustlang")? == 189876682536016);

let mut buf = [0u8; 22];
let len = base62::encode_bytes(u128::MAX, &mut buf)?; // 22, the most a number has

assert!(base62::decode(b"0000ab#c") == Err(base62::DecodeError::InvalidBase62Byte(b'#', 6)));
assert!(base62::decode(b"7n42DGM5Tflk9n8mt7Fhc8") == Err(base62::DecodeError::ArithmeticOverflow)); // 2 ^ 128
```

| Claim | Basis |
|:--|:--|
| `encode`, `encode_buf`, `encode_bytes` and their alternatives give exactly the text of the definition, and it is ASCII | **Proved**, for every number |
| `encode_bytes` refuses a buffer too short, and leaves the rest of the buffer as it was | **Proved** |
| `decode` and `decode_alternative` give exactly the number of the definition, or its error, with the byte and its place | **Proved**, for every text |
| `digit_count` gives the number of digits, from 1 to 22 | **Proved** |
| Nothing panics, every call ends, and no memory is read or written that shouldn't be | **Proved** |
| Decoding what was encoded gives the number back, in either alphabet | **Proved** |
| The messages of the errors are the crate's | **Tested** |
| It gives the same results as the Rust crate, in 394,647 cases | **Tested** |
| The time of a call | Neither proved nor tested |
| It is 1.9 to 9.5 times slower than the Rust crate | **Measured**, on one machine |

## Features

- **Every number up to `u128::MAX`**, in at most 22 digits, and `0` as `"0"`.
- **Two alphabets**: `0-9A-Za-z`, and the alternative `0-9a-zA-Z`.
- **Exact errors**, in the crate's order: `EmptyInput`, `ArithmeticOverflow` for more than 22 digits after the zeros
  in front, `InvalidBase62Byte` with the byte and its place, and `ArithmeticOverflow` for a number past 128 bits.
- **The round trip is proved**, so a proof of yours that writes a number and reads it back needs no reasoning about
  digits: the [example](example) has one.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Rust](https://rustup.rs) and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so build its compiler from source first. That takes four to six hours, needs 32 GiB of memory, and has to be
done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

All of it, from Rattle to the benchmarks. Clone Rattle, build it, get this repository beside it, check every proof,
and run the tests:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/base62-rattle.git
cd base62-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt

# Compare the speed with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about 10 minutes here. This library's
own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "base62_rattle")
local_path_override(module_name = "base62_rattle", path = "../base62-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@base62_rattle//base62",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the core of the
definition that the contracts rest on, from [`base62/specs/Lib.antt`](base62/specs/Lib.antt). Texts are lists of
bytes:

```
count n  = the number of digits of n: 1 for 0, at most 22 below 2 ^ 128
encode n = the characters of the digits n / 62 ^ (count n - 1 - i) % 62, for i from 0 to count n - 1

decode t = EmptyInput for an empty text; otherwise, with z the zeros in front and L the digits after them:
           Ok 0 if L is 0; ArithmeticOverflow if L > 22; InvalidBase62Byte for the first of the first ten digits
           that isn't one; ArithmeticOverflow if L is 22 and the first ten already make more than u128::MAX / 62 ^ 12;
           InvalidBase62Byte for the first of the others that isn't a digit; ArithmeticOverflow if the number of the
           L digits is past u128::MAX; and else Ok of that number
```

The full text, in AnTT, is 59 lines. The round trip and the facts that the proofs share, in
[`base62/specs/RoundTrip.antt`](base62/specs/RoundTrip.antt), add 330.

```mermaid
flowchart LR
    src["<b>base62/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>base62/specs</b><br/>what a text stands for"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>base62/proofs</b><br/>answers to the goals"] --> antt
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
| `digit_count` | `count` of the number, between 1 and 22 |
| `encode`, `encode_alternative` | `encode` of the number, in the alphabet |
| `encode_buf`, `encode_alternative_buf` | The string as it was, then `encode` of the number |
| `encode_bytes`, `encode_alternative_bytes` | `BufferTooSmall` with the buffer unchanged when it is shorter than `count`; else `Ok (count n)`, with `encode` of the number at its start and the rest as it was |
| `decode`, `decode_alternative` | `decode` of the text, in the alphabet |

Nothing panics, and every call ends. The text that `encode` writes is proved to be ASCII, which is what lets it be a
`String` without a check. [`base62/specs/RoundTrip.antt`](base62/specs/RoundTrip.antt) has the laws for callers:

| Lemma | Says |
|:--|:--|
| `decode-encode` | `decode alt (encode alt n) ≡ Ok n` for every number below 2 ^ 128 and both alphabets |
| `count-props` | A number below 2 ^ 128 has `count n` digits: from 1 to 22, below `62 ^ count n`, and at least `62 ^ (count n - 1)` unless it is one digit |
| `horner-prefix` | The first `m` digits of a number of `k` digits make the number divided by `62 ^ (k - m)` |
| `value-symbol` | Each digit's character reads back as that digit |

[`example`](example) has a function, `same_id`, whose contract says that the short name of every 64-bit id reads back
as that id. Its proof cites `decode-encode`, and then reads the `match` on the result.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`base62/src`](base62/src), and the definition above. The round
  trip is a check on the definition, and the 394,647 cases check it against the crate.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The time that a call takes depends on the data. A program can still end because it has no stack or heap left.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts | Definition, and laws for callers with their proofs | Proofs of the code |
|--:|--:|--:|--:|
| 235 | 41 | 389 | 416 |

Most of it went to the order of the errors. The crate checks the length, then the first ten digits, then whether a
number of 22 digits is already too large, then the other digits, and last whether the sum overflows, so the definition
says the same and the code keeps that order. The answers carry the number read so far through the two loops, and show
which check a text fails first. The round trip came from one lemma about the leading digits of a number.

## Design

**Writing.** `digit_count` compares the number with the powers of 62 until one is larger, and stops at 22. `write`
then fills the digits from the last, with `% 62` and `/ 62`, in 64 bits once the rest fits in them, since a division
of 128 bits is a call to a slow routine. The crate writes two digits at a time from a table of 3,844, divides 128 bits
by a multiply, and does it through raw pointers.

**Reading.** `decode` counts the zeros in front, refuses more than 22 digits, reads the first ten into a `u64`, makes
the overflow check of a number of 22 digits, and reads the others into a `u128`. Before each of those it compares the
number so far with `(u128::MAX - d) / 62`, which `room` gives from two constants with no division. Each character goes
through a test of ranges, where the crate reads a table of 256.

```mermaid
flowchart LR
    t["a text"] --> z["<b>zeros</b><br/>in front"]
    z -- "EmptyInput, more than 22" --> err["an error"]
    z --> a["<b>ten digits</b><br/>into a u64"]
    a -- "InvalidBase62Byte, a head too large" --> err
    a --> b["<b>the others</b><br/>into a u128"]
    b -- "InvalidBase62Byte, ArithmeticOverflow" --> err
    b --> ok["the number"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class z,a,b step
    class ok done
    class err bad
```

## API

| Part | Available |
|:--|:--|
| Writing | `encode`, `encode_alternative`, `encode_buf`, `encode_alternative_buf`, `encode_bytes`, `encode_alternative_bytes`, of a `u128` |
| Reading | `decode`, `decode_alternative`, of a `&[u8]` |
| Counting | `digit_count`, which is private in the crate |
| `DecodeError` | `ArithmeticOverflow`, `EmptyInput`, `InvalidBase62Byte(u8, usize)`, with `Display` as in the crate |
| `EncodeError` | `BufferTooSmall`, with `Display` |

### What is missing

- `Buffer` with `format` and `format_alternative`.
- `encode_fmt`, `encode_fmt_alt`, `encode_io` and `encode_alternative_io`.
- The generic arguments: the crate takes any `T: Into<u128>` and any `T: AsRef<[u8]>`. Here a number is a `u128`, and
  a smaller one is passed with `as u128`; a text is a `&[u8]`, and a `String` is passed with `.as_bytes()`.

## Use it with an AI model

[`skills/base62-rattle`](skills/base62-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/base62-rattle
/plugin install base62-rattle@base62-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/base62-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Give each row of a table a short id in base 62, read ids from the query string, refuse those that aren't base 62,
> and prove that the id of every row reads back as that row.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`base62/src`](base62/src) | The code, with its contracts |
| [`base62/specs`](base62/specs) | The definition of the text, and the laws for callers with their proofs |
| [`base62/proofs`](base62/proofs) | The proofs of the code |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 394,647 cases, and compares each with what the Rust crate 2.3.0 gave. The numbers are 0 to
1,999, each power of 62 with its neighbours, `u32::MAX`, `u64::MAX` and `u128::MAX` with theirs, and 20,000 random
numbers of every width; for each, all six writing functions, and `encode_bytes` and its twin into buffers of the right
length, one byte short, longer, and of a random length up to 22. The texts are the empty one, every byte alone and after
`0` and `001`, the texts of every fourth of those numbers in both alphabets, with up to three zeros in front, 20,000
random texts of up to 30 digits, some with zeros in front and some with other bytes put in, and 5,000 texts of 22 digits
near that of `u128::MAX`; for each, `decode`, `decode_alternative`, and the message of the error. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Twenty planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `symbol` writes A to Z for the letters of the alternative alphabet
- `symbol` shifts the last 26 letters by one
- `value` refuses `Z`
- `value` gives 61 for a byte that isn't a digit
- `digit_count` starts at 63, and multiplies by 61
- `split` takes the digit modulo 61 in 64 bits, and takes the 64-bit path for 2 ^ 64
- `write` stops before the first digit
- `encode_with` copies one byte too few
- `encode_bytes_with` wants one byte more than the text
- `encode`, `encode_buf` and `encode_bytes` use the alternative alphabet, and `encode_alternative` and
  `encode_alternative_bytes` the standard one
- `decode_with` reads nine digits into the first word, not ten
- `decode_with` lets the last digit overflow, by one more of room
- `room` gives the larger bound to the digit 8
- `decode` uses the alternative alphabet

Each time the build stopped with a goal that was open or false for some value, and made no executable. Six more were
refused only because a proof no longer fit the code, so they aren't counted: `digit_count` stopping at 21, decoding
allowing 23 digits, refusing the largest first ten digits, a `HEAD_MAX` one too large, an index without the zeros in
front, and keeping one zero of a text of zeros. A harmless twin, testing the two ends of a range in the other order,
was accepted, as it should be.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `base62` 2.3.0, compiled by rustc 1.97 with LTO. Rattle always assumes a
processor with AVX2, and the last column lets rustc assume it too. Each figure is the best of three runs, each the best
of nine, of 200 rounds over 1,000 numbers of that width.

| Call | Numbers | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `encode` | `u32` | 43.9 ns | 22.9 ns | 22.2 ns |
| `encode_bytes` | `u32` | 22.5 ns | 8.7 ns | 8.6 ns |
| `decode` | `u32` | 31.6 ns | 9.0 ns | 8.8 ns |
| `encode` | `u64` | 64.5 ns | 27.5 ns | 27.8 ns |
| `encode_bytes` | `u64` | 37.3 ns | 10.8 ns | 10.9 ns |
| `decode` | `u64` | 87.5 ns | 13.3 ns | 13.4 ns |
| `encode` | `u128` | 167 ns | 34.7 ns | 34.9 ns |
| `encode_bytes` | `u128` | 132 ns | 19.8 ns | 19.9 ns |
| `decode` | `u128` | 205 ns | 21.6 ns | 22.1 ns |

Where this port is slower: everywhere. It is 1.9 to 9.5 times slower than Rust, and 2.0 to 9.3 times slower than
Rust with AVX2, and the gap grows with the number: the worst is `decode` of 128-bit numbers, at 9.5 times. The crate
reads each character from a table, and writes and reads two digits at a time; here each character goes through a test
of ranges, and the digits past the tenth are read one at a time in 128 bits, with a multiply and a check of the room
for each. Writing a number past 64 bits divides 128 bits by 62 for each digit until the rest fits 64 bits, where the
crate divides by a multiply. The machine was shared with other work while it ran.

## FAQ

**Why are there two errors for overflow?** The crate refuses more than 22 digits before it reads any, and a number of
22 digits as soon as its first ten are too large, before it reads the rest. A text of 22 digits with a byte that isn't
a digit after the tenth can so give `ArithmeticOverflow` or `InvalidBase62Byte`, depending on its first ten digits.
The definition has the same order, and the contract says it.

**Why does `decode("000")` give 0, and `decode("")` an error?** The zeros in front are dropped first, and a text of
zeros only is 0. An empty text has no digit at all.

**Is it constant time?** No. The code branches on each character, and the number of digits depends on the number.
Don't use it for secrets where the time can be measured.

**Which of the crate's advisories does this rule out?** RustSec lists none for `base62`.

## Security

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/base62-rattle/security/advisories/new)
and not in a public issue. [SECURITY.md](SECURITY.md) says more.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says how to build, test and propose a change.

## License and credits

GPL-3.0-only, see [LICENSE](LICENSE). The interface and the algorithm are those of the Rust crate
[`base62`](https://github.com/fbernier/base62) by François Bernier and Chai T. Rex, under MIT, whose notice is in
[`licenses/base62`](licenses/base62). [THIRD_PARTY.md](THIRD_PARTY.md) has the details.
