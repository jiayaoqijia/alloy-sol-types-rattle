# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `alloy-sol-types`

By the Alloy contributors, under the [MIT](licenses/alloy-sol-types/LICENSE-MIT) or the
[Apache-2.0](licenses/alloy-sol-types/LICENSE-APACHE) license, as you choose. Its encoder and decoder carry the notices
of Parity Technologies and of the Alloy contributors, which [NOTICE](licenses/alloy-sol-types/NOTICE) repeats.

| Files | Follow |
|:--|:--|
| `alloy_sol_types/src/value.rt` | The name `SolValue` and its methods, which Rust types stand for which Solidity types, and the checks of its strict decoder, in version 1.8.1 |
| `alloy_sol_types/src/error.rt` | The names and texts of four of its errors |

`tests/oracle` and `bench/rust` depend on the crate and on `alloy-primitives`, and `cargo` downloads them. No copy of
them is in this repository.

The definition in `alloy_sol_types/specs/Encoding.antt` follows the
[Solidity documentation](https://docs.soliditylang.org/en/latest/abi-spec.html).

## alloy-rlp-rattle

By the same author, under the GNU General Public License, version 3, at commit `193e020`.

| Files | What |
|:--|:--|
| `word` | The package of numbers of 256 bits, with its proofs. `to_u128` and its proof are new |
| `alloy_sol_types/specs/Lemmas/Numbers.antt` | The lemmas on the bytes of a number, the highest first |

## parity-scale-codec-rattle

By the same author, under the GNU General Public License, version 3, at commit `d3eaf9b`. These are adapted from it:

| Files | What |
|:--|:--|
| `alloy_sol_types/specs/Items.antt`, `specs/Lemmas/Items.antt` | The words of the contracts, and lemmas on lists of items |
| `alloy_sol_types/src/reading.rt`, `proofs/Reading.antt` | `take_bytes`, with its proof |
| `example`, `tests/oracle`, `tests/vector_test`, `bench`, and the pages | The frame of the example, the tests, the benchmarks and the pages |

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.

## tiny-keccak-rattle

By the same author, under the GNU General Public License, version 3. The package
[`tiny_keccak`](tiny_keccak) is a copy, unchanged, of the one in
[tiny-keccak-rattle](https://github.com/jiayaoqijia/tiny-keccak-rattle/tree/bfb5197/tiny_keccak) at commit `bfb5197`,
with its proofs. The selectors of calls and errors use its `keccak256`. Its own
[THIRD_PARTY.md](https://github.com/jiayaoqijia/tiny-keccak-rattle/blob/bfb5197/THIRD_PARTY.md) says where its parts come
from, and these terms still hold for them:

- The sponge in `tiny_keccak/src/lib.rt` came to openssl-rattle, by the same author, from OpenSSL's `crypto/sha/sha3.c`
  and `crypto/sha/keccak1600.c`. Copyright The OpenSSL Project Authors, under the [Apache License
  2.0](licenses/openssl/LICENSE). It is a modified port, and says so at its top.
- The permutation and its proof came to openssl-rattle from evm-rattle, by the same author, under the same license.
- The names and signatures in `tiny_keccak/src` follow the Rust crate `tiny-keccak` 2.0.2, by Marek Kotewicz, under
  [CC0 1.0](licenses/tiny-keccak/LICENSE).
