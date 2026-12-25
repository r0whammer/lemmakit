# Provenance and licensing

LemmaKit is distributed under the MIT license in [LICENSE](LICENSE).
The same notice covers reused MIT material from
[VeriMap at cb6a4737495601debf030e5f12f4dd80f7519462](https://github.com/r0whammer/verimap/tree/cb6a4737495601debf030e5f12f4dd80f7519462),
copyright (c) 2026 r0whammer.

The Nix and Lake locks, toolchain file, shell configuration, CI setup and
compiled audit in `src/Audit.lean` reuse or adapt tracked files from that
revision. The verification ledger, inventory checker, regression fixtures,
just recipes, extraction and generated checks informed the Rust design.
LemmaKit keeps its policy in consumer JSON and omits in-tree approvals.
The two example libraries and specifications are synthetic. Aeneas emitted
their model files. They import the external Lean backend.

Tool binaries, Lean libraries, caches and dependency sources are fetched
separately and retain their upstream licenses. They are not bundled here.
Before redistributing a binary, vendoring a dependency or copying additional
templates, inspect the pinned upstream license and include all applicable
notices. Do not assume the repository MIT grant covers third-party tools.
