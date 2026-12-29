---
id: T1001
title: Micro Focus - NATIVE EBCDIC alone: comparisons and sort keys in the order of EBCDIC
short: MF：NATIVE EBCDIC 比较顺序
state: review
priority: high
size: S
estimate_h: 7
actual_min: 30
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1001-ebcdic
branch: t1001-ebcdic
depends: [T0993]
claims: [comparisons, SORT, functions of cobaltite-ir, runtime, java]
progress: 35
batch: 298
---

## Brief

The rows are in design/cases/mf-directive-values.tsv (worktree koopa-rs-t0993-mf-points), corrected by the review in tasks/T0993. Evidence: docs/evidence/micro-focus.md in 9e6393163. Order of HRLHLHACHA01; HIGH-VALUE is above all (HRLHLHPDF205).

## Log
- 2026-12-29 PM: decisions on studies/T1001.md: one table with the point for NATIVE and SORT SEQUENCE; `|` belongs to the point; three slices, this task is slice 1, the others follow when it is designed; web search before the point is registered; at `unguaranteed` code page 37 with the warning.
- 09:31 manual-researcher: rows classed, 10 rows added (file below). No code.

- 2026-12-30 00:19 internal-designer: design of slice 1 committed (d2ad2a80b, t1001-ebcdic): design/mf-native-ebcdic.md, rows MDV-032, 118, 120 to 122, 125, 168, 171 to 173 rewritten, 164 to 167, 169, 170 joined from the patch, 200 to 237 new; evidence #mf-native-ebcdic-web (real browser). Point UDI084. Row 173 is split: its SQL part is 237. No code, no cargo.

## Time
- 2026-12-29 09:15 → 09:31 manual-researcher (T1003, T1001 and T1000 together, search and tables), see T1003

- 2026-12-30 00:05 → 00:19 internal-designer (14 min)

## Result

## Notes for others

### Each row: settled or a point (manual-researcher, 2026-12-29 09:31)

New rows MDV-164 to 173 in `~/.cobaltite/patches/batch294/mdv-odoosvs-native.tsv`, to be joined to `mf-directive-values.tsv` by its owner. Pages in English of VC 12.0: `dju1742953132410_2` (NATIVE), `pvj1742953131703_2` (EBC-COL-SEQ), `zvn1742953023759` (table), `plo1742952417452` (SPECIAL-NAMES), `dgg1742953024410` (OBJECT-COMPUTER).

| Rows | State |
| --- | --- |
| 025, 026, 028 to 031, 033, 115, 116, 119, 124, 126 to 129, 131 to 134; new 164, 165, 166 (first half), 167 | settled by the pages |
| 027, 117, 118, 121, 123, 130; new 173 | follow from the pages |
| 032, 122, 125; new 166 (second half), 168, 171, 172 | the new point |
| 120; new 169, 170 | ours |

- **The EBCDIC column of VC 12.0 agrees with the 48 older editions compared**, from Object COBOL 4.1 on, but for the way they print X"4A", X"60", X"C0" and X"D0"; Server Express 2.0 and 2.2 (ja) have blanks at nine special characters. Object COBOL 4.1 and Net Express 3.0 (lracha) print the braces at X"C0" and X"D0": cite them for `{` and `}`.
- **`|` has no single place:** X"4F", X"6A" and X"FA". It belongs to the point, beside `[`, `]`, `^` and the bytes above X"7F" (168).
- **"." is printed twice**, at X"4B" and X"70"; X"4B" is meant (169). Do not build the order by a search for the character.
- **FS, GS, RS, US** are IFS, IGS, IRS and IUS at X"1C" to X"1F"; the "FS" at X"22" is another character (170).
- **Missing before:** SYMBOLIC CHARACTERS and CLASS with THRU or a number take the native order too (164 to 167).
- **Groups with COMP or COMP-3 as sort keys (171)** are common and stop by the point where such a byte decides.

## Research (manual-researcher, 2026-12-29, 09:32 to 10:02 for T1000, T1001, T0929, T0947 and T0945 together)

- Evidence `#mf-odoosvs-native-guides` (8a6fee193, t0997-mf-research); rows in ~/.cobaltite/patches/batch294/mdv-odoosvs-native.tsv.
- Changed: MDV-122 and 172: HIGH-VALUES is X"FF" (article 33342 of the vendor; HRLHLHCLANU014F004), no longer the new point. The author of t0993's evidence drops "which byte HIGH-VALUE is".
- 2026-12-29 16:00 pm: no agent works on it; back to planned for batch 296, what is written stays as recorded above.
