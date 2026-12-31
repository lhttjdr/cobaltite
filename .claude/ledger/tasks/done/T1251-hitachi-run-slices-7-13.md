---
id: T1251
title: "Hitachi: commits 7 to 13 of T0614 (file keys, display, HITACHI executes)"
short: "日立执行规则：其余提交（7–13）"
state: merged
priority: high
size: L
estimate_h: 7
actual_min: 209
parent: T1181
batch: 306
depends: [T0614]
claims: []
commits: [ede6d3b03, 72b6335c6]
started: 2026-12-31 07:58
progress: 100
updated: 2026-12-31 18:02
kind: code
phases: [study, design, code, unit]
---

## Brief

Order: commit 8 (files.variable-contents = not-used) before 7. Passed design of T0614. Gap to close: with binary-byte-order = big-endian HITACHI runs BINARY-LONG with the lowest byte first without a word: the key must hold for every binary item or the program is refused, as the page says. Java refuses DISPLAY of signed items even where URR070 is accepted: correct or tell. Details in tasks/T0614.
- NOT <> could run as a logical NOT: 3021-3-605-60 p. 455 does not list <> among the operators whose NOT can be read in two ways (T0614).
- Row ids: HIT-070 to 170 are of this task, 171 to 199 of T0614 (confirmed by the PM).
- PM 2026-12-30: `run` tells Hitachi debugging lines too (they are comments there, the clause is only a note): a warning as in check; row with T1213 (design/debugging-lines.md).

## Time

- 2026-12-31 09:31 → 10:25 runtime-engineer (54 min)
- 2026-12-31 07:58 → 08:08 task-investigator (10 min)
- 2026-12-31 08:09 → 08:27 feasibility-checker (18 min)
- 2026-12-31 08:30 → 08:52 internal-designer (22 min)
- 2026-12-31 08:56 → 09:12 internal-designer (16 min)
- 2026-12-31 09:14 → 09:19 internal-designer (5 min)
- 2026-12-31 09:20 → 09:21 internal-designer (1 min)
- 2026-12-31 09:23 → 09:24 internal-designer (1 min)

- 2026-12-31 10:32 → 11:10 runtime-engineer (38 min)
- 2026-12-31 11:10 → 11:23 runtime-engineer (13 min)

- 2026-12-31 11:24 → 11:55 runtime-engineer (31 min)

## Log

- 2026-12-31 18:02 pushed with delivery 306 (main 73113778d).


