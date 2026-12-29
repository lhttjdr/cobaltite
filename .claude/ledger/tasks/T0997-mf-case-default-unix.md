---
id: T0997
title: Micro Focus - CASE is the default on UNIX
short: MF：UNIX 上程序名区分大小写
state: running
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t0997-names
branch: t0997-names
depends: [T0967, T0987]
claims: [rules of CASE and FOLD-CALL-NAME, names of programs]
progress: 0
batch: 298
---

## Brief

HRCDRHCDIR1R says that CASE is the default on UNIX; Server Express 4.0 SP2 has NOCASE, and HRCDRHCDIR3F speaks of upper-case names. Research by version and platform: the default, what CASE does to PROGRAM-ID, CALL literal, ENTRY and CANCEL, and how FOLD-CALL-NAME goes with it. Then implement for platform = unix with the versions whose page says it. Affected: CALL "s" no longer finds S (calls-128); the guide says who, old, new and what to set.

## Log
- 2026-12-30 PM: D1 is decided as proposed in studies/T0997.md, "Second check", points 1 to 4 (a CALL without the phrase settles the reading; else both agree or the settled one finds it; otherwise the point). D2 stands. Design next.
- 2026-12-29 PM, after the check (replaces D1 and D2 above): D2: contained programs are found in any case, no point. D1: with CASE a CALL finds a program if either reading of an unquoted name (as written, or in capitals) finds it: where only one of them finds it, the other reading would only end in "not found", so no working program gets another result, and it runs. A registered point refuses only where the two readings find two different programs. Quoted names count as written. Estimate 6 h; code starts on the joined tree with T0886. T1150 says that `run` takes the names of generated code.
- 2026-12-29 PM, decisions on studies/T0997.md: cut in three (this task: explicit CASE in run, compiled, Java; T1149; T1150). D1 and D2, where pages stand against each other: the name as written is used; only where the letters decide (the program is found by the other rule and not by this, or both exist) a registered point refuses with both pages named; nothing is refused where both rules find the same program. D3: as the page says, no platform added, if the check finds nothing against it. D4: refused where the letters decide. D5: ids stay in capitals, two names told as ambiguous.
- 07:04 research done, commit 45f639019 in t0997-mf-research (worktree koopa-rs-t0997-mf-research). Not implemented.
- 2026-12-29 23:44 task-investigator: study written, studies/T0997.md. Three slices, about 9 h instead of 3. calls-128 does not change; calls-251 and MDR-095 do. State set back to planned: the feasibility check is next.

## Time
- 2026-12-29 06:56 → 07:04 manual-researcher (research, worktree koopa-rs-t0997-mf-research)
- 2026-12-29 23:36 → 2026-12-29 23:44 task-investigator (study, 8 min)
- 2026-12-30 00:02 → (open) internal-designer (design)

## Result

Research (docs/evidence/micro-focus.md#mf-case-default):
- Default CASE on UNIX: ED 2.1 and VC 2.3 U2 on (HRCDRHCDIR1R; 12.0 ZI9nTLkvEcSySgtPj1DL6w). NOCASE: Object COBOL, Server Express 1.0 to 5.1 (cyadir), Windows.
- With CASE a literal keeps its case (HRLHLHCLANU005): CALL "s" does not name S. Contained programs: case-insensitive always (HRLHLHPDFX02). FOLD-CALL-NAME"UPPER"/"LOWER" makes both sides equal (HRCDRHCDIR3F); refusing it together with CASE is not needed for the default, and would refuse it everywhere on UNIX: allow it.
- Not settled: unquoted PROGRAM-ID in lower case with CASE (s or S): needs a point. Capital letters are the same in both readings.
- Tests: MDR-095, CALLS-128 (unix: not found; windows: found), contained program, CANCEL, FOLD-CALL-NAME, Server Express level on unix = found.

## Notes for others

## Decisions (pm, 2026-12-29 07:05)
CASE at platform = unix from ED 2.1 and VC 2.3 U2 on; FOLD-CALL-NAME goes with CASE and folds both sides; an unquoted lower-case PROGRAM-ID with CASE is a registered point. Without platform: refused only where a name differs in case.
