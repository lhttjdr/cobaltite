---
id: T0646
title: "Pro*COBOL strict mode: IS DISTINCT FROM before 23 is reported as a direct join in UPDATE/DELETE, and not at all in SELECT"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 0.3
actual_min: 9
progress: 80
state: blocked
started: 2026-12-26 06:07
updated: 2026-12-26 06:16
worktree: ../koopa-rs-t0633-graph-sql-edges
branch: t0633-graph-sql-edges
depends: T0633
claims: crates/cobaltite-grammars/src/pro_cobol/forms.rs, crates/cobaltite-parser/tests, docs/using/input/sql.md, docs/evidence/sql.md, apps/cobaltite-cli/tests/oracle.rs (one test at the end), crates/cobaltite-grammars/src/pro_cobol.rs, reference/README.md, reference/SHA256SUMS
---

## Brief

Left by T0633. Find in the SQL Language References from which version the predicate exists, and report it by its own message before that, in every statement; tests naming the page, docs en/zh/ja.

## Time
- 2026-12-26 06:07 → 2026-12-26 06:14 grammar-engineer (7 min)
- 2026-12-26 06:14 → 2026-12-26 06:16 grammar-engineer (2 min)

## Log
- 2026-12-26 06:14 grammar-engineer: no SQL Reference from 8.0.5 to 26ai has IS [NOT] DISTINCT FROM (Table 6-1, page 3 of chapter 6 of 26ai; search in docs/evidence/sql.md, #procobol-is-distinct-from-t0646), so there is no "before version X": it is reported for every version, as SUBSTRING and POSITION are.
- 2026-12-26 06:14 grammar-engineer: written in forms.rs, tests in sql_update.rs and dialects.rs, docs en/zh/ja. Not built or run (box stopped), read through only. Progress 80: tests on EC2 and the commit are left.
- 2026-12-26 06:16 grammar-engineer: added at the request of the PM: test is_distinct_from_is_refused_by_the_database_t0646 (oracle.rs), which expects ORA-00908 as the Error Help of 26ai describes it (page saved in reference/oracle/database-error-help); not run, so the code is expected, not measured. Message reworded; patch refreshed.

## Result
- Message: "No SQL Language Reference of Oracle up to 26 has IS [NOT] DISTINCT FROM (T151, T152: ...)", once per predicate, in all statements and versions. The wording is that of every form without a release, so SUBSTRING, POSITION and AS before a table alias have it too.
- Its FROM no longer counts as a direct join, as the FROM of a query (SELECT without FROM), or as the end of the select list (scalar subquery).
- Tests: is_distinct_from_in_strict_mode (sql_update.rs), three rows in forms_of_sql99_of_pro_cobol (dialects.rs).
- Patch on top of T0633-and-T0635.patch: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/T0646.patch (applies to 43bb80a51 after it). sql_update.rs is new in the first patch, so commit in that order or together.
- If the server takes the predicate, the Oracle test fails and shows it: then pin that answer instead and add it to docs/evidence/sql.md (en/zh/ja); the message of strict mode stays true.
- EC2 commands: in the list of T0633.

## Notes for others
- 2026-12-26 05:51 pm: created from T0633. Also left there: WITH (NOLOCK) is not parsed (unknown: sql-text), INSERTED./DELETED. columns have no edge (sql-name).
- 2026-12-26 06:07 pm: dispatched to the agent of T0633; batch 280.
- 2026-12-26 06:14 pm: written; review dispatched; an Oracle Free test and a message true in both cases asked for.

## Review
- 2026-12-26 06:20 cobaltite-reviewer: **PASS** (by reading, worktree state with the reworded message and the Oracle test; nothing compiled or run).
  - Manuals: no DISTINCT FROM, T151 or T152 in the text of any SQL Reference held, 8.0.5 to 26 (one hit in 12.2 is a page header run into "FROM warehouses"); Table 6-1 of 26 (page 3 of chapter 6) has IS [NOT] NULL, TRUE, FALSE only; the optional features of 26 go from T141 to T172. The saved page of ORA-00908 says what the docs quote.
  - forms.rs: its FROM is out of the direct join, SELECT without FROM and the end of the select list; one message per predicate; a real join beside it is still tested at 21 and 23. Two other readers of FROM do not leave it out, without effect: in_from serves only CONTAINERS( and SHARDS(; joining in not_names only marks the keyword as no name.
  - The new wording is also that of SUBSTRING, POSITION and AS before a table alias; their page notes support it, and no old wording is left in tests or docs. OpenESQL gets no message. Tests name pages; docs en/zh/ja agree.
  - Left to EC2: the build, sql_update, dialects, manual_pages, and the Oracle test, whose ORA-00908 is expected from the Error Help, not measured.
- 2026-12-26 06:20 pm: review PASS; ready for the EC2 round of batch 280.
