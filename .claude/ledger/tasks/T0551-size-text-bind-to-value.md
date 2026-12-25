---
id: T0551
title: "Pro*COBOL: size a text bind to its value, so texts over 8191 characters run instead of being refused"
owner: procobol-engineer
priority: high
size: M
estimate_h: 1.2
actual_min: 0
progress: 75
state: running
worktree: ../koopa-rs-t0551-size-text-bind
branch: t0551-size-text-bind
depends: T0533 T0535
claims: crates/cobaltite-description/src/sql/oracle.rs (bind sizing, TEXT_BIND), Java Jdbc/CobolDatabase bind sizing
---

## Brief

T0533 refuses a text host value longer than Cobaltite's fixed 8191-character client bind. The bind size is Cobaltite's own choice: OCI 19c GUID-2A4C92CD leaves it to the program, and Pro*COBOL sends a long VARCHAR. So valid code is refused, which makes this high.

Size each text bind to its value, up to the limit of the Oracle type, so the refusal is left only where Oracle itself has a limit. Apply this on every path: execute, block, RETURNING, OPEN, batch, and Java. Remove the T0533 refusals that become unreachable, together with their tests, or keep them only at the real Oracle limits with tests at those places.

Done means:
- Oracle tests show texts over 8191 characters running in run and Java on every path.
- Docs updated in en/zh/ja.
- 0 warnings; commit only green.

Raw estimate 3.5 h × factor 0.33 ≈ 1.2 h.

## Time
- 2026-12-25 19:43 → (open) procobol-engineer

## Log
- 2026-12-25 19:43 procobol-engineer: started; read T0533 result, oracle.rs bind sizing, Java Jdbc fits/cutGiven/wrapped.
- 2026-12-25 19:56 procobol-engineer: code: oracle.rs text_chars (8191 chars where they fit, else floor(32767/widest), else dynamic), bound sizes Text and National, fits removed, cut_given/national_given/failed_block per-bind sizes, batch set_type per column; Java textChars/sizes/textType(k)/plsqlBytes, fits+tooLongText removed. cli test a_text_bind_sized_to_its_value_guid_2a4c92cd (measuring first). Open: host-table elements of a block stay VARCHAR2(8000) (TABLE_TEXT, measured T0535), interpreter text_bind does not follow grown binds. progress 45 (code written, unmeasured).
- 2026-12-25 20:09 procobol-engineer: measured on Oracle Free (US7ASCII client, AL32UTF8 db): 9000/32767 run in run+Java on all paths; >32767 bytes = LONG: SQL ORA-01461 (insert, returning, open, batch) both, CLOB insert ok both, block/give 40000 run ok but Java ORA-06502; PIC N 33000 SQL: run ORA-01461, Java ok (NCLOB); nblock 33000 run ok, Java 6502. Java now refuses (Jdbc.sendable) text >32767 in block/CALL and PIC N >32764 UTF-8, before sending. Test pinned. Docs en/zh/ja (interpreters.md, compatibility). Full check + unit + oracle-test.sh running. progress 75.

## Result

## Notes for others
- 2026-12-25 17:45 pm: created from the T0533 review (reviewer follow-up idea; valid code refused, so high).
- 2026-12-25 18:51 pm: note from T0533: fits does not check IN binds of PIC N (national) values; cover national binds too.
- 2026-12-25 19:43 pm: dispatched from main 88b4df16d (T0533/T0535 merged). Includes the PIC N IN-bind check over 32764 bytes of UTF-8 (run DPI-1019, Java accepts) noted by the T0535 reviewer.
