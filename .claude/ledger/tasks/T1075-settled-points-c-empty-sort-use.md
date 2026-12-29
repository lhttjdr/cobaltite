---
id: T1075
title: Micro Focus: two points settled by the web search - c"" is one space (UDT063), SORT goes on after a USE procedure (UFI043)
short: MF：两处已查明的行为
state: review
priority: high
size: S
estimate_h: 2
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1075-settled-points, /home/demo/Workspaces/koopa-rs-t1075-sort-goes-on
branch: t1075-mf-settled-points, t1075-sort-goes-on
depends: [T0965]
claims: [crates/cobaltite-ir, crates/cobaltite-rules (unspecified), crates/cobaltite-java]
progress: 90 (waits for a machine: the joined tree is not compiled and no test has run)
batch: 295
---

## Brief

Evidence: docs/evidence/micro-focus.md#mf-web-search-of-points (1cd72680a). UDT063: c"" is one space in native code (COBCH1178 son1742953227627, COBCH1010 qbf1742953214218): run it, retire the code. UFI043: SORT goes on after the USE procedure unless SORT-RETURN is set to 16 (HRLHLHPDFC04); the file with the error and MERGE stay open. Same in run, compiled, Java; rows, tests, guide.

## Cases

LIT-011, LIT-029, LIT-031 to 035, NUM-282 (part 1); FILES-683, 684, 686, 687, 741 to 744 (part 2).

## Log


- 2026-12-29 11:41 part 1 ("" and c"") written and joined; part 2 (SORT) written on T0921 b4ca09afb, as UFI043 is only there. Nothing compiled.

## Time


- 11:21 to 11:41, with other tasks between

## Result


- Part 1: "" and c"" are one space, remark DAT014, UDT063 retired; in /home/demo/Workspaces/koopa-rs-t1065-joined (branch t1065-t1078-t1075-joined on batch294 569d9b11d, uncommitted; patch ~/.cobaltite/patches/batch295/T1065-T1080-T1099-T1078-T1075a-joined.patch). Alone: T1075-part1.patch. In batch294 MOVE "" to a number moves zero (NUM-282).
- Part 2: T1075-part2-on-T0921.patch: SORT goes on after OPEN or CLOSE; 16 in SORT-RETURN ends it; READ, WRITE and MERGE stay UFI043. T0921's Unspecified.java has no rows for UFI043 and UFI044: write it anew with COBALTITE_WRITE_UNSPECIFIED=1.

## Notes for others


- Not done: G"" and N"" (message 1011: one DBCS space).
