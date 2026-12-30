---
id: T0504
title: "MF file-name mapping: manual-silent refusals as registered points (policy plumbing in files.rs)"
short: 文件名映射
owner: runtime-engineer
priority: high
size: M
estimate_h: 7
actual_min: 0
progress: 0
state: planned
worktree: /home/demo/Workspaces/koopa-rs-t0504-file-names
branch: t0504-file-names (from b294-fix-rest)
depends: T0243, T0499
claims: crates/cobaltite-runtime files.rs mapping refusals, crates/cobaltite-rules/unspecified (new file or files.toml), inventory, docs unspecified-behaviour en/zh/ja, Java runtime equivalents
---

## Brief

The T0243 review (tasks/T0243-mf-3-2-file-name-mapping.md, Log 12:30) lists the mapping refusals that rest on manual silence and are plain Unlocated::Refused today: dd_ and DD_ both set differently; `$file1`/`file1` set when `$file1` opened; `$` with a path list, `$` before "" or a name with "/"; EXTERNAL whose `$name` is set; hyphenated EXTERNAL nothing maps; empty list entry for a one-element name; path list while COBDATA set; dd_-mapped name found only in a later COBDATA directory; COBDATA without leading ':'; setenv value differing from the environment. Add Policy plumbing to files.rs and register each as a point with a literal decide code, tested at its place at the default and at a non-default level (Rust and Java). Cobaltite limits (%NLS%, '&', pipes, DOS/Windows/OS2 mapping, unknown platform, level 10 differences) stay not-yet refusals. Also cover the mapping refusals of other MF levels found manual-silent (T0499 Result).

## Time

- 2026-12-29 12:06 - start, runtime-engineer

## Log
- 2026-12-30 13:14 manual-researcher: study of the points in studies/points-2026-12-30.md (results, pages, decisions D1 to D5). No code.
- 2026-12-29 paused by the coordinator (written work goes to main first). Uncommitted in the worktree and never compiled: the mapping in crates/cobaltite-runtime/src/files.rs (`Points`, codes UFI061 to 075, lists and `$` of 4.1, COBDATA). Still missing: unspecified/files.toml, `unnoted`, configuration.rs, the unit tests of files.rs, Java, case file, docs, design rows.

- 2026-12-25 pm: created from T0243 review item 3.

## Result

## Notes for others
- 2026-12-25 12:37 pm: from T0243 re-review: also the OC4.1 refusal of an unmapped hyphenated EXTERNAL name (Rust object_cobol_mapped / Java objectCobolMapped) is manual-silent; include it.
- 2026-12-25 pm note (T0499 re-review): execution.md en/zh/ja could add that the SE 4.0 SP1 Japanese fhname is byte-identical to SE 2.2 (likely stale), as part of the reason SX4.0SP1 is unknown.
- 2026-12-29 researcher: rows and pages are in commit 0ec32acad (branch t0997-mf-research, worktree koopa-rs-t0997-mf-research): design/mf-file-names.md, design/cases/mf-file-names.tsv (MFN-001 to 049), docs/evidence/micro-focus.md#mf-file-name-points. No code, no cargo run; `design_cases` of cobaltite-rules is to run in the pool.
  - Settled, but refused today as "tells nothing": `$` in names and lists of paths of Object COBOL 4.1 (2.3.5 and 2.3.1 of its fhname). In code: `object_cobol_mapped`, `mapping_value` (files.rs), `objectCobolMapped` (CobolFile.java).
  - Points left: 16 rows, 15 points (MFN-030 and 031 are one). `SystemNames` already carries the policy (UFI015).
  - Affected programs: `/dir/f` is no longer mapped by `dd_f` (MFN-018); a `dd_` name without a folder beside COBDATA is refused where the readings differ (MFN-031).
  - With the code: docs/dialects/compatibility/execution.md (en, zh, ja) says that the page of Object COBOL 4.1 tells nothing of `$`; that is wrong.
- 2026-12-30 pm: the uncommitted codes UFI061 to 075 clash with main: new codes first (studies/points-2026-12-30.md, 4).
