---
id: T0539
title: "OpenESQL through ODBC: WHERE CURRENT OF, and cursors that scroll through BEHAVIOR (concurrency to the driver)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 2
actual_min: 60
progress: 100
updated: 2026-12-25 19:47
finished: 2026-12-25 19:06
commits: [83ddd4481, 2fdaafe2f, 60c2d2c1a]
state: merged
started: 2026-12-25 18:40
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0539-openesql-cursors
branch: t0539-openesql-cursors
depends: T0511
claims: crates/cobaltite-description sql/to_odbc.rs, odbc driver, ir cursor options
---

## Brief

Split from T0511 (tasks/T0511-openesql-cursors-connections.md, Result/Open). Implement WHERE CURRENT OF through ODBC (psqlODBC needs an updatable cursor: pass the concurrency from the BEHAVIOR directives), scrolling through BEHAVIOR for FOR UPDATE cursors, and SENSITIVE/INSENSITIVE, which are refused today. Points: ask the PM for a USQ code. Java refuses ODBC kinds before running (NOT_YET, T0514). Tests via tools/odbc-test.sh naming the page IDs; docs en/zh/ja. Start after T0511 is merged.

## Time
- 2026-12-25 18:40 → 19:06 runtime-engineer (26 min; one session 18:40-19:14 shared with T0554 and T0545 by share of work)
- 2026-12-25 19:15 → 19:22 reviewer (7 min)
- 2026-12-25 19:37 → 19:44 reviewer (7 min)
- 2026-12-25 19:43 → 19:47 reviewer (4 min)
- 2026-12-25 19:23 → 19:37 runtime-engineer (12 min; 2 min of the session to T0554)
- 2026-12-25 19:38 → 19:42 runtime-engineer (4 min)

## Log
- 2026-12-25 18:42 runtime-engineer: started in worktree koopa-rs-t0539-openesql-cursors (main 1b7641b8d + ledger); reading T0511 Result, to_odbc.rs, odbc.rs, driver.

