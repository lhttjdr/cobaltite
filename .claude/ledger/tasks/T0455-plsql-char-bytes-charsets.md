---
id: T0455
title: "Pro*COBOL todo 45: PL/SQL interpreter counts CHAR bytes in AL32UTF8 only; other database charsets"
owner: procobol-engineer
priority: medium
size: M
estimate_h: 2
actual_min: 0
progress: 85
state: running
worktree: ../koopa-rs-t0455-plsql-char-bytes
branch: t0455-plsql-char-bytes
depends: 
claims: crates/cobaltite-plsql (interpreter CHAR byte counting), its tests, docs using/input PL/SQL en/zh/ja
---

## Brief

From docs/todo.md (item group 4 in tasks/T0451-todo-cleanup.md Result). Pro*COBOL todo 45: PL/SQL interpreter counts CHAR bytes in AL32UTF8 only; other database charsets. Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time

- 2026-12-25 11:18 → (open) procobol-engineer

## Log

- 2026-12-25 11:20 procobol-engineer: started; reading todo 44, interpreted.rs charf_given_unsized, cobaltite-plsql byte counting.
- 2026-12-25 11:26 procobol-engineer: evidence: PL/SQL LR 23 3-1 (CHAR/VARCHAR2 in the database character set), 4-22..4-24 "Declaring Variables for Multibyte Characters" (32,767 bytes whatever the semantics; names JA16SJIS), SQL LR 23 ch.7 ASCII / NLS_CHARSET_ID ('CHAR_CS') / LENGTHB / SUBSTRB. Manual settles counting; no search record needed. Design: Options.charset (DatabaseCharset: name + encoder, from cobaltite-description nls::Charset with round-trip check), thread-local within run_block/create.
- 2026-12-25 11:40 procobol-engineer: code done. Counted in the set: CHAR/VARCHAR2 sizes + padding (also fixed n CHAR semantics, which counted bytes), 32,767 cap, LENGTHB, SUBSTRB (whole chars), ASCII, NLSSORT, CAST_TO_RAW, comparisons, assoc-array key order/size, DBMS_OUTPUT buffer, NLS_CHARSET_ID CHAR_CS/NCHAR_CS. Refused (not-yet, measured only in AL32UTF8): INSTRB/COMPOSE/DECOMPOSE/INITCAP/NLS_INITCAP/LPAD/RPAD of non-ASCII, case changes, CHR>127, SUBSTRB cut, CAST_TO_VARCHAR2 non-ASCII, DBMS_LOB.READ non-ASCII to text, CHAR(n CHAR) padded past 32767; chars the set lacks (block, binds, where counted); unknown db sets. CHARF same-set refusal lifted. progress 70 (code+tests written; EC2 + Oracle left).
- 2026-12-25 11:48 procobol-engineer: EC2: check --workspace --tests 0 warnings; plsql all 6 binaries green (cases 1/1 incl. new text/nls cases); description --lib 44/44 (3 new: cases_in_ja16sjis, the_database_character_sets_of_the_interpreter_t0455, a_database_in_ja16sjis_counts_the_bytes_of_its_set_t0455); interp --test sql charf 4/4; parser --test plsql 32/32; rules manual_pages 3/3. Committed 3e1a1fd8a. Oracle run (oracle-test.sh + JA16SJIS) started. progress 85.
- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).

## Result

## Notes for others
- 2026-12-25 11:18 pm: dispatched (user "继续"; box up for other tasks).
- 2026-12-25 11:50 procobol-engineer: docs/todo.md is claimed by T0480, so item 44 (Pro*COBOL, "The PL/SQL interpreter counts the bytes of a CHAR ... (T0455)") is NOT deleted in this branch: please delete it at merge (its conclusion is now in docs/using/input/interpreters.md, "The database character set", en/zh/ja).
- 2026-12-25 11:50 procobol-engineer: edited outside the literal claim, no other running task claims them: crates/cobaltite-description/src/sql/interpreted.rs (charf_given_unsized, database_charset, tests) and oracle.rs (one new ignored test); apps/cobaltite-cli/tests/oracle_sjis.rs (only the T0391 test; T0471 claims LOB cases there); docs/dialects/compatibility/README.md en/zh/ja (version table rows).
- 2026-12-25 11:50 procobol-engineer: suspected pre-existing gap, not this task: LPAD/RPAD count characters, while SQL LR 23 says n is the display length (CJK is 2 wide in multibyte sets), also in AL32UTF8. Not measured; in other sets T0455 refuses non-ASCII LPAD/RPAD. Candidate todo item.
