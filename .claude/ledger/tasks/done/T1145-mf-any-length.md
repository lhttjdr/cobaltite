---
id: T1145
title: Micro Focus: ANY LENGTH (valid, refused today)
short: MF：ANY LENGTH
state: merged
priority: high
size: M
estimate_h: 2
owner: runtime-engineer
actual_min: 304
worktree: ../koopa-rs-t1145-any-length
branch: t1145-any-length
depends: [T0048]
claims: []
progress: 100
batch: 306
kind: code
phases: [study, design, code, unit]
updated: 2026-12-31 18:02
---

## Brief

Cause D of studies/T1108.md (DAT-260, 353): forbidden in an outermost program up to 4.0, allowed from 5.0. The full search comes first; cut it before the design (XL otherwise).

## Log

- 2026-12-31 18:02 pushed with delivery 306 (main 73113778d).

- 2026-12-31 07:16 runtime-engineer: started code loop from passed design 4b32f2448; T0048 in main 00b081d2e; rebased design branch onto main 3355bb4ed.
- 2026-12-31 07:31 runtime-engineer: BLOCKED on the passed case table design/cases/mf-any-length.tsv (verified against data_cases.rs). (1) Column `test` (row[7]) is empty in all 116 rows; rows_and_programs asserts row[7] == `apps/cobaltite-cli/tests/data_cases.rs::any_length_cases` for every row in the table (or another test path for rows in other files), so the table fails as passed. (2) Rows whose program runs (status 0) with an ANY LENGTH parameter say java yes and check yes, while their expected text says Java refuses and design/mf-any-length.md "Tests" says they must have `java no`, `check no` and `--- not yet` words (state defect). The harness marks such a Java refusal as `no`, so these cells contradict both the page and the harness. (3) ANL-081 is described in "Tests" as the case from which the Java runtime is compiled, which requires it in any_length_cases.txt with marks java yes and status 0; its table row is read/read/read with state no-test (no program). With its P not in USING it is not in any_lengths and Java accepts it, so its marks/state need to be settled. (4) ANL-065 (and 131/132/135) say where their tests live in the page, but their `test` cells are empty. No product code committed (worktree has uncommitted core: rules key any-length, any_length.rs, lowering/storage/places/gate, argument length/NotTold, interp call lengths; cobaltite-ir and cobaltite-interp check clean). Awaiting corrected table/marks from design.
- 2026-12-30 13:04 task-investigator: study written, studies/T1145.md; points of slice 1, selfcheck/T1145-points.md. No code.

- 2026-12-30 13:57 internal-designer: design of slice 1, 5470e1d44 in t1145-any-length: design/mf-any-length.md, 101 rows ANL (design/cases/mf-any-length.tsv), programs in design/probes/mf-any-length. Tests of the docs 11/11. Self-check selfcheck/T1145-design.tsv, logs selfcheck/T1145-logs/design-*. No product code.
- 2026-12-30 13:57 found beside it: a part BY CONTENT whose length an item tells is copied in the size of the item (calls.rs:1261), so the argument carries its length apart (ANL-021); INITIALIZE P E (FUNCTION NUMVAL (P)) copies P in its greatest length, 1 GB, and is refused (ANL-107).
- 2026-12-30 14:11 internal-designer: review 1 answered, 4b32f2448: any part BY CONTENT has the length of its sender (ANL-021, 026 to 029, 052 to 054), ANL-055 to 059, 066, 067, 128 new, words of ANL-126, order with T0048 on the page. 116 rows; tests of the docs 11/11; submitted again.

## Time
- 2026-12-31 11:44 → 2026-12-31 12:26 runtime-engineer (48 min)
- 2026-12-31 11:25 → 2026-12-31 11:43 runtime-engineer (18 min)
- 2026-12-31 09:31 → 2026-12-31 11:23 runtime-engineer (113 min)
- 2026-12-31 07:32 → 2026-12-31 09:22 runtime-engineer (110 min)
- 2026-12-31 07:16 → 2026-12-31 07:31 runtime-engineer (15 min)
- (start not noted, after the return of 14:05) → 2026-12-30 14:11 internal-designer, review 1
- 2026-12-30 13:15 → 2026-12-30 13:57 internal-designer (start not noted: taken from the newest file in the first folder listing)

