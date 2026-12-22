---
id: T0234
title: "OpenESQL remaining options: BEHAVIOR=UNOPTIMIZED, AUTOCOMMIT, ESQLVERSION=2.0, TRANSACTION=AUTO (GEN-SQLCA split to T0237)"
owner: procobol-engineer
priority: medium
size: L
estimate_h: 3.6
actual_min: 40
progress: 100
started: 2026-12-23 01:08
state: merged
worktree: ../koopa-rs-t0234-openesql-remaining
branch: t0234-openesql-remaining
depends: [T0229, T0231]
claims: [crates/cobaltite-rules/src/options.rs (OpenESQL part), crates/cobaltite-semantics (generated SQLCA)]
evidence: T0200 audit items #40 #47 #49 #51 #59; search records in docs/evidence.md (T0229)
commits: [eeb16c43a]
updated: 2026-12-23 01:53
---

## Brief

Split from T0229 (its author sized the rest at 4–5 h). Implement or refuse with page IDs: GEN-SQLCA (generated SQLCA in the data division: a semantics change), BEHAVIOR=UNOPTIMIZED, AUTOCOMMIT, ESQLVERSION=2.0, TRANSACTION=AUTO. Split further before dispatch if more than one area. Start after T0229 is merged.

## Time
- 2026-12-23 01:08 → 01:23 procobol-engineer (15 min)
- 2026-12-23 01:24 → 01:33 reviewer (9 min)
- 2026-12-23 01:33 → 01:37 procobol-engineer (4 min)
- 2026-12-23 01:38 → 01:44 reviewer (6 min)
- 2026-12-23 01:40 → 01:41 procobol-engineer (1 min; local clock, behind the reviewer line)
- 2026-12-23 01:48 → 01:53 procobol-engineer (5 min)

## Log

- 2026-12-22 pm: created from T0229 Open.
- 2026-12-23 01:08 procobol-engineer: started; read README, T0229 Result, T0200 rows #40 #47 #49 #51 #59.

- 2026-12-23 01:12 procobol-engineer: pages read (ED 11.0 ja HRDBRHSQLO06, HRDBRHSQLO0K, HRDBRHSQLO08, HRDBRHSQLO05, HRDBRHESQL0Y, GUID-89019343, GUID-A6D23CA1, GUID-773F494B; ED 7.0 en GUID-F3AFCCF2; ED 2.3 ja GUID-643BE97C, GUID-F83D3B45). Plan:
  - (A) BEHAVIOR=UNOPTIMIZED accepted: OpenEsqlOptions.unoptimized; CLOSE_ON_COMMIT/ROLLBACK ignored, cursors stay open after COMMIT/ROLLBACK (GUID-A6D23CA1, GUID-773F494B); cursors not explicitly read only scroll (HRDBRHSQLO08, GUID-643BE97C); explicit FOR READ ONLY: whether it scrolls not stated -> scroll FETCH refused; primitives after UNOPTIMIZED refused (no column in the HRDBRHSQLO08 tables); ANSI92ENTRY with UNOPTIMIZED refused (conflicting close rules); SET SCROLLOPTION / SET CURSORTYPE refused under UNOPTIMIZED (HRDBRHESQL0Y: they take effect only then and change at run time whether later cursors scroll, which the IR fixes at DECLARE).
  - (B) AUTOCOMMIT, TRANSACTION=AUTO, ESQLVERSION=2.0 (= AUTOCOMMIT + CURSORCASE; its SET CONCURRENCY/SCROLLOPTION defaults matter only under UNOPTIMIZED, where KEYSET also scrolls) accepted; SET AUTOCOMMIT ON/OFF and BEGIN TRAN tracked per database in the description session (Rust sql.rs + Java CobolSql.java); in autocommit mode outside BEGIN TRAN each statement commits, and whether that closes the open cursors no page tells -> open cursors are marked (ended_by) so a FETCH needs its own answer, as after COMMIT today. SET AUTOCOMMIT ON then executes too (IR refusal removed).
  - (C) GEN-SQLCA: separable (semantics names like hirdb.rs + IR area like hirdb_area + Java), overlaps T0159 semantics files; proposed as its own task, refusal kept. Order: A, B, docs, then hand over.
