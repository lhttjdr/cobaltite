---
id: T0176
title: "Pro*COBOL line rules are never applied to copybooks and EXEC SQL INCLUDE members"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0176-procobol-include
branch: t0176-procobol-include
depends: [T0175]
claims: [crates/cobaltite-cobol compiler_directives.rs replaced(), crates/cobaltite-procobol oracle.rs line rules]
evidence: [see T0123/T0157 Pro*COBOL FORMAT pages]
commits: []
updated: 2026-12-22
---

## Brief

From T0175 Notes (tasks/T0175-utf8-byte-columns-impl.md): Pro*COBOL's line rules (FORMAT, IRECLEN, multibyte/area refusals) return early in `replaced()` for copybooks and EXEC SQL INCLUDE members, yet Pro*COBOL reads INCLUDE members; so refusals and the new file-name prefix appear only for the main file. Check the Pro*COBOL Programmer's Guide for which rules apply to INCLUDE members (and to COPY files, which COBOL, not Pro*COBOL, expands), apply them, test with pages. Also: oracle.rs's pre-11.1 UTF-8 check compares Koopa widths with bytes — stale comment/logic now that counts_bytes covers UTF-8. Start after T0175 merges.

## Time

## Log

## Result

## Notes for others
