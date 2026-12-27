---
id: T0823
title: PL/SQL interpreter - a CLOB assigned to a VARCHAR2 gives a false PLS-00382
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.4
actual_min: 15
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: []
claims: [assignments of cobaltite-plsql]
commits: [495eb5a46]
---

## Brief

Found by reading only (report of T0783). Confirm by the PL/SQL Language Reference (implicit conversion table) and measure at both databases; correct assignment, limits (ORA-06502) and arguments alike.

## Time

- 2026-12-27 11:38 → 12:00, 13:01 → 13:20 procobol-engineer (share of one session with T0783, T0819, T0823, T0824, T0825; between them the usage limit)

- 2026-12-27 13:20 → 14:00 procobol-engineer (share of one session with T0783, T0819, T0823, T0824, T0825)

## Log

- 2026-12-27 11:38 pm: created from a report of this round.

- 2026-12-27 13:20 procobol-engineer: `patches/T0823.patch`: code and tests; not compiled or run; the docs are not written yet.

- 2026-12-27 14:00 procobol-engineer: points of the review of 13:23 done, in `patches/T0783-four-2.patch`.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

Measured (probes T0823-T0825-T0819-probe-10/11.sql, both databases): a CLOB or NCLOB converts to a text and back, a BLOB to a RAW and back, in an assignment, an initial value, a field, an element, RETURN and an argument. Beyond the size of the variable or 32767 bytes: ORA-06502; an empty LOB is NULL. Tests: cases/lob_conversions.toml, two cases of cases-ja16sjis/bytes.toml.

Patches on e5ef8fc37: `patches/T0783-four-2.patch` (T0783, T0823, T0825, T0819 as one commit), then `patches/T0824-2.patch`.

### Review

2026-12-27 13:23 cobaltite-reviewer, patches/T0823.patch on T0783-choice.patch, by reading; nothing compiled or run. **RETURNED**, for two tests and the docs; the code is in order.

- `lob_assignable` decides assignment, initial value, field, element, RETURN and argument alike, and tells RAW and ROWID from the texts; limits, an empty LOB, OUT and IN OUT, and PLS-00382 and PLS-00306 have cases.
- **No test reaches the two refusals of `lob_value`**: "a LOB which FREETEMPORARY freed as a text or a RAW" and "a CLOB with half of a character as a text" (the case in character_sets.toml is of SUBSTRB).
- Docs missing, as said. "Not done yet, and refused" of the overloads in plsql.md still lists a CLOB for a text and a RAW for a BLOB (en, zh, ja): false with this patch.

### After the review of 13:23

- A freed LOB is ORA-22275, measured, with cases in lob_conversions.toml. A CLOB with half of a character is an internal error: SUBSTRB, which would make one, is refused before.
- Docs in en, zh, ja; the list of what is not done yet is corrected.

### Found by the runs at Oracle (14:00 to 14:25)

- RAW to BLOB, BLOB to BLOB, NCLOB to CLOB and CAST(NULL AS BLOB) are taken; a CLOB of 32767 bytes for a shorter variable tells "character string buffer too small"; an empty temporary LOB fills a CHAR with blanks.

- 14:34: committed as 495eb5a46 in t0752-java-block-tables; related tests green. The full cli oracle at the final code is due in round 288.

### Review of 495eb5a46 (2026-12-27 14:37): PASS, on condition of round 288

By reading only. The points of 13:23 are closed: a freed LOB is ORA-22275 with its cases, half of a character is an internal error, and the docs are corrected.

## Notes for others
