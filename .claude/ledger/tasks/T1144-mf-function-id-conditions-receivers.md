---
id: T1144
title: MF user functions, slices 4 and 5: conditions, and functions in subscripts of receivers
short: MF 自定义函数：条件与接收方下标
state: running
priority: high
size: S
estimate_h: 10
actual_min: 17
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1144
branch: t1144
depends: [T0966, T1126]
evidence: []
claims: []
progress: 15
started: 2026-12-31 12:50
updated: 2026-12-31 13:09
---

## Brief

Slices 4 (15 rows) and 5 (5 rows) of design/mf-user-functions.md. Slice 5 needs T1126 (page: What is needed from evaluate-when.md).

## Log
- 2026-12-31 12:50 task-investigator: started; read task, design/mf-user-functions.md (slices 4 and 5), evaluate-when.md, gate in user_functions.rs, activations.rs, when.rs.

- 2026-12-31 12:56 task-investigator: study written, studies/T1144.md (108 lines); trials in /tmp/T1144/p with binary 12-30 12:41, compiled clang 23, Java 17. Gate rows 251/271 refuse all slice 4/5 forms; 108/109 hold today; coverage+function refused (activations.rs:71); EXTERNAL/RETURN-CODE refused in function (row 293 blocked on slice 2). when.rs lacks Role::Given, End::Activate operands, known over blocks. Estimate 4 h too low: ~9-11 h, 6 slices. Progress 15%: study done, not yet submitted.
- 2026-12-31 12:57 task-investigator: origin/main moved 1b73754d4 -> 7422a14af (batch 305) and changed interp lib.rs, ir statements.rs, llvm emit.rs, semantics user_functions.rs, design/evaluate-when.md; worktree is behind, re-cut before design. Gate submitted.
- 2026-12-31 13:09 feasibility-checker: merged main 45004a944 into t1144 (fast-forward). Read code; reran trials with --dialect mf. A1/A3/A7/A8 proved, A2/A6 feasible (reading), A5 partly (no beside.rs; 287 needs new static summary + registry point; D4 browser search missing), A4 deferred/open. Cut returned: 2 reuses 1's split helper, 287 needs 2, 6 reuses 5's prepare/emit (not hard); one task is 10 h XL with size S, claims [], T1146 claims ir/java/native/llvm; 287 browser search open. Checked table in studies/T1144.md §9. Gate: return study.

## Time
- 2026-12-31 12:50 → 12:57 task-investigator (7 min)
- 2026-12-31 12:59 → 13:09 feasibility-checker (10 min)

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

Feasibility check (2026-12-31 13:09): RETURN on study/cut; all technical assumptions proved or feasible; see studies/T1144.md §9 Checked. A1/A3/A7/A8 proved by reading (conditions.rs flatten/Reader; block/end + interp 2053/llvm 3522; five evaluate-when additions absent; EXTERNAL/RETURN-CODE gate); A2 and A6 feasible but new work (one_in_each unit walk; prepare/emit activation, MOVE targets eager, arithmetic Form temp + REMAINDER); A5 only partly: row 287 needs a static function-effect summary, a new registry point and the D4 browser search (evidence record is WebSearch only); A4 deferred. Slice 2 reuses slice 1's split helper, 287 needs slice 2, slice 6 reuses slice 5's prepare/emit (5 before 6 is order, not hard dependency). No interp/llvm/native/java code change needed for this cut. Returned because: 10 h with size S is XL (estimates.md: >8 h must be split; §7 sums 7.5-8 h + 287 ~1.5-2.5 = 9-10.5 h, code read 10-14 h), one task over four slices is too big for one design/code loop; claims [] and T1146 running claims crates/cobaltite-ir/src; Brief still says slices 4 and 5; 287 point lacks the browser search the study D4 names. Split e.g. (1+2) / (5+6) / 287, set size/claims, then PASS.

## Notes for others
- 2026-12-31 13:00 pm: study PM decisions: slices 1,2,5,6 now (~6 h) + 287; slices 3 (points) and 4 (coverage 248) deferred (3 needs browser search/ruling; 4 separate task); row 293 waits T1200 items 2,8; T1144 before T1047; estimate 4 -> 10 h.
