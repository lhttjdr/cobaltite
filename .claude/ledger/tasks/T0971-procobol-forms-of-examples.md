---
id: T0971
title: Pro*COBOL - forms which the guide shows and we refuse: PREPARE FROM without colon or quotes, GRANT ON DIRECTORY, DESCRIBE BIND lengths
short: Pro*COBOL 示例写法被拒绝
state: running
priority: high
size: S
estimate_h: 4
owner: docs-writer
worktree: /home/demo/Workspaces/koopa-rs-t0971-oracle-sample-forms
branch: t0971-oracle-sample-forms
depends: [T0954]
claims: [PREPARE, DESCRIBE, GRANT in the SQL crates]
progress: 15
batch: 294
---

## Brief

NEW-PREPARE-BARE (10.2, 9-14), NEW-PREPARE-UNQUOTED (10.2, E-55), NEW-DESCRIBE-REST (10.2, 11-11, Figure 11-5: type and name length 0 for all SQLDNUM elements), NEW-GRANT-DIRECTORY (10.2, ch. 13); SQLWARN after PREPARE of an UPDATE without WHERE (10.2, 9-5, USQ115). NEW-USING-MIXED (9-11, tables and single items mixed in USING): the text allows two readings, so it becomes a registered point, refused by default, one record with unguaranteed. Evidence and rows: /home/demo/.cobaltite/patches/examples/procobol.tsv (T0951), one test for each NEW- row, naming its page.

## Cases (before the code; Pro*COBOL 10.2 unless told)

| No | Input | Expected | Page |
|---|---|---|---|
| 1 | PREPARE S FROM MY-STMT, PIC X and VARCHAR, cursor | as FROM :MY-STMT | 9-14 |
| 2 | the same with COMMON_PARSER=YES | refused | 11.2, 14-33 |
| 3 | the same for Db2 and OpenESQL | refused: a host variable without colon is of Pro*COBOL | - |
| 4 | PREPARE S FROM SELECT ... LIKE 'SMIT%', over two lines | as in quotes | E-55, 8.1.5 |
| 5 | PREPARE S FROM INSERT ... VALUES (:A, :B), EXECUTE USING | :A, :B are placeholders, no host variables | E-55 |
| 6 | PREPARE S FROM DECLARE ... BEGIN ... END; | the block, with its semicolons | E-55, readme 644711 |
| 7 | unquoted, not Pro*COBOL | refused | - |
| 8 | GRANT READ ON DIRECTORY "Mydir" TO scott; REVOKE | sent as written; no table in the data flow; a table named DIRECTORY stays one | ch. 13 |
| 9 | DESCRIBE BIND VARIABLES, SQLDNUM 3, one found | types 0 0 0, name lengths 5 0 0, indicator name lengths 0 0 0 | 11-11, Fig. 11-5 (11-23) |
| 10 | DESCRIBE BIND VARIABLES, more found than SQLDNUM | as before | 11-8 |
| 11 | EXECUTE S USING :TABLE, :ITEM | point USQ134: refused; unguaranteed: one record, the first element | 9-11 |
| 12 | 11 with FOR 2 | unguaranteed: 2 rows are more than 1, error | 9-11, 7-12 |
| 13 | 11 for a block without ARRAYLEN ... EXECUTE | USQ134; unguaranteed: executed once | 9-11, 6-13 |
| 14 | 11 with ARRAYLEN ... EXECUTE | as before, whole tables | 6-13 |
| 15 | EXECUTE IMMEDIATE without quotes | stays DELETE, INSERT, UPDATE | E-32 |

Places: prepareStatement and privileges of SQL.kg; dynamic, hosts and sql_rows of ir/src/sql.rs (sql_rows: `most` 1 as for OPEN); oracle_describe of description/src/sql.rs and oracleDescribe of CobolSql.java.

## Log
- 2026-12-29 The mixed USING is USQ134 (130, 131 OpenESQL, 132 T0912, 133 T1091). Its evidence record is not written yet; a web search in 4 queries (Yahoo! JAPAN, Bing, Google, DuckDuckGo captcha) listed no page that answers it by title; none was opened. PST numbers from PST-362.

## Time
- 2026-12-29 11:17 → (open) docs-writer
- 2026-12-29 11:07 → 11:17 docs-writer (shared with the join of T1039 and T1091)

## Result

## Notes for others
