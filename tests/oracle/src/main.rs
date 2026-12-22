// Copyright 2026 The alloy-sol-types-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `alloy-sol-types` 1.8.1 gives, decoding strictly.
//!
//! A line is `KIND INPUT RESULT`. KIND is a letter, which says what `cases.rs` does with the bytes INPUT, in hexadecimal
//! after an `x`. RESULT is the text that it gives.
//!
//! The inputs are short runs of bytes, encodings of random values of each type, and such encodings with a mistake: cut
//! off, with a byte changed, put in or taken out, with an offset or a length moved by a word, or with something after
//! them.

use alloy_sol_types::SolValue;

mod types {
    pub use alloy_primitives::{Address, Bytes, B256, I256, U256};
}

use types::{Address, Bytes, B256, I256, U256};

macro_rules! strict {
    ($type:ty, $data:expr) => {
        <$type>::abi_decode_with_config($data, alloy_sol_types::abi::AbiDecoderConfig::new().strict(true))
    };
}

macro_rules! params {
    ($type:ty, $data:expr) => {
        match <$type>::abi_decode_params_with_config($data, alloy_sol_types::abi::AbiDecoderConfig::new().strict(true)) {
            Ok(value) => Ok(value.abi_encode_params()),
            Err(error) => Err(error),
        }
    };
}

macro_rules! call {
    ($call:ty, $data:expr) => {
        match <$call as alloy_sol_types::SolCall>::abi_decode_with_config(
            $data,
            alloy_sol_types::abi::AbiDecoderConfig::new().strict(true),
        ) {
            Ok(call) => Ok(alloy_sol_types::SolCall::abi_encode(&call)),
            Err(error) => Err(error),
        }
    };
}

macro_rules! returns {
    ($call:ty, $data:expr) => {
        match <$call as alloy_sol_types::SolCall>::abi_decode_returns_with_config(
            $data,
            alloy_sol_types::abi::AbiDecoderConfig::new().strict(true),
        ) {
            Ok(values) => Ok(<$call as alloy_sol_types::SolCall>::abi_encode_returns(&values)),
            Err(error) => Err(error),
        }
    };
}

/// The crate's own declarations of the four functions
mod calls {
    alloy_sol_types::sol! {
        function transfer(address to, uint256 amount) returns (bool);
        function approve(address spender, uint256 amount);
        function batch(address[] to, uint256[] amounts) returns (uint256[]);
        struct Order { uint256 amount; address owner; }
        function swap(Order order, bool exact) returns (uint256 amountOut, address to);
    }

    pub use self::{approveCall as Approve, batchCall as Batch, swapCall as Swap, transferCall as Transfer};
}

#[path = "../../vector_test/src/cases.rs"]
mod cases;

use std::io::Write;

/// SplitMix64
struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, limit: u64) -> usize {
        (self.next() % limit) as usize
    }

    fn wide(&mut self) -> u128 {
        let bits = self.below(129) as u32;
        let number = (self.next() as u128) << 64 | self.next() as u128;
        number.checked_shr(128 - bits).unwrap_or(0)
    }

    fn length(&mut self) -> usize {
        match self.below(6) {
            0 => 0,
            1 | 2 => self.below(5),
            3 => self.below(40),
            _ => self.below(300),
        }
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }

    fn text(&mut self) -> String {
        let len = self.length();
        (0..len).map(|_| match self.below(10) {
            0 => 'é',
            1 => '漢',
            2 => '🦀',
            _ => (b' ' + self.below(90) as u8) as char,
        }).collect()
    }
}

