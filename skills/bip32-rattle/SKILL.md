---
name: bip32-rattle
description: "Use bip32-rattle, BIP 32 hierarchical deterministic keys on secp256k1 (the crate bip32 0.6.1) with proofs for Rattle. Use when Rattle code (.rt files) uses `bip32::XPrv`, `XPub`, `ChildNumber` or `DerivationPath`, has to make a master key from a seed, derive private or public child keys or keys at a path, or write or read xprv and xpub texts, when porting Rust code that uses the `bip32` crate, or when a proof has to say that a key is the one BIP 32 gives. For research only: never with real funds."
license: GPL-3.0-only
---

# bip32-rattle

BIP 32 with the interface of the Rust crate `bip32` 0.6.1, on secp256k1. Its contracts are proved: the master key, each
child and each key at a path is the key that a definition of BIP 32 gives, and texts are written and read as the 78
bytes of BIP 32 in Base58Check.

It is research code, not audited, and its time depends on the secret keys. Don't use it with real funds.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `bip32-rattle`. If there is none, clone `https://github.com/jiayaoqijia/bip32-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "bip32_rattle")
   local_path_override(module_name = "bip32_rattle", path = "../bip32-rattle")
   ```

3. Add `"@bip32_rattle//bip32"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`, and
   `"@bip32_rattle//k256"` if the code names `SecretKey` or `PublicKey`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use bip32::{ChildNumber, DerivationPath, Error, Prefix, XPrv, XPub};

let master = XPrv::new(&seed)?;                                   // a seed of 16, 32 or 64 bytes
let account = master.derive_child(ChildNumber::new(0, true)?)?;    // m/0'
let public: XPub = account.public_key().unwrap();                  // an Option here, always Some
let child = public.derive_child(ChildNumber(1))?;                  // m/0'/1, normal numbers only
let text = account.to_string(Prefix::XPRV);                        // "xprv..."
let back = XPrv::from_str(&text)?;

let mut path = DerivationPath::new();
path.push(ChildNumber(0x8000002c));                                // 44'
let key = XPrv::derive_from_path(&seed, &path)?;
```

- A hardened number is `ChildNumber(i + 0x80000000)`, or `ChildNumber::new(i, true)` for `i` below 2³¹.
- `from_str` and `to_string` are methods, not the traits `FromStr` and `Display`.
- `DerivationPath::from_str("m/44'/0'/0'")` and `ChildNumber::from_str` are there, but tested only: no contract.
- Missing: other curves, `Mnemonic` and seeds of BIP 39, `ExtendedKey`, `Prefix::from_parts`.
- Errors: `SeedLength`, `Depth` at depth 255, `ChildNumber` for a hardened child of a public key, `Crypto` when BIP 32
  says the child doesn't exist (go on to the next number), `Base58` and `Decode` for texts.

## Prove with it

`Rattle.bip32.specs` has the words:

| Word | Meaning |
|:--|:--|
| `master seed` | The master key of BIP 32, or `Err SeedLength` or `Err Crypto` |
| `derive_private x i`, `derive_public x i` | CKDpriv and CKDpub, with their errors |
| `from_path seed path` | The master key, then each child in turn |
| `neuter x` | The public key with the same attributes |
| `private_text version x`, `public_text version x` | The text of a key |
| `parse_private text`, `parse_public text` | What `from_str` gives |
| `Private`, `Public`, `Attrs` | A key's model: `secret` or `point`, and `about` with `depth`, `parent`, `child`, `chain` |
| `hardened i`, `fingerprint P`, `ser32`, `ser256`, `hmac512` | The words of the standard |

| After | The fact is |
|:--|:--|
| `XPrv::new(&seed)` gives `r` | `r ≡ master seed.now` |
| `key.derive_child(c)` gives `r` | `r ≡ derive_private key.now c.field-0` |
| `XPrv::derive_from_path(&seed, &path)` gives `r` | `r ≡ from_path seed.now path.now`, where a path's model is its list of numbers |
| `key.to_string(prefix)` gives `s` | `s ≡ private_text prefix.version key.now` |

A contract for a key at a path, which the example proves by the tactic alone:

```rattle
#[total]
pub fn account(seed: &[u8]) -> Result<XPrv, Error>
    ensures { result ≡ from_path seed.now [ 2147483692, 2147483648, 2147483648 ] }
```

with `ghost { from Rattle.bip32.specs use from_path };` at the top of the file.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
