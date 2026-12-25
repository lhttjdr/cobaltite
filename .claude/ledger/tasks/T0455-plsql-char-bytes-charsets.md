---
id: T0455
title: "Pro*COBOL todo 45: PL/SQL interpreter counts CHAR bytes in AL32UTF8 only; other database charsets"
owner: procobol-engineer
priority: medium
size: M
estimate_h: 2
actual_min: 35
progress: 100
state: running
commits: 3e1a1fd8a 646b30a14
updated: 2026-12-25 11:56
worktree: ../koopa-rs-t0455-plsql-char-bytes
branch: t0455-plsql-char-bytes
depends: 
claims: crates/cobaltite-plsql (interpreter CHAR byte counting), its tests, docs using/input PL/SQL en/zh/ja
---

## Brief

From docs/todo.md (item group 4 in tasks/T0451-todo-cleanup.md Result). Pro*COBOL todo 45: PL/SQL interpreter counts CHAR bytes in AL32UTF8 only; other database charsets. Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time

- 2026-12-25 11:18 → 11:53 (35 min) procobol-engineer
- 2026-12-25 12:08 → (open) procobol-engineer

## Log

- 2026-12-25 11:20 procobol-engineer: started; reading todo 44, interpreted.rs charf_given_unsized, cobaltite-plsql byte counting.
- 2026-12-25 11:26 procobol-engineer: evidence: PL/SQL LR 23 3-1 (CHAR/VARCHAR2 in the database character set), 4-22..4-24 "Declaring Variables for Multibyte Characters" (32,767 bytes whatever the semantics; names JA16SJIS), SQL LR 23 ch.7 ASCII / NLS_CHARSET_ID ('CHAR_CS') / LENGTHB / SUBSTRB. Manual settles counting; no search record needed. Design: Options.charset (DatabaseCharset: name + encoder, from cobaltite-description nls::Charset with round-trip check), thread-local within run_block/create.
- 2026-12-25 11:40 procobol-engineer: code done. Counted in the set: CHAR/VARCHAR2 sizes + padding (also fixed n CHAR semantics, which counted bytes), 32,767 cap, LENGTHB, SUBSTRB (whole chars), ASCII, NLSSORT, CAST_TO_RAW, comparisons, assoc-array key order/size, DBMS_OUTPUT buffer, NLS_CHARSET_ID CHAR_CS/NCHAR_CS. Refused (not-yet, measured only in AL32UTF8): INSTRB/COMPOSE/DECOMPOSE/INITCAP/NLS_INITCAP/LPAD/RPAD of non-ASCII, case changes, CHR>127, SUBSTRB cut, CAST_TO_VARCHAR2 non-ASCII, DBMS_LOB.READ non-ASCII to text, CHAR(n CHAR) padded past 32767; chars the set lacks (block, binds, where counted); unknown db sets. CHARF same-set refusal lifted. progress 70 (code+tests written; EC2 + Oracle left).
- 2026-12-25 11:48 procobol-engineer: EC2: check --workspace --tests 0 warnings; plsql all 6 binaries green (cases 1/1 incl. new text/nls cases); description --lib 44/44 (3 new: cases_in_ja16sjis, the_database_character_sets_of_the_interpreter_t0455, a_database_in_ja16sjis_counts_the_bytes_of_its_set_t0455); interp --test sql charf 4/4; parser --test plsql 32/32; rules manual_pages 3/3. Committed 3e1a1fd8a. Oracle run (oracle-test.sh + JA16SJIS) started. progress 85.
- 2026-12-25 11:51 procobol-engineer: tools/oracle-test.sh with JA16SJIS (task slot): description-oracle 55/55 (cases_of_plsql_in_ja16sjis_by_oracle: all 13 Oracle-run cases match Oracle Free in JA16SJIS and the interpreter beside it; cases_of_plsql_by_oracle with the new AL32UTF8 text/nls cases), mq 13/13, cli oracle 18/18, oracle_sjis 8/8 (T0391 test now: interpreter runs, KANA [X'8341'  ] 3), no Skipped. Then: CREATE refusal names "the statement" + unit test; check 0 warnings, plsql green, description --lib 44/44. Commit 646b30a14. target/tmp removed; ec2.md line removed (box left to PM).
- 2026-12-25 12:08 procobol-engineer: review fixes started (docs 507, host-table refusal test, JA16SJIS bind size measurement).
- 2026-12-25 12:20 procobol-engineer: docs unspecified-behaviour.md:507 rewritten en/zh/ja (counts in the database set; same set runs; links interpreters.md, todo 45 removed); host-table refusal test added in a_database_in_ja16sjis_counts_the_bytes_of_its_set_t0455 (execute_block, Bound::Table with U+00E9, JA16SJIS); interp test comment fixed. Measuring text bind size on Oracle (new ignored test the_size_of_a_text_bind_in_each_character_set_t0455).
- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).

