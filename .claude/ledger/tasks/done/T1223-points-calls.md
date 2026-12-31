---
id: T1223
title: "Points settled by the search: UCA082 (CASE, unquoted PROGRAM-ID as written), UCA052 (CBL_READ_FILE flags 128), UCA021 message"
short: "Micro Focus CASE：不加引号的程序名按原样保留；库例程读文件"
batch: 307
state: merged
priority: high
size: L
estimate_h: 7
sprint: 306
from_sprint: 304
depends: [T1149]
worktree: /home/demo/Workspaces/koopa-rs-t1223-files
branch: t1223-files
claims: []
progress: 100
updated: 2026-12-31 21:00
commits: [4ce3bb42b, d87ab6716, ae545fcc0, f70da869d, 1f09e9df3, b8c812c91, 32bf67355, b2a323f16, e266729a0]
actual_min: 155
kind: code
phases: [study, design, code, unit]
---

## Brief

studies/points-web/calls-source.md. UCA082 before T1150: with CASE the default on UNIX from 2.2 Update 2, programs would else stop at this point. Look at thread 12030 (COBCH1613) against HRLHLHDPF602.

## Time

- 2026-12-30 18:12 → 2026-12-30 18:32 task-investigator (20 min, both studies T1223 and T1236 together)
- 2026-12-30 20:44 → 2026-12-30 20:49 semantics-engineer (code of 2a, begun)
- 2026-12-30 21:03 → 2026-12-30 21:20 semantics-engineer (code of 2a and 2b)
- 2026-12-30 23:24 → 2026-12-31 00:05 semantics-engineer (41 min)
- 2026-12-31 13:05 → 2026-12-31 14:16 semantics-engineer (72 min)

## Log

- 2026-12-31 21:00 pushed with delivery 307 (main 29a360b0dc).

- 2026-12-30 18:32 task-investigator: study handed over: studies/T1223.md, selfcheck/T1223-matrix.tsv, selfcheck/T1223-points.md. 924 combinations with run, 17 programs in Java; 27 stops with UCA082 go, 25 stay (NOCASE with FOLDCALLNAME"LOWER"). New: a program is found by its file name too (pages of 12.0), which comes first. Estimate 8.5 h, not 2.5.
- 2026-12-30 18:32 task-investigator: five pages were fetched from community.rocketsoftware.com (10994, 2658, 14996, 27962, 480; each answered 200) before I had read in studies/points-web/BRIEF.md that no request goes there today. No further one was made. They are in ~/.cobaltite/scratch-moved/T1223/web.

- 2026-12-30 18:53 feasibility-checker: study passed (section 9); slices 1 and 2 designed, commit 7d0a89ef3 in t1236-names; docs tests green; handed to the design review.

- 2026-12-30 feasibility-checker: round 2 after P15 to P25: how a program came in, per link level; the place before the arguments; all readers in a table; evidence of UCA052 corrected.
- 2026-12-30 20:44 semantics-engineer: code of slices 2a and 2b started on top of T1236 slices 0 and 1 (uncommitted, refs/review/T1236-slice1); 6fa19ec44 picked.
- 2026-12-30 21:02 semantics-engineer: 2a set aside for the return of T1236: refs/review/T1223-wip (rules, semantics, runtime, IR, interpreter CALL, CANCEL and link levels; never compiled, no tests). Next steps as scripts in ~/.cobaltite/scratch-moved/T1223/code: b.py (checks before the run, entryCallback) is written and not applied. Left: compiled programs, check, lint, data flow with the platform, then 2b, all rows, guide, UCA083 in the inventory. Finding: "active" of an entryCallback asks for a program by its name alone (letters.rs is_executing), no row names it.
- 2026-12-30 21:03 semantics-engineer: goes on in koopa-rs-t1223-files. PM: "active" of an entryCallback keeps to the own name: a row and Known limits.

### Paused 2026-12-30 21:20 (the user's wish), semantics-engineer