- 2026-12-25 18:50 runtime-engineer: psqlODBC 16.00 probed with a C program on EC2: SQL_SCROLL_OPTIONS KEYSET|STATIC (no DYNAMIC), CONCURRENCY LOCK/VALUES -> 01S02 (ROWVER kept), SENSITIVITY HYC00, POSITIONED_STATEMENTS 0; WHERE CURRENT OF works only with UseDeclareFetch=1;Fetch=1 (server cursor named by SQLSetCursorName, PG folds unquoted names); updatable cursor FOR UPDATE -> FETCH 42601 (driver bug).
- 2026-12-25 18:55 runtime-engineer: pages: DECLARE CURSOR vrs1742952484075 (SCROLL/OPTIMISTIC pick a supported option), UPDATE/DELETE (Positioned) bmh1742952517431/fut1742952514698 (ODBC cursor name = COBOL name; switch to the cursor connection for the statement), FETCH wyi1742952484157 (same switch; answers note (b)), UPD_CURSOR/RO_CURSOR/UPD_CONCURRENCY BKDBDBESQL08F004-006 (standard ODBC types).
- 2026-12-25 19:08 runtime-engineer: implemented: rules CursorType/Concurrency kept from primitives; runtime Cursor updates/concurrency/written/sensitive; to_odbc opening() (type, concurrency, sensitivity, cursor name), positioned() at the cursor connection; driver open_as, scroll_options, optimistic, SQLSetCursorName. SCROLL/OPTIMISTIC with several options refused (point in T0545). Tests: odbc interp 27/27 (2 new: cursors_through_odbc_by_behavior_hrdbrhsqlo08, positioned_update_through_odbc_bmh1742952517431), interp sql 201/201, check workspace 0 warnings. Docs en/zh/ja openesql.md + compat note 19. progress 80 (code+tests+docs done; commit and remaining runs left).
- 2026-12-25 19:06 runtime-engineer: committed 83ddd4481 (check 0 warnings, odbc interp 27/27, interp sql 201/201, rules/ir/runtime green, java not_yet 1/1, manual_pages 3/3). State review.
- 2026-12-25 pm: split from T0511.
- 2026-12-25 19:22 reviewer: verdict CHANGES REQUIRED (83ddd4481, 9504a23a5). Must-fix: (1) mysql_definitions_on_the_paths_of_cursors_and_connections_usq055 (cases.rs:9275) has no 'odbc' in its name, so tools/odbc-test.sh (filter 'odbc', lines 32-33) never runs it, and plain runs skip it: rename (and its Java NOT_YET entry). (2) to_odbc.rs:499 `None => CursorType::Forward`: a cursor of a prepared statement (updatability unknown) opens forward/READ_ONLY with no attributes, though BEHAVIOR gives UPD_CURSOR/UPD_CONCURRENCY for 'SELECT .. FOR UPDATE' text or with ANSI/DEF_CURSOR=UPD; with T0539 a positioned UPDATE of it now runs where the same static cursor is refused (LOCK 01S02 on psqlODBC): decide from the prepared text at OPEN or refuse. (3) Untested values/claims: SQL Server default DYNAMIC (testable with kind=sqlserver over psqlODBC -> 01S02 at SQL_CURSOR_DYNAMIC), UPD_CURSOR=SCROLL/KEYSET/DYNAMIC/FORWARD and RO_CURSOR=SCROLL/FORWARD/DYNAMIC/KEYSET through ODBC, UPD_CONCURRENCY=LOCK, DECLARE LOCKCC/OPTIMISTIC/OPTCCVAL/READ ONLY; refusal 'WHERE CURRENT OF without a cursor name' (positioned) not reached by a test. (4) docs/todo.md:743 still lists 'cursors which scroll by BEHAVIOR or are SENSITIVE or INSENSITIVE, WHERE CURRENT OF' and the old cursor summary. (5) No docs/evidence/README.md record for the new 'no page says' refusals (concurrency without scroll option, ODBC cursor name with NOCURSORCASE, several scroll/optimistic options). OK: refusals tested at place with BEFORE-only output; several-options plain refusal acceptable as interim (USQ079, T0545); docs do not claim SCROLL/OPTIMISTIC with 0 options; en/zh/ja equal, CJK spacing fine; Java NOT_YET with reasons, ODBC kinds refused before run; LOCK/ROWVER/VALUES and BEHAVIOR defaults match HRDBRHSQLO08 (VC 8.0 en), BKDBDBESQL08F004-006, vrs1742952484075. Doubts: attribute order sensitivity->type->concurrency may let the driver change an earlier one silently (no SQLGetStmtAttr read-back); SQL Server RO_CURSOR default is 'FORWARD or IC_FH' in the table, code takes FORWARD.
- 2026-12-25 19:44 reviewer: re-review of 2fdaafe2f: earlier items 1-5 fixed (MySQL test renamed and under the odbc filter; prepared cursors by PREPARE text, Forward fallback gone; new test cursor_types_and_concurrencies_through_odbc_bkdbdbesql08f004 covers the values, SQL Server DYNAMIC and the SQL Server read-only refusal with BEFORE-only output, and the +1 for 01S02 at OPEN; todo.md and evidence updated; en/zh/ja equal). One must-fix: the read-back refusal (driver.rs:323-337) has no test, and openesql.md claims it. It is not internal (a driver causes it), so testing.md wants a test: pull the comparison of asked and read values into a pure fn and unit-test it in the description lib (odbc filter), or remove the claim and the code. Nits: the Ok arm of the new test (cases.rs:9331) checks only the start of out and ignores `result`, so a later refusal or error goes unseen; evidence/sql.md:820 is honest that the browser search is still open but should name T0547; evidence says SCROLL with one option is taken and none refused, neither tested (psqlODBC). Behaviour change: UNOPTIMIZED with a declared scroll option and no FOR clause is now refused (previously ran); same message and place as the tested prepared case, acceptable.
- 2026-12-25 19:47 reviewer: re-review of 60c2d2c1a: PASS. kept_as_asked, scroll_option_of and optimistic_of are pure fns with unit tests (attributes_read_back_through_odbc_vrs1742952484075, scroll_and_optimistic_options_through_odbc_vrs1742952484075; names match the odbc filter) covering kept/changed (full message)/unreadable and one/none/several; wiring in executed_as and scroll_choice/optimistic_choice is a plain pass-through, acceptable as the place no psqlODBC program reaches. Ok arm now checks the whole output and Ok(0). Evidence names T0547; en/zh/ja cite both tests. Nothing left from the review.
- 2026-12-25 19:37 runtime-engineer: review fixes committed 2fdaafe2f. (2) cursors over prepared statements take updatability from the prepared text at OPEN (updatability_of, literals skipped), behave as static ones (prepared FOR UPDATE refused at LOCK like the static one; UNOPTIMIZED with non-read-only text refused); (3) new test cursor_types_and_concurrencies_through_odbc_bkdbdbesql08f004: UPD_CURSOR SCROLL/KEYSET/DYNAMIC/FORWARD/STATIC+LOCK, RO_CURSOR SCROLL/FORWARD/DYNAMIC/KEYSET, DECLARE LOCKCC/OPTIMISTIC/OPTCCVAL/READ ONLY, sqlserver DYNAMIC default (01S02 refused), prepared cases, literal CURRENT OF; the refusal WHERE CURRENT OF without a cursor name was unreachable as a refusal (no name = not positioned) and is removed: such text goes to the driver as written; SQL Server RO default FORWARD or IC_FH now refused (MARS not in the description); attributes read back by SQLGetStmtAttr, a change refused (not reachable with psqlODBC, which reports 01S02 at set; commented); KEYSET/FORWARD+OPTCC give OPEN SQLCODE +1 (driver 01S02 at execute). (4) todo.md:743 updated (todo is English only). (5) docs/evidence/sql.md en/zh/ja section OpenESQL cursor options (5 points); browser web search not yet done for them. openesql.md en/zh/ja updated. Tests EC2: check --workspace --tests 0 warnings; odbc-test.sh desc lib 13/13, interp 29/29 (incl. renamed mysql test and new test); interp --test sql 203/203; java sql not_yet 1/1; manual_pages 3/3; description lib to_odbc 1/1.
- 2026-12-25 19:42 runtime-engineer: re-review fix committed 60c2d2c1a: read-back comparison as kept_as_asked (driver.rs) with unit test attributes_read_back_through_odbc_vrs1742952484075 (all kept ok, changed and unreadable refused with name); SCROLL/OPTIMISTIC choice as scroll_option_of/optimistic_of (to_odbc.rs) with unit test scroll_and_optimistic_options_through_odbc_vrs1742952484075 (one taken, none and several refused); cases.rs Ok arm asserts whole output and Ok(0); evidence sql.md en/zh/ja names T0547 and the unit tests; openesql.md cites the read-back test. EC2: check --workspace --tests and description/interp with odbc feature 0 warnings; odbc-test.sh desc lib 15/15, interp 29/29; manual_pages 3/3.

