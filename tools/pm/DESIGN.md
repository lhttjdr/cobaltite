# PM service: design

A service for managing the work of this project: tasks, reviews, sprints and deliveries, a team of users, estimates, cost, test machines, load and productivity. The human user, the PM (an AI agent) and about 20 specialist agents use the same data through screens, an HTTP API and a command line. It replaces the file ledger `.claude/ledger`.

## Contents

1. [Decisions in short](#1-decisions-in-short)
2. [Users, runs and permissions](#2-users-runs-and-permissions)
3. [Data model](#3-data-model)
4. [Rules](#4-rules)
5. [Templates](#5-templates)
6. [What the service works out itself](#6-what-the-service-works-out-itself)
7. [API](#7-api)
8. [Command line](#8-command-line)
9. [Screens](#9-screens)
10. [Libraries](#10-libraries)
11. [Moving over](#11-moving-over)
12. [Tests](#12-tests)
13. [Slices](#13-slices)
14. [If other people or machines use it later](#14-if-other-people-or-machines-use-it-later)
15. [Knowledge pages](#15-knowledge-pages)
16. [Chat](#16-chat)
17. [Conductor: the service dispatches the agents](#17-conductor-the-service-dispatches-the-agents)
18. [Public-surface notices](#18-public-surface-notices)

## 1. Decisions in short

| Subject | Decision |
| --- | --- |
| Place | `tools/pm`, a Cargo workspace of its own: crates `api` (types), `core` (data, history and rules, without HTTP), `server`, `cli`; folders `web` (screens), `templates`, `checks`. Built and tested on the development machine |
| Process | One server process on `127.0.0.1:8766`, a systemd user unit which restarts by itself. The screens are inside the binary |
| Source of truth | One SQLite file, `~/.cobaltite/pm/pm.db`, outside git. The ledger files become an export which nobody edits |
| Team | **Members are made by people, never by the system**: each has a name, one role and a record, in `people.toml` and on the page 成员 (2.1). A run of an agent is an attendance of a member. The size of the team has no limit |
| One task at a time | A specialist holds at most one task. Two at once need two users |
| No login | The browser on this machine acts as the human. Agents have the token of their dispatch; the PM session registers itself |
| "Not the own work" | Compared by user |
| Run | One execution of an agent, below its user: the work log, for time, tokens, signs of life and taking up again |
| Issue and task | An **issue** (事项) is what is to be reached; its **tasks** (任务) are 调查, 设计, 实装, 测试 or the work of its type, each with a user, hours and a state of its own. The columns of the board are states (3.2, 4.1) |
| Workflow | States, transitions and columns stand in `workflow.toml` and can be changed there (4.1) |
| Sprint and delivery | A **sprint** is one day with one goal and the issues chosen for it. A **delivery** (B###, called batch until now) is an ordinary issue, one joining, full test and push, which contains the issues it carries (4.5); a sprint has as many as become ready |
| Not done at the end of a sprint | Back to the backlog under the same id, with its state and history. No carry-over by itself |
| Improvement of the process | The user `coach` reads everything and proposes, as issues; the PM chooses them or not; a figure shows whether it helped |
| Comments | On each item, with mentions of users and issues. A comment of the human is the user's word; one of an agent is not |
| Files and reports | Logs, patches and pictures lie in the service, not in git. The last message of each agent becomes its delivery report by a hook, with its cost and a short comment (4.9) |
| Knowledge pages | The other half, as Confluence is to Jira: pages in a tree, linked with the issues in both directions, one search. Docs and design stay in git and are only shown (15) |
| Chat | Talk in channels (sprint, delivery, issue, task, direct): the user (您), the members and the service in one screen, with threads, role badges, mentions, unread, and approvals by `--told`. The talk lies in the database, never in the export. It and the conductor replace the PM in VS Code; the language server of COBOL stays (16) |
| Conductor | With `enabled = true` in `tools/pm/conductor.toml` the service dispatches and wakes the agents itself: headless `claude -p` sessions, one per run and one for the PM, a part of `pm-server` as the service user `conductor`; the PM session wakes only for judgment and to talk with the user; off by default (17) |
| Generic and special | The server knows only issues, tasks, reviews, links and sprints. 调查, 设计, 实装, 测试 and what a delivery consists of come from the files of the types |
| State | That of a task moves by its transitions; that of an issue is worked out from its tasks. Nobody sets it |
| More than Jira | Cost, test machines with a queue, load, productivity. The tool records, computes and warns; **the PM decides**, but for one thing: which machine a waiting test takes is said by a rule (6.3) |
| Too much in work | Figures and warnings for the PM, never a refusal |
| History | Each change is one row, written in the same transaction as the change. Nothing is deleted |
| Way back | The export has the format of today's ledger, so the present scripts and the present board run on it |

```
 browser (human)       pm (command line, agents)     cron        pool-run.sh, pool-merge.sh
      |                      |  token                 | reads       |  report files
      +-----------+----------+------------------------+             v
                  v                                          ~/.cobaltite/pm/spool
        pm-server (actix-web)  <---------------------------------------+
          |            |                 |
          v            v                 v
       pm.db     events to the     export in the ledger format --> git
          ^      screens
          +-- reads only: agent transcripts, git branches, pool.sh, linked files
```

## 2. Users, runs and permissions

### 2.1 The team

| Thing | What it is | Example | Lives |
| --- | --- | --- | --- |
| Role | What somebody may do and how: permissions here, instructions in `.claude/agents/<role>.md` | `java-engineer` | While the file exists |
| Member (user) | A lasting worker with a name, one role and a record. Made, changed and retired only by the human or the PM | `lin-zhou`, 林舟 · 运行时工程师 | Always |
| Assignment | A user has one duty at one task: `author` or `reviewer` | `su-cheng` writes `T1213-3` | See 2.2 |
| Run | One attendance of a member: agent id of Claude Code, start, end, last activity, tokens. A new agent goes on as the same member | `R0412`, `a5cee3df765e500a6` | Until it ends |
| Work session | Time in which a run worked at a task | 14:54 to 14:56 | From `pm start` to `pm stop` or the hand-over |

Assignee, reviewer, author of a change and author of a comment are always members, or the human. The run is shown only in the history, as a detail. Two rows of kind `system` stand for what no person does: `server` (a state that changes by itself) and `pool` (reports of test runs); they are no members, stand in no list and cannot be named.

**The members stand in `tools/pm/people.toml`:**

```toml
[[person]]
id = "lin-zhou"              # for commands and @; given once, never changed and never given again
name = "林舟"                 # on the screens, with the role behind it: 林舟 · 运行时工程师
role = "runtime-engineer"    # one of roles.toml
good_at = ["mf", "java"]     # optional: ids of 大目标 (epics.toml); goes before "free longest" at the dispatch
active = true                # false: has left; the entry stays. Left out: true
```

- **Checked at load as `workflow.toml` is** (4.1): only as committed on `main`, all faults at once with their line, and a file with a fault changes nothing (`PEOPLE` in `pm wake`). Faults: an unknown word, role or 大目标; an id or a name twice, or an id which is a role or its short name (`coach`, `wbs`), `user`, `server` or `pool`; an id which was there and is missing; a member who leaves or changes his role while he has an assignment; a role with `single = true` which has two active members, and `pm` without one.
- **The page 成员 does the same** (9.8): add, change, retire, bring back, each with a reason, by the human or the PM; `pm person add/set/retire/activate --why "…"` too. For a change in the file the reason is the subject of its commit.
- **Both ways lead to one list, the table `user`.** A load applies only what differs between this version of the file and the one loaded before, so it takes back nothing of the page. After the switch the server writes changes of the page into the file, with the next commit of the export (11.7); until then the page says "还没有写进 people.toml". When file and page changed the same field in between to different values, **the page wins**: the member is left as he is, `PEOPLE` in `pm wake` tells both values, and with the next writing the file gets that of the page. The same value, as after the server wrote it into the file, is no difference. The new text is read again as a load would read it before it is written; a change which the form of the file cannot take is refused at once, with the reason.
- **The server never makes a member.** Without an entry for a role nobody of it can be dispatched. Loading `roles.toml` makes none either, also not for a role with `single = true`.
- **What was there before the first `people.toml`**: the made users `pm`, `wbs` and `coach` become the member of their role, so what `pm` did is 沈砚's, in every table; the history keeps the old word and shows the member. Every other user without an entry is no member: kind `old`, never active, in no list.
- `pm wake` names for a day each member whom a load added or changed, with the commit, since the file can come to `main` with the branch of an agent (`PEOPLE`).

### 2.2 One task at a time

A specialist is in one of four states, which the server works out:

| State | When |
| --- | --- |
| 空闲 free | No assignment |
| 工作中 working | An assignment, and its task is in work, also when it is flagged or was returned |
| 等审查 waiting | It has handed over its task and the review is not finished |
| 已退役 retired | Not active |

When an assignment ends, and its user is free:

| Event | Author | Reviewer |
| --- | --- | --- |
| Task handed over | Stays bound. Of the design hand-overs recorded today 6 in 10 come back, so it is mostly needed again | – |
| Task returned | Stays bound and corrects it | Free. Gets the next round if it is free then, because it knows the points |
| Task passed | Free | Free |
| Task flagged 受阻 | Stays bound, until the PM flags the issue or withdraws the user | Same |
| Issue flagged by the PM, or dropped | Free. When the issue goes on, the same user is taken if it is free | Free |
| An **earlier** task is opened again | Free: there is nothing to write until that task has passed | Free |
| Withdrawn by the PM | Free | Free |

The PM, the WBS planner and the human are not bound to one task. The PM and the WBS planner are not dispatched either: the first registers itself (2.4), the second gets its token by `pm resume wbs --new`. The roles `pm`, `wbs-planner`, `process-coach` and `dispatcher` have one member each; in commands the short name of the role (`pm`, `wbs`, `coach`) means that member.

**The PM assigns** with `pm dispatch T1213-3 --role runtime-engineer`:

1. The server takes a free user of the role: first the one who worked at this task before, then one who worked at this issue, then one who is good at its 大目标, else the one who has been free longest. It leaves out users whom a rule excludes.
2. **If none is free the dispatch is refused** (`nobody_free`) and says who is busy with what. The task stays in 待办; `pm next` and `pm wake` show it apart as "waits for a free 运行时工程师", and among those to dispatch as soon as one is free. Or the PM adds a member: `pm person add wei-lan --name 魏澜 --role runtime-engineer --why "…"`.
3. `--user zhou-mu` names one.
4. The answer has the warnings of 6.2, for example how many reviews of that role wait.

### 2.3 Runs, and going on with a new one

1. The dispatch opens a run for the member and prints a token, once. The PM puts it into the first line of the brief of the agent it starts. The database keeps only the hash.
2. A user has at most one open run. A new run ends the one before, and its token is void. Two agents can therefore never act as the same user.
3. The server finds the run number, which is part of the token, in a message of a transcript under `~/.claude/projects/…/subagents/`, and links the agent id by itself, from that message on; in the first one of a new agent, or in a later one when it goes on with a second issue (`pm dispatch … --agent`, 4.9). `pm run link su-cheng <agent id>` does it by hand. **An agent id belongs to one member for ever**: a link to a second one is refused (`agent_taken`), by hand, by `dispatch --agent` and by a token in a message; the last is told in `pm wake`, and the reports of that agent stay with the first.
4. **Last activity** is the latest of: a call with its token, a write to its transcript.

**How the server knows that an agent has ended.** Claude Code writes `"finished": true` into the file `agent-<id>.meta.json` beside the transcript. A headless session of the conductor (17.5) has no such file: its finished state is that no invocation of it runs now, and its last activity its transcript's mtime; `Agents` holds both kinds in one snapshot (`find` for team and wake, `since` for the board's `working` and `holder`; 17.5). An agent that waits for its review has finished too, exactly like one that is gone; only the task tells them apart:

| Agent | Its task | Meaning | Shown |
| --- | --- | --- | --- |
| Finished | In review, or passed | Normal: it did its work and can be asked again | 等审查 or 空闲 |
| Finished | In work or returned | It stopped before the hand-over, or the return has not been sent to it | `LOST`, `RETURNED` |
| Not finished, quiet for more than `quiet_minutes` (30 by default; `conductor.toml` when the conductor is on, 17.3) | In work | It waits for a long command, or its session was killed. A test run of its issue that waits or runs (6.3) tells that it waits | quiet; `STALE` after more than `stop_minutes` (120 by default), and only without such a run |
| No agent linked 10 minutes after the dispatch | In work | The PM did not start it | `LOST` |

One rule holds for the signs of both kinds: `sign()` in `agents.rs` and the lines of `wake.rs` take the two thresholds from the conductor configuration in force when the conductor is on (defaults 30 and 120, the numbers of this table) and from those defaults when it is off; `STALE` starts at `stop_minutes`, never at `quiet_minutes` (17.7).

So an ended agent does not end the run: the run stays open while the assignment lasts, and the token still holds when the agent is asked again. A session left open is closed at the last activity, never at the time somebody noticed.

**Taking up again**: `pm resume su-cheng` prints the agent id of the open run, for a message. `pm resume su-cheng --new` ends that run and prints a token for a new one, for a new agent: **the same member goes on**, with the same name, assignment and record.

A new run has no memory. Its first command, `pm brief`, tells all it needs, in this order. Points 4 and 7 and the brief of an issue in its six fixed sections (5.1) stand whole, however long; the others have their share of about 80 lines, and `--all` gives them whole:

1. Who it is: user, role, duty; issue, task, round.
2. The brief of the issue and the decisions of the PM. A brief in the six fixed sections (5.1) is shown whole in its sections; an older brief keeps the lines it had, 16 at most until `--all`.
3. "Where it stands": what is committed, what is not, what comes next. Every author keeps this section current.
4. The points of the last return and the common cause, if there is one, whole.
5. Worktree, branch, last commit, number of uncommitted files (read from git now).
6. Claims, number ranges, linked study, design, points and self-check, as paths; the newest report of each task and the files of the last hand-over (4.9), by number.
7. Comments on its issue. **What the user said stands whole, from the first one on, right behind the brief**; of the others the last 5, without the reports of the hook (4.9), from slice 2a on those not read yet.
8. The last 10 lines of its log and its last test runs.

The instructions of the role come from the agent file, which Claude Code loads by itself.

### 2.4 Who a request comes from

| Who | How the server knows | Valid |
| --- | --- | --- |
| Human | The request comes from the page: it has the header `X-PM-Request` and the page's own `Origin`, and no token | Always |
| Specialist | Token of the dispatch, given with each call: `pm -t R0412.k7f3q9wz… log "…"` | Until the run ends |
| PM | Its first command, `pm hello pm`, registers the session as a run of `pm` and prints a token, used in the same way. A PM active in the last 10 minutes is not replaced without `--take-over`, which only the instructions of the PM name | Until the next session registers |
| Reporter and `pool-run.sh` | The token of the program user `pool`, which the server writes at its start into `~/.cobaltite/pm/pool.token`, readable by this account only. It may send samples, requests for a machine and nothing else | Until the next start |
| Anybody | No token: **reading only** | Always |

- A call without `-t` can only read. The command line has no stored token, reads none from a file or a variable (also not that of `pool`), and never sends the header of the page.
- The PM's token stands only in its own session. After a restart it registers again; the history shows each time.
- The server answers only to `Host: 127.0.0.1` or `localhost`, and other pages in the browser cannot send the header `X-PM-Request`. The WebSocket `/api/lsp` (7.9) cannot carry that header, so it also demands `Origin: http://<Host>`: another page cannot open a language session.

- **Only the PM's own session registers.** `tools/pm/hooks/pm-hello.mjs`, a hook of Claude Code before each tool which runs commands (Bash, PowerShell, Monitor), refuses `hello pm` to subagents and to the conductor's sessions (an agent is `agent_id` set, or `PM_CONDUCTOR=1` with `agent_type != "pm"`, 17.6), behind whatever program it stands, also with options between the two words. A trial with a service of its own (`--server`) passes.
- **The hook stops slips, not intent**: a script in a file, an alias or words put together pass it. That is accepted because the service records and tells each session that takes the place of the PM: in the history, for a day as `TAKEOVER` in `pm wake`, and in the answer to the next `hello`, also when the PM was quiet, as it is while it waits for agents.
- The refusal of `hello` sends an agent to its brief, and does not say how a session takes over.

**What this does not protect**: any program under this account can register as the PM, or send what the page sends, and so act as the human; the rules stop mistakes, not intent.

**Agents which test the screens** use a server of their own with test data (`pm-server --test-data`, port 8767, a database in a temporary folder), never the real one: whatever they click there would be an act of the human. The Playwright settings of `tools/pm/web` name only this port.

### 2.5 Joining and retiring

| Case | What happens |
| --- | --- |
| Another member | An entry in `people.toml`, the page 成员 or `pm person add`, with a reason. Never by a dispatch |
| New file in `.claude/agents/` | The role is listed and has no permissions until `roles.toml` names it |
| A role without a member (`ec2-runner`, `dispatcher` now) | Nobody of it is dispatched: `nobody_free`. An entry changes that |
| Built-in agents (`general-purpose`) | Work as a member of the role `helper` |
| Process coach | The one member of the role `process-coach`. The PM dispatches it for the retrospective of a sprint, or when the flow is stuck |
| Screens in TypeScript | Role `web-engineer`, with an agent file of its own; its member is 童画 |
| **Retire** | `pm person retire ye-qing --why "…"`, the page, or `active = false`; only without an assignment. The token is void, the member cannot be assigned or named with @ any more |
| What stays of a retired member | Everything: name, issues, reviews, comments, changes. The name is shown with "已退役" and is never given to another. "Not the own work" still counts what it did |
| Back again | The same member is made active; the history goes on |

### 2.6 Permissions

A role is a set of permissions, in `tools/pm/roles.toml`. The server checks each request against it. "Own" means: the user has the assignment.

| Permission | Human | `pm` | `wbs-planner` | Authors, `merge-tester` | Reviewers | `helper` | `process-coach` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Create issues and tasks, 大目标, estimates, links | yes | yes | yes | no | no | no | improvements (4.6) |
| Drop an issue, flag it, choose its sprint | yes | yes | no | no | no | no | no |
| Move a task | by the roles of its transitions in `workflow.toml` (4.1); the rows below are what is delivered | | | | | | |
| Open a passed task again, without a verdict (4.2) | yes | yes, with a reason | no | no | no | no | no |
| Leave out a task | yes, any, with a reason | only the study of a small issue, before it is begun; none of a delivery | no | no | no | no | no |
| Assign, withdraw, resume; add, change and retire members | yes | yes | no | no | no | no | no |
| Goal and issues of a sprint; end it early | yes | yes | no | no | no | no | no |
| Links of a delivery; its task 推送 | yes | yes | no | links: no; 推送: `merge-tester` | no | no | no |
| Cancel a sprint; change its goal while it runs | yes | only as told by the user | no | no | no | no | no |
| Submit a task | yes | for a user whose agent ended | no | own | no | own | own |
| Pass or return a task | yes | no | no | no | own | no | no |
| Return a passed earlier task (4.2) | yes | no | no | from the own later task | from the own later task | no | no |
| Log, result, time, links | yes | yes | yes | own | own | own | own retrospective |
| Comment; propose an issue in one | yes | yes | yes | yes | yes | yes | yes |
| Ask in a comment (4.6) | – | yes | to `pm` or the user | to `pm` or the user | to `pm` or the user | to `pm` or the user | to `pm` or the user |
| Pass a question on to the user, answer one to `pm`, withdraw one | withdraw | yes | no | no | no | no | no |
| Upload a file; withdraw the own one (4.9) | yes | yes, also for others | yes | own | own | own | own retrospective |
| Edit a comment | own | own | own | own | own | own | own |
| Say whether an improvement helped: the task 验证 | yes | no | no | no | no | no | yes |
| Marks for the priority | yes | yes | yes | no | no | no | no |
| "First" (4.6), answers to questions to the user | yes | only as told by the user | no | no | no | no | no |
| Hold, drain and tidy test machines, take up a problem of theirs, propose a start (6.3) | yes | yes | no | no | no | no | no |
| Prices and the limit of the day | yes | only as told by the user | no | no | no | no | no |
| Exempt an issue from a rule | yes | with a reason; never from "not the own work" | no | no | no | no | no |
| Load types, `workflow.toml`, permission sets, thresholds | yes | what is committed on `main` | no | no | no | no | no |

- Authors: `task-investigator`, `internal-designer`, the engineers with `web-engineer`, `manual-researcher`, `docs-writer`, `integration-designer`, `ec2-runner`. Reviewers: `feasibility-checker`, `design-reviewer`, `rules-reviewer`, `test-reviewer`. The type says which role may do which task, `workflow.toml` which transitions a role may carry out.
- `feasibility-checker` may also write a design, as today.
- `dispatcher` has only the row of the machines, and comments.
- `process-coach` reads everything, as everybody does. It gives out no issues and changes no state, rule, mark or text of others.
- The service user `conductor` (17.2) is not a member: its set `conductor` has `assign`, `comment` and `machines`, and the chat deliveries 16.8 gives it; nothing else.
- What the user says in a chat is entered by the PM with `--told "<words of the user>"`. It is shown as "told to the PM", not as an act of the human.
- Machines are started and ended by the PM with `pool.sh`; the hook refuses `up` and `down` of `pool.sh` and `up`, `down` and `destroy` of `box.sh` to every agent (a subagent or a server-side conductor session, 17.6); `box.sh destroy` asks the user for a session that is not an agent (the PM session or a manual top-level session). Whether the dispatcher may start them is asked of the user.
- **Roles and agents are changed by a commit, members on the screens.** The page 成员 and the role page change who holds a role (`people.toml`, with a reason, by the PM or the human). The label, permissions and agent type of a role in `roles.toml`, and the description, tools, model and instructions in `.claude/agents/<type>.md`, are read-only on the screens and need a commit to `main` (2.7).

### 2.7 Roles and the agents of `.claude/agents`

**A role is one Claude Code agent type of this project.** Every role of `tools/pm/roles.toml` has one agent type: `agent`, or the role name when it is left out. A project agent has the file `.claude/agents/<type>.md`, which Claude Code loads when the PM starts an agent of that type. A built-in agent of Claude Code has no file and is declared `builtin = true`: `helper` is the built-in `general-purpose` now. Members hold roles; a run is an agent of the role's type. The service shows for each role the agent's description, tools, model and skills, who holds the role and who is free.

**One place for each fact:**

| Fact | Truth | Changed by |
| --- | --- | --- |
| A role exists: label, short, `single`/`many`, permission set, agent type (`agent`, `builtin`) | `tools/pm/roles.toml` | commit to `main` |
| Who is a member: id, name, role, good_at, active | `tools/pm/people.toml` | page 成员 or role page, PM commands; the service writes the file and the export commits it (2.1) |
| What the agent is: description, tools, model, skills, instructions | `.claude/agents/<type>.md` | commit to `main` |
| Who works, who is free, who waits | worked out from assignments | – |

- **The source of truth is the committed files on `main`**, not the database: `roles.toml` with `people.toml` for the roles and members, `.claude/agents/<type>.md` for the agents. The database and the screens only show what a load took from `main`.
- **Roles and agent files are read from `main` only**, as templates and words are; a branch or worktree changes nothing until it is merged into `main`. The service reads them at the same moments as the other files of `main`: `server/src/load.rs:42-51` `state()` gives the tree ids of `main:tools/pm` and `main:.claude/agents` (the second `-` when the folder is not on `main`, never a git error), so `look_at_main` (`server/src/lib.rs:232-245`) reloads when either changes; `load::from` (`server/src/load.rs:117-143`) puts `roles.toml` with the top-level `.md` files of `main:.claude/agents` which `agent_files` (`server/src/load.rs:54-80`) lists (none when the folder is absent, no git error; a git fault there is the refusal before any item, C24) into one `load_roles` request. A change of `roles.toml` or `.claude/agents` on a branch or in a worktree changes neither `state()` nor the load until it is on `main`. The database keeps the parsed role rows and the agent metadata as a copy for the screens and the history, as it keeps templates and roles. The service makes no role and writes neither `roles.toml` nor `.claude/agents`.
- **There is no third list.** The role name and its agent type are the join: templates and `workflow.toml` name roles of `roles.toml`; Claude Code is given the agent type. The screens show `.claude/agents` and check it; rules and skills of `.claude` stay shown from git (15.2).
- **Why the files stay with commits**: the permissions and the instructions of an agent are rules changed by review, and Claude Code reads `.claude/agents` from the checkout. The screens assign people to roles; the files say what a role is.
- **Existing differences on `main` (2027-01-01):** see the table below; the only drift is `helper` ↔ built-in `general-purpose`.

**`roles.toml`.** A role has two optional keys beside `label`, `short`, `set`, `single` and `many`:

```toml
helper = { label = "助手", short = "helper", set = "helper", agent = "general-purpose", builtin = true }
```

- `agent` is the type given to Claude Code's Agent tool; left out, the effective type is the role name. Small letters, digits and dashes only: a value that is empty or only spaces is `agent is empty`; any other character is `agent <value> has a character other than small letters, digits and dashes` (the fault table below).
- `builtin = true`: the type is built into Claude Code and no file `.claude/agents/<type>.md` is expected. The built-in types of Claude Code which this service knows are `general-purpose` now; `builtin = true` with another type is a fault. A role whose effective type is a built-in must say `builtin = true`: without it, that is a fault. And a file `.claude/agents/<built-in>.md` is always a fault, whether or not a role says `builtin = true` and whatever role it belongs to, because it would shadow the built-in.
- **Which role an agent is** follows from this file: one map from Claude Code's agent type to the role id, `Roles::role_of_agent` over the loaded roles (the newest good setting `roles`). Every reader uses this map and none has its own copy:
  - `core/src/agents.rs:215-218` (`Agents::since`: `agentType` of a transcript's `meta.json`, for who is at work);
  - `core/src/ledger/apply.rs:421-432` (`role_of_agent` of the old ledger: the head `role` of the usage file of an agent);
  - `core/src/reports.rs:304-376` (`cost` by role: `Roles::of` at 305, `role_of_agent` at 314; groups each usage file under the role the map gives for its `role`, labels from the `role` table at 360-376);
  - `web/src/cost.tsx:152` (its special case `general-purpose` → 没有指定角色 is removed; the label is the role's label);
  - `recorders/usage.py:86` keeps writing the raw `agentType` as `role` of the usage file; the map is applied when the file is read.
  An agent type which is no role keeps its word as before. Cost by role reads 助手 for old `general-purpose` records instead of 没有指定角色.

**Reading an agent file.** The frontmatter is line 1 `---` to the next `---` at column 0; another line 1 or no closing `---` at column 0 is `no frontmatter`, the only fault of that file. The body after the closing `---` is not read by the service and is shown by the file view (15.2). Lines end at LF or CRLF; a trailing CR is dropped. Inside the frontmatter keys stand at column 0 as `key: value`, the key up to the first colon; a line at column 0 which is not so (a bare word, `- item`, a line with no colon or with an empty key) is the fault `not key: value` at its line. Blank lines and lines beginning with `#` are ignored. A key given again is the fault `<key> is given twice` at the line of the second: the first value stands and the second block is read and dropped. The block of a key is the lines directly after it which begin with a space or a tab (blank lines between them allowed); it ends at the next non-blank line at column 0, also a `#` line, or at the closing `---`. An indented line before any key is `not key: value`. Keys the service does not know are left alone with their blocks; the block of a key which is read is read as below.

- A scalar is plain (trimmed) or quoted, `"…"` or `'…'` (the quotes are not part of the value). In double quotes `\\` gives `\` and `\"` gives `"`; in single quotes `''` gives `'`; no other escape. A quoted scalar is one item; a plain scalar with commas is a comma list (`Read, Grep`); an inline list `[a, b]` is a list; a block list is one `- item` line per item in the block below the key (trimmed; `-` alone or `-` with only spaces after it is an empty item). `[]` is the empty list `[]`, not absent; spaces between the brackets make no item, so `[ ]` is the empty list too.
- Five keys are read:

| Key | Shown as | Required | Absent | `[]` |
| --- | --- | --- | --- | --- |
| `name` | the agent type | yes, equals the file name without `.md` | fault | – |
| `description` | 说明 | yes, not empty | fault | – |
| `tools` | 工具 | no | all tools (`null`): the agent inherits every tool | no tools |
| `model` | 模型 | no | default (`null`): the model of the session | – |
| `skills` | 技能 | no | none (`[]`) | none (`[]`) |

- A key with nothing after the colon and no block below it (`tools:` alone) is a fault (`has no value`), not absent. A block below `name`, `description` or `model` is `is not a single value`; below `tools` or `skills` a block of `- item` lines is a list and any other line in it is `is not a list`. A value that is empty or only spaces (before or after quoting) is `name is empty` or `description is empty`. A required key which is absent has no line; one which is present but bad has its key's line.
- A value which the reader cannot read for one of these keys is a fault at the line of its key: `has no closing quote`, `has no closing bracket` (an inline list), `has an empty item` (a comma list, inline list or block list with an empty entry), `is not a single value` (a list given for `name`, `description` or `model`), `is not a list` (a nested map or block given for `tools` or `skills`).

**Checked at load, as a whole.** `roles.toml` is read first by `Roles::parse` (`core/src/permissions.rs:83-104`); a fault there is the whole refusal, with today's words and no line, and its `details` is empty: invalid TOML (`roles.toml: {e}`; this includes an unknown key and a wrong type such as `agent = 3` or `builtin = "yes"`, since `Role` has `deny_unknown_fields`), a `set` which is not declared (`roles.toml: the set <set> of <role> is not there.`) and a `short` which is not small letters and digits (`roles.toml: short of <role> has only small letters and digits: it begins the ids of users.`). The checks run for each role by name, its `set` then its `short` (`core/src/permissions.rs:85-101`), and the first fault is returned; no role-table and no agent-file check runs, and nothing is written.

When `roles.toml` reads, the load takes the top-level `.claude/agents/*.md` of `main` with it; another file or a folder there is ignored (`notes.txt`, `README`, `sub/foo.md` are no agents). Either both sets fit and both are loaded, or neither is: the roles and agent metadata before stay in force. All differences of this check are given at once. A fault about the file as a whole (`no frontmatter`, `this agent belongs to no role in roles.toml`, `shadows the built-in …`) and a missing key (`name is missing`, `description is missing`) have the path and no line; the role of the `role` table which `roles.toml` leaves out has no line either; every other fault has the 1-based line of its key or of the role's entry in `roles.toml` (the line of `<name> = {…` or of the `[role.<name>]` header). Each detail line is exactly one of:

| Fault | Detail line |
| --- | --- |
| A role has no agent file | `tools/pm/roles.toml line 57: runtime-engineer runs as runtime-engineer, but .claude/agents/runtime-engineer.md is not there` |
| An agent file has no role | `.claude/agents/foo.md: this agent belongs to no role in roles.toml` |
| `name` absent | `.claude/agents/foo.md: name is missing` |
| `name` empty | `.claude/agents/foo.md line 2: name is empty` |
| `name` is another word | `.claude/agents/runtime-engineer.md line 2: name is other, the file is runtime-engineer.md` |
| `description` absent | `.claude/agents/foo.md: description is missing` |
| `description` empty | `.claude/agents/foo.md line 3: description is empty` |
| No frontmatter | `.claude/agents/foo.md: no frontmatter` |
| A column-0 line that is not `key: value` | `.claude/agents/foo.md line 5: not key: value` |
| A key given twice | `.claude/agents/foo.md line 6: tools is given twice` |
| A key has no value | `.claude/agents/foo.md line 6: tools has no value` |
| A value cannot be read | `.claude/agents/foo.md line 4: description has no closing quote`; `.claude/agents/foo.md line 6: tools has no closing bracket`; `.claude/agents/foo.md line 6: tools has an empty item`; `.claude/agents/foo.md line 5: model is not a single value`; `.claude/agents/foo.md line 6: tools is not a list` |
| `builtin = true` with a type that is no Claude Code built-in | `tools/pm/roles.toml line 69: general-purpose-x is not a built-in agent type of Claude Code (only general-purpose)` |
| A built-in type without `builtin = true` | `tools/pm/roles.toml line 69: general-purpose is a built-in agent type of Claude Code: write builtin = true` |
| A file of a built-in type | `.claude/agents/general-purpose.md: shadows the built-in general-purpose` |
| Two roles with one agent type | `tools/pm/roles.toml line 71: b runs as x, which a already runs as at line 70` (made roles `a` and `b` below `helper`) |
| `agent` empty | `tools/pm/roles.toml line 57: agent is empty` |
| `agent` with another character than small letters, digits and dashes | `tools/pm/roles.toml line 57: agent a_b has a character other than small letters, digits and dashes` |
| A role of the `role` table is missing from `roles.toml` | `roles.toml: the role runtime-engineer is missing. It has users or a history: leave it in, and retire them.` |

- **One mistake, one line.** Which faults suppress which others:
  - A role whose `agent` is empty or has a bad character gets that line only: no built-in fault, no `runs as` line and no missing-file line for it. Its effective type is the string as written (empty, or the bad word), so a file named after the role belongs to no role unless some role's effective type is that same string (C5).
  - A role with `builtin = true` and a type that is no built-in gets that line only: it expects no file and is not counted as a role of a type; a file whose name is that type belongs to it (its frontmatter is checked), since it is its effective type.
  - A built-in type without `builtin = true` gets that line and no missing-file line (a built-in expects no file); it is counted as a role of that type.
  - For every role after the first one (by entry line in `roles.toml`) which has the same valid effective type, the `runs as` line names **the first** role of that type and its line, not the one before. A role with `builtin = true` and an unknown type is not counted. A missing file is told once for each non-built-in type which a role without `builtin = true` expects, as the first such role (by entry line); so with two or three roles on one type whose file is absent, there is that one missing-file line and one `runs as` line for each later role.
  - `no frontmatter` is the only line of that file; otherwise its frontmatter faults all stand beside the lines below.
  - A file of a built-in type gets `shadows the built-in …` and never `belongs to no role`, also when no role has that type.
  - `belongs to no role` is not written for a file whose name without `.md` is a role of the `role` table which `roles.toml` leaves out (its frontmatter faults still stand); `former` is no such role: it is removed without a fault, and a file `former.md` belongs to no role.
  - A file belongs to a role when its name without `.md` equals the effective type (`agent`, else the role's name) of some role in `roles.toml`, valid or not.

- The differences are sorted by their whole text, path and line prefix included, in byte order (Rust `String` order), and equal lines stand once: every `.claude/agents/…` line first, then `roles.toml: …`, then `tools/pm/roles.toml …`; a line number is compared as text too (`line 10` before `line 2`). `message` is the first; `details` is all of them, also when there is only one. The refusal is `bad_request` (400).
- **A role is never removed.** Every role ever loaded stays in the `role` table: the removal check compares the `role` table with `roles.toml` in `permissions::load` (`core/src/permissions.rs:420-426`; refused at `core/src/permissions.rs:427-445` with `agents: None` and in `core/src/roles_check.rs:37-41` with files), and `roles_of` (`core/src/permissions.rs:387-397`) lets good ones load when the stored roles cannot be read, so leaving a role out of `roles.toml`, with its file still there or without it, is always the fault above, also with `agents: None`; nothing asks whether a member holds it. The words are what that refusal says today. `former` is the old name of no role: `without_former` (`core/src/permissions.rs:402-412`) removes it and its users become kind `old` as today, and it is no fault.
- **A good load** writes the role rows and, for each agent file, its `agent` row (name = type, path, description, tools, model, skills) in one `load_roles` change; rows of types no longer among the files are removed; a built-in has no `agent` row (the repository's files give 21 roles and 20 agent rows).
- **Where it is told**: `roles_fault` is one text: the detail lines of the refusal joined with `"; "` in their sorted order (`details.join("; ")`; for a fault of `Roles::parse` its one line), so it begins with `message`. `pm wake` shows it as kind `AGENTS`, until a good load: the line has `item` and `key` empty, `since` null and `text` = `roles_fault` exactly. `AGENTS` stands in `core/src/wake.rs` `KINDS` right before `TYPES` (after `SEARCH`; 40 kinds after 6.1a); `AGENT` stays for the `agent_taken` message of `link_agents` (`server/src/lib.rs:281`). The TOML fault of `roles.toml` which `server/tests/http.rs` `main_moves` commits (`[set.x]`, `role` missing) is `AGENTS` now instead of `TYPES`. `pm template load` prints `message` on stderr, then each other detail on its own line with two leading spaces (`  {detail}`), and ends with 1; with `--json` the refusal JSON stands on stdout; nothing of the roles and agent files item is stored. The same text is `head.roles_fault` (`Option<String>`) in every answer with a `head` (7.6, 7.10; `api/src/board.rs` `Head`, `core/src/board.rs` `Around` and `Head`, `web/src/api/types.ts`, `web/src/test/fixture.ts`), read from `own` as `workflow_fault` is (`server/src/board.rs`); `server/src/board.rs` `tag()` hashes `roles_fault` beside `workflow_fault`, so a 304 never hides a drift or its clearing. The screens show it on top as `workflow_fault` is (9.8).
- **One request for both**: `load_roles` carries `text` and `agents: Option<Vec<AgentFile>>`; an `AgentFile` is `{path, text}`. `Some(files)` checks roles and files together and writes both. `Some([])` — a `main` without `.claude/agents` or without a `.md` file there — refuses every role that is not built-in (`A role has no agent file`). `None` gives no agent files and skips the check of the roles' agent types and the agent files: no `agent` empty or bad character, no built-in rule, no duplicate agent type, no missing-file line and no `.claude/agents` line is looked for, and no `agent` row is written or removed. `Roles::parse` and the role-table removal check still run with `None`: a fault of `Roles::parse` refuses with its one line and empty `details`, leaving a role out of `roles.toml` refuses with the detail of C7, and `former` is removed without a fault; a good load writes the role rows from `roles.toml`. `None` is for a load of `roles.toml` alone (the tests of `pm-core`), while the server (`server/src/load.rs from`) always gives `Some`. The test repositories which copy `roles.toml` copy `.claude/agents/` too.
- **History and old data**: replay (`core/src/history.rs:38-64`, `core/src/rows.rs:135-185`) writes the rows of `change.fields`; it never repeats a request (`Request` is `Serialize` only). An old `load_roles` change has its `role` and `setting` rows and no `agent` rows. The migration (`core/src/schema.rs`) adds `role.agent TEXT` (null: the role's name) and `role.builtin INTEGER NOT NULL DEFAULT 0`; a migrated or replayed database therefore has the roles of before with `agent` null, `builtin` 0 and no `agent` rows until the next load of `main` fills them. No check runs for old data.
- **Checked before a merge as well**: a test of `pm-core` runs the same check over the repository's own `roles.toml` and `.claude/agents/*.md`, so a branch which adds or removes one of them without the other fails `cargo test -p pm-core` (12).

**Existing differences on `main` (2027-01-01):**

| Difference | Meaning | Handled by |
| --- | --- | --- |
| `helper` has no `.claude/agents/helper.md`; two members hold it | It is the Claude Code built-in `general-purpose`; agents started so have `agentType` `general-purpose` | `helper = { …, agent = "general-purpose", builtin = true }` in `roles.toml`; the map is read from the roles |
| The other 20 roles each have `.claude/agents/<role>.md` with `name` = role, among them `ec2-runner` and `dispatcher` | Fits; no file without a role | – |
| `ec2-runner` and `dispatcher` have no member in `people.toml` | Not a drift: a role without a member is allowed and nobody is dispatched as it | Shown as 还没有成员 with 添加 and the agent's details |
| `pm.md` has no `tools` and no `skills`; no agent file has `model` | Absent means all tools, no skills, default model | Shown as 全部工具, 无, 默认 |
| Built-in types in transcripts (`Explore`, `claude`, `fork`, `web-fetch`) have no file and no role | Agents of Claude Code itself, not roles of the team | Not a difference; no role is made |
| All 43 members of `tools/pm/people.toml` hold a role of `roles.toml` | `people.toml` names `pei-ning` and `lu-qing` (task-investigator), `qiao-an` (procobol-engineer), `tao-ran` (feasibility-checker), `lin-shu` (internal-designer), `bai-lu` (design-reviewer), `wen-xi` and `shen-qing` | – |

**Who changes what:**

| Change | On the screens | Needs a commit to `main` |
| --- | --- | --- |
| Add a member, change name/role/good_at, retire, bring back | 成员, role page, member page, with a reason; PM or human (`Assign`) | –; the service writes `people.toml` (2.1) |
| Add a member of a role | role page, the role chosen | – |
| Role label, `short`, `single`/`many`, permission set, agent type | read-only, with the path of `roles.toml` | `tools/pm/roles.toml` |
| Description, tools, model, skills, instructions of an agent | read-only, with a link to the file | `.claude/agents/<type>.md` |
| A new role | – | Both files in one commit: the role in `tools/pm/roles.toml` and `.claude/agents/<type>.md` (or `builtin = true`) |
| Retire a role | – | Never: a role is not removed; leaving it out of `roles.toml` is a fault of the load (above). Withdraw its members instead (2.1) |

**Cases** (in the tests of 12, `pm-core`, server and screens):

| # | Case | Expected |
| --- | --- | --- |
| C1 | The repository's own set: `roles.toml` with `helper` built-in and the 20 agent files | Loads: 21 roles, 20 agent rows; `helper` agent `{type: general-purpose, builtin: true, path: null, description: null, tools: null, model: null, skills: []}`; `pm` has `tools: null` and `skills: []` |
| C2 | A role without its file, e.g. `runtime-engineer.md` absent | 400 `bad_request`; `message` and the only detail are `tools/pm/roles.toml line N: runtime-engineer runs as runtime-engineer, but .claude/agents/runtime-engineer.md is not there`; roles and agents before stay; `AGENTS` in wake; `head.roles_fault` set |
| C3 | An extra file `.claude/agents/foo.md` with good frontmatter and no role | Refused with `.claude/agents/foo.md: this agent belongs to no role in roles.toml` (no line); nothing changed |
| C4 | `name` another word, empty or absent; `description` empty or absent; no frontmatter | Each refused with the exact detail line of the table; a missing key and `no frontmatter` have no line, the others the key's line; nothing changed |
| C5 | The built-in rules and a bad `agent`, each alone on the repository's set | `helper` with `agent = "general-purpose"` and no `builtin`: one detail `tools/pm/roles.toml line 69: general-purpose is a built-in agent type of Claude Code: write builtin = true` (no missing-file line). `helper` with `builtin = true` and `agent = "general-purpose-x"`: one detail `tools/pm/roles.toml line 69: general-purpose-x is not a built-in agent type of Claude Code (only general-purpose)`. `helper` with `builtin = true` and a good file `.claude/agents/general-purpose.md` added: one detail `.claude/agents/general-purpose.md: shadows the built-in general-purpose` (no `belongs to no role`). `runtime-engineer` with `agent = ""` or `agent = "   "`: with its file there, details `.claude/agents/runtime-engineer.md: this agent belongs to no role in roles.toml` and `tools/pm/roles.toml line 57: agent is empty` (`message` the file line); with that file absent, only the `agent is empty` line. `runtime-engineer` with `agent = "runtime_engineer"`: the same two details, the roles.toml line `tools/pm/roles.toml line 57: agent runtime_engineer has a character other than small letters, digits and dashes`; with the file absent, only that line. Nothing changed |
| C6 | Two or more roles with one agent type | With `.claude/agents/x.md` there: one detail `tools/pm/roles.toml line M: b runs as x, which a already runs as at line L` for each role after the first (by entry line in `roles.toml`), naming the first `a`; with `x.md` absent also `tools/pm/roles.toml line L: a runs as x, but .claude/agents/x.md is not there`, once; a third role `c` on `x` names `a` too; two roles both `general-purpose` with `builtin = true`: the second gets the `runs as` line and no missing-file line |
| C7 | A role of the `role` table left out of `roles.toml`, with its agent file or without it | One detail `roles.toml: the role <name> is missing. It has users or a history: leave it in, and retire them.` (no line, whatever its members); when its file `.claude/agents/<name>.md` remains no `belongs to no role` line joins (its frontmatter faults, if any, still stand); roles and agents before stay; `AGENTS` in wake; `head.roles_fault` set; the `former` row is removed without a fault, and a file `former.md` belongs to no role |
| C8 | All faults at once, in roles.toml and in several agent files | One refusal; `details` has every detail line once, sorted by its whole text in byte order (`.claude/agents/…` before `roles.toml:` before `tools/pm/roles.toml …`); `message` is the first; roles and agents before stay; a TOML, `set` or `short` fault of `roles.toml` is that one line alone (`details` empty) and no agent-file check runs |
| C9 | A good set after a refused one | Loads; `AGENTS` and `roles_fault` gone; one `load_roles` change |
| C10 | Only an agent file changed on `main` (description, tools, model, skills), `roles.toml` the same | `state()` changes; one reload; one `load_roles` change; the agent row and both API answers show the new text; the history has the row before and after |
| C11 | A branch or worktree changes `.claude/agents` or `roles.toml`, not merged to `main` | Nothing reloads: `state()` and the loaded roles and agents are as before; `head.roles_fault` unchanged |
| C12 | `If-None-Match` with the tag of before, while `head.roles_fault` appears or clears | 200 with the new `head.roles_fault`, never 304; `tag()` changes with `roles_fault` |
| C13 | Frontmatter forms and edge values: comma list, inline list `[a, b]`, block list; quoted and plain scalar; `\\`, `\"` and `''`; CRLF; unknown key and its block; `tools: []` (no tools) against absent `tools` (null); `description: ""` and `name: "  "`; `model: [a]`; `tools:` alone; `tools: Read, `; a column-0 bare word or `- item`; a key twice; a block of a non-list under `tools`; an indented line before any key | Parsed as the table says; `[]` and `[ ]` are `[]`, absent is null, a repeated key keeps the first and is `is given twice`; `not key: value` at its line; an unknown key's block ends at the next non-blank column-0 line or the closing `---`; each unreadable value is the fault of its key's line |
| C14 | `GET /api/people` and `GET /api/roles/<role>` | Every role carries `agent`; a built-in or a migrated role without an `agent` row carries `type` from the role, `builtin` from the role, `path`, `description`, `tools`, `model` null and `skills` `[]`; the role page has its members with state (free, working, waiting, retired), free first; unknown role 404; `GET /api/people?role=…&free=1` unchanged; in mirror mode active members carry `state: null` and `since: null` as `/api/people` does, `free` is empty and the order is that of `/api/people` |
| C15 | `GET /api/users`, `pm person show <id>`, `pm team` | Every user has `role_agent` and `role_builtin` beside `role` and `role_label`; a user with no loaded role (human, `server`, `pool`) has `role_agent: null` and `role_builtin: false`; `pm person show` prints `  agent <type>` right after the first line (before `  <task> …`, `  run …`, `  retired …`), `  agent <type>（内置）` for a built-in, and no agent line when `role_agent` is null; `pm team` is unchanged and shows no type |
| C16 | Screens: 成员, role page `/role/<role>`, member page, drift banner | Role heading on 成员: label · agent type (（内置） for a built-in), counts 空闲/工作中/等评审, first line of the description when there is one, 看角色; 工具 and 模型 are on the role page; role page: 说明, 工具, 模型, 技能, link to the file view, read-only, 添加成员 with the role chosen, free members first; built-in helper shows 内置 general-purpose; `ec2-runner` and `dispatcher` show 还没有成员 with the agent's details; member page links to the role page and shows the agent type; `head.roles_fault` shown at the top as `workflow_fault` is: a line right under the workflow.toml banner with `roles.toml 或 .claude/agents 有错，上一版继续有效：{head.roles_fault}`; in mirror mode the role page shows `N 人` without the three counts, the sentence `台账里只有角色，没有成员的名字。谁在做什么，切换后按成员显示。`, members without state mark or age, and 添加成员 grey with `现在以台账文件为准，切换后可用` |
| C17 | Change a member's role on the screen; add a member from the role page | `people.toml` written with the reason (2.1); the member moves and the free counts change; no screen edits a role's definition or an agent file |
| C18 | The check over the repository's own files in `cargo test -p pm-core` | Passes on the checkout; fails on a copy with one agent file removed or an extra one added, or with a role left out of `roles.toml` (the same function as the load) |
| C19 | History and old data | Replay with a new `load_roles` (with `agents`) gives the same `role` and `agent` rows; an old `load_roles` change holds only `role` and `setting` rows, no `agent` rows, and replays without a check; a migrated database has the roles of before with `agent` null (read as the role name), `builtin = 0`, no `agent` rows, and `GET /api/people` shows them as C14 says until the next load of `main` |
| C20 | Agent type to role | A transcript or usage record with `agentType: "general-purpose"` is role `helper` by the loaded roles; a made role with `agent = "x"` maps `x` to it; a type of no role keeps its word; cost by role reads 助手 for old `general-purpose` records, never 没有指定角色 |
| C21 | `load_roles` with `agents: None`, and with `agents: Some([])` | `None`: `Roles::parse` and the role-table removal check run (a bad TOML, `set` or `short` refuses with its one line and empty `details` as C8; a role of the `role` table left out of `roles.toml` refuses as C7; `former` is removed without a fault); the check of the roles' agent types and the agent files is skipped (no `agent` empty or bad character, built-in rule, duplicate-type, missing-file or `.claude/agents` line is looked for); the role rows are written from `roles.toml`, and no `agent` row is written or removed. `Some([])`: every non-built-in role is refused with `A role has no agent file`; at least one fault |
| C22 | `POST /api/templates/load` with a roles drift beside good words and templates; several items faulty | Roles and agent rows stay as before; words and templates of the same `main` still load (their `load_words` and `load_template` rows); answer 400 with the roles differences in `details`; `AGENTS` in wake; `head.roles_fault` set. With several items faulty (their files all read from `main`) the answer is the first fault in the order roles and agent files, words, templates, workflow, epics, people, with its own `message` and `details`; each fault stands in wake under its kind (`AGENTS`, `TYPES`, `WORKFLOW`, `EPICS`, `PEOPLE`); `head.roles_fault` is the `AGENTS` text |
| C23 | `pm template load` with a drift; with a good set | Drift: exit 1, stderr is the `message` line and then each other detail on its own line with two leading spaces, nothing of the roles and agent files item stored; with `--json` the refusal JSON on stdout. Good: exit 0, prints `from main: roles, private-words, …` |
| C24 | `tools/pm/machines.toml` faulty on `main` (bad TOML, or a size with 0 cores); or a file of `main` reads from git with a fault | `Service::load` reads `tools/pm/machines.toml` first (`load::limits`) and `load::from` reads `roles.toml`, `private-words.txt` and the template texts with `?`: such a fault (`machines.toml: {e}`, `machines.toml: a size has cores and places.`, or `git … in …: …`) is the whole answer before any item; nothing loads (roles, agent rows, words and templates before stay), wake and `head.roles_fault` unchanged. A git fault while `load::workflow`, `load::epics` or `load::people` reads its file returns after the items before it were sent, as today (they stay loaded) |
| C25 | Look-alikes in `.claude/agents`: a file `notes.txt`, a file `README`, a folder `sub/` with `foo.md` in it | Ignored, no fault; only top-level `.md` files are agents; the repository's set loads as C1 |

## 3. Data model

### 3.1 Ids

| Id | For | Given by |
| --- | --- | --- |
| `T####` | Issue; numbers go on from the ledger | Server, in the transaction that creates it, so no number is taken twice |
| `B###` | Issue of the type `delivery`: the type says that its ids begin with B (`prefix`), so branches, folders and old texts go on naming it | Server |
| `T####-n`, `B###-n` | Task of an issue; `n` belongs to its kind of work (3.2) | Server |
| Date, `2027-01-01` | Sprint, by the day it starts | Server |
| `#n` | Comment, by the number of its entry | Server |
| `R####`, `D####`, `K####` | Run; file (4.9); knowledge page (15) | Server |

`T1268-2`, `T1268.2` and `T1268 design` name the same task in every command; the first is what is written and shown, and only this one becomes a link in a text, **and only where such a task exists**: the ledger has about 80 places such as `T0824-3` which mean a part or a point of something else. `t1268-2` in small letters is a branch.

**大目标** (epic) is a field of an issue, one of the list in `tools/pm/epics.toml`: Micro Focus, Pro*COBOL, AI 开发 COBOL, Java, 工具, 其他方言. The same file has the first assignment of the issues of the ledger, by number. An issue which is not in it has none, and the page says so.

### 3.2 One tree for all work

**An issue is what is to be reached; a task is one piece of work at it.** An issue (`T1268`) has an **owner**, the member accountable for it (the PM by default; 6.1a), and below it one task for each kind of work: 调查, 设计, 实装, 测试, or those of its type (section 5). Each task has a number, an assignee (set by `pm dispatch`; 6.1a), hours and a state of its own. There are no steps.

```
T0918 threads, XML, JVM                   issue
├─ T0918-1 调查                           task
└─ T0918-2 报告                           task
   └─ T1290 threads, slice 1              issue, cut in that task
      ├─ T1290-1 调查
      └─ T1290-2 设计 …
```

- Issues, tasks and sprints are rows of one table `item`; a task has its issue as parent, and an issue may have the task in which it was cut.
- **The ids stay what they are.** `T1268` in docs, branches and commits goes on naming the issue. `T1268-2` is its 设计, today and at each import: the number belongs to the kind of work, not to the order in which tasks came.

| Type | -1 | -2 | -3 | -4 | -5 |
| --- | --- | --- | --- | --- | --- |
| `software` | 调查 study | 设计 design | 实装 code | 测试 unit | |
| `tool` | 设计 design | 实装 code | 测试 test | | |
| `docs` | 研究 research | 撰写 write | 审校 review | | |
| `ops` | 计划 plan | 执行 do | 验证 verify | | |
| `audit` | 调查 study | 报告 report | | | |
| `delivery` | 集成用例 itdesign | 合并 merge | 集成测试 it | 文档检查 docscheck | 推送 push |
| `sprint`, the end of a sprint | 报告 result | 回顾 retro | | | |

- The number stands in the type (`number = 2`) and is never given to another kind. A further task of an issue, such as a second part of the code, gets the next free number from 6 on; it is made in the service, the import makes none.

**The state of an issue is worked out from its tasks**; nobody sets it, but for the decision of the PM to drop it:

| The first which holds | State of the issue |
| --- | --- |
| The PM dropped it | 不做 |
| Every task is done | 完成; see below for what is not pushed |
| A task is of the category `doing`, `review` or `done` | 进行中 |
| – | 待办 |

A task which was left out (`out`) does not count. The rules ask for the category of a state (4.1), not for its name, so a new state changes nothing here. An issue has no 评审中: that is a state of a task. **Issues cut from a task** hold back that task (`parts_done` at its hand-over), and only through it the issue.

**Done and not pushed.** An issue whose type ends with a push has a time `pushed`, empty until the 推送 of the delivery which carries it. One line of `workflow.toml` says what it is until then:

| `[issue] done_before_push` | Every task done, not pushed | After the push |
| --- | --- | --- |
| `true`, as the user decided | 完成, and its page and its row in a list say **未推送** | 完成 |
| `false` | 待推送, of the category `doing`, a state of the issue alone; the board of tasks has no column for it | 完成 |

What follows from the push does not hang on this line: a dependency on such an issue is over with the push; how many are 未推送 stays a figure in the head of the board; the export writes `ready-to-merge` or `merged`. A sprint and the burn chart count what is 完成 by the line.

**受阻 is a flag, not a state**: at a task or at an issue, with reason, for whom or what, and since when (4.1). A flagged card stays in its column. **The flag of an issue shows on the cards of all its tasks which are not done**, with its reason and "事项受阻"; that of a task on its own card.

### 3.2a Issue, task, comment or link

There are no other kinds of work items. Where a section still has a concept of its own, this table holds:

| Before | Now |
| --- | --- |
| Step | A **task**, by its kind of work |
| Delivery | An **issue** of the type `delivery`, with links 包含 (4.5) |
| Finding `F####` | A line of `found.md`, which stays a list. **When the PM judges a line it becomes an issue**, with a link 发现于 (`found_in`) to the task in which it was seen, or it is struck out with a reason. Met again: one more such link; two of them make it first class. Its class follows from its points. Authors and reviewers propose one as a **comment** at their task; only the PM makes the issue. Nothing of `found.md` is imported |
| Question `Q####` | A **comment** which asks: `asks = user` or `pm`, with options and recommendation, at the issue it is about. The answer is a comment which answers it; without one it is open. "等您处理" lists the open ones which ask the user and which the PM passed on. A flag waits for a comment by its number, `#5120` |
| Proposal of the coach `P####` | An **issue** of the type `ops` with the label 改进: 计划 says what was seen and what to change, 执行 changes it, 验证 looks at the figure on its date (`due`). Refused: 不做 with a reason |
| Report and retrospective of a sprint | An **issue** of the type `sprint`, "Sprint 01-01 收尾", with the tasks 报告 and 回顾, made by the server when the sprint ends. The sprint itself has no tasks |
| Group of the WBS | 大目标, a field of the issue (3.1) |
| Dependency, order, related | **Links** between issues |

**What stays by itself**, since it is no work: the sprint (a time with a goal), files, pages, test runs, machines, runs of agents, the history.

### 3.3 Tables

Times are UTC seconds, shown in the zone of the machine. `version` counts the changes of a row (section 7.4).

| Table | Main fields | Notes |
| --- | --- | --- |
| `role` | name, label, short, single, permission set, agent, builtin | `short` begins the ids of its users, `single`: one worker without a letter. `agent`: the Claude Code agent type (null: the name), `builtin`: 1 for a built-in type (2.7). From `roles.toml`. Rows of before the columns get `agent` null and `builtin` 0 by the migration (2.7) |
| `agent` | name (the agent type), path, description, tools (JSON list; null: all), model (null: default), skills (JSON list) | The metadata read from `.claude/agents/<name>.md` of `main`; a copy for the screens and the history, never edited here (2.7). None for a built-in or a role not loaded from files yet (2.7, 7.10) |
| `user` | id, kind (human, agent, system, old), name, role, good_at, active, version, created, retired, reason | The members are of kind `agent`. `old`: a role in an old issue (11.2), no member: in no list, not to be named or dispatched |
| `run` | id, user, agent_id, token_hash, started, last_activity, ended, end_reason | At most one open run for a user |
| `item` | id, kind (issue, task, sprint), parent, position, title, short (Chinese), state, version, field_versions | All kinds of work. The state of a task is an id of `workflow.toml`, so the table has no list of them; that of an issue is worked out at each change of a task and stored, so that it can be searched. `field_versions`: for each field the version and the change in which it was set last (7.4) |
| `issue` | item, epic, labels, due, wait_reason (first class, 4.6), pushed, dropped (when, why), template, template_version, role_wanted, owner (member id; null: the PM; 6.1a), priority, priority_told (the words of the user who named it), first (words of the user), small, size, estimate_raw_h, estimate_h, estimate_low_h, estimate_high_h, imported_min, sprint, joined_commit, worktree, branch, started, finished | One for each item of kind issue. Its type is the template. The migration at the next free number (0010 after main's 0009) adds `owner` (TEXT, null: the member of role `pm`) |
| `task` | item, kind (the key in the type), number, returned, estimate_h, submitted_by, commit, left_out_reason, begun, ended, source (gates, agent, exception, pushed, service, none), summary (of the last hand-over) | One for each item of kind task |
| `assignment` | user, task, duty, since, until, end_reason | At most one open author for a task; at most one open assignment for a specialist |
| `session` | user, run, task, from, to, minutes, source | Working time |
| `issue_link` | from, to, kind (`contains`, `waits_for`, `after`, `part_of`, `found_in`, `relates`), planned, since, until, reason, by | **All links between issues.** `contains` 包含: a delivery and what it carries (4.5). `waits_for` 等待: must be done before (was `finish`). `after`: same files, one after the other; it lifts no refusal (was `order`). `part_of`: cut from it, `found_in` 发现于: seen there; both may name a task. Shown at both ends. An ended link stays, with its reason. No circle in `waits_for` |
| `claim` | task, path pattern | |
| `section` | item, position, name, text, version, changed | Long Markdown: 3.4. The key is item and position, since an old task has a heading twice (11.3). `changed`: number of its last change |
| `entry` | number, item, at, user, run, kind (log, comment, report), text, version, edited, withdrawn, answers, file, asks (`user`, `pm`), options, recommendation, passed_on | Short dated texts (4.7). `answers` is the comment it replies to, `file` the report which a hook laid down with it (4.9). Earlier texts of a comment are in `change` |
| `mention` | entry, user or role or item, given_to, by, read_at | One row for each name in a comment; `given_to`: the member to whom the PM gave one of a role. Empty again when the comment is edited |
| `review` | number, kind (`task`, `first`), item, delivery (of a line of `returns.tsv`), round, user, verdict, text, fault_task, fault, cause, at, summary | Each pass and each return of a task. `first`: a line of `returns.tsv` (11.1), at the issue, with its delivery, without round and time. `fault`: what the return of an integration test named, `T0001:code join` |
| `link` | item, kind (file, commit, branch, page, url), target, label | |
| `file` | number, item (empty: `UNPLACED`), kind (report, log, patch, picture), name, size, sha256, type, utf8, user, run, by_hook, masked, at, made, commit, withdrawn | 4.9. The content lies beside the database, by its sum. `commit`: that of the worktree at the upload |
| `file_counted` | file, task, round | The files which counted at a hand-over |
| `report_cost` | file, this time and the task so far: minutes, tokens by model, machine minutes and USD, what is not recorded; known | 6.4, second part of slice 1g |
| `sprint` | item (date), goal, from, to, reached, reason | One day. Its state (planned, active, closed, cancelled) stands in `item`, its report and retrospective are texts of the issue which ends it (3.2a) |
| `sprint_task` | sprint, task, chosen (at the start, later, not), by, reason, outcome (done, back, dropped), red, cause | A task has one row in each sprint it was in. This shows what went back |
| `mark` | number, item, C, M, R, G, U, ground, user, at (empty if imported) | For the points; one row for each item |
| `number_range` | area, from, to, task, note | From `row-ids.md`; two ranges of one area cannot overlap |
| `test_run` | number, request, kind (run, seed, delivery), issue, task, user, worktree, commit, uncommitted, command, wish, machine, given_by (service, script), reason, asked, began, ended, exit_code, others | Each test request, from `POST /api/tests` and the report files (6.3). The table comes with slice 1f and takes the files kept since slice 1 |
| `problem` | number, kind, machine or request, owner, from, to, text, action, taken_by, taken_at | 6.3. An action names it |
| `usage` | run, task, stretch (the report which ends it), model, day, tokens in, out, cache_read, cache_write, tool_uses, from, to, complete; for the PM the session instead of a run | Raw counts of the use of AI. The table comes with the second part of slice 1g and is filled from the files kept since slice 1 (6.4) |
| `machine_action` | number, at, user, run, action (hold, free, drain, undrain, tidy, propose, take), machine, delivery, size, problem, why | In this database, with its history. The three rows around it are of `machines.db` |
| `machine`, `machine_sample` | id, size, since, end_due, gone; at, state, answers, processor, load, memory, disk, ready | From the reporter, slice 1f. Samples 30 days, then one an hour. What is held and drained stands in the file `reserved` |
| `price` | what (model and kind of token, or size of machine), amount, currency, per, valid_from, entered_by, told | No price, no money. With slice 1g |
| `flag` | item, flag (an id of `workflow.toml`), reason, on_item or comment or user or words, since, until | 受阻 at a task or an issue: why, and for whom or what (4.1) |
| `waiver` | item, rule, reason, user, at | An exemption from one rule |
| `template`, `setting` | name, version, text, accepted_by, at | Each version stays. `workflow` is a setting |
| `change` | seq, at, user, run, for_user, request, fingerprint, item, items, verb, reason, answer, fields before and after | The history; `seq` is also the number of the live event |
| `snapshot` | at, total, closed, in_work, waiting for a review, for tests, for the push, machines, usd of the day by `pool.sh spend` | One row an hour, for the charts |
| `import_file` | path, sha256, content | Each file of the ledger as it was seen or written last, byte for byte. The history has only its sum |
| `import_key` | source, key, id | Not used by issues, tasks and sprints, whose ids follow from the files |

- `change.items` names every item which the change touched, so the history of an issue has that of its tasks.
- `request` is the `Idempotency-Key`; `fingerprint` and `answer` serve a request sent again (7.4). A request with a key which changed nothing is kept with empty `fields`; it is shown nowhere.
- `fields` has the row of each table before and after. One change of many items has all of them, so the import writes one change for each task.
- A later change of the structure adds tables and columns; it renames and drops none, since the history names them and is played again from the start.

Every change goes through one function: it checks permission and rules, changes the rows and adds the `change` row in one transaction. There is no change without history, and a test proves it (section 12). Measurements (`usage`, `machine_sample`, the times of a `test_run`) are records themselves and have no second row in `change`.

### 3.4 Long texts

- A text is kept as Markdown in **sections**, one for each `## ` heading of the issue: Brief, Result, Cases, "Where it stands" and any other name. Each has its own version, so the PM can change the brief while the engineer writes the result. A brief in its six fixed sections has `### ` headings inside the Brief body (5.1), so its sections stay inside that one text on export and import.
- Log, time and reviews are not sections but dated rows (`entry`, `session`, `review`). Many can append at once without a conflict.
- From slice 7a on all texts are searchable, also Chinese and Japanese words of two characters (15.5). "Was this met before?" becomes `pm find <words>`.
- Words that must not reach the public repository (a list in the settings, today in `review.py`), tokens, and **the patterns of keys and passwords of 4.9** are refused when a text is entered: in sections, comments, logs, points of a review and pages, since all of these are exported. **An old text which has one is shown with ▇▇▇ in its place**, in every answer which only reads and in the search, which does not find it either; a text with this sign is refused, since the word would be lost. The export looks once more, for what came in before a pattern was known: such a text is not written, and `FOREIGN` in `pm wake` names it by item and line.

### 3.5 What stays a file in git

| File | Stays because | In the service |
| --- | --- | --- |
| `studies/T####.md` | Long, reviewed as a text, read beside the code | link; a page from slice 7c on (15.2) |
| `selfcheck/T####-*`: points, self-check, table of combinations, scripts | Written and changed as texts, read by the check of the hand-over | link; the check reads them. Logs are files of the service from slice 1g on; the older ones stay (4.9) |
| `it/B###.md` and its replies | Case tables | link of the delivery; a page from slice 7c on |
| `design/`, `docs/`, `reference/` | Product | link |
| `priority.md`, the rules for agents (today in `README.md`) | Rules are changed by review | thresholds are settings |
| `estimates.md` | Kept by hand as today: history, factors, and the retrospective (History rows + `## Retrospective of batch <N>` section) appended within 1 h after each delivery push (skill `schedule`, "After a batch"); new sprint retrospectives are texts of the sprint | link; searchable through `import_file` |
| `ec2.md`, `pool-*.md`, `resume-*.md` | Past records; nothing is added any more | link; searchable through `import_file` |
| Files beside the issues (patches, a C program) | Evidence | link to the issue whose number they carry |

The server shows linked files read-only, and only below the ledger folder and the worktrees of this project.

## 4. Rules

### 4.1 States

**States, transitions, columns and flags stand in `tools/pm/workflow.toml`** and are changed there; its head explains each word. The file is what holds; this is its form:

```toml
[[state]]                    # the columns stand in the order of the states; two states may share one
id = "review"
label = "评审中"
category = "review"          # todo, doing, review, done, or out
column = "评审中"

[[state]]
id = "dropped"
label = "不做"
category = "out"             # left out: no column, so not on the board

[[flag]]
id = "blocked"
label = "受阻"
stops = true
roles = ["human", "pm", "authors", "reviewers"]
needs = ["reason", "for"]

[groups]                     # names for several roles
reviewers = ["feasibility-checker", "design-reviewer", "rules-reviewer", "test-reviewer"]

[[workflow]]
name = "default"             # without `kinds`: for every kind of work which no other names
label = "默认"
start = "todo"
states = ["todo", "doing", "review", "done", "dropped"]
gates = { begun = "doing", submit = "review", pass = "done", return = "doing", left_out = "dropped" }

[[workflow.transition]]
id = "return"
label = "退回修改"
from = ["review"]
to = "doing"
roles = ["human", "reviewers"]
needs = ["other_user", "reason"]
counts = true                # one more return at this task

[issue]
done_before_push = true      # an issue is 完成 when its tasks are; false: only with its push (3.2)

[replaced]
testing = "review"           # a state which is no more = the one which its tasks get
```

| Word | Values, all of them |
| --- | --- |
| `category` | `todo`, `doing`, `review`, `done`, `out`. Figures, the state of an issue and "who holds it" (in `review` the reviewer, else the author) ask only for these |
| `roles` | A role of `roles.toml`, a group of this file, or `human` |
| `needs` | `reason`: a text which says why. `own`: the task is of this user; the PM may act for a user whose agent ended (`--for`), and the row says both. `other_user`: somebody else did the work. `later`: the user has a duty at a later task of the same issue. `free`: no flag which stops. `parts_done`: the issues cut from this task are done. `before_done`: every task before it in its issue is done or left out. `carried_done`: the same for every task of every carried issue (4.5). `checks`: those of the type (5) find nothing. `summary`: 要点 (4.10). `for`: only at a flag, for whom or what it waits |
| `gates` | The state which a task gets by a line of `gates.tsv` (`submit`, `pass`, `return`), by an agent at work (`begun`), and when it was left out (11.1) |

**The transitions of `default`**

| Transition | From → to | Who | Needs |
| --- | --- | --- | --- |
| `start` 开始 | 待办 → 进行中 | human, authors, PM | own, free, before done |
| `put_back` 退回待办 | 进行中 → 待办 | human, PM | reason |
| `submit` 提交评审 | 进行中 → 评审中 | human, authors, PM | own, free, before done, parts done, checks, 要点 |
| `pass` 通过 | 评审中 → 完成 | human, reviewers | other user, free |
| `return` 退回修改, counts | 评审中 → 进行中 | human, reviewers | other user, reason |
| `return_passed` 退回已通过的, counts | 完成 → 进行中 | authors, reviewers | later, reason |
| `reopen` 重新打开, counts | 完成 → 进行中 | human, PM | reason |
| `leave_out` 不做 | 待办, 进行中 → 不做 | human, PM | reason |
| `take_back` 恢复 | 不做 → 待办 | human, PM | reason |

**Three more workflows**, written out in the file, since there is no inheriting. Which kinds they are for stands only here (`kinds`), not in the types:

| Workflow | Kinds | `gates` | Differs |
| --- | --- | --- | --- |
| `direct` 无评审 | `research`, `write`, `plan`, `do`, `merge`, `docscheck`, `result`, `retro` | `submit` and `pass` = 完成 | `submit` leads from 进行中 to 完成. No 评审中 |
| `verdict` 只评审 | `review` of `docs`, `verify` of `ops` | `begun` and `submit` = 评审中, `return` = 待办 | `start` 待办 → 评审中 by a reviewer; `pass`; `return` → 待办, counts, and names the task at fault. No 进行中 |
| `push` 推送 | `push` | `pass` = 完成 | `push` 待办 → 完成 by the PM or `merge-tester`; needs `before_done`, `carried_done`, `free`, `checks`. Never opened again |

- **The human may carry out every transition**, as the mock-up says: `own` does not bind him, everything else does. When he begins a task he names its user; the task has its assignment then, and `pm wake` says `LOST` until the PM has started the agent (`pm resume su-cheng --new`).
- **A new state** needs an entry, its place in `states` and its transitions, for example 待测 between 进行中 and 评审中. A transition with a name of its own is done with `pm move T1268-3 <id>`.
- **The order of the tasks of an issue is `before_done`**, at `start` and `submit` of `default` and `direct` and at `start` of `verdict`. Taken out of the file, a task can be begun before the one before it is done. The refusal is `step_order` (4.3).
- **What the file cannot change**: nobody judges his own work, a token acts only for its user, only the study of a small issue is left out by the PM and no task of a delivery (4.3), each transition has its row in the history.

**A return is a transition of the reviewed task**: 评审中 → 进行中 with the reason, and the card says "退回 3 次". A return which names an earlier task (4.2) puts the reviewed one back to its start and carries out `return_passed` at the earlier one; every task after that one goes back to its start too.

**When the file is loaded**: at the start, and when `main` moves; only as it is committed there. All faults are told at once, each with its line:

1. it is TOML, and each word and value is known; no name, label or column is empty; no id stands twice;
2. each role and group is there, no group is called like a role, and each transition has a role;
3. each workflow has a start and a state of the category `done`; every other state of it lies on a way from the start to such an end; each `from`, `to` and value of `gates` is one of its states;
4. exactly one workflow is for all other kinds, no kind has two, and each name of a kind is a key of some type;
5. each state is in a workflow; one of the category `out` has no column, every other has one;
6. **what is in review is judged by somebody else**: a transition from a state of the category `review` to one of the category `done` needs `other_user`;
7. in `replaced` the old one is no state any more and the new one is;
8. **a state in which tasks are now and which is missing** has its line in `replaced`.

- **A file with a fault changes nothing**: the version in force goes on, `pm wake` says `WORKFLOW` with the faults until a good one is there, and the board shows a line. Before `main` gave one, that of the program holds.
- **A good one** is stored as a new version of the setting `workflow`, and in the same transaction the tasks of a replaced state get the new one, each with a row in its history. When only `done_before_push` or a `category` changed, the states of the issues are worked out again in the same way.
- `pm workflow check <file>` says beforehand what a load would say, and how many tasks would move.

**受阻 is a flag which needs two things: a reason, and for whom or what it waits** (`pm block`, for a task or an issue):

| `--for` | Means | Shown |
| --- | --- | --- |
| `T####`, `B###` | It waits for that item; kept as a dependency, as with `--until`, which stays another word for it | 等 T0941 |
| `#5120` | It waits for an answer of the user. "The user" alone is refused, with the command which asks (4.3) | 等您：#5120 |
| `pm`, or a user of the team | A decision or an answer of that one | 等 PM |
| `"<words>"` | Something outside: a right, a machine, a vendor | 等 S3 的写权限 |

Without a reason `pm block` is refused (`reason_missing`); without `--for` from slice 2a on (`wait_missing`), before that it is taken and says "等谁未记录". A refusal changes nothing.

**What the files call blocked** becomes a flag at the issue. The reason is that of the last block (`blocked_because` of an imported task, the reason of the change of one blocked here), the item is that of `--until`, from its dependency. Only what is really missing is "未记录": often "for whom" alone, sometimes the reason too. `BLOCKED` in `pm wake` asks for the missing part; nothing is refused for it.

- A flagged task keeps its state. It cannot be submitted until the flag is taken away by its assignee or the PM with `pm unblock {id}`; a flag is never taken away by itself (`core/tests/change.rs` `a_flag_which_waited_for_an_issue_is_told_and_stays`), it stays until `pm unblock {id}`. When the item a flag waits for is over (rule 3's target-over), `pm wake` says `RESUME` `{on} is done: 受阻 can be taken away ({why}); pm unblock {id}` (6.1a rule 3); a flag waiting for the user stays `BLOCKED` `{why}; waits for #{n}` or `{why}; waits for human` at any age, after the answer too (rule 4), until `pm unblock {id}`; a flag for `pm`, a member or `words` older than 60 min is `STALE-BLOCK` `blocked for {age}: {why}; waits for {target}; pm unblock {id}` (rule 5). An issue in state `blocked` with at least one counting wait — a `waits_for` link that is open to a target over (`--until` or `depends`), or ended or waived at or after the block, or a cut issue over at or after the block — and no open `waits_for` link to a target not over and no open issue cut from it is `STALE-BLOCK` `waits for …: the block is stale; pm state T#### doing --why "…"` (6.1a rule 1); a link ended before the block or a cut issue over before the block does not count and the issue stays `BLOCKED` (6.1a rule 7; WF-031, WF-126); an author's task block older than 60 min, of an issue not blocked, is `STALE-BLOCK` `blocked for {age}: {author or nobody}: {why}; pm resume {author}` or `pm dispatch {task}` (rule 6); blocks which name the user or nothing stay `BLOCKED` `{why}` as today (rule 7).
- An issue counts as flagged when it is flagged itself, or when every task which could go on is.

### 4.2 Opening a task again

| Who | May return | When |
| --- | --- | --- |
| The reviewer of a task | That task, or an earlier one named as the fault | The task is in review |
| The author or reviewer of a later task | A passed task with `reopen = true`; in `software` the design | While it has its assignment |
| The reviewer of 集成测试 | The design or the code of each contained issue it names | The integration test is in review |
| The human | Any task | Always |
| The PM | Any passed task, with a reason. It is no verdict and no return: what was passed stays in the reviews, no cause is asked for, and the round goes up | Always. An issue which was 完成 is 进行中 again; one which was pushed keeps `pushed`, and its next push is another delivery |

- The task at fault goes back to 进行中, its count of returns goes up, and every later task goes to 待办 (4.1, `return_passed`). Assignments end as in 2.2.
- If the author of the task at fault is still bound to it, or is the author of the later task from which the fault was found, it goes on with the task at once. If it was released, the task has nobody: `pm wake` shows `RETURNED` after 10 minutes with no author run (6.1a), and the dispatch takes the same user if it is free, else another one, who reads `pm brief`.
- An author of code who returns the design is not bound any more. It is taken first when the code is dispatched again.

### 4.3 Generic rules

Each refusal has a code, a message which says what to do, and a test. Codes are fixed; numbers and names in the messages come from the data.

| Code | Refused when | Message |
| --- | --- | --- |
| `no_user` | A change without a valid token | `No user: give your token (pm -t …). Without it you can only read. The token of an ended run is void; ask the PM.` |
| `pm_active` | A second PM session registers | `pm is active since 09:12 (last act 14:58). Take over: pm hello pm --take-over.` |
| `not_allowed` | The role lacks the permission | `su-cheng (java-engineer) may not do "reopen": human, pm may. Use: pm block "<reason>" --for pm.` |
| `not_assigned` | A user works at a task it was not given | `su-cheng has no assignment at T1213-3 (author: lin-zhou).` |
| `user_busy` | A named specialist gets a second issue | `lin-zhou has T1213-3 (in review since 15:01). Leave out --user, and a free one is taken.` |
| `nobody_free` | A dispatch for a role of which no active member is free, or which has none | `No runtime-engineer is free: lin-zhou T1213-3 (评审中, 20 min), zhou-mu T1268-3 (进行中, 2 h). Wait, or add one: pm person add <id> --name <name> --role runtime-engineer --why "…".` |
| `person_invalid` | A member with an id or a name that is taken or not allowed, an unknown role, or a second one of a single role | `lin-zhou is taken (林舟, left 2027-01-20): an id is never given again.` |
| `agent_taken` | An agent which worked as one member is linked to another | `a5cee3df765e500a6 worked as lin-zhou (T1213-3): send the token of zhou-mu to a new agent.` |
| `user_retired` | A retired user is assigned, or one with an assignment is retired | `ye-qing is retired.` / `ye-qing has T1207-3: withdraw it first.` |
| `bad_transition` | The state cannot follow | `T1213-3 is todo: from there only doing, dropped.` |
| `reason_missing` | Blocked, dropped, returned, reopened or skipped without a reason | `Say why: --why "…".` |
| `wait_missing` | An issue or task is blocked without saying for whom or what it waits (4.1) | `Say what it waits for: --for T0941, #5120, pm or "<words>".` For `--for user`: `Ask first: pm ask --for user "<question in Chinese>" --recommend "<…>", then block with --for and the number it gives.` |
| `summary_missing` | A hand-over, a verdict or a new page without 要点, with more than 3 lines, or without a Chinese character (4.10) | `Add --summary "<1 to 3 lines in Chinese, about 120 characters each: what is there now, what follows>".` |
| `depends_open` | Dispatch of an author while a `finish` dependency is open. A reviewer may always be dispatched | `T1213 waits for T1196 (doing, 75 %).` |
| `depends_circle` | A dependency or a parent closes a circle | `T0007 -> T0008 -> T0007 is a circle.` |
| `claim_overlap` | Dispatch of an author to a task in `change_files` of the template, while an issue in work claims the same path. A study or a design is never refused for it | `crates/cobaltite-java/** is claimed by T1207 (ye-qing). Wait for it, or exempt it: pm waive T1213 claim_overlap --why "…".` |
| `flagged` | A transition which needs `free`, while the task or its issue is 受阻 | `T1213-3 is 受阻 since 14:02 (waits for T0941): pm unblock T1213-3 first.` |
| `claim_missing` | Dispatch of a task that changes files, and the issue claims none | `T1213 claims no path: pm set T1213 claims=…` |
| `estimate_missing` | Dispatch without an estimate, or above 12 hours without a cut | `T1156 has 25 h: cut it (pm new --parent T1156).` |
| `step_order` | A task is begun or handed over before the one before it is done | `T1213-3 code cannot be submitted: design is in review.` |
| `step_taken` | A second author for a task | `T1213-3 has the author lin-zhou since 13:05: pm withdraw lin-zhou first.` |
| `submit_first` | A verdict on what was not submitted | `T1213-3 code was not submitted (it is doing).` |
| `own_work` | The reviewer wrote the task | `lin-zhou wrote T1213-3 and cannot review it.` |
| `role_conflict` | The user had a duty which the template excludes, in the issue or, for a task of a delivery, in one of its issues | `yan-ming reviewed the design of T1213; the code needs another reviewer.` |
| `cause_missing` | A return without its points, or a new round after the second return without the common cause | `Second return of T1213-3: the PM writes the common cause first (pm cause T1213-3 "…").` |
| `fault_missing` | A return which must name the task at fault and does not | `Name where the fault is: --fault design or --fault code.` |
| `check_failed` | A check of the template finds something | `T1213-3 is not handed over:` and the lines of the check |
| `open_parts` | A task is handed over while an issue cut from it is open | `T1181-3 has open parts: T1251 (doing), T1291 (todo).` |
| `follow_ups_open` | 推送 of a delivery while a report of a contained issue proposes an issue on which the PM has not decided | `T1213-3 proposes an issue (#5188): pm new --from #5188, or pm refuse #5188 --why "…".` |
| `sprint_scope` | An issue is added to a running sprint, or taken out of it, without a reason | `Sprint 2027-01-01 runs since 09:00: --why "…", or choose it for 2027-01-02.` |
| `goal_fixed` | The goal of a running sprint is changed | `The goal stands until 09:00. Only the user changes it or cancels the sprint (--told "…").` |
| `delivery_open` | A second delivery begins its 集成测试 | `B307-3 is under way since 11:20: wait for it, or drop B307 first.` |
| `not_through` | An issue is linked to a delivery with 包含 before all its tasks are done, or before it is joined into `next` | `T1213 is not through: code is in review.` / `T1287 is not joined into next.` |
| `carried_already` | An issue is linked to a second delivery which is neither pushed nor dropped | `T1213 is carried by B308: pm delivery remove B308 T1213 first.` |
| `delivery_unfinished` | 推送 is done before the tasks before it, or before every carried issue is done | `B309-5 cannot be done: B309-3 集成测试 is in review; T1268-4 测试 is doing.` |
| `confirm_missing` | A task of a delivery is submitted, or it is pushed, without a point which the template asks to be confirmed | `Say that it was done: --confirm docs-read.` |
| `surface_invalid` | The Result of a written task has no valid `Public surface:` block (18): at `submit` or at a hand-over by `Move` | `T1448-3 is not handed over:` and the lines of 18.4 |
| `red_missing` | An issue is taken out of a delivery without its red, the cause and the command to repeat it | `Keep what the next delivery starts from: --red "…" --cause "…" --repeat "…".` |
| `not_author` | Somebody else's comment is edited | `The comment is of lin-zhou: answer it instead.` |
| `wrong_result_note` | A proposal marked as a wrong result is refused without a commit | `#5188 is a wrong result: name the commit, or make an issue of it.` |
| `range_overlap` | A new range of numbers meets another | `CALLS 1200 to 1249 belongs to T1118. The next free one begins at 1400.` |
| `version_missing` | A whole text is written over one that exists, without its version | `Result of T1213 exists (version 7): read it, then --version 7, or use --append.` |
| `version_conflict` | The same field or section was changed since it was read | `Result of T1213 was changed by lin-zhou at 14:50 (version 7, yours 6).` |
| `private_text` | A word of the private list, or a token | `Take this out first, the repository is public: "…".` |
| `thread_only` | A top-level message in a channel which takes replies in threads only (16.6) | `#issue:T1444 takes replies in threads only: give the thread of a message you answer.` |
| `too_fast` | Too many messages, or two too close (16.6) | `Too fast in #sprint:2027-01-02: wait 3 seconds (more than 12 messages a minute).` |
| `too_long` | A message above the limit of 4,000 characters (16.6) | `A chat message is at most 4000 characters; this one has 4101.` |

**There is no refusal because of the amount of work, of cost or of waiting tests.** These are figures with warnings (6.2 to 6.5).

### 4.4 Sprints

After the Scrum Guide 2020 (`.claude/skills/pm-methods/references/scrum-guide-2020.md`); the differences on purpose stand in that skill.

- **Length**: one day, 09:00 to 09:00. The id is the date it starts, `2027-01-01`. The next one begins at once; the server changes over by itself. 开始 and 结束 on the screen do the same earlier by hand; only one runs at a time.
- **Plan**: before the start the PM writes one Sprint Goal and chooses the issues. The server proposes them in the order of the points, as many as the last three sprints finished in the middle. Begun work usually stands high and is proposed again.
- **The first sprint** begins on the day for which the first goal was written; from then on one follows the other. A day on which the service was not there at any time gets no sprint, unless it was planned: then it is closed, and its issues go back.
- **While it runs**: the goal stands. Until the first goal is written the choice of issues is free; from then on issues may be added or taken out with a reason; the sprint shows what was chosen at the start and what came later.
- **End**: each issue that is not 完成 goes back to the backlog, with the sprint it comes from, its last red and the cause. The server does this at 09:00; it is a change of place, not of state (4.1).
- **After the end** the server makes an issue "Sprint 01-01 收尾" with two tasks: 报告 to the user by the PM, which has it without a dispatch, and then 回顾 by `coach`. A cancelled sprint has it too.
- **Afterwards**: the closed sprint shows its goal and whether it was reached (the PM says so, the user can correct it), what was done and in which delivery, and what went back.
- Only the user cancels a sprint. Its issues go back in the same way.

An issue done while it is in no sprint is shown in the running one as "done, not chosen". **Completion** is done of those chosen at the start; what was added later is a second figure.

| Rule | Here |
| --- | --- |
| No goal at 09:00 | The sprint starts without one; `GOAL` in `pm wake` until it is written |
| Aim: 4 of 5 chosen issues done | Figure of the sprint |
| Below 60 %, the next one takes no new work beyond what was begun | Warning when it is planned, with the figure |
| A second return to the backlog is a matter for the coach | By itself: a comment at the issue which asks `coach`, with both sprints and causes |
| At least one improvement of the coach is chosen for the next sprint, or the user hears why not | `PROPOSAL` in `pm wake` until it is so |

### 4.5 Deliveries

**A delivery is an ordinary issue**, "交付 309" (`B309`), of the type `delivery`. It has no table, no page and no states of its own. What it delivers is linked to it with the link **包含** (`contains`). It joins what is through, tests the whole once and pushes once; it waits neither for the end of a sprint nor for an issue that is not through.

| Task | Kind | Who → judged by | Workflow |
| --- | --- | --- | --- |
| `B309-1` 集成用例 | `itdesign` | `integration-designer` → `design-reviewer` | default |
| `B309-2` 合并 | `merge` | `merge-tester` | direct |
| `B309-3` 集成测试 | `it` | `merge-tester` → `test-reviewer` | default |
| `B309-4` 文档检查 | `docscheck` | `docs-writer`, `merge-tester`, PM | direct |
| `B309-5` 推送 | `push` | PM, `merge-tester` | push |

**What was a field of the delivery**: opened is the beginning of its first task; the hard stop is the field `due` 截止, which every issue can have; the commit is that of the task 推送 (`--commit`), its time is the end of that task; the points to confirm are said at the tasks (`--confirm`); why it was given up is the reason of 不做. Everything else is said in comments.

**The rules hang on the kinds and the link:**

| Rule | Where |
| --- | --- |
| Only an issue whose tasks are all done and which is joined into `next` is linked with 包含. Planned before that: the link stands with `planned`, and counts for no rule | When the link is made (`not_through`) |
| An issue is carried by at most one delivery which is neither pushed nor dropped | When the link is made (`carried_already`) |
| **推送 can only be done when every task before it and every task of every carried issue is done**, and `pm check B309 --push` ended with 0 | `before_done`, `carried_done`, `checks` |
| **推送 done marks the delivery and every carried issue as pushed**, with one time, in the same transaction. 未推送 goes from them | `marks_pushed = true` at the task in the type |
| A task of a carried issue is opened again, flagged or handed over anew; or the link or the cases change | 集成测试 goes back to 待办, 合并 too when an issue was added. Who is at work there begins again |
| Taking an issue out | The link ends, with red, cause and command as its reason (`red_missing`), and a comment at the issue says the same. The delivery goes on. The issue is `RED` in `pm wake` until it is joined again |
| Dropped | All links end; the issues stay 完成 and 未推送 |

- **Several may be under way**, as 308 in its full test while the cases of 309 are written. Only one is in 集成测试 at a time (`delivery_open`).
- "The open delivery" in other sections is each one which is neither pushed nor dropped; for machines (6.3) the one in 集成测试 comes first, then by number.
- `pm delivery open`, `add`, `remove`, `push` stay as short words for: a new issue of this type with its links, a link, the end of a link, the task 推送.
- When it is time for one: about 5 issues are 未推送, the oldest has waited about a day, or machines are up anyway (`WINDOW`). About 15 at most. 4 to 6 hours after its beginning what is not green is taken out (`BOX`, from 截止).
- What a judgement needs, such as the five questions for taking out a red issue, stays in the README.

### 4.6 What was found, order of work, improvements, questions

**What was found on the way.** An author or reviewer proposes an issue in a comment at its task: `pm propose "<title>" [--wrong-result] [--page …]`. It stands in `pm wake` as `NEEDS` until the PM makes an issue of it (`pm new --from #5188`, with a link 发现于), links it to one that is there (met again), or refuses it with a reason. `found.md` stays the list of what was noted before; the PM makes issues of its lines one by one, and nothing of it is imported.

| Rule | How |
| --- | --- |
| Found twice is first class | Two links 发现于: at least 75 points |
| None of the first class is left lying: one with 75 points or more and a link 发现于 which is in no sprint and has no reason why it waits (`wait_reason`) | **A warning, not a refusal**: in the answer of 推送 and as `FIRST` in `pm wake` |
| A wrong result is never only a note | `wrong_result_note` |
| Every proposal in the reports of a delivery is decided before its push | `follow_ups_open` |
| "The user said first" goes before every figure | Field `first`, with the words of the user; the order puts these on top, among themselves by date |
| `high`, `medium`, `low` follow from the points: 55 and more, 35 to 54, below | Set at each push; a priority the user named is marked as such and not touched |

**Improvements of the process** are issues of the type `ops` with the label 改进, at most three for each retrospective (a fourth is a warning). Only `coach`, the PM and the human make them.

| Task | Content |
| --- | --- |
| 计划, by `coach` | What was seen, with a figure or place; the cause; what exactly to change; the figure to look at (6.6, or named in words), its value now, the direction it should go |
| 执行 | The change, with its commit |
| 验证, due at the sprint named | The server puts the new value beside the old one; `coach` says whether it helped |

Taken up: it is chosen for a sprint. Refused: 不做 with the reason. The user sees both and can decide otherwise.

**Questions** (slice 2a) are comments which ask (3.2a). Every user of the team may ask, `pm ask --for pm "…"` or `--for user "…"`. Whatever needs the user is a comment with `asks = user`: an answer, or an approval such as an entry in the settings. The text is Chinese, with `--options` and `--recommend`. **One which an agent asks goes to the PM first**: it is `asked` and stands in `pm wake` as `NEEDS`. The PM passes it on (`pm ask --pass #5120`, with better words if needed), answers it from what is decided already (it is then one which asked `pm`), or withdraws it with a reason. Passed on, or asked by the PM, it is `open`. The first screen has its list "等您处理" from the open ones and from what names him (4.7), and from nowhere else, so nothing has to be put there by hand. Three things see to it that none is missed:

- an issue or task which waits for the user can be flagged only with the number of the question (4.1); one which is only `asked` will do;
- a report whose `Needs` is not "none" stands in `pm wake` as `NEEDS` until the PM has made a question of it (`pm ask --from D0412`) or says that it needs none, with a reason;
- an open one stays in the list until he has answered or the PM enters his answer with `--told`; withdrawn by the PM, it is shown to him once.

### 4.7 Comments and mentions

Four kinds of dated text are kept and shown apart: the **log** (what an author did), the **points of a review**, **comments** (questions, answers, remarks of anybody) and the **history** (each change of a field, written by the server).

- **A comment may name** a member, a role, the user, or an item. `@` on a screen opens the list: members with role and "空闲", "T1213-3 实装" or "离开了", then roles, 项目经理 and 用户; typing narrows it by name, id and role. What is written is the id (`@lin-zhou`, `@java-engineer`, `@pm`, `@user`, `@T1213`), what is shown the name. A name typed by hand (`@林舟`, `@Java 工程师`) is taken when it is one of the list, the longest that fits. An unknown one or a member who left is refused.
- A mention stays unread until the one it names has seen it:

| Named | Told where and when |
| --- | --- |
| A member at work | At its next step: every answer of `pm` to one of its commands ends with `1 new comment for you: pm read`; also in `pm brief`. Unread after 30 minutes: `MENTION` in `pm wake` |
| A member who is idle, or whose agent has ended | `MENTION` in `pm wake` at once, with the command which calls it (`pm resume lin-zhou`, or a dispatch); it reads it in `pm brief` |
| A role | The PM, at once: `MENTION … for a Java 工程师`. **The PM gives it to a member**: `pm give #5120 ye-qing`, first of all a free one; from then on it is a mention of that member, and the comment shows to whom it went |
| 项目经理 | `MENTION` in `pm wake`, at once |
| The user | 首页, in **等您处理**, marked 提到您, until he has opened it; one which asks him, until it is answered. **Only the PM names him**: an `@user` of an agent goes to the PM first (`NEEDS`), who passes it on or answers it himself (4.6) |
| An item | Its page shows the comment as "named in"; the member who holds the issue sees it like a mention of its own |

- **The user's word.** A comment written on the page is of the human and counts as an instruction of the user. It is marked "用户" everywhere, stands first in `pm brief`, and is in `pm wake` as `USER` until the PM has answered or acted, also when it names nobody. A comment of an agent is a remark, whatever it says and whomever it quotes: it gives no permission, changes no order and replaces no decision. Only the PM's `--told` enters what the user said elsewhere, and is shown as such.
- **Editing.** The author can edit the own comment (`pm comment --edit <number>`); it then carries "edited" with the time, and the earlier text stays in the history. A new or changed comment is unread again for those it names. Nothing is deleted: an author can withdraw a comment, which leaves its place and its history.

### 4.8 What comes from where

| Generic, in the server | From the template |
| --- | --- |
| Categories of states, reasons, links, circles, claims | States and transitions (`workflow.toml`); which tasks, in which order, with which names |
| One task for one user; submit before a verdict; not the own work | Which roles write and review each task |
| Points of a return; cause from the second one on | Which task a fault may be sent back to; which may be opened again |
| Sprints, comments, questions | Pairs of duties which one user may not have |
| Versions, permissions, private words | Checks at the hand-over; weight of each task; which task means "written"; whether it ends by a push, and which task marks as pushed; points to confirm |

### 4.9 Files and delivery reports

Slice 1g, in use from the switch on: before it nobody is dispatched here, so no agent has a run to which its report could be laid.

**A file belongs to an issue, a task or a delivery.** It has a number (`D####`), a kind, a name, its size and sha256, the user, the run, and two times: `at`, when it came, and `made`, when the file was last written where it came from.

| Kind | What | Largest | Shown as |
| --- | --- | --- | --- |
| `report` | The last message of an agent, word for word. Only the hook writes it | 1 MB | Markdown |
| `log` | Raw output of a test, a build, a trial | 8 MB | Text |
| `patch` | A diff | 8 MB | Text |
| `picture` | PNG, JPEG or WebP, by its first bytes. No SVG, which can carry a script | 4 MB | Picture |

- **The content is stored once**, under `~/.cobaltite/pm/files/<first two digits>/<sha256>`, readable by this account only, never in git. It is written under another name, brought to the disk and renamed; only then comes the row. A crash between the two leaves a content without a row, which does no harm.
- **A name** has letters, digits, `.`, `_` and `-`, at most 100. The same name again at the same item is a new file; nothing is written over. **Newest of its kind** is the last `made` for item, kind and name; `pm files` marks it.
- A file is withdrawn by its author or the PM: it is no longer listed, its row, content and history stay.
- A file at a task is shown at its issue too, and one at an issue of an open delivery at the delivery.
- **A text which is not UTF-8** is stored byte for byte. The page and `pm file get` show it with a mark, and the page offers to read it as Shift_JIS.
- **Nothing is deleted.** The whole has a limit of 2 GB; all logs of the ledger until now have about 40 MB. `FILES` stands in `pm wake` from 80 % on, and at the limit an upload is refused (`files_full`), a report still taken. What goes away and when is decided when that line comes for the first time.

#### The report of an agent, by a hook

A specialist session started by the conductor (17.5) gives its report as the result message of its invocation, filed through the same intake as this hook (a `file` of kind `report`, `by_hook = 0`, the same comment).

`tools/pm/hooks/pm-report.mjs` runs in the project's Claude Code sessions. **Which event has the text** (Claude Code, [hooks reference](https://code.claude.com/docs/en/hooks), read 2027-01-01; version here 2.1.358):

| Event | Text | Agent |
| --- | --- | --- |
| `PostToolUse` of the tool `SubagentHandback` | `tool_input.message`: the report as it was delivered | `agent_id`, `agent_type` |
| `SubagentStop` | `last_assistant_message`: for an agent with that tool only "the closing text, if any, which is not the delivered report"; for one without it, the report | the same |

So **the first is the source, and the second only a substitute**. Of the last 150 agents of this project 134 used the tool; 7 ended with a text alone.

1. **The hook only writes one small file** into `~/.cobaltite/pm/reports`: event, time, `agent_id`, `agent_type`, `tool_use_id`, the text (above 1 MB its beginning, with a line which says so). It is complete at once (another name, then renamed). `install.sh` makes the folder, and the hook when it is missing; folder and files are for this account only. The hook asks nobody and sends nothing, so it is the same whether the service answers or not, and it needs no token.
2. **It never holds up an agent.** It catches every error, prints nothing and ends with 0; it never ends with 2, which for `SubagentStop` would keep the agent going. `timeout` is 5 seconds. It is not `async`: a hook in the background is killed when a session of `claude -p` ends.
3. **No transcript.** The input also names `transcript_path` and `agent_transcript_path`; the hook neither opens nor writes them. Without `agent_id` (the session of the PM or the user) it writes nothing.
4. **The server takes the files up** within a second, at its start those which wait, all that are there in the order of their times, and deletes each one after its row is written. The same file twice (killed in between) is one report: event, agent and time are the key. One that cannot be read goes to `reports/bad`, `UNPLACED` names it, and those behind it go on. One that cannot be kept, as with a full disk, stays and is tried again each minute; those behind it go on, and `REPORTS` in `pm wake` says why.

**Which text is a report** follows from the order of the events, not from how the agent stands when the file is read. The server knows from the transcript, where it only looks at times and kinds of lines (2.3), when the agent got each message; **for this table** the notice of a finished command is a message too.

| Text | Is a report |
| --- | --- |
| Of a hand-back | Always |
| Of a stop, and since the last message to the agent it handed back | No: its closing words |
| Of a stop, and there is a later message to the agent, or a later event of it | No: it waited, and went on |
| Of a stop, the last thing of this agent, and `finished` is true (2.3) for 2 minutes | Yes |
| Of a stop, the last thing, and not finished | Undecided; looked at again each minute. After 24 hours it is none: the session was killed, which `LOST` or `STALE` says |

An undecided file holds up no other. So when an agent waits, hands back and stops while the service is away, there is one report.

**Whose it is.** By the last message of the PM or of another agent before the report. A notice does not count here: of 956 hand-backs of the last 400 agents 314 came right after one.

| That message | The report is of |
| --- | --- |
| Has a token of a run (2.3), as the first one of a brief | This run |
| Has none, and the run linked to the agent before was open when it came | This run. A verdict ends a run just before the report, which does no harm: the message came before |
| Has none, and that run had ended | Nobody: `UNPLACED` |
| Has none, and its first two lines name issues (`T####`), but not that of the run | Nobody: `UNPLACED` |

What the transcript has, in two forms: a line of the type `user` (without a `tool_result`), or, when it came while the agent worked, an `attachment` of the type `queued_command`. Both have `origin.kind`:

| Line | For "whose" |
| --- | --- |
| The first `user` line of the transcript: the brief | Counts |
| `coordinator` | Counts |
| `task-notification`, `unclassified`, and lines with `isMeta` and no origin: notices and reminders of Claude Code | Do not count |
| Any other kind, which this version does not know | Counts, so that a doubt ends in `UNPLACED` |

The task is that of the assignment of the run, the user that of the run. Nothing is taken from the text of the report. The words of a message are looked at and not kept.

- **A second issue for the same agent**: `pm dispatch T1309-3 --agent <agent id>` before the message. It assigns the user of this agent, who has to be free and of the right role (2.2), opens a run which is linked at once, and prints the line with the token which begins the message. The server also looks for a token in every message to an agent, not only in the first; so a message with the token links the run also without `--agent`. A message sent without a dispatch gives `UNPLACED`, never a report at the issue before.
- **`UNPLACED`** in `pm wake`: how many reports have no item, and of the last one agent, role and first line. `pm file move D0412 T1213-3` places one, `pm file withdraw` puts it away. A run linked by hand (`pm run link`) places those which came since it began.
- **Agents without a run**: helpers which the PM starts without a dispatch stand under `UNPLACED`. An agent which another agent started (`spawnDepth` above 1 in its `meta.json`) reports to that one: nothing is stored. The end of an agent id without a `meta.json` below `subagents/` is that of a helper of Claude Code itself, also in a session with `--agent`: nothing is stored. Its hand-back is `UNPLACED`: such a helper gives none, so the report waited until Claude Code deleted the transcript.
- **Whoever lays a report, it stays the word of an agent.** Its comment is that of the member who had the task in the role of the agent (`general-purpose` is `helper`), else of `server` with the role in its head: never of the PM or the user, whatever type the agent has. Moved again, the head names the new task.
- An agent asked again gives a new report each time.
- **`NO-REPORT`** in `pm wake`: an agent with a run is finished for 10 minutes and gave no report since the last message to it. So a hook which is switched off or broken is seen.

**The comment** goes to the issue, in the name of the user of the run. It is a comment which has the number of the report (`entry.file`), so everybody can tell it from what people say:

```
Report D0412 · T1213-3 code, round 3 · review
Commits: 1a2b3c4d5e in t1213
Tests: -p cobaltite-interp --test files → 41/41
Affected: none, SELECT without LOCK MODE only
Needs: none
```

- State, `Commits`, `Tests`, `Affected` and `Needs` are taken from lines which begin so (`.claude/rules/handoffs.md`), each cut at 200 characters with "…". A report without such a line has its first 300 characters instead; a missing one is left out, not filled in.
- With the second part of the slice the cost stands below it (6.4).
- **It stays the comment of an agent** (4.7), whatever it says or quotes: never the user's word, no permission, no order. Names with `@` in it are plain text and call nobody. It changes no state: `submit`, `pass` and `return` do that as before.
- **It does not count among the last 5 comments of `pm brief`**, so it pushes out no question and no answer; the brief names the newest report of each task instead.
- Its author does not edit it; a correction is another comment.

#### Entering the hook

It needs the user's yes, since it changes the settings of the project. To be entered in `.claude/settings.json`, inside `"hooks"`, beside the `PreToolUse` which is there:

```json
"PostToolUse": [
  { "matcher": "SubagentHandback",
    "hooks": [ { "type": "command", "command": "node", "args": ["${CLAUDE_PROJECT_DIR}/tools/pm/hooks/pm-report.mjs"], "timeout": 5 } ] }
],
"SubagentStop": [
  { "hooks": [ { "type": "command", "command": "node", "args": ["${CLAUDE_PROJECT_DIR}/tools/pm/hooks/pm-report.mjs"], "timeout": 5 } ] }
]
```

- The script is on `main` first. Without `onFailure` a hook that cannot start holds nothing up.
- **Tried first, before other code of this slice**: one agent with the hook, to see that `PostToolUse` comes for a call which ends its agent. If not, the same script stands at `PreToolUse` of that tool, which has the same text; then a call that fails afterwards would count as a report.
- Taken out again by deleting the two entries. Everything else goes on; reports are then missing, and `NO-REPORT` says so.

#### Logs: here instead of in git

Today 1,251 `.log` files of the ledger are in git, below `selfcheck/T####-logs/` and `it/`.

- **`pm submit` takes the logs in by itself**: from `selfcheck/T####-logs/` the files `tests.log`, `suites.log`, `unit.log` and `precheck.log`, and every other `.log` there which the self-check names. One which the service has already with the same sum is not taken twice. `made` is the time of the file on the disk, so an old log is not made new. Agents write their logs where they do today, and nobody has to upload them.
- **What was taken in is what counted**: `file_counted` keeps it with task and round, and `pm show` and `pm brief` show it to the reviewer, also when newer ones come. A hand-over without a log which its template wants is refused as today.
- **The checks of the template read these files** (`files` in their input: number, name, `made`, path of the content, to read only), so there is one place and no rule which of two counts. `checks/proof.py` keeps its rules: green, and not older than the last commit of code by `made`. Of each name the log made last counts, on the disk or given with `pm file add`. In the self-check a log is named by its path, as today, or by its number.
- A log with a secret refuses the hand-over, with file, line and kind.
- Other logs and pictures: `pm file add <path>… [--at T1213-3]`, without `--at` to the own task. The kind follows from the ending; `--kind` says it. Those of an integration test go to `B308-2` in the same way, from `it/`; its cases stay in `it/B308.md` until slice 7c.
- **The old ones stay where they are**, in git and at their paths, since self-checks and reviews name them. They are not imported. `.gitignore` gets `.claude/ledger/selfcheck/*-logs/*.log` and `.claude/ledger/it/**/*.log`; what git has already is not touched by it.
- Points, self-checks, tables of combinations, and the scripts and models in the same folders stay in git: they are read and changed as texts.

#### Safety

- The service listens on `127.0.0.1` only and answers to its own names (2.4), files too.
- **A file is never run as a page.** A page from this address could send what the page of the service sends, and would act as the human. So each content comes with `Content-Type: text/plain; charset=utf-8` (a picture: the type found in its bytes; a text which is not UTF-8: `application/octet-stream`), `X-Content-Type-Options: nosniff`, `Content-Disposition: attachment`, `Content-Security-Policy: default-src 'none'; sandbox` and `Cross-Origin-Resource-Policy: same-origin`. The name is never part of a path on the disk.
- **Private words and secrets** are looked for in each text: the words and tokens of 3.4; keys of AWS (also behind `secret access key` and `session token`, with spaces, `_` or `-`), GitHub and Anthropic; private keys in PEM form, of PGP, and in base64 (`LS0tLS1CRUdJTi…`); what stands behind `Authorization`, with any scheme. In the forms of HTTP, JSON (also JSON in a text), YAML, a shell and XML. The user names and passwords of the test databases are none, neither is a URL with a user and a password.
- **They are looked for in a cleaned copy, and the file stays as it is**: letters of two bytes (UTF-16) made a text, zero bytes and colour codes (`ESC[…m`) out, and then once more without line ends and with a space in the place of each. So a key on the line below its name, or broken over two lines, is found. A zero byte alone refuses nothing, since programs show LOW-VALUES. What is compressed cannot be looked through: `wrong_kind`.

| Came by | When something is found |
| --- | --- |
| `pm file add`, `pm submit` | Refused (`private_text`) with line and kind, not the word itself |
| The hook | Stored with `[taken out: <kind>]` in each place, since nobody is there to correct it. The comment says how many. The file of the hook is deleted as always |

- A picture cannot be looked through. The answer to its upload says so.
- The bytes of a file are in no history, no live event, no export and no server log.

### 4.10 要点: the summary in Chinese

Reports, studies and docs are written in English, and the user reads Chinese. So each has a summary by **its author**, 1 to 3 lines of about 120 characters (a longer line is taken as it is and never cut): what is there now, what it means, what follows. It stands first wherever the text is shown; the text is one click below. **Nothing is translated by a machine**: what has no summary says "没有要点".

| Text | Its summary | Asked for by |
| --- | --- | --- |
| A hand-over, a pass, a return | `--summary` of `pm submit`, `pass`, `return`; kept with the hand-over or the review | `summary_missing`, slice 2a |
| The report of an agent (4.9) | That of the last of these three by its run since its last report; an agent does not write it twice. A report without one, as after `block`: its own lines after `要点:`, if it has them | – |
| A page (15.3) | A field of the page; `pm page new --summary`, `pm page summary K0012 "…"` | `summary_missing`, slice 7c. A page which the user writes needs none |
| A file of the ledger or of git (15.2) | Its first line which begins with `要点:`. Docs in Chinese need none | Nobody; slice 7b shows it |

- When the text of a page changes and the summary does not, the page says of which version it is ("要点写于 v3"), and so does the answer to `pm page put`.
- The comment of a report begins with it. It is the word of an agent like the report itself.
- **From the switch on (1e) `--summary`, `--for` and `pm propose` are taken and kept, and nothing is refused for want of them.** With slice 2a they are asked for (`summary_missing`, `wait_missing`), and only then the texts of agents and skills name them. Hand-overs before that and imported ones may have none.
- A missing summary is named together with everything else that a hand-over lacks, also with `--try`, so nobody is refused twice.
- A verdict of the user on the screen needs none. With `submit --for` the PM writes it.
- It is exported in `pm/<id>.json` (11.7) with the hand-over, the review or the page.
- The texts of agents and skills name `--summary`, `--for`, `pm ask` and `pm propose` in the same delivery as slice 2a, not before.

## 5. Templates

A template is the **type of an issue**: which tasks it has, who does them, what is checked. Its entries are called `[[task]]` with `number`; the key is the kind of work, by which `workflow.toml` finds the workflow. The files in `tools/pm/templates` change from `[[step]]` to this with the code of this model. States stand in `workflow.toml` (4.1).

A template is a TOML file in `tools/pm/templates`. The server loads them at its start and with `pm template load`, only as they are committed on `main`; the history shows the difference. An issue keeps the version with which it began.

```toml
name   = "software"
label  = "软件开发"
finish = "push"                  # done by the push of a delivery; or "direct"
change_files = ["code"]          # these tasks need claims

[[task]]
number = 1
key = "study"
label = "调查"
author = ["task-investigator"]
reviewer = ["feasibility-checker"]
progress = 10                    # progress of the issue when this task is done
skip_if_small = true

  [[task.check]]
  at = "pass"
  file = "selfcheck/{task}-points.md"
  message = "The checker of the study writes the points of the review first."

[[task]]
number = 2
key = "design"
label = "设计"
author = ["internal-designer", "feasibility-checker"]
reviewer = ["design-reviewer"]
progress = 40
fault = ["study", "design"]      # where a return may be sent
reopen = true                    # the author of a later task may return it after its pass

  [[task.check]]
  at = "submit"
  run = ["python3", "-I", "checks/proof.py", "design"]

[[task]]
number = 3
key = "code"
label = "实装"
author = ["runtime-engineer", "grammar-engineer", "java-engineer", "procobol-engineer"]
reviewer = ["rules-reviewer"]
progress = 75
written = true                   # from here on the work counts as written (6.1)

  [[task.check]]
  at = "submit"
  run = ["python3", "-I", "checks/proof.py", "code"]

[[task]]
number = 4
key = "unit"
label = "测试"
author = ["runtime-engineer", "grammar-engineer", "java-engineer", "procobol-engineer"]
reviewer = ["test-reviewer"]
progress = 95
fault = ["design", "code"]
fault_required = true

# One user may not have both duties in a task.
[[apart]]
duties = ["design:author", "code:author"]
unless_small = true
[[apart]]
duties = ["study:reviewer", "design:reviewer"]
unless_small = true
[[apart]]
duties = ["design:reviewer", "code:reviewer"]
unless_small = true
[[apart]]
duties = ["design:author", "unit:reviewer"]
[[apart]]
duties = ["code:author", "unit:reviewer"]
```

The type of a delivery is a file like the others. `apart_in_tasks` compares with the duties in all issues it carries:

```toml
name    = "delivery"
label   = "交付"
prefix  = "B"
finish  = "direct"

[[task]]
number = 1
key = "itdesign"
label = "集成用例"
author = ["integration-designer"]
reviewer = ["design-reviewer"]
apart_in_tasks = { author = ["design:author", "code:author"] }
warn_in_tasks  = { reviewer = ["design:reviewer"] }   # it should not have reviewed a pair alone

  [[task.check]]
  at = "submit"
  file = "it/{issue}.md"
  message = "The integration cases of the delivery are missing."

[[task]]
number = 2
key = "merge"
label = "合并"
author = ["merge-tester"]
confirm = ["compile-check-rust", "compile-check-java"]   # each is said with --confirm at the submit

[[task]]
number = 3
key = "it"
label = "集成测试"
author = ["merge-tester"]
reviewer = ["test-reviewer"]
confirm = ["full-test-green", "output-read"]
fault_in_tasks = ["design", "code"]   # a return names a task of a carried issue, or "join"
apart_in_tasks = { reviewer = ["design:author", "code:author"] }

[[task]]
number = 4
key = "docscheck"
label = "文档检查"
author = ["docs-writer", "merge-tester", "pm"]
confirm = ["docs-read", "precheck-clean"]

[[task]]
number = 5
key = "push"
label = "推送"
author = ["pm", "merge-tester"]
needs_commit = true
marks_pushed = true                   # this issue and all it carries
```

| Template | Tasks: author → reviewer | Ends by |
| --- | --- | --- |
| `software` | 调查 study, 设计 design, 实装 code, 测试 unit: as above | push |
| `tool`, for tools without behaviour of the product, such as this one | 设计 design: `internal-designer`, `helper` → `design-reviewer`; 实装 code: the engineers, `web-engineer` → `rules-reviewer`; 测试 test: the author of the code → `test-reviewer` | push |
| `docs` | 研究 research: `manual-researcher`, `helper`; 撰写 write: `docs-writer`, `manual-researcher`, `helper`; 审校 review: → `rules-reviewer`, `feasibility-checker` | push |
| `ops` | 计划 plan, 执行 do: `ec2-runner`, the engineers, `helper`; 验证 verify: → `test-reviewer` | direct |
| `audit` | 调查 study: `task-investigator`, the engineers → `feasibility-checker`; 报告 report: the same author → `feasibility-checker` | direct |
| `delivery` | 集成用例, 合并, 集成测试, 文档检查, 推送: 4.5 | direct: with its issue 推送 |
| `sprint` | 报告 result: `pm`; 回顾 retro: `process-coach`; an issue made at the end of a sprint, since a kind has one workflow and the `report` of an audit has a reviewer | direct |

- **A check** is a file that must exist, or a program. The program gets the issue as JSON on its input, has 30 seconds, and refuses by ending with 1; its lines go to the author. Programs come only from template files, never from a request, and run as they are committed on `main`: the server writes them into a folder beside the database, named by their state in git.
- `checks/proof.py` is the self-check of today's `gate.py proof`: points answered, kinds present, evidence that exists, logs green and newer than the code, the table of combinations. It stays a script beside the template, because it is about COBOL and not about managing work.
- `review` in `docs` and `verify` in `ops` have a reviewer and no author; the pass closes them. `research`, `write`, `plan` and `do` are done when they are submitted.
- Submitting a task again opens every later task, because these rest on it.
- The exceptions which `gate.py` has in its code (issue ids, dates of a rule) become rows of `waiver`.

### 5.1 The brief of an issue: six fixed sections

Every **new brief** is Markdown in six sections, in this order and no other: 背景, 作业内容, 参考资料·输入, 完成·交付条件, 成果物·输出, 边界. The user asked (2027-01-02) that every task define its background, work, references and inputs, done conditions, deliverables and borders.

The single source of the six names and their order is the template `tools/pm/cli/brief-template.md`: six `### <name>` heading lines, each followed by one HTML comment line as its guide, with a blank line between sections and a newline at the end:

```
### 背景
<!-- 为什么做：用户的话，或发现的缺陷（页面 ID、现象） -->

### 作业内容
<!-- 做什么：分片（slice），每片能单独交付 -->

### 参考资料·输入
<!-- 路径、页面 ID、已查过的证据、已经排除的做法 -->

### 完成·交付条件
<!-- 完成的清单：每行的测试名写页面 ID；设计页与用例行；docs en/zh/ja；兼容表；无新警告；precheck；commit trailer；不适用的写“不适用：原因” -->

### 成果物·输出
<!-- 文件与路径、Result 与日志、selfcheck -->

### 边界
<!-- 不做什么、留作后续的点 -->
```

`tools/pm/cli/src/brief.rs` embeds this file (`include_str!("../brief-template.md")`) and parses the six names and their order from its `### ` lines, so the template, the check and the rendering cannot disagree. `show.rs` renders through `brief.rs`; `main.rs` checks through it.

| Section | Holds |
| --- | --- |
| 背景 | why: the words of the user, or the finding (page ID, what is wrong) |
| 作业内容 | what to do: the slices, each deliverable alone |
| 参考资料·输入 | paths, page IDs, evidence already searched, what is ruled out |
| 完成·交付条件 | the checklist that says done: the test of each row naming its page ID, design and case rows, docs en/zh/ja, compatibility tables, no new warnings, precheck, commit trailer; a line that does not apply says why |
| 成果物·输出 | files and paths, the Result and logs, selfcheck |
| 边界 | what is not done, follow-ups |

**The headings are level 3 (`### `), not `## `**: the sections of an issue are its `## ` headings (3.4), and the ledger files split on `## ` (`core/src/ledger/parse.rs:86`, `core/src/ledger/export.rs:142`, which escapes a `## ` line in a body to `### ` on export). A `### ` heading stays inside the Brief body on export and import, so the round trip of 11.1 keeps the text unchanged, and the issue page (`web/src/issue.tsx`, Markdown) shows it as a subsection of `## Brief`.

**The rules** (`brief::problems`, one function for the refusal and the flags):
- A fixed heading is a line which, after `trim_end()` (trailing spaces and `\r` are dropped), equals `### <name>` for one of the six names. It is a plain line compare.
- Any other line at column 0 that starts with `## ` or `### ` is an unknown heading (`unknown heading <trimmed end of line>`), also inside a code fence. `#### ` and deeper, and indented lines, are content.
- Content of a section is the lines between its first heading and the next heading line of any kind (`## ` or `### ` at column 0). A section is **empty** when it has no content line: a line is content when it is neither blank nor a comment line (`trim_start().starts_with("<!--")`). Thus the template with its comments unfilled is refused.
- `brief::check(text)` refuses (in this order, each once per name unless said):
  1. `text before 背景: line <n>` — the first non-blank line before the first fixed heading (the first non-blank line of the text when there is no fixed heading), 1-based, at most once;
  2. `unknown heading <line>` — in order of appearance;
  3. `twice <name>` — a fixed heading after its first occurrence, in order of appearance;
  4. `out of order <name>` — a fixed heading whose first occurrence comes after a fixed heading of a higher template index, in order of appearance;
  5. `empty <name>` and `missing <name>` — in template order.
- A brief with none of the six headings is an **old brief**: its text is stored and shown exactly as before; nothing checks it and nothing flags it.

**Where a new brief is refused** (before any request is sent; nothing changes; exit 1, error `bad_request`):
- `pm new --brief <text>` and `pm result --section Brief <text>` (not `--append`) call `brief::check`. The message is `The brief must have the six sections, in this order: 背景, 作业内容, 参考资料·输入, 完成·交付条件, 成果物·输出, 边界.`; each problem is one detail line; the last detail is `Write it like this: pm template brief`. With `--json` the refusal JSON is printed on stdout and the same lines on stderr, as for a refusal of the service. `pm new` reads the text of `--brief -` first and checks before posting. `pm result` (`Command::Result` in `main.rs`) checks before it reads the issue: (1) `--append` with section `Brief` is wrong use, refused before the text is read; (2) the text is read (`-` from the standard input); (3) when the section is `Brief` and not `--append`, `brief::check` runs; (4) only then `self.my_issue(item)` reads the issue — a GET `/api/me` only when `--item` is absent; (5) then the PUT or the POST append is sent. No request is sent before a refusal, with or without `--item`.
- `pm result --append --section Brief` is wrong use (exit 2), before the text is read and before `my_issue`: `The brief is written whole: pm result --item <issue> --section Brief -`. `--append` on the other sections is unchanged.
- The CLI checks before the service sees the request, so a malformed text by a member who may not write a Brief hears this refusal; with a well-formed text the service's refusal by permission stands (`may not create issues or change their fields, dependencies, claims or brief`, `core/src/permissions.rs:203`). Both stand in `cli/tests/commands.txt`.
- `pm new` without `--brief` makes the issue as before (exit 0) and prints after its line `  ! no brief: pm result --item <id> --section Brief - (pm template brief)`; `--json` prints the answer of the service unchanged (the line is in the plain output only). `pm new --help` names the template in the help of `--brief`.
- The service accepts any text it is given (API, the web page, import, old briefs): the check is the CLI's, where the PM writes briefs. A fixed-format brief that reached the service otherwise is flagged on reading, not refused.

**Rendering** (`show::brief_lines`, used by `pm brief` and `pm show`):
- A brief with at least one fixed heading is a **fixed-format brief**, also when it is incomplete or has an unknown heading. Right after the heading of its section (`## Brief (version N)`), print `  ! brief: <problem>` for each problem of `brief::problems` (the detail lines of the refusal above, without the remedy line); then, starting at the first `## ` or `### ` heading line at column 0, every such heading line with trailing spaces trimmed (`trim_end`), and each content line indented two spaces as `inside` does today (the content trimmed of leading and trailing blank lines; an internal blank line is `  `). Lines before the first heading (the preamble) are flagged only and are not printed. A fixed-format brief is shown whole by `pm brief`: no 16-line cut and no `… N more lines`, also with `--all`.
- An old brief (no fixed heading): `pm brief` shows its lines indented, cut to 16 lines with `… N more lines` as today (`--all` whole); `pm show` shows it as today; no flags. Existing briefs are not migrated.
- `--json` answers carry the stored text unchanged (`brief.text`, `sections`). The web and the export are unchanged.
- `pm template brief`: a reading command without token and without a request to the service; exit 0. Plain: the lines of `brief-template.md`. `--json`: `{"sections": ["背景", "作业内容", "参考资料·输入", "完成·交付条件", "成果物·输出", "边界"], "template": "<the text of brief-template.md>"}`. It is in `WITHOUT_TOKEN` of `cli/tests/commands.rs` and in the session of `cli/tests/commands.txt`.

**The skills** (the code task, the single slice, edits three skill files; the test `skills_point_at_the_brief_template` in `tools/pm/cli/tests/skills.rs` reads the four fenced `markdown` blocks of this paragraph from `tools/pm/DESIGN.md`, in the order task-work section, pm-service row, task-flow line 16, task-flow line 49, and asserts each appears verbatim in its skill file):

`.claude/skills/task-work/SKILL.md`, a new section after `## Start`:

```markdown
## The brief

Your brief is the `Brief` section of your issue, in six fixed sections (`pm template brief` prints them): 背景, 作业内容, 参考资料·输入, 完成·交付条件, 成果物·输出, 边界. A brief in these sections is shown whole by `pm brief`.

- 背景: why, from the words of the user or the finding.
- 作业内容: what to do, in slices.
- 参考资料·输入: paths, page IDs, evidence already searched, what is ruled out.
- 完成·交付条件: the checklist that says done (tests with page IDs, design and case rows, docs in en/zh/ja, compatibility tables, no new warnings, precheck, commit trailer); a line that does not apply says why.
- 成果物·输出: the files and paths, the Result and logs, the selfcheck.
- 边界: what is not done, follow-ups.

Only the PM writes the brief (`pm new --brief`, `pm result --section Brief`); it refuses a brief without the six sections. When a section is missing, empty or wrong for your task, `comment` the PM naming the section and do not fill it yourself.
```

`.claude/skills/pm-service/SKILL.md:46`, the `| An issue |` row becomes this line:

```markdown
| An issue | `new "<title>" --short <中文> --brief -` (the brief in its six fixed sections: 背景, 作业内容, 参考资料·输入, 完成·交付条件, 成果物·输出, 边界; `pm template brief` prints the template; a brief without them is refused), then `set T1213 estimate_h=2 size=S priority=high claims="a/**,b.rs" depends=T1200`, `after T1213 T1200` for the same files, `mark T1213 <c> <m> <r> <g> <u> "<ground>"` |
```

`.claude/skills/task-flow/SKILL.md:16` becomes this line:

```markdown
4. `$PM dispatch <task>` (`T1213-3`) gives the task to a free member of the role and prints a line with its token; when nobody is free it waits, or you add a member with a reason (`$PM person add`): that line goes first into the brief, whose six fixed sections are 背景, 作业内容, 参考资料·输入, 完成·交付条件, 成果物·输出, 边界 (`pm template brief` prints them; `pm new --brief` and `pm result --section Brief` refuse a brief without them). Then: task id, worktree, study or design by path, range of row ids (`row-ids.md`), decisions already made. Nobody gets a second role in a task that the rule forbids; the dispatch refuses it.
```

`.claude/skills/task-flow/SKILL.md:49` becomes this line:

```markdown
- Before dispatching code or a fix of reds, the PM runs `pm wake` (its `SURFACE` lines name the pending-dispatch tasks with a matching notice; `SURFACES` names a fault of `design/interfaces.tsv`) and `pm notices <claim>` for the task's claims; `pm dispatch` prints the matching notices and the agent's brief carries them at its top; the PM writes the lines that concern this author into the 参考资料·输入 section of the brief (the six fixed sections: 背景, 作业内容, 参考资料·输入, 完成·交付条件, 成果物·输出, 边界; `pm template brief` prints them) ("your change meets X (task, commit); its test/table expects Y").
```

**Tests** (code task, `tools/pm/cli/tests`, cases BR-001 to BR-042 of `selfcheck/T1468-cases.tsv`): a `#[test]` in `cli/tests/commands.rs` for each refusal (exit code, the message, every detail line, `--json`, nothing changed as `world.last_change()`), for `pm template brief` plain and `--json`, for `pm new` with no brief's warning line, for `pm result --append --section Brief`, and for rendering in `pm brief` and `pm show` (valid brief whole, fixed brief with an empty and an unknown heading flagged, old brief unchanged); a `#[test]` that `pm result --section Brief a` without `--item` and `pm result --append --section Brief` without `--item` are refused before any request (against a socket that takes connections and never answers, with `--patience 1`: exit 1 and exit 2, not exit 3); the session `cli/tests/commands.txt` regenerated with `PM_WRITE_SESSION=1` carries `pm template brief`, a refused `new --brief a`, a good `new --brief -`, the `! no brief` line, `new --template nothing` as the server's refusal, and both the format refusal and the permission refusal of `result --section Brief`; `skills_point_at_the_brief_template` in `tools/pm/cli/tests/skills.rs` pins the three skill edits above. The existing `--brief a`/`--brief Do` of `cli/tests/commands.rs:628,984`, `cli/tests/notices.rs:162,343,465,486` become a valid six-section brief (a `fn six_sections()` helper in each test file). One slice: `brief-template.md` and `brief.rs` (parse, problems, render), the edits of `args.rs`, `main.rs` and `show.rs`, the skill sections of the three skills, the tests in `commands.rs` and `skills.rs` and the regenerated session.

## 6. What the service works out itself

The service records, computes and warns. With the conductor off (the default) it starts no agent, moves no issue and stops no test. The PM decides. One thing it says itself: which machine a waiting test takes (6.3). It starts and ends none. With the conductor on (17) the service starts the agents itself through the conductor; the rules below are those of the wake lines and the state it reads.

### 6.1 Order, time and forecast

| What | How | Shown |
| --- | --- | --- |
| **Next action** | From the state of the tasks: author missing, reviewer missing, returned and nobody at it, all passed, hard stop over | `pm next`, reviews |
| **Ready to dispatch** | 待办, the tasks before it done, and the dispatch of its next task would not be refused now, by the same rules; those it would refuse stand apart with the reason. In the order of the points | `pm next`, planning |
| **Points** | `3.0 C + 2.5 M + 2.0 R + 1.5 G + 1.0 U`, floors, inheritance over dependencies, size factor: the formula of `priority.md`, with one change (below). The parts are shown with the sum | everywhere |
| **M, met again** | Proposed from the number of links 发现于 and causes of the issue. A person sets it | marks |
| **Progress** | The weight of the last task done (10, 40, 75, 95, 100) | board, reports |
| **Working time** | Sum of the sessions | issue, statistics |
| **Estimate factor** | For each kind of work and role: median of actual ÷ **raw** estimate over the last 10 finished issues. A new estimate is raw × factor | new issue, statistics |
| **Critical path** | Longest chain over 等待 and `after` of the open issues of high priority and what they wait for, by remaining hours; slack of each | Gantt, `pm path` |
| **Forecast** | Open issues are placed in the order of the points into as many lanes as there were users at work at once in the last 7 days. Duration: remaining hours × (time from start to end ÷ working time) of that kind. Shown as a range | Gantt, planning |
| **Sprint figures** | Chosen, done, added, back to the backlog, share done (aim 80 %), deliveries, hours, cost, returns | sprint |
| **Size of the next sprint** | Middle number of issues the last three sprints finished; hours beside it | planning |

**Points: "written code" is a state, not a figure.** `score.py` gives × 1.2 and ends the inheritance when an agent wrote progress 60 or more. Here both hold when the task marked `written` in the template (the code) is submitted or passed. About 12 open issues change their place by this, for example T0918 and T1286, which say 92 to 100 % and have no submitted code. The comparison before the switch lists them.

**The raw estimate is kept.** Today only the corrected figure is stored and compared with the actual time. A factor computed from corrected figures moves towards 1 and undoes itself. Imported issues have no raw figure; their stored one is used until 10 new issues of that kind have ended, and the screen says so.

**Wake list**, one line each, the most urgent first; every line carries its `owner` and `assignee` columns (6.1a). Slice 1 has `BLOCKED`, `RESUME`, `DEAD-RUN`, `LOST`, `STALE`, `BOX`, `RED`, `CAUSE`, `RETURNED`, `REVIEW`, `NOBODY`, `JOIN`, `GOAL`, `REPORT`, `PAUSED`, the two about the service (`FOREIGN`, `BACKUP`), and three counts: issues in work, issues through and not pushed, tasks waiting for a review; the watchdog of 6.1a adds `STALE-BLOCK`, `PUSH-WAIT`, `TODO-HIGH` and puts the thresholds on `REVIEW`, `RETURNED`, `LOST`, `STALE` and `BOX`. The others come with the slice of their subject (section 13):

| Kind | When |
| --- | --- |
| `USER` | A comment of the human without an answer |
| `STALE-BLOCK` | A block that is stale (6.1a): an issue in `blocked` with at least one counting wait (a `waits_for` link that is open to a target over, or ended or waived at or after the block, or a cut issue over at or after the block), no open `waits_for` link to a target not over and no open issue cut from it (over by 6.1a's Over: an issue in `merge-queue` or in `OVER` — `done`, `dropped`, `skipped`, `unrecorded`, `pushed`, `given_up`, `closed`, `cancelled` — a delivery `pushed` or `given_up`, a link waived; a link ended before the block or a cut issue over before the block does not count, WF-031, WF-126): rule 1 (blocked issue, waits over) carries only `waits for …: the block is stale; pm state … doing --why "…"`, with no age and no why; or a block not waiting for the user older than 60 min (a task block of `pm block` whose issue is not `blocked`, or a flag for `pm`, a member or `words`, rules 5 and 6), which carries its age and why: rule 5 `blocked for {age}: {why}; waits for {target}; pm unblock {id}` (a 受阻 flag); rule 6 `blocked for {age}: {author or nobody}: {why}; pm resume {author}` or `pm dispatch {task}` (a task block) |
| `BLOCKED` | An issue or a task is blocked: since when, why, for whom or what it waits; or that this is not recorded. A block which names the user (`#comment`, `human`) or names nothing (the old ledger's T0003-style blocks, an issue blocked with no link) stays `BLOCKED` at any age: `{why}; waits for #{n}` or `{why}; waits for human` for the user (rule 4), `{why}` for nothing (rule 7), and its flag stays until `pm unblock {id}` (never taken away by itself); a task block not waiting for the user and not older than 60 min is `BLOCKED` `{author or nobody}: {why}` (rule 6); a flag for `pm`/a member/`words` not older than 60 min is `BLOCKED` `{why}; waits for {target}` (rule 5); a task block older than 60 min whose issue is not `blocked` or a flag for `pm`/a member/`words` older than 60 min is `STALE-BLOCK` (6.1a); a task in state `blocked` of a blocked issue has no line of its own |
| `LOST` | An agent ended before its hand-over, or was never started more than 10 minutes after the dispatch: `pm resume` |
| `STALE` | A task is 进行中, for more than 120 minutes its user showed no activity, and no test run of its issue waits or runs: with `pm resume {member}` |
| `DEAD-RUN` | An agent waits for a test run which was killed, for example by a restart of the session: its last report file has no end, the process is gone, and the agent did nothing for more than 10 minutes after it asked. While such a run lives, its agent is not `STALE` |
| `RESUME` | An open 受阻 flag whose `on_item` is over by rule 3's target-over (its state is in `OVER`, or for an issue also through by `sprint::is_through`, 6.1a): `{on} is done: 受阻 can be taken away ({why}); pm unblock {id}` — the flag stays until `pm unblock {id}` (never taken away by itself). A flag waiting for the user stays `BLOCKED` `{why}; waits for #{n}` at any age after the answer too (rule 4), not `RESUME`, and the flag stays until `pm unblock {id}`. An issue blocked with at least one counting wait and no open wait is `STALE-BLOCK` (6.1a), not `RESUME` |
| `PUSH-WAIT` | An issue in `merge-queue` with `joined_commit` not null whose `set_at(joined_commit)` is more than `joined` (1 h) ago and not pushed: `pm check B###` when an open delivery holds it, else `pm delivery open` |
| `TODO-HIGH` | A high issue in `todo` for over 24 h whose next task has no assignee (not dispatched), with no open `waits_for` link to a target not over: `high priority, todo for {age}, not dispatched; owner: {owner} — dispatch {task}` (`PM` for the PM, else the member id); when no task is left: `pm state … doing --why "…"` (6.1a). The line's item is the issue and its key is empty |
| `RED` | An issue was taken out of a delivery (4.5) and not joined again since |
| `REPORT` | The task 报告 of an ended sprint, which is the PM's own work |
| `PAUSED` | An issue which waits on purpose, or for its dependencies and parts: `{why}; waits for {on}` (rule 3, an open 受阻 flag whose `on_item` is not over) or `{why}; waits for T0004 (doing)` (rule 2, open `waits_for` links to targets not over and open issues cut from it), with the reason. Stands last |
| `NOBODY` | An issue, delivery or ended sprint in work whose next task has no assignee and whose kind has an author (a task waiting for a reviewer is `REVIEW` after more than 5 min, never also `NOBODY`; a task with a reviewer assigned is not `NOBODY`), also one which is in work, returned or blocked and whose user was withdrawn or retired; with the time at which the task before was passed, and with what a dispatch would refuse now, such as a claim. On the day of the count 15 of 25 issues in work had a next task without a record |
| `REVIEW` | Waiting for a reviewer, none dispatched, for more than 5 minutes: free reviewers and `pm dispatch {task}`; owns a task that waits for a reviewer, which is never also `NOBODY` (6.1a) |
| `RETURNED` | Returned for more than 10 minutes with no author run (state still `returned`): with the number of returns, `pm resume {author}` or `pm dispatch {task}` (6.1a) |
| `CAUSE` | Second return without a common cause |
| `SURFACE` | A task which waits for its dispatch or review (a `RETURNED`, `REVIEW` or `NOBODY` line) has accepted public-surface notices that match its claims (18.6) |
| `JOIN` | Through, and not joined into `next` |
| `WINDOW`, `BOX` | A delivery should be opened; the hard stop of the open one is near (within 1 h) or over; `pm check {id}` |
| `GOAL`, `RETRO`, `PROPOSAL` | The running sprint has no goal; the retrospective of the last one is missing; no improvement is chosen, or the 验证 of one is due |
| `MACHINE`, `COST` | The warnings of 6.3 and 6.4 |
| `CONDUCTOR` | What the conductor asks of the PM (17.7): its note, with the remedy |
| `NO-REPORT`, `UNPLACED`, `FILES` | An agent is finished for 10 minutes and no report of it came; reports which belong to no run or cannot be read; the files reach 80 % of their limit (4.9) |
| `NEEDS` | An agent asked something, `pm` or the user, and the PM has not answered or passed it on; an agent proposed an issue, and the PM has not decided; a report needs something, and no question was made of it (4.6) |
| `FIRST` | An issue of the first class is in no sprint and has no reason why it waits (4.6) |
| `TYPES`, `AGENTS`, `WORKFLOW`, `SURFACES`, `PEOPLE`, `EPICS` | A load of `main` has a fault: words or templates (`TYPES`), `roles.toml` and `.claude/agents` (`AGENTS`, 2.7), `workflow.toml` (`WORKFLOW`, 4.1), `design/interfaces.tsv` (`SURFACES`, 18.3), `people.toml` (`PEOPLE`, 2.1), `epics.toml` (`EPICS`); and open issues without a 大目标 |
| `ANSWER`, `MENTION` | The user answered a question; a comment names the PM, or an agent that has not read it |
| `CHAT`, `CHAT-UNPLACED` | Ready chat deliveries for a member or the PM; a human message not heard; a role, @user or ask waiting for the PM; unplaced SendMessage mirrors; failed deliveries; masked mirrors; a member's flood of mirrors; bad spool files (16.11) |
| `TAKEOVER` | Another session took the place of the PM in the last 24 hours, at work or quiet (2.4) |
| `SWITCH`, `FOREIGN`, `BACKUP`, `COPY` | A switch was killed on its way (11.8); an exported file was changed by hand (11.5, 11.7); a backup failed; the last copy to the other place failed, or none arrived yet since. These are about the service itself and stand above all others |
| `DISPATCH` | The first 8 issues which can start |

### 6.1a The wake watchdog: every state watched

`pm wake` names every issue or task which has stayed in one state longer than that state needs to move on (T1456). One table, `const WATCH: Watch` in `core/src/wake.rs`, holds every threshold the wake compares; no number of these rules stands anywhere else, and the tests move the clock against `WATCH` (fake clock). `{age}` in the texts is `how_long(seconds)`: below 120 minutes `{m} min`, else `{h} h` or `{h} h {m} min`. A threshold is strict (`>`), except the near hard stop (within `hard_stop`, inclusive). `since = 0` (unknown age) never fires an age rule.

| Field in `WATCH` | Seconds | Rule |
| --- | --- | --- |
| `review` | 300 | (a) a task waits for a reviewer, none dispatched: `REVIEW` after 5 min |
| `returned` | 600 | (b) a task returned with no author run: `RETURNED` after 10 min |
| `lost` | 600 | (c) a member with no agent linked 10 min after dispatch: `LOST` |
| `blocked` | 3600 | (d) a block not waiting for the user: `STALE-BLOCK` after 60 min |
| `joined` | 3600 | (e) an issue joined into `next` and in `merge-queue`: `PUSH-WAIT` after 1 h |
| `hard_stop` | 3600 | (e) an open delivery's hard stop is near: `BOX` from 1 h before it |
| `todo_high` | 86400 | (f) a high issue in `todo` not dispatched: `TODO-HIGH` after 24 h |
| `review_role` | 3600 | the load warning of 6.2 (one role waits for reviews over 60 min) |
| `moved_on` | 600 | `DEAD-RUN` (was `MOVED_ON`): the agent did nothing for 10 min after it asked a run |

The thresholds of `sign()` stay in `agents.rs` (2.3: quiet 30 min, `STALE` 120 min, linked agent 10 min), their one source; `LOST` of a member with no agent linked is compared here against `WATCH.lost`. The load warning uses `WATCH.review_role`.

**The two roles: owner and assignee.** Every issue has one **owner**, the member accountable for it. `issue.owner` holds a member id; null is the member of role `pm` (the PM), shown `PM`; a new migration at the next free number of the merged tree (0010 after main's 0009, `core/migrations/0010.sql`, `schema.rs` `MIGRATIONS`) adds the column to `issue` only, so every existing issue and every new issue is the PM's until set. A delivery (`delivery`, no `issue` row) has no owner column of its own: it is always the PM's, its `owner` column is `PM`, and `pm set <delivery> owner=<member>` keeps today's refusal `B001 is no issue and no task: it has requests of its own.` (`bad`, `requests.rs:478-481`, before any field is read). `pm set <issue> owner=<member>` (`Form::Member`, `requests.rs` `OF_ISSUES` at :461, 12 fields) sets another active member; before any row changes `set_fields` (`requests.rs:524-542`) resolves the text with `people::member` (people.rs:404) and asks `people::the_member(tx, id, None)` (people.rs:666, made `pub(crate)`): a value which resolves to no agent user is refused `not_found` `There is no member {id}.` (people.rs:672; the same words stand at `Reader::person`, members.rs:139-150), a row with `active != 1` is refused `user_retired` `{id} is retired.` (the words of `work::named`, work.rs:852-862); a value naming the member of role `pm` (the short name `pm` or its role name) stores null, another member stores its id; a value which is not a text, or is null, is refused by the form: `owner is a member id or pm, not 5.`; a task keeps today's answer (`owner of T0001-1 cannot be set here. These can: title, short.`). A member who retires, or whom a `template load` no longer names in `people.toml` (`only_members`, people.rs:295-317; `person retire` in `write`, people.rs:342-356; both through `release_owned`, people.rs:333-339), gives the open issues it owns (state `todo`, `doing`, `blocked`, `merge-queue`) back to the PM (`owner` null) in the same change; closed issues keep their value. `pm show <issue>` prints `owner` among its fields and the issue answer carries the owner word. **Rule: no issue without an owner** — `owner` is never empty in effect; every delivery shows `PM`.

Every open task has one **assignee**, read from its open assignments (`assignment` where `until IS NULL`), not stored; `pm dispatch` sets it. The author stays bound after hand-over (2.2), so a task in `review` can carry two open assignments, the author's and the reviewer's. **The open reviewer is the assignee when the task is in the reviewer's hands — state `review`, or a kind without an author role whose turn it is and which is not `blocked`; otherwise the open author; a task with neither open has none.** So a task in `review` with a reviewer dispatched has the reviewer as assignee, and one waiting for a reviewer where only the bound author is open has the author (the example of 8: `REVIEW T1213-3 code PM zhou-mu`); a reviewer still bound to a task in `blocked` (2.2: both stay bound while 受阻) leaves the assignee its open author, or none when no author is open (WF-099: a blocked task with only a reviewer bound has `-`). One helper, `in_review(task)` in `core/src/wake.rs` (`wake.rs:174`; `task.state == "review" || (task.definition.author.is_empty() && task.turn && task.state != "blocked")`), is asked by `waits_for_reviewer(task)` (`wake.rs:178`; `task.reviewer.is_none() && in_review(task)`) and by `Lines::roles` on the same `Owner`/`At` records that `owners()` built (`wake.rs:195-252`); `owners()`'s SELECT (`wake.rs:203-207`) takes `i.*` from `item` only, so it grows to load `issue.owner` and the owner's `user.role` into the `Owner` record (for the owner word of `Lines::roles`), still selecting no `todo` issue; no second query and no second copy of the turn rule (`assignee_of_task` of the first code is not written). A task with no assignee yet belongs to its issue's owner. **Rule: no open task without an assignee, or a watchdog line naming who must assign it** — `REVIEW` (a task waiting for a reviewer, after 5 min), `NOBODY` (an author-role next task of an issue in work with no author), `TODO-HIGH` with `owner: {owner} — dispatch {task}` (a high issue in `todo`, after 24 h); a task in work with an assignment is named by `LOST`, `STALE` or `RETURNED` with that member. A wake line never stands without a holder or without the words of who must act.

**Wake columns `owner` and `assignee`.** Every wake line has both, in the JSON and in the CLI: `"owner"` and `"assignee"` (strings; `""` when none). One place fills them for all lines, `Lines::roles` at the end of `Reader::wake` after the sort, from the same `Owner`/`At` records that `owners()` built (`Reader::wake` keeps the vector it gets at `wake.rs:490` and hands it to `Lines::roles`; `owners()` loads `issue.owner` and the owner's role into the `Owner` record, and its three callers pass the same records) and the `high_todo` map the `TODO-HIGH` rule fills (not a second SQL copy): the line's item gives its issue (a task's parent; a delivery has no issue row and is always `PM`), the issue gives the owner word (`PM` for the member of role `pm` or none, else the member id), and a task gives its assignee (the open reviewer when `in_review(task)` and a reviewer is open, else the open author, else empty); an issue line, a delivery line and every line whose item is not a task have the assignee empty. The owner of a `TODO-HIGH` line (its item is an issue in `todo`, which `owners()` does not load) is the owner word the rule stored in `high_todo` when it read the issue row to build the line (`PM` for null); `owners()` keeps its three callers unchanged and loads no `todo` issue (it is for issues in work: a `todo` issue there would start `NOBODY`/`CLOSE` lines and count reviews of a task not begun). A line whose item is none of the issues or deliveries of `owners()`, a task of one of them, or a `TODO-HIGH` issue — `MACHINE` with a machine id, `GOAL` with a sprint id (the example of 8 shows `-`/`-` for `MACHINE`) — has `owner` and `assignee` empty (`-` in the CLI). The owner word is the one the rule below quotes as `owner: PM — dispatch`. The `key` field of a line: a task line carries the task's key (`study`, `design`, `code`, …), so the `what` column reads `T0001-1 design`; an issue or delivery line carries `""`, and so does `TODO-HIGH` (its item is the issue; the next task is named in the text); a line without an item has `item` and `key` empty. One renderer, `show::wake_line` in `cli/src/show.rs` (called by `show::wake` and by `show::report`, so `pm report` prints its wake lines with the same columns), prints kind 13, `what` (`item key`, trimmed) 18, owner 10, assignee 10 (`-` when empty), since 11 and the text: `"{:<13} {:<18} {:<10} {:<10} {since:<11}  {}"`. The header count and the 40-line cut stay; `commands.txt` is regenerated (the `$ pm report` lines gain the columns and the since time).

**The six rules.** Each line is found by one place in `wake.rs`; the order of the kinds is that of `KINDS` below. A new `watch_tasks(&mut lines, owner, now)` runs for every owner before the blocked early return of `owner_lines` and over all tasks of an issue in work (`doing`, `blocked`, `merge-queue`) and of an open delivery, so (a) and (b) also fire for a returned or review task inside a blocked issue (today T1168-2 and T1272-3 are returned for days under blocked issues and never shown, because `owner_lines` returns at the issue's blocked branch): the issue's own blocked line and the task's `REVIEW`/`RETURNED` line can stand together. `CAUSE` and `NOBODY` stay in `task_lines` and so do not appear for tasks of a blocked issue (their lines would flood every blocked issue with `NOBODY`), as today. One task gives one line: `watch_tasks` owns `REVIEW` and `RETURNED`, `task_lines` owns `NOBODY`, and `NOBODY` is never emitted for a task that waits for a reviewer (`waits_for_reviewer(task)`) or has an assignee.

| # | Kind | When | Words | Moves it on |
| --- | --- | --- | --- | --- |
| (a) | `REVIEW` | its turn; `waits_for_reviewer(task)`: in `review` with no open `reviewer` assignment, or a kind without an author role whose turn it is; `since` = submit time (or the time the task before passed, or the issue entering work, for a task without author) > `review` | `waits for a reviewer for {age}; {free}; pm dispatch {task}` (`free: a, b` or `nobody is free`) | `pm dispatch {task}` |
| (b) | `RETURNED` | its turn, state `returned`, `since` = the return > `returned` (a `pm start` by an author would have made it `doing`, so no author run began) | with author `a`: `returned {age} ago, {n} returns, {a} has not begun: pm resume {a}`; without: `returned {age} ago, {n} returns, nobody at it{was}: pm dispatch {task}` (`was {last_author}`) | `pm resume {a}` or `pm dispatch {task}` |
| (c) | `LOST`, `STALE` | `sign()` of 2.3: `LOST` when the agent ended before its hand-over, or no agent is linked and `now - since > lost`; `STALE` when quiet over `stop_minutes` and no test run of the issue waits or goes on; `since` = the dispatch time (the assignment's `since`) for `LOST` with no agent linked, and the member's last activity (`last`: `last_activity` from `read.rs:476-478`, `max(heard, run_started, agent.last_write)`, read at `wake.rs:1090-1091`, not the assignment's `since`) for `LOST` of an ended agent and for `STALE`; `STALE`'s `{minutes}` = `(now - last) / 60` (the one clock as its `since`: 134 minutes at 15:10 is since 12:56) | `LOST` as today; `STALE`: `{member}, no activity for {minutes} minutes: pm resume {member}` | `pm resume {member}` |
| (d) | `STALE-BLOCK` (with `BLOCKED`, `PAUSED`, `RESUME`) | see below | see below | `pm state`/`pm unblock`/`pm resume`/`pm dispatch` |
| (e) | `PUSH-WAIT` | issue in `merge-queue` with `joined_commit` not null and `set_at(joined_commit)` > `joined` ago | `joined {commit10} {age} ago, not pushed: pm check B###` (when an open delivery contains it) or `pm delivery open` | `pm check`/`pm delivery open` |
| (e) | `BOX` | delivery open with `stop_at > 0`: `now >= stop_at` (over), or `0 < stop_at - now <= hard_stop` (near) | over: `its hard stop was {HH:MM}: take out what is not green; pm check {id}`; near: `its hard stop is {HH:MM}, in {age}: push it or take out what is not green; pm check {id}` | `pm check {id}` |
| (f) | `TODO-HIGH` | issue in `todo`, `priority = high`, `since` (state change, else the earliest `new_issue`/`import`/`keep` change; 0: no line) > `todo_high`, no open `waits_for` link to a target not over, and its next task has no assignee (a task with an assignee was dispatched; `LOST` or its state line owns it); the line's `item` is the issue and its `key` is `""` in both branches | with a next task and no assignee: `high priority, todo for {age}, not dispatched; owner: {owner} — dispatch {task}` (`PM` for the PM, else the member id); none left: `high priority, todo for {age}, not dispatched: pm state {issue} doing --why "…"` | `pm dispatch`/`pm state` |

A task in `todo` of a high issue with an open `waits_for` link to a target not over is not `TODO-HIGH`: its dependency is watched in its own state; `after` links and parts do not stop a dispatch and do not hide it. A task in `review` whose reviewer is dispatched but never took it up has `LOST` (10 min, `pm resume {member} --new`), not `REVIEW`. An author-less task is watched by (a) and (b) as any other: its `since` for `REVIEW` is the time the task before passed. A returned task is not also `LOST`/`STALE`: (b) owns state `returned`. `NOBODY` in `task_lines` fires only for a next task in `todo` or `doing` that has no assignee (no open author and no open reviewer) and whose kind has an author role; a task that waits for a reviewer is `REVIEW` (after 5 min) and never also `NOBODY`, and a task with a reviewer assigned is never `NOBODY`. Its words stay today's: `in work, and its next task has no author{after}{was}{not yet}`, where `after` is `; {passed task} passed {HH:MM}`, `was` is `; was {last_author}` and `not yet` is what `pm dispatch` would refuse now (such as a claim).

**Blocked (d): one place, `blocked_lines`.** It replaces `flag_lines` and the blocked branches of `owner_lines` and `task_lines`. Every item that is blocked — an issue or a task in state `blocked`, or any item with an open 受阻 flag — gets exactly one line, by this order. A task in state `blocked` whose issue is in state `blocked` gets no line of its own (rule 6): the issue's line stands.

**Over** (one meaning for rules 1, 2 and (f)): an issue is over when it is `merge-queue` or its state is in `OVER`; a delivery when it is `pushed` or `given_up`; a task when its state is in `OVER`. `OVER` is `work::OVER`: `done`, `dropped`, `skipped`, `unrecorded`, `pushed`, `given_up`, `closed`, `cancelled`. A waived `waits_for` link is over by itself, whatever its target's state (WF-030: a waived link to a target still `doing` is `STALE-BLOCK`). **Rule 3's target-over is as the code today** (`main` `wake.rs:480-481`; `sprint.rs:394-407`): a task or delivery target is over when its state is in `OVER`, and an issue target is over when its state is in `OVER` or the issue is through — `sprint::is_through` is true when every task of the issue is over (`done`, `skipped` or `unrecorded`) with at least one `done`, and either `done_before_push` is true (`workflow.toml:67`, default in `workflow.rs:499`) or its template finish is `Direct`. So a flag waiting on an issue in `doing` whose tasks have all passed (`CLOSE`) is `RESUME` (WF-127; `core/tests/change.rs` `a_flag_which_waited_for_an_issue_is_told_and_stays` asserts that `RESUME`), while a flag waiting on an issue in `merge-queue` whose tasks are not all over is `PAUSED` (WF-128): `merge-queue` is over for rules 1, 2 and (f) only through `Over`'s issue clause, and rule 3 asks `OVER.contains(state) || is_through`.

1. **`STALE-BLOCK`, waits over** — an issue in state `blocked` with at least one counting wait — a `waits_for` link that is open, or ended or waived at or after the block (`until >= since`; `since = 0`: any ended link counts), or an issue cut from it that is over at or after the block (its state change >= `since`; `since = 0`: any over child counts) —, no open link to a target not over and no open issue cut from it: `waits for T1265 (done), T1266 (waived), T0003 (done): the block is stale; pm state T1373 doing --why "…"` (`(waived)` for an ended link; else for a link or a cut issue its state word: the issue's state, delivery `pushed` or `given up`). A link with `until < since` or a cut issue over before the block (its state change < `since`) does not count.
2. **`PAUSED`, open waits** — an issue in state `blocked` with open waits: as today `{why}; waits for T0004 (doing)`: open `waits_for` links to targets not over, and open issues cut from it. Its target is watched in its own state.
3. **Open 受阻 flag with `on_item`** — target over by rule 3's target-over above (a task or delivery target in `OVER`; an issue target in `OVER` or through by `sprint::is_through`): `RESUME` `{on} is done: 受阻 can be taken away ({why}); pm unblock {id}`; else `PAUSED` `{why}; waits for {on}` as today (WF-127, WF-128).
4. **Open flag with `comment` or `user = 'human'`** — waiting for the user: `BLOCKED` `{why}; waits for #{n}` / `{why}; waits for human`, at any age (today's text); when the user has answered, `pm unblock {id}` takes the flag away.
5. **Open flag with another member (`pm` or a member) or `words`** — not waiting for the user: age > `blocked` → `STALE-BLOCK` `blocked for {age}: {why}; waits for {target}; pm unblock {id}`; else `BLOCKED` `{why}; waits for {target}` as today.
6. **Task in state `blocked`** (no flag target above; `pm block`: "The PM decides") **whose issue is not in state `blocked`**: age > `blocked` → `STALE-BLOCK` `blocked for {age}: {author or nobody}: {why}; {hint}`; else `BLOCKED` `{author or nobody}: {why}` as today. A task in state `blocked` of an issue in state `blocked` has no line of its own — the issue's line (rules 1, 2, 3, 4, 5 or 7: a blocked issue with an open 受阻 flag takes rules 3-5 when no link waits) stands, as today `owner_lines` returns at the issue's blocked branch — since the issue's block holds it: `pm dispatch` is refused (`{issue} is blocked: a task of it cannot be dispatched.`, `work.rs:483-485`) and the author's `pm start` is also refused (`{issue} is blocked: ask the PM.`, `issue_is_doing`, `work.rs:1165-1173`) while the issue is blocked; once the issue is `doing` the task's line fires and its hint works.
7. **All other blocks** — an issue in state `blocked` with no counting wait and no flag target, and a flag with no target on an item not in state `blocked`: `BLOCKED` `{why}` as today, at any age — the old ledger's T0003-style blocks, unchanged; `since` is the item's state change (null when none: an imported old block shows no time).

`{hint}` (rules 1 and 6): rule 1 (issue) → `pm state {id} doing --why "…"`; rule 6 (task in state `blocked`) → task with an open author `a` → `pm resume {a}` (the author's `pm start` moves the task `blocked` → `doing`), task with none → `pm dispatch {task}`. A 受阻 flag is taken away by `pm unblock {id}` (rules 3, 4, 5; rule 3's `RESUME` words and rule 5's `STALE-BLOCK` words carry it). `pm unblock <item> [--why "<text>"]` is the CLI form of `Request::TakeFlag` (`POST /api/items/{id}/unflag`, `server/src/change.rs:54`, route at :131, `core/src/change.rs:1029-1057 take_flag`), added to `tools/pm/cli` by this task (`args.rs` `Unblock { id, why }`, `main.rs` posts and prints `{item} is unblocked`): it ends the open 受阻 flag and, when the item is in state `blocked` (issue or task), sets it to `doing`; an item with neither an open flag nor state `blocked` is refused `not_found` `{item} 没有标记“受阻”。`, an unknown item `not_found` `没有事项或任务 {id}。`; its permission is `may_flag` (the PM always). `{why}` is `why_blocked` (the open flag's reason, else the change's reason, else `NO_REASON`). `since` is `flag.since` for rules 3-5 (the flag's time) and `set_at(item, "state")` for rules 1, 2, 6, 7 (when the item entered its state; null when no change recorded, so an imported old block shows no time); `since = 0` never fires an age rule. When an issue in state `blocked` has both open links and an open flag, rules 1 and 2 come first; the flag's target shows when no link waits.

**What "waiting for the user" means is a policy** (no manual settles it): a block waits for the user when its record names the user (`flag.comment`, `flag.user = 'human'`) or names nothing (the old ledger's blocks with no target, and a blocked issue with no link). The reason text is never parsed. Every other block is not waiting for the user: a task block (`pm block`: the PM decides), a flag for `pm`, a member or `words`, or an issue waiting for a `waits_for` link.

**Order and the cut.** `KINDS` in `wake.rs` becomes `[&str; 40]`, most urgent first. The watchdog kinds `STALE-BLOCK, REVIEW, RETURNED, LOST, STALE, PUSH-WAIT, BOX` stand right after `MACHINE` and before `NOBODY`; `TODO-HIGH` stands after `CHAT` and `CHAT-UNPLACED` and before `DEAD-RUN` (rule (f) is the one watchdog kind there):

`SWITCH, FOREIGN, BACKUP, COPY, FILES, REPORTS, SEARCH, AGENTS, TYPES, WORKFLOW, SURFACES, PEOPLE, AGENT, EPICS, TAKEOVER, MACHINE, STALE-BLOCK, REVIEW, RETURNED, LOST, STALE, PUSH-WAIT, BOX, NOBODY, SURFACE, BLOCKED, RESUME, CHAT, CHAT-UNPLACED, TODO-HIGH, DEAD-RUN, NO-REPORT, UNPLACED, RED, CAUSE, CLOSE, JOIN, GOAL, REPORT, PAUSED`.

So `SURFACE` still stands right after `NOBODY`, `SURFACES` after `WORKFLOW`, and `CHAT`, `CHAT-UNPLACED` after `RESUME` and before `TODO-HIGH`, `TODO-HIGH` before `DEAD-RUN` (16.11, 18.6). `show::wake` prints the kind in 13 columns (`{:<13}`), so `STALE-BLOCK` and `CHAT-UNPLACED` align; `commands.txt` is regenerated. The default cut at 40 lines stays (8): the header counts all lines and the last line says `… N more lines: pm wake --all`; the PM reads `--all` and handles every line in the same round (The skills).

**No refusal from the wake.** `wake` only reads (`Reader::wake` makes no change). The rules add no refusal and no state change. The hints are working commands: `pm state`, `pm resume` and `pm dispatch` exist, and `pm unblock` is added to `tools/pm/cli` by this task; its refusal `{item} 没有标记“受阻”。` (`not_found`) comes after `issue_or_task` and `may_flag` and changes nothing. The other new refusal is of `pm set <issue> owner=<member>` (the two-role paragraph above: `not_found`, `user_retired`), checked in `set_fields` before any row changes; `pm set <delivery> owner=<member>` keeps its existing refusal.

**The skills.** The seven blocks below replace or add to the old lines (each quoted block is read in order by `skills_say_every_wake_line_is_handled` in `tools/pm/cli/tests/skills.rs`, which asks that it stands verbatim in its file):

`.claude/skills/pm-service/SKILL.md`, under `## The PM` (old: ``- `wake` at every dispatch round and progress report: each line is dealt with in the same round.``):

```
- `wake` at every dispatch round and progress report: **every line is handled in the same round**, those the 40-line cut leaves out too (`pm wake --all`): `REVIEW` → `pm dispatch <task>`; `RETURNED` → `pm resume <member>` or `pm dispatch <task>`; `LOST`/`STALE` → `pm resume <member>`; a 受阻 flag (`STALE-BLOCK`, `BLOCKED` for `pm`/a member/`words`, `RESUME`) → `pm unblock <id>`, a blocked issue whose waits are over → `pm state <id> doing --why "…"`, a task blocked by `pm block` → `pm resume <member>` or `pm dispatch <task>`; `PUSH-WAIT`/`BOX` → `pm check <delivery>` and push; `TODO-HIGH` → `pm dispatch <task>` or set the priority or state with a why. A line of `BLOCKED`/`PAUSED`/`STALE-BLOCK` is acted on by its class (user decision, budget, machine, cause), never skipped for its cause.
```

`.claude/skills/pm-service/SKILL.md`, under `## The PM`, a new bullet after it:

```
- Every issue has an owner (`issue.owner`, default the PM; `pm set <issue> owner=<member>` puts another member there) and every open task an assignee (author or reviewer, set by `pm dispatch`); the `owner` and `assignee` columns of `pm wake` say whose each line is. No issue without an owner, no open task without an assignee or a wake line naming who must assign it (`owner: PM — dispatch <task>`). At each stand-up and patrol the owner confirms the list of its issues (every open issue has an owner, no orphan) and each assignee reports three lines.
```

`.claude/skills/task-flow/SKILL.md`, `## Start` item 1 (old: ``1. `$PM wake` says what waits for you, `$PM next [<delivery>]` for each task what comes next.``):

```
1. `$PM wake --all` says what waits for you and for how long; every line is handled in the same round (skill `pm-service`: `REVIEW`/`RETURNED`/`LOST`/`TODO-HIGH` dispatch or resume, `STALE-BLOCK` `$PM state`/`$PM unblock`, `PUSH-WAIT`/`BOX` push or take out). `$PM next [<delivery>]` for each task what comes next.
```

`.claude/skills/task-flow/SKILL.md`, `## A report arrives` item 4 (old: ``4. Dispatch the next task of the issue at once. A review waiting without a reviewer is the PM's delay.``):

```
4. Dispatch the next task of the issue at once. A review waiting without a reviewer for more than 5 minutes is a `REVIEW` line and the PM's delay: dispatch it in the same round.
```

`.claude/skills/task-flow/SKILL.md`, `## Start`, a new item 5 after item 4:

```
5. Every issue has an owner (default the PM; `$PM set <issue> owner=<member>`) and every open task an assignee (`$PM dispatch`, author or reviewer): no issue without an owner, no open task without an assignee or a wake line naming who must assign it (`owner: PM — dispatch <task>`). At each patrol and stand-up the owner confirms the list of its issues and its assignees report three lines.
```

`.claude/skills/daily-scrum/SKILL.md`, under `## 约束`, a new bullet:

```
- 所有者与担当者：每个事项有所有者（默认 PM，`pm set <id> owner=<member>` 可设他人），每个在办任务有担当者（author 或 reviewer，由 `pm dispatch` 设定）；站会与巡检时所有者确认自己的任务清单（每个在途事项有所有者、无孤儿；无担当者的任务由所有者分派，wake 行写 `owner: PM — dispatch`），担当者汇报三行。
```

`.claude/skills/schedule/SKILL.md`, the wake table of `## Wake: the board never sits still` (old rows ``| `BLOCKED`, `RESUME` | A decision, an owner or a drop; `RESUME`: what it waited for is over |``, ``| `RETURNED`, `NOBODY` | Dispatch the author; the line says what the dispatch would refuse |`` and ``| `REVIEW` | Dispatch the reviewer |``, with no row for `STALE-BLOCK`, `PUSH-WAIT`, `TODO-HIGH` or the two columns; the whole table from `| Line | What the PM does |` through the `PAUSED` row becomes):

```
| Line | What the PM does |
| --- | --- |
| `through, not pushed` (summary line; and its `! N issues are through and not pushed: no new study or design; open a delivery` warning above 5) | **Due reminder:** push at once; within 1 h after each push write the `estimates.md` retrospective (this page, "After a batch") |
| `SWITCH`, `FOREIGN`, `BACKUP`, `COPY` | The service itself: what the line says, at once |
| `TAKEOVER` | Was it not you: tell the user |
| `MACHINE` | Its action, or the start which the dispatcher proposes |
| `owner` and `assignee` columns of every line | The owner is accountable for the issue of the line (`PM` or a member id); the assignee is the member bound to its task (the open `reviewer` when the task is in the reviewer's hands, else the open `author`; `-` when none). A line with `-` is the owner's to dispatch; a line with a holder is handled with that member |
| `STALE-BLOCK` | The block is stale or old: issue whose waits are over → `$PM state <id> doing --why "…"`; item with a 受阻 flag → `$PM unblock <id>`; task blocked by `pm block` → `$PM resume <member>` (or `$PM dispatch <task>`); act at once |
| `BLOCKED` | A decision, an owner or a drop; one which waits for the user stays at any age — ask the user, then `$PM unblock <id>` when the answer is there, or take the obstacle away |
| `RESUME` | What the 受阻 waited for is over: take the 受阻 away with `$PM unblock <id>` |
| `PAUSED` | Nothing, but look once a day whether it still waits for the right thing |
| `LOST`, `DEAD-RUN`, `STALE` | `$PM resume <member>` and write to the agent; look at worktree and commits first. Gone: `resume --new`, or `withdraw` and another one |
| `RETURNED` | An author task returned and no author run began (10 min): `$PM resume <member>`, or `$PM dispatch <task>`; the line says what the dispatch would refuse |
| `NOBODY` | A next task of an author role with no author: dispatch the author; the line says what the dispatch would refuse |
| `CAUSE` | Find the common cause of the returns, `$PM cause`, then dispatch |
| `REVIEW` | Waited for a reviewer for over 5 minutes with none dispatched: dispatch a reviewer (the line names the free ones of the role; nobody free: add one or wait) |
| `PUSH-WAIT` | Joined into `next` over 1 h ago and not pushed: `$PM check <delivery>` (or `$PM delivery open`) and push |
| `CLOSE`, `JOIN` | `state … merge-queue`; join it into `next`, then `joined` |
| `RED`, `BOX` | The repair, or out of this delivery; at the hard stop everything that is not green goes out |
| `TODO-HIGH` | A high issue in `todo` for over 24 h, not dispatched: `$PM dispatch <task>` by its owner (`owner: … — dispatch <task>`), or set priority or state with a why |
| `GOAL`, `REPORT` | The goal of the sprint; its report, which is yours |
```

**The example of 8.** The wake output in section 8 shows the two new columns with real times and the text the rules give; `T1213-3 code` waits for a reviewer with none dispatched, so its `assignee` is the bound author `zhou-mu` (the same `pm team` output below puts `zhou-mu` on `T1213-3 code  in review`):

```
$ pm wake
wake 15:10: 10 lines · in work 38/40 · through, not pushed 17 ⚠ · reviews waiting: study 3, code 1
MACHINE       i-066288…          -          -                       ends in 18 min, 2 runs; T1289 would take 25 min
STALE-BLOCK   T0918              PM         -          01-01 08:34  waits for T0889 (done): the block is stale; pm state T0918 doing --why "…"
REVIEW        T1213-3 code       PM         zhou-mu    01-02 15:01  waits for a reviewer for 9 min; free: bai-hua; pm dispatch T1213-3
RETURNED      T1268-3 code       PM         -          01-02 14:41  returned 29 min ago, 2 returns, nobody at it; was lin-zhou: pm dispatch T1268-3
LOST          T1207-3 code       PM         ye-qing    01-02 13:58  ye-qing: its agent ended without a hand-over: pm resume ye-qing
STALE         T1146-2 design     PM         wen-ru     01-02 12:56  wen-ru, no activity for 134 minutes: pm resume wen-ru
PUSH-WAIT     T1406              PM         -          01-02 11:48  joined 19ead82d3d 3 h 22 min ago, not pushed: pm check B315
NOBODY        T1286-3 code       PM         -          01-02 14:58  in work, and its next task has no author; design passed 14:58; not yet: T1286 claims no path: pm set T1286 claims=…
BLOCKED       T0004              PM         -                       缺实际使用的 Pro*COBOL 批处理程序
TODO-HIGH     T1123              PM         -          01-01 14:44  high priority, todo for 24 h 26 min, not dispatched; owner: PM — dispatch T1123-1
```

**Tests.** `tools/pm/core/tests/watchdog.rs` (new; the fake clock of `core/tests/support`) holds the cases WF-001 to WF-128 of `selfcheck/T1456-cases.tsv`, one `#[test]` for each state and each boundary: `REVIEW` at 299 s, 300 s and 301 s; a reviewer-only next task at 299 s (no line) and 301 s (`REVIEW` only, never also `NOBODY`), one with a reviewer assigned (no line), and an author-role next task with no author at 301 s (`NOBODY` only); `RETURNED` at 599 s, exactly 600 s (no line) and 601 s, with an author, without, with an ended agent and a reopened task; a returned and a review task inside a blocked issue (WF-077, WF-078); `LOST` unlinked at 599 s, 600 s and 601 s, an ended agent, `STALE` at 119 min, 120 min (no line) and 121 min, with and without a live test run, and the `since` of each (dispatch time for an unlinked `LOST`, last activity for an ended-agent `LOST` and `STALE`, WF-124); `STALE-BLOCK` over targets done, merge-queue, dropped, pushed, given up and waived, an open target, an ended-before-block link, T0003-style no link, task blocked at 59 min, exactly 3600 s (`BLOCKED`), 3601 s and 61 min (`STALE-BLOCK`), with and without an author, flags for `#comment`, `human`, `pm`, a member and `words` below, exactly at 3600 s (`BLOCKED`) and above 3601 s (`STALE-BLOCK`), `on_item` open and done by state (`OVER`, WF-038), an issue in `doing` with all tasks passed (through by `sprint::is_through`: `RESUME`, WF-127) and an issue in `merge-queue` with a task still open (not through: `PAUSED`, WF-128), a child part open (WF-045), a cut part done at or after the block (`STALE-BLOCK` with the part in the wait list, WF-122), a cut part done before the block (not counted, WF-126), a task blocked under a blocked issue (no line of its own, only the issue's line, WF-123), `why_blocked`; `PUSH-WAIT` at 59 min, exactly 3600 s (no line), 3601 s and 61 min, and with an open delivery; `BOX` near at 61 min, at 60 min, passed and no `stop_at`; `TODO-HIGH` at 23 h 59 min, 24 h, 24 h 1 s, 24 h 1 min, with an open `waits_for` link to a target not over and a link to a target over, with `after`, a medium issue, missing claims, an imported issue, no next task, an unassigned next task (`owner: PM — dispatch {task}`), a next task with an assignee (no line), an owner set to a member (`owner: {member} — dispatch {task}`); `TODO-HIGH`'s `item` is the issue and its `key` is `""` in both branches, the one with a next task and the one without (WF-120), and the helpers `shown()`, `shown_for()` and `shown_cols()` render the `what` column as the CLI does (`item key`, trimmed; the key empty on issue, delivery and `TODO-HIGH` lines) and compare `key` too, since `commands.txt` has no `TODO-HIGH` line (its session is at time 0 with no high issue in todo for 24 h); owner default PM, owner set, owner `pm`, set-owner refusals (`not_found`, `user_retired`), `pm set B001 owner=wen-ru` refused `B001 is no issue and no task: it has requests of its own.` (WF-102), a delivery `BOX` line with `PM`/`-` (WF-119), and the `owner`/`assignee` columns on issue, task, author and reviewer lines (one place, `Lines::roles`, which reads the `Owner`/`At` records of `owners()` for issues in work, open deliveries and their tasks, the `high_todo` map the `TODO-HIGH` rule fills for its issue in `todo` — WF-100, WF-103 — and gives `-`/`-` to a line whose item is none of those, a `MACHINE` machine id or a `GOAL` sprint id — WF-103, WF-125 — and asks `in_review(task)` — no `assignee_of_task` SQL copy), with a task in `review` holding both author and reviewer open at `LOST` 601 s (assignee the reviewer, WF-106), one with only the bound author open at `REVIEW` 301 s (assignee the author, WF-107) and a blocked task with both bound (assignee the author, WF-111); `since` on the lines: `set_at(item, "state")` for rules 1, 2, 6 and 7, `flag.since` for rules 3-5, the dispatch time or last activity for `LOST`/`STALE` (WF-124) (WF-112: rule 5 shows the flag's time, not the state's; WF-113..WF-117: a flag with no target on an issue in state `doing` since yesterday and set today shows yesterday for rule 7; an imported old block with no state change shows `since` null; rules 1 and 2 show the state's time; a task blocked 2 h shows the state's time); `pm unblock` (WF-121, and the session of `cli/tests/commands.txt` runs `$ pm -t … unblock T0001-1` after `pm block`, expects `T0001-1 is unblocked`, the state `doing`, and a second call refused `T0001-1 没有标记“受阻”。`); `how_long` at 60 min, 2 h, 24 h, 24 h 1 min; `KINDS` order and `WATCH` table read back from this page; the example of 8: the test builds the ledger world from the example (the states and the assignments its `pm team` line names: `zhou-mu` on `T1213-3 code in review`, `ye-qing` on `T1207-3 code`, `wen-ru` on `T1146-2 design`), runs `Reader::wake` and `Lines::roles` on it at 2027-01-02 15:10, and asserts each rendered line equals the example's line (`kind`, the `what` column with the task's or issue's key — `T1123` and every issue and delivery line without one — `owner`, `assignee`, `since` and the text the rules give: `STALE-BLOCK` without a reason prefix, `STALE` at `since` 12:56 for 134 minutes at 15:10, `TODO-HIGH`'s owner from `high_todo`; `NOBODY`'s text and parts as today, `MACHINE`'s `-`/`-` and blank since), and that the two copies of the example (6.1a and 8) agree, never a literal list of columns (WF-103); the order sentence read back; the two-role paragraph read back, with the rule 1 sentence (no open link to a target not over; a waived link to a target still `doing` is `STALE-BLOCK`), the `Over` sentence and the members of `work::OVER`, rule 3's through clause (`sprint::is_through`, WF-127, WF-128), the rule 6 sentence (a task of a blocked issue has no line of its own; rules 1, 2, 3, 4, 5 or 7; `pm dispatch` and `pm start`'s own refusals, `ask the PM.`), the `Lines::roles` sentence (`high_todo`, no `todo` issue in `owners()`, empty columns for a line whose item is none of those, `owners()` loading `issue.owner` and the owner's role into the `Owner` record and `Reader::wake` keeping the vector at `wake.rs:490`), the rule 1 summaries read back from 4.1 and 6.1's `STALE-BLOCK` row, the rule (f) summaries (the TODO-HIGH row and its prose with the `not over` qualifier, `no_dropped_qualifier`), the STALE-BLOCK row wording (rule 1 only, no age and no why; rules 5 and 6 with age and why), the RESUME row (rule 3's words and `pm unblock {id}`, the answered user flag stays `BLOCKED` `{why}; waits for #{n}` at any age, and an issue blocked with counting waits and no open wait is `STALE-BLOCK` rather than `RESUME`), the mechanical readback of every 6.1 wake row (`all_61_rows_vs_rules`: thresholds and strict wording, commands, age sources, qualifiers, rules 1-7 word templates) and of the 4.1 blocked summary (`summary_41_vs_rules`: rules 1, 3, 4, 5, 6, 7 templates and the flag stays until `pm unblock {id}`), the rule (c) last-activity fields (`max(heard, run_started, agent.last_write)`), the hints and `pm unblock` sentence, the `since` sentence and the rule (c) `since` sentence, the `key` sentence and the deliveries sentence (WF-105 reads back every key of c105: `issue_owner_field`, `two_roles`, `set_term`, `todo_owner_words`, `lines_roles`, `assignee_rule`, `in_review`, `assignee_one_place`, `delivery_owner`, `release_paths`, `rule1_open`, `hint_unblock`, `since_rule`, `todo_key`, `line_key`, `report_columns`, `over_rule`, `cut_part_rule`, `rule6_excluded`, `roles_source`, `since_lost_stale`, `rule3_through`, `rule6_refusal`, `last_fields`, `owners_owner_role`, `rule1_summaries`, `rulef_summaries`, `stale_row_wording`, `resume_row`, `no_dropped_qualifier`, `all_61_rows_vs_rules`, `summary_41_vs_rules`). `skills_say_every_wake_line_is_handled` in `tools/pm/cli/tests/skills.rs` pins the seven skill blocks (pm-service two, task-flow three, daily-scrum one as a new bullet under `## 约束`, schedule one as its wake table; the pm-service wake line and the schedule `STALE-BLOCK`/`RESUME` rows name `pm unblock`), `core/tests/people.rs` tests the owner release on both paths (`only_members` of a `template load` whose `people.toml` drops the member, and `person retire`): open issues it owns become `owner` null (`PM`) while closed ones keep the value (WF-118), and the schema test in `core/src/schema.rs` the migration that adds `issue.owner` (null on every old row).

**Existing tests that change with the code** (a threshold or a new line reaches them): `core/tests/planning.rs` `what_the_pm_sees_when_it_wakes` (lines at time 0 lose `REVIEW` and `RETURNED` until the clock passes 5 and 10 min; `NOBODY` stands before `BLOCKED`; `RESUME` of `T0006` becomes `STALE-BLOCK`; `STALE B001` line of the delivery pause test becomes `STALE-BLOCK`; the `STALE` text gains `: pm resume study-a`; `BOX` over gains `; pm check B001`; the 60-min task block `T0007-1` stays `BLOCKED`); `core/tests/notices.rs` `sn_097_to_sn_105_wake_lines_and_kinds` (advance 301 s for `REVIEW` and its `SURFACE`); `core/tests/change.rs` flag test (the `RESUME` text gains `; pm unblock T0001`, its `since` stays the flag's time; it stays `RESUME` for the issue whose tasks were all passed — through by `sprint::is_through`, rule 3's target-over, WF-127); `server/tests/http.rs` and `chat.rs` wake assertions where a line moved, a clock is past a threshold, or the two new columns are in the JSON; `cli/tests/commands.txt` regenerated (`PM_WRITE_SESSION=1`; `REVIEW` disappears at the same clock, kinds align in 13 columns, the owner/assignee columns print `PM` and `-`, the `$ pm report` lines carry the same columns and the since time, and the session runs `unblock`); `pm show` tests gain `owner`; `core/tests/changes.rs` `the_list_of_tables_is_that_of_the_database` stays 37 tables and the migration count grows by one. The wake example of 8 changes to the new words and order; a blocked issue whose only wait was an over cut part changes from main's `RESUME` to `STALE-BLOCK` (WF-122; no existing test covers it), while a task in state `blocked` under a blocked issue stays without a line of its own as today (WF-123).

### 6.2 Work in progress

These figures stand in `pm wake`, in `pm next`, in the answer of each dispatch and on the board. At the threshold they carry a warning. Nothing is refused because of them. Slice 1 has the first three with their warnings, the others come with slice 2a, those about tests with 1f.

| Figure | Warning at | It says |
| --- | --- | --- |
| Issues 进行中, with those which are 受阻 | more than 40 | finish or drop before beginning |
| Tasks waiting for a review, for each role | more than 3, or one for over 60 minutes (`WATCH.review_role`, 6.1a) | dispatch reviewers of this role first |
| Issues 完成 and 未推送 | more than 5 | no new study or design; open a delivery |
| Issues whose code is submitted or passed, and no test run of them has compiled it | one for over half a day | compile before writing more |
| Test runs waiting, and runs on each machine | 6.3 | |
| Issues added against closed in 24 hours | more added | no new work; `pm new` says so too |

On the day of the count: 38 issues in work, 17 through and not pushed.

### 6.3 Test machines: load, requests, choice

The first part is slice 1f. It writes nothing into the ledger, so it can be in use before the switch, beside the mirror. What is worth more is decided later by measured figures ("Later" below).

**What it has to cure**, measured on 2026-12-31 from 18:00 to 19:05 (report files of `pool-run.sh`, 207 requests; loads as the PM saw them):

- 71 of 207 requests named a machine and piled up there: load 225 with 5 runs on one, 7 % processor on another.
- Waiting was 0 seconds in the middle. The time went into overload, not into the queue.
- `pool-load.tsv` was not written from 14:44 on, and nobody knew. A machine hung for 6 minutes with two runs on it. A full disk made tests red.

**The parts, and who does what:**

| Part | Does | Does not |
| --- | --- | --- |
| Reporter, `recorders/pool_report.py`, a systemd user unit, no AI | Each minute: asks `pool.sh list` and each machine, sends a sample of each; tidies a disk at 80 % | Judge |
| `pool-run.sh` | Asks which machine to take, reports begin and end | Choose, while the service knows the machines |
| `pool-merge.sh` | Reports the full test of a delivery and its machines, from the first day of this slice on | Ask: it starts machines of its own, as today |
| The service | Says which machine is emptiest, keeps the queue, finds problems | Start, end or hold a machine; stop a run |
| `dispatcher`, an agent | Woken by a problem of its own: holds, drains, tidies, **proposes** the start of a machine | Start or end one, until the user has allowed it |
| PM | Starts and ends machines, carries out what the dispatcher proposes | |

#### Reports

`POST /api/machines/samples`, one request a minute with all machines, also those which did not answer:

```json
{ "at": 1798711535, "machines": [
  { "id": "i-0490…", "size": 32, "state": "running", "since": 1798709620, "answers": true, "processor": 100, "load": 126.4,
    "memory_free_gb": 44, "disk_free_gb": 88, "disk_percent": 70, "ready": true, "stuck": [] },
  { "id": "i-02c7…", "size": 32, "state": "running", "since": 1798711350, "answers": false, "banner": false } ] }
```

- The measurements are those of `pool-watch.sh`: processor, load, disk, memory, programs of a test which are busy for more than 12 minutes. All machines are asked at the same time, each at most 20 seconds. **The connection for a sample is short**, about a second: the processor time is the difference to the counter of the minute before, not `vmstat` for 10 seconds, since each connection makes an idle machine stay up longer.
- `banner`: only for a machine that did not answer. The reporter opens a plain connection to its ssh port and waits 10 seconds for the first line. This is the second sign beside the missing sample.
- **A machine is `starting`** from its place in `pool.sh list` until its first sample which says that it is ready: its tools (`/var/lib/tools`) and databases (`/run/oracle-ready`) are there; at most 10 minutes. Nothing builds a seed on it before its first run. It counts as one that is up, for the number and for the money, and gets no run yet.
- **The disk is tidied at 80 %** by `pool-tidy.sh`, as `pool-watch.sh` does today, by the reporter itself.
- The reporter also writes `pool-load.tsv`, since `pool-run.sh` reads it when it goes its own way. At the switch `pool-watch.sh` ends; until then a version of it runs which only tells (below).
- Samples are kept for 30 days, then one for each hour. Report files older than two days go into `spool/taken`.
- **These measurements lie in a database of their own**, `~/.cobaltite/pm/machines.db`: they have no row of history, and a script never waits for a long change of the other one. What somebody does about a machine is a change as every other, in `machine_action`.
- The reporter and the scripts send with the token of `pool.token`, new at each start of the service.

#### Requests and the choice

`pool-run.sh` asks **after it has the lock of its worktree**, so a script which waits for an earlier run of the same worktree is not in the queue. `POST /api/tests` with the number of the request as the key, worktree, command and the machine wished for; then `GET /api/tests/<request>/turn?wait=30`, which answers when something changes. A script which has not asked for 90 seconds has given up.

The answer is one of three, each with its reason:

| Answer | When | `pool-run.sh` |
| --- | --- | --- |
| `{ "machine": "i-0642…", "reason": "emptiest of 4: load 5 of 96" }` | A machine is free | Takes a place there by its locks |
| `{ "place": 2, "reason": "4 machines are full; before it: b307" }` | All are full | Prints it, asks again |
| `{ "not_known": "the last sample is 4 minutes old" }` | The last report is older than 2 minutes, or no machine in it answered | **Goes its own way**, as without the service |

**How full a machine is**: the larger of runs ÷ places (5, 3, 2) and load ÷ (3 × cores), 1 is full. This is the figure which `pool-run.sh` computes today. A run counts from the moment the machine was given, so two requests in one second do not both see it empty; one that has not begun after 60 seconds counts no more, and has left the queue.

**Which machine**: one that is held for the delivery which asks; else the emptiest that is not full, of two equal ones the larger. A machine that is wished for, or where the issue ran last, is taken when it is at most half full. Left out are:

- those which are starting, did not answer in the last report, or are drained;
- those held for another delivery;
- those under a full test;
- those with less than 8 GB of disk free, since `pool-run.sh` refuses there;
- those whose minutes left of their 3 hours are fewer than the last run of the same command that ended with 0 took (never seen: 20 minutes) and 5 more. When only this leaves out the last machine, the answer says so as its reason: `long_wait` and `near_end` follow from it.

**Which request**: those of the open delivery first, then by the time they were asked. No other order: a request which finds a machine takes it, whoever waits for another one.

**What stays as it is in `pool-run.sh`:**

- **Its locks are the last word** on how many runs a machine has. When the given machine has no free lock, the script asks again and names it; the service leaves it out for a minute. After the second time the script goes its own way.
- It goes its own way when the service does not answer within 2 seconds, or answers anything else than the three.
- `POOL_THIS=1` insists on a machine and `POOL_FIRST=1` waits for none: neither asks. Both report, so the service counts them.
- The file `reserved` (`<machine> <name>`, `<machine> drain`) stays the truth about what is held and drained. `pm machine hold` and `drain` write it, a change by hand counts as well, and it works without the service. **A held machine is freed** when the delivery is pushed or given up, and after 20 minutes in which the delivery asked for nothing and nothing of it ran there; the time begins with the hold. **This holds for lines written by hand too**, while the service is on: the line of a name which had no run for 20 minutes is taken out, whatever the name. Freed by itself, it is not asked for again (`delivery`) until the delivery asks for a run.
- The machines of a full test are found as today, by the folder of `pool-merge.sh`.

**No rule stops a run that is under way**, or moves one: runs which stand unevenly when the service begins, or when a machine is added, even out only as they end, in about an hour.

#### State and problems

`GET /api/machines/state?since=<number>`: machines with their last sample and how full they are, runs, queue with reasons, what is held, drained, starting or under a full test, the age of the last report, problems. With `since` only what changed.

`GET /api/machines/problems?for=dispatcher&wait=60` answers at once when a problem of this owner stands which nobody has taken up, else after so many seconds with an empty list.

Each problem has **one action and one owner**:

| Problem | When | Action | Owner |
| --- | --- | --- | --- |
| `reporter` | No report for 3 minutes | `systemctl --user restart pm-pool-report` | dispatcher |
| `network` | Two or more machines, or the only one, silent in the same report | Look at the connection from here. Nothing about the machines: they are not known to be ill | dispatcher |
| `silent` | One machine without an answer for 3 minutes **and** without a banner, while others answer | `pm machine drain <id>`; the PM looks at it and decides whether it ends | PM |
| `memory` | Less than 4 GB free | `pm machine drain <id>` | dispatcher |
| `disk` | 88 % full, or less than 12 GB free, 3 minutes after it was tidied | `pm machine drain <id>` | dispatcher |
| `delivery` | A delivery is open and asked for a run, no machine is held for it, none is under its full test, none is starting | `pm machine hold <id> B307`: of those which are not full and have more than 20 minutes left the one with the most time; when there is none: propose `up` | dispatcher |
| `long_wait` | A request of a delivery waits 5 minutes, another one 15, because all machines are full, and none is starting | Propose `up`, with the size | dispatcher |
| `near_end` | 20 minutes left on a machine which is held or while requests wait, and none is starting | Propose `up` | dispatcher |
| `held_idle` | The delivery for which a machine is held asked for nothing for 15 minutes, and nothing of it runs there | `pm machine free <id>`; without an action the service frees it 5 minutes later | dispatcher |
| `idle` | Processor below 30 % for 10 minutes; no run, no full test; not held, not starting; nothing waits | `pool.sh down <id>`. Most end by themselves after 7 minutes | PM |
| `stuck` | A program of a test busy for 12 minutes without a pause | Look whether it is an endless loop | The user of the run; without an issue the PM |
| `money` | Spent, and what the machines now up will still cost until their 3 hours are over, reach the limit of the day | Which to end first | PM |

- **Overload is no problem of the list**: a machine above 3 × cores gets nothing new, and nothing that runs can be moved. The state shows it.
- **Taking up**: an action with `--problem <number>`, or `pm machine take <number>`, takes the problem up. It wakes nobody again. When it still stands 10 minutes later, it goes to the PM, as `MACHINE` in `pm wake`, with what was tried.
- A problem ends when its condition is no longer so; it is a new one when it comes back after 10 minutes.
- The limits stand in one file, `machines.toml`, taken from `main`.
- The service looks every 15 seconds, so a problem is told up to 15 seconds late, also after what was done about it.

#### Putting it in place

Without `pool.token` or without an answer `pool-run.sh` goes its own way, so none of these steps stops a test.

1. The branch on `main`: the server takes the types from there. While they are not there it refuses to move a database of an older form, and changes nothing.
   Then `tools/pm/install.sh`, which builds and puts the programs into `~/.cobaltite/pm/bin` and the units beside the others of this user. The first time it starts nothing.
2. The running `pool-watch.sh` is ended, and the version which only tells put in its place. Two which write `pool-load.tsv` would disturb each other.
3. `systemctl --user enable --now pm-server pm-pool-report`. `--write-ledger yes` is accepted and inert: the old export is no longer written or committed (11.7).
4. `wake.py` and `pool-merge.sh`, each as a new file, not while one of them runs. `pool-merge.sh` goes with the `pool-lane.sh` beside it.

**A new version** is put in place by `install.sh` alone. Where `pm-server` runs, the order matters, and the script keeps it:

1. `usage.py` once, without a limit of time: the first look at all sessions takes about a minute.
2. `pm-server` is stopped, its databases are copied to `~/.cobaltite/pm/before-install`, and the new one is started. It takes up the ledger before it answers.
3. When it answers, `pm-pool-report` is started again. The other way round the old server would refuse the new fields of a report, and the scripts would choose machines for themselves meanwhile.
4. It says when a database of an older form was moved to `pm-steps.db`. Runs and tokens are void then: `pm hello pm`.

When the new server does not answer within a minute after its start, the programs, units and databases of before are put back and started, what the new one made is kept in `failed-install`, the reporter is not touched, and the script ends with 1.

**The way back** is one script, `tools/pm/uninstall.sh`, as long as the files rule:

- `uninstall.sh --service` ends only the service. `pool-run.sh` chooses by itself then, and the reporter goes on measuring and tidying.
- `uninstall.sh` ends the reporter too, and puts back and starts the `pool-watch.sh` which measures and tidies; `install.sh` has kept it as `pool-watch.sh.before-pm`. Without that file it does nothing, since nobody would measure.
- It ends no run and no machine, and deletes nothing: the units are disabled, their files, the programs and all records stay. `pool-run.sh`, `pool-merge.sh` and `wake.py` may stay in place: they work without the service.
- After the switch it refuses: the service rules the ledger and the way back to the old ledger is closed (11.8).
- When the systemd of the user does not answer it does nothing, since then nobody knows what runs. When the database cannot be read, `--service` works all the same, and after it the whole way back.

The units run only while the user has a session, unless lingering is allowed (`loginctl enable-linger`): that is asked of the user at the switch.

#### Before the switch

While the files rule there is no dispatcher: `resume` and all work of agents is refused (11.4), and the PM works with `wake.py`. So until then **each problem goes to the PM**.

- `wake.py` asks `GET /api/machines/problems` (2 seconds at most) and prints one line for each, `MACHINE`, with its action. When the service is away it prints that, and the last lines of `pool-watch.log`, as today.
- `pool-watch.sh` therefore goes on until the switch, but for the measurement and the tidying, which the reporter does. The two write the same `pool-load.tsv` format; only the reporter writes it.
- The PM does the actions with its own token (`pm hello pm` is allowed) or by hand in `reserved`.
- "A delivery is open" comes from the files, as the mirror has it, and from a worktree named like one (`koopa-rs-b307…`).

#### The dispatcher

From the switch on. One user, `dispatcher`, bound to no issue, with a permission set of its own: test queue and machines, nothing of issues. When the conductor is on it is the dispatcher, without a member (17.10).

- **It costs nothing while all is well.** It runs `pm machine watch` in the background, a program which waits at `problems` and ends with the first one. Its end wakes the agent. After the action the agent starts it again. When no `watch` has asked for 10 minutes, `pm wake` says so.
- It has the token of a run without a task (`pm resume dispatcher --new`).
- `pm machine hold <id> <delivery>`, `free`, `drain`, `undrain`, `tidy`, each with `--problem` or `--why`; both stand in the history.
- **`pm machine propose up [32, 16 or 8] --problem <number>`**: a line in `pm wake` of the PM, with the command. The service adds whether it is within the limits: fewer than 7 machines with those starting; and spent + the hours still to come of all machines up + 3 hours of the new one below the limit of the day.
- Whether it may start machines itself, `pm machine up`, is asked of the user. Until then the command does not exist, and `pool.sh up` and `down` stay refused to subagents by the hook.
- **A held machine has to stay up.** One without `cargo`, `java` or a connection ends itself after 7 minutes. The reporter keeps a connection open to each machine that is held: the script of the machine (`/usr/local/bin/idle`) counts an established ssh connection as work.

#### Report files

The report files of `pool-run.sh` (`~/.cobaltite/pm/spool`) stay the record: a run loses none when the service is away. The service takes them up within a second, in their order; those written since slice 1 are read once.

| Event | Reported |
| --- | --- |
| `asked` | Number of the request, process id, worktree and with it the issue or delivery, commit, whether something is uncommitted, command, wish, kind (`run`, `seed`, `delivery`), time |
| `began` | Machine, number of other runs there, whether the service gave it or the script chose, time |
| `ended` | Exit code (75: the machine went away), time |

- `pool-merge.sh` writes the same files with the kind `delivery`: one for the whole test and one for each of its machines, with begin and end. So a full test counts as work.
- A script that was killed reports no end: the server sees that the process is gone and ends the run as "unknown". A worktree which belongs to no issue is shown as such.

#### Later, by measured figures

None of these is built before a figure says that it gains. The figures come from the samples and report files of the first weeks.

| What | Built when |
| --- | --- |
| Share of each run, by a control group (`systemd-run --scope`) | The middle of the runs is drawn out more than 1.5 times against the same command on a machine below half |
| Needs of a run, a limit by them, one heavy run on a machine | The shares are measured for the kinds that make up 80 % of the machine time, and a replay with these measured shares, by the rules exactly as they would be written, ends at least 10 % earlier than the choice by load |
| An order by points | Requests which are no delivery wait more than 10 minutes on more than 2 days of a week |
| `down` by the dispatcher | More than 1 hour of idle machines in a day, though they end by themselves |

#### Replay of 2026-12-31

`studies/machines_replay.py` puts the 189 runs which were asked for from 18:00 on and had ended by 19:06 through five ways. Nobody measured how many cores a run wants, so the truth is tried at half, once and one and a half times a table by kind of command. Minutes from asking to the end, all runs together. **Which of two equally full machines is taken changes the sum by up to 80 minutes**, so each figure is the middle of 25 orders:

| Way | Half | Once | 1.5 times | The delivery (17 runs) | Runs lost with their machine |
| --- | --- | --- | --- | --- | --- |
| As it was | 574 | 574 | 574 | 60 | 0 |
| Fewest runs | 505 | 477 | 469 | 43 to 51 | about 1 in 2 replays |
| By load too | 506 | 486 | 485 | 39 to 51 | about 1 in 2 replays |
| **As designed here**: by load, with the minutes left | 506 | 497 | 503 | 40 to 51 | 0 |
| Limits by guessed cores | 2242 | 623 | 592 | 42 to 60 | about 1 |

- **The gain, about 12 to 13 %, comes from choosing the machine at all**, instead of naming one.
- **The replay does not show that the load is better than the number of runs.** It is taken all the same: it is what `pool-run.sh` does today, and the only figure that sees a run which takes far more than others (225 with 5 runs). In the replay such a run does not exist, since a load is never higher than the cores that are wanted. The first weeks decide it.
- The minutes left cost up to 4 %, and no run is lost.
- **Limits by guesses are worse than no choice at all in every case.** The replay in the first version of this design ("478 minutes for the rules") was not of the rules it stood beside. The figures of the second version (499 to 511) were of one order among equal machines each, and left out machines by the true duration of a run, which nobody knows.
- Not in it: that agents ask later when a run ends later; runs repeated because of a full disk or a hung machine; machines started earlier; a machine held for the delivery.

### 6.4 Cost

**Machines.** Money = minutes up × price of the size (today 0.80, 0.45 and 0.26 USD an hour, from `POOL.md`). `pool.sh spend` is the estimate for the day which the limit goes by; both are shown, with their difference.

**How the minutes of a machine are shared out.** Each minute goes to the first line which fits, whole, so the parts of a machine always add up to what it cost:

| | The minute | Goes to |
| --- | --- | --- |
| 1 | The machine is held for a delivery, or its full test is on it | The delivery, whatever else runs there. **Not laid on its issues**: it is one test of the whole. The delivery shows cost ÷ issues delivered as an average, under that name |
| 2 | One run or several are there | In equal parts to each, to its issue and task. A run that waits for a place to compile counts as well, because it holds a place |
| 3 | Nothing runs: start, idle time | "Shared" of the day and the running sprint. Not laid on issues |

Equal parts are a rule, not a measurement: what a run used of the processor is not recorded.

**Task and user of a run.** Its report file has the worktree, and with it the issue. The task is the one of this issue which was in work or in review when the run was asked for; the user is then its author, in review its reviewer. When two tasks fit, or none, the run stays with the issue alone, and task and user are "not recorded".

**Use of AI.** Not recorded anywhere today, though Claude Code writes it into the transcript of each agent with every answer.

| Figure | How |
| --- | --- |
| Tokens: input, output, read from the cache, written to the cache | Summed for each model. One answer stands in several lines with the same message id; it is counted once, by its last line |
| Tool uses, duration | Number of tool calls; first to last line, and working time beside it |
| Which task | By the time of each answer and the assignment the run had then; the run is that of the last message to the agent (4.9). A run asked again after a return is thereby split correctly |
| The PM's own session | `pm hello` tells its session id (below). Its tokens are "PM" of the day and the running sprint, not laid on issues. Those of the coach are the sprint's in the same way |

- **Saved from slice 1 on, before transcripts are deleted**: the small script `tools/pm/recorders/usage.py` runs every 15 minutes, by the server. For each agent it keeps one file in `~/.cobaltite/pm/usage`, with one line for each answer: time, message id, model, the four counts, tool uses. No text of a transcript is copied. Slice 1g reads these files into the database and goes on from there itself.
- The form of a transcript is not a documented interface. What cannot be read is "unknown" and a warning, never 0.
- **Tokens are kept as counts.** Money is shown only for models for which somebody entered a price (`pm price`, with the date from which it holds); without one the screen shows tokens. Nothing is assumed about a subscription.

**The cost of a report** (4.9), in the second part of slice 1g. The server works it out and keeps it in a row beside the report (`report_cost`), whose text is not changed; an agent neither counts nor writes it. The page, `pm show` and the comment show it below the report. Twice, for **this time** and for **the issue so far**:

```
Cost   this time      0.8 h · tokens out 162k, in 0.3k, cache read 68.0M, write 5.6M · machines 0.4 h, 0.11 USD
       task so far    4.5 h of 2 h estimated · tokens out 612k, … · machines 2.1 h, 0.58 USD; 1 agent not recorded
```

**This time** is a stretch: from the last report of this agent, or its begin, to this one. `usage` has one row for each stretch, model and day, so two hand-overs on one day at one task are apart. An answer belongs to the run of the last message before it, by the tables of 4.9, notices left out; without one it is "without a task".

| Figure | From | This time |
| --- | --- | --- |
| Working time; for the issue beside its estimate | `session` | What lies within the stretch |
| Tokens: output, input, cache read, cache write | `usage` | The answers within the stretch |
| Price of the tokens | Only when each model in it has a price; else the line has no money | – |
| Machine hours, and their share in USD | `test_run` and `machine`, by the table above. A run still under way counts until now. Without a price of the size: hours only | The runs of this task and user, their minutes within the stretch. Runs of the issue without a task count only in the issue so far, which says how many they are |

- **When the tokens are known.** The transcript is written behind. They are known when it has the answer with the `tool_use_id` of the hand-back; for a report from a stop, when it has an answer and `finished` was true for 2 minutes. `usage.py --agent <id>` reads one agent; the server calls it when a report came, and then each minute. After 10 minutes without that answer the tokens of this time are "not recorded", until a later pass of the recorder finds them.
- **What is not known is "not recorded", never 0.** A sum with parts missing says how many. "No run on a machine" is said in words, and only for a time in which the report files were kept.
- The issue so far has all its tasks, reviews and returns, not a share of the full test; that is the delivery's.
- Working time is the only figure with an estimate. There is none for tokens and machines, so nothing is compared there.
- The figures of a report are those of its moment. The pages of an issue, a delivery and a sprint compute the sums anew, so they can be higher.
- **The PM's own session**: `pm hello` sends its session id (`CLAUDE_CODE_SESSION_ID`, which Claude Code gives to the commands it runs), and the recorder reads the transcript of each registered session, each answer once by its message id, since the files of sessions repeat one another. Until `hello` does so, the recorder takes each session which was begun with `--agent pm`: its transcript says so in a line of its own. The others are kept too, as `session`; an answer which stands in several sessions counts once. A day without such a session says "PM: not recorded".
- The PM's stopgap `.claude/ledger/cost.py` divides the money of the day by minutes of runs, idle time included. This differs from the table above, which keeps idle time apart; it goes with this part.

**The limit of the day** (45 USD, day of Tokyo) is a figure with warnings:

| Warning | At |
| --- | --- |
| Near | 80 % of the limit |
| Will be reached | Spent, and the machines now up until their expected end, are above the limit; with the hour. This comes early enough to end one |

AWS itself holds the limit; the service refuses nothing. Each figure is there for an issue, task, delivery, sprint, day and role. The limit goes by the day of Tokyo, a sprint from 09:00 to 09:00; so a day and a sprint do not have the same sum.

### 6.5 Load and the bottleneck

| Figure | How |
| --- | --- |
| Work at hand of a user | Its one assignment: task, hours left, since when, quiet or not |
| Work waiting for a role | Tasks to write and to review, with their hours |
| Tests | Requests waiting and running, expected start of the last one |
| The PM | Lines in `pm wake` that wait for a decision, and the oldest |

**The bottleneck** is the station at which issues waited longest in all during the last 24 hours. The stations are: a dispatch by the PM, a review (for each role), a test machine, the push of a delivery, an answer of the user. It is named with its hours and with what waits there now. The number of users does not say it, since the PM can add users at any time.

### 6.6 Productivity

For improving the process. All figures are for issues, tasks, roles, templates, deliveries and sprints. The coach works with them, and its proposals name one of them to check.

| Figure | How |
| --- | --- |
| Closed issues | For a day, a delivery and a sprint; and the burn chart, all against closed |
| Time from start to end | Median and 85 %; age of what is in work against the 85 % line |
| Share spent waiting | The time of an issue is cut into: worked, waited for the PM, for a review, for a machine, for the push, blocked. Each part from the history and the test runs |
| Passed at the first review | For each task |
| Causes of returns | By task and cause; the causes met most often |
| Estimate against actual | The factor for each kind; one point for each issue |
| Cost of an issue | Machines, tokens; middle and 85 % for each kind |

**Users are not ranked.** The page of a user shows its own record: issues, hours, returns, estimate against actual, tokens. No list, chart or export compares or sorts users by such figures: users of one role run the same model with the same instructions, and a difference comes from their issues.

## 7. API

JSON over HTTP under `/api`. Fields have the names of section 3.

### 7.1 Requests

| Request | Purpose |
| --- | --- |
| `GET /api/items?state=doing&user=su-cheng&sprint=2027-01-01&q=…&fields=…` | List and search; at most 200, then `next` |
| `GET /api/board`, `/api/backlog`, `/api/issues/T1213`, `/api/workflow` | What the three screens show, and the states in force (7.6) |
| `GET /api/pool`, `/api/cost?day=2027-01-01`, `/api/time` | What 测试机, 成本 and 时间线 show (7.7) |
| `GET /api/burn`, `/api/ages`, `/api/returns`, `/api/estimates`, `/api/load`, `/api/path`, `/api/wbs` | What 燃尽图, 新增与完成, 累积流量图, 停留过久, 退回分析, 估算准不准, 负荷与瓶颈, 关键路径 and 工作分解 show (7.8) |
| `GET /api/items/T1213?with=sections,log,comments,reviews,tasks,links,runs,cost,changes` | One item; the parts only when asked for |
| `GET /api/tree?epic=mf&depth=3` | 大目标, issues, tasks and what was cut from them |
| `POST /api/items` | New issue, or a further task of one; `from` a comment which proposes it |
| `PATCH /api/items/T1213` | Change fields |
| `PUT /api/items/T1213/sections/result`; `POST …/sections/result/append` | Write one long text with its version; add to its end without |
| `POST /api/items/T1213/{log,comments}`; `PATCH /api/comments/5120` | Log; comment; edit or withdraw the own comment |
| `POST /api/items/T1213-3/files?kind=log&name=tests.log&made=…`; `GET /api/items/T1213/files?kind=…&newest=1` | The bytes are the body; the answer has number, sum and size. List, with those of the tasks (4.9) |
| `GET /api/files/D0412`; `GET /api/files/D0412/content`; `POST /api/files/D0412/{withdraw,move}` | Its row; its bytes, always as text or picture to be saved; `move` is for the PM. What is withdrawn stays readable by its number. `content?lines=1-2000` or `lines=-2000` gives a part of a text |
| `GET /api/issues/B308/reports` | The newest report of each task of the issue and of those it contains |
| `GET /api/mentions?user=su-cheng&unread=1`, `POST /api/mentions/read` | Comments that name somebody |
| `POST /api/items/T1213/{flag,unflag,drop,take-back}` | 受阻 with `why` and `for` (4.1); 不做 and back |
| `POST /api/items/T1213/{links,claims,marks,waivers,first,join}` | Add or set, a link with its kind; `DELETE` ends a link or a claim |
| `POST /api/dispatch` | Assign a user and open its run; answers with the token |
| `POST /api/tasks/T1213-3/{start,stop,submit,pass,return,reopen,leave-out,cause,withdraw}`; `POST …/move` with `{"transition": …}` | Work at a task; `move` for any transition of `workflow.toml` |
| `POST /api/tasks/T1213-3/submit/try` | What the checks of the template would find now; changes nothing |
| `POST /api/runs/R0412/link` | Which agent a run is, by hand |
| `POST /api/templates/load` | Takes up roles and agent files, words, templates, workflow, epics and people from `main`, each item for itself, after the reads of `machines.toml` and the files of `main` that come before any item (7.10); a drift (2.7) refuses the roles and agent files item only, with its differences (7.10) |
| `GET`, `PATCH /api/sprints/2027-01-01`; `POST …/{choose,remove,start,end,cancel}` | Sprints: goal, issues. Start and end come by the clock, or earlier by hand |
| `POST /api/tasks/B307-5/submit/try` | Would the push be refused now, and why |
| `GET /api/wake`, `/api/next`, `/api/load`, `/api/path`, `/api/forecast`, `/api/stats/{burn,flow,estimates,returns}` | Computed |
| `GET /api/questions?for=user`, `POST /api/comments/5120/{answer,pass-on,withdraw,refuse}`; `GET`, `POST /api/ranges` | Comments which ask or propose; number ranges |
| `POST /api/tests` | Asks which machine to take; the number of the request is the key (6.3) |
| `GET /api/tests?state=waiting`, `GET /api/tests/<request>/turn?wait=30&full=<id>` | The queue; which machine, or why not; `full`: the one it was given has no free place |
| `POST /api/machines/samples` | The report of a minute: all machines |
| `GET /api/machines/state?since=…` | Machines, runs, queue, what is held, problems; with `since` only what changed |
| `GET /api/machines/problems?for=dispatcher&wait=60` | Answers at once when a problem of this owner stands, with its action |
| `POST /api/machines/<id>/{hold,free,drain,undrain,tidy}`, `POST /api/machines/propose`, `POST /api/problems/<number>/take` | Actions of the dispatcher and the PM, each with a problem or a reason |
| `GET /api/cost?by=issue,task,sprint,day,role&from=…`, `POST /api/prices`: later | Machines and tokens, working time; prices. The figures of 6.4, also for one item: `?item=T1213` |
| `GET /api/people?role=…&free=1&active=1`, `POST /api/people`, `PATCH /api/people/lin-zhou`, `POST /api/people/lin-zhou/{retire,activate}` | Members with role, good_at, what each does now and whether free: for 成员 and for the list at `@`, which gets the roles with their agent types too (7.10). Each change with `why` and the version read |
| `GET /api/roles/<role>` | One role, its agent type's metadata, who holds it and who is free (7.10) |
| `POST /api/users/lin-zhou/resume`, `GET /api/users/lin-zhou/{brief,runs,record}`, `POST /api/mentions/5120/give` | Taking up again; one member; a mention of a role given to a member |
| `POST /api/hello` | Registers a PM session |
| `GET /api/me`, `/api/brief` | Only with a token: whose it is, its duty, task and issue; and all a new run has to know (2.3), with what git and the report files of tests say now. `brief` carries `notices`, `notices_more` and `notices_term` (the public-surface notices matching the task's claims, 18.6) |
| `GET /api/notices?q=…&task=…&issue=…&state=…&after=…&limit=…` | Public-surface notices (18.5): accepted by default; `q` repeatable (path, glob, code or surface id), all terms must match; newest by number first |
| `GET /api/changes?item=T1213&user=…&since=…` | History from a number on; `last=40` gives the last ones |
| `GET /api/events?since=48213` | Live events |
| `GET /api/health` | Version, number of the last change, `zone`: seconds which the clock of the machine is ahead of UTC |

### 7.2 Examples

Dispatch, by the PM:

```
POST /api/dispatch
Authorization: Bearer R0400.…
Idempotency-Key: 6f1c…
{"task": "T1213-3", "role": "runtime-engineer", "duty": "author"}

201
{"user": "zhou-mu", "name": "周牧", "run": "R0412", "token": "R0412.k7f3q9wz…",
 "task": "T1213-3", "state": "doing", "why_this_user": "coded round 2", "user_is_new": false,
 "warnings": ["17 issues are through and not pushed: open a delivery"], "change": 48213}
```

Hand-over, refused by a check of the template:

```
POST /api/tasks/T1213-3/submit
Authorization: Bearer R0412.…
{"what": "9e041c978, 4 rows, unit.log 31/31", "commits": ["9e041c978"]}

422
{"error": "check_failed",
 "message": "T1213-3 is not handed over:",
 "details": ["point P7 of selfcheck/T1213-points.md has no line which answers it"],
 "change": null}
```

Return of a unit test:

```
POST /api/tasks/T1213-4/return
{"points": "DBL-052/W1 refuses a valid program (pp. 31-32)", "fault": "design"}

200
{"task": "T1213-4", "round": 2, "reopened": ["T1213-2", "T1213-3", "T1213-4"], "change": 48240}
```

Changing a text which somebody else changed:

```
PUT /api/items/T1213/sections/result
{"version": 6, "text": "…"}

409
{"error": "version_conflict", "message": "Result of T1213 was changed by lin-zhou at 14:50 (version 7, yours 6).",
 "current": {"version": 7, "text": "…"}}
```

### 7.3 Errors

The body is always `{error, message, details, change}`. `error` is a code of section 4.3, or one of `bad_request`, `not_found` and `internal`. The message is written for an agent: what is wrong and what to do.

| Status | When |
| --- | --- |
| 400 | The request is not well formed; the field is named |
| 401, 403 | `no_user`; `not_allowed`, `not_assigned` |
| 404 | No such item |
| 409 | A conflict with the present state: transitions, order, versions, claims, busy users, taken tasks |
| 413, 415 | A file is larger than its kind allows; its first bytes are not those of its kind |
| 422 | Something is missing in the content: reasons, checks, estimates |
| 423 | `mirror`: the files still rule (11.4) |
| 500 | A defect; the text is in the server log, nothing was changed |

### 7.4 Many agents at once

- One process, one writing connection. Each change is one transaction; changes follow each other. Reading goes on meanwhile, because SQLite runs in WAL mode ([sqlite.org/wal.html](https://www.sqlite.org/wal.html)).
- Appending (log, comment, time) never conflicts. A comment is edited with its version, by its author only.
- Verbs (`dispatch`, `submit`, `pass`, `state`) are checked against the state inside the transaction. Of two requests for the same task or the same free user, one gets it and the other is refused.
- A whole text is changed with the version that was read. Without it the change is refused (`version_missing`), unless the text is still empty. `pm show` prints the version of each text. Adding to the end needs none.
- A field is changed with the version of the item that was read; `pm set` takes it with `--version`, and otherwise reads and writes in one call. The change is refused only if **the same** field or section was changed since; other changes of the issue do not matter.
- `Idempotency-Key`: a request repeated after a lost answer gets the first answer again and does nothing twice, also when it was the last one of its run. The same key with another request is a `bad_request`. Kept for 24 hours. The command line sets it by itself.
- **A repeated dispatch** gets the same user, run and task with `"token": null, "token_state": "given once"`, because the token is not stored. Nobody is assigned twice. If the first answer never arrived, `pm resume zhou-mu --new` gives a new token; the message says so.
- A check program runs before the transaction. If the task changed meanwhile, the request is refused.

### 7.5 Live events

From slice 2a on. The numbers they use are in the history from slice 1a on.

`GET /api/events` is a stream of server-sent events. Each is one row of `change`:

```
id: 48213
event: change
data: {"item":"T1213-3","task":"T1213","verb":"dispatch","by":"pm","user":"zhou-mu","fields":["state","assignment"]}
```

- It says what changed, not the new content; the page fetches what it shows.
- After an interruption the browser sends the last number, and the server sends what came after it.
- `event: activity` tells every 10 seconds who is active. It is not stored. `event: tests` does the same when a test run was asked for, began or ended.
- Agents do not listen; they ask.

### 7.6 Board, backlog and issue

**The form of the answers is `tools/pm/api/src/board.rs`**, from which the types of the screens are written; the pieces below show what matters. Only reading. The three work in mirror mode; every answer begins with the same head, so that a screen can say how old it is and what it does not know:

```json
"head": { "change": 48213, "mode": "mirror", "read_at": 1798735601, "workflow": 3, "workflow_fault": null,
  "notices": [ { "item": "T1209", "code": "file_ahead", "text": "The file says merge-queue; 实装 and 测试 have no pass." } ] }
```

**`GET /api/board?sprint=running&type=&kind=&holder=&priority=&show=tasks`**

```json
{ "head": {}, "scope": { "sprint": null, "why": "没有进行中的 Sprint", "waiting": 251 },
  "columns": [ { "column": 1, "label": "待办", "states": ["todo"], "count": 96, "more": 46 },
               { "column": 2, "label": "进行中", "states": ["doing"], "count": 34, "more": 0 } ],
  "cards": [ { "id": "T1268-3", "issue": "T1268", "title": "流程图：没分析到的位置一律标明未知", "type": "software",
    "kind": { "id": "code", "label": "实装" }, "state": "doing", "column": 2, "since": 1798728060,
    "returned": 2, "flag": null, "priority": "high", "points": 60, "estimate_h": 7, "delivery": "B309", "not_pushed": false,
    "holder": { "user": "林舟", "role": "runtime-engineer", "agent": "a5cf6ca23c6607777", "role_label": "运行时工程师", "alive": true, "seen": 1798735570 },
    "source": "gates",
    "progress": { "percent": 45, "source": "agent", "by": "林舟", "at": 1798867200,
      "steps": { "done": 2, "total": 4, "marks": ["done", "done", "current", "todo"] } },
    "next": "作者 林舟" } ] }
```

- `show=tasks` (as delivered) has one card for each task, those of a delivery too. `show=issues` has one for each issue with its tasks: the lanes of the board. An issue which is 完成 and not pushed has no card of a task any more after a day; how many there are is said in the head of the board and in the backlog.
- `sprint=running`, a date, or `all`. Without a running sprint, or when it has no issue, the answer has only the open issues of which something was begun; `scope.why` says so, and `scope.waiting` how many others there are.
- **With a sprint, all tasks of its issues.** Without one, 待办 has of each begun issue only the first task which is not done, and `waiting_behind` counts the later ones. `all_tasks=1` gives all tasks of all open issues, about 1,000 cards.
- 完成: with a sprint, all of its issues; without one, those of the last 24 hours. A column gives at most 50 cards, by priority and points, in 进行中 and 评审中 all; `more` says how many are left out, `column=1&after=…` fetches them.
- `flag`: that of the task, else **that of its issue**, and `of_issue` says which. It has `since`, `reason` and `for`; a missing part is `null` or empty.
- `holder`: in a state of the category `review` the reviewer, else the author; `null` when nobody is known at work, and `"not_recorded"` in `why_no_holder` when that cannot be known. `alive` is false after 30 minutes without a sign of life: the card says "安静 40 分钟", from `seen`. After 120 minutes `holder` is `null`, and the card says 无人.

**`GET /api/backlog?q=&type=&priority=&after=`**

```json
{ "head": {}, "sprints": [
    { "id": "2027-01-01", "state": "running", "exists": false, "from": 1798761600, "to": 1798848000, "goal": null, "issues": [], "hours": 0, "done": 0 },
    { "id": "2027-01-02", "state": "next", "exists": false, "goal": null, "issues": [], "hours": 0, "done": 0 } ],
  "backlog": { "count": 294, "issues": [ { "id": "T1268", "type": "software", "title": "…", "state": "doing", "priority": "high", "points": 60,
    "estimate_h": 7, "flag": null, "delivery": "B309", "not_pushed": false, "came_from": "2027-01-01",
    "tasks": [ { "id": "T1268-1", "kind": "study", "state": "done" }, { "id": "T1268-2", "kind": "design", "state": "done" } ] } ], "after": "…" } }
```

- **The sprint of the running day and the next one are always there, also empty**, and so is each one which is planned. `exists: false`: nothing is stored for it yet; the first goal or the first issue makes it. Closed ones come with `closed=10`.
- `not_pushed`: everything is done, and its type ends with a push which has not come. `delivery`: the issue which contains it and is not dropped; also a planned one.
- An issue stands in one place: in its sprint, else in the backlog. One which is 完成 is not in the backlog, also when it is not pushed. Work begun stands first there, then the order of 6.1; 100 at a time.
- **Progress and the next actor (9.16)**: `Card`, `IssueRow` and `Issue` each carry `progress` — `percent` 0 to 100, `source` `"agent"` (the assignee's own report in its last stand) or `"step"` (the template's weight of the steps done), `by` the reporter's name or null, `at` the stand's time (UTC seconds) or null, and `steps` `{done, total, marks}` with one `"done"`, `"current"` or `"todo"` per step not left out — and `next`, the one-line next actor in Chinese, with ` · 截止 HH:MM` where the hard stop applies. On a task card both are those of its issue. `core/src/progress.rs::of` is the one rule: the board, the backlog, the issue page, `GET /api/items` (so `pm show`, `pm list` and `pm brief`), the depends-open refusal hint and the exported task file's `progress:` line all read its values; the integer `progress` of an issue or delivery item in `GET /api/items` is `progress.percent`, the agent's report where it counts, else the floor. Points and charts (and the hours left from points) keep their own rule; points still uses `templates::progress`.

**`GET /api/issues/T1268`**: the issue with its texts (as `GET /api/items`), `links` by kind and direction (of a delivery what it contains, each with its state), and `tasks`, all of them with state, holder, `returned`, hours estimated and worked, reviews with verdict, reason and time, and **`transitions`: which ones are possible now, for whom, and what each needs**, from the workflow in force. A screen draws its buttons from that and knows no rule itself. In mirror mode they come with `"refused": "mirror"`. Its `notices` are the board warnings (7.6); it also has `surface_notices` (18.5: the public-surface notices of its tasks, every state, newest by number first) and `relevant_notices` (accepted public-surface notices of other issues matching its claims, newest by number, at most 20).

`GET /api/workflow` gives the version in force: states, columns, transitions, labels of kinds and types.
`GET /api/items/…` stays; its kinds are `issue`, `task`, `sprint` and `delivery`. `with=notices` adds `notices` (`SurfaceNotice`): of a task its own, of an issue those of its tasks, of a sprint those of the tasks of its issues and of its own tasks, of a delivery those of the tasks of the issues it carries and of its own tasks (every state, newest by number first); `GET /api/deliveries/{id}` already includes them; the list of parts in the refusal of an unknown `with` names `notices` too.

### 7.7 Test machines, cost and timeline

Forms: `api/src/reports.rs`, for the screens `web/src/api/more.ts`. They only read, and no user is needed. What is not recorded is null, never 0. A run says what kind of command it has, never the command, which can hold anything.

- **`GET /api/pool`**: the machines of the last report with load of two hours, runs and end; the queue; problems which stand; the last 30 runs which ended within an hour, and how many there were; for each machine of today its runs and hours.
- **`GET /api/cost?day=`**: a day, by issue and role; without a day, or for one without a record, today, and `day` says which it is. What is no day is refused. Until the rule of 6.4 for the minutes of a machine is there, the money of the day is laid on the runs by their minutes, idle time with it. Runs whose end is not known are left out. An agent with several issues counts in equal parts. The sessions of the PM are the item `pm`; `pm: false` when nothing is recorded of them on that day. All other sessions of Claude Code in this project are the item `session`: which of them was the PM's cannot be told.
- **`GET /api/time`**: of each open issue which was begun its tasks with their stretches. A review lasts from the hand-over to the verdict. Work is what the ledger tells of hours; it goes to the task whose kind the line names, else to the first which this role writes and which had not passed. Hours nobody wrote down are a gap. The forecast is null: the old `network.md` is no longer read, and the forecast comes from the database with slice 4.

### 7.8 Charts of the PM

Forms: `api/src/charts.rs`. The past comes from the database: the table `change` replayed from an empty image; for each hour in which an issue or a task changed, the state after its last change, and the state as it is now. For a database taken over from the old ledger, the setting `chart-history` keeps once the points which the git history of the old task files gave (the last commit of each hour since 2026-12-22) and the state of the database at the last change the old files reflected (the `(exported)` marker of the export, else the last pass over the files or the switch). The fields come from that database state; the progress of an issue still open comes from its old file, since old issues have no template version to work it out from. The priority of the points from the git history is read as the database read the old files: the first word or digit of `priority:` (`high`, `high (Japanese)`, `1`), so the historical burn uses DB-true priority and may differ from what the old scripts printed, which compared the whole value with `high`. Every change after that sequence is replayed from `change` once on top, so no change made after the last export or while the backfill is read is lost. If the old task files or their git history cannot be read, the charts refuse with the reason and `chart-history` records `unavailable`, never silently using the database history alone for figures before the switch; when there is no git history of old task files at all, `chart-history` records `without_git` and the database history alone is used. The history is read once and held for a minute. On a database taken over from the old ledger the first read builds this backfill, reading the git history of the old task files (about half a minute in the real ledger) while it holds the lock of the chart history; chart requests wait for it. The server begins it in a thread when it starts; after the backfill is kept, the first read takes about a second.

- **`GET /api/burn`**: for each point issues and hours which are left, and what since the first point was added, done and left out: left = first + added − done − dropped, also for the issues of high priority alone. An issue with another estimate, or which becomes high or is no more, or is opened again, is added, with less than nothing when it goes. The hours left are the estimate less the progress; issues without an estimate are counted apart. What waits for the push is left. The states are those of the database; the progress is that of the last task done by its template.
- The sprint in it: from 09:00 to 09:00, its issues from `sprint_issue` of the service, else those whose history has `sprint: 2027-01-01`; the goal from the service, else from `sprints/<day>.md`.
- **`GET /api/ages`**: the state of each open issue as the board has it, since when it is so by that history, and since when it is in work, by it or by the first line of a review. `took`: hours from the begin of the work to the end of the issues finished within 7 days, the middle and what 85 % did not exceed; null for fewer than 5. An issue older than that line is looked at.
- **`GET /api/returns`**: for each kind of work and each day how many tasks had a review, how many passed the first one, and the returns; each return with its words. What a return speaks of is found by words in it (`CAUSES`), since no reviewer names a cause of a fixed list; one can speak of several, and those which fit nowhere are counted.
- **`GET /api/estimates`**: estimate and hours worked of each finished issue which has both, with its role and size; how many lack one of them. The screen shows the middle of worked ÷ estimated.
- **`GET /api/load`**: for each role who is at work, tasks whose turn it is and at which nobody is, and those handed over without a reviewer; and the stations of 6.5 with the hours which issues waited there within 24 hours: the push, each review from the hand-over to the verdict, a test machine, an answer of the user. Waiting for a dispatch is not recorded.
- **`GET /api/path`**: the open issues of high priority and those for which they wait, each with its earliest begin and end, its slack and its level, from the links of now, the estimates and the progress. Waiting for one and following one with the same files count alike. Issues which wait for one another in a circle are named, and there is no path then. This and `/api/wbs` read only the database's state of now: they do not wait for the history.
- **`GET /api/wbs`**: subsystems and areas from section 3 of `wbs.md`, and the open issues with their tasks, state and hours of now. An issue which `wbs.md` does not have has no group; one cut from another names it.

**What the types lack** (77e8ed3a4c), all of it added without changing what is there:

| Where | Missing |
| --- | --- |
| `Card`, `IssueRow`, `Issue` | `epic: Option<Named>`; `Issue` also `due`, `pushed` (time), `labels` |
| `LinkKind` | `found_in`, `relates`; `IssueLink.planned` |
| `Source` | `pushed`, `exception`. `time` falls away, since a line "(open)" begins nothing any more (11.1) |
| `Need` | `later`, `carried_done`, `for` |
| `WaitsFor` | Beside `item` one of `comment`, `user`, `words` |
| `TransitionRow`, `Transition` | `counts` |
| `Entry` | `asks`, `options`, `recommendation`, `answers`, with the questions (2a) |

### 7.8 What the words of a text lead to

Texts of issues, tasks, comments and histories name files, commits, rows and issues as we write them. The screen finds the words which may lead somewhere (`web/src/names.ts`), asks once for all of them, and makes links of those with an answer.

| Request | Answer |
| --- | --- |
| `GET /api/resolve?of=T1310&w=…&w=…` | Each word (at most 200) with what it leads to: issue, task, page of 知识 with its heading, row, commit, file. `to` is the address in the screens. None: plain text. Several: the user chooses |
| `GET /api/file?path=…&from=…` | Text of a file: at most 2,000 lines or 512 KB, `more`, its last commit. `rev`: as a commit has it; `of`: named in the text of this issue; `tree`: the file as it is on the disk of a place (`main` or the folder name of a worktree, 7.9), `where` `working` for the main checkout and `worktree` for a worktree. `masked`: whether private words or keys were covered by `▇▇▇` |
| `GET /api/commit/<sha>?path=…` | Message, files, difference (at most 512 KB), whether it is on `main` |

- **Forms of a path**: the whole one, its end (`emit.rs`), its parts in this order (`ir/undefined.rs`, `crates/…/lib.rs`), `…` in a name (`tasks/T1297-…md`), the path in a worktree, each with lines (`:120`, `:120-135`, `:24,25`).
- **Where it is looked for**, the first place which has it counts: the worktree which the path names; the ledger on the disk and `main`; the branch of the issue in whose text it stands, then what is not committed in its worktree; what the ledger had on `main`; `reference/`; the logs of the pool.
- **What `main` has is not always what is meant.** When the branch of the issue has another file of that name, or another content of a file which is named with a line, both are given, the branch first, each with its place; nobody but the reader knows which one the text means. The ledger in a branch is an old one and never offered.
- The file of an issue leads to the issue, and a text of 知识 to its page.
- **No path is opened as it was asked for.** It is looked up in the lists of git (tracked, or there and not ignored). Never shown: links on the disk, `.env`, keys, `private-words.txt`, everything else outside of the repository. A log of the pool is shown only when one of our texts names it. Of a manual below `reference/` only the name and size are told.
- Private words and keys are hidden as everywhere (3.4). **A phrase is one also when it stands on two lines**, whatever stands between: the end of the line, signs of comments, quotations, lists and tables. A difference is read for it twice, as the file was and as it is, without the signs at the begin of its lines. The same search refuses such a phrase in a new text.

### 7.9 The code screen

What screen 9.14 reads. All addresses are `GET` and read only; none needs a user or a token, none writes a row of the database, and the service writes no file of the repository. The one file a request can leave in a place is `cobaltite analyze`'s names cache `<project-root>/.cobaltite-analyze/names.json` (documented in `docs/ai/graph-export/units.md`, ignored by git), written by the graph endpoint's child and not by the service; the temporary graph folder lies beside the database (below). No code of 4.3 is added: an answer is the `Refusal` shape of `/api` with `bad_request` (400), `not_found` (404), `not_allowed` (403, the WebSocket origin only) or `internal` (500). Unknown query fields are refused by `question()` as everywhere: 400 `The request is not well formed: …`. A required query field that is absent is the same 400 from `question()` (serde's `missing field` message naming the field), before any place, path, commit or Origin check: `place` for `/api/code/tree` and `/api/lsp`; `path`, `tree` and `program` for `/api/code/graph`; `path` for `/api/file`; `from` and `to` for `/api/code/diff`. Absent optional fields: `dir` is the root; `path` of `/api/code/diff` asks for the list only; `rev`, `of`, `tree`, `from` and `line` of `/api/file` are as today. The Host check of the `/api` scope (2.4) runs before the handler. Forms: `core/src/leads/` (`code.rs` for places, tree, refs, diff; `graph.rs` for the graph) and `server/src/code.rs`, `server/src/lsp.rs`; answers are `Value` as in 7.8 (no type in `api`, none in `types.ts`).

**One rule for what is listed and what may be opened.** Each file the code screen shows belongs to a **place**: `main` (the working tree of the main checkout) or a worktree named by its folder (`git worktree list`). The files of a place are its working tree on disk: tracked in the index or untracked and not ignored (`git ls-files -z -c -o --exclude-standard --full-name -- .` in its root), a real file (`is_file()` and its canonical path equals its path: no link that leaves the place), no path `is_secret` (7.8). A file deleted from disk, ignored, `.git`, a secret or a link leaving the place is in no list and is refused with the same `没有这个文件。` as `/api/file` names it today. `place_root(id)` is the one function of the places: `main` or the folder name of the main checkout gives the repository root (`where` `working`); a worktree's folder name gives its root (`where` `worktree`); any other id is unknown. The same checks serve `/api/code/tree` and `/api/file?tree=`, and the place of a graph run and of an LSP session.

**Order of checks** (each endpoint, after Host and query parsing): `/api/code/tree` and `/api/code/graph`: place → dir or path syntax and secret → the place's listing contains it → `dir` exists or `program` syntax → the endpoint's work. `/api/code/diff`: `from` syntax and commit → `to` syntax and commit → path syntax and secret → the changed list (the full list after hiding secret paths, before the 500-entry cap) → the path is an entry of that list (`path` or `was`) → the diff text. `/api/lsp`: place → `Origin` → upgrade → cap → spawn. `/api/file` keeps today's order (`core/src/leads/show.rs:25-74`): path syntax and secret → `rev` syntax and commit (when given) → `tree` place and its listing (when given) → the existing places in their order: a shown `logs/` log → the ledger on disk (`.claude/ledger/`) → the file on `main`'s commit → the manual note (`reference/`) → the branch of `of`, then its worktree → content. Nothing is spawned, no git command runs for the endpoint and no content is read before the checks of the request pass; a `git` failure after them is 500 `internal`.

| Request | Answer |
| --- | --- |
| `GET /api/code/places` | `{places: [{id, kind, label, root, branch, commit, issue}]}`; `main` first, then worktrees by label (byte order); `kind` `main` or `worktree`; for a worktree `id` and `label` are its folder name; for the main checkout both are `main`; `root` the absolute folder; `branch` null when detached; `commit` the full 40-hex commit of the place (for a worktree: its branch tip, else HEAD); `issue` the issue whose `worktree` basename or `branch` names the worktree, else null. The main checkout is `main` once and not again under its folder name |
| `GET /api/code/tree?place=<id>&dir=<path>` | `{place, dir, entries: [{name, path, kind}]}`; `place` is required (absent: 400 `The request is not well formed: …`); one segment of the listing of that place; `kind` `dir` or `file`; directories first, then files, each by `name` byte order; paths are relative to the place root; `dir` absent is the root. `dir` is refused 400 `dir 只能是位置里的路径。` unless it is empty or segments of non-empty, not `.` or `..`, no leading `/`, no NUL; a directory no listed path lies below (or a listed file) is 404 `没有这个目录。` |
| `GET /api/code/refs` | `{refs: [{name, commit, short, at, subject}]}`: branches `refs/heads` by committer date newest first, then by name; `commit` 40 hex, `short` its first 10 lowercase hex, `at` unix committer date; `subject` masked with `hidden.mask` |
| `GET /api/code/diff?from=<sha>&to=<sha>[&path=<path>]` | Two commits: `{from: {id, short, at, subject}, to: {…}, files: [{path, was, change, added, deleted}], more}`, and with `path` also `path` and `diff`; without `path` neither `path` nor `diff` is there. In `from` and `to`: `id` the full 40-hex commit, `short` its first 10 lowercase hex, `at` unix committer date, `subject` its first message line masked with `hidden.mask` as `refs` masks its subject. `files` is the list of a two-tree diff (`git diff-tree -r -M -z --no-commit-id <from> <to>`) in git order, the same fields as `files` of `/api/commit`, at most 500 entries with `more: true` beyond; an entry whose `path` or `was` has `is_secret` is left out before the cap; the list is the same with or without `path`. With `path` (the new or the old name of a renamed file): `path` is matched against every entry of the full filtered list, before the 500 cap, by `path` or `was`; no entry is 404 `这两个提交之间没有改这个文件。` (this includes a path whose content is the same in both commits); a valid `path` with `is_secret` is 404 `没有这个文件。` before any diff is computed. The matched entry gives the answer's `path` as the entry's `path` (the new name, also when the old name was asked) and `diff`, the unified difference of that one file: `git --literal-pathspecs diff-tree -r -M -p --no-commit-id --no-ext-diff --no-textconv <from> <to> -- <entry.path> <entry.was>` with both names in the pathspec when the entry was renamed (as `commit()` does, `core/src/leads/show.rs:233`) and only `<entry.path>` otherwise, masked with `mask_diff` (private words and keys only), at most 512 KB with `more: true` when cut; a binary entry's diff is git's own text (`Binary files a/<path> and b/<path> differ`), not special-cased at the API |
| `GET /api/code/graph?path=<path>&tree=<place>&program=<NAME>` | Control flow and data flow of one program as JSON (docs/ai/graph-export, format 30): `{path, place, program, project, nodes, edges, counts: {nodes, edges}, more, notice}`. `path`, `tree` and `program` are required (absent: 400 `The request is not well formed: …`). `path` and `place` echo the query; `project` is the absolute path of the project root passed to `--project` (nearest folder from the file's folder up to the place root with `cobaltite.toml`, else the file's folder, resolved against the place root); `program` is the name as asked in the query and passed unchanged to `--program`. Runs `<cobaltite> analyze --project <project-root> --program <NAME> --compress none --jobs 1 -o <out>` with cwd the place root, `--program` and `<NAME>` as two arguments; `<out>` is a fresh folder under `<database folder>/graphs/` (below) removed afterwards whatever the result; timeout 60 s; at most 2 runs at once (a third waits). `nodes` and `edges` are the JSON objects of `graph.ndjson` (vertices then edges), strings masked, at most 5,000 vertices, 20,000 edges and 4 MiB of JSON with `more: true` and the notice `图太大，只显示前 5000 个顶点和 20000 个边。`; `counts` are those of the whole graph. `program` is 1 to 200 characters, no character with code point below U+0020 or equal to U+007F, and does not begin with `-`; every other character is allowed (spaces, letters, digits, `- _ # $ @ % . / ~`, punctuation as `; ( ) ' "`, characters outside ASCII), else 400 `program 只能是 PROGRAM-ID。`; `analyze` exiting other than 0 is 400 `cobaltite analyze 失败：<first stderr line, at most 300 chars>` (or `cobaltite analyze 失败（退出码 <n>）。` without stderr); no such program, a name in several units and a bad project are this refusal, its words cobaltite's |
| `GET /api/lsp?place=<id>` (WebSocket) | One WebSocket per session, bridging to `<lsp> --stdio` (default `cobaltite-lsp`, pm-server flag `--lsp`) with cwd the place root. Before the upgrade: `place` is required (absent: 400 `The request is not well formed: …` before `Origin`); place unknown 404 `没有这个位置：<id>。`; `Origin` missing or not `http://<Host>` 403 `not_allowed` `The language service answers only to the page of this service.`; no process is spawned. After the upgrade: a fifth live session is closed 1013 `语言服务已满（最多 4 个连接），稍后再试。`; a spawn failure is 1011 `语言服务没有启动：找不到 <path>（启动 pm-server 时用 --lsp 指定路径）。`. Each text message of the page, continuations joined, is one JSON-RPC 2.0 message (must parse as JSON, else close 1008 `消息不是 JSON。`; above 8 MiB, close 1009 `消息太大。`); the server writes it to the child as `Content-Length: <n>\r\n\r\n<body>` and sends each child message as one text message (binary frame from the page: close 1003). Body above 8 MiB, header above 8 KiB or a malformed Content-Length from the child: 1011 `语言服务器的消息不对。` and the child is killed. The page closes or the child exits: the child is killed and reaped, and the page is closed 1011 `语言服务退出了。` when the child ended first. The server does not parse LSP JSON; the page sends `initialize` with `rootUri: null` and `workspaceFolders: null`, so cobaltite-lsp takes the nearest `cobaltite.toml` of a file or analyzes it alone (no index of the whole repository in the background). The LSP's texts are relayed unmasked; the limit is stated in the bullet below |

- **`/api/file` with `tree=<place>`** (7.8): the file as it is on disk in that place, for every file of its listing, not only uncommitted ones; `where` `working` for `main` (also the folder name of the main checkout), `worktree` for a worktree; unknown place 404 `没有这个位置：<name>。`; a path not in the listing 404 `没有这个文件。` (today's words `工作树里没有这个文件，或者工作树已经删掉了。` go). Every `/api/file` answer carries `masked` (boolean): true when `hidden.mask` changed the text; false for a binary, for the manual note (the early return at `core/src/leads/show.rs:55-60` includes `masked: false`) and for any answer without changed text. Everything else of `/api/file` stays: binary, Shift_JIS note, chunks of 2,000 lines or 512 KB, private words hidden, `rev`/`of`/no parameter unchanged.
- **`from` and `to`** are commit ids: 4 to 40 hex digits, resolved to a full commit (an ambiguous short one is unknown). A word that is not hex 4 to 40 is 400 `from is the number of a commit.` / `to is the number of a commit.`; hex which is no commit (ambiguous included) is 404 `没有这个提交。`. `from` is checked before `to`, both before `path`. Branch names are not accepted; the picker sends the commit of a ref from `/api/code/refs` or a place. The header of each side is `{id, short, at, subject}`: `id` 40 hex, `short` its first 10 lowercase hex, `at` unix committer date (`%ct`), `subject` its first message line masked with `hidden.mask` as `refs` masks its subject; a private word in a subject is therefore `▇▇▇` (C28).
- **Graph tool**: the program is `--cobaltite <path>`, default `cobaltite` on the PATH. A spawn error (not found or not executable) is 500 `没有运行 cobaltite：找不到 <path>（启动 pm-server 时用 --cobaltite 指定路径）。`; a timeout is 500 `cobaltite analyze 超时（<n> 秒）。`, where `<n>` is the configured timeout in whole seconds (HTTP gives 60; the runner takes it as a parameter, core tests give 1 and wait one second); after a success without `graph.ndjson`, with a line that is not JSON, or without a `node`/`relationship` object, 500 `cobaltite analyze 没有给出图。`. `<out>` is a fresh folder under `<database folder>/graphs/` (`paths.database.with_file_name("graphs")`, beside `checks`, `search.db` and `machines.db` of `server/src/lib.rs:98-128`; `~/.cobaltite/pm/graphs/` by default; `--db` and `--test-data` move it with the database), removed whatever the result. `cobaltite analyze` writes its names cache `<project-root>/.cobaltite-analyze/names.json` beside the project (its documented place, ignored by git).
- **What the LSP reads**: the page opens only files whose `/api/file` text is whole and unmasked; a masked file, a file cut at 2,000 lines or 512 KB, a binary or a manual gets no session and the screen says why (9.14). The document URI is `file://<place root>/<path>`; `/api/code/places` gives `root` for it. The page uses `textDocument/definition`, `hover`, `documentSymbol` and `publishDiagnostics`; no `didChange` (read-only). The LSP's words are cobaltite's own and are shown unmasked as it sends them: cobaltite-lsp reads the project's copybooks and other programs from disk (`apps/cobaltite-lsp/src/projects.rs`, `OnDisk`), so a private word that stands only in a copybook or another program of the project, not in the opened file, can appear in hover, diagnostic and symbol text. A file whose own text is masked opens no session, and the board's own answers (file, diff, graph) are masked; masking the LSP's texts would need the word list in the page or parsing the stream in the server, which this slice does not do: this is a stated limit (16.9, 15, P6).
- **No new write**: the code screen has no address to edit, save, commit, claim or run anything. A comment on a line is an ordinary comment of an item through `POST /api/items/<item>/comments` (7.1, 2.4): the page sends `X-PM-Request` and `Idempotency-Key` as everywhere, the server's rules of 4.3 and permissions apply unchanged. The text begins with `<path>:<line> `, which `/api/resolve` (7.8) turns into a link.

### 7.10 Members, roles and agents

What screen 9.14 reads. All addresses are `GET` and read only; none needs a user or a token, none writes a row or a file of the repository. No code of 4.3 is added: an answer is the `Refusal` shape of `/api` with `bad_request` (400), `not_found` (404), `not_allowed` (403, the WebSocket origin only) or `internal` (500). Unknown query fields are refused by `question()` as everywhere: 400 `The request is not well formed: …`. The Host check of the `/api` scope (2.4) runs before the handler. Forms: `core/src/leads/` (`code.rs` for places, tree, refs, diff; `graph.rs` for the graph) and `server/src/code.rs`, `server/src/lsp.rs`; answers are `Value` as in 7.8 (no type in `api`, none in `types.ts`).

**One rule for what is listed and what may be opened.** Each file the code screen shows belongs to a **place**: `main` (the working tree of the main checkout) or a worktree named by its folder (`git worktree list`). The files of a place are its working tree on disk: tracked in the index or untracked and not ignored (`git ls-files -z -c -o --exclude-standard --full-name -- .` in its root), a real file (`is_file()` and its canonical path equals its path: no link that leaves the place), no path `is_secret` (7.8). A file deleted from disk, ignored, `.git`, a secret or a link leaving the place is in no list and is refused with the same `没有这个文件。` as `/api/file` names it today. `place_root(id)` is the one function of the places: `main` or the folder name of the main checkout gives the repository root (`where` `working`); a worktree's folder name gives its root (`where` `worktree`); any other id is unknown. The same checks serve `/api/code/tree` and `/api/file?tree=`, and the place of a graph run and of an LSP session.

**Order of checks** (each endpoint, after Host and query parsing): `/api/code/tree` and `/api/code/graph`: place → dir or path syntax and secret → the place's listing contains it → `dir` exists or `program` syntax → the endpoint's work. `/api/code/diff`: `from` syntax and commit → `to` syntax and commit → path syntax and secret → the changed list → the path is among the shown entries → the diff text. `/api/lsp`: place → `Origin` → upgrade → cap → spawn. `/api/file` keeps today's order: path syntax and secret → `rev` syntax and commit, else `of`, else `tree` place → the listing (for `tree`) → content. Nothing is spawned, no git command runs for the endpoint and no content is read before the checks of the request pass; a `git` failure after them is 500 `internal`.

| Request | Answer |
| --- | --- |
| `GET /api/code/places` | `{places: [{id, kind, label, root, branch, commit, issue}]}`; `main` first, then worktrees by label (byte order); `kind` `main` or `worktree`; `root` the absolute folder; `branch` null when detached; `commit` the full 40-hex commit of the place (for a worktree: its branch tip, else HEAD); `issue` the issue whose `worktree` basename or `branch` names the worktree, else null. The main checkout is `main` once and not again under its folder name |
| `GET /api/code/tree?place=<id>&dir=<path>` | `{place, dir, entries: [{name, path, kind}]}`; one segment of the listing of that place; `kind` `dir` or `file`; directories first, then files, each by `name` byte order; paths are relative to the place root; `dir` absent is the root. `dir` is refused 400 `dir 只能是位置里的路径。` unless it is empty or segments of non-empty, not `.` or `..`, no leading `/`, no NUL; a directory no listed path lies below (or a listed file) is 404 `没有这个目录。` |
| `GET /api/code/refs` | `{refs: [{name, commit, short, at, subject}]}`: branches `refs/heads` by committer date newest first, then by name; `commit` 40 hex, `short` 10, `at` unix committer date; `subject` masked |
| `GET /api/code/diff?from=<sha>&to=<sha>[&path=<path>]` | Two commits: `{from: {id, short, at, subject}, to: {…}, files: [{path, was, change, added, deleted}], more, path?, diff?}`. `files` is the list of a two-tree diff (`git diff-tree -r -M -z --no-commit-id <from> <to>`) in git order, the same fields as `files` of `/api/commit`, at most 500 entries with `more: true` beyond; a path or `was` with `is_secret` is left out of the list; the list is the same with or without `path`. Without `path`: the list only. With `path` (the new or the old name of a renamed file): also `diff`, the unified difference of that one file as `--no-ext-diff --no-textconv --literal-pathspecs` gives it, masked with `mask_diff`, at most 512 KB with `more: true` when cut; `path` must match an entry (`path` or `was`), else 404 `这两个提交之间没有改这个文件。`; a valid `path` with `is_secret` is 404 `没有这个文件。` before the diff is computed |
| `GET /api/code/graph?path=<path>&tree=<place>&program=<NAME>` | Control flow and data flow of one program as JSON (docs/ai/graph-export, format 30): `{path, place, program, project, nodes, edges, counts: {nodes, edges}, more, notice}`. Runs `<cobaltite> analyze --project <project-root> --program <NAME> --compress none --jobs 1 -o <out>` with cwd the place root; `<project-root>` is the nearest folder from the file's folder up to the place root with `cobaltite.toml`, else the file's folder; `<out>` is an empty folder under `~/.cobaltite/pm/graphs/` removed afterwards; timeout 60 s; at most 2 runs at once (a third waits). `nodes` and `edges` are the JSON objects of `graph.ndjson` (vertices then edges), strings masked, at most 5,000 vertices, 20,000 edges and 4 MiB of JSON with `more: true` and the notice `图太大，只显示前 5000 个顶点和 20000 个边。`; `counts` are those of the whole graph. `program` is 1 to 200 characters, none a control character (below U+0020 or U+007F), and does not begin with `-` (spaces, letters, digits, `- _ # $ @ % . / ~` and characters outside ASCII are allowed), else 400 `program 只能是 PROGRAM-ID。`; `analyze` exiting other than 0 is 400 `cobaltite analyze 失败：<first stderr line, at most 300 chars>` (or `cobaltite analyze 失败（退出码 <n>）。` without stderr); no such program, a name in several units and a bad project are this refusal, its words cobaltite's |
| `GET /api/lsp?place=<id>` (WebSocket) | One WebSocket per session, bridging to `<lsp> --stdio` (default `cobaltite-lsp`, pm-server flag `--lsp`) with cwd the place root. Before the upgrade: place unknown 404 `没有这个位置：<id>。`; `Origin` missing or not `http://<Host>` 403 `not_allowed` `The language service answers only to the page of this service.`; no process is spawned. After the upgrade: a fifth live session is closed 1013 `语言服务已满（最多 4 个连接），稍后再试。`; a spawn failure is 1011 `语言服务没有启动：找不到 <path>（启动 pm-server 时用 --lsp 指定路径）。`. Each text frame of the page is one JSON-RPC 2.0 message (must parse as JSON, else close 1008 `消息不是 JSON。`); the server writes it to the child as `Content-Length: <n>\r\n\r\n<body>` and sends each child message as one text frame (binary frame from the page: close 1003). Body above 8 MiB, header above 8 KiB or a malformed Content-Length from the child: 1011 `语言服务器的消息不对。` and the child is killed. The page closes or the child exits: the child is killed and reaped, and the page is closed 1011 `语言服务退出了。` when the child ended first. The server does not parse LSP JSON; the page sends `initialize` with `rootUri: null` and `workspaceFolders: null`, so cobaltite-lsp takes the nearest `cobaltite.toml` of a file or analyzes it alone (no index of the whole repository in the background) |

- **`/api/file` with `tree=<place>`** (7.8): the file as it is on disk in that place, for every file of its listing, not only uncommitted ones; `where` `working` for `main` (also the folder name of the main checkout), `worktree` for a worktree; unknown place 404 `没有这个位置：<name>。`; a path not in the listing 404 `没有这个文件。` (today's words `工作树里没有这个文件，或者工作树已经删掉了。` go). Everything else of `/api/file` stays: binary, Shift_JIS note, chunks of 2,000 lines or 512 KB, `masked` (new: true when `hidden.mask` changed the text), private words hidden, `rev`/`of`/no parameter unchanged.
- **`from` and `to`** are commit ids: 4 to 40 hex digits, resolved to a full commit (an ambiguous short one is unknown). A word that is not hex 4 to 40 is 400 `from is the number of a commit.` / `to is the number of a commit.`; hex which is no commit (ambiguous included) is 404 `没有这个提交。`. `from` is checked before `to`, both before `path`. Branch names are not accepted; the picker sends the commit of a ref from `/api/code/refs` or a place.
- **Graph tool**: the program is `--cobaltite <path>`, default `cobaltite` on the PATH. A spawn error (not found or not executable) is 500 `没有运行 cobaltite：找不到 <path>（启动 pm-server 时用 --cobaltite 指定路径）。`; a timeout is 500 `cobaltite analyze 超时（60 秒）。`; after a success without `graph.ndjson`, with a line that is not JSON, or without a `node`/`relationship` object, 500 `cobaltite analyze 没有给出图。`. `cobaltite analyze` writes its names cache `.cobaltite-analyze/names.json` beside the project (its documented place, ignored by git); the graph folder under `~/.cobaltite/pm/graphs/` is removed whatever the result.
- **What the LSP reads**: the page opens only files whose `/api/file` text is whole and unmasked; a masked file, a file cut at 2,000 lines or 512 KB, a binary or a manual gets no session and the screen says why (9.14). The document URI is `file://<place root>/<path>`; `/api/code/places` gives `root` for it. The page uses `textDocument/definition`, `hover`, `documentSymbol` and `publishDiagnostics`; no `didChange` (read-only). The LSP's words are cobaltite's own and are shown as it sends them.
- **No new write**: the code screen has no address to edit, save, commit, claim or run anything. A comment on a line is an ordinary comment of an item through `POST /api/items/<item>/comments` (7.1, 2.4): the page sends `X-PM-Request` and `Idempotency-Key` as everywhere, the server's rules of 4.3 and permissions apply unchanged. The text begins with `<path>:<line> `, which `/api/resolve` (7.8) turns into a link.

## 8. Command line

This is the whole; which commands slice 1 has stands in section 13.

`pm` is a small Rust program which calls the API. Agents call it by its absolute path, `/home/demo/Workspaces/koopa-rs/tools/pm/pm`, from every worktree.

- Output: one line for a change, a short table for a list, at most 40 lines (`pm brief`: 80); `--all` gives everything, `--json` the answer of the API.
- **No text is cut without a word**: a view which leaves something out ends with the command which shows it, and that command leaves out nothing. A test puts a long text into every field of every view.
- `-` as a text reads it from the standard input, so that long texts need no quoting.
- A task is named `T1213-3`, `T1213-code` or `T1213 code`. A token is taken only from `-t`, never from a file or a variable.
- `tools/pm/pm` is a small script, which begins the program installed in `~/.cobaltite/pm/bin`: a merge or another branch in the main checkout never replaces a program in use.
- `set` takes `claims=` and `depends=` too: the whole list, as it should be then.
- Exit code: 0 done; 1 refused, with the message; 2 wrong use; 3 the server does not answer. It tries for 30 seconds, then fails. It never writes to a file instead. A change without an answer names a key: the same command with `--key` does it once, not twice. Without `-t` only the reading commands work.

```
$ pm -t R0412.k7f3… start
周牧 · T1213-3 code · author · round 3 · since 14:54
Read: pm -t R0412.k7f3… brief

$ pm -t R0412.k7f3… submit "9e041c978, 4 rows, unit.log 31/31"
T1213-3 code submitted (round 3). You keep the task until the review is over.
1 new comment for you: pm -t R0412.k7f3… read

$ pm wake
wake 15:10: 10 lines · in work 38/40 · through, not pushed 17 ⚠ · reviews waiting: study 3, code 1
MACHINE       i-066288…          -          -                       ends in 18 min, 2 runs; T1289 would take 25 min
STALE-BLOCK   T0918              PM         -          01-01 08:34  waits for T0889 (done): the block is stale; pm state T0918 doing --why "…"
REVIEW        T1213-3 code       PM         zhou-mu    01-02 15:01  waits for a reviewer for 9 min; free: bai-hua; pm dispatch T1213-3
RETURNED      T1268-3 code       PM         -          01-02 14:41  returned 29 min ago, 2 returns, nobody at it; was lin-zhou: pm dispatch T1268-3
LOST          T1207-3 code       PM         ye-qing    01-02 13:58  ye-qing: its agent ended without a hand-over: pm resume ye-qing
STALE         T1146-2 design     PM         wen-ru     01-02 12:56  wen-ru, no activity for 134 minutes: pm resume wen-ru
PUSH-WAIT     T1406              PM         -          01-02 11:48  joined 19ead82d3d 3 h 22 min ago, not pushed: pm check B315
NOBODY        T1286-3 code       PM         -          01-02 14:58  in work, and its next task has no author; design passed 14:58; not yet: T1286 claims no path: pm set T1286 claims=…
BLOCKED       T0004              PM         -                       缺实际使用的 Pro*COBOL 批处理程序
TODO-HIGH     T1123              PM         -          01-01 14:44  high priority, todo for 24 h 26 min, not dispatched; owner: PM — dispatch T1123-1

$ pm team
java-engineer      ye-qing  T1207-3 code   agent ended ⚠      su-cheng  free 2h50
runtime-engineer   lin-zhou free 0h29    zhou-mu  T1213-3 code  in review
team 22 · working 11 · waiting 4 · free 7 · bottleneck: test machine, 31 h waited in 24 h

$ pm tests
 waiting  8842 T1289  precheck.sh         88 points   place 1   about 15:24 on i-066288…
          8843 T1146  COBALTITE_CASES=…   61 points   place 2   about 15:31
 running  8840 T1213  cargo test -p …     since 14:52, about 4 min left
 i-066288…  32 cores  3 of 5 runs  load 41  disk 56 %  ends 18:03
```

### 8.1 Commands

| For | Command |
| --- | --- |
| Every specialist; the token knows user, issue and task | `brief`, `start`, `log <text>`, `block <reason> --for <whom or what>`, `submit <what> --summary "<要点>" [--commit … --confirm … --try]`, `stop`, `ask --for pm/user "<question>"` |
| | `result - [--version n or --append] [--section <name>]`, `stands [- [--percent N]]` (with `--percent`, 0 to 100, the first line of the section becomes `Progress: N%`, 9.16; the argument has `allow_hyphen_values = true`, so `--percent -1` and `--percent=-1` both reach the validation; an invalid value is wrong use, exit 2, before reading stdin or any request: `--percent must be a whole number from 0 to 100 (got "<text>")`), `comment [<id>] "<text with @names>"`, `comment --edit <number>`, `read`, `propose "<title>"`, `link <file or commit>`, `file add <path>… [--at <id>] [--kind …]`, `file withdraw <D####>` |
| Reviewer | `pass <what was read>`, `return <points> [--fault <task>]` |
| Reading | `show <id>`, `list [filters]`, `tree [id]`, `find <words>`, `history <id or user>`, `comments <id>`, `files <id>`, `file get <D####> [--to <path>]`, `team`, `tests`, `machines`, `cost [--by issue,task,sprint,day]`, `load`, `notices [<term>…] [--state …] [--task …] [--issue …] [--after …] [--limit …] [--json]` (without token, 18.5), `template brief` (prints the six sections of a task brief, 5.1; without token and without the service) |
| PM: work | `new "<title>" --short <中文> --brief -` (the brief in its six sections, 5.1), `set <id> field=value …`, `link <id> <kind> <id>`, `block`, `unblock <item> [--why "<text>"]`, `drop --why`, `move <task> <transition>`, `new --from #n`, `refuse #n --why`, `dispatch [--agent <id>]`, `withdraw <user>`, `resume <user> [--new]`, `cause`, `reopen`, `leave-out`, `waive`, `mark`, `first`, `joined <id> <commit>`; `submit --for <user> --task <task>` for a user whose agent ended |
| PM: team | `person add/set/retire/activate --why`, `person show`, `give #n <member>`, `run link` |
| PM: overview | `wake`, `next`, `check <delivery>`, `report [B###]`, `path`, `tree [id]`, `stats burn/flow/returns/cost [day]` |
| PM: sprint | `sprint goal/choose/remove/reached/show`; `sprint cancel --told` |
| PM: delivery, short words for an issue of this type (4.5) | `delivery open/add/remove/push/show`; to give it up: `drop B307 --why` |
| Coach | `improve "<title>"`: an issue of the type `ops` with 改进 (4.6) |
| Dispatcher and PM: machines (slice 1f) | `machine watch`, `machine problems`, `machine take <number>`, `machine hold/free/drain/undrain/tidy`, `machine propose up`; each with `--problem <number>` or `--why` |
| PM: other records | `range take/free/list`, `ask --pass #n`, `ask --withdraw`, `answer`, `answer --told`, `price`, `file move <D####> <id>` |
| Conductor (17.12) | `conductor [status\|sessions\|notes] [--all]` (read); `conductor close <n> --why "…"` (PM) |
| PM: first command of a session | `hello pm [--take-over]` |
| Operation | `template load` (roles and agent files, words, templates, workflow, epics and people of `main`, an item each; a drift of 2.7 is refused with its differences and exit 1 while the other items load, 7.10). Those which work on the database while no server does are commands of `pm-server`: `mirror`, `figures`, `export --to`, `backup`, `restore --from`; `switch-table --to`, `switch --from`, `switch-back` |

### 8.2 What each old script became

The old scripts are retired (11.6); the table says what replaced each.

| Today | Becomes |
| --- | --- |
| `gate.py submit/pass/return T#### <loop> <who> "…"` | `pm submit/pass/return`; who and which task come from the token |
| `gate.py proof` | `pm submit --try` |
| `gate.py list [batch]` | `pm next [B###]` |
| `gate.py check`, `gate.py push` | `pm check B### [--push]`, exit code as today. With `--push` it tests, **before** `git push`, everything for which `pm delivery push` can refuse afterwards: tasks, points to confirm, what was proposed and not decided; `--confirm` is given here |
| `gate.py json` | `GET /api/items` |
| `new-task.py`, `new-task.sh` | `pm new` |
| `wake.py` | `pm wake` |
| `batch-check.py` | `pm wake`, from slice 2a on |
| `review.py` | `pm pass`, `pm return`: the reviewer enters the report itself. Its lines for `cases.md` stay an edit of that file |
| `wbs.py`, `wbs.md`, `wbs-nodes.tsv`, `wbs-tasks.md` | `pm tree`, screen 9.4. The division of `wbs.md` becomes 大目标 and links |
| `score.py`, `scores.tsv` | `pm next --points`, `pm mark` |
| `batches.py`, `batches.tsv` | used once by the import; then `delivery_task` |
| `progress.py` | `pm report [B###]` |
| `burn.py`, `burn.tsv`, `burn.svg` | `pm stats burn`, screen statistics |
| `flow.py` | `pm stats flow` |
| `cost.py` | `pm stats cost [day]` |
| `network.js`, `network*` | `pm path`, screen 9.5 |
| `rebuild-board.js`, `board.md`, `board.html`, `web/` | the screens |
| `row-ids.md` | `pm range`. `rows.py` stays: it compares worktrees |
| `codes.py`, `design-snapshot.sh` | stay: they are about the code, not about issues |
| `returns.tsv` | `pm stats returns` |
| `found.md` | stays, for what was noted before; new ones by `pm propose` |
| `ec2.md`, `pool-queue.md` | `pm tests`, `pm machines` |
| `pool-watch.sh` | the reporter and the problems of 6.3, from slice 1f on. The reporter goes on writing `pool-load.tsv` |
| the file `reserved` of the pool | stays; `pm machine hold` and `drain` write it |
| `pool-run.sh`, `pool-merge.sh` | stay; report to the service; from slice 1f on `pool-run.sh` asks it which machine to take |

## 9. Screens

In Chinese; labels of states, columns, kinds and types come from `GET /api/workflow`. **The mock-up `tools/pm/mock/index.html`, which the user approved, shows how they look**; the sketches here say only what stands where. At the left the menu is grouped under four parents (9.12a): 首页 and 聊天 as top-level links above the groups (首页 first, then 聊天), 工作 (待办清单, Sprint 看板, 时间线, 工作流), 知识 (知识, 代码, 搜索), 团队 (成员) and 报表 (the twelve report links); a parent folds and unfolds its children, and the browser keeps which are closed. 首页 is a stand-alone top-level link, never under a parent and never folded away. At the top the search, which opens with `/`, light and dark, and the user. There is no entry 交付: a delivery is an issue. The whole menu also folds to icons only; a button at its head changes it, and the browser keeps that choice too (9.12).

- The filter and what is open stand in the address, so a view can be linked.
- Every change goes through the same API and the same rules as a command; a refusal shows its message where the change was tried.
- **What the user can do on the screens from the switch on** (slice B-3): the menu of the state of a task and dragging a card on the board, both with the transitions of `workflow.toml`; moving an issue into a sprint and out of it; writing comments; the goal of a sprint; 开始 and 结束 Sprint. Everything else comes with the slice named in section 13.
- **A grey button says the true reason**: in mirror mode "现在以台账文件为准，切换后可用"; one which no slice has brought yet "还没有做"; one which a rule stops the message of that rule. The head shows how old the data is (`read_at`). What does not fit is a small mark at the card with the notice (11.1).

### 9.1 Sprint board

Purpose: what stands where in the sprint which runs.

```
 Sprint 01-01   01-01 09:00 到 01-02 09:00                                    [结束 Sprint]
 目标：推送交付 308，备齐交付 309
 [所有成员 ▾] [所有大目标 ▾] [所有作业 ▾] [清除]                                    [全部折叠]
 待办 5                 进行中 4                评审中 2                完成 9
 ▾ T1268 流程图：没分析到的位置一律标明未知   AI 开发 COBOL
   ▰▰▱▱ 45%  自评 · 林舟 01-02 14:20  ▣▣▢▢ 2/4  作者 林舟
                        ┌───────────────────┐
                        │实装 流程图：没分析 │
                        │T1268-3  7h  林舟　│
                        └───────────────────┘
 ▾ T1184 IBM：READ 后保留地址里的未定义字节   其他方言与通用
   ▰▱▱▱ 10%  按步骤  ▣▢▢▢ 1/4  等 T1125
                        ┌───────────────────┐
                        │设计 IBM：READ 后…  │
                        │⚑ 受阻 等 T1125     │
                        │T1184-2  3h  ⚠ 无人 │
                        └───────────────────┘
 ▸ T1318 Java：文件名末尾的空格和空字符没去掉   Java            完成 · 未推送
   ▰▰▰▰ 95%  按步骤  ▣▣▣▣ 4/4  PM 开交付
```

- **The columns are states** (4.1), as many as `workflow.toml` has. 调查, 设计, 实装, 测试 are written on the card: they are the work.
- **One lane for each issue**, with id, title, 大目标 and under its head its progress block (9.16): the bar, the percent with its source note, one tick per step with `n/N`, and the next actor; always shown, also while the lane is folded. A lane which is 完成 is folded and says 未推送 as long as it is so. A delivery is a lane like the others, with 集成用例 to 推送 and its tasks done/total (`n/N` of the block).
- **A card**: kind of work, title of the issue, id, hours, who holds it (the name with its role badge, 9.15). Beside that only what needs attention: ⚑ 受阻 with reason and for whom, also when the flag is at the issue; "退回 3 次"; "安静 40 分钟"; "⚠ 无人" and since when.
- **Without a sprint**, or when it is empty, the board has the issues which were begun, and says so in its head with the number of the others: "没有进行中的 Sprint：只显示已经开始的事项，另有 251 个没有开始". The number leads to the backlog.
- **Dragging** a card to another column carries out the transition which leads there, with its dialog: who gets it, reason, summary. When there is none the card goes back, and the line says "工作流不允许：待办 → 完成". The same transitions stand in the menu of the state on the page of the task.
- 结束 Sprint does by hand what the clock does at 09:00 (4.4), and asks for the result of the goal.

### 9.2 Backlog

Purpose: what is to be done, in which order and in which sprint.

```
 待办清单       [过滤            ] [所有大目标 ▾]
 Sprint 01-01   01-01 09:00 到 01-02 09:00   10 个事项   38h                        [打开看板]
 ▾ T1310 MF 面向对象：方法使用 OBJECT 段里的文件时崩溃   Micro Focus  进行中  高  6h  [移动 ▾]
     ▰▰▱▱ 45%  自评 · 秦岳 01-02 14:20  ▣▣▢▢ 2/4  评审 秦岳
     T1310-1 调查   宋远　     完成
     T1310-2 设计   梁思　     评审中
     T1310-3 实装   未分配       待办
 Sprint 01-02   01-02 09:00 到 01-03 09:00    0 个事项    0h                    [开始 Sprint]
     还没有事项。把下面的拖上来，或写目标 [                                      ]
 待办  294
 ▸ T1213 …                                              Micro Focus  进行中  高  2h  [移动 ▾]
 [再显示 25 个]
```

- **The running sprint and the next one are always there, also empty**, then the planned ones, then the backlog. The goal of the next one is written at its head. **开始 Sprint** at the next one is grey while one runs ("Sprint 01-01 还在进行，先结束它"), and when it has no issue.
- A row is an issue; opened, it shows its tasks. It is moved by dragging or with "移动". Each row carries its progress block (9.16) under its title on the row's second grid line (`.row .progress-cell { grid-column: 3 / -1; grid-row: 2; min-width: 0; }`; an opened row's `.row.sub` lines are untouched): the bar, the percent with its source note, one tick per step with `n/N`, and the next actor; it is the same block as on the board lane and the issue page.
- The order in the backlog: what is begun first, then the points (6.1). Who wants another order changes a mark and gives its ground. "建议约 9 个" says how many the last three sprints finished.
- A row says what stands in the way of choosing it: larger than one sprint ("一天做不完"), waits for another, no estimate, no 大目标, the same path as another chosen one.
- Issues which are 完成 and not pushed are not in the list; "未推送 17" at its head shows them.

### 9.3 Issue and task

Purpose: everything about one issue, and about one piece of work at it. Two pages with the same form.

```
 AI 开发 COBOL › T1268
 流程图：没分析到的位置一律标明未知
 说明  …                                                        ┌ 详情 ────────────────┐
 任务                                               [新建任务]    │ 状态    进行中 由任务得出│
  ▰▰▱▱ 45%  自评 · 秦岳 01-02 14:20  ▣▣▢▢ 2/4  评审 秦岳         │                        │
   T1268-1 调查  宋远　   完成             0.4h   0.3h          │ 优先级  高 · 60 分     │
   T1268-2 设计  梁思　   完成  退回 5 次   1.2h   3.4h          │ 大目标  AI 开发 COBOL  │
   T1268-3 实装  林舟　   评审中           3.5h   2.1h          │ Sprint  01-01         │
   T1268-4 测试  未分配     待办             1h     –            │ 包含于  交付 309，未推送│
 关联   包含于 B309 · 等待 T1187 ✓ · 发现于 T1187-3               │ 估算 7h   实际 5.8h    │
 页面   研究：…                                                  │ 成本   0.72 $ · 53k    │
 动态  [评论 5] [历史]                                           │ 占用   crates/…        │
   ★ 您 · 15:02  先做 RM 的部分                 项目经理已回应     └──────────────────────┘
   [写评论，@ 提到成员                      ] [发送]
```

```
 AI 开发 COBOL › T1268 流程图：… › T1268-3
 实装：流程图：没分析到的位置一律标明未知                        [评审中 ▾]
 纳品报告   要点 …   结果 / 提交 / 测试 / 影响 / 没做            ┌ 详情 ────────────────┐
 文件   precheck.log 日志 1.7 KB 最新 · 交付时采用               │ 作业   实装           │
 评审   第 2 轮 退回 · 白桦 · 22:53 …                    │ 成员   林舟  │
 动态  [评论] [历史]                                             │ 评审人 白桦    │
                                                                │ 退回   1 次           │
                                                                │ 工时和成本 …          │
                                                                └──────────────────────┘
```

- **The state of an issue is worked out** and says so; it has no menu. The menu of a task has the transitions which are possible now, from `transitions` (7.6), and "查看工作流".
- **The 任务 section** of the issue page has its progress block (9.16) above the table: the bar, the percent with its source note, one tick per step with `n/N` (for a delivery its tasks done/total), and the next actor; the heading carries no `完成 n / N` any more.
- **A delivery is the page of an issue**: under 任务 its five tasks, under 关联 → **包含** the issues it carries, each with state, 大目标 and its newest report with 要点, those taken out with their red. The button of the task 推送 is grey as long as something is open, and says what.
- **关联** shows the links of both directions by kind (3.3): 包含, 包含于, 等待, 被等待, 发现于, 出自.
- **评论 and 历史** are two lists: talk, and each change with who, when, before and after. The log of an author and the reports of the hook stand among the comments, in small, and can be left out. A comment of the user is marked and counts as his word (4.7); one which asks has its options as buttons.
- **评审**: each round with its verdict, the points whole, and the files which counted.
- **纳品报告**: 要点 first (4.10), then the parts of the report; the whole one click below.
- **公共面公告** (18.5): on the task page below 纳品报告; on the issue page after 页面 and before 动态 (the issue page has no 纳品报告). It lists the notices of the page's task(s) from `surface_notices`: one line each, `#3 已公告 · ir.reports · 运行、Java · MF、IBM · 1a2b3c4d5e · 张衡 · 01-02 04:40`, with state 待评审 (pending), 已公告 (accepted) or 已取代 (superseded); opened, a second line: `文件 … · 代码 … · 消费者 …` and the block line as written. Front labels: `run` 运行, `compiled` 编译, `java` Java, `check` 检查, `lint` 静态检查, `graph` 图分析, `format` 格式化; dialects as stored, `all` as 全部, an empty list as 无. On the issue page, **相关公告** below it lists the issue's `relevant_notices` (accepted notices of other issues, same lines, with the task id). On the task page, **相关公告** lists `surface::relevant(task)` built from the same answer (the accepted notices of `surface_notices` of the other tasks of the issue plus `relevant_notices`, newest by number, at most 20). Both blocks are hidden when empty; nothing is editable here.
- **文件**: kind, name, size, who, when, "最新" at the newest of its kind, "交付时采用" at those which counted. A report opens as Markdown without raw HTML, links as text and no picture from elsewhere; a log and a patch as plain text, first and last 2,000 lines, the rest on demand; a picture. From the text the page fetched, never in a frame. "下载" saves it.
- **工时和成本**: working time against the estimate, tokens, machine hours and USD, for the issue and each task; "未记录" where nothing is known.

### 9.4 Epics and the tree of work

Purpose: how the work is divided. The backlog by 大目标: each with its number of issues, hours, and share done; below it the issues, below these their tasks, and the issues cut from a task. Rows are opened one by one. An issue with scope left and no open part is marked, which replaces the list of gaps in `wbs.md`.

### 9.5 Timeline

Purpose: what happened, what runs, what comes, and what decides the end. The same tree as 9.4 at the left; the rows can also be grouped by user, to see how each is occupied.

```
                          12-30                12-31        现在│ 01-01
▾ 01-01                                        ▐████████████████▌╌╌╌╌╌╌┐
   ▾ T1213                ▐██████▌    ▐███████████████▓▓▓▓▓▓▓▓▌╌╌╌┐    │
       1 调查              ▐█▓▌                                    │    │
       2 设计                 ▐██▓▓↩█▓▌                            │    │
       3 实装                        ▐██▓▓↩███▓▓▓│                 │    │
   ▸ T1268                                   ▐█▓▓↩ ╌╌╌╌╌╌╌┐       │    │
 ▾ 待办（预测）                                              └▸ T1122 ╌╌╌╌╌╌  关键路径
 █ 编写  ▓ 审查  ↩ 退回  ╌ 预测
```

- Past and present come from the history, the future from the forecast, in a lighter colour. Bars are not dragged: a date follows from order, estimate and dependencies.
- The critical path is red. It is the same data as `pm path`.

### 9.6 Workflow

Purpose: which states there are and who may move what. At the left `workflow.toml` as it is in force, at the right the picture of the workflow of a kind of work: states with their column, transitions with who and what they need. Only for reading: the file is changed in git and holds when `main` has it. A newer file with a fault stands above it with its faults and lines (4.1).

### 9.7 Reviews

Not a screen of its own: 首页 has "正在评审" with who waits for whom and how long, and the board has the column. Submitted without a reviewer is marked there and stands in `pm wake`.

### 9.8 Members and load

Purpose: who is there, who does what now, who is free, and where work piles up. In the menu: 成员.

```
 成员 35    工作中 11 · 等审查 4 · 空闲 20                         [添加成员] [已离开 0]
 瓶颈（24 小时）：测试机 31 h  ▸ 审查 12 h ▸ PM 派工 6 h ▸ 推送 4 h
 Java 工程师     待写 2 (9 h)
   ● 叶青   T1207-3 实装   2h10   已结束，未交付 ⚠ [恢复]           [改] [离开]
   ○ 苏澄   空闲 2h50      可接 T1123
 运行时工程师     待写 5 (31 h)   ⚠ 没有人空闲，2 个任务在等
   ◔ 周牧   T1213-3 实装   等审查 9 分钟        擅长 Micro Focus
   ◌ 陈砺   T1146-3 实装   在等测试机，约 15:31
 测试机操作员     还没有成员 [添加]
```

- **Every role shows its agent type** (2.7): the role label, the agent type, the counts 空闲, 工作中 and 等评审 of its active members, the first line of the description when there is one, and 看角色. 工具 and 模型 stand on the role page, not in this list. A role without a member shows its agent type and the first line of its description too, with 还没有成员 [添加]. A built-in says `（内置）`. A click on the role label or 看角色 opens the role page `/role/<role>`.
- **Role page `/role/<role>`**: the role, its counts, the agent metadata read-only, and its members, the free ones first:

```
 成员 / 运行时工程师
 运行时工程师  runtime-engineer                                   [添加成员]
 6 人 · 空闲 2 · 工作中 4 · 等评审 0 · 已离开 0
 ┌ .claude/agents/runtime-engineer.md  [查看文件]  ┐
 │ 说明  Implements execution in Cobaltite: …    │
 │ 工具  Read · Grep · Glob · Edit · Write · …    │
 │ 模型  默认（文件没有写 model）                 │
 │ 技能  pm-service · task-work · ec2              │
 │ 以 main 为准，只读；要改请提交这个文件或 roles.toml │
 └────────────────────────────────────────────────┘
 空闲（可以派工） 2
   ○ 周牧    空闲 2h50    [改] [离开]
   ○ 陈砺    空闲 1h10    [改] [离开]
 其他成员 4
   ◔ 林舟   T1213-3 实装   等评审 9 分钟
```

- The role page edits nothing of the role or the agent: description, tools, model, skills and the link to the file view (`/file?path=.claude/agents/<type>.md`, `main`) are read-only, with the path of `roles.toml`. The only act is 添加成员 with this role chosen, the same form and permission as on 成员. A built-in (`helper`) shows `内置 general-purpose，没有 agent 文件` and no file link; its tools and model are those of Claude Code, not of a file here.
- **In mirror mode** (`head.mode` `mirror`) no active member has a `state` (`GET /api/people` and `GET /api/roles/<role>` give `state: null`, `since: null`, 7.10): the role page shows the agent box as always, the line `N 人` without 空闲/工作中/等评审, the same sentence as 成员 (`台账里只有角色，没有成员的名字。谁在做什么，切换后按成员显示。`), and its members one by one under 其他成员 with name and 擅长 only, no state mark and no age; the free group has no heading; 添加成员 is grey with `现在以台账文件为准，切换后可用`. Members with `state: "retired"` keep 已离开.
- **A member page** links its 角色 to the role page and has a row `Agent 类型`: the type, the model (`默认` or the word), link to the role page. In the form of 添加 and 改 the role list shows `label · type` and marks a built-in.
- **添加, 改, 离开, 回来** open a small form: name, id (proposed from the name, fixed once it is stored), role, 擅长, and the reason, which is asked for. 离开 is grey while the member has a task, and says which.
- **Every member name on these screens carries its role badge**, and the legend of roles stands under the summary line (9.15).
- A click on a member opens its page: issue now, all issues and reviews, its own record, changes of the entry with their reasons, and its attendances (runs) with tokens under 历史. One who left has the same page.
- Members are listed by role and name; there is no order by results. "Filter by member", there and on the other screens, leads to board, timeline and backlog with only its tasks.
- Before the switch the page has the list, and who is at work is shown by role only ("运行时工程师 · 4 个在工作"), since the files name no member.

### 9.9 Test machines

Purpose: is the work spread well, who waits and why, and did it get better.

```
 今天 11.2 / 45 美元 · 现有机器用到到期约 17.6            上报 20 秒前
 ⚠ 41 调度员  B307 没有专用机器：保留 i-0642…            19:06 已处理
 ⚠ 42 PM      i-07c2… 3 分钟没有回应，也连不上：停止分配，请查看
                      15:00        15:30        16:00        16:30        17:00
 i-066288… 32核 到 18:03   满 23%   盘 56%  空闲内存 20G   为 B307 保留
   负载  ▂▃▅▇▇▇▅▃▂▂▃▅▆▆▅                                        ── 96 = 满
   █ T1213 cargo test ▌  █ T1146 ▌
   ██████████ T1287 precheck ██████▌
 i-0490dd… 32核 到 17:20   满 100%  负载 126：不再分配
 i-02c7ab… 32核 启动中
 排队 2
  1  B307   precheck.sh        15:12 起，等了 3 分    4 台都满
  2  T1146  COBALTITE_CASES    15:11 起，等了 4 分    4 台都满；前面是 B307
 最近一小时的分配
 15:22  T1221  → i-0662…  4 台中最空：负载 5 / 96          服务
 15:20  T1289  → i-0490…  服务不知道负载（上报已 4 分钟）   脚本自己选
 一周：等待 / 拖长 / 不均   ▁▂▇▇▃▂▁                       开始使用 01-02 ┊
```

- Each machine shows its load over the time, with 3 × cores as a line; below it its runs, a full test as such.
- A waiting request says why it waits, in the words of the answer it got.
- The last hour: which run got which machine, by whom, and why; what was held, drained and proposed, and for which problem.
- **Before and after**: for each day the waiting time, how much runs were drawn out against the same command on a machine below half, and the unevenness (the difference between the fullest and the emptiest machine, middle over the day). These are also the figures by which the later parts of 6.3 are decided. A mark stands on the day a rule was changed.

A run opens with its command, commit, duration, exit code and cost. The PM holds or drains a machine here; for starting and ending one the screen shows the `pool.sh` command.

### 9.10 Cost

Purpose: what the work costs and where it goes.

```
 [今天] [Sprint] [事项] [大目标] [角色]                      Sprint 01-01
 测试机  9.4 美元 = 事项 5.1 + 整批测试 2.6 + 空闲和准备 1.7
 AI      输入 3.1M · 输出 1.9M · 缓存读 412M · 缓存写 9.8M      没有填单价，不换算金额
 事项              测试机    运行   AI 输出   工具调用   调查 / 设计 / 实装 / 测试
 T1213 调试行      1.40 $     11     412k      1,204    ▁▅█▂
 T1287 …           0.62 $      4     151k        878    ▁▂▅▁
 PM                –           –     260k        640
 未知              0.10 $      1     –           –      工作树没有对应的事项
```

### 9.11 Productivity

Purpose: does the work converge, and what in the process should change. The coach reads the same figures.

```
 [燃尽] [周期与等待] [退回] [估算] [Sprint] [改进建议]
 总数 1267 ─────────────────╮     24 h：新增 12 · 完成 9  ⚠ 新增多于完成
 完成 1028 ───────────╮     │     周期 中位 9 h · 85% 31 h
                      └ 239 ┘     首审通过 设计 38% · 实装 52%
 一个事项的时间：工作 31% ▏等测试机 27% ▏等审查 18% ▏等派工 14% ▏等推送 10%
```

| Tab | Content |
| --- | --- |
| Burn | All and closed tasks over time |
| Time and waiting | Time from start to end, its parts, age of what is in work |
| Returns | By kind of work, cause, sprint, template and role |
| Estimates | Factor for each kind; actual against estimate, one point for each task |
| Sprints | Goal reached or not, chosen, done, back, deliveries, hours, cost |
| Improvements | Each with its state, the reason of a refusal, and its figure before and after |

### 9.12 The menu folds

Purpose: give the width to the work while every view stays at hand. The menu keeps its icons and drops the labels; the browser remembers the choice for every view.

- **State and storage**: `folded` is a boolean of `Frame` (`tools/pm/web/src/frame.tsx`). The `localStorage` key `pm.menu` holds `"folded"` or `"open"`. Absent, another value, or storage which throws (blocked, private window) means open; a failed write is ignored. A click flips the state and writes at once. Nothing goes to the server: no endpoint, no type of the API. `localStorage` belongs to the origin, so the choice holds across all PM views, a reload and a new tab. A tab that was open before a change does not hear it (no `storage` event listener): it keeps the state it has and reads the stored value when it loads again.
- **Control**: a `<button type="button" className="menu-toggle">` in the header row `.side-head` at the head of `<aside>`, with a chevron icon (`<Icon d={folded ? "M9 6l6 6-6 6" : "M15 6l-6 6 6 6"} />`: the existing local `Icon`, an `<svg className="icon" viewBox="0 0 24 24" aria-hidden="true">`, pointing left open and right folded). Its accessible name comes from `aria-label`: 折叠侧边栏 open or 展开侧边栏 folded; the same text is its `title`. It has `aria-controls="main-menu"` and `aria-expanded` true open and false folded. `<nav id="main-menu" aria-label="主菜单">` keeps its role and name. The native button is reached with Tab, flipped with Enter and Space, and keeps the focus after a click because the same element stays. The class is `.menu-toggle`, not the existing `.fold` (`styles.css:47-49`): `.fold::before` draws a triangle from a pseudo-element and rotates it on `aria-expanded="true"` (the board, backlog, file, time and wbs buttons), which would put a second marker beside the chevron. `.menu-toggle { display: inline-flex; align-items: center; justify-content: center; flex: none; border: 0; background: none; color: var(--mute); padding: 4px; border-radius: 4px; cursor: pointer; }`, hover `background: var(--hover)`, and `:focus-visible { outline: 2px solid var(--acc); outline-offset: 1px; }`. The toggle is shown open and folded, at every width; open it stands at the right of the header row, folded below the mark centred (Brand and header).
- **Brand and header**: the header row is `<div className="side-head">` at the head of `<aside>`, holding the brand link and the toggle. The brand is a link to `/home` as in the mock (`mock/index.html:16,310`): `<Link to="/home" className="brand" title={folded ? "Cobaltite" : undefined}><i aria-hidden="true">Co</i><span className="label">Cobaltite</span></Link>`. The mark's "Co" is `aria-hidden="true"`, so the link's accessible name is Cobaltite open and folded; without it the name would be "CoCobaltite". The word Cobaltite is a `.label` span like an entry label: visible open, clipped folded (the `.frame.folded > aside .label` rule of Entries and icons, never `display: none`), so the accessible name holds in both states. Folded the brand link has `title="Cobaltite"`; open no `title`. CSS: `.frame > aside .side-head { display: flex; align-items: center; justify-content: space-between; gap: 9px; padding: 2px 8px 14px; }`, `.frame > aside .brand { display: flex; align-items: center; gap: 9px; font-weight: 600; font-size: 15px; color: inherit; }`, `.frame > aside .brand i { width: 26px; height: 26px; flex: none; border-radius: 5px; background: var(--acc); color: var(--bg); display: grid; place-items: center; font-style: normal; font-size: 13px; }`. The mark is the mock's 26×26 px, radius 5 px, `--acc` on `--bg`, 13 px with weight 600 from `.brand`, and `font-style: normal` because `<i>` is italic; the flex, 9 px gap, `padding: 2px 8px 14px` and weight 600 are the mock's (`mock/index.html:16`); the word keeps today's 15 px (`styles.css:19`), whose old `.brand` rule is replaced. Open the header is one row: the brand at the left (mark and word) and the toggle at the right. Folded `.frame.folded > aside .side-head { flex-direction: column; align-items: center; gap: 9px; padding: 2px 0 14px; }`: the brand shows the 26×26 px mark only, its word in the clipped `.label` span, and the toggle stands below it, centred. The mock has no toggle and no folded column, so those two are ours.
- **Entries and icons**: the menu model, its groups and their fold state are 9.12a. Every entry still carries an icon, drawn by the existing local `Icon` component (`frame.tsx:31-35`, `<svg className="icon" viewBox="0 0 24 24" aria-hidden="true">`) from its `d`, which is 17×17 px in `styles.css:12` (stroke currentColor, width 1.6, round caps and joins). The grouped menu of 9.12a has 22 links and 4 parents: 首页 and 聊天 are the two top-level links above the groups (首页 first, `M3 11l9-8 9 8v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z`; 聊天 second, `M4 4h16v12H8l-4 4z`; neither `under`); every child link carries an icon and class `under`; 待办清单, Sprint 看板, 时间线, 工作流, 成员, 知识, 代码 (`M8 6l-5 6 5 6M16 6l5 6-5 6M14 4l-4 16`), 搜索 and the 4 parent buttons (工作, 知识, 团队, 报表) carry the icons given in 9.12a; the 报表 parent keeps its own (`M4 20V10M10 20V4M16 20v-7M21 20H3`). The twelve report links get these `d` strings:
  - 燃尽图 `/burn` — `M4 4v16h16M7 7l4 4 3-2 4 6`
  - 燃起图 `/burnup` — `M4 4v16h16M7 15l4-4 3 2 4-6`
  - 新增与完成 `/daily` — `M4 20v-6M9 20V9M14 20v-4M19 20V6M3 20h18`
  - 累积流量图 `/flow` — `M4 4v16h16M7 18c3-1 5-4 10-5M7 14c3-1 5-3 10-4M7 10c3-1 5-2 10-3`
  - 退回分析 `/returns` — `M9 6L5 10l4 4M5 10h9a4 4 0 0 1 4 4v3`
  - 停留过久 `/ages` — `M6 3h12M6 21h12M7 3c0 5 4 5 5 9M17 3c0 5-4 5-5 9M7 21c0-5 4-5 5-9M17 21c0-5-4-5-5-9`
  - 估算准不准 `/estimates` — `M12 4v16M8 20h8M5 8h14M5 8l-3 6h6zM19 8l3 6h-6z`
  - 负荷与瓶颈 `/load` — `M3 5h18l-7 8v6l-4 2v-8z`
  - 关键路径 `/path` — `M6 15a3 3 0 1 0 0 6 3 3 0 0 0 0-6M18 3a3 3 0 1 0 0 6 3 3 0 0 0 0-6M9 18h3a4 4 0 0 0 4-4V9M14 11l2-2 2 2`
  - 工作分解 `/wbs` — `M3 5h6v4H3zM12 3h6v4h-6zM12 15h6v4h-6zM9 7h3M12 5v12`
  - 成本 `/cost` — `M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M12 6v12M14.5 9.5c0-1-1-1.5-2.5-1.5c-1.5 0-2.5 1-2.5 2.5c0 1.5 1 1.8 2.5 2.2c1.5.4 2.5 1 2.5 2.3c0 1.5-1 2.2-2.5 2.2c-1.5 0-2.5-.7-2.5-1.7`
  - 测试机 `/pool` — `M3 4h18v12H3zM8 20h8M12 16v4`

  Each child link renders inside its parent's `.menu-children` container (9.12a) as `<Link key={child.to} to={child.to} className="under" activeProps={{ className: "on", "aria-current": "page" }}><Icon d={child.icon} /><span className="label">{child.label}</span></Link>`; a parent renders the button of 9.12a with `<Icon d={m.icon} />`, `<span className="label">{m.label}</span>` and `<svg className="caret" viewBox="0 0 24 24" aria-hidden="true">`. Open, a parent shows its icon, label and caret, and its child links show the label only, their icon hidden by CSS `.frame:not(.folded) #main-menu a.under .icon { display: none; }` (scoped to `#main-menu`). Folded, every link shows its icon and every parent shows its icon and a 9 px caret; the label stays in the DOM in `.label`, clipped visually, not `display: none` (`.frame.folded > aside .label { position: absolute; width: 1px; height: 1px; padding: 0; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }`, scoped to the frame's own aside, where the brand word and all entry labels are; `.label` is a new class, used nowhere else in `tools/pm/web`). So each link and each parent in `<nav id="main-menu">` keeps its label as accessible name folded; Playwright pins that in the browser (rows 1, 6 and 9.12a row 10): the `.label` box is non-null and 1×1 px, and `getByRole("link", { name: label, exact: true })` or `getByRole("button", { name: label, exact: true })` finds the link or the parent; Vitest sees only the DOM text, which a `display: none` rule would leave in place. When folded every link and every parent has `title` equal to its label (hover tooltip); when open none has a `title`. The active link keeps `.on` and carries `aria-current="page"`; the parent of an active child is marked `on` (9.12a).
- **The 报表 group**: 报表 is a parent button like the other three (9.12a row 12): an icon, its label and a caret, foldable, with `aria-expanded` and `aria-controls="menu-group-reports"`. Open it shows its icon, the label 报表 and the caret, with no `title`. Folded it takes the same rule as the links (`.frame.folded #main-menu a, .frame.folded #main-menu a.under, .frame.folded #main-menu .menu-parent { justify-content: center; gap: 0; padding: 7px 0; }`), with a 9 px caret beside its icon, its label in the clipped span and `title="报表"`. At small width folded it stands in the icon line among the links with its caret, with the same clipped label and `title`; its children are links.
- **Layout**: `.frame` gets the class `folded`; `.frame.folded { grid-template-columns: 56px minmax(0, 1fr); }` (open 190 px as in `styles.css:16`). `.frame.folded > aside { padding: 13px 6px; overflow-y: auto; }` (child combinator, scoped to the frame's own aside at `frame.tsx:64`). `.frame.folded #main-menu a, .frame.folded #main-menu a.under, .frame.folded #main-menu .menu-parent { justify-content: center; gap: 0; padding: 7px 0; }` (no left indent on `a.under`; the parent button keeps a 9 px caret beside its icon and `#main-menu .menu-children[hidden]` is `display: none`, 9.12a). `#main-menu` scopes the folded rules to the frame's nav; the shared rules `nav a, nav .group` and `nav a.under` (`styles.css:30-33`) stay as they are and still match the knowledge tree nav (`knowledge.tsx:245`) and the 目录 nav (`knowledge.tsx:105`) unchanged. Other asides inside `.frame` (`knowledge.tsx:103`, `issue.tsx:168,248`, `people.tsx:322`) sit inside `.right`, not `.frame > aside`, so neither folded aside rule touches them. The folded header rule is `.frame.folded > aside .side-head` (Brand and header) and the clipped labels use `.frame.folded > aside .label` (Entries and icons). No animation. Only the existing colour variables (`--bg`, `--side`, `--hover`, `--acc`, `--accbg`, `--line`, `--mute`), so light and dark need nothing new.
- **Small width**: at 1000 px or less the sidebar stands above the page in one column, as now; the media rule names `.frame.folded` too, since `.frame.folded` would otherwise beat `.frame` there: `@media (max-width: 1000px) { .frame, .frame.folded, .two { grid-template-columns: minmax(0, 1fr); } ... }` (`styles.css:131-132`; `.frame > aside` becomes `position: static; height: auto` at `styles.css:132`). Open it is unchanged apart from the header (the 26 px "Co" mark and the brand link Cobaltite) and the toggle: the header row `.side-head` (brand at the left, toggle at the right) above the vertical list of labels as today. Folded there it is a compact bar: inside the same media query `.frame.folded > aside .side-head { flex-direction: row; padding: 2px 8px 14px; }` puts the mark at the left and the toggle at the right on one row (the word stays in the clipped span), then `.frame.folded #main-menu { display: flex; flex-wrap: wrap; align-items: center; gap: 0; }` and `.frame.folded #main-menu a, .frame.folded #main-menu a.under, .frame.folded #main-menu .menu-parent { padding: 7px; }` and `.frame.folded #main-menu .menu-children:not([hidden]) { display: contents; }` make `<nav id="main-menu">` a wrapping horizontal line of the parent buttons and the child icons of open groups, labels clipped, no indents; a closed group's children are hidden and leave the line (9.12a). The same `#main-menu` and `> aside` scoping holds at this width. No horizontal overflow. Tooltips, selection and the toggle behave as at full width.
- **Tests**: Vitest (`tools/pm/web/src/test/screens.test.tsx`, jsdom; `localStorage.clear()` before each case; `styles.css` is imported only in `src/main.tsx`, not in the tests, and jsdom computes no CSS and has no layout) checks DOM, state, attributes, storage and the fetch spy `asked` only: rows 1, 2 (state, stored value, aria, title, no fetch; Playwright covers the layout), 3, 4 (a fresh mount reads storage), 5, 6 (roles, names from DOM text, attributes), 7, 9, 11 and 12 (DOM). A `display: none` label would leave the label text in the DOM, so jsdom cannot tell clipping from hiding; row 6's Vitest name check says only that the text stays in its span. Playwright (`tools/pm/web/e2e/sidebar.spec.ts`, real browser with CSS and layout; each test gets a fresh context, so `pm.menu` starts absent; viewport 1440×1000, 900×800 in row 8) covers column widths 190 and 56 px; icons shown or hidden; labels clipped or visible — folded every `.label` has a non-null bounding box 1 px wide and 1 px high (a `display: none` label has none) and each link in `<nav id="main-menu">` is found by `getByRole("link", { name: label, exact: true })` (a `display: none` label leaves the link without that name in the browser); open the label box is wider than 1 px and the text is visible; focus staying on the toggle after a click; the keys (Tab, Enter, Space); the focused toggle's computed focus style (`outline-style: solid`, `outline-width: 2px`, `outline-offset: 1px`, `outline-color` equal to the resolved `--acc` from a probe element) and its chevron `d` (`M15 6l-6 6 6 6` open, `M9 6l6 6-6 6` folded), open and folded (row 6); reload, a second tab, an already-open tab (row 10); the small-width layout and the brand there (row 8); visibility in row 11; the brand link, its mark and the header row (row 12); other views unchanged (row 13). Tooltips are checked as the `title` attribute in Vitest (rows 1, 2, 7, 11, 12); a browser-drawn tooltip is not asserted. Existing places that stay: `src/test/more.test.tsx:33` "the menu has every page" reads every link's `textContent` inside `<nav aria-label="主菜单">` as the 22 labels in the grouped DOM order of 9.12a row 1 — a parent is a button, not a link, the icons and carets are text-less `<svg>`, each label is one `<span>`, so no text may be added inside a link, and the brand link stands outside `<nav>`; `src/test/screens.test.tsx:14-24` is the `asked` fetch spy, which records only the method (`asked(init?.method ?? "GET")`) and is counted in row 9 and 9.12a row 13; 9.12a's own Vitest cases are in `src/test/menu.test.tsx`, and the T1416 tests of `screens.test.tsx` update their lists and the 报表 button as 9.12a row 15 says; `styles.css:47-49` is `.fold`, used by the other views and left as it is; `styles.css:17,30-33` and the other navs and asides inside `.frame` (`knowledge.tsx:103,105,245`, `issue.tsx:168,248`, `people.tsx:322`) are left as they are, the new rules scoped to `.frame.folded > aside` and `#main-menu` (row 13). Scope: only `tools/pm/web` changes (`src/frame.tsx`, `src/styles.css`, `src/test/menu.test.tsx` new, `src/test/more.test.tsx`, `src/test/screens.test.tsx`, `e2e/sidebar.spec.ts`); no endpoint and no Rust type of the API changes, checked by the diff. The screens are Chinese, so no doc under `docs/` and no zh or ja text changes.

| # | Case | What is done | Expected | Test |
| --- | --- | --- | --- | --- |
| 1 | Fold | no stored value, menu open; click the toggle | Vitest: `.frame` has `folded`; `pm.menu` is `"folded"`; the `.label` spans stay in the DOM with their text; toggle `aria-label` and `title` 展开侧边栏, `aria-expanded="false"`; no fetch. Playwright: `<aside>` 56 px wide; all 26 `svg.icon` in `<nav id="main-menu">` (the aside has 27 with the toggle's chevron) and 4 `svg.caret` visible; all 27 `.label` spans in the aside have a bounding box non-null, 1 px wide and 1 px high (clipped, not `display: none`); each of the 22 links in `<nav>` found by `getByRole("link", { name: label, exact: true })` and each of the 4 parents by `getByRole("button", { name: label, exact: true })`; focus stays on the toggle | Vitest; Playwright |
| 2 | Unfold | folded; click the toggle | Vitest: `folded` gone; `pm.menu` is `"open"`; toggle `aria-label` and `title` 折叠侧边栏, `aria-expanded="true"`; no `title` on the links, the brand link or the 4 parent buttons; no fetch. Playwright: `<aside>` 190 px wide; each `.label` box wider than 1 px and its text visible; icons of the 20 child links hidden (`display: none`, all are `a.under`; 首页 and 聊天 are not `a.under` and keep their icons); focus stays on the toggle | Vitest; Playwright |
| 3 | Remembered across views | fold; follow 待办清单 and back to Sprint 看板 | `.frame` has `folded` on each view; the link of the view has `.on`; `pm.menu` is still `"folded"` | Vitest |
| 4 | Kept after reload and in a new tab | fold; reload; open a second page; unfold; reload | Vitest: a fresh mount with `pm.menu` `"folded"` starts folded and with `"open"` starts open. Playwright: folded after the reload and in the second tab; unfold writes `"open"` and a reload stays open | Vitest; Playwright |
| 5 | Default and unavailable storage | no key; key `"x"`; `getItem` throws; `setItem` throws | starts open; the toggle still flips the state and the class; no uncaught error; when `setItem` throws the state still changes for the tab | Vitest |
| 6 | Keyboard and aria | Tab to the toggle; press Enter; press Space; read the roles, names, chevron `d` and focus style | Playwright: Tab reaches a button named 折叠侧边栏; the focused toggle has computed `outline-style: solid`, `outline-width: 2px`, `outline-offset: 1px` and `outline-color` equal to the resolved `--acc` (read from a probe element, not a literal), open and folded; its chevron path `d` is `M15 6l-6 6 6 6` open and `M9 6l6 6-6 6` folded; Enter flips it to 展开侧边栏; Space flips it back; the focus stays on it; folded, each of the 22 links in `<nav id="main-menu">` is found by its label as accessible name (`getByRole("link", { name: label, exact: true })`) and each of the 4 parents by `getByRole("button", { name: label, exact: true })` with its `.label` box non-null 1×1 px. Vitest: `aria-expanded` flips each time; `aria-controls="main-menu"` leads to `<nav id="main-menu" aria-label="主菜单">`; folded, each of the 22 links and 4 parents in `<nav>` still holds its label text in the `.label` span (jsdom has no CSS, so this says DOM only); the 报表 heading is a button, not a link; every icon has `aria-hidden="true"` | Playwright (keys, names, clipping, focus style, chevron); Vitest (roles, DOM names, attributes) |
| 7 | Tooltip title when folded | fold; read the `title` of a link with an icon, a report link and the group; unfold and read again | folded, each of the 22 links and each of the 4 parent buttons (报表 included) has `title` equal to its label; open, none has a `title` (the brand link is row 12) | Vitest |
| 8 | Small width | viewport 900×800: open — check the header, brand and labels; click the toggle; reload | Playwright: one column, the sidebar above the page; open shows the header row with the 26 px "Co" mark (`i` box 26×26 px, `font-style: normal`), the brand link named Cobaltite with `href="/home"`, a toggle named 折叠侧边栏 at the right of that row, and the labels visible; after the click the folded header row shows the mark (26×26 px), the brand link still named Cobaltite with its word clipped (`.label` box non-null 1×1 px) and the toggle named 展开侧边栏 at the right of that row, then a wrapping horizontal line of icons only (labels clipped; the 4 parent buttons with their carets among them, the 4 sharing one line with the same bounding-box `top`), no horizontal overflow; folded after the reload | Playwright |
| 9 | No request on fold | fold and unfold on 看板 | Vitest: on `/board`, wait until the board region has rendered and its GETs have settled; `const n = asked.mock.calls.length`; click `.menu-toggle` (fold) and again (unfold); `asked.mock.calls.length` is still `n` (the spy counts calls; it records only the method) | Vitest |
| 10 | Already-open tab | two pages on /board opened before any fold; fold in the first; read the second; reload the second | the second page stays open (no `storage` event), the first is folded; after the reload the second is folded too | Playwright |
| 11 | The 报表 parent | read the 报表 parent open, click it, read again, fold the sidebar | Vitest: it is a `<button type="button" class="menu-parent">` with `aria-expanded`, `aria-controls="menu-group-reports"`, its label 报表 in a `.label` span, a caret `.caret` with `aria-hidden="true"`, no `title` open, `title="报表"` folded; a click folds its 12 children (`hidden` on the container; no report link found by role) and unfolds them. Playwright: open its icon, label and caret are visible (label box wider than 1 px); folded only its icon and 9 px caret are visible and the `.label` box is non-null, 1 px wide and 1 px high (clipped, not `display: none`); a click hides the 12 children | Vitest; Playwright (9.12a row 12) |
| 12 | Brand link and header row | `/board` at 1440×1000: open, folded, open again (and one click on the brand in each state) | Vitest: the brand is a link with `href="/home"` and accessible name Cobaltite (`<i aria-hidden="true">` leaves only the word in the name); the word is a `.label` span; open no `title`, folded `title="Cobaltite"` with the label span still in the DOM; a click moves the router to `/home` (the 首页 view); the toggle is inside `.frame > aside .side-head` with the brand link. Playwright: open the header row is one line — the mark's box is 26×26 px with `font-style: normal`, the word's box is wider than 1 px and visible, the brand link is left of the toggle and their vertical centres are within 2 px; `getByRole("link", { name: "Cobaltite", exact: true })` finds the brand; folded the mark is still 26×26 px and visible, the word's `.label` box is non-null 1×1 px, the link is still named Cobaltite, and the toggle is below the mark (its top at or below the mark's bottom, its horizontal centre within 2 px of the mark's); a click on the brand goes to `/home` open and folded | Vitest; Playwright |
| 13 | Other views stay unchanged | fold on 看板, then look at the page's own `aside` on 事项 T0001 and the tree `nav` on 知识 (a stubbed `/api/spaces` with one link) | Playwright: on `/issue/T0001` the `aside` inside `main` keeps its computed `padding-left` (0 px), `padding-right` (0 px) and `overflow-y` (visible) before and after folding; on `/pages` the `nav.tree` link keeps computed `padding-left` (7 px) and `display: block` before and after folding | Playwright |

### 9.12a The menu groups fold

Purpose: the sidebar menu groups its pages under parents, and a parent folds and unfolds its children (user 2027-01-02: 父菜单，子菜单，父可以折起来). The whole-sidebar fold of 9.12 stays separate and compatible: `pm.menu` and `.frame.folded` change the menu's width and drop the labels; the group folds here change only which children of a parent are shown, and either fold works while the other is set.

- **Groups**: `MENU` (`tools/pm/web/src/frame.tsx`) is an array of top-level entries, each a link (with `to`) or a parent (with `id`, `label`, `icon`, `children` and optional `also`). 首页 `{ to: "/home", label: "首页", icon: "M3 11l9-8 9 8v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z" }` is the first entry and 聊天 `{ to: "/chat", label: "聊天", icon: "M4 4h16v12H8l-4 4z" }` the second; both are top-level links without `children`, standing above the groups (user 2027-01-02: 首页 must not sit under 知识; it is the landing page, a stand-alone top-level link never under a parent and never folded away). 聊天 has its unread mark as a sibling (16.12). The parents in top-level order are 工作, 知识, 团队, 报表. Their memberships were re-checked when 首页 moved out: 工作 keeps 待办清单, Sprint 看板, 时间线, 工作流 and `also` `/issue`, `/task` (事项 and 交付 are not menu entries; a delivery is an issue); 知识 keeps 知识, 代码 and 搜索 (代码 opens the read-only code screen, 搜索 the search, both reading the knowledge); 团队 keeps 成员 and `also` `/role` (a role page belongs to the team; 团队组成 `/team` joins as a child after 成员 when T1422-2 lands, 9.8b); 报表 keeps its twelve report links; 聊天 stays a top-level link. Their children, in DOM order:
  - 工作 (`work`, icon `M3 7h18v13H3zM8 7V4h8v3M3 12h18`, `also: ["/issue", "/task"]`): 待办清单 `/backlog` (icon `M4 6h16M4 12h16M4 18h10`), Sprint 看板 `/board` (`M4 4h4v16H4zM10 4h4v11h-4zM16 4h4v7h-4z`), 时间线 `/time` (`M3 6h9M8 12h9M13 18h8`), 工作流 `/workflow` (`M4 4h7v5H4zM13 15h7v5h-7zM7.5 9v8.5H13`). The order is the menu's order of today (待办清单 before Sprint 看板); 工作流, the screen of the work states (9.6), joins them.
  - 知识 (`knowledge`, icon `M3 6h7l2 2h9v11H3z`): 知识 `/pages` (`M5 3h10l4 4v14H5zM14 3v5h5M8 13h8M8 17h6`), 代码 `/code` (`M8 6l-5 6 5 6M16 6l5 6-5 6M14 4l-4 16`), 搜索 `/search` (`M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14M16 16l5 5`). 首页 is not here: it stands above the groups as the first top-level link; 代码 and 搜索 stay under 知识; 搜索 is a menu entry for the existing route `/search`, which the header field keeps opening with `/`.
  - 团队 (`team`, icon `M8 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6M2 20v-1a5 5 0 0 1 5-5h2a5 5 0 0 1 5 5v1M15 5a3 3 0 0 1 0 6M17 14a5 5 0 0 1 4 5v1`, `also: ["/role"]`): 成员 `/people` (icon `M9 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8M2 21v-1a6 6 0 0 1 6-6h2a6 6 0 0 1 6 6v1M16 3.5a4 4 0 0 1 0 7M18.5 14.5A6 6 0 0 1 22 20v1`). 角色 has pages `/role/$role` reached from names, 成员 and 看角色, but no index route, so no menu link.
  - 报表 (`reports`, icon `M4 20V10M10 20V4M16 20v-7M21 20H3`): the twelve report links of 9.12 with their labels, icons and order (燃尽图 `/burn`, 燃起图 `/burnup`, 新增与完成 `/daily`, 累积流量图 `/flow`, 退回分析 `/returns`, 停留过久 `/ages`, 估算准不准 `/estimates`, 负荷与瓶颈 `/load`, 关键路径 `/path`, 工作分解 `/wbs`, 成本 `/cost`, 测试机 `/pool`).
  - Counts: 22 links (首页 + 聊天 + 4 + 3 + 1 + 12), 4 parent buttons, 26 `svg.icon` in `<nav id="main-menu">` (22 links + 4 parents; the aside has 27 `svg.icon`, the extra one the toggle's chevron), 4 carets (`svg.caret`, not `.icon`), and 27 `.label` spans in the aside (brand, 首页, 聊天, 4 parents, 20 child links). Open, the 20 hidden child icons of `a.under svg.icon` are the children of the four parents; the top-level 首页 and 聊天 links are not `a.under` and keep their icons, and 首页 keeps its icon and place in icons mode (never folded away).
- **Screens with no menu entry** stay so. 事项 (`/issue/$id`) and 交付 open from 看板, 待办清单 and 首页; a delivery is an issue (9), so there is no 事项 or 交付 entry. `/file` and `/commit/$sha` are reached from the code screen and issues. 代码 (`/code`) is a child of 知识 after 知识 and before 搜索. 首页 (`/home`) is the first top-level link above the groups, outside every parent and every `.menu-children`; `/` redirects to `/home` (`routes.tsx:39-42`) and the brand link also opens it. 聊天 (`/chat`, chat-2 of 16.12) is the second top-level link, after 首页 and before 工作, with its unread mark as a sibling. 团队组成 (`/team`, T1422 / 9.8b) is not in the main tree: when T1422-2 lands its entry is a child of 团队 after 成员 (its design sentence "after 成员" holds inside the group). The data model takes both without change.
- **A parent is a button**: `<button type="button" className="menu-parent" aria-expanded={open} aria-controls={"menu-group-" + m.id}>` holding `<Icon d={m.icon} />`, `<span className="label">{m.label}</span>` and `<svg className="caret" viewBox="0 0 24 24" aria-hidden="true"><path d={open ? "M6 9l6 6 6-6" : "M9 6l6 6-6 6"} /></svg>`. Its accessible name is its label (the icon and caret are `aria-hidden`); no `aria-label`, no `tabindex`. A native button is reached with Tab, flips with Enter and Space, and keeps focus after a click because the same element stays. `title` is the label while the sidebar is folded (`folded` true), none open, as for the links.
- **Children and their container**: a parent renders `<div id={"menu-group-" + m.id} className="menu-children" hidden={!open}>` with its child links. Each child link has `className="under"` (all children, not the report links only), `<Icon d={child.icon} />`, `<span className="label">{child.label}</span>`, `activeProps={{ className: "on", "aria-current": "page" }}` and `title={folded ? child.label : undefined}`. `hidden` removes the closed children from the layout, the tab order and the accessibility tree; they stay in the DOM so `aria-controls` leads to the container and no text is lost. `#main-menu .menu-children { display: flex; flex-direction: column; }` and `#main-menu .menu-children[hidden] { display: none; }` (the class rule would otherwise beat the browser's `[hidden]` rule; row 2). Open, a parent shows icon, label and caret, and its children show labels only, indented by `nav a.under` (36 px; the icons are hidden by `.frame:not(.folded) #main-menu a.under .icon { display: none; }`), so a child label aligns under the parent label (9 px padding + 17 px icon + 10 px gap = 36 px). A top-level link (首页, 聊天) renders directly in `<nav id="main-menu">` with no `under` class and outside every `.menu-children`, so no parent fold can hide it; 首页 uses the generic top-level link branch with `<Icon d={m.icon} />`, `<span className="label">{m.label}</span>`, `activeProps={{ className: "on", "aria-current": "page" }}` and `title={folded ? m.label : undefined}` (open it shows its icon at `nav a` padding 7 px 9 px; only `a.under .icon` is hidden; 聊天 keeps its `.menu-chat` wrapper and `.on` with `aria-current`). Folded sidebar, every link shows its icon and a parent shows its icon and a 9 px caret; every label is in the clipped span of 9.12.
- **State and storage**: `pm.menu.groups` holds a JSON array of the closed parent ids in menu order, e.g. `["work","reports"]`; `pm.menu` stays the whole-sidebar key of 9.12. Absent, `null`, invalid JSON or a non-array means none closed: every parent is open by default. `readClosed()` parses the value in a `try`, takes the string entries of the array as closed ids (anything else is none), and is the initial value of `useState(readClosed)`; an id not in the menu matches no parent, so it changes nothing, and only the four parent ids are written. `toggle(id)` builds a new set, flips the id, sets the state and writes `JSON.stringify(GROUP_IDS.filter((g) => next.has(g)))` in a `try`. A write that throws is ignored and the state still flips for the tab; a read that throws means all open; no uncaught error. Every parent folds independently. The state holds across views, a reload and a new tab, and a tab open before a change keeps its state until it loads again (no `storage` listener, as in 9.12). Nothing goes to the server: no endpoint, no type of the API.
- **Active parent and child**: `Frame` reads the pathname with `useRouterState({ select: (s) => s.location.pathname })`. `under(prefix, path)` is `path === prefix || path.startsWith(prefix + "/")`. A parent is active when any child's `to` is under the path or a route in `also` is under it: 工作 also matches `/issue` and `/task`, 团队 also matches `/role`; 知识 and 报表 have no `also`. An active parent button gets the class `on`; `#main-menu .menu-parent.on { color: var(--acc); font-weight: 600; }` and `#main-menu .menu-parent.on[aria-expanded="false"] { background: var(--accbg); }`. Every link whose `to` is under the path — top-level link or child link — gets class `on` and `aria-current="page"` from `activeProps` (TanStack Link's default `activeOptions.exact` is false and its default active test is the same prefix boundary on `/`, `resolveIsActive` in `@tanstack/react-router`: `/pages` is active on `/pages/a/b`, `/people` on `/people/liang-si`, `/search` with a query; the parent's `under()` agrees with it). So on `/board`, `/backlog`, `/time`, `/workflow` the 工作 parent and its child are marked; `/pages`, `/pages/…`, `/code`, `/search` mark 知识 and its child; `/home` and any path under it mark only the top-level link 首页 (`.on`, `aria-current="page"`) and no parent; `/people`, `/people/…` mark 团队 and 成员; each report route marks 报表 and its child; `/chat` marks the top-level link `聊天` (`.on`, `aria-current="page"`), with no parent. On `/issue/T0001`, `/task/T0001-1` and `/role/runtime-engineer` only the parent is marked (`工作`, `工作`, `团队`); `/file`, `/commit/…` and an unknown path mark no parent. A route change never changes the fold state: a closed parent whose child route is active stays closed and marked (its `aria-expanded` stays `"false"`, the collapsed background shows), and the child stays hidden (row 9). The active parent on `/role/…` is the 团队 group (9.8 role page inside 团队). Closing 知识 never hides 首页 or marks 知识 on `/home`: with `pm.menu.groups` `["knowledge"]` on `/home`, 首页 stays visible and marked (`.on`, `aria-current="page"`), the 知识 button is not `on`, and the closed 知识 hides only 知识, 代码 and 搜索.
- **CSS**: the folded rules of 9.12 that named `.group` now name `.menu-parent`: `.frame.folded #main-menu a, .frame.folded #main-menu a.under, .frame.folded #main-menu .menu-parent { justify-content: center; gap: 0; padding: 7px 0; }` and `padding: 7px` in the 1000 px media query. Add: `.frame.folded #main-menu .menu-parent { gap: 2px; }`, `.frame.folded #main-menu .menu-parent .caret { margin-left: 0; width: 9px; height: 9px; }`, `#main-menu .menu-children { display: flex; flex-direction: column; }`, `#main-menu .menu-children[hidden] { display: none; }`, `#main-menu .menu-parent { display: flex; align-items: center; gap: 10px; box-sizing: border-box; border: 0; background: none; font: inherit; color: inherit; text-align: left; padding: 7px 9px; border-radius: 4px; cursor: pointer; }`, `#main-menu .menu-parent:hover { background: var(--hover); }`, `#main-menu .menu-parent:focus-visible { outline: 2px solid var(--acc); outline-offset: 1px; }`, `#main-menu .menu-parent .caret { width: 14px; height: 14px; flex: none; margin-left: auto; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }`, `#main-menu .menu-parent.on { color: var(--acc); font-weight: 600; }`, `#main-menu .menu-parent.on[aria-expanded="false"] { background: var(--accbg); }`. The parent rule has no `width: 100%`: `display: flex` makes the button block-level, so open it fills the 190 px column, and at 1000 px or less folded `#main-menu` is a flex container, where `width: 100%` would give each parent a line of its own (row 11). The base `nav a, nav .group` and `nav a.under` rules stay; the `.group` class no longer appears in `frame.tsx`. At 1000 px or less folded, `.frame.folded #main-menu .menu-children:not([hidden]) { display: contents; }` lets the open groups' child icons flow in the wrapping line after their parent, while a closed group's `hidden` container stays `display: none`; open at small width the list stays vertical. All rules are scoped to `#main-menu` or `.frame.folded > aside`, so the other asides and tree navs stay unchanged (9.12 row 13). No animation; existing colour variables only.
- **Icons mode (folded sidebar)**: parents stay toggle buttons with their icon and the small caret; a click, Enter or Space folds and unfolds the child icons below them, and a closed parent's child icons disappear (its children stay hidden in the DOM). `aria-expanded`, `aria-controls`, the titles and the accessible names hold as open. 首页 stays the first icon in the 56 px column and in the 900 px folded bar, before 聊天 and the 4 parent buttons; it is not in any `.menu-children`, so a parent fold never removes or moves it (visible `.icon` in the nav goes 26 → 22 when 工作 closes and back to 26, 首页 still first). Group folds and the whole-sidebar fold are independent: toggling `.menu-toggle` changes neither `closed` nor `pm.menu.groups`, and unfolding the sidebar shows the same groups open or closed. The caret stays visible folded so a sighted user sees which parents are open; labels of parents and children are clipped 1 px as all `.label`, so Playwright finds each parent by `getByRole("button", { name: label, exact: true })` and each link, 首页 included, by `getByRole("link", { name: label, exact: true })` in both sidebar states.
- **Tests**: Vitest in a new `tools/pm/web/src/test/menu.test.tsx` (same harness as `screens.test.tsx`: jsdom, `localStorage.clear()` before each test, fetch stub and the `asked` spy; `styles.css` is not loaded there, so jsdom checks DOM, state, attributes and storage only) covers rows 1, 2 (state, stored value, aria, caret, hidden attribute and absence from the role tree, focus kept), 3, 4 (roles, names, attributes, `aria-current`; jsdom does not move focus on Tab, so Vitest asserts only the DOM order of the focusable elements — 首页 link, 聊天 link, 工作 button — while the real Tab key and focus outline are Playwright's), 5, 6 (fresh mount reads storage; `pm.menu` separate; 首页 stays visible on `/home` with 知识 closed), 7 (absent, `"x"`, `"{"`, `'{"work":false}'`, `'["nope"]'`, `getItem` throws, `setItem` throws), 8 (every route of the table below, `/home` marking only 首页 and no parent), 9, 10 (DOM: parents keep names and titles; 26 `svg.icon` in `<nav id="main-menu">`, 27 in the aside with the toggle chevron, 4 `.caret`, 27 `.label` in the aside; a parent folds in icons mode; 首页 is the first link and notes it is outside every `.menu-children`), 12, 13, 15, 16 and 17 (counts and order). Playwright (`tools/pm/web/e2e/sidebar.spec.ts`, real browser with CSS and layout; each test a fresh context so `pm.menu` and `pm.menu.groups` start absent; 1440×1000, 900×800 in row 11) covers rows 1 (counts), 2, 3, 4 (focus style, Enter, Space, caret `d`, names, real Tab key with Tab order 首页 then 聊天 then 工作), 6, 9 (computed colours of a closed active parent), 10 (icons mode: 56 px column, 4 parents found as buttons, 27 clipped `.label` boxes 1×1, 26 icons in `<nav id="main-menu">` — 首页 first — and 4 carets visible, a parent's fold removes its child icons and leaves 首页 first), 11, 12 (report parent's label visible open, clipped 1×1 folded), 14, 16 (首页 visible and first while 知识 is closed, open and folded, at 900 px too) and 17, and the updated tests of row 15. Existing tests that change: `src/test/more.test.tsx` "the menu has every page" reads the 22 link labels in the grouped DOM order of row 1 (首页 first, 聊天 second); `src/test/screens.test.tsx` T1416 tests update `MENU_LABELS` to the 22 links (首页 first, 聊天 second), `sideLabels()` to the 27 labels with each parent before its children (brand, 首页, 聊天, 工作, its children, 知识, its children, 团队, 成员, 报表, 12 report links), the `.group` span assertions to the 报表 `.menu-parent` button with its caret, and the title test to links and parent buttons; `src/test/chat.test.tsx:91` updates its order assertion from `["聊天", "待办清单"]` to `["首页", "聊天"]` at the head (首页 first, 聊天 second before 工作); `e2e/sidebar.spec.ts` updates `LABELS` to the 22 links (首页 first, 聊天 second), the `工作` child slice to `slice(2, 6)`, `labelsClipped`/`labelsShown` to 27 boxes, the nav icon count to 26, the open hidden child icons `a.under svg.icon` to 20 (首页 and 聊天 are not `a.under`), the 900 px line check to 待办清单 and Sprint 看板 (adjacent children of 工作) and the 报表 parent, and keeps the other-views test. Scope: only `tools/pm/web` changes (`src/frame.tsx`, `src/test/menu.test.tsx`, `src/test/more.test.tsx`, `src/test/screens.test.tsx`, `src/test/chat.test.tsx`, `e2e/sidebar.spec.ts`; `src/styles.css` needs no change: `nav a` and the folded `#main-menu a` rules already style a top-level link, and the 首页 entry is a link without `under`); no endpoint and no Rust type of the API changes; the screens are Chinese, so no doc under `docs/` and no zh or ja text changes.

| # | Case | What is done | Expected | Test |
| --- | --- | --- | --- | --- |
| 1 | Groups and defaults | open `/board` with no `pm.menu.groups` | Vitest: `<nav id="main-menu" aria-label="主菜单">` has 4 `button.menu-parent` in order 工作, 知识, 团队, 报表, each `type="button"`, `aria-expanded="true"`, `aria-controls="menu-group-<id>"` leading to its `div.menu-children`; the 22 links in DOM order are 首页, 聊天, 待办清单, Sprint 看板, 时间线, 工作流, 知识, 代码, 搜索, 成员, the twelve report labels; 首页 and 聊天 are the top-level links above the groups (首页 first, 聊天 second; no parent, not `under`, outside every `.menu-children`), 待办清单 is under 工作, 首页 is not in `menu-group-knowledge` (知识's 3 children are 知识, 代码, 搜索); no link named 报表; all children visible; `pm.menu.groups` is null; aside has 27 `.label` spans (brand + 首页 + 聊天 + 4 parents + 20 children) | Vitest `menu.test.tsx` "the menu groups: four parents, their children, all open with no stored value"; Playwright "the menu folds to a 56 px column: every icon visible, every label clipped 1x1 with its link still named, focus on the toggle" (26 icons, 4 carets, 27 labels, 22 links) and "unfolding returns to 190 px with visible labels and hidden child icons, focus on the toggle" (20 hidden `a.under svg.icon`) |
| 2 | Fold a parent by pointer | no stored value; click the 工作 button | Vitest: `aria-expanded="false"`; container `menu-group-work` has `hidden`; `within(nav).queryByRole("link", { name: "待办清单" })` is null (hidden children leave the role tree); the 4 work links are still in the DOM in `.menu-children`; caret path `d` is `M9 6l6 6-6 6`; other 3 parents `aria-expanded="true"`; `pm.menu.groups` is `["work"]`; no fetch; the button is the same DOM element before and after (Vitest calls `button.focus()` then clicks: `document.activeElement` is still the button). Playwright: 待办清单 not visible (`getByRole("link")` count 0); 知识 children still visible; focus on 工作 after a real click; caret `d` changed | Vitest "a parent folds and unfolds: aria-expanded, hidden children, caret, focus"; Playwright "a parent folds and unfolds by pointer, Enter and Space: focus style, caret, focus kept, children out of the role tree" |
| 3 | Unfold | work is closed; click the 工作 button (or press Enter/Space on it) | Vitest: `aria-expanded="true"`, container `hidden` absent, the 4 links found again by role, caret `d` `M6 9l6 6 6-6`, `pm.menu.groups` `[]`, focus kept. Playwright: children visible, caret flipped back | Vitest row 2 test; Playwright "a parent folds and unfolds by pointer, Enter and Space: focus style, caret, focus kept, children out of the role tree" |
| 4 | Keyboard and aria | focus a parent with Tab; Enter; Space; read roles, names, caret, computed focus style; folded sidebar too | Playwright: Tab reaches the 首页 link first, then the 聊天 link, then the 4 parent buttons in DOM order among the links (each parent before its children); the focused parent has computed `outline-style: solid`, `outline-width: 2px`, `outline-offset: 1px`, `outline-color` equal to the resolved `--acc` (probe, not literal); Enter flips `aria-expanded` to false, Space back to true, focus stays on the button; caret `d` is `M6 9l6 6 6-6` open and `M9 6l6 6-6 6` folded; in both sidebar states each parent is found by `getByRole("button", { name: label, exact: true })` and each link, 首页 included, by `getByRole("link", { name: label, exact: true })` (icon and caret `aria-hidden="true"`). Vitest: role button, `type="button"`, accessible name equals the label, `aria-controls` resolves to the container id, every link on the active route has `aria-current="page"` | Playwright "Tab, Enter and Space reach and flip the toggle; focus style, chevron d, and folded links keep their names over clipped labels" and "a parent folds and unfolds by pointer, Enter and Space: focus style, caret, focus kept, children out of the role tree" (real Tab key and Tab order, focus style, names); Vitest "a parent folds and unfolds…" and "the parent of the active route is marked and its child carries aria-current" |
| 5 | Per-parent independence and storage | close 知识; close 报表; open 知识 | Vitest: after 知识 closed, 工作/团队/报表 stay `aria-expanded="true"` and `pm.menu.groups` is `["knowledge"]`; 首页 stays visible (found by role), outside `menu-group-knowledge`, whose 3 children 知识, 代码, 搜索 are hidden; after 报表 closed too, `["knowledge","reports"]` (menu order); after 知识 reopened, `["reports"]` and 知识's children visible, 报表's hidden; an unknown id in storage is ignored on read | Vitest "parents fold independently and closed ids are stored in menu order" |
| 6 | Remembered across views, reload, new tab; apart from `pm.menu` | on `/board` close 工作; click the child link 知识 (under 知识) to `/pages` and the top-level link 首页 to `/home`; reload; open a second tab; fold/unfold the whole sidebar; also a tab opened before the fold | Vitest: on `/pages` and then `/home` the 工作 button is still `aria-expanded="false"` and `pm.menu.groups` is `["work"]`; a fresh mount with `pm.menu.groups` `["work"]` starts closed; with `pm.menu` `"folded"` and groups `["knowledge"]` the frame starts folded and 知识 closed, and with `pm.menu` `"open"` the group state is unchanged (the two keys are independent); on `/home` with `pm.menu.groups` `["knowledge"]`, 首页 is visible and marked (`.on`, `aria-current="page"`) while 知识 is closed and not `on`. Playwright: reload keeps `/board` with 工作 closed; a second tab opened after the fold sees it closed; a tab opened before the fold keeps it open until it reloads, then closed; a reload after folding the sidebar loads `/board` with the same closed groups | Vitest "the group fold holds across views, reload and a new mount, apart from pm.menu"; Playwright "the stored choice survives a reload and a new tab, and open is stored too", "a tab opened before the fold keeps its state until it loads again" and "the closed groups survive reload, a new tab and stay while an open tab waits; apart from the sidebar fold" |
| 7 | Bad or unavailable storage | `pm.menu.groups` absent, `"x"`, `"{"`, `'{"work":false}'`, `'["nope"]'`; `getItem` throws; `setItem` throws | Vitest: in the first six cases every parent starts `aria-expanded="true"` and no error is thrown; with `setItem` throwing a click on 工作 still sets `aria-expanded="false"` and hides its children in the tab, `getItem` stays null, no uncaught error | Vitest "bad or unavailable storage opens every parent; a failed write still flips in the tab" |
| 8 | Active parent per route | open each route and read which parent has `.on` and which link has `.on` and `aria-current="page"` | Vitest: `/board` → 工作 + Sprint 看板; `/backlog` → 工作 + 待办清单; `/time` → 工作 + 时间线; `/workflow` → 工作 + 工作流; `/home` and `/home/…` → no parent, link 首页 `.on` and `aria-current="page"`; `/pages` and `/pages/a/b` → 知识 + 知识; `/code` → 知识 + 代码; `/chat` → link 聊天 `.on` and `aria-current="page"`, no parent; `/search` → 知识 + 搜索; `/people` and `/people/liang-si` → 团队 + 成员; `/role/runtime-engineer` → 团队, no child link marked; `/issue/T0001` and `/task/T0001-1` → 工作, no child link marked; `/burn` → 报表 + 燃尽图 and `/cost` → 报表 + 成本 (all report routes likewise); `/file`, `/commit/abc12`, `/nowhere` → no parent and no link marked | Vitest "the parent of the active route is marked and its child carries aria-current" |
| 9 | Active child under a closed parent | set `pm.menu.groups` `["work"]`; open `/board`; also close 工作 then navigate to `/board`; and `["knowledge"]` on `/home` | Vitest: 工作 button has class `on` and `aria-expanded="false"`; its children are hidden (not found by role); `pm.menu.groups` is still `["work"]` (navigation changed no fold state); other parents not `on`, their links marked as row 8; with `["knowledge"]` closed on `/home`, 首页 is visible with `.on` and `aria-current="page"`, 知识 is closed with its 3 children hidden and is not `on`. Playwright: computed `color` of the 工作 button equals resolved `--acc`, `font-weight` 600, computed `background-color` equals resolved `--accbg` | Vitest "a closed parent with an active child stays closed and marked"; Playwright "a closed parent with an active child stays closed and marked with the accent background" |
| 10 | Icons mode (folded sidebar) | click `.menu-toggle`; click a parent; click it again; click `.menu-toggle` back | Vitest: `.frame` has `folded`; the 4 parents remain buttons with their labels as names and `title` equal to their labels; all 22 links stay in the DOM with titles equal to labels; 首页 is the first link in the nav, not `under` and outside every `.menu-children`; aside has 27 `.label` spans with their text, 26 `svg.icon` in `<nav id="main-menu">` (27 in the aside with the toggle chevron), 4 `svg.caret`; clicking 工作 in folded mode flips `aria-expanded` and hides its 4 links, 首页 still present; unfolding the sidebar keeps the group states. Playwright: aside 56 px; 首页 is the first visible icon in the nav, found by `getByRole("link", { name: "首页", exact: true })`, its `.label` box non-null 1×1 px, `title="首页"`; 4 parents found as buttons, each with visible icon and caret, its `.label` box non-null 1×1 px; 26 icons in the nav and 4 carets visible; clicking 工作 removes its 4 child icons (visible `.icon` in nav 26 → 22) and flips its caret, 首页 still first; clicking again returns 26; `aria-expanded`/`aria-controls` hold | Vitest "folded sidebar: parents and links keep their names and titles; icons and carets stay"; Playwright "icons mode: parents remain toggle buttons, child icons come and go with their parent" and "the menu folds to a 56 px column: every icon visible, every label clipped 1x1 with its link still named, focus on the toggle" |
| 11 | Small width 900×800 | viewport 900×800: open; fold the sidebar (every group open); close 工作 in the folded bar; reload; unfold | Playwright ("at 900 px the folded menu is a compact bar above the page with no horizontal overflow" asserts this order): one column, sidebar above the page; open shows the vertical grouped list (top-level links 首页 then 聊天, parent 工作 with its 4 children indented, labels visible) and the header row; after `.menu-toggle` the folded nav is a wrapping flex line: 首页's icon first (before 聊天 and the parent buttons), then 聊天 and the 4 parent buttons (icon + 9 px caret, labels clipped) and the child icons of the open groups, all 4 parent buttons sharing one line (their bounding boxes have the same `top` and each is narrower than a third of the nav), the nav no taller than a parent button (within 2 px), and the open 工作's 待办清单 child on the same row after 工作 (`display: contents`), visible `.icon` count in `<nav id="main-menu">` 26 (22 links + 4 parents; 首页 first); close 工作 → its 4 child icons leave the bar, the visible nav `.icon` count drops 26 → 22, the 4 parent buttons still share one line, 首页 still first; no horizontal overflow; folded state and closed 工作 survive the reload (22 visible icons); unfolding returns the vertical grouped list with 工作 closed (its 4 child links hidden, the other 18 links visible, 首页 first) | Playwright "at 900 px the folded menu is a compact bar above the page with no horizontal overflow" |
| 12 | 报表 parent | open `/board`; read the 报表 parent; click it; fold the sidebar | Vitest: 报表 is a `<button type="button" class="menu-parent">` (not a link, not a heading span), `aria-expanded="true"`, `aria-controls="menu-group-reports"`; 12 child links 燃尽图 … 测试机; label 报表 in a `.label` span; caret `.caret` `aria-hidden="true"`, `d` `M6 9l6 6 6-6`; no `title` open, `title="报表"` folded; a click sets `aria-expanded="false"`, hides the 12 links (`hidden`), caret `M9 6l6 6-6 6`; a second click brings them back; icons `aria-hidden="true"`. Playwright: open its icon, label and caret visible, label box wider than 1 px; folded only its icon and 9 px caret visible, `.label` box non-null 1×1 px and `display` not `none`; a click hides the report links | Vitest "the 报表 parent folds its twelve report links"; Playwright "the 报表 parent shows its label open and only its icon and caret folded; a click hides its report links" |
| 13 | No request on parent fold | on `/board`, wait until the board region is rendered and its GETs settled; click 工作 twice and 报表 twice | Vitest: `asked.mock.calls.length` is the same as before the four clicks; `pm.menu.groups` is `[]`; `localStorage.getItem("pm.menu")` is unchanged (null) | Vitest "folding and unfolding a parent asks the server nothing" |
| 14 | Other views unchanged | fold 工作 and fold the sidebar; look at the page's own `aside` on `/issue/T0001` and the tree `nav` on `/pages` (stubbed `/api/spaces`) | Playwright: on `/issue/T0001` the `aside` inside `main` keeps computed `padding-left` 0 px, `padding-right` 0 px, `overflow-y` visible; on `/pages` the `nav.tree` link keeps computed `padding-left` 7 px and `display` block; the new rules name only `#main-menu` and `.frame.folded > aside` | Playwright "other views keep their own aside and tree nav unchanged when the frame menu folds" (extended) |
| 15 | Existing lists updated | run the updated menu tests and the full Vitest and `e2e/sidebar.spec.ts` | Vitest: `more.test.tsx` "the menu has every page" returns the 22 link labels of row 1 in order (首页 first, 聊天 second) and 4 buttons; `screens.test.tsx` T1416 tests pass with 22 `MENU_LABELS` (首页 first), `sideLabels()` of 27 labels (brand, 首页, 聊天, 工作, its 4 children, 知识, its 3 children 知识/代码/搜索, 团队, 成员, 报表, 12 report labels), titles on links and parent buttons, the 报表 button and caret; `chat.test.tsx` order assertion head `["首页", "聊天"]`. Playwright: `LABELS` 22 links (首页 first, 聊天 second), the 工作 child slice `slice(2, 6)`, `labelsClipped`/`labelsShown` 27 boxes, nav `svg.icon` 26, open hidden `a.under svg.icon` 20 (首页 and 聊天 are not `a.under`), the 900 px line check on 待办清单 and Sprint 看板 and the 报表 parent, the 报表 button test, the other-views test green | `src/test/more.test.tsx`, `src/test/screens.test.tsx`, `src/test/chat.test.tsx`, `e2e/sidebar.spec.ts` |
| 16 | 首页 top-level, above the groups, never folded away | open `/board`; read the nav; click 知识 to close it; read again; fold the sidebar and read again | Vitest: the links in DOM order are 首页, 聊天, 待办清单, Sprint 看板, 时间线, 工作流, 知识, 代码, 搜索, 成员, the twelve report labels; 首页 is the first `<a>` in `<nav id="main-menu">`, no `under` class, outside `document.getElementById("menu-group-knowledge")` (which holds only 知识, 代码, 搜索); closing 知识 sets `pm.menu.groups` `["knowledge"]` and hides its 3 child links, while 首页 stays visible and found by role (no parent folds 首页 away); counts 22 links, 4 parents, 26 `svg.icon` in `<nav id="main-menu">`, 27 in the aside, 4 carets, 27 `.label` in the aside, 20 hidden child icons `a.under svg.icon`; `pm.menu.groups` absent at start. Playwright: open 首页 visible first, its icon visible (not `a.under`, `display` not `none`); with 知识 closed 首页 visible; folded sidebar 首页 is the first visible icon in the nav, `getByRole("link", { name: "首页", exact: true })` visible and titled 首页, its `.label` box non-null 1×1 px; at 900 px folded 首页 first in the bar, visible with 知识 closed | Vitest "首页 is the first top-level link above the groups and closing 知识 never hides it"; Playwright "a parent folds and unfolds by pointer, Enter and Space: focus style, caret, focus kept, children out of the role tree" (closing 知识 keeps 首页 visible), "the menu folds to a 56 px column: every icon visible, every label clipped 1x1 with its link still named, focus on the toggle" (folded 首页 first and named), "at 900 px the folded menu is a compact bar above the page with no horizontal overflow" (extended: 首页 first in the bar with 知识 closed) |
| 17 | 首页 active marks no parent; icons mode keeps it first | open `/home` and read the marks; set `pm.menu.groups` `["knowledge"]` and open `/home`; fold and unfold the sidebar; Tab from the toggle | Vitest: on `/home` there is no `button.menu-parent.on` (知识 is not `on` even when closed); the link 首页 has `.on` and `aria-current="page"` and is visible; `/` redirects to `/home` and marks the same; `/pages`, `/code`, `/search` still mark 知识 and their child; `/chat` marks only 聊天; on `/home` with `["knowledge"]` closed 知识's 3 children are hidden while 首页 stays visible and marked; the focusable elements in DOM order begin 首页 link, 聊天 link, 工作 button (jsdom does not move focus on Tab). Playwright: open and folded, after Tab to the toggle the next Tab focuses the 首页 link and the next the 聊天 link; folded 首页 is the first icon and stays first after closing 工作; at 900 px folded 首页 is the first item in the bar | Vitest "the parent of the active route is marked and its child carries aria-current" and "the group fold holds across views, reload and a new mount, apart from pm.menu"; Playwright "Tab, Enter and Space reach and flip the toggle; focus style, chevron d, and folded links keep their names over clipped labels" and "a parent folds and unfolds by pointer, Enter and Space: focus style, caret, focus kept, children out of the role tree" (real Tab key: 首页 then 聊天; open and folded), "icons mode: parents remain toggle buttons, child icons come and go with their parent" (folded 首页 first, closing 工作) and "at 900 px the folded menu is a compact bar above the page with no horizontal overflow" |

### 9.13 The screens in the binary

The service serves the screens itself at `http://127.0.0.1:8766/`, on the same process and port as `/api`. There is no second server for the real service on 8766 and no port 8774. The files of `tools/pm/web/dist` are inside the `pm-server` binary at compile time by `rust-embed` 8.14.0 with `debug-embed` (10.2); a binary serves exactly the screens that were built when it was compiled, and no folder of the disk is read at run time. `tools/pm/web` is the one source of the screens; `dist/` stays in `.gitignore` and is not committed, since it is generated from `web/src` with `package-lock.json` and Node 24 of `tools/pm/mise.toml`.

**Build.**
- `tools/pm/server/build.rs` looks at `../web/dist` (from `tools/pm/server`: `tools/pm/web/dist`). When `index.html` is missing or empty it ends the build with `cargo::error` and these words: `the screens are not built: tools/pm/web/dist/index.html is missing or empty. Run \`npm ci && npm run build\` in tools/pm/web (tools/pm/install.sh does it), then build again (DESIGN.md 9.13).` There is therefore no binary without screens: every command in `tools/pm` that builds `pm-server` ends with that error until the two npm commands have run — `cargo check`, `cargo build` and `cargo test -p pm-server`; `cargo test -p pm-cli` and `cargo test` / `cargo test --workspace`, because `pm-cli`'s dev-dependency is `pm-server` (`tools/pm/cli/Cargo.toml`, used at `tools/pm/cli/tests/commands.rs:4`). `cargo check`/`cargo build` of `pm-api`, `pm-core` or `pm-cli` alone, and `cargo test -p pm-api` or `cargo test -p pm-core`, do not read `dist` and build without it.
- The same script prints `cargo:rerun-if-changed=../web/dist`, so a changed, added or removed file of `dist` builds `pm-server` again (a hashed asset's name changes with each screen change; `include_bytes!` alone sees no new name). It hashes the sorted list of names with each file's SHA-256 (the `sha2` crate, already a workspace dependency, as a build-dependency of `pm-server`) and prints it as `cargo:rustc-env=PM_SCREENS_MANIFEST=<64 hex>`; `screens.rs` keeps it as a constant and a unit test compares it with the SHA-256 of the files on the disk, so a binary whose `dist` changed without a rebuild is caught by the test as well as by the rebuild.
- `pm-server`'s Cargo.toml takes `rust-embed` from the workspace (`rust-embed = { version = "8.14", features = ["debug-embed"] }` in `tools/pm/Cargo.toml`); `tools/pm/Cargo.lock` changes with it and is committed with it.
- `tools/pm/web/package.json` `build` removes `dist/` after `vite build` has succeeded and before it copies the new files in: `tsc --noEmit && vite build --outDir node_modules/.build --emptyOutDir && rm -rf dist && mkdir dist && cp -r node_modules/.build/. dist/`. No old hashed file stays in `dist/` to be embedded; a failed `tsc --noEmit` or `vite build` leaves the old `dist/` as it was.
- `tools/pm/install.sh` builds the screens in `web/` with `mise exec -- npm ci --prefer-offline --no-audit --no-fund` and `mise exec -- npm run build`, with the lock of the install closed for them as for cargo (`9>&-`). The two commands stand after the recovery block of a killed previous install (`install.sh:137-151`) and before the cargo build (`install.sh:152`). When either fails it prints `install: the screens did not build in $here/web (npm ci and npm run build; node 24 by tools/pm/mise.toml). Nothing was done.` (`$here` is the absolute folder of `install.sh`, `here=$(cd "$(dirname "$0")" && pwd)` at line 18; for this checkout the line reads `install: the screens did not build in /home/demo/Workspaces/koopa-rs/tools/pm/web (npm ci and npm run build; node 24 by tools/pm/mise.toml). Nothing was done.`, and `install_test.py` asserts it with `HERE` = `tools/pm`) and exits with 1 without building cargo, installing programs or units, or touching the database. The words `Nothing was done.` speak only for this install: the recovery block may already have started the server or put back the previous one before the npm step. `npm run build` runs `tsc --noEmit` first (10.3), so a screen that does not follow the regenerated `web/src/api/types.ts` stops the install here; a changed Rust type whose `types.ts` has not been regenerated is caught by `cargo test -p pm-api` (R14), not by `tsc`.
- `tools/pm/web/dev/real.py` and `tools/pm/web/dev/release.sh` are not there: no second server for the real service, no copy under `/home/demo/tmp/pm-screens`, no port 8774. `tools/pm/web/dev/trial.py` stays as a dev tool for Playwright (port 8869; it serves `dist/` from the disk with its trial banner). `vite dev` (port 5173, `/api` proxied to 8771) and the old file-based dev server `ledger.py` are development servers too; none of them serves the real service on 8766. `tools/pm/SWITCH.md` is deleted with the old ledger tools and is not edited here.

**Answers.** All below are outside `/api`; `/api` is unchanged, with its own scope and its JSON refusal for an unknown address. The checks run in this order: (1) `Host` must be `127.0.0.1` or `localhost` (the port is ignored), by the same function and with the same words and status as `/api` (2.4); a missing, empty or other `Host` gives 400 JSON `bad_request` for any method and any path (R10). (2) The method must be `GET` or `HEAD`; any other method gives 404 JSON `not_found` with `There is no <method> <path>.` for any path, asset or not (R7). (3) The path without its leading `/` is looked up in the embedded map: a found file or the page gives 200 (R1-R4); a path equal to `assets` or beginning `assets/` that is not embedded gives 404 JSON `not_found` (R5). (4) `If-None-Match` is compared only for a found file or page (R9); it does not change R5, R7 or R10. Every 200 file or page answer and every 304 carries `Cache-Control: no-cache`, `ETag: "<64 hex>"` (the SHA-256 of the bytes served, from the embedded metadata; for a page path the one of `index.html`) and `X-Content-Type-Options: nosniff`. The 404 and 400 JSON answers (R5, R7, R10) are the `Refusal` shape of `/api` (`{"error","message","details","change"}`, `Content-Type: application/json`) and carry none of these three headers. A `GET` or `HEAD` of a found file or page whose `If-None-Match` has its tag — as `"…"`, `W/"…"`, among several tags separated by commas, or `*`, which matches every file (RFC 9110 13.1.2) — gets `304` with `ETag`, `Cache-Control: no-cache` and `X-Content-Type-Options: nosniff`, without body or `Content-Type`; any other tag or none gives 200 with the whole body.

| # | Request | Answer |
| --- | --- | --- |
| R1 | `GET /` | 200; the bytes of `index.html`; `Content-Type: text/html; charset=utf-8`; `Cache-Control: no-cache`; `ETag: "<SHA-256 of index.html>"`; `X-Content-Type-Options: nosniff` |
| R2 | `GET /assets/<name>` for every embedded file (`index.html` names the main `.js` and `.css`, and a script asks later for the dynamic chunk `esm-*.js`) | 200; its bytes; `text/javascript; charset=utf-8` for `.js`, `text/css; charset=utf-8` for `.css`, `application/octet-stream` for an unknown extension; `Cache-Control: no-cache`; its own `ETag`; `X-Content-Type-Options: nosniff` |
| R3 | `GET /index.html` | as R1 |
| R4 | `GET`/`HEAD` of a path that is not an embedded file: `/board`, `/backlog`, `/issue/T1213`, `/task/T1213-3`, `/pages/docs/using/x.md`, `/board?person=liang-si`, `/apix`, `/mcp` | 200; `index.html` (the router in the page reads the address); body, type and ETag of R1, the three headers of R1; the query is ignored |
| R5 | `GET /assets/nope.js`, `GET /assets`, `GET /assets/` | 404 JSON `not_found`, `There is no GET /assets/nope.js.` (`/assets`, `/assets/`), never the page; `Refusal` shape, none of the three headers; `If-None-Match` changes nothing |
| R6 | `GET /api/nope`, `GET /api/health`, `GET /api` | as before: 404 JSON `There is no GET /api/nope.`; 200 JSON; 404 JSON |
| R7 | `POST`, `PUT`, `PATCH`, `DELETE` (and any method but GET and HEAD) on `/`, `/board`, `/issue/T1213`, `/assets/<name>`, `/assets/nope.js` | 404 JSON `not_found`, `There is no POST /board.` (`PUT`, `PATCH`, `DELETE`, `OPTIONS` likewise), never the page; `Refusal` shape, none of the three headers; `If-None-Match` changes nothing |
| R8 | `HEAD /`, `HEAD /assets/<name>` | status and headers of `GET` (`Content-Type`, `Cache-Control`, `ETag`, `X-Content-Type-Options`), `Content-Length` the length of the GET body; actix-http writes no body for HEAD; `HEAD /assets/nope.js` is R5 with `HEAD` in the words; `HEAD` with a matching `If-None-Match` is R9's 304 |
| R9 | `If-None-Match` with the tag of the file (of `index.html` for a page path), also as `W/"…"`, among a comma list, or `*` | 304, no body or `Content-Type`, `ETag`, `Cache-Control: no-cache`, `X-Content-Type-Options: nosniff`; any other tag: 200 with the whole body |
| R10 | `Host` other than `127.0.0.1` or `localhost`: `evil.example`, `127.0.0.2`, `127.0.0.1.evil.example`, empty or missing `Host`; on `/`, an asset or a missing asset, with GET, HEAD or any other method | 400 JSON `bad_request`, `The service answers only to 127.0.0.1 and localhost.`, no page; `Refusal` shape, none of the three headers; `Host` is checked before method, lookup and `If-None-Match` (so `POST /` with `Host: evil.example` is 400); `Host` `127.0.0.1` or `localhost`, with or without a port (`127.0.0.1:8766`, `localhost:8766`), gives 200 |
| R11 | build with `tools/pm/web/dist/index.html` absent or empty; and a debug build | `cargo check`, `cargo build` of `tools/pm`, `cargo test -p pm-server`, `cargo test -p pm-cli` and `cargo test` / `cargo test --workspace` in `tools/pm` end with the `cargo::error` above and no binary; `cargo check`/`cargo build` of `pm-api`, `pm-core` or `pm-cli` alone and `cargo test -p pm-api` / `-p pm-core` build without `dist`; after `npm ci && npm run build` all build with the screens in. A debug test binary serves what it embedded (the data is borrowed, never read from the disk), as the release one does |
| R12 | `npm run build` after a screen change; an added, changed or removed file in `dist` | no old hashed file in `dist/`; `pm-server` is built again and embeds the new set: the names embedded (`Screens::iter()`), the bytes of `index.html` and `PM_SCREENS_MANIFEST` equal the files of `tools/pm/web/dist` on the disk at test time, so a binary built before `dist` changed fails the test |
| R13 | `tools/pm/install.sh`, and `PM_SUFFIX=-try PM_PORT=8798 install.sh` (same npm build in the same `tools/pm/web`, screens built into `pm-try-server`) | runs the recovery block of a killed previous install (137-151) first; asks `npm ci` and `npm run build` in `web/` after that block and before `cargo build` (152); if either fails it prints the `install: the screens did not build in $here/web ...` line above and exits 1 without building cargo or installing anything; `Nothing was done.` speaks for this install only; if both succeed the new binary serves the screens |
| R14 | `cargo test -p pm-api` (10.3) and `npm run build` | the three types tests stay green and unchanged; a changed Rust type whose `web/src/api/types.ts` is not regenerated is caught by `cargo test -p pm-api` (the test rewrites the file and panics `<path> was written anew: commit it`, `api/src/board.rs:413-438`, `reports.rs:192`, `charts.rs:232`), while `npm run build` sees the old file on the disk and `tsc` passes; a screen that does not follow the regenerated types fails `tsc --noEmit` in `npm run build` and so R13 |
| R15 | the address and the files | `http://127.0.0.1:8766/` is the address of the screens; the skill `pm-service` says in two lines that the service serves the screens at 8766, that `install.sh` builds them (Node 24, `npm ci`, `npm run build`) and that agents never click there. `tools/pm/web/dev/real.py` and `tools/pm/web/dev/release.sh` are deleted and port 8774 is gone; `tools/pm/web/dev/trial.py` stays as a dev tool (Playwright); `tools/pm/SWITCH.md` is deleted with the old ledger tools and not edited here; no other server serves the real service on 8766 |

- The lookup takes the request path as `http.path()` gives it, drops one leading `/` if there is one, and compares the rest with the embedded map keys, which are the names under `tools/pm/web/dist` without a leading `/` (`index.html`, `assets/<name>`). `/` gives the empty string, which is not an embedded name and not `assets` or `assets/…`, and is the page (R1). A path is looked up as it stands, without decoding: an embedded name (with its `assets/` prefix, or `index.html` at the root) gives that file; a path equal to `assets` or beginning `assets/` that is not an embedded name is R5; every other path (the empty one included) is R4. The lookup is an exact match in the embedded map: no filesystem path is made from the request, so `..` can match nothing. The page is `index.html`, which the build guarantees; `Screens::get` giving nothing for it is an internal refusal, not a 404.
- One function decides the `Content-Type` from the extension: `html`, `js`/`mjs`, `css`, `json`, `svg`, `png`, `jpg`/`jpeg`, `ico`, `woff2`, and `application/octet-stream` for all else.
- The handler is `screens::page` in `tools/pm/server/src/screens.rs`; `routes()` adds `.default_service(web::to(screens::page))` after `.service(api)`, with the existing `Answered`/`Refused` types. The `/api` scope keeps its own `default_service`, so no path under `/api` reaches the page. A further route (such as `/mcp`, not yet there) registered as a service takes precedence over the fallback. The host check calls the same function as `only_this_machine` (extracted for both); the 404 builds `no_such_address`'s refusal from the page's method and path; the 400 uses `bad`; a refusal returns before any body is built.

**Tests.** `tools/pm/server/tests/screens.rs`, against the app built by `routes()`, with one test for each of R1 to R10 and for the precedence pairs (wrong Host with POST, wrong Host on a missing asset, `If-None-Match` on R5/R7/R10, `POST /assets/nope.js`, `If-None-Match: *`, empty `Host`, `127.0.0.2`, `Host` `127.0.0.1` and `localhost` without port); the R1/R2/R3/R4/R8/R9 tests assert `Cache-Control: no-cache`, the `ETag` and `X-Content-Type-Options: nosniff`, and the R5/R7/R10 tests assert that the JSON refusal carries none of the three. Unit tests in `server/src/screens.rs` cover the `Content-Type` table, the leading-slash lookup, the borrowed data (R11, debug) and R12 (`env!("CARGO_MANIFEST_DIR")/../web/dist` is read and compared with the embedded names, the bytes of `index.html` and `PM_SCREENS_MANIFEST`; a folder removed after the build fails the test with those words). In code: `cargo check -p pm-server` with `dist/` moved aside gives R11's words, and `cargo test -p pm-cli` with `dist/` moved aside gives them too; the same commands after `(cd tools/pm/web && mise exec -- npm ci --prefer-offline --no-audit --no-fund && mise exec -- npm run build)` build; `npm run build` with a stale file in `dist/` and after a change of `web/src` gives R12; `tools/pm/install_test.py` gets a test for R13 (the pretended mise fails `npm run build`; the exact message, exit 1 and nothing installed) and checks that mise was asked for `npm ci`, `npm run build`, then `cargo build`; `cargo test -p pm-api` stays green (R14); on the installed service `curl -I` and `curl` check the headers and 304 of R1, R2, R8 and R9 over HTTP.

### 9.14 The code screen

Purpose: read code in the board instead of VS Code. Read only: no edit, save, commit or claim in this slice. The menu has 代码 in the 知识 group, after 知识 and before 搜索 (9.12a); the screen is `/code`, with `view=diff` for differences and `rev=<commit>` for a commit view (a file at that commit; 9.14, 7.9). Every state stands in the address, so a view can be linked: `place`, `path`, `line`, `of`, `rev`, `view`, `from`, `to`. A change of a selection changes the address (`replace` when a default is filled in).

```
 代码                                              [位置：main ▾]  [刷新]
 ┌ 文件 ─────────────────┐ ┌ tools/pm/web/src/file.tsx ────────────────────────┐
 │ ▸ apps                │ │  1  import { … }                                    │
 │ ▾ tools               │ │ 42  export function FilePage() {                    │
 │   ▾ pm                │ │                                                     │
 │     DESIGN.md         │ └─────────────────────────────────────────────────────┘
 │     web               │ [问题 3] [流程图和数据流] [查看差异]   第 42 行 [评论这一行]
 └───────────────────────┘
```

- **Lazy loading.** The route `/code` imports the page with `lazy(() => import("./code/page"))`; the page imports `code/editor.ts` (Monaco, the COBOL tokenizer, the LSP client) only through `await import("./editor")` when a file with text is opened. The entry chunk holds no Monaco code and the page chunk holds none either; the first file open loads `editor-*.js` (3,285.45 kB, 839.60 kB gzip), `editor-*.css` (150.76 kB), `editor.worker-*.js` (340.98 kB) and the codicon font (154.52 kB), the sizes Vite printed, measured with `monaco-editor` 0.58.0 and Vite 8.4.6 on 2027-01-02 (the minimum in `selfcheck/T1445-logs/bundle.log`; the screens as built in `selfcheck/T1445-logs/web-build.log`). Only `editor.worker` is bundled: no language workers (ts, css, html, json). `build.chunkSizeWarningLimit` of `web/vite.config.ts` becomes 4000 with a comment naming this chunk; the dev proxy of `/api` gets `ws: true` for `/api/lsp`. The files of `dist/` grow by about 3.9 MB; section 9.13 and `install.sh` are unchanged, and the manifest test (R12) still holds.
- **Places and tree.** The place select lists `/api/code/places` (`main` and each worktree). The place is `place` in the address; without it, the worktree whose `issue` equals the issue part of `of` (the part before the dash, as `issueOf` gives it) when there is one, else `main`. Changing the place puts `place` in the address, clears `path`, `line`, `rev` and closes the editor. A refusal of `/api/code/places` is shown with `role="alert"` above the tree with the server's words; the page still offers `main` and its tree works (C80). The tree lists `/api/code/tree?place=…&dir=…`: the root at first, each folder on its first expand; the folders of `path` are opened one by one so the current file is visible. Worktree places label themselves with the worktree folder name (the same as `id`) and the issue when one is named, and the crumb links to it; `main` is `main`. A worktree's `of` is its issue; `main` has none. A refusal of tree is shown in the tree pane (`role="alert"`, the server's words); the tree stays usable after another folder opens (C81).
- **Opening a file.** Clicking a file sets `path` (and `rev`/`line` stay only when they were given) and asks `/api/file?path=…&tree=<place>`, or `?path=…&rev=<commit>` for a commit view (`rev` in the address: 4 to 40 hex; `/api/file` resolves it, else answers 400 `rev is the number of a commit.` or 404 `提交 <short> 里没有这个文件。`, shown as an alert). While waiting the page says 正在读取; a refusal is shown with `role="alert"` and the server's words, with no editor. `text == null`: the `note` alone (binary, manual), no editor. Otherwise the editor shows the text, read only, with folding, line numbers, no minimap, word wrap off, `aria-label` the path, and the theme `vs` (light) or `vs-dark` (dark) that follows the Mantine colour scheme and changes with it. The title is the path's parts and the file name. Above the text the answer's `where` label comes from `WHERE` of `file.tsx` (`Record<string, string>`): `main` → `main`, `disk` → `台账里现在的内容`, `working` → `main 里的文件（磁盘上的内容）`, `worktree` → `工作树里的文件（磁盘上的内容）`, `log` → `日志`, `reference` → `手册`, and `branch` → `提交 <rev> 里的内容`. `在阅读器里打开` goes to `/file` with the same `path`, `line`, `of`, and for a place view `tree=<place>` (`tree=main` included, so `/file` shows the same disk content with `where` `working`), or for a commit view `rev=<commit>` without `tree`. **Commit view** (`rev` in the address): the crumb says `提交 <short> 里的内容（只读）` (`short` is the 10-hex `rev` of the `/api/file` answer); no language service and no graph; comment possible only with `of`; clicking another file in the tree keeps `rev`. `line` (`42` or `120-130`, `linesOf` of `file.tsx`) highlights those lines and scrolls the first into the middle; clicking in the editor changes no address. The cursor line is shown beside the comment button (`第 N 行`).
- **COBOL highlighting.** `web/src/code/language.ts` holds the six extensions `.cbl`, `.cob`, `.cobol`, `.pco`, `.cpy`, `.copy` (case-insensitive; copied from `apps/cobaltite-vscode/package.json`) and the language configuration (line comment `*>`, brackets `()`, word pattern); it is the one list used by the editor, the diff sides, the graph panel and the link rule. `web/src/code/cobol-rules.ts` registers language `cobol` once in `editor.ts` with those extensions and a Monarch tokenizer: a comment from `*>` to the end of the line anywhere; a fixed-format comment line when column 7 is `*` or `/` and columns 1 to 6 are digits or spaces (docs/using/formatter.md); a free-format `*` elsewhere is an operator; `"…"` and `'…'` strings; numbers; identifiers; operators and punctuation; a curated list of common reserved words as `keyword` (not the full table of the compiler). Any other extension opens as plain text (`plaintext`), the same for a copybook as a program. No TextMate grammar (the extension has none: `apps/cobaltite-vscode/` holds `package.json`, `extension.js`, `language-configuration.json` and `README.md`, and its `package.json` declares no `syntaxes`) and no semantic tokens (cobaltite-lsp offers none).
- **The language service.** For a shown COBOL file (extension in `language.ts`) that is whole (`more: false`), unmasked (`masked: false`) and not a commit view, the page opens `ws://<host>/api/lsp?place=<place>` and starts an LSP client (`web/src/code/lsp.ts`): `initialize` with `rootUri: null`, `workspaceFolders: null` and no watched-files capability; `initialized`; `textDocument/didOpen` with `uri` `file://<place root>/<path>`, the path percent-encoded as a file URI (the `root` of `/api/code/places`), `languageId: "cobol"`, `version: 1` and the text just shown; on another file `didClose` then `didOpen`; on leaving the page or changing the place the socket is closed. No `didChange`: the same file read again with another text (刷新) sends `didClose` then `didOpen`, and the same text again sends nothing. `publishDiagnostics` for the open document's URI becomes Monaco markers with owner and source `cobaltite` (severity error/warning/information/hint → 错误/警告/信息/提示, ranges as sent, `code` kept when sent; a notification for another URI is ignored); diagnostics are those of cobaltite-lsp, the same backend, messages and ranges as `cobaltite check` (no second run of `cobaltite check --json`), on the project settings nearest to the file; they are listed in the 问题 panel (`问题 N`; empty `没有问题。`), a click reveals line and column; markers are cleared when the file or place changes or the socket closes. `textDocument/definition` is the definition provider (F12 and Ctrl/Cmd+click): the answer is a list of locations; none does nothing; one in the same file reveals the line, in another file under the place root navigates `/code?place=<place>&path=<path relative to root>&line=<line+1>`, outside the root shows `定义在 <uri>:<line>。` and does not open it; several locations open a menu at the cursor (`N 处定义`) listing each mapped the same way, and choosing one does as one does; the menu is kept inside the window by its measured size (above the cursor line when it would overflow below, else its top clamped so the bottom stays inside, and its left clamped by its width); the provider returns no Monaco location so Monaco opens no peek of its own. `textDocument/hover` is the hover provider (the Markdown contents shown by Monaco). A server request (`workspace/configuration`, `client/registerCapability`, `window/workDoneProgress/create`, others) is answered null (`configuration`: `[]`). A close or error shows the banner `语言服务没有连接：<reason>` (the close reason the server sent, or `连接失败`); the text stays readable and edit-free, and the button 重试语言服务 closes the old socket (if any) and starts a new session (new socket, `initialize`, `didOpen` of the current file); on success the banner goes and diagnostics of the new session are shown, on failure the banner carries the new reason (C82). A non-COBOL file opens as plain text with no socket, no diagnostics and no graph programs; a masked file (`文件里有不能显示的词（已遮住）；语言服务和诊断不显示。`), a cut file (`文件太大，只显示前 2000 行（共 N 行）；语言服务没有连接。`), or a commit view opens no socket. The LSP's texts (hover, diagnostics, symbols) are shown unmasked as cobaltite-lsp sends them: the limit of 7.9 applies (a private word that stands only in a copybook or another program of the project can appear in them, C87).
- **CFG/DFD panel.** `流程图和数据流` asks the LSP `textDocument/documentSymbol` for the programs of the file: symbols of kind Module (top-level; a nested program is joined to its parent by `/`, giving `OUTER/INNER`). Without a live LSP: `流程图需要语言服务列出程序（cobaltite-lsp 没有连接）。`, no request. With a live LSP whose `textDocument/documentSymbol` has no Module symbol (for example a copybook): `这个文件里没有 COBOL 程序。`, no request (C86). A non-COBOL file or a commit view: `只有 COBOL 程序有流程图。`. Choosing a program asks `/api/code/graph?path=<path>&tree=<place>&program=<name>` (正在分析; errors in the panel with the server's words). Three tabs: 控制流 — each `BasicBlock` with its statements in order (`text`, line, clicking reveals the line) and its `FLOWS_TO` edges with their `case` and target block (paragraph grouping from `HAS_BLOCK` where there is one); 数据流 — `USES` edges (statement → item, `access`), and each `Definitions` with its item, the writes reaching it (`DEFINES_INTO`) and the reads (`REACHES`), lines clickable; 原始 JSON — the `nodes` and `edges` as formatted text. `more` shows the server's `notice`. No drawing of nodes; no new library.
- **Diff view (`view=diff`).** The button 查看差异 goes to `/code?view=diff&from=<commit>&to=<commit>`; without `from`/`to`, `from` is the commit of `main` and `to` the commit of the place (from `/api/code/places`), so on `main` they are equal. The two fields take a commit id, with a datalist of `/api/code/refs` (`name`, short, subject); a change edits the address. Equal: `两个提交相同，没有差异。`. Otherwise `/api/code/diff?from=&to=` lists the files with 新增/修改/删除/改名, `+n`/`−n`, and `改动很多，只显示前 500 个文件。` when `more`; `path` in the address selects one. For the selected file the page asks `/api/file?path=<path>&rev=<from>` and `?path=<path>&rev=<to>` (the left side uses `was` for a renamed file); an added file asks only the right side (left empty), a deleted file asks only the left side (right empty). Both sides whole (`text` not null and `more` false): `monaco.editor.createDiffEditor` read only (original left, modified right, language from `language.ts`, same theme), with the notice `含有不能显示的词，显示遮住后的内容。` when either side's answer has `masked: true`; a masked whole side stays in the diff editor and does not fall back to the unified diff. A side whose `/api/file` answer has `binary: true`: the page shows `不是文本文件。` and no editor, and asks no `/api/code/diff`. A side cut (`more: true`) or with `text == null` and not binary (for example a manual note): the page asks `/api/code/diff?from=&to=&path=<entry.path>` and shows the unified `diff` in a read-only Monaco editor as plain text, with `差异太大，只显示前 512 KB。` when `more`, `没有差异。` when `diff` is empty, or the refusal's message. A path whose content is the same in both commits is not among `files`: choosing it is not possible from the list, and the API answers 404 `这两个提交之间没有改这个文件。` (7.9, C32). No language service, graph or comment in the diff view; uncommitted changes are not compared in this slice (commits and branch tips only).
- **Comment on a line.** In the read view of a place, when the item is known (`of` in the address, or the place's issue; the head is read with `useIssue(issueOf(of))` as on a task page), the button 评论这一行 opens a composer under the editor for the cursor line: `评论 <path>:<line>`, a text field, 发送 and 取消. The composer is that of `comments.tsx` (`MentionArea`, `useChoices`, `written`; `@` names work). Sending posts a comment through the existing change API (`POST /api/items/<of>/comments`, `{text: "<path>:<line> " + written(words)}`, with `X-PM-Request` and `Idempotency-Key`, the same key on a retry): the permission and rules of 4.3 and 2.4 apply unchanged. On success the composer closes and shows `在 <of> 的评论里` linking to the issue or task page; a refusal shows its message. Without an item the button is grey with the reason `从事项或工作树的代码画面可以评论`; while `head.mode` is not `service` it is grey with `READ_ONLY` (`现在以台账文件为准，切换后可用`) as on the comment forms. The comment is an ordinary comment of the item: it is on its page and in the chat of the board (16.2, once that design is joined); its first word `<path>:<line>` is a link by `/api/resolve` (7.8) and opens the code screen at that line in the texts of `web/src/links.tsx`.
- **Links.** In `linkTo` of `web/src/links.tsx`, a file target whose path ends in one of the six COBOL extensions of `web/src/code/language.ts` (`.cbl`, `.cob`, `.cobol`, `.pco`, `.cpy`, `.copy`) and whose `where` is `main`, `disk`, `branch` or `worktree` (a file of the repository; `log` and `reference` stay `/file`) leads to `/code` with `path`, `line` (line or line-last_line), `of` when the target has one, `rev` (a commit target: `where` `branch`), or without `rev`, `place` (the target's `tree` when it has one, else `main`); every other file target stays `/file`. `web/src/names.ts` `ENDS` adds `cobol|copy`, so a word `x.cobol` or `x.copy` is a candidate and is asked at `/api/resolve` as the four existing extensions are (C77). Several targets offer the same links. On `/file`, the head gets `在代码画面打开` only when the answer is a file of the repository (`where` `main`, `disk`, `working`, `branch` or `worktree`; not `log` or `reference`): for `where` `branch` it carries `path`, `line`, `of`, `rev=<file.rev>` (the commit of the answer's branch) and no `place`; otherwise `path`, `line`, `of`, and `place` = the `tree` of the /file address when it was given, else `main` (for `where` `worktree` reached through `of` with no `tree`, no `place` but the `of`, so `/code` picks the worktree of the issue). `/api/resolve` and its answers are unchanged; tests of `links.test.tsx` with `.rs` files keep `/file`; a COBOL one goes `/code`.
- **No login change.** Every new read address answers without a token; `POST`, `PUT`, `PATCH`, `DELETE` on them is 404 `There is no <method> <path>.` by the `/api` default; `/api/lsp` checks Host and Origin (7.9). The one write of the screen is the comment through the existing route and rules.

**Tests.** Rust: `core/tests/code.rs` (places, tree, working-tree file, refs, diff with the rename pathspec and a path beyond the 500 cap, graph with a fake `cobaltite` script, caps, masking, timeout through a helper timeout of 1 s, manual `masked`) and `server/tests/code.rs` (each address, missing and unknown query fields, order of checks, exact words, graph at most two at once); `core/tests/leads.rs` updated only for `tree=` now taking tracked files, the `masked` field on every answer and the unknown-place words. `server/tests/lsp.rs` starts the app on an ephemeral port and talks to `/api/lsp` with `awc` (its WebSocket client is built in, no feature), with a fake `--lsp` script that echoes JSON-RPC and writes a marker file to prove no spawn before a refusal: Origin/Host/place refusals, missing `place`, relay both ways (text unchanged, C87), cap 4 with close 1013, missing binary 1011, child exit, client close kills the child, bad frames, two sessions. Web: `web/src/test/cobol.test.ts` (Monaco `editor.tokenize` in jsdom, log measured), `names.test.ts` (six COBOL extensions are candidates), `lsp.test.ts` (fake WebSocket and fake monaco adapter, several definitions, retry), `graph.test.ts` (block and data-flow grouping), `code.test.tsx` (page with the editor module mocked: places and its refusal, tree and its refusal keeping the tree, file, refusal, masked/big, non-COBOL opens no socket, place switch, `of`, problems, graph (no live LSP, live LSP without a program, non-COBOL), diff (whole, masked whole, binary, cut), commit view, retry, several definitions, comment, links), `links.test.tsx` updated for COBOL and the `/file` button, `web/e2e/code.spec.ts` against `dev/trial.py` extended with the code fixture (places `main` and one worktree `t0001`, tree, file with `tree`, refs, diff, graph; no WebSocket, so the banner is asserted): menu, no editor chunk until a file opens, read-only COBOL editor, line highlight, masked/big notes, place switch, diff (list, Monaco diff, unified fallback), graph panel, line comment on the issue page, banner. Build: `npm run build` passes `tsc` and writes the separate chunk; `code.spec.ts` reads `web/dist/assets` and checks the largest `editor-*.js` (>3 MB), the worker, and that the entry chunk has no `MonacoEnvironment`; the R12 test of 9.13 stays green.

**Cases.** Rows `C1` to `C87` of `selfcheck/T1445-cases.tsv` (repeated here; each names the test of T1445-3).

| # | Case | Expected | Test (T1445-3) |
| --- | --- | --- | --- |
| C1 | /api/code/places with main and two worktrees (one on branch t0001 of T0001, one detached) | main first: id main, kind main, label main, root = repository abs path, branch main, commit 40 hex, issue null; worktrees sorted by label (byte order) with id = label = folder name, root, branch (null when detached), commit 40 hex, issue T0001 matched by issue.worktree basename or branch; main checkout not listed twice | core/tests/code.rs::places_main_and_worktrees; server/tests/code.rs::places |
| C2 | /api/code/places with no worktrees | one place main; 200; no error | core/tests/code.rs::places_without_worktrees |
| C3 | /api/code/places: an issue whose worktree field is ../koopa-rs-t0001; and an issue whose worktree is empty but branch t0002 | issue T0001 on the worktree koopa-rs-t0001; T0002 on the worktree of branch t0002; a worktree matched by neither has issue null | core/tests/code.rs::places_issue_of_worktree |
| C4 | /api/code/places query with unknown parameter; POST /api/code/places | 400 bad_request The request is not well formed: ...; POST 404 not_found There is no POST /api/code/places. | server/tests/code.rs::places_refusals |
| C5 | /api/code/tree?place=main (root) | 200; entries one segment each, dirs first then files, each by name byte order; dir kind dir for any prefix of a listed path; file kind file; .claude and .gitignore listed; .git, target/, node_modules/, dist/ (ignored) absent | core/tests/code.rs::tree_main_root; server/tests/code.rs::tree |
| C6 | /api/code/tree?place=main&dir=tools/pm | entries include core (dir, path tools/pm/core) and DESIGN.md (file, path tools/pm/DESIGN.md); no other segment | core/tests/code.rs::tree_dir |
| C7 | /api/code/tree: ignored file, secret names (.env, key.pem, id_rsa, private-words.txt), symlink to a file outside the place, tracked file deleted on disk, untracked non-ignored file | ignored/secret/symlink/deleted absent; untracked non-ignored present; tracked unmodified, modified and untracked files present | core/tests/code.rs::tree_lists_real_files_only |
| C8 | /api/code/tree?place=koopa-rs-t0001 (worktree: one tracked unchanged, one modified, one untracked, one deleted on disk) | tracked unchanged, modified and untracked listed; deleted-on-disk absent; paths are worktree-relative | core/tests/code.rs::tree_worktree |
| C9 | /api/code/tree?place=nope | 404 not_found '没有这个位置：nope。' | server/tests/code.rs::tree_refusals |
| C10 | /api/code/tree?place=main&dir= one of: .., tools/../x, /tools, tools//pm, tools/pm/, a%00b | 400 bad_request 'dir 只能是位置里的路径。' | server/tests/code.rs::tree_refusals |
| C11 | /api/code/tree?place=main&dir=tools/pm/DESIGN.md (a file); dir=no/such/dir | 404 not_found '没有这个目录。' | server/tests/code.rs::tree_refusals |
| C12 | order: place=nope&dir=../x -> place error; unknown query parameter; wrong Host; dir valid but place unknown | 404 '没有这个位置：nope。' (place before dir); 400 The request is not well formed; 400 The service answers only to 127.0.0.1 and localhost.; answer per order table | server/tests/code.rs::tree_refusals_order |
| C13 | /api/file?path=tools/pm/DESIGN.md&tree=main (tracked, unmodified on disk) | 200; where working (screen label main 里的文件（磁盘上的内容）, C59); text = file on disk; masked false; from 1; lines; change last commit on main of that path | server/tests/code.rs::file_in_place; core/tests/code.rs::file_working |
| C14 | /api/file?path=<tracked file modified on disk>&tree=main | text = disk content (not the main commit version); where working; masked false | core/tests/code.rs::file_working |
| C15 | /api/file?path=<tracked unchanged file>&tree=koopa-rs-t0001 (worktree) | 200 where worktree text = disk content; today 404 工作树里没有这个文件...; the widened case; existing leads.rs case for uncommitted file still worktree | core/tests/code.rs::file_worktree; core/tests/leads.rs::what_only_the_branch_of_the_issue_has; core/tests/leads.rs::what_the_branch_has_instead_stands_first |
| C16 | /api/file?path=<modified tracked>&tree=<worktree>; untracked non-ignored file; deleted-on-disk tracked file; ignored file; .git path | first two 200 where worktree text disk; deleted/ignored/.git 404 '没有这个文件。' | core/tests/code.rs::file_worktree |
| C17 | /api/file?path=.env&tree=main; key.pem; id_rsa; tools/pm/private-words.txt | 404 '没有这个文件。' in every place; names never in any tree listing | core/tests/code.rs::secrets_never_shown |
| C18 | /api/file?path= one of ../x, a/../b, /etc/passwd, a%00b, a symlink leaving the place; tree=main or worktree | 404 '没有这个文件。' | core/tests/code.rs::paths_not_opened_as_asked |
| C19 | /api/file?path=tools/pm/DESIGN.md&tree=nope | 404 '没有这个位置：nope。' (the old worktree-missing words change; existing leads.rs updated); path=../x&tree=nope gives 404 '没有这个文件。' first (path checked before place, as today) | core/tests/code.rs::file_unknown_place |
| C20 | /api/file?path=tools/pm/DESIGN.md&tree=<main checkout folder name> | 200 where working text disk (alias of main) | core/tests/code.rs::file_working_alias |
| C21 | /api/file?path=<file with a private word>&tree=main and tree=<worktree> | 200 text with the word as ▇▇▇; masked true; the word appears nowhere in the answer; for both places | core/tests/code.rs::masked_flag; server/tests/code.rs::file_masked |
| C22 | /api/file?path=<binary>&tree=main; <Shift_JIS text>&tree=main; <UTF-8 text>&tree=main | binary: text null binary true note 不是文本文件。 masked false; Shift_JIS: decoded text, note 不是 UTF-8，按 Shift_JIS 显示。, masked false; UTF-8: no note, masked false | core/tests/code.rs::file_notes |
| C23 | /api/file?path=<file of 2500 lines>&tree=main&from=1; from=2001; <file >512KB>&tree=main | first: text 2000 lines, to 2000, more true, lines 2500; second: from 2001 rest, more false; big file cut at 512KB with more true | core/tests/code.rs::file_parts |
| C24 | /api/file?path=X&rev=<sha>; rev=main; path=X&of=T0001; path=X on main and in the branch of T0001 with of=T0001; path=X (no params) | rev hex: where branch text of that commit; rev=main 400 rev is the number of a commit.; of: the existing places in today's order (logs/, ledger disk, main commit, manual note, then branch of of / its worktree); with of=T0001 a path on main comes from main (main is checked before the branch; existing fresh/later cases still branch/worktree because they are not on main); no params: main commit or ledger disk as today; existing core/tests/leads.rs unchanged (leads-today.log) | core/tests/code.rs::file_of_order; core/tests/leads.rs::files_are_shown_and_never_those_which_no_list_has; core/tests/leads.rs::what_only_the_branch_of_the_issue_has; core/tests/leads.rs::what_the_branch_has_instead_stands_first |
| C25 | /api/file?path=reference/<manual>&tree=main; and without tree | with tree: 404 '没有这个文件。' when reference/ is not in the listing; without tree: 200 text null where reference note 厂商手册不在公开仓库里... masked false (the early return of show.rs:55-60 includes masked) | core/tests/code.rs::manual_in_place |
| C26 | /api/file?path=.env (no tree); unknown query parameter | as today 404 没有这个文件。; 400 The request is not well formed | core/tests/leads.rs::files_are_shown_and_never_those_which_no_list_has; server/tests/code.rs::file_refusals |
| C27 | /api/code/refs on a repository with branches main, t0001 (newer), old; a branch subject with a private word | refs sorted committerdate desc then name; fields name, commit 40 hex, short 10 lowercase hex, at unix, subject; main included; private word masked in subject; no detached-only commit listed | core/tests/code.rs::refs |
| C28 | /api/code/diff?from=<A>&to=<B> with added, changed, deleted, renamed files | 200 from/to {id 40 hex, short first 10 hex, at unix committer date, subject first message line masked}; files [{path, was, change, added, deleted}] in git order; change words added/changed/deleted/renamed; more false; private word in subject masked; without path the answer has neither path nor diff | core/tests/code.rs::diff_list; server/tests/code.rs::refs_and_diff |
| C29 | /api/code/diff?from=<A>&to=<A> | 200 files []; from = to headers; more false | core/tests/code.rs::diff_same |
| C30 | /api/code/diff?from=<merge parent>&to=<merge commit> | 200 files of the two-tree diff against that parent (not a combined diff) | core/tests/code.rs::diff_merge |
| C31 | /api/code/diff?from=<A>&to=<B>&path=<changed text file> | 200 with path = matched entry's path (new name) and diff unified text of that file: git --literal-pathspecs diff-tree -r -M -p --no-commit-id --no-ext-diff --no-textconv <from> <to> -- <entry.path> <entry.was> (both names when renamed); private words masked in diff; at most 512 KB with more true when cut | core/tests/code.rs::diff_text |
| C32 | diff with path not changed between A and B; path = old name of a renamed file; path = new name of a renamed file | unchanged 404 not_found '这两个提交之间没有改这个文件。'; old or new name of a renamed file returns that file's diff (pathspec carries both names; trial in selfcheck/T1445-logs/rename-pathspec.log) with answer path = new name | core/tests/code.rs::diff_path_match |
| C33 | diff invalid from/to: from=main, to=zzzz (not hex); from=abcdef1 (unknown); path=../x with bad to | 400 bad_request 'from is the number of a commit.' (first); 404 not_found '没有这个提交。'; to checked after from; path checked after both commits | server/tests/code.rs::diff_refusals |
| C34 | diff path invalid or secret: ../x, /etc/passwd, a%00b, .env | 404 '没有这个文件。' (404, not the not-changed message) | server/tests/code.rs::diff_refusals |
| C35 | diff where .env changed and a key file was renamed to a non-secret name (certs/key.pem -> certs/moved.txt); with path=.env; path=certs/key.pem; path=certs/moved.txt; another file whose diff text names .env | files list leaves out every entry whose path or was is_secret (before the 500 cap: .env in the 501-file commit; the key file renamed); path=.env 404 '没有这个文件。'; path=certs/key.pem 404 '没有这个文件。'; path=certs/moved.txt 404 '这两个提交之间没有改这个文件。'; mask_diff masks private words and keys only - a secret file name inside another file's diff text is not masked by is_secret and the text is not scanned for secret paths | core/tests/code.rs::diff_text; core/tests/code.rs::diff_path_match; core/tests/code.rs::diff_many_files |
| C36 | diff with 501 changed files | files first 500 entries, more true; screen notice 改动很多，只显示前 500 个文件。; the 501st is still reachable by path (C78) | core/tests/code.rs::diff_many_files |
| C37 | diff with path = binary file changed; binary whose content is the same at from and to | changed binary: /api/code/diff?path= returns git's text 'Binary files a/<path> and b/<path> differ' with more false; the screen sees the side's /api/file answer binary true and shows 不是文本文件。 with no editor and no /api/code/diff request; binary with the same blob at from and to is not a changed entry: 404 '这两个提交之间没有改这个文件。' (C32) | core/tests/code.rs::diff_binary; web/src/test/code.test.tsx::diff view: defaults, equal, list, whole diff, masked, binary, cut, empty, invalid |
| C38 | diff missing from/to; unknown query param; short sha of 4 and 40 hex; ambiguous short sha | missing field 400 The request is not well formed (question(), missing field from/to) before any commit check; unknown query 400; 4..40 hex resolves to full commit; a short that fits several commits 404 '没有这个提交。' | core/tests/code.rs::diff_ids; server/tests/code.rs::diff_refusals |
| C39 | /api/code/graph with a fake cobaltite script that writes a small graph.ndjson | 200; script got argv analyze --project <project-root> --program <NAME> --compress none --jobs 1 -o <out> as separate arguments (--program then <NAME>, not --program=<NAME>); cwd = place root; answer path and place echo the query, program = the asked name, project = absolute project root; nodes and edges arrays = graph lines; counts; more false; notice null; temp out folder beside the database removed after | core/tests/code.rs::graph_runs; server/tests/code.rs::graph |
| C40 | graph project root: file folder has cobaltite.toml; ancestor has one; nested both; none | nearest cobaltite.toml folder up to the place root; when none, the file's own folder; passed as --project absolute path; answer project is that absolute path | core/tests/code.rs::graph_project |
| C41 | graph program name: PAYROLL; OUTER/INNER; name@unit; names with space, - _ # $ % . @ ~ /, ; ( ) ' " and non-ASCII | all accepted by the check (1 to 200 characters, no character below U+0020 or U+007F, not beginning with -; every other character allowed) and passed unchanged as --program <name>; answer program is the asked name; empty, control character (newline, tab, NUL), leading -, length 201 -> 400 'program 只能是 PROGRAM-ID。' | server/tests/code.rs::graph_program |
| C42 | graph order: place=nope&program=-bad; path=../x; path missing; path secret; program=-bad | 404 place first; 404 '没有这个文件。' for path before program; missing path/tree/program -> 400 The request is not well formed (question(), C85) before place; 400 'program 只能是 PROGRAM-ID。' only after place and path pass | server/tests/code.rs::graph_order |
| C43 | graph with --cobaltite pointing at a missing program | 500 internal '没有运行 cobaltite：找不到 <path>（启动 pm-server 时用 --cobaltite 指定路径）。' | core/tests/code.rs::graph_missing_tool; server/tests/code.rs::graph |
| C44 | graph fake cobaltite exits 1 with stderr 'a unit has PROGRAM-ID X in two files'; exits 1 with empty stderr | 400 bad_request 'cobaltite analyze 失败：a unit has PROGRAM-ID X in two files'; empty stderr 'cobaltite analyze 失败（退出码 1）。' (first line max 300 chars) | core/tests/code.rs::graph_refused |
| C45 | graph helper with timeout 1 s and a sleeping fake cobaltite | times out after the configured 1 s: kills child and returns error 'cobaltite analyze 超时（1 秒）。' (message prints the configured whole seconds; HTTP gives 60 -> 'cobaltite analyze 超时（60 秒）。') | core/tests/code.rs::graph_timeout |
| C46 | graph analyze exits 0 without graph.ndjson; with one non-JSON line | 500 internal 'cobaltite analyze 没有给出图。' | core/tests/code.rs::graph_no_graph |
| C47 | graph with more than 5000 nodes, 20000 edges or 4 MiB of JSON | nodes/edges cut at the limits; counts are the full numbers; more true; notice '图太大，只显示前 5000 个顶点和 20000 个边。' | core/tests/code.rs::graph_caps |
| C48 | graph statement text with a private word; success and failure | private word is ▇▇▇ in every string of the answer; out folder (paths.database.with_file_name("graphs") beside the database) removed on success and on failure; .cobaltite-analyze/names.json may remain in project (documented) | core/tests/code.rs::graph_masked |
| C49 | /api/code/graph with two slow fake cobaltite runs at once, then a third | at most 2 run at once; the third waits for a slot; all three answer | server/tests/code.rs::graph_two_at_once |
| C50 | /api/lsp wrong Host; unknown place; missing/foreign/different-port Origin | wrong Host 400 bad_request The service answers only to 127.0.0.1 and localhost.; unknown place 404 '没有这个位置：nope。' before Origin; Origin missing or other 403 not_allowed 'The language service answers only to the page of this service.'; fake lsp marker file not created (no spawn) | server/tests/lsp.rs::lsp_refusals |
| C51 | /api/lsp valid Origin http://127.0.0.1:8766 (Host 127.0.0.1:8766) and http://localhost:8766 (Host localhost:8766); main and worktree places | upgrade 101; fake lsp spawned with --stdio, cwd = place root; text frames JSON <-> Content-Length frames relayed both ways; initialize and publishDiagnostics answer and notification arrive | server/tests/lsp.rs::lsp_relays |
| C52 | /api/lsp 5 connections at once | first 4 open; 5th upgrades then closes 1013 with reason '语言服务已满（最多 4 个连接），稍后再试。'; closing one lets a new one open | server/tests/lsp.rs::lsp_full |
| C53 | /api/lsp with --lsp pointing at a missing program | upgrade then close 1011 reason '语言服务没有启动：找不到 <path>（启动 pm-server 时用 --lsp 指定路径）。' | server/tests/lsp.rs::lsp_missing |
| C54 | /api/lsp child exits by itself; client closes the socket | child exit: close 1011 '语言服务退出了。'; client close: child killed and reaped (pid gone), session slot freed | server/tests/lsp.rs::lsp_ends |
| C55 | /api/lsp child sends bad Content-Length / header > 8 KiB / body > 8 MiB; client sends a binary frame; a text message that is not JSON; a text message > 8 MiB | close 1011 '语言服务器的消息不对。' and child killed; binary 1003; non-JSON 1008 '消息不是 JSON。'; >8 MiB close 1009 '消息太大。' | server/tests/lsp.rs::lsp_bad_frames |
| C56 | two /api/lsp connections (one main, one worktree) while a GET /api/code/tree is asked | two children with their own roots; closing one leaves the other; GET answers meanwhile | server/tests/lsp.rs::lsp_two_sessions |
| C57 | menu and route /code: no path | menu has 代码 linking /code; /code address checks places; main selected; tree root shown; hint 在左边选一个文件; no editor chunk request until a file opens | web/e2e/code.spec.ts::code_opens_with_tree: menu and route, place main, tree root, no editor chunk yet; web/src/test/code.test.tsx::linesOf and menu and route |
| C58 | npm run build dist files | editor-*.js ~3.29 MB (Vite 3,285.45 kB, 839.60 kB gzip) separate chunk; editor.worker-*.js ~341 KB; index-*.js entry has no Monaco code; page chunk small; no ts/css/html/json worker chunks; first file open requests the editor chunk once | web/e2e/code.spec.ts::bundle_is_lazy: the Monaco chunk is separate and loaded only on the first file; selfcheck/T1445-logs/web-build.log |
| C59 | open a COBOL file from the tree | address gets path; GET /api/file?path=..&tree=main; where working label main 里的文件（磁盘上的内容）; Monaco read-only (readOnly true, aria-label path), line numbers, folding, content visible; theme vs/vs-dark follows Mantine; chunk loaded once | web/e2e/code.spec.ts::open_cobol: address, where, read-only editor, theme follows the colour scheme; web/src/test/code.test.tsx::open a COBOL file from the tree: where label, read-only editor, path in the address |
| C60 | /code?path=..&line=42 and line=120-130 | line 42 (or range) highlighted and scrolled into view; linesOf gives (42,42) and (120,130), null for -1 and x | web/e2e/code.spec.ts::line_highlight: the given line is marked; web/src/test/code.test.tsx::a line in the address highlights and reveals it |
| C61 | masked file; file with more than 2000 lines; binary; reference manual (text null) | masked: text shown masked, note 文件里有不能显示的词（已遮住）；语言服务和诊断不显示。, no /api/lsp request; truncated: first 2000 lines + note 文件太大，只显示前 2000 行（共 N 行）；语言服务没有连接。, no /api/lsp; binary/manual: note only, no editor, no /api/lsp | web/src/test/code.test.tsx::masked, big, binary and manual files open no socket; web/e2e/code.spec.ts::masked_and_big: the notes and no socket |
| C62 | /api/file refusal (404 没有这个文件。) on opening | alert role=alert with the server words; no editor; no /api/lsp | web/src/test/code.test.tsx::file refusal shows an alert with no editor and no socket |
| C63 | place select: switch from main to a worktree, then open a file | address place=<worktree>; tree reloads for the place; file fetched with tree=<worktree>; where worktree label 工作树里的文件（磁盘上的内容）; of shown from place.issue; main place has no of | web/e2e/code.spec.ts::switch_place: a worktree and its issue; web/src/test/code.test.tsx::place select switches to a worktree and shows its issue |
| C64 | /code?of=T0001-2 with no place | place = worktree whose issue is T0001 when one is in places, else main; comment item = of | web/src/test/code.test.tsx::of chooses the worktree of its issue when no place is in the address |
| C65 | COBOL tokenizer unit: sample lines | keyword, identifier, string, number, comment after *>, fixed-format comment * or / in column 7 when cols 1-6 are digits or spaces, free-format * in an expression not a comment; language id cobol for .cbl .cob .cobol .pco .cpy .copy case-insensitive from language.ts, plaintext for others | web/src/test/cobol.test.ts::keywords, identifiers, strings and numbers; web/src/test/cobol.test.ts::comment from *> anywhere; web/src/test/cobol.test.ts::fixed-format comment at column 7 when columns 1 to 6 are digits or spaces; web/src/test/cobol.test.ts::free-format * in an expression is an operator, not a comment; web/src/test/cobol.test.ts::strings with doubled quotes and both quote signs; web/src/test/cobol.test.ts::the six extensions are cobol, case-insensitive; others are plaintext |
| C66 | LSP client unit with fake WebSocket and fake monaco adapter | initialize params rootUri null, workspaceFolders null, capabilities without watched files; didOpen uri file://<root>/<path>, languageId cobol, version 1, text; didClose old on switch; publishDiagnostics -> markers owner cobaltite with severity/range/code/source/message; definition/hover responses mapped; server request answered null; close clears markers | web/src/test/lsp.test.ts::initialize, initialized and didOpen/didClose on switch; web/src/test/lsp.test.ts::the same file with another text after a refresh sends didClose then didOpen; the same text sends nothing; web/src/test/lsp.test.ts::publishDiagnostics becomes cobaltite markers; other URIs are ignored; web/src/test/lsp.test.ts::definition, hover and documentSymbol requests; web/src/test/lsp.test.ts::server requests are answered null, configuration as []; web/src/test/lsp.test.ts::a close or error clears markers and gives the reason; manual close gives no banner; web/src/test/lsp.test.ts::file URIs |
| C67 | LSP banner and definition navigation: lsp closed/missing reason; definition in same file, in another file under the place root, outside the root | banner 语言服务没有连接：<reason>; editor still read-only usable; same file reveals line; other file navigates /code?place=<place>&path=<rel>&line=<n>; outside root alert 定义在 <uri>:<line>。 | web/src/test/code.test.tsx::LSP banner, retry, diagnostics panel and definition navigation; web/src/test/code.test.tsx::one definition outside the root shows an alert; web/src/test/code.test.tsx::one definition in another file keeps the address of the new file only |
| C68 | diagnostics panel: error, warning, info, hint; none; file switch | list severity labels 错误/警告/信息/提示 with line:column and message; count in tab; click reveals; empty 没有问题。; cleared on file switch | web/src/test/code.test.tsx::problems: empty text 没有问题。, severity labels, click reveals, cleared on COBOL file switch (C68); web/src/test/lsp.test.ts::publishDiagnostics becomes cobaltite markers; other URIs are ignored |
| C69 | graph panel: LSP documentSymbol gives programs (top-level and nested), two programs; no LSP; non-COBOL file | programs listed (nested as OUTER/INNER); select requests /api/code/graph?path=..&tree=..&program=..; 控制流 blocks group statements in order with verb/text/line and FLOWS_TO case edges; 数据流 lists USES and Definitions with DEFINES_INTO/REACHES; 原始 JSON shows nodes and edges; click moves editor to line; more notice shown; error shown; no LSP message 流程图需要语言服务列出程序（cobaltite-lsp 没有连接）。; non-COBOL message 只有 COBOL 程序有流程图。 | web/src/test/graph.test.ts::programs are the Module symbols; nested programs are joined with /; web/src/test/graph.test.ts::control flow groups blocks by paragraph with its statements in order and FLOWS_TO cases; web/src/test/graph.test.ts::data flow lists USES edges and Definitions with writes and reads; web/src/test/code.test.tsx::graph panel: programs from documentSymbol, control flow, data flow, raw JSON, line click and notice; web/src/test/code.test.tsx::graph panel: no live LSP, live LSP without a program, and a refusal; web/e2e/code.spec.ts::graph: no language service in the trial, and the banner |
| C70 | diff view /code?view=diff&from=&to=&path=: defaults, equal commits, file list, select file | from/to inputs with datalist of refs; defaults from main to place commit; equal -> 两个提交相同，没有差异。; list statuses 新增/修改/删除/改名 + +/− and more notice 改动很多，只显示前 500 个文件。; select text file -> /api/file?rev=from (was for renamed) and rev=to -> read-only Monaco diff (added/deleted one empty side, only the present side asked); both whole and either masked true -> diff editor with notice 含有不能显示的词，显示遮住后的内容。 (no fallback); a side binary true -> 不是文本文件。 no editor and no /api/code/diff; a side cut (more true) or text null not binary -> unified diff /api/code/diff?from&to&path in read-only editor with 差异太大，只显示前 512 KB。 when more, 没有差异。 when empty, refusal message; invalid sha alert; no LSP/graph/comment in diff | web/src/test/code.test.tsx::diff view: defaults, equal, list, whole diff, masked, binary, cut, empty, invalid; web/src/test/code.test.tsx::diff view on a worktree defaults to the main commit and the place commit; web/src/test/code.test.tsx::the diff button opens the diff view from the main commit to the place commit; web/e2e/code.spec.ts::diff: equal commits, list, Monaco diff, unified fallback |
| C71 | comment on a line: no of on main; worktree with issue or of; mirror mode; refusal | no of: button grey with reason 从事项或工作树的代码画面可以评论; enabled with of and head.mode service; label 评论 <path>:<line> at the cursor line; send POST /api/items/<of>/comments text '<path>:<line> <text>' with X-PM-Request and Idempotency-Key (same on retry); success shows link 在 <of> 的评论里; refusal message shown; mirror shows READ_ONLY and disabled | web/src/test/code.test.tsx::comment on a line: no item, worktree issue, send, success link, retry same key, mirror mode; web/src/test/code.test.tsx::commit view allows a line comment only when the item is given with of; web/e2e/code.spec.ts::comment: a line comment on the issue page |
| C72 | links in texts: COBOL target vs other target; where log/reference; multiple targets; /file header; comment with path:line | COBOL (.cbl .cob .cobol .pco .cpy .copy) targets of where main/disk/branch/worktree link to /code?path=..&line=.. (+of, +rev for branch or +place from tree else main); targets in log or reference and other extensions stay /file; /file has 在代码画面打开 only for where main/disk/working/branch/worktree (never log/reference): branch carries rev=<file.rev> from the answer and no place; others path, line, of, place (tree from address else main; worktree via of without tree carries of only); /api/resolve answer unchanged; comment text path:line renders as /code link in issue page and markdown | web/src/test/links.test.tsx::what a text names is a link, also in inline code; what names nothing and fenced code stay as they are; web/src/test/links.test.tsx::the words of a page are asked for together, with the issue in which they stand; web/src/test/links.test.tsx::several files of one name are offered; web/src/test/links.test.tsx::the same file on main and in the branch of the issue: each says where it is; web/src/test/links.test.tsx::of several logs that of the issue is meant; web/src/test/links.test.tsx::a file is shown with its line numbers, and the named lines are marked; web/src/test/links.test.tsx::the /file head opens the code screen only for files of the repository; web/src/test/links.test.tsx::a log or a manual has no button to the code screen; web/src/test/links.test.tsx::a file which is not there says so; web/src/test/links.test.tsx::lines and diffs |
| C73 | dev config and build: vite proxy ws, chunkSizeWarningLimit 4000, tsc, npm run build, R12 | vite dev proxies /api with ws; warning limit 4000 with comment naming measured chunk; tsc --noEmit passes; npm run build succeeds; dist manifest test of 9.13 R12 still green; install.sh and build.rs unchanged | web/e2e/code.spec.ts::bundle_is_lazy: the Monaco chunk is separate and loaded only on the first file; selfcheck/T1445-logs/web-build.log; none yet: R12 test of DESIGN 9.13 (server/tests/screens.rs) is not in the tree (T1432-2 not merged) |
| C74 | read-only and permissions: methods on /api/code/*, /api/lsp; user header; no new Code | all /api/code/* (places, tree, refs, diff, graph) are GET only: POST -> 404 There is no POST <path>.; POST /api/lsp -> 404; /api/file unchanged GET; no X-PM-Request needed for reading; /api/lsp Origin+Host only; no new Code in 4.3; no write/commit endpoint | server/tests/code.rs::methods; server/tests/lsp.rs::lsp_refusals |
| C75 | valid look-alikes that keep working: /api/file no params, rev, of; /api/commit; /api/resolve; /file screen; existing core leads tests | all unchanged and green; the only changes: file?tree accepts tracked files of a working tree and where working, masked field added on every answer, unknown place words; core/tests/leads.rs updated only for those | core/tests/leads.rs::each_form_of_a_word; core/tests/leads.rs::files_are_shown_and_never_those_which_no_list_has; core/tests/leads.rs::what_only_the_branch_of_the_issue_has; core/tests/leads.rs::a_commit_with_its_files_and_its_difference; server/tests/http.rs::the_words_of_a_text_lead_somewhere; web/src/test/links.test.tsx::a file is shown with its line numbers, and the named lines are marked; web/src/test/links.test.tsx::the /file head opens the code screen only for files of the repository |
| C76 | e2e trial.py fixture and screens without LSP | trial.py serves /api/code/places (main + worktree t0001), /tree, /file with tree, /refs, /diff, /graph; no /api/lsp -> banner; code.spec.ts goes tree -> open -> highlight -> line -> diff -> graph -> comment -> banner | web/e2e/code.spec.ts::code_opens_with_tree: menu and route, place main, tree root, no editor chunk yet; web/e2e/code.spec.ts::bundle_is_lazy: the Monaco chunk is separate and loaded only on the first file; web/e2e/code.spec.ts::open_cobol: address, where, read-only editor, theme follows the colour scheme; web/e2e/code.spec.ts::line_highlight: the given line is marked; web/e2e/code.spec.ts::masked_and_big: the notes and no socket; web/e2e/code.spec.ts::switch_place: a worktree and its issue; web/e2e/code.spec.ts::diff: equal commits, list, Monaco diff, unified fallback; web/e2e/code.spec.ts::graph: no language service in the trial, and the banner; web/e2e/code.spec.ts::comment: a line comment on the issue page |
| C77 | names.ts candidates and targets for the six COBOL extensions: a.cbl, b.cob, c.cobol, d.pco, e.cpy, f.copy; COBOL targets including .cobol/.copy in log or reference | all six words are candidates asked at /api/resolve (ENDS adds cobol\|copy); COBOL targets of repository places link to /code, targets in log or reference stay /file; non-COBOL targets stay /file | web/src/test/names.test.ts::the six COBOL extensions are candidates; web/src/test/cobol.test.ts::the six extensions are cobol, case-insensitive; others are plaintext; web/src/test/links.test.tsx::what a text names is a link, also in inline code; what names nothing and fenced code stay as they are |
| C78 | diff with 501 changed files, the 501st beyond the cap is z.cbl; path=z.cbl; path=<unchanged> | files has the first 500 entries and more true; path=z.cbl matches the full filtered list before the cap -> 200 with path z.cbl and its unified diff; path=<unchanged> -> 404 '这两个提交之间没有改这个文件。' | core/tests/code.rs::diff_path_beyond_cap; server/tests/code.rs::diff_beyond_cap |
| C79 | commit view: /code?path=<cobol>&rev=<commit> (from a branch link C72 or typed) | /api/file?path=..&rev=<commit> (no tree); crumb 提交 <short> 里的内容（只读） (short = 10-hex rev of the answer); no /api/lsp and no graph programs; comment only with of; 在阅读器里打开 goes to /file with rev and no tree; clicking another file in the tree keeps rev | web/src/test/code.test.tsx::commit view: rev in the address, crumb, no socket, no graph, /file link, tree keeps rev; web/src/test/code.test.tsx::commit view allows a line comment only when the item is given with of |
| C80 | /api/code/places refusal (500 or network error) on screen | role=alert above the tree with the server's words; select still offers main; tree asks /api/code/tree?place=main and works | web/src/test/code.test.tsx::places refusal keeps main and its tree working |
| C81 | /api/code/tree refusal (404 没有这个目录。 / 500) in the tree pane | role=alert in the tree pane with the server's words; opening another folder still asks and lists; editor unaffected | web/src/test/code.test.tsx::tree refusal shows an alert in the tree and the tree stays usable |
| C82 | LSP banner 重试语言服务: session closed or failed, then a working fake; and failure twice | 重试语言服务 closes the old socket and starts a new session (initialize and didOpen of the current file); on success the banner goes and diagnostics of the new session are shown; on failure the banner carries the new reason | web/src/test/code.test.tsx::LSP banner, retry, diagnostics panel and definition navigation; web/src/test/lsp.test.ts::a close or error clears markers and gives the reason; manual close gives no banner |
| C83 | open a non-COBOL file (.rs, .md) while a live LSP session exists | plaintext editor read-only; no /api/lsp request for it (socket of a COBOL file closed); no diagnostics; graph panel shows 只有 COBOL 程序有流程图。 | web/src/test/code.test.tsx::a non-COBOL file opens as plaintext with no socket, closing a COBOL session |
| C84 | definition returns several locations (ambiguous name, analysis.rs:247): two targets and one outside the root; also one target and none | menu at cursor (N 处定义) listing each mapped like a single one; choosing another file in the place navigates /code?place=<place>&path=<rel>&line=<n>; choosing outside shows alert 定义在 <uri>:<line>。; choosing in-file reveals; one location acts directly; none does nothing; the provider returns no Monaco location (no Monaco peek) | web/src/test/code.test.tsx::several definitions offer a menu; a location outside the place root is told and not opened; web/src/test/code.test.tsx::several definitions menu stays inside the window by its measured size; web/src/test/code.test.tsx::one definition outside the root shows an alert; web/src/test/code.test.tsx::one definition in another file keeps the address of the new file only; web/src/test/lsp.test.ts::definition, hover and documentSymbol requests |
| C85 | required query fields absent: /api/code/tree (no place), /api/code/graph (no path, no tree, no program, each), /api/code/diff (no from, no to), /api/lsp (no place), /api/file (no path); unknown field | each 400 bad_request The request is not well formed: ... from question() (serde missing field naming the field), before place, path, commit or Origin checks; no git command and no spawn; unknown query field same 400 | server/tests/code.rs::missing_fields; server/tests/lsp.rs::lsp_refusals; server/tests/http.rs::the_words_of_a_text_lead_somewhere |
| C86 | graph panel with a live LSP whose documentSymbol has no Module symbol (a copybook) | message 这个文件里没有 COBOL 程序。; no request to /api/code/graph; distinct from 流程图需要语言服务列出程序（cobaltite-lsp 没有连接）。 when no LSP | web/src/test/code.test.tsx::graph panel: no live LSP, live LSP without a program, and a refusal |
| C87 | LSP text privacy limit (P6): unmasked program copying a copybook that holds a private word; masked file | masked file opens no /api/lsp session (C61); an opened unmasked program shows hover/diagnostic/symbol strings as cobaltite-lsp sends them, unmasked (a private word only in the copybook can appear); the board's own answers (file, diff, graph) mask it; the bridge relays text unchanged (limit stated in 7.9/9.14, not masked) | server/tests/lsp.rs::lsp_relays; web/src/test/code.test.tsx::masked, big, binary and manual files open no socket |

### 9.15 Role badges beside member names

Purpose: a name alone does not tell what a member does (user, 2027-01-01: 从名字上看不出角色（不熟悉这四五十个化名）). Names stay, because they carry the person's history and links; beside every member name stands a badge with the role of `roles.toml`: its Chinese label and a colour. A legend on 成员 and 团队组成 shows the colours once for all roles, from the same component; the badge on a name and the legend chip of that role are identical. The daily-scrum and daily-kpt reports already write `名字（角色）` (the skills say so on `main`); no report changes here.

**The badge.** One new module `tools/pm/web/src/role-badge.tsx` holds `RoleBadge`, `toneOf`, `RoleLegend` and `nameAndRole`:

```html
<span class="role-badge tone-3" data-role="runtime-engineer"><i aria-hidden="true"></i>运行时工程师</span>
```

- `RoleBadge({ id, label }: { id: string; label?: string })` returns nothing when `id` is empty; the label is the text, and `id` when the label is empty or absent (a role the answer does not know still reads). The 6 px dot is `aria-hidden="true"`; the label is always text in the badge; no `title` (the comment calls tooltips optional, the text says it). `data-role` carries the id for tests only.
- The badge is a span, not a link. In `MemberName` it stands beside (outside) the `<Link>` to the member, so the link's accessible name stays the member's name (`getByRole("link", { name: "周牧" })`, and `findByText("@林舟")` in the mention test, stay true). Colour is never the only carrier: the role is written on every badge in the body's ink; light and dark differ only in the dot and the tint.
- 8 tones, colour-blind safe. 21 roles cannot have 21 colours that stay apart for a reader with a colour vision deficiency (and the palette of common screens does not); a badge therefore carries the label as text and the colour as a second cue. Six chromatic hues and black are those of the Okabe-Ito colour universal design palette (#0072B2, #E69F00, #009E73, #CC79A7, #56B4E9, #D55E00, #000000); the 8th is a neutral grey (#8B949E) instead of the palette's yellow, which is too pale on the white card. Dark values are lighter for the dark card (#242930):

| Tone | Light dot | Dark dot |
| --- | --- | --- |
| 0 | `#0072B2` | `#3B93E6` |
| 1 | `#E69F00` | `#F2AE3C` |
| 2 | `#009E73` | `#2FCB96` |
| 3 | `#CC79A7` | `#E08FBF` |
| 4 | `#56B4E9` | `#7CD0F7` |
| 5 | `#D55E00` | `#F07A44` |
| 6 | `#000000` | `#E6EDF3` |
| 7 | `#8B949E` | `#9AA5B8` |

- The tone follows from the role id by one stable hash, `toneOf(id)` = DJB2 mod 8 (seed 5381; `h = (h * 33 + id.charCodeAt(i)) >>> 0` over the id, then `h % 8`): the web keeps no second list of the roles (roles change in `roles.toml` only), a new role gets a tone with no edit, and a role's tone never changes between screens, reloads or when another role is added. Roles may share a tone; the label tells them apart. For the 21 roles of `roles.toml` today: pm 2, wbs-planner 6, dispatcher 4, process-coach 7, task-investigator 4, feasibility-checker 4, internal-designer 0, design-reviewer 5, runtime-engineer 3, grammar-engineer 6, java-engineer 1, procobol-engineer 7, web-engineer 5, rules-reviewer 6, test-reviewer 3, integration-designer 7, merge-tester 1, manual-researcher 4, docs-writer 0, ec2-runner 6, helper 5. All eight tones are in use.
- `nameAndRole(name, label?, id?)`: the text of a select option. `${name} · ${label}` when `label` is non-empty; else `${name} · ${id}` when a role id is given; else `name`. An empty or absent label therefore reads as the role id, as the badge does (C1, C12).
- CSS (`styles.css`): `:root` adds `--role-0: #0072B2; --role-1: #E69F00; --role-2: #009E73; --role-3: #CC79A7; --role-4: #56B4E9; --role-5: #D55E00; --role-6: #000000; --role-7: #8B949E;`, and `:root[data-mantine-color-scheme="dark"]` adds `--role-0: #3B93E6; --role-1: #F2AE3C; --role-2: #2FCB96; --role-3: #E08FBF; --role-4: #7CD0F7; --role-5: #F07A44; --role-6: #E6EDF3; --role-7: #9AA5B8;`. `.role-badge { display: inline-flex; align-items: center; gap: 4px; padding: 0 6px 0 5px; border-radius: 9px; border: 1px solid color-mix(in srgb, var(--role) 45%, var(--line)); background: color-mix(in srgb, var(--role) 12%, var(--card)); color: inherit; font-size: 11px; line-height: 17px; font-weight: 500; white-space: nowrap; flex: none; vertical-align: middle; }`, `.role-badge i { width: 6px; height: 6px; border-radius: 50%; background: var(--role); flex: none; }`, and `.role-badge.tone-0 { --role: var(--role-0); }` … `.tone-7`. The tint mixes with `--card` and the border with `--line`, which already change with the colour scheme; the text inherits the page ink, so contrast never rests on a hue. `.member-name { display: inline-flex; flex-wrap: wrap; align-items: center; gap: 4px; vertical-align: middle; max-width: 100%; min-width: 0; }`. A name and its badge wrap instead of running out of a narrow card: `.person { display: inline-flex; flex-wrap: wrap; align-items: center; gap: 6px; min-width: 0; white-space: normal; }` replaces the `white-space: nowrap` of `styles.css:94` (the badge itself stays `white-space: nowrap`), with `.person .live { flex: none; }`. `.foot` and `.now` already wrap.

**Where the label comes from.** Every answer of the service already names each role with its id and its label, from the role table loaded from `tools/pm/roles.toml` (T1417 2.7): `Member.role: Named {id,label}` and `People.roles` (`/api/people`, `/api/roles/<role>`); `Holder.role` and `Holder.role_label` (`/api/board`, `/api/backlog`, `/api/issues/<id>`; `api/src/board.rs:208`, `core/src/board.rs:801,830`); `Event.role: Named` (history); `/api/users` rows already carry `role_label` (`core/src/read.rs:422`; the web `User` type in `api/client.ts:67-70` gains `role_label?: string | null` beside `roleLabel?: string | null`). A badge takes the label from the pair next to the role id in the answer it comes from: `MemberName` and `teamOf` (`api/people.ts:80-83`, now `roleLabel: m.role.label`) from `/api/people`; `MoveDialog` 交给谁 from `/api/users`; the mention dropdown from `/api/people`. The web keeps no table from a role id to its label and no fallback to one: where the label is empty or absent the text is the role id (C1, C3). `useLabels().role(id)` (`ui.tsx:18-22`, from the `roles` of `/api/workflow`) stays only for the role list of a transition (`issue.tsx:224`) and state, type and role names of menus; it is not used by any badge, `MemberName`, `By`, `choicesOf`/`useChoices`, the mention dropdown, `Mention`, `MoveDialog` or the board filter.
- **The member's role, not the step role.** `MemberName` (`member.tsx:7-21`) finds the member through `useTeam()` by id or by name. `teamOf` (`api/people.ts:80-83`) gives each member `roleLabel: m.role.label`; `User` (`api/client.ts:67-70`) gains `roleLabel?: string | null`. Before T1422 the service reads a holder's role from `user.role` (`core/src/change.rs:1113-1118`, `assigned`, `u.role`; `core/src/board.rs:801`), the member's present role, so a holder role that differs from the member's role cannot come from the service then. Under T1422 (design 2.8 and C3 in the T1422 branch, `/home/demo/Workspaces/koopa-rs-t1422/tools/pm/DESIGN.md`, not in this tree) the role of a `Holder` is the step role of the assignment and can differ from the member's present role while an old assignment stays: the badge beside a member's name shows the member's present role (`Member.role`), also after T1422 lands. Only `RoleName` for a holder without a member (mirror mode) shows `holder.role_label`, which is already a role label with no name; it gets no badge. The member page task row keeps the step role remark of T1422 C15 (T1422 branch).
- **No API change.** `role_label` is already in `/api/users` and the board JSON; comments and logs carry `by` (id or name) and their role comes through `useTeam()`. No endpoint or Rust file changes. The web `User` type gains the two optional fields above; `tools/pm/web/dev/trial.py`, the e2e sample server, adds `role_label` to its `/api/users` answer from the sample roles, as the real server sends it.

**MemberName, By, Waits.**

- `MemberName({ id, at = "", className, link = true })`: finds the member through `useTeam()` by id or by name. Unknown word (also while `/api/people` is loading or failed, or a `for.user` of a system user such as `server` or `pool`, which is not a member) → `at + id`, plain text, no link, no badge. `human` → `at + 您`. A member → `<span className="member-name">` holding the `<Link>` (or a `<span>` when `link={false}`) with `className`, `{at}{name}` and `title={`${label}${active === 0 ? "，已离开" : ""}`}`, directly followed by the sibling `<RoleBadge id={user.role} label={user.roleLabel ?? undefined} />` with no whitespace between them (the h1 text is `周牧运行时工程师`); `label = user.roleLabel || user.role` is the title text and the badge shows the id when `roleLabel` is empty. A member always has a role: the API pair is `Member.role: Named` and `teamOf` maps `role: m.role.id`, so a member with a null role is not a reachable input (a stub with `role: null` throws in `teamOf`; `human` is handled before by `kind`) and there is no null-role branch. `className="who"` replaces the bare `<Link className="who">` of the member lists (`people.tsx:158,353`), so the class and the link target stay. No `useLabels().role` fallback.
- `By` (`member.tsx:23-28`): a member → `<MemberName id={by} />` only; the muted ` · {role.label}` span goes (the badge says it once). No member (old ledger word, role given) → `RoleName` as today.
- `Waits` (`ui.tsx`): one helper `waitsOf(flag)` answers what a flag waits for, for both readings. For each `f` of `flag.for` in order: `raw = f.item ?? f.words ?? f.user ?? (f.comment != null ? \`评论 ${f.comment} 的回答\` : null)`; when `raw == null` or `flag.reason?.includes(raw)` it is dropped (the reason already contains its raw value); else the entry is `{ kind: "user", id: f.user }` when `f.user != null` (item and words null), otherwise `{ kind: "text", text: raw }`.
  - `why(flag, nameOf?)` builds the string as today: the entries (a user entry as `nameOf(e.id)`, default the id unchanged; a text entry as its text) joined by `、` after `等 `, joined with `，` and `flag.reason`, or `未写原因`. `why(flag)` without a resolver is byte for byte today's string (`screens.test.tsx:74-75`).
  - `Waits({ flag })` renders the same entries as markup: `等 ` then the entries joined by `、` (a user entry as `<MemberName id={e.id} />`; a text entry as `<Names>{e.text}</Names>`), then `，` and `<Names>{flag.reason}</Names>` when there is a reason, or `未写原因` when there is neither. Item ids, words, comment numbers and the reason stay `<Names>` links as today (`ui.tsx:70`, `change.tsx:169`); only a `for.user` is drawn by `MemberName` (a member → name, link and badge; `human` → 您; `server`/`pool` or an unanswered team → the raw word, plain).
  - A `for.user` comes from the screen: `FlagDialog` 标记受阻 posts `POST /api/items/<item>/flag` `{ why, for }` (`change.tsx:175`, `api/change.ts:32`), and the server's `waits_on` (`core/src/change.rs:917-943`) first maps the word through `people::member` (`core/src/people.rs:393-398`: the short or role name of a `single` role that has an active member gives that member's id, any other word stays itself), then stores `user` = the word when a `user` row with that id has `kind` other than `old` — a member id, a single-role short or name (`pm`, `wbs`/`wbs-planner`, `dispatcher`, `coach`/`process-coach`) resolved to that role's active member, `human`, or the system ids `server` and `pool` (`core/src/store.rs:379-383`) — and stores `words` for any other word (a member's display name, an old member's id, an unknown word). There is no `pm flag` command. What `Waits` shows for a `for.user`: a member id in the team → `<MemberName>` (link to the member page + badge of the member's present role; title with the label and 已离开 when retired); `human` → `您` (plain, no link, no badge; the title says `等 您`); `server` or `pool` (system ids, not members: `/api/people` carries only `kind = 'agent'`, `core/src/members.rs:38`), or `/api/people` loading or failed → the raw word (`等 server`, `等 zhou-mu`; no link, no badge). A member's display name or any other word typed into 等什么 is stored as `words` and renders as plain words through `<Names>`, no badge.
  - `Blocked` (`ui.tsx:67-71`) renders `⚑ 受阻` and, when not `short`, a space and `<Waits flag={flag} />`; its `title` is `why(flag, nameOf)` with `nameOf` resolving from `useTeam()` (member → name, `human` → `您`, else the id), so the title reads `等 周牧`. `Blocked` calls `useTeam()` only when the flag has a user wait that is not dropped: a child component `BlockedWait` holds the hook; a flag waiting for an item, a comment or words renders `title={why(flag)}` and `<Names>{why(flag)}</Names>` as today and asks nothing. Where a screen shows a user wait and no other member name (e.g. `/backlog`, or an issue page with no holder, comment or member event), that page adds the one `GET /api/people` of `useTeam` (cached 60 s, shared with every `MemberName`); board, 成员 and a comment already make it. `FlagDialog` (`change.tsx:169`) shows `<Waits flag={flag} />`; `home.tsx` keeps `flag.reason` alone.

**The places.** Every member name on the screens is drawn by `MemberName` or carries the same `RoleBadge`; the two selects (board filter, 交给谁) and the mention dropdown show the same badge in their option rows through the same component. None keeps a copy of a role label.

| Place | Today | With the badge |
| --- | --- | --- |
| Board card, in the foot (`board.tsx` `TaskCard` → `Person` → `Who`, `ui.tsx:106-118`) | holder's name linked, role only in `title`; mirror: role only `RoleName` | name link + badge of the member's present role; mirror role-only stays `RoleName` |
| Home 正在做 / 正在评审 (`home.tsx:31`), backlog opened issue (`backlog.tsx:62`), issue tasks table 成员 (`issue.tsx:132`), task page 详情 成员 (`issue.tsx:255`) | same `Person` | same badge |
| Issue and task comments, issue 日志 tab (`comments.tsx:10-16` `Entries`) | author `MemberName` in bold; 您 for the user | member author link + badge; 您 no badge; old word stays text (no code change: `Entries` already uses `MemberName`) |
| Issue and task history 提交和评审 (`issue.tsx:30` `By`) | member name + muted role label; role-only `RoleName` | member name + badge once; role-only unchanged |
| Mention in a comment or report text (`mention.tsx:185-189` `Mention` → `MemberName at="@"`) | `@林舟` link; role mention `@Java 工程师` from `useLabels().role` | `@林舟` link + badge; role mention `@Java 工程师` link, no badge, its label from the team's `roleLabel` of that role (fallback the role id); unknown unchanged |
| Mention dropdown (`mention.tsx:37-42,50-65,92-96,169-171`) | name + muted ` · role` from `useLabels().role` (`/api/workflow`) | `Choice` is `{ id, name, roleId, role, about, sign, group }`; `choicesOf(users, worked)` takes no `roleOf`: a member's `roleId = u.role`, `role = u.role ? (u.roleLabel || u.role) : null` from `/api/people`; a role option's `name` is the team's `roleLabel` for that role (first user with that role and a non-empty label, else the role id), its `roleId` and `role` null; `human` has both null and sign `您`. An option renders `{c.name}`, then when `roleId` a `<span className="muted"> · </span>` and `<RoleBadge id={roleId} label={role} />`, then the sign; a role option stays plain; `useChoices` drops `useLabels`; `matching` matches name, id, id parts and the role label text (`c.role`) as today; `written` unchanged. With `/api/workflow` pending, failed or lacking the role the label is still shown (C3, C11); a member with an empty label reads `name · id`; the human option is `用户` + sign `您`, no badge |
| Board 成员 filter (`board.tsx:144-147,180`) | option label = the team's name for a `personOf` value (or the value); `fits` compares `personOf(t) === filter.person`; the member page links with `person: m.id` (`people.tsx:268`), which matches nothing because `personOf` is the member's name | one resolver `nameOfPerson(p, team)`: a team agent found by id or name gives his name, else `p`. `fits` and the Select's `value` use the filter person through it; the member page links `search={{ person: m.name }}`. Options are the distinct normalized values of `[...all.map(personOf), filter.person]`: a member (an agent found by id or name) reads `nameAndRole(u.name, u.roleLabel, u.role)` and `renderOption` draws `{u.name} · <RoleBadge id={u.role} label={u.roleLabel ?? undefined} />`; a role-only value stays its role label, plain, no badge; sorted by label as today. Choosing stores the normalized name in `?person=`. `?person=zhou-mu` (an id) resolves to 周牧 and filters to his cards; while `/api/people` is loading or failed the resolver returns the value: member options read plain names (no ` · role`, no badge), `?person=周牧` still filters, `?person=zhou-mu` matches no card until the team answer arrives (none if it never does) |
| `MoveDialog` 交给谁 (`change.tsx:144`) | option label `u.name`; value the id | team still from `/api/users`; option `label = nameAndRole(u.name, u.role_label, u.role)` (label from the `role_label` `/api/users` sends; `u.role` when it is empty or absent), `value: u.id`, `disabled: !u.free`; `renderOption` draws `{u.name}<span className="muted"> · </span><RoleBadge id={u.role!} label={u.role_label ?? undefined} />`, so the option's text and accessible name equal the label (`运行时工程师甲 · 运行时工程师`, or `运行时工程师甲 · runtime-engineer` without label) and it holds a real badge; the input after choosing shows the label string; the `user` sent stays the id. `/api/users` carries `role_label`; `useLabels` is not used |
| Member page h1 (`people.tsx:266`) | `{m.name}` | `<MemberName id={m.id} link={false} />`: name + badge, not a link; h1 text `周牧运行时工程师`; crumb and 角色 row unchanged |
| Member page 名单的改动 (`people.tsx:309`) | `MemberName` | link + badge; user 您 unchanged (no code change: `MemberName` brings the badge) |
| 成员 rows (`people.tsx:158`, active, 已离开, mirror) and role page rows (`people.tsx:353`, T1417) | `<Link className="who">{m.name}</Link>` | `<MemberName id={m.id} className="who" />` |
| 改成员 / 离开 / 回来 dialogs (`people.tsx:41,89`) | title string with the name | `Ask` takes `title: ReactNode`; the title node is `<span className="member-name">{改成员：/离开：/回来：}{name}<RoleBadge id={member.role.id} label={member.role.label} /></span>` (`改成员` only when a member is changed; `离开` when active, `回来` when retired), text `改成员：周牧运行时工程师`, `离开：周牧运行时工程师`, `回来：旧人Java 工程师`; the buttons' `aria-label` stay `改 林舟`, `离开 林舟`, `回来 旧人` |
| Blocked text on cards, lanes, issue and task pages, and `FlagDialog` (`ui.tsx:67-71`, `change.tsx:169`) | `why(flag)` in `<Names>`; `for.user` printed as the raw id, e.g. `等 zhou-mu` | `<Waits>`: a user wait is `等 周牧` + badge (link), `human` is `等 您`, `server`/`pool` or a loading/failed team shows the raw word; item, words, comment and the reason keep `<Names>`; the `title` of `Blocked` reads `等 周牧` (name from `useTeam`, no badge) |
| Team composition `/team` (T1422; its design 9.8b and API 7.10 are in the T1422 branch `/home/demo/Workspaces/koopa-rs-t1422/tools/pm/DESIGN.md`, not in this tree) | absent here | when T1422-2 lands: member rows are the composition `roles[].members` Member objects drawn with `<MemberName id={m.id} />` (link + badge of `Member.role.label`); each timeline event's subject member `member`/`name` is `<MemberName id={e.member} />`; its actor `by` is `{id,label}`: `by.id === "human"` and `by.id === "server"` stay plain `by.label` (用户 / 服务器, no badge — passing `by.id` to `MemberName` would show 您 for human), any other `by.id` is a member → `<MemberName id={by.id} />`; `from`/`to` and role headings stay plain; the legend under the title is `<RoleLegend roles={data.roles} />` (the `""` row dropped by its empty id); the 模拟 panel stays plain. `/team` reads `/api/composition`, but `MemberName` gets name and role label from `/api/people` through `useTeam`. If T1429-2 lands before T1422-2, this row is recorded not yet and T1422-2 (or T1429-3) adds the uses (C18) |

Not changed: `RoleName` and role-only holders or `handed_over_by` (the role alone is already written; no name to mark), role labels in the tables of 负荷, 成本, 估算准不准 (roles, not members), the role list of a transition, the role select of 添加 / 改 (`label · agent type`, already a role label), 您 and the human, the free words of a flag's reason, the `id` code in a member's 详情, the visible 改 / 离开 / 回来 buttons, and the prose `@` words that name no member or role.

**The legend.** `RoleLegend({ roles }: { roles: { id: string; label: string }[] })` (`role-badge.tsx`): drops entries with empty id and `human`; when none is left it renders nothing; otherwise a `<div className="role-legend" role="group" aria-label="角色图例">` with a muted `角色图例` span and a `.role-legend-list` of `<Link to="/role/$role" params={{ role: r.id }}><RoleBadge id={r.id} label={r.label} /></Link>`, one per role in the order of `roles`. It stands on 成员 under the summary line (`data.roles` of `/api/people`, the role table's order, the order of `roles.toml`) and on 团队组成 under the title (`data.roles` of `/api/composition`, the row `""` dropped). It is the same component as the badge beside a name, so the chip of a role and every badge of that role have the same tone class and the same text; no second colour map exists. It lists exactly the roles it is given: a role added to `roles.toml` arrives in `data.roles` and shows with no web edit (C21); a member whose role is absent from `data.roles` is no answer the service gives, because `people.toml` with an unknown role is a load fault and the role list is built from the same role table (2.1). It is not collapsible and stands on no other screen. CSS: `.role-legend { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 8px; margin: 8px 0 14px; }`, `.role-legend-list { display: flex; flex-wrap: wrap; gap: 6px; }`, `.role-legend a { color: inherit; text-decoration: none; }`. In `.team li` (`styles.css:361`) the first column becomes `minmax(110px, max-content)`. `role="group"` and not a named `<section>`: `people.test.tsx:99` counts every `region` of 成员 as the three role groups.

**Tests.** New Vitest file `tools/pm/web/src/test/roles.test.tsx` (fetch stubbed as in `people.test.tsx` and `mention.test.tsx`), with rows C1-C23 below. Existing tests that change, read in the t1429 tree (T1416/T1417 in):
- `people.test.tsx:110`: the member page h1 is no longer `周牧` alone; assert the name `周牧` and the badge `运行时工程师` in the h1 (text `周牧运行时工程师`).
- `mention.test.tsx:13,25,30,38,46,56`: `choicesOf(USERS, nobody, roleOf)` becomes `choicesOf(USERS, nobody)`; the `agent` helper of the test sets `roleLabel` from `LABEL` for its users; `roleOf` is removed. The assertions of lines 29-57, 94-95 and 109 stay. The rendered tests 94-95 and 109 are guards: option text `林舟 · 运行时工程师在做 T1268-3` (the ` · ` text before the badge) and `@林舟` title 运行时工程师.
- `e2e/write.spec.ts:38-39,280`: options of 交给谁 read `运行时工程师乙 · 运行时工程师`, `运行时工程师甲 · 运行时工程师` and `Java 工程师甲 · Java 工程师` (assert that full name, and the badge inside the option).
- `e2e/write.spec.ts:187`: `.of-user .mention` now holds the badge text too; assert `.of-user .mention a` with texts `["@运行时工程师乙", "@Java 工程师甲"]`.
- `e2e/write.spec.ts:218`: the member h1 `toHaveText("魏澜")` becomes `魏澜Java 工程师` (assert the name and the badge `Java 工程师`).
- `tools/pm/web/dev/trial.py`: its `/api/users` answer gains `role_label` from the sample roles, so 交给谁 shows the labels in the browser.
Unchanged and kept as guards (checked in the t1429 tree): `people.test.tsx:95-99` (regions of 成员; the legend is `role="group"`), `people.test.tsx:123` (a link named 周牧 to the member page), `people.test.tsx:149,164,183,195` (T1417 role page, member page links named a role), `mention.test.tsx:94-95,109`, `screens.test.tsx:42-44,74-75,88-94`, `more.test.tsx:185` (role-only holders). jsdom computes no CSS: the palette values, tints, wrap rules and grid column are asserted by a Vitest test reading `styles.css` as text (C22) and, for the badge and wrapping in a real browser, by Playwright (`write.spec.ts`, trial data: one member row, the select option and a card forced narrow). The screens are Chinese; no file under `docs/` changes, in any language.

| # | Case | Expected | Test |
| --- | --- | --- | --- |
| C1 | `RoleBadge` markup | `<span class="role-badge tone-3" data-role="runtime-engineer"><i aria-hidden="true"></i>运行时工程师</span>`; empty id renders nothing; empty or absent label shows the id; no `title` | `roles.test.tsx` |
| C2 | Tone of every role | `toneOf` (DJB2 mod 8) gives the table of 21 roles of 9.15; all 8 tones are used; the same id gives the same tone; an unknown id gives a tone in 0..7 | `roles.test.tsx` |
| C3 | Label comes from the answer | a member whose role id is absent from `/api/workflow` (or with `/api/workflow` pending or failed) still shows the label of `Member.role.label` in the badge, in the mention dropdown and in `Mention`; a role whose answer has an empty label shows its id; no helper maps the id to a label | `roles.test.tsx` |
| C4 | `MemberName` of a member | found by id or by name: `.member-name` with a link named 周牧 to `/people/zhou-mu` and a sibling badge 运行时工程师 (tone 3); `title` 运行时工程师; retired (`active: false`) title 运行时工程师，已离开; link accessible name is the name alone; no whitespace between link and badge | `roles.test.tsx` |
| C5 | `MemberName` outside the members | old word `pm` or `nobody`, or a system id `server`/`pool`: plain text, no link, no badge; `human`: 您, no link, no badge; a member always has a role (no null-role member is a reachable input; `teamOf` maps `Member.role.id`) | `roles.test.tsx` |
| C6 | Board card, member at work, step role differs | component fixture with stubbed answers (before T1422 the service cannot give a differing holder role: `change::assigned` reads `u.role`, `core/src/change.rs:1114`; the differing pair exists only with T1422 in force): holder `user: "周牧"`, `role: "internal-designer"`, `role_label: "设计师"`; member zhou-mu runtime-engineer/运行时工程师: card shows 周牧 + badge 运行时工程师, not 设计师 | `roles.test.tsx` |
| C7 | Board card, mirror role-only | holder `user: null`, role internal-designer, role_label 设计师: `RoleName` link 设计师, no `.role-badge`; `handed_over_by` role only unchanged | `roles.test.tsx` |
| C8 | `Person` in every list | home 正在做 and 正在评审, backlog opened issue, issue tasks table, task page 详情: badge on a member holder, role-only unchanged | `roles.test.tsx`, `screens.test.tsx` |
| C9 | History `By` | `by: "ye-qing"` (member, role java): name link + badge Java 工程师 and the label text appears once (no ` · ` copy); `by: null` with role Named: `RoleName` label, no badge | `roles.test.tsx` |
| C10 | Comments and logs | comment and log author member: link + badge; `of_user`: 您, no badge; old word author stays text; comment text `@lin-zhou` → link `@林舟` with title and badge; `@java-engineer` → `@Java 工程师` link, no badge; `@nobody` unchanged | `roles.test.tsx`, `mention.test.tsx` |
| C11 | Mention dropdown | member options: 林舟 + ` · ` + badge (text `林舟 · 运行时工程师`), role options plain, sign 项目经理 once; labels from `/api/people`, so a member whose role `/api/workflow` lacks or when `/api/workflow` is pending or failed still shows the label; member with empty label reads `name · id`; human option 用户 + sign 您, no badge; Enter still writes `@林舟 ` and the server gets `@lin-zhou` | `mention.test.tsx`, `roles.test.tsx` |
| C12 | `MoveDialog` 交给谁 | allowed free members: option text and accessible name `运行时工程师甲 · 运行时工程师` (a real `.role-badge` in the option row), the input shows that label text after choosing, and the sent `user` is the id; label from `/api/users` `role_label`; when `role_label` is empty or absent the id stands as label (`运行时工程师甲 · runtime-engineer`) | `roles.test.tsx` (`nameAndRole`, option badge) + Playwright `write.spec.ts` |
| C13 | Board 成员 filter | member option reads `周牧 · 运行时工程师` with badge (found by id or name); a role-only value stays its role label, plain, no badge; option value and `?person=` are the member name; `?person=zhou-mu` (an id) resolves to 周牧 and filters to his cards; the member page link sends `person=m.name`; while `/api/people` loads or fails options are plain values and `?person=zhou-mu` matches no card until it arrives; choosing filters as today | `roles.test.tsx` |
| C14 | 成员 rows and legend | every row (active, 已离开, mirror) is a link named by the name + sibling badge; legend `group` named 角色图例 lists every role of `/api/people` in order as links to `/role/<id>` whose badge class and label equal the row badge of that role; no human; no legend when `roles` empty | `roles.test.tsx`, `people.test.tsx` |
| C15 | Member page | h1 holds 周牧 and badge 运行时工程师, no link, text `周牧运行时工程师`; 名单的改动 by a member has the badge, by human 您; crumb and 角色 row unchanged; `people.test.tsx:110` and `e2e/write.spec.ts:218` (魏澜 + badge Java 工程师) updated | `people.test.tsx`, `roles.test.tsx`, `e2e/write.spec.ts` |
| C16 | Member dialogs: 改成员, 离开, 回来 | 改成员 title `改成员：周牧` with badge after the name (`改成员：周牧运行时工程师`); 离开 title likewise; 回来 title `回来：旧人` + badge Java 工程师 for a retired member (Java 工程师); buttons still named `改 周牧`, `离开 周牧`, `回来 旧人` | `roles.test.tsx` |
| C17 | Role page (T1417) | `/role/java-engineer` rows: 叶青 / 苏澄 links + badge Java 工程师; counts and title unchanged | `roles.test.tsx`, `people.test.tsx` |
| C18 | Team composition `/team` (T1422) | member rows of each role section: name link + badge of `Member.role.label`; each timeline event's subject `member` and a member actor `by.id` (not human or server): link + badge; actor `by.id` human or server: plain `by.label`, no badge; `from`/`to` plain; legend under title from `data.roles` without `""` and human; labels via `useTeam` (`/api/people`); simulation labels unchanged; conditional on T1422-2 (design 9.8b/7.10 in the T1422 branch): if `/team` is not in the tree, recorded not yet and T1422-2/T1429-3 adds the uses | `team.test.tsx` (T1422) + `roles.test.tsx` |
| C19 | A flag waiting for a member | flag `for.user = "zhou-mu"`: board card, lane, issue and `FlagDialog` show `等 周牧` + badge (link), never `zhou-mu` while `/api/people` answers; `title` says 等 周牧; `for.user = "human"`: `等 您`, no badge; `for.user = "server"` or `"pool"` (system ids, not members): plain raw word, no link, no badge, `等 server`; a member id while `/api/people` loads or fails: raw id, no badge; a member's display name or any other word typed in 等什么 is stored as `words` (never `for.user`) and stays plain words through `Names`; item, words, comment waits and `why(flag)` string unchanged, their `Names` links kept; reason containing the raw value drops the wait | `roles.test.tsx`, `screens.test.tsx` |
| C20 | Mirror and missing members | mirror `/api/people` (state null): people rows and legend still show badges; when `/api/people` fails or is loading: names stay plain words, no badge, no legend, page error as today; `Waits` for a user wait shows the raw word; board filter options plain; MoveDialog still has its labels from `/api/users`; mention dropdown says 读不到成员 / 正在读取成员 as today | `roles.test.tsx` |
| C21 | A role outside the list | a new role in `roles.toml` (in `data.roles` and on a member) has a badge with its label and a hash tone; the legend includes it (it is in `data.roles`); no web edit needed; a member role absent from `data.roles` is no answer the service gives (load fault, 2.1) | `roles.test.tsx` |
| C22 | Accessibility and layout | badge text inherits ink, dot `aria-hidden`; link names unchanged (row C4; `people.test.tsx:123`); `.member-name` and `.person` wrap (`flex-wrap: wrap`, `.person` without `white-space: nowrap`) and a card forced narrow in Playwright keeps name and badge inside it, badge wrapped; `.team li` first column `minmax(110px, max-content)`; light and dark tone variables and badge/legend CSS present in `styles.css` (asserted from the file's text); Playwright shows the badge beside a member row and in a 交给谁 option | read of `styles.css` (Vitest text check), `roles.test.tsx`, Playwright `write.spec.ts` |
| C23 | No new request | opening 成员, a board card, a comment and the legend makes only the GETs those pages make today; no POST or PATCH; the badge and the legend never fetch; `Blocked` with only item/words/comment waits asks nothing; `Waits` with a user wait renders `MemberName` and so asks `GET /api/people` through `useTeam` on a screen that shows no other member name (one GET per page, cached 60 s); board and its filter already ask it; `MoveDialog` reads `role_label` from `/api/users` (no new GET); mention dropdown reads `/api/people` as today | `roles.test.tsx` |

### 9.16 Progress and the next actor

Every issue — and every delivery, which is an issue — shows how far it is on the board's lane head (9.1), at the top of the 任务 section of its page (9.3), in each row of the backlog (9.2), and in `GET /api/items` (`pm show`, `pm list`, `pm brief`). `core/src/progress.rs::of(connection, id)` is the ONE place of the rule: from the database it returns the `Progress` and the current step `cur`. `progress::fill(desk, whole)` calls it for every `Whole` (board, backlog, issue page), and `Reader::complete` calls it for every issue or delivery item of `GET /api/items` (the item's integer `progress` is `progress.percent`); the depends-open refusal hint (`{id} waits for {on} ({state}, {percent} %)` in `work.rs::may_begin`) and the exported task file's `progress:` line (`ledger/export.rs`) also ask it, so all of them show the same percent (the export writes the line on any rewrite of a file whose issue has a `template_version`). `Place::progress` is removed.

- **The percent is the assignee's own assessment where it is there, else the template's step floor.**
  - **Floor** (`templates::progress`, unchanged): 100 when the issue is done (file state `done`; a pushed delivery counts as done), else the greatest `progress` of the template's tasks whose state is `done` (software 调查 10, 设计 40, 实装 75, 测试 95; tool 设计 40, 实装 75, 测试 95; delivery 集成用例 40, 合并 60, 集成测试 95, 文档检查 98, 推送 100); 0 when none is done or the template is unknown. An issue uses its `issue.template` and `issue.template_version`. A delivery uses `delivery.template_version` when set, else the highest version of the template `delivery` (1 when none); the same pinned template supplies that delivery's task labels, definitions and holders (board `Whole.template_version`), so floor, duty, labels and holders come from one version.
  - **The report.** The assignee reports its own percentage in its stand: `pm stands --percent N` (8.1) prepends `Progress: N%` and a newline to the text it writes into the issue's `Where it stands` section; what is below the line is the text as given. An agent may also write such a line first itself. Only the **first line** of the first section named `Where it stands` (the lowest position, as `pm stands` reads it) is read: after trimming spaces, tabs and a trailing CR at both ends it must be `Progress:` followed by one or more ASCII spaces, 1 to 3 ASCII digits, and `%`, with nothing else; the value is 0 to 100. Leading zeros are allowed (`Progress: 045%` is 45); spaces or tabs after the `%` are trimmed, so `Progress: 45%   ` is 45. Any other first line — no `%`, a decimal, a minus, a value above 100, four digits (`1000%`), a space before `%`, no space after the colon, lowercase, another label, trailing words — is no report and the floor is shown. Lines after the first are never read. A section of another name is never read.
  - **When it counts.** Let `cur` be the current step: the first task in order whose category is `doing` or `review`, else the first in `todo`; none when every task is done or out. Its **duty** is `author` when `doing`, `reviewer` when `review`, and when `todo`: `reviewer` if the template's task for `cur` has no author role (docs 审校, ops 验证, whose workflow keeps the row `todo` while a reviewer holds it), else `author`; when the template or the task's definition is unknown, `author`. Its **base time** is `cur.since` when `doing` or `review` (it must be known), and when `todo` the `since` of the open assignment of `cur` for that duty. A report counts when (1) an `assignment` of `cur` for that duty with `until` null is open; (2) the user of the change that wrote the section (`change.user`) is that assignment's user; (3) that user is not a system user (`user.kind <> 'system'`); (4) the change's `at` is known and at or after the base time. Then `source: "agent"`, `percent` the reported value as reported (never replaced or raised to the floor), `by` that user's name (the user table's name; `您` for `human`), `at` that time. Otherwise `source: "step"`, `by: null`, `at: null`, percent the floor. In mirror mode imported changes have the system user `server`, so the floor is shown there. A write of the same text records no change (`put_section`), so a rewritten identical stand keeps its older time and falls to the floor if that time is before the base time. A review-only task (docs `review`, ops `verify`) stays `todo` while its reviewer has it; the reviewer's assignment is its open assignment, so its `Progress:` line counts from the reviewer's `assignment.since`, both before and after the PM runs `pm start` on it. The same holds for a `todo` task dispatched to an author before that author starts it.
- **The steps.** `total` counts the tasks whose category is not `out` (a skipped or left-out task is no step); `done` counts those with category `done`; `marks` has one entry per such task in order: `done`, `current` for `cur` (wherever it is in the order), `todo` for the others. With no tasks: `0/0` and empty `marks`.
- **The carrier.** For an open delivery, the carrier is itself when its row is `open` (`whole.word == "open"`). For any other issue it is the first open delivery that actually carries it: an `issue_link` of kind `contains` with `planned = 0` and `until` null whose `to` is the issue and whose `from` is an item of kind `delivery` in state `open`, lowest by `length(from), from` (`SELECT d."from" FROM issue_link d JOIN item i ON i.id = d."from" WHERE d."to" = ?1 AND d.kind = 'contains' AND d.planned = 0 AND d.until IS NULL AND i.kind = 'delivery' AND i.state = 'open' ORDER BY length(d."from"), d."from" LIMIT 1`). It is computed once for every issue before the next-actor branches and the hard stop, so a done issue which is not pushed and whose `contains` link points to a closed delivery or has ended (`until` not null) has no carrier.
- **The next actor, one line in `next`** (in order of checks):
  1. Category `out`: `不做`.
  2. Category `done`: `pushed` known → `已推送`; else `not_pushed` → carrier exists → `交付队列 <B###>`, else `PM 开交付`; else `已完成`.
  3. Open issue (todo or doing): `cur` as above. If `cur` is flagged (its own flag, or the issue's, which `worked_out` copies onto the open tasks) → `等 <targets>` built from the flag's `for` entries in order, with the precedence `item`, then `words`, then `user`, then `comment` for each entry: an item's id, the words, `您` for `human` else the member's name (the raw word when no member has that id), `评论 #<number>`; several entries are joined by `、`; a flag without `for` says `受阻`. Else by the duty and the holder of `cur`: a holder is the open assignment of `cur` for its duty — the task's `holder` in `whole` when `doing` or `review` (in mirror mode the role-only holder at work gives its role label), and `Desk::holding(cur.id, duty)` for a `todo` `cur` (service mode only; mirror mode has none). With a holder: `作者 <name>` for duty `author`, `评审 <name>` for duty `reviewer`. Without: `doing` → `PM 派工`; `review` → `PM 派评审`; `todo` → `PM 派评审` when the duty is `reviewer` (template task without an author role), else `PM 推送` when the kind of work is `delivery` and `cur` has the key `push`, else `PM 派工`. With no `cur` (no tasks, or every task done or out while the issue is open) → `PM 处理`.
  4. **Hard stop**: when the carrier exists and its delivery's `stop_at` is above 0, ` · 截止 HH:MM` is appended to the line, except to `不做` (so also to `交付队列 …`, `等 …` and `PM 推送`); `HH:MM` is the service's local time as `pm wake` prints it (`SELECT strftime('%H:%M', stop_at, 'unixepoch', 'localtime')`). A delivery without `stop_at` (or 0) adds nothing.
- **One component for the display** (`ProgressBlock`, `tools/pm/web/src/ui.tsx`), used by the board lane head, the issue page and the backlog row: a bar `role="progressbar"` `aria-label="进度"` `aria-valuemin="0"` `aria-valuemax="100"` `aria-valuenow={percent}` with a fill of `percent` % width; the visible text `{percent}%`; the source note `自评 · {by} {when(at)}` when `source` is `agent` (the ` · {by}` part only when `by` is there and the ` {when(at)}` part only when `at` is there) or `按步骤` with title `按已通过步骤的模板权重` when `step`; the ticks, one `i.tick` with class `done`, `current` or `todo` per mark inside `span.ticks` with `aria-hidden="true"`; the count `{done}/{total}`; then `next`. The reporter is plain text (name from the answer): no link, no role badge, no new request (C23 of 9.15 stays true). The board shows the block under the lane head, also while the lane is folded, and its `.count` loses the old `完成 n / N`; the issue page shows it above the 任务 table and the heading loses `完成 n / N`; the backlog shows it in each row under the title on the row's second grid line: `.row .progress-cell { grid-column: 3 / -1; grid-row: 2; min-width: 0; }`, with `.row.sub` (an opened row's tasks) untouched and no other `.row` grid change; at narrow widths the block wraps inside the row and never overlaps 移动. `when(at)` is local time: the samples' `at` is `1798867200` (2027-01-02 05:20 UTC, `01-02 14:20` in JST), and tests build the expected note with `when(at)` rather than a hard-coded zone-dependent string. Task cards, the task page and 首页 stay as they are.
- **Skills** (changed with the code): the `stands` row of `.claude/skills/pm-service/SKILL.md` becomes `` `stands - [--percent N]`: done, not done, next; at most 10 lines, always current; `--percent N` (0–100) says how far your own step is ``; the `Keep stands current` bullet of `.claude/skills/task-work/SKILL.md` adds that the agent's own assessment of the current task goes first as `Progress: N%` (`pm stands --percent N`), the screens show it as its own with its name and time.

**Tests.** `tools/pm/core/tests/progress.rs` (service mode, `Test::with_issue`, dispatch, start, `WriteSection`; one test per rule of this section, cases PG-001 to PG-068, PG-080, PG-095 to PG-114, PG-116, PG-118 and PG-121 to PG-123): the floor with no stand and with old text; every valid and invalid first line (including `1000%` and trailing spaces); the first-line-only, first-section-only rules; the timing and assignee rules (before base, at == base, review by author, not the assignee, system user, todo with no assignment, todo with an open author or reviewer assignment using `assignment.since`, done, mirror, human `您`); the shared `task_spot` used by both `board::task` and `progress::of`; steps with out tasks, delivery, out-of-order, none; every arm of `next` (author member and role-only, no assignment, reviewer, no reviewer, todo with and without an open assignment, review-only todo with and without reviewer, unknown template, missing definition, each wait kind, several targets joined by `、`, precedence item > words > user > comment, flag of issue, queue with and without stop, planned only, carrier not open or ended link, no delivery, pushed, completed, delivery open with stop and push task, carried open, out, no tasks, blocked with stop); the `stop_at` formatting by localtime; the delivery template version pin and fallback (`Desk::newest_version("delivery")`; a delivery pinned to version 1 while version 2 exists gets floor, duty, labels and holders from version 1); the depends-open refusal hint and the exported `progress:` line showing the same percent as `progress::of` (floor without a stand, the reported value with a counted stand; existing `core/tests/rules.rs:359,382` and `core/tests/ledger.rs::the_progress_follows_each_pass` keep their floor values). `core/tests/progress.rs::the_rule_is_one_place` checks that `templates::progress` and points and charts (and the hours left from points) are unchanged (PG-081), and that `Reader::item` progress equals `progress::of(...).percent` for issues and deliveries (PG-080, PG-115, PG-116). `tools/pm/cli/tests/commands.rs` adds the `pm stands --percent` cases PG-069 to PG-075 and PG-120 (composition, the exact wrong-use message with exit 2 and no request against a socket that never answers for `--percent -1` and `--percent=-1`, no `--percent` unchanged, stdin, and `skills_tell_the_stand_report` reading the two skill lines), and `pm show`/`pm list` printing the agent-reported percent from `/api/items` for an issue and a delivery (PG-080); `commands.txt` is regenerated with `PM_WRITE_SESSION=1` if the session's lines change. `tools/pm/api` (`the_types_of_the_screens` write! list adds `ProgressSource StepMark Progress Steps`) regenerates `web/src/api/types.ts` in the same commit (PG-076, PG-117). `tools/pm/server/tests/http.rs` asserts `progress` and `next` in `/api/board?show=issues`, `/api/board` (task cards), `/api/backlog`, `/api/issues/<id>` for an issue and a delivery (PG-077 to PG-079) and `progress` in `/api/items` for an issue and a delivery (PG-115, PG-116). Web: `tools/pm/web/src/test/progress.test.tsx` (same harness as `screens.test.tsx`) covers PG-082 to PG-088, PG-091, PG-092 and PG-119: the DOM and aria of the block for `agent` and `step`, the reporter and its human form (expected text built with `when(1798867200)`), ticks and count, the old `完成 n / N` gone from the lane head and the 任务 heading, the block visible on a folded lane, the block on the backlog row and sub-rows unchanged, the delivery count, no `/api/people` request for the reporter, the refetch showing a new percent, and the `.row .progress-cell` placement rule read from `styles.css`; `fixture.ts` rows, lanes and the delivery gain `progress` and `next` (sample `at: 1798867200`), and the existing `screens.test.tsx`, `roles.test.tsx` (C6 still finds the holder's badge first), `backlog.test.tsx` stay green. Playwright `tools/pm/web/e2e/progress.spec.ts` (on `dev/trial.py`, whose sample gains `progress` and `next` for the three sample issues, `at = 1798867200`) covers PG-089 and PG-090: the bar's fill is proportional, a 45 % report reads `自评 · 梁思` with the local time of `at`, a step floor reads `按步骤`, ticks and `2/4` and the next line show on the board lane, the issue page and the backlog row; at 720 px the block wraps inside the lane and the row without horizontal overflow and without covering 移动; `write.spec.ts` and `notices.spec.ts` keep their selectors (`.lane .head`, `.card`, `移动`). Cases PG-001 to PG-123 of `selfcheck/T1472-cases.tsv`; the rule is modelled in `selfcheck/T1472-logs/rule_model.py` (99 PASS, 24 READ, 0 FAIL in `rule-against-rows.log`) and the combinations in `selfcheck/T1472-matrix.tsv` (125 rows).

**Affected.** Nothing runs wrongly today; what changes is what is shown and one new option. Screens: the board lane head and the issue page no longer show the text `完成 n / N` (the progress block shows `n/N` and excludes tasks left out, where the old count included them), and the board, issue page and backlog rows gain the block; a `todo` task with an open assignment now says `作者 <name>` or `评审 <name>` instead of `PM 派工`/`PM 派评审`, and its assignee's `Progress:` line counts from the assignment's `since`. `GET /api/items` (`pm show`, `pm list`, `pm brief`) now shows the same agent-reported percent as the screens for issues, and delivery items gain a `progress` key (and `pm list --kind delivery` shows the figures row); previously `/api/items` showed only the template floor. The depends-open refusal hint (`{id} waits for {on} ({state}, {percent} %)`) and the exported task file's `progress:` line now show the same percent as the screens (with a counted report its value; an exported issue file whose issue has a `template_version` rewrites `progress:` on every change, not only on task changes); a delivery whose `template_version` pins an older delivery template now shows that version's task labels, definitions and holders. Points and charts (and the hours left from points) keep their own rule, points still using `templates::progress`. The API adds fields (`progress`, `next`) to `Card`, `IssueRow` and `Issue`; old clients ignore them. `pm stands` without `--percent` behaves as before; with `--percent` it writes the `Progress:` line first; its argument takes hyphen values so `--percent -1` reaches the wrong-use refusal (exit 2) like `--percent=-1`, both before reading stdin or sending a request. A task left out (skipped 调查 of a small issue) no longer counts in `n/N`.

## 10. Libraries

Versions, dates and licences are those of the npm registry, crates.io and GitHub on 2026-12-31. None of the repositories is archived.

### 10.1 Screens

| For | Choice | Version, date | Licence | Why, and what was not taken |
| --- | --- | --- | --- | --- |
| UI kit | [Mantine](https://www.npmjs.com/package/@mantine/core) | 9.9.3, 2026-12-29 | MIT | Forms, dialogs, menus and dates in one kit, light and dark, plain CSS. Ant Design and MUI are maintained as well; one kit is enough |
| Dragging on the board | [Pragmatic drag and drop](https://www.npmjs.com/package/@atlaskit/pragmatic-drag-and-drop) | 4.0.2, 2026-12-20 | [Apache-2.0](https://github.com/atlassian/pragmatic-drag-and-drop/blob/main/LICENSE) | By Atlassian, [not bound to one framework](https://atlassian.design/components/pragmatic-drag-and-drop/about). `@dnd-kit/core` had its last release in 2024-12 and its successor is at 0.5; `@hello-pangea/dnd` in 2025-02 |
| Tree table | [TanStack Table](https://www.npmjs.com/package/@tanstack/react-table) with [TanStack Virtual](https://www.npmjs.com/package/@tanstack/react-virtual) | 9.3.8, 2026-12-25; 3.15.6, 2026-12-30 | MIT | Rows with sub-rows; drawn with the table of Mantine. `mantine-react-table` had its last stable release in 2023 |
| Gantt | [SVAR React Gantt](https://www.npmjs.com/package/@svar-ui/react-gantt), free edition | 2.8.6, 2026-12-22 | MIT | Tree, links, hour scale, read-only mode, own drawing of bars, large data. See below |
| Charts | [Mantine Charts](https://www.npmjs.com/package/@mantine/charts) on [Recharts](https://www.npmjs.com/package/recharts) | 9.9.3, 2026-12-29; 3.11.3, 2026-11-29 | MIT | Same colours as the kit. ECharts (Apache-2.0) can do more than is needed here |
| Data fetching | [TanStack Query](https://www.npmjs.com/package/@tanstack/react-query) | 5.109.0, 2026-12-27 | MIT | An event marks what is out of date; only what is on the screen is fetched again |
| Addresses | [TanStack Router](https://www.npmjs.com/package/@tanstack/react-router) | 1.172.1, 2026-12-23 | MIT | Typed filters in the address |
| Markdown | [react-markdown](https://www.npmjs.com/package/react-markdown) | 10.1.0, 2025-03-07 | MIT | Puts no raw HTML into the page. An older release, with an active repository |
| Code editor | [monaco-editor](https://www.npmjs.com/package/monaco-editor) | 0.58.0, 2026-11-23 | MIT | The editor of VS Code, read only with a diff editor and folding; on 2027-01-02 a minimal import of `editor/editor.api.js` with the code, find, folding, hover, context menu, clipboard, definition and diff features built by Vite 8.4.6 to 3,285.45 kB of JavaScript (839.60 kB gzip), 150.76 kB of CSS, a 340.98 kB editor worker and a 154.52 kB codicon font, all outside the entry chunk. `@monaco-editor/react` 4.7.0 (MIT, 2025-02-13) was not taken: a wrapper of 8 KB around the same API |
| Language client | none: own client `web/src/code/lsp.ts` (JSON-RPC 2.0 over a WebSocket, definition, hover, document symbols, diagnostics) | – | – | [monaco-languageclient](https://www.npmjs.com/package/monaco-languageclient) 11.1.0 (MIT, 2026-12-11) carries 34 packages with `@codingame/monaco-vscode-api` 41.0.0 (63.8 MB unpacked) and a whole VS Code workbench: a minimal Vite build on 2027-01-02 gave 8,912,053 bytes of entry JavaScript (2,312,144 gzip), about 6 MB of further chunks (extension host worker 2,686,950 bytes, languageStatus 1,339,200 bytes), 183 MB in `node_modules`, 16 MB in `dist`, WASM (oniguruma, diff), a service worker and warnings for `node:fs/promises`. The code screen needs four LSP requests and one notification; the own client is about 200 lines and is tested with a fake socket |
| Base | [React](https://www.npmjs.com/package/react), [Vite](https://www.npmjs.com/package/vite), [TypeScript](https://www.npmjs.com/package/typescript) | 19.3.1; 8.4.6; 7.1.2 | MIT; MIT; Apache-2.0 | |
| Tests | [Vitest](https://www.npmjs.com/package/vitest), [Playwright](https://www.npmjs.com/package/@playwright/test) | 5.1.2; 1.66.1 | MIT; Apache-2.0 | Vitest needs Node 22.12, 24 or 26; the repository pins 20. `tools/pm/mise.toml` pins Node 24 for this folder |

**Gantt: what the free edition lacks** ([list of the maker](https://svar.dev/react/gantt/pricing/)) and what stands in for it:

| Only in the paid edition | Here |
| --- | --- |
| Critical path, slack, auto-scheduling | Computed by the server; the bar is drawn red |
| Split issues (several parts in one bar) | The bar is drawn by our own template, with its parts inside |
| Vertical marker for "now" | `highlightTime` of the free edition marks the column of the present hour |
| Issues without dates | Not needed: every open issue gets its dates from the forecast |

The Gantt is the least widespread of these libraries (224 stars on GitHub, one maker). It is used read-only and behind one component of our own, so that it can be replaced. Second choice: [dhtmlx-gantt](https://github.com/DHTMLX/gantt) 10.1.2, 2026-12-18, community edition under MIT, with much the same functions left to the paid edition. `gantt-task-react` was not taken: its last release is of 2022.

### 10.2 Server

| For | Choice | Version, date | Licence |
| --- | --- | --- | --- |
| HTTP | [actix-web](https://crates.io/crates/actix-web) | 4.25.2, 2026-12-29 | MIT or Apache-2.0 |
| Database | [rusqlite](https://crates.io/crates/rusqlite), with SQLite built in | 0.44.0, 2026-12-10 | MIT |
| Types for TypeScript | [ts-rs](https://github.com/Aleph-Alpha/ts-rs) | 12.0.1, 2026-01-31 | MIT |
| Screens inside the binary | [rust-embed](https://crates.io/crates/rust-embed) | 8.14.0, 2026-11-11 | MIT |
| Command line | [clap](https://crates.io/crates/clap) | 4.6.10, 2026-11-24 | MIT or Apache-2.0 |
| WebSocket (`/api/lsp`) | [actix-ws](https://crates.io/crates/actix-ws) | 0.5.0, 2026-12-20 | MIT or Apache-2.0 |
| Async child process and channels | [tokio](https://crates.io/crates/tokio), features `process`, `io-util`, `sync`, `time` | 1.55.1, 2026-12-27 | MIT |
| WebSocket client in tests | [awc](https://crates.io/crates/awc), whose WebSocket client is built in, dev-dependency of `pm-server`; [futures-util](https://crates.io/crates/futures-util) | 3.12.0, 2026-12-24; 0.3.34, 2026-08-11 | MIT or Apache-2.0; MIT or Apache-2.0 |

- `rusqlite` and not `sqlx`: there is one writer, and a rule reads and writes within one transaction; asynchronous access brings nothing here. It runs on a thread of its own.
- `rust-embed` is built with `debug-embed` (debug and release embed the same bytes; no folder is read at run time). `build.rs` of `pm-server` refuses a build without `tools/pm/web/dist` and rebuilds the server when `dist` changes (9.13).
- Server-sent events need no library. The WebSocket of the present board is not needed, since only the server sends. The one WebSocket is `/api/lsp` (9.14, 7.9): actix-ws carries each text frame as one LSP message to the child `cobaltite-lsp` and back; the server reads no LSP JSON.
- Changes of the table structure are numbered SQL files in the server, run at the start, after a backup.
- A new kind in a condition of a table (`item.kind` gets `page` with 7c) needs this table built again, since SQLite changes no condition: a new one, the rows copied, the old name given to it, in one transaction with the foreign keys off and `foreign_key_check` before its end. The history plays into the new form; a test does it on a copy of a full database.

### 10.3 From Rust types to TypeScript types

1. All types of requests, answers, events and error codes are in the crate `api`. Server and command line use them directly.
2. A list `ROUTES` in the same crate names method, path, request type and answer type of each request.
3. `cargo test -p pm-api` writes `web/src/api/types.ts` and `more.ts` (by `ts-rs`, 64-bit numbers as `number`) and `web/src/api/routes.ts` from the list. These files are in git.
4. The test fails when the files in git differ from what it wrote. A changed Rust type that the screens do not follow is then an error of `tsc`.

An OpenAPI description is not made: nobody outside needs it, and a usual tool for it, [openapi-typescript](https://www.npmjs.com/package/openapi-typescript), is marked as no longer maintained.

## 11. Moving over

### 11.1 What is imported

Counted on 2026-12-31 about 15:00. The import counts both sides again each time it runs, and lists each difference.

| Source | Rows | Goes to |
| --- | --- | --- |
| `tasks/`, `tasks/done/` | 1,268 tasks: 240 open (184 todo, 28 in work, 12 blocked, 16 waiting for the push), 1,028 closed (973 merged, 55 dropped) | `item`, `task`, `section`, `entry`, `session`, `review` |
| Other files in these folders | 11 | `link`, `import_file` |
| `gates.tsv` | 1,841 | `task`, `review`, `entry` (what was handed over, as log of the task), `assignment` (who had which duty), `change` at the time of the line |
| `returns.tsv` | 1,055 | `review` of the kind `first`: it has no time and is not matched to a gate line. Lines about a batch, `join` or an `IT case` go to the delivery |
| `cause` lines of `selfcheck/T####-<step>.tsv` | – | `review.cause`, one for each return from the second on |
| `scores.tsv` | 340 | `mark` |
| `batches.tsv`; field `batch` | 925; 270 | An issue `B###` of the type `delivery` for each number, and a link `contains` for each line: the batches up to 306 are **deliveries, not sprints** |
| Fields `sprint: 306`, `from_sprint: 303`, `304` | 42; 14 | `sprint: 306` was a mistake: the task is `planned` for delivery 306, which is not in it yet. `from_sprint` with a number is dropped |
| Tasks of a delivery | – | See "Deliveries" below |
| Fields `sprint`, `from_sprint` with a date | From 2027-01-01 on | `sprint`, `sprint_task`. There is no sprint before that day |
| `burn.tsv` | 144 | not imported; the old file is retired with the old tools |
| `row-ids.md` | 267 | `number_range`, with slice 4. Until then the PM keeps the file as today |
| `found.md` | 125 | Not imported: a list which the PM works through by hand (4.6) |
| `wbs.md` | the groups A to K and below, the gaps | Not imported. The 大目标 of the open issues were taken from it into `epics.toml`; a gap becomes an issue when the PM makes one. The file stays as it is. The issue from which another was cut is imported (`parent`) |
| `estimates.md`, table History | 418 | compared with the tasks; not stored a second time |
| History of git, lines `+state:` | 4,723 | `change`: when each task was begun and closed |
| Transcripts still on the disk whose agent id stands in `gates.tsv` | counted at the import | saved by the recorder (6.4) from its first day on; `usage` with slice 1g |
| Goals of sprints | entered by the PM | `sprint` |
| `board.md`, section of decisions; proposals of the coach | read by the PM | not imported; decisions stand in issues and comments, proposals in `proposal` (slices 2a and 3) |

Fields of the task files without a field of the same name here:

| Field | Goes to |
| --- | --- |
| `owner` | `issue.role_wanted` if it is a role; other words into a comment. Who worked at it comes from the gate lines |
| `size` | `issue.size`, as it was. New tasks have none: the hours say it |
| `evidence` | `link` of kind page, one each |
| `commits` | `link` of kind commit, one each |
| `kind`, `phases` | `issue.template` and its tasks |
| `updated` | time of the last `change` |
| `actual_min` | `issue.imported_min` |
| "Notes for others" | section, as it was. New notes are comments which name a task |

**Issues and tasks.** Each file `T####-*.md` is an issue; its type follows from `kind` and `phases` (`software` without them). Its tasks:

| Issue | Tasks it gets |
| --- | --- |
| Open | All of its type, with the fixed numbers of 3.2 |
| Closed, with gate lines (78) | Those of the lines. One without a pass is `done` with the notice `no_pass` |
| Closed, without a gate line (950) | None. The screen says "没有作业记录". None is made up, and these issues are left out of figures about reviews |

**Deliveries.** Each number of `batches.tsv`, of a field `batch` and of a gate line `B###` is an issue `B###`, always the same one, with the title "交付 309".

| | From |
| --- | --- |
| Link `contains` | A line of `batches.tsv`, or `batch: 309` in the head of a file; `planned` as long as the file does not say `merge-queue` or `merged`. Removed there: the link ends. A dropped issue is not contained |
| `B309-1` 集成用例, `B309-3` 集成测试 | The gate lines `itdesign` and `it`, by the table below |
| `B309-2` 合并, `B309-4` 文档检查, and that `B309-3` 集成测试 was begun | The lines of the PM in `it/B309.md` (below). Without one: 合并 is 进行中 when the branch `batch309` is there and `main` does not have its tip, 完成 when 集成测试 was submitted once; else 待办, with the notice `not_recorded` |
| `B309-5` 推送 | 完成 when it is pushed, else 待办 |
| Pushed | One of the issues it contains is `merged`, since they become so together. The time is that of the state in the history of git. Then all five tasks are 完成 with `source` = `pushed`, and the page says "由推送得出" where no gate line speaks |
| 不做 | It was not pushed, and no link is open |

Several can be under way.

**The lines of the PM.** The ledger has no line for 合并 and 文档检查, and nothing else in it proves them: `B309-docs-notes.md` is what the docs check has to do and not that it was done, and a branch does not say that everything is joined. So the PM, or the agent which did it, adds a line to `it/B309.md`, under the heading `## Tasks`:

```
## Tasks
- 2026-12-31 23:14 merge done merge-tester e7adb9f6de
- 2027-01-01 01:37 it begun merge-tester
- 2027-01-01 02:20 docscheck done docs-writer 1a2b3c4d5e
```

Time, kind (`itdesign`, `merge`, `it`, `docscheck`), `begun`, `done` or `back`, role, and a commit if there is one. The last line of a kind counts; for `itdesign` and `it` a later line of `gates.tsv` goes before it. A line of another form is told (`unknown_kind`). A file with only this heading will do when the cases are not written yet. After the switch these lines are not read any more.

**The state of a task**, from the first source which speaks; `source` keeps which one it was:

| Source | What it says | State, by `gates` of the workflow |
| --- | --- | --- |
| `gates.tsv`, the last line of this kind | `submit` | submitted: 评审中. Every later task goes back to 待办 |
| | `pass` | passed: 完成 |
| | `return` | returned: 进行中, one more return. With another kind in the column "to", that one goes to 进行中 and the tasks after it to 待办 |
| The exceptions of `gate.py`: a small task, a design from before there was a study | – | left out, with the reason |
| **An agent** (role, where `general-purpose` reads as `helper`, 2.5; description, begun, last sign of life, finished; 2.3) | The five conditions below | begun: 进行中 |
| Nothing | | 待办 |

**When an agent makes a task 进行中.** As its author, for this issue, when all of these hold:

| Condition | What it keeps out, 2027-01-01 |
| --- | --- |
| It is at work: not finished, a sign of life in the last 120 minutes. **Or it ended, and the file of the issue says `doing`, `running` or `blocked`**: then the PM says that the issue is in work, or was and is paused, the task stays 进行中, and the card says 无人 | T0336, T0008, T0502, T0902, T1093: ended long ago, and the files say `todo` |
| The file of the issue does not say `merge-queue`, `ready-to-merge`, `merged` or `dropped` | T1209 |
| Its role is an author of the task: the first task in the order of the type which is not done and has such an author; and that task has no line yet, or was opened again | |
| No verdict at this issue is of its role since it began, else it is the reviewer: `feasibility-checker` is both | 设计 of T1280 |
| Of several issues in its description, in their order there, this is the first of which **its own task**, one whose author its role is, was not handed over since it began. A hand-over of another role does not count. **When the file says that the issue is in work or paused, this condition falls away**: an agent which names two such issues counts for both | T1305, whose file says `todo`, named after T1369: the design of T1369 was handed over in the minute in which the code agent began |

- What was returned stays 进行中 by its gate line, with or without an agent.
- **Who holds a task**: the agent whose role is an author of it, in review a reviewer, and whose description names the issue, while it is at work. None: "无人". The user of the new team stays empty until the switch.
- An agent which got a further issue only by a message is not found there; this gap stays until the switch.
- For this the `meta.json` of the agents is read at each pass (role, description, `finished`), with the beginning of their transcript and its last write (2.3), so the board is not 15 minutes behind as the files of `usage` are. No text of a transcript.
- **Hours**: those of the issue. The files do not say them for a task; there it is "未记录", and nothing is shared out. Worked hours come from lines of "## Time" which name the kind (design, code …); the rest stays at the issue.
- **受阻** in a file is a flag at the issue (4.1), with its `wait_reason`; the cards of its open tasks show it. A paused issue which an agent had begun is so 进行中 with 受阻, not 待办.
- **`merge-queue` or `ready-to-merge` without a pass on record**: the work went another way, with that of another issue or as a tool. The word of the PM counts: every task is 完成 without a source, the issue is 完成 and 未推送, and the notice `no_pass` says that no pass is on record.
- **The state of the issue is worked out from the tasks**, as in 3.2, and not taken from the file; only `dropped` is, and `merged`, which gives `pushed`.
- A task without a pass in a closed issue is 完成 with the notice `no_pass`. Figures about reviews ask for the reviews, never for the state alone.

**What does not fit is told, not repaired.** Each is a notice at the issue, on its card, and in `head.notices`:

| Code | When |
| --- | --- |
| `file_ahead` | The file says `merge-queue`, there are gate lines, and a task has no pass |
| `file_behind` | Every task has its pass and the file does not say `merge-queue`; or the file says `todo` and a task was begun |
| `no_task_begun` | The file says `doing` or `running`, and no source knows a task which was begun |
| `no_pass` | The issue is closed, and the task has no pass on record; or it waits for its push without a pass on record |
| `not_recorded` | 合并 or 文档检查 of a delivery under way, without a line of the PM |
| `out_of_order` | A task was begun, and one before it has no record |
| `unknown_kind` | A gate line of a kind which the type does not have |

**Tried on the ledger of 2027-01-01, 01:58** (by a trial script since removed, without the deliveries): 304 open issues; 19 tasks in 进行中, 8 of them with a holder; 5 in 评审中; 118 done, 2 left out. What the rules make of the files differs from them in 6: four called `todo` in which something was done (T1152, T1168, T1305, T1374), two in `merge-queue` without all passes (T1209, T1280). In three more a task is begun and the one before it has no record (T1314, T1385, T1386). A pass over all of it takes less than a second. The trial does not have what was decided after it: two issues of one agent, paused issues, and the merge queue without a gate line.

### 11.2 Who did what: old records and members

A name in `gates.tsv` is no person: `runtime-engineer` stands at several open issues at once, for different agents. The mapping is therefore by **issue, task and duty**, never by name.

1. **Old records name no member, and none is invented.** A name in `gates.tsv` is an agent id (164 of 218), a role, or another word. An agent id is shown with its role from its file in `~/.cobaltite/pm/usage` ("运行时工程师"), a role as itself, and what is left by its duty, "作者" or "评审人"; the name of the file stands in the history. Only `pm` is a member: 沈砚. So that "not the own work" goes on giving the answers of `gate.py`, which compares names within one issue, the import keeps a key for each name in an issue (the whole name, such as `runtime-engineer@T1213`, kind `old`, so two agents of one role stay two). It is no member: it stands in no list and in no `@`, and no screen shows the key. Names in log and times are kept in the same way when they begin with a role; others stay in the text.
2. `pm-server switch-table --to <file>` writes a table with one line for each duty at each task of each open issue that was begun: issue, task, duty, old name, state, member, commit. A duty of the past has the state `over`, and `old` in place of a member until the PM puts one there; of a blocked issue the next task has `nobody`. The last column says what a dispatch of the task would refuse, such as a missing claim or common cause. It has also the issues in work whose **next task has no gate line** (15 of 25 on this day); there the old name is empty.
3. For each issue in `merge-queue` the table has a line with the state `through`, whose column `commit` asks for `joined_commit`, the commit by which it was joined into `next`: no file of the ledger has it, and without it no delivery takes the issue (`not_through`). Empty means: not joined yet.
4. The PM fills the column with a member of `people.toml`, `nobody` (the task waits for a dispatch), or `old` (the agent is gone and only its past duty counts).
5. The switch refuses to go on while a line of an issue in work is empty, while one member has two tasks at work, while one is no active member of a fitting role, while lines with the same agent name different members, while a commit named in the table is not in `next`, or when a line does not fit what the files say now: an agent that went on meanwhile changes its line. Everything that does not fit is told at once, and nothing is changed.
6. **Wherever an agent is still at work, the line names a member**, who goes on with that agent as his attendance. A line of now asks none of the questions of a dispatch; `nobody` meets all of them later.
7. All lines of the past are entered before those of now, whatever their order, and a line that stands there twice is refused with both members.
8. A member on a line of the past gets that duty beside the old name, so that "not the own work" counts it. One on a line of now gets the task, a run and a token, without the questions of a dispatch: the work has begun already.

Figures of the past are by role; the names and records of members begin with the switch. The switch refuses to begin without a `people.toml` in force.

### 11.3 Malformed old records

A private word (3.4) in an old text does not stop the import, since the text is public already: `production` stands in 10 issue files. They are counted and listed. From then on the rule holds for what is entered.

Nothing is dropped and nothing is guessed: the old text stays in `import_file`, and each line below is in the report of the import.

| Found | Number | What the import does |
| --- | --- | --- |
| Priority as 1, 2, 3 or with words behind it | 112 | 1 = high, 2 = medium, 3 = low; the words become a comment |
| No size, no estimate | 35 | Empty; `estimate_missing` asks for it at the dispatch |
| Old state words (`merged`, `review`) | 975 | `merged` = done, `review` = doing; also `planned`, `running`, `ready-to-merge` |
| No valid `updated` | 583 | Time of the last commit of the file |
| The same heading twice in an issue | 8 issues | Two sections, kept apart by their position; the export writes both |
| `## ` inside a code block | T0657, T0666 | Text, not a heading: the import knows code blocks |
| Log lines without date and time in the usual form | 1,166 | Entry with the date it has, or that of the line before; order kept |
| Lines which go on from the one before | 1,191 | Part of that entry |
| Time lines in another form | 121 of 3,445 | Entry, not a session: no minutes are made up |
| `actual_min` is not the sum of its sessions | 344 of 994 | `actual_min` counts; the sessions are kept beside it, the issue is marked |
| Session left open in a closed issue | T0722, T0941 | Closed at the last log line |
| Ranges in `row-ids.md` which overlap | 28 pairs, 18 of them of different issues | With slice 4. Kept as they are and listed for the PM. `range_overlap` holds for new ranges only |
| Field twice, line without a field | T0103, T0461 | Last value counts; the line becomes a comment |
| File which is not UTF-8 | `docs/evidence/sql/T0384-afc.out` | Kept as bytes |
| Gate lines out of order in time | 9 | Order of the file counts, as in `gate.py` |
| Issues in work without claims | 22 | `claim_missing` asks at the next dispatch |

### 11.4 Mirror mode

The database is filled again and again while the files still rule, so that the last step is small.

| | Belongs to | In mirror mode |
| --- | --- | --- |
| Issues, tasks, reviews, the issues of sprints, links, marks, their history | The files | Within a minute after a file changed a pass writes **what differs from the last pass, and nothing else**: no table is built again, and no text is stored a second time. A request to change them is refused (`423`) |
| Roles, members (`people.toml` and the page), mapping (11.2), settings, templates; **goal and result of a sprint** | The service | May be changed, a goal and a result by the PM only: the board writes nothing before the switch. No pass touches them. A pass adds a sprint whose date it finds in the files, and never writes over or deletes one that has a goal |
| Test machines (slice 1f): samples, requests and turns, problems and their taking up, hold, free, drain, undrain, tidy, proposals | The service | Allowed: `POST /api/machines/…`, `/api/tests…`, `/api/problems/…`. They touch no issue. The PM may register (`hello`); a run for an agent (`new_run`) stays refused |
| Reports of test runs, tokens for each agent | Two folders outside of the database (6.3, 6.4) | Written from slice 1 on, not touched by a pass: they cannot be made up later |
| `import_key`: source, key of the row, id | The service | Kept, so that an id stays the same from pass to pass |

- **A quiet moment.** The files change every few minutes. A pass reads all of them and looks whether size or time of one changed meanwhile; then it reads again, at most 8 times, and else leaves it to the next pass 15 seconds later.
- **What is half written or on its way stays as it was**: a file without its head, the last line of a table without its end, an issue which is in neither folder between the two halves of a move. It is told in the notices, and nothing is ever deleted for it.
- Who works at an issue now stands in no file of the ledger. The mirror takes it from the agents (11.1): role and agent, never a user of the team, and the board says so. `pm wake` shows an issue in work without one as `NOBODY`.
- Keys: a task by its issue and kind; an issue by its number, a link by both ends and its kind, a sprint by its date. So an id is the same after each pass, also when the order of lines or `phases` changes. A task whose kind left `phases` stays, with the notice `unknown_kind`.
- A change of an agent (it began, it ended) writes no history: `holder` is worked out when it is asked for, and only a state which changes is a change.
- **A database from before this model is not converted but filled anew.** The server moves it aside (`pm-steps.db`), makes a new one, and carries over what only the service has, in one transaction before the first pass: goals and results of sprints with their reason, the members with role and retirement (made users by 2.1), the mapping (11.2), settings, and the versions of roles, words and templates. The history of these begins with one change "carried over from pm-steps.db"; the old history stays readable in that file. Runs and tokens are not carried: the PM registers again, and the numbers `R####` go on above the old ones. Assignments there are none in mirror mode.
- It does so only in mirror mode; in service mode it refuses to start and says that this change comes before the switch. Killed on the way, the next start begins again from `pm-steps.db`. `machines.db` is another file and stays.
- Goals name their sprint by its date, so a changed list of issues finds it again.
- Ranges have no mirror: they are imported once, with slice 4, and from then on `row-ids.md` is an export. `found.md` is not imported. The 大目标 of an issue is read from `epics.toml` until the switch, and is a field after it.

### 11.5 The switch

**Before it, in this order**: the new board on the live data in mirror mode; the user looks at it and **says yes**; what he can then do on it is there (slice B-3); the way back was tried once on a copy of the ledger; then the switch. The model of 3.2 is in the database before it: a database never changes from steps to tasks after the switch (11.4).

1. **Mirror**. The present board and scripts stay in use beside the new one.
2. **Compare** was done every hour before the switch by `pm-compare.timer`: the counts of 11.1; each task with its returns and the points of each open issue against `gate.py json`, `score.py` and `wake.py`. `gate.py` knows the four gates of an issue: 完成 is `pass`, 评审中 `submit`, 进行中 after a return `return`, everything else nothing. What the new model tells and the old scripts do not know (合并, 文档检查, 推送; a task begun by an agent; the worked-out state) was left out by name. `compare.py --live` took a copy of the database of the running service, and a difference counted when two looks, 25 seconds apart, showed it; one look without any was good. One line of each went into `~/.cobaltite/pm/compare.tsv`. `compare.py` and `pm-compare.timer` are gone; `compare.tsv` stays as a record. `install.sh` and `uninstall.sh` remove leftover `pm-compare.service` and `pm-compare.timer` units from the user's systemd folder and run `systemctl --user daemon-reload`; a rehearsal (`PM_SUFFIX`) leaves them alone. `pm-server switch` still reads the last line of the file beside its database and refuses when it is missing, older than an hour or has unexplained lines, unless the PM says why: `--explained "…"`. **No open issue has a notice `file_ahead`, `file_behind` or `no_task_begun`** which the PM has not looked at: after the switch the worked-out state rules.
3. **Prepare**: changed texts of the skills, agent files, rules and the ledger README on a branch: ids `T1213-3`, the words issue and task, a delivery as an issue; not yet the options which 2a asks for (4.10); the team and the mapping.
4. **The moment**: directly after a 推送, when the fewest are at work. The PM gives out nothing new.
5. The server is stopped, and `pm-server switch --from <table>` does, in this order:
   1. makes the file `pm/switched`, which is taken away last: it stands as long as anything is closed. The **writing** scripts (11.6) look for it, name the new command and end with 2. So no script is changed at that moment and none has to be put back; the lines which look are on `main` before;
   2. takes the write permission from `tasks/` and `tasks/done/`, **folders and files**. The files alone are not enough: `sed -i` and `os.replace` change a read-only file, because they put a new one in its place; with a read-only folder they fail. The exported files of the top folder (`gates.tsv`, `returns.tsv`, `scores.tsv`, `batches.tsv`) become read-only, **the top folder itself stays writable**: with a read-only folder a `git merge` which changes a tracked file there, such as `README.md`, stops half done (`unable to unlink old README.md`);
   3. imports what changed since the last pass, until two looks in a row find nothing new; somebody who goes on writing for 10 seconds makes the switch refuse;
   4. renders the export and compares it with the files, byte for byte, and puts everything back as before if one differs (as the comparison with the files had shown before);
   5. changes the mode and carries out the table, all in one transaction, writes the first export, and prints a token for each user who has a task. The 大目标 of `epics.toml` become fields. **What the screens told from the files becomes rows in the same transaction**, so that every page says the same before and after:

      | From the files | Row |
      | --- | --- |
      | Why an issue is 受阻 (`wait_reason`, else the line of the PM) and since when | An open flag of `server`. It ends when the issue is taken up |
      | The kind of work which a line under `## Time` names | The time belongs to that task (`session.task`); the sum of the issue is the same |
      | Who merged and who read the docs of a delivery, and that its test came back (`## Tasks` in `it/B###.md`) | The hand-over or the return, by `merge-tester@B309`, with its time and commit |
      | A task that was begun: by an agent (11.1); its issue `running`, with a time that names the first open task or one of its author still open; a full test of a delivery which the pool tells | 进行中, **also when the table says `nobody`**, with an ended assignment of the old name from then on. A dispatch gives it to somebody |

      The branch and folder of a delivery (`batch309`) are asked of git as long as it has them. These changes have the verb `keep`: they are written into no old file, since they come from there. From here on a task is begun only by `start` or on the board
6. The server is started; `--write-ledger yes` in its unit is accepted and inert (11.7). The PM sends each running agent its token and the path of `pm`, and merges the branch of point 3 (the commit which holds the texts back is reverted).
7. The server compared the hashes of all exported files every minute until the export stopped (11.7). A difference was `FOREIGN` in `pm wake`, with the lines. The export is stopped: no file of the old ledger is written or committed by the server, and no `FOREIGN` line is made; `write_the_files` keeps the check for a manual export and the tests.
8. The buttons of slice B-3 work from now on, since every page asks for the mode.

An agent that still writes the old way gets an error with the new command, or, in the top folder, is found within a minute. Points 5.1 to 5.5 take minutes; no agent has to stop. `selfcheck/`, `studies/`, `it/`, `README.md`, `found.md`, `row-ids.md` and `wbs.md` stay writable. A branch must not change files in `tasks/`, as today (rules for the ledger in git): its merge would stop there.

### 11.6 Which scripts go when

The present board read the ledger through scripts, so they stayed until the screens replaced them; after the switch they ran on the export, which speaks the old words (11.7). The old scripts, the export files and the old board crate are retired with the ledger cleanup; `pm` and the service replace them. The table records when each was in use before the retirement.

| Script | At the switch | Goes with |
| --- | --- | --- |
| `gate.py` `submit`, `pass`, `return` | refused by `pm/switched`, names `pm` | slice 1e |
| `new-task.py`, `new-task.sh`, `review.py`, `batches.py` | refused, name `pm` | slice 1e |
| `wbs.py`, with `wbs-tasks.md` and `wbs-nodes.tsv`, which it writes | stays, on the export | slice 4 |
| `gate.py` `list`, `check`, `push`, `proof` | stay, on the export | slice 1e, when the skills name `pm` |
| `wake.py` | stays | slice 1e: `pm wake` |
| `batch-check.py` | stays | slice 2a |
| `progress.py` | stays | slice 5: `pm report` |
| `gate.py json`, `score.py` | stay; read by the board | slice 5 |
| `burn.py` | stays; the board runs it. Its two files `burn.tsv` and `burn.svg` stay writable and are not exported until then | slice 5 |
| `rebuild-board.js`, `network.js` | stay; the board runs them on a copy in `~/.cache` | slice 4 |
| `flow.py` | stays | slice 5 |
| `web/`, the present board | stays beside the new one until the user says that it can go; from the switch on it only shows the export. Its views AOE and AOV are empty when `network.js` has gone; they are in the timeline | when the user says so, at the latest with slice 5 |

### 11.7 Export

**The old export is stopped.** The server no longer writes or commits `.claude/ledger` by itself, and `--write-ledger yes` is accepted and inert. The database is the single source of truth. `store.export`, `write_the_files`, `commit_the_files` and `export --to` stay for tests, a restore and a manual export in another folder; the rules of the format below are those of `store.export`. The history of the old task files (the last commit of each hour since 2026-12-22) and the state of the database at the last change the old files reflected, with the progress of the files as they stood, are kept once in the setting `chart-history` (change `chart_history`) when the charts are first made, so that the figures before the switch keep the history of the files with the priority the database gave them (7.8); the historical high-priority series follows the database's priority and may differ from what the old scripts printed, which read the whole `priority:` value as high or not. Every change after that sequence is replayed once from `change`. When the old task files or their git history cannot be read, the charts refuse and the database records that the backfill was not made; with no git history of old task files at all it records `without_git` and uses the database history alone.

- **Each file is the one that was there last, with what was changed here since**: fields, texts, lines of log and times, lines of the tables. What the service does not know stays as it is, and a file of which nothing changed is the same byte for byte.
- The server writes the ledger's own format back to `.claude/ledger`: issue files, `gates.tsv`, `returns.tsv`, `scores.tsv`; `row-ids.md` and the tree of `wbs.md` from slice 4 on; and new files in `pm/` for what the old format cannot hold:
  - `pm/<id>.json` for each issue and sprint which was touched here: its rows as they are, one a line, without the counters of this database; and the sum of its old files as they were written with it;
  - `pm/users.jsonl` and `pm/runs.jsonl`. No token and no hash of one is among them;
  - `pm/templates.jsonl`: every version of each template. An issue goes on with the version it began with, and `main` has only the last text.
- **Nothing is lost on the way back and forth.** An import reads `pm/` too. When the old files of an issue are as they were written, its rows count, so every column comes back. When somebody changed them since, the old files rule, and the rows give only what those cannot say: `first`, the words of the user, estimates beside the main one, other links than commits, waivers, comments, the tasks of templates which `gate.py` does not know. A test compares every column of every table; one that is not to come back stands there with its reason.
- **The history (`change`) does not come back.** It stays in the database and its backups; the files hold the last state, and git what they were before.
- **An entry of an item with a file in `pm/` keeps its number**, since answers name it (slice 2a), also when somebody changed the old files. So an answer stands at the same item, or at a task or the issue of it. An entry without a number gets one above all in the files. In a database which already gave the number to another item, as a trial beside the real one can, the entry gets a new one.
- An empty database takes the versions of the templates from the files, under their numbers. A text which is on `main` and not among them comes after them as the next version.
- The names `Log` and `Time` are refused for a text, since these sections of a file are tables here; so is a line break in a field of the head.
- **`state:` is written only when it was changed here.** The import keeps for each issue the word of the file and the state which it worked out. As long as no task, flag, push or 不做 of this issue was changed in the service since, the line stays letter for letter, also where the two differ (T1152 says `todo`, and a task of it is done). What the switch itself does with a task which an agent had begun (11.5, 5.5) is no such change. So the export of an untouched ledger is the same byte for byte.
- **The new model in the old words.** A changed state is written as the ledger README has it, from the tasks, the flag and the push:

| Issue | `state:` |
| --- | --- |
| 受阻 at the issue | `blocked`, with `wait_reason:`: the reason, and for whom or what when that does not name it; empty when it is taken away. A flag at a task alone stands in the log |
| 待办, 进行中 | `todo`, `doing` |
| 完成, not pushed | `merge-queue`, whatever `done_before_push` says |
| Pushed; or 完成 without a push | `merged` |
| 不做 | `dropped` |

- A transition of a task with the kind of a gate is a line of `gates.tsv` (`submit`, `pass`, `return`, with "to" for the task at fault); `reopen` a `return` and `leave_out` a `pass` with the words below. Transitions with other names have no line. Those of `B309-1` and `B309-3` are the lines `itdesign` and `it` of `B309`; 合并, 文档检查 and 推送 have none, and `it/B309.md` is not written by the service.
- The link 包含 is a line of `batches.tsv` and the field `batch`; `sprint` and `from_sprint` are the dates of the sprint and of the one before. Links 等待 are `depends`, links `after` the field `after`. 大目标, `due`, comments which ask and everything else stand in `pm/<id>.json`.
- It is written one minute after a change, only the files that differ. The server gives itself the write permission in `tasks/` for that moment.
- It is committed every hour with changes while the present board stands, because that board takes the times of the issues from the commits; then once a day and at each push of a delivery.
- **The commits pause from the first join into `next` until the push**: as long as an issue is joined and not pushed, or a delivery is open. Otherwise `main` would move away from the tree that is tested, and could not be fast-forwarded. The files are written meanwhile; the first commit after the push has them.
- **Files** (4.9): their rows are in `pm/<id>.json`, also number, sum and size, and the comment of a report stands with the comments. The content is not exported. An import into an empty database finds a content by its sum in the folder; else the file is there as "content not here".
- `pm/switched` is no part of the export: the import does not read it, and it gets into no commit (`.gitignore`, and left out by name), since a stash or a reset would bring it back and close the scripts.
- `tools/pm/people.toml` is written when a member was changed on the page: only the entry which changed; order and comments stay.
- Each commit has only these paths, only on `main`, and not while a merge is going on there. It is pushed with the next delivery, as today.
- `gate.py` knows no reopening without a verdict, and no task that was left out: they are written as a `return` and a `pass` with the words "opened again" and "left out". They do not stand in `returns.tsv`.
- A heading `## ` within a text is written as `###`, since it would begin a section.
- A server wrote and committed only with `--write-ledger yes`; the periodic write and commits are stopped and the flag is inert, so a trial never touches the ledger either.
- A file changed by hand is not overwritten until the PM has taken the change over or thrown it away. What should stand there is kept, and written as soon as the file is again as it was written last.
- `export --to` writes a whole ledger into another folder and refuses the ledger itself and folders in or around it, by whatever name they are called, before it makes a folder.

### 11.8 Way back

**The way back to the old ledger is closed.** The old export is stopped (11.7) and the old tasks, tools and board are retired, so `pm-server switch-back` does only the recovery of a switch stopped on its way (below); when the service rules it refuses: `The way back to the old ledger is closed: the old files and tools are retired (tools/pm/DESIGN.md, 11.8).` When the files already rule without `pm/switched`, it says `The files rule already.` `uninstall.sh` still refuses after the switch.

**Killed on the way**, the switch can leave files closed which still rule: the mode is mirror and `pm/switched` stands. `pm-server switch-back` sees that by `pm/switched` in mirror mode, opens the files and folders, takes the mark away, follows the files again and changes nothing else; until then `pm wake` says `SWITCH` and names `pm-server switch-back`. A test stops at each place where something is left. The work goes on with the files at once. What the old scripts do not know stays in the database and in `pm/`: runs, versions of texts, and what later slices add. A switch killed after the mode changed to service is a completed switch: the service rules, the files stay closed with the mark, and `switch-back` refuses as above.

- Back to the mirror (`set_mode mirror`) is refused while changes are not exported: the next pass would lose them.
- Another switch after it is the same as the first one, with a new table.

### 11.9 Backup

| What | When | Kept |
| --- | --- | --- |
| `VACUUM INTO` a new file, a consistent copy of the running database ([sqlite.org](https://www.sqlite.org/lang_vacuum.html)) | Every hour with changes; before each change of the table structure | The last 8, and the last one of each of 7 days: 14 at most, about 0.8 GB, in `~/.cobaltite/pm/backup` |
| `copy-to-s3.sh`: the newest of these, packed, in the private S3 bucket which holds the backup of `reference/`, under `pm/` | Once a day; when it failed, again each hour | One file a day. Nothing is deleted there |
| The files of 4.9. A content never changes, so no copy an hour is needed beside it | With the copy to S3: `copy-to-s3.sh --files` sends those which are not there yet, under `pm/files/`, and compares size and number afterwards | Nothing is deleted there |
| Export in git (stopped; the history stays) | See 11.7 | For ever |

The name of the bucket stands in `~/.cobaltite/reference-bucket`, not in this repository. The script sends only a database that is whole, and looks whether what arrived has the size of what was sent. It needs the right to write, read and list below `pm/` in that bucket (`PutObject`, `GetObject`, `ListBucket` for that prefix), which the role of the development machine does not have yet. **Until the user has given it** the unit has no `--copy-command`: the copies of the last 7 days beside the database are the only ones, and `pm wake` says so for one hour a day, from 09:00. `copy-to-s3.sh --get <day> <file>` fetches one. **Until then the files have no second copy**, as everything on this disk. The folders `spool` and `usage` are not copied.

`pm-server restore --from <file>` works with the server stopped, which a lock beside the database proves, and moves the present database aside.

- **Numbers go on above the highest one in use**: of the database restored; of the change history of the present database, every id it ever touched; of the git history of `.claude/ledger/tasks` and `.claude/ledger/it`, also the task files deleted since; of the files in the working folder and of its last commit. A `T####`, `B###` or `R####` given after the backup, which may stand in a branch or a commit already, is not given twice.
- It lists the issues changed in the present database after the last change of the backup (from the `change` rows with a later time, read before the present database is moved aside), or, without a present database, those named by task-file commits after that time, for the PM to take over.
- Tokens given after the backup are void: `pm resume --new` for their users.
- It looks for the content of each file (4.9) and lists those which are missing. The numbers of files go on above the highest one, too.

Every backup is opened and checked (`integrity_check`, number of the last change) right after it was written. A failure, also of the copy to S3, is a line in `pm wake`.

## 12. Tests

All run on the development machine. The slice in which each begins is behind it.

| What | Proof | Slice |
| --- | --- | --- |
| History | The rows of `change` replayed from an empty database give the same tables, after each request that changes something | 1a |
| Lost answer | Each changing request sent twice with one key: changed once. A repeated dispatch gives the same run and no token | 1a, 1b |
| Each rule of 4.3 | A table of cases: a small set of data, a request, the expected status, code, message and unchanged data. One row where it refuses and one just beside it where it does not: for `claim_overlap` a design, for `depends_open` a reviewer. The test fails if a code of a finished slice has no row | 1b, 3, 4 |
| Tasks | Each transition of each workflow, and each pair of states without one: refused | board |
| Permissions | Each permission of `roles.toml` with each role: the answer is the table of 2.6 | 1b |
| No token | Every changing command without `-t` is refused, also when token files, variables or an active PM exist | 1b, 1d |
| Tokens | Void after the end of the run, after a new run and after a retirement. No token in database, log or export | 1b |
| One task for one user | Two dispatches to one user at the same time: one succeeds. Each line of the second table of 2.2 | 1b |
| Opening again | Each line of 4.2, with a bound and with a released author | 1b |
| Not the own work | Each pair of duties of each template with the same and with two users of one role; after a retirement; after a new run; the integration test with the author of one issue of the delivery | 1b |
| Sprint | A clock that is moved over 09:00: with and without a goal, with issues in each state, with an open delivery, after a server that was off at 09:00. State, tasks and users of the issues are the same after it | 1b |
| Comments | Written and read on each kind of item, with user, run and time; many at once | 1b |
| Mentions | A member at work, idle, ended and gone, a role, 项目经理, an issue, an unknown name; the user by the PM (in 等您处理 until opened) and by an agent (to the PM, then passed on); a question to him, opened and not answered (stays): where each is told and when, until when; a role given to a member; `@林舟` and `@Java 工程师` typed by hand; edited: earlier text in the history, unread again. The words "the user says" in a comment of an agent give no `USER` line and no permission | 2a |
| Blocked | Without a reason, without `--for`, with "user" instead of a question, with an unknown item: refused, state unchanged; each kind of `--for` as it is shown; from before: an imported one with a reason, one with `--until`, one with a reason only (who is "未记录"), one with nothing; **what the refusal for "user" says is done word for word with the token of a specialist, and then the block goes** | 2a |
| 要点 | `submit`, `pass`, `return` without, with 4 lines, with English only: refused, together with a missing log in one answer; a line of 200 characters whole; there and back through the export; of a report after each of the three, after `block`, and of an old one ("没有要点"); a page changed after its summary | 2a, 7c |
| Board | A card for each state of each workflow; two states in one column; a flag at the task, at the issue, at both; a holder quiet for 29, 30, 119 and 120 minutes; with a sprint, an empty sprint, none; 完成 and not pushed with the line `true` and `false` | board |
| `workflow.toml` | Each of the eight faults, alone and all at once, with its line; a file with a fault after a good one; a state replaced with tasks in it, and without its line; `return_passed` by the reviewer of a later task, and of an earlier one (refused); each workflow from start to end; `submit` by the PM for an agent which ended | board |
| Agents and tasks | The five conditions of 11.1, one row each with an agent which just fails it; one which ended, with `doing` in the file (进行中, 无人) and with `todo` (待办); a design handed over in the minute in which the code agent of two issues begins; `general-purpose` at a `tool`; an agent which names two issues, both `doing` (both 进行中) and both `todo` (the first); `blocked` and begun (进行中 with 受阻); `merge-queue` without a gate line (完成, 未推送, told) and with some | board |
| Ids | Two passes; `phases` in another order; a `batch` taken away and set again: the same ids, and only the link changes | board |
| Deliveries as issues | Two under way; 推送 before each task and with a carried issue in review: refused; done: every carried issue has the same time; an issue taken out, added, opened again; carried twice: refused; B309 from the ledger with its gate lines, with each line of the PM, one of a wrong form, and without any | board |
| Old database | With a goal, a result, a retired user and a mapping: all there afterwards; empty; killed in between; in service mode | board |
| Questions to the user | Asked by a specialist: `NEEDS`, not yet in the list; passed on, answered by the PM instead; a flag waiting for the question stays `BLOCKED` `{why}; waits for #{n}` after the answer too (6.1a rule 4), and `pm unblock {id}` takes the flag away. Asked by the PM, answered on the screen, by `--told`, withdrawn; a report which needs something: `NEEDS` until a question or a reason; the list has all that are open with `asks = user` and no other. An issue proposed by an author: made, linked to one that is there, refused | 2a |
| Agent ended | Transcripts and `meta.json` files made for each line of the table in 2.3 | 1b |
| Concurrency | 20 clients with random requests for a minute: no lost append, no number twice, no rule broken in the end state | 1b |
| Members | Each fault of 2.1 alone and all at once, with its line; a file with a fault after a good one; a change on the page, then a load of an unchanged and of a changed file: nothing of the page is lost; the same field in both; an id given again; retired with a task; a change without a reason; by an agent: refused. **No request, no import and no load of the roles makes a member**: the list has exactly the entries, after 100 dispatches, and in a database which had `pm`, `wbs`, `coach` and one made user; what `pm` did is of the member | people |
| One agent, one member | A second link by hand, by `dispatch --agent`, by a token in a message, and in the table of the switch: refused or told, with the name | people |
| Names of old records | An agent id with and without a file of `usage`, a role, `reviewer-T1149-1`, `pm`; two agents of one role in one issue | people |
| Dispatch without a free one | `nobody_free` with who is busy; a role without a member; the task shown as waiting, and among those to dispatch when one is free; one added by hand; a new agent as the same member | people |
| Templates | Each template file is read; one issue of each goes from start to end; one with a fault is refused with its line | 1b |
| Recorder of tokens | A made transcript with an answer in several lines, two models and a broken line: the kept file has each answer once, and says that a line could not be read. Run twice: the same file. No text of the transcript in it | 1d |
| Tokens of AI | The same transcript with two assignments: the counts by hand for each task, "unknown" for the broken line; the files kept since slice 1 give the same counts as the transcripts still there | 2b |
| Same figures on a frozen database | The charts on a copy of the real database: `burn`, `ages`, `estimates`, `load`, `path` and `wbs` compared with the git history before the change (each point equal, within float summation order; the whole point at the takeover, all and high, the same from the git history and the frozen database; the high series uses the database's priority and so may differ from the old scripts' high series for old file values such as `high (Japanese)` or `1`), the history kept once in `chart-history` from the database state at the last exported change with the files' progress, and every change after it, also one made after the last export, replayed once on top (7.8) | charts |
| Points | Against `score.py` for all open issues, at the switch trials. The only differences allowed: written code is a state here (6.1); the hours left follow from the tasks, not from the figure of the file | 1c |
| Import | The counts of 11.1 for what slice 1 imports; no sprint before 2027-01-01; the parent of each issue; a small folder with one file for each line of 11.3 and its expected result. Ranges the same in their slice | 1c, 4 |
| Mirror | Two passes over the same files give the same tables and ids; team and mapping survive a pass; a goal written between two passes is still there after them, also when an issue of that sprint was added or taken away in the files; every other change is refused | 1c |
| There and back | Import, work of every kind, export, import again: every column of every table is the same, or stands with its reason in a list; a column which the work leaves empty fails the test. The export still writes the old words (gates, scores, files); the old scripts are retired with the ledger cleanup | 1c |
| Backup | Restore of an hourly file; the server starts and has the last change. A restore of a file that is older than the export: the next issue, delivery and run get a number above the highest of the export; with the old task files absent, the floor comes from the present database's change history and the git history of deleted task files, and the newer issues from the `change` rows after the backup | 1c |
| Files | Each kind at its limit and one byte above; a wrong first byte; the same content twice, at two items; the server killed after the content and before the row; a name with `/`, `..`, a line break; newest by `made`, not by `at`; a log in Shift_JIS comes back byte for byte; withdrawn; 80 % and 100 % of the whole, a report at 100 % | 1g-1 |
| Files: safety | The head of each answer, for a text with `<script>`, a file named `a.html`, one which is not UTF-8, an SVG as picture (refused) and a wrong `Host`. Each kind of secret in each form (HTTP, JSON, JSON in a text, YAML, shell, XML, an address), a text of two bytes a letter, zero bytes and colour codes before, in and behind a key, a key and its value on two lines, something compressed; each kind of secret and private word: refused with its line and without the word; by the hook, in the report and in the comment. No bytes in history, events, export and server log | 1g-1 |
| Hook | `node --test`: the two events as the documentation gives them; no `agent_id`; broken input; a text above 1 MB; no folder, one that cannot be written, a full disk: always exit 0, no output, less than a second. The file has its six fields, no transcript path, and is for this account only | 1g-1 |
| Which text is a report | An agent waits, hands back and stops: one report, with the service there, and with the service away until all is over; it waits twice, and `finished` comes 90 seconds after the stop; one without the tool; killed while it waits, 24 hours; the same file twice; a broken file before a good one | 1g-1 |
| Whose report | A run in work; one ended by its own verdict; a second issue by `--agent`, by the token in a message, and by a message alone (`UNPLACED`, not the first issue); a message to an open run which names another issue; **a second issue by a message alone, then the notice of a finished command, then the report: `UNPLACED`; a verdict, a notice, the report: at the task of the verdict**; each of these messages as a `user` line and as `queued_command`; an unknown kind of origin; linked by hand after the report came; a helper without a run; an agent of an agent (nothing); an id without `meta.json`: its end nothing, its hand-back `UNPLACED`; a report of nobody known laid at a task and at another (`server`, or the member of its role who had the task; the head names the task); one that cannot be kept (the others come). `NO-REPORT` just before and at 10 minutes after the last message | 1g-1 |
| Comment of a report | A report with all lines, with none, with one of 5,000 characters; `@pm`, `@nobody` and "the user says" in it: no mention, no `USER` line, no permission; no state changed. Six reports after a question: `pm brief` still has the question | 1g-1 |
| Logs of a hand-over | Logs only in `selfcheck/`: taken in, counted, seen by the reviewer; handed over again unchanged: not taken twice; one that is missing, red, older than the code by `made`, with a secret; a newer log after the hand-over does not change what counted | 1g-1 |
| Cost of a report | A made agent with two hand-overs at one task on one day, two models, one with a price; the last answer missing in the transcript at first, and for 10 minutes; author and reviewer at one issue with runs of their own; a run without a task; one still under way; a size without a price; no run on a machine; a part before the recorder. Counts by hand, "not recorded" in each case and never 0 | 1g-2 |
| Sharing out | A made day in which a machine is held and idle, has a full test and a run of an issue, two runs, nothing: each minute once, and the parts are the whole. The same sums on the pages of issue, delivery and sprint | 1g-2 |
| The PM's session | `hello` with and without the variable; two session files with the same answers: once; no session: "PM: not recorded" in day and sprint | 1g-2 |
| Reports for the screens | 测试机: a machine which does not answer, one held, one drained, a run whose script is gone, a command with a secret, no report at all. 成本: a run over midnight, an agent of two issues, a count which is unknown, a day without money, one without a record, what is no day; with and without the session of the PM, one begun as nobody; the money of the day before just after midnight, a database without the table of the money. 时间线: the time of a reviewer, a return, a review which goes on, hours over midnight, an issue of which nothing is known; the forecast is null though an old `network.md` is there | screens |
| Charts | A small database whose history is in `change`: two changes in one hour, changes of the hour of now, another estimate, another priority, left out, opened again, no estimate; a sprint named after its begin, with a goal in both forms, before and after 09:00, one of the service; no history; the old task-file history kept once in `chart-history`, read after the files and git are gone, with a change after it replayed on top; the whole point at the takeover, all and high, the same from the git history and the database, with old file priorities `high (Japanese)` and `1` counted high as the database did; no git history of old task files recorded as `without_git` and the database history alone used; a change after the last export and a new issue replayed by the backfill; a task passed after the backfill worked out again from its template; missing old files or git refused and recorded as not backfilled; `switch-back` refused by the program when the service rules, opening the files of a switch stopped on its way, and the wake line naming `pm-server switch-back` | screens |
| Warnings | The three counts of `pm wake`; each figure of 6.2 just below and at its threshold; nothing is refused | 1d, 2a |
| Commands | A session with each command and what it prints (`cli/tests/commands.txt`), with the refusal and the version of a text; the server away; `TZ=Asia/Tokyo` and `CLAUDE_CODE_SESSION_ID=commands-test-session` fixed and the two sprint channels of today and tomorrow written `Sprint <today>` and `Sprint <tomorrow>` (12.1). A command which is not in the session fails the test. `pm check --push` refuses in each case in which `pm delivery push` would, and only then. The commands for the skills: `pm report [B###]`, `stats burn`, `stats flow`, `stats returns`, `stats cost`, `path`, `tree [id]` | 1d |
| The brief's six sections | `pm template brief` plain and `--json`, without token and server; `pm new --brief` and `pm result --section Brief` refuse each problem alone (text before the first heading, unknown heading, twice, out of order, empty, missing), the raw template with its comments unfilled, and a brief without any heading, with exit 1, the message and details, nothing sent or changed; `pm new` without `--brief` prints the `! no brief` line; `pm result --append --section Brief` exit 2; a valid brief by a member refused by permission; `pm brief` and `pm show` render a valid fixed brief whole with its headings, flag a fixed brief with an empty or unknown heading written by the page, and show an old brief as before; a `### ` heading survives export and import in the ledger file | cli, 1d |
| Reports of tests | `pool-run.sh` with a false `pool.sh` and `ssh`: with a full disk at the spool, without the folder, killed in the middle. The exit code and output of the test are the same each time; the files are complete, or the end is missing | 1d |
| Switch | On a copy of the repository, with three programs that go on writing, in `tasks/` and in the top folder: one appends, one replaces files (`os.replace`, `sed -i`), one gives itself the permission first. Each of their lines is in the database, was refused to the program, or is shown as `FOREIGN` within a minute. Killed at each place of the way there and back | 1e |
| Export after the import | A ledger with one issue each of: `todo` with a task done, `merge-queue` without all passes, `doing` without a task on record, `planned`, `review`, `ready-to-merge`: the export is the same byte for byte, also after the switch. Then `start` at one of them: only its file changes, and its `state:` with it | 1e |
| Buttons | Each of those of B-3 in mirror mode, after it, and stopped by a rule: its words; the user begins a task and names a user; a card dragged where no transition leads; the next sprint while one runs | B-3 |
| Options before 2a | `submit --summary`, `block --for`, `propose`: taken and kept; without them nothing is refused | 1e |
| Merge after the switch | On the same copy: a `git merge` of a branch that changes `README.md` of the ledger, and a fast-forward of `main` to a tested tree with export commits, both go through and leave a clean tree | 1e |
| Pause of the commits | An export during an open delivery is written and not committed; `main` can be fast-forwarded to the tested tree; the first commit after the push has the changes | 1c |
| Machines: choice | On a clock which the test sets, as all rows here. A table: machines, runs, requests, the expected machine, place or `not_known`, and the reason: full by runs, full by load, just below; wish and last machine at half; starting, silent, drained, held, under a full test, disk; minutes left just enough and one fewer, for a command seen before and one never seen; a report of 2 minutes and one older **while the service answers**; two requests in one second; the delivery first; one that waits passed by one that fits | 1f |
| Machines: reports | A false `pool.sh` and `ssh`: one machine silent with and without a banner, all silent at once, the reporter killed, `pool.sh` failing, a machine from `up` until it is ready, the disk at 80 %. The report files kept since slice 1 are read once and completely | 1f |
| Machines: `pool-run.sh` | The service hanging, away, answering nonsense or `not_known`: it goes its own way, after 2 seconds at the latest, with the exit code of the test; after a wait at the service it looks again which machines there are. Asked only after the lock of the worktree; `POOL_THIS`, `POOL_FIRST`; a machine whose locks are all taken, once and twice; a script killed while it waits; `reserved` changed by hand | 1f |
| Copy | `copy-to-s3.sh` with an `aws` which keeps the files in a folder: there and back, a failure, half a file, a broken database, no bucket; from 1g on the files: only the new ones, one of the wrong size. A failed copy stays in `pm wake` until one arrives | 1e |
| Comparison before the switch | The last one clean and new; clean and older than an hour; with one unexplained: only the first lets the switch go on | 1e |
| Putting in place | `install.sh` and `uninstall.sh` in a home folder of their own: there and back, only the service, refused after the switch, without the `pool-watch.sh` of before and without an answer of systemd; a broken database | 1f |
| Machines: problems | Each just before and at its limit, with its one owner, and its end. **None** of them for: a held machine without work, a full test under way without a run of `pool-run.sh`, a machine that is starting, a network fault for `silent`, overload. A held machine freed at the push, at giving up, after 20 minutes without a request with the problem 5 minutes before, and not while something of the delivery runs or waits; not asked for again until the delivery asks. Taken up: nobody is woken again, after 10 minutes the PM. In mirror mode: each request of 1f goes, an issue stays refused; `wake.py` with the service there, hanging and away. A proposal beyond the number and beyond the money, with the hours still to come. Nothing of issues with the token of the dispatcher or of `pool`; no start and no end of a machine by anybody but `pool.sh` | 1f |
| Bottleneck, productivity | A made week with known waiting times. No answer of the API sorts or compares users | 2a, 5 |
| Screens | Vitest for the parts which compute; Playwright for one way through each screen, among them a refusal and an event from another client. Always against `pm-server --test-data`: the test refuses to begin when the server has other data | 2a to 6 |
| Screens in the binary | R1 to R15 of 9.13: `GET /` and every embedded file with its type and the three headers (`Cache-Control: no-cache`, `ETag`, `X-Content-Type-Options: nosniff`), SPA paths, missing `/assets/…` 404 and not the page, non-GET 404, `/api` 404 unchanged, wrong Host and empty Host, check order (Host, method, lookup, `If-None-Match`), `If-None-Match: *`, 304, HEAD headers, JSON refusals without the three headers, a change of `dist` rebuilt, the build without `dist` (also through `cargo test -p pm-cli`) and the borrowed data of a debug build; `install.sh` builds the screens after the recovery block and before cargo, with the exact refusal message and nothing more touched when they do not build (`install_test.py`); `cargo test -p pm-api` catches a stale `types.ts`, `tsc` catches a screen that does not follow | B-2 |
| Conductor | The table of 17.13 with a fake `claude` script: config, identity, tables, wake line, review loops, sessions, report, signs, hooks, budget, concurrency, retries, stuck, restart, PM wake, chat, dispatcher, off; the model of 17.14 | cd-1, cd-2 |
| Code API (places, tree, file by place, refs, diff, graph) | Rows C1 to C49, C78 and C85 of 9.14 in `core/tests/code.rs` and `server/tests/code.rs`: places and issue mapping and label; tree of main and worktree with directories first, ignored, secret, symlink and deleted files absent; `/api/file?tree=` for tracked, modified, untracked, unknown place, traversal, secret, masked field (including manual false), notes and chunks, and the existing leads tests unchanged; refs sorted and masked; diff list (short 10, subject masked) and unified text, renamed by old or new name with both names in the pathspec, path matched before the 500 cap, secret path absent, 500-file and 512 KB cuts, order of from, to, path; graph argv (`--program` separate) and project root absolute, program echoed as asked, name check, tool missing, exit, timeout in configured whole seconds, no graph, caps, masking, two at once, temp folder beside the database removed; missing required query fields 400 | B-4 |
| Code screen language service | Rows C50 to C56 and C87 in `server/tests/lsp.rs`: wrong Host 400, unknown place 404, missing/foreign Origin 403 before any spawn (fake lsp marker file absent), missing place 400, relay both ways over a real port with `awc` (text forwarded unchanged, the stated limit), cap 4 close 1013, missing binary 1011, child exit and client close, bad frames, two sessions; the LSP client in `web/src/test/lsp.test.ts` with a fake socket and a fake monaco adapter (initialize rootUri null, didOpen URI, didClose on switch, markers, definition with one and several locations, hover, server request null, close clears markers, retry) | B-4 |
| Code screen | Rows C57 to C73, C77, C79 to C84 and C86 in `web/src/test/cobol.test.ts`, `names.test.ts`, `graph.test.ts`, `lsp.test.ts`, `code.test.tsx`, `links.test.tsx` and `web/e2e/code.spec.ts`: tokenizer by `monaco.editor.tokenize` in jsdom; page with the editor module mocked; Playwright against `dev/trial.py` extended with the code fixture and no WebSocket: menu, lazy chunk (dist check: editor chunk >3 MB, worker, entry without Monaco), read-only editor, line highlight, masked/big notes and banner, place switch, diff (list, Monaco diff, unified fallback), graph panel (no live LSP, live LSP without a program), commit view, places and tree refusals, retry, non-COBOL no socket, several definitions, line comment, links to `/code` with six extensions and the `/file` button, 问题 panel; `npm run build` passes `tsc`, R12 of 9.13 stays green | B-4 |
| Code screen read only | Rows C74 to C76: `POST` on `/api/code/*` 404, no token for reads, no new code of 4.3; `/api/file` without `tree=`, `/api/commit`, `/api/resolve`, `/file` and the five existing leads tests unchanged; trial fixture with every endpoint and the banner | B-4 |

### 12.1 Zone and environment of the tests

The service shows and cuts times in the zone of the machine (3.3: times are UTC seconds shown in the zone of the machine; 4.4: a sprint begins at 09:00 by the clock of this machine). Tests fix that zone so the same `cargo test` gives the same result on the JST development machine and on a UTC pool machine:

- One shared helper file `core/tests/support/zone.rs` (edition 2024) holds `pub const TZ: &str = "Asia/Tokyo"`, `pub const SESSION: &str = "commands-test-session"`, `pub fn pin_zone()` and `pub fn fix_env(command: &mut Command)`. `pin_zone` runs once per process (`std::sync::Once`): on Unix it calls `unsafe { std::env::set_var("TZ", TZ) }` and then `tzset()` (declared `unsafe extern "C" { fn tzset(); }`), because glibc caches the zone until `tzset`; elsewhere it sets the variable only. `fix_env` sets `TZ=TZ` and `CLAUDE_CODE_SESSION_ID=SESSION` on a spawned command. `core/tests/support/mod.rs` declares `mod zone;` and re-exports `pin_zone`; `cli/tests/commands.rs` and `cli/tests/notices.rs` include the same file with `#[path = "../../core/tests/support/zone.rs"] mod zone;` (each file is a separate test crate). No other test calls `set_var("TZ")` or `tzset`.
- `Test::empty()` (`core/tests/support/mod.rs:284`) calls `pin_zone()` first, before `Store::open_with_clock`, which covers every core integration test built from `Test::empty`, `Test::new` or `Test::with_issue`. `cli/tests/commands.rs::World::silent` (:64) and `cli/tests/notices.rs::World::new` (:68) call `pin_zone()` before `Service::start`, so the in-process service of both CLI test worlds reads the pinned zone. Every `pm` spawned by a CLI test world gets the pinned environment through the same helper: `commands.rs::World::base_command(&self, address: &str, words: &[String]) -> Command` sets `--server <address>`, the words, `current_dir` and `HOME`, then calls `zone::fix_env`; `World::command(&self, words)` calls `base_command(&self.address, words)`, and the lost-answer spawn at `commands.rs:909` calls `world.base_command(&address, split(line))` instead of building a bare `Command`. `notices.rs::World::command` (:110) calls `zone::fix_env` likewise.
- A test which needs another zone sets `TZ` in a child process of its own only; it never changes the zone of the shared test process. `core/tests/changes.rs::the_machine_zone_is_not_used` spawns `std::env::current_exe()` with `TZ=America/Los_Angeles` and arguments `--exact no_change_is_without_history --test-threads=1`, and requires success.
- `CLAUDE_CODE_SESSION_ID` is fixed so `pm hello` (4.9, 6.4) records the same `agent_id` where Claude Code sets its own session id (development machine) and where the variable is absent (pool). The `git` helper of `commands.rs` (:25) and of `notices.rs` (:31) sets both `GIT_COMMITTER_DATE` and `GIT_AUTHOR_DATE` to `2026-12-30T12:00:00Z`; the date shown in the transcript (`(doc, 12-30)`) is the committer date (`%ct`), so it does not depend on the run day or zone.
- `cli/tests/commands.txt` writes the two sprint channels of today and tomorrow in `pm chat list` as `Sprint <today>` and `Sprint <tomorrow>`. `same_each_time(text: &str, folder: &Path, today: Day) -> String` in `cli/tests/commands.rs` (:408) takes `type Day = (i32, u32, u32)` (year, month, day); `a_session_of_each_command` reads `today` once before its loop from `today_utc(SystemTime::now())`, which is `civil_from_days(secs_since_UNIX_EPOCH / 86_400)`. `civil_from_days` and `days_from_civil` are Howard Hinnant's civil-date functions (no new dependency). `same_each_time` applies, after the folder/commit and `min left` replacements and before the general `<date>`, `<day>` and `<time>` character scan, the pure helper `replace_sprint_days(text: &str, today: Day) -> String`: it replaces the pair `sprint:<ISO(today)>  Sprint <MM-DD(today)>` (two spaces) with `sprint:<date>  Sprint <today>` and the same pair for `days_from_civil(today) + 1` with `sprint:<date>  Sprint <tomorrow>`. Under `TZ=Asia/Tokyo`, `sprint::day_of` equals the UTC date of the run, so `today` is that UTC date. A stored sprint whose ISO date differs (for example `2100-01-01`, title `Sprint 01-01`) keeps its title literal also on 2027-01-01; its message `Sprint 01-01 目标改为` (:986) has no `sprint:<ISO>  ` prefix and is untouched. Since `today` is read once at session start, a session crossing 00:00 UTC (09:00 JST, the sprint-day boundary) can print the next day's pairs after midnight and fail the comparison; that roughly 30-second window is accepted and does not make the test depend on the host zone.
- `cli/tests/commands.rs::sprint_days_are_placeholders` (new `#[test]`) calls `replace_sprint_days` with explicit `today` values 2027-01-01, 2027-12-31 and 2028-01-01; it checks both placeholders for each day and that `sprint:2100-01-01  Sprint 01-01` stays literal, also when `today` is 2027-01-01.
- `cli/tests/commands.txt` changes in exactly 7 lines: 999 (`R0009 agent_id: – → commands-test-session`, 21 characters, printed whole), 1014/1038/1113 to `Sprint <today>`, 1015/1039/1114 to `Sprint <tomorrow>`; the other 1184 lines stay. `PM_WRITE_SESSION=1` regeneration must produce that file byte for byte on any day and under either host zone (checked in the code change: the regeneration diff shows only those 7 lines once).
- The tests of the workspace run under `TZ=UTC`, under `TZ=Asia/Tokyo`, on an `unset` host whose `/etc/localtime` is JST, and under `TZ=America/Los_Angeles`, with the same counts; no product code reads `TZ` itself (only SQLite `localtime` does, as 3.3 and 4.4 say). Web tests use the browser's local time only relative to `now()` and are unchanged.
- A log of a test run records the `TZ` the command actually ran with (printed inside the remote command or set explicitly on it), not the unset default of the shell that launched it.

## 13. Slices

Hours are active working hours of agents, reviews and corrections included. Basis: the 61 closed issues of this ledger which went through the gates took 2.2 hours in the middle and 4.7 hours for 85 of 100. The figures are estimated again when 1a is measured.

| Slice | Content | Usable for | Hours | Needs |
| --- | --- | --- | --- | --- |
| 1a | Crates, tables of slice 1, the one function for changes, history, versions, repeated requests, reading | – | 1.5 to 2.5 | – |
| 1b | Users, tokens, dispatch; templates `software`, `tool`, `delivery` and `sprint`, and the plain tasks of `docs`, `ops`, `audit` for the 15 open issues that have them; rules; submit, pass and return with proof; sprint and delivery; plain comments. The model of steps, which B-1 replaces | – | 3 to 4.5 | 1a |
| 1c | Import, mirror, comparison, export with its commits, backup, way back | Comparison with the files | 2 to 3.5 | 1a; its tests also 1b |
| 1d | Command line; `wake`, `next` in the order of the points, `check`, history; the **two recorders**: report files of `pool-run.sh` and `pool-merge.sh`, token counts of the agents | All commands on a copy. What cannot be made up later is kept from here on | 1 to 2 | 1b; the recorders need nothing and can begin at once |
| 1e | Texts of skills and agents, role `web-engineer`, trial of the switch and of the way back, the switch | **Import, API and command line in use.** The present board and the other scripts go on, on the export | 1.5 to 2.5 | 1c, 1d, **the yes of the user to B-2, and B-3**; a 推送 just done |
| 1f | Test machines, first part (6.3): reporter, state, problems with one action and one owner, in `wake.py` before the switch, choice of the emptiest machine by load, hold, free and drain; the role `dispatcher`, used from the switch on; `pool-run.sh` asks, `pool-merge.sh` reports. No screen: `pm tests`, `pm machines` | No more fixed machines; a silent reporter, a hung machine or a full disk is told within 3 minutes; the delivery has a machine of its own. Replaces `pool-watch.sh`, `ec2.md` and `pool-queue.md` | 2 to 3 | 1d. Not the switch: it writes nothing into the ledger |
| 1g-1 | Files at issues, tasks and deliveries, `pm file`, the hook, report and comment, `dispatch --agent` and links by a later message, logs taken in by `submit` (4.9), copy of the files | Nobody has to remember a report; no more logs in git | 2.5 to 3.5 | 1e in use; the yes of the user for the hook; the hook tried on one agent first |
| 1g-2 | `usage` by stretches, `price`, task and user of a test run, sharing out of machines (6.4), cost of a report, the PM's own session, `pm cost` | What each piece of work cost stands beside it | 2 to 3 | 1g-1, 1f |
| **B-1** | **The board, server**: issues and tasks, `workflow.toml` with its checks, deliveries as issues, `epics.toml`, import by 11.1, the old database set aside, the answers of 7.6 | Before everything else, by the word of the user: the new model is proved on the live ledger while there is work | 3 to 5 | 1c, 1d |
| **B-2** | **The board, screens** by the approved mock-up: frame, board, backlog, issue, task, workflow, on the live data in mirror mode; export in the new words (11.7) and the comparison | The user looks at today's work; the present board stays beside it | 3 to 5 | B-1; the form of the answers |
| **B-3** | **What the user writes on the screens** (9): the menu of a task and dragging with the transitions of `workflow.toml`, an issue into a sprint and out, comments, the goal, 开始 and 结束 Sprint; true reasons at grey buttons | With the switch the user works on the board, as he was promised | 2 to 3.5 | B-2. Tried on `--test-data`, in use with 1e |
| **B-4** | **The code screen** (9.14, 7.9): read-only Monaco in a lazy chunk, file tree of `main` and of worktrees, COBOL highlighting by a Monarch tokenizer, go to definition, hover and diagnostics through `cobaltite-lsp` over `/api/lsp`, control-flow and data-flow panel from `cobaltite analyze --program`, diff of two commits, a comment on a line through the item's comments, COBOL `path:line` links opening `/code` | Reading code in the board instead of VS Code; the indexer's JSON viewed at the file | 2 to 4 | B-2; `cobaltite-lsp` and `cobaltite` built and given by `--lsp` and `--cobaltite` (or on the PATH). No switch needed; reads the working trees |
| 2a | The other screens and what they need: first screen, timeline of the past, mentions, unread marks and editing of comments; live events; files and reports at the task, sums of cost; 受阻 on the screen; 要点 and `--for` asked for, questions and proposed issues (`ask`, `answer`, `propose`) with their list; the points of a sprint while it is planned; the other warnings of 6.2; team with load | Daily work without the command line; the user answers what is asked | 4.5 to 7.5 | 1e in use |
| 2b | Screen of the test machines (9.9) and of the cost (9.10), limit of the day | Before and after at a glance; cost of each issue and delivery | 1.5 to 2.5 | 1f, 1g-2; screens after the frame of 2a |
| 3 | Improvements of the coach with their figures, the warning about the first class (4.6), dispatch and verdicts of the user on the screens | The user works without the PM as a go-between | 1.5 to 3 | 2a |
| 4 | Tree by 大目标, number ranges, critical path, forecast in the timeline | Replaces `wbs.py`, `row-ids.md`, `network.js`, `rebuild-board.js`, and the pictures AOE and AOV | 2.5 to 4.5 | 2a |
| 5 | Productivity and statistics: burn, flow, waiting, returns, estimates and their factors, cost of issues, sprints, record of a user; `pm report` | Replaces `burn.py`, `flow.py`, `progress.py`, `score.py`, `web/` | 3 to 5 | 2a, 2b |
| 6 | Screens for exemptions and templates; checks for `docs`, `ops`, `audit` | Exemptions and templates without a file | 0.5 to 1.5 | 2a |
| | **Slice 1 together** | | **9 to 15** | |
| 7a to 7c | Knowledge pages: search, reading, pages (15.10) | Issues and knowledge in one tool | 8.5 to 13 | 15.10 |
| | **All** | | **45.5 to 74.5, middle about 59** | |

- **Order from now on**: B-1, B-2, the yes of the user, B-3 (begun while he looks), B-4 (the code screen, 9.14; high priority by the user), 1e, then 1g-1 and 7a at the same time, 2a, 7b, 1g-2, 7c, 2b, and 3 to 6. The chat of the board has its two slices in 16.15, beside these; the conductor has its three slices in 17.15, after the switch and 1g-1.
- Before their slices: the charts come from `change` (7.8), the forecast of `/api/time` is null, and the command line has `report`, `stats burn/flow/returns/cost`, `path` and `tree` (8.1, 8.2).
- Each slice is an issue of its own with the tasks of the type `tool`. Until the switch it is kept in the present ledger, and the results of its reviews in the Log of the issue.

**What slice 1 has, and what comes later:**

| | In slice 1 | Later |
| --- | --- | --- |
| Tables | `role`, `user`, `run`, `item`, `issue`, `task`, `assignment`, `session`, `issue_link`, `flag`, `claim`, `section`, `entry`, `review`, `link`, `sprint`, `sprint_task`, `mark`, `waiver`, `template`, `setting`, `change`, `import_file`, `import_key` (the form of B-1) | 2a: `mention`. 1f: `test_run`, `problem`, `machine`, `machine_sample`. 1g-1: `file`, `file_counted`. 1g-2: `report_cost`, `usage`, `price`. 4: `number_range`. 5: `snapshot`. 7c: `page` |
| Rules of 4.3 | All others | 2a: `not_author`, `wait_missing`, `summary_missing`, `follow_ups_open`, `wrong_result_note`. 4: `range_overlap`. 7c: `user_lines` |
| `pm wake` | The lines and counts named in 6.1 | The other lines with their subject |
| Comments | Write and read; `pm brief` shows the last 5 of its issue | 2a: mentions, unread marks, editing, the user's word |
| Commands | `brief`, `start`, `log`, `block`, `submit`, `stop`, `result`, `stands`, `comment`, `link`, `pass`, `return`; `show`, `list`, `find` in titles, `history`, `comments`, `team`; the PM's commands for work, team, sprint and delivery, `mark`, `wake`, `next`, `check`; `hello`, and those for operation | `tests`, `machines`, `machine …` 1f; `read`, `ask`, `answer`, `propose` 2a; `files`, `file …` 1g-1; `cost`, `price` 1g-2; `load` 2b; `improve` 3; `tree`, `range`, `path` 4; `stats`, `report` 5 |
| Still kept by hand, as today | `found.md`, `row-ids.md`, `wbs.md`, retrospectives in `estimates.md` | With the slice of each |
| Retired with the old ledger | The old tools, the old export files (`tasks/`, `gates.tsv`, `returns.tsv`, `scores.tsv`, `pm/`) and the old board `web/` at 8765; the command line has `report`, `stats burn/flow/returns/cost`, `path`, `tree` and `export --to` (11.7) | 11.6 |

Taken up by later slices:

- 1f: `pool-merge.sh` writes the same report files as `pool-run.sh`; until then a full test has no record. 2b: hits of the compiler cache.
- 1g-2: the sessions of the PM itself are counted by message id, each answer once: the 61 session files repeat the answers of one another. The recorder keeps only agents; 13 answers stand under two of them, and are counted once as well.

Until slice 3 the coach writes its improvements into its report, and what goes back to the backlog a second time is found by `coach` in the history. Until slice 7a the texts are searched with `grep` on the export.

## 14. If other people or machines use it later

The data model holds for this: users, roles, permissions and history are there. What is missing:

| Missing | Because today |
| --- | --- |
| A login for each person, and with it an account of its own for the server | The browser on this machine is the human |
| Encrypted connection (TLS) and an address other than `127.0.0.1` | Everything stays on this machine |
| Proof for reading, and who may see what | Reading is open here |
| More projects in one service; members of a project; cost and machines shared between projects | One project |
| Rules between humans: who is Product Owner, who may retire whom, who changes templates, substitutes; whose comment is "the user's word" | There is one human with all rights |
| Signs of life, tokens and test reports of agents on other machines | The server reads transcripts and report files on this disk. A small program there would have to send them |
| Linked files, worktrees and check programs on other machines | They are read by local path; they would have to come from git |
| Time zones of each person, other languages of the screens, messages to other machines by mail or chat | One place, Chinese; the chat of this service is inside it (16) |
| Protection of personal data: deleting a person from the history | The only person is the user |
| Watching and restarting the service from outside, a promise of availability | A user unit on a workstation |

One server for several machines is no problem for SQLite, because the clients speak HTTP. Several servers would need another database.

## 15. Knowledge pages

Issues are the half that Jira has; this is the half that Confluence has, in the same program: pages in a tree, tied to the issues in both directions, and one search over everything. Slices 7a to 7c, at the end of this section.

### 15.1 What was taken from Confluence and Jira

| There | What it does | Here |
| --- | --- | --- |
| Spaces and page tree | A page has a parent, a space has a tree | Four spaces, one tree each |
| [Blueprints](https://confluence.atlassian.com/doc/blueprints-323982376.html): decisions, retrospective, Jira report and more | A template which also fills in and collects | Five templates; figures in them later |
| [Jira Issues macro](https://confluence.atlassian.com/doc/jira-issues-macro-139380.html), [list of work items](https://support.atlassian.com/confluence-cloud/docs/insert-the-jira-issues-macro/) | One issue, a list by filter, or a count, live in a page | The id of an issue or a task in a text shows its state now; lists later |
| [Links in both directions](https://confluence.atlassian.com/doc/use-jira-applications-and-confluence-together-427623543.html) | The issue shows the pages which name it | "Named in" at each issue, task, page, row and doc |
| Issue made from marked text (same page) | Requirements become issues | Later |
| [Decisions](https://confluence.atlassian.com/doc/decisions-blueprint-339739406.html) | A page for each, and a log of all which makes itself | The same; the answered questions of the user stand in the same list |
| [Smart links](https://support.atlassian.com/confluence-cloud/docs/insert-links-and-anchors/) | An address becomes a title with its state | For ids and paths of this project only |

**Left out**, since there is one user and the rest are agents: rights for single pages, sharing and personal spaces, blogs, whiteboards, databases, likes, editing by several at the same moment, drafts, page layouts, import and export of Word, macros of third parties, e-mails. Watching a page is replaced by "Named in", by mentions and by the task to which a page belongs.

### 15.2 One truth for each text

| Text | Truth | Here |
| --- | --- | --- |
| `docs/` with `docs/evidence/`, `design/` | git: reviewed and delivered with the code | **Shown, never edited, never copied into the database** |
| `.claude/rules/`, `.claude/skills/`, the README and `priority.md` of the ledger | git: rules are changed by review | Shown |
| `studies/T####.md` | Page, from slice 7c on | Belongs to the task of the study |
| `it/B###.md` | Page | Belongs to `B###-1` 集成用例 |
| `cases.md` | Page, with one heading for each area | Reviewers and the coach add to it. At the import it is only taken over; the PM has its 100 KB cut under headings, so that an agent reads the area it needs |
| Retrospective and report of a sprint, report of a delivery | Texts of the issue: 收尾 of the sprint, the delivery (3.2a) | Shown in the tree as pages. Not kept a second time |
| `estimates.md` | Kept by hand as today: history, factors, and the retrospective appended within 1 h after each delivery push (skill `schedule`, "After a batch") | One node "旧记录" which shows the file; new sprint retrospectives are texts of the sprint |
| `board.md`, `ec2.md`, `pool-*.md`, `resume-*.md` | Past records | One node "旧记录" which shows the files. New decisions are pages |
| `found.md`, `wbs.md` | **Not pages**. `found.md` is worked off line by line into issues (4.6); of `wbs.md` the division is the 大目标 and the links, its gaps are issues, and its text is a past record |
| `reference/` (2.9 GB, not in git, manuals of the vendors) | The disk | Neither shown nor searched. A page id in a text stays a word |

- **A page is exported to the path its file has today** (`studies/T1213.md`, `it/B308.md`, `.claude/skills/task-work/cases.md`), new ones to `pm/pages/K0012.md`, by the rules of 11.7: written a minute after a change, committed with the others, a change by hand is `FOREIGN`. So `grep`, links in old texts, the present scripts and the way back go on, and an agent which reads the old path reads the page.
- **The path never changes**, also when the page is moved to another space or gets another title: the space is not in it.
- **A path which is the export of a page is taken out of what is shown and searched from git or the disk.** So `cases.md`, which lies in `.claude/skills/`, is there once, and its address leads to the page.
- **Links between files** (`](B298.md)`, `](../pool-queue.md)`) are written anew at the import: to the page (`K####`) when the target is one, else to the path from the root of the repository. The export writes them back relative to its path, so an import without a change gives the same file byte for byte.
- What is exported is in the public repository, as the ledger is today; the private words of 3.4 are refused in pages too.

**How git is shown.** The server asks git for the content (`git cat-file --batch`), of the commit to which `main` points, and only below the paths of the first two rows. Links between docs lead to the shown docs. A table of cases (`design/cases/*.tsv`) is shown as text; a row is found and named by its id.

**A doc which moved in git** is still found by its old path: the server looks for the commit which took the path away and what git tells there as its new name (`git log --diff-filter=D`, then `git show -M --name-status`). The link leads there, marked "moved to …". Without a new name the link says "not there any more", with the last commit which had it, and stays in "Named in".

### 15.3 A page

- **It is an item** (3.3) of the kind `page` with an id `K####`, a parent, a position and a title. So it has comments, mentions, files (4.9), history and versions like an issue, without new code for them. Its text is its one section, at most 256 KB.
- Table `page`: item, space, template, summary and its version (4.10), belongs_to (an item), path of the export, archived. For a decision also: state (open, decided, replaced), replaced_by, decided_by, the words of the user, decided_at.
- **Versions**: each change is one; the history has the text before and after (3.3). Two of any versions are compared line by line, on the screen and with `pm page diff`. **The way back** writes the old text as a new version, with a reason; nothing is taken away.
- **Archived** instead of deleted: out of the tree and at the end of a search, still at its address and in "Named in".

| Space | In it |
| --- | --- |
| 项目管理 | Rules and methods (from git), sprints and deliveries with their reports and retrospectives, decisions, `cases`, 旧记录 |
| 研究 | Studies, by the group of their issue; `docs/evidence` |
| 设计 | `design/`, by area, with its tables of cases |
| 手册 | `docs/`, Chinese first, with a switch to English and Japanese |

The spaces, their nodes and the Chinese names of texts stand in `tools/pm/pages.toml`, taken from `main` as the templates are.

**Templates** are Markdown files in `tools/pm/pages/`: `study`, `design` (for a design which has no page in `design/` yet), `retrospective`, `delivery-report`, `decision`. They have headings with one line about what belongs there. `retrospective` and `delivery-report` are for the sections of the sprint and the delivery.

**Page and task.** A page can belong to a task; then the brief and the page of the issue name it, and the reviewer has it by its id and version. The link of the study does the rest, as today.

**Who may write:**

| | Human | `pm` | Author of the task | Reviewers | `process-coach` |
| --- | --- | --- | --- | --- | --- |
| Page of a task | yes | yes | own | comment | comment |
| `cases` | yes | yes | add | add | yes |
| Decision | yes | yes; "decided by the user" only with `--told` | propose (state open) | propose | propose |
| Every other page; move, archive | yes | yes | no | no | in 项目管理 |

**What the user writes counts as his word**, like his comment (4.7):

- A page changed on the screen is `USER` in `pm wake`, with the lines which changed, until the PM has acted; it stands in the brief of the one whose task it belongs to.
- **A line which the user wrote last is not changed or removed by an agent**: refused (`user_lines`), with the line. The PM does it with `--told`. The page shows these lines with a mark.
- **Whose a line is**: the user's only when he typed or changed it on the screen; unchanged lines around it keep their writer. The server works it out from the difference at each change and keeps it in the row of the page (`owners`), so it is in the history too. An empty line belongs to nobody. Of a line which stands twice, the difference decides which one is meant.
- A text taken over from a file has no line of the user; one which comes back from the export brings its `owners` along. `pm page back` brings the text **and the owners** of that version; by an agent it is refused when a line of the user as it stands now would go.
- What an agent writes in a page is a remark, even as a decision or in a page of rules: it binds nobody until the PM or the user has set it to "decided".

### 15.4 Names and links

Ids in a text become links by themselves; nobody writes a special form. Known are `T####`, `T####-n`, `B###`, `K####`, `D####`, `R####`, `#n`, the date of a sprint, a path below the paths shown, and the id of a row of a table of cases (`FILES-1278`), if it is there. Text in fenced code is left alone.

- **On the screen** a name is a small mark with state and title as they are now, struck through when closed. The text itself is not changed.
- **"Named in"** at each of them: pages, issues, comments, reports and docs, newest first, with the line. A page shows above its text the issues it names, by state.
- An unknown id stays a word, and the answer to the change names it: `T9999 is not known`.
- The names are worked out again from the texts at each change and lie beside the index of the search, not in the history. They can be built anew at any time.

### 15.5 Search

One search, whole from slice 7a on:

| Source | Read from | A change is seen |
| --- | --- | --- |
| Issues with their texts, log, comments, **points of the reviews** (`review`, all returns); sprints, deliveries | The database, in mirror mode too | By the number of the last change, within 2 seconds |
| `studies/`, `it/*.md`, `found.md`, `cases.md`, `estimates.md` | **The disk of the main checkout**, since it is ahead of `main` for hours | Size and time, with each pass of the mirror (15 seconds) |
| `docs/`, `design/`, `.claude/rules/`, the other skills, README and `priority.md` of the ledger | git, `main` | When `main` moves, only the files which changed |
| Reports of agents | The files of 4.9, from slice 1g-1 on | With their row |
| Pages | The database, from slice 7c on. Their file is then no source any more | As the first row |

Each text has one source, so it is one hit. Not searched: files of the kinds `log` and `patch`, `reference/` and tables of self-checks. The records which are closed (`ec2.md`, `pool-*.md`, `resume-*.md`) are found last.

**The index is by single characters for Chinese and Japanese and by words for the rest, not by three characters.** Tried with SQLite 3.53 on 1,978 Markdown files of this project, 35 MB; the right-hand columns say how many files were found of those which contain it:

| Searched | In files | Three characters (`trigram`) | One character each, words else |
| --- | --- | --- | --- |
| 编译 | 113 | **0** | 113 |
| 嵌入 | 10 | **0** | 10 |
| 画面 | 52 | **0** | 52 |
| ファイル | 123 | 123 | 123 |
| LOCK MODE | 68 | 68 | 68 |
| SELECT | 485 | 485 | 384: the word; the others have it inside a longer one |
| RM | 1,458 | **0** | 440: the word |
| Size of the index with the texts | | 125 MB | 55 MB |
| Time | | up to 3 ms | below 1 ms |

`trigram` finds nothing shorter than three characters, and most Chinese words have two. Therefore:

- FTS5 with `unicode61`; before a text or a question goes in, it is brought to one form (NFKC, so full-width letters are found) and each Chinese or Japanese character is set apart. Characters which stand together in the question are searched as a phrase. A word in letters is found at the beginning of a longer one too (`SELEC`, `lock` in `locked`, not in `block`), after those texts which have it whole. Every part of a question is quoted, so no sign in it is an operator.
- One entry for each heading of a text, so a hit names its place. `cases.md`, which has 6 headings in 100 KB, has one for each paragraph or item of a list as well, until it is cut. The index holds no text (`content=''`); the lines shown come from the source.
- It lies in a file of its own, `~/.cobaltite/pm/search.db`. It is not in the backup: `pm-server index --new` builds it in less than a minute. It can be deleted at any time, also while the server runs: the server makes a new one at the next question or look, and says that it is being built until all sources were read.
- **A source which cannot be read** (git away, a full disk) keeps nothing back from the others. Since when the index is behind and why stands under each answer of `pm find`, above the tree and the results on the screen, and as `SEARCH` in `pm wake`, until a pass goes well.
- **Order**: the number itself, title before text, words which stand together before others, whole words before beginnings, then how well they fit (`bm25` with weights, in four steps), then open before closed, then the newer. Filters: kind, space, item, language, time.
- **The three languages of one doc are one hit**, shown in the language of the question.
- Left out: different forms of one character (简 and 繁, 编 and 編), similar words, search by meaning.

### 15.6 For agents: few lines unasked

An agent pays for each line it reads. So no command gives a whole page unless it is asked for.

| Command | Gives |
| --- | --- |
| `pm find <words> [--kind … --in <space or id>]` | At most 8 hits in two lines each: id, title › heading; the line with the words, 160 characters. At most 2.5 KB, and how many more there are |
| `pm page K0012` | Title, space, version, who changed it when, its headings with their numbers of lines. No text |
| `pm page K0012 "<heading>"`, `--lines 40-90`, `--all` | That part; the whole only with `--all`. A heading which stands twice has a number in the list, `Result (2)`; without it both are named and none is given |
| `pm page docs/using/input/README.md "<heading>"` | The same for a doc from git and for a file of the table in 15.5 |
| `pm page get K0012 --to <file>`, `pm page put K0012 <file> --version 5` | For larger work: the file is edited with the tools of the agent, which costs less than writing the page anew. Changed since: refused, with the difference |
| `pm page new --template study [--at T1213-1] --title "…" --summary "…"`, `pm page add K0012 "<heading>" -` | A new page; adding to the end of a heading, which needs no version |
| `pm page diff K0012 [3 5]`, `pm page back K0012 --to 3 --why "…"`, `pm page move`, `pm page archive` | |
| `pm named T1213` | Where it is named, one line each |
| `pm comment K0012 "…"`, `pm file add … --at K0012` | As at an issue |

`pm brief` has one line for each page of the issue: id, title, version, "changed since your last run", and what the user changed whole. Nothing of the text else.

### 15.7 Screens

The head of all screens gets 首页, 知识 and the search, which opens with `/`.

**首页**, the first screen of the user, as in the mock-up: what waits for him stands first, and it is empty when nothing does.

```
 等您处理  2                                              Sprint 01-01 · 到 09:00
 [问题] 调度员可以自己开测试机吗？  建议：可以，最多 7 台   [回答]    推送交付 308，备齐交付 309
        项目经理 · 00:16 · T1304，它在等这个答复                       完成 9 · 评审中 2 · 进行中 4 · 待办 5
 [批准] 加两个钩子，成员结束时自动把报告放进任务           [批准]    下一个 01-02：目标还没有写
        项目经理 · 00:08 · T1297                                     ───────────────────────
 正在评审  2                                                          交付 308  集成测试 进行中 01:37 起
 T1268-3 实装 流程图：…   白桦   20 分钟                      交付 309  集成用例 退回，在改
 T1310-2 设计 …           ⚠ 无审查员     1h                          ───────────────────────
 最近的纳品报告                                                        今天的成本
 15:06 T1213-3 实装   测试 41/41   0.8h · 0.11 $                      测试机 6.79 / 45 美元
       RM 的调试行在图里也标出来了；只影响没有写 DEBUGGING 的程序。     AI 输出 1.9M · 截至 01:39
 最近改动的页面   研究：OBJECT 段里的文件                              PM：未记录
```

- **等您处理** is the list of open comments with `asks = user` (4.6), the oldest first, those on which something waits before the others; then the comments which name him, marked 提到您, until he has opened them. Answers to his own comments stand below, apart.
- **正在评审**: tasks in 评审中 with their reviewer and how long; the user can open one and give the verdict.
- **The sprint shown is the one which runs**, by its date and not as "today": between midnight and 09:00 that is the one of the day before. Below it stands the plan of the next one. When none runs, the result of the last one stands in its place. When the server changes over at 09:00 the screen follows.
- The box 交付 has the issues of this type which are not pushed, each with its first open task.
- Each report shows its 要点 (4.10) first.

**知识**: the tree on the left, the page in the middle, what belongs to it on the right.

```
 项目管理 | 研究 | 设计 | 手册        🔍 编译 缓存                         [新页面 ▾]
 ▾ Sprint                      决定：测试机上限                 v5 · 您 15:02 [编辑][历史][归档]
   ▸ 2027-01-02                状态 已决定 · 用户，2026-12-31     属于   –
   ▸ 2027-01-01                ┌ 提到的任务：T1297 进行中 · T1304 ✓ ┐  被提到  T1297 说明
 ▾ 决定  14                    │                                   │          K0031 复盘 12-31
   • 测试机上限          ●     背景 …                                      附件  load.png
   • 页面是否公开        ○     ┃ 每天最多 45 美元，同时最多 7 台            目录  背景 / 选项 / 决定
 ▸ 案例（cases）               ┃ （您写的）                              评论 2
 ▸ 规则和方法  git             T1297 [进行中] 会显示当前花费 …               ★ 您：先问再开
```

- A page from git has the mark "git · main 1a2b3c4d" and no 编辑; in its place "提出修改", which makes a comment with the marked passage for the PM.
- **Editing** is with a formatting editor, as in the mock-up: paragraphs and headings, bold, italic, lists, tables, links (an address or an id), undo; a picture is pasted in as a file. What is kept is Markdown. **Only the blocks which were changed are written anew**; all others keep their text letter for letter, so that a difference shows what somebody changed and nothing else, and a line of the user stays his. A block which the editor does not know (raw code, a table with merged words) is shown as its Markdown and edited as text. "Markdown" switches the whole page to its text.
- 历史: the versions with who and when, two of them side by side by lines, 恢复.
- **On the page of an issue** a box "页面": its own and those it is named in.
- **决定**: a list of all, open ones first, with the answered questions of the user.
- **Search**: hits by kind with their place, the words marked, the filters on the left.

Libraries, looked up on 2027-01-01: [@uiw/react-codemirror](https://www.npmjs.com/package/@uiw/react-codemirror) 4.25.20 (2026-12-30, MIT) for the Markdown view; the formatting editor is chosen at the beginning of slice 7c, by a trial with 20 pages of `docs/` and `studies/` which come back unchanged, [remark-gfm](https://www.npmjs.com/package/remark-gfm) 4.0.1 (2025-02-10, MIT) for tables in `react-markdown`, [similar](https://crates.io/crates/similar) 3.3.0 (2026-12-12, Apache-2.0) for differences in the server.

### 15.8 API

| Request | Purpose |
| --- | --- |
| `GET /api/find?q=…&kind=…&what=…&in=…&lang=…&since=…&most=…` | `groups` in the order issue, task, page, each with its count and its best hits: id, title, state, place, heading, line, text; `order` is the place among all. `kind` is a group, `what` a finer kind (log, review, study). A doc comes in Chinese, with `first=question` in the language of the question |
| `GET /api/named?of=T1213` | Where it is named |
| `GET /api/spaces` | All spaces with their trees in one answer, and the pages changed last |
| `POST /api/pages`; `GET`, `PUT /api/pages/K0012`; `POST /api/pages/K0012/{add,move,archive,back,decide}` | `GET` gives head and headings; `part=…`, `all=1` the text; `version=3` an old one. `PUT` with the version read |
| `GET /api/pages/K0012/diff?from=3&to=5` | Lines |
| `GET /api/docs/<path>` | A doc from git, of `main`, or a file of the disk by 15.5, as the screens show it: text, last commit, the issues, pages and rows it names, the pages which name it. With `headings=1`, `part=…`, `lines=40-90` or `all=1` only that. Other paths: 404 |
| `GET /api/home` | The first screen in one answer |

New refusal: `user_lines`.

### 15.9 Tests

| What | Proof | Slice |
| --- | --- | --- |
| Search | The table of 15.5 on a small folder of its own, each row; one character, full-width letters, `"`, `*`, `-` and `NEAR` in a question; text of three languages as one hit; a changed, a renamed and a deleted doc after `main` moved; a comment found 2 seconds later; the index deleted and built anew gives the same hits; nothing of `log` and `patch` | 7a |
| Sources | A study which is not committed; one changed on the disk and older in `main`: one hit, the newer; a point of a return; `cases.md`: one hit; the same after it became a page; a file taken away | 7a, 7c |
| Names | Each kind of id, at the beginning and end of a line, beside Chinese without a space, in fenced code (none), unknown (told); a row of a table which goes away; "Named in" after a change of the text | 7a |
| Few lines | `find` with 200 hits stays below 2.5 KB; `page` without a heading gives no line of text; the brief of an issue with 20 pages | 7a, 7c |
| Docs from git | A path outside (`../`, `.env`, `reference/`), a link in the folder which leads out: 404; raw HTML and a picture from elsewhere in a doc: not run, not fetched | 7b |
| What moves | A doc renamed in git, one moved twice, one deleted: the link and "Named in"; a page moved to another space and renamed: the same path; relative links of a study and of `it/`, at the import and back | 7b, 7c |
| Keys in a page | Each pattern of 4.9 and each private word, in a page, a section, a comment and a point of a review: refused with its line. One which came in before: not exported, told | 7c |
| Editor | 20 pages of `docs/` and `studies/`, opened and stored without a change: the same byte for byte; one word changed: one line of difference; a block it does not know | 7c |
| Pages | Each right of the table with each role; two who change the same page; a version back; archived; history replayed; every column comes back from the export (as 11.7); a page changed by hand at its old path is `FOREIGN` | 7c |
| The user's word | A line of the user changed, removed, moved and split by an agent: refused; the lines around it: not; an empty one, one which stands twice; `page back` by an agent over it, and by the PM: the owners of the old version; after an import nobody's, after export and import the same; by the PM with and without `--told`; `USER` in `pm wake` until it is acted on | 7c |
| Import | All studies, cases and the 25 files of `it/`: the export is the same byte for byte; the file which has no issue | 7c |
| Screens | One way through each, by the rules of section 12; the home page with nothing waiting, at 00:30, at 09:00 with the screen open, without a goal for the next sprint, and with no sprint running | 7b, 7c |

### 15.10 Slices

| Slice | Content | Usable for | Hours | Needs |
| --- | --- | --- | --- | --- |
| **7a** | Index, `pm find`, names, `pm named`, reading docs and headings (`pm page <path>`), all sources of 15.5 which are there | **The smallest useful part.** Agents and the PM find what was met before in one call instead of with `grep` over 35 MB. Needs neither the switch nor a screen: in mirror mode it only reads | 2 to 3 | 1c |
| 7b | Screens 首页, 知识 over git and the ledger folder (read only), search, "Named in" at the task | The user reads everything in one place; nothing has moved yet | 2.5 to 4 | 7a, 2a |
| 7c | Pages: table, `pm page`, editor, versions, the user's lines, templates without figures, decisions, import of studies, `it/` and `cases.md`, their export | The user writes; studies and decisions are in the tool | 4 to 6 | 7b, 1e in use, 1g-1 for attachments |
| | **Together** | | **8.5 to 13** | |

- **Order beside the others**: 1e (switch), then 1g-1 and 7a at the same time, 2a, 7b, 1g-2, 7c, 2b. Then 3 to 6 as in section 13. So the user has reports, reading and search before the cost screens.
- Slice 6 loses the search, which is 7a.
- With slice 7c the texts of the skills and agents change where they say how a study or a case is **written**; reading at the old paths goes on.

**Left out at first**, until somebody misses it: a live list or count of issues in a page; the retrospective and the delivery report filled with figures; "make a task of this"; tables of cases drawn as tables; the docs of a branch with their difference to `main` (a reviewer has the worktree); a task which cannot be handed over without its page, and "changed since the review". Together about 3 to 5 h.

## 16. Chat

The board has a chat screen, as LINE, Slack or Teams have one, for the user (您), the members and the service in one place. It keeps the talk about the work in channels: the running sprint, a delivery, an issue and its tasks, and direct messages; a reply to a message opens a thread. Every member speaks with the role badge of T1429 (delivery 313; the section "Role badges beside member names" there — its number after the merge, since main's 9.13 and 9.14 are other sections). What agents write in comments, logs and reports appears there, and what agents send each other by Claude Code's `SendMessage` is mirrored there too. A mention `@林舟` notifies the member's agent, or wakes it; the user writes in the chat and his message reaches the PM (the conductor of the server-side dispatch design, while it runs) or the member he named; he approves and decides in the chat and the service records his decision, which a later change quotes as the words of the user (`--told-from`). Unread marks, flood control, links and privacy are part of it. This chat with the conductor replaces the work of the PM in VS Code; the language server and the extension of COBOL (`cobaltite-vscode`) are another thing and stay.

The model stands in 16.1 to 16.9. The code is 16.10 to 16.12: requests, order of checks, exact words, command line, screens. Tests, cases and slices are 16.13 to 16.15. **The reshape of 16.16 rules where it differs**: the chat has few channels (`public` 全员, the day's sprint, deliveries until pushed, directs kept aside), and an issue with its tasks is one thread attached to an announcement message in its channel; 16.1, 16.2, 16.3, 16.10, 16.12 and 16.15 are read with 16.16. Case ids `PC1`.. are rows of `selfcheck/T1444-cases.tsv` and are repeated in 16.14 with the test which holds each. The PM member is `shen-yan` (`tools/pm/people.toml:5-7`, role `pm`, short `pm`, `people::member(conn, "pm")`); `pm` is a short word and a role, never a user id. Slice `chat-1` runs on main today (database form 5, migrations 0003 to 0005) and depends on no unmerged slice: it carries its own `@` scanner (`core/src/mentions.rs`, 16.4) and adds the `conductor` user of 17.2 if absent.

### 16.1 What was taken from LINE, Slack and Teams

| There | What it does | Here |
| --- | --- | --- |
| Channels by topic | A place where a group talks; members join | Few channels, made by the service, no joining (16.16): **public** `public` (全员), **sprint** `sprint:2027-01-02`, **delivery** `delivery:B313`, **direct** `direct:human:shen-yan`; **issue** and **task** ids are kept in the model as the containers of an issue's **thread** `iT1444` (16.2, 16.16) |
| Threads | A reply hangs under its message and keeps the channel quiet for the others | A reply to a chat message or to an entry of the item opens its thread; one level (16.2) |
| Authors with avatars and titles | Who speaks, and what he does | `Author` of each message: a member with the role badge of T1429, the human 您, the service 服务, or an unlinked agent (16.4) |
| Direct messages | A talk of two people | 您 with 项目经理 (`shen-yan`), 您 with a member, a member with a member (where `SendMessage` goes) (16.2) |
| Mentions | `@name` tells that person | `@lin-zhou`, `@林舟`, `@java-engineer`, `@pm` (the single role `pm` means `shen-yan`), `@user`, `@T1444`: the rules of 4.7, read by this design's one scanner `mentions::scan` (16.4); ones of a member wake its agent (16.4, 16.5) |
| Ask with buttons | A question or an approval answered in the channel | A message may ask (`asks`), with options and a recommendation; the user's choice is a decision message of the human, `told = 1`; a later `--told-from` quotes it (16.7) |
| Read and unread | Counts by channel; muted channels | Per channel and per issue/message thread (mute per thread, 16.16.2); the menu 聊天 carries the total (16.2, 16.12) |
| Notification control | Mute, slow mode, thread-only, digests | Per-kind limits, slow seconds, thread-only channels, a digest for plain channel messages (16.6) |
| Links | Issues, files and commits open | The same `<Text>` and `/api/resolve` as comments; no second link parser (16.12) |
| Search | Find any message | **Not here**: the chat is not in the index of 15.5 and not in "Named in" (16.9) |

**Left out, since it is one project on one machine (14):** connections to Slack, LINE, Teams, mail or other machines; push notifications, sounds and e-mails; voice and video; reactions and emoji; file upload from the chat (a file belongs to an item, 4.9; a message names it by `D####` or a path); bots, webhooks and slash commands; personal channels besides direct messages; editing an entry mirror (its truth is the entry; edit it at the item as today); deleting a message (no row of a message is deleted, 4.7, 16.9); login and rights between people; a rich text editor (Markdown shown by `<Text>`, 9.3); messages of agents with no link to a member and helpers of an agent (4.9 ignores those reports; so does the mirror, 16.4).

### 16.2 One truth, channels and threads

**One truth for each text.** A comment, log line or report of an item stays in `entry` (3.3) and is **shown** in the channel of its item — an **entry mirror**: no second row, no second edit. The service's notices are rows of the chat of kind `notice`; what an agent posts with `pm chat send` is a row of kind `message`; a `SendMessage` of the harness is a row of kind `sendmessage` (a **SendMessage mirror**); the user's choice of an option is a row of kind `decision`. Chat rows live in `~/.cobaltite/pm/pm.db` only. They are never exported to `.claude/ledger` or git (16.9), never in the index of the search, and never in the page of an item.

**Channels.** A channel is named by its id, which never changes; the list is never stored for items and sprints: the service works it out from the items, and a row of `chat_channel` holds only what was set and the cursors of the beginning (16.3). A read needs no row: a channel object is computed from its item (or the day, or the two users of a direct) and its rows.

| Kind | Id | There for | What it shows | Closed |
| --- | --- | --- | --- | --- |
| `public` | `public` | Always, computed, no row until first write (16.16.1) | Top-level chat messages of 全员; host of issue threads not in an open delivery | Never |
| `sprint` | `sprint:2027-01-02` | Every sprint day that has an item row, and today and tomorrow even without one (4.4); old ones stay for the last 7 days in the list | Entries of the sprint item (comments, and logs shown but not counted) and chat messages; notices of 4.4; one channel of each day | item state `closed` or `cancelled` → thread-only |
| `delivery` | `delivery:B313` | An item of kind `delivery` | Entries of B313 and chat messages; notices of 4.5; the carried issues stay in their own channels | `pushed` or `given_up` → thread-only |
| `issue` | `issue:T1444` | An item of kind `issue` | Entries of T1444 and chat messages; notices of 4.1; not listed as a channel: its storage is the thread of the issue (16.16.1) | `done`, `dropped` → thread-only of the thread by default (16.16.2) |
| `task` | `task:T1444-1` | An item of kind `task` | Entries of T1444-1 only (not the entries of its issue) and chat messages; notices; not listed; shown in the issue's thread (16.16.1) | the issue's thread rule (16.16.2); its own state does not set thread-only |
| `direct` | `direct:a:b`, `a < b` by ids (`human` or a member id; both existing in `user`, not the same) | Computed for any such pair, with or without a row; listed only when it has a row, except the human's PM direct which is always first | Chat messages of the two participants only; no notice is written into a direct | Never closed |

- **Ids and validity.** `issue:X` requires an item `X` of kind `issue`, `task:X` of kind `task`, `delivery:X` of kind `delivery`, `sprint:D` requires an item `D` of kind `sprint` or that `D` is today or tomorrow (`sprint::day_of(tx, now)` and the next day); `direct:a:b` requires `a < b`, both in `user` with kind `human` or `agent`, and not equal; anything else, including `direct:shen-yan:lin-zhou` (unsorted), `direct:human:human` (self), `foo:1` and `issue:T1444-1` (wrong kind), is 404 `There is no chat channel #{id}.`. `chat::channel_of(tx, id, now)` is the one function; every reader and request calls it.
- **A channel row is created when it is first written** (`chat::ensure`): a row of `chat_channel` with `first_chat` = highest `chat_message.number` already in that channel (0 if none), and for an item or sprint channel `first_entry` = highest `entry.number` of that item before the write (0 if none); for a direct both 0. So no old comment becomes unread when chat begins. Writing means a change: a post, a read mark, a settings change, a move, a notice or `chat::before_entry` (16.3). A GET never writes: a channel without a row is computed, has unread 0 and lists its place; `direct:human:shen-yan` is always listed first for the human and wants no row until the first write.
- **A delivery is an issue** (4.5); its channel has kind `delivery`, id `delivery:B313`. The `task` channel of a carried issue is not copied to the delivery. Issue and task channels are not listed in the channel list: they are the storage of the issue's thread (16.16.1).
- **Titles** (Chinese, from the item and the workflow): sprint `Sprint MM-DD · 目标：{goal}` when a goal is there, else `Sprint MM-DD` (a tomorrow without row has state `planned`, closed false, no goal); delivery `B313 交付：{title}`; issue `T1444 {title}`; task `T1444-1 {kind label}：{title}` (for example `T1444-1 设计：…`); direct the other participant `{name} {role label}` (for the human between two agents: `林舟、叶青`). `state` and `state_label` come from the item and `/api/workflow` (`planned`, `active`, `closed`, `cancelled` labelled from the workflow when it has the word, else the id).
- **The list** of `GET /api/chat/channels` (16.10, reshaped by 16.16.2/16.16.4): `public` = `[public, sprint:<running sprint day or today>]` pinned; `delivery` = open deliveries; `archive` = pushed/given_up deliveries and other sprint days; `direct` = the directs of 16.2, untouched, the PM direct of the human first; `threads`: with `?q=<text>` (case-insensitive substring, trimmed) the issue threads whose id, title or a member holding an open assignment matches (member id, name or role label), `direct` filtered by participant as before; with `?all=1` and empty `q` every open issue thread (state not `done` or `dropped`) up to 50 with `more`; else `[]`. Issue and task channels are not listed; a member token sees every non-direct channel and only its own direct rows; the human sees all. Every answer carries `head` (the same fields as other GETs: `mode`, `change`, `read_at`, `workflow`, `workflow_fault`, `not_pushed`, `notices` of `/api/board`).
- **Unread of a channel**, one function `chat::unread(tx, reader, channel, now) -> {unread, mentions_unread}`:
  - **Fence and cursors.** A channel without a `chat_channel` row has unread 0 and mentions 0. Else the channel cursor `C` is `chat_read.last_chat` when a row of the reader exists, else `chat_channel.first_chat`; the entry cursor `E` is `chat_read.last_entry` else `chat_channel.first_entry`.
  - **Chat rows counted**: kind `message`, `sendmessage` or `decision`, `withdrawn IS NULL`, author not the reader (a row's author is its `user`, or after `pm run link` the member of its run). A top-level row (`root IS NULL AND entry IS NULL`) counts when `number > C`. A reply (`root` or `entry` not null) counts in its channel only when the reader follows its root (`chat_thread_read.following = 1` for `m<root>` or `e<entry>`), or is named in the reply (`chat_mention` of that message with `given_to = reader`), or wrote the root (message or entry of the reader), or the channel is direct — and then only when its number is above `chat_thread_read.last_chat` of that root for a chat reply (0 without a row), or above `chat_thread_read.last_entry` for an entry reply (0 without a row). A thread under an entry holds both chat replies and entry replies, and the two counters keep their numbers apart. So a reply read in its thread leaves the channel count, and a channel read does not clear followed threads.
  - **Entries counted**: kind `comment` or `report` (`log` shown, never counted; any other kind no), `withdrawn IS NULL`, author not the reader, item of the channel, `number > E`; an entry with `answers = e<n>` is a reply in the thread of `e<n>` and counted by the reply rule above, against `last_entry`.
  - **The human in a direct of two agents** (neither participant is `human`): a top-level row counts only when he wrote any message in that direct (and the row is after `C`), or he is named in it (`given_to = human`), or an ask there is passed on to him and unanswered; a reply counts when he follows the thread, is named in it, or wrote its root.
  - **A member's watched set** (`inbox`, unread of the member): non-direct channels of the issues and tasks of its open assignments (`assignment.until IS NULL`), its own direct channels, threads it follows (for an issue thread `i<I>`, the `issue:<I>` and `task:<t>` rows of I, 16.16.2), and messages naming it. A member token's `unread` and `inbox` take only from these.
  - **Own message.** Posting a top-level message sets the sender's `chat_read.last_chat` to the new number (the channel row is ensured), so its own message is not unread; posting a reply sets the sender's `chat_thread_read` of the root to `following = 1, last_chat = number`. A mirrored row moves no cursor; a row of the reader (a comment or report of its own included) is never unread (author exclusion).
  - **Mentions unread** is the count of `chat_mention` rows with `given_to = reader`, `read_at IS NULL` and a message not withdrawn, in channels the reader sees. It is by `given_to`, never by `user`: an `@user` by a non-PM member has `user = human` and `given_to = NULL` until the PM gives it, and the human does not count it before.
  - **Muted.** `chat_read.muted = 1`: the channel's `unread` is 0 and it does not count in `unread_total`, but `mentions_unread` stays and is shown as `@n`; `unread_total` = Σ `unread` of non-muted channels + Σ `mentions_unread` of muted channels (mentions of non-muted channels are inside their `unread`). The menu mark shows `unread_total`.
- **Reading** is a change (`POST /api/chat/read`, `pm chat read`, 16.5): one function `chat::read(tx, reader, scope, now)` does the four forms below in one transaction; a key read only moves a cursor forward, and no form changes another reader's row. It marks `chat_mention.read_at = now` on the reader's rows and sets `state = seen, seen_at = now` on the reader's `sent` deliveries it covers, and nothing else. The human reading the screen never marks an agent's delivery seen (no delivery has `to_user = human`, 16.5). **Masked mirrors.** The reader is the PM member: a read form sets `masked_ack = now` on every mirror in a channel (`hidden > 0`, `masked_ack IS NULL`, `channel IS NOT NULL`) it covers — a channel read or the all form covers those with number at most the new `last_chat`, a key read of `m<n>` covers that message (also when `n` is at or below the present cursor: then the cursor stays and only `masked_ack` moves). `masked_ack` is the mark of the masked wake line (16.11), is never cleared, and no other reader sets it.
  - `{channel, up_to_chat?, up_to_entry?, muted?}`: `last_chat` (and `last_entry`) become the given `up_to_chat`/`up_to_entry`, or the latest number existing in that channel (clamped to it); it marks the reader's `chat_mention` rows in that channel whose message number is at most the new `last_chat` read, and sets `seen` the reader's `sent` deliveries of top-level messages (root and entry null) in that channel whose message number is at most the new `last_chat`; it does not move a thread's `last_chat`/`last_entry`. `muted` with a channel sets 0/1. When the reader is the PM member, it also sets `masked_ack = now` on the masked mirrors of that channel with number at most the new `last_chat`.
  - `{thread, following?}`: the root's `chat_thread_read` row (made when absent with `last_chat = 0`, `last_entry = 0`, `following = 0`) gets `last_chat` = the latest chat message number of the thread (its chat replies, or the root's own number when the root is a message with none; 0 when the thread has no chat message) and `last_entry` = the latest entry reply number (0 when none, so a thread of a message keeps `last_entry = 0`); `following` when given; it marks the reader's `chat_mention` rows of that thread's chat messages (the root and its chat replies) with number at most the new `last_chat` read, and sets `seen` the reader's `sent` deliveries of the root and its chat replies with number at most the new `last_chat`; it does not move the channel cursors. A mirror is top-level only (`root` and `entry` null), so a thread read covers no masked mirror.
  - `{keys: [m77, e5120, ...]}`: each key is resolved in `chat::prepare` (16.10) and `chat::may_read` runs on each key's channel; keys are taken in the order given, each only forward (max with the value there), and a key of a message with `channel IS NULL` is refused 400 (`{key} is not in a channel: pm chat move {key} <channel> first.`), an entry whose item has no channel 400 `{key} is not in a channel.`:
    - a top-level chat message `m<n>` (root and entry null): the channel's `last_chat` becomes the greater of its present value (the reader's `chat_read.last_chat`, or `chat_channel.first_chat` when there is no row; `chat::ensure` makes the row first) and `n`, with the mentions and `sent` deliveries of the `{channel, up_to_chat: n}` form; `last_entry` stays; when the reader is the PM member and the message has `hidden > 0`, `masked_ack = now` is set even when `n` is at or below the present cursor;
    - a top-level entry `e<n>` (`answers IS NULL`): the channel's `last_entry` becomes the greater of its present value (the reader's `chat_read.last_entry`, or `chat_channel.first_entry` when there is no row; `chat::ensure` makes the row first) and `n`; nothing else moves;
    - a chat reply `m<n>` (`root` or `entry` not null): its root's row (made when absent with `last_chat = 0`, `last_entry = 0`, `following = 0`) gets `last_chat` = the greater of its present `last_chat` (0 when none) and `n`, with the mentions and `sent` deliveries of the `{thread}` form up to that `n`; `last_entry` stays (0 on a thread of a message);
    - an entry reply `e<n>` (`answers = e<r>`): the root `e<r>`'s row (made when absent with `last_chat = 0`, `last_entry = 0`, `following = 0`) gets `last_entry` = the greater of its present `last_entry` (0 when none) and `n`; nothing else moves.
    The answer's `marked` is the reader's `unread_total` before minus after (16.2; never negative).
  - `{}` (no channel, thread or keys, and no other field of `ReadChat`; `following`, `up_to_chat`, `up_to_entry` or `muted` alone is refused 400, 16.10): does all of the reader's watched channels and followed threads to the latest (as the channel and thread forms above), and all its `sent` deliveries to `seen`, and all its mentions read.
  The screen sends `{channel, up_to_chat, up_to_entry}` as the human; `seen` is set only on the reader's own `sent` deliveries, so the human's read marks no agent's delivery seen.
- **Threads.** A **root** is either a chat message (key `m77`) or an entry of the item (key `e5120`). A reply to a root is a `chat_message` with `root` = the message number or `entry` = the entry number, in the channel of the root. A reply to a reply joins the same root; the thread view of any reply key shows the thread of its root. A root in another channel, withdrawn, or unplaced refuses the reply (16.10): a message root `m<n>` whose message has `channel IS NULL` (an unplaced mirror) is refused 400 `{key} is not in a channel: pm chat move {key} <channel> first.` on a reply with `thread`, on `read {thread}` and on `GET /api/chat/messages/<key>`; an entry root of a group or a page (no channel) is refused 400 `{key} is not in a channel.` on a reply, on `read {thread}` and on `GET /api/chat/messages/<key>`; a notice may be a root. Entries which answer an entry (`entry.answers`) are shown in the thread of that entry too (main's `entry` has the column; no slice is needed to read it). A thread has one level: no thread in a thread. A thread-only channel refuses top-level messages, not replies (16.6). A reply on a root not followed by the reader is not unread for it, except when named, direct, its own root, or the reader posted in the thread (then `following = 1`).
- **Cursor of the API.** Chat messages and entries have their own numbers; an answer carries `cursor: {chat, entry}` and the screen sends both back with `after_chat` and `after_entry` (16.10). Nothing is cut without a word: `more` and `before_*` say how to read the older ones.
- **What appears in a channel, in order**: the root messages (chat messages with `root` and `entry` empty and entries without `answers`) of the channel merged by time, with the key of each; replies are fetched by the thread (`GET /api/chat/messages/<key>`), not in the channel list, which shows their count. For an entry the API builds its view from the `entry` row at each read (author, kind, text, edited, withdrawn, `answers`, and `file` when the row has that column, 16.4); edits and withdrawals of comments show without a copy.
- **Notices** (server, `kind = notice`): one function writes them in the same transaction as the change (16.4 table). Notices are not unread, wake nobody, and have no avatar: the author is 服务.

### 16.3 Tables and migration

One new SQL file at the next free number of the merged tree: on the merged tree `core/migrations/` holds `0003` to `0009` with no holes — `0006.sql` roles and agents, `0007.sql` files and reports, `0008.sql` public-surface notices, `0009.sql` the chat; `schema::MIGRATIONS` is `[&str; 7]` and `user_version` 9. It creates seven tables; no table of before is changed. All seven are listed in `schema::TABLES` with `item: None` (`[Table; 37]` on the merged tree), so the history notes every write in `change.fields` and `history::replay` gives the same rows; `ledger::side::TABLES` (the export of 11.7) is **not** changed; the seven go into `NO_WORK` of `core/tests/ledger.rs` (`[(&str, &str); 15]` on the merged tree, reason `the chat lives in the database only`).

```sql
CREATE TABLE chat_channel (
  id TEXT PRIMARY KEY,                     -- 'sprint:2027-01-02', 'issue:T1444', 'delivery:B313', 'task:T1444-1', 'direct:a:b'
  kind TEXT NOT NULL CHECK (kind IN ('sprint', 'issue', 'task', 'delivery', 'direct')),
  a TEXT NOT NULL DEFAULT '',              -- direct: the first id (smaller); else ''
  b TEXT NOT NULL DEFAULT '',              -- direct: the second id; else ''
  created INTEGER NOT NULL,
  first_chat INTEGER NOT NULL DEFAULT 0,   -- highest chat number before the channel: unread starts after it
  first_entry INTEGER NOT NULL DEFAULT 0,  -- highest entry number of the item before the channel
  thread_only INTEGER CHECK (thread_only IN (0, 1)),   -- null: the default of 16.6
  slow_seconds INTEGER CHECK (slow_seconds IS NULL OR slow_seconds >= 0),  -- null: the default of the kind
  CHECK (kind <> 'direct' OR (a <> '' AND b <> '' AND a < b)),
  CHECK (kind = 'direct' OR (a = '' AND b = ''))
) STRICT;

CREATE TABLE chat_message (
  number INTEGER PRIMARY KEY,
  channel TEXT REFERENCES chat_channel (id),  -- null: an unplaced SendMessage mirror only
  root INTEGER REFERENCES chat_message (number), -- thread root when it is a chat message
  entry INTEGER REFERENCES entry (number),       -- thread root when it is an entry of the item
  at INTEGER NOT NULL,
  user TEXT REFERENCES user (id),                 -- member id, 'human', 'server'; null for an agent not linked yet
  agent TEXT,                                     -- Claude agent id, or 'session:<first 8>' of an unknown session
  run TEXT,
  kind TEXT NOT NULL CHECK (kind IN ('message', 'sendmessage', 'decision', 'notice')),
  text TEXT NOT NULL,
  source TEXT NOT NULL CHECK (source IN ('chat', 'hook', 'server')),
  source_ref TEXT UNIQUE,                         -- 'sendmessage:<tool_use_id>'; null otherwise
  to_label TEXT,                                  -- mirror: whom it was sent to (member id or the raw to)
  edited INTEGER,
  withdrawn INTEGER,
  version INTEGER NOT NULL DEFAULT 1,
  asks TEXT,                                      -- JSON {"options": ["…"], "recommend": "…"}: a question (16.7)
  passed_on INTEGER,                              -- an ask for the user passed on by the PM, or asked by him or the human
  answers INTEGER REFERENCES chat_message (number), -- a decision: the ask it answers
  option INTEGER CHECK (option IS NULL OR option BETWEEN 0 AND 7),
  told INTEGER NOT NULL DEFAULT 0,                -- 1: a decision of the human, his word
  hidden INTEGER NOT NULL DEFAULT 0,              -- masked private words or secrets (mirrors only)
  masked_ack INTEGER,                             -- the PM read the masked mirror (16.11): null while the masked wake line announces it
  truncated INTEGER NOT NULL DEFAULT 0,
  CHECK (root IS NULL OR entry IS NULL),
  CHECK (channel IS NOT NULL OR kind = 'sendmessage'),
  CHECK (user IS NOT NULL OR agent IS NOT NULL),
  CHECK ((kind = 'sendmessage') = (source = 'hook')),
  CHECK (kind <> 'sendmessage' OR (root IS NULL AND entry IS NULL)),
  CHECK (kind <> 'notice' OR (source = 'server' AND user = 'server')),
  CHECK (kind <> 'decision' OR (source = 'chat' AND user = 'human' AND told = 1 AND answers IS NOT NULL)),
  CHECK (kind = 'decision' OR answers IS NULL),
  CHECK (edited IS NULL OR (source = 'chat' AND kind = 'message')),
  CHECK (withdrawn IS NULL OR (source = 'chat' AND kind = 'message')),
  CHECK (asks IS NULL OR kind = 'message')        -- JSON validated in Rust before insert: options (list of at most 8 texts), recommend (text or absent)
) STRICT;
CREATE INDEX chat_message_channel ON chat_message (channel, number);
CREATE INDEX chat_message_root ON chat_message (root, number);
CREATE INDEX chat_message_entry ON chat_message (entry, number);
CREATE INDEX chat_message_user ON chat_message (user, at);

CREATE TABLE chat_mention (
  number INTEGER PRIMARY KEY,
  message INTEGER NOT NULL REFERENCES chat_message (number),
  word TEXT NOT NULL,                             -- as it stands behind the @, without @
  user TEXT REFERENCES user (id),                 -- the member named, or 'human' for @user
  role TEXT,                                      -- the role id, for a role mention
  given_to TEXT,                                  -- member id, 'human', or null (waits for the PM)
  by TEXT,                                        -- who gave it
  read_at INTEGER,
  CHECK ((user IS NOT NULL) + (role IS NOT NULL) = 1)
) STRICT;
CREATE INDEX chat_mention_message ON chat_mention (message);
CREATE INDEX chat_mention_given ON chat_mention (given_to, read_at);

CREATE TABLE chat_read (
  channel TEXT NOT NULL REFERENCES chat_channel (id),
  user TEXT NOT NULL REFERENCES user (id),
  last_chat INTEGER,
  last_entry INTEGER,
  muted INTEGER NOT NULL DEFAULT 0 CHECK (muted IN (0, 1)),
  PRIMARY KEY (channel, user)
) STRICT;

CREATE TABLE chat_thread_read (
  root TEXT NOT NULL,                      -- key of the root: 'm77' or 'e5120'
  user TEXT NOT NULL REFERENCES user (id),
  last_chat INTEGER NOT NULL DEFAULT 0,    -- highest chat message number read in this thread (the root when m<n>, or replies with root = n or entry = n); 0 when none
  last_entry INTEGER NOT NULL DEFAULT 0,   -- highest entry number read in this thread (entries answering e<n>); 0 when none, also on a thread of a message
  following INTEGER NOT NULL DEFAULT 0 CHECK (following IN (0, 1)),
  PRIMARY KEY (root, user)
) STRICT;

CREATE TABLE chat_delivery (
  number INTEGER PRIMARY KEY,
  message INTEGER NOT NULL REFERENCES chat_message (number),
  to_user TEXT NOT NULL REFERENCES user (id),
  reason TEXT NOT NULL CHECK (reason IN ('direct', 'mention', 'user', 'reply', 'answer', 'ask')),
  state TEXT NOT NULL CHECK (state IN ('pending', 'claimed', 'sent', 'seen', 'failed', 'dropped')),
  claimed_by TEXT,
  claimed_at INTEGER,
  sent_at INTEGER,
  how TEXT CHECK (how IS NULL OR how IN ('session', 'wake', 'manual')),
  seen_at INTEGER,
  tries INTEGER NOT NULL DEFAULT 0,
  why TEXT,
  created INTEGER NOT NULL,
  UNIQUE (message, to_user, reason)
) STRICT;
CREATE INDEX chat_delivery_open ON chat_delivery (state, to_user, number);

CREATE TABLE chat_edit (
  number INTEGER PRIMARY KEY,
  message INTEGER NOT NULL REFERENCES chat_message (number),
  at INTEGER NOT NULL,
  text TEXT NOT NULL
) STRICT;
```

- **Migration 0010** (16.16.3) comes after `0009.sql`: it recreates `chat_channel` with kind `public`, creates `chat_issue` and adds `chat_thread_read.muted`; it changes no row. The counts become `MIGRATIONS` `[&str; 8]`, `schema::TABLES` `[Table; 38]`, `user_version` 10 and `NO_WORK` 16.
- The `Requests` of 16.10 write these rows through `Tx` in the one transaction of `store::change`, so each has its row of `change` and its verb (`chat_message`, `chat_edit`, `chat_withdraw`, `chat_decide`, `chat_give`, `chat_read`, `chat_settings`, `chat_move`, `chat_delivery`, `chat_hook`). `history` replays them; the export does not (16.9). The `change.fields` carry the text of the chat rows, in the database only.
- An entry of a comment or log makes the item's channel first (`chat::before_entry(tx, item)` called from `requests::entry` before the insert): no row yet → a `chat_channel` row with `first_entry` = the highest entry number of that item before the new entry. Items of kind `group` (and `page` when 7c is in the tree) have no channel. Imported entries make no channel row (mirror mode reads).
- The notice of a change is inserted in the same `Tx` (16.4), so it is in the same `change` row.
- **Entry mirror fields.** The projection reads the `entry` row as it is (`SELECT e.*`) and passes through the kinds and columns the tree has: `number`, `item`, `at`, `user`, `run`, `kind` (`comment`, `log`; `report` when 1g-1 is in the tree), `text`, `version`, `edited`, `withdrawn`, `answers`. When the row has a `file` column with a value (1g-1), `ChatMessage.file = D####`; when not, `file` is null. Comment questions of 2a (`asks`, `options`, `recommendation`, `passed_on`, `worded`) are **not** shown by this design: chat-1 has its own asks on chat messages (16.7), and 2a is not in main (16.15).
- **Not exported.** A test exports a ledger after messages, comments, notices, decisions and SendMessage mirrors of every kind, and asserts that no chat text, no `chat_` table and no `m77` key stands in any file of `.claude/ledger`, in `pm/` of the export or in its git commits; `NO_WORK` of `core/tests/ledger.rs` names the seven chat tables with this reason. **Not searched**: `search` sources of 15.5 get no chat table (a test searches a word of a chat message and finds nothing). Reading a channel does not write; only a change does (a `POST /api/chat/read` is a change with its row).

### 16.4 Authors, mentions, SendMessage and notices

**Author.** Every message of the API carries `author`, built by one function `chat::author(tx, user, agent)` from the `user` row (or, when only an agent id is known, from the run of that agent):

| Kind | When | Shown | Badge |
| --- | --- | --- | --- |
| `member` | `user` is a member (`kind = agent`, active or left) | name, link to `/people/<id>`; left: title `{role label}，已离开` | the role pair `{id, label}` from the `user` row, drawn by `RoleBadge` of T1429 (delivery 313); no lookup table in the web |
| `human` | `user = 'human'` | 您 (bold, `.of-user`) | none |
| `server` | `user = 'server'`, kind `notice` | 服务 (muted) | none |
| `agent` | no member: an agent id without a run, `session:<id>`, or an old word of the ledger | `agent <id>` or the word, plain (muted) | none |

- `Author { kind, id, name, role?: Named }`; the pair comes from the role table loaded from `roles.toml` (`people.rs` / `members.rs`), never from the web. Of T1429's `MemberName` the chat uses the `RoleBadge` pair directly; chat-2 adds optional `name` and `role` props to `MemberName` so that a name and its badge show while `/api/people` is still loading (16.12). `RoleBadge`, `toneOf` and `RoleLegend` are T1429's code; chat-2 does not copy them.
- An agent id belongs to one member for ever (2.3, `agent_taken`); a mirror stored with `agent` and no `user` looks the run up at each read, so after `pm run link` it shows the member. A message of a member who has left keeps its author and badge, marked left.

**Mentions** are read by **one scanner of this design**, `core/src/mentions.rs`, carried by chat-1 (2a's `core/src/mentions.rs` is not in main and is not cited or awaited). Its API:

```rust
// core/src/mentions.rs (chat-1). The one @ scanner of the service; comments of a later slice call the same.
pub enum Strictness { Strict, Loose }
pub enum Target { User(String), Role(String), Item(String) }   // User("human") for @user; Role(role id); Item("T1444")
pub struct Mention { pub word: String, pub target: Target, pub first: usize, pub last: usize } // byte range in the text as typed
pub struct Scanned { pub text: String, pub mentions: Vec<Mention> }   // text: names replaced by ids where known
pub fn scan(tx: &Tx<'_>, roles: &Roles, text: &str, strictness: Strictness) -> Result<Scanned>;
```

- **What it knows**: a member's id and name (`user` rows with kind `agent`, active or left); a role's id and label, and for a role with `single = true` also its short (`pm`, `wbs`, `dispatcher`, `coach`), which names that active member (`people::of_single`, `core/src/people.rs`); `user` and `用户` → `Target::User("human")`; an item word `T1234`, `T1234-1`, `B313` (`item_word`, same letters as ids of 3.1) when the item row exists → `Target::Item`; the longest word that fits (`@Java 工程师` before `@Java`), a word of ASCII letters ends at a letter, digit, `-` or `_` (`@lin-zhou-x` is one unknown word, a Chinese name may be followed by punctuation or a space); `@` after a letter or digit (`name@example.com`) and `@@` name nobody; text in code spans (between matching runs of backticks, in one line or a fenced block) and lines whose first non-blank character is `>` (a quote) are silent.
- **Normalization**: an ASCII word stays as typed (`@lin-zhou`, `@java-engineer`, `@pm`, `@user`, `@T1444`); a non-ASCII word is replaced by the id of its target (`@林舟` → `@lin-zhou`, `@Java 工程师` → `@java-engineer`, `@项目经理` → `@shen-yan`, `@用户` → `@user`).
- **Strict** (`chat_message`, `chat_edit`): an unknown word refuses 404 `not_found`: `Nobody is called @nobody. Named are members, roles, issues and tasks, @pm and @user; what is code stands between backticks.`; a member who has left refuses 409 `user_retired`: `@林舟: 林舟 has left.`; an unknown item 404 `not_found`: `@T9999: there is no T9999.`; nothing is written.
- **Loose** (a SendMessage mirror): the same scan; an unknown word, a member who has left and an unknown item stay as typed, are no mention and are never refused.
- **Rows and visibility.** One function `chat::record_mentions(tx, message, &scanned, writer, channel, root_author)` writes the `chat_mention` rows and the deliveries of a message (at creation and at an edit):

| Target | Row | `given_to` at once | Else |
| --- | --- | --- | --- |
| a member (`Target::User(id)` with `id` a member) | `user = id` | that member, when the writer is not that member; a member naming itself gets the row with `given_to = itself` and no delivery | never null; no delivery to itself |
| `@user` (`Target::User("human")`) | `user = 'human'` | `'human'` when the writer is the human or the PM member (4.7) | `NULL`; the PM sees `CHAT #m77 names the user: pm chat give m77 user`; `give {to: "user"}` sets `given_to = 'human'`, `by = <pm id>` |
| a role (`Target::Role(id)`: a role of many members; a single role resolved to its member above) | `role = id` | `NULL`; the PM sees `CHAT #m77 names a Java 工程师: pm chat give m77 <member>` | `give {to: <member>}`: member active and its role is the named one; sets `given_to = member, by = <pm id>`, one delivery `mention`; giving again to the same is unchanged; to another moves it when the member has not read it (`chat_mention.read_at IS NULL` and the delivery not `sent`/`seen`), else 409 `bad_transition`: `#m77 was read by ye-qing: write a new message.`; a message with two role mentions keeps two rows, each given by its own `give` |
| an item (`Target::Item`) | **no row** (16.9) | — | it is only a name in the text, made a link by `<Text>`; not in "Named in", not in `mentions_unread` |

- A mention of a member with `given_to` a member and not the writer makes a delivery reason `mention` (16.5), unless the message is a SendMessage mirror whose recipient is that member (then the row only: he has it in the direct channel). Reading the channel or the thread sets `read_at` for the reader's rows (16.2); an edit that names somebody sets `read_at = NULL` again for rows kept or added and deletes rows of names no longer there (as 4.7 for comments); a withdrawal deletes the rows of the message and sets each unseen mention delivery `dropped` with `why = 'mention removed'`.
- The web `<Mention>` (mention.tsx) turns `@<id>` into a link: a member to `/people/<id>` with the member's badge, a role to the role page (`/role/<id>` with T1429, on main `/people#<id>`), an unknown word stays text. `written()` of mention.tsx (line 86) stays the web helper that turns a chosen name into its id in the composer; the server scans again and normalizes; no second `@` parser exists in the service.

**`SendMessage` of the harness is mirrored.** Agents still send each other messages with Claude Code's own tool `SendMessage`; nothing forces them to change. The mirror is a spool like the reports of 4.9, whose rules of installation apply unchanged.

1. `tools/pm/hooks/pm-chat.mjs`, committed in `tools/pm/hooks/` (not copied anywhere), is a `PostToolUse` hook with matcher `SendMessage`, command `node` with `args: ["${CLAUDE_PROJECT_DIR}/tools/pm/hooks/pm-chat.mjs"]` and `timeout: 5`. **Entering it is the user's yes** (4.9 "Entering the hook"): it changes `.claude/settings.json`, so the user adds it by hand in the `"PostToolUse"` list beside the other hooks (the block is given here); `install.sh` does not edit `.claude/settings.json`. It writes one JSON file into `~/.cobaltite/pm/chat`: `{at, tool_use_id, agent_id, session_id, to, message}` — the input of the tool as Claude Code gives it (`tool_input.to`, `tool_input.message`, the optional ids; `summary` is not kept) and nothing of the transcript. Above 64 KB the text is cut with a line that says so. It writes the file under a `.tmp` name and renames it complete at once; mode 0600; the folder is made mode 0700 if missing; it never opens a transcript, asks nobody, prints nothing, catches every error and ends with 0 (a hook which fails holds up no agent). Tested by `node --test tools/pm/hooks/pm-chat.test.mjs`.
   ```json
   "PostToolUse": [
     { "matcher": "SendMessage",
       "hooks": [ { "type": "command", "command": "node", "args": ["${CLAUDE_PROJECT_DIR}/tools/pm/hooks/pm-chat.mjs"], "timeout": 5 } ] }
   ]
   ```
2. The server takes the files up at its start and in a thread of its own every 500 ms (`Service::take_chat_hook`), in the order of their names (time first), each as one change `chat_hook` (user `server`), and deletes each after its row is written; another change of the service is not held by long. In mirror mode nothing is taken: files stay in `chat/` and are taken after `set_mode` service. `.json` files only; a `.tmp` older than 24 h is removed at start. The same `tool_use_id` twice is one row (`source_ref = 'sendmessage:' || tool_use_id` UNIQUE): a second file with the same id is deleted without a row (a crash between row and delete loses nothing). A file which cannot be read or parsed moves to `chat/bad/<name>` and one `CHAT` line of `pm wake` names the count and first file; the files behind it go on.
3. **Whose it is.** `agent_id` → the member of the run with that agent id (2.3), with its run; no run yet but a top-level agent (its `meta.json` under `subagents/` has `spawnDepth` 1, as 4.9) → stored with `agent` and no `user` (the author is `agent <id>` until a link gives the member); no `agent_id` and `session_id` equal to the `agent_id` of the open run of the PM member → the PM member (`shen-yan`); no `agent_id` and another session → stored with `agent = 'session:<first 8>'`, unplaced; no `agent_id` and no `session_id` → ignored (nothing stored, the file deleted); a helper (`spawnDepth` above 1) or an agent without `meta.json` → ignored (nothing stored, the file deleted). **The PM session id** comes from `Hello`: the request `Hello { take_over, session: Option<String> }` (serde default so an old body still works) stores `session` in the new PM run's `agent_id`; `pm hello pm` sends `CLAUDE_CODE_SESSION_ID` from the environment when it is set (4.9, 6.4). Without it no PM session is stored and such a mirror is unplaced (nothing is guessed).
4. **Whom it went to** (`to`, one of a name Claude Code accepts): an agent id of a run → its member (or the PM); a member id or a member's name (active or left); a short of a single role (`pm`, `wbs`, `dispatcher`, `coach`); `pm`, `team-lead`, `main`, `coordinator` → the PM member; `user`, `human` → the human only when the sender is the PM member (otherwise unplaced); else unresolved (the raw word stays in `to_label`).
5. **Where it goes.** Sender resolved to a member or the PM, recipient resolved to a member, the PM or the human, and the two not the same → the direct channel `direct:<a>:<b>` (sorted: a member, the human `human`, the PM `shen-yan`; `chat::ensure` makes the row at this first write with `first_chat` = 0 and `first_entry` = 0). Otherwise the row has `channel = NULL`: **unplaced** (an agent not yet linked to a member has no id for a direct channel; `user` from a member is unplaced as well). `pm chat move <key> <channel>` by the PM places it; before the move sets the channel, `chat::ensure` makes the target's row when missing (`first_chat` = the highest `chat_message.number` already in that channel, 0 in practice; an existing row keeps its `first_chat`, 16.2). The mirror's number is the global number given at hook intake, so it can be below the numbers of messages already in the channel and the target's fence does not put it after them: unread follows each reader's cursor (`number > C`, 16.2), and the masked line follows `masked_ack`, which the move leaves null (16.11). The text and `to_label` stay; its mention rows of other members make their deliveries `mention` then, and its mentions stay unread; no delivery is made to the recipient.
6. The row: kind `sendmessage`, source `hook`, `root` and `entry` null, `user` as above (the PM or a member) or null with `agent`, `run`, `text` cut at 16,000 characters (`truncated = 1` and the mark `…（已截断，16000 字符）`), mentions scanned **loose**. **No delivery** is made for the recipient: the harness already gave it to him. A mention of another member inside the text makes a delivery reason `mention` as everywhere; a mention of the recipient makes the row of mention only; an unplaced row makes no delivery. Private words and secrets (3.4, 4.9) cannot be refused after the fact: `chat_hook` is exempt from `words::check`; in `apply` `secrets::mask` (secrets.rs) masks each with `▇▇▇`, `hidden` counts the places, and `pm wake` says `CHAT {n} mirrored messages had a private word, masked: pm chat read <key>`. The masked line counts only a mirror in a channel (`channel IS NOT NULL`, `hidden > 0`, `masked_ack IS NULL`, 16.11), whatever the PM's cursor; an unplaced masked mirror is counted by `CHAT-UNPLACED` and moved first (`pm chat move`), and after the move its `masked_ack` is still null, so it stands under the masked line with its `pm chat read <key>` also when the PM's cursor already covers its number (`pm chat read <key>` sets `masked_ack`; the cursor moves only forward).
7. The mirror is never edited, withdrawn or decided in the chat (`source` and `kind`); `pm chat edit`, `withdraw`, `decide` refuse 400 `{key} is not a chat message.` / `{key} is not a question.`. It is readable at once by the human; two agents' direct channels show in the human's list, but count no unread for him unless he wrote there, follows the thread of a reply, is named, or an ask there is open to him (16.2).
8. A SendMessage mirror and a message an agent sends with `pm chat send` are two ways: `pm chat send` records and **queues** the message (16.5); the harness message is recorded after it was delivered and never creates a delivery to its recipient. **A queued delivery is never sent with `SendMessage`**: `how` is `wake` (a start or resume with the messages as its first words), `manual` (the PM marks it sent to an open run whose next `pm` command will show it) or `session` (a client hands them through an open session; the API and the CLI keep `session` as a value of `How` (16.10, 16.11); the conductor never sets it — all its deliveries are `wake`, 17.9 — and the manual PM sets only `wake` or `manual`, 16.5). So one message is never stored twice, once as `message` and again as `sendmessage`. The hook switched off loses only the mirror of that session's `SendMessage` (no agent breaks; `node --test tools/pm/hooks/pm-chat.test.mjs` and the install test of 16.11 check the script and the folder).

**Notices.** `Done` (`core/src/requests.rs`) gains `pub notices: Vec<chat::Notice>`. The handlers whose change speaks push a `Notice` in the transaction they change; `requests::apply` after its match calls `for n in &done.notices { chat::notice(tx, who, user, n)?; }` in the same transaction; a verb not in the table pushes none. `Notice` carries only ids and values the handler already has (no second lookup of the change): `Dispatch { task, name, role, run }` from `work::dispatch`; `Transition { task, kind, from, to, round?, points? }` (labels from the workflow and template the handler used; `round` and the first line of the points, 120 characters, of a Return) from `change::shift`, `work::start`, `work::submit`, `work::pass`, `work::give_back`, `work::skip`, `work::reopen`; `Flag { item, reason, waits }` and `Unflag { item }` from `change::set_flag` and `change::take_flag`; `State { item, to, why }` from `work::set_state`; `SprintStart { day, goal }`, `SprintGoal { day, goal }`, `SprintChoose { day, issue }`, `SprintUnchoose { day, issue, why }`, `SprintEnd { day, reached, why }`, `SprintCancel { day, why }` from `sprint::start_by_hand`, `sprint::set_goal`, `change::choose`, `change::unchoose`, `sprint::end_by_hand`, `sprint::cancel`, and `sprint::clock` (End and Start for each day it closes or begins); `DeliveryOpen { id }`, `DeliveryAdd { delivery, issue }`, `DeliveryTake { delivery, issue, red }`, `DeliveryPush { delivery, commit }`, `DeliveryGiveUp { delivery, why }` from `delivery::open`, `delivery::add`, `delivery::take_out`, `delivery::push` (also reached through the push task by `change::shift`, which then pushes this notice only, no Transition), `delivery::give_up`. `work::block` pushes none: it writes `Blocked: {why}` as a log entry, which is shown in the task channel already. `chat::notice(tx, who, user, notice)` formats the words, finds the channel (`task:<task>`, `issue:<item>`, `delivery:<id>`, `sprint:<day>`), makes it if missing (`chat::ensure`), and inserts the row (`kind = notice`, `user = server`, `source = server`, `channel`, `at = tx.now`, `text`); the actor of a transition notice is named as in 16.4 (`您`, the member's name, `服务`). The words use the labels of `workflow.toml` and of the kinds in force; ids are linked by `<Text>` as in a comment.

| Change | Channel | Text |
| --- | --- | --- |
| `Dispatch` | the task's channel | `{name}（{role label}）接手 {task} {kind label}，运行 {run}` |
| `Move` (and `Start`, `Submit`, `Pass`, `Return`, `Reopen`, `Skip`, and a day's automatic end and start by `clock`) | the task's channel (a sprint day's channel for clock) | `{task} {kind label}：{from label} → {to label}（{actor}）`; a return adds `；第 {round} 轮：{first line of the points, 120 chars}`; a clock end and start use the SprintEnd and SprintStart rows below |
| `SetFlag` / `TakeFlag` on an item | the item's channel (task or issue) | `{item} 受阻：{reason}（等 {for}）` / `{item} 解除受阻`; with no `for`: `{item} 受阻：{reason}` (no parenthesis); several `for` joined `、` |
| `SetState` on an issue | the issue's channel | `{item} → {state label}` (with `（{why}）` when a reason is given) |
| `StartSprint` | `sprint:<day>` | `Sprint {MM-DD} 开始，目标：{goal}` (or `Sprint {MM-DD} 开始（还没有目标）`) |
| `SetGoal` | `sprint:<day>` | `Sprint {MM-DD} 目标改为：{goal}` |
| `ChooseIssue` / `UnchooseIssue` | `sprint:<day>` | `Sprint {MM-DD} 加入 {issue}` / `Sprint {MM-DD} 移出 {issue}` with `（{why}）` when a reason is given |
| `EndSprint` / `CancelSprint` | `sprint:<day>` | `Sprint {MM-DD} 结束：{达到目标\|未达到目标}` with `（{why}）` when given / `Sprint {MM-DD} 取消（{why}）` |
| `OpenDelivery` | `delivery:<id>` | `交付 {id} 开始` |
| `AddToDelivery` / `TakeOutOfDelivery` | the delivery's channel and the issue's channel (two rows) | `{issue} 加入交付 {delivery}` / `{issue} 移出交付 {delivery}（{red}）` |
| `PushDelivery` | `delivery:<id>` | `交付 {delivery} 推送完成 {commit}` |
| `GiveUpDelivery` | `delivery:<id>` | `交付 {delivery} 放弃：{why}` |
| all other requests (`Block`, `Join`, `SetReached`, `Cause`, `Stop`, `Withdraw`, fields, marks, first, claims, links, waivers, sections, files, persons, machines, prices, templates, questions, and every chat verb) | — | no notice (a comment or log is mirrored; an ask is a chat message) |

A notice is written with `user = 'server'`, `source = 'server'`, kind `notice`, `channel` the channel above (made if missing); it ignores thread-only and limits (the service writes it); it is not unread, wakes nobody and makes no delivery.

### 16.5 Who reaches whom: delivery, wake, digest, the conductor

A message can be seen by everyone who opens the channel; a **delivery** is what must reach an agent's (or the PM's) attention. One function `chat::deliveries_for(tx, message, author)` makes the rows of `chat_delivery` at the message's creation (and at a decision's, and at a move of an unplaced mirror); a later change to a message (edit, `give`, move) adds what it newly owes and never twice (`UNIQUE (message, to_user, reason)`). The PM member id is `people::member(conn, "pm")` (`shen-yan` today); `to_user` and `claimed_by` hold that id or `human`/`conductor`.

| Message | Recipient(s) | Reason | Ready |
| --- | --- | --- | --- |
| Human in a direct channel | the other participant | `direct` | at once |
| Human in a non-direct channel, naming member(s) | each named member (not the human) | `mention` | at once (one wake per member per 60 s, below) |
| Human in a non-direct channel, naming no member | the PM member | `user` | at once if it answers a message or entry of the PM (its thread root's author is the PM); else after `digest_minutes` of the kind (10 minutes; 0 direct) |
| Human naming a role | none yet; the PM is told in `pm wake` | — | after `give` to a member: reason `mention` |
| A member or PM naming a member or PM (not himself) | that member | `mention` | at once |
| A member or PM naming a role, or `@user` by a non-PM member | none yet; the PM is told | — | after `give`: `mention` |
| A non-PM member's ask (`asks`, `passed_on` null) | the PM member | `ask` | at once; `give {to: "user"}`, a decision on the ask or the withdrawal of the ask sets the PM's row `seen` (`seen_at = now`) when it is `pending`, `claimed` or `sent`; a `seen`, `failed` or `dropped` row stays |
| A decision of the human on an ask | the asker, when a member or the PM (none when the asker is the human) | `answer` | at once |
| A reply in a thread of a non-direct channel, by the human, a member or the PM | the author of the root (the message or the entry), when it is a member and not the writer; not when the human's reply answers the PM's own root (the PM's `user` delivery is at once, above) | `reply` | at once |
| A member's plain message in a channel | nobody (in the unread of members watching the channel, their inbox and brief; the PM sees it in the channel, not in its inbox) | — | — |
| A SendMessage mirror | nobody for the recipient (the harness delivered); mentions of other members as above | `mention` for them | at once |
| A notice | nobody | — | — |

- **Direct messages of the user and a member reach that member only**; the PM is not told of them (privacy of the two). Everything the user says in a non-direct channel without a member's name reaches the PM, as his word (4.7).
- **A reply's recipient.** A reply in a thread of a non-direct channel goes to the author of the root (the message or the entry), when that is a member and not the writer, as `reply` at once — a member's, the PM's and the human's reply alike (a human's reply reaches the member whose root it answers even when the message names no member; the PM also has the `user` delivery of the human's message, digest 10 min or at once when the root is the PM's). When the human's reply answers the PM's own root there is no `reply` row: the PM's `user` delivery is ready at once. A reply in a direct channel makes no `reply` row: the other participant has the `direct` row. A reply to a root of the human (or of the service) notifies nobody by `reply`.
- **One row of `chat_delivery`** per message, recipient and reason: `state` `pending` → `claimed` (`claimed_by`, `claimed_at`) → `sent` (`sent_at`, `how`, `tries + 1`) → `seen` (`seen_at`), or `failed` (`why`), or `dropped` (`why`). **Expiry.** A claim older than 300 s is free again: `chat::outbox` reports a `claimed` row with `claimed_at <= now - 300` as ready again without writing, and `claim` takes rows in state `pending` or such an expired `claimed`; `sent`/`failed` on an expired claim refuse 409 `bad_transition`: `The claim of m77 expired: claim again.`. **A member who leaves** while rows wait: the retirement (`people::set_active` false, inside `requests::apply` of `RetirePerson`) marks its `pending` and `claimed` rows `failed` with `why = '{id} has left'` in the same transaction and change row (`retire_person`); a later `claim` of a retired member refuses 409 `user_retired`: `{id} is retired.` and writes nothing; rows already `sent` stay so. Nothing is marked in a change that is refused (a refusal rolls the transaction back). **`seen` of an ask.** The PM's delivery of a non-PM member's ask (reason `ask`) is set `seen` with `seen_at = now` by `give {to: "user"}`, by a decision on the ask and by the withdrawal of the ask, when the row is `pending`, `claimed` or `sent`; a row already `seen`, `failed` or `dropped` stays as it is. A chat read sets the reader's `sent` deliveries `seen` as 16.2 says; no other act sets a row `seen`.
- **Ready and digest.** `chat::outbox(tx, now)` gives the groups by `to_user`, oldest first, each with `ready`, `why_not` (`"digest"`, `"wake"`, `"digest and wake"`, or none), `ready_at` (the second when it becomes ready; none when ready), the member's open run and linked agent, and its messages (at most 20 messages and 10,000 characters of text, at least one message; the rest stay pending for the next call). A group is not ready while the oldest of a reason `user` is younger than `digest_minutes` of the channel's kind (`digest_minutes = 0` for direct), or while the member had a `wake` sent less than `wake_seconds` (60 s) ago (`sent_at` of a row with `how = 'wake'`). Every other reason is ready at once; `ask` and `answer` never wait for a digest.
- **Claim, send, fail, retry, drop.** `POST /api/chat/deliveries/claim {user}` (PM token, or in-process the conductor user) takes the pending (or expired-claim) rows of that user up to 20 in one transaction: sets `claimed`, `claimed_by` (the actor's user id), `claimed_at = now`; a second claimer gets nothing (`No pending delivery for lin-zhou.`); a member who has no pending row gets that; a retired member gets 409 `user_retired`. `…/sent {keys, how}` (`how`: `session`, `wake`, `manual`) sets `sent`, `sent_at`, `how`, `tries + 1`; each key must be `claimed` and not expired. `…/failed {keys, why}` sets `failed` with a non-empty why and `tries + 1`. `…/retry {keys}` sets `failed` back to `pending` (claims cleared); after 3 failed tries the conductor leaves it failed and the PM decides (`…/drop {keys, why}` sets `dropped` from `pending`, `claimed` or `failed`; a `sent` or `seen` one refuses 409 `{key} was already sent.`). `how` belongs to `sent` only (`session`, `wake` or `manual`); a claim records no way of delivery.
- **How a member is reached.** The conductor (17.2, 17.9) is the one that delivers; the manual PM does the same when it is off. A member is reached by a **wake**: one start or resume of the member's agent with the group as its first words, `how = wake`, made when no invocation of the member's session is running — for a member with an open run linked to an agent whose session is the conductor's, and equally for a member whose agent ended (the run stays open, 2.3) or which is idle (no invocation running). While an invocation of that member runs the group stays pending and the agent sees it on its next `pm` command, whose answer ends `N new chat messages for you: pm chat read` (16.11). **`how = session` is never set**: the conductor delivers only by wake (17.9), and the manual PM marks `how = wake` with `pm resume` or `how = manual` for an open run that will pick it up from its next command; `session` remains a value of the API's `How` (16.10) and of the CLI's `--how` (16.11), for a client that hands deliveries through an open session; neither the conductor nor the manual PM sets it. If the wake cannot be made now (budget, concurrency or stuck, as the conductor's rules say) it stays pending and `pm wake` says so. Retired members are not woken. A failed wake (the run did not start) is `failed` with the words of the error; it never silently vanishes.
- **The conductor's contract of chat** (its `server` side, one place): in-process it calls `chat::outbox(reader, now)` and `store::send(&self.store, &Actor { user: "conductor", run: None }, None, &Request::ChatDelivery { .. })` for claim, sent, failed, retry and drop; over HTTP the same are `GET /api/chat/outbox` and `POST /api/chat/deliveries/{claim,sent,failed,retry,drop}` with a PM token. Both paths run the same `requests::apply` arm, so they give the same answers and write the same `change` rows (`user = conductor` or the PM member). It reads `outbox` only: no `unplaced`, no channel or message read, no `chat_move` (16.8, 16.10; 17.2). It treats a group with `ready = false` as not yet due, wakes at most once per member per 60 s, and after `sent` with `how = wake` its audit row is its own. **When the conductor is off** the manual PM does the same delivery from its session (with its PM token, which also reads `unplaced` and places it with `pm chat move`, 16.8, 16.10): `pm wake` shows the lines of 16.11 (`CHAT for lin-zhou …: pm resume lin-zhou`), `pm chat outbox` lists, `pm chat claim lin-zhou`, the PM delivers with `pm resume lin-zhou` (`--how wake`) or marks `--how manual` for a run that will pick it up from its next command, then `pm chat sent <keys> --how wake|manual`, or `pm chat failed <key> "<why>"`. The PM never delivers a queued message with `SendMessage` (a SendMessage it writes is its own message, mirrored, 16.4). Until either delivers, the messages stay in the database and in `pm wake`; no message is lost by a missing conductor.
- **Agents ask, they do not listen (7.5).** `pm chat inbox` (token) gives the unread of the member's watched set: channels of issues and tasks of its open assignments, its direct channels, threads it follows, and messages that name it; at most 8 whole messages, then `… and N more: pm chat read`. `pm chat read [<keys>]` marks them read as 16.2 says (`chat_read`, `chat_thread_read`, `chat_mention.read_at`, and the reader's `sent` deliveries `seen`); without keys all of its unread; with keys the cursors up to each key (16.2 Reading), and the CLI prints `marked N` (16.11). Every answer to a command with a member's token carries `chat_unread` (the count; `chat::unread_of(reader, user)`), and `pm` prints after it `N new chat messages for you: pm chat read` (as 2a does for comment mentions); `pm brief` has a section `聊天` (16.11). Nothing is marked seen by reading the channel on the screen of the human.
- **The PM's own.** Messages to the PM are the rows with `to_user` = the PM member id; the PM token sees them in `pm chat inbox` and `pm chat outbox`. A human message in a non-direct channel is **the user's word** (4.7): while the PM has not heard it — `chat::heard(tx, message)`: no message of the PM member in that channel or thread afterwards, no change by the PM member after it whose item is the channel's item or a task of it, and no change by the PM member afterwards whose answer carries `told_from = "m<n>"` for it — `pm wake` shows it in `CHAT`; to have read it is not enough (as for comments). A `--told-from` of it or a PM change at the item marks it heard.
- **The conductor user** is the system user of 17.2 (`id = "conductor"`, `name = "调度器"`, `kind = "system"`, no role). chat-1 adds an idempotent open step (`chat::ensure_conductor(tx)`, called from `Store::open` after `set_up`): when no user `conductor` exists it inserts it and notes one change row (`user = server`, `verb = conductor_user`); a second open adds nothing; the conductor slice's ensure finds it. `chat::may` knows the actor by its `user` row (`human`, role `pm`, agent member, `conductor`, `server`), not by a token.

### 16.6 Flood control, thread-only and limits

The numbers are constants of one module, `chat::limits` (not a file to load):

| Limit | Value | On whom |
| --- | --- | --- |
| Maximum length of a posted message | 4000 characters (Unicode scalar values), raw and after mention normalization | all (`too_long` 413) |
| Maximum length of a mirrored `SendMessage` | 16000, then `truncated = 1` and a mark | mirrors (never refused) |
| Messages a member may post in one channel in a minute | `sprint` 12, `delivery` 20, `issue` 20, `task` 20, `direct` 30 | members (`too_fast` 429); the human not limited |
| Messages a member may post over all channels in a minute | 60 | members (`too_fast` 429) |
| Seconds between two messages of one member in a channel (`slow_seconds`) | `sprint` 5, others 0; a channel row overrides (`slow_seconds`) | members (`too_fast` 429); the human not |
| Digest of a `user` delivery to the PM | 10 minutes for `sprint`, `delivery`, `issue`, `task`; 0 for `direct` | 16.5 |
| One wake of a member | at most one in 60 seconds (`wake_seconds`); its messages are coalesced into it | 16.5 |
| Options of an ask | at most 8, each non-empty after trimming | 16.7 |

- **The rate window** is counted from the rows of `chat_message` in the database: messages by that user in that channel (or in all) whose `at` is within the last 60 seconds (older than `now - 60` and not later than `now`), of `kind` `message` or `sendmessage` (mirrors count, so an agent that floods with `SendMessage` is held when it uses `pm chat send`); `decision` and `notice` do not count; a message of the human does not count. **The wait (`Retry-After`).** One function `chat::wait(tx, user, channel, now)` computes for each violated condition the seconds until it is free: for a count limit `L`, the `(count - L + 1)`-th oldest counted `at` within the window, plus 60, minus `now`; for `slow_seconds = s` (when above 0), the newest counted `at` of the user in the channel plus `s`, minus `now`; each at least 1; `N` = the largest. The refusal is 429 `too_fast` with `Refusal.retry_after = Some(N)` and the header `Retry-After: <N>` (16.10): `Too fast in #{id}: wait N seconds (more than 12 messages a minute).` for a per-kind count, `Too fast: wait N seconds (more than 60 messages a minute).` for the all-channel count, and `Too fast in #{id}: wait N seconds.` when only `slow_seconds` is violated; when a count and slow are both violated the count's words are used with the largest `N`. A member refused writes nothing and creates no delivery.
- **A mirror is never refused** (it already went): it is stored; when a member's messages in a channel (kind `message` or `sendmessage`, by its user) in the last minute are more than the kind's limit, `pm wake` shows one `CHAT` line `CHAT {id} sent {n} messages in a minute in #{channel}` until that minute has passed.
- **Thread-only.** A channel is thread-only when its `chat_channel.thread_only = 1`, or when it is null and the channel is closed (16.2 table: item in `done`, `dropped`, `skipped`, `unrecorded`, `pushed`, `given_up`, `closed` or `cancelled`, or a sprint day closed or cancelled). In a thread-only channel a top-level message is refused `thread_only` 409 (4.3): `#{id} takes replies in threads only: give the thread of a message you answer.`; replies are accepted. The human and the PM may set `thread_only` to 0 or 1, and `slow_seconds` to a number or null (`POST /api/chat/channels/<id>/settings`, `pm chat settings`): absent leaves the stored value unchanged, `null` takes the default of 16.2/this table again, a value sets it. A member may not (403). Notices bypass thread-only. A direct channel is never thread-only.
- **The human is not throttled**, since he is one person at a keyboard; the length and private-word rules still bind him.
- **Digest** is the batching of 16.5: plain `user` messages to the PM wait `digest_minutes` (and become ready at once when they answer the PM); one wake carries all pending messages of the member up to 20 messages and 10,000 characters (the rest stays through `… and N more`). Direct messages, mentions, asks, answers and replies never wait for a digest. The three together — per-kind limits, thread-only closed channels, digest — are the flood control.

**The `--told-from` path** and the ask of a message are 16.7; the exact requests, order and words are 16.10.

### 16.7 Questions, decisions and the words of the user (`--told-from`)

**An ask of a message** is a question to the user, with options and a recommendation, in the chat. It is the question of 4.6 in the ringing of a channel: an agent which asks the user goes through the PM first; the PM or the human asks at once.

- `POST /api/chat/messages` may carry `ask: {options?: [string], recommend?: string}`; at most 8 options, each trimmed not empty (`bad_request`: `An option is a text.` / `At most 8 options.`); `recommend` is trimmed and stored when not empty (a short text, not necessarily one of the options); an empty `recommend` is no recommendation. The ask lives in `chat_message.asks` as `{"options":["…"],"recommend":"…"}` (`recommend` absent when none); only a message (top-level or a reply) may carry it.
- **State**, worked out from the row (one function `chat::ask_state`): `withdrawn` when the message is withdrawn; `answered` when a decision has `answers = number`; `asked` when `passed_on IS NULL` (a non-PM member wrote it; the message stands in its channel like any message, only the PM may pass it on and a `decide` before that is refused 403); else `open`. The writer is the human or the PM member (role `pm`) → `passed_on = now` at creation. A non-PM member's ask makes a delivery reason `ask` to the PM member at once (16.5) and the PM wake line `CHAT #m77 asks the user: pm chat give m77 user` (16.11).
- **`give` to the user** (`POST /api/chat/messages/<key>/give {to: "user"}`, PM only): on an ask of a non-PM member, sets `passed_on = now` and sets the `ask` delivery of the PM `seen` (`seen_at = now`, 16.5); it writes **no** `chat_mention` row (an ask is not a mention; for the human the channel moves to unread mentions first and the ask is `open`, 16.2). On a message with an `@user` mention it sets `given_to = human, by = <pm id>` of that row. On a plain message with neither 400 `{key} names no user.`. On an ask already passed on: unchanged.
- **Decide** (`POST /api/chat/messages/<key>/decide {option?: int, words?: string}`, human only): the message must have `asks`, must not be withdrawn (`bad_transition` 409: `#m77 was withdrawn.`), must not be answered (`bad_transition` 409: `#m77 is answered: m80.`), and must be passed on (`not_allowed` 403: `#m77 waits for the PM: only the PM passes it to the user.`); `option` in `0..len-1`, or non-empty `words`, or both (`bad_request` 400: `#m77 has 3 options: give 0 to 2, or words.` / `#m77 has no options: write an answer.` / `Choose an option or write an answer.`). It writes one row: kind `decision`, source `chat`, `user = 'human'`, `answers = n` (the ask), `root` and `entry` those of the ask (the decision is a reply in the ask's thread), `option`, `told = 1`, text = the option's text when `words` is empty, else `words` (the choice is in `option`); and, in the same transaction, a delivery reason `answer` to the asker when it is a member or the PM (16.5; none when the asker is the human), the ask's PM `ask` delivery `seen` (`seen_at = now`, 16.5), the asker's unread and the PM's wake line when the asker is the PM (`CHAT {n} for the PM: pm chat outbox`). It changes no item (a decision is the user's word; the act follows by the PM, below). A second decide is `bad_transition`. The screen shows the chosen option beside the ask and disables its buttons.
- **Withdraw of an ask**: the author may withdraw a message with an `asked` or `open` question (`chat_withdraw`), not one answered (`bad_transition` 409: `#m77 is answered: m80.`). Its PM `ask` delivery is set `seen` (`seen_at = now`, 16.5) when it is `pending`, `claimed` or `sent`; the ask state is then `withdrawn`.
- Comment questions of slice 2a (`entry.asks`, `Reply`, `pass-on`) are not in main and are not part of this design (16.3, 16.15); the chat's asks are the ones above.

**Decisions and the words of the user.** The human's decision is a message of the human (`told = 1`); a message of the human in the chat is his word as a comment of his is (4.7). `--told` stays what it is; a change may now quote the user's words by **`--told-from <key>`** (`m77` of a chat message or decision, `e5120` of a comment): the named field `told_from: Option<String>` of the request's struct — in `SetFields` it is a named field beside `told` (`api/src/lib.rs` `SetFields`), **not** in `fields` (the flattened map tries to set an issue field and would refuse `told_from of T1444 cannot be set here`).

| Request with `told` (in main) | Field of the change which keeps the words |
| --- | --- |
| `SetFields` (priority) | `issue.priority_told` (`requests.rs` `set_fields`: `set.told` filled) |
| `SetFirst` | the words in `issue.first`; `change.reason = told to the PM: <words>` (`points::set_first`) |
| `SetGoal` | `change.reason = told to the PM: <words>` (`sprint::set_goal`, `told_words`) |
| `CancelSprint` | `change.reason = {why} (told to the PM: <words>)` (`sprint::cancel`) |

`Reply` (2a) and `DecidePage` (7c) are not in main; when a slice adds them it adds `told: Option<String>` and `told_from: Option<String>` to its request and keeps the words in its own field or `change.reason`, and `chat::resolve_told` serves it unchanged. This design does not cover them and no case names them.

1. One function, `chat::resolve_told(tx, &mut request) -> Result<Option<String>>`, runs in `store::change` **after** `known` and `chat::prepare` and **before** `permissions::check`; `store::would` and `Store::checks` call it on their copy too. It returns the key when the request has `told_from`; nothing else asks this question. `store::change` keeps the key; after `requests::apply` it inserts `told_from: "<key>"` into `done.more` (so `Answer` — which flattens `more` — and `change.answer` carry it; `change.answer` is written with it).
2. It looks the key up: a chat message `m<n>` of kind `message` or `decision` and `user = 'human'`, or an entry `e<n>` of kind `comment` and `user = 'human'`. Not a `m`/`e` key or missing: 404 `not_found`: `There is no message {key}.` Withdrawn: 409 `bad_transition`: `{key} was withdrawn: its words cannot be told.` Not of the human (another user, a notice, a SendMessage mirror, an agent's message, a log entry): 400 `bad_request`: `{key} is not a message of the user.`
3. With both `told` and `told_from`: the words of `told` (trimmed) must stand in the text of the message as one contiguous piece (trimmed); else 400 `bad_request`: `--told "{told}" is not the words of {key}: the message says "{first 120 chars}".` With `told_from` alone (or `told` empty): `told` becomes the text of the message (trimmed). Then `permissions::told` and every handler see an ordinary `told`; nothing in `permissions`, `points`, `sprint`, `requests` is changed.
4. The answer of the change and the history row (`change.answer`) carry `told_from: "<key>"`; `pm history` prints `words from chat <key>` after the change's line (cli/src/show.rs, from the answer JSON).
5. `--told` without `--told-from` works as before (the PM quoting what the user said elsewhere); `--told-from` is the verifiable case. The CLI keeps `--told <words>`; `--told-from <key>` may stand alone and fills the words.

### 16.8 Permissions

`roles.toml` is unchanged. `Permission::Comment` is needed to post (`needed()` returns `Some(Permission::Comment)` for `ChatMessage`: every role of the list has it, the `system` set has not, so `system` gets the generic refusal `system may not comment: ask the PM.`). In `permissions::check`, after the `needed` branch, every chat request is decided by one function `chat::may(tx, user, request) -> Result<()>` (`needed()` returns `None` for the other chat verbs; `chat::may` sees the prepared request, 16.10) with `not_allowed` 403. Reads do not pass `permissions::check`; one function `chat::may_read(tx, user, channel) -> Result<()>` decides them (and the channel list filters with the same predicate `chat::in_scope(tx, user, channel)`); `outbox` is read only by the PM token or the conductor in-process; `unplaced` only by the PM token.

The actor is known from its `user` row: `human` (kind human); the PM member (active agent with role `pm`, `shen-yan`); another active member (kind agent); `conductor` (system, 17.2); `server` (system, the hook and notices); `pool` (system, nothing). A retired member has no open run (2.3, `known` refuses). "Own direct" means a direct channel the member is one of the two of.

| Action | Human (browser) | PM member (role `pm`) | Other member (active) | Conductor (in-process, `conductor`) | `server` (hook, notices) |
| --- | --- | --- | --- | --- | --- |
| Read channels, channel, messages, thread, unread and the channel of each `read` key (`chat::may_read`) | all | all non-direct and its own direct | all non-direct and its own direct | `chat::outbox` only | writes only; reads internal |
| Read `outbox` | no | yes | no | yes (in-process) | no |
| Read `unplaced` | no | yes | no | no | no |
| Post in a non-direct channel (top-level or reply) | yes | yes | yes (`Comment`), except thread-only top level | no | notices only |
| Post in a direct channel | yes, if a participant | yes, if a participant | yes, if a participant | no | no |
| Start a direct with the user (`to: user` or its direct with the human) | yes | yes | **no** (`Only the PM writes to the user directly: ask the PM to pass it on.`) | no | no |
| Start a direct with a member | yes | yes | yes | no | no |
| Edit, withdraw own chat message (`kind = message`, `source = chat`) | own | same | same | no | no |
| Ask the user / decide | ask yes; decide an ask passed to him | ask yes | ask (goes to the PM first) | no | no |
| `give` a mention or an ask to a member / `user` | no | yes | no | no | no |
| Channel settings (`thread_only`, `slow_seconds`) | yes | yes | no | no | no |
| `move` an unplaced mirror | no | yes | no | no | no |
| `claim`, `sent`, `failed`, `retry`, `drop` | no | yes | no | yes (in-process) | no |
| `read` / `inbox` / `unread` | the human's (read marks via API) | the member's (PM) | the member's | no | no |
| `--told-from` | yes, as any `told` | yes, as any `told` | as the request allows (none of the four requests has told for authors) | no | no |

- **Read of a direct channel with a member's token**: only if that member is `a` or `b`; else 403 `not_allowed`: `#direct:lin-zhou:shen-yan is between lin-zhou and shen-yan.` The list leaves it out. A `read` by keys checks each key's channel with the same function and gives the same refusal. There is no login on this machine (14): the browser is the human and any GET without a token reads as the human; the filter keeps an agent from stumbling on another's talk, it is no boundary against a program that asks without a token. A test states it as it is.
- **Refusal words**: a non-PM on an admin action: 403 `not_allowed`: `su-cheng (java-engineer) may not do "chat_give": the PM does.` (caller as `permissions::called`: id and role; `human` and `conductor` and `server` for themselves without a role); in another's direct: `#direct:lin-zhou:shen-yan is between lin-zhou and shen-yan.`; edit, withdraw or move of another's: `m77 is of lin-zhou: write your own.`; decide by a non-human: `Only the user answers a question to him.`; a member starts a direct with the user: above; edit, withdraw, decide of a message that is no chat message: 400 `m77 is not a chat message.` (16.10); a post in a direct channel where the other participant has left: 409 `user_retired`: `lin-zhou has left: the direct channel stays readable.`; a retired member cannot act (2.3: the token is void).
- A member token sees in `inbox` and `unread` its watched set (16.2, 16.5); the channel list itself is every non-direct channel plus its own direct rows.

### 16.9 Privacy: what stays in the database

- **The chat lives in `~/.cobaltite/pm/pm.db` and nowhere else.** It is not exported to `.claude/ledger` or git (16.3), not in the index of the search or in "Named in", not in the log of the server, not written into any file of the ledger. The hourly `VACUUM INTO` backups and the daily copy to the private bucket (11.9) carry the database, chat included. The export does not read chat rows; a test greps the export, its commits and the search index for chat text.
- **Private words and secrets** (3.4, 4.9) are refused in a posted or edited chat message as in a comment (`private_text` 422, with the line and without the word). A mirrored `SendMessage` cannot be refused after the fact: `chat_hook` is exempt from `words::check`, and `secrets::mask` masks the words with `▇▇▇` in the stored text, `hidden` counts them, and `pm wake` says `CHAT {n} mirrored messages had a private word, masked: pm chat read <key>`: the line counts a mirror in a channel with `masked_ack IS NULL` whatever the PM's cursor, and goes when the PM reads the mirror (`masked_ack = now`) or the channel up to its number; an unplaced masked mirror is moved first (`pm chat move`, 16.4 step 5, 16.11). The hook writes only the message text (no transcript, 16.4) into an account-only folder; the server deletes each file after its row.
- **Nothing of a message or an entry is deleted**: an edit keeps the earlier text in `chat_edit` and the history; a withdrawal leaves the message row in its place; a direct channel stays; an old sprint channel stays; `drop` of a delivery leaves the row. Mention rows are the one exception: an edit or withdrawal deletes the rows of names no longer in the text (16.4), and their unseen mention deliveries are `dropped`; the history keeps every deletion. The limits of 16.6 cap the text (4,000 posted, 16,000 mirrored) and the options (8). No line of a chat message is cut without the mark (`truncated`, `hidden`).
- **On this machine** the browser is the human and reads all channels, also the direct channels of two agents; a member token reads only its own direct channels (16.8). There is no login and no proof of reading (14). Not in scope: wiping one message for good, a retention period; they wait for the login and rights of section 14.
- **Replace the workbench in VS Code, not the extension**: the user reads and writes the PM in the chat; the conductor runs the PM without an editor; the language server and the VS Code extension of COBOL (`cobaltite-vscode`) are another product and stay.

### 16.10 API

Forms: `api/src/chat.rs` holds the body and answer types (`ChatChannel`, `Author`, `ChatMessage`, `AskView`, `Replies`, `Cursor`, `ChannelsAnswer`, `ChannelAnswer`, `MessagesAnswer`, `ThreadAnswer`, `UnreadAnswer`, `InboxAnswer`, `OutboxAnswer`, `DeliveryGroup`, `DeliveryItem`, `UnplacedAnswer`, `ChatAsk`, `PostMessage`, `EditMessage`, `DecideMessage`, `GiveMention`, `ReadChat`, `ChatSettings`, `MoveMessage`, `DeliveryAct`, `How`, `Head` is the existing one of `api/src/board.rs`); they are written into `web/src/api/types.ts` by the ts-rs test of `cargo test -p pm-api` (10.3; `api/src/board.rs:430` is the pattern; `ROUTES` of 10.3 is not in the tree today and chat-1 does not add it). `web/src/api/chat.ts` holds the fetches and tests. Request verbs, added to `pm_api::Request` (as `ChatMessage "chat_message" { .. }` and so on; the server's POST bodies deserialize the body structs above and build the variant):

| Verb | Request (JSON body fields) | Who |
| --- | --- | --- |
| `chat_message` | `PostMessage { channel?: String, to?: String, thread?: String, text: String, ask?: ChatAsk }`; `ChatAsk { options?: [String], recommend?: String }` (`#[serde(deny_unknown_fields)]`: an unknown field such as `for` is refused 400) | human, member (`Comment`) |
| `chat_edit` | `EditMessage { key: String, text: String, version: i64 }` | author of the message |
| `chat_withdraw` | `WithdrawMessage { key: String, version: i64 }` | author; an answered ask is refused |
| `chat_decide` | `DecideMessage { key: String, option?: i64, words?: String }` | human |
| `chat_give` | `GiveMention { key: String, to: String }` (`to`: member id or `user`) | PM |
| `chat_read` | `ReadChat { channel?: String, thread?: String, keys?: [String], following?: bool, up_to_chat?: i64, up_to_entry?: i64, muted?: bool }` | the actor itself (human or member) |
| `chat_settings` | `ChatSettings { channel: String, thread_only?: Option<bool>, slow_seconds?: Option<i64> }` | human, PM |
| `chat_move` | `MoveMessage { key: String, channel: String }` | PM |
| `chat_delivery` | `DeliveryAct { act: "claim"\|"sent"\|"failed"\|"retry"\|"drop", user?: String, keys?: [String], how?: How, why?: String }`; `How`: `"session"\|"wake"\|"manual"`, read by `sent` only | PM, conductor (in-process only: `Actor { user: "conductor", run: None }`, never over HTTP) |
| `chat_hook` | internal: the fields of one spool file (16.4); never over HTTP | `server` |

- **`ChatSettings` JSON, absent against null.** The Rust fields are `Option<Option<T>>` with `#[serde(default, deserialize_with = "some_or_none")]`, where `some_or_none` maps `null` to `Some(None)` (a deserializer that wraps the value in `Deserialize::deserialize(d).map(Some)`, as double options need). So **field omitted** = `None` (unchanged), **`null`** = `Some(None)` (back to the default), **a value** = `Some(Some(v))`. The TS type in `types.ts` is `thread_only?: boolean | null; slow_seconds?: number | null`; `web/src/api/chat.ts` builds the body with a key only when the value is `null` or a value (`JSON.stringify` omits `undefined` and keeps `null`); the screen's settings menu sends only the changed fields. A negative `slow_seconds` refuses 400 `bad_request`: `slow_seconds is a number, 0 or more.`
- **`Refusal`** (`api/src/lib.rs`) gains `#[serde(default, skip_serializing_if = "Option::is_none")] pub retry_after: Option<i64>`; `Refusal::new` sets `None`. The server's `Refused::error_response` (actix `ResponseError`) sets the header `Retry-After: {n}` when `retry_after` is `Some` (and the JSON body carries the field then). `Code` gains `ThreadOnly "thread_only"`, `TooFast "too_fast"`, `TooLong "too_long"`; `Code::status` returns 409, 429 and 413; the table of 4.3 and the test of codes hold them (updated in chat-1).

**Answers** (every chat read carries `head`; a read run as the human or a member goes through `Service::read`, so hidden words are masked as everywhere):

| Request | Answer |
| --- | --- |
| `GET /api/chat/channels?q=&all=1` | `ChannelsAnswer { head, me, unread_total, more, public: [ChatChannel], delivery: [ChatChannel], archive: [ChatChannel], direct: [ChatChannel], threads: [ThreadSummary] }` (16.16.4; the old `sprint`/`issues` fields and `IssueChannel` go) |
| `GET /api/chat/channels/{id}` | `ChannelAnswer { head, channel: ChatChannel }` (with `unread`, `mentions_unread`, `thread_only`, `muted`, `closed`, `state`, `state_label`) |
| `GET /api/chat/threads?all=1` | `ThreadsAnswer { head, more, threads: [ThreadSummary] }` (16.16.2, 16.16.4) |
| `GET /api/chat/channels/{id}/messages?after_chat=&after_entry=&before_chat=&before_entry=&limit=50` | `MessagesAnswer { head, channel, messages: [ChatMessage], cursor, more }`; `after_*`: newer than the cursors (a poll); `before_*`: older (a page); neither: the latest `limit`; `more` says when older ones stand |
| `GET /api/chat/messages/{key}` | `ThreadAnswer { head, channel, root: ChatMessage, replies: [ChatMessage], cursor }`; the root's thread (`m<n>`, `e<n>`, or `i<I>` of an issue thread as 16.16.2/16.16.4; a reply key gives the thread of its root); replies of a message are its `root = n`, of an entry the chat rows `entry = n` and the entries `answers = n`, by time; an issue announcement root's replies are 16.16.1 points 2 and 3 |
| `GET /api/chat/unread` | `UnreadAnswer { head, total, mentions, channels: [{ id, unread, mentions_unread }] }` (the reader's watched set for a member token, all visible channels for the human; `total` = `unread_total`) |
| `GET /api/chat/inbox` (token) | `InboxAnswer { head, messages: [ChatMessage] (at most 8 whole, or all with all=1), count, more }` |
| `GET /api/chat/outbox` (PM token) | `OutboxAnswer { head, groups: [DeliveryGroup { user: Named, agent: Option<String>, run_open: bool, task: Option<String>, ready: bool, why_not: Option<String>, ready_at: Option<i64>, oldest, count, messages: [{ key, channel, at, author, text, reason }] }] }`; at most 20 messages and 10,000 characters each; read only |
| `GET /api/chat/unplaced` (PM token) | `UnplacedAnswer { head, messages: [ChatMessage] }`: mirrors with `channel = NULL` |
| `POST /api/chat/messages` | 201 `{ number, key: "m<number>", channel, thread?: "<root key>", at, change }` |
| `POST /api/chat/messages/{key}/edit`, `…/withdraw` | `{ key, version, change }` |
| `POST /api/chat/messages/{key}/decide` | `{ key, number, change, answers: "<ask key>" }` |
| `POST /api/chat/messages/{key}/give` | `{ key, to, change }` |
| `POST /api/chat/messages/{key}/move` | `{ key, channel, change }` |
| `POST /api/chat/read` | `{ channel?, thread?, keys?, unread, marked, change }`: `unread` after (channel: its unread; thread: its replies unread; keys or all: the reader's `unread_total`), `marked` = the reader's `unread_total` before minus after (16.2; 0 when nothing was unread; never negative) |
| `POST /api/chat/channels/{id}/settings` | `{ channel, thread_only: bool, slow_seconds: i64, change }` (the values in force afterwards) |
| `POST /api/chat/deliveries/claim` | `{ user, claimed: [keys], messages: [DeliveryItem] }` (at most 20) |
| `POST /api/chat/deliveries/{sent,failed,retry,drop}` | `{ keys, changed: n, change }` |

`ChatMessage { key: "m77"|"e5120"|"iT1444", number?: i64, entry?: i64, channel: String, root?: String, at, author: Author, kind: "message"|"comment"|"log"|"report"|"notice"|"sendmessage"|"decision", text, source: "chat"|"entry"|"hook"|"server", file?: String, to_label?: String, edited?: i64, withdrawn?: i64, truncated: bool, hidden: i64, replies: { count, last_at?, last_author?, unread, following }, ask?: AskView, answers?: String, option?: i64, told: bool, version: i64, item?: String }` (16.16.4; `item` is the issue or task id of a thread root/reply). `number` is the chat number (absent for an entry), `entry` the entry number (absent for a chat row); `file` is `D####` of an entry mirror whose row has `file` (absent otherwise); `answers` is the ask key of a decision (`m77`) or the entry key an entry answers (`e5120`); `author: Author { kind: "member"|"human"|"server"|"agent", id, name, role?: Named }`; `version` is the version of the chat message row (1 at creation, +1 on each edit) or of the entry row for an entry mirror, and is what `EditMessage` and `WithdrawMessage` carry (16.10, 16.12). `AskView { options: [String], recommend?: String, passed_on: bool, state: "asked"|"open"|"answered"|"withdrawn", answer?: String, chosen?: i64, chosen_text?: String }` (`answer` = key of the decision `m80`, `chosen` its option index, `chosen_text` its text). `ChatChannel { id, kind, title, subtitle?, item?: String, with?: [Named], state?: String, state_label?: String, closed: bool, thread_only: bool, muted: bool, unread, mentions_unread, last?: { key, at, author: Author, text }, pinned: bool, root?: String, host?: String, thread_item?: String }` (16.16.4; `pinned` true only for the `public` group, `root`/`host`/`thread_item` on an issue/task thread view) (`text` first 120 characters and `…`). `Cursor { chat: i64, entry: i64 }`.

**Order of checks for every chat change.** `store::change` (and `would`/`checks`):

1. `known`: the token's user and its open run (a never HTTP: `server` and `conductor` are in-process actors with `run: None`).
2. `chat::prepare(tx, who, &mut request)`: fills the channel and the thread root of `PostMessage` and checks that they exist — **before** the permission, since `chat::may` reads the resolved channel. Rules:
   - `PostMessage`: destination by `channel`, `to`, `thread`: none of them → 400 `Give a channel or to whom it goes: channel or to.`; `channel` and `to` both → 400 `Give a channel or to whom it goes, not both.`; `thread` and `to` both → 400 `Give a channel or a thread, not both.`; `to` resolves as in 16.4 (strict: a many-member role → 400 `Give a member or a channel: @role in a message asks the PM to give it.`; unknown → 404 `There is no member {to}.`; the actor itself → 400 `You cannot open a direct channel with yourself.`); a `to` of `user` or a member yields the direct channel (computed); `channel` is looked up by `chat::channel_of` (404 `There is no chat channel #{id}.`; a member id short is not accepted in the API, only a full id, 16.11 resolves shorts). `thread` (a root `m<n>` or `e<n>`): missing 404 `There is no message {key}.`; `m<n>` with `channel IS NULL` (an unplaced mirror) → 400 `{root} is not in a channel: pm chat move {root} <channel> first.`; an entry of a group/page → 400 `{root} is not in a channel.`; the root's channel is its own; with a `channel` that differs → 400 `{root} is in #{actual}, not #{asked}.`; an entry key is accepted as a root; an edit/withdraw/decide/give/move on `e<n>` → 400 `{key} is an entry: it is not a chat message.`.
   - For `edit`, `withdraw`, `decide`, `give`, `move`, `read` thread, `messages/<key>`: parse `m<n>`/`e<n>`; a malformed key or a missing row → 404 `There is no message {key}.`; for `read` thread and `messages/<key>`, an `m<n>` with `channel IS NULL` → 400 `{key} is not in a channel: pm chat move {key} <channel> first.`, and an entry root whose item has no channel (group, page) → 400 `{key} is not in a channel.`
   - For `read` with `keys`: `keys` must be non-empty (else 400 `No key is named.`); `keys` with any other field of `ReadChat` (`channel`, `thread`, `following`, `up_to_chat`, `up_to_entry`, `muted`) → 400 `Give keys, or a channel or a thread, not both.`; each key is parsed and looked up (`m<n>` in `chat_message`, `e<n>` in `entry`; malformed or missing → 404 `There is no message {key}.`); a message with `channel IS NULL` → 400 `{key} is not in a channel: pm chat move {key} <channel> first.`; an entry whose item has no channel (group, page) → 400 `{key} is not in a channel.`; the resolved channel of each key is kept for `chat::may_read` and apply (a key may repeat; the same cursor).
   - For `read`, after the `keys` form: `channel` and `thread` both → 400 `Give a channel or a thread, not both.`; with `channel` only: `chat::channel_of` (404), then `following` → 400 `Following is of a thread.` (`up_to_chat`, `up_to_entry`, `muted` allowed); with `thread` only: resolve the root as for `messages/<key>` (404, unplaced `m<n>` 400 with the move remedy, group/page entry 400 `{key} is not in a channel.`), then `up_to_chat` or `up_to_entry` → 400 `A thread read knows only following and muted.` (`following` and `muted` allowed; for an issue thread `muted` sets the thread's muted, `chat::prepare` keeps it); with none of `channel`, `thread`, `keys` (the all form), in this order: `following` → 400 `Following is of a thread.`; `up_to_chat` → 400 `Up to chat needs a channel.`; `up_to_entry` → 400 `Up to entry needs a channel.`; `muted` → 400 `Muting needs a channel or a thread.`; with none of them it is `{}`.
   - For `settings`: `channel` by `chat::channel_of`.
   - For `move`: target `channel` by `chat::channel_of`.
3. `chat::resolve_told(tx, &mut request)`: `--told-from` (16.7), before the permission so that `told` is filled; its key is returned to `store::change`.
4. `permissions::check`: `ChatMessage` needs `Permission::Comment`; every chat request then goes through `chat::may` (16.8) → 403 `not_allowed`; `ChatHook` is in-process only (no HTTP route).
5. `words::check`: private words, tokens and the secrets of 4.9 → 422 `private_text`. Exempt: `ChatHook` (masks in `apply`, 16.4, 16.9).
6. `change::is_of_the_files`: returns `Ok` for every chat verb (the mirror refusal is the next step).
7. `ledger::may_change`: in mirror mode every chat change is refused 423 `mirror` with the words of `ledger::may_change`; chat **reads** work in mirror mode (they are not of the ledger).
8. `checks::of`: none for chat.
9. `requests::apply` → `chat` rules in this order:
   - **`chat_message`**: (a) text trimmed non-empty (`The message is empty.`); (b) the raw trimmed text at most 4000 Unicode scalar values; (c) channel state: a top-level message in a thread-only channel (409 `thread_only`), a direct channel whose other participant has left (409 `user_retired`); a thread root withdrawn (409 `{key} was withdrawn: start a new message.`); (d) rate and slow seconds (members only, 16.6); (e) mentions strict (`mentions::scan` Strict) → normalized text; (f) the normalized stored text at most 4000; (g) the ask (`An option is a text.`, `At most 8 options.`); (h) insert the message, mention rows, deliveries, the sender's cursor (`chat::ensure` first); notice none. Nothing is written before a refusal.
   - **`chat_edit`**: message exists (prepare); `{key} is an entry: …` (prepare); kind `message` and source `chat` else 400 `{key} is not a chat message.` (a mirror, decision or notice); author is the actor else 403 `{key} is of {author}: write your own.`; not withdrawn else 409 `{key} was withdrawn.`; an answered ask else 409 `{key} is answered: m80.`; version equals else 409 `version_conflict` with `current` (the text and version now); text as (a), (b), mentions strict, (f); earlier text into `chat_edit`, `edited = now`, version + 1; mention rows: new rows and deliveries, kept rows `read_at = NULL`, removed rows deleted and their mention deliveries not `seen` `dropped` (`why = 'mention removed'`).
   - **`chat_withdraw`**: message exists; entry 400; kind `message` and source `chat` else 400 `{key} is not a chat message.`; author 403; already withdrawn 409 `{key} was withdrawn.`; an answered ask refused 409 `{key} is answered: m80.`; version equals else 409 `version_conflict`; `withdrawn = now`, mention rows of it deleted, their mention deliveries not `seen` `dropped` (`why = 'mention removed'`); the message's PM `ask` delivery (reason `ask`), when the row is `pending`, `claimed` or `sent`, is set `seen` with `seen_at = now` (16.5; a `seen`, `failed` or `dropped` row stays); a withdrawn root takes no more replies (409 on reply). No message, entry, delivery (unless changed as said: dropped mention deliveries, the `ask` row set `seen`) or channel row is deleted.
   - **`chat_decide`**: human only else 403 `Only the user answers a question to him.`; message has `asks` else 400 `{key} is not a question.`; not withdrawn else 409 `{key} was withdrawn.`; not answered else 409 `{key} is answered: m80.`; passed on else 403 `{key} waits for the PM: only the PM passes it to the user.`; option and words (16.7) else 400; insert the decision (`root`/`entry` of the ask, `answers = n`, `told = 1`, `option`, text); delivery `answer` to the asker when a member or the PM; the ask's PM `ask` delivery `seen` with `seen_at = now` (16.5).
   - **`chat_give`**: PM only (16.8); message exists; `to = "user"`: the `@user` mention rows with `given_to IS NULL` get `given_to = 'human', by = <pm id>`; or an ask with `passed_on IS NULL` gets `passed_on = now` and its PM `ask` delivery `seen` with `seen_at = now` (16.5); neither → 400 `{key} names no user.`; an ask already passed on is unchanged. `to = <member>`: `There is no member {to}.` (404); retired 409 `user_retired`: `{to} is retired.`; the message's role mention rows with `role` = that member's role: if one has `given_to = NULL`, check no other member read it (`read_at` set, or its delivery `sent`/`seen` → 409 `{key} was read by {other}: write a new message.`), set `given_to = to, by = <pm id>`, create (or retarget) the delivery `mention` to that member in state `pending`; if the row already has `given_to = to` unchanged; if given to another not yet read, move it; if the message names no role mention at all: 400 `{key} names no role: {to} has none of these roles.`, and when it names roles that are not the member's: 400 `{key} names {role}: {to} has none of these roles.` (roles joined `, `).
   - **`chat_read`**: as 16.2; `chat::may_read` on the channel of a channel read, of the thread root's channel, or of each key's channel; `chat::ensure` on a channel before the first write of its cursor row (a thread read makes no channel row; a key read of a top-level message or a top-level entry makes it first, since both write the channel's `chat_read` cursor, `last_chat` or `last_entry`; a reply key read writes only a `chat_thread_read` row and makes no channel row; 16.2); `chat::read` does the form and, for the PM member, sets `masked_ack = now` on the masked mirrors it covers (a channel read or the all form up to the new `last_chat`; a key read of `m<n>` with `hidden > 0` even when the cursor already covers it); answer `unread` after (channel: its unread after; thread: its replies unread after; keys or all: the reader's `unread_total`) and `marked` = the reader's `unread_total` before minus after (16.2).
   - **`chat_settings`**: human or PM; `chat::ensure`; values validated (16.6) and stored (`Some(Some(v))` writes `v` or 0/1, `Some(None)` writes NULL, `None` leaves the column); answer the effective values in force.
   - **`chat_move`**: PM only; message exists; kind `sendmessage` else 400 `{key} is not a mirror.`; `channel IS NULL` else 409 `{key} is in #{channel}: not unplaced.`; target channel exists (prepare, 404); `chat::ensure` on the target while the message still has `channel IS NULL` (a missing row is made with `first_chat` = the highest `chat_message.number` already there, 0 in practice; an existing row keeps its `first_chat`; the mirror keeps its intake number, which can be below messages already in the channel, so the fence does not put it after them: unread follows each reader's cursor, and the masked line follows `masked_ack`, which the move leaves null); then sets `channel`; mention rows of the message keep `read_at`; `chat::deliveries_for` adds the mention deliveries of other members now that it has a channel (none to the recipient).
   - **`chat_delivery`**: PM or conductor (16.8); `claim` needs `user` (400 `Claim needs a user.`); `user` unknown 404 `There is no user {user}.`; retired 409 `user_retired`: `{user} is retired.` (nothing written); takes rows of `user` in `pending` or `claimed` with `claimed_at <= now - 300`, up to 20, sets `claimed`, `claimed_by = actor id`, `claimed_at = now`; none 409 `No pending delivery for {user}.`; the others need `keys` non-empty (400 `No key is named.`); `how` is read by `sent` only and ignored by the other acts; `sent`: every key `claimed` and not expired (else 409 `The claim of {key} expired: claim again.` or `{key} is not claimed.`), `how` required one of `session`, `wake`, `manual` (else 400 `Give how: session, wake or manual.`), sets `sent`, `sent_at`, `how`, `tries + 1`; `failed`: `why` trimmed non-empty (else 400 `The reason is empty.`), state `claimed` (or `pending`? only claimed; else 409 `{key} is not claimed.`), sets `failed`, `why`, `tries + 1`; `retry`: state `failed` else 409 `{key} is not failed.`, sets `pending`, claims cleared; `drop`: state `pending`, `claimed` or `failed`, else 409 `{key} was already sent.`, sets `dropped` with `why` (trimmed; when empty 400 `The reason is empty.`); each act is one change (`verb = chat_delivery`) with answer `{ keys, changed, change }`.

**The words of the refusals** (all with their code, at the place above; `su-cheng (java-engineer)` is the caller as in 4.3; `{key}` is `m77` or `e5120`):

| Code, status | Words |
| --- | --- |
| `bad_request` 400 | (16.16.4 adds `slow_seconds is of a channel.` · `#{id} is a thread: move a mirror to a channel.`) `The message is empty.` · `Give a channel or to whom it goes: channel or to.` · `Give a channel or to whom it goes, not both.` · `Give a channel or a thread, not both.` · `Give a member or a channel: @role in a message asks the PM to give it.` · `You cannot open a direct channel with yourself.` · `{key} is in #{actual}, not #{asked}.` · `{key} is not in a channel.` · `{key} is an entry: it is not a chat message.` · `{key} is not a chat message.` · `{key} is not a mirror.` · `{key} is not a question.` · `{key} is not a message of the user.` · `An option is a text.` · `At most 8 options.` · `{key} has {n} options: give 0 to {n-1}, or words.` · `{key} has no options: write an answer.` · `Choose an option or write an answer.` · `{key} names no user.` · `{key} names no role: {to} has none of these roles.` · `{key} names java-engineer: lin-zhou has none of these roles.` · `--told "{words}" is not the words of {key}: the message says "{first 120}".` · `slow_seconds is a number, 0 or more.` · `Following is of a thread.` · `A thread read knows only following and muted.` · `Muting needs a channel or a thread.` · `Up to chat needs a channel.` · `Up to entry needs a channel.` · `Claim needs a user.` · `No key is named.` · `The reason is empty.` · `Give how: session, wake or manual.` · `Give keys, or a channel or a thread, not both.` · `{key} is not in a channel: pm chat move {key} <channel> first.` |
| `not_found` 404 | (16.16.4 adds `There is no message iT9999.`) `There is no chat channel #{id}.` · `There is no message {key}.` · `There is no member {to}.` · `There is no user {user}.` · `Nobody is called @nobody. Named are members, roles, issues and tasks, @pm and @user; what is code stands between backticks.` · `@T9999: there is no T9999.` |
| `not_allowed` 403 | `#direct:lin-zhou:shen-yan is between lin-zhou and shen-yan.` · `su-cheng (java-engineer) may not do "chat_give": the PM does.` · `m77 is of lin-zhou: write your own.` · `Only the PM writes to the user directly: ask the PM to pass it on.` · `Only the user answers a question to him.` · `#m77 waits for the PM: only the PM passes it to the user.` |
| `bad_transition` 409 | `{key} was withdrawn.` · `{key} is answered: m80.` · `{key} was withdrawn: start a new message.` · `{key} was read by ye-qing: write a new message.` · `No pending delivery for lin-zhou.` · `{key} is not failed.` · `{key} is not claimed.` · `The claim of {key} expired: claim again.` · `{key} is in #{channel}: not unplaced.` · `{key} was already sent.` |
| `user_retired` 409 | `lin-zhou has left: the direct channel stays readable.` (post in a direct with one who left) · `lin-zhou is retired.` (give to a member who left; claim of its rows) · `@林舟: 林舟 has left.` (a strict mention of one who left) |
| `thread_only` 409 | `#{id} takes replies in threads only: give the thread of a message you answer.` |
| `version_conflict` 409 | `Chat message m77 was changed (version 2, yours 1).` with `current` (the text and version now) |
| `too_long` 413 | `A chat message is at most 4000 characters; this one has 4101.` |
| `private_text` 422 | the words of 3.4 |
| `mirror` 423 | the words of `ledger::may_change` (11.4) |
| `too_fast` 429 | `Too fast in #{id}: wait N seconds (more than {kind limit} messages a minute).` or `Too fast: wait N seconds (more than 60 messages a minute).` or `Too fast in #{id}: wait N seconds.`; header `Retry-After: N` and `Refusal.retry_after` |

`to` in `PostMessage` is resolved as in 16.4 (a member id or name, `pm`, `user`, a short of a single role); `pm` → the PM member `shen-yan`, `user` → the human (refused for a non-PM member: `Only the PM writes to the user directly: ask the PM to pass it on.`); a role of many members is 400 `Give a member or a channel: @role in a message asks the PM to give it.`; unknown 404 `There is no member {to}.`.

### 16.11 Command line

`pm chat <verb>`. **Which commands need a token**: `list`, `show` and `unread` are reads and need no token (without one the service reads as the human, 16.8); `inbox`, `read`, `send`, `reply`, `edit`, `withdraw`, `give`, `move`, `settings`, `outbox`, `claim`, `sent`, `failed`, `retry`, `drop` call a writing route or a member's view and need the token of the run (a member token, or the PM token where the PM is required); without one the server answers 401 `no_user` and the command exits 1. `decide` has no command: the human decides on the screen (the CLI has no human token, 2.4). Channel arguments take the short forms, resolved by the server relative to the caller (`who`): `T1444` → `issue:T1444`, `T1444-1` → `task:T1444-1`, `B313` → `delivery:B313`, `2027-01-02` or `sprint` (the running day) → `sprint:<day>`, `pm` → the direct channel between the caller and the PM member (`direct:human:shen-yan` for the human; for a member the sorted direct of that member and `shen-yan`; for the PM itself it is no channel, 404), a member id → the direct channel between the caller and that member (`direct:human:<id>` for the human; for another member the sorted pair of the two); a full id is taken as it is. Message keys: `m77`, `e5120`; `#77` is `m77`.

| Command | Gives |
| --- | --- |
| `pm chat list [--all] [--q <words>]` (no token) | One line a channel: unread and mentions, id, title, last; the groups of 16.2; more with `--all` |
| `pm chat show <channel\|key> [--thread <key>] [--after <key>] [--all]` (no token) | One line a message: key, time, author with role, kind tag, first 160 characters, replies count; a thread with `--thread` or when a key is given; no line cut without `… (pm chat show … --all)`; at most 40 lines |
| `pm chat unread` (no token) | `unread N, mentions M` and one line a channel with unread or mentions (`GET /api/chat/unread`) |
| `pm chat send <channel> "<text>"`; `--to <member\|pm\|user>`; `--thread <key>`; `--option "<text>"` (several), `--recommend "<text>"` (token) | Posts; prints `m77 #issue:T1444`; `--option` makes an ask; a refusal in one line, exit 1 |
| `pm chat reply <key> "<text>"` (token) | A reply in the thread of `<key>` (`--thread <key>` is the same) |
| `pm chat inbox [--all]` (token) | Unread of the member's watched set: `key #channel 15:02 白桦（设计审查员）: text whole`; at most 8, then `… and N more: pm chat read`; answer carries `chat_unread` |
| `pm chat read [<key>…]` (token; human: the screen) | Without keys: sends `ReadChat {}` and marks all the reader's unread as 16.2 says (every watched channel and followed thread to the latest, mentions, the reader's `sent` deliveries `seen`); with keys: sends `ReadChat {keys}` (`#77` is `m77`); a top-level message key moves its channel's `last_chat` up to it (for the PM reading a masked mirror it sets `masked_ack = now` even when the cursor already covers its number, the cursor moving only forward), a top-level entry key its channel's `last_entry`, a reply key its root's `last_chat` (an entry reply: `last_entry`) up to it, with the mentions and `seen` deliveries of 16.2; prints `marked N` (the reader's unread total before minus after, 16.2) and is not followed by the `chat_unread` line; an unplaced key is refused 400 with `{key} is not in a channel: pm chat move {key} <channel> first.` (`pm chat move <key> <channel>` then places it and `pm chat read <key>` works); an entry key whose item has no channel 400 |
| `pm chat edit <key> "<text>" --version <n>`; `pm chat withdraw <key> --version <n>` (token) | Own message |
| `pm chat give <key> <member\|user>` (PM) | Gives a role or `@user` mention, or passes an ask to the user |
| `pm chat move <key> <channel>` (PM) | Places an unplaced SendMessage mirror |
| `pm chat settings <channel> --thread-only on\|off\|default [--slow <seconds\|default>]` (PM) | Sets the channel's settings; absent flag unchanged |
| `pm chat outbox` (PM) | One group a user: ready or why not with the `ready_at` time, count, oldest, keys and first 120 chars of each message; run and agent |
| `pm chat claim <member>`; `pm chat sent <key>… [--how session\|wake\|manual]`; `pm chat failed <key> "<why>"`; `pm chat retry <key>`; `pm chat drop <key> "<why>"` (PM) | The manual delivery of the PM (16.5). `claim` takes no `--how`; `sent`'s `--how` is the `How` of 16.10 (`session`, `wake` or `manual`), and the manual PM sets only `wake` or `manual`; `session` stays a value of `How` in the API (16.10) and of `--how` in the CLI, but neither the conductor nor the manual PM sets it (16.4, 16.5) |
| `--told-from <key>` on `pm set --told`, `pm first --told`, `pm sprint goal --told`, `pm sprint cancel --told` | Quotes the words of the user from a chat message, decision or comment; alone fills `--told`; the refusal words of 16.7 |

- **After every answer with a member's token** the server adds `chat_unread` (16.5) to the answer (`change_as` and the read routes an agent uses: `/api/me`, `/api/brief`, `/api/wake`, `/api/next`, `/api/chat/inbox`, `/api/chat/unread`); `pm` prints `{n} new chat messages for you: pm chat read` once, when n > 0 (not for `pm chat read` itself); when the printed answer does not carry it, the CLI asks `/api/chat/unread` once with the token. `pm brief` has a section `聊天` (printed) and `chat: {unread, messages}` (JSON): the unread of the watched set, at most 8 lines as in `inbox`, then `pm chat inbox`; nothing when there is none. Both are few lines unasked (15.6).
- **`pm wake`** gains the kinds `CHAT` and `CHAT-UNPLACED` in `KINDS` of `core/src/wake.rs` (`[&str; 40]` after 6.1a) **after `"RESUME"` and before `"DEAD-RUN"`**; the kinds table of 6.1 gains one line after `ANSWER`, `MENTION`: `| CHAT, CHAT-UNPLACED | Ready chat deliveries for a member or the PM; a human message not heard; a role, @user or ask waiting for the PM; unplaced SendMessage mirrors; failed deliveries; masked mirrors; a member's flood of mirrors; bad spool files |`. The lines (each appears when its condition holds and goes when it ends):
  - `CHAT for lin-zhou (2 messages since 15:02, mentioned): pm resume lin-zhou` — ready deliveries for a member without an open run; the reason word is the first present of `mentioned` (mention), `asked` (ask), `answered` (answer), `in a thread` (reply), `direct`, `user`; with an open run the remedy is `pm chat claim lin-zhou`.
  - `CHAT {n} for the PM: pm chat outbox` — the PM member has ready deliveries (direct, mention, ask, answer, reply, user digest).
  - `CHAT {n} from the user in #{title}: {first 80 characters}; pm chat show {channel id}` — human messages in non-direct channels not heard by the PM (16.5); goes when heard (a PM message there or in its thread, a PM change at the item or a task of it, `--told-from`); `pm chat read` does not clear it.
  - `CHAT #m77 names a Java 工程师: pm chat give m77 <member>` — a role mention row with `given_to IS NULL`, message not withdrawn; goes on `give` or withdrawal.
  - `CHAT #m77 names the user: pm chat give m77 user` — an `@user` mention row with `given_to IS NULL`; goes on `give` or withdrawal.
  - `CHAT #m77 asks the user: pm chat give m77 user` — a chat ask with `passed_on IS NULL`, not withdrawn, not answered; goes on `give`, withdrawal or answer.
  - `CHAT-UNPLACED {n}: {first 80 characters of the newest}; pm chat move m77 <channel>` — SendMessage mirrors with `channel IS NULL`; goes on `pm chat move`. An unplaced masked mirror is counted here too; after the move it is counted by the masked line below (`masked_ack` is still null), whatever the PM's cursor.
  - `CHAT {n} not delivered: {why of the first}; pm chat retry m77` — deliveries in state `failed`; goes on `retry` or `drop`.
  - `CHAT {n} mirrored messages had a private word, masked: pm chat read m77` — SendMessage mirrors with `hidden > 0` in a channel (`channel IS NOT NULL`) and `masked_ack IS NULL` (the PM has not read the mirror or its channel up to its number; independent of the PM's channel cursor, so a mirror moved into a channel whose cursor is already above its number still stands here); `{key}` is the newest such mirror; goes on `pm chat read m77` (`masked_ack = now`; the cursor moves forward only) or a PM channel read up to its number (16.2). An unplaced masked mirror is moved by `CHAT-UNPLACED`'s remedy first; `pm chat read m77` of an unplaced key refuses 400 (`{key} is not in a channel: pm chat move {key} <channel> first.`), and after `pm chat move` its `masked_ack` is still null, so it stands here with its key also when the PM's cursor already covers its number.
  - `CHAT lin-zhou sent {n} messages in a minute in #sprint:2027-01-02` — a member's messages (kind `message` or `sendmessage`) in one channel in the last minute above that kind's limit; goes when the minute has passed.
  - `CHAT {n} mirror files could not be read and wait in chat/bad: {first name}` — from `Service::own_lines` while files stand in `chat/bad`; goes when they are removed.
- **Hook installation.** `tools/pm/hooks/pm-chat.mjs` is committed in the repository and registered by the user by hand in `.claude/settings.json` as in 16.4 (4.9: the hook changes the settings of the project, so it needs the user's yes; `install.sh` never edits `.claude/settings.json`). `install.sh`, after `mkdir -p "$home"`, makes `$home/chat` a directory of mode 0700 (`install -d -m 700 "$home/chat"`), and the rehearsal units get `--chat $home/chat` in their own folders; `pm-server` takes `--chat <folder>`, default `~/.cobaltite/pm/chat` (`Paths.chat` from `Paths.spool` in `server/src/main.rs:72`). `install_test.py::test_chat_folder` runs a fake install and checks the folder is a directory of mode 0700 and `.claude/settings.json` was not changed; `tools/pm/hooks/pm-chat.test.mjs` runs with `node --test`.
- Exit codes as 8: 0 done, 1 refused with the message, 2 wrong use, 3 no answer; `--json` the answer.

### 16.12 Screens

In the menu `聊天` is the second top-level link, after 首页 and before the 工作 group (9.12a: 首页 is the first top-level link above the groups, and `聊天` the second; 首页 is not under 知识), with an icon in the shape `MENU` uses (`{ to: "/chat", label: "聊天", icon: "M4 4h16v12H8l-4 4z" }`: a top-level link entry without `children`, not a hidden report sub-entry) and the unread total in a small mark beside the link (a sibling of the link, so its accessible name stays `聊天`: `<span class="menu-chat"><Link to="/chat">聊天</Link><span class="unread" aria-label="{n} 条未读">{n}</span></span>`). The address holds the open channel and thread: `/chat?c=issue:T1444&t=m77` (9: what is open stands in the address). `Frame` shows the mark from `/api/chat/unread` (read every 10 s; a failed poll keeps the last mark and shows no alert; the mark is `unread_total` of 16.2: muted channels not counted, mentions of muted channels counted). The answers that carry `head` include `unread` and `inbox`, so the screen reads `mode` from the poll as well.

**Existing tests and fixtures that change with chat-2** (the merged tree has T1429's menu fold; on main's tree the list is without the fold):
- `web/src/test/more.test.tsx:36` lists the 22 grouped links of 9.12a row 1, `首页` first and `聊天` second, and its `beforeEach` answers (line 14) include `/api/chat/unread`; `聊天` is the second top-level link, after 首页 and before the 工作 group.
- `web/e2e/sidebar.spec.ts:4` `LABELS` has 22 entries with `首页` first and `聊天` second, and `:56-57` `icons` count is 26; `web/src/test/screens.test.tsx:155` `MENU_LABELS` has 22 entries (首页 first, 聊天 second), and `:173` `sideLabels` is `["Cobaltite", "首页", "聊天", "工作", ...MENU_LABELS.slice(2, 6), "知识", ...MENU_LABELS.slice(6, 9), "团队", MENU_LABELS[9], "报表", ...MENU_LABELS.slice(10)]`; its `beforeEach` answers include `/api/chat/unread`; `web/src/test/chat.test.tsx:91` checks the head as `["首页", "聊天"]`.
- Main's `web/src/test/screens.test.tsx:18` answers gain `/api/chat/unread`; `web/src/test/fixture.ts` gains a `chatUnread` object; `web/dev/trial.py` serves `/api/chat/unread`.
- `web/e2e/write.spec.ts` runs on `trial.py`, so it needs no answer of its own once `trial.py` has `/api/chat/unread`; its other tests stay.
- The menu is grouped (9.12a): the link lists follow 9.12a row 15 (22 links, 4 parents, 26 icons in `<nav id="main-menu">`, 27 `.label` spans in the aside, 4 carets; `首页` first and `聊天` second, both before the 工作 group), `more.test.tsx` "the menu has every page" has 首页 then 聊天 at the head of the grouped list, and `聊天` is a top-level link entry with its unread mark as a sibling.

The drawing below is the screen of chat-2; 16.16.5 reshapes the left list (我的线程, 公共, 交付, 归档, 私信; no 事项 group), the announcement roots in a host channel and the issue thread view as it says.

```
 聊天  3                                    [搜索频道、成员（T1444、B313、林舟）]
 直接消息                                      #issue:T1444 ×  看板聊天画面  进行中 ↗
   ● 项目经理 沈砚  3                         ┌──────────────────────────────────────────┐
   ＋ 新私信                                  │ 您 15:02  先做 RM 的部分…          [回复] │
 频道                                         │ 评论 · 在事项中查看                        │
  Sprint                                      │ 沈砚 ● 项目经理 15:03  好的，今晚提交 T1444-1 │
   #sprint-2027-01-02  2                      │  [回复]                                    │
  交付                                         │ 林舟 ● 运行时工程师 15:05  T1444-1 已提交    │
   #B313  1                                   │  第 2 轮退回：见 points…  [3 条回复] [回复] │
 事项                                          │ ┌ 问题 您：可以加两个钩子吗？ ─────────────┐ │
  ▾ #T1444  聊天画面…  2  @1                 │ │ [批准] [不批准]  建议：批准                  │ │
    #T1444-1 设计                             │ └───────────────────────────────────────────┘ │
  ▸ #T1445 …                                   │ [写消息到 #T1444，@ 提到成员        ] [发送] │
                                               └──────────────────────────────────────────┘
```

- **The left list** (`ChatChannels`), reshaped by 16.16.5: `我的线程` at top (`?view=threads`); `公共` (`全员` pinned first, then the running/today sprint row); `交付` (open deliveries); `归档（N）` (collapsed by default; closed deliveries and other sprint days); `私信（N）` (collapsed by default; the PM direct of the human first opening `direct:human:shen-yan`, the other direct rows, and the `新私信` menu inside it; for a member token its own). No `事项` group and no task rows; an issue and its tasks are one thread (16.16.1). A row: title, unread mark (`@n` when mentions), muted: no plain mark, `@n` kept; a small dot; last message's excerpt and time. A channel which is closed shows a small `只可线程回复` mark (not a tooltip only). Opening a row sets `?c=` and fetches the channel; `?c=issue:<id>` or `?c=task:<id>` opens the issue's thread view (16.16.5).
- **The middle** (`ChatMessages`): header with the channel title, its state and a link to the issue/task (`↗`), the thread-only mark, and for the human or PM a settings menu (`仅线程回复` on/off/default, `慢速秒数` default or N; `POST /api/chat/channels/{id}/settings`). A day separator (今天, 昨天, date). A message (`ChatMessage`) by one component, whether chat row or entry mirror:
  - author line by `ChatAuthor`: a member → `<span class="member-name">` with the link to `/people/<id>` and `<RoleBadge id={author.role.id} label={author.role.label} />` (the pair of the answer; while `/api/people` loads the pair is already there through `MemberName`'s new optional `name`/`role` props: `MemberName({ id, at, className, link, name, role })`, when `name` and `role` are given it draws the link, the name and the `RoleBadge` from the pair without `useTeam`; chat-2 adds these two props to `web/src/member.tsx`); 您: bold `.of-user` no badge; 服务: muted `服务` no badge; an unlinked agent: muted `agent <id>` plain. Then the time `HH:MM` (full date in `title`), and a tag: an entry mirror `评论`, `日志`, `报告`; a chat row `私信` (sendmessage), `决定`, `通知` (`message` none).
  - text: the existing `<Text>` of `text.tsx` (Markdown without raw HTML, no picture from elsewhere, names of `links.tsx`/`names.ts` made links to `/issue/T…`, `/task/T…-1`, `/file?path=…`, `/commit/<sha>`; `@` words through the existing `<Mention>`: a member to `/people/<id>` with the badge, a role to the role page of the tree (`/role/<id>` with T1429, `/people#<id>` on main); **no second renderer of names or links**). An entry mirror of an issue or task carries `在事项中查看` → `/issue/<issue>` (or `/task/<task>`) below it and is edited at the item; a SendMessage mirror has no item and no such link and no edit or withdraw; a chat message of the actor (`kind = message`, `source = chat`) has edit and withdraw; a decision or notice neither. Marks: `已编辑`, `已撤回` (text struck), `… 已截断（16000 字符）`, `▇▇▇` for masked words with a small `隐藏了 n 处`. A SendMessage mirror shows `→ {to_label}` when `to_label` is set.
  - ask (`AskView`): the question text, each option as a button (`批准`, …), the recommendation marked `建议`; when `passed_on` is false the buttons are grey with the reason `等项目经理转给您`; when answered the chosen option stands in a disabled mark and `您：{chosen_text}` with the decision key (`answer`); when withdrawn, `已撤回`. Clicking an option or `写一个回答` opens a small field; sends `POST …/decide` with `option` or `words`. Only chat asks (`kind = message` with `ask`); comment questions of 2a are not shown (16.3).
  - footer: `回复` (opens the thread with this key and focuses its composer); `N 条回复` with last author and time (opens the thread); unread marks on messages after the read cursor are not per message (the channel count is enough).
- **The thread** (`ChatThread`, right, 360 px, `role="complementary" aria-label="线程"`, closed with `×` aria-label `关闭线程` or Esc): the root message of the same component, then the replies in order (chat replies; entries which answer an entry when the tree has them), the follow toggle (`关注线程`/`取消关注`, `POST /api/chat/read {thread, following}`), and its own composer `回复线程，@ 提到成员` (placeholder `只接受线程回复` is not needed: the composer posts with `thread`). Opening marks the thread read; replies while it is open mark read when they show and the tab is visible.
- **The composer** (`ChatComposer`): `MentionArea` of `mention.tsx` with the members and roles of `useChoices(worked)` (`worked` of the issue for item channels; empty for sprint and direct), the same `@` dropdown, the same `written()` (mention.tsx:86) to ids at submit; Enter sends, Shift+Enter a new line; button `发送` disabled while empty, in mirror mode (reason: the grey reason of 9, `现在以台账文件为准，切换后可用`), when the channel is thread-only top-level (reason `只接受线程回复：点一条消息的「回复」`), and while sending; a new `Idempotency-Key` for each send, kept on a retry. A refusal stands in red (`role="alert"`) below the field with the words of the server (e.g. `Too fast in #issue:T1444: wait 3 seconds (more than 20 messages a minute).`), the text stays in the field.
- **Unread in the screen**: when a channel is open and the tab visible (not `document.hidden`), the newest loaded roots are marked read with `POST /api/chat/read {channel, up_to_chat, up_to_entry}` once; a message arriving while hidden stays unread until `visibilitychange` shows it. The channel list and the menu mark follow `GET /api/chat/unread` every 10 s; the open channel asks `/messages?after_chat=&after_entry=` every 2 s (no WebSocket, 10.2); changing channel clears the old poll. In mirror mode (`mode = "mirror"` from `head`, also of `/api/chat/unread` and `/api/chat/inbox`) the screen shows unread but never posts a read (a `ReadChat` is a change and refused 423, 16.10) and says `现在以台账文件为准，切换后可用` where a mark would be.
- **Narrow width** (≤ 900 px): one pane at a time — the list, then the channel, then the thread — each with a back button; the thread and channel do not overlap; the menu mark stays in the header row.
- **Accessibility**: nav `频道`; rows are buttons or links with the accessible name of the title (the unread mark `aria-hidden` in the name, its `aria-label` on the span); the messages area `role="log" aria-live="polite"`; composer `aria-label="写消息"` / `"回复线程"`; buttons `回复`, `发送`, `关闭线程`; focus outline and wrap as the screens in the binary 9.13; every icon `aria-hidden="true"`; the role badge is text (T1429).
- **Links on other screens**: on `/issue/<id>` and `/task/<id>` a small link `聊天` leads to `/chat?c=issue:<id>` / `task:<id>` (one line in the header of 9.3); no other screen changes. `web/dev/trial.py` gains in-memory `/api/chat/channels`, `/api/chat/channels/<id>`, `/api/chat/channels/<id>/messages`, `/api/chat/messages`, `/api/chat/messages/<key>`, `/api/chat/messages/<key>/{decide,give,edit,withdraw}`, `/api/chat/read`, `/api/chat/unread`, `/api/chat/inbox`, `/api/chat/outbox` sample answers (one seed comment of T0001 mirrored, one ask, one thread, one computed direct) for Playwright; it never touches the real service.
- **Dependence on T1429**: chat-2 **Needs T1429 merged into main** (delivery 313), because it draws `RoleBadge` and uses `MemberName` and the fold menu; it does not copy the badge code. T1429's design adds sections `The menu folds` and `Role badges beside member names` to a tree before main's `The screens in the binary` and `The code screen`; main's numbers 9.13 and 9.14 are other sections, so this design cites T1429's two sections **by name**, and the merge resolves the numbering. chat-2 modifies `web/src/member.tsx` (`MemberName` gains optional `name` and `role` props; when given, the pair is drawn at once), `web/src/frame.tsx` (the menu entry in T1429's `MENU` shape with an icon and `under: false`, the `/api/chat/unread` poll), `web/src/routes.tsx`, `web/src/styles.css`, the tests and fixtures named above; it does not change `RoleBadge`, `toneOf`, `RoleLegend` or `nameAndRole`.

### 16.13 Tests

All run on the development machine (12); the web with Vitest and Playwright against the sample of `tools/pm/web/dev/trial.py` (it never writes to the real service). Test names are the planned ones of the test task; a row of 16.14 names its test. `core/tests/chat.rs`, `core/tests/mentions.rs` and `server/tests/chat.rs` are new; the table runs in `cargo test -p pm-core` / `-p pm-server` with the merged tree. No `docs/` page changes: the service is in this design. The skill `.claude/skills/pm-service/SKILL.md` gets in chat-1 three lines on `pm chat` (claimed by chat-1, 16.15):
- "The chat of the board is also a command: `pm chat list` and `pm chat show <channel|key>` read (no token); `pm chat send <channel> "…"` or `--to <member|pm|user>` and `--thread <key>` write with your token; `pm chat inbox` and `pm chat read` take your unread; `pm chat give/move/settings` and `pm chat outbox/claim/sent/failed/retry/drop` are the PM's."
- "You speak in the channels of issues and tasks, the sprint, deliveries and direct channels; a message that names you (`@lin-zhou`), a thread you follow, or a direct message is unread until `pm chat read`; `SendMessage` between agents shows in the direct channel of the two, and a queued `pm chat send` delivery is never sent with `SendMessage`."
- "A chat message changes no issue: start work, log, submit and answer as the commands of this skill say; when the PM or the user writes to you, the delivery waits for your claim or is woken by the conductor."

| Test | What it proves | Rows |
| --- | --- | --- |
| `core/tests/mentions.rs::strict_names_and_refusals` | every word, longest fit, boundaries, code and quotes, item target, normalization, the three refusals with words, nothing left to a second parser | PC19, PC65 |
| `core/tests/mentions.rs::loose_keeps_unknown` | loose mode keeps unknown, left and unknown item plain; known rows same; code and quotes silent | PC24, PC65 |
| `core/tests/mentions.rs::code_and_quotes_are_silent` | inline code of any backtick run, a fence, a quoted line; backticks without end are letters; `name@example.com` and `@@` | PC19, PC65 |
| `core/tests/mentions.rs::longest_word_and_boundaries` | `@Java 工程师` before `@Java`, `@lin-zhou-x`, a Chinese name before punctuation | PC19, PC65 |
| `core/tests/chat.rs::conductor_user_and_old_hello` | user `conductor` is added once when absent (id, name, kind system, no role, one `conductor_user` change row by `server`), a second open adds nothing; `Hello` with and without `session`; the CLI sends `CLAUDE_CODE_SESSION_ID` when set; chat-1 runs on a main-form database | PC42, PC59 |
| `core/tests/chat.rs::the_tables_and_their_migration` | the migration from main form 5 (and from the merged tree when other slices are in it); the seven tables, checks, indexes; `MIGRATIONS`, `schema::TABLES` 37 with `item: None`; `NO_WORK` 15; replay from history; no old table changed; `ledger::side::TABLES` unchanged | PC1 |
| `core/tests/chat.rs::channels_and_their_ids` | each id, kind, title, state, closed; sprint today/tomorrow/row; direct computed/unsorted/self/unknown; malformed, unknown, wrong kind; the list groups, order, cap 50, `q` by id/title/member-assignee and direct participant, `all=1`, `more`, 1,000 issues; a member's view and the human's; `head` | PC2, PC3, PC61 |
| `core/tests/chat.rs::channels_start_at_a_fence` | no write on GET; lazy `chat_channel`, `first_chat`/`first_entry`; old comments not unread, new ones unread; a read mark by keys makes the channel row for a top-level message or a top-level entry key (on a channel with no row, `first_entry` fence kept); direct row at first message/read/settings; `direct:human:shen-yan` listed and 200 without row | PC4 |
| `core/tests/chat.rs::threads_and_their_roots` | reply to `m` and `e`, reply to a reply, thread view of a reply key, another channel, withdrawn, unplaced message root on reply / `read {thread}` / `GET /api/chat/messages/<key>` (400 with the move remedy), group/page entry root on all three (400 `{key} is not in a channel.`), after `pm chat move m77 issue:T1444` a reply with `thread: m77` and `GET /api/chat/messages/m77` succeed, notice root, entry answers, counts | PC5 |
| `core/tests/chat.rs::direct_channels_and_their_two_people` | pair order, computed empty, self, member to user, other's direct for post and read, list, left participant, first message in a computed direct | PC6 |
| `core/tests/chat.rs::entries_are_shown_and_not_copied` | comments/logs at each item kind, old words, edits and withdrawals reflected, log not unread, `file` with a column added by `ALTER TABLE` and null without, kind passed through | PC7 |
| `core/tests/chat.rs::notices_of_changes` | each verb of the notice table in its channel with current labels; two rows for add/remove; no notice for the others; not unread; no delivery; bypasses thread-only and limits; same change row; retry none | PC8, PC49 |
| `core/tests/chat.rs::notice_inputs_and_no_notice` | `Done.notices` from each handler; return round and first line; `Block` none; empty `for`; `sprint::clock` two notices; push through `Move` only the delivery notice | PC63 |
| `core/tests/chat.rs::a_message_is_posted` | human/member/PM post, fields, normalized mentions, answer, cursor of sender, idempotent key, `Comment` permission, channel/to/thread rules | PC9 |
| `core/tests/chat.rs::the_length_and_the_limits_of_text` | empty, 4,000, 4,001, Unicode count, normalized expansion, edit, nothing written | PC10 |
| `core/tests/chat.rs::private_words_and_secrets` | each private word and secret pattern in post and edit refused; in a mirror masked and counted; hidden sign; wake line by `masked_ack` not cursor; an unplaced masked mirror counted by CHAT-UNPLACED, `pm chat read` 400 with the move as remedy, after `pm chat move` the masked line shows and read clears it; the cursor-ahead order (m100 spooled, PM reads to m110, move m100, masked line names m100, `pm chat read m100` sets `masked_ack` and leaves cursor 110); a PM channel read up to its number clears it; `words::check` exempt for `ChatHook` only | PC11 |
| `core/tests/chat.rs::reads_work_in_mirror_mode_and_writes_do_not` | every chat change 423 in mirror (message, edit, withdraw, decide, give, read by channel/keys/thread/all, settings, move, claim/sent/failed/retry/drop; `chat_hook` leaves the file), a 403 of permission or a 400 of prepare before the mirror; every chat read works with `head.mode = "mirror"` (channels, channel, messages, thread, unread, inbox, outbox, unplaced); no `chat_read` written by a read | PC12 |
| `core/tests/chat.rs::changing_and_withdrawing_a_message` | edit/withdraw, version, `chat_edit`, mentions re-parsed and deliveries dropped, withdrawal of an unanswered ask sets the PM `ask` delivery `seen`, refusals incl. decision/notice/mirror/entry, answered ask, nothing else deleted | PC14, PC15 |
| `core/tests/chat.rs::thread_only_channels` | default of closed channels of each kind, reply, explicit on/off/default, member refused, notice bypass, open item, direct never thread-only | PC16 |
| `core/tests/chat.rs::too_fast_and_slow_seconds` | per-kind and overall limits, slow, override, human, mirror stored and told, decisions and notices not counted, `Retry-After` and its formula, three word forms, nothing written | PC17 |
| `core/tests/chat.rs::unread_and_read` | kinds counted, thread replies by `last_chat` and `last_entry`, follower/mention/root/direct/own, entries, fence, own cursor, read channel/thread/all/keys (top-level message and entry, chat reply, entry reply, forward only, mentions and `sent` deliveries seen, `marked` = unread total before minus after, unplaced key 400, group entry 400, keys with another field 400, another's direct 403, missing key 404), `read {thread}` of an unplaced message root or a group/page entry root 400 (group entry words `e5120 is not in a channel.`), `read {thread}` of m77 after `pm chat move m77 issue:T1444` succeeds, a top-level entry key on a channel with no row ensures the channel row first, `ReadChat` with `following`/`up_to_chat`/`up_to_entry` and no channel/thread/keys 400 with their words, `chat_thread_read` `last_chat`/`last_entry` 0 on creation, deliveries seen, muted, member watched set, mentions by `given_to`, human agent-agent direct | PC18 |
| `core/tests/chat.rs::mentions_name_as_in_a_comment` | the parse of 4.7 for every form, code and quotes, unknown, left, unknown item, item name no row | PC19 |
| `core/tests/chat.rs::mentions_give_deliveries` | member mention, self, delivery, coalescing, read, edit unread, withdrawal drop | PC20 |
| `core/tests/chat.rs::a_role_mention_goes_through_the_pm` | role null, PM line, give, wrong role, no role, retired, twice, after read, two role mentions, give to user on role-only | PC21 |
| `core/tests/chat.rs::words_for_the_user_through_the_pm` | `@user` by member/PM/human, give to user, human mention and unread, no delivery to the human, give on an ask | PC22, PC36 |
| `core/tests/chat.rs::a_mirror_names_loosely` | loose scan on mirror text; unknown and left plain; known rows; code and quotes | PC24 |
| `core/tests/chat.rs::a_mirror_is_not_a_message_of_chat` | mirror kind/source/root, no delivery to recipient, mentions, no edit/withdraw/decide, 16,000 cut, mask, move and its refusals, fence (row made with `first_chat` 0 when missing, existing row keeps its `first_chat`; mirror keeps its intake number and can be below messages already in the channel; `masked_ack` stays null), `pm chat read` of an unplaced key 400 with the move as remedy | PC29 |
| `core/tests/chat.rs::the_outbox_and_its_delivery` | ready/why_not/ready_at of each reason, digest, wake 60 s, group 20 and 10,000 characters, claim atomic and expired (claim carries no `how`), sent/failed/tries/retry/drop, ask delivery `seen` on withdrawal, retired, none pending | PC31, PC41 |
| `core/tests/chat.rs::retire_and_deliveries` | retirement marks pending/claimed failed in the same change; claim retired 409 nothing written; sent stays | PC64 |
| `core/tests/chat.rs::who_the_user_reaches` | direct, mention, no mention to PM (digest, answer immediate), role, no ask message, a reply to a member's root gets `reply` to that member (PM user digest; PM's own root: user at once and no reply row; direct: no reply row), no delivery to human | PC32 |
| `core/tests/chat.rs::who_an_agent_reaches` | mention, plain, reply (non-direct; the root's author, message or entry), decision, PM only when named/direct/asked, human unread of directs incl open ask | PC33 |
| `core/tests/chat.rs::an_ask_and_a_decision` | ask fields, passed_on, limits, decide and its refusals, decision row, delivery, chosen, second decide, no item changed | PC34, PC35 |
| `core/tests/chat.rs::an_ask_waits_for_the_pm` | PM ask delivery and wake line, give clears, withdrawal/answer clears (the ask row `seen`), all waiting CHAT lines and their remedies, masked line (a mirror in a channel only; an unplaced one moved first), bad-file line | PC37 |
| `core/tests/chat.rs::told_from_a_message_of_the_user` | resolve before permission on each of the four requests, named `told_from` field, chat/decision/comment key, fills and checks, answer/history `told_from`, plain `--told`; each refusal with words and nothing changed | PC38, PC39 |
| `core/tests/chat.rs::the_user_word_in_wake` | heard by PM reply, PM change at the item, `--told-from`, not by read; direct not a channel word; line and remedy | PC40 |
| `core/tests/chat.rs::the_permissions_of_chat` | every cell of 16.8 with exact words; `chat::may_read`; conductor; server; pool | PC47 |
| `core/tests/chat.rs::chat_never_leaves_the_database` | export, commit, search, `named`, log, transcript, spool, `m<n>` keys, backup | PC48 |
| `core/tests/chat.rs::chat_settings_absent_null_and_value` | absent/null/value/both/negative; effective answer; row made | PC62 |
| `core/tests/chat.rs::the_rows_look_alike` | the valid look-alikes of PC60 | PC60 |
| `core/tests/search.rs::chat_is_not_searched_or_named` | a chat word not in search, not in `pm named`, an item name only a link | PC23 |
| `server/tests/chat.rs::who_asks` | no token, X-PM-Request, ended run, member token reading as itself, hook no route | PC13 |
| `server/tests/chat.rs::taking_up_the_mirror_files` | waiting at start, 500 ms thread, dedupe, bad file, deleted after the row, mirror mode leaves files, crash recovery, tmp files | PC26, PC48 |
| `server/tests/chat.rs::whose_mirror_and_to_whom` | sender and `to` resolution, unplaced, helper ignored, direct made, PM session from `Hello.session`, old `Hello` | PC27, PC28 |
| `server/tests/chat.rs::send_to_a_member_and_the_outbox` | `--to`, outbox, claim, sent, inbox, read (key and all, `marked N`), member to user refused, short forms relative to caller | PC30, PC44 |
| `server/tests/chat.rs::the_conductor_path` | outbox/claim/sent/failed/retry/drop over HTTP with PM and in-process as `conductor`; change row user; member 403; conductor user ensure; no member made | PC42 |
| `server/tests/chat.rs::the_pm_delivers_by_hand` | wake lines and the manual commands with no conductor; nothing lost; retired | PC43 |
| `server/tests/chat.rs::the_addresses_and_the_order` | each address, status and JSON of 16.10; `head`; cursors, pages, merge; each pair of the order (read keys 400/403/404 before mirror; decide in mirror 423 before the apply checks; claim has no `how`) | PC46 |
| `hooks/pm-chat.test.mjs` (`node --test`) | the hook of 16.4: fields, 0600, atomic, 64 KB cut, always exit 0, folder missing, no transcript, broken input | PC25, PC48 |
| `cli/tests/commands.txt` (`cli/tests/commands.rs`) | each `pm chat` line, short forms relative to caller, tokens required, `--all`, `--json`, exit codes, `chat_unread` line, `pm chat read` prints `marked N` with and without keys, `pm chat claim <member>` has no `--how`, `pm brief` 聊天, `pm wake` CHAT lines, `--told-from` | PC44, PC45 |
| `web/src/test/chat.test.tsx` | the channel list and `新私信`, author badges, message in both kinds, `<Text>` links, marks, ask/decision, thread, composer, unread and polling, a11y, narrow, mirror mode | PC50–PC55 |
| `web/src/test/more.test.tsx`, `screens.test.tsx`, `e2e/sidebar.spec.ts`, `e2e/write.spec.ts` | the menu list with 聊天, the fold lists, the `/api/chat/unread` answers, issue/task `聊天` link, the other screens unchanged | PC50, PC57 |
| `web/e2e/chat.spec.ts` | one way through `/chat` on the sample: comment, post, thread, mention, ask approve, two refusals, second tab, issue link, new direct | PC52–PC56 |
| `tools/pm/web/dev/trial.py` (sample, run by the e2e) | sample `/api/chat/*` answers (channels, channel by id, messages, thread, unread, inbox, outbox) with one seed comment, one ask, one thread, one computed direct; never the real service | PC56 |
| `tools/pm/install_test.py::test_chat_folder` | install.sh makes `$home/chat` 0700; `.claude/settings.json` is not changed by install.sh; the hook entry is entered by hand (16.4) | PC58 |
| review of the claims of the code task | `tools/pm/core`, `tools/pm/api`, `tools/pm/server`, `tools/pm/cli`, `tools/pm/hooks`, `tools/pm/install.sh`, `.claude/skills/pm-service/SKILL.md` beside `DESIGN.md` | PC59 |

### 16.14 Cases

Ids `PC1`.. (rows of `selfcheck/T1444-cases.tsv`, with expected and test).

| Case | Situation | Expected | Test |
| --- | --- | --- | --- |
| PC1 | migration: main form 5 (and the merged tree with 1g-1, 2a, T1429, 7c when in it): seven chat tables, indexes, `schema::TABLES`, replay, export; an export after chat | `chat_channel`, `chat_message`, `chat_mention`, `chat_read`, `chat_thread_read`, `chat_delivery`, `chat_edit` have the columns, checks and indexes of 16.3; `schema::TABLES` is `[Table; 37]` and lists all seven with `item: None`; `MIGRATIONS` is `[&str; 7]` with the chat in `0009.sql` after roles `0006`, files `0007` and notices `0008` (`user_version` 9); `core/tests/ledger.rs` `NO_WORK` is 15 and names all seven; replay from `change.fields` gives the same rows; no table of before changed; `ledger::side::TABLES` unchanged; nothing of the chat reaches the export or its git commits | core/tests/chat.rs::the_tables_and_their_migration |
| PC2 | channel ids: `sprint:<day>` of today, of tomorrow without or with a row, of a closed sprint row, a day neither current nor a row; `issue:T1444`; `delivery:B313`; `task:T1444-1`; `direct:human:shen-yan` (computed, no row), `direct:lin-zhou:ye-qing` (computed, no row), `direct:human:lin-zhou`; malformed ids `direct:human`, `direct:human:human`, `direct:shen-yan:lin-zhou` (unsorted), `foo:1`; wrong kinds `issue:T1444-1`, `delivery:T1444`, `task:T1444`; unknown `issue:T9999`, `sprint:2020-01-01` | each valid id gives a `ChatChannel` with its kind, title, state and closed flag (tomorrow without item row: title `Sprint MM-DD`, state `planned`, closed false); the invalid ones 404 `There is no chat channel #<id>.`; a direct pair of two existing users is computed empty even with no row; a direct with a self pair, unsorted id, unknown user or non-direct id not of a user is 404 | core/tests/chat.rs::channels_and_their_ids |
| PC3 | `GET /api/chat/channels` as human, as a member token, as PM token; with `q=`, `all=1`; `q` on 1,000 issues and a member's name; the order with unread mentions, asks, unread, running sprint, in work, last 24 h | direct group: human sees the PM direct first (computed even without row) and every other direct with a row, two agents' included; a member token sees only its own directs with rows; sprint group: running, next (computed or row), last 7 closed; delivery group: open then last 7 days; issues: unread mentions first (for the PM also asks in state `asked`; for the human also asks `open` passed to him), then unread, then running sprint, then in work or a message in last 24 h, at most 50 with `more`, each with its task channels; `q` searches all issue channels by id, title and by a member holding an open assignment at a task (by id, name or role label) and filters the direct group by participant id, name or role label; `all=1` lists all open issues (cap 50, `more`); every answer carries `head` | core/tests/chat.rs::channels_and_their_ids |
| PC4 | channel rows made on first write: an item with old comments, a new comment, a new chat message, an item never written, a read of the list, a read mark, a read mark by keys of a top-level entry on a channel with no row, a settings change; unread before and after | a GET never writes: no `chat_channel` row, no `chat_read`; no row gives unread 0 and still lists the place; first write makes the row with `first_chat` = highest chat number before it and `first_entry` = highest entry of the item before it; old comments are not unread; the new entry or message is unread; a direct row is made at first message, read mark or settings; a read mark by keys of a top-level entry (`read {keys: [e<n>]}`) on a channel with no row calls `chat::ensure` first (the `chat_channel` row is made with `first_entry` = highest entry number before it), then writes the reader's `chat_read` row with `last_entry` = the greater of `first_entry` and `n` (an item with old entries and an item without, `issue:old_no_row` and `issue:new_no_row`); `direct:human:shen-yan` is listed and 200 before any row | core/tests/chat.rs::channels_start_at_a_fence |
| PC5 | threads: reply to `m77`, reply to `e5120`, reply to a reply, root in another channel, root withdrawn, unplaced message root m<n> (`channel IS NULL`) and entry root without a channel (group/page), notice as root, entry with `answers = e5120`, chat reply and entry reply under an entry root, thread view given a reply key, `GET /api/chat/messages/<key>` and `read {thread}` on those roots, and after `pm chat move m77 issue:T1444` a reply with `thread: m77` and `GET /api/chat/messages/m77` succeed | replies join the root (`root` or `entry`); a reply to a reply is in the same root; the thread view of a reply key shows the root's thread; another channel 400 `{key} is in #{actual}, not #{asked}.`; withdrawn root 409 `{key} was withdrawn: start a new message.`; an unplaced message root `m<n>` with `channel IS NULL` 400 `{key} is not in a channel: pm chat move {key} <channel> first.` on a reply with `thread`, on `read {thread}` and on `GET /api/chat/messages/<key>`; an entry root of a group or page 400 `{key} is not in a channel.` on a reply, on `read {thread}` and on `GET /api/chat/messages/<key>`; a notice takes a thread; an entry with `answers = e5120` shows among the replies; a thread under an entry keeps `last_chat` (chat replies) and `last_entry` (entry replies) apart; `chat_thread_read.last_chat` and `last_entry` are 0 when the row is made and a thread of a message keeps `last_entry = 0`; after `pm chat move m77 issue:T1444` the moved root is placed in that channel: a reply with `thread: m77` joins its thread (201) and `GET /api/chat/messages/m77` returns its thread (200); the channel list shows the reply count only | core/tests/chat.rs::threads_and_their_roots |
| PC6 | direct channels: canonical pair, self, member to user by `to` and by channel, non-participant post and read (token), hidden from the list, retired participant, computed empty direct | `direct:a:b` equals `direct:b:a` and is one channel; self 400 `You cannot open a direct channel with yourself.`; a non-PM member opening or posting in a direct with the user 403 `Only the PM writes to the user directly: ask the PM to pass it on.`; posting or reading another's direct 403 `#direct:lin-zhou:shen-yan is between lin-zhou and shen-yan.`; the list leaves it out; the human sees every direct; posting when the other has left 409 `user_retired`: `lin-zhou has left: the direct channel stays readable.`; reading it stays 200; a computed empty direct accepts the first message | core/tests/chat.rs::direct_channels_and_their_two_people |
| PC7 | entry mirrors: comments and logs of issue, task, delivery and sprint; old ledger words as author; edited and withdrawn comments; log not unread; report and its `file` when the entry table has the column (1g-1 in the tree) and when a test adds `file` by `ALTER TABLE entry ADD COLUMN file INTEGER` on main | an entry shows in the channel of its own item only (a task's entry not in the issue channel); key `e<n>`, kind `comment` or `log` (any kind string the row carries passes, `report` too); author from the entry's user (member with role pair, human, old word plain); an edit or withdrawal at the issue shows at once without a chat row; a log shows but is not unread; `file` is `D####` when the row has it, null otherwise; an entry never edited or withdrawn from the chat | core/tests/chat.rs::entries_are_shown_and_not_copied |
| PC8 | notices: each row of the table of 16.4 and each request not in it, in a channel closed and open, with current labels; two-channel notices; automatic clock end and start; a retry with the same Idempotency-Key | one notice (`kind = notice`, `user = server`, `source = server`) in the channel(s) with the exact words of 16.4, labels from the workflow and roles in force; `AddToDelivery` and `TakeOutOfDelivery` two rows (delivery and issue channels); `sprint::clock` writes EndSprint and StartSprint notices; no notice for `Block` (it writes a log entry), `Join`, `SetReached`, fields, marks, first, claims, links, waivers, sections, files, persons, questions, or any chat verb; notices are not unread, make no delivery, bypass thread-only and limits, share the `change` row; retry adds none | core/tests/chat.rs::notices_of_changes |
| PC9 | post top-level as human (X-PM-Request), as member (token), as PM; with `@` names; to a channel, to a member, to the user, in a thread (thread only, thread with the same channel, thread with another channel, thread with `to`, no destination, both channel and to); with an Idempotency-Key twice; own cursor | row with `user`, `run`, `agent`, `at`, text with ids of mentions, `source = chat`, kind `message`; answer 201 `{number, key, channel, at, change}`; sender's `chat_read.last_chat` is at the message; same key twice one message; a post in a channel requires `Comment` (a set without it 403 as a comment); `thread` alone takes the root's channel; `thread` with the same channel accepted; `thread` with another channel 400 `{key} is in #{actual}, not #{asked}.`; `thread` with `to` 400 `Give a channel or a thread, not both.`; none of channel, to, thread 400 `Give a channel or to whom it goes: channel or to.`; channel and to 400 `Give a channel or to whom it goes, not both.` | core/tests/chat.rs::a_message_is_posted |
| PC10 | text: empty, spaces only, 4,000 characters, 4,001 characters, a character above BMP counted once; a raw text below 4,000 whose mention normalization expands above 4,000; edit uses the same | empty 400 `The message is empty.`; 4,000 accepted; 4,001 413 `too_long`: `A chat message is at most 4000 characters; this one has 4001.`; counts are Unicode scalar values; normalized text above 4,000 also 413 with the count of the stored text; edit the same; nothing written on a refusal | core/tests/chat.rs::the_length_and_the_limits_of_text |
| PC11 | private words and each secret pattern of 4.9 in a post, an edit, a mirrored SendMessage; each pattern; a text with the hidden sign; `ChatHook` exempt from `words::check`; a masked mirror in a channel (`masked_ack IS NULL`) and an unplaced masked mirror; the cursor-ahead order after `pm chat move` (spool m100, PM reads the channel to m110, move m100) | post and edit 422 `private_text` with the line and without the word, no row, no mention, no delivery; a mirror is stored with `▇▇▇`, `hidden` counts each place; a mirror in a channel (`channel IS NOT NULL`) with `hidden > 0` and `masked_ack IS NULL` shows `CHAT {n} mirrored messages had a private word, masked: pm chat read <key>` in wake (`<key>` the newest) whatever the PM's channel cursor, also when the cursor already covers its number, and the line goes on `pm chat read <key>` (sets `masked_ack = now`; cursor moves forward only) or on a PM channel read up to its number (`masked_ack = now`); an unplaced masked mirror is counted by `CHAT-UNPLACED`, `pm chat read <key>` on it 400 `{key} is not in a channel: pm chat move {key} <channel> first.`, `pm chat move <key> <channel>` places it (sets `channel`, leaves `masked_ack` null, row made with `first_chat` 0 or existing row unchanged; the mirror keeps its intake number), then it shows in the masked line whatever the PM's cursor, and `pm chat read <key>` clears it; cursor-ahead order: m100 spooled unplaced, PM reads #issue:T1444 to m110 (cursor 110), `pm chat move m100 issue:T1444`, masked line names m100, `pm chat read m100` clears it (`marked 0`), cursor stays 110; a text with the hidden sign refused by the API as everywhere; `words::check` skips `ChatHook` only | core/tests/chat.rs::private_words_and_secrets |
| PC12 | mirror mode: each chat change (message, edit, withdraw, decide, give, read by channel/keys/thread/all, settings, move, claim, sent, failed, retry, drop) and each chat read (channels, channel, messages, thread, unread, inbox, outbox, unplaced); a spool file arriving in mirror mode | changes 423 `mirror` with the words of `ledger::may_change` (`The files of .claude/ledger still rule, and this service only follows them: change the file, as before.`), nothing written; a 403 of permission or a 400 of prepare stands before the 423; reads give the same answers as in service mode, `head.mode = 'mirror'`; no `chat_read` is written by a read; a spool file stays in `chat/` untouched in mirror mode and is taken after `set_mode` service; the screen shows unread without marking read and says `现在以台账文件为准，切换后可用` | core/tests/chat.rs::reads_work_in_mirror_mode_and_writes_do_not |
| PC13 | no token and no X-PM-Request on a post; GET without token; token of an ended run; member token; hook over HTTP | post 401 `no_user` with the words of NO_USER; GET without token reads as the human (all channels, directs included); a token of an ended run 401 on a read and a write; a member token reads as itself (directs filtered); no HTTP address for `chat_hook` (404 `There is no POST /api/chat/hook.`) | server/tests/chat.rs::who_asks |
| PC14 | edit of an own message: text, version, mentions added and removed, kept mention unread again, delivery of a removed mention; edit by another; edit of a mirror, decision, notice, entry, withdrawn message, answered ask; wrong version; nothing written before a refusal | text changes, `edited` set, version + 1, old text in `chat_edit`, new mention row and delivery, removed mention row deleted and its unread mention delivery `dropped` with `why = 'mention removed'`, kept mention `read_at = NULL`; version wrong 409 `version_conflict` with `current` (`Chat message m77 was changed (version 2, yours 1).`); another member 403 `m77 is of lin-zhou: write your own.`; `e5120` 400 `e5120 is an entry: it is not a chat message.`; a mirror, decision or notice 400 `m77 is not a chat message.`; withdrawn 409 `m77 was withdrawn.`; answered ask 409 `m77 is answered: m80.` | core/tests/chat.rs::changing_and_withdrawing_a_message |
| PC15 | withdraw of an own message: first, twice, by another, of an unanswered ask, of an answered ask, of a decision, a notice, a mirror, an entry; place, text and history after; mentions gone; reply to it; nothing deleted but the mention rows | `withdrawn` set, row and place stay, text stays in the row and history, mention rows of it deleted and their unseen mention deliveries `dropped` (`why = 'mention removed'`); the PM `ask` delivery of an unanswered ask is set `seen` (`seen_at = now`, 16.5) when `pending`, `claimed` or `sent` (a `seen`, `failed` or `dropped` row stays), so it leaves outbox, claim and wake; twice 409 `m77 was withdrawn.`; another 403; answered ask 409 `m77 is answered: m80.`; decision, notice, mirror 400 `m77 is not a chat message.`; entry 400 `e5120 is an entry: it is not a chat message.`; a reply to it 409; no message, delivery or channel row deleted | core/tests/chat.rs::changing_and_withdrawing_a_message |
| PC16 | thread-only: closed issue/task/delivery/sprint default, open item, direct, explicit on/off/default, member setting, notice, reply; settings request with the field absent, null, a value, a negative slow_seconds | closed channels thread-only by default; a top-level post 409 `thread_only`: `#issue:T1444 takes replies in threads only: give the thread of a message you answer.`; a reply accepted; human or PM sets on/off/default, a member 403 `su-cheng (java-engineer) may not do "chat_settings": the PM does.`; `thread_only` absent leaves it, `null` returns to the default, `true`/`false` sets; `slow_seconds` absent leaves it, `null` default, `-1` 400 `slow_seconds is a number, 0 or more.`; answer the values in force; notice still top-level; direct never thread-only; an open issue is not thread-only | core/tests/chat.rs::thread_only_channels |
| PC17 | flood: a member's messages just under and at the per-kind limits (sprint 12, delivery/issue/task 20, direct 30, 60 in all), slow seconds 5 in sprint, a channel override, the human, a mirror above the limit, decisions and notices; Retry-After and its formula | the message that passes the limit 429 `too_fast` with `Retry-After: <wait>` (also in `Refusal.retry_after`) and the words `Too fast in #<id>: wait N seconds (more than 12 messages a minute).` (per-kind) or `Too fast: wait N seconds (more than 60 messages a minute).` (all channels) or without parenthesis for slow only; `N` = max over the violated conditions of (oldest counted message that must expire + 60 − now) or `last + slow_seconds − now`, at least 1; the human not throttled; a channel override and back to default; mirrors stored and one wake line `CHAT lin-zhou sent 13 messages in a minute in #sprint:2027-01-02`; decisions and notices not counted; nothing written on 429 | core/tests/chat.rs::too_fast_and_slow_seconds |
| PC18 | unread counts and cursors: message, sendmessage, decision, comment, report, log, notice, withdrawn; thread replies for a follower, one named, root author, direct channel, non-follower; a reply read in the thread and then the channel count; own message and own comment; fence; read channel, thread, all, keys (top-level message, top-level entry, chat reply, entry reply, unplaced, group entry, keys with another field, empty, missing, another's direct); `read {thread}` on an unplaced message root and on a group/page entry root; `ReadChat` with `following`, `up_to_chat` or `up_to_entry` and no channel, thread or keys; `chat_thread_read.last_entry` on a thread of a message; a `read {keys}` of a top-level entry on a channel with no row (`issue:old_no_row`, `issue:new_no_row`); `read {thread}` of m77 after `pm chat move m77 issue:T1444`; muted; member watched set; mentions_unread by `given_to`; human in an agent-agent direct | kind set counted as 16.2; a thread reply counts for the follower, one named, the root author and in a direct channel, and its unread is against `chat_thread_read.last_chat` for a chat reply or `last_entry` for an entry reply of that root (not the channel's cursor), so reading the thread clears it in the channel count; own message and own comment not unread (posting advances the sender's channel cursor, a reply sets `following = 1` and `last_chat = number`); before the fence not unread; `read {channel}` caps `last_chat`/`last_entry` at the latest existing number, marks mentions of that channel up to `last_chat` read and sets `seen` the reader's `sent` deliveries of top-level messages there up to `last_chat`; `read {thread}` sets `last_chat` to the latest chat message number of the thread (the root's own number for a message with no replies) and `last_entry` to the latest entry reply number, `following` when given, and marks its mentions and `sent` deliveries; the row is made with `last_chat = 0` and `last_entry = 0`, and a thread of a message keeps `last_entry = 0`; `read {keys}`: a top-level message key moves the channel `last_chat` forward to it (mentions and top-level `sent` deliveries up to it read and seen), a top-level entry key the channel `last_entry` (on a channel with no row `chat::ensure` makes the `chat_channel` row first with `first_entry` = highest entry number before it, then the `chat_read` row with `last_entry` = the greater of `first_entry` and `n`), a chat reply key its root's `last_chat` (thread mentions and `sent` deliveries up to it), an entry reply key its root's `last_entry`; no key moves a cursor back; `marked` = the reader's `unread_total` before minus after; unplaced key 400 `m77 is not in a channel: pm chat move m77 <channel> first.`; group entry key 400 `e5120 is not in a channel.`; read `{thread}` of an unplaced message root 400 `m77 is not in a channel: pm chat move m77 <channel> first.`; read `{thread}` of a group/page entry root 400 `e5120 is not in a channel.`; after `pm chat move m77 issue:T1444`, `read {thread: "m77"}` succeeds (200); keys with another field 400 `Give keys, or a channel or a thread, not both.`; empty keys 400 `No key is named.`; missing key 404 `There is no message m99.`; another's direct 403; read with `following` and no channel/thread/keys 400 `Following is of a thread.`; with `up_to_chat` 400 `Up to chat needs a channel.`; with `up_to_entry` 400 `Up to entry needs a channel.`; muted alone 400 `Muting needs a channel.`; `read {}` clears every watched channel, followed thread, all deliveries `sent` to `seen` and all mentions; `mentions_unread` counts `given_to = reader` with `read_at` null (never `user = human` with `given_to` null); muted: `unread` 0 and no total, `mentions_unread` kept and `unread_total` adds mentions of muted channels; a member counts its watched set only; human in an agent-agent direct counts unread only if he wrote there, follows the thread, is named, or an ask there is open to him | core/tests/chat.rs::unread_and_read |
| PC19 | `@lin-zhou`, `@林舟`, `@java-engineer`, `@Java 工程师`, `@pm`, `@项目经理`, `@user`, `@用户`, `@T1444`, `@T1444-1`, `@B313`, longest fit, boundary (`@lin-zhou-x`, `x@lin-zhou`, `@@lin-zhou`, `name@example.com`), in backticks, a fence and `>`, unknown, left, unknown item | `core/src/mentions.rs::scan` with `Strictness::Strict` gives the results and words of 4.7: ascii words kept, names replaced by ids in the stored text (`@林舟` to `@lin-zhou`, `@Java 工程师` to `@java-engineer`, `@项目经理` to `@shen-yan`); code and quoted lines name nobody; unknown 404 `Nobody is called @nobody. Named are members, roles, issues and tasks, @pm and @user; what is code stands between backticks.`; left 409 `@林舟: 林舟 has left.`; `@T9999` 404 `@T9999: there is no T9999.`; an item target is returned but writes no `chat_mention` row | core/tests/mentions.rs::strict_names_and_refusals core/tests/chat.rs::mentions_name_as_in_a_comment |
| PC20 | a member mentioned by the human, the PM, another member, itself; delivery, wake coalescing, read, edit unread again, withdrawal | `chat_mention` with `given_to` = the member (writer not itself) and a delivery reason `mention` at once; writer itself: row with `given_to` = itself and no delivery; one wake per member per 60 s; the member's inbox and unread count it; `read` clears `read_at`; an edit sets `read_at = NULL` again; withdrawal deletes the row and drops an unseen delivery | core/tests/chat.rs::mentions_give_deliveries |
| PC21 | a role mentioned: given_to null, PM wake line, `give` to a member of the role, wrong role, no role, retired member, twice, after the member read, two role mentions in one message, give with `to = user` on a role-only message | null and `CHAT #m77 names a Java 工程师: pm chat give m77 <member>` to the PM; `give` to an active member of the role sets `given_to`, `by`, makes one delivery `mention`; wrong role 400 `#m77 names java-engineer: lin-zhou has none of these roles.`; no role mention 400 `#m77 names no role: lin-zhou has none of these roles.`; two roles: each `give` fills its own row; `to = user` on a role-only message 400 `#m77 names no user.`; retired 409 `user_retired`: `lin-zhou is retired.`; giving twice unchanged; after the member read a move to another 409 `#m77 was read by ye-qing: write a new message.` | core/tests/chat.rs::a_role_mention_goes_through_the_pm |
| PC22 | `@user` by a non-PM member, by the PM, by the human; `give {to: user}`; a human mention row and the human's mentions_unread; an ask given to the user; no delivery to the human ever | non-PM member: row `user = human`, `given_to` null, PM told `CHAT #m77 names the user: pm chat give m77 user`; `give {to: user}` sets `given_to = human`, `by = <pm id>`; PM or human writer: `given_to = human` at once; human `mentions_unread` counts it; on an ask waiting for the user: `passed_on = now`, the PM's `ask` delivery `seen`, no `chat_mention` row, `decide` then open; plain message without user mention or ask 400 `#m77 names no user.`; no `chat_delivery` to the human ever | core/tests/chat.rs::words_for_the_user_through_the_pm |
| PC23 | an item named in a chat message; search of its word; `pm named T1444`; its channel's `@` count | only a link in `<Text>` (`names.ts`); no `chat_mention` row (the table has no item column); not in search hits (15.5 has no chat source); `pm named` does not list the message; the channel's `@` count does not count it | core/tests/search.rs::chat_is_not_searched_or_named |
| PC24 | a mirrored SendMessage whose text holds `@nobody`, `@林舟`, `@lin-zhou`, `@T1444` in code or a quote, a left member | `mentions::scan` with `Strictness::Loose`: unknown, left and unknown item stay as typed, no refusal, no row; known names normalized and make mention rows as in 16.4; code and quoted names none; item target no row | core/tests/mentions.rs::loose_keeps_unknown core/tests/chat.rs::a_mirror_names_loosely |
| PC25 | hook `pm-chat.mjs`: the input of `PostToolUse` of `SendMessage`; no agent_id; broken JSON; text above 64 KB; folder missing or unwritable; the file it writes | one JSON file `{at, tool_use_id, agent_id, session_id, to, message}`, mode 0600, written under a `.tmp` name then renamed; text cut at 64 KB with a line; folder made 0700 when missing; always exit 0, no output, under a second; no transcript path read or written; broken input writes nothing and exits 0 | hooks/pm-chat.test.mjs |
| PC26 | server intake of the spool: files waiting at start, new files within a second, the same `tool_use_id` twice, a bad file before a good one, a file in mirror mode, crash between row and delete, a leftover `.tmp`, files deleted after the row | taken in by time (name) at start and by a thread that scans every 500 ms; row written by a `chat_hook` change with user `server`, file deleted; same `tool_use_id` one row (`source_ref` UNIQUE), the file deleted on the second sight; bad file moved to `chat/bad` and one `CHAT` line in wake; files behind it stored; in mirror mode nothing is taken and files stay; a crash between row and delete loses nothing and duplicates nothing; `.tmp` files are ignored and older than 24 h removed at start | server/tests/chat.rs::taking_up_the_mirror_files |
| PC27 | sender of a mirror: agent id of a run; unlinked top-level agent; the PM session from `hello`; another session; a helper (`spawnDepth` 2) and an agent without `meta.json`; no agent_id and no session; `Hello` with and without `session` | linked agent → member (or PM) with its run; top-level agent without run → row with `agent`, no `user` (author `agent <id>` until `pm run link` gives the member); `Hello { take_over, session }` stores `session` in the PM run's `agent_id` and the CLI sends `CLAUDE_CODE_SESSION_ID` when set; no agent_id and `session_id` = the open PM run's `agent_id` → PM member `shen-yan`; another session → `agent = 'session:<first 8>'`, unplaced; helper or no meta → ignored (nothing stored, file deleted); no agent_id and no session → ignored; an old `Hello` without `session` stores none and such a session is unplaced | server/tests/chat.rs::whose_mirror_and_to_whom |
| PC28 | `to` of a mirror: agent id, member id, name, single-role short (`pm`, `wbs`, `dispatcher`, `coach`), `pm`, `team-lead`, `main`, `coordinator`, `user` from PM, `user` from a member, unknown, itself, left member | resolved per 16.4; sender a member or PM and recipient resolved and not the same → `direct:<a>:<b>` sorted; an unlinked sender → unplaced; `user` from the PM → `direct:human:shen-yan`; `user` from a member → unplaced (in `to_label`); unknown → unplaced with raw `to` in `to_label`; itself → unplaced; a mirror is never refused | server/tests/chat.rs::whose_mirror_and_to_whom |
| PC29 | the mirrored row: kind, source, root/entry, deliveries, mentions of the recipient and of another member, an unplaced row, `pm chat read` of an unplaced row, edit/withdraw/decide, text above 16,000, a secret, `pm chat move` and its fence (mirror number below messages already in the channel) | kind `sendmessage`, source `hook`, root/entry null; no delivery to the recipient, mention of the recipient a row only, mention of another member a delivery `mention`; an unplaced row makes no delivery and `pm chat read m77` on it 400 `m77 is not in a channel: pm chat move m77 <channel> first.`; edit and withdraw 400 `m77 is not a chat message.`, decide 400 `m77 is not a question.`; text cut at 16,000 with `truncated = 1` and the mark; secret masked with `▇▇▇` and `hidden`; `pm chat move` by the PM places it and runs `chat::ensure` on the target before setting `channel`: a missing row is made with `first_chat` = highest number already there (0 in practice), an existing row keeps its `first_chat`; the mirror keeps its intake number, which can be below messages already in the channel; unread for those whose cursor is below its number; `masked_ack` stays null (masked line by `masked_ack`); unread mentions stay; mentions of other members now make deliveries; move of a placed one 409 `m77 is in #issue:T1444: not unplaced.`, of a non-mirror 400 `m77 is not a mirror.`, to an unknown channel 404 | core/tests/chat.rs::a_mirror_is_not_a_message_of_chat |
| PC30 | `pm chat send --to lin-zhou` by the PM, `--to pm` and `--to shen-yan` by a member, `--to user` by a member; short forms `pm` and `lin-zhou` relative to the caller; outbox; claim; sent; inbox and read | direct channel made, message source `chat`, delivery `pending` ready at once; outbox shows the group with agent and run; claim → sent; `pm chat inbox` of the member shows it whole; `pm chat read` sets `seen`; a member to the user 403 `Only the PM writes to the user directly: ask the PM to pass it on.`; short `pm` from the human is `direct:human:shen-yan`, from a member the direct of that member and `shen-yan`; short `lin-zhou` from the human `direct:human:lin-zhou`, from another member the direct of the caller and `lin-zhou` | server/tests/chat.rs::send_to_a_member_and_the_outbox |
| PC31 | outbox ready rule and claim: reasons direct, mention, ask, answer, reply, user; digest 10 min and an answer to the PM at once; wake 60 s; group of 20 messages and 10,000 characters; two claimers; a claim 300 s old seen by outbox, claim and sent; sent, failed, tries, retry, drop; claim carries no `how`; the PM `ask` delivery `seen` on withdrawal, give and decision; retired member; none pending; retirement of a member with open deliveries | ready and `why_not` (`digest`, `wake`, `digest and wake`) with `ready_at` per 16.5, groups by user oldest first, at most 20 messages and 10,000 characters with the rest pending; one claimer gets the rows, the other gets 409 `No pending delivery for lin-zhou.`; outbox reports a claim older than 300 s as ready again, `claim` takes it, `sent` on it 409 `The claim of m77 expired: claim again.`; `claim` takes only `user` (no `how`; a `how` in the body is ignored by the acts other than `sent`); sent sets `how` (`session`, `wake` or `manual`); failed counts a try; 3 fails stay failed; retry and drop; drop of a sent one 409 `m77 was already sent.`; the PM's `ask` delivery is set `seen` (`seen_at = now`) on `give` to user, on a decision and on the ask's withdrawal, when `pending`, `claimed` or `sent` (a `seen`, `failed` or `dropped` row stays), so a withdrawn ask leaves outbox, claim and wake; claim of a retired member 409 `user_retired`: `lin-zhou is retired.` and writes nothing; retiring a member marks its pending and claimed deliveries `failed` with `why = 'lin-zhou has left'` in the same change as the retirement; none pending 409 `No pending delivery for lin-zhou.` | core/tests/chat.rs::the_outbox_and_its_delivery |
| PC32 | recipient policy for human messages: direct (PM or member), non-direct with a member mention, non-direct no mention, answering the PM's message, a reply to a member's thread root (with and without a mention), a reply answering the PM's own root, a reply in a direct channel, role mention, ask by the human, direct with a member | direct → the other only (the PM not told of a member's direct); mention → each named member, not the PM; no mention → the PM reason `user`, digest 10 min, at once when it answers the PM; a human's reply in a thread of a non-direct channel gives the root author (a member other than the PM) reason `reply` at once even when it names no member, and the PM still has `user` (digest, or at once when the root is the PM's); a human's reply answering the PM's own root gives no `reply` row and the PM's `user` is at once; a reply in a direct channel gives only `direct`; role → no delivery, PM wake line only; no `chat_delivery` to the human ever; the human's ask makes no delivery to him | core/tests/chat.rs::who_the_user_reaches |
| PC33 | agent messages: member mention, plain message, reply to a thread (root a message or an entry, non-direct and direct), decision, PM mentioned, member's own direct with the PM, plain message in a channel, PM's inbox, human's view of an agent-agent direct | mention → delivery `mention` to that member; plain → no delivery (unread for members watching the channel, not in the PM's inbox); reply → `reply` to the root author (the message or the entry) in a non-direct channel if a member and not itself; decision → `answer` to the asker (member or PM; none when the asker is the human); PM delivered only when named, in its direct, or asked; the human sees every non-direct channel unread, an agent's direct only when he wrote there, follows the thread, is named, or an ask there is open to him | core/tests/chat.rs::who_an_agent_reaches |
| PC34 | an ask: options, recommend, by the human, PM or non-PM member, on a top-level and a reply, 8 options, 9 options, empty option, empty recommend, a `for` field; a non-PM member's ask | `asks` stored as `{options, recommend}`; `passed_on` now for the human or PM, null for a non-PM member; reply ask allowed; 8 accepted, 9 400 `At most 8 options.`; empty 400 `An option is a text.`; an unknown `for` field refused 400 by the serde check; a non-PM member's ask makes a delivery reason `ask` to the PM at once and the wake line `CHAT #m77 asks the user: pm chat give m77 user`; no item changed | core/tests/chat.rs::an_ask_and_a_decision |
| PC35 | decide: option, words, both, out of range, no option or words, not an ask, not passed on, answered, withdrawn, by a member or PM; after: decision row, delivery, chosen, second decide; asker the human | human only (403 `Only the user answers a question to him.`); not passed on 403 `#m77 waits for the PM: only the PM passes it to the user.`; not an ask 400 `#m77 is not a question.`; range 400 `#m77 has 3 options: give 0 to 2, or words.` (no options: `#m77 has no options: write an answer.`); neither 400 `Choose an option or write an answer.`; writes kind `decision`, `user = human`, `source = chat`, `answers = 77`, `root`/`entry` of the ask, `option`, `told = 1`, text the option or the words; delivery `answer` to the asker when a member or the PM (none when the asker is the human); the ask's PM `ask` delivery `seen`; ask state `answered`, `chosen`, `chosen_text`; second 409 `#m77 is answered: m80.`; no field of any item changed | core/tests/chat.rs::an_ask_and_a_decision |
| PC36 | `give` to user on an ask of a non-PM member, on an ask of the PM or human, on a plain message without user mention; a member calling give; the ask then open to the human | on an ask waiting for the user: PM only, `passed_on = now`, the PM's ask delivery `seen`, no `chat_mention` row, the channel's list position for the human moves to unread mentions first, ask state `open`, decide then allowed; on an ask already passed on: unchanged; on a plain message without user mention and no ask 400 `#m77 names no user.`; a member 403 `su-cheng (java-engineer) may not do "chat_give": the PM does.` | core/tests/chat.rs::words_for_the_user_through_the_pm |
| PC37 | watch lines of 16.11: a role mention waiting, an `@user` waiting, an ask waiting for the PM; each given, withdrawn or answered; the remedy command of each line run with a PM token; a bad spool file line; mask line of a placed mirror, of an unplaced masked mirror, and after a move when the PM's cursor is already past its number | `CHAT #m77 names a Java 工程师: pm chat give m77 <member>`, `CHAT #m77 names the user: pm chat give m77 user`, `CHAT #m77 asks the user: pm chat give m77 user` appear while the row is waiting and go on give, withdrawal or answer; withdrawal of an unanswered ask sets its PM `ask` delivery `seen`, so it leaves outbox and the wake line; `pm chat give m77 user` with the PM token acts; the masked line counts a mirror with `hidden > 0` in a channel (`channel IS NOT NULL`) and `masked_ack IS NULL`, whatever the PM's cursor; `pm chat read <key>` clears it (`masked_ack = now`, cursor forward only); an unplaced masked mirror is counted by `CHAT-UNPLACED`, `pm chat read` refuses 400 (`{key} is not in a channel: pm chat move {key} <channel> first.`), `pm chat move <key> <channel>` places it and the masked line gives its key (also when the PM's cursor already covers its number: spool m100, PM reads to m110, move m100), `pm chat read <key>` clears it; the bad-file line goes when the file in `chat/bad` is removed; every line's remedy was tried and ends it | core/tests/chat.rs::an_ask_waits_for_the_pm |
| PC38 | `--told-from` on each request with `told` in main (SetFields priority with the named field `told_from` in `SetFields`, SetFirst, SetGoal, CancelSprint): chat message, decision and comment key, with and without `told` | `resolve_told` fills `told` from the message or comment when absent and checks a given `told` as a contiguous piece of it; runs before `permissions::check`; the field/reason of each request has the user's words (`issue.priority_told`; SetFirst `change.reason = told to the PM: …`; SetGoal `told to the PM: …`; CancelSprint `why (told to the PM: …)`); answer and `change.answer` carry `told_from: "<key>"`; `pm history` prints `words from chat <key>`; `--told` alone unchanged; `Reply` and `DecidePage` are not in main and not covered here | core/tests/chat.rs::told_from_a_message_of_the_user |
| PC39 | `--told-from` refused: unknown key, key of an agent's message, notice key, mirror key, withdrawn message, text not in the message, entry of another user, entry of a non-comment | 404 `There is no message {key}.`; 400 `{key} is not a message of the user.`; 409 `{key} was withdrawn: its words cannot be told.`; 400 `--told "…" is not the words of {key}: the message says "…".`; nothing changed, no notice, no wake | core/tests/chat.rs::told_from_a_message_of_the_user |
| PC40 | the user's word heard: a human message in a non-direct channel; a PM reply in the same channel or thread; a PM change at the item; a PM `--told-from`; a human or PM read; a direct message | the line `CHAT 1 from the user in #T1444: {first 80 characters}; pm chat show issue:T1444` appears for an unheard human message of a non-direct channel; read alone does not clear it (`pm chat read` marks read but heard stays false); a PM message in the channel or thread after it, a PM change touching the channel's item (or a task of it) after it, or a change by the PM whose answer carries `told_from` of it clears it; a direct message is delivered to the PM (`direct`) but makes no user-word line | core/tests/chat.rs::the_user_word_in_wake |
| PC41 | wake and digest timing: direct, mention, answer, reply, ask at once; user digest 10 min and at once as an answer; a member's second wake at 59 s and 61 s; 21 messages and 10,000 characters in one wake; human not throttled | ready per 16.5 and 16.6 with `why_not` and `ready_at`; one wake per member per 60 s with the rest waiting; a wake carries at most 20 messages and 10,000 characters and says how many remain; direct kind digest 0; a human is never throttled | core/tests/chat.rs::the_outbox_and_its_delivery |
| PC42 | the conductor contract over HTTP with a PM token and in-process with `Actor { user: "conductor", run: None }`: outbox, claim, sent, failed, retry, drop; a member or human token; the conductor user | in-process runs the same `store::send` with `Request::ChatDelivery` as HTTP, so the same answers and rules; each write has a `change` row with `user = conductor` (in-process) or `shen-yan` (PM token) and `verb = chat_delivery`; a member or the human 403 with the admin words; the conductor writes no token, makes no member; when user `conductor` is absent chat-1's open step adds it (id `conductor`, name `调度器`, kind `system`, no role, one change row `conductor_user` with user `server`), and a second open adds nothing | server/tests/chat.rs::the_conductor_path |
| PC43 | manual fallback with the conductor off: every `pm wake` CHAT and CHAT-UNPLACED line; `pm chat outbox/claim/sent/failed/retry/drop`; a member with no open run and one with an open run; a retired member; nothing lost | each wake line appears when its condition holds and goes when it ends; the PM delivers by hand with `pm resume` (how `wake`), `session` or `manual`, never by SendMessage; pending messages stay visible and are not lost; a retired member is not woken and its deliveries are failed at retirement with `lin-zhou has left` | server/tests/chat.rs::the_pm_delivers_by_hand |
| PC44 | an agent's inbox and brief: 9 unread messages, watched channels, read one, read all, read a reply key, every `pm` answer with its token, `pm brief`, nothing unread, the human's screen read | `inbox` gives 8 whole messages then `… and N more: pm chat read`; only watched channels (open assignments, own directs, followed threads, mentions); nothing marked until `read`; `pm chat read` and `pm chat read m73` mark read and seen and print `marked N` (the reader's unread total before minus after), a reply key moves its root's thread cursor up to it; every answer to a command with a member token carries `chat_unread` and `pm` prints `N new chat messages for you: pm chat read` once (not for `pm chat read`); `pm brief` JSON `chat` and printed `## 聊天` at most 8 lines; nothing when none; reading the screen as human marks no delivery seen | cli/tests/commands.txt |
| PC45 | `pm chat` commands and short channel forms; refusals; `--all`, `--json`; exit codes; `--told-from` on the commands with `--told`; which commands need a token; `pm chat read` with keys and its `marked N`; `pm chat claim` without `--how` | each line of 16.11 as written; short forms relative to the caller (`pm`, a member id, `T1444`, `B313`, `2027-01-02`, `sprint`, `#77`); `list`, `show` and `unread` need no token and read as the human; `inbox`, `read`, `send`, `reply`, `edit`, `withdraw`, `give`, `move`, `settings`, `outbox`, `claim`, `sent`, `failed`, `retry`, `drop` need a member or PM token (without it 401 `NO_USER`); admin commands with a member token 403; refusal exit 1 with the server words; wrong use 2; no answer 3; `--all` leaves nothing out and says no more; `--json` the answer; `--told-from` accepted alone and with `--told`; `pm chat claim <member>` takes no `--how`; `pm chat read` prints `marked N` with and without keys; an unplaced key's refusal shows the words with `pm chat move` | cli/tests/commands.txt |
| PC46 | API shapes and order of checks: channels, channel, messages (after/before/limit/more), thread, unread, inbox, outbox, unplaced; unknown channel by a member without right (404 before 403); private word with a bad version (422 before 409); mirror with a private word (422 before 423); long text in a closed channel (413 before 409); closed channel before too fast (409 before 429); too fast before an unknown mention (429 before 404); permission before words (403 before 422); resolve before permission; read by keys: unplaced 400, keys with another field 400, another's direct 403, missing 404, before the mirror; `GET /api/chat/messages/<key>` of an unplaced message root and of a group/page entry root; `read {thread}` of them; read with `following`/`up_to_chat`/`up_to_entry` and no destination; decide in mirror 423 before the apply checks; `how` on claim ignored; unknown field in settings JSON; head on every answer | the JSON has the fields of 16.10, `head` on each read; cursors and merge order by time, key stable; pages give older ones and `more`; the order is the one of 16.10 (known, prepare, resolve_told, permission, words, files, mirror, checks, apply: text, raw length, state, rate, mentions, normalized length, ask); each pair gives the first refusal of the order and writes nothing; in prepare `GET /api/chat/messages/<key>` of an unplaced message root refuses 400 with the move remedy, of a group/page entry root 400 `{key} is not in a channel.`, and `read {thread}` on them refuses the same, all before permission; read with `following`/`up_to_chat`/`up_to_entry` and no destination refuses 400 in prepare; `read` by keys refuses in prepare (400 unplaced/group entry/with another field/empty, 404 missing key) and in permission (403 another's direct) before the mirror 423; in mirror mode a change of a right actor is 423 before the apply checks (decide on a non-question or an answered ask 423; a member's or PM's decide 403 before the mirror); `how` given to claim, failed, retry or drop is ignored | server/tests/chat.rs::the_addresses_and_the_order |
| PC47 | the permissions table of 16.8 with each actor: human, PM, member, retired, a role without `Comment` (system set), unlinked agent, conductor, server, pool; admin verbs; post; direct; edit; decide; give; settings; outbox; read; `--told-from`; reads | each cell as the table; exact words of 16.8; a member cannot set settings, move, claim or read the outbox; a member token reads no other's direct (403) and the list leaves it out; the human reads every direct; the conductor acts only delivery verbs and reads outbox (in-process) and cannot post; `server` writes only hook rows and notices, not over HTTP; pool nothing; the system set cannot post (generic comment words `system may not comment: ask the PM.`); `chat::may_read` is the one read check | core/tests/chat.rs::the_permissions_of_chat |
| PC48 | privacy: export, export commit, search index, `pm named`, server log, transcript, the spool, backup; private word in a chat message | no chat text, `chat_` table or `m77` key in `.claude/ledger`, the export or its commits; a word only of a chat message is not found by search and not in `pm named`; the server log has no text; no transcript path is read or written by the hook; the spool file is gone after its row; an hourly backup contains the DB with the chat (`VACUUM INTO`) | core/tests/chat.rs::chat_never_leaves_the_database; hooks/pm-chat.test.mjs; server/tests/chat.rs::taking_up_the_mirror_files |
| PC49 | notices table: every verb in it once with the current labels and a task, issue, delivery or sprint; each request not in the table; retry with the same Idempotency-Key; `Block`; a flag with empty `for` | one notice with the exact text of 16.4 in the exact channel(s), author 服务, not unread, one row (retry adds none); a flag with empty `for` has no `（等 …）`; no notice for `Block`, `Join`, `SetReached`, or any other verb not in the table | core/tests/chat.rs::notices_of_changes |
| PC50 | the web channel list: groups, PM direct first, `新私信` and its member menu, unread and `@`, muted dot, closed mark, search, tasks under issue, `?c=`, menu 聊天 with the sibling unread mark, `more.test.tsx:36` updated | the groups and order of 16.12; the PM direct row opens `direct:human:shen-yan`; `新私信` opens the active members from `/api/people` and choosing one goes to `?c=direct:human:<id>` with a computed empty channel ready for its first message; the menu link's accessible name is `聊天` with the mark beside it and `聊天` is the second entry of the menu test; muted: no plain mark, `@n` kept; clicking a row sets `?c=`; `/chat?c=issue:T1444&t=m77` shows channel and thread | web/src/test/chat.test.tsx web/src/test/more.test.tsx |
| PC51 | web message and author: member (team loaded and loading), human, server, unlinked agent, left member; tags; entry `在事项中查看` and sendmessage without it; `<Text>` links to T1444, T1444-1, a path, a commit, a member mention and a role mention; raw HTML and a picture; edited, withdrawn, truncated, hidden; an ask asked, open, answered, withdrawn | member link `/people/<id>` + `RoleBadge` with the role pair of the answer (no workflow lookup, works while `/api/people` loads); 您 bold no badge; 服务 muted no badge; agent plain; entry tags `评论`/`日志`/`报告` with `在事项中查看` only on entries; a sendmessage row tag `私信`, no `在事项中查看`; links as in `Text` (member mention `/people/<id>`, role mention the role page); no HTML run and no picture fetched; marks; ask buttons, recommendation, `等项目经理转给您` when not passed, disabled when answered, chosen option with the decision key, `已撤回`; `decide` sent from the screen; an own chat message carries `version` from the answer for edit and withdraw | web/src/test/chat.test.tsx |
| PC52 | web thread: open by 回复 and by N 条回复, `?t=`, root and replies and entry answers, follow toggle, reply post with `thread`, reply to a reply, close button and Esc, thread-only note, narrow one-pane | thread shows root and replies in order with tags, follow posts `following`, a reply appears with `root`, a reply to a reply in the same root, the thread of a reply key opens its root, closing clears `?t`, Esc closes, the thread-only message stands by the composer, narrow shows one pane with back buttons | web/src/test/chat.test.tsx web/e2e/chat.spec.ts |
| PC53 | web composer: MentionArea and `written()`, Enter/Shift+Enter, disabled states (empty, mirror, thread-only top level, sending), refusal kept in the field, new key per send and same on retry, ask option and words | the same `@` dropdown as comments, ids sent; Enter sends, Shift+Enter adds a line; each disabled state has its true reason (`只接受线程回复：点一条消息的「回复」`, `现在以台账文件为准，切换后可用`); a refusal in `role=alert` with text kept; a new key per send, kept on a repeat; ask sends decide with option or words | web/src/test/chat.test.tsx web/e2e/chat.spec.ts |
| PC54 | web unread and polling: open visible marks read once with both cursors, a new message does not resend the old, hidden tab holds unread until visible, 2 s poll of the open channel and 10 s of list and unread, leaving stops, menu mark, a second tab, mirror mode no read post | one read call per load of new messages when visible, with `up_to_chat`/`up_to_entry`; absent while `document.hidden` until `visibilitychange`; polling intervals and clean stop; menu mark from `unread_total`; a second tab receives; mirror mode sends no read, shows the grey reason; every answer carries `head` so the screen reads `mode` from `unread` too; a failed unread poll keeps the last mark and shows no alert | web/src/test/chat.test.tsx web/e2e/chat.spec.ts |
| PC55 | web accessibility and layout: labels, roles, keyboard, focus, badge names, icons, wrap, light and dark, narrow width | nav 频道; messages `role=log aria-live=polite`; composers named 写消息 and 回复线程; buttons 回复, 发送, 关闭线程, 关注线程; unread `aria-label` and `aria-hidden` in the link name; icons `aria-hidden`; focus outline and wrap as T1429's screens; narrow width no overflow, one pane; light and dark styles read from styles.css | web/src/test/chat.test.tsx web/e2e/chat.spec.ts |
| PC56 | e2e way through on `trial.py`: /chat, #T0001, mirrored comment, post, thread reply, mention, answer an ask, refusal thread-only and too fast, second tab unread, link to the issue, new direct | trial.py serves the sample `/api/chat/*` (channels, channel by id, messages, thread, unread, inbox, outbox, post, decide, give, edit, withdraw, read) with one seed comment, one ask and one thread; the path of 16.12 works in Playwright; the refusal shows in place; the second tab shows the unread mark; the issue link opens /issue/T0001; `edit` and `withdraw` carry `version` | web/e2e/chat.spec.ts |
| PC57 | existing web tests and screens: `more.test.tsx:36`; with T1429 in the tree `sidebar.spec.ts:4,56-57` and `screens.test.tsx:155,161,173`; the `/api/chat/unread` answer in every fetch mock; issue and task page chat link; `tsc` | `more.test.tsx:36` lists the 22 grouped links of 9.12a row 1 (`首页` first, `聊天` second, then the group children through 测试机); `LABELS` (`sidebar.spec.ts:4`) and `MENU_LABELS` (`screens.test.tsx:155`) hold those 22 labels, nav `svg.icon` count 26 (`sidebar.spec.ts:56-57`), `sideLabels()` (`screens.test.tsx:161,173`) lists 27 labels in group order (brand, 首页, 聊天, 工作, its 4 children, 知识, its 3 children, 团队, 成员, 报表, 12 report links: `slice(2, 6)`, `slice(6, 9)`, `[9]`, `slice(10)`) — 9.12a row 15; the fetch mocks of main's `screens.test.tsx:19` and `more.test.tsx:16`, of T1429's `screens.test.tsx`, and `trial.py` answer `/api/chat/unread`; issue and task pages show the `聊天` link to `/chat?c=issue:<id>` or `task:<id>`; vitest and `tsc --noEmit` green; no other screen changed | web/src/test/more.test.tsx web/src/test/screens.test.tsx web/e2e/sidebar.spec.ts web/e2e/write.spec.ts |
| PC58 | hook installation: the script `tools/pm/hooks/pm-chat.mjs` in the repository; the settings entry entered by hand (4.9); `install.sh` makes `~/.cobaltite/pm/chat` 0700 and does not edit `.claude/settings.json`; `install_test.py`; hook off | the script is committed at `tools/pm/hooks/pm-chat.mjs` (not copied by install.sh); the `PostToolUse` entry for `SendMessage` is in the hand-entered block of 16.4, never written by `install.sh` (`install_test.py` asserts `.claude/settings.json` is unchanged); `install.sh` leaves `$home/chat` a directory of mode 0700 (checked by `install_test.py::test_chat_folder`); with the hook off an agent works the same and only the mirror is absent (valid look-alike); the rehearsal unit gets `--chat $home/chat` | tools/pm/install_test.py hooks/pm-chat.test.mjs |
| PC59 | slices and dependencies: chat-1 on main form 5 without any unmerged slice; chat-2 after it with T1429 merged; claims of the code task; section and migration numbers | chat-1 uses only code on main plus its own `core/src/mentions.rs`; it creates the `conductor` user idempotently (same as 17.2); the chat migration is the next free number of the merged tree (`0009` after roles `0006`, files `0007` and notices `0008`; `MIGRATIONS` and `TABLES` literals updated, `TABLES` `[Table; 37]`, `user_version` 9) and every migration file of the tree keeps its number; chat-2 Needs T1429 (delivery 313; its `RoleBadge`, `MemberName`, fold menu) and modifies `web/src/member.tsx`, `web/src/frame.tsx` and the tests named in 16.12; T1429's sections are cited by name because main's 9.13/9.14 are other sections and the merge renumbers; the claims of the code task name `tools/pm/core`, `tools/pm/api`, `tools/pm/server`, `tools/pm/cli`, `tools/pm/hooks`, `tools/pm/install.sh`, `tools/pm/DESIGN.md`, `.claude/skills/pm-service/SKILL.md` for chat-1 and `tools/pm/web`, `tools/pm/web/dev/trial.py` for chat-2 | core/tests/chat.rs::conductor_user_and_old_hello |
| PC60 | valid look-alikes: GET without token; comment and log unchanged and editable at the issue; harness SendMessage without the hook; 4,000 characters; idempotent retry; reply to a reply; `--told` without `--told-from`; notice in a closed channel; PM's `@user`; mirror mode reads; human reading an agent-agent direct with unread 0; a computed empty direct opens with a composer; an old `Hello` without `session`; a mirrored text with `@nobody` | each works as before or as 16 says, refused by nothing new; no valid program of before stops | core/tests/chat.rs::the_rows_look_alike server/tests/chat.rs::who_asks |
| PC61 | channel list and search with 1,000 issues and 2,000 tasks; `q` by id, title and member (assignee); `all=1`; `q` on direct participants | list returns at most 50 issue channels grouped with tasks and `more: true`; q finds by id, title and the name of a member holding an open assignment at a task (or its role label); q filters the direct group by participant id, name or role label; `all=1` lists all open issues up to 50 with `more`; response time below a second in the test data; no message cut | core/tests/chat.rs::channels_and_their_ids |
| PC62 | `ChatSettings` JSON: field absent, `null`, `true`, `false`, `0`, `3`, `-1`; answer values in force after each; both fields changed at once; a channel without a row | absent leaves the stored value (`None`), `null` clears it to the default (`Some(None)`), a value sets it (`Some(Some(v))`); `-1` refused 400 `slow_seconds is a number, 0 or more.`; the answer gives the effective `thread_only: bool` and `slow_seconds: i64` in force; a channel without a row gets one by `chat::ensure` with its fence; no other channel changed | core/tests/chat.rs::chat_settings_absent_null_and_value |
| PC63 | notice inputs and the few refusals beside them: a `Move` with from/to labels; `Start`, `Submit`, `Pass`, `Return`, `Reopen`, `Skip`; a return round and the first line of its points; `Block`; a flag with and without `for`; clock ending and starting sprints; a move through the push task of a delivery | `Done.notices` carried from the handlers of 16.4, `requests::apply` writes them in the same transaction; a return notice has `；第 {round} 轮：{first line, 120 chars}`; `Block` writes none (its log entry is shown in the channel); a flag with empty `for` has no `（等 …）`; `sprint::clock` writes two notices (End, Start) when it ends one day and begins the next; a push through `Move` writes only `交付 {delivery} 推送完成 {commit}` | core/tests/chat.rs::notice_inputs_and_no_notice |
| PC64 | retirement and deliveries: retiring a member with pending and claimed deliveries; a claim, sent, failed, retry or drop that names the retired member; a member retired while a delivery is sent | the retirement change marks pending and claimed deliveries of that member `failed` with `why = 'lin-zhou has left'` in the same transaction and change row (`retire_person`); a later `claim` of the retired member 409 `user_retired`: `lin-zhou is retired.` with nothing written; a already `sent` delivery stays `sent`; no rollback leaves a row `pending` for a retired member | core/tests/chat.rs::retire_and_deliveries |
| PC65 | mentions scanner alone (`core/src/mentions.rs`): strict and loose, all words, boundary cases, code and quotes, unknown, left, unknown item, item target, longest fit, non-ASCII ids, normalization | the scan results and words of PC19 and PC24 for both strictnesses, item target returned without a row, no second `@` scanner in chat; the same function is what comments of a later slice will call | core/tests/mentions.rs::strict_names_and_refusals core/tests/mentions.rs::loose_keeps_unknown |

### 16.15 Slices

| Slice | Content | Usable for | Hours | Needs |
| --- | --- | --- | --- | --- |
| **chat-1** | Tables and migration (next free number); `core/src/mentions.rs` (the scanner); `core/src/chat/` (channels, threads, entry projection, notices with `Done.notices`, mentions and `give`, SendMessage hook intake, delivery/outbox/wake/digest, asks and decisions, `--told-from`, privacy, `chat::ensure_conductor`); `Hello.session`; `SetFields`/`SetFirst`/`SetGoal`/`CancelSprint` `told_from`; API (`api/src/chat.rs`, `server/src/chat.rs`, `--chat`); CLI (`pm chat …`, wake and brief lines, `chat_unread`, `--told-from`); tests core, server, cli, hook, `install_test.py::test_chat_folder`; the three lines in `.claude/skills/pm-service/SKILL.md` | Agents and the PM talk through API and CLI; `SendMessage` visible; the conductor (its own design) can take the outbox; the user may write through the API until chat-2 | 4 to 6 | **none** from unmerged slices: runs on main form 5 (migrations 0003 to 0005); carries its own `mentions.rs`; makes the `conductor` user if absent (17.2); no screen |
| chat-3, chat-4 (16.16) | Few channels and issue/task threads: model, migration 0010, API and CLI (chat-3); the screens changed by 16.16.5 (chat-4) | See 16.16.6 | 6 together | chat-3 none; chat-4 needs chat-3 |
| chat-2 | Screens: `/chat` (channel list, `新私信`, messages, author badges, thread, composer, asks and decisions, unread and polling), menu 聊天 with its mark, the `聊天` link on issue and task pages, `trial.py` sample answers, Vitest and Playwright, the updated tests and fixtures of 16.12 | The user works in the chat window; with the conductor it replaces the PM in VS Code; the COBOL extension stays | 2 to 3 | chat-1; **T1429 merged into main** (delivery 313) for `RoleBadge`, `MemberName` and the fold menu; modifies `member.tsx` (adds optional `name`/`role` props) and `frame.tsx` (menu entry, unread poll) |
| | **Together** | | **6 to 9** (estimate 8) | |

- **Order**: chat-1, then chat-2. The conductor's connection to `outbox`/`claim`/`sent` is in the conductor design; until it is there the manual PM delivers from `pm wake` (16.5), so chat-1 is usable by itself.
- **Not in these slices**: the conductor itself; comment questions of 2a and their `Reply`/`--told-from`; `DecidePage` of 7c; search of the chat and "Named in"; uploads from the chat; login and rights between people; connections to Slack, LINE, Teams or mail (16.1, 16.9). An entry of kind `report` and its `file` are shown when 1g-1 is in the tree (the projection reads the row it has, 16.3); chat-1 does not require it.
- **Migration and section numbers**: the chat migration takes the next free number of the merged tree (16.3). T1429's design sections `The menu folds` and `Role badges beside member names` are cited by name, not by number: main's 9.13 and 9.14 are other sections and the merge of delivery 313 resolves the numbering.
- **Claims**: chat-1 changes `tools/pm/core` (and its migrations), `tools/pm/api`, `tools/pm/server`, `tools/pm/cli`, `tools/pm/hooks`, `tools/pm/install.sh`, `tools/pm/DESIGN.md`, `.claude/skills/pm-service/SKILL.md`; chat-2 changes `tools/pm/web`, `tools/pm/web/dev/trial.py` and `tools/pm/DESIGN.md`. The claims of the issue as written name only `DESIGN.md`, `api` and `web`: the PM adds the rest before the code task is dispatched (PC59).
### 16.16 Few channels, threads for issues and tasks (T1473)

User 2027-01-02: too many channels; tasks are threads as in Mattermost or Teams; keep direct messages but do not put them forward; name a member with `@` in a channel or thread; the public channel is 全员 / the day's sprint, current deliveries stay and history folds. Sections 16.1 to 16.15 stand otherwise; where one of them differs from this section, this section rules. This task has the tool template: no `studies/T1473.md` and no `selfcheck/T1473-points.md` exist. Cases are `PT-001`..`PT-061` in `selfcheck/T1473-cases.tsv`; the matrix is `selfcheck/T1473-matrix.tsv` (219 rows: 189 model, 30 read/today); the rule log is `selfcheck/T1473-logs/rule-against-rows.log`; today's probes are `selfcheck/T1473-logs/today.log`.

#### 16.16.1 Channels, the host of a thread and its announcement

`chat_channel` now has six kinds: **`public`** (new), `sprint`, `delivery`, `issue`, `task`, `direct`. `issue` and `task` stay in the model and in the API as **thread containers**: their rows, messages, entries, notices, fences, read cursors and old settings are kept and used as today, but they are no longer listed as channels.

| Kind | Id | Where it is listed | Notes |
| --- | --- | --- | --- |
| `public` | `public` | `公共` group, pinned first | computed channel with no row until its first write (16.2 fences; `first_chat` = highest chat number in `public` before it, `first_entry` 0); title `全员`; closed false; never thread-only by default; 20 messages a minute, slow 0 |
| `sprint` | `sprint:<day>` | `公共` group right after 全员 for the running sprint (or today's computed channel when no sprint runs); every other sprint day in `archive` | as 16.2 |
| `delivery` | `delivery:<id>` | `delivery` group when `open`; `archive` when `pushed` or `given_up` | as 16.2 |
| `direct` | `direct:a:b` | `direct` group; API unchanged; screen group `私信`, collapsed by default | as 16.2 |
| `issue` | `issue:<issue>` | not listed; the thread of the issue | 16.16.1 to 16.16.2 |
| `task` | `task:<task>` | not listed; its entries, notices and messages show in the thread of its issue, with `item = task` | 16.16.1 |

- `channel_of` accepts `public` (Chan kind `public`, no item, closed false); `chat_channel.kind` accepts it (16.16.3). `channel_of` for `issue:` and `task:` is unchanged.
- **The thread of an issue `I`** is one thread for the issue and all its tasks; its canonical key is `i<I>` (`iT1473`). Its content is, in order:
  1. the **announcement root**: a `chat_message` row kind `notice`, source `server`, user `server`, channel = **host**, text `{I} {title of I}` (fixed when written), referenced by `chat_issue (issue = I, root = number, thread_only, created)`; its view has `key` = `m<root>`, `number` = root, `channel` = host, `item` = `I`, and the thread's `replies`. Without a `chat_issue` row the root is **virtual**: `ChatMessage { key: "i<I>", number: null, entry: null, channel: host, root: null, at, author: Author { kind: "server", id: "server", name: "服务", role: null }, kind: "notice", text: "{I} {present title of I}", source: "server", file: null, to_label: null, edited: null, withdrawn: null, truncated: false, hidden: 0, replies: the thread's, ask: null, answers: null, option: null, told: false, version: 1, item: I }`, where `at` = the `at` of the issue's creation change (`change` with `item = I` and verb `new_issue`; 0 if none). `i<I>` and `m<root>` both name the thread everywhere and resolve to the same thread (the canonical `chat_thread_read.root` is `i<I>`);
  2. all entries of `I` and of every task of `I` (comment, log, report; `item` = the entry's item), keys `e<n>`;
  3. all chat rows whose channel is `issue:<I>` or `task:<t>` for a task t of I (message, sendmessage, decision, notice), keys `m<n>`, `item` = the channel's item (I or t).
  In the issue thread view (`GET /api/chat/messages/i<I>`) every reply carries `channel` = the host channel, `item` = its issue or task id, `root` = its own root key when the row has one (absent otherwise) and `replies` = `Replies::default()` (one level: no thread in a thread); replies are ordered `(at, entry before chat, number)`. The root's `replies` (`count`, `last_at`, `last_author`, `unread`, `following`), its `last_at`, `last_author` and `last_text` (and `ThreadSummary`'s) are computed over 2 and 3 (16.16.2). In any other view that shows a reply of an issue/task channel (inbox, brief, unread), `channel` = the host and `item` is set as well; the stored row's `channel` stays `issue:<I>`/`task:<t>`.
- **Host** (`chat::host_of_issue(tx, issue)`): the oldest **open** delivery carrying I: the one query of `delivery::carrier` (`SELECT d."from" AS delivery FROM issue_link d JOIN item i ON i.id = d."from" WHERE d."to" = ?1 AND i.state = 'open' AND d.kind = 'contains' AND d.planned = 0 AND d.until IS NULL ORDER BY d."from" LIMIT 1`), as `delivery:<B>`; else `public`. `delivery::carrier` gains `ORDER BY d."from" LIMIT 1` and is the one function both `delivery.rs` and `host_of_issue` ask; a link with `planned = 1` or `until IS NOT NULL` carries nothing (live: `B312 -> T1390` has `planned = 1`, so T1390's host is `public`; no open delivery carries an issue with `planned = 0` today).
- **Materialising the root** (`chat::ensure_issue_root(tx, issue)`): exists -> nothing; else ensure the host channel row, insert the root message in the host (number `tx.next_number("chat_message")`, `kind = notice`, `source = server`, `user = server`, `at = tx.now`, text `{I} {title}`; its view carries `item = I`), then insert `chat_issue {issue = I, root, thread_only NULL, created = tx.now}` (FK order). It runs in the same transaction and change as the first write that touches the thread: `before_entry` of I or a task (`requests::entry`), `chat::write_notice` for a channel `issue:`/`task:`, a post to `issue:<I>`, `task:<t>` or thread `i<I>`, a reply to an entry of I or a task, and `chat_settings` on `issue:`/`task:`. A read (`chat::read`), any GET, `threads_answer`, `messages_answer` and `thread_answer` never materialise.
- **Rehome** (`chat::rehome_issue(tx, issue)`): called in `requests::apply` after the notices of `AddToDelivery` and `TakeOutOfDelivery` only. If `chat_issue` exists and `root.channel != host_of_issue`, ensure the new host row and update the root message's `channel` in the same change (`change.fields` records it). On `PushDelivery`/`GiveUpDelivery` nothing moves: the thread stays in the delivery channel, which is now in `archive`. Without a root nothing moves; a later materialisation uses the host of that time.
- **No old row is moved by the migration** (16.16.3): old issue/task rows and entries are exactly points 2 and 3 of a virtual thread. Old `chat_channel` columns of kind `issue`/`task` stay as data and are **ignored** by the thread rules: `chat_channel.thread_only` and `chat_channel.slow_seconds` are not read (thread-only is 16.16.2's per-thread rule; posts in issue/task channels and their threads take the `issue`/`task` limits: 20 a minute, slow 0); `chat_read.muted` on issue/task channels is not read (thread mute is only `chat_thread_read (root = i<I>).muted`); old `chat_read.last_chat`/`last_entry` and `chat_channel.first_chat`/`first_entry` stay as cursors and drive unread until the thread is read (16.16.2). Migration 0010 changes no row, so such values stay in the table and are ignored as said (the live copy has 0 such rows; a table with `thread_only = 1`, `slow_seconds = 5`, `chat_read.muted = 1` behaves the same and keeps its values, PT-054).
- A task has no thread of its own: `task:<t>` and its entries/chat rows resolve to the thread of the issue (`item.parent`).

#### 16.16.2 Unread, mentions, mute, thread-only, reads and threads of mine

- **Unread of an issue thread** (`chat::issue_thread_unread(tx, reader, issue, now)`): over the channels `issue:<I>` and every `task:<t>` of I **that the reader watches** (the human: every such channel that has a `chat_channel` row; a member token: those in `watched_ids` below; the PM is a member token). A channel without a `chat_channel` row contributes 0 (as 16.2). In a channel c with a row, `C_c = max(chat_read(c, reader).last_chat or first_chat(c), chat_thread_read(i<I, reader).last_chat)` and `E_c = max(chat_read(c, reader).last_entry or first_entry(c), chat_thread_read(i<I, reader).last_entry)`; every chat row of c (kind `message`, `sendmessage` or `decision`, `withdrawn IS NULL`, author not the reader; for the PM in a non-direct channel only one with a delivery to it, 16.5) with `number > C_c` counts, and every entry of c's item (kind `comment` or `report`, `withdrawn IS NULL`, author not the reader; never for the PM in a non-direct channel, 16.2) with `number > E_c` counts. A reply row (`root` or `entry` set) in an issue/task channel counts by that thread cursor, never by a per-`m<n>`/`e<n>` cursor, and an entry with `answers` counts by `E_c`. `mentions_unread` is the count of `chat_mention` rows of the chat messages of those channels with `given_to = reader`, `read_at IS NULL` and not withdrawn. `chat_read.muted` on an issue/task channel is not read (16.16.1). Thread mute is `chat_thread_read (root = i<I>, user = reader).muted = 1`: unread becomes 0, mentions stay (`@n`). `unread_for` is split into `chat::channel_unread_of` (unread per 16.2 before `chat_read.muted`, used by the thread sum) and its muted view used by real channels.
- **Watched set** (`chat::watched_ids(tx, reader)` in `read.rs`, one function for `unread_total_`, `unread_view`, `inbox_view` and `read_change` `{}`; `write.rs::watched_ids_of` is deleted): open assignments on a task (the task channel and its parent issue), own direct rows, channels of messages naming the reader, deliveries to the PM, and followed threads: for `m<n>`/`e<n>` as 16.2; for a `chat_thread_read` row `root = i<I>, following = 1`, every `chat_channel` row `issue:<I>` and `task:<t>` of a task of I. A followed issue thread without any `chat_channel` row is in no watched set but is still a candidate of threads-of-mine and is cleared by `read {}` through its `chat_thread_read` row.
- **`unread_total`** = the rule of 16.2 over the real channels (`public`, `sprint:*`, `delivery:*`, `direct:*`) plus each issue thread once: over the ids of the reader's watched set (all visible channels for the human), an `issue:<I>` or `task:<t>` id is replaced by its issue thread, counted once by `issue_thread_unread` (unmuted unread; when muted its mentions) and its other channel ids are skipped; a real channel counts as 16.2 (unmuted unread; when muted its mentions). Replies inside message threads of real channels stay inside their channel's unread as today. Nothing is counted twice.
- **`UnreadAnswer`**: `channels` lists real channels only; new `threads: [{ root: "i<issue>", title, unread, mentions_unread, muted }]` lists the issue threads the reader watches with unread or mentions (human: every issue thread); `title` = `"{I} {title of I}"`; `total` and `mentions` as above.
- **Mute of a thread**: `POST /api/chat/read {thread: <key>, muted}` sets `chat_thread_read.muted` of the canonical key (issue thread `i<I>`; message thread `m<n>`/`e<n>`); absent leaves it. `chat_thread_read` gains column `muted` (16.16.3).
- **Thread-only per thread**: `chat_issue.thread_only` null means the default: true when the issue's item state is `done` or `dropped`, else false (a task's state does not count: a done task of an open issue still takes top-level posts); true/false overrides. `chat_channel.thread_only` of issue/task rows is ignored (16.16.1). A **top-level** post to the thread's legacy id (`POST /api/chat/messages {channel: "issue:<I>"}` or `{channel: "task:<t>"}`) is refused 409 `thread_only`: `#{asked id} takes replies in threads only: give the thread of a message you answer.` when the issue thread is thread-only (asked id = `issue:T…` or `task:T…-1`); a reply (`thread` = `i<I>`, `m<root>`, `e<n>`, a reply key) is always accepted. `POST /api/chat/channels/issue:<I>/settings` and `task:<t>/settings` take `thread_only` (absent leaves, null returns to default, bool sets `chat_issue.thread_only`, materialising the root); `slow_seconds` present refuses 400 `bad_request`: `slow_seconds is of a channel.` (omit it; the remedy); the answer is `{channel: asked id, thread_only: <effective bool>, slow_seconds: 0, change}`. Real channels (including `public` and `direct`) keep the settings of 16.6/16.10 unchanged (a direct channel is never thread-only).
- **Read** (`chat::read`): a thread key resolves to its canonical root: `i<I>`; `m<n>` of the issue root or of any row in an issue/task channel -> `i<I>`; `e<n>` of an issue/task entry -> `i<I>`; a real-channel message root or reply -> its root (`m<n>`/`e<n>` as today); an entry of a delivery or sprint keeps its entry root. A read of an issue thread writes no `chat_channel` row: a thread of an untouched issue writes only `chat_thread_read`; `chat_read` rows are written only for channels of I that already have a `chat_channel` row. The answer's `thread` is the canonical root key.
  - `{thread, following?, muted?}`: for an issue thread, set `chat_read` (`last_chat` = latest chat number of that channel, `last_entry` = latest entry number of its item) of every existing `chat_channel` row of `issue:<I>` and `task:<t>`; upsert `chat_thread_read (root = i<I>)` with `last_chat` = the latest chat number in the thread (the announcement root when materialised, and the chat rows of issue/task channels), `last_entry` = latest entry number of I and its tasks, `following` and `muted` when given; mark the reader's `chat_mention` rows of the thread's chat messages `read_at = now`; set the reader's `sent` deliveries of those messages `seen`. Real-channel threads keep 16.2. `up_to_chat` or `up_to_entry` with a thread -> 400 `A thread read knows only following and muted.`; `muted` alone with `{}` -> 400 `Muting needs a channel or a thread.`; `following` alone with `{}` stays `Following is of a thread.`.
  - `{channel}` whose id is `issue:<I>` or `task:<t>`: the same as the issue thread read (whole thread), writing `chat_thread_read (root = i<I>)` and `chat_read` of existing rows only; `up_to_chat`/`up_to_entry` cap each channel's cursor and the thread cursors at the given number as a channel read caps (`last_chat = min(latest, up_to_chat)`, `last_entry = min(latest, up_to_entry)`); `following` stays 400 `Following is of a thread.`; `muted` sets the thread's muted.
  - `{keys}`: `i<I>` = whole issue thread read; `m<n>` in an issue/task channel or the issue root = each existing channel of I `last_chat = max(current, min(latest of that channel, n))`, `chat_thread_read(root = i<I>).last_chat = max(current, n)`, mentions and sent deliveries up to n; `e<n>` of an issue or task = each existing channel of I `last_entry = max(current, min(latest entry of its item, n))`, `chat_thread_read.last_entry = max(current, n)`, mentions and sent up to n; real-channel top-level message, real-channel reply and delivery/sprint entry keep 16.2; a message with `channel IS NULL` stays 400 `{key} is not in a channel: pm chat move {key} <channel> first.`; a missing key 404 `There is no message {key}.`.
  - `{}` (all): over one `watched_ids`: real watched channels as 16.2 (ensure and cursor each), watched issue/task channel ids through their issue thread (existing rows' `chat_read` to latest and `chat_thread_read` `i<I>` to the thread's latest; no `chat_channel` row is made), and every followed thread in `chat_thread_read` (`following = 1`) — the loop resolves each root with the thread-key resolver, not `parse_key`: `m<n>`/`e<n>` as 16.2 and `i<I>` by the issue thread read (so a followed issue thread is cleared even with no `chat_channel` row); then all the reader's `sent` deliveries `seen` and all its `chat_mention` rows `read_at = now`. Answer `unread` and `marked` as 16.2. Reading an issue thread leaves it at unread 0.
- **Wake line for the user's messages** (`chat::human_unheard`, 16.5, 16.11): human messages in issue/task channels are grouped by issue thread `i<I>` across all its channels; one is heard when the PM wrote a message after it in any channel of that issue thread (same root key where the human message is a reply to a real-channel root), or a PM change touches the issue or one of its tasks, or a change carries `told_from` of the message. The tuple is `(i<I>, I, count, first line of newest, oldest at)` and the wake line prints `CHAT {count} from the user in #{I}: {first}; pm chat show i<I>`. Real-channel messages keep today's grouping and line (`CHAT {count} from the user in #{display}: {first}; pm chat show {channel}`).
- **Replies and last message**: `chat::replies_view(tx, reader, root_key, chan, now)` (`read.rs:455-513`) returns the issue thread's `replies` when `root_key` names the issue's announcement root (`i<I>`, or `m<n>` where `chat_issue.root = n`): `count`, `last_at`, `last_author` over 16.16.1 points 2 and 3, `unread` by `issue_thread_unread`, `following` from `chat_thread_read (i<I>)`; other roots keep `WHERE root = n` / `entry = n` + `answers = n` as today. `view_chat_row` shows an announcement root in its host channel with that `replies`. `chat::latest_of(tx, chan)` (`read.rs:365-390`) returns the newest **thread reply** for an `issue:`/`task:` channel view: entries of I and its tasks and chat rows of issue/task channels, ordered `(at, entry before chat, number)`, the announcement root excluded; a real channel keeps 16.2's newest top-level message/entry.
- **Threads-of-mine**: `GET /api/chat/threads?all=1` -> `ThreadsAnswer { head, more, threads: [ThreadSummary] }` (16.16.4). **Candidates**: (a) every issue thread I that has a `chat_issue` row, or an `issue:<I>`/`task:<t>` `chat_channel` row, or a `chat_thread_read` row `root = i<I>` (of any reader), or an open assignment (`assignment.until IS NULL`) on a task of I; (b) every message-root thread `m<n>` of a real non-direct channel (`public`, `sprint`, `delivery`) that has a reply (`root = n`) or a `chat_thread_read` row `root = m<n>` with `following = 1`. Entry-root threads (`e<n>`, answer chains of delivery/sprint entries) are not candidates: they stay answer chains shown in their channel as today and open by `pm chat show e<n>`; directs stay in `direct`. Without `all=1`: only the reader's threads: follows, named in, wrote (an entry of I or its tasks, the root, or a chat row of issue/task channels), holds an open assignment on I or a task of I, or unread or mentions > 0; with `all=1`: every candidate. Order: mentions_unread > 0, then unread > 0, then `last_at` descending (None last), then root key; at most 50, `more: true` when others stand. A message-root thread's `unread` is the unread of its replies for the reader by 16.2 against `m<n>`; an issue thread's is the rule above.
- **Channels list** (`GET /api/chat/channels`): `ChannelsAnswer { head, me, unread_total, more, public, delivery, archive, direct, threads }`; `sprint` and `issues` fields go. `public` = `[public, sprint:<day>]` where `<day>` is the running sprint's day, or today when no sprint runs (both `pinned: true`); `delivery` = open deliveries by id ascending; `archive` = all pushed/given_up deliveries and all other sprint days, sorted by `(day, id)` descending where a sprint day is its `YYYY-MM-DD` and a delivery's day is `sprint::day_of(delivery.pushed)` when pushed, else `sprint::day_of(wake::set_at(item, "state"))` for given_up, else `"0000-00-00"`; `direct` as 16.2; `threads`: with `q` the matching issue threads over all issues (id, title, open-assignment member id/name/role label; direct group filtered as 16.2), with `all=1` and empty `q` every open issue thread (state not `done`/`dropped`) in the order of threads-of-mine, cap 50 with `more` (true when more than 50 open issue threads stand), otherwise `[]`. Issue and task channels are not listed; a member token sees every non-direct channel and only its own direct rows; the human sees all. Every answer carries `head`.

#### 16.16.3 Tables and migration 0010

`core/migrations/0010.sql` is the next free number on the merged tree (`schema::MIGRATIONS` `[&str; 8]`, `user_version` 10; `schema::TABLES` `[Table; 38]` adding `table("chat_issue", &["issue"], None)`; `core/tests/ledger.rs` `NO_WORK` `[(&str, &str); 16]` naming `chat_issue` with the chat's reason `the chat lives in the database only`). It creates no row and changes no row (a replay of the history gives the same rows):

```sql
PRAGMA legacy_alter_table = ON;
ALTER TABLE chat_channel RENAME TO chat_channel_old;
CREATE TABLE chat_channel (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL CHECK (kind IN ('sprint', 'issue', 'task', 'delivery', 'direct', 'public')),
  a TEXT NOT NULL DEFAULT '',
  b TEXT NOT NULL DEFAULT '',
  created INTEGER NOT NULL,
  first_chat INTEGER NOT NULL DEFAULT 0,
  first_entry INTEGER NOT NULL DEFAULT 0,
  thread_only INTEGER CHECK (thread_only IN (0, 1)),
  slow_seconds INTEGER CHECK (slow_seconds IS NULL OR slow_seconds >= 0),
  CHECK (kind <> 'direct' OR (a <> '' AND b <> '' AND a < b)),
  CHECK (kind = 'direct' OR (a = '' AND b = ''))
) STRICT;
INSERT INTO chat_channel (id, kind, a, b, created, first_chat, first_entry, thread_only, slow_seconds)
  SELECT id, kind, a, b, created, first_chat, first_entry, thread_only, slow_seconds FROM chat_channel_old;
DROP TABLE chat_channel_old;
PRAGMA legacy_alter_table = OFF;
CREATE TABLE chat_issue (
  issue TEXT PRIMARY KEY REFERENCES item (id),
  root INTEGER NOT NULL UNIQUE REFERENCES chat_message (number),
  thread_only INTEGER CHECK (thread_only IN (0, 1)),
  created INTEGER NOT NULL
) STRICT;
ALTER TABLE chat_thread_read ADD COLUMN muted INTEGER NOT NULL DEFAULT 0 CHECK (muted IN (0, 1));
```

- `legacy_alter_table = ON` keeps the `REFERENCES chat_channel (id)` clauses of `chat_message`, `chat_read` and `chat_delivery` pointing at the new `chat_channel`; `migrate_with` disables foreign keys around the batch. The SQL keeps every `chat_channel` row and its columns; `chat_issue` starts empty; old `chat_thread_read` rows get `muted = 0`. Run on a copy of the live form-9 database inside one transaction, as `migrate_with` does (`selfcheck/T1473-logs/today.log`): all 54 rows kept (delivery 1, direct 3, issue 14, sprint 1, task 35), `chat_message` 251, `chat_read` 99 and `chat_delivery` 3 unchanged, `chat_channel` columns kept, `chat_thread_read` gains `muted` (0), `chat_issue` exists empty, `pragma_foreign_key_check` has 0 rows; rolled back, the copy stays form 9. The migration test covers the SQL in memory with legacy values `thread_only = 1`, `slow_seconds = 5` and `chat_read.muted = 1` kept as data (`core/tests/chat.rs::the_0010_migration_keeps_channels`, PT-031, PT-054).
- `chat_issue` is recorded through `Tx` in the `change` row of the change that materialises the root (root insert, host channel ensure and `chat_issue` insert in that one change), so `history::replay` and `TABLES` cover it; `ledger::side::TABLES` (the export) is not changed.

#### 16.16.4 API

```
ChatChannel { .. 16.10 fields .., pinned: bool, root: Option<String>, host: Option<String>, thread_item: Option<String> }
ChatMessage { .. 16.10 fields .., item: Option<String> }
ChannelsAnswer { head, me, unread_total, more, public: [ChatChannel], delivery: [ChatChannel], archive: [ChatChannel], direct: [ChatChannel], threads: [ThreadSummary] }
ThreadSummary { root: ChatMessage, channel: String, channel_title: String, item: Option<String>, title: String, unread: i64, mentions_unread: i64, following: bool, muted: bool, last_at: Option<i64>, last_author: Option<Author>, last_text: Option<String> }
ThreadsAnswer { head, more, threads: [ThreadSummary] }
UnreadThread { root: String, title: String, unread: i64, mentions_unread: i64, muted: bool }
UnreadAnswer { head, total, mentions, channels: [UnreadChannel], threads: [UnreadThread] }
```

`IssueChannel` and the `sprint`/`issues` fields of `ChannelsAnswer` go; `ChatMessage.item` is the issue or task id of an entry mirror, a root, or a channel row shown in a thread (absent for real-channel rows). `ThreadSummary`: for an issue thread, `root` = the root of 16.16.1 (virtual or materialised) with `replies` = the thread's, `channel` = the host id, `channel_title` = the host channel's title (16.2), `item` = `I`, `title` = `"{I} {title of I}"`, `unread`/`mentions_unread`/`following`/`muted` per 16.16.2, `last_at`/`last_author`/`last_text` from the newest reply of 16.16.1 points 2 and 3 (entries and chat rows; `last_text` = `first_120`), all `None` when there is no reply; for a message-root thread (`m<n>` of a real non-direct channel), `root` = that message view, `channel` = its channel id, `channel_title` = that channel's title, `item` = `None`, `title` = `first_120(root.text)`, `unread` = the unread of its replies by 16.2 against `m<n>`, `mentions_unread` = unread mentions of its replies, `following`/`muted` from `chat_thread_read (root = m<n>)`, `last_*` from the newest reply (`root = n`) or `None`. `UnreadThread.title` = `"{I} {title of I}"`. `ChatChannel.thread_only`/`muted` on an issue/task view are the thread's effective values (16.16.1): `chat_channel.thread_only` and `chat_read.muted` of old issue/task rows are not reported. `ThreadSummary`, `ThreadsAnswer` and `UnreadThread` are added to `write_types!` of `api/src/chat.rs` (`IssueChannel` removed), and `web/src/api/types.ts` is regenerated by the ts-rs test of `cargo test -p pm-api`; `web/src/api/chat.ts` gains `threads(all?: boolean)` (GET `/api/chat/threads`) and its channel/message/settings answer types follow this section.

- `GET /api/chat/channels/{id}`: real channels as 16.10 plus `pinned`; `pinned` true only for `public` and the sprint row of the `public` group. `issue:<I>` and `task:<t>` return the thread's channel view: `pinned: false`, `root` = `m<root>` or `i<I>`, `host` = host id, `thread_item` = `<I>`, `item` = asked item, `kind`/`title` of the asked id, `unread`/`mentions_unread`/`muted` = issue thread aggregate (16.16.2), `thread_only` = effective, `closed`, `state`, `state_label`, `last` = newest thread reply (`latest_of`, 16.16.2; `None` when no reply).
- `GET /api/chat/messages/{key}`: keys `i<I>`, `m<n>`, `e<n>` and reply keys as 16.16.2; an issue thread returns the root (materialised or virtual, `item = I`, `replies` = the thread's) and all replies of 16.16.1 (`channel` = the host channel view, `item` = its issue or task id, `replies` = default) with `cursor {chat: max chat number in the thread incl. root, entry: max entry number}`; `channel` is the host channel view; unknown `i<T9999>` 404 `There is no message iT9999.`; a group/page entry stays 400 `{key} is not in a channel.`. `GET /api/chat/channels/issue:<I>/messages` and `task:<t>/messages` keep the old channel timeline of 16.2 and are not used by the new screen.
- `GET /api/chat/threads?all=1`: `ThreadsAnswer` (16.16.2); new route in `server/src/chat.rs` beside `/chat/channels`.
- `GET /api/chat/inbox` and `/api/brief` chat messages: given by `inbox_view` and `brief_chat`; a message or entry mirror of an issue/task channel carries `channel` = the issue thread's host id and `item` = its issue or task id (16.16.1); `root` is the row's own root key when it has one.
- `POST /api/chat/messages`: destinations per 16.16.2; response 201 `{ number, key: "m<n>", channel, thread?, at, change }` where `channel` is the **host** for an issue/task destination and the asked channel otherwise, `thread` is the canonical root key (`i<I>` for an issue thread, `m<r>`/`e<n>` for a real thread; absent for a top-level real-channel message); the stored row's `channel` stays `issue:<I>`/`task:<t>` (or the real channel). Rate kind for issue/task/thread posts is 20 a minute, slow 0; `Comment` and `chat::may` unchanged; reads check `chat::may_read` on the host.
- `chat_move`: a target `issue:`/`task:` is refused in prepare (before permission) 400 `bad_request`: `#{id} is a thread: move a mirror to a channel.` (remedy `pm chat move m77 public`).
- `chat_settings`: on `issue:`/`task:` `slow_seconds` present is refused in apply (where 16.10 checks settings) 400 `bad_request`: `slow_seconds is of a channel.`; without it the thread's `thread_only` is set as 16.16.2 says and the answer is `{channel: asked id, thread_only: <effective bool>, slow_seconds: 0, change}`. On real channels, `public` included, the answer keeps 16.10's `{channel, thread_only, slow_seconds, change}`; `public` defaults `thread_only = false`, `slow_seconds = 0`.
- New and changed words: `A thread read knows only following and muted.` (replaces `A thread read knows only following.`), `Muting needs a channel or a thread.` (replaces `Muting needs a channel.`), `#{id} is a thread: move a mirror to a channel.`, `slow_seconds is of a channel.`, `There is no message iT9999.`; all other words of 16.10 stand, including `#{id} takes replies in threads only: give the thread of a message you answer.` for a thread-only issue/task thread. The order of checks is 16.10's: prepare (new keys/destinations, move's thread target) before permission, settings' slow value in apply.

#### 16.16.5 Command line and screens

- **Channel shorts** (`normalize_channel`): `public` or `全员` -> `public`; `T1444`, `T1444-1` stay `issue:T1444`/`task:T1444-1`; `iT1444` is a thread key.
- `pm chat list`: groups `公共` (`public`, then the running/today sprint channel), `交付` (open deliveries), `归档` (closed deliveries and other sprint days), `私信` (direct rows, PM direct first for the human); no `事项` group and no task rows; lines as 16.11.
- `pm chat threads [--all]` (no token): `GET /api/chat/threads`, one line a thread: `iT1473  T1473 title  #public  unread 2 @1  15:02 林舟: …` (root key, title, channel, marks, last reply), at most 40 lines.
- `pm chat show <channel|key>`: accepts `iT1473`, `m<n>`, `e<n>`, `T1473`/`T1473-1` (thread of the issue), and channels; `--thread`, `--all` as 16.11.
- `pm chat send <channel|T1444> "<text>"`: a `T…`/`T…-k` short sends `{thread: "iT<issue>", text}` (a reply; accepted on a closed issue) and prints `m77 #<host> thread iT1473` (the answer's `thread` = canonical key `iT1473`); real channel shorts (`public`/`全员`, `B313`, sprint day, direct, member/pm) stay as 16.11 and print `m77 #<channel>`. `pm chat reply <key>` accepts the same keys.
- `pm chat unread`: prints `unread N, mentions M`, then real channel lines, then issue thread lines `iT1473  T1473 title  unread 2 @1` from `UnreadAnswer.threads`.
- `pm chat inbox` and `pm brief`: messages of issue/task channels and their entries carry `channel` = the host id and `item`; the lines print `#<host>` (and the entry's item, as 16.11 shows the channel), and `pm chat show iT1473` opens the thread; `pm brief`'s `chat_unread` is the new `unread_total`.
- `pm chat settings <channel|T1444> --thread-only on|off|default [--slow …]`: `T…` resolves to `issue:`/`task:`; `--slow` with it is refused with the server words, exit 1.
- `pm chat read` keys accept `iT1473`; `pm chat inbox` and `pm brief` use the extended watched set; every token answer still carries `chat_unread` (the new total). `.claude/skills/pm-service/SKILL.md` lines change to say: few channels (`public` 全员, the day's sprint, deliveries until pushed, directs kept aside), an issue and its tasks are one thread `iT1473` (`pm chat threads`, `pm chat show T1473`, `pm chat send T1473 "…"`), name a member with `@id` in a channel or thread as the default way to reach someone, direct channels remain for a two-person talk.
- **Web `web/src/chat.tsx`**: left list: search; `我的线程` at top (`?view=threads` shows the Threads-of-mine list in the middle; click opens `/chat?c=<channel>&t=<root>` or `?c=issue:<item>`); `公共` group with `全员` pinned first and the running/today sprint row; `交付` open deliveries; `归档（N）` collapsed by default (`aria-expanded="false"`) opening to archive channels; `私信（N）` collapsed by default opening to direct rows and the `＋ 新私信` menu; no `事项` group or tasks. Channel messages show announcement roots (kind notice, `item` set) with tag `事项`; `N 条回复`/`回复` opens the issue thread. **Issue/task thread view**: `/chat?c=issue:T1444` (the existing link `issue.tsx:90`) and `?c=task:T1444-1` (`issue.tsx:209`) fetch `GET /api/chat/channels/<id>` and then `GET /api/chat/messages/<root>`, show the thread in the middle pane with the root and replies (task replies tagged `T1444-1 · 评论`, `在事项中查看` by `item` to `/task/T1444-1` or `/issue/T1444`), composer posts `{thread: root}` (`回复线程，@ 提到成员`), follow and mute toggles (`关注线程`/`取消关注`, `静音线程`/`取消静音` via `read {thread, following/muted}`), opening visible sends `read {thread: root}` once, header links to the issue/task and offers only `仅线程回复` for a thread; `/chat?c=<host>&t=<root>` stays the channel with the thread pane. `q` results from `/api/chat/channels?q=` show as thread results in the `我的线程` view, with `all=1` for more. `trial.py` serves the new shape, `/api/chat/threads`, `/api/chat/messages/iT0000` and an announcement root with a task reply; `more.test.tsx`, `screens.test.tsx`, `e2e/chat.spec.ts` fixtures follow. Accessibility as 16.12; new buttons are named `我的线程`, `归档（N）`, `私信（N）`, `静音线程`, `取消静音`.

#### 16.16.6 Tests, cases and slices

New and changed tests: `core/tests/chat.rs` `public_and_archive_channels`, `issue_threads_are_attached_to_announcements`, `issue_thread_replies_gather_entries_and_task_messages`, `issue_thread_unread_mentions_mute_and_thread_only`, `threads_of_mine`, `moving_a_mirror_to_a_thread_is_refused`, `the_0010_migration_keeps_channels`; updated `channels_and_their_ids`, `channels_start_at_a_fence`, `threads_and_their_roots`, `unread_and_read`, `notices_of_changes`, `thread_only_channels`, `the_permissions_of_chat`, `the_tables_and_their_migration` (form 10, eight `chat_%` tables with `chat_issue`, columns of `chat_thread_read` with `muted`, `TABLES` 38), `conductor_user_and_old_hello` (form 10), `the_channel_list_orders_filters_and_caps` (`public`/`delivery`/`archive`/`direct`/`threads` groups, no `sprint`/`issues` fields); `core/tests/notices.rs` `sn_117_migration_and_counts` (user_version 10, `TABLES.len()` 38); `core/tests/ledger.rs` `every_column_comes_back_from_the_files` (`NO_WORK` 16, eight chat tables with `chat_issue`); `server/tests/chat.rs` `the_addresses_and_the_order`; `cli/tests/commands.txt`; `api/src/chat.rs` `write_types!` with `ThreadSummary`, `ThreadsAnswer`, `UnreadThread` (`IssueChannel` removed); `web/src/api/chat.ts`, `web/src/test/chat.test.tsx`, `web/src/test/more.test.tsx`, `web/src/test/screens.test.tsx`, `web/e2e/chat.spec.ts`, `web/dev/trial.py`. Cases `PT-001`..`PT-061` stand in `selfcheck/T1473-cases.tsv`; every row of `selfcheck/T1473-matrix.tsv` names its case and was tried in `selfcheck/T1473-logs/rule-against-rows.log` (counts in `T1473-design.md`: matrix rows = PASS + READ, cases counted apart).

| Slice | Content | Usable for | Hours | Needs |
| --- | --- | --- | --- | --- |
| **chat-3** | Migration 0010 and schema counts; `public` kind; issue thread model (host, materialise, rehome, thread view gathering, threads-of-mine, unread/mute/thread-only/read/keys, post destinations, move and settings refusals, notices, `before_entry`); API types, `GET /api/chat/threads`, answer shapes; CLI `threads`, groups, shorts, output lines; skill lines; core, server and cli tests | Agents and the PM see few channels and issue/task threads through API and CLI | 4 | none on main after chat-2 (form 9 to 10) |
| **chat-4** | Web: left list groups and folds, `我的线程`, issue/task thread view, announcement roots and task tags, composer, fixtures, `trial.py`, Vitest and Playwright | The user works in the few channels and follows issue threads | 2 | chat-3 |
| | **Together** | | **6** | |

- Claims: chat-3 changes `tools/pm/core`, `tools/pm/api`, `tools/pm/server`, `tools/pm/cli`, `tools/pm/DESIGN.md` and `.claude/skills/pm-service/SKILL.md`; chat-4 changes `tools/pm/web` and `tools/pm/DESIGN.md`. The issue docs and tests are updated in the same commit as their code.

## 17. Conductor: the service dispatches the agents

The PM service can run the specialist agents itself: as headless Claude Code sessions (`claude -p`, the CLI form of the Claude
Agent SDK), started and resumed by `pm-server` from the service's own state, so that the PM session only wakes for judgment
(waivers, priorities, splitting, returns with cause) and to talk with the user (in the chat of 16). Off by default
(`tools/pm/conductor.toml`: `enabled = false`): then everything of 1 to 16 works as today, the manual PM session dispatches with
the Agent tool. When it is on, the conductor is a part of `pm-server`'s round (15 s), not a second process; it acts as the service
user `conductor` through the same requests, history and rules as every other client. The study, the documentation read
(2027-01-02, Claude Code 2.1.358) and the measurements are in `studies/T1443.md`.

### 17.1 Parts and process

| Part | What it is |
| --- | --- |
| Conductor | A part of the service (`core/src/conductor/` and a call from the server's 15 s loop), no thread of its own: each round reads the state, takes endings, and does what 17.4 says; two rounds never overlap |
| Invocation | One run of `claude -p` as a child process of `pm-server`, one message to one agent; its stdout/stderr go to files, its prompt is a file, no terminal, no tmux |
| Session | One Claude Code conversation (`--session-id` at its first invocation, `--resume` at the later ones): one per open run of a specialist, one for the PM; a new run gets a new session (2.3: "a new run has no memory") |
| Children after a restart | `pm-server.service` gets `KillMode=process`, so a restart of the service (install, crash) does not kill running agents; the new conductor adopts them by pid and output file (17.5) |
| Identity | The service user `conductor` (17.2), no token, no HTTP: in-process it sends the same `Request`s as a client, as `Actor { user: "conductor", run: None }` |
| Config | `tools/pm/conductor.toml` and `tools/pm/conductor/settings.json`, both read from `main` like `machines.toml` (`load.rs`): at start and after `main` changes, in the next round; never restarted for it; the settings file is written to `~/.cobaltite/pm/conductor/settings.json` (0600) so that a dirty or other-branch main checkout cannot change the rules (17.5, 17.6) |
| Audit | `conductor_session` (one row for each invocation attempt, with model and claude_code_version from init), `conductor_note` (what the conductor asks of the PM, and the PM's `new_run` order carried out); in `pm.db` and its history, not exported (17.3) |

Ruled out: a Node sidecar with `@anthropic-ai/claude-agent-sdk` (a second process, credential and route set for what the service
does itself; the SDK names the CLI subprocess as its form for other languages; 16.5 and 16.8 already place the conductor
in-process); streaming input (`--input-format stream-json`: queues, interrupts and a result for each turn; single-shot `-p` with
`--resume` has the same semantics as a run that stays open); `claude --bg` (refused with `-p`, another supervisor, workspace
trust); `--bypassPermissions` (grants full system access and subagents inherit it; auto mode is the guardrail the PM session has
today); SDK hook callbacks or in-process MCP tools (only in the packages; the project's shell hooks and the `pm` CLI stay).

### 17.2 Who the conductor is

- **A system user**, `id = "conductor"`, `name = "调度器"`, `kind = "system"`, no role, made by one function at the open of a
  database (in `set_up` for an empty one, an ensure step for an existing one) with one history row (user `server`, verb
  `conductor_user`). Not a member: in no people list, not in `pm team`, `@调度器` names nobody, `people.toml` ignores it, no
  dispatch, no token. A second open adds nothing; replay from an empty database gives the same row.
- **Its permission set** `[set.conductor]` in `roles.toml`: `all = ["assign", "comment", "machines"]`. `permissions::set_of`
  names the set `conductor` for that system user (kind system, id conductor; today it returns the kind `system`, so `set_of`
  gains that case). It may dispatch, open and link runs, comment, and take up and answer machine problems; chat is decided by
  `chat::may` (16.8) only, exactly as that table's column "Conductor (in-process)" gives it: read `outbox` (in-process only),
  and `claim`, `sent`, `failed`, `retry`, `drop` (`Request::ChatDelivery`, 16.10). No other chat action: no `move` (an unplaced
  mirror is the PM's, 16.10, 17.8), no read of channels, messages, thread, `unplaced`, `inbox` or `unread`, no post, edit,
  withdraw, decide, give or settings, no `--told-from`. There is no `Permission::chat_delivery` and no new Permission. The
  other permissions are refused with the words of today: `permissions.rs:13-31` has fifteen, the set holds three (`assign`,
  `comment`, `machines`), and the other twelve are refused: `create`, `state`, `plan`, `cancel_sprint`, `submit`, `verdict`,
  `return_earlier`, `write`, `mark`, `first`, `waive`, `load`. Every change it makes is a `change` row with
  `user = "conductor"`; a dispatch by it shows the chosen member, a machine action `by: conductor`.
- **The PM's user id is `shen-yan`**, not `pm` (16 intro; `people.toml:5-7`, role `pm`, `roles.pm`): `pm` is a CLI short word
  and a role name, which `store::the_member` (and `people::member(conn, "pm")`) resolves to `shen-yan` for `Actor` and HTTP
  requests. Any SQL the conductor writes against `run.user`, `conductor_session.user`, `chat_delivery.to_user` or a note
  names the id `shen-yan` (read as `people::member(conn, "pm")`), never the literal `'pm'`; a note or prompt may say `pm` in
  words. A `Request::Hello` is sent with `Actor { user: "pm", run: None }` like the HTTP handler does, which resolves to
  `shen-yan`.
- **No token**: the actor costs no run and cannot be named; it exists only inside the service. Its two tables are hidden of
  private words on read as every answer is (4.9).

### 17.3 Tables, config and the wake line

**`tools/pm/conductor.toml`** (committed; limits like `machines.toml`; a missing file on `main` is `enabled = false` with no
line; a fault gives one `CONDUCTOR` line with file and line and the conductor stays off until the file is valid; that line is a
server `own_line` like `WORKFLOW`'s — not a `conductor_note`, with no item, key or since):

```toml
enabled = false            # true: the service dispatches; false: today's manual PM (17.11)
model = ""                 # empty: the CLI's model; else --model
max_concurrent = 6         # specialist invocations at once (the PM session is one more)
max_turns = 400            # --max-turns of one invocation
max_budget_usd = 0.0       # 0: no --max-budget-usd; else passed to the CLI, which caps by its own price table (not pm price; 17.16)
max_hours = 3.0            # wall clock of one invocation; then stopped (17.7)
quiet_minutes = 30         # quiet with a running process: sign quiet (2.3)
stop_minutes = 120         # quiet with a running process: sign STALE; and stopped unless a test run goes on (2.3, 17.7)
daily_tokens = 0           # 0: no limit; else input+output+cache read+cache write of the day (09:00 to 09:00 Tokyo)
daily_usd = 0.0            # 0: no limit; enforced only when every model of the day has a price in pm price
warn_at = 0.8              # share of a daily limit at which the PM is told once
retry = 2                  # retries after the first try of one action (17.7)
wake_minutes = 1           # wait of the second retry (then 5x, 15x)
```

Faults (each alone and all at once, named with line): an unknown key, a value of the wrong type, `max_concurrent < 1`,
`max_turns < 1`, `max_hours <= 0`, `quiet_minutes < 1`, `stop_minutes <= quiet_minutes`, `retry < 0`, `warn_at` not in (0, 1],
a negative `daily_tokens`, `daily_usd` or `max_budget_usd`.

**Migration** (one SQL file at the next free number of the merged tree, as 16.3 says: main is form 5, `0003`–`0005`; the
merged tree may hold `0006` of 1g-1 reports, `0006` of t1429 and t1417, `0007`–`0009` of 2a and `0010` of 7c, so the number
is chosen against the merged tree at code time, e.g. `0011`. Two tables; `schema::TABLES` gets both with `item: None`;
history replays them; `ledger::side::TABLES` and the export do not change; chat and conductor rows never reach the ledger
files or git, as 16.3):

```sql
CREATE TABLE conductor_session (
  number INTEGER PRIMARY KEY,
  at INTEGER NOT NULL,              -- when this attempt was recorded (the round's decision to start)
  run TEXT NOT NULL REFERENCES run (id),
  user TEXT NOT NULL REFERENCES user (id),
  role TEXT NOT NULL,               -- the --agent name
  task TEXT,                        -- the assignment's task; null for the PM session
  issue TEXT,
  session TEXT NOT NULL,            -- Claude Code session id; run.agent_id is set to it after init
  kind TEXT NOT NULL CHECK (kind IN ('start', 'review', 'next', 'return', 'retry', 'wake', 'chat', 'pm')),
  why TEXT NOT NULL,                -- the wake kind or words that caused it
  cwd TEXT NOT NULL,
  pid INTEGER,
  began INTEGER,                    -- when the child process was spawned; null when no process was started (not_started)
  ended INTEGER,
  exit_code INTEGER,
  status TEXT NOT NULL CHECK (status IN ('running', 'success', 'error', 'max_turns', 'max_budget', 'stopped', 'crashed', 'not_started')),
  subtype TEXT,
  model TEXT,                       -- from the init line
  claude_code_version TEXT,         -- from the init line
  num_turns INTEGER,
  tokens TEXT NOT NULL DEFAULT '{}', -- JSON {model: {input, output, cache_read, cache_write}} from modelUsage
  usd REAL,                         -- total_cost_usd, the SDK's estimate; null when unknown
  denials INTEGER NOT NULL DEFAULT 0,
  result_file INTEGER,              -- the report file number, when one was made
  error TEXT                        -- first line of the failure
) STRICT;
CREATE INDEX conductor_session_run ON conductor_session (run, at);
CREATE INDEX conductor_session_session ON conductor_session (session, at);
CREATE UNIQUE INDEX conductor_session_running ON conductor_session (session) WHERE status = 'running';

CREATE TABLE conductor_note (
  number INTEGER PRIMARY KEY,
  at INTEGER NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('budget', 'stuck', 'retry', 'permission', 'no_member', 'no_worktree', 'error', 'config', 'work')),
  key TEXT NOT NULL,                -- stable: kind, item and cause; one open note a key
  item TEXT,
  text TEXT NOT NULL,
  closed INTEGER,
  by TEXT,                          -- conductor, pm, human
  answer TEXT,
  act TEXT CHECK (act IN ('new_run')), -- the PM's order given with the close (17.12)
  act_done INTEGER                  -- when the conductor carried the order out
) STRICT;
CREATE UNIQUE INDEX conductor_note_open ON conductor_note (key) WHERE closed IS NULL;
```

A row is inserted when the child process is spawned (`status = 'running'`, `pid`, `began`), and updated when it ends, in one
transaction, so the history has both; a start that never spawned a process (failed pre-check or spawn error) is inserted at
once as `not_started` with `began` null. The partial unique index `conductor_session_running` makes "never two processes for
one session" a database rule, not only a check of the conductor. **The wake kind `CONDUCTOR`** (to `KINDS` after `MACHINE`): one line for each open note, `item`, `key`,
`since = at`, words = `text`; a closed note gives none. It is the conductor's one way to ask the PM for something. (The
config-fault line of above is a server `own_line`, not this kind.)

### 17.4 What a round does, in which order

Each round (15 s; nothing is replayed from history: the conductor reads the state of now, so a restart, turning on or off change
nothing that is already done). The order is this one, and nowhere else in 17 is a second order given:

1. **Endings**: take the invocations that ended (result read, audit row finished, report filed, signs changed; 17.5) and the
   ones stopped by time or quiet (17.7). A slot is free now.
2. **Dispatcher duties** of the test machines (17.10): they start no `claude` and are not subject to the budget or the slots.
3. **Budget sums**, before any start: today's tokens and USD are summed, and the notes of 17.7 (`budget` warn, at the limit,
   USD price) are written. No invocation starts yet, and a note is written even at the limit so that the PM wake of step 5
   can carry it.
4. **Due actions, evaluated, with no claim and no start**: the wake lines of the table below, the chat groups with
   `ready = true` (17.9), mentions and PM items are read into one list in the priority order of 17.7: review dispatch;
   return/resume (returned, lost, dead run, mention); next-task dispatch; chat wake of a member; other wakes; PM wake. Each
   action is "ensure done", never twice (17.4.1); notes a due action produces (`no_member`, `error`, `work`) are written
   here, and the conductor also reads the task state, not only the line: a task in `returned` whose review count is above 1
   with no common cause is a `CAUSE` for the PM, and the `RETURNED` line that `wake.rs` prints beside it starts no resume
   (CD15, CD62). A chat group is **not** claimed in this step.
5. **Slots assigned**: the budget gate stops specialist starts at the limit (17.7); the specialist slots (`max_concurrent`)
   are given in the order of step 4; the PM wake has its own slot (one PM invocation, not counted against `max_concurrent`)
   and is **exempt from the budget gate**, so that the PM is always woken for the notes and items of this round. A due
   action which gets no slot waits, unclaimed; one which waited 10 minutes only for a slot has its note `work` (17.7).
6. **Execute** the assigned actions in the same order: a dispatch sends `Request::Dispatch` as conductor and then starts
   (a refusal starts no process); a chat group is claimed in the same step, immediately before its session is started or
   resumed (17.9); a resume starts the session; a start waits for init before the round goes on (17.5). Nothing runs or is
   claimed before steps 1–5 have passed. The PM wake is executed last, so one prompt of 17.8 carries every new item of the
   round.

**Who handles which line of `pm wake`:**

| Line | Conductor | PM (the PM wake) |
| --- | --- | --- |
| `REVIEW` (in review, no reviewer for over 5 min, 6.1a) | dispatch a fitting reviewer role (17.4.1); none free → note `no_member` | only the note and the line |
| `RETURNED` (returned over 10 min with no author run, author bound, 6.1a) | resume the author's session with the return message, once per review number; a second or later return with no common cause: nothing (the PM's `CAUSE`) | – |
| `RETURNED` / `NOBODY` (task's turn, no author, issue in work) | dispatch the author role (17.4.1); only `many` roles → PM; none free → note `no_member` | role pm or `many` (sprint result, docscheck with only pm free) |
| `LOST` (agent ended before hand-over, or never started) | retry resume for a conductor session (task in `doing`, `returned` or `review`; 17.7); after the retries a note `retry` | the note; a `LOST` with no `agent_id` is not a conductor session and stays in `pm wake` |
| `STALE` | nothing; at more than `stop_minutes` stop and note `stuck` (17.7) | the note |
| `DEAD-RUN` (agent waits for a killed test run) | resume its session with the line's words (`run it again`) | when the run is not a conductor session |
| `CAUSE` (second return, no cause) | nothing: no resume | yes: the PM sets the cause, then the return resumes |
| `BLOCKED`, `PAUSED`, `RESUME`, `STALE-BLOCK`, `PUSH-WAIT`, `TODO-HIGH` | nothing | yes |
| `USER`, `NEEDS`, `ASK`, `FIRST`, `ANSWER` | nothing | yes |
| `MENTION` | a member whose run is a conductor session and whose invocation is not running: resume with the comment | role, user, PM, a member with no run, no conductor session |
| `MACHINE` | the dispatcher actions of 17.10 | PM-owned problems (`silent`, `idle`, `money`, `stuck` whose owner is the PM), proposals (`up`), a problem taken up and still standing |
| `CONDUCTOR` (notes) | – | yes |
| `SURFACE` (18.6) | nothing (the prompt and the brief carry the notices) | yes |
| `CHAT` (16.11) | the outbox deliveries of 17.9 | user messages to the PM, unplaced mirrors, a member without a run or conductor session (17.9 gives its path) |
| `NO-REPORT` (4.9) | nothing; **not shown for a conductor session** — its report is read from the result by the conductor, and a failed intake is a note `error` (17.5) | yes, for a run that is not a conductor session |
| `UNPLACED` (4.9) | nothing: its own reports go through the intake at the run's task and issue; a specialist run without a task leaves the line as 4.9 | yes |
| `FILES` (4.9) | nothing | yes |
| `CLOSE`, `JOIN`, `RED`, `BOX`, `GOAL`, `REPORT` | nothing | yes (state, join, push, sprint goal, the PM's own task) |
| `WORKFLOW`, `SURFACES`, `PEOPLE`, `TYPES`, `EPICS`, `SWITCH`, `FOREIGN`, `BACKUP`, `COPY`, `SEARCH`, `AGENT`, `TAKEOVER` | nothing | yes |

**Never done by the conductor**: waive a rule; set priority, first, sprint goal or issues; split an issue; state or plan; a
verdict; a cause; a push or a confirm; start or hold the `pm` session's own commands; start, end or destroy a machine (`pool.sh`
stays the PM's, 2.6); choose new work (an issue in 待办 stays until the PM starts it); change an issue's worktree; the words of
the user. It also never acts on a run whose `agent_id` is not a session it started (`conductor_session`), so a manual PM's
subagents and a mixed state are left alone (CD52 of 17.14); the one way a member's run moves under the conductor is the PM's
order `pm conductor resume <user> --new` (17.7, 17.12).

#### 17.4.1 Which member is dispatched, and how often

- For a `REVIEW`: the fitting reviewer roles of the template, in their order. For a next task and for a returned task without
  author: the author roles of the template, in their order, roles with `many` skipped; when all fitting roles are `many` (for
  example a sprint result whose only author is `pm`), nothing is dispatched and the line goes to the PM.
- **Which role is tried and named.** Take the fitting roles in template order that are not `many`. The first one with a free
  member is dispatched. When none has a free member: if some fitting role has no active member at all, the note names the
  first of those in template order (the remedy `pm person add` can be carried out for it); otherwise the note names the first
  fitting role in template order. One open note for the task; its key is `no_member:<task>:<role>` with the role named. It
  closes when any fitting role has a free member (a member was added or freed), and the dispatch is then made. (For
  `docscheck` with authors `docs-writer`, `merge-tester`, `pm`: `pm` is skipped; if both others are busy with a member each,
  the note names `docs-writer`; if `merge-tester` has no member at all, it names `merge-tester`.)
- The request is `Request::Dispatch` as conductor, with `task` and `role`; the choice of the member, `nobody_free`,
  `claim_overlap`, `depends_open`, `before_done`, `may_begin` and the issue's todo→doing are the dispatch's own rules and
  checks, not the conductor's. A refused dispatch starts no process and writes one note `error` with the refusal's words; it
  is not retried until the task state changes.
- **Once**: a dispatch exists while a fitting assignment is open; a return is told once per review number (`count` of rows
  `kind = 'return'` with `at >=` the review's time for that run and task); a retry counts from `conductor_session` rows since
  the last success or state change; a note is one open row a `key`. So a second round with no change does nothing.

### 17.5 Sessions: start, message, report, signs, restart

**Where it runs.** `cwd = issue.worktree` for a specialist (set by the PM with `pm set T#### worktree=<folder>`); the conductor
never runs `git worktree add`. An empty field or a folder that is not there gives one note `no_worktree`; whether it is a git
worktree is not checked by the conductor (the agent's own git and `pm` commands report that). The PM session runs in the main
checkout. `--add-dir /home/demo/Workspaces/koopa-rs/.claude/ledger`: the ledger (selfcheck, studies) stays at that absolute
path (task-work); with it, edits there are inside working directories. Reads of the main checkout (`reference/`, 2.9 GB, not
in worktrees) need no `--add-dir` in auto mode. The role's agent file, skills, rules and hooks come from the worktree's branch
(the branch is cut from `main` or the batch tip). Before a process is spawned the conductor checks that `W/.claude/agents/<role>.md`
exists; when it does not, no process starts and one note `error` is written with the words of the start failure
(`--agent <role> not found …`), permanent and not retried (17.7).

**The command line** of an invocation of role R for session S in folder W (a fake `claude` script is how the tests see it):

```
claude -p --agent R (--session-id <uuid> | --resume <S>)
  --output-format stream-json --verbose --permission-mode auto --permission-prompts none
  --max-turns <max_turns> [--max-budget-usd <max_budget_usd>] [--model <model>]
  --settings /home/demo/.cobaltite/pm/conductor/settings.json
  --add-dir /home/demo/Workspaces/koopa-rs/.claude/ledger
```

- `cwd = W`; `stdin` = a file mode 0600 with the prompt (never the argument: no token in `ps`); `stdout` and `stderr` = files
  mode 0600 under `~/.cobaltite/pm/conductor/` (folder 0700), named by the row number, `out-<n>.jsonl` and `err-<n>.log`, and
  the prompt `prompt-<n>.txt`; environment adds `PM_CONDUCTOR=1`, `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH=1`,
  `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS=3`, `BASH_DEFAULT_TIMEOUT_MS=600000`, `BASH_MAX_TIMEOUT_MS=1800000`,
  `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=3600000`, `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` and keeps the service's `PATH` (mise
  shims) and Claude auth. A command that lasts passes its Bash timeout or moves to background and the run waits for it
  (headless: background tasks at exit, the ceiling variable), so a test run is not cut at exit.
- **Claude auth of the service.** `pm-server.service` has today only `Environment=PATH` (measured, study): the child has no
  auth unless the service has it. The unit adds `EnvironmentFile=-%h/.config/cobaltite/claude.env` (not committed, mode
  0600, the file the user makes) with the variables of the interactive login (`ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`,
  `ANTHROPIC_BASE_URL`, `ANTHROPIC_MODEL`, whichever the account uses), and the user's `~/.claude` login works too; the
  conductors' children inherit the service environment. `pm conductor status` shows the `claude` version found on `PATH` and
  whether `claude auth status` says logged in; without either, the first start fails with the note `config` of 17.7.
- **Prompt files and the token.** The conductor writes the prompt into `prompt-<n>.txt` (0600, folder 0700) and gives that
  file as `stdin`. The file is deleted as soon as the `init` line is read (the child has read its prompt), and on any end
  before init; a retry before init keeps the prompt in memory only. The token is therefore in the prompt file only while the
  first invocation runs, in the conductor's memory while the run is open, and **in the Claude Code transcript of the session**
  (`~/.claude/projects/<project>/<session>.jsonl`, 0600) as its first user line, as today's subagent transcripts hold the
  token (the premise of `Agents::link`); it is never in the database, the audit row, the history, an argument or the server
  log. After the first start the conductor forgets the token (the session holds it in its context). A resume prompt is the
  message alone (the return, the retry, the chat group, the comment).
- **The prompt of a new session.** First line: the line of 8.1, `first line for its agent: /home/demo/Workspaces/koopa-rs/tools/pm/pm -t <token> brief`.
  Then:
  - for a specialist: `Task T####-k {kind label}. Work in {worktree}. Read the brief first.` (`{kind label}` is the label of
    the task kind in the template/workflow, as 16.5 uses the words), followed by the due message when the new run is made
    for one (a return, a retry, a chat group);
  - for the PM session's new run: `You are the PM, already registered as run {run} (do not call pm hello pm); the conductor
    dispatches agents; you judge.` then the PM wake text of 17.8.
  The `kind` column of the audit row is the action: `review` (a reviewer's new run), `next` (an author's new run for a next
  task), `start` (an author's new run for a returned task with no author, or after `pm conductor resume <user> --new`),
  `return`, `retry`, `wake` (mention, DEAD-RUN), `chat`, `pm`.
- **Start checks: init is waited for.** After spawn the conductor reads the child's stdout synchronously until the first
  `system` `init` line or the process ends, up to 20 s, before it counts the start or returns to its loop. The init line gives
  `permissionMode`, `model`, `claude_code_version`, `agents`, `cwd`, `messaging_socket_path` (measured: init is the first
  line, before any model answer or tool call; probes 2, 5, 6). The conductor records model and version in the audit row.
  `permissionMode` must be `auto`: on any other value it sends SIGINT immediately on the init line, before the model can
  answer, `status = 'error'`, no retry, note `config` with the words `auto mode was not started (permissionMode {x}): no
  server-side agent runs without it; check the model and the organization settings.` A process that ends before init, or
  gives no init within 20 s, is stopped (SIGINT, then SIGTERM as 17.6) if it is alive and finished as `not_started` (17.7).
  So no tool call of a server-side agent runs in Manual, and a Manual fallback or a refused start is known before the round
  goes on.
- **Link at start.** After init: `Request::LinkRun { run, agent: session }` as conductor: `run.agent_id` = session id at once
  (2.3), so the team, chat authors (16.4) and reports find the member; `agent_taken` is refused as today and told as `AGENT`.
  One session id belongs to one member; the conductor never gives a session to another.
- **Which text is a report.** The last `result` message of a `success` invocation of a specialist with a non-empty `result`:
  filed by the same intake as 4.9 (a `file` of kind `report`, `by_hook = 0`, `made` = end time, at the run's task and issue; the
  comment entry with the lines parsed, `要点`, privacy masking, never a mention, not among the last 5 of `brief`); `result_file`
  keeps its number. A result of the PM session makes no report. An invocation that ended otherwise makes none. A run without
  task: `UNPLACED` as 4.9. `NO-REPORT` is not shown for a conductor session: its report is read from the result here, and if
  that intake fails the conductor retries it once and then writes one note `error`.
- **Result and exit.** The conductor reads the child's stdout lines (only `{`-lines, a broken line is counted) and takes the
  last `type: "result"`. `subtype` and `is_error` decide the status; the exit code is recorded beside; with no result line the
  status is `crashed` (non-zero or 0) and the first line of stderr goes to `error`. SIGTERM (143) or a stop by the conductor is
  `stopped`. Tokens: the four counts of `modelUsage` by model into `tokens` (subagents' spend included), `usd` = `total_cost_usd`
  (estimate, nullable; never billing: 6.4); a crash without `modelUsage` leaves `tokens` `{}` — the day sums say how many rows
  are unknown, never 0. `total_cost_usd` and the day's USD limit follow 6.4: money only with a price for every model.
- **Signs: one data path for `find` and `since`.** `Agents` is no longer only a path: it becomes a struct holding the folder
  and a shared snapshot `Arc<RwLock<Vec<ConductorAgent>>>` (`ConductorAgent { session, run, user, role, task, issue, began,
  ended, running }`), built by `Agents::at(folder)`. `service.config.agents` holds one `Agents`; `Store::with` clones it into
  `Outside` (`rows.rs:197`), whose clone shares the same `Arc`; `Around` borrows `&Agents` (`board.rs:101`), and the read
  and wake methods take `&Agents` (`read.rs:381`, `wake.rs:284`, `lib.rs:731`); every reader therefore reads the same
  snapshot. The conductor replaces the snapshot from `conductor_session` after every start, end and adoption, with: **all
  running rows** (also one that began before the 09:00 day change), **the ended rows whose session is the `agent_id` of an
  open run** (`run.ended IS NULL`, so the finished session of a task still in work keeps its `LOST`/`RETURNED` sign across
  the day change), and **the ended rows of the current day** (09:00 to 09:00 Tokyo, the day of 17.7: `at` or `ended` in
  it). `find(session)` consults the snapshot before the subagents
  folders: finished = no running row for the session, last_write = max of the transcript's mtime
  (`~/.claude/projects/<project of the cwd>/<session>.jsonl`), `began` and `ended`; `since(moment)` appends the snapshot's
  sessions as `AtWork` (agent = session, role, issues = the row's `issue`, begun, seen = last_write, finished), so the
  board's `working` list and `has_it` (`alive`, `seen`) see conductor sessions too, and subagents of the PM session are
  scanned as today. One rule for the signs: `sign()` and `wake.rs` take `quiet_minutes` and `stop_minutes` from the
  conductor configuration in force when it is on (defaults 30 and 120 = 2.3) and give quiet after `quiet_minutes`, `STALE`
  after `stop_minutes`; `wake.rs` keeps suppressing the `STALE` line while a test run of the issue goes on (6.3 `goes_on`),
  and the conductor stops nothing while it goes on. Finished in review or passed = normal / 等审查; finished in doing =
  `LOST`; finished in returned = `RETURNED`; linked at start, so no "no agent linked" 10 minutes after a dispatch.
- **Resume and one process.** A message to a session that has an invocation running is never started: the conductor waits (a
  return or retry message is due; a chat message stays pending). A resume passes `--resume <session> --agent <role>`; a new run
  passes `--session-id <new uuid>` and the token line. A run created by `pm conductor resume <user> --new` (17.7) has no
  invocation yet: its first invocation is a new session with the token line and the task statement, plus the due message. A
  message to a session whose run ended is not sent: the task's state decides (the PM wake or a new dispatch).
- **Restart of the service.** `pm-server.service` gets `KillMode=process` (kept in the rehearsal too; `install_test.py` reads
  it). On start the conductor scans `conductor_session` rows with `status = 'running'`: pid alive and `/proc/<pid>/cmdline` is
  the `claude` process of that session → the row is adopted (polled each round; when the pid is gone its output file is read and
  the row finished as above); pid gone with a result line → finished from the file; pid gone without → `crashed`,
  `error = "interrupted by a restart"`, the retry rules of 17.7. The partial unique index `conductor_session_running` refuses
  a second running row for one session.

### 17.6 Permissions, hooks and sandbox

- **Mode**: `--permission-mode auto --permission-prompts none`. Auto is what the PM session runs in on this machine: routine
  reads and edits inside the working directories, and ordinary shell commands, are approved; anything else goes to the
  classifier; what it denies or cannot decide is denied (nobody is asked) and listed in the result's `permission_denials`; the
  conductor records the count and writes one note `permission` with the tool names. A call the classifier blocks is the agent's
  to go another way about, not a state of the task. The init wait of 17.5 is what keeps a Manual fallback from running a tool
  call.
- **Hooks**: `pm-hello.mjs` and `guard.mjs` today tell an agent from the PM by `agent_id`, which only subagents have; a
  conductor session is top-level (`--agent <role>`). Measured on claude 2.1.358 (probes 5 and 6, `selfcheck/T1443-logs/probes.log`):
  in a top-level `--agent <role>` session, on its first start and on `--resume <session> --agent <role>`, the hook input has
  `agent_type: "<role>"`, no `agent_id`, and the hook inherits `PM_CONDUCTOR=1` from the session's environment. Both hooks use
  one predicate: an **agent** is `input.agent_id` set, or `process.env.PM_CONDUCTOR == "1"` and `input.agent_type != "pm"`.
  Then a specialist's `pm hello pm` is denied with the words of `pm-hello.mjs`, and `pool.sh up|down` and
  `box.sh up|down|destroy` with the words of `guard.mjs`: `Only the PM runs pool.sh up. Report to the PM instead.` /
  `Only the PM runs pool.sh down. Report to the PM instead.` / `Only the PM runs box.sh {up|down|destroy}. Report to the PM instead.`
  (the verb is the one named in the command). `box.sh destroy` keeps its `ask` (`This terminates the EC2 box with its disk,
  tools, Oracle containers and target dirs.`) for a **non-agent session**: a manual top-level session without
  `PM_CONDUCTOR` or the PM session (`agent_type = pm`, with or without `PM_CONDUCTOR=1`); for an agent — a conductor
  specialist (no `agent_id`, `PM_CONDUCTOR=1`, `agent_type` a role) or a manual subagent (`agent_id` set) — it is denied
  with the words above. Only `up` and `down` of `pool.sh` are guarded (`spend` is not). The PM session (`agent_type = pm`)
  keeps the PM's rights as today.
  **Manual sessions:** without `PM_CONDUCTOR` a top-level session is unchanged; a manual PM session's subagent (`agent_id`
  set) keeps today's `box.sh` refusal and now also gets `pool.sh up|down` refused — a closure of today's hole, on purpose
  (CD35). Tests in `.claude/hooks/guard.test.mjs` and `tools/pm/hooks/pm-hello.test.mjs`.
- **Settings file** `tools/pm/conductor/settings.json` on `main` (committed), read like `conductor.toml` and written to
  `~/.cobaltite/pm/conductor/settings.json` (0600) when `main` changes; passed with `--settings`; a dirty or other-branch main
  checkout therefore changes no rule. Its deny rules are for `Read` and `Edit` of the credentials and private files
  (`~/.claude/.credentials.json`, `~/.claude/projects/**`, `~/.cobaltite/pm/*.token`, `~/.cobaltite/pm/conductor/**`,
  `~/.aws/**`, `~/.ssh/**`) and nothing else: the conductor folder holds the prompt files with tokens for the length of an
  invocation; they are deleted after init (17.5), and the deny rule covers the window before. `crossSessionInbound`, model and
  mode come from the command line or the project settings. A shell command can still read those files: the rules stop slips,
  not intent (2.4).
- **No container, no Bash sandbox in the first slice**: the children run as the same Unix account as the service; Claude Code's
  Bash sandbox needs extra packages and the docs call it no security boundary. Said plainly as 2.4 says it: the boundary is the
  account, the classifier, the deny rules and the hooks. A sandboxed agent belongs to a later slice when its packages are
  measured.
- **Giving up a session when stuck**: SIGINT first (ends the turn, the docs), then SIGTERM after 10 s (143, kills its Bash
  tree), SIGKILL after 5 s more.

### 17.7 Budget, concurrency, retries and stuck

**The day's budget** is the sum of the four token counts of `conductor_session.tokens` for the day of `at`: the day from
09:00 to 09:00 Tokyo (`sprint::day_of`), so the sums start at 0 at 09:00 (6.4's machine limit goes by the calendar day of
Tokyo; the two days differ, as 6.4 says). Rows with unknown tokens (`tokens = '{}'`) are counted and said ("n rows
unknown"), never 0. `daily_tokens = 0`: no limit.

**The limit and the PM wake.** At the token limit, or at `daily_usd` when it is enforced (below): **no specialist invocation
starts**; running ones finish; one note is written (key `budget:<day>` for tokens, `budget:<day>:usd` for money). **The PM
session is exempt from the budget gate**: the PM wake of 17.8 starts or resumes even at the limit (its own slot, not counted
in `max_concurrent`), because the note that must wake the PM can otherwise never be delivered and the user would never hear
that the limit was reached. It receives the open `CONDUCTOR` notes like any wake. The conductor does not raise the limit
itself; the PM raises it or tells the user. Words (tokens): `The day's tokens reached the limit ({used} of {limit}, Tokyo
{day}): no specialist agent is started; the PM session is woken. Raise daily_tokens in tools/pm/conductor.toml on main, or
wait for 09:00.` Words (money): `The day's money reached the limit ({spent} of {limit} USD, Tokyo {day}): no specialist
agent is started; the PM session is woken. Raise daily_usd in tools/pm/conductor.toml on main, or wait for 09:00.` In
these words `{used}` is the day's token count, `{spent}` and a money limit are USD with two decimals, `{limit}` is the
limit of the kind named in the sentence, `{token_limit}` and `{usd_limit}` are `daily_tokens` and `daily_usd`, and `{day}`
is the day (`2027-01-02`).

**At `warn_at`** of either limit one note `budget` a day is written (key `budget:<day>:warn`) and the PM is told once; when
both limits are at or above `warn_at` in the same day it is still one note, with the words for both. Words
(warn, tokens): `The day's tokens are at {used} of {token_limit} (Tokyo {day}): at the limit no specialist agent is started.
Raise daily_tokens in tools/pm/conductor.toml on main, or wait for 09:00.` Words (warn, money): `The day's money is at
{spent} of {usd_limit} USD (Tokyo {day}): at the limit no specialist agent is started. Raise daily_usd in
tools/pm/conductor.toml on main, or wait for 09:00.` Words (warn, both): `The day's tokens are at {used} of {token_limit}
and its money at {spent} of {usd_limit} USD (Tokyo {day}): at the limit no specialist agent is started. Raise daily_tokens
or daily_usd in tools/pm/conductor.toml on main, or wait for 09:00.`

**`daily_usd` is enforced only with a price for every model.** With `daily_usd = 0` it is off. Else the day's rows must
name their models: a row with `tokens = '{}'` has no model, and a model absent from `pm price` has no price. When either is
so, the limit is not enforced: tokens count, money is not computed, and one note `config` a day (key `config:usd-price`) says
which: `the day's money limit is not enforced: {n} rows have unknown tokens (no model).` or `the day's money limit is not
enforced: no price for {model} (pm price).` A day with no rows has sum 0 and cannot be at a limit. At 09:00, when the
day changes, the sums start at 0 and the notes close; a raised limit closes them at the next round. A per-invocation cap is `--max-turns`
and `max_hours`; `--max-budget-usd` only when set and passed to the CLI, which caps by its own price table (not `pm price`:
17.16).

**Concurrency and order**: at most `max_concurrent` specialist invocations and one PM invocation at once. Due starts are
evaluated and slotted in the one order of 17.4 (steps 4 and 5): review dispatch; return/resume (returned, lost, dead run,
mention); next task; chat wake of a member; other wakes; the PM wake, which has its own slot and is not counted against
`max_concurrent`. A slot freed starts the first waiting one in the next round; nothing running is ever stopped for another. An
action waiting 10 minutes only for a slot writes one note `work` (key `work:<task>`) and the PM is told; its chat group was
not claimed yet (claims happen only right before a start, 17.4 step 6).

**Retries** (one action = one run, task, round and cause; count from `conductor_session` rows since the last success or state
change; the first retry is the next round, the second after `wake_minutes`, then 5× and 15×; at most `retry` of them):

| What ended | Status | Retry | Note after the retries |
| --- | --- | --- | --- |
| no init line within 20 s or a process that ended before init (`claude` not found; spawn error) | `not_started` | yes, same `--session-id` and prompt; a sign-in/key error or a missing agent file: no retry | `error` or `config` |
| non-zero exit or 0 without a result line | `crashed` | yes (`--resume` if it had started) | `retry` |
| `subtype: error_during_execution`, or `success` with `is_error: true` | `error` | yes (backoff) | `retry` |
| `success` without hand-over and the task still in its turn (`LOST`: author in `doing`, reviewer in `review`) | `success` | yes: resume with `Your session stopped before the hand-over. Run pm brief and continue from your stands.` | `retry` |
| a returned task whose author was told the return once (kind `return`) and whose session then ended without resubmitting (`LOST`/`RETURNED` with the return told) | `success` or `crashed` | yes: the same resume message, at most `retry` times after the return | `retry` |
| `LOST` with no `agent_id` (no agent ever took the assignment) | – | no: not a conductor session (a manual PM's) | stays in `pm wake` |
| the PM session ended without acting on a wake, or its start failed | as above | yes by the same rules; retries counted on PM rows | `retry` / `config` |
| `error_max_turns` | `max_turns` | no | `stuck` |
| `error_max_budget_usd` | `max_budget` | no | `stuck` |
| stopped by the conductor (quiet or time) | `stopped` | no | `stuck` |
| `permission_denials` in a success | `success` | no; the run goes on | `permission` |

A `not_started` whose first stderr line names a sign-in or key error is no retry loop either; its note `config` has the
auth words of the notes table below. A `stuck` or `retry` note is never followed by an automatic restart until the state
changes or the PM acts.

**Stuck.** Not finished, transcript quiet for more than `quiet_minutes` (default 30): the sign `quiet` (shown). Quiet for
more than `stop_minutes` (default 120): the sign `STALE` (shown on the board; no stop yet) and, unless a test run of its
issue waits or goes on (6.3 `goes_on`), the stop of 17.6, status `stopped`; with such a run going on: no stop and no `STALE`
line in `pm wake`, the run is waited for. Solid past `max_hours`: the stop. `stuck` note words, for a specialist: `the
session of {user} stopped at {turn limit | budget | quiet for {n} minutes | after {n} hours} ({num_turns} turns, {tokens}
tokens): {task} is not handed over; look at it, then pm conductor resume {user} --new.` For the PM session: `the PM session
stopped at {…} ({num_turns} turns, {tokens} tokens); it is not answered; look at it, then pm conductor resume pm --new.`

**Acting on a note under the conductor.** `pm resume {user} --new` of the manual PM does not work here: the PM session gets
the new token, cannot hand it to the conductor, and `pm resume pm` is refused in any case. Under the conductor the remedy is
`pm conductor resume <user> --new` (PM member or human, 17.12), which closes the named note or the open note of that user
with `act = 'new_run'`: in the next round the conductor itself calls `Request::NewRun { user }` as conductor (it has
`assign`), receives the token, starts the new run with the token line and the task statement (17.5) and marks `act_done`.
For `pm` it calls `Request::Hello { take_over: true }` as user `pm` (the PM cannot be made by `NewRun`), opens the run and
wakes the PM with the new token. `pm withdraw {user}` stays the PM's own command (it needs no token of the user).

**What the conductor asks of the PM** (each is one open `conductor_note`, a `CONDUCTOR` line, and wakes the PM by 17.8; the
remedy is tried in the model of the design log):

| Kind | Key | Words (the remedy is tried in the model of the design log) |
| --- | --- | --- |
| `budget` | `budget:<day>` / `budget:<day>:usd` / `budget:<day>:warn` | 17.7 above: the limit words for `budget:<day>` (tokens) and `budget:<day>:usd` (money); the warn words for `budget:<day>:warn` (tokens, money, or both on one note a day) |
| `stuck` | `stuck:<run>:<at>` | 17.7 above (specialist and PM session) |
| `retry` | `retry:<task>:<cause>` | `{task} {kind}: the session of {user} ended without a hand-over {n} times: look at it, then pm conductor resume {user} --new or pm withdraw {user}.` For the PM: `the PM wake ended without an answer {n} times: look at it, then pm conductor resume pm --new.` |
| `permission` | `permission:<run>:<at>` | `{user}'s session asked for a permission that was denied ({tools}): look at its report, or pm conductor resume {user} --new.` |
| `no_member` | `no_member:<task>:<role>` | `{task} {kind} waits for a {role label} ({role}): nobody has the role; pm person add <id> --role {role} --why "…"` when no active member has the role; `{task} {kind} waits for a {role label} ({role}): every member is busy; it waits for a free member.` when all are busy |
| `no_worktree` | `no_worktree:<issue>` | `{issue} has no worktree: pm set {issue} worktree=<folder> branch=<name>; the agent runs there.` |
| `error` | `error:<task or run>:<cause>` | the refusal's or failure's first words, and what to do (`pm conductor resume <user> --new` after the cause is gone, or `pm dispatch`) |
| `config` | `config:<what>` | the file and line (fault in `conductor.toml` or `settings.json`); the auto-mode words of 17.5; or auth: `claude in the service is not signed in ({first stderr line}): no agent is started. Put the Claude credentials in ~/.config/cobaltite/claude.env (mode 0600) or sign in with claude in this account, then restart pm-server.` |
| `work` | `work:<task>` | `{task} waits for a free slot: {n} running of {limit} since {time}.` |

A note closes by itself when its condition is gone (member free, worktree set, day changed, limit raised, state changed, a new
run) or when the PM closes it (17.12); no new invocation for that run, task, round and cause is made after a `stuck`, `retry`,
`error` or `permission` note until the state changes or the PM acts. The user hears of these through the PM (and the chat of
16.7), never directly from the conductor.

### 17.8 The PM session and judgment

- **What wakes the PM** (and only this): the PM-owned lines of the table of 17.4 — `USER`, `BLOCKED`, `PAUSED`, `RESUME`,
  `STALE-BLOCK`, `PUSH-WAIT`, `TODO-HIGH`, `CAUSE`, `CLOSE`, `JOIN`, `RED`, `BOX`, `GOAL`, `REPORT`, `NEEDS`, `ASK`, `FIRST`, `ANSWER`, `MENTION` (of a role, the user,
  the PM, or a member without a run or conductor session), `CHAT` (a user message to the PM, unplaced mirrors), the PM-owned
  `MACHINE` lines (17.10), `UNPLACED`, `FILES`, `NO-REPORT` (of runs that are not conductor sessions), `WORKFLOW`, `SURFACES`, `PEOPLE`,
  `TYPES`, `EPICS`, `SWITCH`, `FOREIGN`, `BACKUP`, `COPY`, `SEARCH`, `AGENT`, `TAKEOVER`, `SURFACE` — the open `CONDUCTOR` notes, and the
  chat outbox group for `pm` when `ready`. Unplaced mirrors are the PM's: it reads them with `pm chat unplaced` and places
  them with `pm chat move` (16.8, 16.10); the conductor never reads or moves them (17.2, 17.9).
- **How**: the PM session is one persistent session per run (`--agent pm`, cwd the main checkout, the same
  settings/env/limits/add-dir; started with `--session-id` for a new run, then `--resume` while that run is open; it may run
  beside `max_concurrent` specialists). It is the only
  invocation the budget gate does not stop (17.7), and it has a slot of its own. When the PM session is not running and there is
  at least one new item, it is woken with one prompt: when the run is new, the first line
  `first line for its agent: … -t <token> brief` and the second line `You are the PM, already registered as run {run} (do not
  call pm hello pm); the conductor dispatches agents; you judge.` (17.5); when the run is kept open from an earlier wake, the
  wake is a resume and the prompt is the wake alone (no token line, no second line); then `PM wake {HH:MM}. You are woken by the conductor
  (DESIGN 17.8). Judgment items:` and one line an item (`{KIND} {item}: {text}`), the chat messages with key, channel, author
  and text, and, when a group was claimed, its keys; at most 40 lines or 10,000 characters, the rest stays in `pm wake` for the
  next wake. A round in which the PM session is running starts no second PM invocation: the items wait. The PM's result makes
  no report; its changes are its own commands with its token. The prompt says that the PM is already registered because
  `.claude/agents/pm.md` today starts every session with `pm hello pm` (which the conductor's own hello has just made refused
  as `pm_active`); the text of `pm.md` changes in the same slice as this session (17.15).
- **Not told twice**: the conductor keeps in memory `(kind, item, key)` of the PM items it told; an item still present at the
  next wake is not told again; one that disappeared and came back is; after a restart the open items are told once more (at
  most one repeat, never a loss). A PM turn that ended without acting on an item leaves the item; it is told again only when its
  words change (a new round, a new count) — no wake loop.
- **The PM's run and its token**: the user id is `shen-yan` (17.2); `pm` in the words below is that member. The conductor owns
  the PM's run as it owns a specialist's, with SQL against `user = 'shen-yan'`, and keeps in memory while that run is open
  its run id, the token and the id of the PM session it started. Each round with an item to tell, with `run` the open run of
  `shen-yan` (`run.user = 'shen-yan' AND ended IS NULL`):
  - **No open run** → `Request::Hello { take_over: true }` as `Actor { user: "pm", run: None }` (the same request `pm hello
    pm` sends; `the_member` resolves it to `shen-yan`): a new run, a new token kept in memory, a new PM session
    (`--session-id <new uuid>`), the prompt of 17.5 (token line, already-registered line) then the wake. No TAKEOVER line (no
    run was ended).
  - **Open run held in memory** (its id is the remembered run id, so the token is in memory): no hello and no TAKEOVER line.
    With `agent_id` the conductor's PM session (linked at start, 17.5) the run is kept and the wake is a resume
    `--resume <session>` with the prompt alone (CD71). With `agent_id IS NULL` (the first invocation failed before init and is
    being retried, 17.7) the same session starts with `--session-id` and the prompt in memory (token line, wake); the token is
    not lost.
  - **Open run with no token in memory** (a restart of pm-server, or a run another session opened):
    - `agent_id IS NULL`, or `agent_id` is a session of the conductor's PM rows in `conductor_session` (`user = 'shen-yan'`,
      `kind = 'pm'`) → the run cannot be continued: `Request::Hello { take_over: true }` as above opens a new run with a new
      token and a new PM session (`--session-id <new uuid>`), and `work::hello` writes the reason that `pm wake` shows as a
      TAKEOVER line for a day (`in the place of {run} …`) (CD72).
    - `agent_id` is any other session (a manual PM session took over with `--take-over`): the conductor sends no hello and
      does not wake its PM session; the items stay in `pm wake` for the manual PM; when that run ends, the next item finds no
      open run and opens one for the conductor's PM session.
  The token is never in the database,
  the audit, the history, an argument or the server log; it is in the prompt file only until init (17.5) and **in the session's
  Claude Code transcript** (`~/.claude/projects/<project>/<session>.jsonl`, 0600) as its first user line, as today's subagent
  transcripts hold it. `pm hello pm` without `--take-over` while the conductor's PM run is
  at work is refused as today; a failed or stuck PM wake is retried and noted with the PM words of 17.7 (`pm conductor resume
  pm --new`).
- **With the chat (16.5, 16.7)**: a message to the PM in a non-direct channel or a direct message is in the outbox group for the
  PM (`to_user = shen-yan`; 16.5's `pm` is that user), ready per digest; the conductor claims it in the same step as the PM
  wake start and the prompt carries it; the PM answers with `pm chat send`, passes an ask to the user with `pm chat give`, and
  enters the user's words with `--told-from` as 16.7 says. A decision of the user on an ask reaches the PM as an `answer`
  delivery through the same outbox. The user therefore needs no VS Code for either judgment or talk; attaching a terminal to the
  PM session (`claude --resume <session>`) while the conductor may be using it is not part of this design (one process a
  session).
- **Manual PM during off** is 17.11. The texts of the PM: with the conductor on the PM does not call `pm hello pm` and does not
  dispatch with the Agent tool; both lines of `.claude/agents/pm.md` change in **cd-2**, the slice that ships the headless PM
  session (17.15); the skills' chat lines (`pm-service`, `task-flow`) go with chat delivery in cd-3.

### 17.9 Chat delivery and relay

The contract is 16.5; in-process the conductor calls the same requests as a client: `chat::outbox` (read), `chat::claim`,
`chat::sent`, `chat::failed` (`Request::ChatDelivery`, 16.10), with `Actor { user: "conductor" }`; what 16.8 allows the
conductor (its column "Conductor (in-process)") is what it uses: read `outbox` and `claim`/`sent`/`failed`/`retry`/`drop`
only — never `chat_move`, `unplaced` or a channel or message read (16.8, 16.10, 17.2) — and no Permission of 17.2 is
involved. The conductor delivers
a group only by starting or resuming the session (single-shot `-p` has no open session to push into), so every group it
sends is **`how = wake`**; `how = session` and `how = sendmessage` are never used by it (16.4, 16.5; a member whose agent
ended or is idle is reached by this wake too). `retry` and `drop` are allowed to it by 16.8 but it leaves them to the PM
(16.5, the failures below).

- **Order**: a group with `ready = true` (a member's or the PM's) is evaluated in 17.4 step 4 and slotted in step 5; it is
  **claimed only in step 6, immediately before its invocation starts** (one transaction of claim and start, never a claim that
  waits for a slot). `ready = false`: not yet due.
- **A member's group**: if the member is active, has an open run linked to a session the conductor started, and no invocation of
  that session is running, the group is claimed and the session resumed (`--resume`, kind `chat`) — or, when the run has no
  invocation yet (a new run made by `pm conductor resume <member> --new`, 17.7), started with `--session-id`: in that case the
  prompt is the new-session prompt of 17.5 (token line, task statement) followed by the group's messages, and the audit kind is
  `chat`. The group's text carries key, channel, author, text, at most 20, then `Read pm chat inbox`; after init the rows are
  marked `sent { how: "wake" }`. If an invocation of that member is running: the group stays pending (not claimed) and the agent
  sees `N new chat messages for you: pm chat read` on its next `pm` command.
- **A member the conductor cannot wake.** A retired member is never woken (16.5, 16.10 `user_retired` at claim). A member with
  no open run, or with an open run that is not a conductor session: pending, and the PM wake gets the `CHAT for <member> …: pm
  resume <member>` line of 16.11. Under the conductor that line has a path: for a run that is not the conductor's (a manual
  PM's subagent), the PM orders `pm conductor resume <member> --new` (17.7, 17.12): the conductor ends that run, opens a new
  conductor run, starts it with the token line and the group (kind `chat`); for a member with no run, the PM gives it work or
  orders the same (a `NewRun` of a member without an assignment and not `many` is refused `not_assigned`, written as note
  `error`); once the open run is a conductor run with no invocation, the next round starts it with the group.
- **The group for the PM**: claimed in the same step as the PM wake invocation (17.8) and carried in its prompt; never a
  second claim. A running PM session leaves it pending. If the PM wake start fails, the keys are marked `failed` with `why`
  and `tries + 1`, as a member's (below).
- **Failures**: a start that fails marks the keys `failed` with `why` (the error's first words; `tries + 1`); after 3 failed
  tries the conductor leaves them failed and writes one note `retry` for the PM (`pm chat drop` or `pm chat retry`); a claim
  older than 300 s is free again and claimed again; a crash between claim and sent is the same case; once `sent` no message is
  claimed again. One group at most 60 s apart is 16.6's `wake_seconds` in `outbox`.
- **Mentions of comments** (4.7): a comment naming a member whose run is a conductor session and whose invocation is not
  running is resumed with the comment (key `e<n>`, author, text, `pm read`) as kind `wake`; a running member reads it on its
  next command; a role, the user, the PM, a member with no run or no conductor session: left to the `MENTION`/`NEEDS` lines of
  the PM wake as today.
- **`SendMessage`**: a `-p` session has an inbox socket only while it runs, and the PM session is not running between wakes;
  the conductor does not deliver through `SendMessage` and does not rely on the socket. Agents of the conductor reach the PM
  and each other through the service: comments, `pm block`, `pm ask`, `pm chat send`; the chat's `SendMessage` mirror (16.4)
  works for what the harness does deliver (a message between two sessions that run at the same moment), and the code slice
  says this in the agent texts.

### 17.10 Dispatcher duties of the test machines

When the conductor is on it is the `dispatcher` of 6.3: the role needs no member (there is none in `people.toml` today) and
the wake line "the dispatcher has not looked for N minutes" disappears, since the conductor looks each round. The owners are
6.3's, not new ones: `network` is the dispatcher's, `stuck` is the run's user's (`PM` only when the run has no issue). For
each problem of 6.3 that stands, is owned by `dispatcher` and is not taken up:

| Problem | Owner in 6.3 | The conductor |
| --- | --- | --- |
| `reporter` | dispatcher | take up with the problem number (`MachineAct::Take`), then `systemctl --user restart pm-pool-report` |
| `memory`, `disk` | dispatcher | `MachineAct::Drain` on `<id>` (6.3; `drain` on an empty machine frees it) |
| `delivery` | dispatcher | `MachineAct::Hold { machine, delivery }` with the machine and delivery of the problem's typed action, or `MachineAct::Propose { size }` when none fits |
| `long_wait`, `near_end` | dispatcher | `MachineAct::Propose { size }` (the line in the PM wake; the PM starts machines, 2.6) |
| `held_idle` | dispatcher | `MachineAct::Free` on `<id>` |
| `network` | dispatcher | take up as conductor (`MachineAct::Take`) and write one note `error` for the PM: `problem {number}: {words}; look at the connection from here (the conductor has no look to make).` |
| `silent`, `idle`, `money` | PM | nothing: the `MACHINE` line wakes the PM |
| `stuck` | the run's user; the PM when the run has no issue | nothing: it stays where 6.3 puts it; the conductor does not act on it and does not move it to the PM |

**How the core conductor reaches the effects.** `Request::Machine` only writes `machine_action`; the effects (reserve, free,
drain, undrain, propose, take) live in `Service::act` of `tools/pm/server/src/machines.rs` under the `Machines` mutex. That
body is factored into `Service::machine_act(who, act, machine, delivery, size, problem, why)`, which sends the same
`Request::Machine` and applies the same effects; the HTTP handler of `pm machine …` and the conductor (its 17.4 step 2, in
the server with the same `Service`) call that one function. The conductor's actions are `Actor { user: "conductor" }`;
`machine_action` records `by = conductor`, and the take is `machines.take(number, "conductor", now)`. The machine and
delivery of a `delivery` problem must not be read back from its prose: `Problem` gains a typed `pub act: Option<ProblemAct>`
(`Reporter`, `Drain { machine }`, `Hold { machine, delivery }`, `Free { machine }`, `Propose { size }`, `Network`), set where
the problem is made in `machines/problems.rs`; the `action` string stays for display and the PM wake. `pool.sh up` and `down`
are never run by the conductor.

### 17.11 Off, and the manual PM

`enabled = false` (the default, also when the file is missing): the conductor does nothing each round — no invocation, no note,
no PM wake — and every manual command works unchanged: the PM session dispatches with the Agent tool, `pm wake` shows the
lines as today (a `CHAT` line of 16.11, a `MENTION` line, no `CONDUCTOR` unless a config fault), the manual PM delivers chat
from the outbox (16.5). Setting `enabled` to true on `main` takes effect at the next round and acts on the state of now (never
a replay); setting it to false stops new invocations, lets the running ones finish and records them and their reports, closes
the open notes with `by = "conductor"`, `answer = "the conductor is off"`. A manual PM session running while the conductor is
on is treated as 17.8 says (its run is not the conductor's; its subagents are not resumed). Thus the conductor can be turned
off at any time without a stranded run, and today's way of working is always there.

### 17.12 API and command line

- `GET /api/conductor` (read only, no token): `{ on, config: {...in force...}, day: { day, tokens, usd, limit_tokens, limit_usd, warned, unknown } , running: [...], sessions: [... last 50], notes: [... open] }`.
- `POST /api/conductor/notes/{n}/close { why, act? }`: by role, as 16.8's admin actions — the PM member or the human
  (`roles.pm` or kind human), **not by `Permission::Comment`** (every author, reviewer, helper and coach set has Comment, and
  none of them may close a note). It closes a note (`closed`, `by`, `answer = why`), one change row; with `act: "new_run"` it
  also sets `act = 'new_run'` (the PM's order of 17.7, carried out by the conductor in its next round). 409 `bad_transition`
  `note {n} is closed.` when already closed; 403 `not_allowed` with 16.8's words for a member token that is not the PM:
  `{user} ({role}) may not do "conductor_close": the PM does.`. No other route: the conductor's actions have no HTTP form.
- `pm conductor [status | sessions | notes] [--all]`, `pm conductor close <n> --why "…" [--new-run]` (PM or human),
  `pm conductor resume <user> --new [--note <n>] [--why "…"]` (PM or human; closes note `<n>` or the open note of that user
  for this kind with `act = new_run`, 17.7; when that user has no open note, for example a member with no run in 17.9, the
  order is one `conductor_note` row kind `work`, item `<user>`, key `order:<user>:<at>`, closed at once with `act = new_run`).
  `pm conductor status` gives the line
  `conductor on|off · running {n} of {max_concurrent} · today {tokens} tokens{ of limit} · {usd or "no price"} · notes {n}`
  and the config in force (with the `claude` version and signed-in state of 17.5); `sessions` lists the last 50 rows (time,
  user, task, role, kind, status, model, turns, tokens, usd) in the style of 8; `notes` the open notes with kind, item and
  words; no line is cut without a word (`--all`).
- No new refusal code for a request: the conductor's own decisions are table rows of 17.7 with their notes; the requests it
  sends are refused with the codes of today (`nobody_free`, `claim_overlap`, `depends_open`, `bad_transition`, `agent_taken`,
  `not_allowed`).
- The wake kind `CONDUCTOR` is printed by `pm wake` (8) with `--json` `{kind: "CONDUCTOR", item, key, since, text}`.

### 17.13 Tests

All with `cargo test -p pm-core`, `-p pm-server`, `-p pm-cli` and `node --test`; no network and no API calls: a **fake `claude`**
script on `PATH` (a small node or shell program that records argv, env, cwd and stdin, prints the init/assistant/result lines of
a scenario, sleeps or exits as told) stands in for the CLI; the real CLI is only the trial of the slice (17.15).

| What | Proof | Row |
| --- | --- | --- |
| Config | each fault alone and all at once with its line; boundaries (`quiet_minutes`, `stop_minutes`); missing file; change on main read in the next round; settings materialized from main | CD1, CD2, CD58 |
| Identity and set | one system user fresh/old/replay; not a member; `set_of` names `conductor`; all fifteen Permissions (three allowed, twelve refused); chat via `chat::may` (16.8 column: `outbox` read and `claim`/`sent`/`failed`/`retry`/`drop`; `move` and every other chat verb refused); history by conductor; PM SQL uses `shen-yan` | CD3, CD4 |
| Tables, export, wake line | migrate at the merged-tree number, partial unique running index, model/version columns; replay, no export; one `CONDUCTOR` line an open note; closed gone; config fault is an `own_line` | CD5, CD6 |
| API and CLI | `GET /api/conductor`; close and `resume --new` by PM member or human only, refused for a member with Comment; closed note 409; `pm conductor` texts and `--all` | CD7, CD58, CD67 |
| Today kept | every command of 8 unchanged with the conductor off; manual PM dispatch and chat delivery | CD51, CD55 |
| Review loop | submit → reviewer by template order; no member role choice (no member vs busy) → note and its closing (CD66); pass → next task; all passed → PM; return → resume once; second return → CAUSE and no resume beside RETURNED; returned without author → dispatch | CD9–CD16, CD18–CD22, CD62 |
| Runtime choice | new run new session; resumes never cross runs; many roles never dispatched; todo issue not chosen; delivery chain; sprint result/retro | CD17–CD21 |
| Session | fake `claude`: argv, env, cwd, stdin prompt file 0600 and deleted after init (no token in argv), files 0600; first line; resume (real probe 6); init waited for synchronously, `permissionMode` must be auto else SIGINT; link at start and `agent_taken`; one process a session; missing agent file pre-checked | CD25–CD30, CD52, CD65 |
| Result and report | success → one report file and comment (as 4.9); PM result none; error none; no task UNPLACED; subtypes → status and note; denials; tokens from modelUsage, usd estimate, unknown never 0; usage file not counted twice; NO-REPORT suppressed for conductor sessions | CD31–CD34, CD53, CD63 |
| Signs and restart | one shared `Agents` snapshot: `find` and `since` (board `holder` alive/seen), running, ended, review, doing, returned, quiet after quiet_minutes, STALE after stop_minutes; a running session and an ended session of an open run kept across the 09:00 day change; adoption of a running child (spawn a fake child, reopen); pid gone with and without a result | CD29, CD41, CD43, CD73 |
| Hooks and settings | `node --test`: agent = `agent_id` or `PM_CONDUCTOR=1` and `agent_type != pm`; `pm hello pm`; `pool.sh up|down` with its verb in the words; `box.sh up|down|destroy` denied to an agent (incl. destroy for a conductor specialist), asked for a non-agent session (manual top-level or PM session); PM session allowed; manual top-level unchanged; manual subagent now also refused `pool.sh`; deny list with conductor folder; add-dir ledger; real hook inputs on start and resume in `probes.log` | CD35, CD36, CD70 |
| Worktree | empty field, missing folder, missing agent file (no spawn, no retry); never `git worktree add`; non-git folder not checked | CD37 |
| Budget, concurrency | warn once (words for tokens, money and both on one note a day); limit stops specialists only and PM wake is exempt; tokens and USD notes distinct with their words; running finish; day change at 09:00; raised limit; USD only with a price for every model, unknown rows and days without rows; slots and order evaluate→slot→claim; 10-minute note | CD38–CD40, CD58, CD61 |
| Retries and stuck | each row of 17.7's table incl. reviewer ended in review, returned task not resubmitted, PM wake failure with PM words, LOST without agent_id left to PM; backoff; count and reset; SIGINT/SIGTERM/SIGKILL order; test run going on no stop; max_hours; `pm conductor resume --new` gives the conductor the token; notes and their closing; nothing auto-restarts after a note | CD32, CD33, CD41, CD42, CD60, CD62 |
| PM session | wake for each PM kind; prompt says already registered (no `pm hello pm`); dedupe, gone and back, restart; busy waits; PM run state (no run → hello; own run kept → resume, no hello, no TAKEOVER; restart → hello take_over; manual run left alone); chat group in the PM wake; failed PM start marks keys failed; result no report | CD44–CD46, CD49, CD56, CD64, CD71, CD72 |
| Chat | ready false; idle/running/no run/retired; `how = wake` only; no-run and non-conductor member path via `pm conductor resume --new`; claim only right before start; failure, 3 tries, expired claim, no double send; mention relay | CD23, CD47, CD48, CD57 |
| Dispatcher | each problem of 17.10 with its typed action, `machine_act`, `by = conductor`; network note `error`; PM-owned leave a `MACHINE` line; `stuck` stays its owner's; no `pool.sh` | CD50, CD24, CD68 |
| Off/on | off at start, on→off with running, off→on on a state, manual PM | CD51 |
| Notices (18.6) | `SURFACE` is the PM's and `SURFACES` an own line the PM reads; the prompt reads the `Dispatch` answer's `notices`, `notices_more`, `notices_term` (up to five lines, rest counted, none when empty, resume none) — tested with 18.6 in T1448 | SN-104, SN-105 |

The trial of the slice (not a unit test): one task in review dispatched to a real `claude -p` with a read-only role on a scratch
issue, its report, tokens and link read back; then a resume of that session with `--agent`; then the same in auto mode with
one denied command, to see `permission_denials`.

### 17.14 Cases

The full table is `selfcheck/T1443-cases.tsv` (CD1 to CD73, each with its planned test in `tests/conductor.rs`, `tests/api` or
the hooks); the model of the rules against every row is `selfcheck/T1443-logs/model.py` and its log
`selfcheck/T1443-logs/rule-against-rows.log` (its summary gives the number of checks and fails). Summary:

| Group | Rows | What |
| --- | --- | --- |
| Config, identity, tables | CD1–CD8 | config and faults, conductor user and set, tables and export, wake line, API/CLI, today measured |
| Review loops and dispatch | CD9–CD22, CD66 | reviewer, several roles, no member role choice, next task, all passed, return, second return, returned without author, new run, many roles, todo issue, delivery chain, sprint boundary, blocked |
| Relay | CD23, CD24 | mentions of comments, DEAD-RUN |
| Sessions | CD25–CD37, CD65, CD73 | command line, prompt and token, init wait and permissionMode, link, signs and board holder, snapshot across 09:00, resume, report, retry lost/crash, subtypes, denials, hooks, settings, worktree |
| Budget, concurrency, stuck, restart | CD38–CD43, CD61, CD62, CD63 | token and USD budgets and words (incl. warn words), PM wake exemption, concurrency and order, quiet/stop, notes to PM, abnormal ends, NO-REPORT/UNPLACED/FILES, adoption |
| PM, chat | CD44–CD49, CD56, CD57, CD64, CD67, CD71, CD72 | PM wake, dedupe, PM run and token (second wake keeps run; restart hellos), already registered, chat member and PM, PM in the chat, idle wake, orders and close by role |
| Dispatcher, fallback, limits | CD50–CD55, CD58–CD60, CD68–CD70 | dispatcher actions and typed machine effects, off/on, look-alikes, audit and cost, refusal starts nothing, texts, install/auth, stuck paths, overlay/PM id, hook manual closure |

Notices (18.6) add no CD row: the conductor's part (the prompt lines read from the `Dispatch` answer) is tested in `selfcheck/T1448-cases.tsv` SN-104 and SN-105, and the wake kinds in SN-097..SN-103, SN-145, SN-146.

Valid look-alikes (must keep working): the manual PM with its Agent-tool subagents (CD51, CD52); a run whose agent id is a
subagent's; an agent's own subagents counted in its invocation, no separate run; a wake that does nothing (immediate empty
success, no report, sign per state); a template role that is `many` (pm) left to the PM; a manual session's hooks without
`PM_CONDUCTOR`; a `conductor.toml` absent on main (off).

### 17.15 Slices and order

| Slice | Content | Usable for | Hours | Needs |
| --- | --- | --- | --- | --- |
| **cd-1** | Tables and migration, conductor user and set, `conductor.toml` and load, `CONDUCTOR` wake line and notes, conductor session and invocation (fake `claude` tests), the shared `Agents` snapshot (`find` and `since`), link, result/report, hook predicate (`PM_CONDUCTOR`), settings file, `KillMode=process`, API/CLI read, **review dispatch, returned-without-author dispatch (CD16) and return resume, dispatcher duties** only; off by default | The service dispatches reviewers and, through CD16, authors of returned tasks without one, resumes those authors on a return, and does the dispatcher's duties; the PM only for judgment; turned on by one line of `conductor.toml`. A returned task whose author is a manual PM's subagent stays the manual PM's (17.4: no run that is not a conductor session is resumed); a return resume has reach in cd-1 through the authors CD16 starts | 4 to 6 | 1f, 1g-1 (reports), alive service; the 16 chat is not needed (judgment wakes go to `pm wake`) |
| **cd-2** | The PM session headless (wake, dedupe, hello/token, takeover, prompt "already registered"), the `pm.md` and skills' lines for `pm hello pm` and no Agent-tool dispatch (below), `pm conductor resume --new` and its `new_run` order, next-task dispatch, delivery chain, sprint retro, mentions and DEAD-RUN, budget and concurrency limits with their notes and the PM wake's exemption, retries and stuck incl. the PM session's notes, restart adoption, service auth (`EnvironmentFile`, note words) | The PM session is woken by the conductor only and does not call `pm hello pm` or dispatch with the Agent tool; the whole loop runs without the manual PM dispatching | 4 to 6 | cd-1; chat-1 for the user's talk (16.5) |
| **cd-3** | Chat outbox delivery for members and the PM, chat-wake, the skills' chat command lines (`pm-service`, `task-flow`), `docs/` where they speak of the PM dispatch; optional Bash sandbox after a measurement | The chat window and the conductor replace the PM workbench; the COBOL extension stays | 2 to 4 | cd-2; chat-1; chat-2 for the user's screen |

- **Order**: cd-1 after the switch and 1g-1; cd-2 with chat-1; cd-3 after chat-2. The service can be run with the conductor off
  until the first slice is tried; nothing of 1 to 16 waits for it.
- **Design of the texts** (P9): `.claude/agents/pm.md` and the lines of the skills `pm-service`, `task-flow`, `ec2-round` and
  `dispatcher.md` that say `pm hello pm` at the start of a session or that the PM dispatches with the Agent tool change in
  **cd-2**, in the same commit as the headless PM session that reads them (a headless PM must neither be told to call `pm
  hello pm`, which its own conductor-run makes `pm_active`, nor to dispatch with a tool it has not got); the skills' three
  lines for the chat commands (`pm chat send`, `inbox`, `give`) change in cd-3 with chat delivery. DESIGN 6's sentence gets its
  pointer to 17 (already in place), and 6.3 gets "when the conductor is on it is the dispatcher (17.10)".
- **Claims** of the code task: `tools/pm/core` (conductor, schema, wake, agents, permissions, reports, `machines/problems`
  typed action), `tools/pm/server` (`machine_act`, routes, loop), `tools/pm/cli`, `tools/pm/DESIGN.md`,
  `tools/pm/conductor.toml`, `tools/pm/conductor/settings.json`, `tools/pm/units`, `tools/pm/install.sh`; no change to
  `tools/pm/api` (the existing `Request::NewRun`, `Hello`, `LinkRun`, `Dispatch`, `Machine`, `ChatDelivery` are used);
  cd-2 also `.claude/agents/pm.md`, `.claude/skills/pm-service.md`, `.claude/skills/task-flow.md` (the hello and dispatch
  lines); cd-3 also `.claude/skills`, `docs/`.

### 17.16 Known limits

- One machine, one Unix account: no container, no login; the conductor's boundary is what 2.4 already says (rules stop slips,
  not intent).
- Bash sandboxing is not turned on; an unsandboxed retry after a denial is the classifier's or auto mode's decision as today.
- The agent file, skills and rules are those of the task's branch (worktree), not of `main`; a branch older than a change of an
  agent file runs the older one until it is merged.
- A session is never attached to a terminal while the conductor may use it; `claude --resume` for looking is for a session
  whose run ended or while the conductor is off.
- The classifier of auto mode costs a call per reviewed action and needs a supported model; without it the conductor refuses
  to run (note `config`) rather than run in Manual.
- `total_cost_usd` and `--max-budget-usd` are estimates of the CLI's price table, not `pm price`; only tokens are counted
  always, USD only with `pm price` for every model of the day.
- A session's token lives in its Claude Code transcript (`~/.claude/projects/<project>/<session>.jsonl`, 0600) as its first
  user line for as long as the transcript exists, as today's subagent transcripts do; the prompt file is deleted after init.
- The PM session's own conversation grows across wakes (resume); it compacts by Claude Code's auto window as a long session
  does; a new PM session is made only when the user or the PM starts one or the session is lost.

## 18. Public-surface notices

**A task that changes something another task relies on announces it in its Result; the service keeps one notice for each changed surface and puts the notices that concern a task where its agent and its reviewer read them.** The project has no cross-task bulletin: the shared surfaces (grammars, lowering, Java mirror, message and UCA codes, rule tables, tools) are listed by `design/interfaces.tsv` and `design/interfaces.md` (T1447), and a notice is the one line of that kind that other tasks must not miss. A notice never refuses a change, a dispatch or a submit: it is stored, named in the brief and in the wake, and shown on the screens. The notices live in the service only (18.10).

### 18.1 The Public surface block in a Result

The Result of a task is the issue's `Result` section (3.4). **A task whose template task has `written = true` writes a `Public surface:` block in it**; it is read at `submit` and at a hand-over by `Request::Move` (18.4). A task whose `written` is false is never read for a block: a block another task left in the Result is not taken for its own, and a malformed line there is not refused.

A block starts at a line which begins at column 0 with `Public surface:` outside a ``` fence. **The last top-level block of the Result counts** (a task that adds its Result to the end of the one before has its own block last). It is one of two forms:

```
Public surface: none
```

or the opening line alone, followed at once (no blank line) by one to twenty lines which begin with `- `:

```
Public surface:
- surface: grammar.cobol | fronts: check, graph | dialects: MF, IBM | codes: UCA040
- files: crates/cobaltite-core/src/messages.rs | fronts: run, compiled, java | dialects: all
```

- **The ids are those of `design/interfaces.tsv`** (T1447, page `design/interfaces.md`): a surface id is `<area>.<name>`, a lower-case letter, then lower-case letters, digits and `_`, then at least one `.` with a non-empty segment of lower-case letters, digits and `_` (regular expression `^[a-z][a-z0-9_]*(\.[a-z0-9_]+)+$`; `grammar.cobol`, `messages.uca`, `ir.undefined`, `ir.place.size`). A task design names the surfaces it touches in the `Interfaces touched` block (`design/README.md` 8); the `Public surface` block of its Result announces which of them changed and how (this service is not itself in the inventory: its code tasks use `files`, not `surface`).
- **One line is one notice.** Fields stand in one line separated by ` | `, each as `field: value`. The fields are `surface`, `files`, `codes`, `fronts`, `dialects`; a line may leave out `surface`, `files` and `codes`, and the fields it gives stand in any order. The block ends at the first line which does not begin with `- ` (a blank line included).
- `surface` is one surface id per line. `files` is one or more paths or claim patterns (5), relative to the repository root, separated by commas: `*` within a name, `**` any folders, a folder takes all in it. There is no upper limit on the number of paths; the catalog paths of a surface are added afterwards (so `grammar.cobol` keeps its eleven paths). At least one of `surface` and `files` is given.
- `codes` is message or UCA codes separated by commas, or `none` (stored as `[]`); left out, it is empty. A code is a letter followed by 1 to 39 letters, digits, `_` or `-` (2 to 40 characters; regular expression `^[A-Za-z][A-Za-z0-9_-]{1,39}$`: `UCA040`, `MISSING-0012`). Stored upper-cased, without a repeated code, in written order.
- `fronts` is one of the fronts of `design/interfaces.md:42`: the execution fronts `run`, `compiled`, `java` and the analysis fronts `check`, `lint`, `graph`, `format` (any case written), the seven in the order `run, compiled, java, check, lint, graph, format`; or `all`, which is stored as those seven in that order; or `none`, stored as `[]`; separated by commas, without repeats, stored in that order. Required.
- `dialects` is `all` (stored as `["all"]`), `none` (stored as `[]`), or dialect names as the guide writes them, separated by commas: a letter followed by letters, digits, `_` or `-`, optionally `:` and a version of letters, digits, `.`, `_`, `+`, `-` (regular expressions `[A-Za-z][A-Za-z0-9_-]*` and `[A-Za-z0-9._+-]+`: `MF`, `IBM`, `GC`, `ISO`, `FUJITSU`, `ORACLE`, `CICS`, `MF:VC-9.0`); the name is upper-cased, the version kept as written; without repeats, first occurrence kept. Required. `fronts: none` and `dialects: none` go together, and `all` or `none` stands alone in its field (codes included).
- **The catalog in force** (18.3): when a `surfaces` setting exists, a `surface` id must be in the catalog (an id not in it is refused, 18.4); its paths are added to `files` (after the explicit ones, no repeat) and its consumers are the notice's `consumers`. When there is no setting (no catalog), a surface id of the id form is kept as written, `files` is required and `consumers` is empty.

### 18.2 The tables and the migration

**One new SQL file at the next free number of the merged tree:** on the merged tree that is `0008.sql` after roles `0006` and files `0007` (16.3, 17.3; `core/migrations/` has no holes), and the chat is `0009.sql` after it. It creates two tables; no table of before is changed. Both are listed in `schema::TABLES` with `item: Some("task")` (`[Table; 37]` on the merged tree), so the history notes every write in `change.fields` and `history::replay` gives the same rows; `ledger::side::TABLES` (the export of 11.7) is **not** changed; the two go into `NO_WORK` of `core/tests/ledger.rs` (`[(&str, &str); 15]` on the merged tree, reason `surface notices live in the service only`). `ledger::side::each_table_of_an_item_is_written` (`core/src/ledger/side.rs:425-445`) also gains the two names in its `elsewhere` list with the same reason, since neither is written to the ledger files.

```sql
CREATE TABLE surface_submit (
  number INTEGER PRIMARY KEY,
  at INTEGER NOT NULL,                -- submitted
  task TEXT NOT NULL,                 -- T1448-3
  issue TEXT NOT NULL,                -- T1448
  round INTEGER NOT NULL,             -- round of the task at this submit (for display; not unique)
  result_version INTEGER NOT NULL,    -- version of the Result section read; 0 when there is none
  result_line INTEGER NOT NULL,       -- 1-based line of the block; 0 when there is no Result section
  user TEXT NOT NULL,                 -- the author (member id); also for submit --for
  commits TEXT NOT NULL DEFAULT '[]', -- JSON: the commits named with submit --commit ([] for a Move hand-over)
  none INTEGER NOT NULL DEFAULT 0 CHECK (none IN (0, 1)),
  state TEXT NOT NULL CHECK (state IN ('pending', 'accepted', 'superseded')),
  accepted INTEGER
) STRICT;
CREATE UNIQUE INDEX surface_submit_pending ON surface_submit (task) WHERE state = 'pending';

CREATE TABLE surface_notice (
  number INTEGER PRIMARY KEY,
  submit INTEGER NOT NULL REFERENCES surface_submit (number),
  task TEXT NOT NULL,
  issue TEXT NOT NULL,
  surface TEXT NOT NULL DEFAULT '',    -- id of design/interfaces.tsv; '' when files only
  paths TEXT NOT NULL DEFAULT '[]',    -- JSON: the files of the line (with the catalog paths of surface)
  codes TEXT NOT NULL DEFAULT '[]',    -- JSON: upper-cased codes
  fronts TEXT NOT NULL DEFAULT '[]',   -- JSON: fronts in the order of 18.1
  dialects TEXT NOT NULL DEFAULT '[]', -- JSON: as written, name upper-cased
  consumers TEXT NOT NULL DEFAULT '[]',-- JSON: the surface's consumers from the catalog
  text TEXT NOT NULL                   -- the "- " line as written
) STRICT;
CREATE INDEX surface_notice_submit ON surface_notice (submit);
```

- There is no `UNIQUE (task, round)`: a round is not advanced by `skip`, `take_back`, `put_back` or `open_after` (only `finish_return` and `reopen` advance it), so a task can hand over twice in the same round. The partial unique index `surface_submit_pending` is the database rule that one task has at most one `pending` hand-over; the supersede-before-insert of 18.4 keeps it.
- A `surface_submit` row is one hand-over: `pending` while the task is in `review` (`accepted` null), `accepted` from its pass (or at once when the hand-over puts the task into `done`, 18.4), `superseded` when the task is returned, left out or dropped, its issue is dropped, or it hands over again (18.4). `none = 1` is a hand-over whose block was `Public surface: none`: it makes no `surface_notice` row and still takes part in the reuse rule (18.4).
- The notices of a submit are its rows of `surface_notice`; their state is that of their submit. A write of a submit and its notices is in the same transaction and change row as the submit (`verb = submit`, `item = task`); `pass` writes the state of the pending submit and its notices in the pass's change row; `return`, the leaving-out and the hook of 18.4 do the same in theirs.
- The result version and line are kept for the reuse rule: a block which was already another task's in the same version of the Result is not this task's.

### 18.3 The catalog `design/interfaces.tsv`

`design/interfaces.tsv` (T1447; page `design/interfaces.md`) is read from `main` only, as roles, words, templates, `workflow.toml` and `epics.toml` are.

- **What reloads the files of `main`** is `server/src/load.rs::state`: `git rev-parse <revision>:tools/pm` **and** the object id of `design/interfaces.tsv` (`git rev-parse <revision>:design/interfaces.tsv`, or the word `absent` when `ls-tree` finds no such file), joined as one string. `look_at_main()` (`server/src/lib.rs:214-227`) compares that string, so a commit that changes only `design/interfaces.tsv` reloads it. A test (`server/tests/notices.rs`) commits only `design/interfaces.tsv` to the repository of the test and calls `look_at_main()`.
- **Loading**: `load::surfaces(repository, revision) -> Result<Option<String>>` asks `ls-tree --name-only <revision> -- design/interfaces.tsv`; when it finds the file it reads `git show <revision>:design/interfaces.tsv` and `Service::load` sends `Request::LoadSurfaces { text }` (in the same loop as workflow, epics and people; at start, with `pm template load` and on reload). `requests::apply` checks it and keeps it with `keep_version(..., "setting", "surfaces", text)` (`surface::SETTING = "surfaces"`). The newest version is the catalog in force; `surface::catalog(tx)` reads it (a small file, parsed at use).
- **No file on `main`**: `load::surfaces` gives `None`, no request is sent and **the catalog in force before stays in force** (as `workflow.toml` does, 4.1); on a fresh service with no file ever loaded no `surfaces` setting exists ("no catalog"), and 18.1 applies. A file removed from `main` after a load therefore keeps the last catalog; no line is written.
- **Columns** (first non-comment line, tab-separated): `surface`, `paths`, `consumers` are required by name; the other columns of the file (`contract`, `required`, `evidence`) are ignored; `#` lines and empty lines are ignored. `surface` is the id of 18.1 (`<area>.<name>`). `paths`: one or more paths, directory prefixes or globs, `;` separated (the reading of `design/interfaces.md`). `consumers`: tokens separated by `;` (the fixed set of `design/interfaces.md`: `parser`, `semantics`, `ir`, `run`, `compiled`, `java`, `check`, `lint`, `graph`, `format`, …).
- **Faults**, each with its line, `design/interfaces.tsv:<line>: <words>`: `no column <names>.` (the header lacks one of `surface`, `paths`, `consumers`, named in that order and joined by `, `; rows are then not read); `the header line is missing.` (line 1; no header line at all); `<n> columns, the header has <m>.` (a row has a column count other than the header's, too few or too many); `surface "<id>" is not an id (small letters, digits, . and _, as grammar.cobol).`; `surface <id> is given twice.`; `surface <id> has no path.` A bad line gives at most its first fault; every bad line gives its fault in line order. If there are faults the whole file is refused: the catalog in force stays, and `pm wake` shows one own line (kind `SURFACES`, `item` and `key` empty, `since` null) with the faults joined by `; ` and, after one space, `The one before stays in force` (no full stop, the exact words of `WORKFLOW` at `server/src/lib.rs:182-183` and 4.1). The line is replaced or removed by the next load without faults; no fault writes no line.
- (The full inventory validation — consumer set, `required` selectors, `evidence` files — is T1447's and `tests-for.py`'s; the service checks only what it uses.)
- A notice stores the paths and consumers of its surface as they were in the catalog in the transaction of its hand-over (`submit` or `Move` hand-over, 18.4); a later change of the catalog changes no stored notice.

### 18.4 Submit, pass, return and the order of checks

One module `core/src/surface.rs` answers every question of this section: the parser of the block and the catalog, the check at `submit` and at a hand-over by `Move`, the writes of `submit`, `Move`, `pass` and the draft of `submit --try`, the settle of 18.4, the relevance of a task, the search of the command and the lines of brief, dispatch, wake and prompt. No other place parses the block or matches paths; path overlap is `claims::overlap` (core/src/claims.rs) and nothing else.

**Two ways to hand a written task over run the same check**: `work::submit` (`POST /api/tasks/{id}/submit`, `pm submit`) and `change::hand_over` (`POST /api/tasks/{id}/move` with the workflow's `submit` transition, from the screen's Move menu; `core/src/change.rs:734-777`, reached by `change::shift` at `change.rs:575`). The check is one function `surface::check(tx, task) -> Result<Parsed>` used by both; a refusal is the same in both places: `surface_invalid` (422), message `{task} is not handed over:`, details the fault lines below; nothing is written (no state, no end of session, no commit link, no `Submitted` entry, no `surface_submit`, no `surface_notice`); the task keeps its state and round.

**At `submit`** (`work::submit`), after `way_there`, the checks of the delivery and before `end_session` and the change of state:

1. If the template task has no `written`, nothing is parsed and no row is written; the answer's `notices` is 0.
2. Otherwise the last top-level block of the issue's `Result` section is read with the catalog in force (18.3) and checked; **every fault is collected**, not only the first. The reuse rule: when the Result section exists and another task of the same issue has a `surface_submit` (in any state, `none` included) with the same `result_version` and `result_line`, the block belongs to that task (the Result text was not changed since its submit) and is refused as missing.
3. Any fault refuses as above; nothing is written.
4. When the block is valid: pending submits of the same task (any round; normally none, since the hook of this section already settled them) are first set `superseded`; one `surface_submit` row and one `surface_notice` row per item are inserted. `state` is `pending` when the new state of the task is `review` (the template task has reviewers), and `accepted` (`accepted = now`) when it is `done` (no reviewer). `user` is the author (`author.user`, also for `--for <user>`), `commits` are `submit.commits`, `round` is the task's round. The answer's `more` carries `notices`: the number of notices made (0 for `none`).

**At a hand-over by `Move`** (`change::hand_over`, categories `Doing -> Review | Done`): after `desk.judge` and the delivery confirmations, before `end_session` and the change of state, the same check (2) and (3) run. When valid, the row is written as in (4) with `state` `pending` if the new state is `review` and `accepted` if it is `done`; `user` is the open author assignment of the task, or the user who moves it when the task has none; `commits` is `[]`; `round` is the task's round. Nothing of the block is read for a non-written task (its `notices` is 0).

**`pm submit --try`** (`POST /api/tasks/{id}/submit/try`): `server/src/lib.rs::try_submit` takes the template checks' lines and appends, after them, the fault lines of the same check (2) (or the reuse line, or `The Result has no Public surface block: …`); nothing is written. A submit whose proof check fails and whose block is faulty refuses at step 3 (`surface_invalid`) before `checks::hold` (which runs after `requests::apply` in `store::change`).

**At `pass`** (`work::pass`, and `change::shift`'s `Review -> Done` arm at `change.rs:576-581`): `surface::accept(tx, task, now)` sets the task's pending submit to `accepted` with `accepted = now` (and so its notices) **before** the task state is set to `done`; the answer's `more` carries `notices`: the number accepted (0 when there is none, e.g. a non-written task). A pass refused by the rules of the task writes nothing (the pending notice stays pending).

**One function settles every other leave of `review`: `surface::settle(tx, task)`** sets every `pending` submit of `task` (and so its notices) to `superseded`. It is called by **`Tx::set_item` (`core/src/rows.rs:415-464`)** immediately after a task's `state` field is written and changed from `review` to any other value (`own == Some("task")`); every writer of a task state passes through it — `work::submit`, `pass` (which accepted first, so nothing is pending), `give_back` and `finish_return` (`work.rs:1609-1694`), `skip` (`work.rs:1697-1738`), `open_after` (`work.rs:1186-1206`, which resets later tasks from `review` to `todo` and is called by `submit`, `hand_over`, `finish_return` and `reopen`), `reopen` (`work.rs:1742-1776`), `change::shift`'s put-back (`change.rs:598-602`) and `change::begin`, `delivery`, `keep::keep` (the switch to service, `core/src/keep.rs:154`), `switch` (`core/src/switch.rs:225`), the mirror pass (`ledger/apply.rs`) and `Request::SetMode` to service (`requests.rs:55`). `take_back` (`change.rs:604-609`) sets `todo` from `out`, where no submit is pending, so it changes no notice.
- **Dropping an issue** does not change its tasks' states (`work::set_state`, `work.rs:1946-1958`, only releases their assignments), so `work::set_state` calls `surface::settle_issue(tx, issue)` when the issue is set to `Dropped`: every `pending` submit of every task of the issue is superseded. A blocked issue keeps its pending submits (work resumes when it is unblocked). `delivery::dropped` (`delivery.rs:364-374`) is "the issue left its delivery", called by `set_state` for a carried issue; it changes no task state and settles nothing itself. `delivery::give_up` (`delivery.rs:508-530`) releases the assignments of the delivery's tasks and changes no task state; `delivery::push` (`delivery.rs:441`) refuses while any task is not `done`/`skipped`, so no pending submit stands there.
- `reopen` leaves accepted notices accepted; a later round adds new rows when it passes.
- `Done.more.notices` (the flattened answer key `notices`, integer) is written in the answers of `Submit`, `Pass` and `Move`: `Submit` and a `Move` hand-over: the number of notices made (0 for `none` or a non-written task); `Pass` and a `Move` pass (`Review -> Done`): the number accepted (0 when none); any other `Move` transition: 0. (It is the map key `more["notices"]`, not the `Done.notices` field of 16.)

**The reuse of a block.** For a written task whose Result has no block and no earlier block of its own, the submit is refused with the block missing. Two written tasks of one issue therefore each write their own block, or `Public surface: none`: after the first task has handed over, the second one whose Result text did not change is refused, because the block (`none` included) at that line in that version of the Result was the first task's. Rewriting or adding to the Result makes a new version and is accepted (a `none` rewritten as its own `none` accepted with 0 notices). A task resubmitted in a new round with an unchanged Result (its own earlier block) is accepted; the old submit is `superseded`. The same holds after a `skip`/`take_back` in the same round.

**The fault lines of `surface_invalid`**, each as a detail of the refusal (`{k}` is the item's number from 1, `{v}` a value as written, `<line>` the line in the Result):

| When | Line |
| --- | --- |
| No block (outside ``` fences) | `The Result has no Public surface block: write "Public surface: none", or one "- " line for each changed surface.` |
| A block used by another task in the same Result version | `The Public surface block at line <line> was <other>'s in version <n> of the Result: write this task's own block, or "Public surface: none".` |
| `Public surface: none` followed by a `- ` line | `Public surface: none takes no item: write one or the other.` |
| `Public surface:` with no `- ` line at once | `Public surface has no item: write "Public surface: none", or one "- " line for each changed surface.` |
| Other text after `Public surface:` | `Public surface: write "Public surface: none", or one "- " line for each changed surface; it has "{rest}".` |
| More than 20 items | `Public surface has {n} items: at most 20.` |
| A line longer than 2000 characters | `Public surface, item {k}: the line is longer than 2000 characters.` |
| A part without `:` | `Public surface, item {k}: expected field: value, got "{part}".` |
| A field not in the list | `Public surface, item {k}: unknown field "{key}": fields are surface, files, codes, fronts, dialects.` |
| A field twice | `Public surface, item {k}: {key} is given twice.` |
| Empty value after the colon | `Public surface, item {k}: {key} is empty.` |
| Empty element in a list (`,,` or a trailing comma) | `Public surface, item {k}: {key} has an empty value: separate with commas.` |
| Neither `surface` nor `files` given | `Public surface, item {k}: name surface or files.` |
| `surface` with commas | `Public surface, item {k}: surface takes one id; write one item for each.` |
| `surface` not of the id form | `Public surface, item {k}: surface "{v}" is not an id of design/interfaces.tsv (small letters, digits, . and _, as grammar.cobol).` |
| `surface` not in the catalog in force | `Public surface, item {k}: surface "{v}" is not in design/interfaces.tsv: see design/interfaces.md.` |
| No catalog in force and no `files` | `Public surface, item {k}: files is missing: name files, or add the surface to design/interfaces.tsv.` |
| A path with a space | `Public surface, item {k}: files has "{v}": no spaces; separate with commas.` |
| A path absolute or with `..` | `Public surface, item {k}: files has "{v}": paths are relative to the repository root.` |
| `fronts` left out | `Public surface, item {k}: fronts is missing: write run, compiled, java, check, lint, graph, format, all or none.` |
| A front not of the seven | `Public surface, item {k}: fronts has "{v}": write run, compiled, java, check, lint, graph, format, all or none.` |
| `all` or `none` with others | `Public surface, item {k}: {key} has {v} with others: write {v} alone.` (`{v}` is `all` or `none`, `{key}` is `fronts`, `dialects` or `codes`: `fronts has all with others: write all alone.`, `fronts has none with others: write none alone.`) |
| `dialects` left out | `Public surface, item {k}: dialects is missing: write all, none, or the dialects the change touches.` |
| A dialect not of the form | `Public surface, item {k}: dialects has "{v}": write all, none, or a name such as MF, IBM, MF:VC-9.0.` |
| `fronts: none` with a dialect, or `dialects: none` with a front | `Public surface, item {k}: fronts is none, so dialects must be none.` / `Public surface, item {k}: dialects is none, so fronts must be none.` |
| A code not of the form | `Public surface, item {k}: codes has "{v}": a code is letters, digits, _ and - (UCA040, MISSING-0012).` |
| `codes: none` with others | `Public surface, item {k}: codes has none with others: write none alone.` |

Paths are normalized before they are stored: `./`, empty segments and a repeated path removed. The order of `files` is that written, with the catalog paths of `surface` after the explicit ones without a repeat. All faults of one submit are given in item order and, within an item, in the order of the rows of the table above (for example a field that is not in the list before a field with an empty value; a surface not in the catalog before its path; `fronts` before `dialects` before `codes`).

No other refusal comes from a notice: a task that matches one is dispatched, started, submitted, moved and passed exactly as one that does not. A submit or move which was refused leaves the task in its state, the round unchanged and no `surface_submit` or `surface_notice` row.

### 18.5 Reading notices: API, command and screens

**`GET /api/notices`** (read; no token; masked as any read): its query is parsed as name/value pairs like `leads.rs::resolve` (`server/src/leads.rs:29-42`), with `q` repeatable (one term, all must match), `task`, `issue`, `state` (`accepted` by default; `pending`, `superseded` or `all`), `after` (a number: notices with a smaller number), `limit` (1 to 200, default 50). A name not in that list is 400 `bad_request` `{name} is not known: q, task, issue, state, after, limit.`; a bad `limit` (not a number or outside 1..200) is 400 `bad_request` `limit is a number of 1 to 200.`; a bad `after` is 400 `bad_request` `after is a number.`; a bad `state` is 400 `bad_request` `state is accepted, pending, superseded or all.` Answer `{head, notices: [SurfaceNotice], next}`.

- **Order**: every list of notices is newest **by `number` descending** (the notice's own sequence; `accepted` is not an order key, and a pending notice's null `accepted` changes nothing). `after` keeps notices with `number < after`; `next` is the number of the last shown when more stand after it, else null. So paging never loses a notice when the order of acceptance differs from the order of hand-over.
- The types stand in `api/src/notices.rs`: `SurfaceNotice`, `SurfaceNoticeState` (`pending`, `accepted`, `superseded`), `SurfaceNoticesAnswer`, `SurfaceNoticesQuestion`, and come into `web/src/api/types.ts` by the ts-rs test (`api/src/board.rs:421-438`). The names are distinct from `pm_api::board::Notice`/`NoticeCode` (`board.rs:106`), which the screens already use for their warnings.

```json
"SurfaceNotice": { "number": 3, "task": "T1447-2", "issue": "T1447", "state": "accepted", "round": 1,
  "user": { "id": "zhang-heng", "name": "张衡" }, "commits": ["1a2b3c4d5e"], "surface": "ir.reports",
  "files": ["crates/cobaltite-ir/src/reports.rs"], "codes": ["UCA040"],
  "fronts": ["run", "java"], "dialects": ["MF", "IBM"], "consumers": ["ir", "run", "java", "check"],
  "text": "- surface: ir.reports | fronts: run, java | dialects: MF, IBM | codes: UCA040",
  "submitted": 1798750000, "accepted": 1798750100 }
```

(`ir.reports` is the row of `design/interfaces.tsv` with the surface, one path and the four consumers written there.)

**A term** matches a notice when any of these holds: `surface` equals the term; the term is an id of the catalog in force and one of its paths overlaps one of the notice's `files`; the upper-cased term is one of `codes`; or the term as a claim pattern overlaps one of `files` (`claims::overlap`, so an exact file, a folder and a glob match as claims do). Surface ids and paths are compared as written (case-sensitive); codes without case.

**`pm notices [<term>…] [--state …] [--task …] [--issue …] [--after …] [--limit …] [--json]`** is a read without a token. A notice is two lines:

```
#3 T1447-2 accepted ir.reports · run, java · MF, IBM · 1a2b3c4d5e · zhang-heng · 01-02 04:40
  files: crates/cobaltite-ir/src/reports.rs · codes: UCA040 · consumers: ir, run, java, check
```

- The first line: `#{number} {task} {state} {label} · {fronts} · {dialects} · {commit} · {user} · {time}`. `label` is `surface` when there is one, else the first path; `fronts` and `dialects` are joined by `, `, an empty list is `none`, `["all"]` prints `all`; the commit is the first ten characters of the first commit, `no commit` when none; the time is `accepted`, or `submitted` while pending, as `MM-DD HH:MM` local.
- The second line has `files:` always, `codes:` and `consumers:` only when not empty, joined by ` · `.
- When `next` is not null the last line is `… more: pm notices` followed by the terms and the options given (`--state`, `--task`, `--issue`, `--limit` as given) and `--after {next}` in the place of an `--after` already given or after them when none: with no terms or options it is `… more: pm notices --after 42`; with `tools/pm/**` it is `… more: pm notices tools/pm/** --after 42`.
- Empty answer, exit 0: with terms, `No surface notice matches {terms joined by a single space}.`; without terms and without any of `--task`, `--issue`, `--state`, `--after`, `No surface notices yet.`; without terms but with any of those filters, `No surface notice matches.`
- The command is added to `WITHOUT_TOKEN` (`cli/tests/commands.rs:273`) and the session of `cli/tests/commands.txt`, which compare the command list with `--help`.

**`GET /api/issues/T####`** keeps its `notices` (the board warnings of 7.6: `{item, code, text}`) unchanged, and adds `surface_notices` (the notices of its tasks, every state, newest by number first) and `relevant_notices` (accepted notices of **other** issues, `notice.issue <> issue`, which match the issue's claims, newest by number first, at most 20). On `api/src/board.rs::Issue` these are `surface_notices: Vec<SurfaceNotice>` and `relevant_notices: Vec<SurfaceNotice>` (`screens::issue`, `core/src/screens.rs:493-644`).

**`GET /api/items/<id>?with=notices`** adds `notices` (`Vec<SurfaceNotice>`), newest by number first, every state: of a task its own; of an issue those of its tasks; of a sprint those of the tasks of its issues (`sprint_issue`, `chosen = 'not'` included: an issue finished in the sprint counts in it) and of its own tasks; of a delivery those of the tasks of the issues it carries (`issue_link` with `planned = 0`, 4.5) and of its own tasks. The refusal of an unknown `with` names `notices` in its list (`core/src/read.rs:160`). **`GET /api/deliveries/{id}`** (`core/src/wake.rs:910`) adds `notices` with the same contents as `with=notices` for a delivery.

**`pm show <id>`** asks for `notices` with the other parts of `/api/items/{id}` (`cli/src/main.rs:571-576`); for `B###` it reads `/api/deliveries/{id}`, which already has `notices`. Below the texts, only when there are some: `Public-surface notices: {n}`, then the two lines of each (18.5, state in the first line: `pending`, `accepted`, `superseded`).

**The screen 9.3** shows the block 公共面公告 as written there: states `待评审`, `已公告`, `已取代`; front labels `run` 运行, `compiled` 编译, `java` Java, `check` 检查, `lint` 静态检查, `graph` 图分析, `format` 格式化; dialects as stored (`MF`, `IBM`, `MF:VC-9.0`), `all` as `全部`, an empty list as `无`. Nothing on the screen edits a notice. The issue's `relevant_notices` stand on the issue page below the block; on a task page **相关公告** lists `surface::relevant(task)` assembled from the same answer: the accepted notices of `surface_notices` of the other tasks of the issue plus `relevant_notices`, deduplicated, newest by number, at most 20 (the same list the brief carries, 18.6).

### 18.6 The brief, the dispatch, the conductor's prompt and the wake

**One function** `surface::relevant(tx, task) -> (Vec<SurfaceNotice>, more)`: the accepted notices whose `files` overlap any claim pattern of the task's issue (`claim` of the issue, `claims::overlap`), the task's own notice excluded (notices of sibling tasks of the same issue included), newest by number first, at most 20; `more` is how many stand beyond 20. No claim, or no accepted notice: empty. `pm brief`, `POST /api/dispatch`, the conductor's prompt and `pm wake` all call it; no other place matches notices to a task.

**The term of an issue** for the more lines of brief and dispatch is its first claim pattern: the first row of `SELECT pattern FROM claim WHERE issue = ?1 ORDER BY pattern`, or `""` when the issue has no claim (then `relevant` is empty and no more line is printed).

- **`GET /api/brief`** gains `notices` (the list), `notices_more` and `notices_term` (the term of the issue) for the token's task; with no task the answer is as before (no such key). `pm brief` (`cli/src/show.rs::brief`, 881-975) prints the section at the top: after the two header lines (`You are …`, `Give this with every command: …`), the task line and the issue line, and their optional `First, …` and `Priority, …` lines, and before `## Brief (version …)` (also when the Brief is empty: it stands before the first section that follows, or at the end); no section when both are empty:

```
## Public-surface notices (25)
  #3 T1447-2 accepted ir.reports · run, java · MF, IBM · 1a2b3c4d5e · zhang-heng · 01-02 04:40
    files: crates/cobaltite-ir/src/reports.rs · codes: UCA040 · consumers: ir, run, java, check
  … 5 more: pm notices tools/pm/**
```

  The heading's number is shown plus `more` (here 20 lines, cut to the first, and 5 more = 25); the last line is printed only when `more > 0`, with `notices_term` as the term, and reads `  … {more} more: pm notices {term}` (with no claim there can be no more).
- **`POST /api/dispatch`**: the answer's `more` gains `notices`, `notices_more` and `notices_term` (the same call and term, for the dispatched task; the duty does not change it). `pm dispatch` (`cli/src/main.rs:450-455`) prints, after the two lines it prints today (`{task} → {who}, run {run}` and the `first line for its agent: …` line) and only when `notices` is not empty:

```
Notices for T1448-3 (they changed what it claims; name them in its brief):
  #3 T1447-2 accepted ir.reports · run, java · MF, IBM · 1a2b3c4d5e · zhang-heng · 01-02 04:40
    files: crates/cobaltite-ir/src/reports.rs · codes: UCA040 · consumers: ir, run, java, check
  … 5 more: pm notices tools/pm/**
```

  The heading says 20 shown + `notices_more` (same rule as brief; the block above is cut to the first notice); the last line has `notices_term`. **A refused dispatch** answers with the refusal only (no `notices`, `notices_more` or `notices_term`) and the CLI prints no notices block. The PM writes the lines that concern the author into the brief section itself when the brief must say what expects what (task-flow, "Before dispatch").
- **The wake** (`core/src/wake.rs`): `KINDS` (`wake.rs:213`) gains `SURFACES` right after `WORKFLOW` and `SURFACE` right after `NOBODY`. On the merged tree `KINDS` is `[&str; 40]` after 6.1a (with 16's `CHAT`, `CHAT-UNPLACED` after `RESUME` and before `DEAD-RUN`, 1g-1's `FILES`, `REPORTS`, `NO-REPORT`, `UNPLACED`, 2.7's `AGENTS`, these `SURFACES` and `SURFACE`, and 6.1a's watchdog kinds; the order of 6.1a is the one).
  - The catalog fault is one own line of kind `SURFACES` (`Service::say` in `server/src/lib.rs:174-206`, `item` and `key` empty, `since` null), words = faults joined by `; ` + ` The one before stays in force` (18.3).
  - `SURFACE`: for each task which has a `RETURNED`, `REVIEW` or `NOBODY` line in the same wake — either `RETURNED` line (`wake.rs:484` "was not told of the return" and `wake.rs:658` "returns, nobody at it") — with `relevant` not empty, one `SURFACE` line is added: `item` the task, `key` the task's key as that line has it (e.g. `code`), `since` the accepted time of the newest matching notice (the first, highest number); words:
    - one notice and no more: `{n.task} changed what you claim ({label}; {fronts}; {dialects}; {commit}): name it in the brief (pm notices {term})`
    - more: `{n.task} changed what you claim ({label}) and {k} more: name them in the brief (pm notices {term})` (`k` = the other notices and `more` together)

    `label` is `surface` or the first path; `term` is `surface`, else the first path, else the first code, else the task id; `fronts` and `dialects` are joined by `, ` or `none` (`all` prints `all`); `commit` as in 18.5. A task with none of those three lines gets no `SURFACE` line, also when a notice matches it.
- **The conductor (amendment to 17, for T1443's code):** the row `SURFACE` of the 17.4 table: conductor nothing (the prompt and the brief carry the notices), PM yes; `SURFACES` is in the PM's own-lines row. In 17.5, the prompt of a new specialist session gets after `Read the brief first.`, when the Dispatch answer's `notices` is not empty, the lines:

```
Public-surface notices for {task} (name them in the brief or ask the PM):
  #3 T1447-2 accepted ir.reports · run, java · MF, IBM · 1a2b3c4d5e · zhang-heng · 01-02 04:40
  … {rest} more: pm notices {notices_term}
```

  at most five notices, **one line each as the notice line of 18.5 (no second line)**, the rest (the notices not shown and `notices_more`) counted in `… {rest} more` with `notices_term`; no lines when `notices` is empty, and the prompt is as today. The resume prompt carries none (the session has its brief). The conductor reads `notices`, `notices_more` and `notices_term` from `Request::Dispatch`'s answer; no new request.

### 18.7 The skills: read before, write the block, read in review

`.claude/skills/task-work/SKILL.md` gains, after "## Before you report" or beside "Case table before the code" (a section of its own):

```
## Public surface: read before coding, and write in your Result

- Before the first change, read the notices for what your issue claims: `pm notices <claim>` for each claim, and the section `## Public-surface notices` at the top of your brief (it lists the accepted notices that match your claims). The `SURFACE` lines of `pm wake` are the same for the PM; `SURFACES` tells that design/interfaces.tsv on main has a fault and the catalog before stays in force.
- When your change will alter what another task relies on (a surface of `design/interfaces.tsv`, a message or UCA code, a shared file) and no notice answers what that task expects, ask the PM before you code: `pm comment T#### "…"`. Do not guess and do not quietly change another task's contract.
- Every task whose template task is written (`written = true`) puts a `Public surface:` block in its Result (`pm result -`): `Public surface: none`, or one line `- surface: <id> | files: <path or glob>, … | codes: … | fronts: … | dialects: …` for each changed surface (fields and rules: `tools/pm/DESIGN.md` 18.1; `surface` and `files` at least one, `fronts` and `dialects` required). The service reads it at `submit` and at a hand-over by the screen's Move (`surface_invalid` on a missing or bad block), and `pm submit --try` names every line. At `pass` (or at once when the hand-over puts the task into done) the notices are accepted and shown to the tasks that claim those files (`pm notices`, `pm show <task>`).
- A reviewer reads the notices of the task (`pm show <task>`, `pm notices <claim>`) and checks that the fronts, dialects and consumers named cover the diff.
```

`.claude/skills/task-flow/SKILL.md`, in "Before dispatch: cross-task effects" (replacing its "once T1448 lands; today read …"): before dispatching code or a fix of reds, the PM runs `pm wake` (its `SURFACE` lines name the pending-dispatch tasks with a matching notice; `SURFACES` names a fault of design/interfaces.tsv) and `pm notices <claim>` for the task's claims; `pm dispatch` prints the matching notices and the agent's brief carries them at its top; the PM writes the lines that concern this author into the brief ("your change meets X (task, commit); its test/table expects Y"). Add: a `design-reviewer`, `rules-reviewer` or `test-reviewer` reads the notices of the task's issue claims and the task's own notices, and a notice whose fronts or dialects the diff does not cover is a return point; the integration designer (`it-design`) reads the accepted notices of the carried issues for their claims (`pm notices <claim>`, or the brief of its task) and lists in the `it` table the pairs of tasks whose changes meet (same surface, same code, same file) and the test that pins each.

### 18.8 Tests and cases

Cases are `selfcheck/T1448-cases.tsv`, rows SN-001 to SN-167; the model of the rules is `selfcheck/T1448-logs/model.py` (with `selfcheck/T1448-logs/run_cases.py`), run against every row in `selfcheck/T1448-logs/rule-against-rows.log`. In the code task they become tests: `core/tests/notices.rs` (block parser, catalog, submit `--try`/submit/pass/return/skip/put_back/take_back/open_after/dropped issue/blocked issue/SetMode with `surface_invalid` and its lines, SetItem of another field keeping a pending submit, Move submit and pass, one change row, reuse, query terms, states, paging by number, relevance, brief/dispatch/wake/prompt lines, issue and item notices, export `NO_WORK`, replay), `server/tests/notices.rs` (`GET /api/notices`, `/api/brief`, `/api/dispatch`, `/api/issues/{id}` `surface_notices`/`relevant_notices`, `/api/items?with=notices` for task, issue, sprint and delivery, `/api/deliveries/{id}`, `POST /api/tasks/{id}/submit`, `/submit/try` and `/move`, `Request::LoadSurfaces`, `look_at_main` after a commit of `design/interfaces.tsv` and after its removal, the SURFACES line, `--test-data` serving `/api/health`), `cli/tests/notices.rs` (`pm notices`, its empty messages and paging line, `pm dispatch` lines and a refused dispatch with none, `pm brief` section, `pm show` block for a task and for `B###`, `--try` lines; `commands.txt` and `WITHOUT_TOKEN`), `api` (the ts-rs test writes `SurfaceNotice`, `SurfaceNoticeState`, `SurfaceNoticesAnswer`, `SurfaceNoticesQuestion` into `web/src/api/types.ts` and the board `Notice` stays), and web `notices.test.tsx` (the block of 9.3: three states, the front and dialect labels, relevant list on the task page, empty hidden, no edit controls). Further tests of the design: `core/src/ledger/side.rs::each_table_of_an_item_is_written` (`elsewhere` gains `surface_submit` and `surface_notice` with the reason `surface notices live in the service only`), `core/tests/changes.rs::the_list_of_tables_is_that_of_the_database` (37 tables on the merged tree), `core/tests/notices.rs::sn_117_migration` (0008 on the merged tree, `MIGRATIONS` 7), `core/tests/notices.rs::sn_115_no_work_export` (the `NO_WORK` const of `core/tests/ledger.rs:1201` has the two names; export has no row of them). Constants and files that change with the code, each by its own exact place: `core/src/wake.rs` `KINDS` `[&str; 40]` after 6.1a; `core/src/read.rs:160` the `with=` message list gains `notices`; `core/src/schema.rs` `MIGRATIONS` `[&str; 7]` and `TABLES` `[Table; 37]` on the merged tree; `core/tests/ledger.rs` `NO_WORK` `[(&str, &str); 15]` on the merged tree; `core/src/ledger/side.rs:426` `elsewhere`; `cli/tests/commands.rs` `WITHOUT_TOKEN` `[&str; 34]` on the merged tree; `cli/tests/commands.txt` regenerated (`PM_WRITE_SESSION=1`) where the session's lines change.

### 18.9 Slice

One slice of the tool task T1448: `T1448-2` code (module `surface.rs`, migration 0006, `rows.rs` hook and `work.rs`/`requests.rs`/`change.rs`/`read.rs`/`wake.rs`/`screens.rs`, `server/load.rs` state and surfaces, server routes and `try_submit`, `api` types and `Code::SurfaceInvalid`, `cli` command and lines, the two skills); `T1448-3` tests. The code depends on no code of T1447: with no `design/interfaces.tsv` on `main` there is no catalog and `files` is required (18.3); when T1447 lands its columns are read as 18.3 says and nothing here changes. The conductor prompt lines of 18.6 belong to T1443's code (`cd-2`).

### 18.10 Known limits

- Nothing is backfilled: a Result written before this code's deploy makes no notice, and `design/interfaces.tsv` has no history of changes before its first load.
- The block lives in the Result section of the issue, which all tasks of an issue share (18.4): a task whose Result is not rewritten inherits no block of another task (the reuse rule refuses it, `none` included), but a block pasted into a new task's own Result is taken as written; the service reads text, not the diff.
- Matching is by path patterns of the claims and of the notice, not by whether the change really breaks the other task; that judgment stays with the author, the reviewer and the PM.
- `design/interfaces.tsv` is read from `main`; a surface added on a branch is unknown until merged, and a notice naming it before then is refused (catalog in force) or taken opaque (no catalog). Removing the file from `main` keeps the catalog in force (18.3).
- **The notices live in the service only.** There is no ledger journal file: the rows of `surface_submit` and `surface_notice` are in the service database and in its backups, nowhere else. `.claude/ledger/interfaces.md` and `.claude/ledger/README.md` stay as they are and are neither read nor written by the service; `design/README.md:27` still speaks of an announcement in `.claude/ledger/interfaces.md` and `design/interfaces.md` is the interface list — both pages belong to T1447 (T1447-1 updates that reference).
