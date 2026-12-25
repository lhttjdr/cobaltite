---
id: T0509
title: "OpenESQL: no-row UPDATE/DELETE marks connection dirty; side-effect SELECT; CONNECT RESET with uncommitted; small open items"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 29
progress: 100
started: 2026-12-25 13:16
updated: 2026-12-25 13:45
finished: 2026-12-25 13:45
commits: [1fc08a9c4]
state: merged
worktree: ../koopa-rs-t0509-openesql-dirty-flag
branch: t0509-openesql-dirty-flag
depends: T0144
claims: crates/cobaltite-description sql/odbc + to_odbc.rs, cobaltite-interp sql (OpenESQL), tests, docs/using/input/openesql.md, compatibility README
---

## Brief

T05090
Find the OpenESQL pages first (VC 12.0 / 11.0 ja; SE 4.0 SP2), cite them in tests. Run through ODBC against PostgreSQL (tools/odbc-test.sh). Java: refuse as "not in Java yet" before running (T0514 ports it). Every refusal added: list it in Result with the test that reaches it. Docs en/zh/ja; compatibility table.

## Time
- 2026-12-25 13:16 → 13:45 runtime-engineer (29 min)

## Log

- 2026-12-25 pm: created by splitting T0498 (OpenESQL part 2).
- 2026-12-25 13:17 runtime-engineer: started; read brief, T0144 Result round 3, T0498 log.
- 2026-12-25 13:38 runtime-engineer: pages searched: CONNECT bcj1764777205979, DISCONNECT iij1742952484981/HRDBRHESQL0D/rhesql0d, nbj1742952474252, SE 4.0 SP2 dbesql/dbembe silent on RESET with open transaction -> USQ058; -19701/-19702 two texts in every version (hqm1742952528237, SE 2.0-5.1, VC 3.0-10.0) -> USQ059.
- 2026-12-25 13:38 runtime-engineer: code: driver tracks touched connections (Maybe/Surely), PostgreSQL asked via txid_current_if_assigned (no-row UPDATE/DELETE and reads = no change, side-effect SELECT = change), other kinds Maybe -> USQ055 with 'may have changed' text; CONNECT RESET checks changes before any disconnect (USQ058, unguaranteed rolls back first); USQ059 in own_code when SQLERRM read; SQL_NO_TOTAL via got() helper. First EC2 run: 14/16 interp odbc ok (2 used take_reached instead of interp reached(), fixed), description 10/10, docs table test failed (rows added since). progress 70 (code+tests+docs written, rerun pending).
- 2026-12-25 13:45 runtime-engineer: rerun green (odbc 10/10 + 16/16, rules 8+20+3, java 2+3+17); HRDBRHESQL17 exemption dropped, Unspecified.java regenerated; committed 1fc08a9c4; EC2 line removed. progress 100 (all brief items done, tests green).
- 2026-12-25 15:08 merge agent: merged in batch 261 (merge-20261225j with T0509 1fc08a9c4 and T0499 67c896be3); full-merge4 green first run (260 binaries 3529/0, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 107, mq 21, 0 warnings); main e293fbb5e pushed.

## Result
Commit 1fc08a9c4 on t0509-openesql-dirty-flag (from main fef5e85fd).

