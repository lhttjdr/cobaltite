---
id: T1000
title: Micro Focus - ODOOSVS: the length after OCCURS DEPENDING ON is computed when the object changes
short: MF：ODOOSVS 变长表长度
state: dropped
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree:
branch:
depends: [T0993]
claims: [layouts, moves, files of cobaltite-ir, runtime, java]
progress: 25
batch: 295
---

## Brief

The rows are in design/cases/mf-directive-values.tsv (worktree koopa-rs-t0993-mf-points), corrected by the review in tasks/T0993. Evidence: docs/evidence/micro-focus.md in 9e6393163. Unknown until the next counted change, UDI014 at the use, not before the run.

## Log

- 2026-12-29 pm: joined to T1124 (same root); its brief, rows and pages count there.
- 09:31 manual-researcher: rows classed, 10 rows added (file below). No code.

## Time
- 2026-12-29 09:15 → 09:31 manual-researcher (T1003, T1001 and T1000 together, search and tables), see T1003

## Result

## Notes for others

### Each row: settled or a point (manual-researcher, 2026-12-29 09:31)

New rows MDV-154 to 163 in `~/.cobaltite/patches/batch294/mdv-odoosvs-native.tsv` (last column: settled, follows, point, ours), to be joined to `mf-directive-values.tsv` by its owner. MF page in English: `fqo1742953134410_2` (VC 12.0).

| Rows | State |
| --- | --- |
| 011 to 019, 023, 024, 073, 075, 078, 088, 090 to 094, 100, 103 to 105, 108, 109, 111, 113; new 155, 157 | settled by the pages |
| 076, 077, 089, 095 to 097, 102, 107, 110; new 154, 156, 158, 161, 162 | follow from the pages |
| 020, 021, 074, 085 to 087, 098, 099, 101, 106; new 159, 160 | point, UDI014 at the use |
| 022, 079 to 084 (ACCEPT, STRING, UNSTRING, INSPECT, SET, PERFORM and SEARCH VARYING) | in the table a point; I read them as settled, new row 163 |
| 112, 114 | ours |

- **For the PM, 022 and 079 to 084:** the page of the directive says "evaluated at the time when the OCCURS DEPENDING ON item is modified". The table uses this sentence for arithmetic (091 to 094), so it has to hold for every statement that names the object. IBM p. 169 names only a move, but its own example uses ADD. CALL, EXEC SQL, EXEC CICS and REDEFINES do not name the object as an item they change: they stay a point.
- **100:** settled that the length is computed; where the storage behind it lies is not, so it stays refused.
- **SEARCH (154):** the directive speaks of lengths and addresses only, so the last element is by the present value of the object.
- **More evidence:** VS COBOL for OS/VS, GC26-3857-3 p. 248: before RELEASE the object is moved to the sort record, which "presets the sort file record length". Appendix L of the Migration Guide (UNSTRING) is about VS COBOL II and is none.

## Decisions of the PM (2026-12-29)

- MDV-022 and 079 to 084 count as a change of the item ("when the item is modified"), no UDI014.

## Research (manual-researcher, 2026-12-29, 09:32 to 10:02 for T1000, T1001, T0929, T0947 and T0945 together)

- Evidence `#mf-odoosvs-native-guides` (8a6fee193, t0997-mf-research); rows in ~/.cobaltite/patches/batch294/mdv-odoosvs-native.tsv, last column = class.
- Changed: MDV-108 runs (was refused by the warning of IBM), MDV-163 replaces 022 and 079 to 084. New: MDV-174, 175, and 176 (VALUE behind a sliding table: COBCH1962 from 6.0 on; before a point; our run shows a space without a word).
- The list "Not told" (ACCEPT, STRING, ...) of the evidence of t0993 has to go.
