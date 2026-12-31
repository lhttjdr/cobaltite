---
id: T1280
title: "Docs: SSRANGE after NOBOUND checks again (Micro Focus); write NOBOUND after it"
short: "指南：NOBOUND 后写 SSRANGE 会重新检查越界"
batch: -
state: merge-queue
priority: high
size: S
estimate_h: 0.5
actual_min: 25
sprint: 306
depends: []
claims: []
progress: 100
updated: 2026-12-31 19:48
kind: code
phases: [study, design, code, unit]
---

## Brief

RC 21240 and the release notes of 7.0 (00491644, 69551): studies/points-web/directives.md:75. Ours stops at VC-6.0 too, so a program which runs there stops.

## Time

- 2026-12-31 13:50 → 13:57 task-investigator (7 min)
- 2026-12-31 19:26 → 19:41 docs (15 min; start is the first file written, the reading before it is not counted)
- 2026-12-31 19:43 → 19:46 docs, after the return (3 min)

## Log

- 2026-12-31 19:47 code-reviewer: PASS of a52bc93169 (2d32b99a5f, c9bc47887c, a52bc93169 together): both orders are named in en, zh and ja, the remedy reads right; words only, by reading, no test run by me. (The time 19:48 of my line below was a guess; it was written before 19:47.)
- 2026-12-31 19:48 pm: the last point of the review (the two orders named) corrected by the PM in the tip of t1280, docs tests green; docs only, no gates; into delivery 308.

- 2026-12-31 19:48 code-reviewer: c9bc47887c read: both points of 19:45 are answered. RETURN for one point which the correction brought in: docs/using/table-bounds.md:129 (zh, ja too): "a program with this order … change the order" now follows the new line about NOBOUND after SSRANGE, so it reads as that order and the remedy is turned round. Name it ("with `NOBOUND` before `SSRANGE`", "write `NOBOUND` after `SSRANGE`") or put the new line behind it. Nothing else left.
- 2026-12-31 19:46 docs: return corrected in c9bc47887c: order cited to HRCDRHCDIR0X with 6Q (rows 660, 662, case title, design, test comment, guide, evidence); guide and evidence tell what note 00491644 implies. Docs tests 11/11 (design_cases among them). Words only: directive_cases and the guide test not run again after it.
- 2026-12-31 19:45 code-reviewer: RETURN of 2d32b99a5f (words only; gate.py does not take it, study is returned): (1) MDR-660, 662 cite HRCDRHCDIR1I, which tells no order; the page is HRCDRHCDIR0X ("immediately" can be set again by a later directive) with HRCDRHCDIR6Q; also design/tables-sort.md:97 and the test comment. (2) evidence README leaves out what note 00491644 implies: before 7.0 NOBOUND after SSRANGE was not always respected (study section 9); the guide gives that order as the remedy "in every version" without it. Rest right: pages 2.1 to 11.0, quotes, three languages, ids free.
- 2026-12-31 19:36 docs: commit 2d32b99a5f in t1280: guide table-bounds.md (en, zh, ja), evidence README #mf-nobound-before-ssrange, design/tables-sort.md, rows MDR-660 to 662 (MDR-132 had the first order already), guide test extended to 2.3-U2, 6.0, 7.0 and MF. Guide test 1/1, directive_cases (mdr-132, 660) 1/1, docs tests 11/11.
- 2026-12-31 19:27 pm: study returned (feasibility): the page of 6.0 wins over the published note 00491644, which is about the other order. Decision: no code; guide and evidence only: write NOBOUND after SSRANGE (tried, runs). Type docs, 0.5 h.

- 2026-12-31 13:50 task-investigator: study started; merged origin/main 7a03fae4f into worktree t1280 (was 36deb7891).
- 2026-12-31 13:52 task-investigator: pages read: HRCDRHCDIR6Q (VC 2.3U2–10.0 ja, ED 7.0 en), HRCDRHCDIR1H (VC 6.0/7.0/10.0 ja), ED 7.0 release notes 00491644 (69551), RC 21240 (points-web/later/21240.txt).
- 2026-12-31 13:55 task-investigator: binary runs at VC-6.0/7.0 (run, java, compile) all stop at `NOBOUND NOBOUNDOPT SSRANGE"1"`; code root at options/settings.rs:1532 and options/mf.rs:733.
- 2026-12-31 13:57 task-investigator: study written to studies/T1280.md (basis 7a03fae4f); progress 100% (study).
- 2026-12-31 13:57 task-investigator: side finding: lowercase `$set nosrange` refused as unknown option while `$SET NOSSRANGE` works (binary of 12-30); check on main, may be a separate defect.

## Result

Docs only, no product code. Commits 2d32b99a5f, c9bc47887c (branch t1280, not pushed).
- Guide `docs/using/table-bounds.md`, "NOBOUND before SSRANGE" (en, zh, ja); search in `docs/evidence/README.md#mf-nobound-before-ssrange`; `design/tables-sort.md`; rows MDR-660 to 662, beside MDR-132.
- Tests at 2d32b99a5f: precheck ok (file_cases 39/39, rules 46/46), directive_cases for mdr-132 and mdr-660. At c9bc47887c: docs tests 11/11.
- Affected: none, no behaviour changed.

Study before it:

Study in `studies/T1280.md` (sections 1–8): pages with IDs (HRCDRHCDIR6Q, HRCDRHCDIR1H, release notes 00491644/69551, RC 21240), contradiction between 6.0 page and RC, what no page tells, code places (MF.toml:4814; mf.rs:733,745; settings.rs:1532; in_effect.rs:59; ir/lower.rs:3595; semantics/uses.rs:2320), affected programs, assumptions A1–A8, size one slice 1.5 h, decisions D1–D7. Needs PM: row ids (D7), decisions D1–D6.
- 2026-12-31 16:02 pm: decisions on the study, as recommended: D1 (b) Visual COBOL and Enterprise Developer 2.1 to 6.0; D2 (a) the release note of 7.0 and RC 21240 over the page of 6.0, and the guide says so; D3 (a) $IF BOUND agrees with the run; D4 (a) the part checks of SSRANGE"2" and "3" stay; D5 an explicit BOUND turns the check on; D6 (a) any false BOUND before SSRANGE stays false; D7 rows MDR 660 to 699. Next: feasibility, then design. Not given out now: more than 5 tasks wait for their push (README, Convergence).
- 2026-12-31 23:14 pm: the study was returned with the advice guide and evidence only; so it became a change of docs (a52bc93169), read in the docs check of delivery 308 (b308-docs). Closed with 308, no code gates.
