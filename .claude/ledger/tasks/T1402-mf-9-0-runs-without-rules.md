---
id: T1402
title: "Micro Focus 9.0 (and 8.0, 10.0): run, compile, java and layout work without --rules MF"
short: "Micro Focus 9.0：不加 --rules MF 就什么都运行不了"
state: running
updated: 2027-01-01 08:41
priority: high
size: S
estimate_h: 3
worktree: koopa-rs-t1402
owner: runtime-engineer
depends: []
after: []
claims: []
kind: code
batch: 311
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

- studies/T1401.md, row 1 of list 1, assumptions A1 to A3: `releases/MF.toml` has no `checked` entry for 9.0 although the six storage pages say the same as in 11.0. Every program is refused at `MF:VC-9.0`.
- Read the pages of each release for the storage rules, then the entry; README, compatibility and version pages, option pages in en, zh, ja; tests at 9.0 in run, compiled, Java, layout and graph.
- First of the work on 9.0: everything else rests on it.

## Log
- 2027-01-01 07:53 feasibility-checker: study checked and passed (studies/T1401.md, Checked for T1402; points): storage pages of 9.0 and 8.0 proved, 10.0 rests on 9.0, 12.0 and the change notes (its Japanese pages are those of 8.0); with the entry run (31,830 programs) gives no other result, compiled and Java differ from run as at 12.0 (2,044); four tests hold the refusal. Two bare refusals found (level 78 with ** or B-AND at 9.0/10.0; SET ... AS a TYPE at 9.0).
- 2027-01-01 08:36 internal-designer: design e3c491818d and ba80e9fd2f in t1402: design/rules-as-data.md "Storage rules by release", rows RAD-076 to 088, DAT-979 to 981, GRF-174, 175; what to change file by file in three languages: selfcheck/T1402-guide.md. The entry of 10.0 rests on 10.0's own English pages (23 fetched, in reference/ and S3), not on 9.0 and 12.0 as the study had it. A trial with the entries: 359 programs of the tests at these releases are compared in three_ways from now on, one needs a line in differences.tsv, which the study did not see. Docs tests green.
- 2027-01-01 09:22 runtime-engineer: code 0e0776ebf8 in t1402: entries, help, tests, rows, pages; DAT-979 to 981 of the design are DAT-982 to 984; rules crate, rules.rs, graph.rs, guide_strict, help, data_cases, backend, language server green. Precheck, whole three_ways and controls follow.

## Time
- 2027-01-01 07:53 → 2027-01-01 08:36 internal-designer (43 min)
- 2027-01-01 08:41 → (open) runtime-engineer

## Result

## Notes for others
