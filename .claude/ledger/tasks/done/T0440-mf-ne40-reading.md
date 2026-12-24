---
id: T0440
title: "MF NE 4.0 J diagrams: read every rendered format into a same/differs/absent table per family (split b of T0438)"
owner: grammar-engineer
priority: medium
size: L
estimate_h: 2.5
actual_min: 50
progress: 100
state: merged
updated: 2026-12-25 08:31
commits: [e78c50fed, aec2e403c]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0440-mf-ne40-reading
branch: t0440-mf-ne40-reading
depends: []
claims: [crates/cobaltite-parser/tests/diagrams/mf-ne40-ja-reading.tsv]
---

## Brief

Split from T0438 (see tasks/T0438-mf-ne30-ne40-diagrams.md Result and Notes for others: counts, why VERSIONS cannot be changed part by part, picture mapping script in the PM scratchpad t0438/).
NE 4.0 J (reference/micro-focus/net-express-4.0-ja/bklr.pdf): 293 formats cut into 1-px strips; read each from a rendered page (text is extractable). Output: one row per family of the 678 - family, NE4.0 page, same/differs/absent vs the 4.0 spec, note. No VERSIONS change, no grammar change.


## Time
- 2026-12-25 07:34 → 08:18 grammar-engineer (44 min)
- 2026-12-25 08:25 → 08:31 grammar-engineer (6 min, review fixes)

## Log

- 2026-12-25 pm: created from the T0438 split.
- 2026-12-25 07:38 grammar-engineer: started; read T0438 Result/Notes; box running; local python broken, so rendering on EC2 (/tmp/t0440).
- 2026-12-25 07:50 grammar-engineer: page strips clustered into bands (y gaps, page carry, icon filter), 597 items in 70 montages; typed formats (MS-Gothic/Arial text) extracted separately.
- 2026-12-25 08:05 grammar-engineer: every montage of p1-600 read against the specs. Appendix A sampled (p612, p614, p620-648): it repeats the body; report writer and debugging formats there are broken-image placeholders. Glossary division header p731 is typed text.
- 2026-12-25 08:14 grammar-engineer: tsv written; script check: each of the 678 family ids has exactly one row, none missing, no duplicates; 333 same, 48 differs, 297 absent, 2 ne-only. Evidence note appended en/zh/ja. Commit e78c50fed.
- 2026-12-25 08:18 grammar-engineer: /tmp/t0440 on EC2 removed; ec2.md line removed. No cargo run: nothing reads the tsv yet (no test reads *.tsv in the diagrams root; overview_lists reads only the lists/ subfolders). manual_pages not run: the note cites no page IDs.
- 2026-12-25 08:31 grammar-engineer: review fixes aec2e403c: HRLHLHPDF211IMG (p168) same (brace before file-name-4), totals 334/47/297; docs en/zh/ja: the class definition of 17.2 p566 named instead of CLASS-ID, INSPECT TRAILING moved to the absent bullet, the slip rule stated; tsv header: reading record only, no test reads it, T0441 wires it in; slip rule (misspelt keyword same, wrong operand differs). No EC2.

## Result

- `crates/cobaltite-parser/tests/diagrams/mf-ne40-ja-reading.tsv` (e78c50fed): one row per family (678): 334 same, 47 differs, 297 absent, plus 2 ne-only rows (DATE-TO-YYYYMMDD/DAY-TO-YYYYDDD/YEAR-TO-YYYY typed formats; >>REPOSITORY UPDATE p588). The header gives the source, method, basis rule, typed formats, truncated pictures, and verdicts.
- Absent: managed syntax, report writer, debugging, segmentation, DBCS, XML extension, the dialect chapters, families only in specs from 5.0 to 12.0, and others (ALLOCATE, FREE, ATTACH, DETACH, SYNC, DECLARE, collections, TRY, RAISE, $REGION, GROUP-USAGE, INSPECT TRAILING, SET SIZE/CONTENT, STOP ITERATOR, >>DEFINE, >>EVALUATE FALSE, COPY Fujitsu/Hitachi).
- Present in NE 4.0 though their specs start at 5.0 (for T0441): DEFINED condition, >>IF, >>EVALUATE formats 1 and 2, procedure-pointer comparison, constant expression (narrower).
- Notable differences: listed in the docs note (docs/evidence/micro-focus.md, last section) and in the tsv notes; slips in the pictures are marked as slips.
- Docs: docs/{,zh/,ja/}evidence/micro-focus.md, new last section.
- Not done: no cargo test (nothing reads the tsv); wiring into VERSIONS and specs is T0441.

## Notes for others
- 2026-12-25 08:18 pm: verified e78c50fed; review dispatched. Notes for T0441 (5.0-spec families present in NE 4.0; typed-text formats lack underlines; p280 ZERO-FILL text-based) stay in this Result.
- 2026-12-25 08:26 pm: aec2e403c checked (tsv line 2 and row 336 same, docs counts); review fixes were mechanical; ready-to-merge.
- 2026-12-25 08:41 pm: merged in batch 251 (main 95fe27ee2).
