---
id: T0596
title: "RM binary storage, BINARY(n), SYNC (R3)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0596-mf-rm-binary
branch: t0596-mf-rm-binary
depends: T0594
claims: cobaltite-rules options.rs (RM storage), cobaltite-semantics storage/types, cobaltite-ir/src/screens.rs, interp micro_focus_* tests, docs options/option-effects/evidence micro-focus
---

## Brief

Binary items 2/4/8 bytes without raising explicit BINARY(n) (sjz1742952238557, RM User Guide 12 p.315); SYNC per RM/COBOL Language Reference 12 p.139. Evidence and the proposed split are in tasks/T0592-mf-dialect-rm-bs2000.md (Result) and docs/evidence/micro-focus.md#mf-dialect-rm-bs2000. Tests name the page IDs; docs in en/zh/ja; compatibility table.

## Time

## Log

- 2026-12-26 pm: created from T0592's split.

## Result

## Notes for others
- 2026-12-26 00:46 pm: note (T0594 review): the RM tests pin exact refusal messages; when you clear a refused directive of the list, do not just update the expected text: implement or refuse the IBMCOMP subset / CALL flag effects first.
- 2026-12-26 02:18 pm: from the T0603 review: DISPLAY U(1:3) AT 0101 of a COMP"UNPACKED" item (reference modification) skips the refusal of cobaltite-ir/src/screens.rs (shown_pieces) and shows raw bytes or USC039; fix with a test here (HRLHLHPDF80D, format 3).
- 2026-12-26 02:41 pm: dispatched from main after batch 277 (t0596-mf-rm-binary); estimate now 1.5 h.
