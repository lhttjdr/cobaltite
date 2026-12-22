---
id: T0235
title: "MF without a version: rules say 'the last level' but the reserved-word lists give none"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0161]
claims: [crates/cobaltite-rules/src/lib.rs (~524), Dialect::reserves for MF without version]
evidence: [tasks/T0161-lsp-hover-completion.md Log (reviewer 00:48)]
commits: []
updated: 2026-12-23
---

## Brief

From the T0161 pre-review: cobaltite-rules/src/lib.rs:524 treats Micro Focus with no version as "the last level", while `Dialect::reserves` returns None for plain `dialect = "mf"`, so the parser and the LSP use no reserved-word list. Decide from the manuals (MFLEVEL default, the reserved-word pages) which is right, make both agree, test with the page ID, docs en/zh/ja. Start after T0161 is merged (the LSP word cache keys on Dialect).

## Time

## Log

- 2026-12-23 pm: created from the T0161 pre-review.

## Result

## Notes for others
- 2026-12-23 pm: note from T0161 (tasks/T0161-lsp-hover-completion.md Open): with MFLEVEL but no version the parser uses the OC4.1 word table; include in the decision.
- 2026-12-23 pm: T0161 found on EC2 that plain dialect = "mf" does get a reserved-word table in the parser (MF:11.0 offers JSON, MF:OC4.1 not; MFLEVEL"10" removes JSON). Re-check the premise from the T0161 pre-review before working. (src: tasks/T0161-lsp-hover-completion.md Log 00:59)
