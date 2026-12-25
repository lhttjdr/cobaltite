---
id: T0453
title: "Pro*COBOL todo 43: JA16SJIS lead byte before sent trailing blanks"
owner: procobol-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 0
progress: 70
started: 2026-12-25 09:38
state: running
worktree: ../koopa-rs-t0453-sjis-lead-byte
branch: t0453-sjis-lead-byte
depends: 
claims:
updated: 2026-12-25 09:53
---

## Brief

From docs/todo.md (item group 2 in tasks/T0451-todo-cleanup.md Result). Pro*COBOL todo 43: JA16SJIS lead byte before sent trailing blanks. Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time
- 2026-12-25 09:38 → (open) procobol-engineer

## Log

- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).
- 2026-12-25 09:38 procobol-engineer: started; the item is todo.md "42." (second 41 shifts numbering; 43 is decode_shown = T0454). Read T0335, T0337, T0342, T0352 Results.
- 2026-12-25 09:45 analysis: the before-blanks refusal in nls.rs is reached only by non-exact reads (answers, interpreter, Java without JDBC bytes); Rust with a real Oracle already sends bytes (decode_shown). Binds (sent_chars/sent_text, LOB buffer) know their bytes are what goes (CHARF, VARCHAR, LONG keep blanks, 4-23/14-25; VARCHAR2 stripped before, T0342). Dynamic statement text (the todo's open case) never reaches the rule: statement_chars -> decode_coded refuses any lone first byte code by code, blanks or not. Manual: 12.2 9-5 (and 8.0.3, Precompilers 1.8) says only blank-pad the host string, null is part of the statement; 3-7 CONNECT PIC X with trailing blanks fails; nothing on SQLLIB stripping blanks of a host string -> not needed since refused earlier.
- 2026-12-25 09:50 code: nls `decode_sent`/`decode_as` (U+FFFD with first blank when sent; `decode` stays strict, message now "it is not known whether the blanks of this text go with it"); first_changed reads as sent; sql.rs `chars_sent` used by sent_text; interpreter Program::text decode_sent; Java mirror (decodeSent/decodeAs, charsSent in sentChars and LOB buffer, firstChanged). Tests: blanks_go_before_the_characters_are_read_14_25 now CHARF/VAR CHARF/VARCHAR exact (values pinned), new a_first_byte_before_blanks_not_known_to_go_10_12 (descriptor name refused, PREPARE text refused, nothing after); nls unit asserts; tests/oracle sjiscut row 9 X'41822020' PIC X(4) -> 41EFBFBD20. Docs sqlca.md, compatibility NLS bullet, evidence sql.md (en/zh/ja); todo item removed. No unspecified point: the remaining strict place (descriptor name etc.) is SQLLIB-internal, and the statement text is refused for another reason. progress 70 (code+docs; no-DB tests running, Oracle run + commit left).
- 2026-12-25 09:53 note: T0454 (decode_shown Java) edits CobolSql.java decoding and todo.md item 43 next to my deleted item 42: expect a textual merge conflict in todo.md.

- 2026-12-25 09:57 EC2 (no DB): check --workspace --tests 0 warnings; description --lib nls 15/15; interp --test sql 156/156; java --test sql 183/183. Committed 25ecde05c on t0453-sjis-lead-byte. Oracle suite (task slot, + JA16SJIS) and manual_pages running. progress 85.

## Result

## Notes for others
- 2026-12-25 09:38 pm: dispatched code-first (box down; user 09:36 "派").
