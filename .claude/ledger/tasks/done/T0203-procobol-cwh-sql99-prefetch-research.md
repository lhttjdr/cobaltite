---
id: T0203
title: Research - CWH_SQL99 (WITH HOLD on ROLLBACK), PREFETCH 10000-65535, options in both P(cobsql) and --precompiler-option
owner: manual-researcher
priority: high (audit 2026-12-22)
size: S
estimate_h: 0.5
actual_min: 14
progress: 100
state: merged
worktree: none
branch: none
depends: []
claims: []
evidence:
  - Pro*COBOL 11.2 (E10826-01) What's New xxvii "New command-line option for held cursor behavior after ROLLBACK"; Table 14-2 p.14-7; E-18 DECLARE CURSOR
  - Pro*COBOL 26 (G44201-03) Table 14-2; E.14 DECLARE CURSOR (ja LNPCB1433); 14.8.6 CLOSE_ON_COMMIT (ja LNPCB1014); 3.6.1 WITH HOLD
  - Pro*COBOL 26 5.5.9 PREFETCH (ja LNPCB370, 0..9999), 5.6.3 PREFETCH (ja LNPCB378, 0..65535), 14.8.50 PREFETCH (ja LNPCB1241, no range); 11.1 5-13 / 5-16 / 14-29; 9.2 xli (8.1.3 new feature); 8.1.5 A-2, 5-20
  - MF qfm1742952511753 (ED 11.0); vpw1742952351254 (VC 12.0); SE 5.1 / NX 5.0 / SE 4.0 SP2 dbcsql.htm; Pro*COBOL 26 14.3.1
