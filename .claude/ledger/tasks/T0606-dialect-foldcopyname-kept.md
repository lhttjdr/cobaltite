---
id: T0606
title: "DIALECT list without FOLDCOPYNAME drops an earlier FOLDCOPYNAME (ACU, RM)"
owner: grammar-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0594 T0564
claims: crates/cobaltite-grammars/src/dialects.rs (fold_copy_name)
---

## Brief

From the T0594 review (tasks/T0594-mf-dialect-rm-versions.md, Log 00:45): crates/cobaltite-grammars/src/dialects.rs:637 always sets fold_copy_name from the dialect list. When the list names no FOLDCOPYNAME (DIALECT"ACU" already, RM now), an earlier FOLDCOPYNAME"UPPER" is dropped for COPY lookup, so a valid MF program can miss its copybook. The DIALECT pages name no FOLDCOPYNAME, so the earlier setting should stay. Fix, with a test per dialect citing the DIALECT list page (GUID of DIALECT"ACU") and the FOLDCOPYNAME page. Docs en/zh/ja if behaviour is documented.

## Time

## Log

- 2026-12-26 pm: created from the T0594 review.

## Result

## Notes for others
