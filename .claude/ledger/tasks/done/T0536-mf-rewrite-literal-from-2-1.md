---
id: T0536
title: "MF grammar: REWRITE collection FROM a literal from 2.1 (T0531 ruling)"
owner: grammar-engineer
priority: high
size: S
estimate_h: 1
actual_min: 16
progress: 100
state: merged
worktree: ../koopa-rs-t0536-mf-grammar-followups
branch: t0536-mf-grammar-followups
depends: T0485
claims: crates/cobaltite-grammars/kg/Cobol.kg rewriteStatement, dialects.rs, docs strict-mode/evidence, reference/
commits: [afe469a4f]
updated: 2026-12-25 17:16
---

## Brief

PM ruling on T0531 (tasks/done/T0531-mf-rewrite-literal-example-conflict.md, Result): accept REWRITE of a collection FROM a literal from 2.1 on (instead of product 2.3, as T0485 left it). Evidence: example on GUID-54161CCB in every version from 2.1; COBCH1644 GUID-CE0C473B (ED22/ED22U1/ED22U2, "you can use the KEY phrase with the REWRITE statement", example with a literal); same basis as KEY literal, accepted from level 16 on examples alone. Store GUID-CE0C473B and its parent GUID-2AE60433 in reference/ (README row, SHA256SUMS; hashes in the T0531 Result). Paste T0531's search record into docs/evidence/README.md en/zh/ja. Tests: micro_focus_rewrite_collection_from_a_literal_guid_7fc564f6 accepted at 2.1, 2.2, 2.2U1, 2.2U2 naming GUID-CE0C473B and GUID-54161CCB; adjust before_2_3 in micro_focus_statements_by_level_and_drawing; keep the FLAG terms. Golden full, diagrams, -p cobaltite-semantics -p cobaltite-interp. Start after T0485 is merged.

## Time
- 2026-12-25 16:54 → 17:10 grammar-engineer (16 min)

## Log

- 2026-12-25 pm: created from T0531.
- 2026-12-25 16:55 grammar-engineer: started; read T0531 Result.
- 2026-12-25 17:00 stored GUID-CE0C473B and GUID-2AE60433 of ED22/ED22U1/ED22U2/ED23 in main reference/ (hashes = T0531; ED21 404); README row, 8 SHA256SUMS lines.
- 2026-12-25 17:02 Cobol.kg rewriteStatement: collection FROM literal `%except(MF<2.3 …)` → `%except(MF<16 …)` (as KEY); test accepts at 16, 2.1, 2.2, 17, 2.2U1, 2.2U2, 18…MF, refused at 15; FLAG cases also at 2.2 and 2.2U2. before_2_3 in micro_focus_statements_by_level_and_drawing only serves STRING, left as is.
- 2026-12-25 17:05 EC2 dialects 163/163; diagrams failed 15 checks (5 sentences of GUID-7FC564F6 with a FROM literal no longer flagged at 16/17) → 5 `known: … | MF:16,MF:17 flagged (sourced)` lines naming GUID-54161CCB and GUID-CE0C473B. Rerun: diagrams 10/10, dialects 163/163, rules manual_pages 3/3; overview regenerated (only the known count of the GUID-7FC564F6 row in mf.md en/zh/ja). Docs: compatibility README, compatibility-notes diagrams.md + strict-mode.md, evidence README section (en/zh/ja). progress 70 (code+docs done, golden/semantics/interp/NIST running).
- 2026-12-25 17:10 EC2 (all on afe469a4f's tree): cargo check --workspace --tests 0 warnings; -p cobaltite-semantics -p cobaltite-interp 64 binaries ok, 0 FAILED; NIST samples 5/5; COBALTITE_GOLDEN=full golden 3/3 (no golden expectation changed). Committed afe469a4f. progress 100.
- 2026-12-25 17:21 reviewer: T0536 part PASS (afe469a4f): levels 16 (2.1, 2.2), 17 (2.2U1), 18 (2.2U2, 2.3, 2.3U1) and on accepted, 15 refused, FLAG OSVS/DOSVS/VSC2 still report at 2.2/2.2U2/2.3/20/MF; reference files present in main reference/ with hashes = SHA256SUMS, COBCH1644 text checked; diagram known lines sourced; docs en/zh/ja. Nit: MF:2.3U2 not in the level list (rule is level-based, MF:18 covers it). Branch returned for T0505 (see T0505 Log).

## Result
REWRITE of a collection FROM a literal (… KEY) is accepted from level 16 (2.1) on, like its KEY literal (PM ruling on T0531): Cobol.kg `%except(MF<16 …)`. Test micro_focus_rewrite_collection_from_a_literal_guid_7fc564f6 (accepted at 16, 2.1, 2.2, 17, 2.2U1, 2.2U2, 18, 2.3, 2.3U1, 19, 20, MF; refused at 15; FLAG"OSVS"/"DOSVS"/"VSC2" still report it at 2.2, 2.2U2, 2.3, 20, MF), naming GUID-54161CCB and GUID-CE0C473B. Diagram spec GUID-7FC564F6: 5 known lines `MF:16,MF:17 flagged (sourced)`. reference/: GUID-CE0C473B and GUID-2AE60433 of ED22, ED22U1, ED22U2, ED23 (README row, SHA256SUMS). Docs en/zh/ja: compatibility README, compatibility-notes diagrams.md and strict-mode.md, evidence README section "Micro Focus 2.1 to 2.2 Update 2: REWRITE of a collection FROM a literal" (T0531 record); overview regenerated (mf.md row). before_2_3 left: it only serves STRING now.

## Notes for others
- 2026-12-25 16:53 pm: dispatched after batch 265 (main 6c6a8c9d7).
- 2026-12-25 17:18 pm: afe469a4f/d78273309 verified; review dispatched.
- 2026-12-25 17:22 pm: review PASS; waits for T0505 (same branch).
- 2026-12-25 17:35 pm: PASS; ready-to-merge (t0536-mf-grammar-followups b66ed7f79).
- 2026-12-25 18:38 pm: merged in batch 267 (main 1b7641b8d).
