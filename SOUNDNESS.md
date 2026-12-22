# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each key is the one that BIP 32 gives**, where [`bip32/specs/Lib.antt`](bip32/specs/Lib.antt) defines BIP 32:

- `XPrv::new` gives the master key of the seed, or `SeedLength` for a seed that isn't 16, 32 or 64 bytes long, or
  `Crypto` if the first half of the HMAC is no secret key.
- `XPrv::derive_child` gives the private child of the key and the number, or `Depth` at depth 255, or `Crypto` if the
  tweak is N or more or the sum is 0.
- `XPub::derive_child` gives the public child, or `Depth`, or `ChildNumber` for a hardened number, or `Crypto` if the
  tweak is N or more or the sum is infinity.
- `XPrv::derive_from_path` gives the key at the path, or the first error on the way.
- `XPrv::public_key` gives the public key with the same attributes.
- `to_string` gives the Base58Check of the 78 bytes of BIP 32, with the version of the prefix.
- `from_str` gives what `parse_private` or `parse_public` say: the checks of the crate, in its order, with its errors.

The definition rests on those of the packages below it: SHA-256, SHA-512 and HMAC as FIPS 180-4 and FIPS 198-1 define
them, RIPEMD-160, Base58Check, and secp256k1 as SEC 1 and SEC 2 define it. Each package has its own proofs.

**The types keep their invariants.** A `SecretKey` is between 1 and N - 1, and a `PublicKey` is on the curve, also after
`add_tweak`.

**The functions never panic, and always end.** No function asks anything of its caller.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved, or not here

| Question | What there is instead |
|:--|:--|
| Does `DerivationPath::from_str` or `ChildNumber::from_str` read a path as the crate does? | They have no contract. The test compares them with the crate on 3,036 texts |
| Does the time depend on a secret? | **Yes, it does.** Multiplying a point branches on the bits of the secret |
| Is a secret gone after use? | No. It isn't wiped, and copies may stay on the stack and in registers |
| Does `XPrv::public_key` always give a key? | It does unless k G were infinity for a k below N, which is well known and not proved here |
| Is the public child of the public key the public key of the private child? | It is what BIP 32 is built on, and follows from the laws of adding points, which aren't proved here. The example checks it, and the test for every key |
| Is the seed random enough? | The caller has to bring it |
| Does the definition say what BIP 32 says? | That is for a reader to judge. The example prints the keys of BIP 32's vector 1, and the test runs the seeds of vectors 1 and 2 |
| Does it behave as the Rust crate does? | The results are the same in 17,769 cases. The contracts say nothing of the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## Where the definition departs from the standard

- **Reading a key follows the crate, not BIP 32.** BIP 32 lists the checks that a reader should make, but not in what
  order, or with what error. The definition has the crate's order and errors: Base58Check, then the length, then four
  letters in front, then the letters `prv` or `pub` and the first byte of the key. Like the crate, it doesn't compare
  the version with the letters, nor check that a key at depth 0 has a parent fingerprint of zeros and number 0.
- **`XPub::from_str` reads a private key too**, and gives its public key, as the crate does.

## What the proofs rest on

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
