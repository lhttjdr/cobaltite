---
id: T0932
title: The help of the command says what runs now
short: 命令帮助过时
state: planned
priority: medium
size: S
estimate_h: 0.4
owner: runtime-engineer
depends: []
progress: 0
---

## Brief

`cobaltite help` contradicts README and docs in three places: "MF:LEVEL-1 to MF:LEVEL-22" (levels go to 24, and products such as MF:VC-12.0 have names), Java "no EXTERNAL data", `run` names only IBM, GC and ISO:1985 (Micro Focus runs too). Correct them, look through the rest of the help the same way, and add a test that takes the level range and the list of dialects from the data they come from, so that the text cannot go out of date again.

## Time

## Log

## Result

## Notes for others
