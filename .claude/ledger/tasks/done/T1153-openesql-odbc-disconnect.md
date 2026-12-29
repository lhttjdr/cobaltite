---
id: T1153
title: OpenESQL through ODBC: DISCONNECT is refused though the vendor's examples end with it
short: ODBC：DISCONNECT 被拒
state: merged
priority: high
size: S
estimate_h: 1
owner: procobol-engineer
worktree: ../koopa-rs-odbc298
branch: odbc298
depends: [T0913]
claims: []
progress: 100
batch: 297
updated: 2026-12-30 03:13
---

## Brief

Found by studies/T0739.md, section 8. Check which forms (CURRENT, ALL, a name) the pages have, run and Java, and what happens with open cursors and transactions.

## Log
- 2026-12-30 internal-designer: review points corrected, 0eb0148d1 (ODD-028 to 031 new).
- 2026-12-30 internal-designer: designed: design/openesql-odbc-disconnect.md, design/cases/openesql-odbc-disconnect.tsv (ODD-001 to 027), second commit of t0739-describe. The evidence of t1153-disconnect has to be joined before the code, as the texts of USQ058 rest on it.
- 2026-12-30 PM: decided by the evidence (t1153-disconnect, docs/evidence/sql.md#openesql-open-transaction-at-disconnect): USQ058 keeps its only value rollback and is extended to DISCONNECT; CONNECT RESET the same; refusal stays the default; no point after COMMIT/ROLLBACK or with AUTOCOMMIT. `why` and `searched` of USQ055 and USQ058 are corrected. Designed with T0739 C, same files.
- 2026-12-30 PM: option (b): the evidence of USQ058 is searched again with the five VC 12.0 examples; `commit` as a possible value, still refused by default; touches CONNECT RESET and USQ055.

- 2026-12-30 01:04 procobol-engineer: code, 8 tests, table and docs written; first run in the pool.
- 2026-12-30 01:19 procobol-engineer: 06cf0fd95. With PostgreSQL 80 odbc tests green; Java sql 495/495; no warnings; precheck red only by faults of the base (below).
- 2026-12-30 01:29 procobol-engineer: review 1 answered in c9f8cda18 (and b9a476007, the page of ROLLBACK in OES-056), ready for the second reading:
  1. ended_connections selects by Open::connection, for each connection the loop ended; step 5 of the design corrected; ODD-032, ODD-033 with a test for DISCONNECT and CONNECT RESET.
  2. CLOSE and GET NEXT RESULT SET after DISCONNECT and CONNECT RESET, with ANSI92ENTRY and without: ODD-034 with its test.
  3. PostgreSQL 82/82, Java sql 497/497, manual_pages 3/3; design_cases red only by PHV-405 and PHV-407 of the base.
  4. Affected: nothing beyond the first commit; CLOSE after CONNECT RESET is refused again as on main. DESCRIBE CURSOR goes on.
- 2026-12-30 02:20 procobol-engineer: 2252d1dd4, ODD-012 and ODD-022 say what is only read.

## Time
- 2026-12-30 01:03 → 01:19 procobol-engineer

## Result
- 06cf0fd95 on odbc298. DISCONNECT through ODBC with a name, a host variable, ALL, CURRENT, no operand; FETCH, CLOSE, GET NEXT RESULT SET go by the connection of the cursor. USQ055, USQ058 texts.
- Affected: programs which stopped at DISCONNECT go on, or stop with USQ058 (open changes) or USQ130 (a later statement without a connection). After CONNECT RESET of the current connection, FETCH/CLOSE/GET NEXT RESULT SET of a cursor at another one run. CONNECT RESET with ANSI92ENTRY and AUTOCOMMIT: FETCH is -19519, not a stop.
- Rows of the passed design changed while coding: ODD-023 (cannot be reached: SET AUTOCOMMIT is refused through ODBC); ODD-021, 022, 024 (a host variable is NULL only by its indicator). ODD-009, 012, 022: "nothing closed before the refusal" is seen only in the code.

## Notes for others
- Red on odbc298 from its base: design_cases PHV-405, PHV-407 twice (T0913); unspecified: UAR020 is asked for nowhere (T1133).
- By reading, not tested: SET CONNECTION and CONNECT with `:H:I` may say "is not one of the statement".
- Labels of ODC-026 and ODC-059 in openesql-describe-cursor.tsv (T0739) corrected to (VCM 12.0 en).

## Review 1 (RETURN)

**T0739 C, DESCRIBE CURSOR: RETURN. T1153, DISCONNECT: RETURN.** Checked by reading only (pages, code, psqlODBC source on `main`); nothing was run. `to_odbc.rs`, `driver.rs` and `connections.rs` are under `/home/demo/Workspaces/koopa-rs-t0739-describe/crates/cobaltite-description/src/sql/`.
**T0739 C** (`design/openesql-describe-cursor.md`)
1. Certain result refused: declared NUMERIC(28+, s) need not be refused (ODC-053). `getNumericColumnSizeX` returns the declared precision before it looks at UnknownSizes; with UnknownSizes=1 only an undeclared column gives 0. The driver takes this per connection: SQLSetConnectAttr 65542 (`SQL_ATTR_PGOPT_UNKNOWNSIZES`, also in REL-16_00_0000). Read it, set 1, describe, restore; or rule this out with a reason. A trial on PostgreSQL has to confirm it. The CAST "below 28" is also no remedy for values that need more digits.
2. Unknown passes without a word: with UnknownSizes=2 an undeclared NUMERIC gives the precision and scale of the rows read so far, with no USQ074 (listed only under "Known limits"). The method of 1 settles this too.
3. Two answers to one question: the cursor is at A and the current connection B has ended. With answers it is described (ODC-027); through ODBC it is USQ130 (ODC-060), though the design says the statement goes to the cursor's connection and its handle is there. Let `at_its_cursor()` decide at the ODBC gate as well, or give the reason. FETCH has the same split today.
4. Missing rows: through ODBC with AUTOCOMMIT (OPEN itself marks the cursor, so every DESCRIBE CURSOR is refused; the guide must say so); and, both ways, after DISCONNECT or CONNECT RESET of the cursor's connection while another one is current.
**T1153** (`design/openesql-odbc-disconnect.md`)
1. "No point after a statement which failed" (The points, ODD-014) is not true in general. After a query in the same transaction, an INSERT that fails on a duplicate key already has a transaction id; the savepoint rollback keeps it, so `txid_current_if_assigned` answers and USQ058 is asked (PostgreSQL's rules, not run). The row must name the error: one row for a conversion error (0), one for a duplicate key (the point, "wrote or locked rows").
2. Step 5 leaves a guess: do cursors that already have `ended_by` get DISCONNECT and `closed = true`? Today's code skips them (`to_odbc.rs`, `ended_by.is_none()`); the answers overwrite them (`connection_ends`). It shows with AUTOCOMMIT and ANSI92ENTRY: FETCH after DISCONNECT is -19519 or a refusal. The page closes "all cursors". Decide, add the row, and correct "CONNECT RESET does what it does now" if that changes. Also missing: FETCH of a cursor at A after DISCONNECT of the current B (next row with answers, OES-011; USQ130 through ODBC).
3. Guide: the design's list omits `openesql.md:590` (USQ131 names only CONNECT RESET).
**In order:** the cited pages say what the rows claim, where opened (not hqm's -19519, the 10.0 release notes or obl). The OPEN text (`other` plus AT) fits `find_answer`; DISCONNECT's four operands, its place above the gate, and USQ058 for COMMIT, ROLLBACK, AUTOCOMMIT and nothing changed are right. T0913 fits (`Query::Text { text, .. }`; its new field is None for OpenESQL), and T1102 does not collide. The evidence of `t1153-disconnect` must be joined before the code. Size is fine; apart from the points above a coder need not guess.
**Outside the task:** through ODBC the session does not follow the current connection (`connections_after` is skipped), so by reading COMMIT at B also marks the cursors of A as closed, and FETCH of them is refused, or -19519 with ANSI92ENTRY. DESCRIBE CURSOR would then say "which COMMIT closed", which is false.

## Review 2 (RETURN)

Read only, nothing run. Compared: both commits, the design and case tables, the driver, and pages iij, vky, gmp and pih.

**T1164 (392276e28): PASS.** `connection_at` takes the driver's connection both at OPEN and at COMMIT/ROLLBACK; OES-056 and the guide in 3 languages are tested. The page gmp1742952484448 (ROLLBACK), which the design gate asked for, is only an uncommitted edit of `opentp1-openesql.tsv` in the worktree, beside another task's trial code in `driver.rs`. Commit that line alone.

**T1153 (06cf0fd95): RETURN, to the design (step 5) and the code. Small.**
1. Confirmed by reading: `to_odbc.rs:1490` (`theirs`) misses a cursor that the driver has already dropped. `Driver::opened` closes the old cursor before it executes (`driver.rs:749`), so a second OPEN that fails leaves the session's entry open without a driver cursor.
   - Default options: OPEN C1 at A, OPEN C1 again fails (e.g. 22P02), CONNECT B, DISCONNECT A or CONNECT RESET of A, CLOSE C1. SQLCODE is 0; before this commit, CLOSE after CONNECT RESET was refused.
   - AUTOCOMMIT with ANSI92ENTRY, same order: FETCH C1 stops the run. The answers give -19519, as ODD-029 says.
   - The design says `Open::connection` is not asked; since T1164 it is right. Select by it (or also take entries without a driver cursor), and add a row and a test for both cases.
2. Test missing: the guide (`openesql.md:463`, zh, ja) says CLOSE of a cursor whose connection ended is refused. Through ODBC only FETCH is tested; CLOSE and GET NEXT RESULT SET are tested only for never-opened cursors, for a surviving connection and for CLOSE under AUTOCOMMIT. Add both after DISCONNECT and CONNECT RESET.

**Your questions:** ODD-021 to 024 are right: NULL comes only from the indicator, and SET AUTOCOMMIT is refused through ODBC, so ODD-023 cannot be reached. ODD-009, 012, 022: the refusal returns before the first `disconnect`, and the message "connections A, B" shows both were still there when asked. A direct test needs a stub of the `Odbc` trait (35 methods); I do not ask for it.
**No other finding:** ALL, CURRENT, DEFAULT and names; WITH HOLD; -19701/-19702; USQ055, 058, 130 at the default and another level; compatibility rows. After a driver error the handle stays listed and `Drop` frees it.
- 2026-12-30 03:13 pm: pushed with the first part of batch 297 (6a6b5bda6).
