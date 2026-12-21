---
id: T0104
title: "reference/: store the Wayback ED 2.1 images and the managed ED21–ED23 pages used by T0037"
owner: manual-researcher
state: planned
priority: high
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: [T0100, T0106]
claims:
  - reference/micro-focus/** (ED 2.1 images, managed ED21–ED23 pages)
  - reference/README.md
  - reference/SHA256SUMS
evidence:
  - docs/evidence.md (T0037 section on ED 2.1–2.3 English and managed pictures)
commits: []
updated: 2026-12-21 23:48
---

## Brief

Split from T0037 (first half reviewed separately; see tasks/T0037-mf-2x-partial.md Result and Notes for the counts). T0037 used Wayback captures of the ED 2.1 images and the managed reference pages ED21..ED23 without storing them; URL patterns are in docs/evidence.md (T0037 section). Download them into reference/micro-focus with README rows and SHA256SUMS lines (check df -h /c first; stop at 5 GB free). Facts, not text. Never commit red; grammar changes need golden full, semantics+interp, NIST, regenerated overview. Report in the format of .claude/rules/handoffs.md.

## Time

## Log

- 2026-12-21 23:48 pm: created (split of the rest of T0037)

## Result

## Notes for others
