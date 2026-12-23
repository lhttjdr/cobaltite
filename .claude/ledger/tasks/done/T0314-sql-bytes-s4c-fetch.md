---
id: T0314
title: "T0271 S4c: Java fetches stored bytes (getBytes/getCHAR) at the set of the database; same-charset statement text codes"
owner: java-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 53
progress: 100
state: merged
worktree: ../koopa-rs-t0314-sql-bytes-fetch
branch: t0314-sql-bytes-fetch
depends: T0292 (review), T0299, T0300 (all edit CobolSql.java)
claims: crates/cobaltite-java runtime CobolSql.java (fetch/write paths, fetchedText, codesKept), java sql tests, cli oracle tests (1521)
evidence: tasks/T0292-sql-bytes-s4b.md (Result, Notes for others); docs/evidence.md#jdbc-bytes
updated: 2026-12-23 12:28
commits: [094b06bba, 5b09f870d, 3eb3923d8]
finished: 2026-12-23 12:01
started: 2026-12-23 11:27
---

## Brief

Receive side of T0292. At a database whose charset equals NLS_LANG, Java must move fetched CHAR/VARCHAR2 bytes as stored (getBytes/getCHAR) through every CobolSql write path into host variables, as ODPI-C does on the Rust side, instead of refusing them in fetchedText. Also: same-charset statement text codes, now refused by codesKept, go through as bytes. Cross-check run vs Java byte for byte (cli oracle tests on 1521; JA16SJIS checks stay in T0293). Tests citing GUID-372A5104 and the JDBC pages of evidence.md#jdbc-bytes; docs en/zh/ja (java.md, input.md, compatibility.md).

## Time
- 2026-12-23 11:27 → 12:01 java-engineer (34 min)
- 2026-12-23 12:09 → 12:28 java-engineer (19 min)

## Log

- 2026-12-23 pm: created from T0292 Open (receive side ~2 h raw).

- 2026-12-23 11:27 java-engineer: started; reading T0292 Result, evidence.md#jdbc-bytes, CobolSql.java fetch paths.

- 2026-12-23 11:37 java-engineer: base lacked T0292 (send side); merged main 75be52401 → 094b06bba (conflicts util.rs docs, SHA256SUMS, compatibility rows en/zh/ja: union). EC2: check --workspace --tests 0 warnings; cobaltite-java all 21 binaries green.
- 2026-12-23 11:37 java-engineer: design: Value.chars (Rust Value::Chars) from JDBC getBytes for CHAR/VARCHAR2/LONG at connections in BYTES_KEPT, RETURNING and block OUT texts; CobolSql mirrors give/setHost/setExternalHost/fitted/asReceived/Method 4/ANSI; fetchedText skipped when exact (as Rust); codesKept stays (JDBC takes statement text only as String). progress 20 (steps: merge, design).

- 2026-12-23 11:53 java-engineer: Java receive side implemented (Value.chars, CobolDatabase getBytes for CHAR/VARCHAR2/LONG, RETURNING, block/CALL OUT; CobolSql give/setHost/setExternalHost/fitted/asReceived/Method 4/ANSI/ROWID; tableTexts for block host tables). New tests tests/oracle/samecharset-bytes.cbl, oracle-refused/samecharset-bytes-picn.cbl; samecharset-fffd off REFUSED_IN_JAVA. EC2 1521: in_java_with_the_database, with_the_database_and_with_the_answers, refused_with_the_database 3/3 (53+17 programs). Found: Java send side refuses bytes which are no character (Rust sends them as they are) — test stores them by UTL_RAW; noted as open. progress 65 (impl + cross-check green; docs zh/ja, check, rest of tests left).

- 2026-12-23 11:56 java-engineer: docs en/zh/ja: java.md (new bullet Bytes of texts from the database; statement text only as String), input.md (Java sends and gets bytes, sub-list), compatibility.md (line of NLS bytes, statement codes, Java EXEC SQL row), evidence.md#jdbc-bytes (Used T0314; searched for statement text as bytes). cargo check --workspace --tests: 0 warnings. progress 85.

