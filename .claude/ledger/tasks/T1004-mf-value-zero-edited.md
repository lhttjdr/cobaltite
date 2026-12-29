---
id: T1004
title: Micro Focus - VALUE ZERO of an edited item and of its level 88: IF is false after SET
short: MF：编辑项的 VALUE ZERO
state: running
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t1004-t1006
branch: t1004-t1006
depends: [T0916]
claims: [VALUE and level 88 in cobaltite-ir, java]
progress: 0
batch: 295
---

## Brief

SET of a level 88 with VALUE ZERO (the word) of a numeric-edited item puts the edited zero in, the condition compares with zeros, so IF can be false after SET. HRLHLHPDF40R speaks of numeric literals only: search for ZERO as the figurative constant in VALUE of an edited item, then rule or registered point. After that check on INITIALIZE REPLACING, where only run, compile and java warn (T0916).

## Log

- 2026-12-29 10:41 runtime-engineer: started without a machine; one worktree and branch for T1004 and T1006

## Time

- 2026-12-29 10:47 → (open) runtime-engineer

## Result

## Notes for others

- 2026-12-29 07:35 manual-researcher: evidence is in commit 40e82ddaf in t0997-mf-research (worktree koopa-rs-t0997-mf-research), docs/evidence/micro-focus.md#mf-value-zero-edited.
  No page states the contents of `PIC ZZ9 VALUE ZERO`. The text speaks for zeros (HRLHLHPDF40R, HRLHLHPDFA02). Settled: SET puts in the same as VALUE (HRLHLHPDFC03), so `000` by VALUE and `  0` by SET, as run does today (build of 2026-12-29 00:53), is wrong in either reading.
  Proposal: `ZERO` is `000` in VALUE, in SET and in the condition; PM decides between rule and registered point.
  Cases to pin:
  - `PIC ZZ9 VALUE ZERO` and `PIC ZZ9.99 VALUE ZEROS`: [000][000000], if the proposal is taken (HRLHLHPDF40R).
  - level 88 VALUE ZERO: true at the start, true after MOVE 7 and SET (HRLHLHPDFC03, HRLHLHPDF60I, HRLHLHPDF60C).
  - `IF A = ZERO` after MOVE ZERO TO A (PIC ZZ9): false, alphanumeric comparison with 000 (HRLHLHPDF60C).
  - the number 0 in VALUE stays edited: [  0] (HRLHLHPDF40R).

### PM, 2026-12-29

Decision: `PIC ZZ9 VALUE ZERO`, the word, gives `000` in VALUE and SET, and the condition compares with it: only a numeric literal is as if moved (HRLHLHPDF40R), and ZERO is alphanumeric outside MOVE (HRLHLHPDFA02). The docs call it our reading of these two pages. Affected: SET gave `  0`.

### Research, 2026-12-29

Rows: `design/cases/rules-to-code.tsv`, page `design/rules-to-code.md` (branch t0997-mf-research, 7476cc0ce). A row moves with its id into the table of its area, with its case program, when it is coded. NUM-400 to 412; evidence `#mf-value-zero-edited`. VALUE is right today; the defect is SET of the level 88 (gives `  0`, condition false).
