---
id: T0291
title: "T0271 S4a: Java mirror and cross-checks"
owner: java-engineer
priority: high (Japanese)
size: M
estimate_h: 1.5
actual_min: 17
progress: 100
state: merged
worktree: ../koopa-rs-t0291-sql-bytes-s4a
branch: t0291-sql-bytes-s4a
depends: [T0289, T0290]
commits: [df14602e6]
claims: [see T0271 Result step S4a]
evidence: [tasks/T0271-sql-byte-values.md Result (design, step table)]
updated: 2026-12-23 09:51
---

## Brief

Step S4a of T0271; scope, claims and tests are in tasks/T0271-sql-byte-values.md, Result, step S4a. Every commit stays green. Scratch files in your own scratchpad subfolder.

## Time
- 2026-12-23 09:33 → 09:51 java-engineer (17 min)

## Log

- 2026-12-23 pm: created from the T0271 design.
- 2026-12-23 09:33 java-engineer: started; reading T0271 design and S2a/S2b/S3/T0279 Results.
- 2026-12-23 09:37 java-engineer: LOB WRITE from a VARCHAR: Java took hostText(..).getBytes(UTF_8) (characters re-encoded) where Rust buffer_bytes takes the bytes; fixed. EC2 run of the 3 related java tests: lob ok, static ok, dynamic_text FAILED (X'85': Java decoded to U+FFFD and asked the answers; Rust decode_coded refuses no-char bytes).
- 2026-12-23 09:42 java-engineer: CobolSql.java: Codes class (Sql::codes read whole), Prepared(text, codes), textCodes per statement, statementText/statementChars/keepsBytes, Charset.codeLength/decodeCoded/isCodeOf/twoCodes, codesKept at fromDatabase (encode_coded fit check with Rust's message; refusal "not supported in Java" at a DB of the NLS_LANG set). Removed the T0279 stopgaps (coded in sourceBytesKept, statementCodes in chars).
- 2026-12-23 09:45 java-engineer: the change makes Java exact at a DB of another set (DB converts the code to its char either way), so cli oracle.rs dynamic_text_with_other_codes_refused_in_java -> renamed dynamic_text_with_other_codes_in_java_guid_372a5104, Java must now run it (outside the literal claims: needed to stay green); twocodes.cbl comment updated (2 lines).
- 2026-12-23 09:47 java-engineer: EC2: java --test sql 138/138; cli --features oracle --test oracle (cobaltite-oracle AL32UTF8 container, 1521) 5/5: dynamic_text_with_other_codes_in_java, in_java_with_the_database, refused_with_the_database (twocodes/twocodes2 in Java), dynamic/static_text_with_its codes; check --workspace --tests 0 warnings; interp --test sql 136/136; manual_pages 2/2.
- 2026-12-23 09:50 java-engineer: docs java.md, input.md, compatibility.md en/zh/ja (Java row stays ◐). Commit df14602e6. progress 100 (basis: both NOT_YET entries of T0291 gone, T0279 stopgaps replaced, tests green).

## Result

Commit df14602e6 on t0291-sql-bytes-s4a (from main 8b5dbcda5).

Done:
- CobolSql.java mirrors S3/T0279: `Codes` (all of Sql::codes), prepared statements keep their codes, dynamic text decoded with codes (`Charset.decodeCoded`: no-char bytes refused, two codes refused only at a DB of the NLS_LANG set), `codesKept` at the database (code not of its char in the NLS set: Rust's encode_coded message; at a DB of the NLS_LANG set any code refused "not supported in Java", as JDBC takes characters). At a DB of another set Java now runs such texts as `run` does (the DB converts the code to its char in both). T0279 stopgaps (`coded`, `statementCodes`) removed.
- LOB WRITE from a VARCHAR takes its bytes (Rust buffer_bytes), not the characters re-encoded as UTF-8.
- java tests/sql.rs NOT_YET: removed lob_write_from_a_varchar_in_the_bytes_of_nls_lang_4_33 and dynamic_text_with_its_codes_guid_372a5104. Left: the PL/SQL interpreter entries (#40) and sqlrowidget (OMITTED), reasons unchanged.
- cli oracle.rs test renamed dynamic_text_with_other_codes_in_java_guid_372a5104 (Java runs it); twocodes.cbl comment.
- Docs: java.md, input.md, compatibility.md en/zh/ja; support stays ◐.

Tests (EC2): java --test sql 138/138; interp --test sql 136/136; cli --features oracle --test oracle 5 related tests with the AL32UTF8 DB green; check --workspace --tests 0 warnings; manual_pages 2/2.

Not done / open:
- The refusal at a DB of the NLS_LANG set (codesKept) has no test: needs the JA16SJIS DB (T0293); S4b (T0292) may replace it with getCHAR/setCHAR bytes.
- Byte-typed Database interface / Value::Chars puts in CobolDatabase.java not introduced: JDBC gives and takes Strings (it is the 'database set ≠ NLS set' path of the design) and the mock path is already byte-equal (all 138 cross-checks); bytes only matter once S4b reads CHAR bytes, so the types belong there.
- Java log of a dynamic text with X'8790' (Logged writes the String encoded, 81E0; ODPI-C logs 8790): S4b.

## Notes for others
- 2026-12-23 09:32 pm: dispatched from main 8b5dbcda5.
- 2026-12-23 09:37 pm: note: T0301 will merge your branch and add ~25 lines to CobolSql.java (sourceBytesKept ~3765) after you commit; tell the PM your tip when done.
- 2026-12-23 09:52 pm: df14602e6 verified; sent to rules-reviewer; T0301 told to merge this tip.
- 2026-12-23 09:57 pm: review passed (reviewer 09:52-09:56); ready-to-merge, batch 219 (merge with or after T0301). Test gaps relayed to T0292/T0293.
- 2026-12-23 10:39 pm: merged in batch 220 (main 6026578b3, 2938/0).
