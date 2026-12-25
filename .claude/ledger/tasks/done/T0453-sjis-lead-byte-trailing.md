---
id: T0453
title: "Pro*COBOL todo 43: JA16SJIS lead byte before sent trailing blanks"
owner: procobol-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 39
progress: 100
started: 2026-12-25 09:38
state: merged
worktree: ../koopa-rs-t0453-sjis-lead-byte
branch: t0453-sjis-lead-byte
depends: 
claims:
updated: 2026-12-25 10:24
finished: 2026-12-25 10:12
commits: [25ecde05c, b874753e3, 8f01473d9]
evidence:
  - Pro*COBOL Programmer's Guide 10.2, 4-23, 14-25 (CHARF/VARCHAR blanks sent)
  - Pro*COBOL Programmer's Guide 12.2, 9-5 (host string: blank-pad, null is part of the statement)
  - Oracle Free 23.26.4 measured: tests/oracle sjiscut rows 3 and 9
---

## Brief

From docs/todo.md (item group 2 in tasks/T0451-todo-cleanup.md Result). Pro*COBOL todo 43: JA16SJIS lead byte before sent trailing blanks. Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time
- 2026-12-25 09:38 → 10:12 procobol-engineer (33 min)
- 2026-12-25 10:18 → 10:24 procobol-engineer (6 min, review fixes)

## Log

- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).
- 2026-12-25 09:38 procobol-engineer: started; the item is todo.md "42." (second 41 shifts numbering; 43 is decode_shown = T0454). Read T0335, T0337, T0342, T0352 Results.
- 2026-12-25 09:45 analysis: the before-blanks refusal in nls.rs is reached only by non-exact reads (answers, interpreter, Java without JDBC bytes); Rust with a real Oracle already sends bytes (decode_shown). Binds (sent_chars/sent_text, LOB buffer) know their bytes are what goes (CHARF, VARCHAR, LONG keep blanks, 4-23/14-25; VARCHAR2 stripped before, T0342). Dynamic statement text (the todo's open case) never reaches the rule: statement_chars -> decode_coded refuses any lone first byte code by code, blanks or not. Manual: 12.2 9-5 (and 8.0.3, Precompilers 1.8) says only blank-pad the host string, null is part of the statement; 3-7 CONNECT PIC X with trailing blanks fails; nothing on SQLLIB stripping blanks of a host string -> not needed since refused earlier.
- 2026-12-25 09:50 code: nls `decode_sent`/`decode_as` (U+FFFD with first blank when sent; `decode` stays strict, message now "it is not known whether the blanks of this text go with it"); first_changed reads as sent; sql.rs `chars_sent` used by sent_text; interpreter Program::text decode_sent; Java mirror (decodeSent/decodeAs, charsSent in sentChars and LOB buffer, firstChanged). Tests: blanks_go_before_the_characters_are_read_14_25 now CHARF/VAR CHARF/VARCHAR exact (values pinned), new a_first_byte_before_blanks_not_known_to_go_10_12 (descriptor name refused, PREPARE text refused, nothing after); nls unit asserts; tests/oracle sjiscut row 9 X'41822020' PIC X(4) -> 41EFBFBD20. Docs sqlca.md, compatibility NLS bullet, evidence sql.md (en/zh/ja); todo item removed. No unspecified point: the remaining strict place (descriptor name etc.) is SQLLIB-internal, and the statement text is refused for another reason. progress 70 (code+docs; no-DB tests running, Oracle run + commit left).
- 2026-12-25 09:53 note: T0454 (decode_shown Java) edits CobolSql.java decoding and todo.md item 43 next to my deleted item 42: expect a textual merge conflict in todo.md.
- 2026-12-25 10:05 Oracle suite (task slot + JA16SJIS, oracle-test.sh): description 50/50 + 13/13, oracle_sjis 7/7, manual_pages 3/3; oracle 15/16: sjiscut differed only because the Edit tool stripped the trailing blanks of expected rows 8 and 9 (output itself measured 41EFBFBD20 for row 9, as predicted). Fixed in b874753e3; oracle binary rerun 16/16. Probe: in_java_with_the_database does not reach row 9 of sjiscut, as Java refuses it at row 2 (REFUSED_IN_JAVA, X'82' alone, pre-existing); Java's sent rule is pinned by the interp/java cross-check only. target/tmp removed; EC2 line removed (others still on the box).

- 2026-12-25 09:57 EC2 (no DB): check --workspace --tests 0 warnings; description --lib nls 15/15; interp --test sql 156/156; java --test sql 183/183. Committed 25ecde05c on t0453-sjis-lead-byte. Oracle suite (task slot, + JA16SJIS) and manual_pages running. progress 85.

- 2026-12-25 10:24 procobol-engineer: review fixes 8f01473d9. (1) sqlca.md en/zh/ja: interpreter refuses every JA16SJIS U+FFFD at any database (T0249); beside a JA16SJIS db as_they_are refuses first. (2a) cases.rs a_first_byte_before_sent_blanks_for_the_interpreter_4_23 (kind oracle:23, plsql interpreter, block reading CHARF X'82A08220': Program::text message, BEFORE only); listed NOT_YET in java tests/sql.rs (no interpreter in Java). (2b) oracle_sjis a_first_byte_before_sent_blanks_with_the_interpreter_t0453 (inline program, INSERT of CHARF X'41822020' at the JA16SJIS db: as_they_are 'bytes X'8220' ... stores as X'8148''; confirmed not skipped). (3) CJK slips fixed. Optional descriptor-name wording not done. EC2: check workspace + cli --features oracle --tests 0 warnings; interp sql 157/157; java sql 184/184; oracle_sjis a_first_byte* 2/2 (task slot, JA16SJIS). progress 100.

## Result

Commits 25ecde05c, b874753e3 on t0453-sjis-lead-byte (from origin/main d98639ccc).

- A JA16SJIS first byte before blanks which are sent (PICX=CHARF, VAR ... IS CHARF, VARCHAR within its length, LONG; 4-23, 14-25) is now one U+FFFD with the first blank, as Oracle converts it (measured: sjiscut row 3 X'8220' -> EFBFBD, new row 9 X'41822020' -> 41EFBFBD20). Rust: nls `decode_sent`/`decode_as`, `first_changed` reads as sent, sql.rs `chars_sent` behind `sent_text`, interpreter `Program::text`. Java: `decodeSent`/`decodeAs`, `charsSent` in `sentChars` and the CLOB buffer, `firstChanged`. At a database of the NLS_LANG set the existing `as_they_are` refusal applies (first_changed gives X'8220').
- Still refused (strict `decode`, message now "...while it is not known whether the blanks of this text go with it"): texts read with blanks then trimmed, such as a descriptor name in a host variable (tested). The dynamic statement text, the todo's open case, never reaches this rule: decode_coded refuses any lone first byte, blanks or not (tested). The manuals (12.2 9-5; 8.0.3; Precompilers 1.8) do not say whether SQLLIB strips a host string's blanks; not needed.
- No unspecified point registered: the remaining refusal is a Cobaltite limit (names keyed by characters), not a vendor behaviour that changes the result.
- Tests: check --workspace --tests 0 warnings; description --lib nls 15/15; interp --test sql 156/156; java --test sql 183/183; rules manual_pages 3/3; oracle-test.sh: description 50+13, oracle 16/16 (after fix), oracle_sjis 7/7.
- Docs en/zh/ja: using/input/sqlca.md (JA16SJIS first-byte bullets, test list), dialects/compatibility/README.md (NLS bullet; no table cell change), evidence/sql.md (T0453 bullet under ja16sjis-first-byte). todo.md item "42." removed.
- Review fixes 8f01473d9: interpreter docs corrected; tests a_first_byte_before_sent_blanks_for_the_interpreter_4_23 (interp) and a_first_byte_before_sent_blanks_with_the_interpreter_t0453 (oracle_sjis); CJK fixes. Optional descriptor-name wording ("not supported: ...") not done.
- Open: none. Merge note: T0454 also edits CobolSql.java decoding and deletes the adjacent todo item 43 -> textual conflict in todo.md expected.

## Notes for others
- 2026-12-25 09:38 pm: dispatched code-first (box down; user 09:36 "派").
- 2026-12-25 10:12 pm: 25ecde05c b874753e3 verified. Descriptor-name refusal: a Cobaltite limitation (not an unsettled Oracle behaviour), so a tested not-yet refusal, no registry point. Review dispatched.
- 2026-12-25 10:18 pm: review (ae6d76fc97e4d6af5) handed back 3 must-fix: sqlca.md:112 wrong on interpreter (Program::text refuses every U+FFFD in JA16SJIS); no test at interpreter refusals for X'..8220' (Program::text, as_they_are at JA16SJIS db); CJK slips zh/ja sqlca.md:115. Sent back to author.
- 2026-12-25 10:23 pm: fix 8f01473d9 verified (clean tree, 6 files); re-review sent to ae6d76fc97e4d6af5.
- 2026-12-25 10:24 pm: re-review passed (8f01473d9); ready-to-merge. Expect todo.md conflict with T0454.
- 2026-12-25 10:44 pm: merged in batch 254 (main 70ef8562f).
