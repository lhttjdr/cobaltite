---
id: T0343
title: "Docs phase 2: run tools/docs-split in a quiet window, fix tests, add the table-of-contents test"
owner: docs-writer
priority: high
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0343-docs-split
branch: t0343-docs-split
depends: [T0127]
claims: [docs/**, README*.md, tests that read docs paths, message strings that cite docs]
evidence: T0127 Result; tools/docs-split/README.md (6-step procedure, test list)
updated: 2026-12-23
---

## Brief

Run the split from tools/docs-split/README.md on main when no open branch edits docs (quiet window chosen by the PM), then the listed EC2 tests plus the full workspace test and check; add the T0125 test (every doc in the table of contents, every doc opening with a Related line). Branches opened before the split must run `split.mjs --write` (map.lock.json) before merging.

## Time

## Log

- 2026-12-23 pm: created from T0127 step 1.

## Result

## Notes for others
- 2026-12-24 22:47 pm: dispatched (user approved). Write code first; the box is down and the PM starts it once the tasks wait on tests.
