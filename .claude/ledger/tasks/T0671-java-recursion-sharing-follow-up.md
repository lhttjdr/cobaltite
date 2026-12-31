---
id: T0671
title: Java - INVOKE in find_sharing, keeps_given after an early return, speed of recursive programs
state: todo
priority: medium
owner: java-engineer
size: S
estimate_h: 0.3
depends: [T0661]
kind: code
phases: [study, design, code, unit]
---

## Brief

From "Fourth review" of tasks/T0661-*.md. No wrong result is known:

1. INVOKE is missing from `calls` in find_sharing: programs are refused that could be translated.
2. `keeps_given` is not reset when `call_one` returns early with an error.
3. Areas added by `share_passed_on` cost some speed in recursive programs: measure, then limit them.

## Log

- 2026-12-26 12:24 pm: created from the review of T0661.
