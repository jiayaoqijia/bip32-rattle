# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `bip32`

[`bip32`](https://github.com/iqlusioninc/crates/tree/main/bip32) 0.6.1 is copyright (c) 2022-2026 iqlusion, by Tony
Arcieri, under the [Apache License 2.0](licenses/bip32/LICENSE-APACHE) or the [MIT license](licenses/bip32/LICENSE-MIT).
The names of the types, functions and errors in `bip32/src` are the crate's, and so are the texts of the errors, the
eight prefixes and the order of the checks in `from_str`. The code is new. `tests/oracle` and `bench/rust` depend on the
crate, and `cargo` downloads it. No copy of it is in this repository.

## k256-rattle

[k256-rattle](https://github.com/jiayaoqijia/k256-rattle/tree/ee9b8ccbfd0856b18cc72f90080d3d16c2915864) at commit
`ee9b8ccbfd0856b18cc72f90080d3d16c2915864`, by the same author, under GPL-3.0. It names its own sources, among them
evm-rattle and the crate `k256` by the RustCrypto Developers, under the [Apache License
2.0](licenses/k256/LICENSE-APACHE) or the [MIT license](licenses/k256/LICENSE-MIT).

| Files here | Changes |
|:--|:--|
| `word`, `field`, `weierstrass` | None |
| `k256` | `SecretKey::add_tweak` and `PublicKey::add_tweak` in `src/keys.rt` are new, with `tweaked_secret` and `tweaked_public` in `specs/Lib.antt` and their proofs in `proofs/Keys.antt` |
| `sha256` | None. It is `crypto/sha256` of openssl-rattle |
| The frame of `example`, `tests` and `bench`, and of the pages | Adapted |

## openssl-rattle

[openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/331dda2e6a51fffd98bdea25e8156dcd8d9fd769) at commit
`331dda2e6a51fffd98bdea25e8156dcd8d9fd769`, by the same author, under GPL-3.0. It follows OpenSSL, copyright The OpenSSL
Project Authors, under the [Apache License 2.0](licenses/openssl/LICENSE).

| Files here | From there | Changes |
|:--|:--|:--|
| `sha512` | `crypto/sha512` | None |
| `hmac_sha2` | `crypto/hmac_sha2` | The labels of its dependencies in `BUILD.bazel` |
| `sha256` | `crypto/sha256` | None |

## ripemd-rattle

[ripemd-rattle](https://github.com/jiayaoqijia/ripemd-rattle/tree/4527abeec05a32c1e36158e20ae25006d27b0815) at commit
`4527abeec05a32c1e36158e20ae25006d27b0815`, by the same author, under GPL-3.0. The folder `ripemd` is unchanged. Its
interface follows the RustCrypto crate `ripemd`, under the [Apache License 2.0](licenses/ripemd/LICENSE-APACHE) or the
[MIT license](licenses/ripemd/LICENSE-MIT), and its algorithm is that of Hans Dobbertin, Antoon Bosselaers and Bart
Preneel, *RIPEMD-160: A Strengthened Version of RIPEMD*, 1996.

## bs58-rattle

[bs58-rattle](https://github.com/jiayaoqijia/bs58-rattle/tree/0d062e51cac48c3aa7c715f6b856bf10e7f70557) at commit
`0d062e51cac48c3aa7c715f6b856bf10e7f70557`, by the same author, under GPL-3.0. Its interface follows the crate `bs58`,
copyright (c) 2016 The roaring-rs developers, under the [Apache License 2.0](licenses/bs58/LICENSE-APACHE) or the [MIT
license](licenses/bs58/LICENSE-MIT).

| Files here | Changes |
|:--|:--|
| `bs58` | `check_string` in `src/encode.rt` and `check_vec` in `src/decode.rt` are new: Base58Check with the Bitcoin alphabet, in one call each |

## Standards

`bip32/specs/Lib.antt` writes the rules of [BIP 32](https://github.com/bitcoin/bips/blob/master/bip-0032.mediawiki), by
Pieter Wuille, which is under the 2-clause BSD license. Its text isn't copied. The seeds of test vectors 1 and 2 in
`example` and `tests/oracle` are from it.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
