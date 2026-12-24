---
id: T0392
title: "MF diagrams: 2.3U1/2.3U2 as versions, settle their differs rows"
owner: grammar-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 21
progress: 100
state: merged
worktree: ../koopa-rs-t0392-mf-23-diagram-versions
branch: t0392-mf-23-diagram-versions
depends: T0389, T0386 merged
claims: crates/cobaltite-parser/tests/diagrams (mf, diagrams.rs)
commits: [0c5cab3e8]
started: 2026-12-25 00:34
finished: 2026-12-25 00:55
updated: 2026-12-25 00:55
---

## Brief

Add 2.3U1 and 2.3U2 to VERSIONS of tests/diagrams.rs (dialect versions come with T0389). Settle the 23+36+36 rows of mf-ja-editions-differs.tsv for them: @version files or image: lines for the SERVICE/JVM pictures missing in 2.3U2 and the three pictures with different bytes (GUID-5654E958, GUID-63DF25DD, HRLHLHPDF605IMG). Regenerate the overview.
Source: T0386 Result (tasks/T0386-mf-ja-editions-coverage.md, "Proposed split"), mf-ja-editions-differs.tsv, tools/mf-manuals/ja-editions-directives.tsv.

## Time
- 2026-12-25 00:34 → 00:55 grammar-engineer (21 min)
- 2026-12-25 00:56 → 01:04 reviewer (8 min, review; not added to actual_min)

## Log

- 2026-12-24 pm: created from T0386's proposed split.
- 2026-12-25 00:34 grammar-engineer: started; read T0386 Result, diagrams.rs (VERSIONS, partial, before:, carry_known), the 95 rows.
- 2026-12-25 00:44 grammar-engineer: page check (scratchpad t0392/f.js, family-aware: for each of 571 specs naming 2.3, the page of 2.3U1/ED+VC 2.3U2 that shows the 2.3 picture compared by bytes; else the picture shown matched against every picture a spec of the family transcribes): 1096 claims same pictures as 2.3, 25 hold by the 3.0 picture of the same spec (SERVICE/JVM C05-C47, 216, 917-920, 308/309), 9 go to the 3.0 spec of the family (GUID-5654E958, HRLHLHPDF605, OPERATORIDEXT2010 in U1+U2; GUID-451A097C, HRLHLHPDF310, GUID-E8D2C1D1 in U2), 10 text-only (general format text same, only パラメータ→パラメーター). 6 families named from 3.0 only are drawn in U1/U2 too (4 before: accepted, 2 before: flagged: DBCS class tests GUID-30277FCB, $REGION GUID-C858519F). progress 30 (check done; edits, test, TSV, overview left)
- 2026-12-25 00:47 grammar-engineer: specs edited (54 versions lines, 47 `#` lines, 2 image lines), VERSIONS/partial + README; EC2 diagrams run 1: 9/10, diagrams_of_micro_focus 5 failures: MF:18 not accepted for OPERATOR-ID B-NOT/B-LEFT/B-RIGHT and 78 VALUE TRUE/FALSE (grammar marks from 19; 2.3U1/U2 draw them) -> known: gap lines. Run 2: 10/10 (COBALTITE_WRITE_OVERVIEW=1), overview copied back (6 pages, rest LF-only noise dropped). progress 85
- 2026-12-25 00:54 grammar-engineer: cargo check -p cobaltite-parser --tests 0 warnings; diagrams 10/10 without write; cobaltite-rules manual_pages 3/3. TSV: 95 rows replaced by recheck (39 left, 35 noted, 4 XMLS as in 2.3). EC2 line removed. Committed 0c5cab3e8. progress 100 (all brief steps)