## Result
Commit 83ddd4481 on t0539-openesql-cursors (from main 1b7641b8d).
Done:
- OPEN through ODBC asks the driver for type (DECLARE scroll option, else UPD_CURSOR/RO_CURSOR of BEHAVIOR, default KEYSET (DYNAMIC on SQL Server)/FORWARD: HRDBRHSQLO08, BKDBDBESQL08F004/F006), concurrency (DECLARE, else UPD_CONCURRENCY for updatable cursors, default LOCK: BKDBDBESQL08F005; OPTIMISTIC = the optimistic one the driver has), SENSITIVE/INSENSITIVE (SQL_ATTR_CURSOR_SENSITIVITY), and sets the ODBC cursor name to the COBOL name (bmh1742952517431).
- Positioned UPDATE/DELETE as written, at the cursor's connection for the statement only (bmh1742952517431, fut1742952514698). Note (b) answered by FETCH wyi1742952484157 ("switches to the connection associated with the DECLARE CURSOR statement ... for the duration of the statement"); CLOSE closes the ODBC statement of that connection. No point needed.
- Refusals and the tests reaching them (all before the driver runs the statement, nothing printed after 'BEFORE'): driver changes/does not take an attribute (01S02/HYC00: DYNAMIC, LOCK, OPTCCVAL, SENSITIVE, INSENSITIVE) in scrollable_cursors_through_odbc_wyi1742952484157 and cursors_through_odbc_by_behavior_hrdbrhsqlo08; SCROLL with several supported options (same scroll test); RO_CURSOR=FF/IC_FH, FASTFORWARD, LOCK without scroll option, UNOPTIMIZED scrolling (behavior test); positioned on a cursor not open, lower-case name with NOCURSORCASE (positioned_update_through_odbc_bmh1742952517431). Plain refusals, no registered point (default level only; no non-default level applies).
- Not reachable with psqlODBC (driver-dependent, commented in code): SCROLL/OPTIMISTIC with no supported option, OPTIMISTIC with both OPTCC and OPTCCVAL, SQLGetInfo failure; SCROLL with exactly one option (runs) untested for the same reason.
- psqlODBC facts measured (C probe): SCROLL_OPTIONS KEYSET|STATIC; LOCK/VALUES -> ROWVER (01S02); sensitivity HYC00; positioned statements only with UseDeclareFetch=1 (test connection adds ;UseDeclareFetch=1;Fetch=1); updatable cursor FOR UPDATE -> FETCH 42601 (driver error passed through, pinned in the behavior test).
Touched outside the literal claim list (unclaimed by others): crates/cobaltite-rules/src/options.rs (CursorType, Concurrency, primitives keep their values), crates/cobaltite-runtime/src/sql.rs (Cursor.updates/concurrency/written/sensitive, serde default), crates/cobaltite-ir/src/sql.rs cursor_of (+FORWARD in scroll_option), crates/cobaltite-java/tests/sql.rs NOT_YET +2 (T0514). to_odbc.rs: OPEN arm, AS_WRITTEN arm, new fns (written, positioned, opening, scroll_choice, optimistic_choice, cursor_after_current_of); describe/dispatch functions untouched (T0540/T0546).
Tests (EC2): tools/odbc-test.sh interp 27/27 + description lib 13/13; interp --test sql 201/201; -p cobaltite-rules -p cobaltite-ir -p cobaltite-runtime green; java sql not_yet 1/1; manual_pages 3/3; check --workspace --tests 0 warnings.
Docs en/zh/ja: using/input/openesql.md (OPEN bullets, positioned bullets, not-yet list), dialects/compatibility/README.md note 19.
Open: WHERE CURRENT OF in dynamic SQL stays refused; UNOPTIMIZED scrolling (needs SQL_SCROLL_OPTIONS DYNAMIC check, HRDBRHESQL0Y); Java refuses ODBC kinds (T0514).
Review fixes 2fdaafe2f: prepared cursors by their text; SQL Server read only default refused; attributes read back; tests for every BEHAVIOR primitive value and DECLARE option; evidence records in docs/evidence/sql.md (browser web search for those 5 points still open).

## Notes for others
- 2026-12-25 17:00 pm: from T0511 review (b): FETCH/CLOSE of a cursor opened at another connection runs on the cursor connection; no page says so. Cursor counterpart of USQ065: register a point (ask the PM for a code) or cite a page, with tests.
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0539-openesql-cursors. One agent: T0539, T0545, T0554 in order.
- 2026-12-25 19:14 pm: verified 83ddd4481/9504a23a5; review dispatched.
- 2026-12-25 19:22 pm: review CHANGES REQUIRED (5 must-fix + attribute read-back, SQL Server RO default); sent to author.
- 2026-12-25 19:37 pm: 2fdaafe2f verified; re-review sent. Browser search for the 5 refusals follows in T0547 (refusing is the safe side).
- 2026-12-25 19:39 pm: re-review: read-back refusal untested (pure fn + unit test) + nits; sent to author.
- 2026-12-25 19:43 pm: 60c2d2c1a verified; re-review sent.
- 2026-12-25 19:44 pm: re-review PASS; ready-to-merge at 60c2d2c1a.
- 2026-12-25 20:03 pm: added to batch 270 rerun.
- 2026-12-25 20:20 pm: merged in batch 270 (main 5b64b76ce).