- 2026-12-31 07:32 PM decision: fix case table cells to match design page prose (design/mf-any-length.md:197) and harness (rows_of/each_in_every_way); log corrections; continue code loop.
- 2026-12-31 07:32 runtime-engineer: PM decision received; resuming code loop after correcting case table cells and tests; core IR/interp in progress.
- 2026-12-31 07:56 runtime-engineer: core code written (rules any-length, cobaltite-ir any_length.rs storage/gate/refusals/argument lengths, interp pending lengths, llvm cbl_any_length + argument own length, native cbl_any_length, Java refusal, check_called_by_system/opentp1); case table cells fixed (test column, java/check marks, ANL-081, 023 compiled, 064 graph, states) and any_length_cases.txt generated from probes (108 cases, items block after out); guide pages docs/using/any-length.md en/zh/ja + links + compatibility rows + semantic-rules + UDT060 + design data-descriptions known limits; extra tests (022,049,065,131-135, guide) written; rows_and_programs green in pool; running any_length_cases.
- 2026-12-31 08:08 runtime-engineer: probe ANL-010 had RECURSIVE without LOCAL-STORAGE, which HRLHLHPDF306 and structure_cases refuse; added an empty LOCAL-STORAGE SECTION to ANL-010 (ANL-011 keeps one with an item) so both test the count in local storage. Any_length_cases run3: 103 of 108 green; remaining five ODO/DBCS rows fixed to java no (Java lowering succeeds, Java refuses with its ANY LENGTH message). Running all ANY LENGTH tests (data_cases, opentp1, graph, file_cases, cobaltite-ir).
- 2026-12-31 08:20 runtime-engineer: commit f86dea621 on t1145-any-length. Pool tests green: cobaltite-rules all tests; docs (design_cases, docs_contents, manual_pages); any_length_cases 108/108 (run, compiled, Java refusal, check --for, graph); data_cases full (DAT incl. DAT-260/261/263/352/353); extra tests any_length_two_sources, any_length_accept_input_and_date, any_length_check_and_lint_silent, any_length_check_for, any_length_other_dialects, any_length_time_and_memory; opentp1 any_length_service_program_refused; graph any_length_graph; file_cases any_length_as_the_guide_tells_hrlhlhpdf403; cobaltite-ir memory test. Fixed without_storage to report clause errors at the item position so an ANY LENGTH refusal is told once. Precheck running in pool. Selfcheck T1145-code.tsv whole.
- 2026-12-31 09:09 runtime-engineer: precheck on f86dea621: ok (commit, text, check, clippy, rules, results, tests 300 cli + libs; 1685 s); two "look at again" notes (ANL-049 compiled, ANL-134 compile/java/check). Extended those tests; commit 688640363; both green. precheck against f86dea621 running.
- 2026-12-31 09:23 runtime-engineer: code gate submitted. Branch t1145-any-length: f86dea621 (code, tests, docs, design, table) and 688640363 (ANL-049 compiled; ANL-134 compile/java/check once). Precheck of 688640363 against f86dea621 ok (commit, text, check, clippy, rules, tests 47 data_cases + 46 rules; 456 s), no look-at-again notes; full precheck of f86dea621 ok (1685 s; results/tests 300 cli + libs). Logs selfcheck/T1145-logs/tests.log and precheck.log; proof whole.
- 2026-12-31 09:48 runtime-engineer: review 1 returned with 5 findings; fixes in commit 3a1c1d010: ANL-136 (outside of a statement), ANL-137 (pointer argument untold length via passed_pointer -> NotTold), ANL-138 (UDT060 asked as unguaranteed: refused at every level at the ANY LENGTH place), ANL-139/140 (URR061 unguaranteed accepted, outputs verified); compatibility tables en/zh/ja corrected (ANY LENGTH not in check/run/compile/Java table, sentence says run+compiled not Java); design Tests paragraph ANL-064 check no; MF.toml comments corrected; commit message carries Changed-results for apps/cobaltite-cli/tests/data_cases.txt. rows_and_programs and any_length_cases 113/113 green. Full precheck main running.
- 2026-12-31 11:23 runtime-engineer: review 1 resubmitted. Commit 3a1c1d010; rows_and_programs and any_length_cases 113/113 green; full precheck of 3a1c1d010 against main 3355bb4ed ok (2548 s: commit, text, check, clippy, rules, results, tests; 300 cli + libs; results 49538 listed, 52436 programs; no look-at-again notes); logs refreshed (tests.log, precheck.log); proof whole.
- 2026-12-31 11:31 runtime-engineer: review 2 return: passed_pointer applied argument_length to Address::Of (target) too; fixed in cab83eaf0 to only Address::In, Address::Of uses OfPlace pointer length (4). Added ANL-141..146 (ADDRESS OF part, ODO group, DBCS item, BY REFERENCE and BY CONTENT) in any_length_cases.txt and table; rows_and_programs and any_length_cases 119/119 green. Precheck of cab83eaf0 against 3a1c1d010 running.
- 2026-12-31 11:43 runtime-engineer: review 2 resubmitted. Commit cab83eaf0 (passed_pointer Address::Of uses OfPlace; ANL-141..146 added; design Tests updated); rows_and_programs and any_length_cases 119/119 green; precheck of cab83eaf0 against 3a1c1d010 ok (556 s: commit, text, check, clippy, rules, results, tests; results 49538 listed); precheck-full-3a1c1d010.log kept; logs refreshed; proof whole with cause lines for returns 1 and 2.
- 2026-12-31 11:44 runtime-engineer: code passed (cab83eaf0). Unit loop started: task-scope tests in pool (rows_and_programs, any_length_cases 119 and extra DATA tests, data_cases full DAT, opentp1, graph, file_cases guide, cobaltite-ir memory), then cobaltite-rules/docs, then full precheck against main; logs into selfcheck/T1145-logs.
- 2026-12-31 12:26 runtime-engineer: unit loop submitted on cab83eaf0. Task scope green in pool: rows_and_programs, any_length_cases 119/119 and extra any_length tests 7/7, data_cases full (DAT-260/261/263/352/353), opentp1/graph/file_cases any_length, cobaltite-ir memory; cobaltite-rules all tests incl docs/rules 46/46; full precheck of cab83eaf0 against main 3355bb4ed ok (1843 s: commit, text, check, clippy, rules, results, tests; results 49538 listed, 52440 programs; no look-at-again). Logs: selfcheck/T1145-logs/tests.log, unit.log, suites.log, precheck.log; precheck-full-3a1c1d010.log kept.

