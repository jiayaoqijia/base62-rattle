// Copyright 2026 The base62-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The calls that the benchmark times, written for this port. rust/src/api.rs has them for the Rust crate.

pub fn encode(n: u128) -> usize {
    base62::encode(n).len()
}

pub fn encode_bytes(n: u128, buf: &mut [u8]) -> usize {
    match base62::encode_bytes(n, buf) {
        Ok(k) => k,
        Err(_) => 0,
    }
}

pub fn text(n: u128) -> Vec<u8> {
    base62::encode(n).into_bytes()
}

pub fn decode(text: &[u8]) -> u128 {
    match base62::decode(text) {
        Ok(n) => n,
        Err(_) => 0,
    }
}
