# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

> [!IMPORTANT]
> **Only tested, not proved:** the messages of the errors (`Display`), and that the port gives the same results as
> the Rust crate (394,647 cases). The contracts speak of the definition, not of the crate. **Neither proved nor
> tested:** anything about time.

## What is proved

**Encoding gives exactly the text**, for every number below 2 ^ 128 and both alphabets: its `count n` digits in base 62,
the most significant first, with no zeros in front, and `0` for 0, each written with the alphabet's character. The
contracts are in [`base62/src/lib.rt`](base62/src/lib.rt), and the text is defined in
[`base62/specs/Lib.antt`](base62/specs/Lib.antt). The text is proved to be ASCII. `encode_buf` appends it to the string;
`encode_bytes` writes it at the start of the buffer and leaves the rest as it was, or refuses a buffer shorter than
the text with `BufferTooSmall` and leaves it all as it was. `digit_count` gives `count n`, from 1 to 22.

**Decoding gives exactly the number, or exactly the crate's error**, for every text. The definition says which texts
are refused, in the crate's order: an empty text (`EmptyInput`); after the zeros in front, more than 22 digits
(`ArithmeticOverflow`); the first byte of the first ten that isn't a digit (`InvalidBase62Byte`, with the byte and its
place in the whole text); a number of 22 digits whose first ten make more than `u128::MAX / 62 ^ 12`
(`ArithmeticOverflow`); the first byte of the others that isn't a digit (`InvalidBase62Byte`); and a number past
`u128::MAX` (`ArithmeticOverflow`). Every other text gives its number, and a text of zeros only gives 0.

**Decoding undoes encoding**, in [`base62/specs/RoundTrip.antt`](base62/specs/RoundTrip.antt): `decode-encode` says that
`decode alt (encode alt n) ≡ Ok n` for every `n` below 2 ^ 128, in both alphabets. Its steps are laws of their own:
`count-props` (a number has `count n` digits, and no fewer), `horner-prefix` (the first `m` of the `k` digits make the
number divided by `62 ^ (k - m)`) and `value-symbol` (a digit's character reads back as the digit).

**They never panic, and always end.** Every index, every subtraction, every product and every cast is proved to be in
range.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- One function has an `unsafe` block, which turns the bytes of the digits into a `String`. The build asks for a proof
  that they are valid UTF-8, and has it: every character of a digit is ASCII. No crate calls foreign code, sets
  `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does it behave as the Rust crate does? | 394,647 cases give the same results. The contracts say nothing of the crate |
| Is an error's message right? | The tests compare the message of every error of `decode` with the crate's. No contract |
| Does the time depend on the data? | Yes: the code branches on each character, and the number of digits varies. Don't use it where that matters |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the text.** It is 59 lines, and the round trip is proved about it.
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
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
