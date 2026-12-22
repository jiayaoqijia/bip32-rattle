// Copyright 2026 The bip32-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times each call on 32 random seeds, one after the other, here and with the Rust crate.

use std::hint::black_box;
use std::time::Instant;

use crate::api::{child, master, parse, public, public_child, text, XPrv, XPub};

const COUNT: usize = 32;
const RUNS: usize = 31;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state ^ self.state >> 32
    }

    fn seed(&mut self) -> [u8; 64] {
        let mut bytes = [0; 64];
        for byte in bytes.iter_mut() {
            *byte = self.next() as u8;
        }
        bytes
    }
}

// The least time of all runs, for one call.
fn report<F: FnMut()>(name: &str, mut all: F) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        all();
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    let nanos = best / COUNT as u64;
    println!("{:<34} {:>6}.{:02} us", name, nanos / 1000, nanos % 1000 / 10);
}

pub fn all() {
    let mut random = Random { state: 20261223 };
    let mut seeds: Vec<[u8; 64]> = Vec::new();
    let mut keys: Vec<XPrv> = Vec::new();
    let mut publics: Vec<XPub> = Vec::new();
    let mut texts: Vec<String> = Vec::new();
    for _ in 0..COUNT {
        let seed = random.seed();
        let key = master(&seed);
        publics.push(public(&key));
        texts.push(text(&key));
        keys.push(key);
        seeds.push(seed);
    }

    report("master key from a seed", || {
        for seed in black_box(&seeds).iter() {
            black_box(master(seed));
        }
    });
    report("hardened child of a private key", || {
        for key in black_box(&keys).iter() {
            black_box(child(key, 0x8000_0000));
        }
    });
    report("normal child of a private key", || {
        for key in black_box(&keys).iter() {
            black_box(child(key, 1));
        }
    });
    report("child of a public key", || {
        for key in black_box(&publics).iter() {
            black_box(public_child(key, 1));
        }
    });
    report("private key as text", || {
        for key in black_box(&keys).iter() {
            black_box(text(key));
        }
    });
    report("private key from text", || {
        for key in black_box(&texts).iter() {
            black_box(parse(key));
        }
    });
}
