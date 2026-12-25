---
id: T0605
title: "Shared Oracle cursor: same statement text with different bind lengths in run and Java"
owner: procobol-engineer
priority: high
size: M
estimate_h: 3
actual_min: 89
progress: 100
state: merged
worktree: ../koopa-rs-t0605-oracle-shared-cursor
branch: t0605-oracle-shared-cursor
depends: T0551
claims: crates/cobaltite-description/src/sql/oracle*.rs (bind sizing), Java CobolSql binds, apps/cobaltite-cli/tests/oracle.rs
commits: [84f6bae86, e6e325617]
finished: 2026-12-26 02:54
updated: 2026-12-26 02:54
---

## Brief

From T0551 (tasks/T0551-size-text-bind-to-value.md, Result and review 00:44): Oracle gave a different result (1 vs ORA-1401) for a setNString of 32766 characters depending on whether it reused the cursor of the same statement text run with another length. run and Java execute one statement text with different bind lengths (a cursor in a loop with PIC X/N binds near the limits). Measure on Oracle Free whether a shared cursor changes their results (bind of length n after n-1, near 4000/32767 bytes, CHAR/VARCHAR2/NCHAR), and fix or pin. Also check `a_text_bind_sized_to_its_value_guid_2a4c92cd`, which reuses statement texts at several lengths and may flake the same way. A wrong result here is high (Pro*COBOL).

## Time
- 2026-12-26 01:07 → 01:29 procobol-engineer (22 min)
- 2026-12-26 01:44 → 02:17 procobol-engineer (33 min)
- 2026-12-26 02:20 → 02:54 procobol-engineer (34 min)

## Log

- 2026-12-26 pm: created from the T0551 review doubts.
- 2026-12-26 01:07 procobol-engineer: started; reading T0551 Result and the oracle bind code.
- 2026-12-26 01:29 procobol-engineer: measured (cli oracle a_shared_cursor_with_binds_of_other_lengths_t0605, US7ASCII/AL32UTF8/JA16SJIS, CHARF/VARCHAR2/PIC N, dynamic SQL up/down/fresh text + static VARCHAR loop): run gives the same in every pass (no cursor dependence). Java: setNString >16383 chars into LONG gave ORA-1401 in 'up' and 0 fresh (cursor-dependent, US7ASCII); also differs from run (LONG 0 vs ORA-1461, block 6502 vs 1460). Separate parity gap: CHARF 32764-32766 bytes in a block, Java ORA-6502 vs run ok (local VARCHAR2 sized by default bind).
- 2026-12-26 01:29 procobol-engineer: fix: Java refuses PIC N >16383 UTF-16 units (Jdbc.sendable, nationalOverUtf16); Java sizes the block local of a CHARF over the standard bind to plsqlBytes(min(n,32767)) (charfSized). T0551 test: national 32764 moved to Java-refused. Test pinned by rule (run==Java==measured, every pass). Docs en/zh/ja. No USQ point (Java gap). Progress 70% (code+docs done, Oracle run pending).
- 2026-12-26 01:48 procobol-engineer: continued from the working tree; T0551 test now executes its cases in three passes (new, up, down; statement texts made unique by a correlation name) and refuses 16384 chars in Java also in block, host table, RETURNING and OPEN; workspace check + cobaltite-java running on EC2.

- 2026-12-26 01:53 procobol-engineer: check --workspace --tests 0 warnings; cobaltite-java 1 failure of the whole crate, messages_in_source_encoding external_record_described_longer_later_and_not_used (javac step, unrelated; 3 reruns of the file green). T0605 test: only its own expectation was wrong (PICX=VARCHAR2 of 32768 and 40000 into a LONG column is 0 in every pass, run and Java, as its comment said); fixed. Found: INSERT INTO t alias (cols) is not understood by the static SQL grammar.
- 2026-12-26 02:01 procobol-engineer: Oracle: a_text_bind_sized_... green in three passes (own text per execution, one text up, one text down; run and Java; 365 s) and a_shared_cursor_..._t0605 green (101 s). So the T0551 test cannot flip; kept up+down with texts unique per process to shorten it. Final run (check, java, manual_pages, all Oracle suites with JA16SJIS) started. Progress 90%.

