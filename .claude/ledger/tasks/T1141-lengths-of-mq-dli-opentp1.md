---
id: T1141
title: MQI, DL/I and OpenTP1: only the bytes a CALL names have to be known (BufferLength, segment length)
short: DL/I：只检查实际用到的字节
state: ready-to-merge
priority: high
size: S
estimate_h: 2.5
actual_min: 111
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1141-dli-bytes
branch: t1141-dli-bytes
depends: [T1009]
claims: []
progress: 100
updated: 2026-12-30 23:13
batch: 302
---

## Brief

By reading (T1009): MQPUT, MQGET, DL/I and OpenTP1 need their arguments known whole and ignore BufferLength, so a large buffer filled in part is refused, a valid program. Extend the table of routines of T1009 (Executed::parameters: reads, writes, count argument, address) to them, run, compiled and Java; lint and graph get the answers by the same table (T1017, T1139). Input: ~/.cobaltite/patches/batch297/t1017/routines-for-t1009.tsv; the 40 programs of OpenTP1 are not classified there yet. Loops of README, Stages.

Change with it the rows LKP-153 and DFL-834 of T1017: MQGET with a length within the item no longer gives the buffer away.

## Log

- 2026-12-30 23:13 runtime-engineer: coordinator note addressed. `asks_for_dli` in `is_routine` came from f9e78bfc1 (T1141), not f6ea0f3bb (git log -S asks_for_dli: only f9e78bfc1); f6ea0f3bb has no asks_for_dli. It is T1141's rule as designed (design/dli.md, "Which call it holds for"; P10), so f9e78bfc1 has no fault of its own in this red: in the merged tree with T0048 the two programs are DL/I calls and stop at the CALL with DL/I's PCB refusal; T0048's `.shows`, rows UKC-113/114, design/unknown-contents.md and its guide assumed DL/I was an `answers` answer, and they pass on 45dfbcc38 alone because that branch has no T1141. Per the coordinator, t1141-dli-bytes is left at 7a784c4ea (no change to T1141). The tested fix for the integration (merge d1d634581 of t0048-call-reach 45dfbcc38 into 7a784c4ea, then b0102110b: T0048's two `.shows`, UKC-113/114, design/unknown-contents.md, design/dli.md, docs/using/other-results.md, docs/dialects/compatibility/national-dbcs.md, docs/translation/native.md en/zh/ja; no product code) is kept on side branch `batch302-dli-answers-fix`. On pool i-028: compile cases 2 of 687 selected passed (50.66 s), arithmetic_cases guide test passed (10.41 s), docs 11/11 locally, precheck b0102110b vs d1d634581 ok (183 s: commit, text, check, clippy, rules, tests 45 + 68 passed); logs selfcheck/T1141-logs/batch302-fix-1.log, batch302-fix-docs.log, batch302-fix-precheck.log. Pool folders cleaned on i-028.