- 2026-12-23 01:16 procobol-engineer: code written (uncompiled): options.rs (unoptimized/autocommit/transaction_auto, SqlOption::Unoptimized/Autocommit/TransactionAuto, ESQLVERSION=2.0 = AUTOCOMMIT+CURSORCASE, primitives after UNOPTIMIZED and ANSI92ENTRY+UNOPTIMIZED refused), ir/sql.rs (SET AUTOCOMMIT ON executes; SET SCROLLOPTION refused under UNOPTIMIZED), description sql.rs + Java CobolSql.java (UNOPTIMIZED keeps cursors open; autocommit state per database, BEGIN TRAN, marking open cursors). A [database] with connect is already refused for OpenESQL (to_database.rs:19), so no extra check. Progress 45% (code of A and B; tests, docs left).
- 2026-12-23 01:23 procobol-engineer: tests written in crates/cobaltite-interp/tests/sql/cases.rs (new behavior_unoptimized_guid_643be97c_a6d23ca1_773f494b, autocommit_hrdbrhsqlo06_guid_89019343_hrdbrhsqlo0k; old refusals removed from behavior_of_open_esql, sql_directive_of_micro_focus, other_options_of_open_esql and the SET AUTOCOMMIT ON case of the refusals test). Java runs the same cases (cobaltite-java tests/sql.rs includes cases.rs). Docs en/zh/ja: input.md (OpenESQL options), compatibility-notes.md note 19, evidence.md (T0234 record). Nothing compiled (box not for this task). Progress 80% = A+B code, tests, docs written; EC2 run and fixes left.

- 2026-12-23 01:32 reviewer (pre-review, uncommitted diff, nothing compiled): changes needed (1 bug), rest plausible.
  - BUG description/src/sql.rs:2266-2299 + CobolSql.java:4775-4810: autocommit/begun state keyed by AT name only and never reset. OpenESQL multi-connection (CONNECT ... AS, SET CONNECTION, accepted in statements_of_open_esql) and reconnects share one key None. Fails: `$SET SQL(AUTOCOMMIT)`; CONNECT AS A; CONNECT AS B; SET AUTOCOMMIT OFF; SET CONNECTION A; OPEN C1; FETCH C1 -> executed from rows though A autocommits (HRDBRHSQLO06: SET AUTOCOMMIT is per connection). Same after SET AUTOCOMMIT OFF; DISCONNECT; CONNECT (new connection starts from the directive). Fix: reset on CONNECT/DISCONNECT and track per current connection, or refuse SET CONNECTION / a further CONNECT while autocommit state differs from the directive; tests in cases.rs (Java picks them up).
  - Doubt: SET CONCURRENCY READONLY under UNOPTIMIZED (HRDBRHESQL0V needs UNOPTIMIZED) makes later cursors read only, the same unsettled case as FOR READ ONLY, but they still scroll (options.rs cursor_scrolls ignores it); refuse it like SET SCROLLOPTION (ir/sql.rs:287). HRDBRHESQL0Y also says the default scroll option is FORWARD when the driver has no DYNAMIC: UNOPTIMIZED scrolling is driver-dependent; at least say so in input.md.
  - Doubt (over-refusal, not wrong): with UNOPTIMIZED, CLOSE_ON_COMMIT=NO or WITH HOLD, GUID-A6D23CA1 keeps cursors open after COMMIT, yet the autocommit commit still marks them. Defensible (no page says the autocommit commit is a COMMIT); say so in the comment.
  - Doubt: re-OPEN / CLOSE of a cursor marked by autocommit proceeds as if closed (sql.rs:1982: ended_by Some skips the CHECKDUPCURSOR -19516; CLOSE falls to other-sql). Same pattern as after COMMIT, pre-existing.
  - Doubt: ESQLVERSION=2.0 then ESQLVERSION=3.0 keeps AUTOCOMMIT and CURSORCASE (options.rs ESQLVERSION arm); the page only says 2.0 sets them; untested.
  - Doubt: test comment "Without UNOPTIMIZED SET SCROLLOPTION changes nothing (HRDBRHESQL0Y)" in behavior_unoptimized_*: the page says BEHAVIOR must be UNOPTIMIZED (依存関係), not that it is a no-op otherwise; reword.
  - Checked OK: SET AUTOCOMMIT = OFF parses as SET + unknown (SQL.kg setStatement, openEsqlSetting has no '='), words() splits '=' so detection works; BEGIN TRAN[SACTION] [name] grammar SQL.kg:2345 and reaches the post-processing; OpenEsqlOptions is serde, Java reads the 3 new fields; Rust/Java rules equal (closes, commitsEach, autocommits, FETCH message text); Pro*COBOL gated by s.open_esql; refused_in_open_esql has one call site; no stale refusal tests elsewhere; docs en/zh/ja synced, CJK spacing fine; compatibility.md unchanged is right; todo.md has no entries for these. Compile risk: none spotted.
