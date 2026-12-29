---
id: T0893
title: Audit of finished work - Tables, OCCURS DEPENDING ON, SEARCH, SORT and MERGE
short: 补查：表和排序
state: merged
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0893-audit-tables-sort
branch: t0893-audit-tables-sort
depends: []
claims: [design/cases/tables-sort.tsv]
commits: [e564d4ad9, 4a93463f3]
size: M
estimate_h: 2
actual_min: 90
progress: 100
updated: 2026-12-29 12:48
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: subscripts and indexes, ODO in groups and records, SEARCH and SEARCH ALL, SORT and MERGE of files and tables, with collating sequences and procedures.

## Time

- 2026-12-29 04:38 → 04:41 runtime-engineer (pages read)
- 2026-12-29 04:50 → 05:48 runtime-engineer (cases; T0877 beside it)
- 2026-12-29 05:41 → 06:11 runtime-engineer (Review 1; T0877 beside it)

## Cases

## Log

- Cases in work: ~/.cobaltite/logs/t0893/g (g1 subscripts/ODO, g2 SEARCH/table SORT, g3 file SORT/MERGE), `run` of main's build only.
- **Silent wrong result** (told early): INITIALIZE of a group with ODO whose count is outside it sets only the occurrences of the count; HRLHLHPDF90B from version 7.0 on (VC/ED 7.0 to 11.0 ja) sets the maximum number, up to 6.0 the rule of a receiving item. n=2 of 9: `003456789`, expected `000000000`. ODOSLIDE with INITIALIZE of such a group runs; the page (from 7.0) forbids it.
- Refused though valid: NOODOSLIDE (the default) with an item after the table (HRCDRHCDIR4N); subscript `e(i * j)`; SORT of an inner table; COMP-2 as a table SORT key; an SD with RECORD VARYING ... DEPENDING (the message points at SELECT); ALPHABET EBCDIC in a table SORT.
- Stops though valid: `b(1 4)` in 2 x 3 (HRCDRHCDIR1H: only the composite subscript is checked); NOBOUND still checks; a missing USING file does not perform its USE procedure (HRLHLHPDFC04).
- 2026-12-29 12:48 PM: closed, in main with 6ab851ce1. Left: T1069 (OCCURS UNBOUNDED), T0994 and T1116 (Java).

## Result

e564d4ad9 (on bbe682b59, the tip of batch292): 223 rows in design/cases/tables-sort.tsv, page design/tables-sort.md, programs in apps/cobaltite-cli/tests/table_cases.txt with the test table_cases (run, compiled, Java, check, graph). 179 ok, 20 refused as they should be, 24 defects. All 267 open forms of the area have a row. Compiled programs do what `run` does in every case. No code of the product was changed.

Defects (all VC 11.0 ja; the way is run, compiled and Java unless named):

**Silent wrong result**
1. TABLE-073, TABLE-088, **Java only**: GO TO the first paragraph out of a SEARCH or SEARCH ALL (WHEN) in the text before that paragraph ends the program without a word; `return;` leaves run() before the paragraph. `run`: goes there. With a paragraph name before the SEARCH, from AT END, from IF or PERFORM, or to a later paragraph it is right.
2. TABLE-043, HRLHLHPDF90B: INITIALIZE of a group whose count of DEPENDING ON is outside it sets only the occurrences of the count. From version 7.0 on the page says the maximum number; 2.1 to 6.0 have the rule of a receiving item, so it depends on the version. n=2 of 9: `003456789`, expected `000000000`.
3. TABLE-054, HRLHLHPDF90B (from 7.0): INITIALIZE of a group with OCCURS DEPENDING ON under ODOSLIDE runs; the page forbids it.

