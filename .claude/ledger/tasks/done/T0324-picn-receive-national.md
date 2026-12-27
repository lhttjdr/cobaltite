---
id: T0324
title: "PIC N receive side: INTO/FETCH/RETURNING in the national character set (no silent replacement character)"
owner: procobol-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 72
progress: 100
state: merged
worktree: ../koopa-rs-t0324-picn-receive
branch: t0324-picn-receive
depends: [T0282, T0314, T0323]
claims: [crates/cobaltite-description sql (receive into PIC N), oracle back end, crates/cobaltite-java CobolSql.java fetch into PIC N, apps/cobaltite-cli tests/oracle.rs lists, tests/oracle samples, docs input.md compatibility.md en/zh/ja]
evidence: [CHARSET_PICN=NCHAR_CHARSET default: Pro*COBOL 19 14.8.5; 12.2 4.9.6.2, 4-34]
updated: 2026-12-23 14:21
commits: [80bac4ec7, cc0ceb0f7, 2ed782ac5]
---

## Brief

From T0282 Open (tasks/T0282-procobol-pic-n-nvarchar2.md, Result): PIC N host variables are now sent as NVARCHAR2 (AL16UTF16), but INTO / FETCH / SELECT INTO / RETURNING into PIC N still receive CHAR data in NLS_LANG's set, and a character of a VARCHAR2 column that NLS_LANG lacks is silently replaced. A silent wrong value is a defect: receive PIC N in the national character set (define the column as national / NCHAR fetch), so the item gets AL16UTF16 of the real character; where that is not possible, refuse. Same in interpreter, compiled and Java (getNString / the T0314 fetch path). Also add picn-table-block to REFUSED_ALSO_IN_JAVA in tests/oracle.rs. Branch from T0323's reviewed tip (T0314 + T0282 merged in). Done: Oracle tests on EC2 (run/compiled/Java byte for byte), page IDs, docs en/zh/ja, 0 warnings, committed.

## Time
- 2026-12-23 13:03 → 13:51 procobol-engineer (48 min)
- 2026-12-23 13:57 → 14:21 procobol-engineer (review round, 24 min)

## Log

- 2026-12-23 pm: created from T0282 Open.
- 2026-12-23 13:03 procobol-engineer: started; reading T0282 Result and the receive path.
- 2026-12-23 13:25 procobol-engineer: code written (Rust + Java + samples + docs en/zh/ja). Design: Cursor::nationals (runtime + IR cursor_locators, like locators); Database::open gets nationals; oracle.rs defines PIC N columns as NVARCHAR2 (national_define), RETURNING National (NVARCHAR2 out); LONG/CLOB/LONG RAW into PIC N refused (national_refused); FETCH into PIC X of a national-defined column refused before fetch; cursor variable into PIC N refused where NLS_LANG lacks DB chars (national_lossless); Value::Chars into PIC N (descriptors) via national_received (same rule). Java: forRows defineColumnType(NVARCHAR, FORM_NCHAR), getNString, Open.nationals, Logged logs nationals only when some (old logs unchanged). Outside claims but needed for the signature: crates/cobaltite-ir/src/sql.rs (cursor_locators), crates/cobaltite-runtime/src/sql.rs (Cursor field), apps/cobaltite-cli/src/schema.rs (one open call). cargo check workspace --tests and description/cli with oracle feature: 0 warnings. progress 55% (code+docs done; tests and measurement left).
- 2026-12-23 13:27 procobol-engineer: EC2 test batch started (interp sql, java sql, ir, manual_pages, oracle-test.sh with JA16SJIS start): ~/t0324-test.log.

