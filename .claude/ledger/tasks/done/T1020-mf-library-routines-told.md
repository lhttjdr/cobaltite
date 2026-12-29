---
id: T1020
title: Micro Focus library routines we do not have: refused before the run, told by check and lint
short: MF 库例程缺失时未提示
state: merged
priority: high
size: M
estimate_h: 5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1020-library-told
branch: t1020-library-told
depends: []
claims: [crates/cobaltite-rules, crates/cobaltite-ir, crates/cobaltite-native, crates/cobaltite-llvm, crates/cobaltite-java, crates/cobaltite-graph, crates/cobaltite-interp, crates/cobaltite-lint, apps/cobaltite-cli]
progress: 100
actual_min: 49
started: 2026-12-29 07:36
updated: 2026-12-29 12:48
batch: 294
commits: [57a1e0f24, 6d62cb777]
---

## Brief

None of the 229 CBL_/PC_ routines is executed (list in tasks/T1009-*.md). CALL "CBL_..." with ON EXCEPTION takes that branch in silence and the run ends with 0; without it the run stops after earlier output with there is no program; check, check --for and lint say nothing; X"E5", X"91" and X"F4" stop with a misleading UTF-8 message. Wanted: a CALL of a literal which the vendor pages list as a routine of its library, and which no program or stub of the user provides, is refused before anything runs, naming the routine and its page, in run, compiled and Java; check and lint report it; the graph names it as a library routine. A name in an item: refused at the CALL. IBM, GnuCOBOL and ACU libraries: the same if their pages list them, else a note. Case table first.

## Log

- 2026-12-29 07:36 runtime-engineer: started; worktree from batch293 (6297cc619); case table first, no code.
- 2026-12-29 07:44 runtime-engineer: tried with target/debug/cobaltite of 00:53 and cobc 3.2; case table (84 rows: 54 defect, 29 no-test, 1 unsettled) in design/cases/library-routines.tsv, page design/library-routines.md, searches and cobc measurements in docs/evidence/README.md of the worktree, uncommitted. Only a script of mine checked them, not cargo test design_cases. calls.tsv is T0869's, so the table is a file of its own. Progress 20 %: step 1 of the brief. Blocked: the table waits for its review.
- 2026-12-29 07:44 runtime-engineer: size S is too small, it is M: list of names, three ways, check, lint, graph, guide in three languages. About 4 h are left, by T0877 and T0879 (249 and 198 min), which also changed all ways.
- 2026-12-29 08:16 runtime-engineer: table reworked (135 rows), code, tests, guide page and docs written by the changed rule. Nothing compiled, no cargo test run; tried with the binary of 00:53 only that the 87 programs of the cases parse and what they did before. Uncommitted in the worktree and saved as patches. Blocked: needs a pool machine, and T0883 for calls.rs of cobaltite-java.
- 2026-12-29 08:36 runtime-engineer: review 2 done, points 1 to 6: cobc is named only where its routine is before the program; the name is read by the dialect of the program with the CALL (`Ctx::running`, for every user of `name_in`), test `programs_of_two_dialects`; 29 more cases (116), LIB-141 to 148 new; the guide compiled and in Java; words of SET ... TO ENTRY; measured again with cobc in four dialects, 14 programs. Found: MF refuses `CALL "A" & "B"` and `CALL N"..."` itself, before the run (LIB-016, 128). Patches renewed (the earlier ones in `review2/`). Still nothing compiled.
- 2026-12-29 09:06 runtime-engineer: joined with T1021 on 6392beb6e in /home/demo/Workspaces/koopa-rs-join-library-294, patches and tests.txt in ~/.cobaltite/patches/batch294/join-library/. Conflicts only in docs/README.md (three languages) and reference/. Not compiled. Blocked: waits for a machine.
- 2026-12-29 09:42 runtime-engineer: tested and committed with T1021 (time there). Changed by the tests: LIB-060 (`cobaltite test` ends with 42 at the CALL, the other test cases after it do not run) and LIB-145 (Java refuses the convention 1024); ACUCOBOL-GT has its own library in check.
- 2026-12-29 12:48 PM: closed, in main with 57a1e0f24, 6d62cb777. Left: LIB-069 and LIB-129: T1042.

## Time

- 2026-12-29 07:36 → 2026-12-29 07:44 runtime-engineer (8 min)
- 2026-12-29 07:51 → 2026-12-29 08:16 runtime-engineer (25 min)
- 2026-12-29 08:20 → 2026-12-29 08:36 runtime-engineer (16 min)

## Result

