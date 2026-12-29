---
id: T1067
title: REPLACE and COPY REPLACING - silent wrong results
short: REPLACE/COPY：无提示的错误结果
state: merged
priority: high
size: S
estimate_h: 5
owner: grammar-engineer
worktree: ../koopa-rs-t1067-replace
branch: t1067-replace
depends: [T0895, T0996]
claims: [crates/cobaltite-cobol (replacing)]
progress: 100
batch: 296
updated: 2026-12-29
---

## Brief

From the audit T0895 (tasks/T0895-*.md, defects by severity; its case table in the worktree koopa-rs-t0895-audit-copy-replace). REPLACE runs into the next program, into comment-entries and EXEC SQL; ':' in pseudo-text does not match; ==>== changes >=. REPLACE on EXEC SQL (PCS-004, 005) is drawn from the order of precompiler and compiler: search a page first, else a registered point. Also: an apostrophe in /* it's */ inside EXEC SQL is refused though valid.

## Cases

The RPL, PCS, CPR and SRF-007 rows of design/cases/copy-replace.tsv of the branch, and the programs of docs/using/replace.md.

## Log

- 2026-12-29 10:22 Code, guide (docs/using/replace.md), point USR013 and tests are written; first run 703 passed, 5 failed (2 wrong expectations of the guide test, PCS-009, 2 because Unspecified.java was old), corrected, not tested again, not committed. It holds the diff of T1066 too: commit that first and `git reset --soft` onto it. Src/Unspecified.java has to be generated again. Next: scratchpad t1067/run2.sh, then interp, golden full, three_ways, java micro_focus. Batch 295, no run before 11:40.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

## Result

- One commit on 103031575 (T1066), branch of the worktree koopa-rs-t1067-replace; it holds the corrections of the review of 10:55 and the open points of the review of T0895 (part B).
- Tests: 27 result lines, 439 passed, 0 failed; workspace check without warnings. The version before the review: 57 lines, 705 passed.
- Not run: cobaltite-interp, golden full, three_ways, Java micro_focus, precheck. Needs a machine.
- Affected: docs/using/replace.md (en, zh, ja), with tested examples in guide_replace.rs.
- Known: `GOBACK. END PROGRAM X.` on one line does not end REPLACE.

## Notes for others


The corrected rows count: last review of tasks/T0895-*.md (points 1 to 7, 13 to 17, 21 add or change defects).

## Review 1 (PASS)

Second round, by reading; I built and ran nothing.

**T0912, 610d76537 on 251feb905: RETURN, one point.** It was not visible in round one: the rule is new in this commit.
1. Confirmed: the new rule of USQ132 is contradicted by the task's own probe. I compared the FLOAT 8 lines of the probes with the nearest double by script.
   - design/probes/procobol-sqlca/oci-9.txt:153, `block FLOAT 8 1.9`, gives `67 66 66 66 66 66 fe 3f`. The nearest double is `66 66 66 66 66 66 fe 3f`. So a number of 2 digits is one unit off.
   - We give the nearest one there without a word.
   - False statements: "Each number of the probes in this range is so" (crates/cobaltite-description/src/sql.rs:1051-1053), the refusal message (sql.rs:6676, CobolSql.java:11456), docs/using/input/sqlca.md:152 (zh and ja :154), the USQ132 text in docs/unspecified-behaviour.md (zh, ja) and sql.toml:993, and the comment of the test at `a_number_of_more_than_15_digits_…_usq132_4_5`.
   - Doubt: 1.9 was measured from a block only, not by a fetch. `190 * 0.01` in double gives exactly the measured bytes. If the client works that way (my guess, from one value), 13929 of the 99999 numbers 0.01 to 999.99 are not the nearest, for example 0.35, 0.57, 0.7 and 1.13.
   - To do: measure 1.9, 0.35, 0.57, 0.7, 1.13, 1.1 and 123.45 at Oracle Free, by fetch, CALL and block. Then correct the rule, or tell and register what stays open. Refusing every short decimal by default would stop many valid programs, so that choice should follow the measurement.

The first-round points are corrected: the table of changed results, NULL from a block or CALL, a number below 0 by RETURNING, and the ORA-01426 row.

Notes:
- `null_into` fills blanks by the local charset, but the SQLDA buffer (`oracle_put_row`) still uses ASCII, so they differ with CHARSET"EBCDIC".
- By its log the commit was not compiled with cargo or run: workspace check, rules, interp and Java `sql`, guide_sqlerrd, the Oracle suites and precheck are all open. It cannot be merged before that.
- The worktree now has an uncommitted change in crates/cobaltite-interp/tests/sql/cases.rs, which I did not review.
- I did not compare the zh and ja docs or the Java code with their counterparts line by line.

**T1066, e6b050d55 + 103031575: PASS.** All three points are corrected and have rows and tests: separate symbols (MIF-035, 036), `AS PARAMETER` (ISC-045, 046), and the guide limited to `>>IF` and `>>EVALUATE`.
- Note: MIF-037 (`$IF` in a copybook, `$END` in the source) is `unsettled` and is still accepted without a word. It needs a task.
- Note: the comment of `symbols` says that `--define` counts for IFDEF only, but `with_defines` sets both.

**T1067, c0e4fd871: PASS.** Both points are corrected: USR013 finds replacements which change, make or remove EXEC SQL (PCS-012 to 016, at the default and `unguaranteed`), and the guide and evidence no longer claim more than the page.
- Doubt: `at_dummy_operand` (preprocessing/replacing.rs, the colon of `(1:2)` as its own text-word) is not limited to MF, while the guide and the rows speak of MF only. Read the golden full output for other dialects. For GC, cobc 3.2 can settle it.
- Not run by its Result: interp, golden full, three_ways, Java micro_focus, precheck. The batch test must cover them.
- Open work for the PM: rows RPL-019 to 021 and SRF-043 to 045 are marked `defect`. `GOBACK. END PROGRAM X.` on one line is still a known gap.

Proposed line for cases.md: "A claim 'each measured number is so' is checked by a script over every line of the probe files: query, CALL and block."