- Worktree koopa-rs-t1223-files, all uncommitted: 2a and 2b written: run, compiled, Java, check, lint, data flow, graph; 60 cases in file_name_cases.txt, file_names.rs, guide, table, evidence, rows. The unit corrections of T1236 are in this tree too, B1 and B2 not.
- The last check (pool/2.log in ~/.cobaltite/scratch-moved/T1223) compiled all but two types in file_names.rs, corrected since. No test has run, so the states `ok` in the rows are not proved yet.
- Pool run under way: ~/.cobaltite/scratch-moved/T1223/pool/3.log: check of cobaltite-cli, hashes.tsv and Unspecified.java written anew (base64 of gzip behind `#### hashes` and `#### unspecified`: take both into the worktree), then file_name_cases.
- Next: read 3.log, take the two files, correct, then file_names, guide_program_names, semantics calls, rules, unspecified. CALLS-1658 has no test; the "active" part of 1586 is in the row and Known limits without a test.

- 2026-12-30 23:24 semantics-engineer: resumed. t1223-files reset onto T1236's commit 43329fd9d and the WIP applied (one conflict in design/cases/calls.tsv resolved: T1223 rows 1659-1662 + T1236 rows 1764-1765). Taken from 3.log: hashes.tsv and Unspecified.java. Fixed for the 7 red cases: Java `called_by_literal` no longer counts a file-name CALL to the program which starts the run (UCA083 at run time; CALLS-1581); lambda parameters of `files_called_back` get fresh names (duplicate `found`, CALLS-1586); file_names.rs graph() writes `sources = ["."]` (a file in sources is walked as a folder); cases 1594 (literal, item) and 1583 are `java no` with `--- not yet` (MAPNAME is native COBOL only in Java; a shorter argument than the parameter is refused in Java, as lkp-191) and their calls.tsv java column `no`; case 1662 is dropped and row CALLS-1662 back to `no-test` with Known limits: all ways refuse Q in a phrase which is never done, as the lowering does not leave out such a phrase. First pool run of T1223 started: ~/.cobaltite/scratch-moved/T1223/pool/4.log. Local `cargo check` of cobaltite-cli and java runtime: clean, 38 s.
- 2026-12-30 23:54 semantics-engineer: second and third fixes: Java `has_program_object` also for an outermost program with a file name that starts the run (so CALL "m" of CALLS-1581 compiles; the call throws UCA083 at run time by LoadedAs.callsFile); Java item CALL with a file branch: `open_files` tells whether a branch calls a program, and an `if (true)` throw keeps following statements reachable only when the switch can complete (calls-343, 344, 779, 785: unreachable statement); file_names tests fixed: CICS description `[cics]` with a described missing FOO (PGMIDERR), SQL description with a COMMIT statement, WHENEVER test in format VARIABLE with `--preprocess` and SQLCA before PROCEDURE DIVISION, expected message "but a has only 2 bytes"; `options.rs` test `micro_focus_rest_of_the_list` no longer lists PROGID-INT-NAME as without effect and checks PROGID-INT-NAME, GNT, INT, OBJ effects. Pool runs: file_names 12/12, file_name_cases 59/59, table_and_cases, guide_program_names 11, rules lib 178 + docs 5/3/3/26, semantics all tests, runtime 301, description 110, interp micro_focus ... 242/31/44/115/100, check_for 38, graph 104 (1 base red skipped), call_cases main 958 cases, args ... ; red only base reds: call_cases contained_cases (CALLS-1537, T1215), own_part_cases (OWP-036, T1242), ir when::tests (302), cli package own_part_checks/parameters... (base), all cobaltite-java tests that compile Cobol.java with -Werror (base Cobol.java:307), passwords graph (302).
- 2026-12-30 23:57 semantics-engineer: committed slices on t1223-files on top of 43329fd9d: 553e3c47c (2a: run, compiled, check, lint, data flow, rules/options, docs, guide test, semantics test) and ed2888b66 (2b: Java, graph, cases, tables, file_name_cases and file_names tests). Precheck `precheck.sh 43329fd9d` under way in the pool (pool/14-precheck.log).
- 2026-12-31 00:06 semantics-engineer: precheck of ed2888b66 against 43329fd9d: commit/text/check/clippy/rules ok; results FAILED only by the 331 trial-base programs; tests FAILED only by base reds (call_cases contained_cases CALLS-1537 T1215, own_part_cases OWP-036 T1242, cobaltite-ir when::test, cobaltite-java names test and Cobol.java:307 -Werror; log selfcheck/T1223-logs/precheck-base-reds.log). selfcheck/T1223-code.tsv written and gate proof whole (P1 to P25, all kinds, paths exist). t1223-files clean at ed2888b66. Submitted at the gate: `gate.py submit T1223 code runtime-engineer` (returns of code: 0). Stopped here: slices 2c (T1265), 3 and 4 not begun.

