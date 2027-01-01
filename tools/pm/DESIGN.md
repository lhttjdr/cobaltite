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

## 1. Decisions in short

| Subject | Decision |
| --- | --- |
| Place | `tools/pm`, a Cargo workspace of its own: crates `api` (types), `core` (data, history and rules, without HTTP), `server`, `cli`; folders `web` (screens), `templates`, `checks`. Built and tested on the development machine |
| Process | One server process on `127.0.0.1:8766`, a systemd user unit which restarts by itself. The screens are inside the binary |
| Source of truth | One SQLite file, `~/.cobaltite/pm/pm.db`, outside git. The ledger files become an export which nobody edits |
| Team | **Members are made by people, never by the system**: each has a name, one role and a record, in `people.toml` and on the page 成员 (2.1). A run of an agent is an attendance of a member. The size of the team has no limit |
| Roles and agents | A role is one Claude Code agent type: `roles.toml` names it, its permissions and its type, `.claude/agents/<type>.md` defines the agent, and members hold the role in `people.toml` (2.7). The service reads both from `main`, shows the agent on the member and role pages, and refuses a drift |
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
| Role | What somebody may do and how: permissions in `roles.toml`, instructions in `.claude/agents/<type>.md`; one Claude Code agent type (2.7) | `java-engineer` | While the role and its agent are on `main` |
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

**How the server knows that an agent has ended.** Claude Code writes `"finished": true` into the file `agent-<id>.meta.json` beside the transcript. An agent that waits for its review has finished too, exactly like one that is gone; only the task tells them apart:

| Agent | Its task | Meaning | Shown |
| --- | --- | --- | --- |
| Finished | In review, or passed | Normal: it did its work and can be asked again | 等审查 or 空闲 |
| Finished | In work or returned | It stopped before the hand-over, or the return has not been sent to it | `LOST`, `RETURNED` |
| Not finished, quiet for 30 minutes | In work | It waits for a long command, or its session was killed. A test run of its issue that waits or runs (6.3) tells that it waits | quiet; `STALE` after 120 minutes, only without such a run |
| No agent linked 10 minutes after the dispatch | In work | The PM did not start it | `LOST` |

So an ended agent does not end the run: the run stays open while the assignment lasts, and the token still holds when the agent is asked again. A session left open is closed at the last activity, never at the time somebody noticed.

**Taking up again**: `pm resume su-cheng` prints the agent id of the open run, for a message. `pm resume su-cheng --new` ends that run and prints a token for a new one, for a new agent: **the same member goes on**, with the same name, assignment and record.

A new run has no memory. Its first command, `pm brief`, tells all it needs, in this order. Points 4 and 7 stand whole, however long; the others have their share of about 80 lines, and `--all` gives them whole:

1. Who it is: user, role, duty; issue, task, round.
2. The brief of the issue and the decisions of the PM.
3. "Where it stands": what is committed, what is not, what comes next. Every author keeps this section current.
4. The points of the last return and the common cause, if there is one, whole.
5. Worktree, branch, last commit, number of uncommitted files (read from git now).
6. Claims, number ranges, linked study, design, points and self-check, as paths; the newest report of each task and the files of the last hand-over (4.9), by number.
7. Comments on its issue. **What the user said stands whole, from the first one on, right behind the brief**; of the others the last 5, without the reports of the hook (4.9), from slice 2a on those not read yet.
8. The last 10 lines of its log and its last test runs.

The instructions of the role come from the agent file, which Claude Code loads by itself. A role with `builtin = true` is a built-in agent type of Claude Code and has no file (2.7).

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
- The server answers only to `Host: 127.0.0.1` or `localhost`, and other pages in the browser cannot send the header `X-PM-Request`.

- **Only the PM's own session registers.** `tools/pm/hooks/pm-hello.mjs`, a hook of Claude Code before each tool which runs commands (Bash, PowerShell, Monitor), refuses `hello pm` to subagents, behind whatever program it stands, also with options between the two words. A trial with a service of its own (`--server`) passes.
- **The hook stops slips, not intent**: a script in a file, an alias or words put together pass it. That is accepted because the service records and tells each session that takes the place of the PM: in the history, for a day as `TAKEOVER` in `pm wake`, and in the answer to the next `hello`, also when the PM was quiet, as it is while it waits for agents.
- The refusal of `hello` sends an agent to its brief, and does not say how a session takes over.

**What this does not protect**: any program under this account can register as the PM, or send what the page sends, and so act as the human; the rules stop mistakes, not intent.

**Agents which test the screens** use a server of their own with test data (`pm-server --test-data`, port 8767, a database in a temporary folder), never the real one: whatever they click there would be an act of the human. The Playwright settings of `tools/pm/web` name only this port.

### 2.5 Joining and retiring

| Case | What happens |
| --- | --- |
| Another member | An entry in `people.toml`, the page 成员 or `pm person add`, with a reason. Never by a dispatch |
| A new role | One commit on `main`: the role in `roles.toml` and `.claude/agents/<type>.md` (or `builtin = true`), together; a role without its agent file, or an agent file without a role, is refused (2.7) |
| A role without a member (`ec2-runner`, `dispatcher` now) | Nobody of it is dispatched: `nobody_free`. An entry changes that |
| Built-in agents (`general-purpose`) | Work as a member of the role `helper`, whose agent type it is (`agent = "general-purpose", builtin = true`, 2.7) |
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
| Load types, `workflow.toml`, roles, agent files, permission sets, thresholds | yes | what is committed on `main` | no | no | no | no | no |

- Authors: `task-investigator`, `internal-designer`, the engineers with `web-engineer`, `manual-researcher`, `docs-writer`, `integration-designer`, `ec2-runner`. Reviewers: `feasibility-checker`, `design-reviewer`, `rules-reviewer`, `test-reviewer`. The type says which role may do which task, `workflow.toml` which transitions a role may carry out.
- `feasibility-checker` may also write a design, as today.
- `dispatcher` has only the row of the machines, and comments.
- `process-coach` reads everything, as everybody does. It gives out no issues and changes no state, rule, mark or text of others.
- What the user says in a chat is entered by the PM with `--told "<words of the user>"`. It is shown as "told to the PM", not as an act of the human.
- Machines are started and ended by the PM with `pool.sh`; the hook refuses `up` and `down` to subagents. Whether the dispatcher may start them is asked of the user.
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
- **Where it is told**: `roles_fault` is one text: the detail lines of the refusal joined with `"; "` in their sorted order (`details.join("; ")`; for a fault of `Roles::parse` its one line), so it begins with `message`. `pm wake` shows it as kind `AGENTS`, until a good load: the line has `item` and `key` empty, `since` null and `text` = `roles_fault` exactly. `AGENTS` stands in `core/src/wake.rs` `KINDS` (213-217) at index 5, right before `TYPES` (after `SEARCH`; 29 kinds); `AGENT` stays for the `agent_taken` message of `link_agents` (`server/src/lib.rs:281`). The TOML fault of `roles.toml` which `server/tests/http.rs` `main_moves` commits (`[set.x]`, `role` missing) is `AGENTS` now instead of `TYPES`. `pm template load` prints `message` on stderr, then each other detail on its own line with two leading spaces (`  {detail}`), and ends with 1; with `--json` the refusal JSON stands on stdout; nothing of the roles and agent files item is stored. The same text is `head.roles_fault` (`Option<String>`) in every answer with a `head` (7.6, 7.9; `api/src/board.rs` `Head`, `core/src/board.rs` `Around` and `Head`, `web/src/api/types.ts`, `web/src/test/fixture.ts`), read from `own` as `workflow_fault` is (`server/src/board.rs`); `server/src/board.rs` `tag()` hashes `roles_fault` beside `workflow_fault`, so a 304 never hides a drift or its clearing. The screens show it on top as `workflow_fault` is (9.8).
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
| All 41 members of the working `tools/pm/people.toml` hold a role of `roles.toml` | `main` HEAD has 35 until the working file is committed; `people.toml` of 2027-01-01 added `pei-ning` and `lu-qing` (task-investigator), `qiao-an` (procobol-engineer), `tao-ran` (feasibility-checker), `lin-shu` (internal-designer) and `bai-lu` (design-reviewer) | – |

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

**An issue is what is to be reached; a task is one piece of work at it.** An issue (`T1268`) has below it one task for each kind of work: 调查, 设计, 实装, 测试, or those of its type (section 5). Each task has a number, an assignee, hours and a state of its own. There are no steps.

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
| `agent` | name (the agent type), path, description, tools (JSON list; null: all), model (null: default), skills (JSON list) | The metadata read from `.claude/agents/<name>.md` of `main`; a copy for the screens and the history, never edited here (2.7). None for a built-in or a role not loaded from files yet (2.7, 7.9) |
| `user` | id, kind (human, agent, system, old), name, role, good_at, active, version, created, retired, reason | The members are of kind `agent`. `old`: a role in an old issue (11.2), no member: in no list, not to be named or dispatched |
| `run` | id, user, agent_id, token_hash, started, last_activity, ended, end_reason | At most one open run for a user |
| `item` | id, kind (issue, task, sprint), parent, position, title, short (Chinese), state, version, field_versions | All kinds of work. The state of a task is an id of `workflow.toml`, so the table has no list of them; that of an issue is worked out at each change of a task and stored, so that it can be searched. `field_versions`: for each field the version and the change in which it was set last (7.4) |
| `issue` | item, epic, labels, due, wait_reason (first class, 4.6), pushed, dropped (when, why), template, template_version, role_wanted, priority, priority_told (the words of the user who named it), first (words of the user), small, size, estimate_raw_h, estimate_h, estimate_low_h, estimate_high_h, imported_min, sprint, joined_commit, worktree, branch, started, finished | One for each item of kind issue. Its type is the template |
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

- A text is kept as Markdown in **sections**, one for each `## ` heading of the issue: Brief, Result, Cases, "Where it stands" and any other name. Each has its own version, so the PM can change the brief while the engineer writes the result.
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
| `.claude/agents/*.md` | Instructions of the agents, loaded by Claude Code | read from `main` and parsed (metadata 2.7); shown by the file view (15.2) |
| `priority.md`, the rules for agents (today in `README.md`) | Rules are changed by review | thresholds are settings |
| `estimates.md`, `ec2.md`, `pool-*.md`, `resume-*.md` | Past records; nothing is added any more. New retrospectives are texts of the sprint | link; searchable through `import_file` |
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

- A flagged task keeps its state. It cannot be submitted until the flag is taken away: by its assignee or the PM with `pm unblock`, or by itself when the item it waits for is done or the question answered; then `pm wake` says `RESUME`.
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
- If the author of the task at fault is still bound to it, or is the author of the later task from which the fault was found, it goes on with the task at once. If it was released, the task has nobody: `pm wake` shows `RETURNED`, and the dispatch takes the same user if it is free, else another one, who reads `pm brief`.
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
| `red_missing` | An issue is taken out of a delivery without its red, the cause and the command to repeat it | `Keep what the next delivery starts from: --red "…" --cause "…" --repeat "…".` |
| `not_author` | Somebody else's comment is edited | `The comment is of lin-zhou: answer it instead.` |
| `wrong_result_note` | A proposal marked as a wrong result is refused without a commit | `#5188 is a wrong result: name the commit, or make an issue of it.` |
| `range_overlap` | A new range of numbers meets another | `CALLS 1200 to 1249 belongs to T1118. The next free one begins at 1400.` |
| `version_missing` | A whole text is written over one that exists, without its version | `Result of T1213 exists (version 7): read it, then --version 7, or use --append.` |
| `version_conflict` | The same field or section was changed since it was read | `Result of T1213 was changed by lin-zhou at 14:50 (version 7, yours 6).` |
| `private_text` | A word of the private list, or a token | `Take this out first, the repository is public: "…".` |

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

