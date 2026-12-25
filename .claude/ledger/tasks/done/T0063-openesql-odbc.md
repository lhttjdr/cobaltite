---
id: T0063
title: "OpenESQL: run EXEC SQL against databases through ODBC"
owner: manual-researcher
state: merged
priority: high
size: M
estimate_h: 1
actual_min: 37
progress: 100
started: 2026-12-21 23:51
finished: 2026-12-22 00:11
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0063-openesql-odbc
branch: t0063-openesql-odbc
depends: []
claims:
  - docs/evidence.md
  - docs/input.md
evidence:
  - VC 12.0 bcj1764777205979 (CONNECT), qqt1742952490982 (TARGETDB), uie1742952528511 (type map), txg1742951277566 (ODBC 3.0 drivers), ivi1742952477591, nbj1742952474252, rzl1742952189757
  - VC/ED messages 12.0 fne1742952527671 (SQLSTATE), hqm1742952528237 (SQLCODE)
  - VC 11.0 ja HRDBRHESQL07/13/15/16/17, HRDBRHSQLO0G/0H/12/04/07, GUID-CFEF4211, GUID-59EAB9A1, GUID-DC52546D
  - ED 12.0 tko1742951800123, ogr1742952786371 (DIALECT, HCOSS/HCOPG)
commits: [e361b92ee, 4d72642b9]
updated: 2026-12-22 01:43
---

## Brief

OpenESQL (sql = "openesql") runs only with the answers of the description. Micro Focus OpenESQL reaches SQL Server, PostgreSQL, Db2 and others through ODBC (and ADO.NET/JDBC in managed code). Plan: a database path through ODBC with the OpenESQL rules (CONNECT forms, type mapping, SQLCA/SQLSTATE) from the Visual COBOL / Enterprise Developer OpenESQL pages. Micro Focus first.

Design (docs/input.md, "The interpreter of PL/SQL" and the table before it, around line 1488–1536): the embedded-SQL frame is shared; each database's procedural language gets its own interpreter crate. As with Oracle's `[database] plsql = "database" | "interpreter" | "mock"`, decide how this database's procedural SQL is run (the database, Cobaltite's interpreter, or the answers), and which real database checks it (input.md: Db2/SQL Server followed by manuals; PostgreSQL/MySQL can run as open databases).

Also answer (user, 2026-12-21): with OpenESQL the database is not implied by the precompiler (unlike Pro*COBOL, Db2, HiRDB). Find how OpenESQL decides the target database: SQL compiler directive options (e.g. DBMAN, a TARGETDB-like option, if the manual has one), the ODBC DSN or the CONNECT string at run time. Then say how `[database] kind` maps to it, and what the kind decides (SQL dialect, error-code mapping, whether the T-SQL interpreter T0068 applies).

Step 1 (this task): research only. Find what the manuals say and record the page IDs; write the search record to docs/evidence.md and the conclusion to docs/input.md (en/zh/ja). Then propose to the PM how to split the implementation (owner, sizes, what is refused). Done: the conclusion is in the docs and the cited pages pass `cargo test -p cobaltite-rules --test manual_pages` (or are listed for the implementing task). Never compare with vendor compilers.

### PM additions (2026-12-21 23:50)

Claims are shared with the other research tasks running now (T0063, T0066, T0069, T0070): in each claimed doc write only a section or table row of your own, in en/zh/ja, and do not reflow others; the merge keeps all. A separate session will add a link line for a new docs/precompilers.md to input.md and compatibility.md: leave such a line alone. Estimate re-sized by the PM to the new research bounds (estimates.md). No EC2. Commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; if a doc cites page IDs in compatibility.md, say so under Notes for others (manual_pages runs at merge). Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-21 23:51 → 2026-12-22 00:11 manual-researcher (20 min)
- 2026-12-22 00:12 → 2026-12-22 00:20 reviewer (8 min)
- 2026-12-22 00:47 → 2026-12-22 00:50 manual-researcher (3 min)
- 2026-12-22 00:51 → 2026-12-22 00:57 reviewer (6 min)

