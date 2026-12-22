// Copyright 2026 The base62-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times encoding and decoding. This file also compiles against the Rust crate `base62`, with which it compares,
// through rust/src/api.rs: see README.md.

use crate::api;
use std::hint::black_box;
use std::time::Instant;

// 1000 numbers: below 2 ^ 32, below 2 ^ 64, or of any width up to 128 bits.
fn numbers(bits: u32) -> Vec<u128> {
    let mut out: Vec<u128> = Vec::new();
    let mut state: u64 = 20261223;
    for _ in 0..1000 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let high = state;
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let n = ((high as u128) << 64) | state as u128;
        out.push(if bits == 128 { n } else { n >> (128 - bits) });
    }
    out
}

fn report(name: &str, size: &str, best: u64, calls: usize) {
    let tenths = best * 10 / calls as u64;
    println!("{:<16} {:<10} {:>7}.{} ns", name, size, tenths / 10, tenths % 10);
}

const RUNS: usize = 9;
const ROUNDS: usize = 200;

pub fn all() {
    let warm = numbers(64);
    let start = Instant::now();
    while start.elapsed().as_millis() < 500 {
        for &n in &warm {
            black_box(api::encode(black_box(n)));
        }
    }
    for (size, bits) in [("u32", 32), ("u64", 64), ("u128", 128)] {
        let list = numbers(bits);
        let texts: Vec<Vec<u8>> = list.iter().map(|&n| api::text(n)).collect();
        let mut buf = [0u8; 22];
        let mut best = [u64::MAX; 3];
        for _ in 0..RUNS {
            let t = Instant::now();
            for _ in 0..ROUNDS {
                for &n in &list {
                    black_box(api::encode(black_box(n)));
                }
            }
            best[0] = best[0].min(t.elapsed().as_nanos() as u64);
            let t = Instant::now();
            for _ in 0..ROUNDS {
                for &n in &list {
                    black_box(api::encode_bytes(black_box(n), &mut buf));
                }
            }
            best[1] = best[1].min(t.elapsed().as_nanos() as u64);
            let t = Instant::now();
            for _ in 0..ROUNDS {
                for text in &texts {
                    black_box(api::decode(black_box(text)));
                }
            }
            best[2] = best[2].min(t.elapsed().as_nanos() as u64);
        }
        report("encode", size, best[0], ROUNDS * list.len());
        report("encode_bytes", size, best[1], ROUNDS * list.len());
        report("decode", size, best[2], ROUNDS * list.len());
    }
}
