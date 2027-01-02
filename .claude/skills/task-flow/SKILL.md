---
name: task-flow
description: "The PM's procedure for taking one Cobaltite task through its four loops (study, design, code, test) with separate roles - whom to dispatch next, how to record a report, what to do with a return. Use whenever a task starts, an agent reports, or a review passes or returns."
---

# One task through its loops

Rule and roles: ledger `README.md`, "Stages". Commands: skill `pm-service` (`$PM`, with your token).

## Start

1. `$PM wake` says what waits for you, `$PM next [<delivery>]` for each task what comes next.
2. The order: `task-investigator` → `feasibility-checker` → PM's decision (go, cut, root first, not at all) → `internal-designer` → `design-reviewer` → engineer of the area → `rules-reviewer` → unit tests in the pool by the engineer → `test-reviewer`. Beside it, for the batch: `integration-designer` → `design-reviewer`; when all tasks are through, `merge-tester` → `test-reviewer`. `small:` tasks skip the study.
3. The points of the review go to the author with the task (user, 2026-12-30): `selfcheck/T####-points.md`, written by a reviewer from study, design, `cases.md` and `returns.tsv`. No author begins without them; nothing is taken without an answer to each.
   When the code stands, before it is handed over: a reader who had no part in it looks for what the points miss (programs around the change, as an attacker) and adds them; the author answers them first. In batch 298 every first review was returned for a case the points did not have; this reading found seven in three tasks.
4. `$PM dispatch <task>` (`T1213-3`) gives the task to a free member of the role and prints a line with its token; when nobody is free it waits, or you add a member with a reason (`$PM person add`): that line goes first into the brief, whose six fixed sections are 背景, 作业内容, 参考资料·输入, 完成·交付条件, 成果物·输出, 边界 (`pm template brief` prints them; `pm new --brief` and `pm result --section Brief` refuse a brief without them). Then: task id, worktree, study or design by path, range of row ids (`row-ids.md`), decisions already made. Nobody gets a second role in a task that the rule forbids; the dispatch refuses it.

## A report arrives (in the same turn)

1. Check it: commit or patch there, worktree clean, counts.
2. The agent has recorded its hand-over or verdict itself (`$PM show <task>`). Did it end without: `$PM resume <member>`, and write to it. Only for a member whose agent is gone you hand over: `submit … --for <member> --task <task>`. You never pass or return.
3. Findings outside the task: skill `triage`.
4. Dispatch the next task of the issue at once. A review waiting without a reviewer is the PM's delay.

## A return

- It goes back to the loop where the fault is: a wrong fact to the study, a missing or wrong rule to the design, a deviation from the design to the code. A design changed after its pass is reviewed again before code goes on.
- Second return of the same loop: the PM looks for the cause before the next round: too large (cut), a contradiction of pages (decide), an assumption never checked (study), a root elsewhere (own task first), a rule made ever finer (take the simple one, the exact one gets a task). `$PM cause <task> "<cause>"`: the next round begins only then.
- The reason that others will meet too becomes a line of `skills/task-work/cases.md`.

## End

An issue through all its tasks: `state T#### merge-queue`, and after its join `joined T#### <commit>`. `$PM check B###` must exit 0 before the integration test, `$PM check B### --push --confirm docs-read --confirm precheck-clean` before the push, `$PM delivery push B### --commit <sha> …` after it. A return of the integration test names the issue and its task: `return - --fault "T0001:code join"`, by its reviewer.

## After the push: mandatory steps within 1 h (2027-01-02)

- `$PM delivery push B### --commit <sha>` is not the end of the delivery: within **1 hour** after the push, append the retrospective to `.claude/ledger/estimates.md` — History rows for each task of the batch, `## Retrospective of batch <N> (<YYYY-MM-DD HH:MM>)`, recomputed factor and throughput tables (skill `schedule`, "After a batch"). The push time is `pushed` in `$PM delivery show B###`; each push gets its own retrospective.
- The report of the push to the user begins with the first line rule of skill `schedule`, "Every report to the user": after the last test is green it names the pushed commit — `当前交付 B###：已推送 <commit>` — or, with no open delivery, the next delivery (`当前交付：无；下一批 B### <最早>–<最晚>`); before the last test is green it carries the current delivery and two times: `当前交付 B###：…；<最早>–<最晚>`.
- At each dispatch round, a `through, not pushed` count above 0 in `$PM wake` is a due reminder to push; the retrospective clock starts at the push.
- Check (review 2027-01-03, daily-kpt): every delivery pushed on the day has its `estimates.md` retrospective within 60 minutes of `pushed`; a miss is a Problem.

## Small tasks and slices (2026-12-30)

- Each slice that is handed over on its own is a task of its own: returns are counted for one piece of work.
- "small:" (design and code by one author, one review) only for words, tests, messages and rules without a silent wrong result. SQL values, files, storage and arithmetic get their design reviewed first, however small.

## Before dispatch: cross-task effects (2027-01-02)

- Before dispatching code or a fix of reds, the PM runs `pm wake` (its `SURFACE` lines name the pending-dispatch tasks with a matching notice; `SURFACES` names a fault of `design/interfaces.tsv`) and `pm notices <claim>` for the task's claims; `pm dispatch` prints the matching notices and the agent's brief carries them at its top; the PM writes the lines that concern this author into the 参考资料·输入 section of the brief (the six fixed sections: 背景, 作业内容, 参考资料·输入, 完成·交付条件, 成果物·输出, 边界; `pm template brief` prints them) ("your change meets X (task, commit); its test/table expects Y").
- A `design-reviewer`, `rules-reviewer` or `test-reviewer` reads the notices of the task's issue claims and the task's own notices, and a notice whose fronts or dialects the diff does not cover is a return point.
- The integration designer (`it-design`) reads the accepted notices of the carried issues for their claims (`pm notices <claim>`, or the brief of its task) and lists in the `it` table the pairs of tasks whose changes meet (same surface, same code, same file) and the test that pins each.
- After a final red round, the PM's dispatch of a fix names the exact test, the log path and any other owner's part (what is not this task's).
