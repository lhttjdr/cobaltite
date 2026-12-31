---
id: T1182
title: "CICS and DL/I: long TS queue names stop, updates of DL/I give DJ, a generic browse loses records"
short: "CICS 长队列名停止；DL/I 更新和部分键浏览出错"
batch: 307
state: merged
priority: medium
size: M
estimate_h: 4.5
actual_min: 320
sprint: 306
from_sprint: 303
depends: []
worktree: /home/demo/Workspaces/koopa-rs-t1182-cics-dli
branch: t1182-cics-dli
claims: [design/dli.md, design/cics-files-queues.md, design/cases/cics-dli.tsv, design/cases/dli.tsv, crates/cobaltite-description/src/cics/exec/store.rs, crates/cobaltite-description/src/cics/exec/commands.rs, crates/cobaltite-description/src/dli/exec.rs, crates/cobaltite-description/src/dli/exec/store.rs]
commits: [029862be8, 17d344aff, 1dcffa7eb, 8b34dabef, 320431721, 1b25f7555]
progress: 100
updated: 2026-12-31 21:00
parent: T0902
kind: code
phases: [study, design, code, unit]
---

## Brief

Slices 1, 2 and 4 of studies/T0902.md, with pages and places there. The study is done; W3 (HERE) needs a second source first. Affected: section 5 of the study; tests of today pin wrong results (section 2 D).

## Log

- 2026-12-31 21:00 pushed with delivery 307 (main 29a360b0dc).

- 2026-12-30 13:35 internal-designer: design/cics-files-queues.md, design/dli.md, design/cases/cics-dli.tsv (83 rows, CICS) and design/cases/dli.tsv (54 rows, DLI-120 to 179 and 200 to 202, in the page and table of T1141, whose commit 0398a602c is merged); together 68 defect, 53 right today, 16 unsettled. All trials: selfcheck/T1182-logs/today.log; the programs: ~/.cobaltite/scratch-moved/T1182 (today.py makes them, t1.py to t8.py, folder d).
- New against the study: any other call on the PCB ends the hold, a rejected one too (IMS13 p. 9); GNP with search arguments after P and an ISRT elsewhere panics or gives a wrong key; an address of zeros is the start of an ESDS (APG p. 595); CICS/MVS 1991 p. 81 confirms READ RRN GTEQ and GTEQ of an ESDS.

- 2026-12-30 15:01 engineer: CICS part coded and tested: 029862be8, on the merge of T1141 7a784c4ea. One build with controls (selfcheck/T1182-logs/cics-controls-1.log), a second narrow run for two of them, precheck ok. DL/I part begun.
- 2026-12-30 16:06 engineer: DL/I part 17d344aff: all 8 tests of dli_cases ok in the pool (15:20, the build which still had the switches of the controls; the commit is that source without them), interp `dli` 22 ok (15:13, same source), 13 controls red. Precheck: no result, the machine went away at the start. Here: docs tests, all of cobaltite-rules, and commit and text of the precheck ok on the commit.
- 2026-12-30 16:25 engineer: round 1 of the code review: all 6 points written, code, design, rows, programs, guide in three languages; not committed, as nothing of it is compiled into a program yet. The tree is /home/demo/Workspaces/koopa-rs-t1182-cics-dli, a copy in ~/.cobaltite/scratch-moved/T1182/code/round2.patch (on 17d344aff). New rows CDL-175 to 180, DLI-203 to 209; for the design reviewer: "Parentage" and "What a call which finds or changes nothing leaves" in design/dli.md, the first known limit and the line on files without records in design/cics-files-queues.md.
- 2026-12-30 16:58 engineer: the six corrections of both reviews written (words, sources, dli-208-repl-v1), still uncommitted with round 1; round2.patch is renewed.
- 2026-12-31 13:05 session: merged origin/main 118f80ca7 into t1182-cics-dli (commit 1dcffa7eb; conflicts in docs/{,zh/,ja/}using/other-results.md and dli.tsv/dli_cases.txt resolved by union; main adds DLI-210 to 216). Round-1/3 corrections applied on top. pool-round2.sh runs tests, commits if green, precheck against 17d344aff.
- 2026-12-31 13:12 tests green in pool on 8b34dabef: cics_cases 5/5, dli_cases 10/10, interp cics 80/80, interp dli 22/22, java unspecified 2/2; nothing skipped. Committed 1dcffa7eb (merge origin/main) + 8b34dabef (corrections). Local docs/design_cases 11/11. Precheck against 17d344aff falsely flags results.tsv of main commit ae6d04454 (merged in), so the branch precheck is run against origin/main 118f80ca7 instead; waiting for a pool place.

