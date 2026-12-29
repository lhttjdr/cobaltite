---
id: T1057
title: MF - a NAME literal such as #1st in JSON and XML
short: JSON/XML 名字 #1st
state: running
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t0965-t0974
branch: t0965-t0974
depends: [T0974]
claims: [crates/cobaltite-interp (markup.rs), design/json-xml-names.md]
progress: 60
batch: 294
---

## Brief

The record #mf-hash-in-names of docs/evidence/micro-focus.md takes #1st as a valid name, the design of T0974 says it is not read as one name. Read the pages again, make lexer, run, compiled and Java follow them, with rows and a test.

## Log

- 2026-12-29 09:29 Written on top of T0965 and T0974 (one grammar change, one golden run): `justAName` of Cobol.kg takes `#` before a name with a digit first, MF only; rows JXN-014 to 016, test, compiled case, guide (en, zh, ja). Not compiled yet.

## Time

- 2026-12-29 09:26 → (open) runtime-engineer

## Result

## Notes for others