- 2026-12-23 01:37 procobol-engineer: pre-review fixes (uncompiled):
  - 1 (bug): autocommit/begun keyed by connection: AT name, else the current connection (Session::connection; Some(None) = unnamed, None = chosen by a host variable). CONNECT [AS name] starts a connection at the directive's mode (its entries removed), SET CONNECTION chooses, DISCONNECT [CURRENT|ALL|DEFAULT|name] and CONNECT RESET [ALL|name] end. Refused before execution: CONNECT/SET CONNECTION/DISCONNECT with a host variable once any connection has its own mode; SET AUTOCOMMIT/BEGIN TRAN while the current connection was chosen by a host variable. Rust sql.rs (Change/Disconnected, connection_change, connection_key, autocommit_refused) and Java CobolSql.java (ConnectionChange, connectionChange, connectionKey, autocommitRefused) alike. Test autocommit_per_connection_hrdbrhsqlo06 (reviewer's two sequences, DISCONNECT ALL + CONNECT without AS, two host-variable refusals).
  - 2a: SET CONCURRENCY READONLY refused under UNOPTIMIZED (ir/sql.rs, HRDBRHESQL0V), tested; input.md en/zh/ja: scrolling under UNOPTIMIZED rests on the default DYNAMIC, FORWARD if the driver lacks it (HRDBRHESQL0Y), READONLY if it lacks LOCKCC (HRDBRHESQL0V).
  - 3b: comment in autocommits (Rust, Java): all open cursors are marked, held ones and those of other connections too; a mark only asks for the next FETCH's answer, so more refusals, never a wrong row.
  - 4c: confirmed: a marked cursor's re-OPEN (also with CHECKDUPCURSOR) and CLOSE go by their answers, as after COMMIT (answered(): -19516 only for ended_by None). Test autocommit_reopen_and_close_hrdbrhsqlo06_hrdbrhsqlo0a.
  - 5d: HRDBRHSQLO0K tells what each value sets (2.0: AUTOCOMMIT, CURSORCASE; 1.0 nothing; 3.0 SET CONCURRENCY/SCROLLOPTION defaults; 3.1 messages), not whether a later value takes 2.0's back: another ESQLVERSION after 2.0 is refused (OpenEsqlOptions.esql_version_2, SqlOption::EsqlVersion2); 3.0 then 2.0 = AUTOCOMMIT. Tested in autocommit_hrdbrhsqlo06_guid_89019343_hrdbrhsqlo0k.
  - 6e: test comment reworded to the 依存関係 of HRDBRHESQL0Y/HRDBRHESQL0V; SET SCROLLOPTION and SET CONCURRENCY READONLY without UNOPTIMIZED executed with other-sql.
  - Progress 85%: all review points written; EC2 run left. Same EC2 command as in Result.
