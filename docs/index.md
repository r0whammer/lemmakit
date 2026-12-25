# LemmaKit

LemmaKit is a Rust library and CLI for keeping Lean proofs in sync with
the Rust rules they describe. It gives reviewers a record of which
guarantees were checked and what changed since a trusted Git revision.

**[GitHub repository](https://github.com/r0whammer/lemmakit)** ·
[Quickstart](#quickstart) · [Worked example](#worked-example) · [Library API](Project)

[Configuration](#configuration) · [CLI](#cli-reference) · [Extraction](#extraction) ·
[Audit](#audit-semantics) · [Trust](#trust-boundaries) · [Review](#regression-review) ·
[CI](#ci-recipes) · [Upgrades](#upgrades) · [Troubleshooting](#troubleshooting)

## What LemmaKit adds

Charon extracts Rust into LLBC, an intermediate representation. Aeneas
translates LLBC into a Lean model. You specify the behavior you need and
write the proof. Lean checks that the proof establishes the stated theorem.

LemmaKit connects these steps with repeatable checks for a Cargo project.
For example, if a teammate changes a Rust limit but leaves the Lean model
untouched, the old theorem can still compile. [Project::model] regenerates
the translation and detects the stale files before the proof build.

If the teammate instead replaces the claim with `cap(n) = cap(n)`, Lean
can check that proof too. [Project::audit] records the compiled statement,
its generated references and its axiom dependencies. [Project::compare]
flags the changed statement against the base ledger, even if the new
ledger is fresh. Reviewers decide whether the claim is strong enough.

Use [Inventory] to track every public function in a flat rule library,
including preconditions, registered assumptions and any permitted gaps.
The [worked example](#worked-example) shows the exact guarantee for `cap`.

## Architecture

```text
 production Rust  ── Charon ──► LLBC ── Aeneas ──► Types + Funs
       │                                               │
       │                                      independent Lean spec
       ▼                                               ▼
 public functions  ──► inventory                 Lake build
                           │                           │
                           └─────► ledger ◄──── compiled audit
                                     │
                             compare with Git base
```

## Quickstart

<img src="https://r0whammer.github.io/lemmakit/assets/curiosity.png" alt="Lemma looking up at a question mark formed by his tail" width="112" height="112" style="float:right; margin:0 0 1rem 1rem; border-radius:18%">

### Install the CLI

For a [published release](https://github.com/r0whammer/lemmakit/releases),
use stable Rust and Cargo to build the CLI from [crates.io](https://crates.io/crates/lemmakit).
To try the examples with the pinned proof tools, follow the
[source instructions](#replay-from-source).

```sh
cargo install --locked lemmakit
lemmakit --help
```

For reproducible CI, add `--version '=0.2.0'` to the install command when
using that release. Cargo installs the executable. Proof commands also
need Git, Charon, Aeneas, Lake and Lean on PATH in the consumer's environment.

### Use the Rust library

Run `cargo add lemmakit` in your Cargo project to use a published version.
[Inventory::validate] and [Ledger::changes] work without proof tools.
See the [library reference](#library-reference) for examples. Select a
version on [docs.rs](https://docs.rs/lemmakit/) for release documentation.

### Replay from source

Clone the repository for the sample projects, locked Nix shell and Lake
dependencies. For a specific release, check out its matching tag after
cloning. Run `cargo test --locked` with stable Rust for the Rust tests alone.
For replay use x86-64 Linux with Git and Nix with flakes enabled.
On Windows, open Ubuntu under WSL2, install Nix inside Ubuntu and clone
into the Linux home directory. Keep the checkout on the Linux filesystem
for case sensitivity and Lake performance. Allow several GB for Mathlib
and additional space for Nix and compiler builds. The first run needs network access.

```sh
git clone https://github.com/r0whammer/lemmakit.git
cd lemmakit
nix --extra-experimental-features 'nix-command flakes' develop --no-update-lock-file
cargo install --locked --path . --root "$PWD/target/tools"
export PATH="$PWD/target/tools/bin:$PATH"
lemmakit --help
lemmakit doctor sample/lemma.json
(cd sample/proofs && lake exe cache get)
lemmakit model sample/lemma.json
lemmakit build sample/lemma.json
lemmakit audit sample/lemma.json
lemmakit ledger sample/lemma.json
lemmakit compare sample/lemma.json HEAD
lemmakit ledger sample/alternate/check.json
```

A successful comparison to HEAD is a smoke test. Use a trusted base
commit for real review. To regenerate after editing a rule, start with a clean
tree, run the following and review every diff. The ledger step requires a
passing proof, so repair the specification or implementation first if needed.

```sh
lemmakit model sample/lemma.json --write
git diff -- sample/proofs
lemmakit model sample/lemma.json
lemmakit ledger sample/lemma.json --write
git diff -- sample/ledger.json
```

## Worked example

<img src="https://r0whammer.github.io/lemmakit/assets/mathematician.png" alt="Lemma studying a theorem at the chalkboard" width="112" height="112" loading="lazy" style="float:right; margin:0 0 1rem 1rem; border-radius:18%">

`sample/src/lib.rs` returns ten when a byte exceeds ten and otherwise
returns its input. Charon extracts this actual library. The Lean theorem in
`sample/proofs/Bounds.lean` uses an independent minimum operation.

```text
theorem Bounds.cap_min (n : U8) : Bounds.cap n = ok (min n 10#u8)
```

The equality requires a successful result with exactly the specified value,
including at zero, ten and 255. The proof splits on the model branch and
uses order lemmas. Inspect `sample/ledger.json` for the elaborated statement
and axioms. The alternate workspace in `sample/alternate` proves a lower
bound via maximum, with a different module, namespace and source path.

## Adopt a rule library in a workspace

Start in the pinned quickstart shell with the CLI installed and the sample
Lake dependencies cached. The following disposable Git repository stands
in for an existing Cargo workspace with an application and one flat rule
library. In a real workspace keep your existing manifest, members and lockfile.
Only the selected library is covered.

```sh
kit=$PWD
mkdir -p "$HOME/tmp"
cd "$(mktemp -d "$HOME/tmp/lemmakit.XXXXXX")"
git init -q
printf '[workspace]\nmembers = ["app", "rules"]\nresolver = "3"\n' > Cargo.toml
mkdir -p app/src rules/src verification/.lake
printf '[package]\nname = "app"\nversion = "0.1.0"\nedition = "2024"\n' > app/Cargo.toml
echo 'fn main() {}' > app/src/main.rs
printf '[package]\nname = "byte-rules"\nversion = "0.1.0"\nedition = "2024"\n' > rules/Cargo.toml
echo 'pub fn echo(n: u8) -> u8 { n }' > rules/src/lib.rs
cargo generate-lockfile
cp "$kit"/sample/proofs/{lakefile.toml,lake-manifest.json,lean-toolchain} verification/
ln -s "$kit/sample/proofs/.lake/packages" verification/.lake/packages
```

The symlink reuses the local cache for this exercise. For an independent
checkout omit the symlink and run `(cd verification && lake exe cache get)`.
Keep the Lake configuration and locks in Git and ignore build directories.
Put the inventory beside the rules manifest so the ledger lives there too.
The package name uses a hyphen and the Rust library symbol uses an underscore.

```sh
cat > rules/check.json <<'JSON'
{
  "manifest": "Cargo.toml", "package": "byte-rules", "lake": "../verification",
  "module": "Bounds", "model": "Bounds.Code", "namespace": "Bytes",
  "coverage": "complete", "assumptions": {},
  "properties": [{
    "id": "byte.echo", "production": "byte_rules::echo",
    "precondition": "Every byte", "assumptions": [], "theorem": "Bytes.echo_eq"
  }]
}
JSON
lemmakit validate rules/check.json
lemmakit model rules/check.json --write
cat > verification/Bounds.lean <<'LEAN'
import Bounds.Code.Funs

open Aeneas Aeneas.Std Result

theorem Bytes.echo_eq (n : U8) : Bytes.echo n = ok n := by
  rfl
LEAN
lemmakit audit rules/check.json
```

Check that the statement requires success with the input byte. Inspect the
generated code and axiom dependencies before saving the initial evidence.

```sh
lemmakit ledger rules/check.json --write
printf '/target/\n/verification/.lake/\n' > .gitignore
git add .gitignore Cargo.toml Cargo.lock app rules verification
git commit -qm 'Record the original byte rule'
base=$(git rev-parse HEAD)
lemmakit compare rules/check.json "$base"
```

In CI use a trusted, fetched target commit supplied by the hosting service.
The local commit above is only a demonstration. Try both failures in this
disposable workspace. First change the implementation and leave the model
alone. Expect exit 1 naming a stale generated file, then restore the rule.

```sh
echo 'pub fn echo(_n: u8) -> u8 { 0 }' > rules/src/lib.rs
lemmakit model rules/check.json || test "$?" -eq 1
git restore -- rules/src/lib.rs
```

Now replace the conclusion with a reflexive equality. It still mentions
the function and Lean accepts it, but it promises nothing about the result.
Regenerate the disposable ledger and inspect the old and new statements.
Expect exit 3 even with a fresh ledger. Restore both files to recover.

```sh
sed -i 's/ = ok n :=/ = Bytes.echo n :=/' verification/Bounds.lean
lemmakit ledger rules/check.json --write
lemmakit compare rules/check.json "$base" --json || test "$?" -eq 3
git restore -- verification/Bounds.lean rules/ledger.json
lemmakit compare rules/check.json "$base"
```

## Library reference

[Project::open] validates a consumer offline. [Project::model] checks freshness,
[Project::build] includes model validation, and [Project::audit] returns a
[Ledger]. [Project::compare] loads the baseline from Git. For tooling that
already has source symbols, use [Inventory::validate] directly.

This example validates one obligation in memory without a proof toolchain.

```rust
use lemmakit::Inventory;
use std::collections::BTreeSet;

let input = r#"{
    "manifest": "Cargo.toml", "package": "tiny-limit", "lake": "proofs",
    "module": "Bounds", "model": "Bounds.Code", "namespace": "Bounds",
    "coverage": "complete", "assumptions": {},
    "properties": [{
        "id": "counter.upper-limit", "production": "tiny_limit::cap",
        "precondition": "All u8 inputs", "assumptions": [],
        "theorem": "Bounds.cap_min"
    }]
}"#;
let inventory: Inventory = serde_json::from_str(input)?;
inventory.validate(&BTreeSet::from(["tiny_limit::cap".to_owned()]))?;
assert_eq!(inventory.properties[0].id, "counter.upper-limit");
# Ok::<(), anyhow::Error>(())
```

To compare a saved ledger with a fresh audit, run this from the repository
root in the proof shell.

```no_run
use lemmakit::{Ledger, Project};
let saved: Ledger = serde_json::from_str(&std::fs::read_to_string("sample/ledger.json")?)?;
let project = Project::open("sample/lemma.json")?;
project.doctor()?;
for change in saved.changes(&project.audit()?) {
    println!("{change}");
}
# Ok::<(), anyhow::Error>(())
```

## Configuration

Copy `sample/lemma.json` to a dedicated directory for each consumer.
[Inventory] is the JSON schema. Unknown fields fail validation.

| Field | Meaning |
|---|---|
| `manifest`, `package` | Relative path to the member Cargo.toml and exact package name |
| `lake` | Lake root relative to the JSON file, including its own toolchain and manifest |
| `module` | Dotted module declaring the theorems, mapped to a Lean file below the Lake root |
| `model` | Dotted prefix for generated modules, e.g. `Bounds.Code` owns `Bounds/Code` |
| `namespace` | Lean namespace supplied to Aeneas, independent of the directory |
| `coverage` | `complete` or `tracked`, see [Coverage] |
| `assumptions` | Map of stable nonempty IDs to human-readable external conditions |
| `properties` | List of [Property] records, one or more per public function |

Each row has a unique permanent `id`, `production` in `library::function`
form, a nonempty `precondition` and an `assumptions` array of registered IDs.
Use the library name, replacing package hyphens with underscores unless
`[lib].name` overrides it. Supply exactly one of `theorem` (qualified name)
or `gap` (explanation with a follow-up). Only tracked coverage accepts a gap.
A gap still needs a generated definition and has no theorem evidence.
Example replacement for a theorem field under tracked coverage:

```json
{ "gap": "Boundary specification awaits review in issue 42" }
```

Use simple ASCII Lean names. Set tool versions in the consumer's
flake inputs and lock, `lean-toolchain` and Lake files. Executables resolve
through PATH. See [compatibility](#compatibility) for the supported versions.
Other combinations require replay. [Project::doctor] checks availability,
not binary identity.

## CLI reference

`lemmakit COMMAND CONFIG [--write | BASE [--json]]` runs from any directory with
the project tools on PATH. Errors go to stderr. Successful checks may be silent.

| Command | Effect |
|---|---|
| `validate` | Check the inventory against the Rust library offline, without running tools |
| `doctor` | Parse sources and probe Git, Cargo, Charon, Aeneas, Lake and Lean |
| `model` | Compare both generated files byte for byte, or install them with `--write` |
| `build` | Check model and source tokens, then build the selected module |
| `audit` | Repeat build and print fresh evidence as JSON |
| `ledger` | Repeat audit and check adjacent `ledger.json`, or replace it with `--write` |
| `compare` | Require a fresh ledger and compare to `BASE` at the same path |

Run `lemmakit validate sample/lemma.json` with just the executable and a checkout.
It checks coverage and assumption references. Use `model` for extraction and
freshness, then `audit` for Lean replay or `ledger` to also check saved evidence.

Exit codes are 0 for success, 1 for a failed check, missing input or tool,
2 for usage errors and 3 for reviewed-path differences requiring attention.
Writes can partially complete on I/O failure. Work in version control.

## Extraction

[Project::model] runs Charon's Aeneas preset with Cargo `--locked` for
the selected package. Commit the workspace Cargo.lock first. The temporary LLBC
feeds Aeneas in split-file mode. Extra files such as external templates in
the model directory fail closed. Paths and source spans in generated comments
matter for freshness. Mapping relies on the pinned generator's public function
comments and definition syntax.

Coverage counts syntactically public free functions in one library file
(default `src/lib.rs` or `[lib].path`). Only function items with doc or inline
attributes are supported. Put the rules in a small member crate. Modules,
methods, conditional APIs, generated APIs, renames by the backend and
general Cargo feature matrices are outside this release. No claim covers
other workspace code.

## Audit semantics

<img src="https://r0whammer.github.io/lemmakit/assets/proof-writer.png" alt="Lemma marking a completed proof with a gold check" width="112" height="112" loading="lazy" style="float:right; margin:0 0 1rem 1rem; border-radius:18%">

[Project::audit] imports the selected module into a temporary Lean program.
It iterates compiled theorem declarations in that module, including auxiliary
ones for axiom checking. Only `propext`, `Classical.choice` and `Quot.sound`
may occur transitively. A conservative token scan also rejects placeholders,
axiom declarations, native decision and certain implementation escapes, even
in comments. Each named theorem must occur in this module and its type
must directly reference the expected definition from the generated Funs module.
The ledger records selected statements, sorted dependencies, bindings and
SHA-256 digests of the proof file and generated source pair.

## Trust boundaries

Trust the checked-out build scripts, configuration, compiler, translators,
Lean kernel, libraries, package caches and runner. Use isolated environments
without secrets for untrusted changes. Commands execute project code.
The checker does not verify machine code, translator correctness, the accuracy
of English preconditions or whether callers satisfy them. Registered assumptions
are review metadata and cannot authorize Lean axioms. A theorem can mention a
function vacuously. Read the statement. A pretty-printed type is not a canonical
semantic encoding. Imported helper bodies, lock changes and other modules need
separate review. Whole-workspace coverage and automated semantic implication
checking remain future work.

## Regression review

[Ledger::changes] flags altered or removed obligations by ID, including changed
theorem text, dependencies, assumptions and preconditions. Inventory edits,
even additions and reordering, and source digest changes also trigger review.
Keep IDs stable. Review both ledgers and source diffs against an immutable
trusted base. Record the reason, affected users and migration in the change.
Require an independent maintainer decision bound to the exact head and base
through protected repository controls. Dismiss stale approvals on new pushes.
A PR-edited file cannot grant consent. Comparison never consumes waivers and
continues to return 3 after review. Keep the replay check mandatory and handle
intentional differences through a separately protected review process.

### Comparison output

By default `lemmakit compare CONFIG BASE` writes differences to stderr with
the property ID and old and new values for each changed field. Use
`lemmakit compare CONFIG BASE --json` for a JSON array on stdout. Exit 0
prints `[]`, exit 3 prints the differences. Treat exits 1 and 2 as errors
without a report. A missing base or stale ledger cannot establish a match.

Each [Difference] contains `property_id`, `old` and `new`. Property entries
give both complete snapshots (`property`, generated `definition` and compiled
`theorem`). A missing side is null for an addition or removal. A tracked gap
has a null theorem inside its snapshot. A null ID marks project changes.
Only changed fields appear there, with `properties` denoting ordered IDs,
`assumptions` the register and `proof_sha256` and `model_sha256` the digests.
For example, a proof edit alone produces a report like this (digests abbreviated).

```json
[{"property_id":null,"old":{"proof_sha256":"abc…"},"new":{"proof_sha256":"def…"}}]
```

Use [Project::compare_report] for verified comparisons or [Ledger::differences]
for saved evidence without replay.

## CI recipes

Run `cargo test --locked` and `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps`,
then `python3 tests/links.py`. Open `target/doc/lemmakit/index.html`.
Local rustdoc loads Lemma's illustrations from the published site. The
Pages job copies the four PNGs in `docs/assets` into the site artifact.
For proof jobs use the quickstart shell and cache step, then run
`lemmakit ledger sample/lemma.json` and `python3 tests/proofs.py`.
Fetch history and pass the target branch's base SHA to
`lemmakit compare sample/lemma.json "$BASE"` in a PR. A missing baseline fails.
Run trusted checker code separately when a PR can edit the gate itself.
GitHub Pages publishes the checked rustdoc artifact after both Rust and
proof jobs pass on upstream `main`. Pull requests cannot deploy. To republish,
run **Checks** manually on `main`. The deployment checks that the revision
is still current. Keep the `github-pages` environment restricted to `main`.

The [development manual](https://r0whammer.github.io/lemmakit/) can be
ahead of crates.io. A merge to `main` or a manual run cannot publish a
crate. A new stable version tag on a commit in `main` triggers release
validation, the Rust tests and proof replay. After approval, the workflow
publishes to crates.io and creates a GitHub Release with the changelog
entry, source package and SHA-256 checksum. See the
[maintainer guide](https://github.com/r0whammer/lemmakit/blob/main/CONTRIBUTING.md#releasing-lemmakit).

## Migration from 0.1.0

Keep the original inventory, committed ledger, generated files and pinned
proof environment. No schema conversion or regeneration is required. Install
the development CLI from source as in the quickstart, run `validate`, then
replay `ledger` and compare against the trusted pre-upgrade SHA. Investigate
any difference before writing files. Existing commands and exit codes still
work. Switch scripts parsing human-readable differences to `--json`.
Rust callers can keep [Project::compare] and [Ledger::changes] for text.

## Compatibility

During 0.x, patch releases preserve the public Rust API, CLI commands and
exit codes, inventory schema and ledger format. Breaking changes to these
interfaces require a new minor version and migration notes in the changelog.
Fixes to validation can reject previously accepted inputs.

For 0.2.0 the supported replay environment is x86-64 Linux (including
Ubuntu on WSL2) with Lean and Mathlib 4.35.0, Aeneas `74aabd52`,
Charon `260ba2c8` and Rust nightly `2026-09-17`. Use the matching repository
revision for the full toolchain locks and samples. Pin the checker version
and proof environment together in CI. A tool upgrade can change generated
code or printed statements even when the ledger format stays the same.

## Upgrades

Change the Aeneas flake input deliberately and refresh `flake.lock` with
`nix flake update aeneas`. Match the full revision in the Lake requirement
and copy the backend's Lean toolchain version. Run `lake update` and
`lake exe cache get` in the proof directory. Regenerate both models and
ledgers, inspect statement and axiom differences, and replay the negative
suite. Keep dependency upgrades separate from changes to the rule.

## Troubleshooting

| Symptom | First check |
|---|---|
| Missing executable or wrong nightly | Enter the locked shell and run `doctor` from the quickstart |
| Cargo rejects the lock | Generate and review the consumer lock from the workspace root |
| Stale model | Check LF endings, generator pins, package path and unexpected files before writing |
| Missing compiled theorem | Check qualified name, Lake module and direct reference to the generated definition |
| Unexpected axiom | Inspect `#print axioms` for the theorem and replace the offending dependency |
| Stale ledger | Compare fresh `audit` output with the committed JSON |
| Git cannot resolve base | Fetch the named commit and confirm the ledger existed at that path |
