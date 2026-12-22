// Copyright 2026 The alloy-sol-types-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Compares with the results in the file named on the command line, which tests/oracle wrote. Its first lines say how to
// read it.

macro_rules! strict {
    ($type:ty, $data:expr) => {
        <$type>::abi_decode_strict($data)
    };
}

macro_rules! params {
    ($type:ty, $data:expr) => {
        match <$type>::abi_decode_params_strict($data) {
            Ok(value) => Ok(value.abi_encode_params()),
            Err(error) => Err(error),
        }
    };
}

macro_rules! call {
    ($call:ty, $data:expr) => {
        match <$call>::abi_decode_call_strict($data) {
            Ok(params) => Ok(<$call>::abi_encode_call(&params)),
            Err(error) => Err(error),
        }
    };
}

macro_rules! returns {
    ($call:ty, $data:expr) => {
        match <$call as alloy_sol_types::SolReturns>::abi_decode_returns_strict($data) {
            Ok(values) => Ok(<$call as alloy_sol_types::SolReturns>::abi_encode_returns(&values)),
            Err(error) => Err(error),
        }
    };
}

mod cases;

/// Four functions, declared by hand as `sol!` declares them in tests/oracle
mod calls {
    use alloy_sol_types::{Address, SolCall, SolReturns, U256};

    pub struct Transfer;
    pub struct Approve;
    pub struct Batch;
    pub struct Swap;

    impl SolCall for Transfer {
        type Params = (Address, U256);
        const SIGNATURE: &'static str = "transfer(address,uint256)";
    }

    impl SolCall for Approve {
        type Params = (Address, U256);
        const SIGNATURE: &'static str = "approve(address,uint256)";
    }

    impl SolCall for Batch {
        type Params = (Vec<Address>, Vec<U256>);
        const SIGNATURE: &'static str = "batch(address[],uint256[])";
    }

    impl SolCall for Swap {
        type Params = ((U256, Address), bool);
        const SIGNATURE: &'static str = "swap((uint256,address),bool)";
    }

    impl SolReturns for Transfer {
        type Returns = bool;
    }

    impl SolReturns for Batch {
        type Returns = Vec<U256>;
    }

    impl SolReturns for Swap {
        type Returns = (U256, Address);
    }
}

mod types {
    pub use alloy_sol_types::{Address, Bytes, B256, I256, U256};
}

fn digit(byte: u8) -> u8 {
    if byte < b'a' { byte - b'0' } else { byte - b'a' + 10 }
}

/// The bytes of an even count of hexadecimal digits
fn bytes(digits: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < digits.len() {
        out.push(digit(digits[i]) * 16 + digit(digits[i + 1]));
        i += 2;
    }
    out
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let mut end = from;
        while data[end] != b'\n' {
            end += 1;
        }
        let mut space = from + 3;
        while data[space] != b' ' {
            space += 1;
        }
        let input = bytes(&data[from + 3..space]);
        let result = cases::result(data[from], &input);
        if result.as_bytes() == &data[space + 1..end] {
            passed += 1;
        } else {
            failed += 1;
            if failed <= 20 {
                println!("wrong: the case at byte {}, of kind {}: {}", from, data[from] as char, result);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
