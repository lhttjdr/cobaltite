---
name: pm-service
description: The command `pm` of the PM service of Cobaltite, which holds the issues with their tasks, reviews, sprints, deliveries, the members and the test machines - what an agent runs from its first line to its hand-over, and what the PM and the dispatcher run. Preloaded into the specialists. Use whenever an issue, a task, a review, a comment or a test machine is read or changed.
---

# The PM service

The issues live in a service, not in files. An issue is what is to be reached (`T1213`); its **tasks** are the pieces of work at it, by kind: `T1213-1` 调查, `-2` 设计, `-3` 实装, `-4` 测试. A delivery is an issue too (`B309`, with `B309-1` to `B309-5`). `PM=/home/demo/Workspaces/koopa-rs/tools/pm/pm`; design: `tools/pm/DESIGN.md`. `$PM <command> --help` tells the rest.

- **The files under `.claude/ledger/tasks/`, `gates.tsv`, `returns.tsv` and `scores.tsv` are an export.** Nobody writes them; they are closed. `selfcheck/`, `studies/`, `it/`, `found.md`, `row-ids.md`, `wbs.md`, `cases.md` stay files.
- **Your token** stands in the first line of your brief. Give it with each command, `-t R0412.…`; it is kept in no file and no variable. Without it you can only read. It is void when your run ends: then report to the PM, never register yourself.
- `-` as a text reads the standard input, for long texts: `$PM -t … result - <<'EOF'`.
- Exit code: 0 done; 1 refused, the message says what to do; 2 wrong use; 3 no answer. After 3 give the same command again with the `--key` it names: nothing is done twice. Never write to a file instead.
- A view which leaves something out ends with the command which shows it.

## A specialist

| When | Command |
| --- | --- |
| First of all | `brief`: task, words of the user, where it stands, the last return, claims, log |
| You begin, also after a return | `start`; `stop` when you pause. The time is counted by these, not written by you |
| Something is done: evidence, commit, test numbers, a problem | `log "…"`, one line |
| What the next one has to know if you stop now | `stands -`: done, not done, next; at most 10 lines, always current |
| A question, a need for another task | `comment "…"`, `comment T1213 "…"`: the PM reads it |
| It cannot go on | `block "<reason>"`: the PM decides, you keep the task |
| The result: commits, tests with numbers, docs, affected programs, open points | `result -`; with `--append`, or `--version <n>` over a text you read |
| Before the hand-over | `submit "<what>" --try` says what the checks would refuse |
| The hand-over | `submit "<commit, counts, logs>" --commit <sha>` |
| You review | `pass "<what was read>"`, or `return - ` with numbered points; `--fault <task>` when the fault is earlier |

- You move your task, never the state of the issue. After the hand-over you keep the task until the review is over; a return wakes you, and `brief` has its points whole.
- Title, estimate, claims, dependencies and brief are the PM's: ask by `comment`.

- The chat of the board is also a command: `pm chat list` and `pm chat show <channel|key>` read (no token); `pm chat send <channel> "…"` or `--to <member|pm|user>` and `--thread <key>` write with your token; `pm chat inbox` and `pm chat read` take your unread; `pm chat give/move/settings` and `pm chat outbox/claim/sent/failed/retry/drop` are the PM's.
- You speak in the channels of issues and tasks, the sprint, deliveries and direct channels; a message that names you (`@lin-zhou`), a thread you follow, or a direct message is unread until `pm chat read`; `SendMessage` between agents shows in the direct channel of the two, and a queued `pm chat send` delivery is never sent with `SendMessage`.
- A chat message changes no issue: start work, log, submit and answer as the commands of this skill say; when the PM or the user writes to you, the delivery waits for your claim or is woken by the conductor.

## The PM

- **First command of a session: `$PM hello pm`.** It gives your token. When a PM is active it refuses: that is another session, or your own before a restart. Only when you know that it is your own: `$PM hello pm --take-over`. Each take-over is told in `wake` for a day; one which was not you is told to the user at once.
- `wake` at every dispatch round and progress report: each line is dealt with in the same round.
- `next [B307]` what comes next, in the order of the points; `next --points` with their parts; `check B307`, `check B307 --push`.

| When | Command |
| --- | --- |
| An issue | `new "<title>" --short <中文> --brief -` (the brief in its six fixed sections: 背景, 作业内容, 参考资料·输入, 完成·交付条件, 成果物·输出, 边界; `pm template brief` prints the template; a brief without them is refused), then `set T1213 estimate_h=2 size=S priority=high claims="a/**,b.rs" depends=T1200`, `after T1213 T1200` for the same files, `mark T1213 <c> <m> <r> <g> <u> "<ground>"` |
| A task to somebody | `dispatch T1213-3 [--role <role>] [--user <member>]`: it takes a free member of the role, and prints the first line for its agent. **That line goes first into the brief.** It never makes a member: when nobody is free (`nobody_free`) the task waits, or the PM adds one |
| A member | `person add <id> --name <中文名> --role <role> --why "…"`, `person set`, `retire`, `activate`, `show`; `team` for all. Only the PM or the user, each with its reason; the list is `tools/pm/people.toml` |
| Its agent ended, or was not told of a return | `resume java-a` names the agent to write to; `--new` gives a token for a new one |
| A second return | `cause T1213-3 "<common cause>"` before the next round |
| Through all tasks | `state T1213 merge-queue`; joined into `next`: `joined T1213 <commit>` |
| A decision about an issue | `state T1213 blocked --why "…" [--until T1200]`, `reopen <task> --why`, `waive <id> <rule> --why`, `withdraw <member>` |
| The user said it | `--told "<the words of the user>"`: priority, `first`, goal of a running sprint, cancelling one. Never your own words |
| A sprint, a delivery | `sprint goal/choose/reached/show`, `delivery open/add/remove/push/give-up/show` |

## Test machines

`machines`, `tests`; `machine problems` for what is wrong, each with one action. `pool-run.sh` asks by itself which machine is emptiest: never name one without a reason. The agent `dispatcher` holds, drains and tidies, and proposes a start; the PM starts and ends machines with `pool.sh`.
