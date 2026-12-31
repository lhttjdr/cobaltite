---
id: T1144
title: "MF user functions: conditions and EVALUATE without points (T1144 slices 1+2)"
short: "MF 自定义函数：条件与 EVALUATE 定点（切片 1+2）"
state: blocked
priority: high
size: M
estimate_h: 4.5
actual_min: 55
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1144
branch: t1144
sprint: 306
depends: [T0966, T1126]
evidence: []
claims:
  - crates/cobaltite-semantics/src/user_functions.rs
  - crates/cobaltite-ir/src/conditions.rs
  - crates/cobaltite-ir/src/activations.rs
  - crates/cobaltite-ir/src/statements.rs
  - crates/cobaltite-ir/src/searching.rs
  - crates/cobaltite-ir/src/lower.rs
  - apps/cobaltite-cli/tests/user_function_cases.rs
  - design/mf-user-functions.md
  - design/cases/mf-user-functions.tsv
  - docs/using/functions.md
progress: 45
started: 2026-12-31 12:50
updated: 2026-12-31 14:03
kind: code
phases: [study, design, code, unit]
---

## Brief

T1144 = slices 1+2 of studies/T1144.md: condition split (one End::Branch per simple condition at AND/OR/NOT/abbreviated in IF, PERFORM UNTIL/VARYING UNTIL, SEARCH WHEN; activation in its simple-condition block; gate opens these forms and row 251 loses them; SEARCH ALL refused; 108/109 tests) and EVALUATE without points (WHEN conditions and ALSO objects at their WHEN, subject once, two functions in separate simple conditions/objects): rows MUF-071, 080, 108, 109, 110, 111, 119, 234, 235, 249, 250, 269, 270. Size M, 4.5 h, two slices; no interp/llvm/native/java change. Not here: rows 223-225, 272, 273 (T1292, depends T1144), row 287 point (T1293, depends T1144), rows 083/293 (wait T1200 items 2, 8), row 248 coverage (deferred own task). T1144 before T1047. T1146 (running) claims crates/cobaltite-ir/src: coordinate.

## Log
- 2026-12-31 12:50 task-investigator: started; read task, design/mf-user-functions.md (slices 4 and 5), evaluate-when.md, gate in user_functions.rs, activations.rs, when.rs.

- 2026-12-31 12:56 task-investigator: study written, studies/T1144.md (108 lines); trials in /tmp/T1144/p with binary 12-30 12:41, compiled clang 23, Java 17. Gate rows 251/271 refuse all slice 4/5 forms; 108/109 hold today; coverage+function refused (activations.rs:71); EXTERNAL/RETURN-CODE refused in function (row 293 blocked on slice 2). when.rs lacks Role::Given, End::Activate operands, known over blocks. Estimate 4 h too low: ~9-11 h, 6 slices. Progress 15%: study done, not yet submitted.
- 2026-12-31 12:57 task-investigator: origin/main moved 1b73754d4 -> 7422a14af (batch 305) and changed interp lib.rs, ir statements.rs, llvm emit.rs, semantics user_functions.rs, design/evaluate-when.md; worktree is behind, re-cut before design. Gate submitted.
- 2026-12-31 13:12 task-investigator: feasibility returned on cut; study revised for PM split (T1144 = slices 1+2, M 4.5 h; T1292 = 5+6; T1293 = 287; 083/293 wait T1200; 248 deferred); Brief/size/estimate/claims updated; resubmitted.
- 2026-12-31 13:09 feasibility-checker: merged main 45004a944 into t1144 (fast-forward). Read code; reran trials with --dialect mf. A1/A3/A7/A8 proved, A2/A6 feasible (reading), A5 partly (no beside.rs; 287 needs new static summary + registry point; D4 browser search missing), A4 deferred/open. Cut returned: 2 reuses 1's split helper, 287 needs 2, 6 reuses 5's prepare/emit (not hard); one task is 10 h XL with size S, claims [], T1146 claims ir/java/native/llvm; 287 browser search open. Checked table in studies/T1144.md §9. Gate: return study.
- 2026-12-31 13:13 feasibility-checker: re-read revised studies/T1144.md (99 lines) and task file: cut slices 1+2 (MUF-071,080,108-111,119,234,235,249,250,269,270), Brief/rows/claims updated, T1292/T1293/T1200/248 out. PASS recorded; P1-P13 written to selfcheck/T1144-points.md. Notes for PM: T1146 (running) claims crates/cobaltite-ir/src, apps/cobaltite-cli/tests, docs/using*, design; T1268 (code returned) claims design/cases/ and docs/ -> all T1144 paths still claimed by another open task; narrow before design/code edits. 4.5 h is L by estimates.md (M 1-3, L 3-8), task says size M; title/short still say slices 4 and 5 / receivers.

