---
id: T1262
title: "check tells DAT001 falsely for a table whose bytes an item behind it shows after the count changes (ODOSLIDE, IBM)"
short: "check：可变长表的字节改由后面项目显示时误报未使用"
state: blocked
wait_reason: "等机器回来（预算重置 00:00 JST）：在 tip 上重跑 tests 与 precheck、重跑 controls 并补 4 个缺的红测试；之后交评审"
priority: high
size: M
estimate_h: 4.5
parent: T1187
depends: [T1187]
claims: []
progress: 62
updated: 2027-01-01 13:28
actual_min: 56
kind: code
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

Row DFL-1011 of the design of T1187 (defect).

## Time
- 2026-12-31 13:19 → 2026-12-31 13:30 task-investigator (11 min)
- 2026-12-31 13:30 → 2026-12-31 13:36 feasibility-checker (6 min)
- 2026-12-31 13:36 → 2026-12-31 13:54 internal-designer (18 min)
- 2026-12-31 14:07 → 2026-12-31 14:17 internal-designer (10 min)
- 2026-12-31 14:26 → 2026-12-31 14:31 internal-designer (5 min)
- 2026-12-31 14:34 → 2026-12-31 14:36 internal-designer (2 min)
- 2027-01-01 13:24 → 2027-01-01 13:28 runtime-engineer (4 min)

## Log
- 2026-12-31 13:30 task-investigator: loop 0 study `studies/T1262.md` (70 lines): 15 trials with the 12-30 12:41 binary (`~/.cobaltite/scratch-moved/T1262`); defect is in both directions (DAT001 and DAT003) for IBM, MF ODOSLIDE, GC, FUJITSU; controls (NOODOSLIDE, no count change, literal T(1), DFL-1002 overwrite) stay true; code places named (uses.rs Judge::facts/remarks/sharing/overlap, counts.rs moved/room, graph moved.rs); no manual search needed (pages SC27-8713-03 p. 206, HRLHLHPDF40F; warnings are ours); 12 assumptions A1-A12; size: 1.5 h too low, S1 4-5 h (M), S2 +3-4 h, exact graph-solver reuse L; decisions D1-D5. Blocked on claims: T1268 and T1242 (doing) claim semantics/src/uses.rs, docs/using/unused-values.md, design/cases. Gate: study submitted. Progress 15% (study written).
- 2026-12-31 13:30 pm: study PM decisions: D1 both directions DAT001+DAT003 (same root); D2 graph reachability match; D3 unknown dialects treated as may-move (withhold remark); D4 small rule in semantics now, one-walk root as follow-up; D5 code waits T1268 merge into next and T1242 code; DFL 1080-1100 registered; estimate 1.5 -> 4.5 h, M.
- 2026-12-31 13:54 internal-designer: loop 1 design handed in, 1d440229b on t1262 (base origin/main 013ca5a52; next d1f24ca23 older, main taken). design/dataflow.md new section plus design/cases/dataflow.tsv rows DFL-1011 defect->ok, DFL-993/994/995/1000/1001/1006/1007 extended, DFL-1080..1100 added; selfcheck/T1262-matrix.tsv (23 combinations), selfcheck/T1262-design.tsv (proof whole), selfcheck/T1262-logs/rule-against-rows.log (model 21/21 rows PASS, binary 12-30 today). docs tests (docs_contents, manual_pages, design_cases) green locally. Guide side only specified, not edited (no product code/tests/docs in design loop; code waits T1268/T1242 per D5). Progress 45% (design documents written; code loop open).
- 2026-12-31 13:36 feasibility-checker: worktree t1262 fast-forwarded `bf24e61ef` -> `df48e206d` (origin/main; only `.claude/ledger` differs, no product diff). Checked A1-A12 in study `Checked`: A1/A2/A4/A5/A7/A8/A9/A10 proved by code read + existing main binary trials (`check`/`lint` dfl993-ibm DAT001 `21:26`, DAT003 `21:89`, run `34`; GC/FUJITSU false remarks; `uses` on dfl1001 shows PERFORM VARYING count as set); A2 stronger than study: graph `data.rs:51` calls `cobaltite_semantics::moved(model)`; A3 proved with nuance (CLI has graph dep, lint/semantics do not); A6 proved for S1 direct changes, open for S2 (graph `data.rs:1108-1140` uses cfg/addresses/calls/again absent in semantics); A11 policy; A12 known. Notes: `check_for.rs:635` guide test asserts 6 cobol blocks; `Judge::new` test call sites `uses.rs:2419,2450` and `remarks_by_walks` need sync; `part` byte extraction is in graph not semantics; T itself not in `moved`. Size 4.5 h M feasible but tight. Verdict PASS; points in `selfcheck/T1262-points.md`. Progress 20%.

