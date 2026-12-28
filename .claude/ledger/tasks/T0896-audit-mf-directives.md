---
id: T0896
title: Audit of finished work - Micro Focus directives
short: 补查：MF 指令
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0896-audit-mf-directives
branch: t0896-audit-mf-directives
depends: []
claims: [design/cases/mf-directives.tsv]
size: M
estimate_h: 2
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: each directive with an effect on running programs and each of its values: where it takes effect, in which order, per program; those accepted without an effect that ought to have one.

## Cases

## Time

- 2026-12-29 04:32 → (open) runtime-engineer

## Log

## Result

## Note

CASE is the default on UNIX (HRCDRHCDIR1R, `MF-run.toml`), yet `CALL "s"` finds S with platform unix (calls-128).
