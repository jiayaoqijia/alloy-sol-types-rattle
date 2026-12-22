// Copyright 2026 The alloy-sol-types-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `alloy-sol-types`, decoding strictly, with which it compares: see README.md.

use crate::types::{address, bytes, call_decode, call_encode, selector, Address, Bytes};
use alloy_sol_types::SolValue;
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 25;

fn report(name: &str, best: u64, calls: usize) {
    let hundredths = best * 100 / calls as u64;
    println!("{:<28} {:>9}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn numbers(len: usize) -> Vec<u64> {
    let mut state: u64 = 20261223;
    let mut all: Vec<u64> = Vec::new();
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        all.push(state >> (state % 60));
    }
    all
}

fn words(len: usize) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    let mut i = 0;
    while i < len {
        let mut word = String::new();
        let mut j = 0;
        while j < 3 + i % 20 {
            word.push((b'a' + ((i * 7 + j) % 26) as u8) as char);
            j += 1;
        }
        all.push(word);
        i += 1;
    }
    all
}

/// Times writing and reading a value, `rounds` times in each run.
macro_rules! both {
    ($name:expr, $type:ty, $value:expr, $rounds:expr) => {{
        let value: &$type = $value;
        let rounds: usize = $rounds;
        let mut best = u64::MAX;
        for _ in 0..RUNS {
            let start = Instant::now();
            for _ in 0..rounds {
                let bytes = black_box(value).abi_encode();
                black_box(&bytes);
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        report(&format!("{} encode", $name), best, rounds);
        let bytes = value.abi_encode();
        let mut best = u64::MAX;
        for _ in 0..RUNS {
            let start = Instant::now();
            for _ in 0..rounds {
                let back = strict!($type, black_box(&bytes));
                black_box(&back);
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        report(&format!("{} decode", $name), best, rounds);
        let good = match strict!($type, &bytes) {
            Ok(back) => back.abi_encode() == bytes,
            Err(_) => false,
        };
        if !good {
            println!("{}: the value didn't come back", $name);
        }
    }};
}

pub fn all() {
    both!("u64", u64, &0x0123_4567_89ab_cdefu64, 1000000);
    both!("(address, uint128)", (Address, u128), &(address([0x11; 20]), 1_000_000_000_000_000_000u128), 1000000);
    both!("uint64[] of 1000", Vec<u64>, &numbers(1000), 2000);
    let blob: Vec<u8> = numbers(8192).iter().map(|n| *n as u8).collect();
    both!("bytes of 8 KiB", Bytes, &bytes(blob), 2000);
    both!("string[] of 1000", Vec<String>, &words(1000), 1000);
    let pairs: Vec<(u32, String)> = numbers(1000).iter().zip(words(1000)).map(|(n, w)| (*n as u32, w)).collect();
    both!("(uint32, string)[] of 1000", Vec<(u32, String)>, &pairs, 1000);
    both!("(int64, int128)", (i64, i128), &(-5_000_000_007i64, -1_000_000_000_000_000_000i128), 1000000);
    let five = (true, 7u16, address([0x22; 20]), String::from("hello"), 99u128);
    both!("(bool, ..., uint128), five", (bool, u16, Address, String, u128), &five, 1000000);
    call(1000000);
}

/// Times the data of `transfer(address,uint256)`, written and read strictly, with the selector computed once.
fn call(rounds: usize) {
    let to = address([0x33; 20]);
    let selector = selector();
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let data = call_encode(&selector, black_box(&to), black_box(1_000_000));
            black_box(&data);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("transfer call encode", best, rounds);
    let data = call_encode(&selector, &to, 1_000_000);
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(call_decode(&selector, black_box(&data)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("transfer call decode", best, rounds);
    if !call_decode(&selector, &data) {
        println!("transfer: the call didn't come back");
    }
}
