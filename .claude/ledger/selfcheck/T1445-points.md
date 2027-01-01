# T1445 — points (PM, 2027-01-02; tool task; from DESIGN.md 7.9, 9.14 and cases C1-C76)

P1 Code API (7.9): places/tree/refs/diff/graph endpoints; `/api/file?tree=` serves the place's disk file with `masked`; read-only; unknown place words; no path escapes the worktree.
P2 LSP: `/api/lsp` WebSocket bridge to cobaltite-lsp; PM decides the own ~200-line LSP client (measured: monaco-languageclient 11.1 minimal ~16 MB dist vs monaco-editor 0.58 ~4.5 MB) — the own client must cover diagnostics, definition, hover, symbols as designed.
P3 `/code` screen (9.14): lazy-loaded Monaco chunk; Monarch COBOL tokenizer; file tree of main and worktrees; read-only; line numbers/folding; CFG/DFD panel from `cobaltite analyze --program`; diff of two commits; line comment through the existing comments API; COBOL `path:line` links open `/code`.
P4 Bundle: the measured figures are in DESIGN 10.1; the lazy chunk must not load on other screens (first-load size stays as designed).
P5 Tests (C1-C76): each case names its test; every refusal (unknown place, bad path, binary file, masked content, too large, lsp down) reached by a program.
P6 No write/edit in this slice; no login added; privacy as 16.9 / 15 for code text.
P7 Claims: T1445-2 includes tools/pm/core, tools/pm/server, Cargo.toml/Cargo.lock as needed; T1445 commits rebase onto main after section 17 (T1443) lands.
