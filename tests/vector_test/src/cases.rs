// Copyright 2026 The alloy-sol-types-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// What one line of the test file says. tests/oracle compiles this file too, against the Rust crate, so both programs make
// the same calls. The decoding is strict in both: `strict!` is `abi_decode_strict` here, and there
// `abi_decode_with_config(data, AbiDecoderConfig::new().strict(true))`. `params!` reads a tuple as a function's
// parameters, `call!` reads a call's data and writes it again, and `returns!` does the same with its return values. The calls are the ones that the crate's `sol!`
// declares in tests/oracle, and that vector_test declares by hand.

use crate::calls::{Approve, Batch, Swap, Transfer};
use crate::types::{Address, Bytes, B256, I256, U256};
#[allow(unused_imports)]
use alloy_sol_types::{SolCall, SolValue};

pub fn result(kind: u8, input: &[u8]) -> String {
    match kind {
        b'a' => show(strict!(bool, input)),
        b'b' => show(strict!(u16, input)),
        b'c' => show(strict!(u32, input)),
        b'd' => show(strict!(u64, input)),
        b'e' => show(strict!(u128, input)),
        b'f' => show(strict!(U256, input)),
        b'g' => show(strict!(Address, input)),
        b'h' => show(strict!(B256, input)),
        b'i' => show(strict!(Bytes, input)),
        b'j' => show(strict!(String, input)),
        b'k' => show(strict!(Vec<u64>, input)),
        b'l' => show(strict!(Vec<String>, input)),
        b'm' => show(strict!((u32, String), input)),
        b'n' => show(strict!((bool, Vec<Address>), input)),
        b'o' => show(strict!(Vec<Vec<u16>>, input)),
        b'p' => show(strict!(Vec<(U256, Bytes)>, input)),
        b'q' => show(strict!((String, (u64, Bytes)), input)),
        b'r' => show(strict!((B256, u128), input)),
        b's' => show(strict!(Vec<B256>, input)),
        b't' => show(strict!((Vec<String>, (bool, String)), input)),
        b'u' => written(call!(Transfer, input)),
        b'v' => written(call!(Approve, input)),
        b'w' => written(call!(Batch, input)),
        b'x' => written(call!(Swap, input)),
        b'y' => written(params!((u64, String, Vec<u32>), input)),
        b'A' => show(strict!((bool, u16, Address, Bytes, u128, Vec<String>), input)),
        b'B' => written(params!((Vec<u64>,), input)),
        b'C' => show(strict!((u16, (u32, String, B256, bool, u16, Vec<u64>, Address, U256)), input)),
        b'D' => show(strict!(i8, input)),
        b'E' => show(strict!((i16, i32, i64), input)),
        b'F' => show(strict!(i128, input)),
        b'G' => show(strict!(I256, input)),
        b'H' => show(strict!(Vec<I256>, input)),
        b'I' => written(returns!(Transfer, input)),
        b'J' => written(returns!(Batch, input)),
        b'K' => written(returns!(Swap, input)),
        _ => write(input),
    }
}

pub const KINDS: &[u8] = b"abcdefghijklmnopqrstuvwxyABCDEFGHIJKz";

fn hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut out = String::from("x");
    for &byte in bytes {
        out.push(digits[(byte >> 4) as usize] as char);
        out.push(digits[(byte & 15) as usize] as char);
    }
    out
}

// The value is written again: the strict decoding of an input that it accepts gives it back.
fn show<T: SolValue, E>(decoded: Result<T, E>) -> String {
    match decoded {
        Ok(value) => hex(&value.abi_encode()),
        Err(_) => String::from("refused"),
    }
}

// The bytes that a call, or parameters, read from the input are written as again
fn written<E>(decoded: Result<Vec<u8>, E>) -> String {
    match decoded {
        Ok(bytes) => hex(&bytes),
        Err(_) => String::from("refused"),
    }
}

// A value made from the bytes, and its encoding
fn write(input: &[u8]) -> String {
    let mut numbers: Vec<u64> = Vec::new();
    let mut words: Vec<String> = Vec::new();
    let mut i = 0;
    while i < input.len() {
        numbers.push(input[i] as u64 * 0x0101_0101_0101 + i as u64);
        let mut word = String::new();
        let mut j = 0;
        while j < input[i] as usize % 40 {
            word.push((b'a' + (j % 26) as u8) as char);
            j += 1;
        }
        words.push(word);
        i += 1;
    }
    let first = if input.is_empty() { 0 } else { input[0] };
    let value = ((numbers, first % 2 == 0), (words, input.len() as u128 * 1_000_000_007));
    hex(&value.abi_encode())
}