- 2026-12-23 13:40 procobol-engineer: first EC2 run: interp --test sql 139/139, java --test sql 148/148, ir ok, manual_pages 3/3, description --features oracle 44/44 (the new unit test passes: VARCHAR2 é and U+1F600 come whole through the NVARCHAR2 define at a JA16SJIS client), oracle_sjis 3/3; cli oracle 7/10: picn-receive answers lacked the OPEN answer and the .out padding; Java RETURNING NVARCHAR gave ORA-17068; samecharset-bytes-picn no longer refused (it now gets the conversion of Oracle).
- 2026-12-23 13:45 procobol-engineer: measured samecharset-bytes-picn with NLS_NCHAR AL16UTF16: PIC N gets 3042 FFFD (Oracle converts X'FF' to U+FFFD), moved to tests/oracle with .out/.toml (Rust and Java equal). Java RETURNING National registers VARCHAR + getString (the driver gives the DB characters, no NLS_LANG step). Added oracle-sjis/picn-8790 (X'8790' of a VARCHAR2 into PIC N = U+2252; harness NLS_NCHAR AL16UTF16, PROGRAM_COUNT 16; outside claims: tests/oracle_sjis.rs).
- 2026-12-23 13:50 procobol-engineer: EC2 rerun: cli --test oracle 10/10 (run, compiled, interpreter beside the DB, answers, Java with equal logs, refused incl. Java), --test oracle_sjis 3/3 (16 programs, JA16SJIS 1522), 0 warnings. target/tmp and release deleted. Committed 80bac4ec7.
- 2026-12-23 13:58 procobol-engineer: review round started (5 points from PM). Merged t0323-java-send-raw 0bc143f69 (conflicts: compatibility.md en/zh/ja NLS_LANG line theirs + PIC N line ours; oracle_sjis PROGRAM_COUNT 18).
- 2026-12-23 14:08 procobol-engineer: review fixes written. Rust: national_refused(n) uniform LONG/LONG RAW/CLOB text; descriptor/SQLDA FETCH of a cursor with national columns refused. Java: same refusal texts; RETURNING National with setFormOfUse(FORM_NCHAR)+getNString; NVARCHAR define size TEXT_BIND (as Rust bytes, no getPrecision cut); Value.nlsData marks CHAR/CLOB texts in NLS_LANG set, checked in asReceived/give via nationalReceived (= national_received). Samples: oracle-refused picn-descriptor-char (ANSI GET DESCRIPTOR into PIC N), picn-descriptor-mixed, picn-longraw (all in REFUSED_ALSO_IN_JAVA); oracle-sjis picn-returning (PROGRAM_COUNT 19); picn-receive + VARCHAR2(2 CHAR) e-acute U+1F600. Method 4: no sample, SQLDA gets bytes of the SELDVTYP code, no national code in Table 11-2 (11-12); documented. cargo check workspace --tests: 0 warnings. EC2 tests running.
- 2026-12-23 14:20 procobol-engineer: EC2 (box i-063ad19e74da6462c): check workspace --tests 0 warnings; cli --test oracle 10/10 (25 refused programs incl. 3 new, run/compiled/Java), oracle_sjis 3/3 (19 programs, picn-returning gives e-acute in Java too: setFormOfUse works), description --features oracle 44/44, java --test sql 148/148, interp --test sql 139/139, manual_pages 3/3. Fixes during the run: .why without the host name (Rust names it :TXT); Java asReceived checks Value.chars too (kept bytes at AL32UTF8) and the cut descriptor copy keeps nlsData. Commit 2ed782ac5 (merge cc0ceb0f7 of t0323 0bc143f69 before it). progress 100: all 5 review points done and tested.

## Result
Review round (2ed782ac5, after merging t0323-java-send-raw 0bc143f69 as cc0ceb0f7):
- 1 Java RETURNING into PIC N: setFormOfUse(FORM_NCHAR) + registerReturnParameter VARCHAR + getNString; NVARCHAR2 e-acute at JA16SJIS now equal to Rust (oracle-sjis/picn-returning). Docs sentence corrected.
- 2 GET DESCRIPTOR of CHAR data into PIC N where NLS_LANG is lossy: Java refuses as Rust (Value.nlsData set for CHAR/CLOB texts, chars too; nationalReceived in asReceived/give); oracle-refused/picn-descriptor-char. Method 4: no sample, the SQLDA gets bytes of the SELDVTYP code and Table 11-2 (11-12) has no national code: documented in input.md.
- 3 Java NVARCHAR define size TEXT_BIND (no getPrecision cut); picn-receive has VARCHAR2(2 CHAR) with e-acute U+1F600.
- 4 One LONG/LONG RAW/CLOB message in Rust and Java; oracle-refused/picn-longraw.
- 5 Descriptor/SQLDA FETCH of a cursor with national columns refused in Rust and Java; oracle-refused/picn-descriptor-mixed.
- Docs en/zh/ja: input.md, compatibility.md Pro*COBOL bullet. The three refused samples are in REFUSED_ALSO_IN_JAVA.

