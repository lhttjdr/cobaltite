---
id: T0251
title: "Pro*COBOL: pass bytes unchanged when client and database character sets are equal (ODPI-C and JDBC)"
owner: procobol-engineer
priority: high
size: L
estimate_h: 4.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0251-procobol-raw-bytes
branch: t0251-procobol-raw-bytes
depends: [T0249]
claims: [EXEC SQL runtime binding/fetch (Rust ODPI-C, vendor/oracle), Java JDBC binding/fetch, docs/input.md, docs/compatibility.md]
evidence: [Globalization Support Guide 19 GUID-372A5104 (no conversion when client and database character sets are equal)]
commits: []
updated: 2026-12-23 04:08
started: 2026-12-23 04:08
---

## Brief

User decision 2026-12-23: with equal client and database character sets (e.g. JA16SJIS both), T0249 refuses values that would not round-trip through UTF-8, including characters with two codes (≒ X'81E0'/X'8790', NEC/IBM duplicates). This task removes the need for that refusal: bind and fetch the bytes unchanged, as Oracle does (GUID-372A5104). Rust: ODPI-C with a client charset equal to the database's (dpiCommonCreateParams encoding / NLS_LANG at connection), raw byte buffers instead of UTF-8 strings, in the patched vendor/oracle crate if needed. Java: JDBC thin always converts to UTF-16; find the documented way (e.g. RAW/UTL_RAW casting, oracle.jdbc properties) or refuse in Java with the page and a cross-check note. Then lift T0249's refusal where bytes now pass unchanged. Tests need a JA16SJIS database: find out whether Oracle Free can be created with JA16SJIS on the box (container image options); if not, state what is untested. Research step first (manual-researcher if needed). Size L; split if research shows more.

## Time

## Log

- 2026-12-23 pm: created from the user's decision on T0249.

## Result

## Notes for others
- 2026-12-23 04:08 pm: dispatched (box down; write uncommitted, pre-review, test next round).
