---
id: T0241
title: "Solaris/SPARC settings for MF 3.2J programs: big-endian native binary (COMP-5, POINTER), platform unix; documented and tested"
owner: runtime-engineer
priority: high (MF 3.2J downstream, user 2026-12-23)
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0241-solaris-settings
branch: t0241-solaris-settings
depends: []
claims: [docs for project settings (byte order/platform), cobaltite-interp tests for byte order]
evidence: [tasks/T0238-mf-3-2j-research.md Result (gap 4); docs/dialect-versions.md#cobol-32-and-32j and docs/evidence.md#mf-cobol-32j on branch t0238-mf-3-2j-research]
commits: []
updated: 2026-12-23
---

## Brief

COMP-5 and POINTER are native (HP reprint user-guide-23.htm), so programs from Solaris/SPARC store them big-endian. Check that Cobaltite's existing settings (byte order, platform) cover this, add tests that pin COMP-5/POINTER layout and file data under big-endian, and document a recipe for 3.2J on Solaris (en/zh/ja). Code only if a setting is missing.

## Time

## Log

- 2026-12-23 pm: created from T0238 gaps; dispatched (box down: write uncommitted, pre-review, test in the next round).

## Result

## Notes for others
