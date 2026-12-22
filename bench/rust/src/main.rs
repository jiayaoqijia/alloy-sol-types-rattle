// Copyright 2026 The alloy-sol-types-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

macro_rules! strict {
    ($type:ty, $data:expr) => {
        <$type>::abi_decode_with_config($data, alloy_sol_types::abi::AbiDecoderConfig::new().strict(true))
    };
}

mod types {
    pub use alloy_primitives::{Address, Bytes};
    use alloy_primitives::U256;
    use alloy_sol_types::SolCall;

    alloy_sol_types::sol! {
        function transfer(address to, uint256 amount);
    }

    pub fn selector() -> [u8; 4] {
        transferCall::SELECTOR
    }

    pub fn call_encode(_selector: &[u8; 4], to: &Address, amount: u64) -> Vec<u8> {
        transferCall { to: *to, amount: U256::from(amount) }.abi_encode()
    }

    pub fn call_decode(_selector: &[u8; 4], data: &[u8]) -> bool {
        transferCall::abi_decode_with_config(data, alloy_sol_types::abi::AbiDecoderConfig::new().strict(true)).is_ok()
    }

    pub fn address(a: [u8; 20]) -> Address {
        Address::from(a)
    }

    pub fn bytes(b: Vec<u8>) -> Bytes {
        Bytes::from(b)
    }
}

#[path = "../../src/times.rs"]
mod times;

fn main() {
    times::all();
}
