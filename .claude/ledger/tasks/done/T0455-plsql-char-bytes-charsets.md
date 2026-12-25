---
id: T0455
title: "Pro*COBOL todo 45: PL/SQL interpreter counts CHAR bytes in AL32UTF8 only; other database charsets"
owner: procobol-engineer
priority: medium
size: M
estimate_h: 2
actual_min: 120
progress: 100
state: merged
commits: 3e1a1fd8a 646b30a14 0ba375aeb 7ed7436ae 5b9352de1
updated: 2026-12-25 13:38
worktree: ../koopa-rs-t0455-plsql-char-bytes
branch: t0455-plsql-char-bytes
depends: 
claims: crates/cobaltite-plsql (interpreter CHAR byte counting), its tests, docs using/input PL/SQL en/zh/ja
---

## Brief

From docs/todo.md (item group 4 in tasks/T0451-todo-cleanup.md Result). Pro*COBOL todo 45: PL/SQL interpreter counts CHAR bytes in AL32UTF8 only; other database charsets. Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time

- 2026-12-25 11:18 → 11:53 (35 min) procobol-engineer
- 2026-12-25 12:08 → 12:48 (40 min) procobol-engineer
- 2026-12-25 12:51 → 13:26 (35 min) procobol-engineer
- 2026-12-25 13:28 → 13:38 (10 min) procobol-engineer

## Log