## Log

- 2026-12-21 23:21 PM: entered on the user's request of 2026-12-21 ("都是要做的"): planned subsystems and databases, drawn in grey in docs/architecture.svg; see docs/todo.md "Subsystems and databases still to come"
- 2026-12-21 23:23 PM: priority high (user: OpenESQL is Micro Focus, top priority)
- 2026-12-21 23:29 PM: brief extended with the design of input.md (one interpreter per procedural language; database/interpreter/mock)
- 2026-12-21 23:42 PM: brief: how OpenESQL decides the target database, and its mapping to [database] kind (user)

- 2026-12-21 23:50 pm: dispatched by the PM (handed over by the other session)

- 2026-12-21 23:51 manual-researcher: started; reading reference/README and input.md OpenESQL sections

- 2026-12-22 00:05 manual-researcher: evidence gathered (VC 11.0 ja HRDBRHESQL07/13/15/16/17, HRDBRHSQLO0G/0H/12, GUID-CFEF4211, GUID-59EAB9A1; VC 12.0 en bcj1764777205979, qqt1742952490982, txg1742951277566, rzl1742952189757; messages 12.0 fne/hqm; ED 12.0 DIALECT tko/ogr); pages fetched into reference (gitignored). progress 45% by steps of the brief (evidence done; docs, proposal left)

- 2026-12-22 00:11 manual-researcher: docs written (input.md '#### A database through ODBC' after 'Where OpenESQL differs from Db2', evidence.md '#openesql-odbc', en/zh/ja), commit e361b92ee; corrected: 'database-provided SQLCODE' sentence is in HRDBRHESQL17 from VC 8.0 (not 9.0). progress 90% (docs done; Result and proposal left)

- 2026-12-22 00:11 manual-researcher: done; Result and Notes written; state review. progress 100% (all steps of the brief)
- 2026-12-22 00:20 reviewer: verdict CHANGES REQUESTED (minor, docs only) for e361b92ee: core conclusions confirmed against the saved pages (no directive picks the DB; TARGETDB tunes only; SQLSTATE 01→1, other classes but IM→-10000; CONNECT forms; unsigned COMP-3 refused); 9 findings under Notes for others (SQLERRD(1) misquoted as SQL Server-only, WITH PROMPT in forms 1/2/6, interpreter kind unversioned vs design.md, ...); zh/ja parity and CJK spacing OK, only own sections touched

- 2026-12-22 00:50 manual-researcher: review fixes in 4d72642b9 (en/zh/ja input.md + evidence.md): (1) SQLERRD(1)/(2) refused for every kind, quoted "SQL server error number"/"severity" (iaf1742952518103, rhesql15); (2) WITH PROMPT refused in forms 1,2,3,6, WITH NO PROMPT taken; (3) "sqlserver" = real DB only, "sqlserver:V" needed for the interpreter; (4) ANSI92ENTRY/CHECKDUPCURSOR/CHECKSINGLETON as in the answers sections, what is refused there stays refused; INIT taken with database, failure SQLCODE -1, SQLSTATE after it refused; (5) "OpenESQL takes only statements it knows; inside, server's SQL"; NOALLOWSERVERSELECT: unknown SELECT refused (GUID-800C6712); (6) OS auth refused for postgresql/mysql; (7) DIALECT=NONE taken, MAINFRAME/MIXED refused; (8) 02000->100 cited HRDBRHESQL0I, wyi1742952484157, GUID-B5756FC8; (9) full table of uie1742952528511, input via djy1742952468182 + vup1742952488715.
- 2026-12-22 00:50 manual-researcher: doubts: CONNECT RESET other names refused (param lists only CURRENT/DEFAULT/ALL; noted the "specified connection" sentence); WHERECURRENT "Windows only" is an HTML comment in 11.0, absent in 12.0 hff1742952527287: noted; DIALECT absence rests on iog1742952486558: said so; MFSQLMESSAGETEXT cited to BKDBDBESQLS015 instead of rzl; BEHAVIOR itself needs TARGETDB (COBES0201): fixed; INIT/DB conflict GUID-CFEF4211 vs HRDBRHSQLO0G: noted, plan follows HRDBRHSQLO0G; Oracle via ODBC: stated as scope, not gap.

