---
id: T1350
title: "Micro Focus: the index of a table in LOCAL-STORAGE or LINKAGE is shared by the activations of a recursive program"
short: "Micro Focus、IBM：递归程序中表的索引、PERFORM TIMES 的计数、节函数的结果被各层共用"
state: blocked
wait_reason: "代码已提交；等机器跑测试（今天的机器额度用完）"
priority: high
size: M
estimate_h: 5
owner: internal-designer
worktree: koopa-rs-t1350
branch:
parent: T1047
depends: []
after: []
claims:
  - crates/cobaltite-ir/src/lower.rs
  - crates/cobaltite-java/src/data.rs
  - crates/cobaltite-interp/src/lib.rs
  - design/control-flow.md
  - design/cases/control-flow.tsv
  - apps/cobaltite-cli/tests/control_cases.rs
  - apps/cobaltite-cli/tests/control_cases.txt
progress: 80
batch: -
kind: code
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

Root 3 of studies/T1047.md (assumption A10): the counter of an index is never in the storage of one activation. Prove it with a program first. Run, compiled and Java.

- **Rows:** MUF-167, its half for programs; new rows in the table of the design.
- **Pages:** HRLHLHPDF40F (ED 7.0 en), tables 1 and 2, NOREENTRANT
- **Left out:** Functions: T1352.
- Ground: main after delivery 308. Guide in three languages.

## Where it stands

- Committed on t1350: c9a535f5d3, 5ce6f4523a, 10b3577b9b. T1350 code, tests cases (control_cases.txt/rs, graph.rs) and guide en/zh/ja committed on t1350. Next: run control_cases selected CTL-373..401,415..425, graph test, index_json test, then selfcheck code.tsv, tests.log/suites.log/precheck.log and gate.py submit. Blocked: no pool machine (list empty at 12:49 JST).
- Uncommitted: none in the worktree; this ledger note only.

## Log

- 2027-01-01 12:53 runtime-engineer: code loop: Lifetime Statement/Call/Program; unset index flags/tell/SEARCH/subscript; own span; frames; Java; graph; cases CTL-373..401,415..425 (39+graph+json); guide en/zh/ja; docs tests 11/11 green locally; compile check of all changed crates + cli tests green locally. Tests/precheck NOT run: pool has no machine (12:49 JST, i-0c931adf3c7be009b reserved b311 and now list empty). commits c9a535f5d3, 5ce6f4523a; blocked on the pool for loop 3 (needs a machine: tests and precheck in the pool).

- 2027-01-01 12:05 runtime-engineer: started code loop; joined main cd1acc9869 into t1350 (clean); reading design/control-flow.md sections and rows CTL-373..401,415..425; feasibility patch at ~/.cobaltite/scratch-moved/T1350-feas as reference.


- 2027-01-01 12:04 design-reviewer: pass on db440d82a7 (read from c3efd53920): design and guide no longer attribute the index's 1 to data-without-value (1 in GnuCOBOL/ISO 1985 from initial_values/FirstValue::Initialized, X"00" for data without a VALUE; 538976288 RM/COBOL; 0 Hitachi); CTL-425 asserts values only for RM and ISO:1985, others status 0 and nothing told with the rules named; the earlier seven points stay answered.

- 2027-01-01 11:59 design-reviewer: correction c3efd53920 read (diff to f4d7ff5508): the seven points are answered (tell/told line without place and JSON position, Java indexNotSet/Cobol.index/Cobol.error/three_ways, index-of-each-call conditions in rows, serial SEARCH only, inside-table words for T, CTL-425, guide statuses). One point remains: the new paragraph and the guide say the index in the other dialects 'begins with the bytes which data without a VALUE has there (data-without-value: 1 in GnuCOBOL and ISO 1985, ...)'. That is untrue for GnuCOBOL/ISO 1985: data without a VALUE there is X"00" (0; see cleared() comment and design/probes), while the index begins with 1 because initial_values() gives indexes the number 1 when first_value is Initialized (initial_values in lower.rs), not because data-without-value is 1. Say the index begins as at the first CALL today: 1 in GnuCOBOL and ISO 1985 (initial_values), spaces (538976288) in RM/COBOL, 0 in Hitachi, and fix design and guide. Also CTL-425 names ACUCOBOL-GT and NonStop in its situation ('with the rules given') but gives no expected value for them, and the design's other-dialect list also has Fujitsu and ISO 2002+ while the row omits them and no value; state which rules and the expected values (or, for these, that only status 0 and nothing told is asserted).

