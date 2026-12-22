---
id: T0120
title: "CICS and DL/I under CHARSET\"EBCDIC\" (set by DIALECT\"ENTCOBOL\"): check EBCDIC support, then lift or keep the refusal"
owner: runtime-engineer
state: running
priority: high
size: M
estimate_h: 2
actual_min: 0
progress: 0
started:
finished:
worktree: ../koopa-rs-t0120-cics-ebcdic
branch: t0120-cics-ebcdic
depends: [T0119, T0171, T0174]
claims: [CICS/DLI CHARSET"EBCDIC" refusal in cobaltite-interp/ir/native, docs cics.md]
  - crates/cobaltite-interp/src/cics.rs (charset check only)
  - crates/cobaltite-interp/src/dli.rs (charset check only)
  - docs/{,zh/,ja/}cics.md, dli.md
evidence: []
commits: []
updated: 2026-12-22 00:48
---

## Brief

User-approved follow-up of T0071: CICS and DL/I are refused under CHARSET"EBCDIC" today. First check whether Cobaltite's IBM dialect runs in EBCDIC end to end (data, EIB, BMS, DL/I PCBs); then lift the refusal where it does, with tests, and keep it with a precise message where it does not. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time

## Log

- 2026-12-22 00:48 pm: created

## Result

## Notes for others