- 2026-12-25 01:04 reviewer: review of 0c5cab3e8: no confirmed bug. Checked all 66 changed non-@ specs against ED23U1/ED23U2/VC23U2 pages by bytes vs 3.0 (all consistent; U1 "noimg" cases show the 2.3 lrpdf picture as claimed); family scan of all 860 specs: only GUID-30277FCB (U1,U2) and GUID-C858519F (U2) are drawn by the updates but not named (already T0404). 39 TSV rows recount ok (35 noted with a 2.3 row of the same kind, 4 XMLS unshown as in 2.3). 5 known: lines cite HRLHLHPDFX11/HRLHLHPDF402 and are stale-checked by diagrams.rs (accepted-now fails), so no hidden pass. Overview en/zh/ja regenerated consistently. Doubts (minor, docs outside claims): compatibility/README.md rows 2.3U1/2.3U2 and compatibility-notes/diagrams.md (en/zh/ja) still describe the updates without the diagram check; diagrams/README.md keeps a stale "by_level and before: start at 3.0". Verdict: pass.

## Result

Commit 0c5cab3e8 on t0392-mf-23-diagram-versions (94 files).
- VERSIONS and partial get 2.3U1, 2.3U2 (MF:18). Every claim of 2.3 checked on ED23U1 / ED23U2 + VC23U2 pages (scratchpad scripts f.js, edit2.js, img2.js = T0386 imgcheck with the updates as versions): 574 specs name 2.3U1, 575 name 2.3U2.
- The three byte-differing pictures: GUID-5654E958, HRLHLHPDF605IMG, OPERATORIDEXT2010IMG: updates draw the 3.0 picture, so the 3.0 spec names 2.3U1-; the @2.1-2.3 file stays at 2.3. SERVICE/JVM of 2.3U2 (C05, C06, C07, C25, C46, C47, GUID-56C6A560): the page draws the 3.0 picture of the same spec (already named by range), `#` line added. GUID-451A097C, HRLHLHPDF310, GUID-E8D2C1D1: U1 like 2.3, U2 the 3.0 spec.
- 4 families of 3.0 with before: accepted now name the updates (ATTACH, DETACH, GLOS01, DECLARE U2 only).
- New known: gaps at MF:18 (5 sentences, see Notes). mf-ja-editions-differs.tsv: U rows rechecked, 39 left (35 noted same-as-2.3, 4 XMLS unshown as in 2.3).
- Tests (EC2): cobaltite-parser --test diagrams 10/10 (with and without WRITE_OVERVIEW), manual_pages 3/3, check 0 warnings. Overview en/zh/ja regenerated.
- File names kept (@2.1-2.3 files that now end at 2.3U1 or 2.3U2 keep their names; README says so).

## Notes for others
- PM / grammar: MF:18 (2.3U2 per T0389) does not take OPERATOR-ID B-NOT, B-LEFT, B-RIGHT (HRLHLHPDFX11 of ED23U1, ED23U2, VC23U2 draw them) nor 78 VALUE TRUE/FALSE (HRLHLHPDF402 of ED23U2, VC23U2); the grammar marks them from 19. Recorded as known: gaps in OPERATORIDEXT2010IMG.ebnf and HRLHLHPDF310IMG.ebnf. Fix needs marks by product (2.3U1, 2.3U2) in Cobol.kg; then VERSIONS could map 2.3U1/2.3U2 to MF:2.3U1/MF:2.3U2.
- PM / grammar: the DBCS class tests (GUID-30277FCB, HRLHLHDBCS01 of ED23U1, ED23U2, VC23U2) and $REGION (GUID-C858519F, page of ED23U2, VC23U2 only) are drawn by the updates with the bytes of 3.0, but their specs say before: flagged at 16-18 ("the level follows the pages of 2.3"). Not changed here: naming the updates would require MF:18 to accept them, which contradicts the marks; a decision on 2.3 vs 2.3U2 at level 18 is needed.
- docs (outside claims): strict-mode.md "Enterprise Developer 2.1 to 2.3, in part" (en/zh/ja) and todo.md item give the partial versions and their family counts; add 2.3U1 (574 of 677) and 2.3U2 (575 of 677) and the new MF:18 gaps.
- 2026-12-25 00:55 pm: 0c5cab3e8 verified; review. Decision: level 18 = 2.3U2 (user, T0389), so DBCS/$REGION families follow 2.3U2 at 18 -> grammar marks by product in T0404.
- 2026-12-25 01:05 pm: review pass; ready-to-merge.
- 2026-12-25 01:12 pm: merged in batch 241 (main 4d3bfd827, pushed).
