---
id: T1003
title: Micro Focus - MOVE of a floating item to a fixed-point one cuts 8.7 to 8.6
short: MF：浮点项 MOVE 到定点项
state: planned
priority: high
size: S
estimate_h: 3
owner: manual-researcher
worktree:
branch:
depends: [T0993]
claims: [moves of cobaltite-ir, runtime number.rs, Number.java]
progress: 0
batch: 294
---

## Brief

8.7 moved to COMP-1, or 8.70 to COMP-2, and on to PIC 9V9 shows 8.6 in run (build of 2026-12-29 00:53). Research first: pages on MOVE from COMP-1 and COMP-2, FP-ROUNDING, digits kept, examples with results, in every version. Then the rule, or a registered point like UAR001; run, compiled, Java, and other dialects separately.

## Log

- 2026-12-29 07:12 Research done: commit 9b7a7919d in t0997-mf-research, docs/evidence/micro-focus.md#mf-move-floating.

## Time
- 2026-12-29 07:05 → 2026-12-29 07:12 manual-researcher (research, worktree koopa-rs-t0997-mf-research)

## Result

Research only, no code.

- Settled: MOVE cuts, it does not round (HRLHLHCLANU036, HRLHLHPDFA02), numeric and edited receivers.
- Not settled: the decimal value which is cut: the exact binary value (8.7 gives 8.6, as run does) or the 7 / 16 accurate digits (8.7). No page or sample shows a result.
- Proposal: a registered point like UAR001, refused by default where the two readings give different digits (12.5 and 8.68 to PIC 9V9 agree and stay), `unguaranteed` cuts the exact value. Needs the PM's decision.
- Tests: exact values (NUM-161, HRLHLHCLANU036, HRLHLHPDFA02); 8.7 refused, and accepted with a warning; 8.68; an edited receiver; run, compiled, Java.
- Other dialects: IBM rounds (Enterprise COBOL 6.4 Programming Guide p. 51 to 52), so 8.7 is right there; GnuCOBOL 3.2 gives 8.6 (measured, -std=default, mf, ibm).

## Notes for others

### Decision (PM, 2026-12-29)

MOVE cuts, it does not round (settled, HRLHLHCLANU036, HRLHLHPDFA02). Which value is cut is a registered unspecified point like UAR001: Micro Focus is silent, so it is refused by default, and only where the two readings (exact binary value, or the 7 or 16 accurate digits) give different results; accepted with a warning at the level `unguaranteed`. IBM rounds; GnuCOBOL stays as measured. The guide names this under Affected, because such programs run today. Evidence: 9b7a7919d, docs/evidence/micro-focus.md#mf-move-floating.
