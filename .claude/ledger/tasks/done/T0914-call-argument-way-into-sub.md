---
id: T0914
title: Data flow - the way of an argument into a program that sets it on one path and then adds to it; DAT002 lost with RETURN-CODE
short: CALL 参数数据流遗漏
state: merged
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0914-call-dataflow
branch: t0914-call-dataflow
depends: [T0867, T0878]
claims: [crates/cobaltite-semantics/src/calls.rs, crates/cobaltite-semantics/src/uses.rs, docs/using/unused-values.md, apps/cobaltite-cli/tests/check_for.rs]
size: S
estimate_h: 2
progress: 100
---

## Brief
From the second review of T0867 (programs and output: ~/.cobaltite/patches/batch291/t0867-review2/).
1. SUB `IF V = 1 MOVE 2 TO P. ADD 1 TO P.`: the data flow has only the way out of SUB, marked as sure; the way into it is missing (USING in Micro Focus and IBM, RETURNING). Cause: `Done.reads = reads || needs` in `calls::passed`: ADD is no read, and `needs` is false once a MOVE can come before it. Seen in the program flow of the backend (`DataTransfer`), not in the graph export.
2. `CALL 'SUB' USING A RETURNING A`, SUB `USING Q. DISPLAY Q. MOVE 3 TO RETURN-CODE.` without RETURNING in its header: DAT002 is lost, as the system area counts as a value given before SUB ends (`effect`, `does.is_needed &=`). Trial that worked: leave out `RETURNED` if the entry has no RETURNING, `returns_unknown` is false and `agrees` holds.
Neighbours: other statements which read and write (SUBTRACT, STRING POINTER, INSPECT TALLYING, PERFORM VARYING), group and field.

## Cases

Expected: the way of the argument, `both`, or `out` (only from SUB to the caller); L is the parameter. Each for USING (MF, IBM) and RETURNING (MF).

| Case | Expected | Row |
| --- | --- | --- |
| `IF V = 1 MOVE 2 TO L.` then ADD, SUBTRACT, MULTIPLY, INSPECT TALLYING or REPLACING, STRING POINTER, UNSTRING TALLYING, DISPLAY | both (HRLHLHDPF602) | RIF-040 |
| the same, then `CALL 'ADDS' USING L` | both | RIF-041 |
| every path sets L first: MOVE, both branches, INITIALIZE, COMPUTE, PERFORM VARYING L | out | RIF-042 |
| old value may stay: ON SIZE ERROR, `L(1:1)`, VARYING L FROM L, a loop, ADD before MOVE | both | RIF-043 |
| group and field | out if the MOVE covers what is used, else both | RIF-044 |
| `USING A RETURNING A`, SUB without RETURNING reads or adds to P; GIVING; group and field; through a third program | DAT002 (HRLHLHPDF804) | RIF-045 |
| the same, SUB does not need P, or gives it a value (one or two places of USING) | no remark | RIF-046 |
| the same, SUB has RETURNING and gives that item a value | no remark (HRLHLHDPF602) | RIF-047 |

Do not apply: run, compiled, Java (they do not use this); refusals (none). The graph export has no way of an argument from here.

## Time

- 2026-12-29 06:57 → 2026-12-29 07:00 runtime-engineer
- 2026-12-29 08:48 → 2026-12-29 08:54 runtime-engineer

## Log

- 2026-12-29 07:00 runtime-engineer: written, uncommitted, NOT built (no machine). `Effect::takes`, computed in uses.rs `taken`, `surely_sets`, `before`; `Done.reads` is now `takes`; `effect` leaves out the system area. Two tests, RIF-040 to 047, design, DAT002 in lint.md (en, zh, ja). To run: semantics, lint, backend, graph --lib, rules design_cases/manual_pages/docs_contents, cli graph and lint
- For the merge, calls.rs: fields `takes` in `Effect` and `Does`, doc of `Done.reads`, one expression in `passed`, three lines in `settled`, `effect` (UNKNOWN, `out`, `is_needed`, the join) and `settle`. T0879 adds functions before `passed` and splits `Linker::new`; T0976 changes `headers`: no line in common
- 2026-12-29 08:54 runtime-engineer: the three points of review 1 written, uncommitted, NOT built (no machine). `may_keep_target` in uses.rs asks `run.not-on-size-error-alone` and `run.division-by-zero`; RIF-048 to 052; guide with example and the test `item_twice_in_a_call_as_the_guide_tells_hrlhlhpdf804`. gc measured with cobc 3.2: division by zero keeps the target, NOT ON SIZE ERROR alone keeps it on overflow, without a phrase the value is cut
- The remark was there in the binary of 2026-12-29 00:53 and was lost with 91e05e1c5 (pushed), so the guide says "nothing in some versions, DAT002 in others"
- Patch: ~/.cobaltite/patches/batch294/t0914.patch against 6392beb6e, with one line of context (`git diff -U1`), as three lines do not apply on koopa-rs-join-graph-294; checked there with `git apply --check` and by reading the applied copy. Worktree is now on 6392beb6e. To run: as above, and cli check_for
- 2026-12-29 12:48 PM: closed, in main with 871afeed9.

## Result

## Review 1 (RETURN)

T0914 and T0999, read only; nothing was compiled and no test run. "Tried" = the older binary.

**T0914: RETURN (points 1, 2).** The core rule and the system area coming after the program are right by reading.
1. `uses.rs`, `surely_sets`: arithmetic without ON SIZE ERROR counts as always giving a value, but `run --dialect gc` keeps the old one after a division by zero. Tried: R=7, `CALL 'SUB' USING R`, SUB `COMPUTE L = 5 / V` with V=0, `ADD 1 TO L`: R is 8. The patch would tell only `out`, as sure. With only NOT ON SIZE ERROR, gc also keeps the old value on overflow (tried). Count arithmetic only where the dialect cannot keep the value; add gc rows for both.
2. The guide does not say who gets the new DAT002. In the joined tree that is `docs/using/unused-values.md` (en, zh, ja): a row, a tested example, and DAT002 in its first paragraph.
3. Minor: no test has a program that is not fully known (`is_known` false in `taken`).

**T0999: RETURN (point 4).** Messages, places and copybooks follow `check` by reading.
4. **A program cut by the error is told as whole.** Tried: TWO with an error in its middle and `CALL 'ONE'` after it. The graph has `program:TWO` with `analysed: true`, one statement and `calls: []`. The patch marks only the unit, and units.md says only that the last program "may lack its end". In an upper layer the cut TWO replaces the complete one of the base, so its later statements and calls go, and `kept` does not name it. Mark the cut program itself in the graph and manifest, and keep the base's version of it. All tests put the error between two programs: add one inside, for a base and an upper layer.
5. Minor: two incomplete units in one run have no row; nor does a run on a base where only a warning changes (by reading it is right: new key, unit in `changed`).

**Format 23:** T0914 needs no line, as the graph does not use this result. T0999 needs its two rows in the table "22 | 23", plus one for point 4; "(22)" in units.md and its three tests become 23.
**Conflicts with koopa-rs-join-graph-294** (`git apply --check`): T0914 none. T0999: `tests/graph.rs`, `crates/cobaltite-graph/src/lib.rs`, and README, arcadedb, speed and units of graph-export in en, zh and ja. Keep both sets of rows under "A graph written by an older version".
Not checked: compilation, warnings, speed, `expand = false` beyond the diff, all of the zh and ja text.
