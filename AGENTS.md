# Working in LemmaKit

- `src/lib.rs` owns inventory policy and differences. `src/pipeline.rs` runs
  tools and joins evidence. `src/Audit.lean` is the embedded Lean inspector.
  Keep `src/main.rs` thin. Edit `docs/index.md` for the crate manual.
- `sample` and its `alternate` workspace are public synthetic consumers.
  Follow [the consumer walkthrough](CONTRIBUTING.md#adding-a-consumer).
  Keep rules and specifications outside the engine.
- Aeneas owns `sample/proofs/Bounds/Code` and `Bounds/Extracted`.
  LemmaKit owns both ledger.json files. Regenerate only with explicit
  `lemmakit model CONFIG --write` and `lemmakit ledger CONFIG --write`.
  Preserve unrelated work and inspect the complete diff.
- Run `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`,
  `cargo test --locked`, `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps`
  and `python3 tests/links.py`. Use the [quickstart](docs/index.md#quickstart)
  for proof tools and run `python3 tests/proofs.py` after replaying both ledgers.
- Never suppress a failing proof, loosen the axiom list or accept a changed
  guarantee on the authority of an edited file. Document intentional changes
  for independent review. Report exactly which environments ran.
- Keep generated build trees, credentials and nonpublic material out of Git.
  Check availability and licensing before any registry release.
