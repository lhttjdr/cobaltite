---
id: T0292
title: "T0271 S4b: JDBC byte access measured (getCHAR/setCHAR), implement or refuse"
owner: java-engineer
priority: high (Japanese)
size: M
estimate_h: 1.5
actual_min: 38
progress: 100
state: merged
worktree: ../koopa-rs-t0292-sql-bytes-s4b
branch: t0292-sql-bytes-s4b
depends: [T0291, T0253]
claims: [see T0271 Result step S4b]
evidence: [tasks/T0271-sql-byte-values.md Result (design, step table)]
commits: [ca36c2d89, 1bde6dc9e, 7edd5b17c]
updated: 2026-12-23 10:42
---

## Brief

Step S4b of T0271; scope, claims and tests are in tasks/T0271-sql-byte-values.md, Result, step S4b. Every commit stays green. Scratch files in your own scratchpad subfolder.

## Time
- 2026-12-23 09:58 → 10:10 java-engineer (12 min)
- 2026-12-23 10:11 → 10:31 java-engineer (20 min)
- 2026-12-23 10:36 → 10:42 java-engineer (6 min)

## Log

- 2026-12-23 09:58 java-engineer: state running; registered in ec2.md. JA16SJIS container (1522) not on the box (only cobaltite-oracle 1521; image not built, a build takes 30-40 min, not started).
- 2026-12-23 10:00 java-engineer: JDBC Developer's Guide 19 and 23, chapters "Globalization Support" (GUID-CE02B998) and "Oracle Extensions" (4.4.3 Class oracle.sql.CHAR, GUID-CFA6BCB6), into reference/oracle/jdbc-{19,23}-developers-guide/ (README rows; SHA256SUMS lines appended, the file is not sorted).
- 2026-12-23 10:02 java-engineer: probes on 1521 (AL32UTF8, ojdbc11 23.26.2): a JA16SJIS CHAR needs orai18n.jar (ORA-17056 without); with it setCHAR of JA16SJIS 8790 and 81E0 both store U+2252, ED40/FA5C both U+7E8A, 85 gives ORA-17154; setBytes on VARCHAR2 binds a RAW (stores hex text). getBytes/getCHAR give the column bytes.
- 2026-12-23 10:04 java-engineer: key probe: setCHAR(new CHAR(X'8790', AL32UTF8)) at the AL32UTF8 DB stores 87,90 as they are; getBytes/getCHAR give 8790, getString U+FFFD U+FFFD. A CHAR in the DB set passes its bytes unconverted (the manual says UCS2 always), so Java could send and get bytes at a DB of the NLS set.
- 2026-12-23 10:06 java-engineer: test jdbc_keeps_the_bytes_of_the_set_of_the_database (cli tests/oracle.rs, ignored without DB) -> 1/1 on EC2 1521 (first run failed only on c.commit() under autocommit, removed).
- 2026-12-23 10:08 java-engineer: docs evidence.md (new section #jdbc-bytes, correction note on the T0251 bullet), input.md, java.md, compatibility.md en/zh/ja: no longer "JDBC has no bytes"; the runtime does not use them yet. check -p cobaltite-cli --features oracle --tests: 0 warnings; manual_pages 2/2. Commit ca36c2d89.
- 2026-12-23 10:10 java-engineer: stopped: the implementation needs CobolSql.java (PM: ask first) and a JA16SJIS DB to verify. progress 45 (basis: 6 deliverables; download, measurement on 1521, evidence, docs done; measurement on 1522, byte implementation and log fix open; the implementation is the largest). Remaining estimate 2.5 h raw. state blocked.
- 2026-12-23 pm: created from the T0271 design.

- 2026-12-23 10:11 java-engineer: PM approved CobolSql.java changes (write path, Bind construction, log call ~5808); resumed, state running.
- 2026-12-23 10:20 java-engineer: Bind.sent (host bytes, non-ASCII) from chars() via an identity map (sentBytes, keptTrim for trimmed texts); Jdbc binds it with setChars (oracle.sql.CHAR by reflection, set id from NLS_CHARSET_ID at CONNECT when NLS set == DB set); asTheyAre skips changed texts bound as bytes (not in PL/SQL blocks); Logged writes Bind.sent bytes and statement texts with Database.codes(textCodes).
- 2026-12-23 10:27 java-engineer: EC2: cobaltite-java all tests green (sql 138/138); cli oracle (1521) 9/9 then 10/10 with the new test; check -p cobaltite-cli --features oracle --tests 0 warnings. A temporary stderr trace (reverted, not committed) showed setChars runs with set 873.
- 2026-12-23 10:31 java-engineer: commit 1bde6dc9e (code, tests, docs en/zh/ja). Receive side (getBytes into byte values, dropping fetchedText) not done: needs a Chars value through all put paths of CobolSql.java (S2b-sized). progress 75 (basis: send bytes + log + docs done; receive open). Remaining estimate 2 h raw.

- 2026-12-23 10:42 java-engineer: review fixes 7edd5b17c: asTheyAre ordered list (first changed named); BYTES_KEPT has every CONNECT connection (-1 other set), unknown -> internal error, no setString fallback; ORA-17056 in setChars -> refusal naming orai18n.jar; probe test pins ORA-17056; docs say all host variables in PL/SQL blocks stay refused, java.md Tests sentence restored. GUID-CE02B998: manual_pages scans only compatibility(-notes).md, which do not cite it. EC2: check 0 warnings, cli oracle 10/10, java sql 138/138, manual_pages 2/2. Not testable on 1521: two changing variables (UTF-8 bytes always round-trip; needs JA16SJIS, T0293) and the orai18n refusal end to end.

## Result

Done (ca36c2d89): JDBC guide chapters 19/23 in reference/oracle. Measured on 1521: an oracle.sql.CHAR in the DB set goes with its bytes as they are, getBytes/getCHAR give the column bytes, setBytes binds a RAW, a CHAR of another set goes through UCS2 (JA16SJIS 8790 and 81E0 -> U+2252). Test jdbc_keeps_the_bytes_of_the_set_of_the_database (1/1). Docs corrected (en/zh/ja). No Java runtime change.

Open:
- Bytes in Java at a DB of the NLS set: Bind values as byte[] (send by setCHAR(new CHAR(bytes, CharacterSet.make(dbId)))), fetch by getBytes into a byte Value, Chars puts in CobolSql.java; then drop the codesKept/fetchedText refusals there. Needs CobolSql.java (put paths, Bind construction, the codesKept call ~5808): PM approval. orai18n.jar may be needed for a JA16SJIS CHAR even at a JA16SJIS DB (unmeasured).
- Java log 81E0 vs 8790: Logged needs the codes of the text (one call in CobolSql after codesKept, ~5808) or byte Binds; same approval.
- Verify at a JA16SJIS DB (1522): the image has to be built (30-40 min, tools/oracle-db.sh); fits T0293.

Session 2 (1bde6dc9e): at a DB of the NLS_LANG set Java sends host-variable bytes as oracle.sql.CHAR (Bind.sent, setChars); refusal of changed bytes dropped for those binds (not PL/SQL block host tables); the Java DB log writes bind bytes and texts with their codes like ODPI-C (8790, not 81E0). Tests: dynamic_text_with_other_codes_in_java (log equality with a bound X'8790'), host_bytes_in_java_at_the_set_of_the_database_guid_372a5104; cli oracle 10/10, cobaltite-java all green.
Still open: receive side (getBytes -> byte value through the put paths, then drop fetchedText at the same set); statement-text codes at the same set (codesKept still refuses; could go as bytes too); table elements of PL/SQL blocks.

## Notes for others
- 2026-12-23 10:42 java-engineer (for T0293): at 1522 add a program with two host variables X'8790' in a PL/SQL block and compare run/Java messages (first named); and a Java run without orai18n.jar must give the withoutOrai18n refusal.
- 2026-12-23 10:31 java-engineer (for T0293): tests/oracle_sjis.rs has no Java leg; add one there (translate, javac, ojdbc11 as in tests/oracle.rs) with <name>.java.out after measuring at 1522: expected STORED of 8790/ED40 now equal to run; FETCH back still refused in Java (fetchedText) until the receive side is done.
- 2026-12-23 09:57 pm: scope added from T0291 review (tasks/T0291-sql-bytes-s4a.md Log): S4a items deferred here: byte[] values, Chars puts, Database interface in bytes (Java); Java DB log bytes 81E0 vs 8790.
- 2026-12-23 09:57 pm: dispatched from t0291-sql-bytes-s4a df14602e6 (review passed).
- 2026-12-23 10:11 pm: ca36c2d89 (docs+evidence+1521 measurement) noted; estimate raised 1.0 -> 2.5 h (scope: Java byte binds/fetch/log, as deferred from S4a); CobolSql.java edits approved (away from textInNlsLang); JA16SJIS measurement folded into T0293.
- 2026-12-23 10:32 pm: 1bde6dc9e verified (trailers, clean). Send side closes this task (estimate cut to the part done, 1.5 h); receive side (getBytes through all CobolSql write paths, codesKept for same-charset statement text) split into T0314. Review dispatched.
- 2026-12-23 10:36 pm: review not passed (reviewer ~25 min): asTheyAre order nondeterministic; java.md:141 fragment; bytesKept silent setString fallback; setChars ORA-17056 without orai18n must be a refusal; docs claim narrower block refusal than code; GUID-CE02B998 check. Sent back with all six.
- 2026-12-23 10:42 pm: 7edd5b17c verified (6 items); accepted without re-review; ready-to-merge, batch 221. Two-variable message test and orai18n end-to-end test go to T0293 (need JA16SJIS).
- 2026-12-23 11:21 pm: merged in batch 221 (main 281986121, 2947/0).
