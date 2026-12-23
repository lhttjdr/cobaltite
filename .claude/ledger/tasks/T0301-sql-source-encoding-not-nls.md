---
id: T0301
title: "EXEC SQL text when the source encoding is not the NLS_LANG set"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0301-sql-source-not-nls
branch: t0301-sql-source-not-nls
depends: T0279
claims: description sql.rs (statement text), nls.rs, java CobolSql (statement text)
evidence: T0274 note; T0279 review R2 (tasks/T0279-literal-bytes-sql.md, Log 09:01)
commits:
updated: 2026-12-23
---

## Brief

From the T0279 review, R2: a Shift_JIS source with ≒ as X'81E0', NLS_LANG AL32UTF8 and an AL32UTF8 database used to be refused. Now it runs and sends E28992, while Pro*COBOL sends the source bytes labeled as the NLS_LANG set. Every non-ASCII character of a source whose encoding is not the NLS_LANG set has the same gap. Research what Pro*COBOL does (Programmer's Guide, NLS chapter: is the source text converted, or sent as bytes?). Then do exactly that, or refuse non-ASCII statement text when the source encoding is not the NLS_LANG set, with the page. Rust and Java must be equal. Tests and docs in en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created from the T0279 review R2.

## Result

## Notes for others
