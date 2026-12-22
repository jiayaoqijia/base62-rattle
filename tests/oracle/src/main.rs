// Copyright 2026 The base62-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes test cases with the answers of the Rust crate `base62` 2.3.0, one a line:
//
//     KIND INPUT|ANSWER
//
// Numbers are hexadecimal; bytes are hexadecimal two digits each, `-` for none. KIND, INPUT and ANSWER are
//
//     e  N      the text of encode N, in bytes
//     a  N      the same for encode_alternative
//     f  N      the text that encode_buf N appends to "ab"
//     g  N      the same for encode_alternative_buf
//     b  N R    encode_bytes N into R bytes of 0x2a: 0 K and the buffer, or 1 0 and the buffer
//     c  N R    the same for encode_alternative_bytes
//     d  T      decode T: 0 N; 1 0 for ArithmeticOverflow; 2 0 for EmptyInput; 3 C I for InvalidBase62Byte(C, I)
//     h  T      the same for decode_alternative
//     m  T      the message of the error of decode T, in bytes, or - when it decodes
//
// The first argument names the file to write. A second, a seed, changes the random cases.

use std::fmt::Write as _;
use std::io::Write as _;

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn wide(&mut self) -> u128 {
        let bits = self.below(129) as u32;
        let n = ((self.next() as u128) << 64) | self.next() as u128;
        if bits == 0 { 0 } else if bits == 128 { n } else { n & ((1u128 << bits) - 1) }
    }
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".to_string();
    }
    let mut s = String::new();
    for b in bytes {
        write!(s, "{:02x}", b).unwrap();
    }
    s
}

fn decoded(r: Result<u128, base62::DecodeError>) -> String {
    match r {
        Ok(n) => format!("0 {:x}", n),
        Err(base62::DecodeError::ArithmeticOverflow) => "1 0".to_string(),
        Err(base62::DecodeError::EmptyInput) => "2 0".to_string(),
        Err(base62::DecodeError::InvalidBase62Byte(c, i)) => format!("3 {:x} {:x}", c, i),
    }
}

fn numbers(out: &mut Vec<u8>, n: u128, r: &mut Random) {
    writeln!(out, "e {:x}|{}", n, hex(base62::encode(n).as_bytes())).unwrap();
    writeln!(out, "a {:x}|{}", n, hex(base62::encode_alternative(n).as_bytes())).unwrap();
    let mut s = String::from("ab");
    base62::encode_buf(n, &mut s);
    writeln!(out, "f {:x}|{}", n, hex(s.as_bytes())).unwrap();
    let mut s = String::from("ab");
    base62::encode_alternative_buf(n, &mut s);
    writeln!(out, "g {:x}|{}", n, hex(s.as_bytes())).unwrap();
    let len = base62::encode(n).len() as u64;
    for room in [len, len.saturating_sub(1), len + 1 + r.below(8), r.below(23)] {
        for (k, alt) in [('b', false), ('c', true)] {
            let mut buf = vec![0x2a_u8; room as usize];
            let got = if alt {
                base62::encode_alternative_bytes(n, &mut buf)
            } else {
                base62::encode_bytes(n, &mut buf)
            };
            let a = match got {
                Ok(k) => format!("0 {:x}", k),
                Err(base62::EncodeError::BufferTooSmall) => "1 0".to_string(),
            };
            writeln!(out, "{} {:x} {:x}|{} {}", k, n, room, a, hex(&buf)).unwrap();
        }
    }
}

fn texts(out: &mut Vec<u8>, t: &[u8]) {
    writeln!(out, "d {}|{}", hex(t), decoded(base62::decode(t))).unwrap();
    writeln!(out, "h {}|{}", hex(t), decoded(base62::decode_alternative(t))).unwrap();
    let m = match base62::decode(t) {
        Ok(_) => Vec::new(),
        Err(e) => e.to_string().into_bytes(),
    };
    writeln!(out, "m {}|{}", hex(t), hex(&m)).unwrap();
}

const DIGITS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("name the file to write");
    let seed: u64 = args.next().map(|s| s.parse().expect("a number")).unwrap_or(62);
    let mut r = Random(seed);
    let mut out = Vec::new();

    // Numbers: small ones, the powers of 62 and their neighbours, the largest, and random ones of every width.
    let mut list: Vec<u128> = (0..2000).collect();
    let mut p: u128 = 1;
    for _ in 0..22 {
        for d in [0u128, 1, 2, 61] {
            list.push(p.wrapping_sub(d));
            list.push(p.wrapping_add(d));
            list.push(p.wrapping_mul(61).wrapping_add(d));
        }
        p = p.wrapping_mul(62);
    }
    for m in [u128::MAX, u128::MAX - 1, u64::MAX as u128, u64::MAX as u128 + 1, u32::MAX as u128] {
        list.push(m);
    }
    for _ in 0..20000 {
        list.push(r.wide());
    }
    for &n in &list {
        numbers(&mut out, n, &mut r);
    }

    // Texts: what was encoded, with zeros in front; texts of digits of every length up to 30; texts with a byte
    // that isn't a digit; texts of 22 digits around the largest number; and every single byte.
    let mut ts: Vec<Vec<u8>> = vec![Vec::new()];
    for c in 0..=255u8 {
        ts.push(vec![c]);
        ts.push(vec![b'0', c]);
        ts.push(vec![b'0', b'0', b'1', c]);
    }
    for &n in list.iter().step_by(4) {
        let mut t = base62::encode(n).into_bytes();
        ts.push(t.clone());
        for _ in 0..r.below(4) {
            t.insert(0, b'0');
        }
        ts.push(t.clone());
        let alt = base62::encode_alternative(n).into_bytes();
        ts.push(alt);
    }
    for _ in 0..20000 {
        let len = r.below(31) as usize;
        let mut t: Vec<u8> = (0..len).map(|_| DIGITS[r.below(62) as usize]).collect();
        if r.below(3) == 0 {
            for _ in 0..r.below(6) {
                t.insert(0, b'0');
            }
        }
        if len > 0 && r.below(2) == 0 {
            for _ in 0..=r.below(2) {
                let at = r.below(t.len() as u64) as usize;
                t[at] = r.below(256) as u8;
            }
        }
        ts.push(t);
    }
    let top = base62::encode(u128::MAX).into_bytes();
    for _ in 0..5000 {
        let mut t = top.clone();
        for _ in 0..=r.below(3) {
            let at = r.below(22) as usize;
            t[at] = DIGITS[r.below(62) as usize];
        }
        if r.below(4) == 0 {
            let at = r.below(22) as usize;
            t[at] = r.below(256) as u8;
        }
        if r.below(4) == 0 {
            t.insert(0, b'0');
        }
        ts.push(t);
    }
    for t in &ts {
        texts(&mut out, t);
    }

    std::fs::File::create(&path).and_then(|mut f| f.write_all(&out)).expect("write the file");
    eprintln!("oracle: {} cases", out.iter().filter(|&&b| b == b'\n').count());
}
