// Copyright 2026 The bip32-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `bip32` 0.6.1 does with many inputs, for the vector test.
//!
//! It takes the path of the file. Each line is one case, and its words are separated by spaces. Bytes and texts are in
//! hex, and `-` stands for none. A result is `=` with what came out, or `!` with the name of the error:
//!
//! - `M seed path result`: the key at the path from the master key of the seed, as xprv and xpub text.
//! - `P xpub child result`: the public child of a public key, as xpub text.
//! - `X text result`: reading an extended private key, written again as xprv text.
//! - `Y text result`: reading an extended public key, written again as xpub text.
//! - `C text result`: reading a child number.
//! - `D text result`: reading a path, as its child numbers joined by commas.
//!
//! A path in `M` lines is child numbers in hex, joined by commas, or `-`.

use bip32::{ChildNumber, DerivationPath, Error, Prefix, XPrv, XPub};
use std::fmt::Write;
use std::str::FromStr;

/// Numbers that are the same in every run (SplitMix64).
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ z >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ z >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ z >> 31
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }

    fn child(&mut self) -> u32 {
        match self.below(6) {
            0 => 0,
            1 => 0x7fff_ffff,
            2 => 0x8000_0000,
            3 => 0xffff_ffff,
            4 => self.next() as u32 & 0x7fff_ffff,
            _ => self.next() as u32 | 0x8000_0000,
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".to_string();
    }
    let mut text = String::new();
    for byte in bytes {
        write!(text, "{:02x}", byte).unwrap();
    }
    text
}

fn name(error: Error) -> String {
    format!("!{:?}", error)
}

fn path_words(path: &[u32]) -> String {
    if path.is_empty() {
        return "-".to_string();
    }
    path.iter().map(|n| format!("{:x}", n)).collect::<Vec<_>>().join(",")
}

fn derived(seed: &[u8], path: &[u32]) -> Result<XPrv, Error> {
    let mut key = XPrv::new(seed)?;
    for &n in path {
        key = key.derive_child(ChildNumber(n))?;
    }
    Ok(key)
}

fn both(key: &XPrv) -> String {
    format!("={},{}", key.to_string(Prefix::XPRV).as_str(), key.public_key().to_string(Prefix::XPUB))
}

/// Base58 texts with a mistake: a character changed, one put in or taken out, or cut off.
fn spoiled(numbers: &mut Numbers, text: &str) -> String {
    const CHARACTERS: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz0OIl+/";
    let mut bytes = text.as_bytes().to_vec();
    let at = numbers.below(bytes.len().max(1));
    match numbers.below(5) {
        0 if !bytes.is_empty() => bytes[at] = CHARACTERS[numbers.below(CHARACTERS.len())],
        1 => bytes.insert(at, CHARACTERS[numbers.below(58)]),
        2 if !bytes.is_empty() => {
            bytes.remove(at);
        }
        3 => bytes.truncate(at),
        _ => {}
    }
    String::from_utf8(bytes).unwrap()
}

