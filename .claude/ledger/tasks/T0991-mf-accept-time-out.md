---
id: T0991
title: Micro Focus - ACCEPT with TIME-OUT AFTER
short: MF：ACCEPT 的 TIME-OUT
state: review
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0991-accept-time-out
branch: t0991-accept-time-out
depends: []
claims: [crates/cobaltite-ir screens, runtime screens, docs/using/screens.md]
progress: 25
batch: 294
---

## Brief

TIME-OUT AFTER of ACCEPT; docs/using/screens.md says not yet. Evidence and expected result: ~/.cobaltite/patches/examples/micro-focus.tsv (column 7) and tasks/T0965. Try it on the newest build first. Pages cited by a test are mirrored to reference/ first.

## Log

- 2026-12-29 07:50 Table of 74 rows (ATO-001 to 074) and page written, uncommitted: design/accept-time-out.md, design/cases/accept-time-out.tsv. No code. By the old binary the phrase is refused in run and compile; `X"AF"` with "6" too.
- Found beside it: the terminal answers "late" for a limit of 0 without a look at waiting keys (cobaltite-console, key_within); `check --strict` warns about the page's own example ("does not have this screen phrase without WITH").
- Two new points proposed: CRT STATUS at a time-out (stops at the time-out only), two phrases with a time. Both without a value, as all points of the screen.
- The page links the anchor of 141b09210, which must be merged first.

## Time

- 2026-12-29 07:42 → 2026-12-29 07:50 runtime-engineer

## Result

## Notes for others

- 2026-12-29 07:35 manual-researcher: evidence is in commit 141b09210 in t0997-mf-research (worktree koopa-rs-t0997-mf-research), docs/evidence/micro-focus.md#mf-accept-time-out.
  Cases to pin (HRLHLHPDF801 unless said otherwise):
  - +10: ends 10 seconds after the start although characters came at 5; the item has these characters; ON EXCEPTION is executed.
  - 0 with keys waiting: no time-out; 0 without: a time-out at once.
  - a negative value: no time-out.
  - Enter before the time: NOT ON EXCEPTION. ON ESCAPE as ON EXCEPTION. No phrase: the program goes on.
  - FULL and REQUIRED do not hold the ACCEPT.
  - X"AF" function 1 with "6" and 14 (tenths) or 15 (reset at each character): executed, or refused with these pages (uiadis of Server Express 4.0 SP2).
  Not told, for a registered point: CRT STATUS after a time-out; only that key 1 is not "0" (HRLHLHPDF205).

### PM, 2026-12-29

Research accepted (141b09210). CRT STATUS after a time-out is a registered point.
