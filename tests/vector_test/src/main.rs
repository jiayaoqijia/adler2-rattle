// Copyright 2026 The adler2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Computes the checksums of the file named on the command line, which tests/oracle wrote. Its first lines say how to
// read it.

mod bytes;

use adler2::{adler32, adler32_slice, Adler32};
use std::hash::Hasher;
use std::io::BufReader;

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (value, i + 1)
}

fn checksum(kind: u8, start: u64, pattern: u64, seed: u64, len: usize) -> u64 {
    let data = bytes::bytes(pattern, seed, len);
    let mut from = 0;
    if kind == b's' {
        adler32_slice(&data) as u64
    } else if kind == b'p' {
        let mut sum = Adler32::from_checksum(start as u32);
        for to in bytes::cuts(seed, len) {
            sum.write_slice(&data[from..to]);
            from = to;
        }
        sum.checksum() as u64
    } else if kind == b'r' {
        match adler32(BufReader::with_capacity(start as usize, &data[..])) {
            Ok(sum) => sum as u64,
            Err(_) => u64::MAX,
        }
    } else {
        let mut hasher = Adler32::default();
        for to in bytes::cuts(seed, len) {
            hasher.write(&data[from..to]);
            from = to;
        }
        hasher.write_u8(seed as u8);
        hasher.write_u16(seed as u16);
        hasher.write_u32(seed as u32);
        hasher.write_u64(seed);
        hasher.write_usize(seed as usize);
        hasher.finish()
    }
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
        let kind = data[from];
        let (start, next) = number(&data, from + 2);
        let (pattern, next) = number(&data, next);
        let (seed, next) = number(&data, next);
        let (len, next) = number(&data, next);
        let (sum, next) = number(&data, next);
        if checksum(kind, start, pattern, seed, len as usize) == sum {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = next;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
