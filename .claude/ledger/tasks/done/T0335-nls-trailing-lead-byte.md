---
id: T0335
title: "Rust nls.rs: make the trailing lead byte and X'8220' exact from the measured server behaviour (byte dropped; one U+FFFD)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 40
progress: 100
state: merged
worktree: ../koopa-rs-t0335-nls-exact
branch: t0335-nls-exact
depends: [T0328]
claims: [crates/cobaltite-description/src/nls*.rs, oracle-sjis tests]
evidence: T0328 Result and Notes (tasks/T0328-ja16sjis-roundtrip-table.md); docs/evidence.md#ja16sjis-round-trip; GUID-B53EF51C
updated: 2026-12-23 15:04
started: 2026-12-23 14:24
finished: 2026-12-23 15:04
commits: [a7177d38c]
---

## Brief

nls.rs refuses a first byte left at the end of a text, and X'8220', as not known. T0328 measured what the server does (first byte dropped on conversion to UTF-8; X'8220' gives one U+FFFD). Make the Rust side exact where the manual plus the measurement settle it, or keep the refusal with the page if a case still depends on undocumented layout. Tests on both containers; docs en/zh/ja.

## Time
- 2026-12-23 14:24 → 15:04 procobol-engineer (40 min)

## Log

- 2026-12-23 pm: created from T0328 Open; dispatched from t0328-ja16sjis-roundtrip ef15d7cb3.
- 2026-12-23 14:40 analysis: decode serves host_text (decode then trim of blanks; Pro*COBOL strips bytes first, PICX=VARCHAR2 14-25), same-charset first_changed, text_received. X'8220' as U+FFFD would make PIC X(2) X'8220' give U+FFFD where Oracle gives NULL.
- 2026-12-23 14:50 measured OCI path (NLS_LANG JA16SJIS -> AL32UTF8 db, port 1521): all 55 first bytes dropped at end, alone NULL, before each of 68 bytes which cannot follow one U+FFFD for both (3740/3740); X'8220' of PIC X(2) NULL; X'822041' EFBFBD41. Programs tests/oracle sjiscut, sjisend (+ .interpreter), sjislead.
- 2026-12-23 15:00 nls.rs: decode_sjis drops a trailing first byte, pair -> U+FFFD; refuses alone and before blanks at end; first_changed reports the dropped byte with the code before it; EUC stays refused (GUID-344E34CA). Unit test a_first_byte_without_its_second_t0335; description nls 15/15; check workspace + cli oracle 0 warnings; manual_pages 3/3; tests/oracle 10/10 (Java refused: REFUSED_IN_JAVA, CobolSql.java not changed). Docs input/compatibility/evidence en/zh/ja. progress 70% (code+docs done, oracle_sjis run and commit left).
- 2026-12-23 15:03 oracle_sjis (1522) 5/5 incl. new a_first_byte_at_the_end_with_the_interpreter_t0335 (invalid-4182 refused naming X'4182' -> U+0041 -> X'41'; invalid-82 refused alone). Commit a7177d38c. Paths beyond the claim: tests/oracle/sjis* (new programs, AL32UTF8 suite: no conversion at the JA16SJIS db) and 3 lines in REFUSED_IN_JAVA of tests/oracle.rs. progress 100%.

## Result

Commit a7177d38c on t0335-nls-exact (from ef15d7cb3).

- Measured (OCI, NLS_LANG JA16SJIS, AL32UTF8 db, Oracle Free 23.26.4): for all 55 first bytes, at the end dropped, alone NULL, before each of the 68 bytes which cannot follow one U+FFFD for both (3740/3740); X'8220' of PIC X(2) NULL (blank stripped first, 14-25). Same as the server for JDBC (GUID-B53EF51C).
- nls.rs exact: trailing first byte dropped, pair -> U+FFFD (sjis_lead_without_trail, sjis_unit); first_changed reports a dropped byte with the code before it, so same-charset paths still refuse.
- Kept refused, with the measurement in the message: a first byte alone (no character before it for first_changed; a db of the NLS_LANG set keeps it); one before blanks at the end (host_text of sql.rs decodes before trimming, Pro*COBOL strips bytes first, so U+FFFD would stand where Oracle has NULL); JA16EUC (not measured, GUID-344E34CA).
- Tests: unit a_first_byte_without_its_second_t0335; tests/oracle sjisend (+interpreter), sjislead, sjiscut 10/10; oracle_sjis 5/5 with new a_first_byte_at_the_end_with_the_interpreter_t0335; description nls 15/15; manual_pages 3/3; check workspace --tests and cli --features oracle --tests 0 warnings.
- Docs: input.md, compatibility.md (footnote 17 bullet), evidence.md#ja16sjis-first-byte; en/zh/ja.
- Not done: Java (CobolSql.java decodeSjis still refuses as not known; sjis* in REFUSED_IN_JAVA).

## Notes for others
- 2026-12-23 15:04 procobol-engineer: (1) sql.rs host_text decodes PIC X before trimming blanks; stripping trailing X'20 bytes first (as Pro*COBOL does, 14-25) would let nls.rs drop the X'82 of X'82A08220...' instead of refusing it (beware CHARSET EBCDIC, where blank is X'40). Out of T0335 claims. (2) Java CobolSql.java decodeSjis needs the same rule (T0334/T0323 area); then drop the 3 sjis* lines of REFUSED_IN_JAVA in tests/oracle.rs.
- 2026-12-23 15:04 pm: a7177d38c verified; narrow, measured (3740 cases), accepted without second review; ready-to-merge. Java decodeSjis port relayed to T0337; host_text trailing blanks -> T0342.
- 2026-12-23 15:29 pm: merged in batch 229 (main f1aab82c1, 3025/0, oracle 45+10+6).
