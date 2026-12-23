---
id: T0293
title: "T0271 S5: end-to-end JA16SJIS suite and docs"
owner: procobol-engineer
priority: high (Japanese)
size: M
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0293-sql-bytes-s5
branch: t0293-sql-bytes-s5
depends: T0292, T0314
claims: [see T0271 Result step S5]
evidence: [tasks/T0271-sql-byte-values.md Result (design, step table)]
updated: 2026-12-23
---

## Brief

Step S5 of T0271; scope, claims and tests are in tasks/T0271-sql-byte-values.md, Result, step S5. Every commit stays green. Scratch files in your own scratchpad subfolder.

## Time
- 2026-12-23 12:05 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from the T0271 design.

## Result

## Notes for others
- 2026-12-23 09:57 pm: scope added from T0291 review: test at a JA16SJIS (same-charset) database (a) Java codesKept "not supported in Java" refusal, (b) Java dynamic text with two codes of one character refused; also run Java in the oracle.rs:981 "database" case comparing STORED \2252, and change dynamic_text_with_other_codes_in_java_guid_372a5104 (oracle.rs:1019) to insert and read back with ASCIISTR. Cite static_text_with_the_codes_of_the_source_guid_372a5104 as the measurement for "a database of another charset converts the code".
- 2026-12-23 10:11 pm: from T0292: measure JDBC on the JA16SJIS database too (setCHAR with db charset bytes, getBytes), see tasks/T0292-sql-bytes-s4b.md and evidence.md#jdbc-bytes.
- 2026-12-23 10:36 pm: relayed from T0292 review (tasks/T0292-sql-bytes-s4b.md): on 1522 JA16SJIS pin that Java really binds X'8790' via setChars (AL32UTF8 test cannot tell setChars from setString); measure ORA-17056 / orai18n.jar on the JA16SJIS database and check T0292 refusal text.
- 2026-12-23 10:42 pm: from T0292 (tasks/T0292-sql-bytes-s4b.md Notes): on 1522 add (a) two changing host variables in a PL/SQL block, run vs Java name the same first variable; (b) end-to-end refusal naming orai18n.jar when it is missing.
- 2026-12-23 12:03 pm: dispatched from t0314-sql-bytes-fetch 5b09f870d (T0314 in review); T0282 is changing CobolSql.java and description sql binds in parallel: keep to test files, image script and docs where possible.