- 2026-12-30 23:07 runtime-engineer: (before the coordinator's note) merge d1d634581 (t0048-call-reach 45dfbcc38 into 7a784c4ea, .claude kept as before the merge) and fix b0102110b made and tested; then moved as a whole to side branch `batch302-dli-answers-fix`, t1141-dli-bytes reset to 7a784c4ea. The two `.shows` now expect DL/I's refusal (the second argument is not a PCB), and T0048's rows, design and docs (en/zh/ja) say DL/I asks for its bytes itself; [[calls]] and MQ unchanged.

- 2026-12-30 22:53 runtime-engineer: trial 302 red taken (T1141 on branch, worktree recreated at /home/demo/Workspaces/koopa-rs-t1141-dli-bytes). In 6fa19ec44 `undefined-call-dli-ibm` and `undefined-call-passed-on-dli-ibm` of T0048 fail their `.shows`: run gives `the second argument of CALL 'CBLTDLI' SUB is not a PCB which IMS gave the program` (23:12), not T0048's `what is after R3 ... which is no program of the run`. With T1141, `[ims]` makes CBLTDLI DL/I which asks itself for the bytes (design/dli.md, "Which call it holds for"), so T0048's "answers" stop is left out and T0048's rows UKC-113/114, design/unknown-contents.md and docs/using/other-results.md (en/zh/ja) say otherwise. Repro in the pool queued (repro1.log).

- 2026-12-30 14:38 runtime-engineer: return 1 answered, 7a784c4ea (on af35e0a2a of the designer): U1 to U5, C4, a line each in selfcheck/T1141-code.tsv.

- 2026-12-30 14:34 internal-designer: words of the design corrected after the coder's findings, commit af35e0a2a. DLI-022: 001AAA is right by IMS13 218 and 220 (F and L disregarded at the root level); 002BBB of the program is W6 of studies/T0902.md (T1183), now row DLI-194, defect; the two programs dli-022-*-codes expect 002BBB and should not use L.

- 2026-12-30 14:27 runtime-engineer: code f9e78bfc1 handed over. precheck ok (selfcheck/T1141-logs/precheck.log), 371 programs of 133 rows run and compiled (tests.log), 22 controls. The design is untouched but for state, ways and test of its rows; four of its statements are wrong, see Result.

- 2026-12-30 14:02 runtime-engineer: code begun; main merged into the branch.

- 2026-12-30 13:57 internal-designer: design corrected after review 1, commit 0398a602c: DLI-001 to 119 and 180 to 193 (82 defect, 51 no-test), log design-today-6.log.

- 2026-12-30 13:45 internal-designer: design of slice A, commit 7378135ac: design/dli.md, "The bytes which a CALL uses", design/cases/dli.tsv DLI-001 to 114 (69 defect today, 45 hold), selfcheck/T1141-design.tsv, logs selfcheck/T1141-logs/design-today-*.log. The engineer sets the rows to ok or refused and names `dli_cases`.

- 2026-12-30 13:18 feasibility-checker: study PASSED for slice A (DL/I) with four corrections for the design; points P1 to P14 in selfcheck/T1141-points.md.

- 2026-12-30 13:15 task-investigator: study corrected, second version: DL/I first with its whole table (22 programs tried, 5 compiled), MQINQ by its selectors, output-only fields, stub libmqic_r.so loaded by the unchanged loader (whole program with the feature mq not tried). Estimate 6 h (2.5 DL/I, 3.5 MQI), not 3.5. Three decisions in section 8.
- 2026-12-30 13:07 feasibility-checker: study RETURNED, 3 refuted, 3 missing: studies/T1141.md, Feasibility.

- 2026-12-30 13:01 task-investigator: study written: studies/T1141.md, selfcheck/T1141-points.md. The refusal is reproduced for MQPUT and CBLTDLI; 4 slices, about 9 h, not 3. Two decisions for the PM.

## Time

- 2026-12-30 12:48 → 13:01 task-investigator (study of T0614 and T1141 together, 13 min)
- 2026-12-30 13:08 → 13:15 task-investigator (correction of the study, 7 min)
- 2026-12-30 13:19 → 13:45 internal-designer (design of slice A, 26 min)
- 2026-12-30 13:52 → 13:57 internal-designer (correction after review 1)
- 2026-12-30 14:28 → 14:34 internal-designer (words corrected)
- 2026-12-30 14:02 → 14:27 runtime-engineer (code of slice A, 25 min)
- 2026-12-30 14:32 → 14:38 runtime-engineer (return 1 of the code, 6 min)
- 2026-12-30 22:50 → 23:13 runtime-engineer (trial 302 red: T0048 tests of a DL/I call with [ims], 23 min)

## Result

Slice A: commit f9e78bfc1 on t1141-dli-bytes (main of 13:59 merged, 5a2406db6). Accessor proved in compiled programs by the first build (DLI-008, 010).

Return 1: 7a784c4ea. DLI-022 no longer shows a segment: L is disregarded at the root level (IMS13 220), so the program is wrong there, DLI-194 (finding W6, T1183). The design was right; the engineer had read p. 219 only.

Batch 302 trial red (6fa19ec44, `undefined-call-dli-ibm` and `undefined-call-passed-on-dli-ibm`): no fault of T1141. `asks_for_dli` in `is_routine` is f9e78bfc1's change, as design/dli.md states (P10), not f6ea0f3bb's; the two programs pass on T0048's 45dfbcc38 alone because it has no T1141. In the merged tree they are DL/I calls and end with DL/I's refusal ("the second argument of CALL 'CBLTDLI' ... is not a PCB which IMS gave the program"), while T0048's `.shows` and its guide/design rows still expect "which is no program of the run". The tested correction of those T0048 parts (no product code) is on side branch `batch302-dli-answers-fix`: d1d634581 (merge t0048-call-reach 45dfbcc38) + b0102110b; precheck ok (183 s), compile cases 2/687 pass, arithmetic_cases guide test passes, docs 11/11; logs selfcheck/T1141-logs/batch302-fix-*.log. `t1141-dli-bytes` stays at 7a784c4ea.

## Notes for others

- T1182: T1141 is coded first. design/dli.md is one page with a section each: take this one from main and add yours. DLI-045 (ISRT without SSA) then gives AH; REPL again after REPL asks for its area (your row).
- Found by the design, not in this slice: `DLET` with a changed key gives no `DA` (MC6 1027); `CALL 'CBLTDLI' USING` with `ROLL` alone is refused though it is the format (IMS13 68); `OMITTED` for MODNAME gives `MOD()`; GU and GN of the I/O PCB without an area are refused after the commit (T1206); a file record passed to DL/I is refused before the run where a program sets the address of a LINKAGE item (`undefined::refused_calls`), though DL/I keeps no address.
- PM/T0048: the batch 302 red of T0048's undefined-call-dli-ibm and undefined-call-passed-on-dli-ibm is not a fault of T1141: f9e78bfc1 made DL/I a routine in is_routine as design/dli.md says, so in the merged tree those programs are DL/I calls with DL/I's PCB refusal. T0048's `.shows`, UKC-113/114, design/unknown-contents.md, docs/using/other-results.md, docs/dialects/compatibility/national-dbcs.md, docs/translation/native.md (en, zh, ja) assumed T0048's reach to the end of the record for DL/I; the correction of those T0048 parts is on side branch `batch302-dli-answers-fix` (d1d634581 + b0102110b, precheck and cases green), not on t1141-dli-bytes.

## Cut and decisions (PM, 2026-12-30)

This task: slices 1 (MQI) and 2 (DL/I) of studies/T1141.md. OpenTP1 is T1179, lint and graph T1180. Bytes behind the message of MQGET stay unknown (8.2 a).
- 2026-12-30 13:15 pm: study returned (section Feasibility, 6 points). Slice 2 (DL/I) first.
- 2026-12-30 pm: this task is slice A (DL/I) only, before slice 2 of T1182. MQI: T1207. Decisions: 1 and 2 as recommended; 3 is T1206.
- 2026-12-30 pm: design passed (0398a602c); coded now, P17 and P18 of the points bind the code.
