---
id: T1027
title: Micro Focus classes: check refuses PROPERTY-VALUE in a GETTER, Java refuses a WITH DATA class which run accepts
short: MF 类：check 与 Java 误拒
state: running
priority: high
size: S
estimate_h: 3
owner: java-engineer
worktree: ../koopa-rs-t1027-mf-classes
branch:
depends: [T1019]
claims: [crates/cobaltite-semantics, crates/cobaltite-java]
progress: 80
batch: 294
---

## Brief

Found by T1019: check says PROPERTY-VALUE is not defined in a valid GETTER; java says N is not defined for a class INHERITS ... WITH DATA which run accepts. Valid code refused; rows first, then run, compiled, Java, check, lint alike.

## Log

- Rows: MFC-001 to 012 in design/cases/mf-classes.tsv, page design/mf-classes.md (no page had classes).
- The defect of java was in the command only: `java.rs` never called `inherit_data`, while the tests of cobaltite-java did. `run`, `compile` and `java` share `has_data_of_classes` now; `check --for java` alone reads the files in order too.
- `PROPERTY-VALUE` is a built-in name below `accessor` only (column MGD of HRLHLHARES01U005).
- On the state of koopa-rs-join-graph-294 (01 to 10 of join-graph), as T1019 changes the same files.
- Found: `check` says that a parameter described in the header of a method or indexer (`USING BY VALUE i AS BINARY-LONG`) is not defined, also in methods; MFC-012, `defect`.

## Time

- 2026-12-29 09:26 → (open) java-engineer (in the waiting times of T1030)

## Result

## Notes for others
