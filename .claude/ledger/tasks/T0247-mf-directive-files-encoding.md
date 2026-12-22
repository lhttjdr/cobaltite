---
id: T0247
title: "MF directive files: source encoding, rejected cobol.dir directives, single-quoted parameters"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0247-mf-directive-files
branch: t0247-mf-directive-files
depends: [T0242]
claims: [crates/cobaltite-rules/src/directives.rs, crates/cobaltite-rules/tests/mf_directives.rs, docs/semantic-rules.md, docs/evidence.md]
evidence: [HHBUCHCOMP09 (ED 2.3: a cobol.dir directive the compiler rejects is skipped); cycomp, cycobc (SE 4.0 SP2 ja, single-quoted parameters)]
commits: []
updated: 2026-12-23 04:08
started: 2026-12-23 04:08
---

## Brief

Three small directive-file items in cobaltite-rules/src/directives.rs:
1. cobol.dir, $COBDIR/etc/cobopt and USE/DIRECTIVES files are read as UTF-8 only; read them in the --encoding of the sources (Shift_JIS, EUC-JP), with tests.
2. HHBUCHCOMP09 (ED 2.3) says a directive in cobol.dir that the compiler rejects is skipped and compilation continues; Cobaltite refuses the program. Research the page and neighbours (manual-researcher step inside the task is fine), then implement or document why not, with a test.
3. Directive parameters in single quotes (OOCTRL'-W' style, cycomp/cycobc) are parsed but untested: add tests.
Start after T0242 is committed (it changes Directives::gather). Docs en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created from T0244 Result.

## Result

## Notes for others
- 2026-12-23 04:08 pm: dispatched (box down; write uncommitted, pre-review, test next round).