- 2026-12-25 11:20 procobol-engineer: started; reading todo 44, interpreted.rs charf_given_unsized, cobaltite-plsql byte counting.
- 2026-12-25 11:26 procobol-engineer: evidence: PL/SQL LR 23 3-1 (CHAR/VARCHAR2 in the database character set), 4-22..4-24 "Declaring Variables for Multibyte Characters" (32,767 bytes whatever the semantics; names JA16SJIS), SQL LR 23 ch.7 ASCII / NLS_CHARSET_ID ('CHAR_CS') / LENGTHB / SUBSTRB. Manual settles counting; no search record needed. Design: Options.charset (DatabaseCharset: name + encoder, from cobaltite-description nls::Charset with round-trip check), thread-local within run_block/create.
- 2026-12-25 11:40 procobol-engineer: code done. Counted in the set: CHAR/VARCHAR2 sizes + padding (also fixed n CHAR semantics, which counted bytes), 32,767 cap, LENGTHB, SUBSTRB (whole chars), ASCII, NLSSORT, CAST_TO_RAW, comparisons, assoc-array key order/size, DBMS_OUTPUT buffer, NLS_CHARSET_ID CHAR_CS/NCHAR_CS. Refused (not-yet, measured only in AL32UTF8): INSTRB/COMPOSE/DECOMPOSE/INITCAP/NLS_INITCAP/LPAD/RPAD of non-ASCII, case changes, CHR>127, SUBSTRB cut, CAST_TO_VARCHAR2 non-ASCII, DBMS_LOB.READ non-ASCII to text, CHAR(n CHAR) padded past 32767; chars the set lacks (block, binds, where counted); unknown db sets. CHARF same-set refusal lifted. progress 70 (code+tests written; EC2 + Oracle left).
- 2026-12-25 11:48 procobol-engineer: EC2: check --workspace --tests 0 warnings; plsql all 6 binaries green (cases 1/1 incl. new text/nls cases); description --lib 44/44 (3 new: cases_in_ja16sjis, the_database_character_sets_of_the_interpreter_t0455, a_database_in_ja16sjis_counts_the_bytes_of_its_set_t0455); interp --test sql charf 4/4; parser --test plsql 32/32; rules manual_pages 3/3. Committed 3e1a1fd8a. Oracle run (oracle-test.sh + JA16SJIS) started. progress 85.
- 2026-12-25 11:51 procobol-engineer: tools/oracle-test.sh with JA16SJIS (task slot): description-oracle 55/55 (cases_of_plsql_in_ja16sjis_by_oracle: all 13 Oracle-run cases match Oracle Free in JA16SJIS and the interpreter beside it; cases_of_plsql_by_oracle with the new AL32UTF8 text/nls cases), mq 13/13, cli oracle 18/18, oracle_sjis 8/8 (T0391 test now: interpreter runs, KANA [X'8341'  ] 3), no Skipped. Then: CREATE refusal names "the statement" + unit test; check 0 warnings, plsql green, description --lib 44/44. Commit 646b30a14. target/tmp removed; ec2.md line removed (box left to PM).
- 2026-12-25 12:08 procobol-engineer: review fixes started (docs 507, host-table refusal test, JA16SJIS bind size measurement).
- 2026-12-25 12:20 procobol-engineer: docs unspecified-behaviour.md:507 rewritten en/zh/ja (counts in the database set; same set runs; links interpreters.md, todo 45 removed); host-table refusal test added in a_database_in_ja16sjis_counts_the_bytes_of_its_set_t0455 (execute_block, Bound::Table with U+00E9, JA16SJIS); interp test comment fixed. Measuring text bind size on Oracle (new ignored test the_size_of_a_text_bind_in_each_character_set_t0455).
- 2026-12-25 12:35 procobol-engineer: measured text bind size on Oracle Free 23.26.4 (DB AL32UTF8 and JA16SJIS x 7 NLS_LANG sets, RPAD and U+30A2 loops): client binds 8191 chars of its set (32764 AL32UTF8, 24573 UTF8/EUC, 16382 SJIS(TILDE), 8191 US7ASCII); same set: PL/SQL = that; else x3 at AL32UTF8, x2 at JA16SJIS, max 32767; longer = ORA-06502; in mixed sets a value longer than the client bind comes back cut silently. Interpreter had 32764 always (wrong for SJIS/SJIS: allowed 16383..32764). Fix: Options.text_bind from Interpreted::text_bind table; mixed-set cut refused after the block; DB in an unmeasured set refuses blocks that may give a text bind a value. Tests: the_bytes_of_a_text_bind_guid_2a4c92cd (no DB), the_size_of_a_text_bind_in_each_character_set_t0455 (Oracle). Docs interpreters.md + compatibility en/zh/ja. Two wasted EC2 runs (a perl regex with \| broke interpreted.rs; then two test Options literals missing the field).
- 2026-12-25 12:48 procobol-engineer: EC2: check --workspace --tests 0 warnings; plsql all binaries green; description --lib 45/45 (new the_bytes_of_a_text_bind_guid_2a4c92cd, host-table refusal in a_database_in_ja16sjis_counts_the_bytes_of_its_set_t0455); interp --test sql 158/158; java --test sql 186/186; rules manual_pages 3/3. tools/oracle-test.sh with JA16SJIS (task slot): description-oracle 57/57 (incl. the_size_of_a_text_bind_in_each_character_set_t0455), mq 13/13, cli oracle 18/18, oracle_sjis 8/8. Committed 0ba375aeb. State review.
- 2026-12-25 13:16 procobol-engineer: re-review fix 3: the silent cut of a text bind is now point USQ056 (unspecified.sql.block-text-bind-cut, ORACLE, measured oracle-free 23.26.4). Interpreted cuts to whole characters within the client bind and reports it (Database::text_cut, forwarded by Logged); to_database usq056_after decides after the block, before host variables are set (refuse default, cut + notice at measured). Tests: a_text_bind_cut_usq056 (interp, both levels), a_text_bind_cut_by_the_interpreter_usq056 (cli oracle: both levels, the row inserted by the block is not kept after the refusal, kept after measured+COMMIT), a_text_bind_cut_to_the_bind_of_the_client_guid_2a4c92cd (rules), unit and Oracle measurement tests updated. Unspecified.java regenerated; docs unspecified-behaviour (table row + paragraph), evidence/sql.md record, interpreters.md, compatibility en/zh/ja.
- 2026-12-25 13:26 procobol-engineer: EC2: check --workspace --tests and cli/description with oracle feature 0 warnings; description --lib 45/45; interp --test sql 159/159; java --test sql 187/187; java --test unspecified 2/2; rules unspecified_sql 6/6, unspecified 19/19, manual_pages 3/3; plsql green (unchanged since). oracle-test.sh with JA16SJIS: description-oracle 57/57, mq 13/13, cli oracle 19/19 (new a_text_bind_cut_by_the_interpreter_usq056), oracle_sjis 8/8. Committed 7ed7436ae. State review.
- 2026-12-25 13:38 procobol-engineer: re-review round 3: (1) usq056_after and longer_charf ask with a literal decide("USQ056") / decide("USQ051") (closure over decide_at) passed to decided(); (2) the dynamic block run once per host-table element calls usq056_after after each db.execute, before its elements are pushed. New test a_text_bind_cut_once_for_each_element_usq056 (interp: US7ASCII, interpreter, PICX=VARCHAR2, BT PIC X(9000) OCCURS 2, EXECUTE S USING :BT with RPAD 8192: default refused with nothing displayed after BEFORE, measured both elements cut, 8191 no point); on Java NOT_YET; docs USQ056 Tests line en/zh/ja. EC2: check workspace + description oracle 0 warnings; description lib 45/45, plsql lib 23/23, interp sql 160/160, java sql 188/188, java unspecified 2/2, rules unspecified 19/19, unspecified_sql 6/6, manual_pages 3/3. Oracle suites not rerun (change is in the interpreter path only; oracle-test green at 7ed7436ae). Committed 5b9352de1. State review.
- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).

