---
id: T1277
title: "Pro*COBOL: a VARCHAR of level 49 with JUSTIFIED at its text is refused (not supported: A), though 12.1 allows the clause"
short: "Pro*COBOL：level 49 的 VARCHAR 文本带 JUSTIFIED 被误拒"
state: doing
priority: high
size: S
estimate_h: 1.5
depends: [T1190]
claims: []
progress: 10
updated: 2026-12-31 13:26
---

## Brief

PHV-429, t1193-forms 4ff2227fe. Valid from 12.1; before it the refusal of T1190 with its remedy. check says nothing of it today.

## Time
- 2026-12-31 13:18 → 13:26 task-investigator (8 min)

## Log
- 2026-12-31 13:26 task-investigator: study written, studies/T1277.md (84 lines). Today (binary 12-30 12:41, older than T1190): level-49 VARCHAR=YES + JUST at the text gives `not supported: A` in run, compiled, Java at 11.2/12.1/default; plain check silent, `check --for run` tells it; IR `varchar()` sql.rs:3200 accepts only `Kind::Text`; semantics `values_of_group` pro_cobol.rs:204 exempts the VARCHAR from T1190's rule. Same shape in `varying_var` sql.rs:3376 (`EXEC SQL VAR G IS VARCHAR` + JUST text gives USQ054). Cut S1 level-49 only 1–1.5 h; S2 VAR group 0.5–1 h. Needs PM: row ids (PHV range beyond 442), message/scope decisions. Progress 10 % : loop 0 study written.

## Notes for others

- PM: row ids for T1277 (PHV 420–442 are T1190's); decisions in studies/T1277.md §8 (scope S1 vs +VAR group, 11.2 message wording, Pro*COBOL-only gate).
- `docs/evidence/README.md` record of the T1277 search and `docs/evidence/sql.md` level-49 finding to be added by the designer.
- 2026-12-31 13:28 pm: study PM decisions: (1) scope S1 level-49 implicit VARCHAR only; S2 EXEC SQL VAR group to found.md; (2) reuse T1190 said_of_justified for `A-T OF A`; (3) RightText accepted for Pro*COBOL only; (4) rows PHV 443-460 registered; (5) guide sentence + short example en/zh/ja; (6) 1.8/unversioned valid as T1190 decided.
