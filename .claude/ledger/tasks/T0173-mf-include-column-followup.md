---
id: T0173
title: "MF ++INCLUDE column conflict: fetch VC 12.0 pages; TRUNCINC first-line rule; pin BASIS in fixed format"
owner: manual-researcher
priority: medium
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0167]
claims: [docs/{,zh/,ja/}evidence.md#micro-focus-include-column]
evidence: [HRLHLHCOMP0I (column 8), HRCDRHCDIR93 (area A or B), VC 12.0 PANVALET page J4cMXaAKOg3eOwXUuYa1dg]
commits: []
updated: 2026-12-22
---

## Brief

From the T0167 re-review (tasks/done/T0167-…md Log 05:58, after merge): (1) download the VC 12.0 PANVALET page J4cMXaAKOg3eOwXUuYa1dg and any 12.0 ++INCLUDE page, search the web/Wayback, record in evidence.md#micro-focus-include-column; if a later page settles area A/B vs column 8, hand an edit to grammar-engineer. (2) TRUNCINC may only be set on the first line (HRCDRHCDIRCC?) — not enforced; check the page, then a small rules/test change. (3) Optional: pin `BASIS "CB1.cpy"` and `000100 INSERT` in fixed format in crates/cobaltite-parser/tests/dialects.rs. Start after T0167 is merged.

## Time

## Log

## Result

## Notes for others