**Valid code refused or stopped**
4. TABLE-047, HRCDRHCDIR4N: NOODOSLIDE is the default, and a group with an item behind its table cannot be used as a whole. Single items of it work.
5. TABLE-013, 014, HRLHLHCLANU045F002: a subscript `e(i * j)`, `e(i / 2)`. TABLE-186: `e(i of g - j of g)`.
6. TABLE-125, HRLHLHPDFC04: a missing file after USING stops the run; its USE procedure has to be performed.
7. TABLE-146, 148, 179, 194: an SD with RECORD VARYING ... DEPENDING ON. The message is about the SELECT (`not supported: select s assign to ...`), so it is misleading too.
8. TABLE-009, HRCDRHCDIR1H: `b(1 4)` in a table of 2 x 3 stops; only the composite subscript is checked. TABLE-055: NOBOUND still checks.
9. TABLE-099: SORT of an inner table. TABLE-101: COMP-2 as a key ("KEY can be floating point"; internal by its value, external as characters). TABLE-104: ALPHABET EBCDIC as the sequence.
10. TABLE-190, 191: OCCURS UNBOUNDED in the LINKAGE SECTION. TABLE-223: COUNT IN a qualified item.
11. TABLE-199, HRLHLHPDF40S: VALUE OF FILE-ID with a qualified item. TABLE-196, 197: the same for LABEL and DATA RECORD; their pages do not speak of qualification, so these two rest on the general rule and are the weakest.

**Message**
12. OCCURS ANY and OCCURS 2 3 (arrays of .NET, TABLE-217 to 221) are refused with `the length of X is not known`, which does not name the cause.

Not yet in Java, told by it (27 cases): SORT of a table, SORT-RETURN, MOVE to several items where a subscript changes, ODOSLIDE, STRING into a group of variable length. `check` says nothing of 18 programs which the others refuse.

Precheck of e564d4ad9 against bbe682b59: ok, six steps, 721 s; 40 and 1 passed, 0 failed. The test table_cases takes about 5 min on a busy machine.

## Review 1 (RETURN)

T0877 review (answers to review 1) and T0893 review (audit)

**T0877 review**
Done: All three review points are answered. In Java, a statement on an EXTERNAL file now takes the policy of its own program. The guide says who is affected. The missing two-file tests are written.
Commits: 65fad9da7, 57189d60d, 880b205da in t0877-policy-of-file (base 3aca5b0c6)
Tests: on 880b205da, cobaltite-java 938 passed, 0 failed; 9 cobaltite-cli test files 315 passed, 0 failed. Workspace, golden and NIST not run.
Precheck of 880b205da against 3aca5b0c6: ok (411 s); commit, text, check, clippy, rules, tests ok; 40, 136, 2, 4, 6, 2, 0, 211, 35 passed, 0 failed.
Docs: docs/using/input/README.md (en, zh, ja), design/policy-at-run-time.md; case rows PRT-002, PRT-008, PRT-009, PRT-013 to PRT-016 and UNS-017. unspecified-behaviour.md:151 is unchanged, as it now holds for Java too.
Affected: runs of several programs whose files have different levels in `cobaltite.toml`.
- Which points: those of calls (UCA001, UCA002, UCA018, UCA040) and those of EXTERNAL files.
- Old: the level of the first program's file counted. New: the level of the statement's file counts, so a run can stop with exit code 3, or go on with a warning.
- What to do: add an `[[override]]` for the file the message names. Guide section "A point accepted for some files only"; its example is tested.
Time: 56 min by the clock since the return, T0893 beside it; progress 100%
Open: a pipe left open at the end of a run (T0952).
Needs: review
Details: /home/demo/Workspaces/koopa-rs/.claude/ledger/tasks/T0877-policy-of-the-statement-file.md

**T0893 review**
Done: 223 cases, each run with `run`, compiled, Java, check and analyze: 179 ok, 20 refused as they should be, 24 defects. All 267 open forms of the area have a row. Compiled programs match `run` in every case.

Silent wrong results:
1. **Java only (TABLE-073, TABLE-088):** a SEARCH or SEARCH ALL stands before the first paragraph, and its WHEN does GO TO that paragraph. The Java program then ends without a word; `run` is right.
2. **INITIALIZE of a group with OCCURS DEPENDING ON, count outside the group (TABLE-043):** only the occurrences up to the count are set. HRLHLHPDF90B says the maximum number from version 7.0 on; 2.1 to 6.0 have the older rule.
3. **The same INITIALIZE under ODOSLIDE (TABLE-054):** it runs, although the page forbids it from 7.0 on.

