---
id: T0801
title: Object COBOL 4.1 - byte census of the 268 diagram pictures against the specs
state: merged
priority: medium
owner: manual-researcher
size: S
estimate_h: 0.5
progress: 100
actual_min: 5
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0798-joined
depends: [T0491]
claims: [tools/mf-manuals, docs/evidence]
commits: [ce37e600a]
---

## Brief

As T0491 did for Server Express 4.0 SP1.

## Time

- 2026-12-27 08:21 → 08:25 manual-researcher (4 min)
- 2026-12-27 09:55 → 09:56 runtime-engineer (1 min)

## Log

- 2026-12-27 04:33 pm: created from the report of T0491.
- 2026-12-27 08:25 manual-researcher: census by bytes and ink, 48 pictures read by eye; table and evidence paragraphs (en, zh, ja) written. No code, not committed.
- 2026-12-27 10:28 runtime-engineer: committed.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

`patches/T0801.patch` (applies after T0491.patch): `tools/mf-manuals/oc41-picture-reading.tsv`, `docs/evidence/micro-focus.md` x3.

268 pictures: 164 same, 18 older (draw less), 2 differ as in Server Express 4.0 SP1, 84 no spec. Level 10. No level mark of the grammar is contradicted; classes need the directive MF-OO there and are taken from level 11 on here. No code to change. Most pictures of the chapters and 92 of the syntax summary are not in reference/, so the book is compared in part.

## Notes for others
- 2026-12-27 08:01 pm: paused at 04:41 by the usage limit; begun work is in the worktree.
