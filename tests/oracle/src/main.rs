// Copyright 2026 The adler2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the checksums of the Rust crate `adler2` 2.0.1.
//!
//! A line is `KIND START PATTERN SEED LENGTH SUM`, with all numbers in base 10. PATTERN, SEED and LENGTH name the
//! bytes (`bytes.rs`). The kinds are:
//!
//! - `s`: `adler32_slice`
//! - `p`: `from_checksum(START)`, then `write_slice` for each piece
//! - `r`: `adler32`, with a reader that has START bytes of buffer
//! - `h`: the `Hasher`, with the pieces and then one integer of each type

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;

use adler2::{adler32, adler32_slice, Adler32};
use std::hash::Hasher;
use std::io::{BufReader, Write};

fn pieces(sum: &mut Adler32, data: &[u8], seed: u64) {
    let mut from = 0;
    for to in bytes::cuts(seed, data.len()) {
        sum.write_slice(&data[from..to]);
        from = to;
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261219 };

    let mut lengths: Vec<usize> = (0..=520).collect();
    // Around one, two and three chunks, of this library and of the Rust crate
    for chunk in [44416, 22208] {
        for count in 1..=3 {
            lengths.extend(chunk * count - 17..=chunk * count + 17);
        }
    }
    lengths.extend([1 << 20, (1 << 20) + 5, 3_000_001]);
    for _ in 0..1500 {
        let wide = random.next() % 18;
        lengths.push((random.next() % (1 << wide)) as usize);
    }

    for len in lengths {
        for pattern in 0..5 {
            let seed = random.next();
            let data = bytes::bytes(pattern, seed, len);
            let mut line = |kind: char, start: u32, sum: u64| {
                writeln!(out, "{kind} {start} {pattern} {seed} {len} {sum}").unwrap();
            };
            line('s', 0, adler32_slice(&data) as u64);

            // Any number, also one that is no checksum, and the largest halves there are
            let start = match random.next() % 4 {
                0 => u32::MAX,
                1 => 65520 << 16 | 65520,
                _ => random.next() as u32,
            };
            let mut sum = Adler32::from_checksum(start);
            pieces(&mut sum, &data, seed);
            line('p', start, sum.checksum() as u64);

            let room = random.next() % 9000 + 1;
            let reader = BufReader::with_capacity(room as usize, &data[..]);
            line('r', room as u32, adler32(reader).unwrap() as u64);

            let mut hasher = Adler32::default();
            let mut from = 0;
            for to in bytes::cuts(seed, len) {
                hasher.write(&data[from..to]);
                from = to;
            }
            hasher.write_u8(seed as u8);
            hasher.write_u16(seed as u16);
            hasher.write_u32(seed as u32);
            hasher.write_u64(seed);
            hasher.write_usize(seed as usize);
            line('h', 0, hasher.finish());
        }
    }
}