- 2026-12-31 13:37 internal-designer: design written and committed bd2ebf859 on t1144: design/mf-user-functions.md Conditions (slice 4) rewritten (Shape split, prepare/emit activation, EVALUATE subject once/per WHEN/per object, computes_only, Operation::Fail for 083/287/293 as not yet, SEARCH ALL words, check/lint/graph unchanged, guide examples count 15); design/cases/mf-user-functions.tsv rows 071 080 108-111 119 234 235 248-251 269 270 277 278 283 285 287 293 updated, marks left for code loop. Today trials with 12-30 binary in selfcheck/T1144-logs/today.log: 13 forms refused (old words), 108/109 hold, remedies run. Matrix 43 cells; design proof whole; local-run docs 11/11 (design_cases 5, docs_contents 3, manual_pages 3). Open for PM: T1146/T1268 claims still cover paths; row 083/287/293 state refused with tests in code loop. Progress 45%: design done, code+unit left.

- 2026-12-31 13:54 internal-designer: design return round 1 fixed in 69d560d2a on t1144: every value subject held once (item copy same kind/size, expression hidden numeric, result direct), condition subject flag; computes_only broadened to INITIALIZE R and PERFORM without VARYING and narrow proof stated in Known limits and guide with MOVE way out; EVALUATE forms (TRUE/FALSE/ANY, FALSE subject, WHEN OTHER, bodyless groups, last-WHEN error, partial-expression/sign/class objects, classification by paired subject); gate rules for PERFORM varying/until and SEARCH ALL; branch_plan/test internals (undefined_on_failure, tested/debug_loop, statement_in order, is_simple removed, TAKEN comment); tests/marks/releases updated (at_both MUF-234 + both MUF-250, new-form in dialects_and_releases); guide example 1 SHOW (X) = 5 output YES/ACTIVATED 0005/YES/ONE; table 293/248 fixed; matrix 54 cells with policy level + text/group cells; design.tsv expanded; docs tests 11/11; proof whole. Resubmitted design gate.

- 2026-12-31 13:58 internal-designer: design return round 2 fixed in 420d609b8 on t1144: WHEN ANY exempt from FALSE/flag swap (Always(true) yes=next/no=nextWHEN) with tests FALSE/condition+ANY; partial-expression objects only value subjects, existing error "a value cannot be compared with a condition" tested under TRUE/FALSE/condition subject; value subject hold covers reference-modified part A (1:2) (same kind, part size) with test; SEARCH ALL check local in user_functions.rs (has_keyword private in uses.rs); Refusals With unguaranteed cell the same at every level; separate simple conditions test true-first IF F (1) = 2 AND F (2) = 3; matrix 55 cells; cause line added; docs tests 11/11; proof whole. Resubmitted design gate.

- 2026-12-31 14:03 runtime-engineer: code loop started; merged origin/next 4f41964d8 into t1144 (531c36478). Semantics gate/unit/computes_only, IR Shape/Plan prepare+emit EVALUATE, tests conditions_and_order + evaluate_without_points, guide en/zh/ja, compat row, TSV marks written; docs tests 11/11 pass; cli tests compile (local-run check). Waiting for a pool place for user_function_cases.

## Time
- 2026-12-31 12:50 → 12:57 task-investigator (7 min)
- 2026-12-31 13:11 → 13:13 task-investigator (2 min)
- 2026-12-31 12:59 → 13:09 feasibility-checker (10 min)
- 2026-12-31 13:11 → 13:13 feasibility-checker (2 min)
- 2026-12-31 13:14 → 13:37 internal-designer (23 min)
- 2026-12-31 13:47 → 13:54 internal-designer (7 min)
- 2026-12-31 13:54 → 13:58 internal-designer (4 min)
- 2026-12-31 14:03 → (open) runtime-engineer