Done:
- Main defect fixed: the driver records which connections ran statements without autocommit (Maybe), and to_odbc marks definitions and INSERT/UPDATE/DELETE that changed rows (Surely). For PostgreSQL the driver asks the server (txid_current_if_assigned): no-row UPDATE/DELETE and plain reads are not changes, so the run ends without USQ055; a SELECT of a function that writes is a change and reaches USQ055. Kinds that cannot be asked (sqlserver/mysql/db2): every statement since the last COMMIT/ROLLBACK may have changed rows, so USQ055 with a "may have changed" message.
- CONNECT RESET with uncommitted changes: new point USQ058 (MF, refuse; unguaranteed = rollback first). Checked for all connections before any is disconnected. Driver.disconnect rolls back a touched connection first.
- -19701/-19702 texts: new point USQ059 (MF, refuse; unguaranteed = by-statement), only when the program reads SQLERRM/SQLERRML/SQLERRMC/SQLCA.
- SQL_NO_TOTAL: got() helper in driver.rs: NO_TOTAL+SUCCESS_WITH_INFO = full buffer, more to come; NO_TOTAL+SUCCESS = up to NUL; another negative length is refused (internal-error style, the driver's fault).
- Shared code changed: Odbc trait (pending() replaced by changed()/changes(); open() passes the server). Callers: sql.rs odbc_ends, to_odbc.rs (execute, CONNECT RESET); the only impl is driver.rs. No other users.

Refusals added and the tests that reach them:
- USQ058 at to_odbc.rs odbc_connect (Connect::Reset): connect_reset_with_changes_through_odbc_usq058 (default refuses, unguaranteed rolls back, count shows the row is not committed, a no-row UPDATE then RESET is not the point).
- USQ059 at to_odbc.rs own_code: texts_of_minus_19701_and_19702_through_odbc_usq059 (-19701 without a DB; -19702 with PostgreSQL; both levels).
- USQ055 "may have changed" form at sql.rs odbc_ends: what_a_run_may_have_changed_through_odbc_usq055 (kind=db2 on the PostgreSQL DB; both levels; after COMMIT, not the point).
- SQLGetData negative length: lengths_of_sqlgetdata_with_sql_no_total (unit test; psqlODBC never gives one).
Other new tests: what_a_run_changed_through_odbc_usq055, a_failed_run_rolls_back_through_odbc_ibk1742952485065, warnings_of_select_into_through_odbc_fne1742952527671 (psqlODBC gives a RAISE WARNING as 01000, so SQLCODE +1), uncommitted_of_the_connections_odbc_usq055, connect_reset_and_connection_texts_of_openesql_bcj1764777205979_hqm1742952528237 (registry). All 6 new interp tests are in Java NOT_YET (Java refuses ODBC kinds before running, already tested by java_refuses_openesql_through_odbc_bcj1764777205979).

Tests (EC2): cargo check --workspace --tests: no warnings. tools/odbc-test.sh: description 10/10, interp sql odbc 16/16. cobaltite-rules unspecified_sql 8/8, unspecified 20/20, manual_pages 3/3. cobaltite-java unspecified 2/2, descriptions 3/3, sql (not_yet_are_tests + odbc filter) 17/17.

Docs (en/zh/ja): using/input/openesql.md, unspecified-behaviour.md (290 points, USQ 33, two rows and sections; inventory 542), evidence/sql.md (search records for USQ058, USQ059), dialects/compatibility/README.md note 19. unspecified-inventory.tsv +2 rows. Unspecified.java regenerated. manual_pages_exempt.tsv: HRDBRHESQL17 removed (now cited by the registry).

Merge note: USQ056 (T0455) and USQ057 (T0473) are reserved elsewhere; at the batch merge take the union in unspecified_sql.rs (count 33 + theirs, MF list, the exclusion list), sql.toml, Unspecified.java (regenerate), unspecified-behaviour.md table/counts and inventory.tsv.
Open: none of the brief. Not done: asking SQL Server/MySQL/Db2 what a transaction wrote (no real DB checks by decision); SELECT ... FOR UPDATE without COMMIT counts as a change on PostgreSQL (it gets a transaction id).

## Notes for others
- 2026-12-25 13:16 pm: dispatched (main fef5e85fd).
- 2026-12-25 13:46 pm: 1fc08a9c4 verified; review dispatched. Codes: USQ058, USQ059 taken here; T0508 told to use USQ060+.
- 2026-12-25 13:50 pm: review PASS (ab641324a96fae4c6). Merge: union with main (300 pts / USQ 31 / 542 rows) -> about 302 / USQ 33 / 544; regenerate Unspecified.java; set unspecified_sql.rs count + MF list. Behaviour change for batch notes: sqlserver/mysql/db2 reads without COMMIT now refuse at USQ055/USQ058 by default. Follow-up T0521.
- 2026-12-25 14:52 pm: batch 261 merge started (af68002ad98665759).
- 2026-12-25 15:09 pm: merged in batch 261 (main e293fbb5e), closed.