- 2026-12-31 09:31 runtime-engineer: started S1 implementation (lines 8, 7, third abbreviated-not value); base origin/next d1f24ca23 (no 305 on main).
- 2026-12-31 08:52 internal-designer: loop 1 design for S1 committed on t1251 f396936cb: design/hitachi-execution.md sections 1,3,4.5-4.9,7,8 and new section 9 (487..560: commits, cases and expected for HIT-070..112, T0614 rows, HIT-360/361, docs en/zh/ja); design/cases/hitachi.tsv 194 rows (HIT-001 n/a ok, 057/062-065/181/191/193 ok, 070-112 cases or justified read, HIT-360/361 added; 194 rows). selfcheck/T1251-matrix.tsv 62 combinations; selfcheck/T1251-design.tsv gate proof whole; design_cases/docs local-run green (selfcheck/T1251-logs/design-docs.log); docs not yet changed (belong to loop 2/3 per design section 9). Landscape: third value named before-any-but-unequal. Submitting design gate.
- 2026-12-31 08:05 task-investigator: loop 0 study `studies/T1251.md` (83 lines): design §8 lines 7–13 mapped to S1 (8, 7; HIT-070..112 + T0614 rows), S2 (9, 10; HIT-113..144), S3 (11, 12, 13; HIT-145..170, HIT-022), 8 h (9 h if D1); gap 1 (big-endian BINARY-LONG) verified closed on main by HIT-188 on pool i-07b1f5893076ae67f (8 passed, 0 failed, 4/173 cases); gap 3 NOT <> needs a third `run.abbreviated-not` value (rows 062–065, 191 move to run); gap 2 Java signed DISPLAY = decision D1; gap 4 debug lines needs T1213 (running, batch 303) = D2; 7 decisions. Submitting study gate.
- 2026-12-31 08:27 feasibility-checker: loop 0 PASS with notes; checked in studies/T1251.md §9: A2 proved by pool trial (section-3+4 file keys -> DISPLAY runs rc0; line 8 alone -> 37 missing); A3 proved (AsWritten sites ir/runtime/interp/native/Java; device refusal needs file context; FILE_RULES hides it in shipped S1); A4 proved (X 456/default + X 564; third enum; proxy outputs for 062-065 GC and 191 IBM recorded); A5 proved wider (zoned Last/First/Leading sign front, Trailing separate behind, minus zero, packed; displayDigits wrong; ~1-1.5 h); A6 proved (IR only; NOT_YET entry removed; files.rs:417 likely unchanged); A7 proved (0 HITACHI rows; 5 interp + 5 semantics + backend test files); 4.5 h low (7-9 h or split D1/D4); rows 070..112 have no cases yet and 6 of 100..112 are no-test; points in selfcheck/T1251-points.md P1-P12.
- 2026-12-31 08:08 task-investigator: PM decisions applied to studies/T1251.md (81 lines): D1 Java sign-in-front in S1 (+1 h, 4.5 h); D2 debug-line warning dropped from T1251 (T1213's, no dependency); D3 new rows plain ids per row-ids.md:250, but flagged that HIT-171..190 are already T0614 rows (only HIT-126..129 unused; S1 needs 2 rows); D4 NOT <> third abbreviated-not value in S1; D5 HIT-162/165/166 no-test until T1181 slices 3/4; D6 HIT-170 guide limit only; D7 T1251 = S1 only, S2/S3 separate tasks later; T1181 needs them too. Study resubmitted at gate for feasibility-checker.
- 2026-12-31 09:12 internal-designer: design returned (8 findings) and fixed: D1 Java sign-in-front removed from S1 (Java keeps refusing signed DISPLAY under URR070; three_ways/not_yet.tsv + guide; HIT-057/181 java no; HIT-361 removed); HIT-097 CHAR(66)=A; HIT-089 lone SCREEN SECTION runs, screen statements refused `not supported: S here`; HIT-090 deterministic DATE YYYYMMDD/DAY/TIME; selfcheck design-only lines and HIT-089/099 fixes; options_dump hashes regeneration for negates_relations (4 rows) added; section 3 Evidence::Standard not new; HIT-001 test checks 49 shipped keys and 7 missing file keys; HIT-099c message from after-variable-table moves; HIT-102/103/105/107/111/112 restored no-test/read. Docs local-run 11/11 green. Re-submitting design.
- 2026-12-31 09:19 internal-designer: return 2 fixed: HIT-090 TIME into PIC 9(8) 8 digits HHMMSScc, T <= 23595999; HIT-099c citation X 496 / 3021-3-605-60 p. 496 (H 824 was wrong). d22e33a11. Docs 11/11 local-run green. Resubmitted.
- 2026-12-31 09:21 internal-designer: return 3 fixed (selfcheck citations): ibm.rs under crates/cobaltite-rules/src/options, programs.rs:721, option-effects zh:457 ja:468, section 7 note on DISPSIGN(SEP) added; cause cites functions.rs:44,57,100 (no now.rs). b7c46203b. Docs 11/11 green. Resubmitted.
- 2026-12-31 09:24 internal-designer: return 4 fixed (selfcheck text only): line 9 what column zh:457 ja:468 with full paths, ibm.rs full path; cause prose uses docs/{zh,ja}/dialects/compatibility/option-effects.md; third cause line added. Design files unchanged since b7c46203b. Resubmitted.




- 2026-12-31 10:07 runtime-engineer: S1 code+docs written on t1251 (uncommitted): rules values HITACHI/HITACHI-run, AsWritten/first_value_untold/AbbreviatedNot, Java AsWritten+firstValueUntold, cases HIT-062..065/070..112/191/360, guide en/zh/ja + test, docs compatibility/semantic-rules/unspecified/README/input/communication/graph; local docs 11/11 and cobaltite-rules 178+... green, options_dump hashes 4 rows regenerated per design; check of all changed crates local 0 warnings; waiting for a pool place to run hitachi_cases and precheck.

- 2026-12-31 10:25 runtime-engineer: BLOCKED on design mismatches after first pool run of hitachi_cases (219/221 pass; only HIT-075a, HIT-097b/c, HIT-106a differ): Java refuses all 5 by existing limits, but design rows HIT-075/097/106 say java yes and section 9 says three ways: (1) STRING/UNSTRING into variable-length group G: Java throws `not supported in Java: a part of G here, as its length is not known` (crates/cobaltite-java/src/strings.rs:126; matches not_yet.tsv line 87 `a part of`); (2) table SORT (`SORT E ASCENDING KEY E`): Java throws `not supported in Java: sort e ascending key e` (crates/cobaltite-java/src/sorting.rs only handles Operation::SortRecords; not_yet.tsv line 75 has `not supported in Java: SORT ` with capital SORT, so source/case or line must match). Also design §9 HIT-081b prose says 000 but row/actual is 999 (item kept, consistent with `not-on-size-error-alone = "keep"`); case fixed to 999. Uncommitted in worktree /home/demo/Workspaces/koopa-rs-t1251: all code, rule files, tests and docs green by local checks/docs/rules and 216/221 hitachi cases run/compiled; design/cases rows 075/097/106 + guide limits need correction (java no + not_yet words, or Java work), then final run/precheck/commit remain. Details in Notes for others.

- 2026-12-31 10:32 runtime-engineer: PM ruling applied: HIT-075/106 java no + not_yet lines, HIT-097 split into CHAR row 097 (java yes) and HIT-361 table SORT (java no), three_ways not_yet.tsv lowercase `sort ` line added, design §7/§9 and guide limits en/zh/ja updated, HIT-081b prose 999. Rerunning full hitachi_cases + interp/runtime tests.
- 2026-12-31 11:10 runtime-engineer: committed ede6d3b03 on t1251; all model/unit/interp/rules/docs tests and hitachi_cases (221 cases + guide, 8/8 tests) green; precheck against d1f24ca23: ok (1343 s: commit/text/check/clippy/rules/results/tests; 46 rules, 38 cli tests incl. three_ways, 168 interp, 24 ir, 10 java, 2 llvm, 208 rules, 296 runtime passed; 0 failed). selfcheck/T1251-code.tsv proof whole; logs in selfcheck/T1251-logs. Submitting code gate.

- 2026-12-31 11:23 runtime-engineer: code return fixed in 72b6335c6 (design/hitachi-execution.md HIT-096a reverse wording, HIT-360a e=6 example, line refs functions.rs:54,57 and Now::time:99, uppercase SORT messages; running.rs doc comments moved; three_ways not_yet why names CBL DISPSIGN(SEP) program). Local docs 11/11 green, runtime check clean; logs refreshed; resubmit code gate.

- 2026-12-31 11:55 runtime-engineer: unit loop on 72b6335c6 in pool: precheck against d1f24ca23 ok (1055 s; commit/text/check/clippy/rules/results/tests, 0 failed); distinct logs selfcheck/T1251-logs tests.log (hitachi_cases 8/8), unit.log (rules 178 + files 30, options_dump 7), suites.log (docs 11/11 + three_ways sample 1/1, 567 programs), precheck.log; proof whole. Submitting unit gate.

## Result

- Commits: ede6d3b03 + 72b6335c6 on t1251 (base origin/next d1f24ca23; no 305 on main when started).
- Code: line 8 names of files (VariableContents::NotUsed/Mapping::AsWritten, name_as_written, EMPTY_NAME, SystemNames.whose, device word, Java asWritten/place/isNameless/named/fail, unit test); line 7 HITACHI-run.toml/HITACHI.toml values+evidence, tests/hitachi-rules.toml seven missing file keys, Program::first_value_untold/X'00' suffix in runtime/compiled/Java; third run.abbreviated-not value before-any-but-unequal (AbbreviatedNot enum, conditions branch, NOT_YET removed, 4 options_dump hash rows).
- Tests: unit loop on 72b6335c6: precheck against d1f24ca23 ok (1055 s; commit/text/check/clippy/rules/results/tests; 0 failed); hitachi_cases 8/8 tests green (221 cases, guide en/zh/ja, rule-files, check/lint, sign-zero); rules lib 178 + files 30 (options_dump 7); interp 168, runtime 296, ir 24, java 10, llvm 2; docs 11/11; three_ways sample 1/1 (567 programs, 0 differ); logs in selfcheck/T1251-logs.
- Docs: docs/using/hitachi.md en/zh/ja rewritten; semantic-rules, unspecified-behaviour, compatibility README/execution, using/input README, execution/communication, graph-export, root README; design/hitachi-execution.md §7/§9 and design/cases/hitachi.tsv (HIT-097 split, new HIT-361; HIT-075/106 java no).
- Design corrections by PM ruling: Java table SORT and variable-length group STRING/UNSTRING are Java not-yet refusals (HIT-075/361/106 java no); HIT-081b prose 999; three_ways/not_yet.tsv line for signed DISPLAY.
- Affected: HITACHI and HITACHI64 programs formerly refused as a whole (when no user rule file gives the rules) now execute by HITACHI-run.toml; a program with a file is refused until its file rules have values; docs/using/hitachi.md tells it. Changed-results line in commit: HITACHI, HITACHI64: programs run by HITACHI-run.toml.
- Open: none in S1; S2/S3 later; Java table SORT and variable-length group STRING/UNSTRING remain not-yet refusals.

## Notes for others

- PM ruling 2026-12-31: Java table SORT and variable-length group STRING/UNSTRING are not-yet refusals in S1; design rows 075/106 java no, HIT-097 split (CHAR) + new HIT-361 (table SORT java no), design §7/§9 and guide limits corrected.
