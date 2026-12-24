---
id: T0416
title: "MF: IDXFORMAT"3" refused without indexed files; extfh.cfg / $EXTFH not read and nothing says so"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0416-idxformat-extfh
branch: t0416-idxformat-extfh
depends: T0401 (options.rs)
claims: crates/cobaltite-rules/src/options.rs (IDXFORMAT), file handler config reading, tests, docs (en/zh/ja), reference/ pages
---

## Brief

(1) IDXFORMAT"3" is refused even in a program with no indexed file, while "0" is accepted; Cobaltite writes neither format. Refuse only where an indexed file is opened (with the page), accept otherwise; test both. (2) $EXTFH / extfh.cfg is never read and nothing says so (a file with an MF header opens with status 39). Download the 2.3 file-handler configuration pages into reference/ (README row + SHA256SUMS), then either read the options that matter (IDXFORMAT, …) or refuse/warn explicitly when a configuration is given that Cobaltite does not apply. Decide with pages; record the search.

## Time

## Log

- 2026-12-25 pm: created from T0409 audit (tasks/done/T0409-mf-23u2-directive-set-audit.md, Result and Notes for others).

## Result

## Notes for others
- 2026-12-25 03:13 pm: dispatched from T0401 tip b68e4de7b. T0403 follows from this tip (options.rs).
