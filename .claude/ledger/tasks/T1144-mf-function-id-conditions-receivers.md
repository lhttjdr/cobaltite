---
id: T1144
title: "MF user functions: conditions and EVALUATE without points (T1144 slices 1+2)"
short: "MF 自定义函数：条件与 EVALUATE 定点（切片 1+2）"
batch: 308
state: merge-queue
priority: high
size: M
estimate_h: 4.5
actual_min: 418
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
progress: 100
started: 2026-12-31 12:50
updated: 2026-12-31 20:53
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
- 2026-12-31 runtime-engineer: delivery 306 on main; change carried as ONE commit on main c377f0b92c, branch t1144-2 (worktree reset to it, t1144 kept). 40/40 user_function_cases. Added beyond the passed design (to be read by the code reviewer): a left out subject with a function behind a part which can be left out is refused (A = 1 AND F (X) = 1 OR 2 would read a result without activation); EVALUATE subjects which cannot be held are refused; computes_only takes a volatile intrinsic and a form without receiver as doing something; design examples of MUF-111 and the expression/item subjects corrected (they contradicted the MUF-278 rule).
- 2026-12-31 19:10 design-reviewer-e: RETURN design (561c85487a, the four points beyond the passed design; read, plus trials of plain programs with the main binary of 12-30; the branch itself was not run).
  1. Left out subject, WRONG by the page: `SHOW (X) = 1 OR 5` runs with one activation (MUF-111, guide, design l. 505). fti1742953047321 (VC 12.0): "as if the last preceding stated subject were inserted", and pbj1742953047391: relations are taken "following the expansion", functions get a value "if and when the conditions containing them are evaluated". So SHOW (X) = 1 OR SHOW (X) = 5: two lines with X 5; and in `A = 1 AND SHOW (X) = 1 OR 5` the last part activates by itself. Either activate at each abbreviated leaf, or refuse as not yet where the function is not computes_only; pure functions can run in both forms. The refusal of the AND form is allowed only as "not yet", but its reason in guide and design is not the page's. Rows: one for SHOW alone, OR, AND; one for a pure function.
  2. Held expression, WRONG RESULT: statements.rs:2924 shapes with wanted = decimals(&e), which for a quotient is that of the dividend (operands.rs:1568), so X / 2 with X 5 is held as 2. `EVALUATE X / 2 WHEN 2 ... WHEN SHOW (X)` takes WHEN 2; without a function main says OTHER, and WHEN 2.5 matches (tried). compared_as_is takes the decimals of both sides. Refuse a quotient or power as not yet, or hold with the decimals of all objects. Rows: X / 2 with WHEN 2 and WHEN 2.5.
  3. Its remedy "MOVE the subject to an item" is not possible for an expression (`MOVE N * N TO W`: not understood, tried); the test uses COMPUTE. The words have to say COMPUTE there. The refusals themselves are right as not yet (MUF-250); row missing: a subject in floating point.
  4. computes_only: volatile intrinsic and unfound receiver count as doing something: right, the safe side. For the unfound receiver name a program and its row, or say in the comment that none reaches it.
  5. NOT arm of check_inherited: no row needed, no program reaches it: an abbreviation behind a closed parenthesis is not parsed (tried `NOT (...) AND 2`, `AND = 2`, `AND NOT = 2`, `OR > 2`). Say so in a comment.
  6. Corrected examples (MUF-111 with Y, the two subjects): right, they agree with MUF-278.
  Missed before (in the passed design): a function in an object which changes what the subject reads. `EVALUATE X WHEN CHANGE (X) ... WHEN 3 ... WHEN 5` gives 5 by HRLHLHPDF903 and 3 by vir1742952952903 ("derived separately for each WHEN clause"); the same for `EVALUATE ADDUP (X Y) WHEN CHANGE (X) ...`, though ADDUP is computes_only. The pages differ as in 083, but it runs without a word (MUF-250 expects 5). It needs the stop of 083 at the next WHEN.
  Common cause of 1, 2 and the last: a value is kept and used again without asking whether the page evaluates it again, or whether the copy is exact.
