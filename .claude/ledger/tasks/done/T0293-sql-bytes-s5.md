---
id: T0293
title: "T0271 S5: end-to-end JA16SJIS suite and docs"
owner: procobol-engineer
priority: high (Japanese)
size: M
estimate_h: 1.0
actual_min: 30
progress: 100
state: merged
worktree: ../koopa-rs-t0293-sql-bytes-s5
branch: t0293-sql-bytes-s5
depends: T0292, T0314
claims: [see T0271 Result step S5]
evidence: [tasks/T0271-sql-byte-values.md Result (design, step table)]
commits: [1f934bdaa]
updated: 2026-12-23 12:35
---

## Brief

Step S5 of T0271; scope, claims and tests are in tasks/T0271-sql-byte-values.md, Result, step S5. Every commit stays green. Scratch files in your own scratchpad subfolder.

## Time
- 2026-12-23 12:05 → 12:35 procobol-engineer (30 min)

## Log

- 2026-12-23 pm: created from the T0271 design.
- 2026-12-23 12:05 procobol-engineer: started; registered in ec2.md; JA16SJIS image build started on the box (oracle-db.sh, background).
- 2026-12-23 12:13 procobol-engineer: wrote 9 programs in tests/oracle-sjis (clob, table, returning, glm/SQLGLM, name/ANSI descriptor NAME, dynamic-8790, dynamic-two, static-8790 Shift_JIS source, block-two PL/SQL with two host vars), .out guesses to be fixed by measurement; oracle_sjis.rs gets args files, run log, Java leg with and without orai18n.jar (NEED_ORAI18N), JDBC probe test jdbc_keeps_the_bytes_in_ja16sjis; tests/jdbc/mod.rs shared ojdbc/orai18n download (oracle.rs uses it); oracle.rs: Java in the static-text database case, dynamic Java test inserts and reads back with ASCIISTR. progress 15 (basis: programs+harness written, nothing measured yet; ~6 deliverables: harness, programs, measurements, notes items, docs, check).
- 2026-12-23 12:20 procobol-engineer: JA16SJIS image + DB up on 1522 (built in this session). First run: run/compiled match except clob (DB returns X'81E0') and dynamic-two (refused, as docs say). Java at JA16SJIS: setCHAR(JA16SJIS) with orai18n stores 8790->81E0, ED40->FA5C; getBytes gives UTF-8 (E28992) with or without orai18n; SQLERRMC/SQLGLM and descriptor NAME come as 81E0. So T0292/T0314 keep bytes only at AL32UTF8 DBs; Java silently differs at JA16SJIS (Java defect, outside claims).
- 2026-12-23 12:27 procobol-engineer: pinned: probe jdbc_converts_the_bytes_in_ja16sjis_guid_cfa6bcb6; Java refusals as <name>.java.out (dynamic-8790, static-8790 codesKept; block-two first host variable FIRST-TXT, same as run with plsql=interpreter: block_with_the_interpreter_names_the_first_host_variable); JAVA_NOT_YET lists 10 programs with reason; NEED_ORAI18N 7 programs refused naming orai18n.jar without it. oracle_sjis 3/3, oracle.rs 4 selected 4/4.
- 2026-12-23 12:30 procobol-engineer: took t0314 tip 3eb3923d8 (ff, uncommitted changes stashed; compatibility.md conflict resolved by reapplying my edits on upstream). Java now refuses CLOB fetch with a two-code char: clob-8790.java.out. Reran: oracle_sjis 3/3, oracle.rs 4/4, manual_pages 3/3, check -p cobaltite-cli --features oracle --tests 0 warnings (earlier workspace check 0 warnings). Commit 1f934bdaa.

## Result

Commit 1f934bdaa in t0293-sql-bytes-s5 (on t0314 tip 3eb3923d8). Never red.