- 2026-12-23 12:01 java-engineer: committed 5b09f870d. EC2: cargo check --workspace --tests 0 warnings; cobaltite-java 21/21 binaries (466 passed); cli --features oracle --test oracle --include-ignored 10/10 (53 programs in Java, 17 refused incl. samecharset-bytes-picn); cobaltite-rules manual_pages 3/3. progress 100.


- 2026-12-23 12:27 java-engineer: review round 1 fixed in 3eb3923d8. (1) currentRows keeps an ASCII Value.chars ROWID (as Rust to_database.rs:814); test tests/oracle/samecharset-paths.cbl (UPDATE/DELETE WHERE CURRENT OF at AL32UTF8, .database). (2) CLOB at exact: CobolDatabase.cell gives Value.charDataText (getString) and fetchedText still runs charactersOfTheDatabase for it; LOB READ of CLOB at exact the same (lobReadOnDatabase); tests samecharset-clob.cbl and samecharset-lobread.cbl (U+FFFD from TO_CLOB(X'E38182FF'), REFUSED_IN_JAVA "so that the bytes are not known"). (3) same-set tests: samecharset-paths (CHARF, STRING of VAR; Method 4 SQLDA; CLOB of あ by SELECT and LOB READ), samecharset-ansi (FETCH INTO descriptor, GET DATA), oracle-refused/samecharset-number (numeric host, refused in all three, REFUSED_ALSO_IN_JAVA); tableTexts test dropped: Rust gives PL/SQL table elements as characters too ("the block gives "あ�"" refused for length), so no common result; java.md narrowed (VAR NUMBER/VARNUM/DATE and RAW externals untested, tableTexts untested). Docs en/zh/ja java.md, input.md, compatibility.md. EC2: check --workspace --tests 0 warnings; cobaltite-java --release 21/21 binaries ok (sql 147); cli --features oracle --test oracle --include-ignored 10/10 (in Java 57 programs incl. the new ones); manual_pages 3/3.
## Result