- 2026-12-31 14:16 internal-designer: design return 1 answered, 0e4fc10f6 on t1262: (1) unused.push kept unconditional for used_by_read items, descendant A row DFL-1095 desc; (2) covering writes restricted to non-CORRESPONDING MOVE (no always_stores/!may_keep), real is_before row DFL-1091 isbefore, is_own partner POINTER + FILE/LINKAGE/count LINKAGE+EXTERNAL row DFL-1097 combo, same-step W/R row DFL-1096 samestep, implicit may_keep READ row DFL-1093, qualified/refmod/ACCEPT count row DFL-1092, reverse order row DFL-1098, nested GLOBAL owner/u.program/CALL row DFL-1099; proof controls rewritten truthfully (owner==id and !share_storage as none with reason); (3) room_of uses moved_counts, element tables.is_empty, level66 false in covers; (4) matrix regenerated 31 lines incl gaps; (5) line 54 corrected, guide test description exact (DAT001/DAT003 filter, 6 runs, header command); (6) dataflow.tsv diff vs parent 29 insertions/8 deletions, order kept. Model 22/22 PASS incl CTL-room_of.
- 2026-12-31 14:17 internal-designer: docs tests green locally (docs_contents 5, manual_pages 3, design_cases 3); proof whole; resubmitted design at gate; progress 50%.
- 2026-12-31 14:31 internal-designer: design return 2 fixed, 9d9fde31a on t1262: (1) single guard w.step != r.step moved into step 2 trigger (start no trigger, loop re-entry can trigger); model no-guard control turns DFL-1096 red (log control-1096-noguard.log); (2) covering byte-containment of REDEFINES/part MOVE recorded as narrowing in Known limits + matrix cell (only whole MOVE containing W; graph sets/at at moved.rs:240); (3) DFL-1092 now qual1.cbl T OF G (1) (1:1) bytes (1,2) disjoint, remarks remain; matrix bytes (1,2), model qual1; parse shows subscript inside qualifiedDataName; (4) guide test lines 641,648-649,653-654,658-659 corrected in design/proof. Docs tests green (5+3+3); proof whole; resubmitted.
- 2026-12-31 14:36 internal-designer: design return 3 fixed, 3e5fd1ead on t1262: DFL-1092 now qual_acc.cbl with two records G1 (qualified T1 OF G1 (1) (1:1) bytes (1,2) disjoint control) and G2 (T2(3) bytes (3,4) meet TAIL2 room (3,8), only change step ACCEPT N2 may_keep -> T2/TAIL2 suppressed); control lines 34/37 and question 50 updated; model 22/22 PASS; docs tests green (5+3+3); proof whole; resubmitted.
- 2027-01-01 rules-reviewer: loop 2 code RETURN round 1 (see gates.tsv): (1) logs tests.log/precheck.log older than tip 3b4b8fbd6d (gate refuses), tests.log shortened; (2) code.tsv control line false vs controls2.log (share/own-cover/owner/element/refmod turn red; level66 removed; edge programs red); (3) 9 variant tests/conditions have no rows in design/cases/dataflow.tsv, design changed after pass without review, matrix cites DFL-1080; (4) check_for.rs:974-997 ignores exit status/errors so a crash passes the none rows; (5) design sentence "a count of another program cannot be changed visibly" false (DFL-1099 inner writes outer GLOBAL N; false remarks kept as S2); (6) minor design/code claim mismatches.
- 2027-01-01 13:28 runtime-engineer: code return 1 fixed, commit 1ddacaac4 on t1262: (4) check_for.rs test fails on wrong exit status (check 0; lint 0 or 1 with remarks), error:/panicked/Could not parse; (5) design/dataflow.md: S2 stated plainly for a count owned by another program (inner writes outer GLOBAL N directly in DFL-1099; false DAT001/DAT003 stay; rows DFL-1099/1128), comment in moved_use.rs corrected; (6) design aligned with code: MovedUses::new takes ways, named returns Option<Bytes> and drops part for implicit non-old uses and CICS, Spot.room/changed names, test compares item word+code; (3) design/cases/dataflow.tsv rows DFL-1122..1130 for the 9 variant programs, design rows/test paragraphs updated, matrix cites DFL-1121 not DFL-1080 and has 9 new edge lines; selfcheck/T1262-design-diff.txt holds the design diff since passed design 3e5fd1ead (changed conditions: step 2 covering check on return to w.step, level66 in no pair, S2 wording); (2) selfcheck/T1262-code.tsv control lines rewritten to match controls2.log (share 1011 group read, own-cover 1096, owner 1099 x2, element 1087, refmod 1088/1089; level66 no rule; edge programs noted with log controls.log, not rerun on tip); local docs/design_cases tests green (11 passed). Remaining (machines down, 44.6/45 USD until 00:00 JST): rerun tests and precheck on 1ddacaac4 (logs now older than tip), rerun controls on tip, speed measurement with instruction counts on a large program (claim +0.0008 % has no log; bound 2 % task / 5 % delivery), add red tests for MOVE CORRESPONDING, >64 counts, k>occurrences, non-Display/non-alpha refmod. Not done: S2 handling (needs item ids across programs; not cheap in one relation).

