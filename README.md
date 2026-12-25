<p align="center">
  <a href="https://r0whammer.github.io/lemmakit/"><img src="https://r0whammer.github.io/lemmakit/assets/inspector.png" width="160" height="160" alt="Lemma the lemur inspecting you through a magnifying glass"></a>
</p>

# LemmaKit

[![crates.io](https://img.shields.io/crates/v/lemmakit.svg)](https://crates.io/crates/lemmakit)
[![docs.rs](https://docs.rs/lemmakit/badge.svg)](https://docs.rs/lemmakit/)
[![Development manual](https://img.shields.io/badge/docs-main-2563eb)](https://r0whammer.github.io/lemmakit/)
[![GitHub Releases](https://img.shields.io/badge/GitHub-releases-24292f)](https://github.com/r0whammer/lemmakit/releases)

LemmaKit is a Rust library and command-line tool for keeping Lean proofs
in sync with the Rust functions they describe. It helps you answer two
questions during code review. **Does the proof still apply to today's
code? Did the guarantee change?**

## Why use LemmaKit with Charon and Aeneas?

Charon extracts Rust into an intermediate representation. Aeneas translates
it into Lean. You write the specification and proof, and Lean checks the
proof. LemmaKit automates the checks that connect those steps across commits.

- **Freshness.** Regenerate the model and catch a Rust change that left the
  checked-in Lean code behind.
- **Coverage.** Track each public rule by a stable property ID, with its
  assumptions and theorem or an explicitly documented gap.
- **Proof audit.** Check that the compiled theorem mentions the expected
  generated function and uses only the allowed axioms.
- **Review.** Compare the recorded statements, assumptions and coverage
  with a Git revision, even after someone regenerates the ledger.

For example, the [counter proof](https://github.com/r0whammer/lemmakit/blob/main/sample/proofs/Bounds.lean) says that
[`cap(n)`](https://github.com/r0whammer/lemmakit/blob/main/sample/src/lib.rs) succeeds and returns exactly `min(n, 10)`.
A proof that `cap(n) = cap(n)` also passes Lean, but says nothing about the
limit. LemmaKit flags that statement change against the original
[ledger](https://github.com/r0whammer/lemmakit/blob/main/sample/ledger.json). A reviewer decides whether the new claim is
adequate. The [alternate workspace](https://github.com/r0whammer/lemmakit/blob/main/sample/alternate/check.json) shows
how to configure a different rule.

## Start here

[Quickstart](https://r0whammer.github.io/lemmakit/lemmakit/#quickstart) ·
[Worked example](https://r0whammer.github.io/lemmakit/lemmakit/#worked-example) ·
[Proof audit](https://r0whammer.github.io/lemmakit/lemmakit/#audit-semantics) ·
[0.2.0 roadmap](https://github.com/r0whammer/lemmakit/blob/main/ROADMAP.md)

LemmaKit is experimental. The Rust library can validate inventories and
compare saved ledgers without Lean. Full proof replay also needs Charon,
Aeneas, Lean and Lake. The [repository](https://github.com/r0whammer/lemmakit)
contains a pinned Nix environment and two example projects.

### Install a release

Install the latest CLI from [crates.io](https://crates.io/crates/lemmakit)
with stable Rust and Cargo.

```sh
cargo install --locked lemmakit
lemmakit --help
```

To use the library, run `cargo add lemmakit` in your Rust project.
[docs.rs](https://docs.rs/lemmakit/) hosts the API and manual for published
versions. The [development manual](https://r0whammer.github.io/lemmakit/)
tracks checked changes on `main`.

### Work from source and replay the examples

Clone the repository for the proof tools and examples. To reproduce a
release, check out its tag before building. Use stable Rust for the Rust tests.

```sh
git clone https://github.com/r0whammer/lemmakit.git
cd lemmakit
cargo test --locked
cargo doc --locked --no-deps --open
```

For real replay on x86-64 Linux or Ubuntu under WSL2, install Git and Nix
and run from a clone on the Linux filesystem.

```sh
nix --extra-experimental-features 'nix-command flakes' develop --no-update-lock-file
cargo install --locked --path . --root "$PWD/target/tools"
export PATH="$PWD/target/tools/bin:$PATH"
lemmakit doctor sample/lemma.json
(cd sample/proofs && lake exe cache get)
lemmakit ledger sample/lemma.json
lemmakit compare sample/lemma.json HEAD
```

The [online manual](https://r0whammer.github.io/lemmakit/) covers regeneration, configuration, CI, upgrades
and review. The static entry point is `target/doc/lemmakit/index.html`.
Pin a full Git commit SHA for source installs. See the
[compatibility policy](https://r0whammer.github.io/lemmakit/lemmakit/#compatibility)
before upgrading.

Merges to `main` update the development manual after checks pass. A
[release](https://github.com/r0whammer/lemmakit/blob/main/CONTRIBUTING.md#releasing-lemmakit)
requires a new version tag, passing checks and approval. Release assets
include the Cargo source package and its SHA-256 checksum.

Coverage is limited to flat Rust rule libraries and explicitly configured
Lean modules. A proof concerns translated behavior under stated conditions.
Translators, build inputs and the adequacy of specifications require review.
Differences require a separate independent decision.

[Contributing](https://github.com/r0whammer/lemmakit/blob/main/CONTRIBUTING.md) · [Agent guide](https://github.com/r0whammer/lemmakit/blob/main/AGENTS.md) · [Changelog](https://github.com/r0whammer/lemmakit/blob/main/CHANGELOG.md) · [MIT](https://github.com/r0whammer/lemmakit/blob/main/LICENSE) · [Attribution](https://github.com/r0whammer/lemmakit/blob/main/NOTICE.md)
