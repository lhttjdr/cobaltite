---
id: T0893
title: Audit of finished work - Tables, OCCURS DEPENDING ON, SEARCH, SORT and MERGE
short: 补查：表和排序
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0893-audit-tables-sort
branch: t0893-audit-tables-sort
depends: []
claims: [design/cases/tables-sort.tsv]
size: M
estimate_h: 2
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: subscripts and indexes, ODO in groups and records, SEARCH and SEARCH ALL, SORT and MERGE of files and tables, with collating sequences and procedures.

## Time

- 2026-12-29 04:38 → 04:41 runtime-engineer (pages read)
- 2026-12-29 04:50 → runtime-engineer (cases, while T0877 is tested)

## Cases

## Log

- Cases in work: ~/.cobaltite/logs/t0893/g (g1 subscripts/ODO, g2 SEARCH/table SORT, g3 file SORT/MERGE), `run` of main's build only.
- **Silent wrong result** (told early): INITIALIZE of a group with ODO whose count is outside it sets only the occurrences of the count; HRLHLHPDF90B from version 7.0 on (VC/ED 7.0 to 11.0 ja) sets the maximum number, up to 6.0 the rule of a receiving item. n=2 of 9: `003456789`, expected `000000000`. ODOSLIDE with INITIALIZE of such a group runs; the page (from 7.0) forbids it.
- Refused though valid: NOODOSLIDE (the default) with an item after the table (HRCDRHCDIR4N); subscript `e(i * j)`; SORT of an inner table; COMP-2 as a table SORT key; an SD with RECORD VARYING ... DEPENDING (the message points at SELECT); ALPHABET EBCDIC in a table SORT.
- Stops though valid: `b(1 4)` in 2 x 3 (HRCDRHCDIR1H: only the composite subscript is checked); NOBOUND still checks; a missing USING file does not perform its USE procedure (HRLHLHPDFC04).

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