- 2026-12-22 00:51 pm: fixes 4d72642b9 verified to exist; sent to re-review. Reference pages registration → T0106; procedures key name to be chosen with T0068
- 2026-12-22 00:57 reviewer: re-review of 4d72642b9: APPROVED (docs only). Findings 1-9 fixed, each checked against the saved pages: (1) iaf1742952518103 says "SQL server error number"/"SQL server severity", now refused for every kind; (2) bcj syntax: WITH [NO] PROMPT in forms 1,2,6, refused in all; (3) versioned "sqlserver:V" for the interpreter; (4) hqm: ANSI92ENTRY/CHECKDUPCURSOR/CHECKSINGLETON sentence and -1 Autoconnect failure present; (5) GUID-800C6712 default NOALLOWSERVERSELECT = error on unrecognised SELECT; (6) bcj "When using Oracle, DB2 or SQL Server"; (7) tko: NONE default, "Equivalent to not specifying DIALECT"; (8) wyi/HRDBRHESQL0I/GUID-B5756FC8 give 100+02000; (9) uie rows LONGVARCHAR/NTEXT/SS_TIME2/TIMESTAMPOFFSET/TIME-RECORD present; djy = "COBOL to SQL Data Type Mapping", vup = "SQL Data Types". Doubts handled and verified: CFEF4211 vs HRDBRHSQLO0G conflict real; WHERECURRENT "Windows only" is inside <!-- --> in 11.0 ja GUID-DC52546D, none in hff 12.0; iog has no DIALECT. zh/ja agree with en; ja CJK spacing clean; anchors resolve. Nits (not blocking): zh uses ASCII quotes touching CJK in 9 places of the new lines (zh input.md mostly uses full-width quotes); "WITH NO PROMPT asks for no dialog" is inferred from the syntax, no page describes NO PROMPT; DIALECT=NONE "supports only the [NOPLAN] statement prefix" (tko) not mentioned, so other statement prefixes need a refusal in the implementing task. Page-ID tests: cited_pages_are_tested scans only compatibility*.md, which this task does not touch, so manual_pages is unaffected; new IDs (iaf, wyi, djy, vup, hff, iog, BKDBDBESQLS015) are mostly not named by tests yet: acceptable for research text, the implementing tasks must name them (Result lists them). Unrelated: crates/cobaltite-interp/tests/sql/cases.rs.orig is tracked in main (since c5bdd0cfd), a stray merge leftover.

- 2026-12-22 00:56 pm: re-review approved; ready-to-merge (batch 189). For the implementation tasks: name the new page IDs in tests; with DIALECT=NONE refuse every prefix except NOPLAN (tko1742951800123); WITH NO PROMPT rests only on the syntax diagram

- 2026-12-22 01:43 pm: merged in batch 189, main 32e6d1643 pushed

## Result

Commits e361b92ee, 4d72642b9 (review fixes) (branch t0063-openesql-odbc): docs/input.md '#### A database through ODBC' (end of '### OpenESQL'), docs/evidence.md '#openesql-odbc', both in zh/ja. Docs only, no code; nothing cited in compatibility*.md, so manual_pages is unaffected. No tests run (none due).

