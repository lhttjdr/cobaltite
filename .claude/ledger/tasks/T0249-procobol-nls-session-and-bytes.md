---
id: T0249
title: "Pro*COBOL: NLS session from the description, SQLERRMC in bytes, no silent change of JA16SJIS values"
owner: procobol-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0249-procobol-nls-session
branch: t0249-procobol-nls-session
depends: []
claims: [EXEC SQL runtime: ODPI-C connection and SQLCA filling (Rust), JDBC connection and SQLCA (Java), docs/input.md, docs/compatibility.md]
evidence: [Globalization Support Guide 19 GUID-372A5104 (no conversion when client and database character sets are equal); Pro*COBOL 19c SQLCA SQLERRMC/SQLERRML]
commits: []
updated: 2026-12-23 03:35
started: 2026-12-23 03:35
---

## Brief

Three runtime defects in EXEC SQL against Oracle, Rust and Java alike (cross-check equal):
1. The session's NLS language/territory come from the process environment (ODPI-C) or the JVM locale (JDBC), not from the description's NLS_LANG. Set them from the description after CONNECT (ALTER SESSION or the driver's equivalent), so date text and message language match the description and Rust equals Java.
2. SQLERRMC is cut at 70 bytes of UTF-8 and SQLERRML is the UTF-8 length. Both must be in the client character set (e.g. JA16SJIS bytes): cut at 70 bytes there, length in those bytes, never splitting a character.
3. With client and database character sets equal (e.g. both JA16SJIS), Oracle converts nothing (GUID-372A5104). Cobaltite converts through UTF-8, so vendor-duplicate codes come back changed and invalid bytes are refused. Refuse a value that would not round-trip unchanged, with a message; do not change it silently. (Raw-byte binding through ODPI-C is a later L task, not this one.)
Tests name the pages; Oracle tests use COBALTITE_ORACLE and skip without it. Docs input.md en/zh/ja, compatibility rows. Write with the box down; pre-review; test in the next box round.

## Time

- 2026-12-23 03:35 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from T0245 Result (P2-P4); dispatched.

## Result

## Notes for others