Round 1:
Commit 80bac4ec7 on t0324-picn-receive (from t0323-java-send-raw f7511024e; T0323 had no newer commits).

Done:
- PIC N receives in the national character set (CHARSET_PICN=NCHAR_CHARSET, 26 14.8.5; 12.2 4.9.6.2 on 4-34): SELECT INTO and FETCH define PIC N columns as NVARCHAR2 (oracle.rs national_define; cursors via Cursor::nationals from IR cursor_locators, given to Database::open), RETURNING binds an NVARCHAR2 (Returning::National). The same through the PL/SQL interpreter beside the DB (Interpreted passes nationals; rows_out keeps AL16UTF16), compiled, and Java (defineColumnType with FORM_NCHAR + getNString; RETURNING as VARCHAR because ojdbc refuses NVARCHAR there, ORA-17068).
- Refused before fetching (Rust and Java): LONG/CLOB/LONG RAW into PIC N (national_refused), FETCH into PIC X of a column which another FETCH puts into PIC N, a cursor variable into PIC N where NLS_LANG is neither Unicode nor the DB set (national_lossless). Value::Chars into PIC N (descriptors) goes through national_received (same rule) in Rust.
- set_host/setHost: no fetched_text two-code check for PIC N (the character is exact now).
- Log: "open" gets the nationals list only when some are true (existing logs unchanged); "returning" writes "National".
- Tests: unit pic_n_is_fetched_in_the_national_character_set_14_8_5; tests/oracle/picn-receive (+.toml, .interpreter); tests/oracle/samecharset-bytes-picn (moved from oracle-refused: now 3042 FFFD as Oracle converts it); oracle-refused picn-clob, picn-fetch-mixed, picn-variable; REFUSED_ALSO_IN_JAVA += picn-clob, picn-fetch-mixed, picn-table-block, picn-variable; oracle-sjis/picn-8790.
- EC2: check workspace --tests and description/cli with oracle: 0 warnings; interp sql 139/139; java sql 148/148; ir ok; manual_pages 3/3; description --features oracle 44/44; cli oracle 10/10; oracle_sjis 3/3.
- Docs en/zh/ja: input.md (Character sets: receive paragraph, refusals, tests; the "not yet" removed), java.md, compatibility.md Pro*COBOL bullet. Version table cells unchanged (no level change).
- Outside the claims (needed by the signature or the test): crates/cobaltite-ir/src/sql.rs, crates/cobaltite-runtime/src/sql.rs, apps/cobaltite-cli/src/schema.rs (one open call), apps/cobaltite-cli/tests/oracle_sjis.rs.

Open:
- (fixed in the review round) Java differs from run in one untested case: CHAR data of an ANSI/Method 4 descriptor into a PIC N DATA item where NLS_LANG lacks DB characters (run refuses, Java takes the characters of the driver). Documented in input.md.
- Cursor variables into PIC N are refused where NLS_LANG is lossy (their columns are defined by the block); defining them would need per-FETCH defines.
- LONG RAW into PIC N is refused (defined as LONG for characters), a small over-refusal.

## Notes for others
- 2026-12-23 13:03 pm: dispatched from t0323-java-send-raw f7511024e (T0323 in review; contains T0282, T0293, T0314).
- 2026-12-23 13:52 pm: 80bac4ec7 verified (trailer, clean, no disallowed wording); outside-claims edits accepted (ir sql.rs, runtime sql.rs, cli schema.rs, oracle_sjis.rs). Review dispatched; the known Java/run difference (descriptor CHAR into PIC N) is a point for it. Based on f7511024e: T0323 0bc143f69 must be merged at batch.
- 2026-12-23 13:57 pm: review a5b7ff818 (25 min): 2 confirmed (Java RETURNING NCHAR lossy at non-Unicode; descriptor-into-PIC N refusal untested and missing in Java) + doubts 3-5 (define size, LONG RAW text, descriptor FETCH in mixed refusal). Sent back with merge of T0323 0bc143f69.
- 2026-12-23 14:21 pm: 2ed782ac5 verified (trailers incl. merge cc0ceb0f7, clean); review points fixed (targeted round); ready-to-merge. Contains t0323 0bc143f69.
- 2026-12-23 15:00 pm: merged in batch 228 (main 1f379949a, 3015/0, oracle 44+10+4).
