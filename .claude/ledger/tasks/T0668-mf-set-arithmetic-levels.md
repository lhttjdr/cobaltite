---
id: T0668
title: Micro Focus - $SET ARITHMETIC refused at every level whose manual forbids it
state: planned
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.15
depends: [T0660]
---

## Brief

cyadir of Server Express 4.0 SP2 says "$SET 不可" for ARITHMETIC too, but the code refuses it in $SET only at levels 16 and 17. Check cyadir of each level and handle it as T0660 does for INTLEVEL (see its Result). Test per level, naming the page; docs in three languages.

## Log

- 2026-12-26 16:57 pm: raised to high by the user (Micro Focus strict mode and differences between versions).

- 2026-12-26 12:06 pm: created from T0660 (Open).
