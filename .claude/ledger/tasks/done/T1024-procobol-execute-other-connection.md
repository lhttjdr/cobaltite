---
id: T1024
title: Pro*COBOL: EXECUTE of a prepared INSERT, UPDATE or DELETE at another connection than its PREPARE
short: Pro*COBOL：换连接执行已准备语句
state: merged
priority: high
size: S
estimate_h: 3
owner: docs-writer
worktree: /home/demo/Workspaces/koopa-rs-join-sql2-294
branch: join-sql2-294
depends: [T0933]
claims: [crates/cobaltite-description, crates/cobaltite-java]
progress: 100
actual_min: 45
batch: 296
commits: [008fba28a, 9e17b6ef0]
---

## Brief

It runs at the other connection today, without a word; no page supports it, and one web report has SQL-02122. Decision of the PM: a registered point, refused by default, at unguaranteed it runs there with a warning; the same for OPEN of a query prepared elsewhere, if T0933 does not have it. Rows with AT :host-variable changed between, DECLARE STATEMENT AT, contexts; run, compiled and Java; Affected with a tested example.

## Cases

Corrected after review 1. Rows PST-280 to PST-316 are in design/cases/procobol-statements.tsv of the patch; the others are in sql/cases.rs (S). G = Pro*COBOL Programmer's Guide 10.2. Run, compiled and Java alike.

**A. Another connection than the PREPARE: USQ126**, unknown, ORACLE, refuse (default) or unguaranteed `there`. Test in S: `a_prepared_statement_at_another_connection_usq126_3_6`.

| Case | Expected | Row |
| --- | --- | --- |
| EXECUTE after :DB changed: INSERT; UPDATE, DELETE, MERGE, block, CALL | refused; at the level it runs there | PST-280, 281; S |
| OPEN of a query | refused; at the level the rows seen there | PST-282, 283; S |
| OPEN of a prepared INSERT or DELETE | refused; at the level executed there | PST-284, 285; S |
| DESCRIBE | refused; at the level described there | PST-286, 287 |
| PREPARE without AT, EXECUTE AT; cursor AT for a statement without DECLARE STATEMENT | refused | PST-288, 289 |
| :DB changed and changed back, small letters | runs | PST-290 |
| PREPARE again at the second | runs there | PST-291 |
| PREPARE again at the second, :DB back | refused | PST-294 |
| blank :DB | the default connection (E-56) | PST-292 |
| no CONNECT at the second | ORA-01012 first | PST-293 |
| FOR and a host table | refused | PST-295 |
| PREPARE with an error | ORA-01003 first | S |
| RELEASE and CONNECT under the same name | freed, as today | S |
| WHENEVER, contained program | refused all the same | S |
| data definition statement | refused at each level, no point | PST-202, 203; S |

**B. After the end of a transaction with MODE=ANSI: USQ127**, unknown, ORACLE, refuse (default) or unguaranteed `executed`, never `measured`. Tests in S: `a_prepared_statement_after_commit_with_mode_ansi_usq127_9_10`, `commit_in_a_program_of_another_mode_usq127_9_10`.

| Case | Expected | Row |
| --- | --- | --- |
| loop with EXECUTE and COMMIT | second EXECUTE refused; at the level both rows | PST-296, 298 |
| the loop with PREPARE after each COMMIT | runs | PST-297 |
| ANSI14, ANSI13, ORACLE | run | PST-299 to 301; S |
| ISO; MODE from the configuration file | refused | PST-302, 316 |
| first EXECUTE after ROLLBACK | refused | PST-303 |
| OPEN of a query after CLOSE and COMMIT | runs (C-6, 14-22) | PST-304; S |
| OPEN of a prepared INSERT; DESCRIBE | refused; at the level run | PST-305 to 308 |
| ROLLBACK TO, COMMIT AT another; COMMIT FORCE | run | PST-309; S |
| DDL, static, EXECUTE IMMEDIATE or PREPARE | refused | PST-310; S |
| block with COMMIT, ROLLBACK or DDL in its text | refused | PST-311; S |
| COMMIT in a stored procedure, or text in a variable of a block | runs, not seen | PST-312; S |
| COMMIT with ORA-02091 | refused; the end of the transaction for cursors, locks and LOBs too | PST-313, 317; S |
| REQUEST END; contained program; S1 prepared again, S2 not | refused | S |
| COMMIT before PREPARE; EXECUTE IMMEDIATE, static; another runtime context | run | S |
| PREPARE with an error after COMMIT | ORA-01003 | S |
| called program with another MODE, both ways | refused if either is ANSI | S |
| release 8.0 | runs | S |
| COMMIT or ROLLBACK in an autonomous block, or in an autonomous subprogram of a block | runs; a COMMIT outside of that part counts | PST-318; S |
| EXECUTE of a prepared query after COMMIT | as before the COMMIT | PST-319; S |
| prepared block with COMMIT in its own text, executed twice | second EXECUTE refused; at the level both | PST-320; S |
| both points | USQ126 first | S |
| USQ122: ANSI14 runs; DDL or block between refused | | PST-314, 315; S |

