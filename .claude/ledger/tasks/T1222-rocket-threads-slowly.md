---
id: T1222
title: "Read the listed threads of community.rocketsoftware.com slowly"
short: "Rocket 论坛：慢慢重读剩下的帖子"
state: running
priority: medium
size: S
estimate_h: 2
depends: []
claims: []
progress: 0
updated: 2026-12-30 18:42
---

## Brief

User, 2026-12-30: retry slowly later. The lists 'To read later' in studies/points-web/*.md (first: 5601, 22671, 10546, 1729; those of T1205 with COMP-3 and Visual COBOL; exception 65538). One process, at most one page a minute, stop at the first 403 or 429 until the next day; no parallel fetches, no proxy or cache. First try 2026-12-30 about 21:17 (session timer).
- 2026-12-30 18:50 user: may start earlier than 21:17; one page a minute, stop at 403/429 as before.

## Time

- 2026-12-30 18:39 → (open) task-investigator

## Log

- 2026-12-30 18:39 first request alone: RC 5601, 200. Queue of 88 in ~/.cobaltite/scratch-moved/points-web/later/queue.txt, one each 65 s (fetch.log).