`tools/pm/hooks/pm-report.mjs` runs in the project's Claude Code sessions. **Which event has the text** (Claude Code, [hooks reference](https://code.claude.com/docs/en/hooks), read 2027-01-01; version here 2.1.358):

| Event | Text | Agent |
| --- | --- | --- |
| `PostToolUse` of the tool `SubagentHandback` | `tool_input.message`: the report as it was delivered | `agent_id`, `agent_type` |
| `SubagentStop` | `last_assistant_message`: for an agent with that tool only "the closing text, if any, which is not the delivered report"; for one without it, the report | the same |

So **the first is the source, and the second only a substitute**. Of the last 150 agents of this project 134 used the tool; 7 ended with a text alone.

1. **The hook only writes one small file** into `~/.cobaltite/pm/reports`: event, time, `agent_id`, `agent_type`, `tool_use_id`, the text (above 1 MB its beginning, with a line which says so). It is complete at once (another name, then renamed). `install.sh` makes the folder, and the hook when it is missing; folder and files are for this account only. The hook asks nobody and sends nothing, so it is the same whether the service answers or not, and it needs no token.
2. **It never holds up an agent.** It catches every error, prints nothing and ends with 0; it never ends with 2, which for `SubagentStop` would keep the agent going. `timeout` is 5 seconds. It is not `async`: a hook in the background is killed when a session of `claude -p` ends.
3. **No transcript.** The input also names `transcript_path` and `agent_transcript_path`; the hook neither opens nor writes them. Without `agent_id` (the session of the PM or the user) it writes nothing.
4. **The server takes the files up** within a second, at its start those which wait, all that are there in the order of their times, and deletes each one after its row is written. The same file twice (killed in between) is one report: event, agent and time are the key. One that cannot be read goes to `reports/bad`, `UNPLACED` names it, and those behind it go on.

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
- **Agents without a run**: helpers which the PM starts without a dispatch stand under `UNPLACED`. An agent which another agent started (`spawnDepth` above 1 in its `meta.json`) reports to that one: nothing is stored. An agent id without a `meta.json` below `subagents/` is a helper of Claude Code itself, also in a session with `--agent`: nothing is stored.
- An agent asked again gives a new report each time.
- **`NO-REPORT`** in `pm wake`: an agent with a run is finished for 10 minutes and gave no report since the last message to it. So a hook which is switched off or broken is seen.

**The comment** goes to the issue, in the name of the user of the run, as an entry of its own kind (`report`):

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
- **The checks of the template read these files** (`files` in their input: number, name, `made`, path of the content, to read only), so there is one place and no rule which of two counts. `checks/proof.py` keeps its rules: green, and not older than the last commit of code by `made`. In the self-check a log is named by its path, as today, or by its number.
- A log with a secret refuses the hand-over, with file, line and kind.
- Other logs and pictures: `pm file add <path>… [--at T1213-3]`, without `--at` to the own task. The kind follows from the ending; `--kind` says it. Those of an integration test go to `B308-2` in the same way, from `it/`; its cases stay in `it/B308.md` until slice 7c.
- **The old ones stay where they are**, in git and at their paths, since self-checks and reviews name them. They are not imported. `.gitignore` gets `.claude/ledger/selfcheck/*-logs/*.log` and `.claude/ledger/it/**/*.log`; what git has already is not touched by it.
- Points, self-checks, tables of combinations, and the scripts and models in the same folders stay in git: they are read and changed as texts.

#### Safety

- The service listens on `127.0.0.1` only and answers to its own names (2.4), files too.
- **A file is never run as a page.** A page from this address could send what the page of the service sends, and would act as the human. So each content comes with `Content-Type: text/plain; charset=utf-8` (a picture: the type found in its bytes; a text which is not UTF-8: `application/octet-stream`), `X-Content-Type-Options: nosniff`, `Content-Disposition: attachment`, `Content-Security-Policy: default-src 'none'; sandbox` and `Cross-Origin-Resource-Policy: same-origin`. The name is never part of a path on the disk.
- **Private words and secrets** are looked for in each text: the words and tokens of 3.4, keys of AWS, GitHub and Anthropic, private keys in PEM form, `Authorization:` lines. The user names and passwords of the test databases are none.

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

## 6. What the service works out itself

The service records, computes and warns. It starts no agent, moves no issue and stops no test. The PM decides. One thing it says itself: which machine a waiting test takes (6.3). It starts and ends none.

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

**Wake list**, one line each, the most urgent first. Slice 1 has `BLOCKED`, `RESUME`, `DEAD-RUN`, `LOST`, `STALE`, `BOX`, `RED`, `CAUSE`, `RETURNED`, `REVIEW`, `NOBODY`, `JOIN`, `GOAL`, `REPORT`, `PAUSED`, the two about the service (`FOREIGN`, `BACKUP`), and three counts: issues in work, issues through and not pushed, tasks waiting for a review. The others come with the slice of their subject (section 13):

| Kind | When |
| --- | --- |
| `USER` | A comment of the human without an answer |
| `BLOCKED` | An issue or a task is blocked: since when, why, for whom or what it waits; or that this is not recorded |
| `LOST` | An agent ended before its hand-over, or was never started: `pm resume` |
| `STALE` | A task is 进行中, for 120 minutes its user showed no activity, and no test run of its issue waits or runs |
| `DEAD-RUN` | An agent waits for a test run which was killed, for example by a restart of the session: its last report file has no end, the process is gone, and the agent did nothing for 10 minutes after it asked. While such a run lives, its agent is not `STALE` |
| `RESUME` | What a paused or blocked issue or task waited for is over, also a question which was answered, with the answer; with how it ended, since a delivery that was given up is no push |
| `RED` | An issue was taken out of a delivery (4.5) and not joined again since |
| `REPORT` | The task 报告 of an ended sprint, which is the PM's own work |
| `PAUSED` | An issue which waits on purpose, or for its dependencies and parts, with the reason. Stands last |
| `NOBODY` | An issue, delivery or ended sprint in work whose next task has no author, also one which is in work, returned or blocked and whose user was withdrawn or retired; with the time at which the task before was passed, and with what a dispatch would refuse now, such as a claim. On the day of the count 15 of 25 issues in work had a next task without a record |
| `REVIEW` | Submitted, no reviewer assigned |
| `RETURNED` | Returned, nobody at it; with the number of returns |
| `CAUSE` | Second return without a common cause |
| `JOIN` | Through, and not joined into `next` |
| `WINDOW`, `BOX` | A delivery should be opened; the hard stop of the open one is over |
| `GOAL`, `RETRO`, `PROPOSAL` | The running sprint has no goal; the retrospective of the last one is missing; no improvement is chosen, or the 验证 of one is due |
| `MACHINE`, `COST` | The warnings of 6.3 and 6.4 |
| `NO-REPORT`, `UNPLACED`, `FILES` | An agent is finished for 10 minutes and no report of it came; reports which belong to no run or cannot be read; the files reach 80 % of their limit (4.9) |
| `NEEDS` | An agent asked something, `pm` or the user, and the PM has not answered or passed it on; an agent proposed an issue, and the PM has not decided; a report needs something, and no question was made of it (4.6) |
| `FIRST` | An issue of the first class is in no sprint and has no reason why it waits (4.6) |
| `TYPES`, `AGENTS`, `WORKFLOW`, `PEOPLE`, `EPICS` | A load of `main` has a fault: words or templates (`TYPES`), `roles.toml` and `.claude/agents` (`AGENTS`, 2.7), `workflow.toml` (`WORKFLOW`, 4.1), `people.toml` (`PEOPLE`, 2.1), `epics.toml` (`EPICS`); and open issues without a 大目标 |
| `ANSWER`, `MENTION` | The user answered a question; a comment names the PM, or an agent that has not read it |
| `TAKEOVER` | Another session took the place of the PM in the last 24 hours, at work or quiet (2.4) |
| `SWITCH`, `FOREIGN`, `BACKUP`, `COPY` | A switch was killed on its way (11.8); an exported file was changed by hand (11.5, 11.7); a backup failed; the last copy to the other place failed, or none arrived yet since. These are about the service itself and stand above all others |
| `DISPATCH` | The first 8 issues which can start |

### 6.2 Work in progress

These figures stand in `pm wake`, in `pm next`, in the answer of each dispatch and on the board. At the threshold they carry a warning. Nothing is refused because of them. Slice 1 has the first three with their warnings, the others come with slice 2a, those about tests with 1f.

| Figure | Warning at | It says |
| --- | --- | --- |
| Issues 进行中, with those which are 受阻 | more than 40 | finish or drop before beginning |
| Tasks waiting for a review, for each role | more than 3, or one for over 60 minutes | dispatch reviewers of this role first |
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
3. `systemctl --user enable --now pm-server pm-pool-report pm-compare.timer`. The unit has no `--write-ledger`: that comes with the switch. While the files rule the option would write and commit nothing.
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
- After the switch it refuses: the way back of 11.8 comes first.
- When the systemd of the user does not answer it does nothing, since then nobody knows what runs. When the database cannot be read, `--service` works all the same, and after it the whole way back.

The units run only while the user has a session, unless lingering is allowed (`loginctl enable-linger`): that is asked of the user at the switch.

#### Before the switch

While the files rule there is no dispatcher: `resume` and all work of agents is refused (11.4), and the PM works with `wake.py`. So until then **each problem goes to the PM**.

- `wake.py` asks `GET /api/machines/problems` (2 seconds at most) and prints one line for each, `MACHINE`, with its action. When the service is away it prints that, and the last lines of `pool-watch.log`, as today.
- `pool-watch.sh` therefore goes on until the switch, but for the measurement and the tidying, which the reporter does. The two write the same `pool-load.tsv` format; only the reporter writes it.
- The PM does the actions with its own token (`pm hello pm` is allowed) or by hand in `reserved`.
- "A delivery is open" comes from the files, as the mirror has it, and from a worktree named like one (`koopa-rs-b307…`).

#### The dispatcher