RELEASE_CURSOR=YES is T1039.

## Log

- 2026-12-29 14:52: in 9e17b6ef0 (branch sql-tree-295, the joined SQL tree with main f8c6d4dc7), checked, tested and green: precheck, golden full, Oracle at AL32UTF8 and JA16SJIS, ODBC. Waits for the batch.
- 2026-12-29 Search done and written into docs/evidence/README.md of the worktree (unstaged, over T0933's staged patch). Pages found online: ~/.cobaltite/patches/batch294/t1024/pages, for `reference/` with the code. Case table written; waits for its review.

- 2026-12-29 08:39 Eight points corrected, code, tests and docs written. Nothing compiled or run with cargo; the Java runtime compiles with javac. precheck.py text finds nothing. tools/dev/precheck.sh was started by mistake on the devbox, whose step is a cargo check, and was ended by its time limit after under 2 minutes; its target is deleted. Points renumbered to USQ126 and USQ127, as T0934 has USQ124 and USQ125.

- 2026-12-29 08:58 Review 2: both points and the minor ones corrected, ORA-02091 too; rows renumbered. Read only: javac, rustfmt parse and precheck.py text; the scan for autonomous parts was tried in Java with 11 texts. The join on koopa-rs-join-sql-294 waits: that tree has open conflicts.
- 2026-12-29 On join-sql-294 as ~/.cobaltite/patches/batch294/join-sql/08-t1024.patch; worktree koopa-rs-join-sql2-294 (tree 1d1f51ee9), tests in commands2.txt. Nothing compiled or run with cargo.
- 2026-12-29 10:43 Tests of 08 to 10 (i-00fed5add32d3fd2d, on the tree of join-sql-294): check of the workspace without warnings; description, ir, interp, java, rules and five test files of the cli; Oracle PST2, PST3 and current_of. All green in the end; what was red (RETURNING into a descriptor, PST215) was of 01 to 07 and is corrected there.
- 2026-12-29 10:43 Found by PST-318: in Java a block with PRAGMA AUTONOMOUS_TRANSACTION itself gave ORA-06550, as the block around it (`wrapped`) made it a nested one. The pragma goes to the block around it now (`ownAutonomousPragma`), PST-343 and a Java test. PST-319 needed TYPE_CODE=ORACLE. The filter COBALTITE_STATEMENTS is one prefix: a list matches no row and is green.
- 2026-12-29 10:43 The five pages are in reference/ and in the backup; rows of README and SHA256SUMS are in the commit.

- 2026-12-29: on e75cb6586 as branch join-sql3-295, tip 251feb905 (T1024 d3ddb478b, T1036 597e50d83, T1040 251feb905): no conflict, the diffs are the same as reviewed. Not compiled or tested on this base.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 08:41 → 08:58 docs-writer, corrections of review 2
- 2026-12-29 08:19 → 08:39, docs-writer, code
- 2026-12-29 08:08 → 08:16, docs-writer (with the correction of T0939 and T1028 between)

## Result

Commit 008fba28a, checked by itself (interp sql, rules: 414 passed). Waits for the new main of batch 295.

Patch: ~/.cobaltite/patches/batch294/t1024/t1024.patch, on 8e8f41761 with ~/.cobaltite/patches/t0933/review2.patch.

- USQ126 and USQ127 in Rust and Java (`Executing::not_parsed`), with one rule for what ends a transaction (`block_ends_transaction`, `Session::ended`), also for USQ122, which no longer takes ANSI14.
- A blank host variable of AT is the default connection.
- Affected: with MODE=ANSI or ISO a program which executes a prepared statement again after COMMIT stops there; PREPARE again, or USQ127=unguaranteed. A statement at another connection than its PREPARE stops; PREPARE there, or USQ126=unguaranteed. A prepared data definition statement with MODE=ANSI14 after COMMIT runs again (0). Guide: docs/using/input/databases.md, PREPARE, in en, zh, ja, examples PST-296 to 298.
- Rows are PST-280 to PST-320: T0934 has PST-221 to PST-276 (270 to 276 too).
- To do: cargo check and tests on a pool machine (`COBALTITE_STATEMENTS=PST2, PST3`, sql/cases.rs in interp and Java, unspecified, unspecified_sql, manual_pages); then the five pages of ~/.cobaltite/patches/batch294/t1024/pages into reference/ with README, SHA256SUMS and S3.
- For the merge: the count of points in unspecified_sql.rs (85) and its lists conflict with T0934 and T0911: take the union.
- ORA-02091 is the rollback of the transaction for cursors, locks and LOBs too (`ended_by`, PST-317).
- An autonomous part of a block ends no transaction of the program (`autonomous_parts`, PST-318). USQ127 is never of a query, also at EXECUTE (PST-319).

## Notes for others

### Added (PM, 2026-12-29)

MODE=ANSI: page 9-10 implies that every prepared statement needs a new PREPARE after COMMIT. A prepared INSERT, UPDATE, DELETE or query still runs then, without a word. Search the guides of all versions (RELEASE_CURSOR, HOLD_CURSOR, CLOSE_ON_COMMIT, the sample programs) first; what stays open gets a point of its own, not USQ122, since such programs run in loops with COMMIT.

## Review 1 (RETURN)

T1024 case tables: RETURN, 8 points. I read the 9-10 sentence in every English guide from 8.0.3 to 26 and in the Japanese HTML guides, plus Appendix C, 3-6, 3-10/3-11, 14-16 and 14-22 of 10.2.
1. **Table B is (b), really open.** 9-10 only frees the other modes. No page says "must" for MODE=ANSI or names an error, so not (a). Several passages lean towards running, but none names COMMIT with MODE=ANSI, so not (c): E-55 "prepared only once, but can be executed any number of times"; C-6 re-prepare "if the SQL statement changes"; C-8 "a prepared cursor must remain active, its link is maintained even when HOLD_CURSOR=NO"; Precompilers 19/26 without the condition. By design.md a point is refused by default; another default for such common loops is the user's decision, so ask with this evidence. The message names both remedies: PREPARE after each COMMIT, or the level.
2. **Evidence:** C-8 is missing, and the "options say nothing on prepared statements" line omits it. C-6 also has "the parsed statement is available until a CLOSE", which speaks against B09. E-55 is general, so it counts for B01 too, not only for B09.
3. **B20/USQ125 must not be `measured`.** OCI and DBMS_SQL show that the server keeps a parsed statement, not what SQLLIB does at COMMIT with MODE=ANSI. Use `unguaranteed`, with B20 as supporting evidence.
4. **B09: agree, it runs.** Better basis: C-6 re-opens for new values without a new PREPARE, and with MODE=ANSI a CLOSE always comes before that (C-6, 14-22). B10 does not follow: OPEN of a prepared INSERT executes the non-query that 9-10 is about, so as B01, and DESCRIBE of a non-query too; otherwise OPEN goes round the point.
5. **B06: agree, ANSI14 and ANSI13 run.** 9-10 frees every mode but ANSI, and only ISO equals ANSI (14-22). USQ122 is wrong there: sql.rs:3488 takes `Mode::Ansi14` too. Correct it in this task, with a row.
6. **B13 and B14 need one rule.** Both commit without a COMMIT statement of the program, yet one is refused and the other runs as "ours". Proposal: DDL, or a COMMIT/ROLLBACK visible in the block's text, is as B01; one inside a stored procedure cannot be seen, and the guide says so. USQ122 is not marked by DDL today (sql.rs:2852): same rule.
7. **B11 is wrong for "a COMMIT with an error":** ORA-02091 is "transaction rolled back", so the transaction ended: as B01. Other errors need their own basis. **B15:** no page says whether the MODE of the COMMIT's or the EXECUTE's program counts; ask the point if either is ANSI, and add the reverse row.
8. **Table A: USQ124 with refuse/unguaranteed is right; A03 to A12 agreed. A13:** without a connection there, ORA-01012 is settled (PST-124, PST-214) and comes first, as in A12.
Missing rows, A: blank :DB = default connection (E-56); PREPARE at the second, :DB back, EXECUTE; CONNECT again under the same name between; EXECUTE with FOR, descriptors. B: the same forms; COMMIT before PREPARE; S1 prepared again, S2 not; PREPARE after COMMIT that fails (ORA-01003 first); COMMIT in a contained program; REQUEST END (rolls back); MODE from the configuration file. Both: default and other level at each place. B21 as its own task: agree (9-4, C-8).
Not checked: the web (the author searched without a real browser, which evidence.md asks for) and the Japanese PDF of 11.1.

### PM decision, 2026-12-29

The eight points of the reviewer are accepted. USQ125 is a registered point, refused by default as the rule for points says, `unguaranteed` runs; the message names both remedies (PREPARE after each COMMIT, or the level). The user is told that this stops common loops and may choose another default. Code may follow the corrected tables without another review of them.

PM 2026-12-29: USQ124 and USQ125 are taken by T0934. T1024 takes USQ126 (another connection) and USQ127 (after COMMIT).

PM 2026-12-29: the 12 foreign files came from `import ed`: the scratchpad had an old ed.py of another task, which was run in this worktree. They are taken back (saved in patches/batch294/t1024/not-mine). Rows PST-221 to 269 belong to T0934: T1024 takes PST-270 and up. ORA-02091 at COMMIT leaves cursors, locks and LOBs as if the transaction went on: corrected in this task.

## Review 2 (RETURN)

T1024 code review: RETURN, 2 points. By reading only: nothing compiled or run. I read `t1024.patch` of 08:38. The worktree is newer; I looked there only at some places in sql.rs.

**Must fix**
1. **An autonomous block is taken as the end of the transaction, so a program stops which a page allows.** `block_ends_transaction` (/home/demo/Workspaces/koopa-rs-t1024-execute-other-connection/crates/cobaltite-description/src/sql.rs:807) and `blockEndsTransaction` in CobolSql.java count every COMMIT in the text.
   - Input, MODE=ANSI: PREPARE S1; `EXECUTE DECLARE PRAGMA AUTONOMOUS_TRANSACTION; BEGIN INSERT INTO LOG ...; COMMIT; END; END-EXEC`; EXECUTE S1. It stops with USQ127, and with USQ122 for a prepared data definition statement.
   - Pages: PL/SQL Language Reference 19, ch. 6: the COMMIT applies "only to the current (active) transaction" (p. 56, with Example 6-45, this very block); the main transaction suspends and resumes (p. 57).
   - Needed: Rust and Java, for the pragma of the block itself and of a subprogram declared in it (a COMMIT outside that subprogram still counts); a row, a test and the sentence in databases.md (en, zh, ja).
2. **EXECUTE of a prepared query contradicts the text.** The code asks USQ127 for it (`executes || !is_query`, same in Java). sql.toml, databases.md, procobol-options.md, unspecified-behaviour.md (en, zh, ja) and design all say "a statement which is no query". No row or test has it. Decide which holds, make both equal, and add a row with PREPARE of a SELECT, COMMIT, EXECUTE.

**Agreed, by reading:** the eight points are in the code, Rust and Java alike. One rule serves USQ122 and USQ127; USQ126 needs none. Connections, programs, contexts and either MODE are covered. A reopened query, PREPARE in the loop, ORACLE, ANSI14 and ANSI13 run. Both points come before anything goes to the database, and the messages name both remedies. Each place has the default and unguaranteed (DESCRIBE only in the database rows PST-227, 228, 248, 249). PST-237 to 239 match the guide in all three languages.

**Minor**
- Missing row: a prepared block with COMMIT in its own text, executed twice with MODE=ANSI. It marks itself, so the second EXECUTE stops.
- The Affected row of USQ127 in databases.md names EXECUTE and OPEN, not DESCRIBE (en, zh, ja). The comment of the USQ126 test in cases.rs names DESCRIBE, which it does not test.

**For cases.md:** "A COMMIT in a PL/SQL text: also in an autonomous block or subprogram, which does not end the caller's transaction."
Not checked: row renumbering, ORA-02091 at COMMIT (both left out as asked), the full texts in Unspecified.java against the rules, compatibility README in zh and ja.
