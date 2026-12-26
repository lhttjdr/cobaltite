---
id: T0736
title: Micro Focus - a part of a DBCS item given to a prototype with a fixed length counts characters as bytes
state: planned
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.3
actual_min: 0
progress: 0
depends: [T0678]
---

## Brief

From the report of T0678, read and not measured: the length check of CALL against its prototype takes the length of a reference modified DBCS (or national) item in characters, so valid code can be refused as too short. Count bytes; test with DBCS and national items. Also a test for COPY among the arguments with a copybook that was read.

A length given by a level 78 name counts as known too: `C6(1:LEN)` with `78 LEN VALUE 5` for PIC X(5) is refused as not known before the run (`prototypes.rs` `length_of_part`). Valid code.

## Time

## Log

- 2026-12-26 18:50 pm: created from the report of T0678.

## Result