Commits (branch t0314-sql-bytes-fetch): 094b06bba (merge of main 75be52401 for T0292's send side; conflicts util.rs doc comments, SHA256SUMS, compatibility rows en/zh/ja resolved as union), 5b09f870d (T0314).

Done:
- CobolDescription.Value.chars (Rust Value::Chars). CobolDatabase: Database.carriesBytes (Jdbc: current connection in BYTES_KEPT with the set id), CHAR/VARCHAR2/LONG columns by getBytes (keptBytes), RETURNING texts (Returned.chars), block/CALL OUT and IN OUT texts (Bind.got, gotBytes).
- CobolSql: exact(), fetchedText skipped when exact (as Rust); charsGot/asReceived/takesBytes/shown/fitting/codeAt; chars in give, setHost (VARCHAR length), setExternalHost, fitted, rows, block outputs, Method 4 (1/8/96), ANSI FETCH/GET, ROWID locator; tableTexts keeps refusing block host-table elements whose bytes are not known.
- codesKept unchanged: JDBC takes the statement text only as a String (searched JDBC guides 19/23, recorded in evidence.md#jdbc-bytes).
- Tests: tests/oracle/samecharset-bytes.cbl (X'E38182FF' stored by UTL_RAW at AL32UTF8; SELECT of VARCHAR2/CHAR/LONG, cut with indicator 4, VARCHAR, FETCH, RETURNING, block; run = compiled = Java), oracle-refused/samecharset-bytes-picn.cbl (PIC N refused in all three, in REFUSED_ALSO_IN_JAVA), samecharset-fffd removed from REFUSED_IN_JAVA.
- Docs en/zh/ja: java.md, input.md, compatibility.md (NLS line, statement codes line, Java EXEC SQL row), evidence.md#jdbc-bytes.

Open:
- Java send side (T0292) refuses host-variable bytes which are no character of NLS_LANG ("has a text which is not of AL32UTF8"), where Rust at exact sends them as they are (input.md: "bytes which are no character" reach the database). A refusal, not a silent difference; the new test stores such bytes by UTL_RAW instead. Fix needs Bind without a decoded String (Executing.chars/sentBytes) — a follow-up task.
- Not as bytes in Java (unchanged characters): DATE and RAW columns defined as texts, LOB READ of CLOB pieces; elements of PL/SQL host tables of blocks are refused where bytes are not known.
- JA16SJIS checks: T0293 (see Notes for others).


Review round 1 (3eb3923d8):
- Defect 1 fixed: an ASCII Value.chars ROWID is kept for WHERE CURRENT OF; tests/oracle/samecharset-paths.cbl runs UPDATE and DELETE WHERE CURRENT OF at AL32UTF8 (run = compiled = Java).
- Defect 2 fixed by refusal: getBytes on a CLOB was not used; a CLOB at exact is Value.charDataText and is refused where its bytes are not known (charactersOfTheDatabase), of a row (setHost, Method 4) and by LOB READ. Tests samecharset-clob.cbl, samecharset-lobread.cbl (refused in Java only); a CLOB of あ passes in samecharset-paths. java.md en/zh/ja mention CLOB.
- Item 3: tested now: Method 4, ANSI descriptors, VAR CHARF and STRING, numeric refusal (oracle-refused/samecharset-number.cbl). Narrowed in java.md: VAR NUMBER/VARNUM/DATE and RAW externals not tested; the tableTexts refusal has no test.
- Doubt (a): LOB READ of CLOB at exact is now refused where the bytes are not known (cheap: one call in lobReadOnDatabase), with samecharset-lobread.cbl.
- Doubt (b): confirmed, no restore needed: T0299 c5d03dbce "Java: parm and parameters of the description in the source encoding" (CobolSql.java:1826 textBytes("`parm`", ..., encoding); docs/java.md "Parameters of the first program"), so the cell's "Java puts parm and parameters in that encoding too" is correct and main's "UTF-8" clause is obsolete.
- Found (PM follow-up): Rust gives elements of PL/SQL host tables which a block sets as characters even at an exact database (X'FF' becomes U+FFFD; samecharset-table attempt: "not supported: the block gives "あ� " to :V-TAB(1), which has 6 bytes"), while OCI would give the bytes. Not fixed here (Rust side, outside T0314); Java refuses them (tableTexts).
## Notes for others
- 2026-12-23 11:26 pm: dispatched from t0299-java-description-texts ade4b3587 (contains T0311, T0313; T0292/T0300 in main).
- 2026-12-23 11:27 pm: base reset to t0299 tip f8b5cc666 (same tree as ade4b3587).
- 2026-12-23 12:09 java-engineer: review round 1: fixing WHERE CURRENT OF rowid as chars, CLOB at exact, tests for Method 4/ANSI/VAR/numeric/tableTexts claims; doubts LOB READ, parm clause.
- 2026-12-23 12:01 java-engineer (for T0293): at 1522 (JA16SJIS, NLS_LANG JA16SJIS) add a Java leg for the receive side: X'8790' and X'ED40' stored by SQL into VARCHAR2/CHAR, fetched into PIC X by SELECT, FETCH, RETURNING and a block must come back as X'8790'/X'ED40' in run, compiled and Java (as samecharset-bytes.cbl does with X'E38182FF' at 1521); into PIC N refused (code not the only one of its character). Also check that getBytes needs no orai18n.jar for a JA16SJIS column, and that a statement text with X'8790' is still refused in Java there (codesKept).
- 2026-12-23 12:01 java-engineer (for PM): follow-up proposal: Java send side should pass host-variable bytes which are no character of NLS_LANG as they are at a database of that set (Rust does; Java refuses in Executing.chars). CobolSql.java chars/sentBytes/Bind construction.
- 2026-12-23 12:03 pm: 5b09f870d (+ merge 094b06bba) verified: trailers on all, clean, no downstream wording, 24 files. Review dispatched. Send-side follow-up -> T0323.
- 2026-12-23 12:09 pm: review a0bc55d2b (25 min): 2 confirmed defects (WHERE CURRENT OF at exact -> SQL-02118; CLOB silently differs from Rust) + untested doc claims; sent back to author with doubts (LOB READ silent, parm cell in merge). 
- 2026-12-23 12:28 pm: 3eb3923d8 verified (trailer, clean, no downstream wording): both defects fixed with tests (WHERE CURRENT OF at exact; CLOB refused at exact), docs narrowed to tested claims; parm cell confirmed. No second review (targeted fixes). ready-to-merge. Rust host-table elements at exact -> T0327.
- 2026-12-23 12:58 pm: merged in batch 225 (main 4a2d4fcd5, 2993/0, oracle_sjis 3/3).
