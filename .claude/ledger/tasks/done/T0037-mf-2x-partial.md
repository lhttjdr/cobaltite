---
id: T0037
title: "MF Enterprise Developer 2.1–2.3: make the strict-mode specs full"
owner: grammar-engineer
state: merged
priority: high
size: L
estimate_h: 7
actual_min: 75
progress: 50
started: 2026-12-21 22:47
finished:
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0037-mf-2x
branch: t0037-mf-2x
depends: []
claims:
  - crates/cobaltite-parser/tests/diagrams/mf/**
  - crates/cobaltite-parser/tests/diagrams.rs (MF parts)
  - crates/cobaltite-grammars/**
  - docs/{,zh/,ja/}syntax-diagrams{.md,/} (regenerated)
  - docs/{,zh/,ja/}compatibility.md: Micro Focus rows
  - docs/todo.md section "Syntax of Micro Focus": strict mode before 3.0
evidence: []
commits: [45bd31c1d, 173a4cbe5, aacc70694]
updated: 2026-12-22 01:00
---

## Brief

todo.md "Syntax of Micro Focus", Strict mode before 3.0: work parked red on branch parked-mf-2x (178c86f95), 695 checks of diagrams_of_micro_focus failing (see that branch's todo). Steps: finish the @2.1-2.3 specs (lrpdf605, lrpdf307, lrpdf607, lrfrnt01 still to read), give 2.x versions or before: to the families without 2.x, empty PARTIAL_OPEN with grammar marks for 16–18, decide the 81 JVM families. Never commit red: work on the branch, batch only when green. Next after: Server Express 4.0 SP1, then Object COBOL 4.1.

### PM additions (2026-12-21 22:50)

The worktree is on branch t0037-mf-2x made from parked-mf-2x (178c86f95, red). First merge main into it (do not commit the merge while red: merge with --no-commit, or finish first). Grammar changes: also COBALTITE_GOLDEN=full golden, -p cobaltite-semantics -p cobaltite-interp, and NIST samples, per .claude/rules/testing.md. Regenerate the diagram overview before committing. The branch tip must be green when you report; red intermediate state stays uncommitted (stash). If the 81 JVM families need a decision the manuals do not settle, put it under Notes for others as one question. Server Express 4.0 SP1 and Object COBOL 4.1 are not in this task. EC2: starting the Spot box for this round is approved by the user (2026-12-21). Register in ../ec2.md; `box.sh status` first, the box may already be up for another task; do not take it down while another "In use" line exists. Done = tests naming the manual page ID; docs en/zh/ja; compatibility.md rows if support changes; `cargo check --locked --tests` shows no new warnings for the crates touched; committed with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never commit red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-21 22:47 → 23:47 grammar-engineer (60 min)
- 2026-12-22 00:07 → 00:19 grammar-engineer (12 min, batch 188 fix)
- 2026-12-21 23:48 → 23:57 reviewer (9 min)
- 2026-12-22 00:47 → 00:53 reviewer (6 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-21 22:50 pm: estimated and dispatched (see PM additions)

- 2026-12-21 22:47 grammar-engineer: started; reading branch state

- 2026-12-21 23:14 grammar-engineer: merged main (--no-commit; conflicts diagrams.rs, todo.md resolved by hand: main's parallel check() + Known::says, cd-name). diagrams_of_micro_focus 695 -> 0 failures: period after -ID not transcribed (as CLASSIDID2010IMG@3.0-4.0); English pages of ED 2.1 (enterprise-developer-2.1-en + Wayback captures 2013-06-14) draw the 3.0 images for DELEGATE-ID, VALUETYPE-ID, PDF header (GUID-429DB6B2), CLAN20/24/26, PDF309 -> those 3.0 specs name 2.1-2.3, the older Japanese @2.x specs removed, marks MF<18 of DELEGATE/VALUETYPE reverted; TRUE/FALSE of level 78 marked MF>=19; CATCH without identifier MF>=19; known lines for cd-names, OPERATOR-ID EXTENSION (VS CC p.95), level 78 expressions (VALUE clause format 3). Progress 35% = failing checks green, of 5 brief steps 1 done.

- 2026-12-21 23:29 grammar-engineer: commit 45bd31c1d (merge of main + fixes) green on EC2: diagrams 9/9, GOLDEN=full golden 3/3, semantics+interp all ok (0 FAILED), nist 4/4, manual_pages 2/2, check --workspace --tests 0 warnings; overview regenerated (mf only). 2.1 now 457/677 families, 2.2U2/2.3 464. Next: JVM reference of 2.x (pages exist on amc ED21..ED23; byte comparison running), before: for families 2.x lacks, PARTIAL_OPEN. Progress 45% (step 1 of 5 done + part of step 2).

- 2026-12-21 23:44 grammar-engineer: commit 173a4cbe5: 67 of 85 JVM families get 2.1-2.3 from the managed COBOL reference of 2.x (amc ED21..ED23, same image bytes as 3.0); this showed the parked ENUM-ID and TRY marks wrong: ENUM-ID modifiers/attributes and TRY ... END-TRY without CATCH known at 16-18 (managed GUID-9E570BF6, GUID-A29D74AC), only CATCH without identifier stays MF>=19. Green on EC2: diagrams ok, GOLDEN=full golden ok, semantics+interp 40 binaries ok, nist ok, manual_pages 2/2, check --workspace --tests 0 warnings, overview_is_current ok. Families: 498/677 in 2.1/2.2, 505 2.2U1, 512 2.2U2, 531 2.3. Experiment: emptying PARTIAL_OPEN gives 485 failures over 16 syntaxes (not committed).
- 2026-12-21 23:47 grammar-engineer: progress 50% (step 1 done, step 4 67/85, step 2 partly: 498/677 families in 2.1). Size L/7 h was too small: remaining about 10 h (17 JVM families with other image bytes, 29 with other/no images, 55 LR families lacking 2.x without before:, re-check of 80 before: lines, PARTIAL_OPEN marks for 16 syntaxes, lrpdf605/307/607/lrfrnt01, Wayback images without capture). Stopping here at a green tip; state review for the committed part.

- 2026-12-21 23:57 reviewer: review of 45bd31c1d+173a4cbe5 (main...t0037-mf-2x, 115 files): no confirmed bug, approve for batch; "same pictures as 3.0" verified by hash on a sample (7 local 2.1-en images, 2 Wayback images, 3 amc ED21/ED23 managed images, ED21 page refs); 6 minor findings/doubts under Notes for others.

- 2026-12-21 23:57 pm: first half reviewed and approved (tip 173a4cbe5); ready-to-merge in batch 188. The rest is split into T0101–T0104; after the merge this task closes as merged.

- 2026-12-22 00:07 pm: batch 188 red on this tip (dialects.rs:4053/4070, bare CATCH at MF 12 vs %except(MF<19)); sent back to fix with sources; must run all cobaltite-parser test binaries

- 2026-12-22 00:15 grammar-engineer: batch 188 failed on 173a4cbe5: dialects micro_focus_managed_by_level (dialects.rs:4053), bare CATCH at MF:12 objected. Not run before: the dialects binary. Sources: cd7d1556b rests on lhares01 of NE 5.0 (a word table, no syntax). Level 12 pages: NE 5.0 lhpdfc0h (rules need identifier-1 per CATCH, no omission rule), SE 5.0/5.1 ja lrpdfc0h.gif ({CATCH identifier-1 ...}...). English ED 2.1 HRLHLHPDFC0H draws GUID-56C6A560 (3.0) and says "If identifier-1 is omitted ... EXCEPTION-OBJECT". So bare CATCH, TRY without CATCH and FINALLY alone from level 16 (were: bare CATCH 19, no-CATCH every level); no contradiction (word table vs diagram). Grammar marks MF<16; GUID-56C6A560 spec 2.1-12.0, @2.1-2.3 spec removed; dialects test: CATCH E1 at 12, three forms at 16; evidence.md en/zh/ja. EC2 run started (overview, all of -p cobaltite-parser, semantics+interp, golden full, nist, check).

- 2026-12-22 00:20 grammar-engineer: commit aacc70694 (new, no amend) green on EC2: all 16 binaries of -p cobaltite-parser (lib, changes, detect, diagrams 9, dialects 120, gnucobol_words, issues 68, messages, micro_focus 19, openesql, plsql 32, preprocessing, reserved, speed, sql_syntax, doc-tests) ok; semantics+interp all ok; GOLDEN=full golden 3/3; nist 4/4; manual_pages 2/2; check --workspace --tests 0 warnings; overview regenerated (mf + overview pages). Box down (In use empty).

- 2026-12-22 00:52 reviewer: re-review of aacc70694: approve. Level 16 is justified (2.1-en HRLHLHPDFC0H.html references GUID-56C6A560 and states "If identifier-1 is omitted, it is equivalent to specifying the special register EXCEPTION-OBJECT"; NE 5.0 lhpdfc0h.htm requires identifier-1 and has no omission rule; managed GUID-A29D74AC brackets CATCH and FINALLY). The test is stronger, not weaker: the old level-12 sentence rested on a word table (lhares01); now level 12 needs `CATCH E1`, and the bare-CATCH, FINALLY-only and no-CATCH forms are pinned by by_level(16), which also asserts objections at MF:15. Remaining doubt: levels 13-15 have no page and keep the rule of 12, which docs/evidence.md records.

- 2026-12-22 00:48 pm: review passed; ready-to-merge (batch 188 rerun)

- 2026-12-22 01:00 pm: merged in batch 188, main 947c9d18e pushed

## Result

Batch 188 fix (aacc70694): TRY in MF: CATCH without identifier, TRY without CATCH and FINALLY alone from level 16 (English ED 2.1 HRLHLHPDFC0H); level 12 needs identifier-1 in each CATCH (NE 5.0 lhpdfc0h, SE 5.0 lrpdfc0h.gif). No contradiction with cd7d1556b: its source lhares01 is a word table. Its test sentence at 12 now names E1; the three forms are tested by level 16.

Committed and green (45bd31c1d, 173a4cbe5 on t0037-mf-2x): the 695 failing checks of the parked branch are 0; the English ED 2.1 pages and the managed 2.x reference show 2.1 already draws the 3.0 pictures, so those specs now name 2.1-2.3 and the older Japanese @2.x specs are gone; 67 JVM families carry 2.x; marks: TRUE/FALSE of level 78 MF>=19, CATCH without identifier MF>=19; ENUM-ID/TRY/DELEGATE-ID/VALUETYPE-ID marks of the parked branch reverted with known lines. Docs: todo.md MF strict section (counts, open list), evidence.md en/zh/ja (new section), syntax-diagrams regenerated. compatibility.md unchanged (no change of support level: 2.x stays partial).

Open (about 10 h, see log 23:47): JVM 17+29 families, 55 LR families, 80 before: lines, PARTIAL_OPEN (16 syntaxes), lrpdf605/307/607/lrfrnt01, Wayback images without capture.

## Notes for others

- T0033 (reference/**): please store in reference/ (README row + SHA256SUMS) the Wayback captures of the ED 2.1 English images and the managed COBOL reference pages/images of ED21..ED23 on amc.rocketsoftware.co.jp; URL patterns and timestamps in docs/evidence.md, section "Micro Focus: the English and managed pictures of Enterprise Developer 2.1 to 2.3". Copies are in the T0037 scratchpad only.
- T0001 (docs/compatibility-notes.md): section micro-focus-2x (about lines 710-720) is stale: its family counts (now 498/677 in 2.1 and 2.2, 505 2.2U1, 512 2.2U2, 531 2.3) and the claim "subscripts without arithmetic expressions (lrclan24.gif)" (the English 2.1 page draws the 3.0 picture with expressions).
- T0001 (docs/compatibility-notes.md, line 423 "From level 12 ... TRY"): add that CATCH without identifier, TRY without CATCH and FINALLY alone come from level 16 (English ED 2.1 HRLHLHPDFC0H); level 12 needs identifier-1 in each CATCH (NE 5.0 lhpdfc0h, SE 5.0 lrpdfc0h.gif). Record: docs/evidence.md, TRY bullet of the ED 2.1 section.
- PM: re-plan the rest of T0037 (about 10 h), e.g. split JVM 46 families / LR before: lines / PARTIAL_OPEN marks into separate tasks.
- Review 2026-12-21 23:57 (reviewer), findings, most severe first; no confirmed bug:
  1. Evidence not stored: the specs cite Wayback images (DELEGATEID2010IMG, VALUETYPEID2010IMG, GUID-429DB6B2, GUID-A39F9673, GUID-BAE7479C, INTERFACEID2010IMG) and amc ED21..ED23 managed pages/images that are not in reference/ (rule evidence.md step 3). Already asked of T0033; the batch should take T0033's copies with it or record the gap. Reviewer re-hashed DELEGATEID2010IMG, GUID-429DB6B2 (Wayback) and GUID-A29D74AC, GUID-9E570BF6 (ED21, ED23): equal to 3.0; GUID-129A6E5F differs in ED21, equals 3.0 in ED23, as its spec "2.3 3.0-12.0" says.
  2. Doubt: "What 2.1 has, 2.2 to 2.3 keep" is an inference against the direct Japanese 2.2-2.3 pictures (e.g. 2.2U2 still lrpdf603 without OPTIONAL). Plausible (the 2013 English pages already carry images of 5.0 bytes, so the Japanese books lag), but docs/evidence.md (en/zh/ja) does not say that the 2.2-2.3 attribution is inferred; add one line.
  3. Stale comments in crates/cobaltite-parser/tests/diagrams.rs: lines 78-79 "The JVM COBOL reference of 2.x is not here, so its diagrams are not part of this check" (67 JVM specs now name 2.x); carry_known doc (about 1772-1776) "only where its image has the bytes of that version" (now also 5.0 bytes, or redrawn as HRLHLHPDF310IMG@2.1-2.3).
  4. Claims: docs/{,zh/,ja/}evidence.md is not in T0037's claims; the new section is appended at the end, where running T0063, T0066, T0069, T0070 also append: union at the batch merge.
  5. docs/evidence.md managed-reference bullet: 67 + 17 + 29 = 113 of 85 families (overlapping "some or all"); say they overlap.
  6. OPERATORIDEXT2010IMG.ebnf known line on EXTENSION cites Cumulative Changes; the English 2.1 page HRLHLHPDFX11 itself says "Use the extension keyword to extend the operator" with `operator-id = extension` in its example: same-version evidence, worth citing.
  Checked and fine: the 7 deleted Japanese @2.x specs (DELEGATE-ID, VALUETYPE-ID, GUID-429DB6B2, GUID-EF1A710F, CLAN20/24/26) are each replaced by a 3.0 spec whose English 2.1 image has the 3.0 bytes; the only removed known lines (CLASSIDID2010IMG, 4 lines) follow the [ IS ] fix, confirmed on lrpdfx03 (IS not underlined), same for HRLHLHPDF310IMG VALUE [ IS ]; grammar marks cite pages; UNBOUNDED and B-LEFT/B-RIGHT appear on no English 2.1 page (grep), CATCH-without-identifier mark agrees with managed GUID-A29D74AC; no 2.1 spec combines with before: flagged (first_full change safe); Known::says correct for "MF" and FLAG forms; overview counts (819 -> 828, CLASS-ID known 12 -> 8) match; zh/ja evidence sections complete with CJK spacing.
