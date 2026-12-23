---
id: T0040
title: "RM/COBOL group R: rules of execution"
owner: runtime-engineer
state: merged
priority: medium
size: M
estimate_h: 2.0
actual_min: 36
progress: 100
started: 2026-12-24 04:26
finished:
worktree: ../koopa-rs-t0040-rm-group-r
branch: t0040-rm-group-r
depends: []
claims:
  - crates/cobaltite-rules/rules/RM-run.toml
  - crates/cobaltite-rules/src/run.rs
  - crates/cobaltite-ir/src (needs() guards for RM)
  - crates/cobaltite-rules/tests/rm_cobol.rs
  - crates/cobaltite-interp/tests/rm_cobol.rs
  - docs/{,zh/,ja/}{todo,evidence,compatibility}.md (RM group R)
evidence: [RM/COBOL LRM 2nd ed. pp. 17, 21, 149, 202, 203, 407; UG 2nd ed. pp. 168, 205, 367, 448]
commits: [312ccb84a, 2630474fb]
updated: 2026-12-24 05:13
---

## Brief

todo.md "Execute more of COBOL" 2, group R: while one rule that all programs need is unknown, every RM program is refused. Rules not told, rules needing another value or a split (run.return-code, data-without-value, comp-5, display-numbers, accept, files.*, pointers…), rules needing `none`, SYNCHRONIZED padding, BINARY(n) size errors. Each with its LRM/UG page. After Micro Focus and Pro*COBOL.