- 2026-12-23 01:44 reviewer (delta re-review, read-only, nothing compiled): pass with one change. (1) per-connection mode: Rust sql.rs connection_change/autocommits and Java connectionChange/autocommits agree case by case (CONNECT [AS], SET CONNECTION, DISCONNECT CURRENT/ALL/DEFAULT/name, CONNECT RESET, host refusals); autocommit_per_connection_hrdbrhsqlo06 covers both reviewer sequences. CHANGE: CONNECT ... AT name USING ... (SQL.kg connectStatement atDatabase, taken as the statement's AT for OpenESQL, ir/sql.rs:1772) is seen as Connect(Some(None)): AT A SET AUTOCOMMIT OFF; DISCONNECT A; CONNECT :U IDENTIFIED BY :P AT A USING :D; cursor declared AT A -> FETCH from rows though the new A starts in the directive's mode, and the unnamed connection is wrongly made current. Fix both sides: Connect key = AS name, else AT name (self.at / this.at), else unnamed; add the case to the test. (2) KNOWN_NOT = new String(...) compared by ==: safe (keys come from connectionName or session.connection, never that object); javac -Xlint has no lint for it. (3) SET CONCURRENCY READONLY refusal + test cases.rs:4642/4651 + input.md en/zh/ja OK. (4) ESQLVERSION after 2.0 refused, tested cases.rs:4697-4699, matches HRDBRHSQLO0K. (5) no compile errors spotted (key moves sit in returning branches; OpenEsqlOptions is Copy; records/arrow switch already used).

- 2026-12-23 01:40 procobol-engineer: delta fix: CONNECT without AS but with AT (Pro*COBOL form) is Change::ConnectAt / kind "ConnectAt": its connection is the AT name (self.at / this.at, resolved also for a host variable); its entries are removed, the current connection is not changed. Rust connection_change + autocommits, Java connectionChange + autocommits. Reviewer's sequence added to autocommit_per_connection_hrdbrhsqlo06. Uncompiled.

- 2026-12-23 01:41 procobol-engineer: added to autocommit_per_connection_hrdbrhsqlo06 the sequence CONNECT AS B; SET CONNECTION B; SET AUTOCOMMIT OFF; CONNECT :NAME IDENTIFIED BY :Q AT A USING :Q; cursor without AT -> fetched from the rows (fails without ConnectAt: the AT CONNECT used to become an unnamed current connection in autocommit mode). Under 1 min, counted in the 01:40-01:41 session.

- 2026-12-23 01:53 procobol-engineer: EC2: check --workspace --tests 0 warnings first try. autocommit_per_connection_hrdbrhsqlo06 failed (Rust and Java): wrong guess in the test, a cursor declared AT A needs its answer as "AT A SELECT A FROM T" (find_answer puts AT before the text); added that answer. Then interp --test sql 125/125, java --test sql 127/127, rules --lib options 40/40, manual_pages 2/2, check 0 warnings. target/tmp removed. Committed eeb16c43a in t0234-openesql-remaining (14 files). Progress 100% of the narrowed scope (GEN-SQLCA proposed as its own task).

## Result

Committed eeb16c43a in t0234-openesql-remaining, green on EC2 (counts in Log 2026-12-23 01:53). The text below was written before the run; the only change since is the AT answer in autocommit_per_connection_hrdbrhsqlo06.


Uncommitted in worktree koopa-rs-t0234-openesql-remaining (14 files), nothing compiled yet; pre-review points 1 and a-e done (Log 2026-12-23 01:37).

Done (A, B of the plan):
- BEHAVIOR=UNOPTIMIZED accepted: cursors not declared read only scroll; COMMIT/ROLLBACK keep cursors open whatever CLOSE_ON_COMMIT/ROLLBACK say. Refused with it: scrolling FETCH of a FOR READ ONLY cursor, primitive directives, ANSI92ENTRY, SET SCROLLOPTION (HRDBRHSQLO08, GUID-643BE97C, GUID-F83D3B45, GUID-A6D23CA1, GUID-773F494B, HRDBRHSQLO05, HRDBRHESQL0Y).
- AUTOCOMMIT, TRANSACTION=AUTO, ESQLVERSION=2.0 (also CURSORCASE) accepted; SET AUTOCOMMIT ON now executes. Autocommit state per database in the description session (Rust sql.rs and Java CobolSql.java): SET AUTOCOMMIT ON/OFF overrides, BEGIN TRAN/TRANSACTION starts a transaction until COMMIT/ROLLBACK; in autocommit mode each other statement marks the open cursors ended_by "the commit of autocommit mode", so a FETCH needs its own answer (HRDBRHSQLO06, GUID-89019343, HRDBRHSQLO0K). [database] with connect is already refused for OpenESQL (to_database.rs:19).
- GEN-SQLCA not done: refusal kept (see Notes).
- Files: crates/cobaltite-rules/src/options.rs, crates/cobaltite-ir/src/sql.rs, crates/cobaltite-description/src/sql.rs, crates/cobaltite-java/src/CobolSql.java, crates/cobaltite-interp/tests/sql/cases.rs, docs/{,zh/,ja/}{input,compatibility-notes,evidence}.md. compatibility.md version table: no cell change (OpenESQL row stays ✔ ¹⁹; note 19 updated).

EC2 command:
- ec2.sh t0234-openesql-remaining 'F="test result|FAILED|panicked|error:|overflow|signal"; cargo test --locked --no-fail-fast -p cobaltite-interp --test sql 2>&1 | grep -E "$F"; cargo test --locked --no-fail-fast -p cobaltite-java --test sql 2>&1 | grep -E "$F"; cargo test --locked --no-fail-fast -p cobaltite-rules --lib options 2>&1 | grep -E "$F"; cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages 2>&1 | grep -E "$F"; cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'

Risks to look at: name of the interp SQL test binary (assumed --test sql); "SET AUTOCOMMIT = OFF" parsing (ON is detected by ends_with("ON") on the words after the 2nd); whether DECLARE and BEGIN TRAN go through the post-processing of Executing::sql; javac warnings; manual_pages (the cited pages are in the doc comments of the two new tests).

## Notes for others
- 2026-12-23 01:23 procobol-engineer → pm: GEN-SQLCA (#51) should be its own task: a generated OpenESQL SQLCA (layout of HRDBRHESQL15) when the program defines none of SQLCA/SQLCODE/SQLSTATE needs semantics name resolution as for HiRDB (hirdb.rs, resolve.rs AddedSqlca), an IR area like hirdb_area, and Java; resolve.rs is in T0159's area. GUID-F3AFCCF2 also says "If SQLCODE is defined in the application, the generated copybook defines SQLCODE", which clashes with COBES0003 and needs reading/decision. Estimate M (2-3 h), after T0159 merges.
- 2026-12-23 01:23 procobol-engineer → pm: touched outside claims (no running task claims them): crates/cobaltite-ir/src/sql.rs, crates/cobaltite-description/src/sql.rs, crates/cobaltite-java/src/CobolSql.java, crates/cobaltite-interp/tests/sql/cases.rs, docs input/compatibility-notes/evidence (en/zh/ja). No semantics change.
- 2026-12-23 pm: dispatched (box down for this task; write uncommitted, pre-review, test in the next round).
- 2026-12-23 pm: GEN-SQLCA split to T0237 (author: semantics resolve.rs + IR + Java, 2-3 h). Pre-review dispatched.
- 2026-12-23 pm: eeb16c43a verified; post-review changes reviewed (AT CONNECT) plus one test answer. ready-to-merge, batch 207.
- 2026-12-23 02:05 merge: batch 207 green (check 0 warnings; 212 binaries 2688/2688; golden full ok; NIST Java 380/383/382, compiled 392/403/403); main b99fbe563 pushed.
