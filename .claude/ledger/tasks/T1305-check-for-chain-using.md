---
id: T1305
title: MF: check --for tells no refusal of CHAIN USING whose parameter cannot be given
short: MF：check 应提前说明 CHAIN USING 无法传参
state: ready-to-merge
batch: 310
wait_reason: "已通过，等 T1369 一起合并"
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1369
branch: t1369
depends: [T1369]
claims: []
progress: 90 (code handed over)
---

## Brief

Found by the integration cases of delivery 306 (264, 266 b and d; it/B306-results.md): run and compiled stop at the CHAIN (exit 3, 'not supported: CHAIN cannot give a value to parameter P of S, …' and 'not yet: this MOVE to P …'), check --for run,compile tells nothing of it. The feedback loop of an agent needs it before the run.

## Log

- 2026-12-31 22:08 task-investigator: study written, studies/T1305.md: root first, CHAIN USING bypasses the rules of MOVE: COMP-2 to X or a group panics (101), COMP-5 to a group gives wrong data. check is silent on every refusal at the CHAIN.
- 2026-12-31 22:25 feasibility-checker: feasibility: PASS for slice 2 after T1369; compiled proved; three refusals more; assumption 4 refuted; see "Checked" in studies/T1305.md
- 2026-12-31 23:19 internal-designer: design 86401539dd in t1369 (design/calls.md "What check tells of a CHAIN"), rows CALLS-2080 to 2090; code after T1369
- 2026-12-31 23:34 internal-designer: design again, f68173cae3: several programs or entry points are the warning run.program.shared-name, exit 0 (CALLS-2091); certain means the files given
- 2027-01-01 01:49 runtime-engineer: a053e64fe: code, tests CALLS-2080 to 2091, json.md and calls.md in en, zh, ja; precheck ok, together with T1369

## Time

- see T1369 (both designs in one session, and the code of both)
- 2026-12-31 21:16 → 2026-12-31 22:08 task-investigator (both studies, T1333 and T1305, together 52 min, much of it waiting for the build)

## Result

- Commit a053e64fe in t1369, behind T1369. `chains::certain` asks `chains::values`; check --for run or compile gives `check.calls.chain` (error, problem, exit code 1), `shared_names` has CHAIN.
- check is held against each of the cases of CHAIN values: 37 certain, 95 silent, in the words of the run.
- Affected: only `check --for`: a source with such a CHAIN gives exit code 1 now (docs/using/json.md). run and compile start it as before.

## Notes for others
- 2026-12-31 22:08 pm: slice 2 of its study: check gives an error for each refusal at CHAIN which is certain from the sources; those by value are told as unknown. The moves are T1369.
- 2026-12-31 22:26 pm: check gives an error while run still starts (as check.calls.passing); refusals by value are not told.
