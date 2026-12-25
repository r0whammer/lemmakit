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
python3 tests/release.py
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

## Releasing LemmaKit

The [Checks workflow](.github/workflows/check.yml) updates GitHub Pages on
successful pushes to `main`. Only creation of a new `vX.Y.Z` tag in
`r0whammer/lemmakit` can start publication. A manual workflow run, branch
push or pull request cannot release a crate. Include `[skip pages]` in the
head commit message to run checks without deploying the manual for that push.

### One-time setup

1. In GitHub repository settings, protect tags matching `v*` with a ruleset.
   Limit creation to release maintainers and block updates and deletions.
   Review changes to the workflow and release scripts before merging.
2. Under **Environments**, create `crates-io`. Restrict deployments to tags
   matching `v*`, select **Required reviewers**, add a maintainer and disable
   administrator bypass. Enable prevention of self-review when a second
   maintainer is available. The workflow checks that reviewers are configured
   before requesting approval.
3. In the [crate settings](https://crates.io/crates/lemmakit/settings),
   configure [Trusted Publishing](https://crates.io/docs/trusted-publishing)
   for GitHub Actions. Use owner `r0whammer`, repository `lemmakit`, workflow
   filename `check.yml` and environment `crates-io`. Keep the environment
   restriction in place. Update the registration if these names change.

After approval and the tag check, the publish job uses GitHub OpenID Connect
to request a temporary crates.io token. Only the Cargo upload step receives
it as `CARGO_REGISTRY_TOKEN`. The authentication action revokes it at job
completion. No stored publishing secret is required. If authentication
fails, check the registered identity and the publish job's `id-token: write`
permission before retrying.

### Prepare a release

1. Confirm crate ownership and the trusted publisher registration.
   Review [LICENSE](LICENSE), [NOTICE.md](NOTICE.md), dependencies
   and the archive contents. Review any guarantee changes independently.
2. Set the stable version in [Cargo.toml](Cargo.toml), refresh `Cargo.lock`
   with `cargo check` and review its diff. Replace `(unreleased)` in
   [CHANGELOG.md](CHANGELOG.md) with a date. Use a heading such as
   `## 0.1.0 (2026-12-25)` followed by the release notes and migration steps.
   Keep exactly one entry per version.
3. Run the [repository checks](#checks-from-the-repository-root) and merge
   the reviewed changes. From a clean checkout of that commit, preview the
   notes with Python 3.11 or later and verify the package locally.

```sh
GITHUB_REF_NAME=v0.1.0 python3 .github/release.py
cargo package --locked --list
cargo publish --locked --dry-run
```

### Publish an approved version

Only when ready to release, substitute the intended version and reviewed
commit SHA below. Pushing the tag starts the release run.

```sh
git tag -a v0.1.0 "${REVIEWED_SHA:?Set REVIEWED_SHA to the reviewed commit}" -m "LemmaKit 0.1.0"
git push origin refs/tags/v0.1.0
```

The workflow verifies ancestry on `main`, the version, dated changelog
and reviewer configuration. It also runs the Rust and unpacked package
tests, both ledger replays and the proof regression suite. In **Actions →
Checks**, review the tag, commit, notes and results before approving the
`crates-io` deployment. Approval authorizes the registry upload.

The final job downloads the published source archive and attaches it and
its SHA-256 checksum to the GitHub Release. Verify the release assets,
the crates.io listing and the separate docs.rs build. The archive contains
source code. Install the CLI with Cargo as described in the [manual](docs/index.md#quickstart).

If publication times out, check crates.io before retrying. Published versions
cannot be overwritten. If only the GitHub Release job failed, check for a
partial release and missing assets, then repair it or rerun only the failed
job. Never move an existing tag to a different commit.
