---
id: T0551
title: "Pro*COBOL: size a text bind to its value, so texts over 8191 characters run instead of being refused"
owner: procobol-engineer
priority: high
size: M
estimate_h: 1.2
actual_min: 0
progress: 0
state: planned
worktree:
branch:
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

## Log

## Result

## Notes for others
- 2026-12-25 17:45 pm: created from the T0533 review (reviewer follow-up idea; valid code refused, so high).
- 2026-12-25 18:51 pm: note from T0533: fits does not check IN binds of PIC N (national) values; cover national binds too.
