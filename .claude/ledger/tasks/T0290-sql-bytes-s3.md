---
id: T0290
title: "T0271 S3: SQL text as Chars with Codes"
owner: procobol-engineer
priority: high (Japanese)
size: M
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0290-sql-bytes-s3
branch: t0290-sql-bytes-s3
depends: [T0288]
claims: [see T0271 Result step S3]
evidence: [tasks/T0271-sql-byte-values.md Result (design, step table)]
updated: 2026-12-23
---

## Brief

Step S3 of T0271; scope, claims and tests are in tasks/T0271-sql-byte-values.md, Result, step S3. Every commit stays green. Scratch files in your own scratchpad subfolder.

## Time
- 2026-12-23 07:50 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from the T0271 design.
- 2026-12-23 07:52 procobol-engineer: started; read T0271 S3, T0287/T0288/T0276 Results. Box up.
- 2026-12-23 08:05 procobol-engineer: code written (runtime `Codes` + `Sql::codes`; ir one line `codes: Default::default()`; nls `decode_coded`/`encode_coded`/`two_codes`/`name`; sql.rs `statement_text`/`statement_chars`, prepared keeps codes, `codes_kept`; to_database InText encodes with codes); tests nls + interp cases + cli oracle; docs en/zh/ja. progress 60% (code+docs done, tests pending).
- 2026-12-23 08:15 procobol-engineer: EC2 check --workspace --tests 0 warnings; description 31/31 (after fix: canonical then non-canonical code of one char was not caught -> `seen` of all non-ASCII codes); interp --test sql 132/132; java --test sql 132/134 -> two new tests listed NOT_YET (interpreter; Java keeps no codes, S4a); manual_pages 2/2. oracle-test.sh running on port 1531 (own container, T0289 may use 1521). progress 80%.

## Result

## Notes for others
- 2026-12-23 08:40 procobol-engineer (for T0289/S2b): nls.rs `decode_coded` (new block after `hex`) calls `Charset::code_length` and `one`/`no`; please keep them when the escape block goes. InText::chars still uses `Texts::put` for the characters without codes (no escapes reach it from the text paths any more).
- 2026-12-23 08:40 procobol-engineer (for T0279): fill `Sql::codes` (cobaltite-runtime `Codes`, char -> recorded code, only non-canonical) at cobaltite-ir sql.rs:852 (`codes: Default::default()` now), for OPEN including the cursor's query; then `Executing::source_bytes_kept` should no longer refuse when the codes cover the text (Oracle sends them; `codes_kept` still refuses for the interpreter at a same-charset DB).
- 2026-12-23 08:40 procobol-engineer (for T0291/S4a): Java keeps no codes; NOT_YET `dynamic_text_with_its_codes_guid_372a5104` (two codes not refused) and `..._by_the_interpreter_...` (interpreter). The Java log of a dynamic text with X'8790' would differ from ODPI-C (81E0 vs 8790), so the cli oracle test is a standalone fn, not a tests/oracle program.
- 2026-12-23 08:40 procobol-engineer (for T0293/S5): at the JA16SJIS DB pin DUMP = 87 90 for the dynamic text, and the `codes_kept` refusal with the interpreter; `CALL "SQLGLS"` still gives canonical codes (interp/native, not in S3 claims).
- 2026-12-23 07:49 pm: dispatched; worktree from t0288-sql-bytes-s2a 92e953f82 (S2b and S3 in parallel, per T0271 order).
