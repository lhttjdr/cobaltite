---
id: T0068
title: "T-SQL: an interpreter for the procedures COBOL calls through OpenESQL"
owner: manual-researcher
state: ready-to-merge
priority: high
size: M
estimate_h: 1
actual_min: 24
progress: 100
started: 2026-12-22 03:28
finished: 2026-12-22 03:44
worktree: ../koopa-rs-t0068-tsql-research
branch: t0068-tsql-research
depends: [T0063]
claims: [docs/{,zh/,ja/}evidence.md #tsql, docs/{,zh/,ja/}input.md T-SQL paragraph]
  - docs/evidence.md
  - docs/input.md
evidence: [VC 12.0 iaq1742951816041 gmc1742952483983 yiw1742952217328 qez1742952484255 vrs1742952484075 txg1742951277566 fne1742952527671; NE 3.0 dbesql.htm 7.12; Learn return-transact-sql try-catch-transact-sql execute-transact-sql select-local-variable-transact-sql create-table-transact-sql raiserror-transact-sql throw-transact-sql processing-stored-procedure-results processing-statements-that-generate-messages sqlgetdiagfield previous-versions-sql-server what-s-new 2017/2019/2022/2025]
commits: [7b25d24df, 6bc372868]
updated: 2026-12-22 04:23
---

## Brief

Only the part of T-SQL that SQL Server procedures called from COBOL through OpenESQL need (variables, IF and WHILE, TRY/CATCH, functions, temporary tables), as far as programs ask for it (input.md).

Design: docs/input.md, "The interpreter of PL/SQL" and the table before it (one shared embedded-SQL frame; each procedural language its own crate after its manual and error codes; not a mode of crates/cobaltite-plsql). The PL/SQL interpreter is the model for structure only.

Step 1 (this task): research only, after T0063 has settled how the database is reached. Find the manual pages (language reference, SQLCODE/SQLSTATE), record the search in docs/evidence.md and the conclusion in docs/input.md (en/zh/ja); propose the units of implementation (owner procobol-engineer, sizes). Never compare with vendor products by running them.

## Time
- 2026-12-22 03:28 → 03:44 manual-researcher (16 min)
- 2026-12-22 04:16 → 04:24 docs-writer (8 min)

## Log

- 2026-12-21 23:29 PM: entered on the user's request of 2026-12-21 (make the architecture consistent with input.md: interpreters per procedural language); drawn in grey in docs/architecture.svg
- 2026-12-22 03:28 manual-researcher: started research phase; worktree ../koopa-rs-t0068-tsql-research (branch t0068-tsql-research from main 0cd0f0586)
- 2026-12-22 03:39 manual-researcher: MF pages read: CALL iaq1742951816041, EXECSP gmc1742952483983, yiw1742952217328, GET NEXT RESULT SET qez1742952484255, DECLARE CURSOR vrs1742952484075, txg1742951277566 (tested SQL Server 2017/2019/2022/2025), NE 3.0 dbesql.htm 7.12; 19 Microsoft Learn pages fetched into reference/microsoft/sql-server-tsql/ (sources.tsv; gitignored). progress 50 (research done; docs to write)
- 2026-12-22 03:43 manual-researcher: commit 7b25d24df: docs/{,zh/,ja/}evidence.md#tsql (conclusion, version table, design fit, tests, refusals, searched without result) and "### The interpreter of T-SQL" before "### OpenESQL" in docs/{,zh/,ja/}input.md (T0144's ODBC section untouched). Docs only; manual_pages unaffected (it scans compatibility*.md only). progress 100 (all steps of the brief)
- 2026-12-22 03:56 reviewer: 7b25d24df APPROVE WITH FIXES. All quotes match reference/microsoft/sql-server-tsql and VC 12.0 pages (iaq/gmc/yiw/qez/vrs/txg, fne in vcedmessages-12.0-en); design fits design.md (SQL to DB or answers, no engine); en/zh/ja line for line, anchors resolve. Fix: evidence.md:1820 (zh 1801, ja 1802) 2022 row lists TRIM (also in 2017 row :1818), LTRIM, RTRIM, STRING_SPLIT as added; the planned test 'a 2022 function under sqlserver:2019 is refused' would refuse TRIM/LTRIM/STRING_SPLIT; mark them as new arguments. :1803/:1833 and input.md:2085: RETURN NULL 'warning message' has no stated SQLSTATE/SQLCODE; name it or add it to the refusals. Doubt: PRINT/RAISERROR SQLSTATE and output-params-last come from Native Client pages (2017/2019 monikers) yet input.md states them for 2022/2025 too; mark as inference. GET NEXT RESULT SET 0 is implied, not stated (qez).

- 2026-12-22 04:23 docs-writer: review fixes committed 6bc372868 (en/zh/ja evidence.md#tsql, input.md T-SQL section): 2022 row lists enable_ordinal/characters/LEADING-TRAILING-BOTH as new arguments (verified on Learn string-split/ltrim/rtrim/trim-transact-sql, fetched 2026-12-22 to scratchpad, not saved); RETURN NULL moved to refusals (test line and interpreter rules changed); Native Client rules (output params last, PRINT 01000, RAISERROR 42000, diag fields) marked inference for 2022/2025 (pages carry monikers 2017 and ver15 only); GET NEXT RESULT SET 0 marked implied (qez states only 100/02000); input.md says not planned now (user shelved). Docs only, no cargo. progress 100

## Result

Commit 7b25d24df (branch t0068-tsql-research): docs only, en/zh/ja. No tests run (none due; no code, nothing cited in compatibility*.md).

Conclusions:
- OpenESQL reaches T-SQL only by CALL (format 1) / EXECSP of a procedure, alone or as a cursor's query; it gets back return status (:R = CALL), output params, result sets (GET NEXT RESULT SET), messages. CALL format 2 (INTO) is Pro*COBOL only.
- Versions: SQL Server 2017, 2019, 2022, 2025 = Learn monikers sql-server-2017/ver15/ver16/ver17 = VC 12.0 tested list (txg1742951277566). 2014 and before only offline; 2016 has no moniker. Version table from the What's new pages in evidence.md#tsql.
- Design: crate cobaltite-tsql; `[database] tsql = "database" | "interpreter" | "mock"` (proposed name, the key T0063 left open); interpreter needs kind "sqlserver:V"; bodies from CREATE PROCEDURE run by the program and from files named by a new `[database] procedures`; SQL of bodies to DB (connect) or answers; no SQL engine.
- Rules pinned by pages: RETURN NULL -> 0 + warning; output params only after last result set; PRINT / RAISERROR <=10 -> 01000 (SQLCODE 1), RAISERROR >=11 -> 42000 (SQLCODE -10000); THROW severity 16; TRY...CATCH severity >10; SELECT @v last row / keeps value on no rows; #temp dropped at procedure end; 32 nesting levels.
- Refused: cursor output params; output host vars of a cursor CALL; SQLSTATE of THROW and of interpreter-raised errors (SQLCODE -10000 is known); SQLERRMC after interpreter-raised error without DB; RAISERROR 20-25; text comparison without DB except binary collation; table variables, T-SQL cursors, dynamic SQL without DB, SQL CLR (later units).

Proposed split (owner procobol-engineer):
1. Core interpreter, mock path (L, ~6 h): crate cobaltite-tsql (CREATE PROCEDURE, DECLARE/SET/SELECT @v, IF/WHILE/BEGIN-END/BREAK/CONTINUE/RETURN, nested EXEC, TRY/CATCH, RAISERROR/THROW/PRINT, ERROR_*), core types; description keys tsql + procedures and version refusal; OpenESQL CALL/EXECSP/cursor-CALL wired to it with answers. Tests 1-9 and 11 of evidence.md#tsql.
2. Database path (M, ~3 h, after T0144 and a SQL Server on EC2): body SQL through T0144's ODBC path, #temp lifecycle, result sets to the cursor CALL, driver diagnostics -> ERROR_*, @@ROWCOUNT/@@ERROR/@@TRANCOUNT; cross-check test 12 (database vs interpreter).
3. Built-in functions by version (M, ~3 h; starts with an S research of CAST/CONVERT conversion table, data type precedence, compatibility levels): version gates, test 10.
4. Table variables, T-SQL cursors, dynamic SQL (M each, only if programs ask).
5. Java second implementation + cross-check (M, later; listed as not yet until then).

Review round (2026-12-22): 6bc372868 applies the reviewer's fixes. No tests: the interpreter is shelved, so the tests listed in evidence.md#tsql stay unwritten until it is taken up.

## Notes for others
- PM: pages fetched (gitignored) need a README row and SHA256SUMS lines, outside my claims: new folder reference/microsoft/sql-server-tsql/ (19 Microsoft Learn pages, sources.tsv with URLs, fetched 2026-12-22).
- T0144 / PM: input.md "#### A database through ODBC" still says "The name of this key is still to be chosen with the T-SQL interpreter"; T0068 proposes `tsql` (input.md "### The interpreter of T-SQL"). Update that line in T0144's section when the PM confirms the name.
- PM/user: units 2 and the cross-check need a real SQL Server (Microsoft's Linux container, Developer edition, ACCEPT_EULA) on EC2; its licence acceptance is a user decision, as the IBM MQ one was.
- 2026-12-22 PM: key name `tsql` confirmed (parallel to `plsql`); split into tasks after review (core interpreter L ~6h, database path M needs SQL Server licence decision, built-ins M, later items only if programs need them, Java later). Medium priority (interpreter work, like PL/SQL).
- 2026-12-22 PM: user questioned the need for SQL Server; T-SQL interpreter follow-ups are NOT created; research stays as docs (after review). No SQL Server licence/container. Reopen only if the user asks.
- 2026-12-22 PM: review approve with fixes (next round, docs-writer): evidence.md:1820 TRIM/LTRIM/RTRIM/STRING_SPLIT in 2022 are new arguments, not new functions; RETURN NULL warning has no SQLSTATE/SQLCODE page -> refusal list; Native Client-sourced rules (PRINT, RAISERROR, output params last) marked as inference for 2022/2025; GET NEXT RESULT SET 0 is implied, say so. Follow-up implementation shelved (user).
- 2026-12-22 PM: new round dispatched (EC2 restart approved by the user).
- 2026-12-22 docs-writer: PM, the four Learn function pages (string-split, ltrim, rtrim, trim -transact-sql, view=sql-server-ver16) are cited in evidence.md#tsql but not saved to reference/microsoft/sql-server-tsql/; fetch and register them with the other 19 if wanted.
- 2026-12-22 PM: fix round checked against the review list; ready-to-merge.