## Where it stands (design loop)
- Committed on t1144: bd2ebf859, round 1 fix 69d560d2a, round 2 fix 420d609b8: design/mf-user-functions.md (Conditions (slice 4): split Shape, prepared/emitted activations, EVALUATE without points incl. TRUE/FALSE/ANY, WHEN OTHER, bodyless groups, partial expressions, subject hold once, gate rules for PERFORM/SEARCH, narrow computes_only, refusals, tests) and design/cases/mf-user-functions.tsv rows updated.
- No product code or docs/using edits yet (loop 2): gate opens IF/UNTIL/SEARCH WHEN/EVALUATE; SEARCH ALL refused; EVALUATE points stop at run via Operation::Fail when the function is not computes_only; rows 083/287/293 stay refused at the run; coverage 248 refused; rows 251/271 stay refused. Guide examples/count 15 in design.
- selfcheck/T1144-matrix.tsv (55 cells with policy level dimension, generated by script), selfcheck/T1144-design.tsv (gate.py proof whole), today trials in selfcheck/T1144-logs/today.log; docs tests passed (design_cases 5, docs_contents 3, manual_pages 3).
- Next: design gate review; then code loop (tests in user_function_cases.rs named in design). Open: PM narrow claims T1146/T1268; rows 083/287/293 table state changes to refused in code loop.

## Result

Study: see studies/T1144.md (full study, 108 lines). Summary:
- Question: slice 4 (17 rows: 15 function rows MUF-071, 080, 083, 108-111, 119, 234, 235, 248-250, 269, 270, 287, 293 + MUF-108/109) and slice 5 (MUF-223-225, 272, 273). Not here: slices 2/3 (T1200/T1201), recursion/Java (T1047), other sources (T1048), ANY LENGTH (T1145), graph edge MUF-146.
- Pages: pbj1742953047391, vir1742952952903, HHPFCHPERF0H, compatibility-guide-97 (conditions); HRLHLHPDF903 vs vir1742952952903 (EVALUATE subject/object: contradiction = MUF-083/287/293 points); qte1742953054580 (SEARCH, SEARCH ALL not yet); HRLHLHPDFA02, ipv1742952255825 (MOVE receivers), uuc1742953047803, aik1742952402134 (arithmetic). Search record docs/evidence/micro-focus.md#mf-user-functions; T1142 study notes a browser search due before the slice-4 points.
- Today (tried /tmp/T1144/p): all slice 4/5 forms refused by gate (user_functions.rs:1021-1042, 102, 1407); 108/109 short-circuit already right in run/compiled/Java (s108/s109/p108/p109); coverage+function refused (activations.rs:71); EXTERNAL and RETURN-CODE in a function refused (row 293 blocked on slice 2).
- Code: semantics user_functions.rs:996,1021,1407,822; ir conditions.rs:87-93, statements.rs:503,2549,2574,2589,2798,2815,829,866,2155-2245, searching.rs:131/215/306, activations.rs:64/71/180/216, held.rs:493/507/613, when.rs:56/262/576/630; interp lib.rs:1954/2053/2900/2919; llvm emit.rs:1893/3463/3522/5245, native coverage.rs:63; java lib.rs:353; graph data.rs:446, semantics areas.rs:51-58.
- Neighbours: when.rs/held.rs do NOT yet have the 5 additions of evaluate-when.md:443-451 (Role::Given, End::Activate operands, known/check_turns over blocks, MOVE receiver turns) — slice 5 builds them. T1047: T1144 need not follow; T1144 preferred before T1047; claims overlap on interp/llvm for coverage. T1156 (running) touches held.rs.
- Affected: none that runs today stops; coverage with function and two functions in separate simple conditions/objects become available; guide en/zh/ja, design, rows change.
- Assumptions A1-A8 for feasibility-checker (see study §6).
- Size: 4 h too low, ~9-11 h, size M/L; cut of 6 slices in study §7.
- Decisions D1-D5: cut (recommended 1,2,5,6 now ~6 h); row 293 with slice 2; T1144 before T1047; browser search for points; coverage row 248 now or separate.
- Worktree 1b73754d4 is behind origin/main 7422a14af (batch 305 changed files T1144 touches); re-cut before design.

