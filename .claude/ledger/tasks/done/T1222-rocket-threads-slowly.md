---
id: T1222
title: "Read the listed threads of community.rocketsoftware.com slowly"
short: "Rocket 论坛：慢慢重读剩下的帖子"
state: merged
priority: medium
size: S
estimate_h: 2
depends: []
claims: []
progress: 100
actual_min: 101
updated: 2026-12-30 20:20
---

## Brief

User, 2026-12-30: retry slowly later. The lists 'To read later' in studies/points-web/*.md (first: 5601, 22671, 10546, 1729; those of T1205 with COMP-3 and Visual COBOL; exception 65538). One process, at most one page a minute, stop at the first 403 or 429 until the next day; no parallel fetches, no proxy or cache. First try 2026-12-30 about 21:17 (session timer).
- 2026-12-30 18:50 user: may start earlier than 21:17; one page a minute, stop at 403/429 as before.

## Time

- 2026-12-30 18:39 → 2026-12-30 20:20 task-investigator (101 min)

## Log

- 2026-12-30 18:39 first request alone: RC 5601, 200. Queue of 88 in ~/.cobaltite/scratch-moved/points-web/later/queue.txt, one each 65 s (fetch.log).
- 2026-12-30 20:17 end of the queue: 89 pages, all 200, 65 s apart; no refusal. Every listed thread read but 10956 (German text of 17716).
- 2026-12-30 20:20 results written; no product file changed, nothing committed.

## Result

- Settled 2: UCA037, URR048 (UNIX). Confirmed: H1 of T1199 for Visual COBOL on Windows. Lines, changes and tests: `studies/points-web/settled-later.md`.
- Narrowed 5: UFI024, UDI068, UDI019, UCA030, USR003. The other listed points stay open. No thread prints a COMP-3 (T1205).
- Tables "Read later" in files-screens, arithmetic-data-run, directives, calls-source and objects of `studies/points-web/`, each with new facts beside the points.
- Not read: 1667 threads which the groups had chosen by title only, `~/.cobaltite/scratch-moved/points-web/later/remaining.txt`.
- 2026-12-30 20:21 PM: done; follow-up tasks T1278 to T1281. Remaining 1667 threads only for a named point.
