---
id: T0323
title: "Java bytes at Oracle: send raw bytes where the driver keeps them, refuse where it converts (JA16SJIS); empty JAVA_NOT_YET of oracle_sjis"
owner: java-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 52
progress: 100
state: merged
worktree: ../koopa-rs-t0323-java-send-raw
branch: t0323-java-send-raw
depends: [T0282, T0293]
claims: [crates/cobaltite-java runtime CobolSql.java (chars, sentBytes, Bind), java tests/sql.rs, tests/oracle samples, docs java.md input.md compatibility.md en/zh/ja]
evidence: [see T0314 Result and evidence.md#jdbc-bytes]
commits: [b3657c878, f7511024e, 0bc143f69]
updated: 2026-12-23 13:50
---

## Brief

From T0314 Open: the Java send side (T0292) still refuses host-variable bytes that are not characters of NLS_LANG's set, while Rust sends them as they are at a database of the same set. Make Java send them as bytes too (JDBC setBytes / the path T0314 measured), so run, compiled and Java give the same bytes. The cross-check sample tests/oracle/samecharset-bytes.cbl stores X'E38182FF' with UTL_RAW today; after this it should store it from a host variable too. Start from T0314's Result and evidence.md#jdbc-bytes; branch from T0282's reviewed tip (both edit CobolSql.java binds). Done: Oracle tests on EC2, Java tests, 0 warnings, docs en/zh/ja, committed.

## Time
- 2026-12-23 12:37 → 13:03 java-engineer (26 min)
- 2026-12-23 13:09 → 13:20 java-engineer (11 min)
- 2026-12-23 13:23 → 13:50 java-engineer (15 min active; container waits not counted)

## Log

- 2026-12-23 pm: created from T0314 Open (tasks/T0314-sql-bytes-s4c-fetch.md).
- 2026-12-23 12:40 java-engineer: merged t0282 (8cd112b19) into branch, conflicts only in compatibility.md en/zh/ja (kept T0293 paragraph + T0282 PIC N line): b3657c878.
- 2026-12-23 12:50 java-engineer: JA16SJIS: CobolDatabase.DRIVER_KEEPS = {AL32UTF8} (only measured set); elsewhere same-set connections go as characters (BYTES_KEPT -1), asBytes only where exact(), messages (messageStart) and DESCRIBE names checked by charactersOfTheDatabase. oracle_sjis first run (without LD_LIBRARY_PATH, so run/compiled failed with DPI-1047): all 10 Java programs refused as predicted; JAVA_NOT_YET and NEED_ORAI18N removed, 11 java.out written (clob-8790 now refused at bind).
- 2026-12-23 12:51 java-engineer: AL32UTF8 raw send: sentChars (Rust sent_text) in hostValue/hostText(sent), notCharsAt checked in asTheyAre; samecharset-bytes.cbl inserts X'E38182FF' from a host variable (HOST E38182FF). Docs en/zh/ja java.md input.md compatibility.md evidence.md. PM note on T0327: my java.md edits avoid the tableTexts line; oracle.rs untouched. progress 60.

- 2026-12-23 13:02 java-engineer: EC2 run 2 (JA16SJIS change): oracle 10/10, oracle_sjis 3/3, cobaltite-java 21/21 binaries ok, check --workspace --tests and cli --features oracle --tests 0 warnings. Run 3 (with sentChars): oracle 10/10 (samecharset-bytes equal in Java incl. HOST E38182FF and the log), oracle_sjis 3/3, cobaltite-java --test sql 148/148, both checks 0 warnings. Commit f7511024e. progress 100.
- 2026-12-23 13:30 java-engineer: review round 1: (1) compatibility.md :353 rewritten (AL32UTF8 sentence, JA16SJIS sentence), :729 points to tests/oracle-sjis, en/zh/ja. (2) messageStart checks each stored character only (after the limit break); test oracle-sjis/glm-long.cbl (80 X then X'8790', SQLERRML 70). (3) Value.held: CLOB, NCHAR/NVARCHAR2, Oracle-made texts at a non-exact connection are not refused (fetchedText); test oracle-sjis/held-8790.cbl (CLOB and NVARCHAR2 give X'81E0'). (4) BNDDV 1/8/96 via hostText(sent); test oracle/samecharset-bnddv.cbl. LOB WRITE: Rust sends CLOB bytes (lob/database.rs LobData::Chars), JDBC takes a CLOB only as characters (Clob.setString) so Java cannot send them: explicit refusal in bufferData at exact for non-character bytes, VARCHAR buffer via hostText(sent); test oracle/samecharset-lobwrite.cbl in REFUSED_IN_JAVA. withoutOrai18n/ORA_17056 removed (setChars only at AL32UTF8), java.md lines removed. PROGRAM_COUNT 17.
- 2026-12-23 13:20 java-engineer: box gone (ssh timeout, box.sh status: none) before the review-fix tests ran. Review fixes are written but UNCOMMITTED in the worktree (not tested, so not committed: never red). Waiting for a new box with the JA16SJIS container rebuilt (T0293 script, port 1522) and AL32UTF8 on 1521. To run: oracle_sjis + oracle (--features oracle, --include-ignored, LD_LIBRARY_PATH=~/oracle/instantclient, COBALTITE_ORACLE=//localhost:1521/FREEPDB1, COBALTITE_ORACLE_JA16SJIS=//localhost:1522/FREEPDB1), -p cobaltite-java, check --workspace --tests and cli --features oracle --tests. Unmeasured expectations to confirm: held-8790.out (NVARCHAR2 X'81E0' assumed), samecharset-lobwrite.out (run: SQLCODE 0, AMOUNT 2 assumed), glm-long.out. progress 85 (code+docs done, tests pending).
- 2026-12-23 13:50 java-engineer: new box: cobaltite-java 21/21 binaries ok, check --workspace --tests and cli --features oracle --tests 0 warnings; oracle 10/10 (samecharset-bnddv and -lobwrite got a MODEL DELETE so they are refused without a database), oracle_sjis 3/3, no Skipped. Hand-written outputs matched the measurement unchanged: held-8790 CLOB and NVARCHAR2 X'81E0' in run, compiled and Java; glm-long SQLERRML 70; samecharset-lobwrite run SQLCODE 0, AMOUNT 2. Commit 0bc143f69.
## Result
Review round 1 (commit 0bc143f69, all committed, worktree clean): oracle (1521, AL32UTF8) 10/10; oracle_sjis (1522, JA16SJIS) 3/3, no Skipped; cobaltite-java 21/21 binaries ok (sql included; earlier run of --test sql alone 148/148); cargo check --workspace --tests and -p cobaltite-cli --features oracle --tests 0 warnings. Hand-written .out files: none changed after measuring; held-8790.out (CLOB and NVARCHAR2 X'81E0'), glm-long.out (SQLERRML 70) and samecharset-lobwrite.out (run SQLCODE 0, AMOUNT 2) matched run, compiled and Java as written. Only change after the first run: samecharset-bnddv.cbl and samecharset-lobwrite.cbl got a MODEL DELETE (as lobvarchar.cbl) so that they are refused without a database, and a line over column 72 was split. LOB WRITE of non-character bytes into a CLOB stays refused in Java (JDBC takes a CLOB only as characters), in REFUSED_IN_JAVA next to T0327's entry: keep both at merge.

Done. Java at a same-set database: the driver keeps bytes only where measured (CobolDatabase.DRIVER_KEEPS = AL32UTF8). At JA16SJIS texts go as characters (setString/getString, no orai18n needed); refused: host variables whose code changes (X'8790', X'ED40', also into a CLOB: clob-8790 now refused at the bind, over-refusal as Java cannot tell the column type), two-code characters from columns/RETURNING, messages (SQLERRMC/SQLGLM via messageStart) and DESCRIBE column names (at any same-set DB, also U+FFFD at AL32UTF8). JAVA_NOT_YET and NEED_ORAI18N removed from oracle_sjis.rs; all 15 programs equal or refused in Java (.java.out). AL32UTF8: sentChars sends bytes that are no NLS_LANG characters as they are (Rust sent_text); refused in blocks and wherever they would not go as bytes (notCharsAt in asTheyAre). Docs en/zh/ja java.md, input.md, compatibility.md, evidence.md. Open: none in scope; non-AL32UTF8 sets other than JA16SJIS are unmeasured and treated as converting.

## Notes for others
- 2026-12-23 12:35 pm: scope widened from T0293 Result (tasks/T0293-sql-bytes-s5.md): at a JA16SJIS database the JDBC driver keeps no bytes (setCHAR with orai18n stores 8790 as 81E0, ED40 as FA5C; getBytes returns UTF-8; SQLERRMC/SQLGLM/column names converted), pinned by jdbc_converts_the_bytes_in_ja16sjis_guid_cfa6bcb6. Java must refuse there: non-ASCII binds, fetches of characters with two codes, non-ASCII messages and column names; then empty JAVA_NOT_YET (10 programs) in oracle_sjis.rs. The original same-set raw send applies only where the driver is measured to keep bytes (AL32UTF8). Branch from T0293 tip merged with T0282 reviewed tip. Estimate 2.5 h.
- 2026-12-23 12:37 pm: dispatched from t0293-sql-bytes-s5 1f934bdaa (+ merge of t0282 8cd112b19 as first step).
- 2026-12-23 12:51 pm: note from T0327 (tasks/T0327-*.md): it edited docs/{,zh/,ja/}java.md (tableTexts line; run takes host-table elements as bytes) and added tests/oracle/samecharset-table to REFUSED_IN_JAVA; expect a small merge in java.md.
- 2026-12-23 12:58 pm: note from batch 225: compatibility.md (en/zh/ja) row for characters with two codes still says "a database of JA16SJIS is not tested yet"; T0293 added the suite: reword that row in your commit.
- 2026-12-23 13:03 pm: b3657c878 f7511024e verified (trailers, clean, no disallowed wording, 28 files). compatibility.md:729 still says JA16SJIS "not tested yet": to fix with review findings. Review dispatched.
- 2026-12-23 13:09 pm: review a77c4f512 (25 min): no silent difference; 4 confirmed (stale compat row; SQLERRMC check over whole message; fetch refuses CLOB/NCHAR at non-exact; sentChars missing in Method 4 and LOB WRITE) + dead withoutOrai18n. All sent back. JA16SJIS table round trip for other CP932 differences -> T0328.
- 2026-12-23 13:21 pm: blocked on the box (fixes written, uncommitted); new box i-063ad19e74da6462c starting, author told when ready.
- 2026-12-23 13:23 pm: box i-063ad19e74da6462c ready; author told to rebuild JA16SJIS on 1522 and test.
- 2026-12-23 13:51 pm: 0bc143f69 verified (trailer, clean, no disallowed wording); review points fixed, oracle 10/10, oracle_sjis 3/3, java 21/21 binaries, 0 warnings; hand-written outputs matched measurement. ready-to-merge, batch 227.
- 2026-12-23 14:30 pm: merged in batch 227 (main 5472747af, 3011/0, oracle 43+10+3).
