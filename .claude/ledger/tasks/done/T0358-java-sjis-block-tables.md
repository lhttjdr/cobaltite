---
id: T0358
title: "Java at JA16SJIS: host tables of texts in PL/SQL blocks as exact bytes (hex texts through the block wrapper)"
owner: java-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 101
progress: 100
started: 2026-12-24 10:27
updated: 2026-12-24 13:46
state: merged
worktree: ../koopa-rs-t0358-java-sjis-block-tables
branch: t0358-java-sjis-block-tables
depends: T0353
claims: crates/cobaltite-java/src/CobolDatabase.java, CobolSql.java, crates/cobaltite-java/tests/sql.rs, tests/oracle-sjis
commits: [37b829aac, 5e6d724aa]
---

## Brief

Follow-up of T0353 (see tasks/T0353-java-sjis-returning-out-long.md Result, "Open"). Today Java refuses this case at a JA16SJIS database; build the exact route the T0353 author described, remove the refusal, pin with oracle_sjis programs (run, compiled, Java, Java without orai18n.jar equal) and java sql tests naming the manual pages. Docs en/zh/ja, compatibility.md.

## Time
- 2026-12-24 10:27 → 11:07 java-engineer (40 min)
- 2026-12-24 12:35 → 13:22 java-engineer (47 min)
- 2026-12-24 13:27 → 13:41 java-engineer (14 min)
- 2026-12-24 13:22 → 13:28 reviewer (6 min)
- 2026-12-24 13:42 → 13:46 reviewer (4 min)

## Log

- 2026-12-24 pm: split from T0353.
- 2026-12-24 10:27 java-engineer: started; reading T0353 Result and CobolDatabase.java.
- 2026-12-24 10:42 java-engineer: coded: `wrapped` kind TextTable (local table Qk of type COBALTITE_TT VARCHAR2(8000 CHAR); hex table in `:h<k>` -> CAST_TO_VARCHAR2(HEXTORAW), back by RAWTOHEX(CAST_TO_RAW) into `:g<k>`, same indexes); whole-table use (`:k` not followed by `(` or `.`) refused before executing; `tableHex` (bytes of Bind.sent, else JA16SJIS encoding; > 16383 bytes refused before executing); Bound.sent/got; CobolSql tableSets uses Value.chars(got), tableTexts skips got; CobolSql asBytes accepts block host-table elements at RAW_ROUTE (X'8790' no longer refused there); Logged logs table elements as their sent bytes (as Rust). CALL with a text host table stays refused (CobolSql refuses host tables in CALL earlier anyway, in run too).
- 2026-12-24 10:50 java-engineer: T0357 nits: withoutBlockLines now strips only the trailing unquoted ORA-06512 lines and then the SYS.DBMS_SQL lines (a WITH FUNCTION line before them stays); withLong skips WITH FUNCTION/PROCEDURE queries (openedByDbms could not tell its lines apart), so a LONG there is refused at FETCH (message names WITH). Headers: dbms-error-4182 (FETCH_ROWS GUID-B086571D), picn-long-4182 (14.8.5 CHARSET_PICN GUID-974C52A4). docs/java.md: longscroll run gets SQLCODE -24390 at FETCH FIRST. executeBlock: `quietly(was)` replaced by `forget(was)` (closes the old statement only if no other cursor variable has it).
- 2026-12-24 10:53 java-engineer: EC2: sql probe raw_route_host_tables_of_blocks_t0358 green (4/4 filtered raw_route|dbms_sql). New programs, .out measured with `cobaltite run` at 1522: blocktable-8790 (X'8790', X'ED40' in, table 3x in block; Oracle concatenation drops the trailing X'82' as in block-4182), blocktable-whole (run COUNT 2; Java refuses, .java.out), curvar-with-4182 (run keeps "ORA-06512: at line 1"; .java.out = JDBC message format), longwith-4182 (run gets the LONG; Java refuses, .java.out). blocktable-4182.java.out deleted (now equal).
- 2026-12-24 10:58 java-engineer: oracle_sjis (64 programs x 4 runs): 254/256; only longbig-4182 in Java (with/without orai18n) differed: COLUMN_VALUE gave ORA-01406 with actual_length 32767 for the 40000-byte LONG, message said "of 32767 bytes". Fixed: message says "more than 32767" when actual_length <= 32767; .java.out pinned "a LONG column 1 of more than 32767 bytes"; docs en/zh/ja note the measurement.
- 2026-12-24 11:00 java-engineer: new program curvar-shared (two cursor variables of one block, the first reopened by a second block; the second must still fetch) pins the forget(was) fix; PROGRAM_COUNT 65. curvar-shared.out written from the program's logic (SQLCODE 0 x4, SECOND 2, 0, FIRST 3, 0), NOT yet measured with run: the next oracle_sjis run measures it.
- 2026-12-24 11:04 java-engineer: box stopped (idle auto-stop while I edited docs, ~6 min after the oracle_sjis run). Not starting it (not allowed). Nothing committed: the tip is not green yet. progress 85% (code, programs, docs done; last test round and commit left). Removed my ec2.md line.

