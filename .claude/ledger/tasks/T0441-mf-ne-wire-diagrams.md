---
id: T0441
title: "Wire NE3.0 (MF:11) and NE4.0 (MF:12) into diagrams.rs VERSIONS and close the level 11/12 grammar gaps (split c of T0438)"
owner: grammar-engineer
priority: high
size: XL
estimate_h: 8.0
actual_min: 2
progress: 0
state: planned
worktree:
branch:
depends: [T0438, T0440]
claims: [crates/cobaltite-parser/tests/diagrams/**, diagrams.rs, crates/cobaltite-grammars/kg/Cobol.kg]
---

## Brief

Split from T0438 (see tasks/T0438-mf-ne30-ne40-diagrams.md Result and Notes for others: counts, why VERSIONS cannot be changed part by part, picture mapping script in the PM scratchpad t0438/).

After T0438 and T0440 give the reading tables: add MF:11/MF:12 to VERSIONS in one commit, each family names them or before:, and close the Cobol.kg level 11/12 gaps that the before: checks then reveal. Needs golden full + NIST in its tests. XL: split again when the tables show the size.

## Time
- 2026-12-25 11:45 → 11:49 planner (2 min; session shared with the other split task)

## Log

- 2026-12-26 16:57 pm: raised to high by the user (Micro Focus strict mode and differences between versions).

- 2026-12-25 pm: created from the T0438 split.

- 2026-12-25 11:49 planner: split proposed in Result (counts from specs and the NE reading TSVs at main dc2062e68); no code, state stays planned.

## Result

### Proposed split (planner, 2026-12-25, from main dc2062e68; no code)

Measured by joining the families of tests/diagrams/mf (version ranges, `before:`) with the verdicts of mf-ne30-ja-reading.tsv and mf-ne40-ja-reading.tsv (awk, 2026-12-25):

- 283 families same in NE 3.0 and NE 4.0: add `NE3.0 NE4.0` to `versions:` by script.
- 48 families differ in one or both (15 both, 20 NE4.0 only, 7 NE3.0 only, others mixed): each needs a spec `@NE3.0…` / `@NE4.0` transcribed from the picture.
- 44 families absent in NE 3.0 but drawn in NE 4.0 (38 same, 6 differ), and 8 of the 5.0+ families drawn in NE 4.0 (DEFINED, >>IF, >>EVALUATE, procedure-pointer comparison, constant expression; T0440 Result): name NE4.0 alone (non-contiguous ranges such as `NE4.0 5.0-12.0` are already the syntax of `versions:`).
- 174 families with a 2.x version but absent in both NE books and no `before:`: they need one once NE3.0 is the first version. "Absent" is often "not in this book" (report writer, DBCS, dialect chapters in other books), so each needs flagged-with-source (Cumulative Changes 12.0) or accepted-with-page, not a blanket flagged.

VERSIONS cannot be changed in part (T0438 log 07:29), so the decisions are first collected in files no test reads (green commits), then applied in one commit. Levels 11/12 are older than the downstream level 18, so for "blocks real MF programs" the coverage gaps (NE syntax refused at MF:11/12) come before the strict gaps.

| # | Title | Covers | Claims | Order | Size |
| --- | --- | --- | --- | --- | --- |
| T0441-a | `before:` decisions for families absent in NE 3.0 / NE 4.0 | the 174 + 44 rows above: a column `before` (flagged + change-list page, or accepted + page/other book) added to both reading TSVs; start with the 144 managed GUID families (Cumulative Changes 12.0 settles most) then report writer, XML, threads, DBCS, function definitions | tests/diagrams/mf-ne30-ja-reading.tsv, mf-ne40-ja-reading.tsv | parallel to T0464; if the non-managed rest exceeds 3 h split a1 managed / a2 rest | L, 3 h |
| T0441-b1 | Draft specs for the NE 3.0 differs (22 families incl. the 15 that differ in both) | `ne-draft/<id>@NE3.0….ebnf` with `#` lines naming NE 3.0 J page/xref | tests/diagrams/ne-draft/** (new dir, read by no test) | parallel to a | M, 2 h |
| T0441-b2 | Draft specs for the NE 4.0-only differs (about 26 families) and the typed formats without underlines (T0440 Notes) | same dir, `@NE4.0` | tests/diagrams/ne-draft/** | after b1 (same dir) | M, 2 h |
| T0441-c | Wire NE3.0 (MF:11) and NE4.0 (MF:12) as partial versions in one commit | VERSIONS + `partial` in diagrams.rs; script applies the TSV verdicts and a's `before:`; moves ne-draft/ into mf/; runs the diagrams test and records every failing check as a `known:` line (no grammar change), so the commit is green and the gap counts are measured; strict-mode.md, compatibility README cells/notes for NE 3.0/4.0 ×3; overview rewrite | diagrams.rs, tests/diagrams/mf/**, tests/diagrams/ne-draft/**, docs/dialects/compatibility/README.md ×3, docs/dialects/compatibility-notes/strict-mode.md ×3, syntax-diagrams pages | after a, b1, b2 and after T0464-f (both edit `partial`/VERSIONS); diagrams test, manual_pages; no golden (no grammar change) | M, 2.5 h |
| T0441-d | Close the level 11/12 coverage gaps (NE syntax refused at MF:11/12: marks MF<16, MF<18, MF<19 that are too high) | `known: … accepted` lines c left at MF:11/12 | Cobol.kg, those specs, docs/todo.md | after c, and not beside any T0464 grammar subtask (Cobol.kg); golden full + semantics/interp + NIST | M-L, 2-3 h (count known after c) |
| T0441-e | Close the level 11/12 strict gaps (marks MF<11 / MF<12) | `known: … flagged` lines c left at MF:11/12 | Cobol.kg, those specs, note 4 ×3, docs/todo.md | after d; split by statement group if c measures more than about 60 checks | L, 3 h per about 60 checks (unknown until c) |

Before a: T0464-i (byte census of the Server Express 4.0 SP1 GIFs, also level 12) can confirm or correct the NE 4.0 eye readings cheaply; worth running first if a free session exists.

Total about 14.5 h + e (unknown), 6+ sessions.

## Notes for others
- 2026-12-25 08:18 pm: from T0440 Result: NE 4.0 already has DEFINED, >>IF, >>EVALUATE TRUE (same as 5.0 spec) and >>EVALUATE value, procedure-pointer comparison, constant expression (drawn differently); typed-text formats show no underlines; p280 ZERO-FILL rests on text. Source: tasks/T0440-mf-ne40-reading.md
- 2026-12-25 11:43 pm: priority -> high (user rule 2026-12-25: bugs and valid MF/Pro*COBOL code refused are high).
- 2026-12-25 11:50 pm: split proposed in Result. Priority back to medium: NE 3.0/4.0 (MF:11/12) are older than the downstream-relevant levels and item 4 of priorities.md puts older MF lower; only T0441-d refuses valid code and it depends on a-c. User may override.
