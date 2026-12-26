---
id: T0771
title: The platform (unix, windows) settable in cobaltite.toml and on the command line, without a rule file of one's own
state: planned
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.7
progress: 0
depends: [T0761, T0768]
claims: []
commits: []
---

## Brief

Since T0761 many Micro Focus projects must name the platform. Today that needs a rule file with extends and platform. Wanted: `platform = "unix"` under [source] and [[override]], and `--platform unix`; the most specific wins, a contradiction with a rule file is an error. Then shorten docs/using/copybooks.md (en, zh, ja) and the message about the unknown platform.

## Time

## Log

- 2026-12-26 21:08 pm: created while reading the guide of T0768.

## Result

## Notes for others
