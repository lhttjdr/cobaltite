---
id: T0335
title: "Rust nls.rs: make the trailing lead byte and X'8220' exact from the measured server behaviour (byte dropped; one U+FFFD)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 70
state: running
worktree: ../koopa-rs-t0335-nls-exact
branch: t0335-nls-exact
depends: [T0328]
claims: [crates/cobaltite-description/src/nls*.rs, oracle-sjis tests]
evidence: T0328 Result and Notes (tasks/T0328-ja16sjis-roundtrip-table.md); docs/evidence.md#ja16sjis-round-trip; GUID-B53EF51C
updated: 2026-12-23 15:05
started: 2026-12-23 14:24
---

## Brief

nls.rs refuses a first byte left at the end of a text, and X'8220', as not known. T0328 measured what the server does (first byte dropped on conversion to UTF-8; X'8220' gives one U+FFFD). Make the Rust side exact where the manual plus the measurement settle it, or keep the refusal with the page if a case still depends on undocumented layout. Tests on both containers; docs en/zh/ja.

## Time
- 2026-12-23 14:24 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from T0328 Open; dispatched from t0328-ja16sjis-roundtrip ef15d7cb3.
- 2026-12-23 14:40 analysis: decode serves host_text (decode then trim of blanks; Pro*COBOL strips bytes first, PICX=VARCHAR2 14-25), same-charset first_changed, text_received. X'8220' as U+FFFD would make PIC X(2) X'8220' give U+FFFD where Oracle gives NULL.
- 2026-12-23 14:50 measured OCI path (NLS_LANG JA16SJIS -> AL32UTF8 db, port 1521): all 55 first bytes dropped at end, alone NULL, before each of 68 bytes which cannot follow one U+FFFD for both (3740/3740); X'8220' of PIC X(2) NULL; X'822041' EFBFBD41. Programs tests/oracle sjiscut, sjisend (+ .interpreter), sjislead.
- 2026-12-23 15:00 nls.rs: decode_sjis drops a trailing first byte, pair -> U+FFFD; refuses alone and before blanks at end; first_changed reports the dropped byte with the code before it; EUC stays refused (GUID-344E34CA). Unit test a_first_byte_without_its_second_t0335; description nls 15/15; check workspace + cli oracle 0 warnings; manual_pages 3/3; tests/oracle 10/10 (Java refused: REFUSED_IN_JAVA, CobolSql.java not changed). Docs input/compatibility/evidence en/zh/ja. progress 70% (code+docs done, oracle_sjis run and commit left).

## Result

## Notes for others
