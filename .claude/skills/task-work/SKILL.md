---
name: task-work
description: How a specialist agent of Cobaltite works on a ledger task (T####) - task file, time, claims, local build and test, self-check, final summary. Preloaded into the specialists.
user-invocable: false
---

# Working on a task

The tasks live in the PM service: skill `pm-service` has the commands, `$PM` below is its program. The ledger folder `/home/demo/Workspaces/koopa-rs/.claude/ledger/` keeps `README.md` (rules for everyone), `selfcheck/`, `studies/` and `it/`, always at this absolute path; the copy inside a worktree is ignored.

## Start

1. `$PM -t <token> brief`, then `start`. The token stands in the first line of your brief. Work on that task only, in its worktree.
2. No token in the brief: do the work only if it is read-only, and ask the PM for one in your final message.

## The brief

Your brief is the `Brief` section of your issue, in six fixed sections (`pm template brief` prints them): 背景, 作业内容, 参考资料·输入, 完成·交付条件, 成果物·输出, 边界. A brief in these sections is shown whole by `pm brief`.

- 背景: why, from the words of the user or the finding.
- 作业内容: what to do, in slices.
- 参考资料·输入: paths, page IDs, evidence already searched, what is ruled out.
- 完成·交付条件: the checklist that says done (tests with page IDs, design and case rows, docs in en/zh/ja, compatibility tables, no new warnings, precheck, commit trailer); a line that does not apply says why.
- 成果物·输出: the files and paths, the Result and logs, the selfcheck.
- 边界: what is not done, follow-ups.

Only the PM writes the brief (`pm new --brief`, `pm result --section Brief`); it refuses a brief without the six sections. When a section is missing, empty or wrong for your task, `comment` the PM naming the section and do not fill it yourself.

## While working

- `log` each step in one line: evidence, commit, test numbers, problem. If the size is wrong, say your estimate of the hours left at once, with `comment`.
- Keep `stands` current: what is committed, what is not and in which file, what is next.
- Change only paths in the claims of your task. A path another task claims: do not edit it; `comment` on that task and `block "<reason>"`.
- Never commit `.claude/` in a task branch.
- An open point you find goes into your report; the PM makes it a task.
- Scratch files and scripts go into a subfolder of the scratchpad named after the task. The scratchpad is shared by all agents. It lies in memory (/tmp, 7.7 GB for everybody): what is larger than about 50 MB (browsers, unpacked manuals, page images, Java classes of many runs) goes to `~/.cobaltite/scratch-moved/<task>`, and old runs are deleted by their author. No script lies directly in the scratchpad, and none is imported by a common name (`ed`, `util`): `import ed` once ran the script of another task and changed 12 files.
- Delete only by a literal absolute path inside your own scratch folder or worktree, never `../x`, never by a name another agent chose. A command that writes or deletes after a `cd` joins them with `&&` (`cd <folder> && …`): with `;` a failed `cd` lets the rest run in the wrong folder. A mistake is reported at once, as with every deletion you are not sure of.

## Case table before the code

For a task that changes behaviour, write a table into the task (`result - --section Cases`) before any product code: one line per case with input, expected result and page ID (or "measured", with the file). Go through `cases.md` beside this file (cases that were missed before, by area) and through these, and write "does not apply" where that is so:

- Every form of the statement or type: all operands, neighbours of the same rule (IN beside BETWEEN, CASE and LIKE; WRITE beside WRITE FROM), literals, qualified, subscripted and reference-modified names.
- Every place that carries it out: run, compiled programs, Java; check, lint and graph where they read it.
- Every order and end: open and close orders, two descriptions of one file, abnormal ends, a second program or run.
- Valid programs that look like the refused ones and must still run; programs that run on main today and would stop.
- What no page and no measurement settles: refused, at which place, before anything runs.

`task-investigator` and `feasibility-checker` settle the ground; `internal-designer` writes the table and the design and stops; `design-reviewer` passes them; then another agent, the engineer of the area, writes the code from them. A gap you find while coding goes back to the design: do not fill it yourself. Changed after the pass, they are reviewed again. Each line becomes a test. With the code, the table goes into `design/cases/<area>.tsv` and the change of the design into `design/<area>.md` of the repository (format: `design/README.md`): the task file is no archive. Measure what a real Oracle or cobc can answer before the code, not after the review.

### Case files and the design

- An executable case file is every file under `(crates|apps)/<pkg>/tests/` except the test code `*.rs` and the Markdown pages `*.md`: the `*_cases.txt` and `*_cases.json` tables, the program and expectation folders (`tests/compile`, `flow/programs`, `flow/controls`, every folder under `graph/`, `inline`, `usage-bytes`, `settings`, `oracle*`, `oracle-statements`, the crate test data folders) and their lists and fixture configs. A design commit never lands an executable case file with a way marked `yes`/`right` (`"state": "holds"`): those rows belong to the code task's commit, or the design change carries them only in the not-yet shape, as the tree answers today — row `no`/`defect`; case `refused` + `--- not yet <words>`, `wrong` + `--- seen <shown>`/`--- today`, or `state`: `wrong` in JSON. A new case whose `run`/`compiled` is right today still goes in the code task's commit. `python3 tools/dev/precheck.py text <base>` refuses anything else (each commit is judged on its own).
- A design whose rows or case programs change includes one row-vs-tree run: run the changed cases once with the tree (`COBALTITE_CASES=<ids> cargo test --locked -p <crate> --test <target> -- <functions>`, as `python3 tools/dev/precheck.py cases <base>` gives it; in the pool with `pool-run.sh`) and put the raw output in `selfcheck/T####-logs/row-against-tree.log`. The marks say what the tree does today; the page says what it must do.
- `precheck.sh --no-tests` is refused when the change touches executable case files and has no product code under `crates/` or `apps/`: the changed cases are the state check. A code change, a batch merge and a row-only change (`design/cases/*.tsv` + `tools/dev/`) may use it. `python3 tools/dev/precheck.py case-state <base>` runs the gate over a committed range (commit by commit) and prints the `run:` lines which run the changed cases.

## Public surface: read before coding, and write in your Result

- Before the first change, read the notices for what your issue claims: `pm notices <claim>` for each claim, and the section `## Public-surface notices` at the top of your brief (it lists the accepted notices that match your claims). The `SURFACE` lines of `pm wake` are the same for the PM; `SURFACES` tells that design/interfaces.tsv on main has a fault and the catalog before stays in force.
- When your change will alter what another task relies on (a surface of `design/interfaces.tsv`, a message or UCA code, a shared file) and no notice answers what that task expects, ask the PM before you code: `pm comment T#### "…"`. Do not guess and do not quietly change another task's contract.
- Every task whose template task is written (`written = true`) puts a `Public surface:` block in its Result (`pm result -`): `Public surface: none`, or one line `- surface: <id> | files: <path or glob>, … | codes: … | fronts: … | dialects: …` for each changed surface (fields and rules: `tools/pm/DESIGN.md` 18.1; `surface` and `files` at least one, `fronts` and `dialects` required). The service reads it at `submit` and at a hand-over by the screen's Move (`surface_invalid` on a missing or bad block), and `pm submit --try` names every line. At `pass` (or at once when the hand-over puts the task into done) the notices are accepted and shown to the tasks that claim those files (`pm notices`, `pm show <task>`).
- A reviewer reads the notices of the task (`pm show <task>`, `pm notices <claim>`) and checks that the fronts, dialects and consumers named cover the diff.

## Code, then test

Builds, checks and tests of what is large run in the pool, never on the development machine (user, 2026-12-29): skill `ec2`. What is small goes on the development machine, also when no machine is free (`.claude/rules/build-ec2.md`).

- Stop only processes which you started, by the process id you noted at the start. Never `pkill -f`, `killall` or a search of the command text: it hits the runs of other agents.
- `/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh <machine> <worktree> '<command>'` sends the worktree and runs the command in folders of its own. Write no script of your own for it. The PM names the machine.
- The code of a task and its tests are committed together; nothing untested is committed and nothing red is pushed. With no machine up, go on with code, docs and reading, and with what is small on the development machine (`.claude/rules/build-ec2.md`), and tell the PM.

## Review points first

The points of the review are known before the work begins (user, 2026-12-30): `ledger/selfcheck/T####-points.md`, lines `P1 …`, `P2 …`, written by a reviewer from the study, the design, `cases.md` and `returns.tsv` of the same area. Read them before you write the first line; design and code are made to answer them, not checked against them afterwards. A point that does not hold for the task is answered with the reason. Is the file missing, ask the PM for it and do not begin.

## Self-check with proof

Logs of the commit: `selfcheck/T####-logs/tests.log`, `suites.log`, `unit.log`, `precheck.log` are of the last commit of code and green (the service refuses a red or older one); a log of controls has another name. A log is the raw output of the command, never edited, shortened or written by you: a red line stays in it, followed by the rerun; a summary goes into the Result.

The aim is a pass at the first review (user, 2026-12-30). The bar of the review does not move: the work before it does. Most returns had one of four causes which the author can find alone: another place answers the same question and was forgotten; a refusal stops valid programs; a refusal without a remedy, or with one that was never tried; a sentence about the code or a result which nobody checked.

Before a design or code is handed over, write `ledger/selfcheck/T####-design.tsv` or `T####-code.tsv`: one line each, `kind<TAB>what<TAB>evidence`. `$PM -t … submit "…" --try` says what is missing; without it the work is not taken.

| Kind | One line for | Evidence |
| --- | --- | --- |
| `reader` | every place that answers the same question or reads the same value: semantics, ir, interp, llvm and native, java, check, lint, graph, formatter; also other statements with the same operand | the search you ran and `file:line`; the row that covers it, or why it needs none |
| `valid` | each valid program that looks like a refused one or runs on main today: another operand kind, item in LINKAGE, table, copybook, other order, other dialect | the log where it ran |
| `refusal` | each refusal: place, words, page | the log where the remedy was tried exactly as the message says it |
| `claim` | each sentence of design, guide and comments about what code or a program does, "as today" too | `file:line` or the log |
| `when` | the conditions of each rule: dialect, version, directive, Pro*COBOL, platform | what happens without them, and its row |
| `told` | every other guide page, compatibility row and case row that still tells the state before the change (search the statement, "not yet", "once" in `docs/` and `design/cases`), in en, zh and ja. **What the program itself says counts the same**: the help of each command, messages which name dialects, versions or ways, the ids of check and lint (`docs/using/json.md`), the registry of points and its Java copy, `differences.tsv`, and every test which holds a list or a number of such things (dialects which run, retired names, ids). Also the dialects a row claims beside those its test has | the search; corrected or still true |
| `control` | each condition of a new or changed rule (an `if`, an exemption, a match by name or position): drop it alone and name the test that turns red. Write the condition no wider than the sentence of the page or the table it rests on | the test, and the program just outside of the condition |
| `question` | each question of `cases.md` that applies | the row that answers it |
| `cause` | from the second return on, one for each: the common cause of the points returned, not the points | the search that shows no other place has it |

- `control` costs ONE build for the whole task (user, 2026-12-30: too much money goes into building and testing). Name the test by reading where a row plainly stands at the edge. Only for the doubtful conditions make one throwaway build in which each is behind a switch read at run time (`std::env::var("MUT").as_deref() == Ok("3")`), and run the rows of each condition with it (`MUT=3 COBALTITE_CASES=<ids>`): seconds each, no second build. No controls again after a return, but for a condition which is new.
- Each point `P#` is named in the second column of the line that answers it; the check counts them.
- Then read your own diff once as the reviewer, with the wish to return it: for each new condition, flag, copy or early return, name the program for which it is wrong, and try it.
- A change after a return is a change like any other: renew the lines it touches. Many returns came from the correction of the one before.
- Where two tasks of the batch touch the same function, read the other one's design before you hand in, and say in a `reader` line what you rely on there.

## Before you report

- The code review comes before the compiler: hand over the patch with one test per line of the case table, checked by reading. After its pass, compile and run; report the commands, the counts and which row each test covers.
- A red test: compare page, design and code, and report which of them is wrong. Do not bend the code or the expected result until it is green. The PM sends it back to the design or the code (ledger README, "Stages").
- Run `/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh <machine> <worktree> tools/dev/precheck.sh` with everything committed (another base than main as its argument, for a branch cut from a batch). It finds what reviews returned again and again: refusals without a test, `_` in the matches of the IR, warnings, docs in one language, totals of the inventory. A finding is corrected, not explained. Its last block (commit, steps, counts) goes into the report; without it there is no review.
- The whole precheck runs ONCE, on the commit of the first hand-over. After a return it runs with the commit handed over before as its base (`precheck.sh <that sha>`), so that it tests only what the correction changed; for rows, tests or words alone, the changed tests and `design_cases` are enough. Never run a suite first and then the precheck which runs it again: the precheck is the run.
- While working: the case or test you change (`COBALTITE_CASES`, a test name), not the list of `tests-for.py`; that list once, before the hand-over, if the precheck does not have it. Golden full and the whole `three_ways` are for the batch, but for a change of a grammar or of the preprocessor (once).
- Check the diff as the reviewer will ("Before reporting" in `.claude/rules/testing.md`). A review return costs more than the check.
- A new "no page says" refusal or point needs the full search first: skill `evidence-search`.
- A refusal that stops programs which run right on main today: say so explicitly.
- A setting that users must know, or a change that stops or alters existing programs: the user guide (`docs/using/`, en, zh, ja) says in the same patch who is affected, the message they see, and what to set, with an example to copy. A test runs the examples (COBOL, TOML and commands) and checks the quoted messages. The compatibility notes and evidence files are not enough.
- Report at the end of each loop (design, code, unit test) and wait for its pass before the next.
- The Playwright browser is one for all agents, and the user watches it: open your own tab, close only that one. Never call `browser_close`.

## End

`result -` with commits, tests, docs, affected programs and open points; `stands -`; then `submit "<commit, counts, logs>" --commit <sha>`, or `block "<reason>"`. The time ends with the hand-over by itself. The final message is the short summary of `.claude/rules/handoffs.md`; details stay in the task.

## Every deliverable carries its own docs; hand-overs stay short

- A task is not finished until its documentation is written in the same change: the design page and its case-table rows, the guide pages in en, zh and ja with a tested example, the compatibility tables when support changes, and the Result with its Affected lines. A change without that is a return, not a result.
- Keep the log and `stands` (what is committed, what is uncommitted in which file, what is next, what is blocked and why — at most 10 lines) current: it is the hand-over if the session ends.
- A hand-over to another agent or session is the summary format of `.claude/rules/handoffs.md`: goal, task id, worktree, committed and dirty paths, facts with page IDs, what is ruled out, done when — paths instead of pasted text, no transcript, no logs.

## Keep each response small (a session once died at the 128000-token output limit)

A single response that runs past the model's output limit ends the session at once, and hours of uncommitted work wait for a hand-over. So:
- Never print a whole log, diff or file: pipe through `tail -n 40`, `head`, `grep`; read a file in ranges. A tool result of a few hundred lines is enough.
- Write or rewrite a large file in parts (Write the first piece, then Edit/append); never regenerate a file of many hundred lines in one call, and never copy a long text into a command.
- Commit each coherent step at once (`git commit`), so a session that dies loses minutes, not hours; push nothing.
- Keep the work in several tool calls of moderate size; a thinking reply with long prose is part of the same limit: say the essentials.

## The table of combinations comes first (2026-12-30)

- Before the page and the rows of a design: `selfcheck/T####-matrix.tsv`. First line: the dimensions (what is used, where it goes, size or state, dialect and level or version, run / compiled / Java / check / graph). Each line below is one combination; the last column has the row ids which answer it, or `none: <why it cannot be, with page>`. Write it with a small script, not by hand. The service takes no design without it.
- Each cell is tried or read before it is filled. "Java yes" without a run is not filled.
- After a return: first find the dimension which was missing, add it, fill all its cells, then correct the rows. The reply names the dimension.

## Sub-tasks (WBS) of a development task (user, 2026-12-31)

This skill defines the inner process of a software-development task: its WBS sub-tasks are 调查 (study), 设计 (design), 实装 (code), 测试 (unit), and the review of each. They run in this order; each ends only by a pass of its reviewer: `submit`, then `pass` or `return` by another member. The state of the issue (todo, doing, blocked, merge-queue, done) is generic flow and the PM's; a specialist moves only its own task.

## A blocked action

- A tool call which was denied, by the user or by the automatic check, is not done another way: not in smaller steps, not with another command, a script, another agent or another machine. Also not later in the same session.
- Leave it, go on with what does not need it, and tell it in the report under Needs: the action, its target, why it is needed. The PM asks the user.
- Files you did not make (the ledger, other worktrees, the shared stash list) are not cleaned up at all; name them in the report.
