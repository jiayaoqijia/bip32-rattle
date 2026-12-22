// Copyright 2026 The bip32-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and does each case again with this library.
// The first lines of tests/oracle/src/main.rs say what a line holds.

use bip32::{ChildNumber, DerivationPath, Error, Prefix, XPrv, XPub};

fn value(digit: u8) -> u32 {
    if digit <= b'9' { (digit - b'0') as u32 } else { (digit - b'a' + 10) as u32 }
}

fn unhex(text: &str) -> Vec<u8> {
    let digits = text.as_bytes();
    let mut bytes = Vec::new();
    if text == "-" {
        return bytes;
    }
    let mut i = 0;
    while i + 1 < digits.len() {
        bytes.push((value(digits[i]) << 4 | value(digits[i + 1])) as u8);
        i += 2;
    }
    bytes
}

fn text_of(hex: &str) -> String {
    match String::from_utf8(unhex(hex)) {
        Ok(text) => text,
        Err(_) => String::new(),
    }
}

fn number(text: &[u8]) -> u32 {
    let mut n = 0u32;
    for &digit in text {
        n = n << 4 | value(digit);
    }
    n
}

fn hex_number(n: u32) -> String {
    let digits = b"0123456789abcdef";
    let mut text = Vec::new();
    let mut shift = 28;
    let mut started = false;
    loop {
        let digit = (n >> shift) & 15;
        if digit != 0 || started || shift == 0 {
            started = true;
            text.push(digits[digit as usize]);
        }
        if shift == 0 {
            break;
        }
        shift -= 4;
    }
    String::from_utf8(text).unwrap()
}

fn name(error: Error) -> String {
    match error {
        Error::Base58 => "!Base58".to_string(),
        Error::Bip39 => "!Bip39".to_string(),
        Error::ChildNumber => "!ChildNumber".to_string(),
        Error::Crypto => "!Crypto".to_string(),
        Error::Decode => "!Decode".to_string(),
        Error::Depth => "!Depth".to_string(),
        Error::SeedLength => "!SeedLength".to_string(),
    }
}

fn both(key: &XPrv) -> String {
    match key.public_key() {
        Some(public) => format!("={},{}", key.to_string(Prefix::XPRV), public.to_string(Prefix::XPUB)),
        None => "no public key".to_string(),
    }
}

fn path_of(words: &str) -> DerivationPath {
    let mut path = DerivationPath::new();
    if words == "-" {
        return path;
    }
    for word in words.split(',') {
        path.push(ChildNumber(number(word.as_bytes())));
    }
    path
}

fn answer(words: &[&str]) -> String {
    match words[0] {
        "M" => match XPrv::derive_from_path(&unhex(words[1]), &path_of(words[2])) {
            Ok(key) => both(&key),
            Err(error) => name(error),
        },
        "P" => match XPub::from_str(&text_of(words[1])) {
            Ok(public) => match public.derive_child(ChildNumber(number(words[2].as_bytes()))) {
                Ok(child) => format!("={}", child.to_string(Prefix::XPUB)),
                Err(error) => name(error),
            },
            Err(_) => "can't read the key".to_string(),
        },
        "X" => match XPrv::from_str(&text_of(words[1])) {
            Ok(key) => format!("={}", key.to_string(Prefix::XPRV)),
            Err(error) => name(error),
        },
        "Y" => match XPub::from_str(&text_of(words[1])) {
            Ok(key) => format!("={}", key.to_string(Prefix::XPUB)),
            Err(error) => name(error),
        },
        "C" => match ChildNumber::from_str(&text_of(words[1])) {
            Ok(n) => format!("={}", hex_number(n.0)),
            Err(error) => name(error),
        },
        "D" => match DerivationPath::from_str(&text_of(words[1])) {
            Ok(path) => {
                let mut text = "=".to_string();
                let mut first = true;
                for n in path.as_slice() {
                    if !first {
                        text.push(',');
                    }
                    first = false;
                    text.push_str(&hex_number(n.0));
                }
                text
            }
            Err(error) => name(error),
        },
        _ => "what is this?".to_string(),
    }
}

// How many words of a line are the question.
fn asked(kind: &str) -> usize {
    match kind {
        "M" | "P" => 3,
        _ => 2,
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let cases = match std::fs::read_to_string(&path) {
        Ok(cases) => cases,
        Err(error) => {
            println!("can't read {}: {}", path, error);
            std::process::exit(2);
        }
    };
    let (mut passed, mut failed, mut refused) = (0, 0, 0);
    for line in cases.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        let count = asked(words[0]);
        let expected = words[count..].join(" ");
        let found = answer(&words[..count]);
        if found == expected {
            passed += 1;
        } else {
            failed += 1;
            if failed <= 20 {
                println!("{}\n  here:  {}\n  there: {}", words[..count].join(" "), found, expected);
            }
        }
        if expected.starts_with('!') {
            refused += 1;
        }
    }
    println!("{} of the cases are refused", refused);
    println!("{} passed, {} failed", passed, failed);
    if failed > 0 || passed == 0 {
        std::process::exit(1);
    }
}