Valid code refused or stopped, the ones most likely to block use:
- a group with an item behind its variable-length table, under the default NOODOSLIDE (TABLE-047)
- subscripts such as `e(i * j)` (TABLE-013, TABLE-014)
- an SD with RECORD VARYING ... DEPENDING ON, with a message that wrongly points at the SELECT (TABLE-146, 148, 179, 194)
- a missing USING file, which stops the run without performing its USE procedure (TABLE-125)

The other defects are in the task file. TABLE-196 and TABLE-197 are the weakest: their pages do not mention qualified names.
Commits: e564d4ad9 in t0893-audit-tables-sort, on bbe682b59 (tip of batch292)
Tests: table_cases 1 passed, 0 failed (all 223 cases, about 5 min on the busy machine).
Precheck of e564d4ad9 against bbe682b59: ok (721 s); all six steps ok; 40 and 1 passed, 0 failed.
Docs: design/tables-sort.md, design/cases/tables-sort.tsv
Affected: none, no product code changed.
Time: 61 min by the clock, T0877 beside it; progress 100%
Open: 27 cases are not yet supported in Java, which says so (mostly SORT of a table and SORT-RETURN). `check` does not report 18 programs that the others refuse.
Needs: review, and tasks for the defects, the three silent ones first.
Details: /home/demo/Workspaces/koopa-rs/.claude/ledger/tasks/T0893-audit-tables-sort.md

My folders are removed from both machines.

## Answer to review 1

- Point 0: decided in design/tables-sort.md ("Decisions"), the search in docs/evidence/micro-focus.md (`mf-noodoslide-initialize`). The sentence on NOODOSLIDE is the exception to the syntax rule on items behind the table, so TABLE-035, 036, 038 to 041, 050 to 052 stay.
- Points 1 to 10: rows corrected; TABLE-224 to 246 are new. At 4a93463f3 table_cases is not run as a test: the cases were tried with the older program of the main checkout only (run; for the new ones also check and Java).
- Point 3 for 6.0: a general rule of the same page says how many occurrences are set, against the syntax rule, and the notes on 7.0 say that such programs were compiled. So TABLE-225 and 227 are `unsettled`, and not refused.
- New defects: TABLE-229 (BOUNDOPT), 233 (MERGE with one file twice), 235 to 237 (USE of GIVING and of MERGE), 240 (SORT-RETURN in USE), 241 to 243 (SORT in declaratives and in procedures of SORT runs).
- Outside the area: VALUE OF FILE-ID of an ordinary file with a literal in ASSIGN is ignored without a word, and the file of ASSIGN is written; HRLHLHPDF40S says that FILE-ID counts.
- table_cases ran on the machine: 245 of 249 cases held with the changes of T0979. The other four were TABLE-054, 226 and 248 (`check` does not tell them) and TABLE-246, where the test looked for a warning in the output of the program and not of the translation. All are corrected in a632f396f, the commit of T0979, so the two are merged together. Precheck of a632f396f against bbe682b59: ok (708 s), all six steps; 40, 6, 21, 4, 6, 176 passed, 0 failed.

## Review 1 (RETURN)

Reviewed together with T0979: points 8 to 12 of the last review in tasks/T0979-*.md (26 rows that stop without `told`, count below the minimum, rows that cannot fail). Point 9 is T1014.

Answered with T0979 ("Answer to review 1" there, points 8 and 10 to 12). 267 rows, 36 of them defects. Affected: only through T0979.

## Review 3 (RETURN)

By reading, with T1014: point 4: four rows expect contents above a lowered count. Text: last review in tasks/T1014-*.md.

## Answer to review 3

TABLE-255 and 262 set the bytes after lowering the count, 256 and 258 do not show the third number. In the patch of T1014 (its task file, "Answer to review 1"). Not tested.

## Review 4 (2026-12-29, pass by reading)

Point 4 done. Text: last review of T1014.
