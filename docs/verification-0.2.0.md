# LemmaKit 0.2.0 candidate verification

Local run on 2026-12-25 for [proof replay](https://github.com/r0whammer/lemmakit/issues/10)
and [packaged CLI verification](https://github.com/r0whammer/lemmakit/issues/11).

## Candidate and environment

The source was `45d157f072565572678419e4d38db68ffb8bb7b3`. In an isolated
clone, I set the package version to `0.2.0` and ran `cargo check --offline`.
The complete diff changed only LemmaKit's version in Cargo.toml and Cargo.lock.
I committed those changes locally as `a83246c18cc81dd65fd76a2d38ddf1d8b7b7dcb7`
and cloned that commit into a separate clean consumer checkout. The changelog
remained unreleased. Repeat verification on the final release commit if it changes.

Both checkouts used the Linux filesystem on x86-64 Ubuntu 26.04.1 LTS
under WSL2, Nix 2.35.4 and the repository's locked development shell.
The shell supplied Rust and Cargo 1.100.0-nightly (2026-09-16), Python
3.14.6 and Git 2.55.0. The flake pins Charon at
`260ba2c82588291b1f9efaf4f42d7100adc9c6c2` and Aeneas at
`74aabd52f77001cf9eaad51b4f4b867a7dc6b111`.

## Package and installation

Run the following in the source checkout with sibling directories for the
consumer checkout and installation. The package contained 15 files, including
the embedded Lean inspector, manual, contract tests, fixture and license.

```sh
nix --extra-experimental-features 'nix-command flakes' develop --no-update-lock-file
cargo package --locked --offline
sha256sum target/package/lemmakit-0.2.0.crate
cargo install --locked --offline --path target/package/lemmakit-0.2.0 --root ../tools
cargo test --locked --manifest-path target/package/lemmakit-0.2.0/Cargo.toml
```

SHA-256 values identify the local artifacts from this run.

| Artifact | SHA-256 |
| --- | --- |
| Candidate archive | `226661d72bc12859523603372080b2afc594462f90ed46af75a383fcdd106452` |
| Installed executable | `b1aa3bcdc24251f5a4a6c7fee6ea90f46250a5ee6fcf370a7953aae42dacf5f6` |

## Clean consumer checkout

I used the same locked shell in the consumer checkout and copied only
the cached Lake dependency directory into `sample/proofs/.lake/packages`.
All ten dependency checkouts matched their manifest revisions and had
no tracked changes. Lake found 9,031 files already decompressed.
The consumer modules were built locally with Lean 4.35.0 and Lake
5.0.0-src+eb6cafb. Cargo listed the installation as LemmaKit 0.2.0
from the unpacked package, and the executable path check passed.

```sh
set -euo pipefail
export PATH="$PWD/../tools/bin:$PATH"
test "$(realpath "$(command -v lemmakit)")" = "$(realpath ../tools/bin/lemmakit)"
sha256sum ../tools/bin/lemmakit
cargo install --list --root ../tools
test -z "$(git status --porcelain)"
lemmakit --help
lemmakit doctor sample/lemma.json
(cd sample/proofs && lake exe cache get)
for config in sample/lemma.json sample/alternate/check.json; do
    lemmakit validate "$config"
    lemmakit model "$config"
    lemmakit build "$config"
    lemmakit audit "$config"
    lemmakit ledger "$config"
    lemmakit compare "$config" HEAD
    lemmakit compare "$config" v0.1.0
    result=$(lemmakit compare "$config" v0.1.0 --json)
    test "$result" = '[]'
done
python3 tests/proofs.py
test -z "$(git status --porcelain)"
```

## Proof results

Both model freshness checks, Lean builds, compiled audits and ledger
replays passed. The installed CLI reported these guarantees for every
unsigned byte input.

| Property | Compiled theorem | Result |
| --- | --- | --- |
| `counter.upper-limit` | `Bounds.cap_min` | `Bounds.cap n` succeeds with the minimum of n and 10. |
| `quota.minimum` | `Quota.floor_max` | `Quota.floor n` succeeds with the maximum of n and 3. |

Both audits reported exactly `Classical.choice`, `Quot.sound` and `propext`.
The entire sample tree, embedded inspector and flake lock were unchanged
from `v0.1.0` (`1fb161b9b47777d6135049a93f1d1461d1dab69c`).
Both comparisons to HEAD and both comparisons to that release exited 0.
Each JSON comparison to the release returned `[]`. There were no changed
guarantees requiring independent review.

After both replays, `python3 tests/proofs.py` exited 0. Both configurations
validated with an empty PATH. The suite rejected a missing base, stale model,
forbidden proof token, unexpected axiom, missing direct production reference
and stale ledger. In its temporary copy it rewrote the ledger for a weakened
theorem. Text and JSON comparisons both exited 3, and the JSON identified
`counter.upper-limit` with different old and new statements. The consumer
checkout remained clean throughout verification.

## Repository checks

The following passed in the Linux candidate source checkout. Both the
source and unpacked package passed one unit test, five contract tests
and two doctests. The link checker covered eight pages.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
python3 tests/links.py
python3 tests/release.py
```

The four Cargo checks also passed on the original source revision on
Windows x86-64 MSVC with Rust 1.98.1. Both Python checks passed against
that checkout with Windows Python 3.12.10 via `py -3` and Ubuntu Python
3.14.4, including the link check on Windows-generated documentation.