- Commits 57a1e0f24 (reference lists, by itself green in cobaltite-rules) and 6d62cb777 (T1020 and T1021 together, as T1020 alone is red: its corrections are in the patch of T1021) in `join-library-294`, on 6392beb6e.
- Tests on i-07b21e4471a5edd82: `cargo check --workspace --tests` 0 warnings; 209 case programs in run, compiled and Java; rules, ir, graph, lint, native, llvm, description, runtime, semantics, interp, java and the CLI tests of tests.txt: 3597 passed, 3 failed (graph format in a test, a JVM flag of a new test, an old message of CBL_THREAD_CREATE), corrected and green in the second run. Precheck against 6392beb6e: ok, all six steps.
- Design: `design/library-routines.md`; for users, with old and new results: `docs/using/library-routines.md`.

## Notes for others

- 2026-12-29 07:44 runtime-engineer, to decide with the review of the table:
  1. Compiled programs (LIB-030): compile warns, the program refuses at its start, as [[calls]] of COBALTITE_INPUT is known only then. Refusing in compile would break answers which work today.
  2. GnuCOBOL (LIB-075): cobc takes its own routine also when a program of the user has the name; we run the user's today, a wrong result. The table refuses it, against "no program of the user" in the brief.
  3. The list is longer than the 229: MF_CLIENT_STATE_* (7), mFFH and MFFH_MODIFY_* (3), and the C$, M$ and I$ routines in the contents of VC 11.0 ja. Taken in.
  4. A CALL which is not reached stops the program too (LIB-004, LIB-005).
- Claims needed beside those above: cobaltite-rules (the list), cobaltite-ir, cobaltite-native, cobaltite-llvm, cobaltite-java, cobaltite-graph, cobaltite-cli. T0883 has calls.rs of cobaltite-java now.

- 2026-12-29 08:16 runtime-engineer:
  1. `check --for`: "a finding of its severity; exit 1 stays" is written so: warning (the default) and error give exit 1, info 0, off or an allow comment nothing. It is not in `refused_by`. Say so if meant otherwise.
  2. `lint` ends with 1 for programs with such a CALL, as CAL003 is a warning by default.
  3. The states in the table are those which the tests have to confirm; `ok` and `refused` are not proven yet.
  4. Known defects left, rows LIB-069 and LIB-129: check and lint do not tell SET ... TO ENTRY; with CHARSET"EBCDIC" a number is not recognised.
  5. `editions.tsv` does not have the HRCLRHCALL pages which are being fetched into `reference/micro-focus/enterprise-developer-7.0-en`; the table names the contents of the book there. After `tools/dev/editions.py` the IDs can be put in. These pages can also tell more on the clash of names and on limits to systems; not read, but for three.
  6. T1021 to T1023 and T1009 take the routines which they execute off `crates/cobaltite-rules/libraries.tsv` in the same commit.

### Decisions (PM, 2026-12-29)

1. LIB-030: compile warns, the compiled program refuses at its start. Yes.
2. LIB-075, GnuCOBOL: refused also when the user has a program of that name, as cobc runs its own (measured). Yes.
3. LIB-004, 005: a CALL that is never reached stops the run too: what cannot be executed is refused before anything runs (design rule); the message names the remedy.
4. LIB-008, 009: the names beyond the 229 are in the list. Yes.
5. The wider claims are given; crates/cobaltite-java/src/calls.rs only after T0883.

## Review 1 (RETURN)

T1020, case table and design page: **RETURNED. The direction is right, but there are 9 must-fix points.** Read only. "Tried" means target/debug/cobaltite of 00:53.

**Must fix**
1. **The numbers have no remedy (LIB-037 to 040, 045).** The refusal text for a number names none. A PROGRAM-ID cannot be X"91". `[[calls]] program = "\u0091"` is not matched ("not used", rc 3; tried). With decision 3, a guarded `CALL X"91"` could only be run by editing the source. Give `[[calls]]` a form for a number, and add it to the text and as a row.
2. **The remedy is missing or costly elsewhere.**
   - Java takes no `[[calls]]` (LIB-031). For MF a stub program is the only way there, but the message offers both.
   - GnuCOBOL refuses the stub program too (LIB-075), so GC in Java has no way at all, and that text names no remedy.
   - `--input` makes DATE, files and other missing programs errors: a program that ran with rc 0 stopped at ACCEPT FROM DATE once a description was given (tried).
