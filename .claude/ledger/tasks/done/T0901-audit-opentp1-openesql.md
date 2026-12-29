---
id: T0901
title: Audit of finished work - OpenTP1 and OpenESQL
short: 补查：OpenTP1、OpenESQL
batch: 296
state: merged
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0901-audit-opentp1-openesql
branch: t0901-audit-opentp1-openesql
depends: []
claims: [design/cases/opentp1-openesql.tsv]
size: M
estimate_h: 2
actual_min: 27
progress: 100
updated: 2026-12-29
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: OpenTP1 calls with their status codes over a transaction; OpenESQL statements, options and SQLCA.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 08:16 → 08:43 procobol-engineer (27 min)

## Cases

`design/cases/opentp1-openesql.tsv` (52 rows: OES-001…043 OpenESQL, OTS-001…009 TX) and `design/opentp1-openesql.md`: 21 defect, 4 unsettled, 10 no-test, 14 ok, 3 refused. The calls of OpenTP1 in one process were in `design/cases/opentp1.tsv` before and are not repeated.

## Defects

Programs are in `~/.cobaltite/t0901/p` (OpenESQL, `all.sh NAME` runs three ways) and `~/.cobaltite/t0901/o` (OpenTP1), run with main's binary of 00:53; the code of batch293 was read for the groups 1 to 3. Pages: Enterprise Developer 12.0 en.

### Silent wrong result

1. **Cursors stay open after their connection is closed** (OES-001…005, 007…009). `OPEN C1`, `FETCH`, then `DISCONNECT D1` / `DISCONNECT ALL` / `CONNECT RESET` / `COMMIT RELEASE` with `WITH HOLD` / `RESET CONNECTION` / `SYNCPOINT` / `AT DB1 COMMIT` with DB1 current, then `FETCH`: the next row with SQLCODE 0, in run, compiled and Java. Expected: the cursor is closed (iij1742952484981, epa1742952516327, zzu1742952517334, vky1742952484548). So `CHECKDUPCURSOR` also gives -19516 for a valid OPEN after `DISCONNECT` and `CONNECT`, or after `SYNCPOINT`. Place: `closes_cursors` is called only for COMMIT and ROLLBACK, and compares the name behind AT with that of the cursor; `autocommits` sees DISCONNECT and leaves the cursors; `CobolSql.java` the same. Only with the answers of a description: through ODBC, `Connect::Reset` closes them. Not looked at, likely the same: `CONNECT RESET` and `RELEASE` of Db2, `DISCONNECT` of HiRDB.
2. **TX in an MHP** (OTS-001…003). `TXROLLBACK` or `TXCOMMIT` in a service program of an MHP gives TX-OK and ends the transaction of the MHP; `TXINFORM` gives 1; `TXOPEN` and `TXCOMMIT` in its main program give 0. Expected: not callable (table 4-2 of PCBL0163; PCBL0185 says it of TXROLLBACK). Place: `opentp1.rs` refuses only `CBLDCTRN` there (UTP007).
3. **The state of the transaction in a new branch** (OTS-005, the doubt of T0873, confirmed; unsettled). Branch 1 calls TXROLLBACK, the client gets state 2, a service called next gets TRANSACTION-STATE 0. PCBL0183 and PCBL0185 do not settle it: it needs a registered point.
4. **Statements which cannot succeed get SQLCODE 0 of `other-sql`** (OES-012, 034, 035): EXECUTE and others after `DISCONNECT ALL` (-19701), EXECUTE with too few host variables (-19313), PREPARE of SELECT INTO (-19199). The codes are in hqm1742952528237. Less severe: the description says 0.

### Valid code refused

5. **OPEN of an open cursor with ANSI92ENTRY** (OES-014): stopped; expected -19516 and 07005 (pih1742952490398). Existing tests, and `docs/using/input/openesql.md` in three languages, say that the page does not tell.
6. **NULL without an indicator** (OES-024): stopped; expected SQLCODE 0, or -19425 with ANSI92ENTRY, 22002 and SQLWARN2 (wyi1742952484157). Through ODBC the guide says "not done yet".
7. **FETCH of a cursor not open with ANSI92ENTRY** (OES-015): stopped; expected SQLSTATE 24000, with ODBCV3 07005. The page has no SQLCODE.
8. **EXECUTE IMMEDIATE which returns rows** (OES-033): the answer is refused; expected +1 (ezh1742952515167).
9. **Another number of columns than host variables, and a text which is too long, in an answer** (OES-025…027): stopped; expected SQLWARN3 and SQLWARN1 (wyi…, ahi1742952516498, iaf1742952518103). Perhaps meant as a check of the description: the PM decides.

### Pages which disagree

- NOCHECKSINGLETON: SQLSTATE 21000 and 00000 on one page (kxf1742952490618). We give 00000 without a point.
- TXBEGIN in an MHP outside a transaction: allowed by table 4-2, forbidden by PCBL0180. We execute it without a point.

## Log

- `design_cases`, `every_form`, `docs_contents`, `manual_pages` and precheck were not run: no pool machine. Page IDs, test names and the rules for the states were checked with a script of my own only.
- Not looked at: check, lint and graph; OpenESQL through ODBC was read in part and not run; most option pages for tuning; the rows `read`.

## Result

Audit done; table and page are written and not committed, until the tests above have run.

## Added by the PM

Doubt of T0873: `Session::serve` sets `rollback_only` to false, so TXINFORM in a service may say TX-ACTIVE where the transaction of the client can only roll back (PCBL0183).
- 2026-12-29 16:55 pm: audit finished; its table is in the joined tree of 296.
