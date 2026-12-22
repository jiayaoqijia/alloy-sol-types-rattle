// Copyright 2026 The alloy-sol-types-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

macro_rules! strict {
    ($type:ty, $data:expr) => {
        <$type>::abi_decode_strict($data)
    };
}

mod types {
    pub use alloy_sol_types::{Address, Bytes};
    pub use crate::calls::{call_decode, call_encode, selector};

    pub fn address(a: [u8; 20]) -> Address {
        Address(a)
    }

    pub fn bytes(b: Vec<u8>) -> Bytes {
        Bytes(b)
    }
}

mod calls;
mod times;

fn main() {
    times::all();
}
