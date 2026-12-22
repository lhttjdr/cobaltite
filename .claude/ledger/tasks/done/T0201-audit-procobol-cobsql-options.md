---
id: T0201
title: Audit refused directives - Pro*COBOL and COBSQL options
owner: manual-researcher
priority: high (user request 2026-12-22)
size: M
estimate_h: 1
actual_min: 13
progress: 100
state: merged
worktree: none (read-only audit of main)
branch: none
depends: []
claims: []
evidence: T0195 found HOSTARITHMETIC refused with a stale reason (runtime already cuts, number.rs:558) and NATIVE-FLOATING-POINT refused too broadly; refusal tests only pin "is refused", not that the reason still holds.
commits: []
started: 2026-12-22 14:02
finished: 2026-12-22 14:15
updated: 2026-12-22
---
## Brief
Scope: crates/cobaltite-rules/src/oracle.rs, cobsql.rs, and wherever Pro*COBOL precompiler options are refused (grep 'Refused\|not supported' in crates/cobaltite-procobol* / sql code and docs/input.md Pro*COBOL options table). Skip HOSTARITHMETIC and NATIVE-FLOATING-POINT (T0196). For every refused directive/option value in scope: read the refusal reason and its page, then check the current code (runtime, interp, IR, semantics, grammar) and the manual: does the gap still exist? Classify each: (S) stale - already implemented, can be accepted; (N) narrower - only part needs refusing; (V) valid - gap is real; (U) unclear - manual unclear, research needed. For S/N give the code location proving it and the test to add (page ID). Output a table in Result (directive, value, line, class, evidence, est. size); group S/N into implementation batches by file. No code changes, no EC2.
## Time
- 2026-12-22 14:02 → 14:15 manual-researcher (13 min)
## Log
- 2026-12-22 14:02 manual-researcher: started; read oracle.rs (OracleOptions::of catch-all :471, input_lines :208, COMP5 :200), build.rs:1762 inline options, cobsql.rs take() :101, semantics/cobsql.rs, input.md options table :1196
- 2026-12-22 14:10 manual-researcher: extracted Pro*COBOL 26 ch.14 option pages (14.8.1-14.8.60) and 8.0.5/8.1.5/10.2 pages; 33 options of the guides reach the unnamed catch-all refusal; progress 50% (scope read, classification in progress)
- 2026-12-22 14:13 manual-researcher: tabulated option presence in guides 8.0.5-26 (pdftotext of reference/oracle PDFs); checked DBMS host-table text 8.0.5 10-6 vs 8.1.5 7-9, 10.2 7-7, 26 7.4.6; CWH_SQL99 (26 App. E DECLARE CURSOR) vs description/sql.rs:301; progress 90%
- 2026-12-22 14:15 manual-researcher: Result written (42 rows: S 1, N 21, V 17, U 3); state review; progress 100% (all refusals in scope classified)
## Result

Read-only audit of main (bb3aa4898). No code, no EC2. Page refs: Pro*COBOL Developer's Guide 26ai G44201-03 section numbers (14.8.N) plus 10.2 A96109-03 pages; versions from pdftotext of reference/oracle/pro-cobol-*-programmers-guide.pdf.

Main finding: oracle.rs:470-471 refuses every option outside its lists with "not supported: the option X=Y of Pro*COBOL" (no reason, no page, against design.md "says what was looked up"). 33 options of chapter 14 reach it. Most only touch the listing, output files, precompile-time checking or performance. For most of the others the default value changes nothing.

Classes: S stale (already implemented) | N narrower | V valid gap | U unclear.

