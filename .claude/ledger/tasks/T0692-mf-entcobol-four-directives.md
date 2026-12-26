---
id: T0692
title: Micro Focus - DIALECT"ENTCOBOL", "VSC23", "COBOL370", "OS390": the directives which keep them refused (COBFSTATCONV, HOSTFD, INDD, OUTDD), research
state: running
priority: high
owner: manual-researcher
size: M
estimate_h: 0.6
actual_min: 0
progress: 0
depends: [T0688]
---

## Brief

The user asked for it on 2026-12-26, in this order: first the design of the rules (T0688 and its steps), then this, then DIALECT"RM" (T0598, T0599).

- docs/dialects/compatibility/option-effects.md (check of 2026-12-17) names COBFSTATCONV, HOSTFD, INDD and OUTDD as all that keeps these dialects refused. First check on today's main that this is still so, for each version from 2.3 Update 2 on.
- Then find for each directive what it does, in the manuals of all versions, knowledge bases, readmes and the web, as .claude/rules/evidence.md asks; decide per directive: do it, or accept it where it has no effect here, or a registered point.
- Split the code into tasks which come after the steps of T0688 that move the directives into data.

## Time

- 2026-12-26 17:23 → (open) manual-researcher

## Log

- 2026-12-26 17:15 pm: created on the user's request; starts when the design T0688 is done.

- 2026-12-26 17:23 pm: dispatched (the design is done).

## Result
