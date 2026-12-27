---
id: T0599
title: "RM syntax and semantics under DIALECT"RM" (R6)"
owner: grammar-engineer
priority: high
size: L
estimate_h: 3.5
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0599-rm-syntax
branch: t0599-rm-syntax
depends: T0594
claims: [crates/cobaltite-grammars/kg, MF rules for DIALECT RM, ir/interp RM semantics, its tests and docs]
---

## Brief

The ~45 behaviours of GUID-DE0AF376 / sjz1742952238557; ACCEPT/DISPLAY as a separate lower task. Split before dispatch. Evidence and the proposed split are in tasks/T0592-mf-dialect-rm-bs2000.md (Result) and docs/evidence/micro-focus.md#mf-dialect-rm-bs2000. Tests name the page IDs; docs in en/zh/ja; compatibility table.

## Time

## Log

- 2026-12-26 17:15 pm: order by the user: after T0688 to T0691 and T0692; T0598 also waits for T0687 (file formats).

- 2026-12-26 pm: created from T0592's split.

- 2026-12-28 02:50 pm: batch 290, code first; dispatched, the box is off.

## Result

## Notes for others
- 2026-12-26 00:46 pm: note (T0594 review): the RM tests pin exact refusal messages; when you clear a refused directive of the list, do not just update the expected text: implement or refuse the IBMCOMP subset / CALL flag effects first.
- 2026-12-26 00:46 pm: note (T0594 review): COPYEXT",cbl,CBL" from the RM list now drives copybook lookup (COPY X with only X.cpy is not found); add a grammar test when RM is cleared.