Conclusions:
- The database is not chosen by any directive: it is the ODBC data source of CONNECT (DSN, connection string, or the default data source) or of INIT+DB at run time (bcj1764777205979, HRDBRHESQL07, HRDBRHSQLO0G, GUID-CFEF4211). TARGETDB only tunes (FOR READ ONLY kept for DB2, AUTOFETCH needs MSSQLSERVER, BEHAVIOR primitives need DB2/ORACLE/MSSQLSERVER, UPD_CURSOR=DYNAMIC not with ORACLE) (HRDBRHSQLO12, qqt1742952490982, COBES0201/0208). DIALECT (HCOSS/HCOPG) is Enterprise Developer only: NONE taken, MAINFRAME/MIXED refused.
- So [database] kind ('sqlserver' | 'postgresql' | 'mysql' | 'db2') names the server; it decides: the procedural language (T-SQL interpreter T0068 only for sqlserver), the database-specific OpenESQL rules (ALLOWNULLCHAR refused for postgresql; oid/_rowid for positioned UPDATE/DELETE; AS db_name is the database on SQL Server; T-SQL interpreter only with versioned "sqlserver:V"), the test database. Not the SQL dialect (the server parses it) and not SQLCODE/SQLSTATE.
- SQLSTATE from the driver; class 01 -> SQLCODE 1; other classes but IM -> -10000 (fne1742952527671, HRDBRHESQL16, SE 5.1 rhesql16); 'database-provided SQLCODE' (HRDBRHESQL17 from VC 8.0) gives no other value: take -10000. Refuse class IM and reading SQLERRD(1)/(2); 02000 -> 100 (HRDBRHESQL0I); INIT failure -1.
- CONNECT forms 1,2,4,5,6 map to ODBC; WITH PROMPT refused in every form. [database] connect = default data source.
- Binding: table HRDBRHESQL13 / uie1742952528511; unsigned packed decimal refused.

Tests to pin (implementing tasks; each names the page): kind-without-connect and kind values (bcj1764777205979, HRDBRHSQLO12); each CONNECT form incl. refusal of WITH PROMPT (bcj1764777205979); SQLSTATE 01 -> SQLCODE 1, 23000/42000 -> -10000, 02000 -> 100, IM refused (fne1742952527671, hqm1742952528237); SQLERRD(1)/(2) refused (iaf1742952518103); ALLOWNULLCHAR with postgresql refused (HRDBRHSQLO04); unsigned COMP-3 host variable refused (uie1742952528511); DIALECT refused (tko1742951800123); TARGETDB not choosing the server (qqt1742952490982); ERRORMAP after a database error (rzl1742952189757).

Proposed split (for the PM):
1. ODBC path in Rust (odbc-api crate + unixODBC), kind/connect for sql=openesql, CONNECT forms, diagnostics -> SQLCA, binding, PostgreSQL+psqlODBC on EC2: runtime-engineer, L (~8 h).
2. Java side through JDBC (pgjdbc first) with the same rules, cross-check tests: M (~4 h).
3. SQL Server specifics (msodbcsql18 container, AS db_name, versioned kind "sqlserver:V" for T0068) and the procedures key (name to choose with T0068): M (~3 h), after 1.
4. MySQL/Db2: later, S each.
Refused from the start: WITH PROMPT, class IM, SQLERRD(1)/(2), DIALECT=MAINFRAME/MIXED, OS auth on postgresql/mysql, unknown SELECT under NOALLOWSERVERSELECT, DBMAN=JDBC/ADO, Oracle through ODBC (Pro*COBOL covers Oracle).