- 2026-12-25 14:09 merge agent: merged in batch 260 (merge-20261225i, with T0455 5b9352de1, T0501 4dbbc1ad6, T0500 3a66fa704; merge fix 3721bd05d for the raws parameter in T0455's InSet test database); full-merge4 green (259 binaries 3503/0, golden 3/3, NIST Java/compiled unchanged, oracle 106, mq 21); main dc4fe1c8c pushed.

## Result

commits: 3e1a1fd8a, 646b30a14, 0ba375aeb, 7ed7436ae, 5b9352de1 (branch t0455-plsql-char-bytes)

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
- Review fixes (0ba375aeb): (1) unspecified-behaviour.md USQ051 interpreter paragraph rewritten en/zh/ja (counts in the database set; same set runs; todo 45 link gone). (2) host-table element with a character the set lacks: tested through execute_block / run_block (Bound::Table, U+00E9, JA16SJIS). (3) Text bind size measured on Oracle Free 23.26.4 (DB AL32UTF8 and JA16SJIS x 7 NLS_LANG sets): client binds 8191 chars of its set; same set = those bytes (JA16SJIS 16382, so the old 32764 accepted 16383..32764 which Oracle rejects with ORA-06502); other set = x3 at AL32UTF8, x2 at JA16SJIS, max 32767, and a value longer than the client bind comes back cut silently. Interpreter now uses this table (Options.text_bind); the silent cut is refused after the block; a database in another set refuses blocks that may give a text bind a value. Tests the_bytes_of_a_text_bind_guid_2a4c92cd, the_size_of_a_text_bind_in_each_character_set_t0455. Docs interpreters.md + compatibility en/zh/ja.
- Re-review (7ed7436ae): the silent cut is the point USQ056 (refuse by default after the block, before host variables are set; cut + notice at measured); a run ended by it keeps no row of the block (cli oracle test). Through Oracle itself Cobaltite sees no cut (that is what Oracle gives).
- Open: databases in UTF8, US7ASCII, JA16EUC(TILDE), JA16SJISTILDE need a container of that set to measure.

## Notes for others
- 2026-12-25 11:18 pm: dispatched (user "继续"; box up for other tasks).
- 2026-12-25 11:50 procobol-engineer: docs/todo.md is claimed by T0480, so item 44 (Pro*COBOL, "The PL/SQL interpreter counts the bytes of a CHAR ... (T0455)") is NOT deleted in this branch: please delete it at merge (its conclusion is now in docs/using/input/interpreters.md, "The database character set", en/zh/ja).
- 2026-12-25 11:50 procobol-engineer: edited outside the literal claim, no other running task claims them: crates/cobaltite-description/src/sql/interpreted.rs (charf_given_unsized, database_charset, tests) and oracle.rs (one new ignored test); apps/cobaltite-cli/tests/oracle_sjis.rs (only the T0391 test; T0471 claims LOB cases there); docs/dialects/compatibility/README.md en/zh/ja (version table rows).
- 2026-12-25 11:50 procobol-engineer: suspected pre-existing gap, not this task: LPAD/RPAD count characters, while SQL LR 23 says n is the display length (CJK is 2 wide in multibyte sets), also in AL32UTF8. Not measured; in other sets T0455 refuses non-ASCII LPAD/RPAD. Candidate todo item.
- 2026-12-25 12:01 pm: 646b30a14 verified; review dispatched. todo item 44 to be deleted at merge (merge-tester). LPAD/RPAD display length -> T0497.
- 2026-12-25 12:07 pm: review must-fix: (1) docs/unspecified-behaviour.md:507 (en/zh/ja) still describes the removed T0391 refusal and todo 45; (2) run.rs:10599 host-table element refusal untested (needs run_block case with BlockBind::Table, JA16SJIS db). Doubt to settle: text bind VARCHAR2(32764) sized for AL32UTF8 (run.rs:11132); measure in JA16SJIS. Fix dispatched.
- 2026-12-25 12:49 pm: 0ba375aeb verified; re-review sent. Text bind measured per set (16382 bytes in JA16SJIS).
- 2026-12-25 12:51 pm: re-review: cut must be a registered point (USQ056 or USQ051 extended), refuse default / measured = Oracle cut; no commit of open txn on that refusal. Sent back. Database-path cut -> T0506.
- 2026-12-25 12:58 pm: note: USQ055 is T0144, USQ056 stays yours (if not extending USQ051).
- 2026-12-25 13:28 pm: 7ed7436ae verified (clean tree); re-review round 3 sent to a2f737fac4cb9cf9f.
- 2026-12-25 13:29 pm: round 3 returned (a2f737fac4cb9cf9f): (1) USQ056/USQ051 asked via decided(...), not literal decide("..."); scanner passes vacuously on test-file calls; (2) per-element dynamic path (to_database.rs:779-783) misses usq056_after. Sent back to adcb94eb831b47acb. Systemic: scanner counts test-file decide calls -> follow-up.
- 2026-12-25 13:38 pm: 5b9352de1 committed (clean tree); report lost, asked author to resend test counts; round 4 re-review sent to a2f737fac4cb9cf9f.
- 2026-12-25 13:38 pm: author report: EC2 on 5b9352de1 check 0 warn, description 45/45, plsql 23/23, interp sql 160/160, java sql 188/188, rules ok; Oracle passed on 7ed7436ae (interp-only change since). Merge notes: unspecified_sql.rs SQL count 29 here vs 31 on main -> union + USQ056 (32); delete todo item 44.
- 2026-12-25 13:38 pm: round 4 PASS (a2f737fac4cb9cf9f) on 5b9352de1. ready-to-merge (batch 260; batch 259 already running).
- 2026-12-25 14:09 pm: merged in batch 260 (main dc4fe1c8c), closed.
