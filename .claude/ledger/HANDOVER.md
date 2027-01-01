# State at 2027-01-01 09:43, before a change of the AI provider

Read this, then wake.py, gate.py list, git worktree list. Agents of the session before may not answer any more: their work is in the worktrees (also uncommitted) and in the Log of each task.

## Deliveries

- **310**: batch310 d2e968ad4b (worktree koopa-rs-b310), everything reviewed; `it` submitted 09:31, verdict of a test-reviewer open. Two rows were still running: analyze by the clock and two_runs alone (~/.cobaltite/logs/b310-speed.log, .out; machine i-08d46d7362ed08d64 ends 10:08). When passed: main in, `gate.py push 310`, fast-forward, push at once (standing permission), then T1386 `batch: 310`, its 15 tasks merged and to tasks/done/, estimates and retrospective.
- **311**: batch311 (koopa-rs-b311), 8 of 9 tasks through. Missing: T1402 (code 0e0776ebf8 on t1402; its precheck, whole three_ways and controls were running, code review open); the correction of INITIALIZE with FASTINIT (branch b311-fastinit, author of T1228; it/B311.md finding 6, page HRLHLHPDF90B); batch310's tip; then docs check (none done yet for 311), full test, beside311.sh, speed311.sh (must end with 0). itdesign passed 09:42 with conditions.
- **312**: T1390 (P22, P23), T1317 (unit review), T1272 (unit review), T1406 (returned P18 to P20), T1338 (code in koopa-rs-t1338s3a, uncommitted), T1379 (code in koopa-rs-t1379), T1262 (six rules want rows), T1328 (committed e4155e931a, submit open), T1273 (code in koopa-rs-t1273, uncommitted), T1340 and T1350 (designs), T1351 (design passed), T1395 (design after T1390), T1403, T1404. Its full test after midnight (45 USD a day).

## New board (T1297)

Installed (8766, old mode), switch rehearsed three times: tools/pm/SWITCH.md, table by /tmp/switch-draft/fill.sh and who.tsv, `--next main`. It waits for the push of 310 and the user's yes. After it: t1297-path 501b53fa32 (in review), then t1297-2a (mentions, questions; returned with three points).

## Others in work

T1407 (speed in the task, precheck's gap with whole dialects, tests-for.py), T1408 (cases.md shorter, not given out).

## Waiting for the user

The yes for the switch; one line on 9.0 in .claude/rules/priorities.md; whether programs of 9.0 use DYNAMIC LENGTH or PIC U; directives of the 9.0 platform; `gh auth refresh -h github.com -s workflow`; S3 rights; hooks of settings.json for the reports.