- 2026-12-31 19:39 internal-designer: design round 4, 7be64ee9c0 on t1144-2 (design page and table only). Rule: a value is used again only where the page evaluates it once or nobody can tell; no subject of EVALUATE is copied. Model of both page readings against the rule: 1,000,000 random statements, 0 against; 58 statements of the rows, 0 against; each condition dropped alone fails (selfcheck/T1144-logs: rule-model.py, rule-against-rows.log, controls-of-the-rule.log). Branch 561c85487a tried with 65 programs (branch-561c85487a.log, -2.log).
  **What the code has to change** (the engineer's own points 1, 2, 3, 6, 7 of the code review stay his; the page now has the rule for 1, 2, 3):
  1. conditions.rs: delete `check_inherited` with its message. `Leaf.subject` for every relation (`Item::Object`) without a written subject, also the first in parentheses (`SHOW (X) (= 1 OR > 4)` and `= (1 OR 5)` end in an internal error today). `compile_part` emits the function of `subject`, then that of `nodes`; both doing more than compute: words of 277, before 278.
  2. activations.rs: `emit_activation(key, own, outside, node)`; `outside` is asked only when `computes_only` is false; a condition-name stands for its item.
  3. statements.rs: no hold of value subjects: `held_subject`, `subject_not_held` and the value arm of `hold_subject` go, with their messages; the subject goes to `selection` as in `evaluate_plain`. Flag of a condition subject stays.
  4. statements.rs: expanded subjects (all objects partial expressions) are activated in each leaf; before anything is emitted the checks "two functions", "compared both ways" and the `outside` table; new stop where an object does not match; no stop for a partial expression behind a matching WHEN.
  5. user_functions.rs: an item below RETURNING counts as RETURNING in `computes_only` (point 5 of the code review); one function for "partial expression", parentheses taken off.
  6. Tests: programs of rows 410 to 425 and of the rewritten rows; those which change are named in the page, "Tests" (the CHANGE programs of 250, the "cannot be held" ones, 293 with subject A; RND and VAR are rows of 287).
  7. Guide en, zh, ja: the bullets of the left out subject and of a subject which cannot be held go; two examples more (17 programs); graph_and_lint gets the program of MUF-425.
- 2026-12-31 19:41 design-reviewer-e: PASS design round 4, 7be64ee9c0. Read: the page, rows 080, 083, 111, 119, 250, 285, 287, 293, 410 to 425, model, logs, fti1742953047321, pbj1742953047391, vir1742952952903, HRLHLHPDF903. Own run of the model with another seed: 150,000 statements, 0 against the pages; three conditions dropped alone fail again. The branch was not run by me.
  - My return: left out subject activated again (410 to 414); no copy, X / 2 compared as without a function (416); the impossible MOVE is gone; an object which changes the subject is refused (417). Code review 1 to 5: 415; 422 (units, parentheses); 416; 423.
  - `EVALUATE X WHEN CHANGE (X)` refused before the run: right, the pages give two results behind the first WHEN, and within one relation no order is told. The MOVE gives one certain meaning, X as changed; who wants the old X moves X first: the guide example should say so.
  - Across ALSO (419, 420): right, both pages agree only where the subject stands before the object.
  - The three known limits may stay: (a) two refusals or stops of programs with one result, both "not yet" with a MOVE; (b) an error inside a function which only computes: the result is that of one page, but it is not told at the run, so the guide has to name it; (c) CURRENT-DATE as subject is read as without a function of the user, no new question.
  - Not for the verdict, wording: "Known limits", computes_only still says "only the RETURNING item"; step 5 and MUF-423 have the items below it too. The rule is clear, the sentence follows with the code.
- 2026-12-31 20:03 runtime-engineer: code to design round 4 (7be64ee9c0), points 1 to 7 of the designer and 1, 2, 3, 6, 7 of the code review; rows 410 to 425 tested run and compiled (425 graph); one commit 98d4c3d572 on main cfbcded96c (t1144-2; unsquashed history in t1144-2-history).
- 2026-12-31 20:18 runtime-engineer: the five points after 98d4c3d572 done: guide tells the two EVALUATE refusals before the run; file program of MUF-080 compiled too; MUF-425 program = 10; comments; rows MUF-426 to 430 (run and compiled). Commit dd2ec637d0; unit.log: 40/40, design_cases 5/5, docs 6/6, check clean (one red run of design_cases in it: page edition of MUF-430, corrected, rerun).
- 2026-12-31 23:04 code-reviewer: b6114650b7 (t1144-sticky, for 308): RETURN on one point: rows MUF-431 and 432 cite HRCDRHCDIR6S (ED 7.0 en), which is not in reference/; "ja" is right and stands uncommitted in the worktree. No fault found in code, tests and guide by reading; nothing was run. With exactly that correction committed the review holds.
- 2026-12-31 23:12 engineer: branch t1144-sticky (on batch308), b6114650b7 and 6c8240be46: what another function keeps with STICKY-LINKAGE"2" is an operand beside a function which changes it (MUF-431 IF, 432 EVALUATE, with look-alikes and the remedy). Pool on b6114650b7: user_function_cases 40/40, three_ways of the two tests 572 programs 0 differ, cargo check without warnings; design_cases was red there for the edition of HRCDRHCDIR6S, corrected in 6c8240be46. Logs: ~/.cobaltite/scratch-moved/t1144-s/.

## Time
- 2026-12-31 12:50 → 12:57 task-investigator (7 min)
- 2026-12-31 13:11 → 13:13 task-investigator (2 min)
- 2026-12-31 12:59 → 13:09 feasibility-checker (10 min)
- 2026-12-31 13:11 → 13:13 feasibility-checker (2 min)
- 2026-12-31 13:14 → 13:37 internal-designer (23 min)
- 2026-12-31 13:47 → 13:54 internal-designer (7 min)
- 2026-12-31 13:54 → 13:58 internal-designer (4 min)
- 2026-12-31 14:03 → 19:05 runtime-engineer (302 min)
- 2026-12-31 19:11 → 19:39 internal-designer (28 min)

- 2026-12-31 19:41 → 20:03 runtime-engineer (22 min)

- 2026-12-31 20:07 → 20:18 runtime-engineer (11 min)

## Where it stands (design loop)
- Design round 4 committed: 7be64ee9c0 on t1144-2, submitted for review. No code changed; 561c85487a is behind it in the points 1 to 7 of the last Log entry.
- Rows MUF-410 to 425 are new (410 to 424 `defect` until the code, 425 `no-test`); the range is not entered in row-ids.md.
- Next: review of the design, then code of points 1 to 7 with the engineer's own points.

## Result

Code loop, second hand-over: commit 98d4c3d572, branch t1144-2 (one commit on main cfbcded96c, 15 files). Code as design round 4. precheck ok on afb2788610 (selfcheck/T1144-logs/precheck.log; run results 1 changed, told in the commit message); the final commit adds two test cases (MUF-421 WHEN ANY, MUF-417 switch status): user_function_cases 40/40 and design_cases 5/5 on it (unit.log). Trailer now that of the project rules.

Code loop (runtime-engineer): commit 561c85487a, branch t1144-2 (one commit on main 73f5b4a77c, 16 files; old branch t1144 kept). precheck against 73f5b4a77c ok (selfcheck/T1144-logs/precheck.log): rules tables 46/46, user_function_cases 40/40, ir lib 25/25, semantics lib 46/46; run results 1 changed, told in the commit message.

Beyond the passed design, for the code reviewer to read: (1) refusal of a left out subject with a function behind a part which can be left out; (2) refusal of EVALUATE subjects which cannot be held; (3) computes_only counts a volatile intrinsic and a form without receiver as doing something; (4) design examples of MUF-111 and of the expression and item subjects corrected, as they contradicted the MUF-278 rule. Not pinned by a program: the Not arm of check_inherited, a float subject, computes_only for a form without receiver.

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
- 2026-12-31 22:48 pm: the gap with STICKY-LINKAGE"2" and two functions in one condition is real; refusal on branch t1144-sticky for delivery 308.
