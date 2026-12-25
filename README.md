<a href="https://r0whammer.github.io/lemmakit/"><img align="right" src="docs/assets/inspector.png" width="148" height="148" alt="Lemma the lemur inspecting you through a magnifying glass"></a>

# LemmaKit

[![Documentation](https://img.shields.io/badge/docs-rustdoc-2563eb)](https://r0whammer.github.io/lemmakit/)

Trace a Rust rule to a checked theorem about its generated Lean model.
LemmaKit runs Charon and Aeneas, checks freshness, audits compiled Lean
theorems and compares a generated JSON ledger against a Git base.

The [counter example](sample/src/lib.rs) caps a byte at ten. Its
[proof](sample/proofs/Bounds.lean) establishes equality to the minimum
of the input and ten. Inspect the [ledger](sample/ledger.json) or the
[alternate Cargo workspace](sample/alternate/check.json).

## Start here

<p>
  <a href="https://r0whammer.github.io/lemmakit/lemmakit/#quickstart"><img src="docs/assets/curiosity.png" width="76" alt="Quickstart with Lemma"></a>
  <a href="https://r0whammer.github.io/lemmakit/lemmakit/#worked-example"><img src="docs/assets/mathematician.png" width="76" alt="Explore the worked example"></a>
  <a href="https://r0whammer.github.io/lemmakit/lemmakit/#audit-semantics"><img src="docs/assets/proof-writer.png" width="76" alt="Understand the proof audit"></a>
</p>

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
