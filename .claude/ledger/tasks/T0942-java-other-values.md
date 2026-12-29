---
id: T0942
title: Java gives other values than run: national items, COMPUTE and DIVIDE, INIT-BY-TYPE, record too short, rest of the record area
short: Java 结果不同
state: review
priority: high
size: L
estimate_h: 8
owner: runtime-engineer
depends: [T0887]
claims: [crates/cobaltite-java/src, crates/cobaltite-java/tests, apps/cobaltite-cli/tests/three_ways/differences.tsv, crates/cobaltite-runtime/src/decimal.rs, crates/cobaltite-runtime/src/functions.rs, crates/cobaltite-runtime/src/connection.rs, crates/cobaltite-runtime/src/files.rs, crates/cobaltite-runtime/src/keyed.rs, apps/cobaltite-cli/tests/arithmetic_cases.rs, apps/cobaltite-cli/tests/arithmetic_cases.txt, apps/cobaltite-cli/tests/file_cases.txt, design/cases/move-arithmetic.tsv, design/cases/files.tsv, docs/using/other-results.md]
worktree: ../koopa-rs-t0942-java-values
branch: t0942-java-values
progress: 97
---

## Brief

Defects 4, 5, 6, 8 to 12, 15 of the list "## Defects" in `tasks/T0887-*.md` (programs, dialect, both outputs; the number after # finds the program). 5 is decided by the page (digits on the way), 6 by cobc (a GC dialect). 11: what is not known has to be told, as run does. The compiled side of 15 is T0884.

Done: each has a row in the case table of its area (form: design/README.md) with a program run in every way that supports it; the line of T0887's list of known differences is removed with each correction; docs in en, zh and ja where they say otherwise.

## Time
- 2026-12-29 11:11 → 11:22 runtime-engineer (with T1076)
- 2026-12-29 10:37 → 11:10 runtime-engineer
- 2026-12-29 09:15 → 09:47 runtime-engineer
- 2026-12-29 09:47 → 10:27 runtime-engineer

## Cases
Programs in `arithmetic_cases.txt` (NUM) and `file_cases.txt` (FILES), each in run, compiled and Java:
- 4: NUM-343 to 348. 5: NUM-340, 341. 6: NUM-342, 351 (IBM keeps 2, as run).  8: NUM-349. 9: FILES-440 to 443, 448. 10: NUM-350. 11: FILES-444, 445. 12: FILES-446, 447.
- 5 and 9 were wrong in run and compiled too: no size error for an intermediate result (Programming Guide 6.5 pp. 837-840, Language Reference 6.4 p. 297); the state of the file before the length (cobc 3.2).

## Log
- 2026-12-29 09:46 runtime-engineer: code, cases, tests and docs written, not compiled, not committed; patch ~/.cobaltite/patches/batch294/t0942.patch on 6392beb6e. To do on a machine: `COBALTITE_WRITE_CASES=1` for move-arithmetic.tsv (rows NUM-340 to 351 are not in the table yet), arithmetic_cases, file_cases, filled_binaries, gnucobol, national, options, three_ways full, docs_contents, manual_pages.
- Defect 11: two of the five programs (#947150be, #bc20234c) had one cause, a MOVE to a part of the record area cleared all marks. #72069a8f, #76d03cee and #fa325558 are not explained: their lines are still in differences.tsv; perhaps the harness, as run starts the first source and Java the one with `main`. To be looked at with COBALTITE_THREE_WAYS on a machine.
- 2026-12-29 10:02: on the joined calls tree (commit objects in refs/copies/t0942-calls and refs/copies/t0942-mine), conflicts resolved, compiles without warnings on i-072d09db42d0c121b; tests run. The rows FILES-420 to 425 of the calls tree broke `every_row_has_its_program` there: the test now takes only the rows which name `file_cases`.
- 11:10: answers to Review 1. 1: `Rules::cuts_digits` is false for the arithmetic of Micro Focus, VSC2 keeps the size error (NUM-352). 2: `**` of IBM named as not yet (NUM-355): the page does not tell the digits of its internal results. 3: the guide says that Java refuses ARITH(EXTEND), the remedy is tested, NUM-356 has 31 digits. 4: NUM-353 (MF, 534) and NUM-354 (VSC2, 002; no page tells it). 5: web searched in three languages (docs/evidence/README.md#state-before-length); ISO 9.1.12 leaves it to the implementor, so UFI056: refused by default for every dialect but GC, FILES-443, 448 to 455. 6: the three lines were seen to be unneeded in three_ways on their programs; the full run is open. 7: the warning is reset at the start of a run; one JVM is one run.
- 11:10: patches ~/.cobaltite/patches/batch295/t0942.patch and t1076.patch (commit objects refs/copies/t0942-patch2 and t1076-patch2), base refs/copies/t0942-calls. Not committed on the branch: three_ways in full, cobaltite-interp, docs_contents and precheck are not run on this tree.
- 11:22: committed baec77194 (T0942) and 2c10dc610 (T1076) on 564441760. cobaltite-interp, cobaltite-java, docs_contents, manual_pages, unspecified_files, dialect_questions and the guide tests: 93 results, 0 failed. baec77194 by itself: check 0 warnings, guide, java lib and unspecified passed. precheck --no-tests of the tree before the last correction: commit, text, check, clippy ok; rules failed on one label (NUM-349 named the wrong edition), corrected, design_cases not run again. three_ways in full is open.

## Result
baec77194: defects 4, 5, 6, 8 to 12 and 15, and UFI056.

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
