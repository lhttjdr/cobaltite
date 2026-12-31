---
id: T1186
title: "The record area after a failed READ (IBM, Micro Focus)"
short: "READ 失败后使用记录区"
state: todo
priority: high
size: M
estimate_h: 3.5
depends: [T1184, T1197]
claims: []
progress: 0
updated: 2026-12-30 13:03
parent: T0048
kind: code
phases: [study, design, code, unit]
---

## Brief

Slice 4 of studies/T0048.md. First the web search and the point of the policy; it would stop Micro Focus programs that run today, so the user is asked with the result.
- 2026-12-30 pm: the web search found no published result. The page calls the area undefined (HRLHLHPDFB02). The user is asked: stop, go on with a warning, or as today.
- 2026-12-30 14:45 user: decided: for Micro Focus the program goes on after a failed READ and uses the record area as it was (the last record), with a warning ("按建议"). So the point is there with `unguaranteed` = area as it was as the DEFAULT for Micro Focus; refuse only when chosen. IBM (T0048 slice 4 for IBM) keeps the default of the policy, refuse; if that stops programs which run today, ask before the merge.
- See found.md, T0377: RETURN after AT END, error 230; the same question for SORT files.
