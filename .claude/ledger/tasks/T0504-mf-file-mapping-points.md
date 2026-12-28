---
id: T0504
title: "MF file-name mapping: manual-silent refusals as registered points (policy plumbing in files.rs)"
short: 文件名映射
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0243, T0499
claims: crates/cobaltite-runtime files.rs mapping refusals, crates/cobaltite-rules/unspecified (new file or files.toml), inventory, docs unspecified-behaviour en/zh/ja, Java runtime equivalents
---

## Brief

The T0243 review (tasks/T0243-mf-3-2-file-name-mapping.md, Log 12:30) lists the mapping refusals that rest on manual silence and are plain Unlocated::Refused today: dd_ and DD_ both set differently; `$file1`/`file1` set when `$file1` opened; `$` with a path list, `$` before "" or a name with "/"; EXTERNAL whose `$name` is set; hyphenated EXTERNAL nothing maps; empty list entry for a one-element name; path list while COBDATA set; dd_-mapped name found only in a later COBDATA directory; COBDATA without leading ':'; setenv value differing from the environment. Add Policy plumbing to files.rs and register each as a point with a literal decide code, tested at its place at the default and at a non-default level (Rust and Java). Cobaltite limits (%NLS%, '&', pipes, DOS/Windows/OS2 mapping, unknown platform, level 10 differences) stay not-yet refusals. Also cover the mapping refusals of other MF levels found manual-silent (T0499 Result).

## Time

## Log

- 2026-12-25 pm: created from T0243 review item 3.

## Result

## Notes for others
- 2026-12-25 12:37 pm: from T0243 re-review: also the OC4.1 refusal of an unmapped hyphenated EXTERNAL name (Rust object_cobol_mapped / Java objectCobolMapped) is manual-silent; include it.
- 2026-12-25 pm note (T0499 re-review): execution.md en/zh/ja could add that the SE 4.0 SP1 Japanese fhname is byte-identical to SE 2.2 (likely stale), as part of the reason SX4.0SP1 is unknown.
