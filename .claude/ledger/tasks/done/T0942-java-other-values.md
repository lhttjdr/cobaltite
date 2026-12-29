---
id: T0942
title: Java gives other values than run: national items, COMPUTE and DIVIDE, INIT-BY-TYPE, record too short, rest of the record area
short: Java 结果不同
batch: 295
state: merged
priority: high
size: L
estimate_h: 8
owner: runtime-engineer
depends: [T0887]
claims: [crates/cobaltite-java/src, crates/cobaltite-java/tests, apps/cobaltite-cli/tests/three_ways/differences.tsv, crates/cobaltite-runtime/src/decimal.rs, crates/cobaltite-runtime/src/functions.rs, crates/cobaltite-runtime/src/connection.rs, crates/cobaltite-runtime/src/files.rs, crates/cobaltite-runtime/src/keyed.rs, apps/cobaltite-cli/tests/arithmetic_cases.rs, apps/cobaltite-cli/tests/arithmetic_cases.txt, apps/cobaltite-cli/tests/file_cases.txt, design/cases/move-arithmetic.tsv, design/cases/files.tsv, docs/using/other-results.md]
worktree: ../koopa-rs-t0928-on-java
branch: t0928-on-java
progress: 100
---

## Brief

Defects 4, 5, 6, 8 to 12, 15 of the list "## Defects" in `tasks/T0887-*.md` (programs, dialect, both outputs; the number after # finds the program). 5 is decided by the page (digits on the way), 6 by cobc (a GC dialect). 11: what is not known has to be told, as run does. The compiled side of 15 is T0884.

Done: each has a row in the case table of its area (form: design/README.md) with a program run in every way that supports it; the line of T0887's list of known differences is removed with each correction; docs in en, zh and ja where they say otherwise.

## Time
- 2026-12-29 12:36 → 13:11 runtime-engineer (machine: joined tree of the five tasks, main taken in)
- 2026-12-29 12:14 → 12:35 runtime-engineer (machine: java-values-294, then T0928 on it)
- 2026-12-29 11:45 → 12:03 runtime-engineer (T0960, T0941, T0942, T1076 moved onto 569d9b11d)
- 2026-12-29 11:27 → 11:33 runtime-engineer (corrections after Review 2, joined with T0941 and T1076)
- 2026-12-29 11:11 → 11:22 runtime-engineer (with T1076)
- 2026-12-29 10:37 → 11:10 runtime-engineer
- 2026-12-29 09:15 → 09:47 runtime-engineer
- 2026-12-29 09:47 → 10:27 runtime-engineer

## Cases
Programs in `arithmetic_cases.txt` (NUM) and `file_cases.txt` (FILES), each in run, compiled and Java:
- 4: NUM-343 to 348. 5: NUM-340, 341. 6: NUM-342, 351 (IBM keeps 2, as run).  8: NUM-349. 9: FILES-440 to 443, 448. 10: NUM-350. 11: FILES-444, 445. 12: FILES-446, 447.
- 5 and 9 were wrong in run and compiled too: no size error for an intermediate result (Programming Guide 6.5 pp. 837-840, Language Reference 6.4 p. 297); the state of the file before the length (cobc 3.2).

## Log
- 13:11: committed as dfcfa0ae2 in ../koopa-rs-t0928-on-java (branch t0928-on-java; parents 6a0678cee and main ee25a9b97), with T0960, T0941, T0942, T1076 and T0928. Named tests green on i-001a82d76178da5dc; logs ~/.cobaltite/scratch-moved/java294/joined1.log to joined4.log. Not run: golden full (Cobol.kg changed), three_ways (its three lists merged with main by lines).
- 2026-12-29 09:46 runtime-engineer: code, cases, tests and docs written, not compiled, not committed; patch ~/.cobaltite/patches/batch294/t0942.patch on 6392beb6e. To do on a machine: `COBALTITE_WRITE_CASES=1` for move-arithmetic.tsv (rows NUM-340 to 351 are not in the table yet), arithmetic_cases, file_cases, filled_binaries, gnucobol, national, options, three_ways full, docs_contents, manual_pages.
- Defect 11: two of the five programs (#947150be, #bc20234c) had one cause, a MOVE to a part of the record area cleared all marks. #72069a8f, #76d03cee and #fa325558 are not explained: their lines are still in differences.tsv; perhaps the harness, as run starts the first source and Java the one with `main`. To be looked at with COBALTITE_THREE_WAYS on a machine.
- 2026-12-29 10:02: on the joined calls tree (commit objects in refs/copies/t0942-calls and refs/copies/t0942-mine), conflicts resolved, compiles without warnings on i-072d09db42d0c121b; tests run. The rows FILES-420 to 425 of the calls tree broke `every_row_has_its_program` there: the test now takes only the rows which name `file_cases`.
- 11:10: answers to Review 1. 1: `Rules::cuts_digits` is false for the arithmetic of Micro Focus, VSC2 keeps the size error (NUM-352). 2: `**` of IBM named as not yet (NUM-355): the page does not tell the digits of its internal results. 3: the guide says that Java refuses ARITH(EXTEND), the remedy is tested, NUM-356 has 31 digits. 4: NUM-353 (MF, 534) and NUM-354 (VSC2, 002; no page tells it). 5: web searched in three languages (docs/evidence/README.md#state-before-length); ISO 9.1.12 leaves it to the implementor, so UFI056: refused by default for every dialect but GC, FILES-443, 448 to 455. 6: the three lines were seen to be unneeded in three_ways on their programs; the full run is open. 7: the warning is reset at the start of a run; one JVM is one run.
- 11:10: patches ~/.cobaltite/patches/batch295/t0942.patch and t1076.patch (commit objects refs/copies/t0942-patch2 and t1076-patch2), base refs/copies/t0942-calls. Not committed on the branch: three_ways in full, cobaltite-interp, docs_contents and precheck are not run on this tree.
- 11:22: committed baec77194 (T0942) and 2c10dc610 (T1076) on 564441760. cobaltite-interp, cobaltite-java, docs_contents, manual_pages, unspecified_files, dialect_questions and the guide tests: 93 results, 0 failed. baec77194 by itself: check 0 warnings, guide, java lib and unspecified passed. precheck --no-tests of the tree before the last correction: commit, text, check, clippy ok; rules failed on one label (NUM-349 named the wrong edition), corrected, design_cases not run again. three_ways in full is open.

- 11:33: Review 2 answered on one tree with T0941 and T1076: branch java-values-295 on 06c4c4e13, 8209fb2bb (T0941), b1b4cc1d9 (T0942), 8b440b694 (T1076); patches ~/.cobaltite/patches/batch295/java-295/. **Not compiled and not run since the join.** Rows FILES-456 to 458 (too long), the guide test has TOOLONG and VSC2, the line #438e886c is out, X3.23-1985 (pp. VII-3, VIII-3, IX-3, XVII-90) is in the evidence, calls.md limits "the same reason" with a test. Against batch294 (569d9b11d) T0960 conflicts in 15 files, T0941 in 11 and T0942 in 26, mostly tables and docs.
- 12:02: moved onto 569d9b11d as branch java-values-294: 5de0ca0ae (T0960), 47fb7e196 (T0941), f0b93ad7a (T0942), 6a0678cee (T1076); patches ~/.cobaltite/patches/batch295/java-294/. **Never compiled**; merges with b294-fix-rest and main without conflicts, no test fn lost. Row ids: CALLS-710 to 734, CTL-270 to 275, FILES-790 to 808, NUM-460 to 476. Changed with batch 294: CobolSort joins its performed declaratives with the MERGE and place checks; 59 lines out of differences.tsv whose cause T0960 corrected; class names of `CobolLibrary` reserved; EXIT PROGRAM in missing.rs by the settings of the statement. java-values-295 is replaced; koopa-rs-t1104-vsc2-remainder still stands on it.
- 12:35: on i-0d52693e7ee1cfb95, which went away at about 12:33. java-values-294 (6a0678cee): cargo check of the 8 crates touched, 0 errors, 0 warnings. Own tests: 793 passed, 2 failed (cobaltite-java lib and 8 test files 511 of 513, runtime lib 226, interp intermediate_results 1, rules 55). The 2: the order of a list in files.rs; error_positions expected the text of SORT from before batch 294 (USE is performed for Micro Focus now). Both corrected, not run again. No result yet: arithmetic_cases (NUM-460 to 476), file_cases, java_names, compile.
- 12:35: joined with T0928 in ../koopa-rs-t0928-on-java (branch t0928-on-java on 6a0678cee, staged, not committed; patch ~/.cobaltite/patches/batch295/t0928-on-java.patch, has the two corrections). It compiled without warnings before these two. What is left: `~/.cobaltite/patches/batch295/run-java-294.sh <machine>`, then one green commit.

## The one common run (T0960, T0941, T0942, T1076; branch java-values-294 on 569d9b11d, never compiled; about 25 minutes on 32 cores with a seed)

`R=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh; W=/home/demo/Workspaces/koopa-rs-java-values-294; M=<machine>`, one after the other:

1. `$R $M $W 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)|-->|Finished"'` (0 warnings)
2. `$R $M $W 'cargo test --locked --no-fail-fast -p cobaltite-java -p cobaltite-interp -p cobaltite-runtime 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'`
3. `$R $M $W 'cargo test --locked --no-fail-fast -p cobaltite-rules --test unspecified_files --test design_cases --test manual_pages --test docs_contents --test dialect_questions 2>&1 | grep -E "test result|FAILED|panicked|error"'`
4. `$R $M $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test arithmetic_cases --test file_cases --test java_names --test control_cases --test call_cases --test compile 2>&1 | grep -E "test result|FAILED|panicked|error:|signal|FILES-|NUM-"'`
5. `$R $M $W 'COBALTITE_GOLDEN=full cargo test --locked -p cobaltite-cli --test three_ways -- --nocapture > ~/t/three_ways.log 2>&1; grep -E "test result|FAILED|panicked|does not differ|Skipped|#" ~/t/three_ways.log | head -60'`. It has to be green without the lines #438e886c, #72069a8f and #76d03cee.
6. `$R $M $W 'tools/dev/precheck.sh 569d9b11d'`
7. With cobc 3.2 there: the program TOOLONG of docs/using/other-results.md, `cobc -x -free`. Expected 48, 49, 00: the table says that of GnuCOBOL a too long record changes only for REWRITE. If not, correct row 2 of the table.

## Result
baec77194, now b1b4cc1d9: defects 4, 5, 6, 8 to 12 and 15, and UFI056.

## Notes for others
- REWRITE of a relative file opened I-O with a record shorter than the shortest one: cobc 3.2 gives 00, here 44 in all ways. Not changed.
- DIVIDE with REMAINDER of IBM where the quotient has more than 30 digits: run cuts the quotient and the product, Java does not. Read in the code, not run.
- A PROGRAM-ID which is a class of java.lang, `SHORT`, gives Java which javac refuses: class `Short` hides java.lang.Short in CobolSql.java and CobolDescription.java (3 errors). The names which `calls.rs` keeps free are only String, Math, System, Object.
- 2026-12-29 10:30: #fa325558 is KSUB before KMAIN: `run` starts the first source, Java has a `main` only for the program which nobody calls, so the harness compared two different programs. three_ways now puts the program which nobody calls first (`with_start_first`). #72069a8f and #76d03cee fit the same outputs (GC, MF), but their hashes are not reproduced by hand: to check with COBALTITE_THREE_WAYS on a machine. All three lines are out of differences.tsv.
- Stopped on the machine from about 10:25 on request; goes into batch 295; next run from 11:40. Passed until then: cobaltite-java, -runtime, -interp, file_cases, the_guide_on_other_results; arithmetic_cases but for the message of NUM-346, changed since and not run.
- 2026-12-29 10:26: guide has a tested example for each effect (en, zh, ja), evidence `state-before-length`, patch ~/.cobaltite/patches/batch294/t0942-on-calls.patch is against refs/copies/t0942-calls. Waiting for the machine: cargo check, arithmetic_cases, file_cases, three_ways in full, docs_contents, manual_pages, precheck, then commit.
- The two patches for batch 295 are ~/.cobaltite/patches/batch295/t0942.patch (against refs/copies/t0942-calls) and t1076.patch on it.

### Research, 2026-12-29: 48, 49 or 43 before 44

Result: the reading of the section `state-before-length` stands; one APAR of IBM supports it for 48, indirectly. Ready text, instead of its last line "The web was not searched":

- IBM, APAR PQ29656 (`reference/ibm/support/apar-PQ29656.html`): a `WRITE` of a wrong length to a VSAM KSDS which is open for I-O has to give 44, as VSAM refuses the record (RC 08, feedback 108); 48 was a defect, "due to an incorrect test for OPEN I-O". So 44 is what the access method answers to a `WRITE` that is allowed by the open mode, and 48 belongs to the open mode alone. The APAR does not have both reasons at once.
- The web, in English, Japanese and Chinese, searched with WebSearch/WebFetch, no browser: two reasons at once, order, priority, each of the four codes, for IBM and Micro Focus. Tables of the codes only; nothing on an order, and nothing on 43 or 49 with a wrong length.

## Review 1 (RETURN)

Verdicts: **T0942 RETURN** (1 to 4 to correct, 5 to 7 small). **T1076 RETURN, small** (one false statement in the guide; I found no code defect).
Basis: I read both patches and built nothing. "Ran" means main's older `target/debug/cobaltite`, so the old behaviour. By the task files T1076 is not compiled, and in T0942 the last NUM-346 change, the full three_ways and precheck are not run. Both verdicts also depend on green tests.

**T0942** (/home/demo/Workspaces/koopa-rs-t0942-java-values)
1. **The IBM cutting now also applies to Micro Focus `ARITHMETIC"VSC2"`, without a Micro Focus page or a test.** `carried` in crates/cobaltite-runtime/src/decimal.rs asks only whether the form has 30 digits, not for the dialect.
   - `COMPUTE Q = FUNCTION SUM(L D)`, L `9(18) COMP` filled with HIGH-VALUES, D `9V9(12)`: today run keeps Q = 7, and shows `SE` with ON SIZE ERROR (ran). By reading, Q now gets cut digits and a warning which names the IBM guide.
   - HRCDRHCDIR1A only says "by the rules of VS COBOL II". HRLHLPDF603S005 has Micro Focus stop cutting at 18 digits.
   - crates/cobaltite-java/tests/filled_binaries.rs loses both VSC2 cases (SUM and RANGE refused) with nothing in their place.
   - The guide's first row names VSC2, but `COMPUTE R = A * B / A` of its own example is refused there before the run (ran).
   - Keep the old result for VSC2, or register a point. Either way add a row.
2. **`**` of IBM is left out, without a word.** `Decimal::raised` (crates/cobaltite-runtime/src/exact.rs) still uses `limited` and `TooLarge`. `COMPUTE R = I ** 30` with I = 99 gives `SE`, and without the phrase the run stops (ran; the patch does not change that path). Programming Guide 6.5 pp. 839-840 says "Whenever the number of digits in an intermediate result exceeds 30 … the program continues running". The guide and design/move-arithmetic.md state the rule without this exception. Correct it, or name `**` as not yet, with a row.
3. **The remedy `ARITH(EXTEND)` in docs/using/other-results.md does not work in Java.** The guide's statements with `CBL ARITH(EXTEND)` run right with `run`; `cobaltite java` refuses them: "computing by the rule run.arithmetic = "limited-31"" (ran). Say so in en, zh and ja. No test runs the remedy, and no row has 31 digits, though semantic-rules.md:635 now claims the cut for them.
4. **`REMAINDER` with P in the quotient has no Micro Focus row or test.** Today, for `DIVIDE 1234 BY 7 GIVING T REMAINDER R` with `T PIC 9(3)PP`, run gives 534 for MF and Java 002 (ran), so MF is affected. NUM-342 and the guide example run GC only. Add MF (HRLHLHPDF80E), and VSC2, where run gives 002.
5. The order of 48/49/43 before 44 is only "a reading" for IBM and Micro Focus. docs/evidence/README.md#state-before-length says "The web was not searched". The rules ask for the full search, then a registered point if no source settles it. Decision for the PM.
6. The three lines `undefined_rest_of_area` #72069a8f, #76d03cee and #fa325558 are out of differences.tsv, but the task file says the first two are not confirmed. Put them back unless three_ways passes in full. FILES-444 and 445 rest on the calls tree (`moved_text` in texts.rs), so T0942 must not be merged without it.
7. The new warning is kept "once" per thread (`warn_cut`) and per JVM (`toldCut`), not per run. A second program run in the same process would not tell it. Reset it at the start of a run, or say so.

Checked by reading, without a finding: national STRING, UNSTRING, INSPECT and parts (run refuses mixed operands, ran); order of file states in CobolFile, KeyedFile and the Rust runtime; WRITE FROM with OCCURS DEPENDING ON; INIT-BY-TYPE; SYNCHRONIZED bytes; ENVIRONMENT-VALUE phrases.

**T1076**
1. **The guide says "javac refused the classes" for all these names, which is not true for all.** docs/using/other-results.md, last table row, and zh, ja. I translated 17 one-line programs with the old build:
   - `ERROR`, `PROCESS-HANDLE`, `PROCESS-BUILDER` and `SAFE-VARARGS` compiled and ran as `Error`, `ProcessHandle` and so on.
   - They now become `Error2` and so on, so a start script with `java Error` stops with "Could not find or load main class". Java code which uses the class by its name breaks too.
   - Add this group to the table: who, old name, new name, what to do. The other choice is to keep the names which javac takes.
2. Doubt: `the_runtime_uses_these_of_java_lang` reads only the runtime sources, though the comment of `JAVA_LANG` also claims the names which the translation writes. I found none missing. Extend the test to translated programs, or limit the comment.

Checked by reading, without a finding: contained programs and group classes use the same reserved names; the runtime has no `import …*`; the five imports of `Translator::class` are all in `IMPORTED`.

Proposed lines for cases.md:
- "A rule of IBM put into a shared helper: which directives of Micro Focus (ARITHMETIC"VSC2", "OSVS") reach it, and does a page of Micro Focus say the same?"
- "A name or class which changes: did some programs with the old name work before? The guide names them."

My test programs are in /tmp/claude-1000/s/124976812947/scratchpad/t0942 (p1, p2, q1 to q4, v1, w `.cbl`; `n/` for the names). No repository file was changed.

## Review 2 (PASS)

Verdicts: **T0941 PASS, T0942 PASS, T1076 PASS.** Three guide corrections (A to C) are due in the docs check before the push. One merge point (D) will turn three_ways red.
Basis: I read 5185d8ada, and t0942.patch and t1076.patch, whose changed lines equal those of 4f4934504 and 866eed936. I built nothing. "Ran" means main's older binary, so the old behaviour. three_ways in full is open for all three tasks.

**UFI056: the pages do leave it open, and the point is right.**
- ANSI X3.23-1985 says for sequential, relative and indexed files: "If more than one value applies, the implementor determines …" (sequential: about VII-3, I-O status). ISO FCD 2010, 9.1.12 says the same.
- IBM LR 6.4 p. 302 and ED 2.1 HRLHLPDF613U908, HRLHLHPDFC0E and HRLHLHPDFB05 give one condition for each status and no order. APAR PQ29656 has only one of the two reasons.
- The stop fires only if the length is wrong and the file is not open for the statement, or has no READ before the REWRITE. 44 alone, and 48, 49 or 43 with a valid length, do not change.
- It is tested at the default and at `unguaranteed`, in run, compiled and Java (FILES-443, 448 to 455).
- Note: add X3.23-1985 to docs/evidence/README.md#state-before-length. It is the base standard of both vendors and is not named there.

**To correct before the push (en, zh, ja)**
- A. T0942, docs/using/other-results.md, table rows 2 and 3 and the section "A record which is too short": a record which is too **long** is affected too, and the guide does not say so.
  - Example: `RECORD VARYING FROM 3 TO 5 DEPENDING ON N`, N = 9, `WRITE R` with the file closed. MF and IBM gave 44 (ran); by reading they now stop with UFI056. GnuCOBOL gave 48 already.
  - Write "too short or too long". No UFI056 case has a length above the maximum; add one.
- B. T1076, same file, last table row: `STRING` is a wrong example for "javac refused the classes".
  - `STRING`, `MATH`, `OBJECT` and `ARRAYS` already compiled, as `String2` and so on (ran), and nothing changes for them. I did not see a result for `SYSTEM`; the other 35 names were refused.
  - Take `STRING` out of the row, for example for `INTEGER`.
- C. T0942, same file, `REMAINDER` with P: the row and the section say only the IBM mainframe keeps 002. Micro Focus with `ARITHMETIC"VSC2"` also gives 002 (NUM-354). Name it.

**Merge of T0941 with T0942**
- D. T0941 adds the line `first_program_which_is_called_has_no_main…#438e886c` to three_ways/differences.tsv. T0942's `with_start_first` puts CALLSFIRST first, so by reading that program no longer differs. The harness then fails with "this does not differ any more". Remove the line at the merge; `#0c5c8b98` (AGAINFIRST) stays.
- E. `#72069a8f` and `#76d03cee` are still only presumed to be explained (T0942 log). The full three_ways run has to confirm them.

**Review 1**
- T0941: points 1 to 9 are answered. The order of two errors is tested both ways, for a statement and for a CALL. Doubts 7 to 9 are told in the guide as "not yet", with tests.
- T0942: points 1 to 5 are answered. Point 6 is E. Point 7: run and compiled reset the warning at each start. In Java it stays once per JVM, which matters only if one JVM runs several programs.
- T1076: both points are answered. The names javac took before keep their class, and the test holds the list equal to what the runtime uses. I found no generated code which uses a freed name simply.

**Notes, not holding**
1. T0941, missing.rs `given_checks`: what comes before the missing parameter is evaluated with the values from before the statement.
   - `MOVE 1 TO I E(I) T`, I = 0, T not given: run says "T is used, but …" (ran). By reading, Java says "Index -1 out of bounds".
   - `MOVE 5 TO I E(I) T`, I = 1: run names the subscript 5 (ran), Java names T.
   - Both ways stop at the same statement, but docs/using/calls.md promises "the same reason". This needs a small follow-up task or a limit in that sentence.
2. T0942, NUM-354 (VSC2 remainder) is "accepted without a word", though no page tells it. It is older than this patch. By the house rule it needs a search and a registered point, so a task.

Proposed line for cases.md: "A statement which changes an item and uses it as a subscript later in the same statement (`MOVE 1 TO I E(I)`): a check put before the statement sees the old value."

My test programs are in /tmp/claude-1000/s/124976812947/scratchpad (t0941b/, t0942b/, t1076b/). I changed no repository file.
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
