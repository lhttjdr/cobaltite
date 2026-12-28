---
id: T0885
title: CALL - valid code refused: parameters in WORKING-STORAGE, COMMON programs, PROGRAM-ID AS, ADDRESS OF, OMITTED, ENTRY
short: CALL 正确写法被拒绝
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0885-call-refused
branch: t0885-call-refused
depends: [T0869]
claims: [PROCEDURE DIVISION USING, finding of programs, CALL arguments ADDRESS OF and OMITTED, SET TO ENTRY]
size: L
estimate_h: 4
actual_min: 83
progress: 85
started: 2026-12-29 01:20
updated: 2026-12-29 02:43
---

## Brief

Defects 11 to 16 of T0869 (`tasks/T0869-audit-calls.md`, "## Defects": program, output, expected result and page of each).

- Run, compiled and Java alike; check, lint and graph know the forms too. T0866 changes the lowering of GIVING of GOBACK, EXIT PROGRAM and STOP RUN: stay out of it.
- Done for a defect: its rows of design/cases/calls.tsv are `ok` and its programs in apps/cobaltite-cli/tests/call_cases.txt run (`wrong` becomes `yes`), with the neighbour cases added; docs in three languages where they say something of it.
- One commit for each defect.

## Cases

design/cases/calls.tsv; new rows there.

## Time
- 2026-12-29 01:20 → 02:43 runtime-engineer (83 min)
- 2026-12-29 03:09 → (open) runtime-engineer

## Log
- 2026-12-29 01:20 runtime-engineer: started
- 2026-12-29 01:35 runtime-engineer: table commit 949efc0a3 (first review of T0869, for T0882, T0884, T0886 too): 260 rows, each with its program; wrong ones are marked and the test fails when one becomes right; new: design/calls.md. calls-161, 090, 172, 177, 104, 112, 175 unsettled; calls-012 a defect.
  New defects found by its rows, none of them mine: calls-254 (Java: the first program uses a parameter it did not get, and goes on), calls-260 (RETURN-CODE as an argument has the bytes of COMP-5, the page says COMP), calls-251 (CASE, T0896). Mine: calls-238, 193, 250 (SET TO ENTRY of a missing program), 240 to 242.

- 2026-12-29 02:03 runtime-engineer: a copy of my target filled the disk of i-062e733718aeab4a7 (168 MB free for about a minute, 17:02 UTC); stopped and removed. "No space left" in runs of others around 17:02 to 17:12 UTC comes from the full disk, not from their code. My target is now built without debug information (about 5 GB instead of 9).
- 2026-12-29 02:30 runtime-engineer: defects 11 to 16 committed, one commit each; second worktree ../koopa-rs-t0885-next (detached, same tip) used for the later ones, to be removed.

- 2026-12-29 02:41 runtime-engineer: the disk of i-062e733718aeab4a7 was full again (0 free at 02:41:43 JST; 98 % half a minute before, while my Java tests were building, among others). My folders are removed, 5 GB free at 02:42. Failures of others with "No space left" around 17:41 UTC come from it.
- 2026-12-29 02:42 runtime-engineer: stopped, as the machine goes down at 02:48. Second worktree removed.

- 2026-12-29 03:12 runtime-engineer: machine i-0df59ad9d056aa3b5. Batch 291 merged, corrections on top. rustc of the shared machine crashed at 03:27 (SIGSEGV of several processes at once, also of others, gone on the second try).
- 2026-12-29 03:42 runtime-engineer: the 4 failures of files_and_calls were the full disk: green now. nested_and_shared failed, a defect of mine in d4cf1bef9: Java did not find programs within a program of a second file ("there is no program"), as is_in_scope went by the number within the file. Corrected, with row 308. calls-009 and 010 are right by batch 291.
- 2026-12-29 03:45 runtime-engineer: 247fa695b merged, the 308 rows in the new form (ids CALLS-001 to 308, same numbers); row 247 now tests its refusal by its message.

## Result

Commits, in order: 949efc0a3 table of T0869; 07b5e194c defect 11; d362c1673 defect 13; d4cf1bef9 defect 12; 013633155 defect 14; 267a71081 defect 15; e90be7579 defect 16.

- 11: a parameter of the WORKING-STORAGE or FILE SECTION is a copy, in all three. Also right by it: calls-254. Refused: STICKY-LINKAGE"2" (calls-247), CICS.
- 13: found by the program-name and the literal after AS; check, lint, project index and graph too. GnuCOBOL: only the literal (cobc 3.2).
- 12: one scope rule for all (`is_in_scope`). GnuCOBOL as before for COMMON (cobc 3.2).
- 14: run and compiled. Java refuses these rows, as it has no records of the linkage section which get an address.
- 15: run and compiled. Java refuses every OMITTED.
- 16: all three. SET TO ENTRY of a missing program does not stop any more.

**Not ready for a merge: the tip e90be7579 is red, and its corrections are written but neither built nor tested** (uncommitted in the worktree, 20 files).

Tested at e90be7579 (not at each commit between):
- semantics, ir, runtime, native, llvm, graph, backend, project, interp: 104 `test result: ok`, no failure. CLI: analyze_sources 15/15, calls 1/1, graph 69 (2 ignored).
- precheck --no-tests: commit, text, check, clippy ok; `rules` FAILED: dialect_questions (two new questions for GnuCOBOL in semantics).
- call_cases: 5 of 306 differ. calls-067, 241, 242: the texts I had written had one digit too few for S9(9) COMP-5 (as in the other rows, PROBE22). calls-142: right in Java now. calls-032: a defect of d4cf1bef9, Java left out CANCEL of the main program without a word, where it refused before.
- cobaltite-java: unittests, communication, descriptions ok; files_and_calls has 4 failures (description_without_sql_files_or_stop_docs_using_input, micro_focus_entry_points, files, undefined_rest_of_area). The disk was full: "No space left" is seen for the first; the log of the others is cut, so their cause is not known. The later binaries of the crate have no result.

Corrections in the worktree:
- Java: CANCEL asks first whether the program can be active, by literal and by item; new row calls-307 (item).
- Rule `run.finding-programs` ("standard", "gnucobol") in place of the questions for the dialect, with the pages for IBM, RM and ISO 1985; docs in three languages (70 rules).
- Texts of calls-067, 241, 242; calls-142 ok.

To do on the next machine: `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test -p cobaltite-rules --lib options::dump` and copy `crates/cobaltite-rules/tests/options_dump/hashes.tsv` back; all of cobaltite-rules; interp programs and micro_focus_probes; semantics calls; all of cobaltite-java; call_cases; precheck 48e8c15b4. Then commit.

Notes for others:
- The graph joins a CALL with every program of the name in the project; it does not know the scope of contained programs (a private T of one program and a separate T are both joined, `ambiguous`).
- calls-260: RETURN-CODE as an argument has the bytes of COMP-5, the page says COMP (T0886).
- A PASSES edge into the WORKING-STORAGE of an INITIAL program is there although its VALUE overwrites the copy.