## Result
- Commits on t1145-any-length: f86dea621 (ANY LENGTH slice 1: rules, IR, interp, LLVM/native, Java refusal, docs en/zh/ja, tests, table/probe corrections), 688640363 (extended tests for ANL-049 compiled and ANL-134 compile/java/check), 3a1c1d010 (review 1: ANL-136..140 gate/untold/levels, passed_pointer length, docs tables, design Tests, MF.toml comments, Changed-results), cab83eaf0 (review 2: ADDRESS OF passes pointer own length, ANL-141..146).
- Tests green: any_length_cases 108/108 (run, compiled, Java refusal, check --for, graph), data_cases full (DAT-260/261/263/352/353 included), any_length extra tests (022, 049, 131, 133, 134, 135), opentp1, graph, file_cases guide, cobaltite-ir memory; cobaltite-rules all; docs tests. Precheck logs: selfcheck/T1145-logs/precheck.log (688640363 vs f86dea621 ok; f86dea621 vs main ok).
- Docs: docs/using/any-length.md (en/zh/ja), README links, compatibility README tables (en/zh/ja), semantic-rules (en/zh/ja), unspecified UDT060 wording, design/data-descriptions.md limits; design/mf-any-length.md tests paragraph updated.
- Corrections of the passed design/case table logged above: test column, java/check marks, ANL-081, ANL-023 compiled, ANL-064 graph/check, states, probe ANL-010 LOCAL-STORAGE SECTION.
- Open: no code finding known; designed limits only: Java refuses, functions, PIC N, ENTRY/RETURNING, address, screen, EXEC SQL, CICS, XML/JSON.

## Notes for others

## Cut and decisions (PM, 2026-12-30)

This task: slice 1, outermost programs from 5.0 on; ENTRY and OCCURS DEPENDING ON arguments stay refused. Rest: T1202.
- 2026-12-30 pm: design passed (4b32f2448); coded after T0048. For the coder: the NOODOSLIDE paragraph belongs to item 1 of the NotTold list; add the ODO part BY CONTENT to ANL-123.
- 2026-12-30 21:01 PM: no new work is begun (user): after what runs now it waits.
