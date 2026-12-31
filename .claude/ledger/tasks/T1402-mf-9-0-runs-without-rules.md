---
id: T1402
title: "Micro Focus 9.0 (and 8.0, 10.0): run, compile, java and layout work without --rules MF"
short: "Micro Focus 9.0：不加 --rules MF 就什么都运行不了"
state: running
updated: 2027-01-01 07:02
priority: high
size: S
estimate_h: 3
owner: -
depends: []
after: []
claims: []
kind: code
batch: -
phases: [study, design, code, unit]
---

## Brief

- studies/T1401.md, row 1 of list 1, assumptions A1 to A3: `releases/MF.toml` has no `checked` entry for 9.0 although the six storage pages say the same as in 11.0. Every program is refused at `MF:VC-9.0`.
- Read the pages of each release for the storage rules, then the entry; README, compatibility and version pages, option pages in en, zh, ja; tests at 9.0 in run, compiled, Java, layout and graph.
- First of the work on 9.0: everything else rests on it.

## Log

## Time

## Result

## Notes for others