- 2026-12-26 02:17 procobol-engineer: final run green on the committed tree (numbers in Result); committed 84f6bae86; state review.

- 2026-12-26 02:38 procobol-engineer: review 1 and (a) measured (AL32UTF8 and JA16SJIS databases, 1 to 3 byte characters, CHARF and VARCHAR2, block, SELECT, INSERT into 5 column types): CHARF over 32767 bytes in a block is a LONG in run (LENGTH ok, LENGTHB ORA-22998), ORA-06502 in Java; texts which grow over 32767 bytes ORA-1460/1461 in run, taken by JDBC into LONG and CLOB. Both now refused in Java; new test a_text_in_the_set_of_the_database_t0605 green. Final run started.

## Result

- Commit 84f6bae86. run: no dependence on the shared cursor (dynamic SQL up, down and fresh text; CHARF, VARCHAR2, PIC N; VARCHAR in static SQL; three NLS_LANG), pinned by a_shared_cursor_with_binds_of_other_lengths_t0605.
- Java, two fixes: a PIC N over 16383 UTF-16 units is refused as not supported in Java yet before the statement is sent (its JDBC result depended on the cursor), tested in SELECT, INSERT, block, host table, RETURNING and OPEN, default level and unguaranteed; a CHARF larger than the standard bind (measured: above 24573 bytes in US7ASCII at AL32UTF8, above 16382 in JA16SJIS) and up to 32767 bytes in a block no longer gives ORA-06502. A PIC N over 16383 characters stays a Java-only gap (documented en, zh, ja).
- a_text_bind_sized_to_its_value_guid_2a4c92cd cannot flip in its present cases: measured with a text of its own per execution, one text up and one text down, run and Java, all equal. Its national 32764 case, of the kind which JDBC sends as a LONG (not itself seen to flip), is now a Java refusal. The test keeps up and down, with texts unique per process.
- Tests: cargo check --workspace --tests 0 warnings; cobaltite-java 24 of 24 binaries; manual_pages 3/3; tools/oracle-test.sh with JA16SJIS: description 80 + 13, oracle 37/37, oracle_sjis 8/8.
- No unspecified point needed (USQ091 not used).
- Seen once: cobaltite-java external_record_described_longer_later_and_not_used_hrlhlhpdf409 failed in the javac step (tests/common/mod.rs:586) in the first whole-crate run; green in 3 reruns of its file and in the final whole-crate run. The javac message was not captured, cause unknown.

- Review fix e6e325617. Item 1: a CHARF over 32767 bytes in a block is a LONG in run (LENGTH right, LENGTHB ORA-22998), was ORA-06502 in Java; now refused in Java (sendable), default and unguaranteed; comment and docs corrected.
- (a) New test a_text_in_the_set_of_the_database_t0605: 1, 2 and 3 byte characters, CHARF and VARCHAR2, block, SELECT, INSERT into VARCHAR2, CHAR, LONG, NVARCHAR2, CLOB, NLS_LANG in three sets, databases in AL32UTF8 and JA16SJIS. Found and fixed: a text over 32767 bytes only in the database set is ORA-1460/1461 in run, but JDBC put it into LONG and CLOB columns; now refused in Java. JA16SJIS client at the JA16SJIS database: Java equals run with orai18n.jar; without it the driver fails a text of more than 16383 characters in a block (ORA-17056, pinned, documented). Supplementary characters in PIC N of 16382 units: run and Java equal.
- (b) Wording above corrected. (c) selectLobs removed. (d) PIC N refusal tested through EXECUTE USING; a PIC N cannot go into a descriptor and a descriptor not into a block (both refused before), so USING DESCRIPTOR is tested with the grown text. (e) Texts of java_refused and failed_open carry the process id. (f) docs/translation/java.md has the limits, en, zh, ja.
- Tests on e6e325617: check 0 warnings; cobaltite-java 24 of 24 binaries; manual_pages 3/3; oracle-test.sh with JA16SJIS: description 80 + 13, oracle 38/38, oracle_sjis 8/8.

