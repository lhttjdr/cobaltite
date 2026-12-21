---
id: T0108
title: "manual_pages test: also check Hitachi page IDs (PCBL…, TCPI…) and other non-GUID/HR/BK citations"
owner: runtime-engineer
state: planned
priority: medium
size: S
estimate_h: 1
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: [T0066]
claims:
  - crates/cobaltite-rules/tests/manual_pages.rs
evidence: []
commits: []
updated: 2026-12-22 00:13
---

## Brief

From the T0066 review (tasks/T0066-opentp1.md, finding 6): `cargo test -p cobaltite-rules --test manual_pages` (cited_pages_are_tested) picks up only GUID-, HR… and BK… page IDs, so Hitachi OpenTP1 citations (PCBL0001–0216, TCPI…) and similar IDs (Rocket xxx1742952…, Oracle A96113-04 2-2) are never checked. Extend the matcher to the ID forms the docs now cite, then make the failures it finds pass by tests that name those pages or by an explicit, reasoned exclusion list (e.g. research-only rows "not executed yet"). EC2 needed. Report in the format of .claude/rules/handoffs.md.

## Time

## Log

- 2026-12-22 00:13 pm: created from the T0066 review

## Result

## Notes for others