- 2027-01-01 11:45 design-reviewer: return of design P11 to P13 (f4d7ff5508). Findings: (1) Java: `Cobol.noted` keeps warnings by text and prints `warning: text (reached n times)` with no place; `Cobol.index` has no place argument; rows (CTL-415 etc., java read) and the guide promise once for each place with `warning: <place>: ...`. The design names no Java copy of the words (`index_not_set`) and no cross-check, nor the Java exception/status for the SEARCH stop (ours, 3) against a subscript outside (255 MF). (2) `at` as `S.cbl:26:8` cannot be built in `cobaltite-interp` for `run`: the interpreter knows only (program, Position); the path is in CLI `Lowered.sources` (compiled `Ctx.meta.places`). Say where `at` and the merge key come from in run (e.g. key by (program, Position), format in `tell_of_run`), and align the line with run's other warnings (`file:line:col: warning: text`). (3) Rows CTL-392, 415 to 419 and 421 say only `S has the table T of 5 in LINKAGE`: without the condition for an index of each call (IBM RECURSIVE or THREAD/method; MF a LOCAL-STORAGE SECTION or RECURSIVE) the index stays shared as CTL-394 and the expected stop/warning never happens. (4) Words for a subscript inside the table conflict: the words list ('for the others, also a subscript which lies in the table') and the guide give the generic text, but CTL-389 says T(X + 1) inside is 'told with these words' after CTL-387's for-T words and the prototype log U_IBM_subrel has the for-T words; CTL-419 leaves it open. One answer, fixed in row/design/log. (5) Other dialects with per-call indexes: `index_is_of_each_call` is true for LOCAL-STORAGE in every program, so ACUCOBOL-GT, RM/COBOL, NonStop, Fujitsu, Hitachi and ISO 2002+ (run.recursion none) get per-call index storage, yet the warning/stop is asked only for MF and IBM: what such an index holds before SET and what is told is unstated, with no row or page. (6) Step 2 'SEARCH: before its loop a branch' must say serial SEARCH (format 1) only; SEARCH ALL ignores the old value and gives the index a value (CTL-420). (7) Guide: Java is not named in Who is affected or the new part; the SEARCH stop (stop of ours, status 3) against the subscript outside (MF run-time error 255; NOBOUND limit) is not told; the inside-long-table (OLDINDEX 8224) case is not stated. Row CTL-418 also reads as one sequence though SET X TO 3 before SET Y TO X would make SET Y TO X untold.

- 2027-01-01 12:02 internal-designer: return 3 answered in db440d82a7 on t1350: first index value in other dialects is as at the first CALL today (initial_values: 1 GC/ISO 1985, 538976288 RM, 0 Hitachi; not data-without-value); CTL-425 expects values only for RM and ISO:1985, status 0 and nothing told for the rest; design and guide corrected; docs tests green; proof whole.

- 2027-01-01 11:57 internal-designer: return 1 answered in c3efd53920 on t1350: warnings as other run.data.undefined-bytes (tell by text, line warning: <text> (reached N times), run --json position from place(), no tell_at); Java xIsSet + Cobol.index/indexNotSet copy, Cobol.error/plain exception statuses, three_ways; serial SEARCH only; index-of-each-call conditions in rows; inside subscript words for T; other dialects CTL-425; rows CTL-416-424 counts/merged lines, CTL-418 split; guide updated. Docs tests green; proof whole. CTL-425 is beyond the range in row-ids.md (415 to 424): PM to extend.

