---
name: alloy-sol-types-rattle
description: "Use alloy-sol-types-rattle, the ABI encoding of Solidity (the crate alloy-sol-types 1.8.1) with proofs for Rattle. Use when Rattle code (.rt files) uses `alloy_sol_types::SolValue`, `abi_encode` or `abi_decode_strict`, has to read or write the arguments or results of an Ethereum contract call, when porting Rust code that uses the `alloy-sol-types` crate for values, or when a proof has to say what an ABI encoding is or that a strictly decoded input was one."
license: GPL-3.0-only
---

# alloy-sol-types-rattle

The ABI encoding of Solidity with the interface of the Rust crate `alloy-sol-types` 1.8.1, for `SolValue`. Its contracts
are proved: what was written comes back, strict decoding accepts only the encoding of a value, and an accepted input is
the encoding of the result.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `alloy-sol-types-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/alloy-sol-types-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "alloy_sol_types_rattle")
   local_path_override(module_name = "alloy_sol_types_rattle", path = "../alloy-sol-types-rattle")
   ```

3. Add `"@alloy_sol_types_rattle//alloy_sol_types"` and `"@alloy_sol_types_rattle//word"` to the `deps` of the target
   in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use alloy_sol_types::{Address, B256, Bytes, Error, I256, SolCall, SolReturns, SolValue, U256};

let bytes: Vec<u8> = (Address([0x11; 20]), U256::from_u64(5)).abi_encode();   // transfer(address,uint256)'s arguments
let back = <(Address, U256)>::abi_decode_strict(&bytes)?;                      // the whole input, strictly

let call = (String::from("hello"), vec![1u64, 2, 3]);                          // (string, uint64[])
let bytes = call.abi_encode();

struct Transfer;                                                               // a call, declared by hand
impl SolCall for Transfer {
    type Params = (Address, U256);
    const SIGNATURE: &'static str = "transfer(address,uint256)";
}
let data = Transfer::abi_encode_call(&(to, amount));                           // a9059cbb, then two words
let (to, amount) = Transfer::abi_decode_call_strict(&data)?;
```

- Types: `bool`, `u16`, `u32`, `u64`, `u128` (`uint16` to `uint128`), `U256`, `Address`, `B256` (`bytes32`), `Bytes`
  (`bytes`), `String`, `Vec<T>` (`T[]`) and tuples of one to eight, nested to any depth. `(a, (b, c))` is the tuple
  `(a, (b, c))` in Solidity too, not `(a, b, c)`.
- `abi_encode_params` and `abi_decode_params_strict` write and read a tuple as a function's parameters, without the
  offset in front. `SolCall` and `SolError` put the selector before them; `SIGNATURE` is not checked against `Params`.
- `abi_decode_strict` is the crate's `abi_decode_with_config(data, AbiDecoderConfig::new().strict(true))`. There is no
  lenient `abi_decode` and no `abi_decode_validate`.
- Signed: `i8` to `i128` and `I256` (`int256`, its word in two's complement; `I256::from_i128`, `to_i128`).
- Return values: `impl SolReturns for C { type Returns = ...; }`, then `abi_encode_returns` / `abi_decode_returns_strict`.
- Missing: `uint8` and odd widths, `bytes1` to `bytes31`, `T[N]`, `()` and tuples of more than eight, events,
  `abi_encode_packed`, EIP-712, `SolType` and the `sol!` macro.
- The crate's limits on depth and memory aren't here. An array only checks that its places fit in the input.

## Prove with it

`Rattle.alloy_sol_types.specs` has the words:

| Word | Meaning |
|:--|:--|
| `word n` | `n` in 32 bytes, the highest first |
| `packed bytes` | Its length as a word, then the bytes, padded with zeros to whole words |
| `array dynamic encoding items` | The count, then the places of the items, then the data of the dynamic ones |
| `pair da a db b` | The two places, then the data of the dynamic ones |
| `single dynamic body` | A value alone, as `abi_encode` writes it: a dynamic one after an offset of 32 |
| `tuple parts` | A tuple of three or more, from a list of (dynamic, data) |
| `twos x` | A signed number's word: `x` modulo 2^256 |
| `params tuple dynamic body` | A value as parameters: a tuple's items, else as `single` |
| `All`, `Countable`, `IsUtf8` | Which values `fit` a type |
| `Reads`, `Only`, `None_fits` | What an accepted and a refused input are, in the contract of `decode_body` |

| After | The fact is |
|:--|:--|
| `value.abi_encode()` gives `bytes` | `bytes ≡ single T-SolValue.dynamic (T-SolValue.encoding value)` |
| `u64::abi_decode_strict(&input)` gives `Ok it` | `input.now ≡ word it`, `it < 2 ^ 64`, and no other value has that encoding |
| `u64::abi_decode_strict(&input)` gives an error | `input.now` is the encoding of no number below `2 ^ 64` |

A contract for a round trip, which the example proves in a few lines:

```rattle
#[total]
pub fn there_and_back(numbers: &Vec<u64>) -> Result<Vec<u64>, Error>
    ensures { result ≡ Ok numbers.now }
{
    let bytes = numbers.abi_encode();
    Vec::<u64>::abi_decode_strict(&bytes)
}
```

For a type of your own, write `impl SolValue` with `ghost encoding`, `fits`, `dynamic` and `size`, and the functions
`is_dynamic`, `head_size`, `encode_body` and `decode_body`. For a struct, the simplest is to convert to and from the pair
of its fields and to call the pair's functions; then `encoding` is the pair's encoding of the fields.

The error's kind isn't in the contracts, so no proof can use it.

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
