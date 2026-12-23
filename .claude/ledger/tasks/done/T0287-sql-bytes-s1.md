---
id: T0287
title: "T0271 S1: Chars type and byte-valued Database boundary (bridge keeps it green)"
owner: procobol-engineer
priority: high (Japanese)
size: M
estimate_h: 1.5
actual_min: 31
progress: 100
started: 2026-12-23 06:58
state: merged
worktree: ../koopa-rs-t0287-sql-bytes-s1
branch: t0287-sql-bytes-s1
depends: []
claims: [see T0271 Result step S1]
evidence: [tasks/T0271-sql-byte-values.md Result (design, step table)]
updated: 2026-12-23 07:30
finished: 2026-12-23 07:23
commits: [a69d3f602]
---

## Brief

Step S1 of T0271; scope, claims and tests are in tasks/T0271-sql-byte-values.md, Result, step S1. Every commit stays green. Scratch files in your own scratchpad subfolder.

## Time
- 2026-12-23 06:58 → 07:23 procobol-engineer (25 min)
- 2026-12-23 07:24 → 07:30 rules-reviewer (6 min)

## Log

- 2026-12-23 pm: created from the T0271 design.
- 2026-12-23 06:58 procobol-engineer: started; read T0271 design S1, database.rs, to_database.rs, oracle.rs, interpreted.rs, lob/database.rs, Java Logged.
  plan (same session): byte Chars/Bind/Failed in database.rs; bridge in to_database (charset of NLS_LANG from the description, exact codec); Oracle identity except cells and CLOB write pieces (S2b); Interpreted converts NLS<->String and NLS<->UTF-8 inner; Logged ["bytes",hex]; Java Logged encodes with the client set (needs op.lobKind on Write in CobolSql.java, 1 line).
- 2026-12-23 07:12 procobol-engineer: EC2 check --workspace --tests 0 warnings; description --features oracle --tests clean.
- 2026-12-23 07:16 procobol-engineer: -p cobaltite-description 28/28 after one test fix (JA16SJIS encodes U+00E9 as its replacement X'8148' as Oracle does; refusal now tested with US7ASCII); interp --test sql 128/128 (130 in a later run with java); manual_pages 2/2; -p cobaltite-java all binaries ok (20 result lines, 0 failed).
- 2026-12-23 07:19 procobol-engineer: COBALTITE_ORACLE_KEEP=1 tools/oracle-test.sh (AL32UTF8 Free, port 1521): description 33/33 incl. texts_go_as_bytes, clobs_and_the_statement_cache, cases_of_plsql_by_oracle; cli --test oracle 5/5.
- 2026-12-23 07:22 procobol-engineer: docs input.md en/zh/ja (log byte form); manual_pages 2/2; commit a69d3f602. progress 100 (all S1 items of the T0271 step table done and green).

- 2026-12-23 07:30 rules-reviewer: reviewed a69d3f602 (read-only, no build). Oracle-direct bridge (InText/Texts) = old Codec put/got/message exactly (same messages; vendor DbError::message is from_utf8_lossy, so the lossy fallback is not new). Findings, most severe first:
  - M1 (confirmed, behaviour change): plsql="interpreter" + NLS_LANG: texts now go Texts::put (NLS encode_exact) -> Interpreted decode -> UTF-8 inner connection; before, the Unicode text reached the inner DB unchanged. Scenario: NLS_LANG=JAPANESE_JAPAN.JA16SJIS, source in UTF-8, `INSERT INTO T VALUES ('é')`: before stores é, now X'8148' -> ？ (silent replacement); NLS_LANG=false: before ran, now refused "the character é ... in a text for the database". Same for binds/CLOB pieces/table elements. Contradicts "unchanged except the log"; no test. Decide (OCI-like, then test+doc) or keep the old path for Interpreted until S2a/S3. to_database.rs InText::chars, interpreted.rs Program::inward/text.
  - L2 (confirmed path, reachability doubtful): Java Logged.chars (CobolDatabase.java ~2410) throws CobolSql.Wrong when the text is not encodable in the NLS set: turning cobaltite.database.log on can refuse a statement that runs without it. Rust's Logged cannot fail. Log should not decide execution.
  - L3: oracle.rs Codec::fail trims bytes with trim_ascii_end; before Unicode trim_end (U+3000, U+00A0, U+0085 at the end now kept). Edge.
  - L4: interpreted.rs Program doc says "decoded strictly", but Charset::decode gives U+FFFD for no-char SJIS/EUC codes (X'85'); safe in S1 (bridge only sends encode output), but in S2a raw host bytes reach Interpreted: keep Executing::chars' `changed` record on the byte path or the T0249 refusal is lost.
  - L5 (for S2a): Chars From<&str>/From<String> = UTF-8 bytes regardless of connection set; footgun once non-ASCII texts are built on an SJIS connection. Suggest ASCII-only (debug_assert) or a named Chars::utf8.
  - L6: failed_inner/out_failed turn a non-UTF-8 message of the inner connection into Refused (SQLCODE lost) where it was a lossy Database error; unreachable on a UTF-8 connection in practice.
  - L7 docs: input.md en/zh/ja says the log has NLS_LANG bytes; with plsql="interpreter" Logged wraps the inner UTF-8 connection, so it logs UTF-8. One sentence in 3 languages.
  - L8 process: CobolSql.java edited while T0286 (running) claims CobolSql.java; noted by owner, merge likely clean.
  - Known, not new: Rust exact mode logs X'8790' as 8790, Java decodes it to U+2252 and logs 81E0 (differing DB/client sets); before both differed too (escape vs ≒). S4a.
  - OK: 5C trail byte: no byte search in S1 (trim_ascii_end bytes 09-0D/20 are never SJIS/EUC/GBK trail bytes; ascii() checks the whole buffer). Tests name PG 12.2 4-33 / GUID-372A5104; Java log form covered by in_java_with_the_database (nls.cbl JA16SJIS), no Java-specific test. zh/ja CJK spacing correct. compatibility.md correctly unchanged.