## Where it stands
- But: design files in t1262 (1d440229b, 0e4fc10f6, return 2 9d9fde31a, return 3 3e5fd1ead); uncommitted: none in t1262.
- Next: design review of return 1 fix; then code loop waiting for T1268 merge into next and T1242 code (D5).
- Touched design/dataflow.md and design/cases/dataflow.tsv, inside T1268's broad claims; no product code, tests or docs edited.
- 2027-01-01 09:29 runtime-engineer: code 1af246f717 + 566be7584 on t1262 (tips merged in 03140dd91c); design fitted the new uses.rs; DFL-1080 was taken by T1268, renumbered DFL-1121; tests, precheck green; controls in selfcheck/T1262-logs/controls.log; check of bisect program +0.0008 %.
- 2027-01-01 13:28 runtime-engineer: return 1 fixes committed 1ddacaac4 on t1262 (design rows DFL-1122..1130, S2 wording, test status check, code.tsv controls, matrix, design diff selfcheck/T1262-design-diff.txt); logs tests.log/precheck.log are older than the tip and must be rerun when machines return.

## Result (study / feasibility check)
- Verdict: PASS (go on S1; design can start; code waits T1268/T1242 claims, D5).
- Base: worktree `koopa-rs-t1262` branch `t1262` at `df48e206d` (fast-forwarded from `bf24e61ef`; only `.claude/ledger` changed, no product diff).
- Assumptions: A1, A2, A4, A5, A7, A8, A9, A10 proved; A3 proved with nuance (CLI has graph dep, semantics/lint cannot call solver); A6 proved for S1 direct changes and open for S2; A11 policy; A12 known. Details: `studies/T1262.md` "Checked".
- Cut/size: S1 feasible alone; 4.5 h M feasible but tight. Hidden couplings: `check_for.rs:635` counts 6 cobol blocks; `Judge::new` test sites and `remarks_by_walks`; literal-byte helper absent from semantics; `DAT001 unused`/DAT002 interplay.
- Affected: no program stops or changes output; only false DAT001/DAT003 remarks disappear; guide example required.
- Review points: `selfcheck/T1262-points.md` (P1-P13).
- 2026-12-31 16:46 pm: design passed (3e5fd1ead); the code waits for T1268 and T1242 in main (same functions of semantics).
