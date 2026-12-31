---
id: T0048
title: "IBM: rest of the record area through pointers, and after a failed READ"
owner: runtime-engineer
state: merged
priority: high
size: S
actual_min: 82
progress: 90
started:
finished:
worktree: ../koopa-rs-t0048-call-reach
branch: t0048-call-reach
depends: []
claims: [crates/cobaltite-ir, llvm, native, runtime, java, interp: the CALL]
evidence: []
commits: [75ca2e8de, 45dfbcc38]
updated: 2026-12-30 23:08
batch: 302
estimate_h: 2
---

## Brief

todo.md "Execute more of COBOL": using the rest of the record area after a shorter record is told only up to a statement not followed (ACCEPT, STRING, CALL), not through items pointing into the area, nor for files whose records all have the area's length; after a failed READ the whole area is undefined (Language Reference 6.4 "READ statement notes") and that is not told.

## Time
- 2026-12-30 12:26 → 12:44 task-investigator (study of T1158 and T0048 together, 18 min)

- 2026-12-30 12:48 → 13:02 feasibility-checker
- 2026-12-30 13:03 → 13:57 internal-designer (design of slice 1, 54 min)
- 2026-12-30 14:06 → 14:12 internal-designer (review 1)
- 2026-12-30 14:13 → 15:12 runtime-engineer, code of slice 1 (59 min)
- 2026-12-30 15:18 → 15:21, 15:57 → 16:02 runtime-engineer, return 1 of the code
- 2026-12-30 22:45 → 23:08 runtime-engineer (23 min)

## Log
- 2026-12-30 16:02 runtime-engineer: return 1, points 1 to 5 written, NOT run and NOT committed (no pool machine): changes lie in the worktree on top of 75ca2e8de. cargo check of cobaltite-llvm and cobaltite-cli --tests (also --features mq) without errors, docs tests 11/11. The machine went away in the first run; a commit made for it (f7ec65174) was taken back.
  **The one run for tomorrow: `bash ~/.cobaltite/scratch-moved/T0048-code/tomorrow.sh`** (compile, guide, three_ways, flow_trace, format, graph_warnings of the new programs; precheck against 75ca2e8de; the MQ test with its queue manager; log tomorrow.log beside it). Green: commit with `git commit -F ~/.cobaltite/scratch-moved/T0048-code/msg2`, logs to selfcheck/T0048-logs, `gate.py submit T0048 code`.
- 2026-12-30 15:12 runtime-engineer: code handed over: 75ca2e8de in t0048-call-reach (batch301 merged at adad5a5f3). Rules 1 and 2 in one commit, as 1 alone reads undefined bytes. Precheck green (commit, text, check, clippy, rules, results, tests: compile, arithmetic_cases, lint, three_ways 128; options 43; ir 23; files_and_calls 45; runtime 286); flow_trace 48, format 60, graph_warnings 12, call_cases, file_cases, control_cases, mq_mode, cics, described, dli, objects green. Controls: selfcheck/T0048-code.tsv.
  Two words of design/unknown-contents.md, "In run and compiled programs", for the designer (page not changed): (1) the question comes AFTER cbl_eib_arguments, not before it, as "Order" and run have it; (2) cbl_used_by_answer does not ask Ctx::answers itself, but cbl_answered before the arguments are found, else a compiled `CALL 'NONE' USING E(9) ON EXCEPTION` in a program called ends at the subscript where run does the phrase (undefined-call-passed-on-none-ibm.cbl).
  Two programs more than the rows ask: undefined-call-part-longer-ibm (UKC-085, a length known only to the run) and undefined-call-longer-full-ibm (UKC-086, the end of the record).
- 2026-12-30 14:12 internal-designer: review 1 answered, 6c226762c: Java as today, own lists for run and compiled, rows UKC-128 to 131 (128: RETURNING in Java, open for T1232), reasons for areas, ENTRY and USING A A; docs tests 11/11, proof whole.
- 2026-12-30 13:57 internal-designer: design of slice 1 handed over: ba3906167 in t0048-call-reach, design/unknown-contents.md (CALL) and rows UKC-070 to 127, selfcheck/T0048-design.tsv (gate proof: whole), docs tests 11/11 on the commit. Departs from studies/T0048.md section 9 in one point: a parameter passed on is asked for at the CALL which passes it on, not by a reach through all programs. Two traps found: RETURNING loses its mark before the CALL (wrong result today with ON EXCEPTION), and LINK with a LENGTH behind the parameter.
- 2026-12-30 13:02 feasibility-checker: **slice 1 PASS** with the rule of studies/T0048.md section 9; **slice 2 RETURN**: not before slice 3, as `refused_calls` would refuse valid programs before the run (`g/keepone`). Assumption 1 is refuted as written (the IR has no length, and a program called passes its parameter on), but one field and one function in cobaltite-ir give it to run, compiled and Java. Points P11 to P14 added.
- 2026-12-30 12:44 task-investigator: study written, studies/T0048.md: one point of the brief closed, three open, one new (a valid CALL stops); 4 slices; slice 1 = what a CALL uses; points in selfcheck/T0048-points.md.

