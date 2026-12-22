---
id: T0208
title: MF SOURCETABSTOP everywhere - column split with n, project/GUI/LSP tab settings not silently ignored
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0208-mf-sourcetabstop
branch: t0208-mf-sourcetabstop
depends: [T0197]
claims: [crates/cobaltite-parser/src/tokens.rs (~122), crates/cobaltite-project config tab settings, backend session tab settings]
evidence: tasks/T0197-mf-tab-length-detect.md (Notes for others); HRCDRHCDIRCE
commits: []
updated: 2026-12-22
---
## Brief
Defect: with SOURCETABSTOP"n" and no --tab-length, check/run split lines counting tab length 8 (tokens.rs:122) while tabs expand by n — columns wrong. Also with MF, tab-length/tab-stops in cobaltite.toml and the GUI/LSP backend tab settings are silently ignored: refuse like the CLI (micro_focus_tabs_problem) or derive from SOURCETABSTOP. Tests citing HRCDRHCDIRCE; docs en/zh/ja.
## Time
## Log
## Result
## Notes for others

- PM: --project + --dialect MF message falls back to Stops(8) (main.rs:856, review doubt 1) -> handle with project tab settings.

- 2026-12-22 15:40 pm: dispatched (code only, box down; tests in the next approved round).