- 2027-01-01 11:27 internal-designer: return of design (P11 to P13) answered in f4d7ff5508 on t1350: design/control-flow.md "An index which was not SET in this call" and rows CTL-387 to 393, 415 to 424. An index of each call has no value until the call gives it one; the bytes before SET (0 for IBM, the byte of DEFAULTBYTE for MF) are ours (pages call it undefined: HRLHLHCPRO01U052, HRLHLHPDF306, HRLHLHPDF40F; IBM LR 6.4 p. 74); a use goes on and is told by run.data.undefined-bytes with the words of the index and the remedy, tell_at with the place; a subscript outside the table and SEARCH stop the run; a subscript inside a long table (OLDINDEX 8224) is told; indexes_without_set at compile time, so a program which SETs each index first pays nothing; CTL-392/393 grounds on pp. 74, 203 with ours. Trials in selfcheck/T1350-logs/state-of-an-index.log (51 uses, MF and IBM, run and compiled), instructions.log and same-binary.log (valgrind counts; same binary with and without the look), all raw output of the pool runs from T1350d. Guide: selfcheck/T1350-guide.md. Docs tests green; gate.py proof whole. Submitted for design review.

- 2027-01-01 05:57 task-investigator: study written, studies/T1350.md, for T1350 and T1351 together. Index shared in run, compiled and Java, MF and IBM. Same root (`Program::local` in cobaltite-ir), no task yet: the count of PERFORM TIMES and the held result of a section function, run and compiled. Proposed: take both in (D1), 4 h instead of 3, claims + ir/statements.rs, ir/sections.rs, java/recursion.rs. Programs which keep an index of a LINKAGE table over CALLs change (keep.cbl). No web search in this session.

- 2027-01-01 06:00 pm: decisions on studies/T1350.md: D1 (a) TIMES and the result of a section belong to this task, one list for every hidden place (4 h), so that a place not in the list cannot be made; D3 (a) an index before SET starts as at the first CALL today, nothing told here (T1340 has the marks). Affected programs that never call themselves (keep.cbl) are told in the guide.

- 2027-01-01 07:11 feasibility-checker: study PASS, points 1 to 8 of studies/T1350.md "Feasibility" binding; selfcheck/T1350-points.md. A2 refuted for TIMES (SaveFrame), a section which performs itself in an inner activation is wrong today too. No cost for programs which never call themselves. 5 h.

- 2027-01-01 08:35 internal-designer: design in t1350, 440117dd53, 560418fa59, 407cab191f: design/control-flow.md "What each call of a program or method has of its own", rows CTL-373 to 401. Claims to add for the code: ir (calls, held, prototypes, statements, sections, searching, activations, any_length, objects, functions, cics, dli, screens, pointers, nested, markup, reach, lib), semantics (index_is_of_each_call, is_recursive), runtime/statements.rs, native (lib, programs, args, described, pointers), llvm (emit, inline), java (places, recursion, Cobol.java), graph/again.rs. Guide: selfcheck/T1350-guide.md.

## Time

- 2027-01-01 12:05 → 2027-01-01 12:53 runtime-engineer (49 min)


- 2027-01-01 11:50 → 2027-01-01 11:57 internal-designer, design return 1 P11 to P13

- 2027-01-01 11:17 → 2027-01-01 11:27 internal-designer, design return P11 to P13 (the design and trials of 08:38 to 10:00, before the provider change, are in T1350d and the worktree)

- 2027-01-01 05:58 → 2027-01-01 07:11 feasibility-checker (T1350, T1351 and T1397 together; about half of it waits for the pool)

- 2027-01-01 04:51 → 2027-01-01 05:57 task-investigator (study, both tasks together: 21 min of work, stopped by the usage limit about 05:05 to 05:50)

- 2027-01-01 07:11 → 2027-01-01 08:35 internal-designer, loop 1 design (together with T1351; more than half of it waits for the pool)

## Result

## Notes for others
- Needs a pool machine for loop 3: rows T1350 cases, three_ways subset, precheck.sh; no machine is running (12:49 JST, budget note says new machines after 00:00 JST). Branch t1350 has commits c9a535f5d3, 5ce6f4523a; worktree clean.
