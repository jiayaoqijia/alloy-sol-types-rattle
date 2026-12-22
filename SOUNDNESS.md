# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Values and strictly accepted inputs match one to one**, where
[`alloy_sol_types/specs/Encoding.antt`](alloy_sol_types/specs/Encoding.antt) defines the encodings, and
[`Items.antt`](alloy_sol_types/specs/Items.antt) what it means to read one:

- `abi_encode` gives the encoding of the value, as a tuple of one. Writing never fails.
- If `abi_decode_strict` accepts, the result fits its type and the input is its encoding. No other value of the type
  has that encoding.
- If `abi_decode_strict` refuses, the input is the encoding of no value of the type.
- `abi_encode_params` and `abi_decode_params_strict` say the same of a value as a function's parameters: a tuple's
  items without an offset in front.
- `SolCall::selector` and `SolError::selector` are the first four bytes of `keccak256` of `SIGNATURE`, as
  [`tiny_keccak`](tiny_keccak), copied from tiny-keccak-rattle, defines it after FIPS 202. The calls' and errors' data is the selector, then the parameters, and
  is read with the same three promises.
- A signed number is written as its word modulo 2^256, and read back only from such a word with the bits of its type.
- `SolReturns` writes and reads return values as `abi_encode_params` and `abi_decode_params_strict` do.
- `encode_body` and `decode_body` say the same of the data of one value, at the front of the input, and `item` of one
  item of a tuple or an array, with the offset that its place must hold.

This holds for each type with an `impl` in [`value.rt`](alloy_sol_types/src/value.rt) and
[`tuples.rt`](alloy_sol_types/src/tuples.rt), and for arrays and tuples of any
types that keep the contracts of the trait. The contracts are on the trait.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved, or not here

| Question | What there is instead |
|:--|:--|
| Does the lenient decoder of the crate, or `abi_decode_validate`, behave as it should? | Neither is here |
| Is the signature of a call the right one, with the right Solidity types? | Nothing is claimed. It is written by hand, and the selector is the hash of whatever it says. A signature whose types don't match `Params` gives data that no contract reads |
| Which error does a refused input get, and how is it shown? | Nothing is claimed. The kinds are fewer than the crate's, and the tests compare only whether an input is refused |
| Where is the input after an error? | Nothing is claimed |
| How much memory does decoding take? | Nothing is claimed. An array checks that the input has room for the places of its items before it reads them |
| How long does decoding take? | Nothing is claimed |
| Does anything of the input stay in memory? | Yes, it may. Nothing is overwritten when a value goes away |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 73,505 cases give the same results with the crate's strict decoder, with calls that its `sol!` declares. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** If `Encoding.antt` had a rule of the encoding wrong, the code would follow the wrong rule, and the
  proofs would hold. Against that, the vector test compares the code with the Rust crate.
- **What `fits` says.** For a `u16`, it is a number below 2¹⁶; for a `String`, UTF-8 with fewer than 2⁶⁴ bytes; for an
  array, that each item fits and that there are fewer than 2⁶⁴. A caller has to show it to use the contract of a
  refusal.
- **What `head_size` promises.** A type with a place of 2⁶³ bytes or more has no `head_size`, and an array of it reads
  only the empty array. No type here has such a place.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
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
