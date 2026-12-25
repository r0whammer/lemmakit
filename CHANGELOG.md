# Changelog

## 0.2.0 (unreleased)

- Run `lemmakit validate CONFIG` without the proof toolchain.
- Inspect old and new values with `compare CONFIG BASE` or add `--json`
  for structured output. Scripts parsing text should migrate to JSON.
- Keep existing inventories and ledgers. No format migration is needed.
  Replay against the trusted pre-upgrade revision with the same proof tools.

## 0.1.0 (2026-12-25)

Initial experimental release of the LemmaKit library and CLI.

- Validate the coverage, assumptions and preconditions of flat Rust rule libraries.
- Detect stale Lean models regenerated with Charon and Aeneas.
- Inspect compiled theorem statements, generated references and axiom dependencies.
- Compare proof ledgers against a Git revision and report changed guarantees for review.

Proof replay requires a separate toolchain. See the
[manual](https://r0whammer.github.io/lemmakit/lemmakit/#quickstart)
for the pinned Linux environment and example projects.