| # | Option / value | Code | Class | Evidence | Size |
|---|---|---|---|---|---|
| 1 | ASACC=YES/NO | oracle.rs:471 | N: accept as ONLY_HOW (listing); inline -> not_inline reason | 26 14.8.1 "Cannot be entered inline"; 10.2 14-9 | S |
| 2 | LNAME, ONAME, PAGELEN, LRECLEN | oracle.rs:471 | N: accept (listing/output file); LRECLEN>132 refuse ("an error occurs"), <80 counts as 80 | 26 14.8.27, 14.8.36, 14.8.41, 14.8.28 | S |
| 3 | INAME | oracle.rs:471 | N: accept when it names the source read ("the keyword INAME is optional"); else refuse | 26 14.8.23 | S |
| 4 | CONFIG=file | oracle.rs:471 | V (file not read); message to cite 14.8.8 and point to precompiler-options; in a project file refuse ("cannot nest") | 26 14.8.8 | S |
| 5 | FIPS=YES/NO | oracle.rs:471 | N: accept, the flagger gives warnings only (lint later) | 26 14.8.18 "issues warning (not error) messages" | S |
| 6 | FILE_ID=0..65535 | oracle.rs:471 | N: accept (SQLCTX of generated code); from 11.1 | 26 14.8.17 | S |
| 7 | STMT_CACHE=0..65535 | oracle.rs:471 | N: accept (performance); from 11.1 | 26 14.8.55; 26 ch.9 "any value in the range of 0 to 65535" | S |
| 8 | LITDELIM=APOST/QUOTE | oracle.rs:471 | N: accept, only delimiters of generated code | 26 14.8.26; 2.2.10 "Regardless of which delimiter is used in the Pro*COBOL source file" | S |
| 9 | USERID | oracle.rs:471 | N: accept (precompile-time semantic check only); not inline | 26 14.8.58 | S |
| 10 | OUTLINE, OUTLNPREFIX, RUNOUTLINE (11.1+), PLAN_BASELINE/PREFIX/RUN/FIXED/ENABLED (12.1+) | oracle.rs:471 | N: accept defaults; non-defaults with SQLCHECK=SYNTAX refuse for the OUTLINE family ("error will be generated"); PLAN_* without FULL are "ignored and a warning" -> accept | 26 14.8.39, .40, .52, .44-.48 | S |
| 11 | INCLUDE=path (also inline, * in Table 14-2) | oracle.rs:471, build.rs:1786 | N: add the paths after the program folder, before standard files, in order; the search order is already that of 14.8.24 (compatibility.md:754) | 26 14.8.24 | S |
| 12 | HOST=COBOL / COB74 | oracle.rs:471 | N: accept COBOL (default); COB74 V ("Other values might be available on your platform"; no page says what changes) | 26 14.8.21 | S |
| 13 | AUTO_CONNECT=NO / YES | oracle.rs:471 | N: accept NO; YES V (OPS$ logon at the first executable statement) | 26 14.8.3 | S |
| 14 | CHARSET_PICX=DB_CHARSET, CHARSET_PICN=NCHAR_CHARSET / others | oracle.rs:471 | N: accept the defaults (10.2+); other values V (conversion, data loss) | 26 14.8.4, 14.8.5 | S |
| 15 | DATE_FORMAT=LOCAL / ISO, USA, EUR, JIS, 'fmt' | oracle.rs:471 | N: accept LOCAL (default); others V (Table 14-3) | 26 14.8.9, Table 14-3 | S (+M to implement) |
| 16 | DB2_ARRAY=NO / YES | oracle.rs:471 | N: accept NO (11.1+); YES V (DB2 array syntax) | 26 14.8.10 | S |
| 17 | MAX_ROW_INSERT=0 / >0; IMPLICIT_SVPT | oracle.rs:471 | N: accept 0, and IMPLICIT_SVPT with 0 (no batch); >0 V (buffered insert moves errors) | 26 14.8.30, 14.8.22 | S |
| 18 | NLS_LOCAL=NO / YES | oracle.rs:471 | N: accept NO; YES V (SQLLIB pads locally) | 26 14.8.35 | S |
| 19 | PICN_ENDIAN=BIG / OS | oracle.rs:471 | N: accept BIG (11.1+); OS V | 26 14.8.42 | S |
| 20 | CWH_SQL99=YES/NO (11.2+) | oracle.rs:471 | U: default YES closes held cursors on ROLLBACK (26 App. E DECLARE CURSOR; Table 14-2), but description/src/sql.rs:301 keeps WITH HOLD cursors open on ROLLBACK unless CLOSE_ON_COMMIT=YES, following 14.8.6 (ROLLBACK with NO closes only FOR UPDATE / CURRENT OF). Possible defect in accepted behaviour for 11.2+ | 26 14.8.6, App. E | U |
| 21 | COMP5 (any) | oracle.rs:200,215; build.rs:1777 | V (evidence.md#procobol-comp5-format complete) | 10.2 A96113-04 2-2; GUID-AFBB4EE2 | - |
| 22 | FORMAT=TERMINAL | oracle.rs:220 | V: no TERMINAL source format in Cobaltite; releases differ (8.0.5 3-2 vs 8.1.5 2-12) | GUID-776F3ADD | - |
| 23 | FORMAT=VARIABLE before 11.1 | oracle.rs:229 | V | 11.1 14-17 | - |
| 24 | IRECLEN > ORECLEN | oracle.rs:234 | V (user decision 2026-12-22) | GUID-251BA944 | - |
| 25 | PREFETCH=10000..65535 | oracle.rs:137 | U: 26 14.8.50 gives no maximum; 26 ch.5 PREFETCH section 0..9999 vs scrollable-cursor section 0..65535. PREFETCH does nothing here, so only a precompile error is at stake | 26 14.8.50; 11.1 5-16, 14-30 | U |
| 26 | MEMFORPREFETCH before 12.1 | oracle.rs:151 | V | 12.1 | - |
| 27 | Inline EXEC ORACLE OPTION fallback "as it changes what the program does" | build.rs:1786 | N: wrong reason for many. Not-inline options (ASACC, LNAME, LRECLEN, PAGELEN, ONAME, INAME, USERID, HOST, AUTO_CONNECT, NLS_LOCAL, CHARSET_*, DATE_FORMAT, CONFIG) -> not_inline() reason; inline-allowed do-nothing ones (FIPS, FILE_ID, STMT_CACHE, LITDELIM, INCLUDE) accept; inline SELECT_ERROR (no restriction on 26 14.8.53 / 10.2 14-27, * in Table 14-2) stays V with its own reason (position-dependent, like ORACA) | 26 14.8 intro "Unless the usage notes say otherwise ... inline" | S |
| 28 | DBMS=V7/V8, host table without indicator table, cut text | description/src/sql.rs:3232 | N: refuse only before 8.1.5. 8.0.5 10-6 "stops ... ORA-01406"; 8.1.5 7-9 "When DBMS=V7 or V8 ... sets SQLWARN(2)"; 10.2 7-7 and 26 7.4.6 "Oracle sets SQLWARN(2)"; the later manual wins | as cited | S |
| 28a | (note, not counted) DBMS=NATIVE, MODE=ORACLE, host table without indicator | description/src/sql.rs:3242 | U: 26 7.4.6 (host tables) says SQLWARN(2) is set; 4-20 says error with MODE=ORACLE; the host-table page is the more specific | 26 7.4.6; 10.2 4-20, 5-5 | - |
| 29 | ASSUME_SQLCODE / DECLARE_SECTION / ANSI14 status-variable refusals | ir/src/sql.rs:2419-2539 | V (the manual states them) | 10.2 8-2, 8-28, Table 8-6 | - |
| 30 | ANSI descriptors without DYNAMIC=ANSI | ir/src/sql.rs:616 | V | 10.2 10-9 | - |
| 31 | DECLARE_SECTION=YES: host variable / VAR outside a Declare Section | semantics/src/pro_cobol.rs:60,78 | V | 10.2 2-15 | - |
| 32 | COBSQL `==` | cobsql.rs:109 | V | qfm1742952511753 | - |
| 33 | COBSQL CSTOP/CSP | cobsql.rs:130 | V (test gap, todo.md:247) | kzt1742952534548 | - |
| 34 | NOKEEPCBL / NOSQLDEBUG / NOVERBOSE | cobsql.rs:141 | V | lyg1742952535003, wqe1742952535351, onn1742952535631 | - |
| 35 | XAID | cobsql.rs:145 | V | rsu1742952535713 | - |
| 36 | other COBSQL words | cobsql.rs:146 | V | vso1742952352784 | - |
| 37 | COBSQLTYPE=SYBASE / INFORMIX-NEW | cobsql.rs:157 | V | pbg1742952534367 | - |
| 38 | NOPREPROCESS with P(cobsql) | cobsql.rs:326 | V | HRCDRHCDIR56 | - |
| 39 | option both in P(cobsql) and --precompiler-option | cobsql.rs:361 | U: MF pages silent; Pro*COBOL 14-3 only orders command line over config file | qfm1742952511753; 10.2 14-3 | U |
| 40 | COBSQL: any COMP / COMP-4 / BINARY item | semantics/src/cobsql.rs:61 | N: all pages agree that only COMP, COMP-4 and BINARY become COMP-5, and values read are the same in either reading, so refuse only where bytes are observed (REDEFINES, group move, record I/O, reference modification), as already done for the SQLCA at :110. Depends on T0192 (COMP-5 value range against PIC/TRUNC): if COMP-5 holds values beyond PIC, also refuse where an item can exceed it | fcx1742952535182, wsr1742952511382, znh1742952511316; 26 F.1.2 | M |
| 41 | NOMAKESYN / KEEPCOMP | semantics/src/cobsql.rs:68 | V | wsr1742952511382, vue1742952535100 | - |
| 42 | docs/input.md:1279 "PREPROCESS(cobsql) ... refused as a whole for now" | docs only | S: stale; compatibility.md#cobsql-of-micro-focus says they run (test cobsql_runs_with_its_options) | - | trivial |

Counts: S 1, N 21 (rows 1-3, 5-19, 27, 28, 40; rows 12-19 accept only the default value), V 17, U 3 (+1 note).

Release gates (grep of the option syntax in each guide; confirm when implementing): CHARSET_PICX/PICN from 10.2; DB2_ARRAY, FILE_ID, IMPLICIT_SVPT, MAX_ROW_INSERT, OUTLINE, OUTLNPREFIX, PICN_ENDIAN, RUNOUTLINE, STMT_CACHE from 11.1; CWH_SQL99 from 11.2; PLAN_* from 12.1; the others in all guides 8.0.5-26. An option given for a release before it must be refused, as MEMFORPREFETCH is.

Batches:
- B1 crates/cobaltite-rules/src/oracle.rs + crates/cobaltite-semantics/src/build.rs (rows 1-19, 27; reasons with pages for the remaining V values; release gates): M, about 3 h. Tests in oracle.rs: `listing_and_output_options_do_nothing` (26 14.8.1, .27, .28, .36, .41), `options_which_only_check_or_speed` (14.8.17, .18, .26, .55, .58), `default_values_accepted_others_refused` (14.8.3, .4, .5, .9, .10, .21, .22, .30, .35, .42), `options_by_release`, `unknown_option_reason_names_its_page`; in semantics `inline_options_by_table_14_2` (26 14.8 intro, Table 14-2).
- B2 INCLUDE=path -> copybook folders (backend/project, CLI): S. Test `include_option_adds_folders` (26 14.8.24).
- B3 crates/cobaltite-description/src/sql.rs:3232 by release: S. Test `dbms_v7_host_table_cut_by_release` (8.0.5 10-6; 8.1.5 7-9; 26 7.4.6) in crates/cobaltite-interp/tests/sql/cases.rs, so Java runs it too.
- B4 crates/cobaltite-semantics/src/cobsql.rs:61, after T0192: M. Test `cobsql_binary_items_by_value_run` (fcx1742952535182; 26 F.1.2).
- B5 docs/input.md:1279 (+zh/ja): trivial.
- Research: rows 20, 25, 28a, 39.

Searched without result (2026-12-22; for docs/evidence.md, not written as this task has no claims): reference/oracle guides 8.0.5-26 for what HOST=COB74 changes beyond 14.8.21 (nothing); for a PREFETCH maximum on the 26 option page (none); for host-table truncation with DBMS=NATIVE and MODE=ORACLE beyond 7.4.6 (nothing).
## Notes for others
- PM: rows 20 (CWH_SQL99 default against description/src/sql.rs:301) and 28a may be defects in accepted behaviour, not refusals; consider a research task. The search record in Result belongs in docs/evidence.md (and zh/ja), e.g. with B1.

- 2026-12-22 15:32 pm: merged in batch 199 (main 16a7154cb, pushed).