3. **LIB-001, 003, 032 and "ON EXCEPTION is not for these": the reason is wrong as a general rule.** The pages limit routines by system. PC_FIND_DRIVES, PC_READ_DRIVE and PC_SET_DRIVE: "only available in the DOS, Windows and OS/2 environments" (fhdire, Object COBOL 4.1). PC_TEST_PRINTER: DOS only (prcblr). There ON EXCEPTION can be the right branch. Keep the refusal, but give the reason as "not known whether this system has it". The message should offer `missing = true`, which takes the branch today (tried: start, E, abc end).
4. **LIB-040 and 041.** `CALL X"41"` with ON EXCEPTION runs today (start, E, rc 0). The only source is the title of COBCH0782, a compiler message. If it holds, LIB-041 (program A wins) contradicts it; no page settles that, so 041 is `unsettled`. An item holding "A" must stay a missing program; no row says so.
5. **Wrong pages.** X"91" is not in uicblr (LIB-039); it is in prcblr and fhdire of Object COBOL 4.1. X"F4" and X"F5" (LIB-037) are in neither chapter cited; they are in prcblr of Server Express 2.0.
6. **LIB-079 and 080, IBM.** "The books are not in reference" does not cover all: the Enterprise COBOL 6.4 Migration Guide names CEE3ABD and ILBOABN0. ILBOABN0 has neither prefix, so even check would be silent. The Programming Guide also calls CEEDATE, CEEGTST, CEESIABS, CEESSSQT, CEETDLI, IGZCA2D and IGZCD2A. Take the list from both books.
7. **The example routine disappears.** Nearly all rows use CBL_TOUPPER, which T1021 (same batch) implements. Use one that stays missing, and one row that an implemented routine is off the list.
8. **LIB-060.** Java is `n/a`, but `cobaltite test --java` exists.
9. **"Affected" and the guide are not planned.** Only LIB-004 mentions the guide. The page needs old and new result, message and remedy for: a guarded CALL, dead code, ON EXCEPTION by literal and by item, SET TO ENTRY, X"41", a GC program of that name, Java translation (guarded and ON EXCEPTION programs translate today, rc 0), and `check --for`, now exit 1. For CBL_EXIT_PROC and CBL_ERROR_PROC (LIB-055) it must say that a stub means the procedure never runs.

**PM decision 3: as written I think it does more harm than good.** A program with `IF A = "xyz" CALL "CBL_TOUPPER"` gives the right result today (start, abc end, rc 0; tried) and would stop. Such CALLs are typical of error paths, and points 1 and 2 leave some of these programs without a remedy.
- Instead: name every such CALL in a warning before the first statement, and end the run at the CALL when it is reached, never taking ON EXCEPTION. No wrong result passes, and it matches items (LIB-032), X"AF" (LIB-043) and missing programs (LIB-010).
- Cost: output and files written before the stop remain, which goes against "executes nothing". CHAIN in a branch not taken is refused before the run today (tried), so this is an exception to the rule and the PM's or user's to decide.
- If decision 3 stays, points 1 and 2 come first.

**Missing rows**
- `missing = true` in `[[calls]]`: with ON EXCEPTION, without it, and for an item.
- `[[calls]]` for a number, and `repeat = true`.
- A routine the page limits to DOS or Windows, with ON EXCEPTION.
- The name in hexadecimal (X"43424C5F…"), as a national literal, and a two-byte X"4142".
- X"91" functions 11 to 16, 35, 60 and 61, and X"84" to X"88", X"94" to X"97" (prcblr, Object COBOL 4.1).
- IBM: a program of the user named CEEDAYS (runs today, tried), `[[calls]]`, an item, ON EXCEPTION, lower case (names fold to capitals).
- CEETDLI beside CBLTDLI (LIB-063); today "there is no program" (tried).
- GC: a given program of the name that nobody calls still runs; X"F4" and X"F5".
- `check --for` for a program that runs only with `--input`: always exit 1, or a way to say so?
- One row per remedy in a message, run as written, in each way.

**Minor**
- LIB-008, 009, 037, 056 and 062 hold several cases each; one refused statement per row.
- LIB-042, 046, 054 and 063 say "as it is" or "as now"; write the status or message.
- LIB-075: the clash was measured with `-std=mf` only; the row should say so or cover `-std=default`.
- 25 `defect` rows have no way marked `yes`; they were read, not seen.
- LIB-066: for compile only a remark, though the program always ends at its start without an answer.

**Fits:** objects linked in later do not apply, as `compile` takes all sources at once. MF programs of the user win (LIB-019, tried; ENTRY rows only read). X"A7" and X"B0" as bytes before decoding is sound.

**Not checked:** cobc measurements repeated, compiled programs, lint, graph, RM and ACU lists, LIB-049 to 053, page IDs of the 93 title-only routines, `design_cases`.

