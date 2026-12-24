---
id: T0476
title: "MF: INVOKED AS in a call prototype as a registered unspecified point (default refuse, unguaranteed warns)"
owner: grammar-engineer
priority: medium
size: M
estimate_h: 2
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0476-invoked-as-point
branch: t0476-invoked-as-point
depends: T0450
claims: crates/cobaltite-rules/unspecified/*.toml, crates/cobaltite-parser (INVOKED handling), crates/cobaltite-parser/tests/issues.rs, docs/{,zh/,ja/}unspecified-behaviour.md, docs/unspecified-inventory.tsv, docs/todo.md (INVOKED AS item), Unspecified.java
---

## Brief

Evidence: tasks/T0450-mf-invoked-as.md Result and docs/evidence/README.md "INVOKED AS in a call prototype (T0450)" (on this branch). No MF manual defines INVOKED AS in a call prototype: INVOKED is only in method interface definitions nested in an external class (HRLHLHOOXT08); format 2 PROCEDURE DIVISION header has none (HRLHLHDPF602, HRLHLHPDF604IMG); 3.2 marks INVOKED as Early Release; EARLY-RELEASE is already refused.
Do:
- Register a new unspecified point (next free code in the right group; registry at crates/cobaltite-rules/unspecified/). Default refuse; unguaranteed accepts with a warning naming HRLHLHOOXT08; measured refuses (no source: GnuCOBOL has no INVOKED).
- Test INVOKED in a PROGRAM-ID ... IS EXTERNAL prototype at its place: default refusal and a non-default level (code, name, prefix spelling), message naming HRLHLHOOXT08 and HRLHLHPDF604IMG, nothing run before the refusal.
- Report a method-interface verb-signature with no <SELF>/<OBJECT>/<THIS>, or with two (HRLHLHOOXT08), with a test.
- Update defined_statements in crates/cobaltite-parser/tests/issues.rs as needed.
- Recount the registry in unspecified-behaviour.md en/zh/ja and the inventory; regenerate Unspecified.java on EC2 (COBALTITE_WRITE_UNSPECIFIED=1).
- Remove the INVOKED AS item from docs/todo.md.
- Java: refuses before running or behaves like run (cross-check).
Box: write code now. The box auto-stops about 09:18. Use EC2 only while box.sh status says running, never start it; otherwise report "code done, waiting for box". Grammar change: also COBALTITE_GOLDEN=full golden when the box is next up.
Done: committed on the branch (not detached), 0 new warnings, tests citing page IDs, docs en/zh/ja, report in handoffs format.

## Time

## Log

- 2026-12-25 08:30 pm: created from T0450; dispatched.

## Result

## Notes for others
