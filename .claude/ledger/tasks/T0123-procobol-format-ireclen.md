---
id: T0123
title: "Pro*COBOL FORMAT and IRECLEN as decided; COMP5 refused"
owner: procobol-engineer
state: running
priority: high
size: M
estimate_h: 2
actual_min: 0
progress: 0
started:
finished:
worktree: ../koopa-rs-t0123-procobol-format
branch: t0123-procobol-format
depends: [T0069]
claims: [Pro*COBOL option handling (FORMAT, IRECLEN, COMP5, TERMINAL) in crates/cobaltite-rules / cobaltite-description, docs/{,zh/,ja/}input.md comp5-and-format section, compatibility.md Pro*COBOL rows]
  - crates/cobaltite-interp/tests/sql/cases.rs (precompiler_options)
  - the precompiler option code
  - docs/{,zh/,ja/}input.md: COMP5 and FORMAT
evidence: []
commits: []
updated: 2026-12-22 01:25
---

## Brief

Implement T0069's proposal as decided (tasks/T0069-procobol-comp5-format.md; user 2026-12-22: absent FORMAT = ANSI): COMP5=YES/NO refused (A96113-04 2-2, GUID-AFBB4EE2); FORMAT=ANSI only with fixed format, EXEC SQL past column 72 refused, VARIABLE/FREE source without FORMAT=VARIABLE refused; FORMAT=VARIABLE (from 11.1) needs IRECLEN (default 80; text past IRECLEN refused; IRECLEN > ORECLEN refused); TERMINAL refused; FORMAT/IRECLEN inline refused. Tests naming the pages. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time

## Log

- 2026-12-22 00:48 pm: created

- 2026-12-22 01:25 pm: dispatched; EC2 approved by the user for this round; worktree from main

## Result

## Notes for others