/// The encoding of a random value of the kind's type
fn sample(kind: u8, random: &mut Random) -> Vec<u8> {
    let n = random.wide();
    let r = random;
    match kind {
        b'a' => (n % 2 == 0).abi_encode(),
        b'b' => (n as u16).abi_encode(),
        b'c' => (n as u32).abi_encode(),
        b'd' => (n as u64).abi_encode(),
        b'e' => n.abi_encode(),
        b'f' => r.u256().abi_encode(),
        b'g' => r.address().abi_encode(),
        b'h' => r.b256().abi_encode(),
        b'i' => r.blob().abi_encode(),
        b'j' => r.text().abi_encode(),
        b'k' => { let len = r.length() % 20; (0..len).map(|_| r.wide() as u64).collect::<Vec<u64>>().abi_encode() }
        b'l' => { let len = r.length() % 6; (0..len).map(|_| r.text()).collect::<Vec<String>>().abi_encode() }
        b'm' => (n as u32, r.text()).abi_encode(),
        b'n' => { let len = r.length() % 6; (n % 3 == 0, (0..len).map(|_| r.address()).collect::<Vec<Address>>()).abi_encode() }
        b'o' => {
            let len = r.length() % 5;
            (0..len).map(|_| { let m = r.length() % 7; (0..m).map(|_| r.wide() as u16).collect() }).collect::<Vec<Vec<u16>>>().abi_encode()
        }
        b'p' => { let len = r.length() % 5; (0..len).map(|_| (r.u256(), r.blob())).collect::<Vec<(U256, Bytes)>>().abi_encode() }
        b'q' => (r.text(), (n as u64, r.blob())).abi_encode(),
        b'r' => (r.b256(), n).abi_encode(),
        b's' => { let len = r.length() % 8; (0..len).map(|_| r.b256()).collect::<Vec<B256>>().abi_encode() }
        b't' => { let len = r.length() % 4; ((0..len).map(|_| r.text()).collect::<Vec<String>>(), (n % 2 == 0, r.text())).abi_encode() }
        b'u' => alloy_sol_types::SolCall::abi_encode(&calls::Transfer { to: r.address(), amount: r.u256() }),
        b'v' => alloy_sol_types::SolCall::abi_encode(&calls::Approve { spender: r.address(), amount: r.u256() }),
        b'w' => {
            let (a, b) = (r.length() % 5, r.length() % 5);
            let to = (0..a).map(|_| r.address()).collect();
            let amounts = (0..b).map(|_| r.u256()).collect();
            alloy_sol_types::SolCall::abi_encode(&calls::Batch { to, amounts })
        }
        b'x' => {
            let order = calls::Order { amount: r.u256(), owner: r.address() };
            alloy_sol_types::SolCall::abi_encode(&calls::Swap { order, exact: n % 2 == 0 })
        }
        b'y' => { let len = r.length() % 6; (n as u64, r.text(), (0..len).map(|_| r.wide() as u32).collect::<Vec<u32>>()).abi_encode_params() }
        b'A' => {
            let len = r.length() % 4;
            (n % 2 == 0, n as u16, r.address(), r.blob(), n, (0..len).map(|_| r.text()).collect::<Vec<String>>()).abi_encode()
        }
        b'B' => { let len = r.length() % 6; ((0..len).map(|_| r.wide() as u64).collect::<Vec<u64>>(),).abi_encode_params() }
        b'C' => {
            let len = r.length() % 4;
            let inner = (n as u32, r.text(), r.b256(), n % 3 == 0, n as u16, (0..len).map(|_| r.wide() as u64).collect::<Vec<u64>>(), r.address(), r.u256());
            (n as u16, inner).abi_encode()
        }
        b'D' => (n as i8).abi_encode(),
        b'E' => (n as i16, (n >> 16) as i32, (n >> 48) as i64).abi_encode(),
        b'F' => (n as i128).abi_encode(),
        b'G' => I256::from_raw(r.u256()).abi_encode(),
        b'H' => { let len = r.length() % 5; (0..len).map(|_| I256::from_raw(r.u256())).collect::<Vec<I256>>().abi_encode() }
        b'I' => <calls::Transfer as alloy_sol_types::SolCall>::abi_encode_returns(&(n % 2 == 0)),
        b'J' => {
            let len = r.length() % 5;
            let values: Vec<U256> = (0..len).map(|_| r.u256()).collect();
            <calls::Batch as alloy_sol_types::SolCall>::abi_encode_returns(&values)
        }
        b'K' => {
            let values = calls::swapReturn { amountOut: r.u256(), to: r.address() };
            <calls::Swap as alloy_sol_types::SolCall>::abi_encode_returns(&values)
        }
        _ => { let len = r.length(); r.bytes(len) }
    }
}

impl Random {
    fn u256(&mut self) -> U256 {
        let mut word = [0u8; 32];
        let keep = self.below(33);
        let bytes = self.bytes(keep);
        word[32 - keep..].copy_from_slice(&bytes);
        U256::from_be_bytes(word)
    }

    fn address(&mut self) -> Address {
        let mut a = [0u8; 20];
        a.copy_from_slice(&self.bytes(20));
        Address::from(a)
    }

    fn b256(&mut self) -> B256 {
        let mut a = [0u8; 32];
        a.copy_from_slice(&self.bytes(32));
        B256::from(a)
    }

    fn blob(&mut self) -> Bytes {
        let len = self.length();
        Bytes::from(self.bytes(len))
    }
}

fn inputs(kind: u8, random: &mut Random) -> Vec<Vec<u8>> {
    let mut all = vec![vec![]];
    for first in 0..=255u8 {
        if random.below(4) == 0 {
            all.push(vec![first]);
            all.push(vec![first, random.next() as u8]);
            let more = random.below(40);
            let mut input = vec![first];
            input.extend_from_slice(&random.bytes(more));
            all.push(input);
        }
    }
    for _ in 0..900 {
        let mut input = sample(kind, random);
        all.push(input.clone());
        if input.is_empty() {
            continue;
        }
        let at = random.below(input.len() as u64);
        let word = at / 32 * 32;
        match random.below(10) {
            0 => input.truncate(at),
            1 => input[at] = random.next() as u8,
            2 => input[at] ^= 1 << random.below(8),
            3 => input.insert(at, random.next() as u8),
            4 => {
                input.remove(at);
            }
            5 => input.push(random.next() as u8),
            6 if word + 32 <= input.len() => input[word + 31] = input[word + 31].wrapping_add(32),
            7 if word + 32 <= input.len() => input[word + 31] = input[word + 31].wrapping_sub(32),
            8 => input.splice(word..word, [0u8; 32]).for_each(drop),
            _ if word + 32 <= input.len() => {
                input.drain(word..word + 32);
            }
            _ => input.push(0),
        }
        all.push(input);
    }
    all
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = Random { state: 20261223 };
    let mut lines = 0;
    for &kind in cases::KINDS {
        for input in inputs(kind, &mut random) {
            write!(out, "{} x", kind as char).unwrap();
            for byte in &input {
                write!(out, "{byte:02x}").unwrap();
            }
            writeln!(out, " {}", cases::result(kind, &input)).unwrap();
            lines += 1;
        }
    }
    println!("{lines} cases");
}
