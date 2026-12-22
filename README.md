<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">bip32-rattle</h1>

<p align="center">
  <strong>Hierarchical deterministic keys of BIP 32 on secp256k1, derived and written as the standard says, with proofs</strong>
  <br />
  With the interface of the Rust crate <a href="https://github.com/iqlusioninc/crates/tree/main/bip32"><code>bip32</code></a>, in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20bip32%200.6.1-17%2C769%20cases-blue" alt="tested against bip32 0.6.1: 17,769 cases" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice. Don't keep real funds with it.

> [!IMPORTANT]
> - **Tested and not proved:** reading a path such as `m/44'/0'/0'` or a child number such as `44'` from text. Every
>   other function is proved.
> - **Also tested only:** that a public key's child is the public key of the private key's child, which is what
>   watch-only wallets rest on. Each of the two is proved to be what BIP 32 defines, but that they agree needs the
>   group law of the curve, which isn't proved here.
> - **Not constant time.** Multiplying points branches on the bits of the secret key, so whoever can measure the time may
>   learn the key, and a secret isn't wiped after use. Don't use it for keys that hold money.
> - **Missing:** keys of other curves, `Mnemonic` and seeds from BIP 39, `ExtendedKey`, `Prefix::from_parts`, and
>   `Display` and `FromStr` for keys. [The list](#what-is-missing).

BIP 32 makes a tree of keys from one seed. The master key is the HMAC-SHA512 of the seed under the key "Bitcoin seed":
its first half is the secret key, and its second half the chain code. A child of a private key is the parent's secret
plus the first half of an HMAC of the parent's public key, or for a hardened child of its secret, and the child's number,
under the chain code. A public key has the same children, but only the normal ones, as points. A key is written as 78
bytes in Base58Check: a version that gives the four letters in front, such as `xprv` or `xpub`, then the depth, the
fingerprint of the parent, the child number, the chain code and the key. This library derives and writes keys with the
types and methods of the Rust crate, and proves that each result is the one that a definition of BIP 32 gives.

```rust
use bip32::{ChildNumber, Prefix, XPrv};

let seed: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
let master = XPrv::new(&seed)?;
let child = master.derive_child(ChildNumber::new(0, true)?)?;        // m/0'
let public = child.public_key().unwrap();                              // its xpub
let grandchild = public.derive_child(ChildNumber(1))?;                // m/0'/1, from the public key alone
assert!(grandchild.to_string(Prefix::XPUB)
    == child.derive_child(ChildNumber(1))?.public_key().unwrap().to_string(Prefix::XPUB));
let text = master.to_string(Prefix::XPRV);                            // "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2..."
assert!(XPrv::from_str(&text)?.to_string(Prefix::XPRV) == text);
```

| Claim | Basis |
|:--|:--|
| The master key, every private and public child, and every key at a path, is the key that the definition of BIP 32 gives | **Proved**, for every seed, key and child number |
| A key is written in the 78 bytes and the Base58Check of BIP 32, and read back from them, with the checks of the crate | **Proved**, for every key and every text |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same keys, texts and errors as the Rust crate in 17,769 cases, among them the seeds of BIP 32's test vectors 1 and 2 | **Tested** |
| It takes between 0.02 and 3.4 times as long as the Rust crate, depending on the call | **Measured**, on one machine |

**Related work.** Neither Rattle's library nor [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36)
has BIP 32. This library builds on four ports by the same author: [k256-rattle](https://github.com/jiayaoqijia/k256-rattle)
for the curve, [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle) for SHA-256 and HMAC-SHA512,
[ripemd-rattle](https://github.com/jiayaoqijia/ripemd-rattle) for RIPEMD-160 and
[bs58-rattle](https://github.com/jiayaoqijia/bs58-rattle) for Base58Check, each with its proofs.

## Features

- **The interface of `bip32` 0.6.1** for its main use: `XPrv` and `XPub` with `new`, `derive_from_path`,
  `derive_child`, `public_key`, `attrs`, `fingerprint`, `to_bytes`, `to_string` and `from_str`, and `ChildNumber`,
  `DerivationPath`, `ExtendedKeyAttrs`, `Prefix` and `Error`.
- **Keys on secp256k1**, as `bip32::XPrv` and `bip32::XPub` are in the crate with its default features.
- **All eight prefixes** of the crate: `xprv`, `xpub`, `tprv`, `tpub`, `yprv`, `ypub`, `zprv` and `zpub`.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then this block checks every proof, and runs the example, the tests and the benchmarks:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/bip32-rattle.git
cd bip32-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt

# The same benchmark here and with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. Those of
this repository take some minutes more. The example prints the keys of BIP 32's first test vector:

```
m:          xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi
m/0'        xprv9uHRZZhk6KAJC1avXpDAp4MDc3sQKNxDiPvvkX8Br5ngLNv1TxvUxt4cV1rGL5hj6KCesnDYUhd7oWgT11eZG7XnxHrnYeSvkzY7d2bhkJ7
m/0' (pub)  xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw
m/0'/1 pub  xpub6ASuArnXKPbfEwhqN6e3mwBcDTgzisQN1wXN9BJcM47sSikHjJf3UFHKkNAWbWMiGj7Wf5uMash7SyYq527Hqck2AxYysAA7xmALppuCkwQ
a public key has no hardened children
a seed of 15 bytes is refused
account m/44'/0'/0': xprv9yDtBMDXyMPDBEyJwf1yK8zxFEnDZ5xCJseGGwdAcie84qUbT5BwmWxt3uQMUgjRp7Qi2zoKiqLVsbLZFYzbboDPhnX8pRHCdkzeYQ8YtPn
```

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "bip32_rattle")
local_path_override(module_name = "bip32_rattle", path = "../bip32-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@bip32_rattle//bip32",
        "@bip32_rattle//k256",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of BIP 32, [`bip32/specs/Lib.antt`](bip32/specs/Lib.antt), which follows [the
standard](https://github.com/bitcoin/bips/blob/master/bip-0032.mediawiki). This is the heart of it:

```
master seed = cond (seed_fits (length seed)) (master_of (hmac512 bitcoin_seed seed)) (Err SeedLength)
master_of I = elim (secret_key (take 32 I)) [
    | none ↦ Err Crypto
    | some k ↦ Ok (private k (attrs 0 (replicate 4 0) 0 (take 32 (drop 32 I)))) ]

private_data x i P = cond (hardened i) (0 ∷ ser256 x.secret) (compressed P) ++ ser32 i
derive_private x i = cond (ltb x.about.depth 255)
    (elim (public_key x.secret) [
      | none ↦ Err Crypto
      | some P ↦ private_child x i P (hmac512 x.about.chain (private_data x i P)) ])
    (Err Depth)
private_child x i P I = elim (tweaked_secret x.secret (of_big_endian (take 32 I))) [
    | none ↦ Err Crypto
    | some k ↦ Ok (private k (attrs (x.about.depth + 1) (fingerprint P) i (take 32 (drop 32 I)))) ]

derive_public x i = cond (ltb x.about.depth 255)
    (cond (hardened i) (Err ChildNumber) (public_child x i (hmac512 x.about.chain (compressed x.point ++ ser32 i))))
    (Err Depth)

fingerprint P = take 4 (ripemd160 (sha256 (compressed P)))
serialized version a key = ser32 version ++ (a.depth ∷ (a.parent ++ (ser32 a.child ++ (a.chain ++ key))))
private_text version x = encode bitcoin (checked (Enabled none) (serialized version x.about (0 ∷ ser256 x.secret)))
```

`tweaked_secret k t` is `t + k` modulo N, or nothing if `t` is N or more or the sum is 0, and `tweaked_public P t` is
the point `t G + P`, or nothing if `t` is N or more or the sum is infinity. `hmac`, `sha256`, `ripemd160`, `encode`,
`compressed`, `public_key` and the curve come from the definitions of the packages below, which follow FIPS 180-4, FIPS
198-1, RIPEMD-160, Base58Check and SEC 1 and 2.

```mermaid
flowchart LR
    src["<b>bip32/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>bip32/specs</b><br/>BIP 32 as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>bip32/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `XPrv::new` | Its result is `master seed`: an error for a seed that isn't 16, 32 or 64 bytes long, and for the very rare seed whose key would be 0, or N or more |
| `XPrv::derive_child` | `derive_private key child`, with the cases of the standard: depth 255, and a tweak that is N or more or gives 0 |
| `XPub::derive_child` | `derive_public key child`, with an error for a hardened child |
| `XPrv::derive_from_path` | `from_path seed path`: the master key, and each child in turn |
| `XPrv::public_key` | `neuter key`: the same attributes, with the point of the secret |
| `XPrv::to_string`, `XPub::to_string` | The Base58Check of the 78 bytes, with the version of the prefix |
| `XPrv::from_str`, `XPub::from_str` | `parse_private text`, `parse_public text`: every check of the crate, in its order, with its errors |
| `XPub::fingerprint`, `to_bytes`, `ChildNumber::new`, `is_hardened`, `index`, `to_bytes`, `from_bytes` | What their names say, in the words of the definition |

So a key is right at every depth, and also when it isn't the expected one: the proofs cover the rare cases where the
standard says to go on to the next child, by the error that tells the caller to do that. Writing a key and reading it
back gives it again, since both are proved against the same bytes. The [example](example/src/main.rt) has a contract of
its own, that `account(seed)` is the key at `m/44'/0'/0'`.

RustSec has no advisory for `bip32`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare the definition with the standard, and read the contracts of the functions that you use.
- **The definitions below it**: of SHA-256, SHA-512 and HMAC, of RIPEMD-160, of Base58Check and of the curve, each in
  its own package here, with its own proofs.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about time or secrets.** A secret key isn't wiped after use, and the time of a derivation
depends on it. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Package | Code | Contracts and specification | Proofs | From |
|:--|--:|--:|--:|:--|
| `bip32` | 500 | 222 | 224 | New |
| `k256` | 442 | 218 | 794 | k256-rattle, with `add_tweak` for both keys |
| `bs58` | 575 | 326 | 2939 | bs58-rattle, with `check_string` and `check_vec` |
| `ripemd` | 411 | 199 | 1049 | ripemd-rattle |
| `sha256`, `sha512`, `hmac_sha2` | 659 | 429 | 2282 | openssl-rattle |
| `weierstrass`, `field`, `word` | 1215 | 417 | 3491 | k256-rattle |

The tactic proved most of `bip32` by itself. The work went into the three functions that derive and write a key: the
bytes that go into the HMAC are built in a `Vec` in two or three steps, so each step has to be traced to the words of
the definition, and the result has to be split on the case where the tweak gives no key. The new `add_tweak` of a public
key needed the proof that `t G + P` is on the curve, from k256-rattle's lemmas.

## Design

```mermaid
flowchart LR
    seed["seed"] --> hmac["<b>HMAC-SHA512</b><br/>under &quot;Bitcoin seed&quot;"]
    hmac --> master["<b>XPrv</b><br/>secret, chain code, depth 0"]
    master --> child["<b>derive_child</b><br/>HMAC of the parent and the number"]
    child --> tweak["<b>add_tweak</b><br/>k + t mod N, or P + t G"]
    tweak --> key["child key, depth + 1"]
    key --> child
    key --> text["<b>to_string</b><br/>78 bytes in Base58Check"]
    text --> parse["<b>from_str</b><br/>the same key"]
    tweak -- "t ≥ N, or 0" --> error["Error::Crypto"]
    child -- "depth 255, or hardened from a public key" --> error2["Error"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class hmac,master,child,tweak,text,parse step
    class key done
    class error,error2 bad
```

[`extended_key.rt`](bip32/src/extended_key.rt) has the two key types and the helpers that cut the 64 bytes of an HMAC
and the 78 bytes of a key into parts. An `XPrv` holds a secret key of `k256`, which keeps its scalar between 1 and N - 1,
and an `XPub` a point of `k256`, which is on the curve, so no program can hold a key that isn't one. The arithmetic
modulo N and on points comes from `k256` and the packages below it, with their proofs. The order of the checks in
`from_str` is the crate's, so that a text gets the same error here as there.

## API

| Part | Available |
|:--|:--|
| `XPrv` | `new`, `derive_from_path`, `derive_child`, `private_key`, `public_key`, `attrs`, `to_bytes`, `to_string`, `from_str` |
| `XPub` | `new`, `derive_child`, `public_key`, `attrs`, `fingerprint`, `to_bytes`, `to_string`, `from_str` |
| `ChildNumber` | The field `0`, `new`, `from_bytes`, `to_bytes`, `index`, `is_hardened`, `from_str`, `From<u32>`, `HARDENED_FLAG` |
| `DerivationPath` | `new`, `as_slice`, `len`, `is_empty`, `push`, `from_str` |
| `ExtendedKeyAttrs` | `depth`, `parent_fingerprint`, `child_number`, `chain_code` |
| `Prefix` | `XPRV`, `XPUB`, `TPRV`, `TPUB`, `YPRV`, `YPUB`, `ZPRV`, `ZPUB`, `chars`, `version`, `to_bytes`, `is_private`, `is_public` |
| `Error` | `Base58`, `Bip39`, `ChildNumber`, `Crypto`, `Decode`, `Depth`, `SeedLength`, and `Display` with the crate's texts |

### What is missing

- Keys of other curves: the crate is generic over `PrivateKey` and `PublicKey`, and has keys of `secp256k1`, `k256`
  and `p256`. Here there are only those of `k256`.
- `Mnemonic`, `Language` and `Seed`, which the crate has with its feature `bip39`.
- `ExtendedKey`, `KeyFingerprint`, `Prefix::from_parts` and `Prefix::from_bytes`, `ChildNumber::is_private`, and
  `Display` of a path or a child number.
- `FromStr` and `Display` as traits. `from_str` and `to_string` are methods.
- A `no_std` build, and the crate's `Zeroizing` of texts.

### What differs

- `XPrv::public_key` gives an `Option`. It is always `Some`, but that rests on a fact about the curve that isn't proved
  here.
- `XPrv::to_string` gives a `String`. The crate wraps it in `Zeroizing`.
- `XPub::derive_child` and the other `derive_child` take a `ChildNumber` by value, as in the crate, and `ChildNumber`'s
  `0` is a plain `u32`.
- Reading a path or a child number is tested, not proved.

## Use it with an AI model

[`skills/bip32-rattle`](skills/bip32-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/bip32-rattle
/plugin install bip32-rattle@bip32-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/bip32-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Derive the receiving addresses' keys at `m/84'/0'/0'/0/i` from a seed, and prove that each is BIP 32's key at that
> path.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`bip32/src`](bip32/src) | The code, with its contracts |
| [`bip32/specs`](bip32/specs) | BIP 32 as a definition, and lemmas |
| [`bip32/proofs`](bip32/proofs) | The proofs |
| [`k256`](k256), [`weierstrass`](weierstrass), [`field`](field), [`word`](word) | The curve secp256k1, and the numbers below it, from k256-rattle |
| [`sha256`](sha256), [`sha512`](sha512), [`hmac_sha2`](hmac_sha2) | The hashes and HMAC, from openssl-rattle |
| [`ripemd`](ripemd), [`bs58`](bs58) | RIPEMD-160 and Base58Check, from ripemd-rattle and bs58-rattle |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program goes through 17,769 cases, and compares each with what the Rust crate 0.6.1 gives, keys, texts and
the kind of error alike. They are the master keys of the seeds of BIP 32's test vectors 1 and 2 and of 600 random
seeds, of 16, 32 and 64 bytes and of the lengths around them, each with a path of up to four random children, hardened
and not, among them 0, 2³¹ - 1, 2³¹ and 2³² - 1; paths of 255 to 257 children, where the depth runs out; four public
children of each key; the keys in six prefixes, read back as private and as public keys, and also with a character
changed, put in or taken out, or cut off; random texts; and 1,525 child numbers and 1,511 paths as text, with marks and
signs in odd places. 12,744 of the cases are refused by both. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>15 planted bugs, and the build refused each</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

| Function | Bug | Open goal |
|:--|:--|:--|
| `XPrv::new` | Allows a seed of 15 bytes | `returns` |
| `XPrv::new` | Keys the HMAC with "Bitcoin Seed" | `returns` |
| `master_of` | Takes the chain code from the first half of the HMAC | `returns` |
| `XPrv::derive_child` | Allows a child at depth 255 | `returns` |
| `XPub::derive_child` | Allows a child at depth 255 | `returns` |
| `XPrv::derive_from_path` | Gives the parent when a child fails | `returns` |
| `encode_text`, under `to_string` | Leaves the depth out | `returns` |
| `encode_text`, under `to_string` | Writes the chain code before the child number | `returns` |
| `bytes_of`, under `from_str` | Allows 79 bytes | `returns` |
| `private_of`, under `from_str` | Allows a 1 before the secret | `returns` |
| `public_of`, under `from_str` | Reads the point one byte early | `returns` |
| `attrs_of`, under `from_str` | Reads the chain code one byte early | `returns` |
| `letter_at`, under `from_str` | Refuses the letter Z | `returns` |
| `ChildNumber::new` | Allows 2³¹ | `returns`, and an overflow |
| `ChildNumber::is_hardened` | Misses 2³¹ | `returns` |

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `bip32` 0.6.1, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the last
column lets Rust do that too.

| Case | This port | Rust | Rust, AVX2 |
|:--|--:|--:|--:|
| Master key from a seed of 64 bytes | 2.3 µs | 123.2 µs | 122.8 µs |
| Hardened child of a private key | 249.3 µs | 125.2 µs | 75.5 µs |
| Normal child of a private key | 256.6 µs | 126.8 µs | 76.1 µs |
| Child of a public key | 252.6 µs | 109.3 µs | 100.4 µs |
| A private key as text | 3.7 µs | 13.7 µs | 13.5 µs |
| A private key from text | 2.4 µs | 129.0 µs | 120.7 µs |

The best of three runs, on one x86-64 machine with AVX2 that other work shared, with the commands of the
[quickstart](#quickstart). The crate's private key holds its public key too, and computes it as soon as a key is made,
from a seed or from text. Here it is computed when it is needed, so making a key is fast and deriving a child, which
needs the parent's public key, takes the time of a multiplication of a point. Those of `k256` here take about twice as
long as the crate's.

## FAQ

### Why does `derive_child` sometimes give `Error::Crypto`?

BIP 32 says that a child doesn't exist if its tweak is N or more, or if the key that it gives is 0 or infinity, and that
one goes on to the next number then. That happens for about one number in 2¹²⁷. The definition has the case, and the
proofs show that it is the only one where `derive_child` gives `Crypto`, beside depth 255 and hardened public children.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet. Its time depends on the
secret keys, and it doesn't wipe them.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `bip32` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //bip32:bip32.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/bip32-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

bip32-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`bip32`](https://github.com/iqlusioninc/crates/tree/main/bip32) by Tony Arcieri and iqlusion,
which is under the Apache-2.0 or the MIT license. Neither has a part in this library. The curve, the hashes, RIPEMD-160
and Base58Check come from ports by the same author, and through them from OpenSSL, under the Apache License 2.0.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
