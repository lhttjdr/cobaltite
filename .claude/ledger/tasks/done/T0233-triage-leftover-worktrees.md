---
id: T0233
title: Triage the uncommitted changes in 6 leftover worktrees (keep as task/commit, or discard)
owner: rules-reviewer
priority: 2
size: S
estimate_h: 0.3
actual_min: 3
progress: 100
state: merged
worktree:
branch:
depends: []
claims: [read-only: ../koopa-rs-docs-readable, -pcw-run, -t0156-reaches-format, -t0164-level-control, -todo-feedback, -mf-diagrams-ed]
evidence: []
commits: []
updated: 2026-12-22 23:27
---

## Brief

User approved 2026-12-22: the 4 detached worktrees already in main were removed by the PM. For the 6 listed here, read the uncommitted changes (and mf-diagrams-ed's one unmerged commit c58c34c10), compare with current main, and classify each: (a) already in main in another form → discard; (b) useful and not in main → propose a task (one line: what, where); (c) measurement output worth keeping → say where it should live. Read-only; do not delete anything. The PM acts on the verdicts.

## Time

- 2026-12-22 23:24 → 23:27 rules-reviewer (3 min)

## Log

- 2026-12-22 pm: created (user: 好，按推荐办).
- 2026-12-22 23:27 rules-reviewer: read status/diff/untracked of the 6 worktrees, compared with main 5fe5694bb; all (a) discard; verdicts in Result. progress 100 (6/6 classified).

## Result

All six worktree HEADs are ancestors of main (5fe5694bb) except mf-diagrams-ed (c58c34c10). Verdict: all (a), discard; nothing to keep, no new task.

| Worktree | Verdict | Evidence |
| --- | --- | --- |
| docs-readable (12 docs, 19 Dec) | (a) superseded | Same restructuring already in main: docs/cics.md:191 "Programs and conditions", :207 "Time and tasks"; docs/native.md:27/69, ja/native.md:22/53; evidence sections (zh/evidence.md:77, :120); input.md:1148 "The ORACA". 424 later main commits touch these files: applying the diff would revert work. |
| pcw-run (interp/semantics + todo) | (a) superseded | main has micro_focus_constants_of_the_class_object and micro_focus_with_data_of_base_pcw (crates/cobaltite-interp/tests/objects.rs:3441, :3487); todo.md:34ff has the newer tally (class_library_refusals_pcw). Worktree test was "not green". |
| t0156-reaches-format (data.rs prototype + 3 scripts) | (a) obsolete | COBALTITE_T0156 switch was "not to be committed"; format 12 Definitions/DEFINES_INTO in crates/cobaltite-graph/src/data.rs:657-677 (T0166, 1906cf1ad); numbers in docs/performance.md:109-111. reaches_breakdown.py measures format-11 REACHES only; tools/ai-loop/measure.py covers timing. |
| t0164-level-control (tools/ai-loop/t0164) | (a) obsolete | change.patch is in main (apps/cobaltite-cli/src/analyze.rs:713 graph_with; crates/cobaltite-backend/src/lib.rs:263); measure.sh works only by reverting that patch; numbers in docs/performance.md:94-104. |
| todo-feedback (docs/todo.md) | (a) superseded | The A/B feedback list is gone from main's todo.md; findings are in the docs: PREFETCH input.md:1245, DBCS MOVE compatibility.md:1325 (HRLHLHEDBC0Y), EOF-1A compatibility.md:4466. |
| mf-diagrams-ed (c58c34c10 + 11 files) | (a) superseded | main has later specs: HRLHLHPDF701/713/714/715/743/749IMG@3.0-5.0 (not @3.0-4.0), 807/816/818IMG@3.0-4.0 with fuller text, 702/806/819IMG "versions: 2.1-12.0" with the 3.0/4.0 images (worktree: 3.0-11.0). |

## Notes for others
- 2026-12-22 23:42 pm: all six (a); removed with their branches per the user approval. Left: main, t0144 (open), t0228, t0229.