## Result

commits: 3e1a1fd8a, 646b30a14 (branch t0455-plsql-char-bytes)

- The PL/SQL interpreter counts CHAR and VARCHAR2 bytes in the database character set of `connect` (AL32UTF8 without it), per PL/SQL LR 23 3-1 and 4-22..4-24 (which names JA16SJIS). Mechanism: `Options.charset` (cobaltite-plsql `DatabaseCharset`), whose encoder comes from cobaltite-description `nls::Charset` with a round-trip check. Supported: AL32UTF8, UTF8, US7ASCII, JA16SJIS(TILDE), JA16EUC(TILDE). A database in any other set is refused before a block.
- Counted in that set: CHAR/VARCHAR2 size and padding; the 32,767-byte cap, also for n CHAR. The n CHAR semantics are fixed too: size in characters, CHAR padded to n characters (before, it counted bytes, even in AL32UTF8). Also LENGTHB, SUBSTRB of whole characters, ASCII, NLSSORT, UTL_RAW.CAST_TO_RAW, the order of comparisons and of associative-array keys, key size, the DBMS_OUTPUT buffer, NLS_CHARSET_ID CHAR_CS/NCHAR_CS.
- Refused as not yet in other sets (measured in AL32UTF8 only):
  - INSTRB, COMPOSE, DECOMPOSE, INITCAP, NLS_INITCAP, LPAD and RPAD of non-ASCII;
  - UPPER, LOWER, NLS_UPPER, NLS_LOWER and NLSSORT BINARY_CI of a character that has another case;
  - CHR > 127; SUBSTRB that cuts a character; CAST_TO_VARCHAR2 of non-ASCII; DBMS_LOB.READ of non-ASCII into text;
  - CHAR(n CHAR) padded past 32,767 bytes;
  - characters the set lacks: in the block or statement and the binds before it runs, elsewhere where their bytes are counted.
- The T0391 refusal of a CHARF given a value when NLS_LANG is the database set is lifted. When the sets differ, the USQ051 refusal and the `measured` refusal stay.
- No registered point is needed: the manual settles the counting, and the rest are not-yet refusals that could be measured on Oracle Free later. Java has no PL/SQL interpreter; unchanged.
- Docs: using/input/interpreters.md and the compatibility README rows, en/zh/ja. todo.md item 44 is left for the PM (claimed by T0480).
- Tests: cases-ja16sjis/bytes.toml (31 cases, interpreter and Oracle Free JA16SJIS), text.toml +2, nls_functions.toml +1, 3 description unit tests, oracle_sjis T0391 test. All green, Oracle included.

## Notes for others
- 2026-12-25 11:18 pm: dispatched (user "继续"; box up for other tasks).
- 2026-12-25 11:50 procobol-engineer: docs/todo.md is claimed by T0480, so item 44 (Pro*COBOL, "The PL/SQL interpreter counts the bytes of a CHAR ... (T0455)") is NOT deleted in this branch: please delete it at merge (its conclusion is now in docs/using/input/interpreters.md, "The database character set", en/zh/ja).
- 2026-12-25 11:50 procobol-engineer: edited outside the literal claim, no other running task claims them: crates/cobaltite-description/src/sql/interpreted.rs (charf_given_unsized, database_charset, tests) and oracle.rs (one new ignored test); apps/cobaltite-cli/tests/oracle_sjis.rs (only the T0391 test; T0471 claims LOB cases there); docs/dialects/compatibility/README.md en/zh/ja (version table rows).
- 2026-12-25 11:50 procobol-engineer: suspected pre-existing gap, not this task: LPAD/RPAD count characters, while SQL LR 23 says n is the display length (CJK is 2 wide in multibyte sets), also in AL32UTF8. Not measured; in other sets T0455 refuses non-ASCII LPAD/RPAD. Candidate todo item.
- 2026-12-25 12:01 pm: 646b30a14 verified; review dispatched. todo item 44 to be deleted at merge (merge-tester). LPAD/RPAD display length -> T0497.
- 2026-12-25 12:07 pm: review must-fix: (1) docs/unspecified-behaviour.md:507 (en/zh/ja) still describes the removed T0391 refusal and todo 45; (2) run.rs:10599 host-table element refusal untested (needs run_block case with BlockBind::Table, JA16SJIS db). Doubt to settle: text bind VARCHAR2(32764) sized for AL32UTF8 (run.rs:11132); measure in JA16SJIS. Fix dispatched.