## Time
- 2026-12-24 04:26 → 04:54 runtime-engineer (28 min)
- 2026-12-24 05:05 → 05:13 runtime-engineer (review fixes, 8 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-24 04:26 runtime-engineer: started in worktree koopa-rs-t0040-rm-group-r from 84d7f25b8

- 2026-12-24 04:32 runtime-engineer: RM missing = 22 rules outside SELDOM_NEEDED (+6 seldom). arithmetic is unknown in all RM manuals (7.5, 8.0, 9, 12; only 36 digits guaranteed, UG p. 448), so it cannot be settled: to let RM programs run it must be refused per statement (needs() in cobaltite-ir), as must the rules RM lacks (functions, debug, table SORT). Size is L, not M: remaining estimate 5 h. Claims extended to cobaltite-ir (needs guards), rules/interp tests, docs (none claimed by others).

- 2026-12-24 04:48 runtime-engineer: settled from LRM/UG 12 (RM-run.toml, evidence manual): division-by-zero undefined (p.202), invalid-zoned error + zoned-moves by-value (p.203), return-code s9(4)-binary (p.21, p.407, UG p.168), data-without-value spaces (UG pp.205,367; EXTERNAL records refused), length-digits as-needed (pp.17,149). Other 22 made refusable where needed (run.rs SELDOM_NEEDED + needs() in cobaltite-ir: arithmetic guard exact_without_rule for /, **, >30 digits; comp-5, floating, functions, debug, CALL/CANCEL, ACCEPT, DISPLAY of non-unsigned-zoned, files (FILE_RULES), table SORT). Side effect: GC+ACU/GC+RM now run (accept refused per ACCEPT). Tests: rules rm_cobol/files/size_errors 26/26, interp rm_cobol 25/25 green; check 0 warnings (ir, rules, interp). Docs en/zh/ja: evidence#rm-run-rules, compatibility Executing programs, gnucobol-layout; todo group R rewritten to open items. progress 80% (basis: code+tests+docs done, broader test run + commit left)

- 2026-12-24 04:54 runtime-engineer: broader tests green: -p cobaltite-rules all binaries ok, interp rm_cobol/pointers/national/programs/micro_focus_probes ok, java rm_cobol ok, cli compile 14/14 (ran, not skipped) input 47/47 rules 4/4; cargo check --workspace --tests 0 warnings. Commit 312ccb84a. EC2 line removed (box left up: T0353 still in use). progress 85% (basis: this session's scope done; open list below is remaining work of the task)

- 2026-12-24 05:13 runtime-engineer: review fixes, commit 2630474fb. (1) GC+ACU screens = console-is-crt (new Screens::ConsoleIsCrt; acu-strict.conf console-is-crt: yes): DISPLAY without UPON / UPON CONSOLE refused, UPON SYSOUT runs; test interp gnucobol console_is_crt_of_gc_acu; docs gnucobol-layout en/zh/ja + todo (realia also console-is-crt: yes but uses GC+MVS: added as open). (2) RM index bytes: lower.rs index_bytes_shown refuses a group holding an index data item, or an item redefining it, where used (LRM p.145); test bytes_of_index_data_items_lrm_p145. (3) run.rs precision comment restated. (4) statements.rs DISPLAY comment restated (readable would insert a point; micro-focus default shows the digits as RM does); RM-run.toml zoned-moves cites LRM pp.351-352; test return_code_lrm_p21. EXTERNAL check kept on syntax RM: not trivial as a rule value, since GC+MF/ACU/RM have data-without-value spaces but EXTERNAL records measured LOW-VALUES. Tests: check --workspace --tests 0 warnings; -p cobaltite-rules all ok; interp rm_cobol 27/27, gnucobol 78/78, screens 20/20.

## Result

Commit 312ccb84a on t0040-rm-group-r (from main 84d7f25b8).

- Settled (manual): run.division-by-zero undefined (LRM p.202), invalid-zoned error and zoned-moves by-value (p.203), return-code s9(4)-binary (p.21; index data items hold occurrence numbers p.407, 4 bytes UG p.168), data-without-value spaces (UG pp.205,367), length-digits as-needed (pp.17,149).
- The 22 unknown rules are no longer needed by every program: SELDOM_NEEDED in run.rs + needs() in cobaltite-ir. RM programs run; refused where needed: arithmetic with /, ** or a result > 30 digits (exact_without_rule in operands.rs; DIVIDE REMAINDER; XML/JSON), COMP-5, CALL/CANCEL, ACCEPT console/SYSIN, DISPLAY of numbers other than unsigned zoned, all files (FILE_RULES), USE FOR DEBUGGING, table SORT, ORD/CHAR/NUMVAL-F, COMP-1/COMP-2 floats, EXTERNAL records (RM fills them with the fill character).
- Side effect: GC+ACU and GC+RM (only run.accept unmeasured) now run; ACCEPT console/SYSIN refused there.
- Tests: rules rm_cobol (run_rules_from_the_manuals, run_rules_not_told), files (other_standards_of_cobc); interp rm_cobol (programs_run_with_the_rules_of_rm_ug448, arithmetic_not_told_lrm_p201, incompatible_data_lrm_p203, refused_where_a_rule_is_not_told, files_not_told). All related suites green, cli compile 14/14, check 0 warnings. Not run: full golden/NIST (batch).
- Docs en/zh/ja: evidence.md#rm-run-rules, compatibility.md Executing programs, gnucobol-layout.md; todo.md group R rewritten to the open list; GC std item updated.

Remaining (split list, also in docs/todo.md group R):
1. run.arithmetic value for RM (36 digits guaranteed, quotient decimals not told): new Precision value + runtime/native/Java; L.
2. Files: the five FILE_RULES (status, length-of-record, rest-of-area, record-contains, assigned-name) need new values/splits; M-L.
3. run.comp-5 (BINARY with native byte order; new Repr), run.display-numbers (bytes as stored), run.accept (end of input ends run), run.pointers (ordered); M each.
4. EXTERNAL records filled with fill character (runtime/native/Java); S-M.
5. run.program-names: not told; stays refused unless a source is found.

## Notes for others
- 2026-12-24 04:25 pm: dispatched from main 84d7f25b8 (user asked for more parallel work; box up).
- 2026-12-24 04:54 runtime-engineer: also touched (unclaimed by others) crates/cobaltite-rules/src/lib.rs (export FILE_RULES), crates/cobaltite-rules/tests/files.rs, docs/{,zh/,ja/}gnucobol-layout.md. Behaviour change for the batch: GC+ACU and GC+RM programs now run (ACCEPT console/SYSIN refused with run.accept); RM programs run. Status is review, not done: the split list under Result is what is left of T0040 (about 5 h or more; arithmetic is L).
- 2026-12-24 04:55 pm: 312ccb84a verified (trailer, clean); review dispatched. Remaining split list in Result (5 items) to become tasks after review.
- 2026-12-24 05:05 pm: review approve with fixes: GC+ACU DISPLAY without UPON must be refused (console-is-crt unmeasured); RM index-item bytes visible via group MOVE (refuse if small); run.rs:530 comment; nits. Sent back.
- 2026-12-24 05:13 pm: 2630474fb verified (trailer, clean); review fixes done; ready-to-merge (batch 235). Remaining group R items stay in todo.md.
- 2026-12-24 05:41 pm: merged in batch 235 (main 9df04e9c9, pushed).