## Notes for others
- PM: pages fetched (gitignored) need README rows and SHA256SUMS lines, which are outside my claims: reference/micro-focus/visual-cobol-11.0-ja (7 GUID pages, sources.tsv appended), visual-cobol-12.0-en (26 pages by rocket.js), enterprise-developer-12.0-en (236, HCOSS/HCOPG subtrees and DIALECT), new folder vcedmessages-12.0-en (bundle vcedmessages_rg_120, OpenESQL Messages subtree). Each folder has sources.tsv.
- PM: the [database] key for procedures with sql=openesql ('tsql'? like 'plsql') is to be chosen with T0068.
- Reviewer (2026-12-22, e361b92ee), findings most severe first; fix in input.md en/zh/ja before the implementation tasks start:
  1. input.md kind table and "Refused" bullet: SQLERRD(1) quoted as "SQL Server error number" and made sqlserver-only. The English pages say "SQL server error number" / "SQL server severity" (lowercase, a generic server): SE 5.1 WP2 rhesql15, ED 7.0/8.0 HRDBRHESQL15, ED 12.0 iaf1742952518103; the 11.0-ja "SQL サーバー" is ambiguous. No page restricts SQLERRD(1) to SQL Server. Either treat SQLERRD(1)/(2) alike for all kinds (refuse both as unstated) or cite a page; the quote must be the manual's text.
  2. CONNECT table: WITH [NO] PROMPT is also an optional clause of forms 1, 2 and 6 (bcj1764777205979 syntax diagrams), not only form 3. As written, CONNECT TO ds USER u WITH PROMPT reads as an accepted form 1. Say WITH PROMPT is refused in every form, and what WITH NO PROMPT does (no dialog; accept).
  3. design.md: "the interpreter needs a versioned kind". The plan allows "interpreter" with kind = "sqlserver" (unversioned). Use a versioned kind (e.g. "sqlserver:2022") for the T-SQL interpreter, or get design.md changed by the user; T0068 must not build on the unversioned form.
  4. SQLCODE/SQLSTATE: hqm1742952528237 and HRDBRHESQL17 end with "ANSI92ENTRY, CHECKDUPCURSOR and CHECKSINGLETON can affect how SQLCODE, SQLSTATE and SQLWARN are set". The doc says the mapping holds "for every driver" without these directives; the implementing task needs them implemented or refused. Also -1 (SQL(INIT) autoconnect failure, same pages) is missing from the INIT path.
  5. "Cobaltite parses no SQL dialect for this path": ALLOWSERVERSELECT is cited as pass-through, but its default is NOALLOWSERVERSELECT, which makes an unrecognised SELECT an error (GUID-800C6712); OpenESQL also rewrites (FOR READ ONLY removal, -19199 ESQL keywords in PREPARE). OpenESQL does recognise statements; reword to "the server's dialect inside statements OpenESQL accepts", and the default-NOALLOWSERVERSELECT error needs a rule or refusal.
  6. OS authentication bullet is stated generally; bcj1764777205979 states it only "When using Oracle, DB2 or SQL Server". For postgresql/mysql it is unstated: refuse or say so.
  7. "DIALECT stays refused" (and Result: DIALECT refused): tko1742951800123 says DIALECT=NONE is the default and "Equivalent to not specifying DIALECT"; refuse only MAINFRAME and MIXED.
  8. "No data is 100 with 02000" has no citation; the SQLSTATE rule taken literally gives class 02 → -10000. Cite HRDBRHESQL0I (FETCH: SQLCODE 100, SQLSTATE 02000) / GUID-B5756FC8.
  9. Binding list omits rows of uie1742952528511: SQL_LONGVARCHAR (PIC X(max) or SQL TYPE LONG-VARCHAR), SQL_NTEXT, SQL_SS_TIME2, SQL_SS_TIMESTAMPOFFSET (PIC X(34)), TIME-RECORD/TIMESTAMP-RECORD. Also that table is ODBC→COBOL; input binding (COBOL→SQL) is the page "COBOL to SQL Data Type Mapping" it links, not cited.
- Reviewer doubts (not confirmed bugs): CONNECT RESET name may also be a connection name ("Resets the specified connection"), the table lists only CURRENT/DEFAULT/ALL; WHERECURRENT (GUID-DC52546D) is "Windows only", the plan runs psqlODBC on Linux; "Visual COBOL has no such option" (DIALECT) rests on absence from the VC option list, say so; MFSQLMESSAGETEXT "whole" is not stated by rzl1742952189757 (only that the substring search uses the full message); BEHAVIOR (not "the primitive directives of BEHAVIOR") needs TARGETDB per COBES0201; GUID-CFEF4211 says INIT names the DSN and DB the database, contradicting HRDBRHSQLO0G (DB = ODBC DSN) which the doc follows: note the conflict. Oracle-through-ODBC refusal is a scope choice (the pages support Oracle via ODBC), say it is scope, not a gap.