## The six open points, as decided

| Point | Decision |
| --- | --- |
| F with RULES=LAST | no point, no stop: LAST counts, as today (IMS13 pp. 28, 232; IMS10 p. 343) |
| Root of HDAM with an equal key | no point: RULES, F and L hold among the equal keys (IMS13 pp. 27-28) |
| Parentage set with P | no point: stays (IMS13 p. 222) |
| Key length after KEYLENGTH(0) | UCI053, refused only where the two pages give another record |
| KEYLENGTH(0) with EQUAL | UCI054, also for STARTBR and RESETBR (one function) |
| Address without a record in an ESDS, GTEQ or not, browse and READ | no point: ILLOGIC, RESP2 110 (CICS/MVS p. 80). The code UCI055 is not used |
| NOTFND in a browse, then READNEXT or READPREV | UCI056, only where the browse of before and that of the failed command give different results; a changed RIDFLD goes on (APR pp. 457, 468) |
| new: F and L in one SSA of ISRT | UDL005, only with insert here and another one of the group |

No level accepts them, as for all points of CICS and DL/I.

## Order of the code

Three commits: 1. EIB (CDL-001 to 019). 2. DL/I (DLI-120 to 179, 200 to 202), after T1141 is coded; its test `dli_cases` runs them. 3. Browse and READ (CDL-100 to 174). Table test for CICS: a new `apps/cobaltite-cli/tests/cics_cases.rs`, function `cics_cases`, in the form which T1141 gives `dli_cases`: each row a program with its description and expected output, run and compiled, `COBALTITE_CASES` by `selection`. Rows then get `yes`, the test and `ok` or `refused`. No row is green before its rule: 40 rows are right today and hold what must not change.

## Notes for others

- Web search: done by a researcher, studies/points-web/T1182.md (its text for docs/evidence goes in with the code). What this agent tried before: Bing by a headless browser answered with unrelated pages, DuckDuckGo with a captcha (not bypassed), Google and Yahoo! JAPAN with nothing, ibm.com/docs with its block page. Queries: READNEXT KEYLENGTH(0) current key length; STARTBR RBA GTEQ ESDS not valid; STARTBR KEYLENGTH(0) EQUAL; ISRT command codes F and L, in English, Japanese, Chinese. Local books: CICS TS 5.2 and 5.3 APR and APG, CICS/MVS 2.1.2 (its scan writes KEYLENGTH(O), so a search for (0) misses it), IMS 9, 10, 13, IMS/ESA 6, HRRHCAPIAS2G of Enterprise Developer 11.0.
- T1183: READ and DELETE with KEYLENGTH(0) and EQUAL (U1) belong to UCI054; the notes 2 to 7 of EIBRCODE; QUERY and RETRIEVE between Get and REPL; RIDFLD changed to X'FF' before READPREV.
- New finding, docs or code: roots of HDAM are sorted by key when the description is read (Tree::new), while docs/execution/dli.md:131 says they are in the order of `records` (log, hd1).

## Time

