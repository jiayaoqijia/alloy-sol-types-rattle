<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">alloy-sol-types-rattle</h1>

<p align="center">
  <strong>The ABI encoding of Solidity, where strict decoding accepts exactly what the encoder writes, and the proofs say so</strong>
  <br />
  With the interface of the Rust crate <a href="https://github.com/alloy-rs/core/tree/main/crates/sol-types"><code>alloy-sol-types</code></a>, in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20alloy--sol--types%201.8.1-73%2C505%20cases-blue" alt="tested against alloy-sol-types 1.8.1: 73,505 cases" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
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
> - **Proved:** writing and strict reading of `bool`, `uint16` to `uint256`, `int8` to `int256`, `address`, `bytes32`,
>   `bytes`, `string`, `T[]` and tuples of one to eight, as values, as parameters, and as calls, errors and return
>   values. Values and accepted inputs match one to one, and a selector is the start of the Keccak-256 hash of its
>   signature.
> - **Only strict decoding is here.** The crate's default `abi_decode` is lenient, and reads inputs that its encoder
>   never writes, such as a `bool` of 2. This library has no lenient decoder and no `abi_decode_validate`.
> - **Tested and not proved:** which `Error` a refused input gets. That it is refused is proved.
> - **Speed:** strict decoding is faster than the crate's in most cases, but encoding tuples takes 4 to 9 times as long.
> - **Missing:** `uint24`, `int24` and the other odd widths, `bytes1` to `bytes31`, fixed arrays `T[N]`,
>   the empty tuple and tuples of more than eight items, events, `abi_encode_packed`, EIP-712 and the `sol!` macro:
>   calls and errors are declared by hand. [The list](#what-is-missing).

Solidity's ABI encoding is how arguments and results go in and out of an Ethereum contract. Every value takes words of
32 bytes. A static value, such as a `uint256`, an `address` or a `bool`, is written in place. A dynamic value, such as
`bytes`, `string` or an array `T[]`, has in its place the offset of its data, and its data follows the places of the
tuple that it is in. That leaves room for more than one input per value: an offset that points elsewhere, data with a
gap before it, padding that isn't zero, bytes after the end. The crate's strict decoder refuses all of these. This
library writes and strictly reads the encoding with the trait `SolValue` of the Rust crate, and proves for every type
that it has that values and accepted inputs match one to one. A call is the same, after four bytes that name the
function: the first four of the Keccak-256 hash of its signature, which is proved with the Keccak of
[tiny-keccak-rattle](https://github.com/jiayaoqijia/tiny-keccak-rattle), copied here.

```rust
use alloy_sol_types::{Address, I256, SolCall, SolReturns, SolValue, U256};

let bytes = (Address([0x11; 20]), U256::from_u64(1_000_000_000_000_000_000)).abi_encode();
assert!(bytes.len() == 64);

let call = (String::from("hello"), vec![1u64, 2, 3]);
let bytes = call.abi_encode();
let back = <(String, Vec<u64>)>::abi_decode_strict(&bytes)?;
assert!(back == call);

// A bool is 0 or 1 in its word.
let mut two = [0u8; 32];
two[31] = 2;
assert!(bool::abi_decode_strict(&two).is_err());

// ERC-20's transfer, declared by hand where the crate's sol! would write it
struct Transfer;
impl SolCall for Transfer {
    type Params = (Address, U256);
    const SIGNATURE: &'static str = "transfer(address,uint256)";
}
impl SolReturns for Transfer {
    type Returns = bool;
}
assert!(Transfer::selector() == [0xa9, 0x05, 0x9c, 0xbb]);
let data = Transfer::abi_encode_call(&(Address([0x11; 20]), U256::from_u64(5)));
let (to, amount) = Transfer::abi_decode_call_strict(&data)?;
let ok = Transfer::abi_decode_returns_strict(&Transfer::abi_encode_returns(&true))?;

// int256 is the number modulo 2^256: -1 is 32 bytes of ones.
assert!(I256::from_i128(-1).abi_encode() == vec![0xff; 32]);
```

| Claim | Basis |
|:--|:--|
| What was written comes back when it is read | **Proved**, for every value of every type here |
| Strict decoding accepts only the encoding of a value, and an accepted input is the encoding of the result | **Proved**, for every input |
| An offset must point exactly where the data of the tuple so far ends, and padding must be zero | **Proved**, as part of the line above |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| A call's data is the first 4 bytes of the Keccak-256 hash of its signature, then its parameters | **Proved**, with the hash's own proof against FIPS 202 |
| It accepts and refuses the same inputs as the crate's strict decoder, and writes the same bytes, in 73,505 cases, with calls that the crate's `sol!` declares | **Tested** |
| It takes between 0.3 and 9 times as long as the Rust crate, depending on what is read or written | **Measured**, on one machine |

**Related work.** Neither Rattle's library nor [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36)
has the ABI encoding. [alloy-rlp-rattle](https://github.com/jiayaoqijia/alloy-rlp-rattle), by the same author, does the
same for RLP, Ethereum's other encoding, and its numbers of 256 bits are used here.

## Features

- **The interface of `alloy-sol-types` 1.8.1** for its main use: `SolValue` with `abi_encode`, and
  `abi_decode_strict`, which is the crate's `abi_decode_with_config(data, AbiDecoderConfig::new().strict(true))`.
- **`bool`, `uint16` to `uint128` as `u16` to `u128`, `uint256` as `U256`, `int8` to `int128` as `i8` to `i128`,
  `int256` as `I256`, `address`, `bytes32` as `B256`, `bytes` as
  `Bytes`, `string` as `String`, `T[]` as `Vec<T>`, and tuples of one to eight values**, of any of these, nested to any
  depth.
- **`abi_encode_params` and `abi_decode_params_strict`**, which write and read a tuple as a function's parameters.
- **`SolCall` and `SolError`** with `SIGNATURE`, `selector()`, and the call's data written and read strictly, and
  **`SolReturns`** for the return values of a call.
- **Static and dynamic types mix freely.** A tuple or an array of dynamic values gets offsets, one of static values
  doesn't, as the specification says.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then this block checks every proof, and runs the example, the tests and the benchmarks:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/alloy-sol-types-rattle.git
cd alloy-sol-types-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt

# The same benchmark here and with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a few minutes.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "alloy_sol_types_rattle")
local_path_override(module_name = "alloy_sol_types_rattle", path = "../alloy-sol-types-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@alloy_sol_types_rattle//alloy_sol_types",
        "@alloy_sol_types_rattle//word",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of the encoding on lists of bytes, [`alloy_sol_types/specs/Encoding.antt`](alloy_sol_types/specs/Encoding.antt),
which follows the [Solidity documentation](https://docs.soliditylang.org/en/latest/abi-spec.html). This is most of it:

```
word n = big_endian 32 n
packed bytes = word (length bytes) ++ (bytes ++ replicate (padding (length bytes)) 0)

head_of dynamic at body = cond dynamic (word at) body
tail_of dynamic body = cond dynamic body []
headlen dynamic body = cond dynamic 32 (length body)

heads dynamic encoding at (item ∷ items) =
    head_of dynamic at (encoding item) ++ heads dynamic encoding (at + length (tail_of dynamic (encoding item))) items
tails dynamic encoding (item ∷ items) = tail_of dynamic (encoding item) ++ tails dynamic encoding items

array dynamic encoding items =
    word (length items) ++ (heads dynamic encoding (places dynamic encoding items) items ++ tails dynamic encoding items)

pair da a db b =
    (head_of da (headlen da a + headlen db b) a ++ head_of db (headlen da a + headlen db b + length (tail_of da a)) b)
    ++ (tail_of da a ++ tail_of db b)

tuple parts = heads_of (places_of parts) parts ++ tails_of parts

single dynamic body = cond dynamic (word 32 ++ body) body
twos (pos n) = n
twos (negsuc n) = 2 ^ 256 - suc n
params tuple dynamic body = cond tuple body (single dynamic body)
```

`padding len` is the count of zeros up to a whole word, and `places` adds up the `headlen` of the items. A `bool` is
`word 0` or `word 1`, a number its `word`, an `address` 12 zeros and its 20 bytes, and `bytes` and `string` are
`packed`. A signed number is the `word` of its `twos`, and an `intN` fits if it has `N` bits. A `tuple` of three or
more items is a list of parts, each whether it is dynamic and its data, with
`heads_of` and `tails_of` as above. `single` is a value alone, as `abi_encode` writes it: a dynamic one as a tuple of
one, with an offset of 32 in front. `params` is a value as a function's parameters: a tuple's items, without the
offset. A call's data is `take 4 (keccak256 signature) ++ params …`, where `keccak256` is the
definition from FIPS 202. [`Items.antt`](alloy_sol_types/specs/Items.antt) says what it means to read a value, and
which values each type has.

```mermaid
flowchart LR
    src["<b>alloy_sol_types/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>alloy_sol_types/specs</b><br/>the encoding as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>alloy_sol_types/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

Each type says what the `encoding` of its data is, which values it `fits`, whether it is `dynamic`, and the `size` of its
place: a `u16` is a number below 2¹⁶, an `address` has 20 bytes, a `String` is UTF-8, and a `bytes`, `string` or array
has fewer than 2⁶⁴ items.

| Function | Promise |
|:--|:--|
| `SolValue::abi_encode` | Its result is `single dynamic (encoding value)` |
| `SolValue::abi_decode_strict` gives a value | The value fits, the input is its encoding, and no other value has that encoding |
| `SolValue::abi_decode_strict` gives an error | The input is the encoding of no value of the type |
| `encode_body`, `decode_body` | The same for the data of one value, at the front of the input |
| `head_size` | The bytes of the place, and for a static type the length of each encoding |
| `SolValue::abi_encode_params` | Its result is `params tuple dynamic (encoding value)` |
| `SolValue::abi_decode_params_strict` | The same three promises as `abi_decode_strict`, over `params` |
| `SolCall::selector`, `SolError::selector` | The first 4 bytes of the Keccak-256 hash of `SIGNATURE` |
| `abi_encode_call`, `abi_encode_error` | The selector, then `params` of the parameters |
| `abi_decode_call_strict`, `abi_decode_error_strict` | The same three promises, over the selector and `params` |
| `abi_encode_call_with`, `abi_decode_call_strict_with` | The same, with a selector given that `selector()` gave, so that it is computed once |
| `SolReturns::abi_encode_returns`, `abi_decode_returns_strict` | The same as for parameters |
| `I256::from_i128`, `I256::to_i128` | The word is the number's `twos`, and back for a number of 128 bits |

So a `bool` of 2, a `uint64` with a bit above its 64, an `address` whose first 12 bytes aren't zero, an offset that
isn't the end of the data so far, a length past the input, padding that isn't zero, a `string` that isn't UTF-8 and a
byte after the value all get an error, since none of them is the encoding of a value. Writing and reading give the value
back, since an error or another value would contradict the contracts. The [example](example/src/main.rt) has that as a
contract of its own, `result ≡ Ok numbers.now`, and for ERC-20's `transfer`, declared by hand, `result ≡ Ok (to,
amount)`.

RustSec has no advisory for `alloy-sol-types`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare the definition with the specification, and read the contracts of the functions that you use.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The Keccak.** A selector is proved to be the start of `keccak256` as
  [`tiny_keccak/specs/Fips.antt`](tiny_keccak/specs/Fips.antt) defines it, after FIPS 202, and its code is proved against that. Compare that definition with the standard, or trust its
  checks against the standard's test vectors.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about which error comes back**, only that one does. They say nothing about time or memory
either, and a program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones, of the library and of the package `word` beside it:

| Package | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `alloy_sol_types` | 1025 | 466 | 1900 |
| `word` | 109 | 30 | 251 |

The tactic proved the scalar types by itself, and the reader of one item of a tuple, `item`, with its three clauses. The
work went into the tuple and the array: splitting an input at the end of its places, showing that the places of
values that fit take as many bytes as `head_size` says, and the invariant of the loop that reads an array, which
says that every way to read the whole input begins with the items read so far. `word` comes from alloy-rlp-rattle with
its proofs; `to_u128` is new.

Tuples of more items took a list of parts, so that one proof of `put_tuple` and `read_tuple` covers every size: the
invariants of its three loops, and the fact that a static tuple's encoding is as long as its places. The rest of each
size, and the calls and errors, the tactic proved by itself or with a few lines. Signed numbers took lemmas on the
parts of an integer and on powers of two, so that the reader refuses every word that isn't one. `tiny_keccak`, copied
from tiny-keccak-rattle, isn't counted.

## Design

```mermaid
flowchart LR
    input["the input"] --> word["<b>take_word</b><br/>32 bytes as a number"]
    word -- "a count or a length" --> body["<b>decode_body</b><br/>by its type"]
    body --> place["<b>item</b><br/>a place, and for a dynamic type its data"]
    place -- "the offset is where the data so far ends" --> body
    body --> zeros["<b>take_zeros</b><br/>padding and the front of an address"]
    body --> value["the same value"]
    place -- "any other offset" --> error["Error"]
    zeros -- "a byte that isn't zero" --> error
    word -- "too short" --> error
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class word,body,place,zeros step
    class value done
    class error bad
```

[`reading.rt`](alloy_sol_types/src/reading.rt) has the readers on which all others rest: `take_word` reads 32 bytes as a
`U256`, `take_bytes` takes a slice, and `take_zeros` takes zeros. Their contracts say that nothing else could have been
in front. [`value.rt`](alloy_sol_types/src/value.rt) has the trait and one `impl` per type. A tuple or an array splits
its input at the end of its places, and reads its items with `item` from two cursors, one over the places and one over
the data, with the offset where the data so far ends. A dynamic item's place must hold exactly that offset. That is
the strict check, and it is what makes the encoding of a value unique. An array first checks that the input has room
for the places of all its items, so a large count can't make it allocate.

Tuples of three to eight items share two functions in [`tuples.rt`](alloy_sol_types/src/tuples.rt), proved once.
`put_tuple` writes a list of parts in three passes: the size of the places, then the places, then the data of the
dynamic items. `read_tuple` reads through the trait `Parts`, which `()` and `(H, T)` have, so `(A, B, C)` is read as
`(A, (B, (C, ())))`. Each size of tuple is then a few lines of code and of proof, made by one script.
[`call.rt`](alloy_sol_types/src/call.rt) has `SolCall` and `SolError`, which put the selector in front of
`abi_encode_params` and check it before `abi_decode_params_strict`.

## API

| Part | Available |
|:--|:--|
| `SolValue` | `abi_encode`, `abi_decode_strict`, `abi_encode_params`, `abi_decode_params_strict`, and `encode_body`, `decode_body`, `is_dynamic`, `is_tuple`, `head_size` for new types, for `bool`, `u16`, `u32`, `u64`, `u128`, `U256`, `i8` to `i128`, `I256`, `Address`, `B256`, `Bytes`, `String`, `Vec<T>`, and tuples of one to eight |
| `SolCall`, `SolError` | `type Params`, `const SIGNATURE`, `selector()`, `abi_encode_call` and `abi_decode_call_strict` with their `_with` forms, or `abi_encode_error` and `abi_decode_error_strict` |
| `SolReturns` | `type Returns`, `abi_encode_returns`, `abi_decode_returns_strict` |
| `I256` | A wrapper of the `U256` that is its word, with `from_i128` and `to_i128` |
| `Parts` | The items of a tuple as `(A, (B, (C, ())))`, for new sizes of tuple |
| `Address`, `B256`, `Bytes` | Wrappers of `[u8; 20]`, `[u8; 32]` and `Vec<u8>`, with the field `0` |
| `U256` | From `word`: `new` from four digits, `from_u64`, `to_u64`, `to_u128`, `to_be_bytes`, `is` |
| `Error` | `Overrun`, `BufferNotEmpty`, `TypeCheckFail`, `ReserMismatch`, and `Display` with the crate's texts |

### What is missing

- The lenient `abi_decode`, `abi_decode_validate`, and the other options of `AbiDecoderConfig`.
- The lenient `abi_decode_params`, `abi_encode_sequence`, `abi_encode_packed` and `abi_packed_encoded_size`.
- `uint8` (the crate maps `u8` to nothing, since `Vec<u8>` is `bytes`), `uint24`, `int24` and the other widths that
  Rust has no type for, the arithmetic of `I256`, `bytes1` to `bytes31`, `function`, fixed arrays `T[N]`, the empty tuple `()` as a
  value, and tuples of more than eight items.
- `SolType`, `sol_data`, `SolEvent`, `SolStruct`, EIP-712 and the `sol!` macro.
- A `no_std` build.

### What differs

- `abi_decode_strict` and `abi_decode_params_strict` are methods of their own here. The crate gets the same with
  `abi_decode_with_config` and `abi_decode_params_with_config`, and a config.
- `SolCall` and `SolError` take and give the tuple of the parameters, as `abi_encode_call(&params)`, where the crate's
  `sol!` makes a struct of each call with a field per parameter, and `abi_encode(&call)`. `selector()` is a function,
  computed when it is called, where the crate's `SELECTOR` is a constant. Compute it once, and pass it to the `_with`
  forms, as the benchmark does.
- The return values are a trait of their own, `SolReturns`, since `()` isn't a value here. A function without them
  doesn't implement it.
- `I256` is a plain wrapper of its word, without the arithmetic of `alloy-primitives`.
- The crate keeps the Solidity types apart, in `SolType`, and lets several Rust types share one. Here each Rust type has
  one Solidity type, and the trait says how it is encoded.
- `Error` has four kinds, where the crate has more, and some refused inputs get another kind than in the crate.
- The crate's decoder stops at a depth of 16 and at 1 GiB of memory. This one has no such limits. It allocates no more
  than the input could hold, but nesting is limited only by the types of the program.
- `Address`, `B256` and `Bytes` are plain wrappers here, without the methods of `alloy-primitives`.

## Use it with an AI model

[`skills/alloy-sol-types-rattle`](skills/alloy-sol-types-rattle/SKILL.md) is a skill for Claude Code and other tools that
read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/alloy-sol-types-rattle
/plugin install alloy-sol-types-rattle@alloy-sol-types-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/alloy-sol-types-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Decode the arguments of `transfer(address,uint256)` strictly, and prove that the bytes were their encoding.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`alloy_sol_types/src`](alloy_sol_types/src) | The code, with its contracts |
| [`alloy_sol_types/specs`](alloy_sol_types/specs) | The encoding as a definition, the words of the contracts, and lemmas |
| [`alloy_sol_types/proofs`](alloy_sol_types/proofs) | The proofs |
| [`word`](word) | Numbers of 256 bits, from alloy-rlp-rattle |
| [`tiny_keccak`](tiny_keccak) | Keccak-256 with its proofs against FIPS 202, copied from tiny-keccak-rattle |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program goes through 73,505 cases, and compares each with what the Rust crate 1.8.1 gives, decoding
strictly: whether the input is accepted, and if so the value written again. It reads each input as one of 28 types,
from `bool`, `uint16` and `int8` to `(bytes32, uint128)`, `(bytes, uint256)[]`, `uint16[][]`, `int256[]`,
`(string[], (bool, string))` and tuples of six and of eight items, as the parameters of two tuples, as four calls:
ERC-20's `transfer` and `approve`, `batch(address[],uint256[])` and `swap((uint256,address),bool)`, and as the return
values of three of them. The oracle declares those calls with the
crate's `sol!`, and the proved program by hand. It also writes values of a nested type that it makes from the input. For each type the
inputs are short runs of random bytes, 900 encodings of random values, and those with a mistake: cut off, with a byte
changed, put in or taken out, with a word of zeros put in or taken out, with the last byte of a word moved by 32, which
moves an offset or a length by a word, or with a byte after them. 33,295 of the cases are refused by both. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>36 planted bugs, and the build refused each</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

| Function | Bug | Open goal |
|:--|:--|:--|
| `abi_decode_strict` | Takes 64 as the offset of a dynamic value alone | `found` |
| `abi_decode_strict` | Allows bytes after the value | `missing`, `found` |
| `item` | Doesn't check the offset in a place | `found` |
| `item` | Moves the offset one byte too little | `found`, and a subtraction |
| `decode_body` for `bool` | Reads 1 as `false` | `returns` |
| `decode_body` for `Address` | Wants 11 zeros in front | `returns` |
| `decode_body` for `Bytes` | Wants no padding | `missing`, `found` |
| `encode_body` for `Bytes` | Pads with one zero too many | `returns` |
| `encode_body` for `(A, B)` | Writes the first offset one word too far | `returns` |
| `encode_body` for `(A, B)` | Leaves the data of the first item out of the second offset | `returns` |
| `decode_body` for `Vec<T>` | Refuses an array whose places just fit | A step, over the values that break it |
| `decode_body` for `Vec<T>` | Reads one item too few | A step, over the values that break it |
| `put_word` | Writes the high half twice | A step, over the values that break it |
| `head_size` for `(A, B)` | Adds a word | `returns` |
| `put_tuple` | Counts 64 bytes for a dynamic place | A step, over the values that break it |
| `put_tuple` | Writes each offset a word late | A step, over the values that break it |
| `places` of `(H, T)` | Forgets the rest | A step |
| `places` of `()` | Is a word | `returns` |
| `read_tuple` | Leaves the input where it was | A step |
| `head_size` for `(A, B, C, D)` | Says 64 when dynamic | `returns` |
| `is_dynamic` for `(A,)` | Is dynamic when its item isn't | `returns` |
| `abi_encode_params` | Writes a tuple with its offset | `returns` |
| `abi_decode_params_strict` | Allows bytes after the items | `found` |
| `selector_of` | Takes the fifth byte of the hash | `returns` |
| `encode_selected` | Writes the parameters before the selector | `returns` |
| `decode_selected` | Checks the third byte twice, and not the fourth | `found` |
| `put_signed` | Writes zeros in the third digit of a negative number | A step, over the values that break it |
| `signed_of` | Accepts 2^(bits-1) | `found` |
| `signed_of` | Reads a negative number one too high | `found` |
| `signed_of` | Takes half the range as 2^bits | `found` |
| `decode_body` for `intN` | Reads any number of 128 bits | The cast to the type |
| `signed_word` | Swaps the two digits of a positive number | `returns` |
| `I256::to_i128` | Reads 127 bits | `missing` |
| `abi_decode_returns_strict` | Reads a tuple with its offset | `found`, `only` |
| `abi_decode_call_strict_with` | Ignores the selector given | `found`, `missing` |
| `high_ones` in `word` | Takes either digit of ones | `returns` |

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `alloy-sol-types` 1.8.1, decoding strictly, compiled by rustc 1.97 with LTO. Rattle
always uses AVX2, and the last column lets Rust do that too.

| Case | This port | Rust | Rust, AVX2 |
|:--|--:|--:|--:|
| `uint64`, `abi_encode` | 17.4 ns | 18.5 ns | 18.0 ns |
| `uint64`, strict decode | 3.1 ns | 4.9 ns | 4.9 ns |
| `(address, uint128)`, `abi_encode` | 109 ns | 23.4 ns | 20.8 ns |
| `(address, uint128)`, strict decode | 14.6 ns | 19.5 ns | 19.5 ns |
| `uint64[]` of 1000, `abi_encode` | 4.90 µs | 2.71 µs | 2.73 µs |
| `uint64[]` of 1000, strict decode | 3.80 µs | 3.19 µs | 2.76 µs |
| `bytes` of 8 KiB, `abi_encode` | 0.22 µs | 0.17 µs | 0.17 µs |
| `bytes` of 8 KiB, strict decode | 0.15 µs | 0.20 µs | 0.20 µs |
| `string[]` of 1000, `abi_encode` | 25.5 µs | 10.8 µs | 13.5 µs |
| `string[]` of 1000, strict decode | 52.8 µs | 108.2 µs | 110.6 µs |
| `(uint32, string)[]` of 1000, `abi_encode` | 99.4 µs | 18.4 µs | 18.5 µs |
| `(uint32, string)[]` of 1000, strict decode | 62.6 µs | 127.8 µs | 128.0 µs |
| `(int64, int128)`, `abi_encode` | 79.4 ns | 20.5 ns | 20.6 ns |
| `(int64, int128)`, strict decode | 9.4 ns | 33.5 ns | 25.1 ns |
| `(bool, uint16, address, string, uint128)`, `abi_encode` | 310 ns | 34.5 ns | 35.4 ns |
| `(bool, uint16, address, string, uint128)`, strict decode | 97.5 ns | 147.8 ns | 136.7 ns |
| `transfer(address,uint256)`, `abi_encode_call_with` | 153 ns | 18.7 ns | 19.9 ns |
| `transfer(address,uint256)`, `abi_decode_call_strict_with` | 20.4 ns | 4.9 ns | 4.9 ns |

The best of three runs, on one x86-64 machine with AVX2 that other work shared, with the commands of the
[quickstart](#quickstart). Each run checks that each value comes back. Writing a tuple is slowest here, since the data
of each item is first written into a `Vec` of its own, to know how long it is before its place is written. The calls
are timed with the selector computed once, as the crate's is a constant; `selector()` hashes the signature, which
takes about 0.6 µs.

## FAQ

### What does "strict" mean?

That a reader takes only what a writer makes. The ABI encoding leaves choices to a writer that the specification
doesn't make: where the data of a dynamic value starts, what the padding holds, and whether bytes follow. Solidity's own
encoder makes the same choices every time, and the strict decoder of the crate refuses every other. This library proves
that its decoder refuses exactly those: an input is accepted if and only if it is the encoding of a value.

### How do I prove something about my own type?

Write `impl SolValue` with a `ghost encoding`, `fits`, `dynamic` and `size`, and the functions. For a struct, the
simplest is to encode it as the tuple of its fields, with `specs.pair`, and to call the functions of the tuple. The
proof checker then compares your code with them.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `alloy-sol-types` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //alloy_sol_types:alloy_sol_types.dev` is faster than a build
and lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/alloy-sol-types-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

alloy-sol-types-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use,
study, change and share it. If you distribute a program that contains it, that program has to be under a compatible
license, with its source.

The interface follows [`alloy-sol-types`](https://github.com/alloy-rs/core/tree/main/crates/sol-types) by the Alloy
contributors, which is under the MIT or the Apache-2.0 license, and whose encoder and decoder began as those of
Parity Technologies' `ethabi`. None of them has a part in this library. The numbers of 256 bits come from
[alloy-rlp-rattle](https://github.com/jiayaoqijia/alloy-rlp-rattle), and the frame of the traits and the tests from
[parity-scale-codec-rattle](https://github.com/jiayaoqijia/parity-scale-codec-rattle), both by the same author.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