**For cases.md**
- A remedy named in a message is tried in run, compiled and Java, for each form refused (name, number, item); a form without one is a finding.
- A refusal of a library routine: does its page limit it to some systems? Then ON EXCEPTION can be the right branch.
- The example of a "not supported" row must not be what another task of the batch implements.

### Decisions on the review (PM, 2026-12-29)

- Decision 3 is replaced: every CALL of such a routine is named in a warning before the first statement, and the run ends at the CALL when it is reached; ON EXCEPTION is never taken by itself. This is the rule for missing programs and for names in items. check and lint report it.
- compile: warning; the compiled program ends at the CALL in the same way, not at its start (LIB-030, 066).
- `[[calls]]` gets a form for a number; `missing = true` is named in the message as the way to take ON EXCEPTION. Java: what `[[calls]]` cannot do there is said in the message of Java, which names only what works.
- GnuCOBOL: a program of the user with the name of a routine ends the run at the CALL, not before the run.
- X"41" with the name of a program: the row is `unsettled`; an item with "A" stays a missing program.
- `check --for`: reported as a finding of its severity; exit 1 stays, and lint suppressions and rules work on it.

## Review 2 (RETURN)

T1020: RETURN, by two small code points (1, 2); the rest is sound. By reading only: no cargo, none of the new tests was run. I did run cobc 3.2.0.

**Must fix**
1. Wrong text for MF and IBM. `crates/cobaltite-rules/src/libraries.rs`, `refused` and `warned`, add "cobc 3.2 takes its own routine, not the given program" whenever `is_given`, whatever the library. `is_given` also counts programs the CALL cannot see. Scenario: MF, PC_PRINT_FILE contained in another program (LIB-022, `no-test`): the MF user reads about cobc. Java passes the given programs only for GnuCOBOL when the name is in an item, so there the texts differ too. Say it only where `is_before_programs`; test LIB-022 in run, compiled and Java, literal and item.
2. Compiled, programs of two dialects. `name_in` (`crates/cobaltite-native/src/programs.rs:45`) takes the library of `programs.first()`; `cbl_find_program` and `cbl_program_address` take the caller's, as run does. Scenario: first program IBM, an MF one does `CALL X"91"`: `cbl_described` reads the byte as text, so the run ends on the encoding and `[[calls]]` for the number is not matched. `cbl_described` has `caller`: pass it, check the other users of `name_in`, add a row.

**Tests and table**
3. Reachable but `no-test`: LIB-013, 016, 017, 024, 042–044 (X"AF" still works), 053 (WHENEVER ... DO CALL, new Java and run code), 058, 061, 125, 128, 130. First 042–044 and 053. LIB-059 is `ok`, but run, compiled and Java are only `read`.
4. LIB-069 (SET ... TO ENTRY not told by check and lint) and LIB-129 (EBCDIC number) are `defect`: each needs a ledger task.
5. The guide's examples are tested in `run` only (LIB-136), while the page says compiled and Java are the same. Run program, stub and `missing = true` compiled, and program and stub in Java.

**Minor**
6. SET ... TO ENTRY has no ON EXCEPTION, but the refusal says "so ON EXCEPTION is not taken" and the warning "also with ON EXCEPTION".
7. PM: graph format. Main has 21, batch 293 takes 22; T1020 and T1026 (its ledger) both say 23, and T1010 wants it too. In one batch: one number and one joined "22 | 23" table; otherwise number them at the merge. CAL003 clashes with nobody.

**Asked, and good**
- GnuCOBOL ending the run is supported by measurement, not a must-fix. The evidence had the clash only for `-std=mf`. I measured CBL_TOUPPER with a user program of that name in the same source, by literal and item: cobc's own routine runs with `-std=default`, `mf`, `ibm` and `cobol2014`. An ENTRY of that name loses too (item: `default`, `mf`, `ibm`; literal: `default`). Please add this to `docs/evidence/README.md#gnucobol-library-routines`. Java by item is right as well (`find` leaves such programs out of the `switch`).
- MF and IBM: a user's program which the CALL can see wins in all three ways. No page settles this for MF; the evidence says so.
- The nine points are answered. Numbers, CALL by item, CANCEL and `cobaltite test` agree between the ways, apart from 1 and 2.
- Guide in en, zh, ja: affected, old, new and remedy are there and say the same; a test compares the code blocks.

### PM decision, 2026-12-29

Batch 294 raises the graph format once, to 23, for T1010, T1026, T1032 and T1020 together, with one joined table "22 | 23"; whoever is merged later adds his lines to it.


## Review of the code

Pass by reading; text at the end of the last review in `tasks/T1021-mf-library-logic-case.md`.