From the switch on. One user, `dispatcher`, bound to no issue, with a permission set of its own: test queue and machines, nothing of issues.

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
| `POST /api/templates/load` | Takes up roles and agent files, words, templates, workflow, epics and people from `main`, each item for itself, after the reads of `machines.toml` and the files of `main` that come before any item (7.9); a drift (2.7) refuses the roles and agent files item only, with its differences (7.9) |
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
| `GET /api/people?role=…&free=1&active=1`, `POST /api/people`, `PATCH /api/people/lin-zhou`, `POST /api/people/lin-zhou/{retire,activate}` | Members with role, good_at, what each does now and whether free: for 成员 and for the list at `@`, which gets the roles with their agent types too (7.9). Each change with `why` and the version read |
| `GET /api/roles/<role>` | One role, its agent type's metadata, who holds it and who is free (7.9) |
| `POST /api/users/lin-zhou/resume`, `GET /api/users/lin-zhou/{brief,runs,record}`, `POST /api/mentions/5120/give` | Taking up again; one member; a mention of a role given to a member |
| `POST /api/hello` | Registers a PM session |
| `GET /api/me`, `/api/brief` | Only with a token: whose it is, its duty, task and issue; and all a new run has to know (2.3), with what git and the report files of tests say now |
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
"head": { "change": 48213, "mode": "mirror", "read_at": 1798735601, "workflow": 3, "workflow_fault": null, "roles_fault": null,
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
    "holder": { "user": null, "role": "runtime-engineer", "agent": "a5cf6ca23c6607777", "role_label": "运行时工程师", "alive": true, "seen": 1798735570 },
    "source": "gates" } ] }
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

**`GET /api/issues/T1268`**: the issue with its texts (as `GET /api/items`), `links` by kind and direction (of a delivery what it contains, each with its state), and `tasks`, all of them with state, holder, `returned`, hours estimated and worked, reviews with verdict, reason and time, and **`transitions`: which ones are possible now, for whom, and what each needs**, from the workflow in force. A screen draws its buttons from that and knows no rule itself. In mirror mode they come with `"refused": "mirror"`.

`GET /api/workflow` gives the version in force: states, columns, transitions, labels of kinds and types.
`GET /api/items/…` stays; its kinds are `issue`, `task`, `sprint`.

### 7.7 Test machines, cost and timeline

Forms: `api/src/reports.rs`, for the screens `web/src/api/more.ts`. They only read, and no user is needed. What is not recorded is null, never 0. A run says what kind of command it has, never the command, which can hold anything.

- **`GET /api/pool`**: the machines of the last report with load of two hours, runs and end; the queue; problems which stand; the last 30 runs which ended within an hour, and how many there were; for each machine of today its runs and hours.
- **`GET /api/cost?day=`**: a day, by issue and role; without a day, or for one without a record, today, and `day` says which it is. What is no day is refused. Until the rule of 6.4 for the minutes of a machine is there, the money of the day is laid on the runs by their minutes, idle time with it. Runs whose end is not known are left out. An agent with several issues counts in equal parts. The sessions of the PM are the item `pm`; `pm: false` when nothing is recorded of them on that day. All other sessions of Claude Code in this project are the item `session`: which of them was the PM's cannot be told.
- **`GET /api/time`**: of each open issue which was begun its tasks with their stretches. A review lasts from the hand-over to the verdict. Work is what the ledger tells of hours; it goes to the task whose kind the line names, else to the first which this role writes and which had not passed. Hours nobody wrote down are a gap. The forecast is that of `network.md`: the shortest time, when nobody waits for machines or people; null without the file.

### 7.8 Charts of the PM

Forms: `api/src/charts.rs`. The past comes from the history of the ledger in git: the task files of the last commit of each hour since 2026-12-22, and the files as they stand now. After the switch the service writes and commits these files (11.7), so it goes on. A commit is read once; the first time takes about half a minute, so the server begins with it when it starts.

- **`GET /api/burn`**: for each point issues and hours which are left, and what since the first point was added, done and left out: left = first + added − done − dropped, also for the issues of high priority alone. An issue with another estimate, or which becomes high or is no more, or is opened again, is added, with less than nothing when it goes. The hours left are the estimate less the progress; issues without an estimate are counted apart. What waits for the push is left. The states are those of the files.
- The sprint in it: from 09:00 to 09:00, its issues from the service, else those whose file has `sprint: 2027-01-01`; the goal from the service, else from `sprints/<day>.md`.
- **`GET /api/ages`**: the state of each open issue as the board has it, since when it is so by that history, and since when it is in work, by it or by the first line of a review. `took`: hours from the begin of the work to the end of the issues finished within 7 days, the middle and what 85 % did not exceed; null for fewer than 5. An issue older than that line is looked at.
- **`GET /api/returns`**: for each kind of work and each day how many tasks had a review, how many passed the first one, and the returns; each return with its words. What a return speaks of is found by words in it (`CAUSES`), since no reviewer names a cause of a fixed list; one can speak of several, and those which fit nowhere are counted.
- **`GET /api/estimates`**: estimate and hours worked of each finished issue which has both, with its role and size; how many lack one of them. The screen shows the middle of worked ÷ estimated.
- **`GET /api/load`**: for each role who is at work, tasks whose turn it is and at which nobody is, and those handed over without a reviewer; and the stations of 6.5 with the hours which issues waited there within 24 hours: the push, each review from the hand-over to the verdict, a test machine, an answer of the user. Waiting for a dispatch is not recorded.
- **`GET /api/path`**: the open issues of high priority and those for which they wait, each with its earliest begin and end, its slack and its level, from the links of now, the estimates and the progress. Waiting for one and following one with the same files count alike. Issues which wait for one another in a circle are named, and there is no path then. The same figures as `network.js` gives.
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
| `GET /api/file?path=…&from=…` | Text of a file: at most 2,000 lines or 512 KB, `more`, its last commit. `rev`: as a commit has it; `of`: named in the text of this issue; `tree`: not committed yet, in this worktree |
| `GET /api/commit/<sha>?path=…` | Message, files, difference (at most 512 KB), whether it is on `main` |

- **Forms of a path**: the whole one, its end (`emit.rs`), its parts in this order (`ir/undefined.rs`, `crates/…/lib.rs`), `…` in a name (`tasks/T1297-…md`), the path in a worktree, each with lines (`:120`, `:120-135`, `:24,25`).
- **Where it is looked for**, the first place which has it counts: the worktree which the path names; the ledger on the disk and `main`; the branch of the issue in whose text it stands, then what is not committed in its worktree; what the ledger had on `main`; `reference/`; the logs of the pool.
- **What `main` has is not always what is meant.** When the branch of the issue has another file of that name, or another content of a file which is named with a line, both are given, the branch first, each with its place; nobody but the reader knows which one the text means. The ledger in a branch is an old one and never offered.
- The file of an issue leads to the issue, and a text of 知识 to its page.
- **No path is opened as it was asked for.** It is looked up in the lists of git (tracked, or there and not ignored). Never shown: links on the disk, `.env`, keys, `private-words.txt`, everything else outside of the repository. A log of the pool is shown only when one of our texts names it. Of a manual below `reference/` only the name and size are told.
- Private words and keys are hidden as everywhere (3.4). **A phrase is one also when it stands on two lines**, whatever stands between: the end of the line, signs of comments, quotations, lists and tables. A difference is read for it twice, as the file was and as it is, without the signs at the begin of its lines. The same search refuses such a phrase in a new text.

### 7.9 Members, roles and agents

Forms: `api/src/people.rs` (2.7). `GET /api/people`, `GET /api/roles/<role>` and the `agent` fields of `GET /api/users` only read.

**Every role of `GET /api/people`** carries its agent type beside `id`, `label` and `at_work`:

```json
{ "id": "runtime-engineer", "label": "运行时工程师", "at_work": [],
  "agent": { "type": "runtime-engineer", "builtin": false, "path": ".claude/agents/runtime-engineer.md",
    "description": "Implements execution in Cobaltite: semantics, IR, interpreter, …",
    "tools": ["Read", "Grep", "Glob", "Edit", "Write", "Bash", "Skill", "mcp__playwright__*"],
    "model": null, "skills": ["pm-service", "task-work", "ec2"] } }
```

- `type` is the Claude Code agent type; `builtin` is true for a Claude Code built-in, and then `path` and `description` are null; the role page says so. `helper`:
  `{ "id": "helper", "label": "助手", "at_work": [], "agent": { "type": "general-purpose", "builtin": true, "path": null, "description": null, "tools": null, "model": null, "skills": [] } }`
