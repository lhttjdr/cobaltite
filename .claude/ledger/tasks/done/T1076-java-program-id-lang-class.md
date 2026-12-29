---
id: T1076
title: Java: PROGRAM-ID SHORT, STRING and the like give Java that javac refuses
short: Java：程序名与 java.lang 类同名
state: merged
priority: high
size: S
estimate_h: 1
owner: java-engineer
worktree: ../koopa-rs-t0928-on-java
branch: t0928-on-java
depends: [T0942]
claims: [crates/cobaltite-java]
progress: 100
batch: 295
---

## Brief

A program whose class name is one of java.lang (Short, String, Integer, Object, System ...) hides it in the translation; javac refuses. Name the class otherwise or write the java.lang names in full; decide by what CALL and the class library need. Tests for each name used by the generated code; the guide if the class name changes.

## Log
- 13:11: committed as dfcfa0ae2 in ../koopa-rs-t0928-on-java (branch t0928-on-java; parents 6a0678cee and main ee25a9b97), with T0960, T0941, T0942, T1076 and T0928. Named tests green on i-001a82d76178da5dc; logs ~/.cobaltite/scratch-moved/java294/joined1.log to joined4.log. Not run: golden full (Cobol.kg changed), three_ways (its three lists merged with main by lines).
- 12:35: see T0942; its own test java_names has no result yet, the machine went away.
- 12:02: on 569d9b11d as 6a0678cee (branch java-values-294), not compiled; `CobolLibrary` of batch 294 is on the lists and in the test.
- 11:45: in the joined tree as 8b440b694; not compiled there. Commands: T0942, "The one common run".
- 2026-12-29 10:32: decided: the class gets a number, `Short2`, as `String2` had it already; CALL, CANCEL and the messages go by the COBOL name. The names which need it are those of java.lang which the runtime uses by simple names (43) and the 5 which the translation imports (`names.rs`, `JAVA_LANG`, `IMPORTED`); also for the classes of groups. `Process` is written in full in CobolFile.java, so a program PROCESS keeps its class. An item JAVA hid the packages (`java.util.stream` of a subscript ALL): its field is `java2`. Before: 3694 errors of javac for the 50 programs of the test.
- Written, not compiled, not committed (no machine). Tests: `apps/cobaltite-cli/tests/java_names.rs` (2), `names::tests::the_runtime_uses_these_of_java_lang`. Patch ~/.cobaltite/patches/batch295/t1076.patch on t0942.patch there (commit objects refs/copies/t0942-patch and refs/copies/t1076-patch).
- 11:10: answer to Review 1: names which javac took before keep their class (Error, InterruptedException, ProcessBuilder, ProcessHandle, Runnable, SafeVarargs, StackOverflowError, UnsupportedOperationException): the runtime has them in full, 35 names of java.lang are left. Test java_names 2/2 passed. Patch t1076.patch on t0942.patch.
- 11:22: committed 2c10dc610 on baec77194; tests in T0942.

## Time
- 2026-12-29 10:50 → 11:10 runtime-engineer (with T0942)
- 2026-12-29 10:27 → 10:32 java-engineer

## Result
2c10dc610

## Notes for others

## Review 1 (PASS)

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
