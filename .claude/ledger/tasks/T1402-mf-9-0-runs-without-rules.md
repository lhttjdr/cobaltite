---
id: T1402
title: "Micro Focus 9.0 (and 8.0, 10.0): run, compile, java and layout work without --rules MF"
short: "Micro Focus 9.0：不加 --rules MF 就什么都运行不了"
state: running
updated: 2027-01-01 07:02
priority: high
size: S
estimate_h: 3
worktree: koopa-rs-t1402
owner: internal-designer
depends: []
after: []
claims: []
kind: code
batch: 311
phases: [study, design, code, unit]
---

## Brief

- studies/T1401.md, row 1 of list 1, assumptions A1 to A3: `releases/MF.toml` has no `checked` entry for 9.0 although the six storage pages say the same as in 11.0. Every program is refused at `MF:VC-9.0`.
- Read the pages of each release for the storage rules, then the entry; README, compatibility and version pages, option pages in en, zh, ja; tests at 9.0 in run, compiled, Java, layout and graph.
- First of the work on 9.0: everything else rests on it.

## Log
- 2027-01-01 07:53 feasibility-checker: study checked and passed (studies/T1401.md, Checked for T1402; points): storage pages of 9.0 and 8.0 proved, 10.0 rests on 9.0, 12.0 and the change notes (its Japanese pages are those of 8.0); with the entry run (31,830 programs) gives no other result, compiled and Java differ from run as at 12.0 (2,044); four tests hold the refusal. Two bare refusals found (level 78 with ** or B-AND at 9.0/10.0; SET ... AS a TYPE at 9.0).

## Time

## Result

## Notes for others