- A role with no `agent` row — a built-in, or a migrated role before the next load of `main` — carries `agent` from its `role` row: `type` is `role.agent` or the role name, `builtin` is `role.builtin == 1`, and `path`, `description`, `tools`, `model` are null and `skills` is `[]`. After a load, a project role carries the values of its row.
- `tools`: null when the file has no `tools` (all tools) and `[]` when it writes `tools: []` (no tools); `model`: null when it has no `model` (default); `skills`: `[]` when absent or empty. The text of the file is not in the answer; the file view is `GET /api/file?path=.claude/agents/<type>.md` (7.8).
- **`GET /api/roles/<role>`**: `{ "head": {}, "role": { "id": "…", "label": "…" }, "agent": { … }, "at_work": [...], "members": [ { …Member… }, … ] }` — its members as in `/api/people`, all of them, with `state` (`free`, `working`, `waiting`, `retired`); free are the active ones with `state: "free"`, the free ones first. An unknown role is 404. `GET /api/people/<id>` keeps its form; the member page takes the role's agent from `GET /api/people`. In mirror mode active members carry `state: null` and `since: null`, as `/api/people` gives them (`core/src/members.rs:57,62`; `state: "retired"` for inactive ones), so `free` is empty and the members stand in the order `/api/people` gives (9.8 says what the page shows then).
- **`GET /api/users`** (the team list which `pm team` and `pm person show` read, `core/src/read.rs` `team`): every user carries `role_agent` (the agent type of its role, `role.agent` or the role's name) and `role_builtin` (bool) beside `role` and `role_label`, from the loaded `role` rows; a user whose `role` is no loaded role — the human, `server`, `pool`, whose `role_label` is null too — has `role_agent: null` and `role_builtin: false`. `pm person show <id>` prints `  agent <type>` right after the first line (before `  <task> …`, `  run …`, `  retired …`), `  agent <type>（内置）` for a built-in, and no agent line when `role_agent` is null (`cli/src/show.rs` `user`). `pm team` is unchanged and shows no type.
- `head.roles_fault`: null, or a string: the detail lines of the refusal of 2.7 which kept the previous roles in force, joined with `"; "` in their sorted order (`details.join("; ")`; for a fault of `Roles::parse` its one line), so it begins with `message` and is the `text` of the `AGENTS` wake line. It stands in every answer which has a `head` — board, backlog, issue, workflow, reports, people and charts (7.6; `WorkflowAnswer` in `api/src/board.rs:394-408`); `/api/users`, `/api/wake`, `/api/next`, `/api/me`, `/api/brief` and `/api/health` have no `head`. `head` carries `workflow_fault` and `roles_fault` side by side (`api/src/board.rs` `Head` has both `Option<String>`; `core/src/board.rs` `Head` and `Around`; built in `server/src/board.rs`, `server/src/reports.rs` and `server/src/switch.rs`; types and test fixture in `web/src/api/types.ts` and `web/src/test/fixture.ts`). `server/src/board.rs` `screen()` gives both to `tag()`, which hashes `workflow_fault` and `roles_fault` together with the rest, so a new or cleared `roles_fault` changes the ETag and a 304 never hides it.
- `GET /api/people?role=…&free=1&active=1` keeps its filters.
- **`POST /api/templates/load`** first reads `tools/pm/machines.toml` of `main` (`load::limits`, `server/src/lib.rs:165-167`) and then, with `load::from` (`server/src/load.rs:117-143`), the texts of `roles.toml`, `private-words.txt` and `templates/*.toml`: a fault of those reads (a git fault, `machines.toml: {e}`, `machines.toml: a size has cores and places.`) is the answer before any item, nothing loads, and the wake lines and `head.roles_fault` stay as they were. Then it takes up `main`'s roles and agent files, words, templates, workflow, epics and people, each as its own item and transaction, as today (`server/src/lib.rs:164-230`; a fault in the one item keeps no other back). A drift of 2.7 refuses the roles and agent files item only: the roles and agents before stay in force, the item stores nothing, and good words, templates and other items of the same `main` move still load. When all their files could be read from `main`, the answer is the first fault in the order roles and agent files, words, templates, workflow, epics, people, with its own `message` and its own `details`; every fault is told in wake under its kind (`AGENTS` for 2.7, `TYPES` for words and templates, `WORKFLOW`, `EPICS`, `PEOPLE`), and `head.roles_fault` carries a roles drift until a good load. A git fault while `load::workflow`, `load::epics` or `load::people` reads its file returns as today, after the items before it were sent (they stay loaded).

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
wake 15:10: 8 lines · in work 38/40 · through, not pushed 17 ⚠ · reviews waiting: study 3, code 1
USER      T1213              用户 15:02: "先做 RM 的部分"
REVIEW    T1213-3 code       submitted 15:01, no reviewer; free: bai-hua
RETURNED  T1268-3 code       round 2, nobody at it since 14:41; was lin-zhou
LOST      T1207-3 code       ye-qing, agent ended 13:58 without a hand-over: pm resume ye-qing
NOBODY    T1286-3 code       in work, 实装 has no author
MACHINE   i-066288…          ends in 18 min, 2 runs; T1289 would take 25 min
STALE     T1146-2 design     wen-ru, no activity for 134 min
DISPATCH  T1123 84 points 6 h  uses missing without a word; free: su-cheng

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
| | `result - [--version n or --append] [--section <name>]`, `stands -`, `comment [<id>] "<text with @names>"`, `comment --edit <number>`, `read`, `propose "<title>"`, `link <file or commit>`, `file add <path>… [--at <id>] [--kind …]`, `file withdraw <D####>` |
| Reviewer | `pass <what was read>`, `return <points> [--fault <task>]` |
| Reading | `show <id>`, `list [filters]`, `tree [id]`, `find <words>`, `history <id or user>`, `comments <id>`, `files <id>`, `file get <D####> [--to <path>]`, `team`, `tests`, `machines`, `cost [--by issue,task,sprint,day]`, `load` |
| PM: work | `new`, `set <id> field=value …`, `link <id> <kind> <id>`, `block`, `unblock`, `drop --why`, `move <task> <transition>`, `new --from #n`, `refuse #n --why`, `dispatch [--agent <id>]`, `withdraw <user>`, `resume <user> [--new]`, `cause`, `reopen`, `leave-out`, `waive`, `mark`, `first`, `joined <id> <commit>`; `submit --for <user> --task <task>` for a user whose agent ended |
| PM: team | `person add/set/retire/activate --why`, `person show`, `give #n <member>`, `run link` |
| PM: overview | `wake`, `next`, `check <delivery>`, `report`, `path`, `stats burn/flow/estimates/returns` |
| PM: sprint | `sprint goal/choose/remove/reached/show`; `sprint cancel --told` |
| PM: delivery, short words for an issue of this type (4.5) | `delivery open/add/remove/push/show`; to give it up: `drop B307 --why` |
| Coach | `improve "<title>"`: an issue of the type `ops` with 改进 (4.6) |
| Dispatcher and PM: machines (slice 1f) | `machine watch`, `machine problems`, `machine take <number>`, `machine hold/free/drain/undrain/tidy`, `machine propose up`; each with `--problem <number>` or `--why` |
| PM: other records | `range take/free/list`, `ask --pass #n`, `ask --withdraw`, `answer`, `answer --told`, `price`, `file move <D####> <id>` |
| PM: first command of a session | `hello pm [--take-over]` |
| Operation | `template load` (roles and agent files, words, templates, workflow, epics and people of `main`, an item each; a drift of 2.7 is refused with its differences and exit 1 while the other items load, 7.9). Those which work on the database while no server does are commands of `pm-server`: `mirror`, `figures`, `export --to`, `backup`, `restore --from`; `switch-table --to`, `switch --from`, `switch-back` |

### 8.2 What each present script becomes

When each one goes: 11.6.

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

In Chinese; labels of states, columns, kinds and types come from `GET /api/workflow`. **The mock-up `tools/pm/mock/index.html`, which the user approved, shows how they look**; the sketches here say only what stands where. At the left the menu: 首页, 待办清单, Sprint 看板, 时间线, 报表 (成本, 测试机), 知识, 工作流. At the top the search, which opens with `/`, light and dark, and the user. There is no entry 交付: a delivery is an issue. The menu folds to icons only; a button at its head changes it, and the browser keeps the choice (9.12).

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
 ▾ T1268 流程图：没分析到的位置一律标明未知   AI 开发 COBOL                        完成 2 / 4
                        ┌───────────────────┐
                        │实装 流程图：没分析 │
                        │T1268-3  7h  林舟　│
                        └───────────────────┘
 ▾ T1184 IBM：READ 后保留地址里的未定义字节   其他方言与通用                       完成 1 / 4
                        ┌───────────────────┐
                        │设计 IBM：READ 后…  │
                        │⚑ 受阻 等 T1125     │
                        │T1184-2  3h  ⚠ 无人 │
                        └───────────────────┘
 ▸ T1318 Java：文件名末尾的空格和空字符没去掉   Java            完成 · 未推送      完成 4 / 4
```

- **The columns are states** (4.1), as many as `workflow.toml` has. 调查, 设计, 实装, 测试 are written on the card: they are the work.
- **One lane for each issue**, with id, title, 大目标 and how many tasks are done. A lane which is 完成 is folded and says 未推送 as long as it is so. A delivery is a lane like the others, with 集成用例 to 推送.
- **A card**: kind of work, title of the issue, id, hours, who holds it (the name with its role badge, 9.13). Beside that only what needs attention: ⚑ 受阻 with reason and for whom, also when the flag is at the issue; "退回 3 次"; "安静 40 分钟"; "⚠ 无人" and since when.
- **Without a sprint**, or when it is empty, the board has the issues which were begun, and says so in its head with the number of the others: "没有进行中的 Sprint：只显示已经开始的事项，另有 251 个没有开始". The number leads to the backlog.
- **Dragging** a card to another column carries out the transition which leads there, with its dialog: who gets it, reason, summary. When there is none the card goes back, and the line says "工作流不允许：待办 → 完成". The same transitions stand in the menu of the state on the page of the task.
- 结束 Sprint does by hand what the clock does at 09:00 (4.4), and asks for the result of the goal.

### 9.2 Backlog

Purpose: what is to be done, in which order and in which sprint.

```
 待办清单       [过滤            ] [所有大目标 ▾]
 Sprint 01-01   01-01 09:00 到 01-02 09:00   10 个事项   38h                        [打开看板]
 ▾ T1310 MF 面向对象：方法使用 OBJECT 段里的文件时崩溃   Micro Focus  进行中  高  6h  [移动 ▾]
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
- A row is an issue; opened, it shows its tasks. It is moved by dragging or with "移动".
- The order in the backlog: what is begun first, then the points (6.1). Who wants another order changes a mark and gives its ground. "建议约 9 个" says how many the last three sprints finished.
- A row says what stands in the way of choosing it: larger than one sprint ("一天做不完"), waits for another, no estimate, no 大目标, the same path as another chosen one.
- Issues which are 完成 and not pushed are not in the list; "未推送 17" at its head shows them.

### 9.3 Issue and task

Purpose: everything about one issue, and about one piece of work at it. Two pages with the same form.

```
 AI 开发 COBOL › T1268
 流程图：没分析到的位置一律标明未知
 说明  …                                                        ┌ 详情 ────────────────┐
 任务  完成 2 / 4                                  [新建任务]    │ 状态    进行中 由任务得出│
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
- **A delivery is the page of an issue**: under 任务 its five tasks, under 关联 → **包含** the issues it carries, each with state, 大目标 and its newest report with 要点, those taken out with their red. The button of the task 推送 is grey as long as something is open, and says what.
- **关联** shows the links of both directions by kind (3.3): 包含, 包含于, 等待, 被等待, 发现于, 出自.
- **评论 and 历史** are two lists: talk, and each change with who, when, before and after. The log of an author and the reports of the hook stand among the comments, in small, and can be left out. A comment of the user is marked and counts as his word (4.7); one which asks has its options as buttons.
- **评审**: each round with its verdict, the points whole, and the files which counted.
- **纳品报告**: 要点 first (4.10), then the parts of the report; the whole one click below.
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
 成员 39    工作中 11 · 等审查 4 · 空闲 24                         [添加成员] [已离开 0]
 瓶颈（24 小时）：测试机 31 h  ▸ 审查 12 h ▸ PM 派工 6 h ▸ 推送 4 h
 Java 工程师 · java-engineer     2 人 · 空闲 1 · 工作中 1      待写 2 (9 h)
   写 Java 和纯 Java 运行时，和 Rust 解释器用交叉测试保持一致   [看角色]
   ● 叶青   T1207-3 实装   2h10   已结束，未交付 ⚠ [恢复]           [改] [离开]
   ○ 苏澄   空闲 2h50      可接 T1123
 运行时工程师 · runtime-engineer  2 人 · 空闲 0 · 工作中 2      待写 5 (31 h)  ⚠ 没有人空闲
   实现执行：语义、IR、解释器、运行时…                         [看角色]
   ◔ 周牧   T1213-3 实装   等审查 9 分钟        擅长 Micro Focus
 助手 · general-purpose（内置）  2 人 · 空闲 2
 测试机操作员 · ec2-runner      还没有成员   [添加]
   在构建池里跑 cargo 构建和测试，报告结果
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
- **In mirror mode** (`head.mode` `mirror`) no active member has a `state` (`GET /api/people` and `GET /api/roles/<role>` give `state: null`, `since: null`, 7.9): the role page shows the agent box as always, the line `N 人` without 空闲/工作中/等评审, the same sentence as 成员 (`台账里只有角色，没有成员的名字。谁在做什么，切换后按成员显示。`), and its members one by one under 其他成员 with name and 擅长 only, no state mark and no age; the free group has no heading; 添加成员 is grey with `现在以台账文件为准，切换后可用`. Members with `state: "retired"` keep 已离开.
- **A member page** links its 角色 to the role page and has a row `Agent 类型`: the type, the model (`默认` or the word), link to the role page. In the form of 添加 and 改 the role list shows `label · type` and marks a built-in.
- **添加, 改, 离开, 回来** open a small form: name, id (proposed from the name, fixed once it is stored), role, 擅长, and the reason, which is asked for. 离开 is grey while the member has a task, and says which.
- **Every member name on these screens carries its role badge**, and the legend of roles stands under the summary line (9.13).
- A click on a member opens its page: issue now, all issues and reviews, its own record, changes of the entry with their reasons, and its attendances (runs) with tokens under 历史. One who left has the same page.
- Members are listed by role and name; there is no order by results. "Filter by member", there and on the other screens, leads to board, timeline and backlog with only its tasks.
- **A drift** of `roles.toml` and `.claude/agents` (2.7) is shown from `head.roles_fault` at the top of every screen as `workflow_fault` is: a line of the same kind right below the workflow.toml banner (`web/src/ui.tsx` `Loaded`), with the text `roles.toml 或 .claude/agents 有错，上一版继续有效：{head.roles_fault}`; the roles before stay in force.
- Role names elsewhere (`RoleName`) lead to the role page; the anchors `#<role>` on 成员 stay.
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
- **Control**: a `<button type="button" className="menu-toggle">` in the header row `.side-head` at the head of `<aside>`, with a chevron icon (`<Icon d={folded ? "M9 6l6 6-6 6" : "M15 6l-6 6 6 6"} />`: the existing local `Icon`, an `<svg className="icon" viewBox="0 0 24 24" aria-hidden="true">`, pointing left open and right folded). Its accessible name comes from `aria-label`: 折叠侧边栏 open or 展开侧边栏 folded; the same text is its `title`. It has `aria-controls="main-menu"` and `aria-expanded` true open and false folded. `<nav id="main-menu" aria-label="主菜单">` keeps its role and name. The native button is reached with Tab, flipped with Enter and Space, and keeps the focus after a click because the same element stays. The class is `.menu-toggle`, not the existing `.fold` (`styles.css:36-38`): `.fold::before` draws a triangle from a pseudo-element and rotates it on `aria-expanded="true"` (the board, backlog, file, time and wbs buttons), which would put a second marker beside the chevron. `.menu-toggle { display: inline-flex; align-items: center; justify-content: center; flex: none; border: 0; background: none; color: var(--mute); padding: 4px; border-radius: 4px; cursor: pointer; }`, hover `background: var(--hover)`, and `:focus-visible { outline: 2px solid var(--acc); outline-offset: 1px; }`. The toggle is shown open and folded, at every width; open it stands at the right of the header row, folded below the mark centred (Brand and header).
- **Brand and header**: the header row is `<div className="side-head">` at the head of `<aside>`, holding the brand link and the toggle. The brand is a link to `/home` as in the mock (`mock/index.html:16,310`): `<Link to="/home" className="brand" title={folded ? "Cobaltite" : undefined}><i aria-hidden="true">Co</i><span className="label">Cobaltite</span></Link>`. The mark's "Co" is `aria-hidden="true"`, so the link's accessible name is Cobaltite open and folded; without it the name would be "CoCobaltite". The word Cobaltite is a `.label` span like an entry label: visible open, clipped folded (the `.frame.folded > aside .label` rule of Entries and icons, never `display: none`), so the accessible name holds in both states. Folded the brand link has `title="Cobaltite"`; open no `title`. CSS: `.frame > aside .side-head { display: flex; align-items: center; justify-content: space-between; gap: 9px; padding: 2px 8px 14px; }`, `.frame > aside .brand { display: flex; align-items: center; gap: 9px; font-weight: 600; font-size: 15px; color: inherit; }`, `.frame > aside .brand i { width: 26px; height: 26px; flex: none; border-radius: 5px; background: var(--acc); color: var(--bg); display: grid; place-items: center; font-style: normal; font-size: 13px; }`. The mark is the mock's 26×26 px, radius 5 px, `--acc` on `--bg`, 13 px with weight 600 from `.brand`, and `font-style: normal` because `<i>` is italic; the flex, 9 px gap, `padding: 2px 8px 14px` and weight 600 are the mock's (`mock/index.html:16`); the word keeps today's 15 px (`styles.css:18`), whose old `.brand` rule is replaced. Open the header is one row: the brand at the left (mark and word) and the toggle at the right. Folded `.frame.folded > aside .side-head { flex-direction: column; align-items: center; gap: 9px; padding: 2px 0 14px; }`: the brand shows the 26×26 px mark only, its word in the clipped `.label` span, and the toggle stands below it, centred. The mock has no toggle and no folded column, so those two are ours.
- **Entries and icons**: `MENU` (`frame.tsx:5-26`) keeps `as const` and every one of its 20 entries carries `icon` and `under` (`under: true` on the twelve report links, `under: false` on the seven other links and the 报表 group entry); with the field on every member `m.under` type-checks on the union without narrowing (with it on some entries only, `m.under` on the others is a TS error), and `"to" in m` still separates the 19 links from the group. The existing local `Icon` component (`frame.tsx:28-32`, `<svg className="icon" viewBox="0 0 24 24" aria-hidden="true">`) draws every entry's icon from its `d`, which is 17×17 px in `styles.css:12` (stroke currentColor, width 1.6, round caps and joins). The seven entries which have an icon keep it (首页, 待办清单, Sprint 看板, 时间线, 成员, 知识, 工作流); the report group keeps its own (`M4 20V10M10 20V4M16 20v-7M21 20H3`). The twelve report links get these `d` strings:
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

  Each link renders `<Link key={m.to} to={m.to} className={m.under ? "under" : undefined} activeProps={{ className: "on" }}><Icon d={m.icon} /><span className="label">{m.label}</span></Link>` and the report group `<span className="group"><Icon d={m.icon} /><span className="label">{m.label}</span></span>`. Open, the look stays as today: the report links show the label only and their icon is hidden by CSS `.frame:not(.folded) #main-menu a.under .icon { display: none; }` (scoped to `#main-menu`), and the 报表 group shows its icon and label. Folded, every entry shows its icon; the label stays in the DOM in `.label`, clipped visually, not `display: none` (`.frame.folded > aside .label { position: absolute; width: 1px; height: 1px; padding: 0; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }`, scoped to the frame's own aside, where the brand word and all entry labels are; `.label` is a new class, used nowhere else in `tools/pm/web`). So each link in `<nav id="main-menu">` keeps its label as accessible name folded; Playwright pins that in the browser (rows 1, 6): the `.label` box is non-null and 1×1 px, and `getByRole("link", { name: label, exact: true })` finds the link; Vitest sees only the DOM text, which a `display: none` rule would leave in place. When folded every entry has `title` equal to its label (hover tooltip); when open none has a `title`. The active link keeps `.on`.
- **The 报表 group**: the heading is `<span className="group">` with the same `<Icon d={m.icon} />` and `<span className="label">报表</span>`, not a link and never focusable. Open it shows its icon and the label 报表, as today, with no `title`. Folded it takes the same rule as the links (`.frame.folded #main-menu a, .frame.folded #main-menu a.under, .frame.folded #main-menu .group { justify-content: center; gap: 0; padding: 7px 0; }`), so its icon sits on the same centre line as the links; its label is in the clipped span and it has `title="报表"`. At small width folded it stands in the icon line among the links, with the same clipped label and `title` and no link.
- **Layout**: `.frame` gets the class `folded`; `.frame.folded { grid-template-columns: 56px minmax(0, 1fr); }` (open 190 px as in `styles.css:16`). `.frame.folded > aside { padding: 13px 6px; overflow-y: auto; }` (child combinator, scoped to the frame's own aside at `frame.tsx:42`). `.frame.folded #main-menu a, .frame.folded #main-menu a.under, .frame.folded #main-menu .group { justify-content: center; gap: 0; padding: 7px 0; }` (no left indent on `a.under`). `#main-menu` scopes the folded rules to the frame's nav; the shared rules `nav a, nav .group` and `nav a.under` (`styles.css:19-22`) stay as they are and still match the knowledge tree nav (`knowledge.tsx:245`) and the 目录 nav (`knowledge.tsx:105`) unchanged. Other asides inside `.frame` (`knowledge.tsx:103`, `issue.tsx:168,248`, `people.tsx:302`) sit inside `.right`, not `.frame > aside`, so neither folded aside rule touches them. The folded header rule is `.frame.folded > aside .side-head` (Brand and header) and the clipped labels use `.frame.folded > aside .label` (Entries and icons). No animation. Only the existing colour variables (`--bg`, `--side`, `--hover`, `--acc`, `--accbg`, `--line`, `--mute`), so light and dark need nothing new.
- **Small width**: at 1000 px or less the sidebar stands above the page in one column, as now; the media rule names `.frame.folded` too, since `.frame.folded` would otherwise beat `.frame` there: `@media (max-width: 1000px) { .frame, .frame.folded, .two { grid-template-columns: minmax(0, 1fr); } ... }` (`styles.css:118-119`; `.frame > aside` becomes `position: static; height: auto` at `styles.css:120`). Open it is unchanged apart from the header (the 26 px "Co" mark and the brand link Cobaltite) and the toggle: the header row `.side-head` (brand at the left, toggle at the right) above the vertical list of labels as today. Folded there it is a compact bar: inside the same media query `.frame.folded > aside .side-head { flex-direction: row; padding: 2px 8px 14px; }` puts the mark at the left and the toggle at the right on one row (the word stays in the clipped span), then `.frame.folded #main-menu { display: flex; flex-wrap: wrap; align-items: center; gap: 2px; }` and `.frame.folded #main-menu a, .frame.folded #main-menu a.under, .frame.folded #main-menu .group { padding: 7px; }` make `<nav id="main-menu">` a wrapping horizontal line of the icons, labels clipped, no indents; the 报表 group stands in that line too. The same `#main-menu` and `> aside` scoping holds at this width. No horizontal overflow. Tooltips, selection and the toggle behave as at full width.
- **Tests**: Vitest (`tools/pm/web/src/test/screens.test.tsx`, jsdom; `localStorage.clear()` before each case; `styles.css` is imported only in `src/main.tsx`, not in the tests, and jsdom computes no CSS and has no layout) checks DOM, state, attributes, storage and the fetch spy `asked` only: rows 1, 2 (state, stored value, aria, title, no fetch; Playwright covers the layout), 3, 4 (a fresh mount reads storage), 5, 6 (roles, names from DOM text, attributes), 7, 9, 11 and 12 (DOM). A `display: none` label would leave the label text in the DOM, so jsdom cannot tell clipping from hiding; row 6's Vitest name check says only that the text stays in its span. Playwright (`tools/pm/web/e2e/sidebar.spec.ts`, real browser with CSS and layout; each test gets a fresh context, so `pm.menu` starts absent; viewport 1440×1000, 900×800 in row 8) covers column widths 190 and 56 px; icons shown or hidden; labels clipped or visible — folded every `.label` has a non-null bounding box 1 px wide and 1 px high (a `display: none` label has none) and each link in `<nav id="main-menu">` is found by `getByRole("link", { name: label, exact: true })` (a `display: none` label leaves the link without that name in the browser); open the label box is wider than 1 px and the text is visible; focus staying on the toggle after a click; the keys (Tab, Enter, Space); the focused toggle's computed focus style (`outline-style: solid`, `outline-width: 2px`, `outline-offset: 1px`, `outline-color` equal to the resolved `--acc` from a probe element) and its chevron `d` (`M15 6l-6 6 6 6` open, `M9 6l6 6-6 6` folded), open and folded (row 6); reload, a second tab, an already-open tab (row 10); the small-width layout and the brand there (row 8); visibility in row 11; the brand link, its mark and the header row (row 12); other views unchanged (row 13). Tooltips are checked as the `title` attribute in Vitest (rows 1, 2, 7, 11, 12); a browser-drawn tooltip is not asserted. Existing places that stay: `src/test/more.test.tsx:32` "the menu has every page" reads every link's `textContent` inside `<nav aria-label="主菜单">` as the 19 labels in order — the icons are text-less `<svg>` and each label is one `<span>`, so no text may be added inside a link (no chevron character, no icon text), and the brand link stands outside `<nav>`; `src/test/screens.test.tsx:14-23` is the `asked` fetch spy, which records only the method (`asked(init?.method ?? "GET")`) and is counted in row 9; `styles.css:36-38` is `.fold`, used by the other views and left as it is; `styles.css:17,19-22` and the other navs and asides inside `.frame` (`knowledge.tsx:103,105,245`, `issue.tsx:168,248`, `people.tsx:302`) are left as they are, the new rules scoped to `.frame.folded > aside` and `#main-menu` (row 13). Scope: only `tools/pm/web` changes (`src/frame.tsx`, `src/styles.css`, `src/test/screens.test.tsx`, `e2e/sidebar.spec.ts`); no endpoint and no Rust type of the API changes, checked by the diff. The screens are Chinese, so no doc under `docs/` and no zh or ja text changes.

| # | Case | What is done | Expected | Test |
| --- | --- | --- | --- | --- |
| 1 | Fold | no stored value, menu open; click the toggle | Vitest: `.frame` has `folded`; `pm.menu` is `"folded"`; the `.label` spans stay in the DOM with their text; toggle `aria-label` and `title` 展开侧边栏, `aria-expanded="false"`; no fetch. Playwright: `<aside>` 56 px wide; every entry's icon visible; every `.label` bounding box non-null, 1 px wide and 1 px high (clipped, not `display: none`); each of the 19 links in `<nav>` found by `getByRole("link", { name: label, exact: true })`; focus stays on the toggle | Vitest; Playwright |
| 2 | Unfold | folded; click the toggle | Vitest: `folded` gone; `pm.menu` is `"open"`; toggle `aria-label` and `title` 折叠侧边栏, `aria-expanded="true"`; no `title` on the links, the brand link or the group; no fetch. Playwright: `<aside>` 190 px wide; each `.label` box wider than 1 px and its text visible; icons of the twelve report links hidden (`display: none`); focus stays on the toggle | Vitest; Playwright |
| 3 | Remembered across views | fold; follow 待办清单 and back to Sprint 看板 | `.frame` has `folded` on each view; the link of the view has `.on`; `pm.menu` is still `"folded"` | Vitest |
| 4 | Kept after reload and in a new tab | fold; reload; open a second page; unfold; reload | Vitest: a fresh mount with `pm.menu` `"folded"` starts folded and with `"open"` starts open. Playwright: folded after the reload and in the second tab; unfold writes `"open"` and a reload stays open | Vitest; Playwright |
| 5 | Default and unavailable storage | no key; key `"x"`; `getItem` throws; `setItem` throws | starts open; the toggle still flips the state and the class; no uncaught error; when `setItem` throws the state still changes for the tab | Vitest |
| 6 | Keyboard and aria | Tab to the toggle; press Enter; press Space; read the roles, names, chevron `d` and focus style | Playwright: Tab reaches a button named 折叠侧边栏; the focused toggle has computed `outline-style: solid`, `outline-width: 2px`, `outline-offset: 1px` and `outline-color` equal to the resolved `--acc` (read from a probe element, not a literal), open and folded; its chevron path `d` is `M15 6l-6 6 6 6` open and `M9 6l6 6-6 6` folded; Enter flips it to 展开侧边栏; Space flips it back; the focus stays on it; folded, each of the 19 links in `<nav id="main-menu">` is found by its label as accessible name (`getByRole("link", { name: label, exact: true })`) with its `.label` box non-null 1×1 px. Vitest: `aria-expanded` flips each time; `aria-controls="main-menu"` leads to `<nav id="main-menu" aria-label="主菜单">`; folded, each of the 19 links in `<nav>` still holds its label text in the `.label` span (jsdom has no CSS, so this says DOM only); the 报表 heading is text, not a link; every icon has `aria-hidden="true"` | Playwright (keys, names, clipping, focus style, chevron); Vitest (roles, DOM names, attributes) |
| 7 | Tooltip title when folded | fold; read the `title` of a link with an icon, a report link and the group; unfold and read again | folded, each of the 19 links and the 报表 group has `title` equal to its label; open, none has a `title` (the brand link is row 12) | Vitest |
| 8 | Small width | viewport 900×800: open — check the header, brand and labels; click the toggle; reload | Playwright: one column, the sidebar above the page; open shows the header row with the 26 px "Co" mark (`i` box 26×26 px, `font-style: normal`), the brand link named Cobaltite with `href="/home"`, a toggle named 折叠侧边栏 at the right of that row, and the labels visible; after the click the folded header row shows the mark (26×26 px), the brand link still named Cobaltite with its word clipped (`.label` box non-null 1×1 px) and the toggle named 展开侧边栏 at the right of that row, then a wrapping horizontal line of icons only (labels clipped, the 报表 group among them), no horizontal overflow; folded after the reload | Playwright |
| 9 | No request on fold | fold and unfold on 看板 | Vitest: on `/board`, wait until the board region has rendered and its GETs have settled; `const n = asked.mock.calls.length`; click `.menu-toggle` (fold) and again (unfold); `asked.mock.calls.length` is still `n` (the spy counts calls; it records only the method) | Vitest |
| 10 | Already-open tab | two pages on /board opened before any fold; fold in the first; read the second; reload the second | the second page stays open (no `storage` event), the first is folded; after the reload the second is folded too | Playwright |
| 11 | The 报表 group heading | read the group open and folded | Vitest: it is a `<span class="group">`, not a link; its label 报表 is in a `.label` span in the DOM; no `title` open, `title="报表"` folded; its icon has `aria-hidden="true"`. Playwright: open its icon and label are visible (label box wider than 1 px); folded only the icon is visible and the `.label` box is non-null, 1 px wide and 1 px high (clipped, not `display: none`) | Vitest; Playwright |
| 12 | Brand link and header row | `/board` at 1440×1000: open, folded, open again (and one click on the brand in each state) | Vitest: the brand is a link with `href="/home"` and accessible name Cobaltite (`<i aria-hidden="true">` leaves only the word in the name); the word is a `.label` span; open no `title`, folded `title="Cobaltite"` with the label span still in the DOM; a click moves the router to `/home` (the 首页 view); the toggle is inside `.frame > aside .side-head` with the brand link. Playwright: open the header row is one line — the mark's box is 26×26 px with `font-style: normal`, the word's box is wider than 1 px and visible, the brand link is left of the toggle and their vertical centres are within 2 px; `getByRole("link", { name: "Cobaltite", exact: true })` finds the brand; folded the mark is still 26×26 px and visible, the word's `.label` box is non-null 1×1 px, the link is still named Cobaltite, and the toggle is below the mark (its top at or below the mark's bottom, its horizontal centre within 2 px of the mark's); a click on the brand goes to `/home` open and folded | Vitest; Playwright |
| 13 | Other views stay unchanged | fold on 看板, then look at the page's own `aside` on 事项 T0001 and the tree `nav` on 知识 (a stubbed `/api/spaces` with one link) | Playwright: on `/issue/T0001` the `aside` inside `main` keeps its computed `padding-left` (0 px), `padding-right` (0 px) and `overflow-y` (visible) before and after folding; on `/pages` the `nav.tree` link keeps computed `padding-left` (7 px) and `display: block` before and after folding | Playwright |

### 9.13 Role badges beside member names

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
| C2 | Tone of every role | `toneOf` (DJB2 mod 8) gives the table of 21 roles of 9.13; all 8 tones are used; the same id gives the same tone; an unknown id gives a tone in 0..7 | `roles.test.tsx` |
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

- `rusqlite` and not `sqlx`: there is one writer, and a rule reads and writes within one transaction; asynchronous access brings nothing here. It runs on a thread of its own.
- Server-sent events need no library. The WebSocket of the present board is not needed, since only the server sends.
- Changes of the table structure are numbered SQL files in the server, run at the start, after a backup.
- A new kind in a condition of a table (`entry.kind` gets `report` with slice 1g-1, `item.kind` gets `page` with 7c) needs this table built again, since SQLite changes no condition: a new one, the rows copied, the old name given to it, in one transaction with the foreign keys off and `foreign_key_check` before its end. The history plays into the new form; a test does it on a copy of a full database.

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
| `burn.tsv` | 144 | `snapshot`, with slice 5 |
| `row-ids.md` | 267 | `number_range`, with slice 4. Until then the PM keeps the file as today |
| `found.md` | 125 | Not imported: a list which the PM works through by hand (4.6) |
| `wbs.md` | the groups A to K and below, the gaps | Not imported. The 大目标 of the open issues were taken from it into `epics.toml`; a gap becomes an issue when the PM makes one. The file stays as it is. The issue from which another was cut is imported (`parent`) |
| `estimates.md`, table History | 418 | compared with the tasks; not stored a second time |
| History of git, lines `+state:` | 4,723 | `change`: when each task was begun and closed |
| Transcripts still on the disk whose agent id stands in `gates.tsv` | counted at the import | saved by the recorder (6.4) from its first day on; `usage` with slice 1g |
| Goals of sprints | entered by the PM | `sprint` |
| `board.md`, section of decisions; proposals of the coach | read by the PM | `question`, `proposal`, with slices 2a and 3 |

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

**Tried on the ledger of 2027-01-01, 01:58** (`studies/board_today.py`, without the deliveries): 304 open issues; 19 tasks in 进行中, 8 of them with a holder; 5 in 评审中; 118 done, 2 left out. What the rules make of the files differs from them in 6: four called `todo` in which something was done (T1152, T1168, T1305, T1374), two in `merge-queue` without all passes (T1209, T1280). In three more a task is begun and the one before it has no record (T1314, T1385, T1386). A pass over all of it takes less than a second. The trial does not have what was decided after it: two issues of one agent, paused issues, and the merge queue without a gate line.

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
| File which is not UTF-8 | `T0384-afc.out` | Kept as bytes |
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
2. **Compare**, every hour, by `pm-compare.timer`: the counts of 11.1; each task with its returns and the points of each open issue against `gate.py json`, `score.py` and `wake.py`. `gate.py` knows the four gates of an issue: 完成 is `pass`, 评审中 `submit`, 进行中 after a return `return`, everything else nothing. What the new model tells and the old scripts do not know (合并, 文档检查, 推送; a task begun by an agent; the worked-out state) is left out by name. `compare.py --live` takes a copy of the database of the running service, and a difference counts when two looks, 25 seconds apart, show it, since the service follows the files every 15 seconds; one look without any is good. One line of each goes into `~/.cobaltite/pm/compare.tsv`. **The last comparison before the switch is clean**: nothing unexplained, and not older than an hour. `pm-server switch` reads the last line of the file, beside its database, and refuses otherwise, unless the PM says why: `--explained "…"`. **No open issue has a notice `file_ahead`, `file_behind` or `no_task_begun`** which the PM has not looked at: after the switch the worked-out state rules.
3. **Prepare**: changed texts of the skills, agent files, rules and the ledger README on a branch: ids `T1213-3`, the words issue and task, a delivery as an issue; not yet the options which 2a asks for (4.10); the team and the mapping.
4. **The moment**: directly after a 推送, when the fewest are at work. The PM gives out nothing new.
5. The server is stopped, and `pm-server switch --from <table>` does, in this order:
   1. makes the file `pm/switched`, which is taken away last: it stands as long as anything is closed. The **writing** scripts (11.6) look for it, name the new command and end with 2. So no script is changed at that moment and none has to be put back; the lines which look are on `main` before;
   2. takes the write permission from `tasks/` and `tasks/done/`, **folders and files**. The files alone are not enough: `sed -i` and `os.replace` change a read-only file, because they put a new one in its place; with a read-only folder they fail. The exported files of the top folder (`gates.tsv`, `returns.tsv`, `scores.tsv`, `batches.tsv`) become read-only, **the top folder itself stays writable**: with a read-only folder a `git merge` which changes a tracked file there, such as `README.md`, stops half done (`unable to unlink old README.md`);
   3. imports what changed since the last pass, until two looks in a row find nothing new; somebody who goes on writing for 10 seconds makes the switch refuse;
   4. renders the export and compares it with the files, byte for byte, and puts everything back as before if one differs (the counts and points: `compare.py`, before);
   5. changes the mode and carries out the table, all in one transaction, writes the first export, and prints a token for each user who has a task. The 大目标 of `epics.toml` become fields. **What the screens told from the files becomes rows in the same transaction**, so that every page says the same before and after:

      | From the files | Row |
      | --- | --- |
      | Why an issue is 受阻 (`wait_reason`, else the line of the PM) and since when | An open flag of `server`. It ends when the issue is taken up |
      | The kind of work which a line under `## Time` names | The time belongs to that task (`session.task`); the sum of the issue is the same |
      | Who merged and who read the docs of a delivery, and that its test came back (`## Tasks` in `it/B###.md`) | The hand-over or the return, by `merge-tester@B309`, with its time and commit |
      | A task that was begun: by an agent (11.1); its issue `running`, with a time that names the first open task or one of its author still open; a full test of a delivery which the pool tells | 进行中, **also when the table says `nobody`**, with an ended assignment of the old name from then on. A dispatch gives it to somebody |

      The branch and folder of a delivery (`batch309`) are asked of git as long as it has them. These changes have the verb `keep`: they are written into no old file, since they come from there. From here on a task is begun only by `start` or on the board
6. The server is started with `--write-ledger yes` (in its unit). The PM sends each running agent its token and the path of `pm`, and merges the branch of point 3 (the commit which holds the texts back is reverted, SWITCH.md, 4).
7. The server compares the hashes of all exported files every minute. A difference is `FOREIGN` in `pm wake`, with the lines. In `tasks/` this finds a program which changed the permissions itself. In the top folder it is the only protection against a program which replaces a file: **there a change is found, not refused**.
8. The buttons of slice B-3 work from now on, since every page asks for the mode.

An agent that still writes the old way gets an error with the new command, or, in the top folder, is found within a minute. Points 5.1 to 5.5 take minutes; no agent has to stop. `selfcheck/`, `studies/`, `it/`, `README.md`, `found.md`, `row-ids.md` and `wbs.md` stay writable. A branch must not change files in `tasks/`, as today (rules for the ledger in git): its merge would stop there.

### 11.6 Which scripts go when

The present board reads the ledger through scripts, so these stay until the screens replace them. After the switch they run on the export, which speaks the old words (11.7).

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
- A server writes and commits only with `--write-ledger yes`, so that a trial never touches the ledger.
- A file changed by hand is not overwritten until the PM has taken the change over or thrown it away. What should stand there is kept, and written as soon as the file is again as it was written last.
- `export --to` writes a whole ledger into another folder and refuses the ledger itself and folders in or around it, by whatever name they are called, before it makes a folder.

### 11.8 Way back

`pm-server switch-back`, with the server stopped, writes the full export, sets the mode, gives files and folders their write permission and takes `pm/switched` away. A file that was changed by hand stops it, with its name.

**Killed on the way**, the switch as well as the way back can leave files closed which rule. `pm-server switch-back` sees that by `pm/switched` in mirror mode, opens them, takes the mark away and changes nothing else; until then `pm wake` says `SWITCH`. A test stops at each place where something is left. The work goes on with the files at once. What the old scripts do not know stays in the database and in `pm/`: runs, versions of texts, and what later slices add. The way back is tried before the switch (section 12) and stays open until slice 4 is in use.

- Back to the mirror (`set_mode mirror`) is refused while changes are not exported: the next pass would lose them.
- Another switch after it is the same as the first one, with a new table.

### 11.9 Backup

| What | When | Kept |
| --- | --- | --- |
| `VACUUM INTO` a new file, a consistent copy of the running database ([sqlite.org](https://www.sqlite.org/lang_vacuum.html)) | Every hour with changes; before each change of the table structure | The last 8, and the last one of each of 7 days: 14 at most, about 0.8 GB, in `~/.cobaltite/pm/backup` |
| `copy-to-s3.sh`: the newest of these, packed, in the private S3 bucket which holds the backup of `reference/`, under `pm/` | Once a day; when it failed, again each hour | One file a day. Nothing is deleted there |
| The files of 4.9. A content never changes, so no copy an hour is needed beside it | With the copy to S3: `copy-to-s3.sh --files` sends those which are not there yet, under `pm/files/`, and compares size and number afterwards | Nothing is deleted there |
| Export in git | See 11.7 | For ever |

The name of the bucket stands in `~/.cobaltite/reference-bucket`, not in this repository. The script sends only a database that is whole, and looks whether what arrived has the size of what was sent. It needs the right to write, read and list below `pm/` in that bucket (`PutObject`, `GetObject`, `ListBucket` for that prefix), which the role of the development machine does not have yet. **Until the user has given it** the unit has no `--copy-command`: the copies of the last 7 days beside the database are the only ones, and `pm wake` says so for one hour a day, from 09:00. `copy-to-s3.sh --get <day> <file>` fetches one. **Until then the files have no second copy**, as everything on this disk. The folders `spool` and `usage` are not copied.

`pm-server restore --from <file>` works with the server stopped, which a lock beside the database proves, and moves the present database aside.

- **Numbers go on above the highest one in use**: of the database restored, of the export in the working folder and of its last commit. A `T####`, `B###` or `R####` given after the backup, which may stand in a branch or a commit already, is not given twice.
- It lists the issues whose export is newer than the backup, for the PM to take over.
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
| Questions to the user | Asked by a specialist: `NEEDS`, not yet in the list; passed on, answered by the PM instead; `RESUME` after the answer. Asked by the PM, answered on the screen, by `--told`, withdrawn; a report which needs something: `NEEDS` until a question or a reason; the list has all that are open with `asks = user` and no other. An issue proposed by an author: made, linked to one that is there, refused | 2a |
| Agent ended | Transcripts and `meta.json` files made for each line of the table in 2.3 | 1b |
| Concurrency | 20 clients with random requests for a minute: no lost append, no number twice, no rule broken in the end state | 1b |
| Members | Each fault of 2.1 alone and all at once, with its line; a file with a fault after a good one; a change on the page, then a load of an unchanged and of a changed file: nothing of the page is lost; the same field in both; an id given again; retired with a task; a change without a reason; by an agent: refused. **No request, no import and no load of the roles makes a member**: the list has exactly the entries, after 100 dispatches, and in a database which had `pm`, `wbs`, `coach` and one made user; what `pm` did is of the member | people |
| Roles and agents | Each fault of 2.7 alone and all at once, with its exact detail line (and no line for a file-level fault or a missing key): a role without its agent file, an agent file without a role, a wrong, empty or missing `name`, a missing or empty `description`, no frontmatter, a column-0 line that is not `key: value`, a key given twice, a key with no value, unreadable values, `builtin = true` with a file of that name or with an unknown type, a built-in type without `builtin = true`, a file of a built-in type, `agent` empty or with a bad character, two or three roles with one agent type (each later names the first), a role of the table left out of `roles.toml` with its file and without it (`former` removed without a fault; a file `former.md` belongs to no role); the suppression rules (a bad `agent` only its line; an unknown builtin type expects no file and counts for no duplicate; a built-in type has no missing-file line; a built-in file and a missing role's file get no `belongs to no role`); a fault of `Roles::parse` (bad TOML including `agent = 3`, `builtin = "yes"`, an unknown key; a set not declared; a bad `short`) is today's one line with empty details and no agent-file check; message is the first detail, details sorted by the whole line in byte order without repeats, roles_fault = details joined with `; `; the version before stays in force and `AGENTS` (`main_moves`'s TOML fault is `AGENTS`, not `TYPES`) and `head.roles_fault` name the differences; a good set after a refused one loads as one `load_roles` change; only an agent file changed on `main` gives one reload and one change with its row before and after, while a branch or worktree change reloads nothing; `tag()` changes with `roles_fault` so a 304 never hides it; the frontmatter forms and edge values (`tools: []` and `[ ]` against absent, `description: ""`, `name: "  "`, `tools:` alone, CRLF, escapes, unknown key's block end, bare word, repeat); a non-`.md` file and a folder in `.claude/agents` are ignored; `load_roles` with `agents: None` skips the check of the roles' agent types and the agent files, writes the role rows from `roles.toml` and no agent rows, while `Roles::parse` and the role-table removal check still refuse (a bad TOML, `set` or `short` as its one line, a role left out of `roles.toml` as C7), and `Some([])` refuses every non-builtin role; a good `machines.toml` and readable files from `main` precede the items, a fault in `load::limits` or `load::from` is the answer before any item (nothing loads, wake and head unchanged), else a roles drift beside good words and templates lets them load and the first fault in item order is the answer with every fault in wake under its kind; an old `load_roles` change has no `agent` rows and replays without a check, and a migrated database gets `agent` null, `builtin` 0 and shows them in `/api/people` until a load; `agentType` `general-purpose` is `helper` by the loaded roles and cost by role reads 助手, never 没有指定角色; `GET /api/users` has `role_agent`/`role_builtin` (null/false for a user without a loaded role), `pm person show` prints `  agent <type>` after the first line (内置 for a built-in, none when null), `pm team` is unchanged; the role page in mirror mode gives `state: null` for active members and the screen shows its mirror words; `head.roles_fault` text and `AGENTS` wake line text are the same and the banner quotes it; `pm template load` ends with 1 and prints message then the other details with two spaces; the same check over the repository's own files in `cargo test -p pm-core` fails on a made drift | T1417 |
| One agent, one member | A second link by hand, by `dispatch --agent`, by a token in a message, and in the table of the switch: refused or told, with the name | people |
| Names of old records | An agent id with and without a file of `usage`, a role, `reviewer-T1149-1`, `pm`; two agents of one role in one issue | people |
| Dispatch without a free one | `nobody_free` with who is busy; a role without a member; the task shown as waiting, and among those to dispatch when one is free; one added by hand; a new agent as the same member | people |
| Templates | Each template file is read; one issue of each goes from start to end; one with a fault is refused with its line | 1b |
| Recorder of tokens | A made transcript with an answer in several lines, two models and a broken line: the kept file has each answer once, and says that a line could not be read. Run twice: the same file. No text of the transcript in it | 1d |
| Tokens of AI | The same transcript with two assignments: the counts by hand for each task, "unknown" for the broken line; the files kept since slice 1 give the same counts as the transcripts still there | 2b |
| Same as the old scripts | `tools/pm/compare.py` on the real ledger, at a moment at which it does not change: issues by state and priority, the state and returns of each task against `gate.py json`, points and order against `score.py`, the lines of `wake.py`. Each difference has a cause named here, or is "UNEXPLAINED" and the script ends with 1. A cause of different points is proved: `score.py` is run again with the state of the code, or the hours left, as the service has them, and has to come to its figures | 1c, at each switch trial |
| Points | Against `score.py` for all open issues (`compare.py`). The only differences allowed: written code is a state here (6.1); the hours left follow from the tasks, not from the figure of the file | 1c |
| Import | The counts of 11.1 for what slice 1 imports; no sprint before 2027-01-01; the parent of each issue; a small folder with one file for each line of 11.3 and its expected result. Ranges the same in their slice | 1c, 4 |
| Mirror | Two passes over the same files give the same tables and ids; team and mapping survive a pass; a goal written between two passes is still there after them, also when an issue of that sprint was added or taken away in the files; every other change is refused | 1c |
| There and back | Import, work of every kind, export, import again: every column of every table is the same, or stands with its reason in a list; a column which the work leaves empty fails the test. The old `gate.py json`, `score.py`, `wake.py`, `network.js` give the same output on the export as on the original; the present board runs on it | 1c |
| Backup | Restore of an hourly file; the server starts and has the last change. A restore of a file that is older than the export: the next issue, delivery and run get a number above the highest of the export | 1c |
| Files | Each kind at its limit and one byte above; a wrong first byte; the same content twice, at two items; the server killed after the content and before the row; a name with `/`, `..`, a line break; newest by `made`, not by `at`; a log in Shift_JIS comes back byte for byte; withdrawn; 80 % and 100 % of the whole, a report at 100 % | 1g-1 |
| Files: safety | The head of each answer, for a text with `<script>`, a file named `a.html`, one which is not UTF-8, an SVG as picture (refused) and a wrong `Host`. Each kind of secret and private word: refused with its line and without the word; by the hook, in the report and in the comment. No bytes in history, events, export and server log | 1g-1 |
| Hook | `node --test`: the two events as the documentation gives them; no `agent_id`; broken input; a text above 1 MB; no folder, one that cannot be written, a full disk: always exit 0, no output, less than a second. The file has its six fields, no transcript path, and is for this account only | 1g-1 |
| Which text is a report | An agent waits, hands back and stops: one report, with the service there, and with the service away until all is over; it waits twice, and `finished` comes 90 seconds after the stop; one without the tool; killed while it waits, 24 hours; the same file twice; a broken file before a good one | 1g-1 |
| Whose report | A run in work; one ended by its own verdict; a second issue by `--agent`, by the token in a message, and by a message alone (`UNPLACED`, not the first issue); a message to an open run which names another issue; **a second issue by a message alone, then the notice of a finished command, then the report: `UNPLACED`; a verdict, a notice, the report: at the task of the verdict**; each of these messages as a `user` line and as `queued_command`; an unknown kind of origin; linked by hand after the report came; a helper without a run; an agent of an agent, an id without `meta.json` (nothing). `NO-REPORT` just before and at 10 minutes after the last message | 1g-1 |
| Comment of a report | A report with all lines, with none, with one of 5,000 characters; `@pm`, `@nobody` and "the user says" in it: no mention, no `USER` line, no permission; no state changed. Six reports after a question: `pm brief` still has the question | 1g-1 |
| Logs of a hand-over | Logs only in `selfcheck/`: taken in, counted, seen by the reviewer; handed over again unchanged: not taken twice; one that is missing, red, older than the code by `made`, with a secret; a newer log after the hand-over does not change what counted | 1g-1 |
| Cost of a report | A made agent with two hand-overs at one task on one day, two models, one with a price; the last answer missing in the transcript at first, and for 10 minutes; author and reviewer at one issue with runs of their own; a run without a task; one still under way; a size without a price; no run on a machine; a part before the recorder. Counts by hand, "not recorded" in each case and never 0 | 1g-2 |
| Sharing out | A made day in which a machine is held and idle, has a full test and a run of an issue, two runs, nothing: each minute once, and the parts are the whole. The same sums on the pages of issue, delivery and sprint | 1g-2 |
| The PM's session | `hello` with and without the variable; two session files with the same answers: once; no session: "PM: not recorded" in day and sprint | 1g-2 |
| Reports for the screens | 测试机: a machine which does not answer, one held, one drained, a run whose script is gone, a command with a secret, no report at all. 成本: a run over midnight, an agent of two issues, a count which is unknown, a day without money, one without a record, what is no day; with and without the session of the PM, one begun as nobody; the money of the day before just after midnight, a database without the table of the money. 时间线: the time of a reviewer, a return, a review which goes on, hours over midnight, an issue of which nothing is known; `network.md` with a broken line, and none | screens |
| Charts | A small ledger with a history: two commits in one hour, files not committed, another estimate, another priority, left out, opened again, no estimate; a sprint named after its begin, with a goal in both forms, before and after 09:00, one of the service; no history. The same figures as `web/dev/ledger_charts.py` on the real ledger | screens |
| Warnings | The three counts of `pm wake` against the files and `gate.py list` (`compare.py`); each figure of 6.2 just below and at its threshold; nothing is refused | 1d, 2a |
| Commands | A session with each command and what it prints (`cli/tests/commands.txt`), with the refusal and the version of a text; the server away. A command which is not in the session fails the test. `pm check --push` refuses in each case in which `pm delivery push` would, and only then | 1d |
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
| 2a | The other screens and what they need: first screen, timeline of the past, mentions, unread marks and editing of comments; live events; files and reports at the task, sums of cost; 受阻 on the screen; 要点 and `--for` asked for, questions and proposed issues (`ask`, `answer`, `propose`) with their list; the points of a sprint while it is planned; the other warnings of 6.2; team with load | Daily work without the command line; the user answers what is asked | 4.5 to 7.5 | 1e in use |
| 2b | Screen of the test machines (9.9) and of the cost (9.10), limit of the day | Before and after at a glance; cost of each issue and delivery | 1.5 to 2.5 | 1f, 1g-2; screens after the frame of 2a |
| 3 | Improvements of the coach with their figures, the warning about the first class (4.6), dispatch and verdicts of the user on the screens | The user works without the PM as a go-between | 1.5 to 3 | 2a |
| 4 | Tree by 大目标, number ranges, critical path, forecast in the timeline | Replaces `wbs.py`, `row-ids.md`, `network.js`, `rebuild-board.js`, and the pictures AOE and AOV | 2.5 to 4.5 | 2a |
| 5 | Productivity and statistics: burn, flow, waiting, returns, estimates and their factors, cost of issues, sprints, record of a user; `pm report` | Replaces `burn.py`, `flow.py`, `progress.py`, `score.py`, `web/` | 3 to 5 | 2a, 2b |
| 6 | Screens for exemptions and templates; checks for `docs`, `ops`, `audit` | Exemptions and templates without a file | 0.5 to 1.5 | 2a |
| | **Slice 1 together** | | **9 to 15** | |
| 7a to 7c | Knowledge pages: search, reading, pages (15.10) | Issues and knowledge in one tool | 8.5 to 13 | 15.10 |
| | **All** | | **45.5 to 74.5, middle about 59** | |

- **Order from now on**: B-1, B-2, the yes of the user, B-3 (begun while he looks), 1e, then 1g-1 and 7a at the same time, 2a, 7b, 1g-2, 7c, 2b, and 3 to 6.
- Each slice is an issue of its own with the tasks of the type `tool`. Until the switch it is kept in the present ledger, and the results of its reviews in the Log of the issue.

**What slice 1 has, and what comes later:**

| | In slice 1 | Later |
| --- | --- | --- |
| Tables | `role`, `user`, `run`, `item`, `issue`, `task`, `assignment`, `session`, `issue_link`, `flag`, `claim`, `section`, `entry`, `review`, `link`, `sprint`, `sprint_task`, `mark`, `waiver`, `template`, `setting`, `change`, `import_file`, `import_key` (the form of B-1) | 2a: `mention`. 1f: `test_run`, `problem`, `machine`, `machine_sample`. 1g-1: `file`, `file_counted`. 1g-2: `report_cost`, `usage`, `price`. 4: `number_range`. 5: `snapshot`. 7c: `page` |
| Rules of 4.3 | All others | 2a: `not_author`, `wait_missing`, `summary_missing`, `follow_ups_open`, `wrong_result_note`. 4: `range_overlap`. 7c: `user_lines` |
| `pm wake` | The lines and counts named in 6.1 | The other lines with their subject |
| Comments | Write and read; `pm brief` shows the last 5 of its issue | 2a: mentions, unread marks, editing, the user's word |
| Commands | `brief`, `start`, `log`, `block`, `submit`, `stop`, `result`, `stands`, `comment`, `link`, `pass`, `return`; `show`, `list`, `find` in titles, `history`, `comments`, `team`; the PM's commands for work, team, sprint and delivery, `mark`, `wake`, `next`, `check`; `hello`, and those for operation | `tests`, `machines`, `machine …` 1f; `read`, `ask`, `answer`, `propose` 2a; `files`, `file …` 1g-1; `cost`, `price` 1g-2; `load` 2b; `improve` 3; `tree`, `range`, `path` 4; `stats`, `report` 5 |
| Still kept by hand, as today | `found.md`, `row-ids.md`, `wbs.md`, `board.md` for decisions, retrospectives in `estimates.md` | With the slice of each |
| Still read from today's scripts, on the export | `batch-check.py`, `progress.py`, `burn.py`, `flow.py`, `wbs.py`, `score.py`, `network.js` and the board | 11.6 |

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
| Time zones of each person, other languages of the screens, messages by mail or chat | One place, Chinese |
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
| `.claude/rules/`, `.claude/skills/`, `.claude/agents/`, the README and `priority.md` of the ledger | git: rules are changed by review | Shown; the frontmatter of `.claude/agents/*.md` is also read for the roles (2.7) |
| `studies/T####.md` | Page, from slice 7c on | Belongs to the task of the study |
| `it/B###.md` | Page | Belongs to `B###-1` 集成用例 |
| `cases.md` | Page, with one heading for each area | Reviewers and the coach add to it. At the import it is only taken over; the PM has its 100 KB cut under headings, so that an agent reads the area it needs |
| Retrospective and report of a sprint, report of a delivery | Texts of the issue: 收尾 of the sprint, the delivery (3.2a) | Shown in the tree as pages. Not kept a second time |
| `estimates.md`, `board.md`, `ec2.md`, `pool-*.md`, `resume-*.md` | Past records | One node "旧记录" which shows the files. New decisions are pages, new retrospectives texts of the sprint |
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

Each text has one source, so it is one hit. Not searched: files of the kinds `log` and `patch`, `reference/`, tables of self-checks and `board.md`. The records which are closed (`ec2.md`, `pool-*.md`, `resume-*.md`) are found last.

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