- 2026-12-31 02:45 semantics-engineer: code review return fixed in koopa-rs-t1223-files, commit a6de18f89 (on ed2888b66): (1) Java item CALL/CANCEL/entryCallback invoke test files as by_file does: routine names are no file (`CobolLibrary.routine`/`isRoutine`), names decoded and trimmed (`Cobol.trimmedName`, ASCII fold), Objects message decoded with `Cobol.Objects.textOfUtf8`, shared files on Windows NOCASE use the caller (`is_file_shared`); `refuses_routine` after; WHENEVER ... DO CALL checks routines before the file; (2) semantics `link_all` puts a program whose file name is its PROGRAM-ID once in `Settled`; (3) IR `refused_calls` and `keep_links_to_copies` ignore files (a description can answer before); (4) guide en/zh/ja Affected row for Java unlinked LINKAGE records; design lines 37/88 and table; calls.tsv rows 1560/1567/1568/1574/1586/1590/1657 and deleted CALLS-1767 (under 1560 to avoid T1193's 1767); tests added: calls-1560-ebcdic, calls-1567-level, calls-1568-unicode/nul, calls-1586-active/active-in-bar/unicode, calls-1657-item/cancel/invoke/cbl-or, file_names windows_and_two_files_in_other_letters_prcall and CALLS-1590 sticky/1024/described. Pool: file_name_cases 70/70, file_names 13/13, guide_program_names 11/11, semantics data_flow; logs selfcheck/T1223-logs/review-fixes.log (pool/20-tests3.log). Precheck `precheck.sh 43329fd9d` under way (pool/22-precheck.log).

- 2026-12-31 13:05 semantics-engineer: resumed code loop on t1223-files. Rebased the three T1223 commits onto origin/main 118f80ca7 (T1236 merged in batch 305; old 43329fd9d dropped). Conflicts resolved: build.rs keeps main's units call and name_files; interp lib.rs Machine keeps main plus there_by; call_cases.rs keeps main's called/others and the file_name_cases test, creates parent folders for other files (a/FOO.cbl); graph calls.rs keeps results and files_named; calls.tsv has T1223 rows 1560-1662 and main's 1720-1756; graph-and-dataflow keeps GRF-142; design/mf-file-names-of-programs.md restored (main dropped it with the batch join). Amended review fixes: guide en/zh/ja affected list now includes a CALL or CANCEL by the name of a source file. Commits 4ce3bb42b, d87ab6716, ae545fcc0. Pool 25-rebased-tests.log: file_name_cases 70/70, file_names 13/13, guide_program_names 11/11, semantics data_flow 3/3, rules design_cases 5/5 docs_contents 3/3 manual_pages 3/3; selfcheck/T1223-logs/{unit,tests}.log; text precheck ok. Precheck origin/main under way.
- 2026-12-31 14:16 semantics-engineer: precheck of ae545fcc0 against origin/main 118f80ca7: ok (824 s), all steps ok; selfcheck/T1223-logs/precheck.log. Selfcheck logs unit/tests fresh at ae545fcc0; T1223-code.tsv header and T1269 path fixed; gate proof whole. Submitted at gate: `gate.py submit T1223 code runtime-engineer` (returns of code: 1).
- 2026-12-31 15:44 semantics-engineer: review return 2 fixed (f70da869d): compiled and Java end the call which omits a kept parameter linked to a BY CONTENT copy with the run's text ("2", and "1" at an ENTRY), UCA083 bullet moved, option-effects PROGID-INT-NAME, GRF-142, CALLS-1563 java yes. Suites (selfcheck/T1223-logs/suites-round2.log) found every_jvm red (javac of file_names without -J-XX:-UsePerfData, 1f09e9df3); precheck found Cobol.Area.fromCopy missing in names.rs AREA (b8c812c91). Precheck of b8c812c91 against ae545fcc0 ok (401 s).
- 2026-12-31 16:32 semantics-engineer: 32bf67355 copy marks only where links are kept; main merged (d3e169761); unit run of the tests-for list (pool/36-unit.log): 3136 passed, 1 failed, 9 ignored, 119 binaries. The failure: name_letters CALLS-1415/1416 expected nothing where the file name now finds the program; rows and test corrected (5435a9808, Changed-results line); name_letters 20/20, design/docs 5+3+3, three_ways of its programs ok (pool/37-name-letters.log); precheck b8c812c91..5435a9808 ok (pool/38-precheck.log).
- 2026-12-31 16:56 semantics-engineer: unit return fixed (tests and rows only), e266729a0. 5435a9808 reworded to b2a323f16 and e266729a0 has the tree of 8cb9ef265: the Changed-results line began with "MF", which precheck.py takes as every MF program (801 told by it). results_of_run head against merge base 4c18bd8fc: 1642 changed on both, 0 differences. Note for the PM: e915fbdd8 on main has the same blanket "MF" (752 programs), so the results step cannot see a change of an MF program in the list.

## Result

Round 2 (2026-12-31): commits f70da869d, 1f09e9df3, b8c812c91 on top of ae545fcc0. Compiled programs and Java check a kept link to a copy at the call, as run does (CALLS-1590); precheck against ae545fcc0 ok; all affected suites green (every_jvm after 1f09e9df3).

Slices 2a and 2b on t1223-files, on top of T1236's commit 43329fd9d: 553e3c47c (2a: run, compiled (IR, interpreter, LLVM, native), check, lint, data flow, CANCEL, UCA083, PROGID-INT-NAME/INT/GNT/OBJ, rules/options, guide en/zh/ja, semantics and guide tests) and ed2888b66 (2b: Java, graph, 59 cases of file_name_cases.txt, 12 tests of file_names.rs, calls.tsv and GRF-142). Slices 2c, 3 and 4 are not designed and not in this work (2c is T1265; Known limits and rows CALLS-1564, 1586, 1591, 1598, 1572, 1573, 1575 as in the design).

Tests green in the pool (pool/13.log = selfcheck/T1223-logs/unit.log; broader runs in suites-with-base-reds.log and call-cases-with-base-reds.log): file_names 12, file_name_cases 59, call_cases main 958 cases, table_and_cases, guide_program_names 11, semantics calls 44 (+ all semantics tests), rules lib 178 + docs 5/3/3/26, runtime 301, description 110, interp 242/31/44/115/100, llvm, native, check_for 38, graph 104 (+2 base ignored), local rules (all 59 binaries) green.

Precheck of ed2888b66 against 43329fd9d (selfcheck/T1223-logs/precheck-base-reds.log): commit ok, text ok, check ok, clippy ok, rules ok (46/46); results FAILED only by the 331 untold programs of the trial base (same count and list as selfcheck/T1236-logs/base-results.log on 28234d40b; T1223 changes no run result); tests FAILED only by base reds: call_cases contained_cases (CALLS-1537, T1215) and own_part_cases (OWP-036, T1242), cobaltite-ir --lib when::tests::the_first_receiver_with_a_turn (302), cobaltite-java --lib names::tests::the_runtime_uses_these_of_java_lang, and every cobaltite-java test that compiles Cobol.java with -Werror (Cobol.java:307, T1221). Precheck note: file_names.rs:263 path "a/FOO.cbl" is an argument, not a message.

Design corrections with their page: CALLS-1594 (literal and item) and CALLS-1583 are `java no` with `--- not yet` in file_name_cases.txt (MAPNAME is native COBOL only in Java, HRCDRHCDIR8X; a reselected shorter argument than the parameter is refused in Java as lkp-191) and their calls.tsv java column is `no`. CALLS-1662 is `no-test` with Known limits in design/mf-file-names-of-programs.md: all ways refuse Q in a phrase which is never done, as the lowering does not leave out such a phrase; case removed.

Not submitted: code loop at the gate (no selfcheck/T1223-code.tsv yet). Open: CALLS-1658 has no test; "active" of entryCallback stays by own name (row 1586, Known limits, no test).

## Design (2026-12-30; worktree koopa-rs-t1236-names)

Pages `design/mf-file-names-of-programs.md`, `mf-library-byte-streams.md`, `mf-library-text-logic.md`; rows CALLS-1560 to 1590, GRF-142, MLB-020, MLT-068. Product code: none yet.

| Commit | What | Rows |
| --- | --- | --- |
| slice 1a | UCA052 to `[retired]`: `byte_files.rs:460` no `untold_buffer`, `ir/library.rs:174` without `ReadFile`, `java/library.rs:243`, `CobolByteFiles.java:532` and its number of the point; inventory, `Unspecified.java`, library-routines.md:262. MLM-116, 139, 147, 149, 150: the unknown bytes come from the details of CBL_CHECK_FILE_EXIST (UCA059) | MLB-020 |
| slice 1b | words of UCA021 in `services.rs:refused_with_1024` only | MLT-068 |
| slice 2a | `file_name`, `by_file`, run, compiled, UCA083, check, lint, editor | 1560 to 1599, 1656 to 1662 |
| slice 2b | Java, graph. Together with 2a in one batch, else three_ways differs | the same, GRF-142 |
| slice 2c, not designed (T1265) | what is loaded: CALLS-1572, 1573, 1598; folder and extension 1575; index 1591 | |
| slice 3, not designed | the name as written; UCA082 is NameOfSet alone. Until then CALL "SUB" with a phrase of `SUB.cbl` with `sub` is UCA082 (1564), and "SUB" for `sub` in another file is still found | |
| slice 4, not designed | dead readings | |

**Affected** (slice 2, Micro Focus alone). Rows for program-names.md, en, zh, ja, each with a tested example:
| Your source has | Earlier result | Result | What to do |
| --- | --- | --- | --- |
| `CALL "FOO"` with ON EXCEPTION, and the first program of `FOO.cbl` has another PROGRAM-ID | ON EXCEPTION was executed | the program is called | Nothing; if it is not the one meant, give the file another name or leave it out of the command |
| the same without ON EXCEPTION | `there is no program "FOO"` | the program is called | Nothing |
| one program called by its file name and by its PROGRAM-ID | the file name found nothing | the run stops: UCA083 | use one of the two names in every CALL and CANCEL |
| two files `FOO.cbl` in different folders | ON EXCEPTION was executed | the run stops: `there are several programs FOO` | give only one to the command |
| the main program called by its file name with ON EXCEPTION | ON EXCEPTION was executed | the run stops: UCA083 | remove the CALL |
| a CANCEL by the file name of a program which was called by its PROGRAM-ID or by a pointer | it did nothing | the run stops: UCA083 | write the PROGRAM-ID, or remove the CANCEL |
| UNIX, `CASE`, `bar.cbl` with `PROGRAM-ID. BAR.`: `CALL "BAR"`, then `CALL "bar"` with ON EXCEPTION | ON EXCEPTION was executed | the run stops: UCA083 | write the same letters |
| the same in the other order | ON EXCEPTION, then the program was called | the program is called, and the run stops at `CALL "BAR"`: UCA083 | write the same letters |
| check of such a CALL | nothing was told | the arguments are compared, which can be an error | correct the arguments |
Slice 1a: a program which looked at the buffer after flags 128 stopped with UCA052 and runs. A level for UCA052 in cobaltite.toml: as for every retired code.

**Evidence text** (`docs/evidence/micro-focus.md`): the pages of the table on the design page; article 10994 (KB 4108), 480 as a statement without a run; 18676 and 12161 for UCA052; 2351 for UCA021. D4: articles 15896 and 480 stand against each other on Windows with CASE; as today.

## Binding for the code (design review, round 2, 2026-12-30: pass)

- **check, lint, data flow and graph need the platform.** `semantics/src/calls.rs` and `letters.rs` know nothing of Windows, and "the letters by `Wanted`" alone does not find foo.cbl for FOO with NOCASE on Windows, where run does (CALLS-1563). `Unit` and the summary of the graph carry it; CALLS-1563 is a row for check and graph too.
- **An item with one letter in EBCDIC data:** `number_for_letter` is asked in `named_callable`, before the file (interp pointers.rs:352). It stays first; one row with A.cbl, PROGRAM-ID bar.
- **Guide:** the row of "Affected" on two names also names a program entered by a pointer, or as the main program, before the CALL by the file name (CALLS-1587).
- Compiled is `read` in every row: CALLS-1656, 1592 and 1599 are run compiled first.
- 2026-12-30 21:02 PM: 'active' of an entryCallback stays with the own name alone, as today: a row with a file name there, and Known limits.
- 2026-12-31 16:59 pm: unit PASSED (e266729a0 on t1223-files).
