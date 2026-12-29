---
id: T0987
title: Micro Focus: with platform unix P64 is the default (pointers and RETURN-CODE of 8 bytes)
short: MF：UNIX 上按 64 位处理指针和 RETURN-CODE
state: running
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t0987-p64
branch: t0987-p64-unix
depends: [T0985, T0967, T0968]
claims: [rules of directives (P64, NOP64, RTNCODE-SIZE), layouts of POINTER and PROCEDURE-POINTER, RETURN-CODE]
progress: 0
batch: 295
---

## Brief

Evidence and rule proposal: tasks/T0985 and docs/evidence/micro-focus.md#mf-p64-default (branch t0985-p64, 9bb6cfde1). platform = unix: P64 unless COBMODE=32 (a setting of the description or NOP64); windows and Server Express: NOP64; no platform: refused only where the size of an address matters (LENGTH OF, a layout shown or passed, RETURN-CODE beyond 4 bytes), the message says to set platform. Run, compiled, Java; check. Guide: who is affected, old, new, what to do. Correct option-effects.md, README note 20, semantic-rules.md, status.md (en, zh, ja). Copy the 14 pages from ~/.cobaltite/patches/batch294/reference/visual-cobol-12.0-eclux-en to reference/ (SHA256SUMS, S3).

## Log

## Time

- 2026-12-29 10:41 → (open) runtime-engineer

## Result

## Notes for others

### Research, 2026-12-29

Rows: `design/cases/rules-to-code.tsv`, page `design/rules-to-code.md` (branch t0997-mf-research, ec11c7afc). A row moves with its id into the table of its area, with its case program, when it is coded. MDR-507 to 532; evidence `#mf-p64-default`. The brief is right; the 14 pages of 12.0 are already in reference/. MIF-034 (`P64 SET`, refused) becomes MDR-521.
