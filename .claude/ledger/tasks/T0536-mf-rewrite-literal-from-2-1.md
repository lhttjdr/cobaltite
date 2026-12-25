---
id: T0536
title: "MF grammar: REWRITE collection FROM a literal from 2.1 (T0531 ruling)"
owner: grammar-engineer
priority: high
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0536-mf-grammar-followups
branch: t0536-mf-grammar-followups
depends: T0485
claims: crates/cobaltite-grammars/kg/Cobol.kg rewriteStatement, dialects.rs, docs strict-mode/evidence, reference/
---

## Brief

PM ruling on T0531 (tasks/done/T0531-mf-rewrite-literal-example-conflict.md, Result): accept REWRITE of a collection FROM a literal from 2.1 on (instead of product 2.3, as T0485 left it). Evidence: example on GUID-54161CCB in every version from 2.1; COBCH1644 GUID-CE0C473B (ED22/ED22U1/ED22U2, "you can use the KEY phrase with the REWRITE statement", example with a literal); same basis as KEY literal, accepted from level 16 on examples alone. Store GUID-CE0C473B and its parent GUID-2AE60433 in reference/ (README row, SHA256SUMS; hashes in the T0531 Result). Paste T0531's search record into docs/evidence/README.md en/zh/ja. Tests: micro_focus_rewrite_collection_from_a_literal_guid_7fc564f6 accepted at 2.1, 2.2, 2.2U1, 2.2U2 naming GUID-CE0C473B and GUID-54161CCB; adjust before_2_3 in micro_focus_statements_by_level_and_drawing; keep the FLAG terms. Golden full, diagrams, -p cobaltite-semantics -p cobaltite-interp. Start after T0485 is merged.

## Time

## Log

- 2026-12-25 pm: created from T0531.

## Result

## Notes for others
- 2026-12-25 16:53 pm: dispatched after batch 265 (main 6c6a8c9d7).