commits: []
updated: 2026-12-22
started: 2026-12-22 14:16
finished: 2026-12-22 14:30
---
## Brief
Settle the 3 U items of T0201 with page IDs per Pro*COBOL version: CWH_SQL99 semantics and default by release, and whether today's ROLLBACK handling (sql.rs:301) is a defect; PREFETCH value range by release; precedence when an option is given both in PREPROCESS(cobsql) and --precompiler-option (MF COBSQL docs). Propose exact behaviour and tests. No code, no EC2.
## Time
- 2026-12-22 14:16 → 14:30 manual-researcher (14 min)
## Log
- 2026-12-22 14:16 manual-researcher: started; read brief, T0201 rows 20/25/28a/39, description/src/sql.rs:283-312, rules/src/oracle.rs:131-160 and 471, cli main.rs:827-838, rules/src/cobsql.rs:347-366
- 2026-12-22 14:19 manual-researcher: pdftotext of Pro*COBOL guides 8.0.5-26 (scratchpad); CWH_SQL99 in 11.2-26 only (Table 14-2, App. E DECLARE CURSOR, 11.2 What's New xxvii), absent from 11.1; progress 40% (1 of 3 items)
- 2026-12-22 14:22 manual-researcher: PREFETCH absent from 8.0.5 guide, an 8.1.3 new feature; 8.1.5-10.2 one section, 0..9999; from 11.1 a second section (scrollable cursors) 0..65535; option page has no range in any guide, so the "14-30 only up to 9999" citation in oracle.rs:136 and input.md:1232 is wrong; ja 11.1 and 26 same conflict; progress 70%
- 2026-12-22 14:26 manual-researcher: precedence: MF qfm1742952511753, vpw1742952351254, dbcsql.htm (SE 4.0 SP2 ja, NX 5.0, SE 5.1), Pro*COBOL 26 14.3.1, one web search: nothing on one option twice on the Pro*COBOL command line; keep the refusal; progress 100% (3 of 3 items)
- 2026-12-22 14:30 manual-researcher: Result written; state review

## Result

### 1. CWH_SQL99: today's ROLLBACK handling is a defect for 11.2 and later

Conclusion: from Pro*COBOL 11.2 on, ROLLBACK closes WITH HOLD cursors by default (CWH_SQL99=YES). `closes_cursors` (crates/cobaltite-description/src/sql.rs:300) keeps them open on ROLLBACK unless CLOSE_ON_COMMIT=YES. That is right only for releases up to 11.1, or with CWH_SQL99=NO. With the default release (26) a FETCH of a held cursor after ROLLBACK runs as if the cursor were open, with no answer needed. That is a defect in accepted behaviour, not only a missing option.

Evidence:
- Pro*COBOL Programmer's Guide 11.2 (E10826-01), What's New p. xxvii, "New command-line option for held cursor behavior after ROLLBACK": "By default, CWH_SQL99, is set to YES and held cursors are closed after ROLLBACK. Set CWH_SQL99 to NO for backward compatible behavior where held cursors remain open after ROLLBACK."
- Same guide, Table 14-2 (p. 14-7): `CWH_SQL99={YES | NO}`, default YES; E-18 DECLARE CURSOR: "To have held cursors remain open after ROLLBACK for backward compatibility, set the command-line option, CWH_SQL99, to NO."
- Pro*COBOL Developer's Guide 26 (G44201-03), Table 14-2: `CWH_SQL99={YES | NO}  YES  If YES, close held cursors on ROLLBACK (SQL standard behavior.)`; E.14 DECLARE CURSOR (ja map ID LNPCB1433): "By default, held cursors are closed after ROLLBACK to conform to SQL standard behavior."
- Same text in 12.1, 12.2, 18, 19, 20, 21 and 23. In 12.2, 18 and 19 the PDF table shows "LOCAL" beside it, but that is the DATE_FORMAT default shifted by the PDF layout. The App. E text says YES in every guide.
- Absent from 11.1 and all earlier guides (grep of 8.0.5-11.1).
- No guide has a 14.x page for CWH_SQL99. The Table has no `*`, and App. E calls it a "command-line option", so it is not an inline (EXEC ORACLE OPTION) option.
- 14.8.6 CLOSE_ON_COMMIT (26; ja LNPCB1014) is unchanged since 8.x: with NO, "COMMIT or ROLLBACK will close only cursors that are declared using the FOR UPDATE clause or are referenced in a CURRENT OF clause." The 11.2 page about held cursors is later and narrower, so it wins for held cursors. For cursors without WITH HOLD, 14.8.6 still applies.

Proposed behaviour (Oracle branch of `closes_cursors`):
- `closes = open.for_update || (o.close_on_commit && (all || !open.holds)) || (all && open.holds && o.cwh_sql99)`.
- `cwh_sql99` defaults to true for release 11.2 and later.
- A release before 11.2 behaves as NO, and CWH_SQL99 given for such a release is refused, as MEMFORPREFETCH is before 12.1 (gate already listed in T0201).
- CWH_SQL99 in EXEC ORACLE OPTION is refused.
- COMMIT is not affected.
- Oddity, not a contradiction: under MODE=ORACLE with CLOSE_ON_COMMIT=NO, a held cursor closes on ROLLBACK but a cursor without WITH HOLD (not FOR UPDATE) stays open (14.8.6). That is what the two pages say together.

Tests that should pin this (each names the page):
- description, `cwh_sql99_rollback_closes_held_cursor`: `--sql oracle:26`, DECLARE C CURSOR WITH HOLD, OPEN, ROLLBACK, FETCH needs an answer (26 E.14 DECLARE CURSOR / LNPCB1433; 11.2 xxvii).
- Same program with CWH_SQL99=NO: FETCH runs without an answer (11.2 E-18).
- Same program with `oracle:11.1`: held cursor stays open after ROLLBACK (14.8.6 / LNPCB1014; CWH_SQL99 absent from 11.1).
- rules, `cwh_sql99_before_11_2_refused`: CWH_SQL99=YES with 11.1 is refused, accepted with 11.2 (11.2 xxvii).
- rules: CWH_SQL99 in EXEC ORACLE OPTION refused (26 Table 14-2, no `*`).
- rules: CWH_SQL99=MAYBE refused (Table 14-2 `{YES | NO}`).
- Java cross-check: the same programs, if the Java runtime has the description mock.

### 2. PREFETCH: keep 0..9999 everywhere and keep refusing 10000..65535; add an 8.0.5 gate and fix two citations

Conclusion: PREFETCH is not in Pro*COBOL 8.0.5. In 8.1.5 to 10.2 its only range is 0..9999. From 11.1 on, each guide has two PREFETCH sections that disagree (0..9999 and 0..65535), and the option page gives no range. So 10000..65535 stays refused for 11.1 and later, for that reason. The current comment and doc wrongly cite the option page (11.1 14-30) as saying 9999.

Evidence:
- 8.0.5 guide: no occurrence of PREFETCH.
- 9.2 guide p. xli, "Oracle8i Release 8.1.3 New Features in Pro*COBOL": "Support for pre-fetching ... See Also: The PREFETCH Precompiler Option". 8.1.5 guide App. A-2 "New Features of Release 8.1": "PREFETCH Option".
- 8.1.5 5-20, 9.2 5-18, 10.2 5-13 "The PREFETCH (Precompiler) Option": "You can set the value from 0 (no pre-fetching) to 9999." Only one section in these guides.
- 11.1 5-13 (same 9999 text) and 11.1 5-16 (the second section, under Scrollable Cursors): "You can set the value from 0 (no pre-fetching) to 65535. The default value is 1." The same pair is in every guide from 11.1 to 26.
  - 26: 5.5.9 (ja LNPCB370) says 9999; 5.6.3 under 5.6 Scrollable Cursors (ja LNPCB378) says 65535.
  - Japanese 11.1 pco05sql.htm has the same pair.
- Option page (8.1.5 14-36, 10.2 14-26, 11.1 14-29, 26 14.8.50 / ja LNPCB1241): `PREFETCH=integer`, default 1, no maximum. The option tables of 8.1.5 to 26 give only the default 1.
- Found on the way, not evidence for Pro*COBOL: the Pro*C/C++ 9.2 option table (reference/oracle/pro-c-9.2-options/pc_10opt.htm) has `PREFETCH=0..65535`. It is another product.

Proposed behaviour:
- 8.0.5 (and 1.8): PREFETCH refused, not in that release (9.2 xli; 8.1.5 A-2).
- 8.1.5 to 10.2: 0..9999; 10000..65535 refused as "not a number from 0 to 9999" (10.2 5-13).
- 11.1 and later: 0..9999 accepted; 10000..65535 refused because 5-13 (0..9999) and 5-16 (0..65535) of the same guide disagree.
- Fix the citation in crates/cobaltite-rules/src/oracle.rs:131-143 and docs/input.md:1232 (zh/ja too): the 9999 is in the first chapter-5 section (11.1 5-13), not in the option page (14-29/14-30), which has no range.

Tests:
- `prefetch_ranges_by_release`: 9999 accepted in 8.1.5, 10.2, 11.1, 26. 10000 and 65535 refused in 10.2 with the 0..9999 message (10.2 5-13), and in 11.1 and 26 with the disagreement message (11.1 5-13, 5-16; 26 LNPCB370, LNPCB378). 65536 refused everywhere.
- `prefetch_before_8_1_refused`: PREFETCH=1 with 8.0.5 refused (9.2 xli; 8.1.5 A-2).

### 3. An option both in PREPROCESS(cobsql) and --precompiler-option: keep the refusal

Conclusion: no manual says which value counts when the same Pro*COBOL option comes from both places. The refusal in `named_twice` (rules/src/cobsql.rs:347) stays, with DEFINE allowed in both. `--precompiler-option` is Cobaltite's own flag ("as on its command line", main.rs:253), so both sources stand for Pro*COBOL command-line options, and Pro*COBOL does not say what one option given twice on one command line does.

Evidence (all silent on the point):
- Enterprise Developer 11.0, PREPROCESS(cobsql) (qfm1742952511753): "Directives placed between end-c and endp pass via COBSQL to the third-party precompiler." Nothing on duplicates.
- Visual COBOL 12.0, "Setting the COBSQL Preprocessor and Compiler Directive Options" (vpw1742952351254): directives may come from project, command line, cobsql.dir, cobol.dir or `$SET`; "we recommend that you place your directives in only one of these files". That is a recommendation, not a precedence rule.
- Server Express 5.1 and Net Express 5.0 dbcsql.htm (Japanese SE 4.0 SP2 dbcsql.htm 9.3.1 says the same): "COBSQL processes cobsql.dir first and then any directives specified via the command line." This orders COBSQL's own reading. It does not say whether a precompiler option repeated later replaces the earlier one.
- Pro*COBOL 26, 14.3.1 Precedence of Option Values: default < system config file < user config file < command line < inline. Nothing on the same option twice within one level.

Possible later choice for the PM (a design decision, not evidence): define the project's precompiler-options or `--precompiler-option` as a user configuration file (CONFIG=). Then, by 14.3.1, the command-line options that COBSQL passes would win. That would need a doc change to the CLI help.

Tests: already pinned? Check that a test names qfm1742952511753 for the refusal. If not, add `cobsql_option_both_places_refused` (MODE=ANSI in both is refused, DEFINE in both is accepted; qfm1742952511753; Pro*COBOL 26 14.3.1).

### Draft for docs/evidence.md (and zh/ja); not written, as this task has no claims

## Pro*COBOL: CWH_SQL99, the range of PREFETCH, an option in both PREPROCESS(cobsql) and the options given elsewhere

**Searched on 2026-12-22 (ledger T0203).**

- CWH_SQL99: grep of the Pro*COBOL guides 8.0.5 to 26 in reference/oracle (pdftotext). Found in 11.2 to 26 only (Table 14-2, App. E DECLARE CURSOR, 11.2 What's New xxvii); no 14.x option page in any guide; not in 11.1 or earlier.
- PREFETCH: same guides. Not in 8.0.5. One chapter-5 section with 0..9999 in 8.1.5 to 10.2; from 11.1 a second section (Scrollable Cursors) with 0..65535; the option page has no range in any guide; Japanese 11.1 (pco05sql.htm) and 26 (embedded-SQL.html, LNPCB370/LNPCB378) have the same pair. Pro*C/C++ 9.2 (pc_10opt.htm) has 0..65535, but it is another product.
- An option in both places: ED 11.0 qfm1742952511753 and the COBSQL pages of ED 11.0 (55 pages with "cobsql"); VC 12.0 vpw1742952351254; dbcsql.htm of SE 4.0 SP2 (ja), NX 5.0, SE 5.1; Pro*COBOL 26 14.3.1; one web search (Micro Focus BKDBDBCSQLS005 of VC 4.0-7.0 and ED 4.0, Oracle pco14opt of 9.2/10g): none says which value counts when one option is given twice.

## Notes for others
- PM: item 1 is a defect in accepted behaviour (default release 26). Fix it in a task that claims crates/cobaltite-description/src/sql.rs (closes_cursors), crates/cobaltite-rules/src/oracle.rs (CWH_SQL99 option, release gate 11.2) and docs/input.md (`COMMIT`, `ROLLBACK` row at ~853 and the options table; zh/ja). It could go with T0202 (B1) if that task's claims cover these paths.
- PM: item 2 adds a PREFETCH release gate (not in 8.0.5) and fixes a wrong citation in oracle.rs:131-143 and docs/input.md:1232 (zh/ja).
- PM: the evidence.md draft above goes into docs/evidence.md (+ zh/ja) with whichever task does items 1-2.

- PM: fixes and evidence entry carried by T0202.

- 2026-12-22 15:32 pm: merged in batch 199 (main 16a7154cb, pushed).