fn main() {
    let file = std::env::args().nth(1).expect("name the file to write");
    if let Some(folder) = std::path::Path::new(&file).parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    let mut numbers = Numbers(20261223);
    let mut out = String::new();
    let mut privates: Vec<XPrv> = Vec::new();

    // The vectors of BIP 32 have these seeds.
    let mut seeds: Vec<Vec<u8>> = vec![
        (0u8..16).collect(),
        (0..64).map(|i| 255 - 3 * i as u8).collect(),
    ];
    for _ in 0..600 {
        let size = [16, 32, 64, 64, 32, 16, 0, 15, 17, 31, 33, 63, 65][numbers.below(13)];
        seeds.push(numbers.bytes(size));
    }
    for seed in &seeds {
        let length = numbers.below(5);
        let path: Vec<u32> = (0..length).map(|_| numbers.child()).collect();
        let result = match derived(seed, &path) {
            Ok(key) => {
                privates.push(key.clone());
                both(&key)
            }
            Err(error) => name(error),
        };
        writeln!(out, "M {} {} {}", hex(seed), path_words(&path), result).unwrap();
    }
    // A key of depth 255 has no children.
    for i in 0..3 {
        let path: Vec<u32> = (0..255 + i).map(|n| n as u32).collect();
        let result = match derived(&seeds[0], &path) {
            Ok(key) => both(&key),
            Err(error) => name(error),
        };
        writeln!(out, "M {} {} {}", hex(&seeds[0]), path_words(&path), result).unwrap();
    }

    let mut texts: Vec<String> = Vec::new();
    for key in &privates {
        let public = key.public_key();
        for _ in 0..4 {
            let n = numbers.child();
            let result = match public.derive_child(ChildNumber(n)) {
                Ok(child) => format!("={}", child.to_string(Prefix::XPUB)),
                Err(error) => name(error),
            };
            writeln!(out, "P {} {:x} {}", hex(public.to_string(Prefix::XPUB).as_bytes()), n, result).unwrap();
        }
        for prefix in [Prefix::XPRV, Prefix::TPRV, Prefix::ZPRV] {
            texts.push(key.to_string(prefix).to_string());
        }
        for prefix in [Prefix::XPUB, Prefix::TPUB, Prefix::YPUB] {
            texts.push(public.to_string(prefix));
        }
    }
    let mut all = texts.clone();
    for text in &texts {
        for _ in 0..3 {
            all.push(spoiled(&mut numbers, text));
        }
    }
    for _ in 0..200 {
        let size = numbers.below(120);
        let text: String = (0..size).map(|_| b"123456789ABCxyzprvub"[numbers.below(20)] as char).collect();
        all.push(text);
    }
    for text in &all {
        let private = match XPrv::from_str(text) {
            Ok(key) => format!("={}", key.to_string(Prefix::XPRV).as_str()),
            Err(error) => name(error),
        };
        writeln!(out, "X {} {}", hex(text.as_bytes()), private).unwrap();
        let public = match XPub::from_str(text) {
            Ok(key) => format!("={}", key.to_string(Prefix::XPUB)),
            Err(error) => name(error),
        };
        writeln!(out, "Y {} {}", hex(text.as_bytes()), public).unwrap();
    }

    let mut children: Vec<String> = vec![
        "0", "1", "42", "42'", "42h", "2147483647", "2147483647'", "2147483648", "4294967295", "4294967296", "+5",
        "+", "-1", "", "'", "h", "1''", "1h'", "01", "007h", "99999999999", "1 ", " 1", "0x10", "1H",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    for _ in 0..1500 {
        let size = numbers.below(12);
        children.push((0..size).map(|_| b"0123456789'h+-x"[numbers.below(15)] as char).collect());
    }
    for text in &children {
        let result = match ChildNumber::from_str(text) {
            Ok(n) => format!("={:x}", n.0),
            Err(error) => name(error),
        };
        writeln!(out, "C {} {}", hex(text.as_bytes()), result).unwrap();
    }
    let mut paths: Vec<String> = vec!["m", "m/", "", "M", "m/0", "m/0'/1/2h", "m//0", "m/0/", "/0", "mm/0", "m/44'/0'/0'/0/0"]
        .into_iter()
        .map(String::from)
        .collect();
    for _ in 0..1500 {
        let size = numbers.below(20);
        let mut text = if numbers.below(8) == 0 { String::new() } else { "m".to_string() };
        text.extend((0..size).map(|_| b"0123456789'h/+/m"[numbers.below(16)] as char));
        paths.push(text);
    }
    for text in &paths {
        let result = match DerivationPath::from_str(text) {
            Ok(path) => {
                let words: Vec<String> = path.iter().map(|n| format!("{:x}", n.0)).collect();
                format!("={}", words.join(","))
            }
            Err(error) => name(error),
        };
        writeln!(out, "D {} {}", hex(text.as_bytes()), result).unwrap();
    }
    std::fs::write(&file, &out).unwrap();
    println!("{} cases", out.lines().count());
}
