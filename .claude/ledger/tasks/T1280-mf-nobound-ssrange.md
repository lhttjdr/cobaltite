---
id: T1280
title: "NOBOUND before SSRANGE: up to 6.0 NOBOUND stays in effect, from 7.0 error 153"
short: "Micro Focus：NOBOUND 后写 SSRANGE，6.0 及以前应照常运行"
state: doing
priority: high
size: S
estimate_h: 0.5
actual_min: 7
sprint: 306
depends: []
claims: []
progress: 100
updated: 2026-12-31 18:18
kind: code
phases: [study, design, code, unit]
---

## Brief

RC 21240 and the release notes of 7.0 (00491644, 69551): studies/points-web/directives.md:75. Ours stops at VC-6.0 too, so a program which runs there stops.

## Time

- 2026-12-31 13:50 → 13:57 task-investigator (7 min)

## Log

- 2026-12-31 19:36 docs: commit 2d32b99a5f in t1280: guide table-bounds.md (en, zh, ja), evidence README #mf-nobound-before-ssrange, design/tables-sort.md, rows MDR-660 to 662 (MDR-132 had the first order already), guide test extended to 2.3-U2, 6.0, 7.0 and MF. Guide test 1/1, directive_cases (mdr-132, 660) 1/1, docs tests 11/11.
- 2026-12-31 19:27 pm: study returned (feasibility): the page of 6.0 wins over the published note 00491644, which is about the other order. Decision: no code; guide and evidence only: write NOBOUND after SSRANGE (tried, runs). Type docs, 0.5 h.

- 2026-12-31 13:50 task-investigator: study started; merged origin/main 7a03fae4f into worktree t1280 (was 36deb7891).
- 2026-12-31 13:52 task-investigator: pages read: HRCDRHCDIR6Q (VC 2.3U2–10.0 ja, ED 7.0 en), HRCDRHCDIR1H (VC 6.0/7.0/10.0 ja), ED 7.0 release notes 00491644 (69551), RC 21240 (points-web/later/21240.txt).
- 2026-12-31 13:55 task-investigator: binary runs at VC-6.0/7.0 (run, java, compile) all stop at `NOBOUND NOBOUNDOPT SSRANGE"1"`; code root at options/settings.rs:1532 and options/mf.rs:733.
- 2026-12-31 13:57 task-investigator: study written to studies/T1280.md (basis 7a03fae4f); progress 100% (study).
- 2026-12-31 13:57 task-investigator: side finding: lowercase `$set nosrange` refused as unknown option while `$SET NOSSRANGE` works (binary of 12-30); check on main, may be a separate defect.

## Result

Study in `studies/T1280.md` (sections 1–8): pages with IDs (HRCDRHCDIR6Q, HRCDRHCDIR1H, release notes 00491644/69551, RC 21240), contradiction between 6.0 page and RC, what no page tells, code places (MF.toml:4814; mf.rs:733,745; settings.rs:1532; in_effect.rs:59; ir/lower.rs:3595; semantics/uses.rs:2320), affected programs, assumptions A1–A8, size one slice 1.5 h, decisions D1–D7. Needs PM: row ids (D7), decisions D1–D6.
- 2026-12-31 16:02 pm: decisions on the study, as recommended: D1 (b) Visual COBOL and Enterprise Developer 2.1 to 6.0; D2 (a) the release note of 7.0 and RC 21240 over the page of 6.0, and the guide says so; D3 (a) $IF BOUND agrees with the run; D4 (a) the part checks of SSRANGE"2" and "3" stay; D5 an explicit BOUND turns the check on; D6 (a) any false BOUND before SSRANGE stays false; D7 rows MDR 660 to 699. Next: feasibility, then design. Not given out now: more than 5 tasks wait for their push (README, Convergence).
