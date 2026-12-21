---
id: T0104
title: "reference/: store the Wayback ED 2.1 images and the managed ED21–ED23 pages used by T0037"
owner: manual-researcher
state: running
priority: high
size: S
estimate_h: 0.5
actual_min: 0
progress: 40
started: 2026-12-22 02:07
finished:
worktree: ../koopa-rs-t0104-wayback-store
branch: t0104-wayback-store
depends: [T0100, T0106]
claims: [reference/README.md, reference/SHA256SUMS]
  - reference/micro-focus/** (ED 2.1 images, managed ED21–ED23 pages)
  - reference/README.md
  - reference/SHA256SUMS
evidence:
  - docs/evidence.md (T0037 section on ED 2.1–2.3 English and managed pictures)
commits: []
updated: 2026-12-22 02:15
---

## Brief

Split from T0037 (first half reviewed separately; see tasks/T0037-mf-2x-partial.md Result and Notes for the counts). T0037 used Wayback captures of the ED 2.1 images and the managed reference pages ED21..ED23 without storing them; URL patterns are in docs/evidence.md (T0037 section). Download them into reference/micro-focus with README rows and SHA256SUMS lines (check df -h /c first; stop at 5 GB free). Facts, not text. Never commit red; grammar changes need golden full, semantics+interp, NIST, regenerated overview. Report in the format of .claude/rules/handoffs.md.

Added 2026-12-22 02:01: also register reference/ibm-mq/ (two Wayback pages q101740_, q101710_ saved by T0114; paths, URLs, SHA-256 under Notes for others of tasks/T0114-mq-export.md).

Added 2026-12-22 02:05: also register reference/ibm/mq-licences/ (9 licence files saved by T0130; list under Notes for others of tasks/T0130-mq-licence-open-points.md).

## Time
- 2026-12-22 02:07 → (open) manual-researcher

## Log

- 2026-12-21 23:48 pm: created (split of the rest of T0037)

- 2026-12-22 02:06 pm: dispatched (user: finish high priority quickly); worktree from T0106 tip bd721d119 (same files)

- 2026-12-22 02:07 manual-researcher: started; df /c 14 GB free; worktree made from bd721d119
- 2026-12-22 02:15 manual-researcher: 6 Wayback ED 2.1 images re-fetched (hashes equal the T0037 scratch copies); fetching the managed pages of the 85 JVM families (jvm81 list, 42 pages) from ED21..ED23; scope widened by PM: T0131 (VC 12.0 eclux, ED 12.0 rme), T0129 (5 PDFs, 4 APARs). Progress 40% = images done, pages fetching, registration next

## Result

## Notes for others
