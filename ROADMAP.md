# LemmaKit 0.2.0 roadmap

The goal is to help a team adopt LemmaKit in an existing Rust project and
understand why a proof check failed. These are proposed priorities. The
release date and final scope are open.

## 1. Check a project before installing proof tools

Expose the offline validation in `Project::open` through the CLI. A contributor
should be able to find a missing obligation or an unregistered assumption
with only the installed executable and a checkout.

- [ ] Validate both sample configurations with the proof tools absent from PATH.
- [ ] Report the configuration path and affected property ID or Rust symbol.
- [ ] Explain which checks still require extraction and Lean replay.

## 2. Show reviewers what changed

When a guarantee changes, show the old and new values beside the property
ID. A reviewer should be able to tell whether the theorem statement,
precondition, assumptions or axiom dependencies changed.

- [ ] Add a machine-readable comparison format alongside the text report.
- [ ] Test additions, removals, changed statements and source-only changes.
- [ ] Keep exit code 3 for differences. Keep tool errors distinct from differences.

## 3. Test adoption outside the examples

- [ ] Walk through adding a flat rule library to an existing Cargo workspace,
      including a separate Lake root and a trusted Git baseline.
- [ ] Reproduce a stale model and a weakened theorem in that walkthrough.
- [ ] Document migration from 0.1.0 and any changes to saved ledgers.

## Release criteria

Replay both existing consumers and their negative tests with the pinned
toolchain. Test the packaged CLI in a clean checkout. Any change to a
guarantee requires independent review. Keep the existing axiom policy.

Whole-workspace coverage and automated judgments about whether a new
theorem implies an old one remain outside the proposed 0.2.0 scope.