- 2026-12-30 13:08 → 13:54 internal-designer (design; about 15 min of it waiting for the docs tests)
- 2026-12-30 14:00 → 14:10 internal-designer (corrections after review 1)
- 2026-12-30 14:12 → 14:20 internal-designer (corrections after review 2)
- 2026-12-30 14:22 → 15:36 engineer (code, both parts; the end is that of the last run before the usage limit) (74 min)
- 2026-12-30 15:59 → 2026-12-30 16:06 engineer (local tests, hand-over)
- 2026-12-30 16:13 → 2026-12-30 16:47 engineer (code review, round 1; part of it waiting for a local place)
- 2026-12-30 16:49 → 2026-12-30 16:58 engineer (corrections of both reviews)
- 2026-12-31 13:00 → 14:30 session (merge main, pool tests, precheck, resubmit) (90 min)

## For the pool, one command

```
~/.cobaltite/scratch-moved/T1182/code/pool-round2.sh
```

Runs dli_cases, cics_cases, interp dli and cics and the generated Java of the points on the worktree as it is; only if all is green and nothing skipped it commits (message in commit2.txt beside it) and runs the precheck against 029862be8, which covers 17d344aff too. Expected: dli_cases 8, cics_cases 5, dli 22, cics 79, unspecified 2; precheck 0. About 20 minutes. Logs: selfcheck/T1182-logs/tests.log, precheck.log. Then `gate.py submit T1182 code engineer "<commit>"`.

## For the merge into batch 302

Tried with `git merge-tree` against 5a941d6c7: conflicts only in docs/{,zh/,ja/}using/other-results.md, where both sides add rows at the end of the table: keep the rows of both. Unspecified.java is generated anew after the merge.

## Hand-over

2026-12-31 14:29 Resubmitted to code review: 8b34dabef on 1dcffa7eb (merge of origin/main 118f80ca7 into t1182-cics-dli) on 17d344aff. Session summary below (round 1 corrections committed and tested).

2026-12-30 16:06 DL/I part, code: 17d344aff, submitted. Next: code review by reading; the command above when a machine is up.

2026-12-30 15:01 CICS part, code: 029862be8, submitted. Next: code review. One commit for EIB and browses, not two: both were tested in one build. Merged with T1141 before the hand-over, as design/dli.md names its files and `design_cases` was red without them.

Branch t1182-cics-dli. CICS part: ae6841d90 (coded before T1141, after its own pass). DL/I part: 5200ce6c9, on 0398a602c of T1141 (coded after it). Docs tests 11/11 for each. State: both submitted. Next: design review.

## Result

Code loop resubmitted 2026-12-31 14:29: branch t1182-cics-dli at 8b34dabef, base origin/main 118f80ca7 (merge 1dcffa7eb). Round-1 review corrections: rejected GU/GN and their P end parentage (DLI-203 to 209, design table); X'FF' in RIDFLD during browse documented unsettled (CDL-175); CDL-176 to 180 programs run and compiled; guide rows for entry-sequenced file without records and GNP after a rejected GU/GN; review-3 wording (sources for position stays, CDL-177, known limit). Tests green in selfcheck/T1182-logs/tests.log; precheck against 118f80ca7 ok in precheck.log.

Round 2 (returned 14:40): commit 320431721 adds DLI-217 (GHU, GHN, EXEC DLI GHU), CDL-174 RESETBR at 0, the known limit on X'FF' in a browse, design and guide words. precheck.log against 8b34dabef ok on 320431721 (46 rules tests; no code changed). Session 14:31-14:51 ended in a pause; resumed 14:55.
- 2026-12-31 15:09 resubmitted 320431721; tests.log (cics_cases 5, dli_cases 10) and precheck.log green. Time: 2026-12-31 14:31 → 14:51 (20 min) and 14:55 → 15:09 (14 min).
- 2026-12-31 15:11 → 15:19 unit loop: guide sentence (1b25f7555), precheck against 118f80ca7 ok on 1b25f7555 (selfcheck/T1182-logs/unit.log); submitted (8 min).
- 2026-12-31 15:25 pm: unit PASSED (1b25f7555); next window after 306. The integration of that window must show green: cli unspecified, rules, user_rules, policy_of_file, java_names; java descriptions; interp cics_options; parser diagrams; three_ways of interp cics.rs.