## Notes for others
- 2026-12-26 01:06 pm: dispatched from origin/main a480da89b.
- 2026-12-26 01:41 pm: agent interrupted when its session ended (last log line kept as end). Changes are uncommitted in the worktree; what is left is the final test run and commit. Waits for the EC2 box (stopped).
- 2026-12-26 01:43 pm: box up (user approved); re-dispatched to finish: continue from the working tree.
- 2026-12-26 02:17 procobol-engineer: found, not in this task: static SQL refuses INSERT INTO t alias (cols) VALUES ... as not understood (SQL.kg insertStatement has no t_alias after the table; plsqlInsertRecord has it, citing insert_into_clause of the PL/SQL Language Reference 26, 14-118). Looks like valid Pro*COBOL code refused; check the INSERT page of the SQL Language Reference.
- 2026-12-26 02:18 pm: 84f6bae86 verified; review dispatched. INSERT with an alias -> T0622. javac failure once: watch in the batch.

## Review

- 2026-12-26 02:20 rules-reviewer: 84f6bae86 MUST-FIX (1).
  1. CHARF (default PICX) over 32767 bytes in a PL/SQL block is neither refused nor tested in Java. apps/cobaltite-cli/tests/oracle.rs:4490-4493 leaves CHARF > 32766 out "as Java refuses them ... and a_text_bind_sized_ tests them": false for a block (the ORA-17157 refusal needs !plsql, CobolDatabase.java:4558-4562, docs/translation/java.md:386; sendable :1193 checks only kind "Text"; the T0551 test runs with PICX=VARCHAR2). Failing: 01 H PIC X(40000), BEGIN :1 := LENGTH(:2); END; Java's local is capped at VARCHAR2(32767 BYTE) (:1132), ORA-06502 expected; run binds a CHAR of 40000 (oracle.rs:110), unmeasured. Measure run and Java at 32767, 32768, 40000; refuse in sendable where they differ (default and unguaranteed) or pin if equal; correct the comment; docs en/zh/ja.
  Doubts: (a) only "a" is tested: multi-byte CHARF (32766 bytes JA16SJIS growing past 32767 in AL32UTF8) and surrogate PIC N untested; (b) "32764 to 32766" too narrow: US7ASCII at AL32UTF8 failed above 24573, JA16SJIS above 16382; (c) Jdbc.selectLobs (:2429) binds without sendable and has no caller; (d) dynamic refusal test stops at OPEN USING, EXECUTE USING and descriptors not reached; (e) fixed tag "1" in java_refused/failed_open repeats texts between runs; (f) docs/translation/java.md lacks the PIC N limit.
- 2026-12-26 02:20 pm: sent back; next batch (278), not 277.
- 2026-12-26 02:54 procobol-engineer: found, not fixed: at the JA16SJIS database with NLS_LANG JA16SJIS, INSERT INTO t (clob) VALUES (:1 || n) with 1999 double-byte characters (3998 bytes) and a number of about 10 digits gives a row in run and ORA-01489 in Java (CHARF and VARCHAR2; with 4002 bytes both give a row). One probe, not pinned by a test; cause not looked into. Looks like a wrong result in Java in the downstream configuration: needs a task.
- 2026-12-26 02:54 pm: e6e325617 verified; re-review dispatched. CLOB insert with ORA-01489 in Java -> T0623.
- 2026-12-26 02:55 rules-reviewer: e6e325617 PASS. pm: ready-to-merge (batch 278). Doubts -> T0623 notes.
- 2026-12-26 03:24 pm: merged in batch 278 (main 5c52be314).