Study revised 2026-12-31 13:12 for the PM split (studies/T1144.md, 99 lines):
- T1144 scope: slices 1+2 only — condition split (IF, PERFORM UNTIL/VARYING UNTIL, SEARCH WHEN; activation in its simple-condition block; check_beside per simple condition (activations.rs:180-214); gate user_functions.rs:1021-1042 opens; SEARCH ALL refused; rows 251 loses them) and EVALUATE without points (WHEN conditions and ALSO objects at their WHEN; subject once; one_in_each_statement per simple condition/object): rows MUF-071, 080, 108, 109, 110, 111, 119, 234, 235, 249, 250, 269, 270. Size M, 4.5 h, two slices (2 h + 1.5 h + tests/docs).
- Out of scope: rows 223-225, 272, 273 (T1292, depends T1144); row 287 point (T1293, depends T1144); rows 083/293 (wait T1200 items 2, 8); row 248 coverage (deferred separate task). No interp/llvm/native/java change. T1144 before T1047.
- Claims listed in frontmatter. Open for PM: T1146 (running) claims crates/cobaltite-ir/src (whole) and T1144 edits four ir files.
- Feasibility §9 kept: A1/A3 proved, A2 feasible, A4/A5 moved; worktree now 45004a944 (batch 305 merged).

Feasibility re-check (2026-12-31 13:13): PASS on the revised study (slices 1+2, fixed in studies/T1144.md §9 and in the worktree file, mixed with the earlier §9 paragraph above). Return points addressed: cut is two slices, 4.5 h, 13 rows; Brief and out-of-scope list agree; claims listed. Open for PM before dispatch: T1146 and T1268 claims still cover every T1144 path (design, design/cases/, apps/cobaltite-cli/tests, docs/*/using, docs/, crates/cobaltite-ir/src); 4.5 h is L by estimates.md while task says M; title/short stale. Points P1-P13 in selfcheck/T1144-points.md. Gate: pass study.

Feasibility check (2026-12-31 13:09): RETURN on study/cut; all technical assumptions proved or feasible; see studies/T1144.md §9 Checked. A1/A3/A7/A8 proved by reading (conditions.rs flatten/Reader; block/end + interp 2053/llvm 3522; five evaluate-when additions absent; EXTERNAL/RETURN-CODE gate); A2 and A6 feasible but new work (one_in_each unit walk; prepare/emit activation, MOVE targets eager, arithmetic Form temp + REMAINDER); A5 only partly: row 287 needs a static function-effect summary, a new registry point and the D4 browser search (evidence record is WebSearch only); A4 deferred. Slice 2 reuses slice 1's split helper, 287 needs slice 2, slice 6 reuses slice 5's prepare/emit (5 before 6 is order, not hard dependency). No interp/llvm/native/java code change needed for this cut. Returned because: 10 h with size S is XL (estimates.md: >8 h must be split; §7 sums 7.5-8 h + 287 ~1.5-2.5 = 9-10.5 h, code read 10-14 h), one task over four slices is too big for one design/code loop; claims [] and T1146 running claims crates/cobaltite-ir/src; Brief still says slices 4 and 5; 287 point lacks the browser search the study D4 names. Split e.g. (1+2) / (5+6) / 287, set size/claims, then PASS.

## Notes for others
- 2026-12-31 13:00 pm: study PM decisions: slices 1,2,5,6 now (~6 h) + 287; slices 3 (points) and 4 (coverage 248) deferred (3 needs browser search/ruling; 4 separate task); row 293 waits T1200 items 2,8; T1144 before T1047; estimate 4 -> 10 h.
- 2026-12-31 13:13 feasibility-checker: study PASSED (slices 1+2). Before design/code edits the PM must narrow the claims of T1146 (running: crates/cobaltite-ir/src, apps/cobaltite-cli/tests, docs/using, docs/zh/using, docs/ja/using, design) and T1268 (code returned: design/cases/, docs/), since together they cover every T1144 claim; or wait for their merges. Task size M with estimate 4.5 h: by estimates.md 4.5 h is L; title/short still say slices 4 and 5 and receivers.
- 2026-12-31 15:47 pm: blocked: code paused on purpose: carry-over of 303/304 has the machines first (user). Goes on when delivery 306 is pushed, on main, not on next; the changes so far are in its worktree.
