// Copyright 2026 The bip32-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The calls of the benchmark with this library. bench/rust/src/main.rs has them with the Rust crate.
mod api {
    pub use bip32::{XPrv, XPub};
    use bip32::{ChildNumber, Prefix};

    pub fn master(seed: &[u8; 64]) -> XPrv {
        XPrv::new(seed).unwrap()
    }
    pub fn child(key: &XPrv, n: u32) -> XPrv {
        key.derive_child(ChildNumber(n)).unwrap()
    }
    pub fn public(key: &XPrv) -> XPub {
        key.public_key().unwrap()
    }
    pub fn public_child(key: &XPub, n: u32) -> XPub {
        key.derive_child(ChildNumber(n)).unwrap()
    }
    pub fn text(key: &XPrv) -> String {
        key.to_string(Prefix::XPRV)
    }
    pub fn parse(text: &str) -> XPrv {
        XPrv::from_str(text).unwrap()
    }
}

mod times;

fn main() {
    times::all();
}