- tests/oracle-sjis: 9 new programs (clob, table, returning, glm/SQLGLM, name/ANSI NAME with .args DYNAMIC=ANSI, static-8790 Shift_JIS source with .args, dynamic-8790, dynamic-two, block-two); 15 programs total; `<name>.java.out` for Java refusals (block-two, clob-8790, dynamic-8790, static-8790).
- tests/oracle_sjis.rs: args files, run database log, Java leg (translate, javac, ojdbc11 with and without orai18n.jar, log compared with run's), NEED_ORAI18N (7), JAVA_NOT_YET (10, with reason); new tests jdbc_converts_the_bytes_in_ja16sjis_guid_cfa6bcb6 and block_with_the_interpreter_names_the_first_host_variable.
- tests/jdbc/mod.rs: ojdbc11 + orai18n 23.26.4.0.0 from Maven Central, SHA-1 checked; oracle.rs uses it.
- oracle.rs: static_text_with_the_codes_of_the_source_guid_372a5104 runs Java in the "database" case (STORED \2252, same log); dynamic_text_with_other_codes_in_java_guid_372a5104 inserts and reads back with ASCIISTR.
- Measured at JA16SJIS (both NLS_LANG and DB): run and compiled keep bytes everywhere (host vars, host table, RETURNING, SQL-stored, SQLERRMC/SQLGLM, descriptor NAME, static/dynamic text); two codes in one dynamic text refused; CLOB comes back X'81E0' (Oracle converts; NCLOB rule in Globalization Guide 19 "Programming with Unicode").
- Main finding: the Oracle JDBC thin driver keeps no bytes at a JA16SJIS DB: setCHAR(JA16SJIS CHAR) with orai18n converts (8790->81E0, ED40->FA5C), getBytes/getCHAR give UTF-8 with or without orai18n. So Java (T0292 setChars, T0314 getBytes) stores/fetches other bytes than run WITHOUT refusing; messages (SQLERRMC/SQLGLM) and column names come as 81E0. Listed as JAVA_NOT_YET; documented in evidence.md#jdbc-bytes, input.md, compatibility.md.
- Tests (EC2): oracle_sjis 3/3 (JA16SJIS 1522), oracle.rs selected 4/4 (1521), manual_pages 3/3, cargo check --workspace --tests and -p cobaltite-cli --features oracle --tests 0 warnings.
- Docs en/zh/ja: input.md (Tests at JA16SJIS paragraph, the "not tested" line), evidence.md#jdbc-bytes (JA16SJIS measurement), compatibility.md (Pro*COBOL bullet and EXEC SQL Java row).
- Not done from the S5 list: none of the program kinds left; ORA-17056 text pinned through "only with orai18n.jar on the class path".
- Open (needs a Java task, outside my claims: CobolDatabase.java/CobolSql.java, T0282 there): at a DB whose set the thin driver converts (JA16SJIS; how to tell: compare CharacterSet round trip or DB charset not in AL32UTF8/UTF8/US7ASCII/WE8ISO8859P1?), Java must refuse binds of non-ASCII bytes, fetch of characters with more than one code, and non-ASCII messages/names, instead of silently differing. Then empty JAVA_NOT_YET.

## Notes for others
- 2026-12-23 09:57 pm: scope added from T0291 review: test at a JA16SJIS (same-charset) database (a) Java codesKept "not supported in Java" refusal, (b) Java dynamic text with two codes of one character refused; also run Java in the oracle.rs:981 "database" case comparing STORED \2252, and change dynamic_text_with_other_codes_in_java_guid_372a5104 (oracle.rs:1019) to insert and read back with ASCIISTR. Cite static_text_with_the_codes_of_the_source_guid_372a5104 as the measurement for "a database of another charset converts the code".
- 2026-12-23 10:11 pm: from T0292: measure JDBC on the JA16SJIS database too (setCHAR with db charset bytes, getBytes), see tasks/T0292-sql-bytes-s4b.md and evidence.md#jdbc-bytes.
- 2026-12-23 10:36 pm: relayed from T0292 review (tasks/T0292-sql-bytes-s4b.md): on 1522 JA16SJIS pin that Java really binds X'8790' via setChars (AL32UTF8 test cannot tell setChars from setString); measure ORA-17056 / orai18n.jar on the JA16SJIS database and check T0292 refusal text.
- 2026-12-23 10:42 pm: from T0292 (tasks/T0292-sql-bytes-s4b.md Notes): on 1522 add (a) two changing host variables in a PL/SQL block, run vs Java name the same first variable; (b) end-to-end refusal naming orai18n.jar when it is missing.
- 2026-12-23 12:03 pm: dispatched from t0314-sql-bytes-fetch 5b09f870d (T0314 in review); T0282 is changing CobolSql.java and description sql binds in parallel: keep to test files, image script and docs where possible.
- 2026-12-23 12:09 pm: note: T0314 (your base) is being fixed (WHERE CURRENT OF rowid, CLOB bytes); merge the new t0314-sql-bytes-fetch tip before you commit.
- 2026-12-23 12:35 procobol-engineer (for PM): needs a Java task (CobolDatabase.java/CobolSql.java, after T0282): at a JA16SJIS database the JDBC driver converts setCHAR bytes and getBytes gives UTF-8 (jdbc_converts_the_bytes_in_ja16sjis_guid_cfa6bcb6), so Java silently differs from run for 10 programs (JAVA_NOT_YET in apps/cobaltite-cli/tests/oracle_sjis.rs). It must refuse there (binds of non-ASCII bytes, fetch of two-code characters, non-ASCII messages and column names) and then empty JAVA_NOT_YET. The JA16SJIS container on the box stays up until the box ends.
- 2026-12-23 12:35 pm: 1f934bdaa verified (trailer, clean, no downstream wording, 36 files, tests/docs). Tests and docs only, finding pinned by probe test: no separate review. ready-to-merge (contains T0314). Java refusal at converting databases folded into T0323.
- 2026-12-23 12:58 pm: merged in batch 225 (main 4a2d4fcd5, 2993/0, oracle_sjis 3/3).
