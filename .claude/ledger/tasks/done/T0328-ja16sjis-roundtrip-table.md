---
id: T0328
title: "JA16SJIS round trip of the characters where CP932 and Oracle's JA16SJIS may differ (wave dash, 815F, 817C, 8191/8192/81CA, gaiji F040-F9FC, invalid bytes)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 32
started: 2026-12-23 13:51
progress: 100
state: merged
worktree: ../koopa-rs-t0328-ja16sjis-roundtrip
branch: t0328-ja16sjis-roundtrip
depends: [T0323]
claims: [apps/cobaltite-cli/tests/oracle-sjis (new programs), tests/oracle_sjis.rs lists, docs input.md compatibility.md evidence.md en/zh/ja; product code only if a difference is found]
evidence: [Oracle Database Globalization Support Guide 19 (JA16SJIS, JA16SJISTILDE); T0293 Result]
updated: 2026-12-23 14:23
commits: [ef15d7cb3]
finished: 2026-12-23 14:23
---

## Brief

From the T0323 review (tasks/T0323-java-send-raw-bytes.md log): only 8790/ED40/81E0/FA5C are tested at the JA16SJIS database. Cobaltite decodes Shift_JIS with encoding_rs (WHATWG = CP932); Oracle's JA16SJIS (and JA16SJISTILDE) may map some codes differently. Add oracle-sjis programs that store and fetch, via run, compiled and Java: wave dash X'8160', X'815F', X'817C', X'8191', X'8192', X'81CA', a user-defined character F040 and F9FC, and invalid JA16SJIS bytes already in the database (inserted with UTL_RAW, fetched: U+FFFD, '?' or refusal). Every difference between Cobaltite and the database is a defect to fix (or refuse with the page), never a weakened test. Find what the Globalization Support Guide says about JA16SJIS vs JA16SJISTILDE first; record in evidence.md. Branch from main after T0323 merges.

## Time
- 2026-12-23 13:51 → 14:23 procobol-engineer (32 min)

## Log

- 2026-12-23 pm: created from the T0323 review (doubt 1).
- 2026-12-23 13:55 procobol-engineer: Globalization Support Guide 19 (E96349-17): Table A-4 (GUID-9529D1B5) only says JA16SJISTILDE differs in the wave dash and tilde; A.4 "Character Sets" (GUID-344E34CA): Oracle "does not document individual code page layouts" (Locale Builder); Tables 12-1/12-2 (GUID-EB114CE0): JA16SJIS 1880 UDC F040-F9FC, F040 = U+E000 (GUID-F40ADCD2). Saved appendix-A-locale-data-19.html, customizing-locale-data-19.html to reference/oracle/dl-nls.
- 2026-12-23 14:05 procobol-engineer: 14 programs round-8160/815f/817c/8191/8192/81ca/f040/f9fc, invalid-8540/81ad/eaa7/4182/82/8220 (row 1 by UTL_RAW then fetched, row 2 from a host variable). Measured: run and compiled keep every byte (= RAWTOHEX of the database). Java: same for the 7 one-character codes; refuses 81CA (U+FFE2 also EEF9/FA54), U+FFFD bytes, EAA7 (U+4953).
- 2026-12-23 14:12 procobol-engineer: DEFECT found: Java gets X'4182' as X'4120' silently. Cause: JA16SJIS is not a "selected" set, so the server converts to UTF-8 for the thin driver (Globalization Guide 19 Table 7-6, GUID-B53EF51C), and that conversion drops a trailing first byte (X'82' alone -> NULL; X'8220' -> one U+FFFD). Probe test jdbc_gets_what_the_server_converts_guid_b53ef51c pins it. Java cannot see the drop per value; invalid-4182/invalid-82 put in JAVA_NOT_YET with the reason; decision for the PM (Notes). progress 55 (programs+measurement done; docs, check, commit left).
- 2026-12-23 14:20 procobol-engineer: EC2: oracle_sjis 4/4 passed (31 programs x run/compiled/Java/Java without orai18n; invalid-4182, invalid-82 not yet in Java), manual_pages 3/3, cargo check --workspace --tests and cli --features oracle --tests 0 warnings. Committed ef15d7cb3. progress 100.

## Result

Commit ef15d7cb3 on t0328-ja16sjis-roundtrip (from t0323-java-send-raw 0bc143f69).

- Evidence: Globalization Support Guide 19 Table A-4 (GUID-9529D1B5) says only that JA16SJISTILDE differs in the wave dash/tilde; Oracle "does not document individual code page layouts" (GUID-344E34CA); UDC F040-F9FC = U+E000.. (GUID-EB114CE0, GUID-F40ADCD2); thin driver gets the server conversion to UTF-8 for JA16SJIS (Table 7-6, GUID-B53EF51C). Pages saved in reference/oracle/dl-nls (README row, SHA256SUMS). docs/evidence.md#ja16sjis-round-trip (en/zh/ja).
- 14 programs tests/oracle-sjis round-{8160,815f,817c,8191,8192,81ca,f040,f9fc}, invalid-{8540,81ad,eaa7,4182,82,8220}; new test jdbc_gets_what_the_server_converts_guid_b53ef51c (JDBC getString of 17 codes).
- run and compiled: every byte kept, equal to RAWTOHEX of the database; no product change needed. X'8220' from a PIC X host variable is stored as X'82' (PICX=VARCHAR2 strips the blank).
- Java: same bytes for the 7 codes of one character; refuses 81CA (U+FFE2 also EEF9/FA54), U+FFFD bytes, EAA7 (U+4953).
- Defect, not fixed: Java gets X'4182' as X'41' (and X'82' alone as NULL), as the server drops a trailing first byte when converting to UTF-8; Java cannot see it per value. invalid-4182 and invalid-82 are in JAVA_NOT_YET of tests/oracle_sjis.rs. Needs a PM decision (Notes).
- Docs: input.md (Table A-4 sentence, new round-trip bullet), compatibility.md Pro*COBOL bullet and EXEC SQL row (Java not yet), evidence.md; en/zh/ja.
- Not done: NLS_LANG JA16SJISTILDE against the JA16SJIS database (the test harness has one NLS_LANG); Rust nls.rs still refuses a trailing first byte and X'8220' as "not known", though the server conversion is now measured (dropped / one U+FFFD): could become exact in a follow-up.

## Notes for others
- 2026-12-23 13:51 pm: dispatched from t0323-java-send-raw 0bc143f69 (ready-to-merge).
- 2026-12-23 14:23 procobol-engineer → PM: decision needed. At a JA16SJIS database Java (characters mode, T0323) silently loses a first byte at the end of a stored text (server conversion to UTF-8 for the thin driver, GUID-B53EF51C). Options: (a) Java refuses every fetch of CHAR data at a database whose set the driver does not keep (strict, breaks most JA16SJIS Java fetches); (b) keep characters mode and document the gap (now JAVA_NOT_YET with reason); (c) research another JDBC route to the bytes. CobolSql/CobolDatabase are T0323/T0324 territory, so not changed here.
- 2026-12-23 14:24 pm: ef15d7cb3 verified; tests/docs only, accepted. Java defect decision: (c) research a JDBC route to raw bytes in T0334, gap stays documented (b) meanwhile; nls.rs exactness for trailing lead byte and X8220 in T0335.
- 2026-12-23 15:00 pm: merged in batch 228 (main 1f379949a, 3015/0, oracle 44+10+4).
