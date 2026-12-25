---
id: T0404
title: "MF grammar: marks by product for 2.3U1/2.3U2 (OPERATOR-ID B-NOT/B-LEFT/B-RIGHT, 78 VALUE TRUE/FALSE, DBCS class tests, $REGION)"
owner: grammar-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 28
progress: 100
state: merged
worktree: ../koopa-rs-t0404-mf-23-grammar-marks
branch: t0404-mf-23-grammar-marks
depends: T0392 merged (same spec files)
claims: crates/cobaltite-grammars/kg (MF marks), crates/cobaltite-parser/tests/diagrams (the 5 known: lines, GUID-30277FCB, GUID-C858519F), docs strict-mode.md (en/zh/ja), docs/todo.md counts, docs/dialects/compatibility/README.md (2.3U1/U2 rows: diagrams checked), docs/dialects/compatibility-notes/diagrams.md (manual list), crates/cobaltite-parser/tests/diagrams/README.md
updated: 2026-12-25 01:55
commits: [b406f8deb, 87e75d120]
---

## Brief

T0392 found that 2.3U1/2.3U2 draw OPERATOR-ID B-NOT, B-LEFT and B-RIGHT, and 2.3U2 draws 78 VALUE TRUE/FALSE, but the grammar accepts them only from level 19 (5 sentences recorded as known: gaps at MF:18). The DBCS class tests (GUID-30277FCB) and $REGION (GUID-C858519F) are drawn by the updates with the 3.0 bytes too.
Decision (PM, from the user's MF:18 = 2.3U2): level 18 follows 2.3U2; MF:2.3 (and 2.2U2) keep the 2.3 behaviour. Add grammar marks by product so that 2.3U1/2.3U2/18 accept what their pages draw and MF:2.3 does not; remove the known: lines; extend the two specs; update strict-mode.md (en/zh/ja) and the todo.md counts of partial versions. Golden full and -p cobaltite-semantics -p cobaltite-interp on EC2 (grammar change).

## Time
- 2026-12-25 01:13 → 01:31 grammar-engineer (18 min)
- 2026-12-25 01:42 → 01:49 grammar-engineer (7 min)
- 2026-12-25 01:52 → 01:55 grammar-engineer (3 min)

## Log

- 2026-12-25 pm: created from T0392's open points.
- 2026-12-25 01:13 grammar-engineer: started; reading specs and grammar marks.
- 2026-12-25 01:20 grammar-engineer: evidence checked on local reference + amc: OPERATORIDEXT2010IMG and GUID-30277FCB have the 3.0 bytes in ED23U1/ED23U2/VC23U2 (HRLHLHDBCS0ZU903 of ED23U1 draws 30277FCB; that of ED23 says not supported); HRLHLHPDF310IMG only in ED23U2/VC23U2; $REGION page GUID-9D3EA245 only in ED23U2/VC23U2 (404 in ED23U1; HRLHLHCOMP0J of ED23U1 lists $IF/$ELSE/$END/$DISPLAY only), though Cumulative Changes 12.0 p. 75 dates $REGION to 2.3U1: followed the pages (brief), so $REGION from 2.3U2.
- 2026-12-25 01:24 grammar-engineer: marks by product: kg grammar `version` takes a trailing word (`MF<2.3U1`; smoke test), Term::new takes MF products, covers() compares by level then by product (micro_focus_before, uses cobaltite_rules::micro_focus_product_before); explain names the product title. Cobol.kg: B-NOT/B-LEFT/B-RIGHT and DBCS/KANJI MF<2.3U1, 78 TRUE/FALSE MF<2.3U2; Directives.kg region/endRegion MF<2.3U2. Specs: 5 known: lines removed, GUID-30277FCB 2.3U1-12.0, GUID-C858519F 2.3U2-12.0, # lines of GUID-2D5E9319/F772A985 name 2.3 Update 1. New test micro_focus_2_3_updates_by_product (dialects.rs), level tests adjusted (DBCS by_level 18; $REGION MF:2.3U1 warns; micro_focus.rs message).
- 2026-12-25 01:29 grammar-engineer: docs: strict-mode.md en/zh/ja (partial list, counts 575/577, 1877 checks, marks by product bullet), compatibility README 2.3U1/U2 rows (syntax diagrams), compatibility-notes/diagrams.md manual list, diagrams README (start at 2.1, MF:18 = 2.3U2), todo.md counts and OPERATOR-ID line.
- 2026-12-25 01:31 grammar-engineer: EC2: kg smoke 3/3, grammars ok, diagrams 10/10 (counts 2.3U1 575, 2.3U2 577 of 677), parser dialects 150/151 (micro_focus_managed_by_the_lists_of_changes expected DBCS at 19; fixed to 18, not rerun). Full run (parser all, manual_pages, overview, semantics+interp, golden full, check) cut at cobaltite-parser: box went to stopping. Not committed (untested). Progress 80% = code+docs done, tests + overview + commit left. Blocked on box.
- 2026-12-25 01:46 grammar-engineer: resumed (box up, extra paths signed off). PM decision: $REGION marked MF<2.3U1 (later manual: Cumulative Changes 12.0 p. 75; ED23U1 silent). Directives.kg, dialects.rs tests (MF:2.3U1 accepts, MF:2.3/2.2U2/17 report), GUID-C858519F before: line, strict-mode.md en/zh/ja bullets updated. Full remaining run started.
- 2026-12-25 01:49 grammar-engineer: EC2 green: kg+grammars ok, cobaltite-parser all ok (diagrams 10/10 after overview, dialects 151/151), manual_pages 3/3, semantics+interp 58 binaries ok, golden full 3/3, check --workspace --tests 0 warnings; overview changed mf.md (en/zh/ja, 8 lines each). Commit b406f8deb.

- 2026-12-25 01:58 reviewer: b406f8deb PASS with nits. Checked: covers() level then product (micro_focus_product_before only orders products of one level; a bare level is never before a product, so `MF<18`/`MF<19` keep their meaning; 2.2U2 < 2.3 < 2.3U1 < 2.3U2 at 18, MF:17 before and MF:19 after all); the no-version path behaves as the old code; kg `version` takes the word with noskip (smoke test with a following dialect); tests at accepting (2.3U1/2.3U2/18/19) and reporting (2.3/2.2U2/17/16) versions for all four items; product title in the message tested (B-NOT at MF:2.3, KANJI at MF:10); known: lines removed; specs, overview, docs en/zh/ja, compatibility rows, todo. Nits: (1) the 2026-12-25 search (GUID-9D3EA245 404 in ED23U1, HRLHLHCOMP0J of ED23U1) is only in the spec and strict-mode.md, not in docs/evidence/micro-focus.md (line 328 covers ED21-ED23 only); (2) message text not asserted for 78 TRUE/FALSE and $REGION (counts only); (3) GUID-C858519F says versions 2.3U2-12.0 while the grammar accepts from 2.3U1 (explained in its before:).

## Result

Commit b406f8deb in t0404-mf-23-grammar-marks. Marks by product (`MF<2.3U1`, `MF<2.3U2`) in kg + grammars; B-NOT/B-LEFT/B-RIGHT, DBCS/KANJI and $REGION from 2.3U1 ($REGION by Cumulative Changes 12.0 p. 75, PM decision), 78 TRUE/FALSE from 2.3U2; MF:18 = 2.3U2. Tests: see last log line. Docs: strict-mode, compatibility README rows, compatibility-notes/diagrams, diagrams README, todo (en/zh/ja where they exist), overview mf.md. Open: mf-ja-editions-differs.tsv header counts not recomputed (static record).

- 2026-12-25 01:55 grammar-engineer: review nits 1 and 2: evidence/micro-focus.md en/zh/ja search record of $REGION in ED23U1; message asserts for 78 VALUE TRUE (MF:2.3U1) and $REGION (MF:2.3). dialects 151/151, manual_pages 3/3, check parser 0 warnings. Commit 87e75d120.

## Notes for others
- 2026-12-25 01:05 pm: from T0392 review: compatibility README 2.3U1/U2 rows say LR pages checked through diagrams; compatibility-notes/diagrams.md:24 manual list beyond MF:2.3; diagrams README "by_level and before: start at 3.0" -> 2.1 (strict-mode.md:39); # lines of GUID-2D5E9319 and GUID-F772A985 name U1 too.
- 2026-12-25 01:31 grammar-engineer: touched paths beyond the literal claims, needed for marks by product (no running task claims them): crates/cobaltite-kg/src/grammar.rs + tests/smoke.rs (mark version `2.3U1`), crates/cobaltite-grammars/src/dialects.rs (Term, micro_focus_before, explain), crates/cobaltite-parser/tests/dialects.rs and micro_focus.rs. Decision to confirm: $REGION follows the pages (2.3U2), not Cumulative Changes 12.0 p. 75 (2.3U1).
- 2026-12-25 01:32 pm: the 01:31 stop was a PM error (box downed between your EC2 steps). Decisions: extra paths signed off (kg grammar.rs/smoke.rs, grammars dialects.rs, parser tests dialects.rs/micro_focus.rs; no overlap with running T0399). $REGION: mark MF<2.3U1, per evidence rule "later manual wins where both speak": Cumulative Changes 12.0 p.75 dates it to 2.3U1, while ED23U1 is silent (GUID-9D3EA245 404, COMP0J lists only some). Record both in the doc note. Waiting for box approval.
- 2026-12-25 01:50 pm: verified b406f8deb (trailer, clean tree, 27 files); review dispatched.
- 2026-12-25 01:53 pm: verified 87e75d120 (nits 1-2); ready-to-merge for batch 242.
- 2026-12-25 02:02 pm: merged in batch 242 (main 6fc7a3406, pushed): 3234 passed, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 84, mq 21.