- 2026-12-29 pm: takes over T0468 (brief: tasks/done/T0468-ibm-record-area.md); its points are part of this task.

- 2026-12-21 pm: entered from docs/todo.md

- 2026-12-30 22:45 runtime-engineer: take over from pause (return 1 of code). MQ lane of batch 302 trial failed only in the new test rest_of_a_shorter_record_p320_q101760_: its in.toml has no files entry and the program opens ASSIGN TO 'f.out' (test fault, not the change); added other-files = 'environment' to in.toml. Testing on the pool.
- 2026-12-30 23:08 runtime-engineer: 45dfbcc38 in t0048-call-reach (return 1 answered, P17 to P19, UKC-132 to 134; MQ test description has other-files = 'environment'). Pool: precheck 45dfbcc38 against 75ca2e8de ok (commit, text, check, clippy, rules, tests; 45 rules, 124 cli, 2 llvm); compile 102 undefined-call programs (1 ok), arithmetic_cases the_guide_on 8 ok, three_ways 86 programs (38 differ, lists), flow_trace 48, format 60, graph_warnings 12; MQ against a real queue manager: rest_of_a_shorter_record_p320_q101760_ and returning_of_a_call ok (2 passed). Logs in selfcheck/T0048-logs; proof whole. Submitted for code review.

## Result

### For the code of slice 1 (internal-designer)
- Design: design/unknown-contents.md of t0048-call-reach, "CALL", "Refusals"; rows UKC-070 to 131. No change in cobaltite-java: T1232. Rows of state `defect` get their test and `ok` or `refused`; those of `no-test` get one where they have `read`.
- Three rules, three commits: 1 the question about the rest (with the CICS check of LINK and XCTL, without which it would let bytes through); 2 RETURNING; do 2 first or together, as 1 alone reads undefined bytes in `CALL 'SUB' USING R3 RETURNING R2`; 3 docs of both, in the commit of each.
- Tests: programs `undefined-call-*-ibm.cbl` in apps/cobaltite-cli/tests/compile with `.shows` (run and compiled; three_ways adds Java, so each which Java stops needs its line in differences.tsv or messages.tsv, cause: not yet in Java), the two changed tests of options.rs, and UPASSP of files_and_calls.rs, which compares Java with run and needs the stop of Java as its own expectation. Pages that change: `told` lines of selfcheck/T0048-design.tsv.
- The programs of the trials: ~/.cobaltite/scratch-moved/T0048-design (`*.cbl`, `feas/`, `t3/`), logs selfcheck/T0048-logs.

## Notes for others
- 2026-12-30 23:08 runtime-engineer: batch 302 integration finding, not from 45dfbcc38: in the trial run of 6fa19ec44 compiled_programs_do_what_run_does failed on undefined-call-dli-ibm and undefined-call-passed-on-dli-ibm. T1142/T1143 (f6ea0f3bb) made is_routine include asks_for_dli (crates/cobaltite-interp/src/library.rs), so Callable::Described skips check_behind_answered for DL/I and the new PCB check reports "the second argument of CALL 'CBLTDLI' SUB is not a PCB which IMS gave the program" instead of UKC-113/114's message. design/dli.md (DL/I asks for its bytes) and UKC-113/114 need one decision; the programs have no valid PCB. On 45dfbcc38 alone both pass.
- 2026-12-30 13:45 internal-designer, seen while designing, none of slice 1: (a) CANCEL, and each statement which does not tell what it changes, forgets all marks of its program, so `CANCEL 'SUB' DISPLAY R` shows undefined bytes without a word in the three ways (documented as a rule in unknown-contents.md, "not followed"; T0048-design/cancelafter.cbl). (b) Micro Focus: ACCEPT X FROM ENVIRONMENT without the variable, CALL 'NONE' RETURNING X ON EXCEPTION DISPLAY X shows X (mfret.cbl): the same defect as rule 2, left as it is, since the PM wants all of MF to go on. (c) A GLOBAL file stops each CALL, also of a program which is not contained: could ask who is called now. (d) A record with OCCURS DEPENDING ON passed BY REFERENCE stops after each shorter record, by LR p. 206; it is a common form, and BY CONTENT is the way out: the guide should say so.
- 2026-12-30 13:02 feasibility-checker: new defect, wrong result today: a RECURSIVE caller reads a shorter record while the program called has its record; undefined bytes are shown in silence, run and compiled (`~/.cobaltite/scratch-moved/T0048-feas/g/rec.cbl`). Fits slice 3.
- 2026-12-30 04:24 pm: backlog check: 60 points, next batch: Micro Focus is met too, which the brief does not say; a refusal would stop MF programs which run today, so the policy is a decision.

## Decisions of the PM, 2026-12-30 13:05
Batch 302: slice 1 (a valid program stops at the CALL), after feasibility of its assumption (each way knows the parameter lengths at the CALL); then slice 2. Slice 4 (use of the area after a failed READ): first the web search, then a point of the policy; as it stops MF programs which run today, the user is asked with the result of the search.
- 2026-12-30 13:05 pm: this task is slice 1 only; slices 3, 2, 4 are T1184, T1185, T1186.
