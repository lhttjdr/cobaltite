---
id: T0867
title: Data flow - the RETURNING item of a Micro Focus CALL with the standard convention is also read by the called program; PASSES edge for it
state: running
worktree: ../koopa-rs-t0652-graph-small
branch: t0652-graph-small
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
depends: [T0658]
claims: [cobaltite-semantics uses.rs, graph export of CALL, docs/ai/graph-export]
---

## Brief

Found by T0658. docs/dialects/compatibility/execution.md says that a called program with RETURNING in its header finds the old value of the caller's item (HRLHLHDPF602), but the use of the item in the caller is only `write` with convention 0. So an earlier store can be called unused and the graph lacks the read.

Case table first (skill task-work): conventions 0, 1024 and others; item within and larger than the system area; the called program known (its header with and without RETURNING, does it read before it writes) or unknown; prototype, DEFAULTCALLS; CALL literal and by name; GIVING and RETURNING; other dialects, which must not change; graph, lint, dataflow.

Decide with the table whether PASSES needs an edge from the RETURNING item of the CALL to that of the header: an indexer follows a value into the called program by PASSES, so without an edge this path is missing.

## Cases

## Time

## Log

## Result

## Notes for others
