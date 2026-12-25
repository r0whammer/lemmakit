# Changelog

## 0.1.0 (2026-12-25)

Initial experimental release of the LemmaKit library and CLI.

- Validate the coverage, assumptions and preconditions of flat Rust rule libraries.
- Detect stale Lean models regenerated with Charon and Aeneas.
- Inspect compiled theorem statements, generated references and axiom dependencies.
- Compare proof ledgers against a Git revision and report changed guarantees for review.

Proof replay requires a separate toolchain. See the
[manual](https://r0whammer.github.io/lemmakit/lemmakit/#quickstart)
for the pinned Linux environment and example projects.
