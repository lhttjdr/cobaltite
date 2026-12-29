---
id: T1027
title: Micro Focus classes: check refuses PROPERTY-VALUE in a GETTER, Java refuses a WITH DATA class which run accepts
short: MF 类：check 与 Java 误拒
state: merged
priority: high
size: S
estimate_h: 3
owner: java-engineer
worktree: ../koopa-rs-t1027-mf-classes
branch: t1027-mf-classes
depends: [T1019]
claims: [crates/cobaltite-semantics, crates/cobaltite-java]
progress: 100
actual_min: 42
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
- 2026-12-29 12:48 PM: closed, in main with 30f00e16d. Left: MFC-012: T1077.

## Time

- 2026-12-29 09:26 → 10:01 java-engineer (in the waiting times of T1030; about 25 minutes of work)
- 2026-12-29 10:29 → 10:46 java-engineer (on batch294)

## Result

Commit 30f00e16d in t1027-mf-classes, on batch294 (0657ed1d4), no conflict. Run on i-072d09db42d0c121b: cargo check of the workspace without warnings; with_data, check_for, lint, analyze_sources, unit_test, compile, cobaltite-semantics, objects of cobaltite-java, manual_pages, docs_contents, design_cases: 0 failed; three_ways on the programs with classes (210): no difference without a line. `folders_of_ended_runs_are_removed` failed once in that run and passed 6 of 6 after it; it tests a file lock beside other tests that start processes, and no file of T1027 is in it. Precheck against 0657ed1d4: all six steps ok.

Before, on the join-graph patches:

Patch `/home/demo/.cobaltite/patches/batch294/t1027-on-join-graph.patch`, on the state of koopa-rs-join-graph-294 (apply check done). Not committed: it lies on uncommitted patches. Precheck not run yet.

Tests on i-07b21e4471a5edd82, cargo check of the workspace without warnings:
- with_data 19/19, check_for 20/20, lint 11/11, analyze_sources 13/13, unit_test 17/17, compile 41/41, graph and graph_cases and flow_trace ok, cobaltite-semantics, cobaltite-graph, cobaltite-lint and objects of cobaltite-java ok, manual_pages, docs_contents and design_cases ok.
- three_ways (full): 7 differences, all in programs of the join-graph tree without a class: calls.rs `value_of_the_system_area_*` (4), dataflow.rs `way_of_an_argument_*` (1, and 4 programs refused with "setting some of the digits of L"), flow/programs/other/address-passed.cbl. Not compared with the tree without T1027. Log ~/.cobaltite/scratch-moved/T1027/test3.log.

## Notes for others
