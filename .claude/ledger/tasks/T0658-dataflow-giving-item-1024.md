---
id: T0658
title: Data flow - the RETURNING item of a CALL with convention 1024 is also read by the called program
short: 数据流：1024 约定返回项
state: ready-to-merge
worktree: ../koopa-rs-t0652-graph-small
branch: t0652-graph-small
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.2
depends: [T0595]
actual_min: 8
progress: 100
started: 2026-12-29 00:12
finished: 2026-12-29 00:28
commits: [6fc4f17eb]
updated: 2026-12-29 00:28
---

## Brief

crates/cobaltite-semantics/src/uses.rs:679 has the item as Write only; with convention 1024 it is the first parameter by reference, so the callee can read it (graph export, lint of unused stores). Test in dataflow.rs; docs/ai if described.

## Log

- 2026-12-26 11:12 pm: created from the review of T0595.
- 2026-12-29 00:28 grammar-engineer: committed 6fc4f17eb, tests green (Result).
- 2026-12-29 00:31 rules-reviewer: PASS of 6fc4f17eb and 4c1ba3acf (T0652), read only, by reading the code; no confirmed bug. FORMAT may stay 20: the key of a unit has the hash of the executable (index_cache.rs:136), so a new build analyses every unit again and no old edge is kept. Same commit, tests in semantics uses.rs / calls.rs: GIVING; R OF G, T(I) (I stays read), R(1:2); GnuCOBOL with CALL-CONVENTION 1024 stays write; a LINKAGE item as the RETURNING item of a CALL inside the called program (its caller: "never used" goes away); CALL R after CALL ... RETURNING R (new text of calls.rs:1357). The task has no "## Cases" table: add it.

## Time
- 2026-12-29 00:12 → 00:28 grammar-engineer (8 min; one session of 16 min for T0652 and T0658)

## Result

- `Call::returning_is_first` (convention of the CALL, its prototype, DEFAULTCALLS or the header) and `Use::returned` / `Use::is_passed`: the item is `Any`, passed by reference. Graph: `update`, and writes before it reach the CALL; no "never used" for them; dataflow: both ways, unsure.
- Tests `returning_with_the_call_convention_1024_hhmxchmixl19` in semantics uses.rs (10 cases of the convention) and dataflow.rs, and cli graph.rs. Docs: docs/ai/graph-export/README.md (en, zh, ja).
- Tests, dev machine: semantics, graph, lint (all), parser sql_update, rules manual_pages, cli lint: 358 passed, 0 failed; cli graph: 71 passed, 0 failed, 2 ignored; `cargo check --workspace --tests`: 0 warnings. Not run: golden, NIST.

## Notes for others
- Micro Focus with the standard convention (0): docs/dialects/compatibility/execution.md says that a program with RETURNING in its header finds the value which the item of the CALL had (HRLHLHDPF602). The use is still `write` there, so it has the same defect; not changed, as the brief names 1024 only. Needs a task.
- PASSES has no edge from the item of RETURNING to that of the header, with either convention (read in the docs, not tested).
- FORMAT of the export stays 20: no new value or shape. 190f81ac9 raised it for a corrected result in the graph crate, 27fbc5d67 did not for one from the semantics; the PM can decide otherwise.