## Result
Commit a69d3f602 on t0287-sql-bytes-s1 (from 406f4f811).

Done (S1 of T0271):
- `database.rs`: `Chars(Vec<u8>)` (Debug ASCII as text, else X'hex'); own `Bind { value: Option<Chars> }`, `Failed::Database { message: Chars }`, `Answered`; `Bound::Table` elements, RETURNING rows, `Described.name`, statement texts are `Chars`; `LobData { Bytes, Chars (CLOB), National(String) (NCLOB) }`; `Texts` (pub): charset of NLS_LANG of the description, exact codec put/got/message (the temporary bridge; S2b deletes its escapes).
- Logged: non-ASCII Chars as `["bytes","<hex>"]`; NCLOB write as a string. Java `Logged` mirrors it (`textsCharset`, `chars()`); CobolSql.java: one line `op.lobKind = kind` on LOB WRITE so the log tells NCLOB (outside the S1 claim list, near T0286 only by file; noted).
- `oracle.rs`: binds, SQL text, table elements, RETURNING, describe names, ORA messages (bytes, ASCII-trimmed), CLOB READ are identity. Still decoded: cells (`Value::Text`) and CLOB WRITE pieces (decoded and re-encoded to cut 8191-character pieces) – for S2b.
- `interpreted.rs`: `with_client(NLS set)`; program side NLS bytes <-> interpreter Strings (strict decode/encode as Oracle converts: JA16SJIS puts its replacement for a missing character), pass-throughs transcode NLS <-> UTF-8 to the inner connection; Inner converts String <-> UTF-8.
- `to_database.rs`: `InText` wraps the Database with `Texts` and a String `Given` enum for blocks; `lob/database.rs`: CLOB write/read and messages through `Texts`; cli `schema.rs` uses `Texts`; cli tests/oracle.rs: 4 execute calls take `&"..".into()`.
- Tests: database.rs `texts_are_bytes_of_the_connection_guid_372a5104` (log form, Debug, Texts); interpreted.rs `the_interpreter_takes_the_bytes_of_nls_lang_guid_372a5104`; oracle.rs JA16SJIS tests rewritten on bytes.

Not done here (later steps): host values and puts in bytes (S2a/S2b), escapes deleted (S2b), SQL Codes (S3), Java values (S4a/b), JA16SJIS suite (S5). compatibility.md unchanged: no support change (only the log form).

## Notes for others
- 2026-12-23 07:23 procobol-engineer (for PM/T0286): CobolSql.java got one line in lobWrite (`op.lobKind = kind;`, about line 9895) for the log writer; far from T0286's RAW/ROWID lines, merge should be clean.
- 2026-12-23 06:58 pm: dispatched from main 4bef3684a.
- 2026-12-23 07:24 pm: a69d3f602 verified; rules-reviewer dispatched; T0288 branched from it.
- 2026-12-23 07:30 pm: review back. M1 decided: the interpreter mode converts at the NLS_LANG edge like OCI (same as direct). M1, L2-L5 and L7 are fixed in T0288 branch; merge T0287 only together with T0288.
- 2026-12-23 09:11 pm: 6988295d8 verified (LOB READ regression fixed); T0287+T0288+T0289 ready; merge with T0290+T0279 when T0279 is done.
- 2026-12-23 09:31 pm: merged in batch 217 (main 8b5dbcda5, 2902/0, NIST unchanged).
