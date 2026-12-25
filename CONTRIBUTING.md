# Contributing to LemmaKit

## First contribution

Read `sample/lemma.json` alongside `sample/ledger.json`. In `tests/contract.rs`
add a negative case for a blank precondition using the existing in-memory
fixture. Run `cargo test --locked coverage_and_references`. Confirm it fails
if you temporarily remove the precondition check in `src/lib.rs`, restore
the check and run the suite. Include the failure and fix in the PR description.

## Checks from the repository root

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked --doc
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
python3 tests/links.py
```

Follow the [manual](docs/index.md#quickstart) for the shell, CLI install
and Mathlib cache. In that shell run these commands.

```sh
lemmakit ledger sample/lemma.json
lemmakit ledger sample/alternate/check.json
python3 tests/proofs.py
```

To reproduce a stale model, begin in a clean disposable checkout. Change
both occurrences of 10 in `sample/src/lib.rs` to 11. Run
`lemmakit model sample/lemma.json` and expect exit 1 naming Funs.lean.
Undo only that edit and repeat for exit 0. The Python proof suite makes a
temporary copy and also checks that a reflexive replacement theorem with
a regenerated ledger triggers exit 3. For CI differences fetch the actual
PR base and run `lemmakit compare sample/lemma.json "$BASE"` with its SHA.

## Adding a consumer

Use a small Cargo member with a tracked lockfile. Copy the alternate JSON
layout, choose a dedicated generated directory and ledger location, then
set the package, Lake root, modules and namespace. Reserve permanent IDs,
describe the input domain and register external assumptions. Run `model`
with `--write`, import the resulting Funs module, prove an independent
specification and run `audit`. Review the statement before `ledger --write`
(with CONFIG before the flag). Add replay and a failing test. Keep all
domain decisions in that project. Avoid package-name branches in the library.

## Review

Review generated files as outputs. Never patch them by hand. Inspect
dependencies, proof bodies, statement strength, changed domains and gaps.
Explain any weakening or removal and obtain independent approval for the
specific revision outside the edited tree. Report skipped environments.
Keep consumer secrets, build products and private examples out of commits.