- 2026-12-24 13:12 java-engineer: new box: check --workspace --tests 0 warnings, cli --features oracle --tests 0 warnings; cobaltite-java all binaries green (sql 176); manual_pages 3/3; oracle (AL32UTF8) 10/10; oracle_sjis 256/260: curvar-shared refused in run and Java alike (reopening an open cursor variable, G 6-23) -> program changed to CLOSE :C1 before the second block; forget(was) fix kept (path behind CobolSql refusal), docs reworded. Rerun of oracle_sjis running.

- 2026-12-24 13:21 java-engineer: status: all green, nothing running: oracle_sjis 6/6 (65 programs x 4 runs, 260/260), sql 176/176, java all, oracle 10/10, manual_pages, both checks 0 warnings; committing now.

- 2026-12-24 13:22 java-engineer: committed 37b829aac (green); target/tmp deleted; ec2 line removed; state review.

- 2026-12-24 13:26 reviewer: review of 37b829aac vs e7c9e339e: MUST-FIX (2).
  1. CobolDatabase.java:1301 (executeBlock, raw route): the pre-execution refusal of non-Number host tables now applies only to CALL (`!isBlock(text)`), but "TextTable" (line 1282) is chosen only for kind Varchar2. A PIC X host table with the default PICX=CHARF (CobolSql.java:847 picx="Charf", kind "Char" at 6745; Rust binds it as OracleType::Char(2000), oracle.rs:596) in a block at JA16SJIS now goes as "Kept": the block runs and the elements come back as characters from getPlsqlIndexTable; tableTexts returns at !exact(), charactersOfTheDatabase refuses only U+FFFD/multi-code characters, so an element the block sets to X'4182' comes back as 'A' (trailing X'82' dropped, GUID-B53EF51C) silently, where e7c9e339e refused before execution. All three blocktable programs use PICX=VARCHAR2, so nothing catches it. Fix: a TextTable for Char too (local CHAR type matching Rust's Char(2000), blank padding) or keep the refusal for non-Varchar2 tables in blocks; plus an oracle_sjis program without PICX=VARCHAR2 pinning it.
  2. executeBlock `forget(was)` (CobolDatabase.java:1484) is reachable and untested: the G 6-23 refusal (CobolSql.java:6553, to_database.rs:109) skips a cursor variable whose endedBy is set; COMMIT WORK (without RELEASE) sets endedBy on every cursor variable (closesCursors, CobolSql.java:2638) while CobolDatabase.cursors keeps the Open, and the database FETCH path (CobolSql.java:7287) does not check endedBy. Program: block opens C1 and C2; COMMIT WORK; second block OPEN :C1; FETCH :C2 -> run gives 2; the old quietly(was) closed the shared statement and broke C2. curvar-shared (CLOSE :C1 first) reaches close(), which already had the sharing check, not forget: its header and docs/java.md ("or which a block opens again", T0358, curvar-shared) claim more than it pins. Add the COMMIT variant (.out measured with run), all four runs.
  Doubts: tableHex refusal "a character which <set> does not have" (CobolDatabase.java ~2846) has no test and may be unreachable (sent==null only for texts decoded from SJIS bytes): drive it or make it an internal error. The 16383-byte refusal is tested only by the probe calling tableHex (computed before prepareCall, so nothing runs first): acceptable, weaker than testing.md asks. An element of 8001-16383 bytes passes tableHex and fails in PL/SQL (VARCHAR2(8000 CHAR)); equality with run not pinned.
  OK: docs en/zh/ja java.md and compatibility.md together, CJK spacing fine; no disallowed wording in changed files; whole-table refusal tested at its place before execution (blocktable-whole.java.out); curvar-with/longwith pin the T0357 nits; withoutBlockLines correct incl. edge without an ORA-06512 line; no vendor comparison; no Cargo change; sql.rs test appended at file end.

- 2026-12-24 13:30 java-engineer: review fixes: (1) a CHARF table in a block is still refused before it runs by the existing refusal in the bind loop (CobolDatabase "a host table of CHARF", any database); pinned by new blocktable-charf (no PICX option; run itself refuses after the block, .out measured). (2) curvar-commit (COMMIT WORK, then reopen C1; run: SECOND 2, FIRST 3, measured) pins forget(was); curvar-shared header and docs en/zh/ja reworded (close path). Doubts: tableHex unmappable char -> internal error with comment; 16383 refusal driven by new blocktable-long (run: DPI-1019; Java refuses before). PROGRAM_COUNT 68. Testing now.

- 2026-12-24 13:41 java-engineer: review fixes tested and committed 5e6d724aa: check --workspace --tests and cli --features oracle --tests exit 0, no new warnings (the only warning, FILE_TIME_LAG in index_cache.rs, comes from the base and is fixed on main by fb30b8096); cobaltite-java sql 176/176; oracle_sjis 6/6 with 68 programs x 4 runs (blocktable-charf, curvar-commit, blocktable-long included). target/tmp removed, ec2 line removed. State review.

- 2026-12-24 13:46 reviewer: re-review of 5e6d724aa: PASS. Must-fix 1 withdrawn: a CHARF table in a block was already refused before execute by the bind loop (CobolDatabase.java:1359, "a host table of CHARF", before statement.execute); now pinned at its place by blocktable-charf.java.out (default PICX). Must-fix 2 resolved: curvar-commit (COMMIT WORK, reopen C1, FETCH :C2 = 2) reaches executeBlock forget(was); curvar-shared header and docs en/zh/ja now say which path each pins. tableHex unmappable branch is an IllegalStateException with a "not reached" comment (testing.md: unreachable place = internal error). blocktable-long pins the 16384-byte refusal through a program. PROGRAM_COUNT 68, docs three languages with CJK spacing, no disallowed wording, trailer right. Note (not this task): run refuses blocktable-charf only after the block ran (sql.rs:4226, Rust side, pre-existing).

## Result

Review round 2, commit 5e6d724aa: a CHARF (default PICX) table in a block stays refused before the block runs (blocktable-charf, Java and run); forget(was) is reached and pinned by curvar-commit (blocks open C1 and C2, COMMIT WORK, a second block reopens C1, FETCH :C2 gives 2 in all 4 runs); blocktable-long pins the 16384-byte element refusal; the unmappable-character branch of tableHex is an internal error (encode maps to X'8148', never throws). Tests: checks 0 new warnings, sql 176/176, oracle_sjis 6/6 with 68 programs x 4 = 272/272. Not pinned: equality with run for elements of 8001-16383 bytes (run refuses beyond 16000 with DPI-1019).

Commit 37b829aac on t0358-java-sjis-block-tables (from T0357 tip e7c9e339e). At a JA16SJIS database, VARCHAR2 host tables in PL/SQL blocks go in and come back as exact bytes through a local table of the block wrapper (hex text, UTL_RAW.CAST_TO_VARCHAR2 GUID-E972F35F / CAST_TO_RAW GUID-E837A246); Java refusal removed (blocktable-4182 = run); refused before the block runs: whole-table use (blocktable-whole.java.out), element > 16383 bytes. T0357 nits all done: header page IDs (GUID-B086571D, GUID-974C52A4), longbig message "more than 32767 bytes" (measured ORA-01406 with actual_length 32767), longscroll run line (-24390) in java.md, ORA-06512 stripping keeps a WITH FUNCTION line (curvar-with-4182), LONG with WITH FUNCTION refused at FETCH (longwith-4182), executeBlock forget(was) instead of quietly(was) (curvar-shared pins the shared statement via CLOSE; reopening an open cursor variable is refused in run and Java alike, G 6-23).

Tests: check --workspace --tests and cli --features oracle --tests 0 warnings; cobaltite-java all binaries green (sql 176); manual_pages 3/3; oracle (AL32UTF8) 10/10; oracle_sjis 6/6 (65 programs x 4 = 260/260). Docs: java.md, compatibility.md en/zh/ja. Beyond the claims: apps/cobaltite-cli/tests/oracle_sjis.rs (count, doc comment), docs. Open: cursor variables mixing CHAR with DATE/RAW still refused (from T0357 note).

## Notes for others
- 2026-12-24 10:24 pm: from T0357: older quietly(was) in executeBlock (CobolDatabase.java) can close a statement shared by another cursor variable; check while editing that file. Also open: cursor variables mixing CHAR with DATE/RAW still refused (~1 h).
- 2026-12-24 10:26 pm: nits from T0357 re-review to fold in: page IDs in headers of dbms-error-4182.cbl and picn-long-4182.cbl; longbig-4182.java.out pin the byte count; docs/java.md say what run gets for longscroll (SQLCODE -24390 at FETCH FIRST); unquoted ORA-06512 from WITH FUNCTION dynamic SQL may be stripped wrongly (check).
- 2026-12-24 10:27 pm: dispatched from t0357 tip e7c9e339e (T0357 ready-to-merge, in batch 237 or 238); box up.
- 2026-12-24 11:07 java-engineer: PM: the box stopped itself (idle) at 11:04 between my runs; T0358 needs one more test round (~25 min of box) before it can commit. I did not start it.
- 2026-12-24 11:08 pm: blocked on box (stopped by Spot reclaim 11:05, not idle). One test round (~25 min) left; commands in Result.
- 2026-12-24 12:35 pm: new box i-07551972fe8713faa up; resumed.
- 2026-12-24 13:22 pm: verified 37b829aac (trailer ok, tree clean, 32 files). Review dispatched. Untested: forget path in executeBlock (author note).
- 2026-12-24 13:27 pm: review must-fix 2 (CHARF table in block loses bytes; forget path reachable via COMMIT WORK) sent back to the author; box up until 15:29.
- 2026-12-24 13:42 pm: verified 5e6d724aa (trailer, clean). Re-review sent; batch 238 merge test started in parallel, push gated on the verdict.
- 2026-12-24 13:43 pm: re-review pass (must-fix 1 withdrawn, refusal already existed; 2 fixed). ready-to-merge, in batch 238. Follow-up T0384: Rust run refuses blocktable-charf only after the block ran (sql.rs:4226).
- 2026-12-24 13:55 pm: merged in batch 238 (main e97aa4423, pushed). Worktree and branch removed.
