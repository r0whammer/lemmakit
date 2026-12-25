<p align="center">
  <a href="https://r0whammer.github.io/lemmakit/"><img src="docs/assets/inspector.png" width="160" height="160" alt="Lemma the lemur inspecting you through a magnifying glass"></a>
</p>

# LemmaKit

[![Documentation](https://img.shields.io/badge/docs-rustdoc-2563eb)](https://r0whammer.github.io/lemmakit/)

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

For example, the [counter proof](sample/proofs/Bounds.lean) says that
[`cap(n)`](sample/src/lib.rs) succeeds and returns exactly `min(n, 10)`.
A proof that `cap(n) = cap(n)` also passes Lean, but says nothing about the
limit. LemmaKit flags that statement change against the original
[ledger](sample/ledger.json). A reviewer decides whether the new claim is
adequate. The [alternate workspace](sample/alternate/check.json) shows
how to configure a different rule.

## Start here

[Quickstart](https://r0whammer.github.io/lemmakit/lemmakit/#quickstart) ·
[Worked example](https://r0whammer.github.io/lemmakit/lemmakit/#worked-example) ·
[Proof audit](https://r0whammer.github.io/lemmakit/lemmakit/#audit-semantics)

With stable Rust, build the manual and run the offline proof-independent tests.

```sh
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
Use a full Git commit SHA for reproducible installs. No registry publication
is configured. Check name availability before any future publication.

Coverage is limited to flat Rust rule libraries and explicitly configured
Lean modules. A proof concerns translated behavior under stated conditions.
Translators, build inputs and the adequacy of specifications require review.
Differences require a separate independent decision.

[Contributing](CONTRIBUTING.md) · [Agent guide](AGENTS.md) · [MIT](LICENSE) · [Attribution](NOTICE.md)
