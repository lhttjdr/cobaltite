# PM service: design

A service for managing the work of this project: tasks, reviews, sprints, a team of users, estimates and machines. The human user, the PM (an AI agent) and about 20 specialist agents use the same data through screens, an HTTP API and a command line. It replaces the file ledger `.claude/ledger`.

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
15. [Open questions for the user](#15-open-questions-for-the-user)

## 1. Decisions in short

| Subject | Decision |
| --- | --- |
| Place | `tools/pm`, a Cargo workspace of its own: crates `api` (types), `server`, `cli`; folders `web` (screens), `templates`, `checks` |
| Process | One server process on `127.0.0.1:8766`, a systemd user unit which restarts by itself. The screens are inside the binary |
| Source of truth | One SQLite file, `~/.cobaltite/pm/pm.db`, outside git. The ledger files become an export which nobody edits |
| Team | Each worker is a user with a name: the human, the PM, "Java 工程师甲", "Java 工程师乙". The role gives permissions and instructions; several users have the same role |
| One task at a time | A specialist holds at most one task. Two tasks at once need two users. The size of the team is the limit of work in progress |
| "Not the own work" | Compared by user |
| Run | One execution of an agent, below its user: the work log, for time, signs of life and taking up again |
| Generic and special | The server knows only tasks, steps, reviews and sprints. Study, design, code and unit test come from a template file |
| Task state | Only the PM and the human change it. A specialist moves the step it was given |
| History | Each change is one row, written in the same transaction as the change. Nothing is deleted |
| Live updates | Server-sent events, numbered by the row of the history, so that a client which was away misses nothing |
| Way back | The export has the format of today's ledger, so the present scripts run on it again |

```
 browser (human)          pm (command line, agents)      cron, pool.sh
      |  cookie                 |  token                      |
      +-----------+-------------+-----------------------------+
                  v
        pm-server (actix-web)  -- rules, templates, forecasts
          |            |                 |
          v            v                 v
       pm.db     events to clients   export in the ledger format --> git
          ^
          +-- reads only: agent transcripts, git branches, pool.sh, linked files
```

## 2. Users, runs and permissions

### 2.1 The team

| Thing | What it is | Example | Lives |
| --- | --- | --- | --- |
| Role | What somebody may do and how: permissions here, instructions in `.claude/agents/<role>.md` | `java-engineer` | While the file exists |
| User | One worker: kind `human` or `agent`, name, one role, active or retired | `java-b`, Java 工程师乙 | Always |
| Assignment | A user has one duty at one step: `author` or `reviewer` | `java-b` writes `T1213.3` | From the dispatch until the step has passed, the verdict is given, or it is withdrawn |
| Run | One execution of an agent user: agent id of Claude Code, start, end, last activity | `R0412`, `a5cee3df765e500a6` | Until it ends |
| Work session | Time in which a run worked at a step | 14:54 to 14:56 | From `pm start` to `pm stop` or the hand-over |

Assignee, reviewer, author of a change and author of a comment are always users. The run stands beside them in the history, as a detail.

**Names.** The server gives them:

| | Rule | Example |
| --- | --- | --- |
| Id, for commands | Short name of the role and a letter, in order | `java-a`, `java-b`, `runtime-c`, `rules-a` |
| Name, on the screens | Chinese name of the role and 甲 乙 丙 丁 戊 己 庚 辛 壬 癸, then 子 丑 寅 … | Java 工程师甲, 设计审查员乙 |
| Roles with one worker | No letter | `pm`, `wbs` |
| The human | Chosen at the first start | |

A letter is given once. After `java-b` has retired, the next new one is `java-c`.

### 2.2 One task at a time

A specialist is in one of four states, which the server works out:

| State | When |
| --- | --- |
| 空闲 free | No assignment |
| 工作中 working | An assignment, and its step is in work or was returned |
| 等审查 waiting | It has handed over its step and the review is not finished |
| 已退役 retired | Not active |

- **An author keeps its task until the step has passed**, also while it is reviewed. Of the design hand-overs recorded today 6 in 10 come back, so the author is mostly needed again. A second task in between would be two tasks at once.
- A reviewer is free as soon as it has given its verdict. The next round goes to the same reviewer if it is free, because it knows the points.
- When the PM sets a task to `blocked`, its user becomes free. When the task goes on, the PM gives it to the same user if possible.
- A task in `merge-queue` holds nobody.
- The PM, the WBS planner and the human are not bound to one task.

**The PM assigns** with `pm dispatch T1213.3 --role runtime-engineer`. The server takes a free user of the role: first the one who worked at this task before, else the one who has been free longest; never one whom a rule excludes. `--user runtime-b` names one. If nobody is free, the server says who holds what, and the PM waits, withdraws somebody, or adds a user (`pm user add runtime-engineer`), up to the size of team which the human allows ([question 1](#15-open-questions-for-the-user)).

### 2.3 Runs, and going on with a new one

1. The dispatch opens a run for the user and prints a token, once. The PM puts it into the first line of the brief of the agent it starts. The database keeps only the hash.
2. A user has at most one open run. A new run ends the one before, and its token is void. Two agents can therefore never act as the same user.
3. The server finds the run number in the first message of a new transcript under `~/.claude/projects/…/subagents/` and links the agent id by itself. `pm run link java-b <agent id>` does it by hand.
4. **Last activity** is the latest of: a call with its token, a write to its transcript. A session left open by a run that ended is closed at that time, never at the time somebody noticed.

**Taking up again**: `pm resume java-b`.

| The agent of the last run | The command prints |
| --- | --- |
| Can still be asked | Its agent id, for a message. Run and token stay |
| Is gone | A token for a new run of the same user |

A new run has no memory. Its first command, `pm brief`, tells all it needs, in this order and at most about 80 lines:

1. Who it is: user, role, duty; task, step, round.
2. The brief of the task and the decisions of the PM.
3. "Where it stands": what is committed, what is not, what comes next. Every author keeps this section current.
4. The points of the last return and the common cause, if there is one.
5. Worktree, branch, last commit, number of uncommitted files (read from git now).
6. Claims, number ranges, linked study, design, points and self-check, as paths.
7. The last 10 lines of its log, and notes from other tasks.

The instructions of the role come from the agent file, which Claude Code loads by itself.

### 2.4 How a request proves its user

| Who | Proof | Valid |
| --- | --- | --- |
| Human | Passphrase, typed in the browser. The server keeps only an Argon2 hash, and gives a cookie (`HttpOnly`, `SameSite=Strict`) | 30 days from the last use |
| Human, for a sensitive act (last row of 2.6) | The passphrase again | That one act |
| PM | `pm login --user pm` shows a short code; the human sees the same code on the screen and allows it. The token lies in `~/.cobaltite/pm/pm.token`, mode 600 | Until a new PM session is allowed, at most 14 days |
| Specialist | Token from the dispatch, given with each call: `pm -t java-b.k7f3q9wz… log "…"` | Until the run ends |
| Reading | No proof needed, on this machine | Always |

- The token is given with each call, because the shell of an agent keeps no variables between calls.
- A change without a valid token is refused. There is no nameless change.
- The command line takes tokens of agents only. There is no way in it to act as the human.
- The server answers only to `Host: 127.0.0.1` or `localhost`, and a change by cookie needs the header `X-PM-Request`. A page of another site which the browser has open can therefore change nothing.
- First start: the server prints a one-time address, where the human sets the passphrase. The user does this in person.

**What this proves and what not.** All agents and the human work under the same Unix account. The rules stop mistakes and an agent that steps outside of its role, and the history shows who did what. They do not stop a program that deliberately reads another token or opens the database file. Two measures narrow this:

- The hook `.claude/hooks/guard.mjs` refuses commands which touch `~/.cobaltite/pm`, except through `pm`.
- The human signs in with the own browser, never in the Playwright browser which the agents share.

Only a separate Unix account for the server closes the rest ([question 2](#15-open-questions-for-the-user)).

### 2.5 Joining and retiring

| Case | What happens |
| --- | --- |
| Another worker for a known role | `pm user add java-engineer`: the PM may, within the size of the team |
| New file in `.claude/agents/` | The role is listed with no permissions. The human gives it a permission set on the screen; then users can be added |
| Role `pm` or `wbs-planner` | Only the human adds such a user |
| Built-in agents (`general-purpose`) | Role `helper`: `helper-a`, `helper-b` |
| **Retire** | `pm user retire java-c --why "…"`, only without an assignment. The token is void, the user cannot be assigned any more |
| What stays of a retired user | Everything: name, tasks, reviews, comments, changes, figures. The name is shown with "已退役" and is never given to another. "Not the own work" still counts what it did |
| Back again | The PM makes the same user active; its history goes on |
| Another human | The human adds a name; the new person sets the passphrase by a one-time address |

### 2.6 Permissions

A role is a set of permissions, in `tools/pm/roles.toml`. The server checks each request against it. "Own" means: the user has the assignment.

| Permission | Human | `pm` | `wbs-planner` | Authors | Reviewers | `merge-tester` | `helper` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Create tasks, groups, estimates, dependencies | yes | yes | yes | no | no | no | no |
| Change the state of a task | yes | yes | no | no | no | no | no |
| Assign, withdraw, resume; add and retire users | yes | yes | no | no | no | no | no |
| Plan, start and close a sprint | yes | yes | no | no | no | no | no |
| Submit a step | no | for a user whose run ended | no | own | no | own | no |
| Pass or return a step | yes | no | no | no | own | no | no |
| Log, result, time, links | yes | yes | yes | own | own | own | own |
| Comment, note for another task, finding | yes | yes | yes | yes | yes | yes | yes |
| Marks for the priority | yes | yes | yes | no | no | no | no |
| Start and end machines | yes | yes | no | no | no | no | no |
| Exempt a task from a rule | yes | with a reason; never from "not the own work" | no | no | no | no | no |
| Answer a question to the user | yes | no | no | no | no | no | no |
| Permission sets, rules, templates, thresholds, size of the team, users with the role `pm` | with passphrase | propose | no | no | no | no | no |

- Authors: `task-investigator`, `internal-designer`, the engineers, `manual-researcher`, `docs-writer`, `integration-designer`, `ec2-runner`. Reviewers: `feasibility-checker`, `design-reviewer`, `rules-reviewer`, `test-reviewer`. The template says which role may do which step.
- `feasibility-checker` may also write a design, as today.
- What the user says in a chat is entered by the PM: `pm answer Q12 --told "<words of the user>"`. It is shown as "told to the PM", never as an act of the human.
- `pool.sh up` and `down` ask `pm may machine.start` first. Until slice 5 the hook goes on refusing them to subagents.

## 3. Data model

### 3.1 Ids

| Id | For | Given by |
| --- | --- | --- |
| `T####` | Task; numbers go on from the ledger | Server, in the transaction that creates it, so no number is taken twice |
| `T####.n` | Step of a task, a real sub-task; `n` is its place in the template | Server |
| `G-…` | Group of the WBS above the tasks, such as `G-B.1` | WBS planner |
| `B###` | Sprint (one merge window, one batch), with steps `B###.n` | Server |
| `R####`, `F####`, `Q####` | Run, finding, question to the user | Server |

`T1213.3` and `T1213 code` name the same step in every command.

### 3.2 One tree for all work

Groups, tasks and steps are rows of one table `item` with a parent. This gives a WBS of any depth without special cases: a task may hang under a group, under a task, or under the step in which it was cut.

```
G-B.4 library routines                    group
└─ T0918 threads, XML, JVM                task
   ├─ T0918.1 study                       step
   └─ T0918.2 report                      step
      └─ T1290 threads, slice 1           task, cut in that step
         ├─ T1290.1 study
         └─ T1290.2 design …
```

### 3.3 Tables

Times are UTC seconds, shown in the zone of the machine. `version` counts the changes of a row (section 7.4).

| Table | Main fields | Notes |
| --- | --- | --- |
| `role` | name, label, permission set, team_max | |
| `user` | id, kind, name, role, active, created, retired, retire_reason | |
| `run` | id, user, agent_id, token_hash, started, last_activity, ended, end_reason | At most one open run for a user |
| `item` | id, kind (group, task, step), parent, position, title, short (Chinese), state, version | All kinds of work |
| `task` | item, template, template_version, priority, small, estimate_raw_h, estimate_h, estimate_low_h, estimate_high_h, progress, sprint, worktree, branch, started, finished | One for each item of kind task |
| `step` | item, key, sprint (for the steps of a sprint), round, submitted_by, skipped_reason | One for each item of kind step |
| `assignment` | user, step, duty, since, until, end_reason | At most one open author for a step; at most one open assignment for a specialist |
| `session` | user, run, step, from, to, minutes, source | Working time |
| `depends` | item, on_item, kind (`finish`, `order`) | `finish`: must be done before. `order`: same files, one after the other |
| `claim` | task, path pattern | |
| `section` | item, name, position, text, version | Long Markdown: 3.4 |
| `entry` | item, at, user, run, kind (log, comment, note), text, for_item | Short dated texts; a note names the task it is for |
| `review` | step, round, user, verdict, text, fault_step, cause, at | Each pass and each return |
| `link` | item, kind (file, commit, branch, page, url), target, label | |
| `sprint` | id, state (planned, active, closed), started, box_until, closed, size_limit, commit | |
| `sprint_task` | sprint, task, added, outcome (done, carried, backlog, dropped), to_sprint, reason | A task has one row in each sprint it was in. This shows the carry-over |
| `mark` | item or finding, C, M, R, G, U, ground, user, at | For the points |
| `finding` | id, class, place, what, page, found_by, met, why_wait, task, state | From `found.md` |
| `question` | id, item, text, recommendation, asked_by, answer, told_by, at | Decisions waiting for the user |
| `number_range` | area, from, to, task, note | From `row-ids.md`; two ranges of one area cannot overlap |
| `machine`, `booking` | id, cores, until, usd; machine, task, command, from, to | From `pool.sh`, `ec2.md`, `pool-queue.md` |
| `waiver` | item, rule, reason, user, at | An exemption from one rule |
| `template`, `setting` | name, version, text, accepted_by, at | Each version stays |
| `change` | seq, at, user, run, for_user, request, item, verb, fields before and after, reason | The history; `seq` is also the number of the live event |
| `snapshot` | at, total, closed, in_work, waiting, users busy, machines, usd | One row an hour, for the charts |
| `import_file` | path, sha256, content | Each old file as it was, byte for byte |

Every change goes through one function: it checks permission and rules, changes the rows and adds the `change` row in one transaction. There is no change without history, and a test proves it (section 12).

### 3.4 Long texts

- A text is kept as Markdown in **sections**, one for each `## ` heading of the task: Brief, Result, Cases, "Where it stands" and any other name. Each has its own version, so the PM can change the brief while the engineer writes the result.
- Log, time and reviews are not sections but dated rows (`entry`, `session`, `review`). Many can append at once without a conflict.
- All texts are searchable (full text search of SQLite with a three-character index, so that Chinese and Japanese work). "Was this met before?" becomes `pm find <words>`.
- Words that must not reach the public repository (a list in the settings, today in `review.py`) and tokens are refused when they are entered.

### 3.5 What stays a file in git

| File | Stays because | In the service |
| --- | --- | --- |
| `studies/T####.md` | Long, reviewed as a text, read beside the code | link |
| `selfcheck/T####-*`, logs | Written by scripts, read by the check of the hand-over | link; the check reads them |
| `it/B###.md` and its replies | Case tables | link of the sprint |
| `design/`, `docs/`, `reference/` | Product | link |
| `priority.md`, the rules for agents (today in `README.md`) | Rules are changed by review | thresholds are settings |
| `estimates.md`, `ec2.md`, `pool-*.md`, `resume-*.md` | Past records; nothing is added any more. New retrospectives are a text of the sprint | link; searchable through `import_file` |
| Files beside the tasks (patches, a C program) | Evidence | link to the task whose number they carry |

The server shows linked files read-only, and only below the ledger folder and the worktrees of this project.

## 4. Rules

### 4.1 States

```
          dispatch            all steps passed         sprint closed
  todo ------------> doing -------------------> merge-queue -----------> done
    ^                | ^  ^                        |                      |
    |        reason  v |  +---- a step returned ---+       reopen, reason |
    +------------- blocked                                                |
    ^                                                                     |
    +---------------------------------------------------------------------+
  any open state --- reason ---> dropped
```

A template with `finish = "direct"` has no `merge-queue`: the PM sets `done` when all steps have passed.

```
  step:  todo --> doing --> review --> done        skipped (reason)
                    ^          |
                    +-- returned (round + 1)
```

- The step says where the work is; the state of the task says what the PM decided. A specialist that cannot go on marks its **step** as blocked with the reason; the PM sees it at once and decides about the task.
- The PM moves each task. One change happens by itself: when a step of a task in `merge-queue` is returned, the task is `doing` again, and `pm wake` names it.

### 4.2 Generic rules

Each refusal has a code, a message which says what to do, and a test. Codes are fixed; numbers and names in the messages come from the data.

| Code | Refused when | Message |
| --- | --- | --- |
| `no_user` | A change without a valid token | `No user: give your token (pm -t …). The token of an ended run is void; ask the PM.` |
| `not_allowed` | The role lacks the permission | `java-b (java-engineer) may not change the state of a task: the PM does. Use: pm block "<reason>".` |
| `not_assigned` | A user works at a step it was not given | `java-b has no assignment at T1213.3 (author: runtime-a).` |
| `user_busy` | A specialist gets a second task | `runtime-a has T1213.3 (in review since 15:01). Free: runtime-c. Or: pm user add runtime-engineer.` |
| `nobody_free` | No free user of the role | `No runtime-engineer is free: runtime-a T1213.3, runtime-b T1268.3. Wait, withdraw one, or add one (team 21 of 24).` |
| `team_full` | A user is added above the size of the team | `The team has 24 of 24. Retire somebody, or ask the user for more.` |
| `user_retired` | A retired user is assigned, or one with an assignment is retired | `java-c is retired.` / `java-c has T1207.3: withdraw it first.` |
| `bad_transition` | The state cannot follow | `T1213 is blocked: from there only doing, todo or dropped.` |
| `reason_missing` | Blocked, dropped, returned, reopened or skipped without a reason | `Say why: --why "…".` |
| `depends_open` | Dispatch while a `finish` dependency is open | `T1213 waits for T1196 (doing, 75 %).` |
| `depends_circle` | A dependency or a parent closes a circle | `T0007 -> T0008 -> T0007 is a circle.` |
| `claim_overlap` | Dispatch while a task in work claims the same path | `crates/cobaltite-java/** is claimed by T1207 (java-a). Wait for it, or: pm after T1213 T1207.` |
| `claim_missing` | Dispatch of a step that changes files, and the task claims none | `T1213 claims no path: pm set T1213 claims=…` |
| `estimate_missing` | Dispatch without an estimate, or above 12 hours without a cut | `T1156 has 25 h: cut it (pm new --parent T1156).` |
| `begun_limit` | A dispatch of a new task while more than 40 are begun: in work, blocked or waiting for the merge | `41 tasks are begun, limit 40: finish or drop first.` |
| `step_order` | A step is begun or handed over before the one before it is done | `T1213.3 code cannot be submitted: design is in review.` |
| `step_taken` | A second author for a step | `T1213.3 has the author runtime-a since 13:05: pm withdraw runtime-a first.` |
| `submit_first` | A verdict on what was not submitted | `T1213.3 code was not submitted (it is doing).` |
| `own_work` | The reviewer wrote the step | `runtime-a wrote T1213.3 and cannot review it.` |
| `role_conflict` | The user had a duty in the task which the template excludes | `design-a reviewed the design of T1213; the code needs another reviewer.` |
| `cause_missing` | A return without its points, or a new round after the second return without the common cause | `Second return of T1213.3: the PM writes the common cause first (pm cause T1213.3 "…").` |
| `fault_missing` | A return which must name the step at fault and does not | `Name where the fault is: --fault design or --fault code.` |
| `check_failed` | A check of the template finds something | `T1213.3 is not handed over:` and the lines of the check |
| `open_parts` | A task is closed while a step or a child is open | `T1181 has open parts: T1251 (doing), T1291 (todo).` |
| `sprint_active` | A second active sprint | `B306 is active: close it first.` |
| `sprint_scope` | A task is added after the start without a reason, or above the size limit (15) | `B306 has started with 13 tasks: --why "…", or plan B307.` |
| `sprint_open` | A sprint is closed before its own steps have passed, or while a task has no outcome | `B306 cannot be closed: B306.2 is doing; no outcome for T1213, T1287.` |
| `carry_limit` | More is carried over than half of the size limit | `9 tasks carried over, at most 7: send the others to the backlog.` |
| `range_overlap` | A range of numbers is taken | `CALLS 1200 to 1249 belongs to T1118. The next free one begins at 1400.` |
| `version_conflict` | The same field or section was changed since it was read | `Result of T1213 was changed by runtime-a at 14:50 (version 7, yours 6).` |
| `private_text` | A word of the private list, or a token | `Take this out first, the repository is public: "…".` |

New tasks are never refused for their number. When more were added than closed in 24 hours, `pm new` says so and asks for `--because wrong-result`, `refused` or `user`; the rest is a finding.

### 4.3 Sprints

A sprint is one merge window. It is also the batch, and there is one number for both.

- **Plan**: the PM puts tasks in. The server proposes the carry-over first, then what is through, in the order of the points.
- **Start**: fixes the scope and the end of the time box.
- **Steps of the sprint**: from the sprint template: integration cases, integration test. The test can be submitted only when all its tasks have passed their steps. A return names the task and the step at fault, and opens these again.
- **Close**: the tasks in `merge-queue` become `done`. Each other task gets an outcome: carried to the next sprint, or back to the backlog. Its id, steps, reviews and texts stay as they are. A sprint whose time box ended red is closed with a reason; then nothing becomes `done`.
- **Afterwards**: the old sprint shows every task that was ever in its scope, with its outcome. A sprint without tasks is shown too.

At the end of the time box nothing is closed by itself; `pm wake` says that the box is over.

### 4.4 What comes from where

| Generic, in the server | From the template |
| --- | --- |
| States, reasons, dependencies, circles, claims, limits | Which steps, in which order, with which names |
| One task for one user; submit before a verdict; not the own work | Which roles write and review each step |
| Points of a return; cause from the second one on | Which step a fault may be sent back to |
| Sprints and carry-over | Pairs of duties which one user may not have in a task |
| Versions, permissions, private words | Checks at the hand-over; weight of each step; whether it ends by a merge |

## 5. Templates

A template is a TOML file in `tools/pm/templates`. The server reads it; a changed file takes effect only after the human has accepted the difference on the screen. A task keeps the version with which it began.

```toml
name   = "software"
label  = "软件开发"
finish = "merge"                 # or "direct"
change_files = ["code"]          # these steps need claims

[[step]]
key = "study"
label = "调查"
author = ["task-investigator"]
reviewer = ["feasibility-checker"]
progress = 10                    # progress of the task when this step is done
skip_if_small = true

  [[step.check]]
  at = "pass"
  file = "selfcheck/{task}-points.md"
  message = "The checker of the study writes the points of the review first."

[[step]]
key = "design"
label = "设计"
author = ["internal-designer", "feasibility-checker"]
reviewer = ["design-reviewer"]
progress = 40
fault = ["study", "design"]      # where a return may be sent
reopen = true                    # the author of a later step may return it after its pass

  [[step.check]]
  at = "submit"
  run = ["python3", "-I", "checks/proof.py", "design"]

[[step]]
key = "code"
label = "实装"
author = ["runtime-engineer", "grammar-engineer", "java-engineer", "procobol-engineer"]
reviewer = ["rules-reviewer"]
progress = 75

  [[step.check]]
  at = "submit"
  run = ["python3", "-I", "checks/proof.py", "code"]

[[step]]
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

| Template | Steps | Ends by |
| --- | --- | --- |
| `software` | 调查 study, 设计 design, 实装 code, 测试 unit | merge |
| `docs` | 研究 research, 撰写 write, 审校 review | merge |
| `ops` | 计划 plan, 执行 do, 验证 verify | direct |
| `audit` | 调查 study, 报告 report | direct |
| `sprint` (for sprints) | 集成用例 itdesign, 集成测试 it | direct |

- **A check** is a file that must exist, or a program. The program gets the task as JSON on its input, has 30 seconds, and refuses by ending with 1; its lines go to the author. Programs come only from template files, never from a request.
- `checks/proof.py` is the self-check of today's `gate.py proof`: points answered, kinds present, evidence that exists, logs green and newer than the code, the table of combinations. It stays a script beside the template, because it is about COBOL and not about managing work.
- `review` in `docs` and `verify` in `ops` have a reviewer and no author; the pass closes them. `research`, `write`, `plan` and `do` are done when they are submitted.
- Submitting a step again opens every later step, because these rest on it.
- The exceptions which `gate.py` has in its code (task ids, dates of a rule) become rows of `waiver`.

## 6. What the service works out itself

| What | How | Shown |
| --- | --- | --- |
| **Who is free** | From the assignments (2.2) | users, `pm next` |
| **Stale** | A step is `doing`, and for 120 minutes its user had no activity and wrote no entry. After 30 minutes the user is shown as quiet | wake, users |
| **Next action** | From the state of the steps: author missing, reviewer missing, returned and nobody at it, all passed, box over | `pm next`, reviews |
| **Ready to dispatch** | `todo`, dependencies done, no overlap of claims, a free user of the role; in the order of the points | `pm next`, planning |
| **Points** | `3.0 C + 2.5 M + 2.0 R + 1.5 G + 1.0 U`, floors, inheritance over dependencies, size factor: the formula of `priority.md`, unchanged. The parts are shown with the sum | everywhere |
| **M, met again** | Proposed from the number of findings and causes linked to the task. A person sets it | marks |
| **Progress** | The weight of the last step done (10, 40, 75, 95, 100) | board, reports |
| **Working time** | Sum of the sessions | task, statistics |
| **Estimate factor** | For each kind of work and role: median of actual ÷ **raw** estimate over the last 10 finished tasks. A new estimate is raw × factor | new task, statistics |
| **Burn chart** | Rows of `snapshot`: all tasks and closed tasks; added and closed in 24 and 72 hours. More added than closed gives a warning | statistics |
| **Critical path** | Longest chain over `finish` and `order` of the open tasks of high priority and what they wait for, by remaining hours; slack of each | Gantt, `pm path` |
| **Forecast** | Open tasks are given, in the order of the points, to the active users of the role each step needs. Duration: remaining hours × (time from start to end ÷ working time) of that kind. Shown as a range | Gantt, planning |
| **Bottleneck** | The role for which most hours wait, compared with its number of users | users, planning |
| **Flow** | In work, throughput, median and 85 % of the time from start to end, age against the 85 % line, wait for a review, share passed at the first review, returns by cause | statistics |
| **Figures of a user** | Tasks done, hours, share passed at the first review, returns by cause, actual ÷ estimate; for reviewers the points found and what a later step still found | user |
| **Sprint figures** | Scope, done, carried, share done (aim 80 %), hours, cost, returns | sprint |

**The raw estimate is kept.** Today only the corrected figure is stored and compared with the actual time. A factor computed from corrected figures moves towards 1 and undoes itself. Imported tasks have no raw figure; their stored one is used until 10 new tasks of that kind have ended, and the screen says so.

**Figures of one user are small numbers.** Two users of a role run the same model with the same instructions; a difference mostly comes from their tasks. Below 10 finished tasks the screen shows the count and no rate, and factors are computed for the role, never for one user.

**Wake list**, one line each, the most urgent first:

| Kind | When |
| --- | --- |
| `BLOCKED` | A task or a step is blocked |
| `LOST` | A user has an assignment, its run ended, and nothing was handed over: `pm resume` |
| `STALE` | As above |
| `REVIEW` | Submitted, no reviewer assigned |
| `RETURNED` | Returned, nobody at it; with the number of returns |
| `CAUSE` | Second return without a common cause |
| `CLOSE` | All steps passed, state still `doing` |
| `BOX` | The time box of the sprint is over |
| `ANSWER` | The user answered a question |
| `FOREIGN` | An exported file was changed by hand (11.4) |
| `DISPATCH` | Free users, each with the first task they could take |

The service proposes and never dispatches: it cannot start agents, and the PM decides.

## 7. API

JSON over HTTP under `/api`. Fields have the names of section 3.

### 7.1 Requests

| Request | Purpose |
| --- | --- |
| `GET /api/items?state=doing&user=java-b&sprint=B306&q=…&fields=…` | List and search; at most 200, then `next` |
| `GET /api/items/T1213?with=sections,entries,steps,links,changes` | One item; the parts only when asked for |
| `GET /api/tree?root=G-B&depth=3` | WBS |
| `POST /api/items` | New task, group or child |
| `PATCH /api/items/T1213` | Change fields |
| `PUT /api/items/T1213/sections/result` | Write one long text |
| `POST /api/items/T1213/entries` | Log, comment, note for another task |
| `POST /api/items/T1213/state` | Change the state |
| `POST /api/items/T1213/{depends,claims,links,marks,waivers}` | Add; `DELETE` takes away |
| `POST /api/dispatch` | Assign a user and open its run; answers with the token |
| `POST /api/steps/T1213.3/{start,stop,submit,pass,return,block,skip,cause,withdraw}` | Work at a step |
| `GET`, `POST`, `PATCH /api/sprints/B306`; `POST …/{start,close}` | Sprints |
| `GET /api/wake`, `/api/next`, `/api/path`, `/api/forecast`, `/api/stats/{burn,flow,estimates,returns}` | Computed |
| `GET`, `POST /api/{findings,questions,ranges,machines,bookings}` | The other records |
| `GET /api/users?role=…&free=1`, `POST /api/users`, `POST /api/users/java-b/{resume,retire,activate}`, `GET /api/users/java-b/{brief,runs,stats}` | The team |
| `POST /api/login`, `/api/logins/{code}/allow` | Sign-in; allowing a PM session |
| `GET /api/changes?item=T1213&user=…&since=…` | History |
| `GET /api/events?since=48213` | Live events |
| `GET /api/health` | Version, mode, number of the last change |

### 7.2 Examples

Dispatch, by the PM:

```
POST /api/dispatch
Authorization: Bearer pm.…
Idempotency-Key: 6f1c…
{"step": "T1213.3", "role": "runtime-engineer", "duty": "author"}

201
{"user": "runtime-b", "name": "运行时工程师乙", "run": "R0412", "token": "runtime-b.k7f3q9wz…",
 "step": "T1213.3", "task_state": "doing", "why_this_user": "coded round 2", "change": 48213}
```

Hand-over, refused by a check of the template:

```
POST /api/steps/T1213.3/submit
Authorization: Bearer runtime-b.…
{"what": "9e041c978, 4 rows, unit.log 31/31", "commits": ["9e041c978"]}

422
{"error": "check_failed",
 "message": "T1213.3 is not handed over:",
 "details": ["point P7 of selfcheck/T1213-points.md has no line which answers it"],
 "change": null}
```

Return of a unit test:

```
POST /api/steps/T1213.4/return
{"points": "DBL-052/W1 refuses a valid program (pp. 31-32)", "fault": "design"}

200
{"step": "T1213.4", "round": 2, "reopened": ["T1213.2", "T1213.3", "T1213.4"], "change": 48240}
```

Changing a text which somebody else changed:

```
PUT /api/items/T1213/sections/result
{"version": 6, "text": "…"}

409
{"error": "version_conflict", "message": "Result of T1213 was changed by runtime-a at 14:50 (version 7, yours 6).",
 "current": {"version": 7, "text": "…"}}
```

### 7.3 Errors

The body is always `{error, message, details, change}`. `error` is a code of section 4.2. The message is written for an agent: what is wrong and what to do.

| Status | When |
| --- | --- |
| 400 | The request is not well formed; the field is named |
| 401, 403 | `no_user`; `not_allowed`, `not_assigned` |
| 404 | No such item |
| 409 | A conflict with the present state: transitions, order, versions, claims, busy users, taken steps |
| 422 | Something is missing in the content: reasons, checks, estimates |
| 423 | The server is in mirror mode (11.3) |
| 500 | A defect; the text is in the server log, nothing was changed |

### 7.4 Many agents at once

- One process, one writing connection. Each change is one transaction; changes follow each other. Reading goes on meanwhile, because SQLite runs in WAL mode ([sqlite.org/wal.html](https://www.sqlite.org/wal.html)).
- Appending (log, comment, time, finding) never conflicts.
- Verbs (`dispatch`, `submit`, `pass`, `state`) are checked against the state inside the transaction. Of two requests for the same step or the same free user, one gets it and the other is refused.
- Fields and sections are changed with the version that was read. The change is refused only if **the same** field or section was changed since; other changes of the task do not matter.
- `Idempotency-Key`: a request repeated after a lost answer gets the first answer again and does nothing twice. Kept for 24 hours. The command line sets it by itself.
- A check program runs before the transaction. If the step changed meanwhile, the request is refused.

### 7.5 Live events

`GET /api/events` is a stream of server-sent events. Each is one row of `change`:

```
id: 48213
event: change
data: {"item":"T1213.3","task":"T1213","verb":"dispatch","by":"pm","user":"runtime-b","fields":["state","assignment"]}
```

- It says what changed, not the new content; the page fetches what it shows.
- After an interruption the browser sends the last number, and the server sends what came after it.
- `event: activity` tells every 10 seconds who is active. It is not stored.
- Agents do not listen; they ask.

## 8. Command line

`pm` is a small Rust program which calls the API. Agents call it by its absolute path, `/home/demo/Workspaces/koopa-rs/tools/pm/pm`, from every worktree.

- Output: one line for a change, a short table for a list, at most 40 lines (`pm brief`: 80); `--all` gives everything, `--json` the answer of the API.
- `-` as a text reads it from the standard input, so that long texts need no quoting.
- Exit code: 0 done; 1 refused, with the message; 2 wrong use; 3 the server does not answer. It tries for 30 seconds, then fails. It never writes to a file instead.

```
$ pm -t runtime-b.k7f3… start
运行时工程师乙 · T1213.3 code · author · round 3 · since 14:54
Read: pm -t runtime-b.k7f3… brief

$ pm -t runtime-b.k7f3… submit "9e041c978, 4 rows, unit.log 31/31"
T1213.3 code submitted (round 3). You keep the task until the review is over.

$ pm wake
wake 15:10: 5 lines
REVIEW    T1213.3 code       submitted 15:01, no reviewer; free: rules-a
RETURNED  T1268.3 code       round 2, nobody at it since 14:41; was runtime-a
LOST      T1207.3 code       java-a, run ended 13:58: pm resume java-a
STALE     T1146.2 design     designer-b, no activity for 134 min
DISPATCH  java-b, free since 12:20: T1123 84 points 6 h  uses missing without a word

$ pm team
java-engineer      java-a  T1207.3 code   run ended ⚠      java-b  free 2h50
runtime-engineer   runtime-a free 0h29    runtime-b  T1213.3 code  in review
team 22 of 24 · working 11 · waiting 4 · free 7
```

### 8.1 Commands

| For | Command |
| --- | --- |
| Every specialist; the token knows user, task and step | `brief`, `start`, `log <text>`, `block <reason>`, `submit <what>`, `stop [--end]` |
| | `result -`, `stands -`, `note <task> <text>`, `finding …`, `link <file or commit>` |
| Reviewer | `pass <what was read>`, `return <points> [--fault <step>]` |
| Reading | `show <id>`, `list [filters]`, `tree [id]`, `find <words>`, `history <id or user>`, `team` |
| PM: work | `new`, `set <id> field=value …`, `after <id> <id>`, `state <id> <state> [--why]`, `dispatch`, `withdraw`, `resume`, `cause`, `waive` |
| PM: team | `user add/retire/activate/show`, `run link/end` |
| PM: overview | `wake`, `next`, `check <sprint>`, `report`, `path`, `stats burn/flow/estimates/returns` |
| PM: sprints | `sprint new/add/remove/start/close/show` |
| PM: other records | `mark`, `range take/free/list`, `ask`, `answer --told`, `machine list/book` |
| Operation | `login`, `import`, `export`, `backup`, `restore` |

### 8.2 What each present script becomes

| Today | Becomes |
| --- | --- |
| `gate.py submit/pass/return T#### <loop> <who> "…"` | `pm submit/pass/return`; who and which step come from the token |
| `gate.py proof` | `pm submit --try` |
| `gate.py list [batch]` | `pm next [B###]` |
| `gate.py check`, `gate.py push` | `pm check B### [--push]`, exit code as today |
| `gate.py json` | `GET /api/items` |
| `new-task.py`, `new-task.sh` | `pm new` |
| `wake.py`, `batch-check.py` | `pm wake` |
| `review.py` | `pm pass`, `pm return`: the reviewer enters the report itself. Its lines for `cases.md` stay an edit of that file |
| `wbs.py`, `wbs.md`, `wbs-nodes.tsv`, `wbs-tasks.md` | `pm tree`, screen WBS. The dictionary and the plan of `wbs.md` become the texts of the groups |
| `score.py`, `scores.tsv` | `pm next --points`, `pm mark` |
| `batches.py`, `batches.tsv` | used once by the import; then `sprint_task` |
| `progress.py` | `pm report [B###]` |
| `burn.py`, `burn.tsv`, `burn.svg` | `pm stats burn`, screen statistics |
| `flow.py` | `pm stats flow` |
| `network.js`, `network*` | `pm path`, screen Gantt |
| `rebuild-board.js`, `board.md`, `board.html`, `web/` | the screens |
| `row-ids.md` | `pm range`. `rows.py` stays: it compares worktrees |
| `codes.py`, `design-snapshot.sh` | stay: they are about the code, not about tasks |
| `returns.tsv`, `found.md` | `pm stats returns`, `pm finding` |
| `ec2.md`, `pool-queue.md` | `pm machine` |

## 9. Screens

In Chinese; the labels of steps come from the template. All screens share a header with search, the filter by user, sprint and priority, the open questions to the user and the state of the live connection. The filter stands in the address, so a view can be linked. Every change on a screen goes through the same API and the same rules; a refusal shows its message where the change was tried. The figures in the sketches are examples.

### 9.1 Board

Purpose: where each task stands. "Sprints" first, the newest open; "Backlog" last, with `todo` only.

```
▾ Sprints
  ▾ B306  进行中 · 范围 13 · 完成 4 (31%) · 时间盒到 18:30                 [结束]
    待办 2         进行中 5            阻塞 1        确认中 3      ✓ 完成 4
    ┌───────────┐ ┌────────────────┐ ┌───────────┐ ┌──────────┐ ┌─────────┐
    │T1122  88分│ │T1213      调试行│ │T1125      │ │T1287     │ │T1155    │
    │指南列表   │ │实装 审查中 第3轮│ │等 T0941   │ │等合并    │ │15:02    │
    │8h         │ │▓▓░░ 40% 运行时乙│ │           │ │          │ │         │
    └───────────┘ └────────────────┘ └───────────┘ └──────────┘ └─────────┘
  ▸ B305  已结束 · 完成 11 / 17 · 结转 B306: 6
  ▸ B304  已结束 · 空
▸ Backlog  148
```

- A card shows the generic state; the running step and its user stand on it as a line of text.
- Dragging a card changes the state; a dialog asks for the reason where one is needed.
- A closed sprint shows its done tasks and those carried over, with the sprint they went to.

### 9.2 Backlog and sprint planning

Purpose: choose what the next sprint holds.

```
 Backlog  按分数 ▾   可派工 ▾           │  B307 计划   7 / 15 个 · 21 h · 预计 5–8 h
 ⠿ T1122  88  8h   指南列表             │  结转自 B306 (最多 7)
 ⠿ T1123  84  6h   缺少的 uses  等T1122 │   ⠿ T1213  2h  调试行
 ⠿ T1177  71  3h   空的 yes             │   ⠿ T1268  1h  ACCEPT 名称
 ⠿ T0955  58  5h   示例确定的点          │  新加入
   …                                    │   ⠿ T1287  已通过全部子任务
 空闲：Java 乙、运行时甲、文档甲           │  ⚠ T1213 与 T1207 占用同一路径    [开始]
```

Dragging a row to the right adds it. The order in the backlog follows from the points; who wants another order changes a mark and gives its ground, so the reason stays visible.

### 9.3 Task

Purpose: everything about one task, on a page of its own and as a panel beside the other screens.

```
 G-B.2 › T1196 › T1213                                  进行中 ▾   高 · 72分
 check/lint/流程图：WITH DEBUGGING MODE 时调试行被当注释
 ┌ 子任务 ───────────────────────────────────────────┐ ┌ 资料 ─────────────┐
 │ ✓ 1 调查   调查员甲    → 审 可行性检查员甲   1 轮    │ │ 模板   软件开发    │
 │ ✓ 2 设计   设计师乙    → 审 设计审查员甲     3 轮    │ │ 估算   2h (原 4h) │
 │ ◔ 3 实装   运行时工程师乙 → 审 规则审查员甲  3 轮    │ │ 实际   4.5h  ⚠    │
 │ ○ 4 测试                                  [派工]   │ │ 依赖   –          │
 └───────────────────────────────────────────────────┘ │ 冲刺   303 → 306  │
 [说明] [结果] [审查 7] [日志 24] [时间] [链接 9] [历史]  │ 分支   t1213-…    │
   第 3 轮退回 · 规则审查员甲 · 15:00                    │ 占用   crates/…   │
   (1) 设计：RM 允许在 OBJECT-COMPUTER 前…              └───────────────────┘
```

"历史" lists each change with user, run, time and the value before and after.

### 9.4 WBS

Purpose: what work exists and how it is divided. A tree table of any depth.

```
 编号               内容                    状态    估算   子项合计  实际  负责        依赖
 ▾ G-B              方言规则                95 个    –     308 h   141h
   ▾ G-B.4          MF 库例程                6 个    –      18 h
     ▾ T0918        线程、XML、JVM           进行中  18 h    16 h   3h
       ✓ T0918.1    调查                    完成                   1h   调查员甲
       ▾ T0918.2    报告                    待办
         ▾ T1290    线程，切片 1             确认中   3 h            2h
           ✓ .1 调查  ✓ .2 设计 …
     ! 还有范围，但没有未完成的切片                                      [拆分]
```

Rows are opened and closed one by one or by level; the browser remembers it. A row can be moved to another parent. A task with scope left and no open part is marked, which replaces the list of gaps.

### 9.5 Gantt

Purpose: what happened, what runs, what comes, and what decides the end. The same tree as 9.4 at the left; the rows can also be grouped by user, to see how each is occupied.

```
                          12-30                12-31        现在│ 01-01
 ▾ B306                                        ▐████████████████▌╌╌╌╌╌╌┐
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

### 9.6 Reviews and gates

Purpose: who waits for whom. The first screen for the PM and the user.

```
 等审查 3                                     退回待改 2                等用户 1
 T1213.3 实装  第3轮  9 分钟  无审查者 ⚠       T1268.3 实装 第2轮        Q0012 …
 T1289.4 测试  第1轮  4 分钟  测试审查员甲      T1146.2 设计 第2轮 ⚠根因
 冲刺 B306   集成用例 ✓ 第3轮   集成测试 ○ 等 T1213 的测试
```

A click opens the submitted text, the points of the review, the linked files and the earlier rounds side by side. The user may pass or return here too.

### 9.7 Team and machines

Purpose: who does what now, who is free, and what it costs.

```
 团队 22 / 24    工作中 11 · 等审查 4 · 空闲 7                    [添加成员] [权限]
 Java 工程师
   ● 甲  T1207.3 实装   2h10   运行已结束 ⚠ [恢复]      7 天 18 h · 完成 6
   ○ 乙  空闲 2h50      可接 T1123                      7 天 11 h · 完成 4
 运行时工程师                                            ⚠ 瓶颈：等待 31 h / 3 人
   ○ 甲  空闲 0h29      可接 T1268.3
   ◔ 乙  T1213.3 实装   等审查 9 分钟                    7 天 26 h · 完成 7
   ◌ 丙  T1146.3 实装   安静 34 分钟
 ▸ 已退役 3
 待批准：PM 会话 4F7-K2  [允许]

 机器 i-066288…  32 核  到 18:03   T1289  cargo test …   今天 11.2 / 45 美元
```

A click on a user opens its page: task now, runs, all tasks and reviews, hours, returns by cause, actual against estimate, and its changes. "Filter by user", there and in the header, leads to board, Gantt and WBS with only its tasks. A retired user has the same page.

### 9.8 Statistics

Purpose: does the work converge, and where is time lost.

```
 [燃尽] [流动] [估算] [退回] [成员] [冲刺]
 总数 1267 ─────────────────╮     24 h：新增 12 · 完成 9  ⚠ 新增多于完成
 完成 1028 ───────────╮     │     在制 26 · 团队 22
                      └ 239 ┘     周期 中位 9 h · 85% 31 h     首审通过 设计 38% 实装 52%
```

| Tab | Content |
| --- | --- |
| Burn | All and closed tasks over time |
| Flow | Time from start to end, age of what is in work, throughput, waits |
| Estimates | Factor for each kind; actual against estimate, one point for each task |
| Returns | By step, cause, sprint and role |
| Users | The figures of section 6, with the number of tasks they rest on |
| Sprints | Scope, done, carried, hours, cost |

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
| Split tasks (several parts in one bar) | The bar is drawn by our own template, with its parts inside |
| Vertical marker for "now" | `highlightTime` of the free edition marks the column of the present hour |
| Tasks without dates | Not needed: every open task gets its dates from the forecast |

The Gantt is the least widespread of these libraries (224 stars on GitHub, one maker). It is used read-only and behind one component of our own, so that it can be replaced. Second choice: [dhtmlx-gantt](https://github.com/DHTMLX/gantt) 10.1.2, 2026-12-18, community edition under MIT, with much the same functions left to the paid edition. `gantt-task-react` was not taken: its last release is of 2022.

### 10.2 Server

| For | Choice | Version, date | Licence |
| --- | --- | --- | --- |
| HTTP | [actix-web](https://crates.io/crates/actix-web) | 4.25.2, 2026-12-29 | MIT or Apache-2.0 |
| Database | [rusqlite](https://crates.io/crates/rusqlite), with SQLite built in | 0.44.0, 2026-12-10 | MIT |
| Types for TypeScript | [ts-rs](https://github.com/Aleph-Alpha/ts-rs) | 12.0.1, 2026-01-31 | MIT |
| Screens inside the binary | [rust-embed](https://crates.io/crates/rust-embed) | 8.14.0, 2026-11-11 | MIT |
| Passphrase | [argon2](https://crates.io/crates/argon2) | 0.6.0, 2026-08-27 | MIT or Apache-2.0 |
| Command line | [clap](https://crates.io/crates/clap) | 4.6.10, 2026-11-24 | MIT or Apache-2.0 |

- `rusqlite` and not `sqlx`: there is one writer, and a rule reads and writes within one transaction; asynchronous access brings nothing here. It runs on a thread of its own.
- Server-sent events need no library. The WebSocket of the present board is not needed, since only the server sends.
- Changes of the table structure are numbered SQL files in the server, run at the start, after a backup.

### 10.3 From Rust types to TypeScript types

1. All types of requests, answers, events and error codes are in the crate `api`. Server and command line use them directly.
2. A list `ROUTES` in the same crate names method, path, request type and answer type of each request.
3. `cargo test -p pm-api` writes `web/src/api/types.ts` (by `ts-rs`, 64-bit numbers as `number`) and `web/src/api/routes.ts` from the list. Both files are in git.
4. The test fails when the files in git differ from what it wrote. A changed Rust type that the screens do not follow is then an error of `tsc`.

An OpenAPI description is not made: nobody outside needs it, and a usual tool for it, [openapi-typescript](https://www.npmjs.com/package/openapi-typescript), is marked as no longer maintained.

## 11. Moving over

### 11.1 What is imported

Counted on 2026-12-31 about 15:00. The import counts both sides again each time it runs, and lists each difference.

| Source | Rows | Goes to |
| --- | --- | --- |
| `tasks/`, `tasks/done/` | 1,268 tasks: 240 open (184 todo, 28 in work, 12 blocked, 16 waiting for the merge), 1,028 closed (973 merged, 55 dropped) | `item`, `task`, `section`, `entry`, `session`, `review` |
| Other files in these folders | 11 | `link`, `import_file` |
| `gates.tsv` | 1,841 | `step`, `review`, `change` |
| `returns.tsv` | 1,055 | `review.cause` of its own kind: it has no time and is not matched to a gate line |
| `scores.tsv` | 340 | `mark` |
| `batches.tsv`; fields `batch`, `sprint`, `from_sprint` | 925; 270, 42, 14 | `sprint_task` |
| `burn.tsv` | 144 | `snapshot` |
| `row-ids.md` | 267 | `number_range` |
| `found.md` | 125 | `finding` |
| `wbs.md` | the groups A to K and below, the gaps | `item` of kind group; a gap becomes a task in `todo` without estimate |
| `estimates.md`, table History | 418 | compared with the tasks; not stored a second time |
| History of git, lines `+state:` | 4,723 | `change`: when each task was begun and closed |
| `board.md`, section of decisions | read by the PM | `question` |

**Users of the past.** `gates.tsv` has 213 different names: roles, agent ids and free words. Each becomes a retired user with that name, and its role where the record of the agent tells it. Names which mean somebody now at work on an open task are mapped to a user of the new team by a small table which the PM fills before the switch; the import refuses to go on while such a name of an open task is not in it. Figures of the past are therefore by role, those of single users begin with the switch.

### 11.2 Malformed old records

Nothing is dropped and nothing is guessed: the old text stays in `import_file`, and each line below is in the report of the import.

| Found today | Number | What the import does |
| --- | --- | --- |
| Priority as 1, 2, 3 or with words behind it | 112 | 1 = high, 2 = medium, 3 = low; the words become a comment |
| No size, no estimate | 35 | Empty; `estimate_missing` asks for it at the dispatch |
| Old state words (`merged`, `review`) | 975 | `merged` = done, `review` = doing; also `planned`, `running`, `ready-to-merge` |
| No valid `updated` | 583 | Time of the last commit of the file |
| Log lines without date and time in the usual form | 1,166 | Entry with the date it has, or that of the line before; order kept |
| Lines which go on from the one before | 1,191 | Part of that entry |
| Time lines in another form | 121 of 3,445 | Entry, not a session: no minutes are made up |
| `actual_min` is not the sum of its sessions | 344 of 994 | `actual_min` counts; the sessions are kept beside it, the task is marked |
| Session left open in a closed task | 2 (T0722, T0941) | Closed at the last log line |
| Field twice, line without a field | T0103, T0461 | Last value counts; the line becomes a comment |
| File which is not UTF-8 | 1 (`T0384-afc.out`) | Kept as bytes |
| Gate lines out of order in time | 9 | Order of the file counts, as in `gate.py` |
| Tasks in work without claims | 22 | `claim_missing` asks at the next dispatch |
| Headings that only one task uses | many | Sections with that name |

### 11.3 The switch

The database is filled again and again while the files still rule, so that the last step is small.

1. **Mirror.** The server runs in mirror mode for at least one working day. It imports each changed file within seconds and refuses every change (`423`). The present board stays in use.
2. **Compare**, every hour: the counts of 11.1; the state, steps, returns and points of each open task against `gate.py json`, `score.py` and `wake.py`. The switch needs a day without a difference that is not explained.
3. **Prepare.** Changed texts of the skills `task-flow`, `task-work`, `schedule`, `triage`, `progress`, `ec2-round`, `pm-methods`, of the agent files, the rules and the ledger README, on a branch. The human has set the passphrase; the team is created.
4. **The moment**: directly after a batch was pushed, when the fewest are at work. The PM gives out nothing new.
5. `pm switch` does, in this order:
   1. takes the write permission from the task files and tables of the ledger, and puts in place of each old script one which names the new command and ends with 2;
   2. imports what changed since the last pass, twice, until the hashes of all files are the same before and after;
   3. compares the counts, and stops with everything as before if one differs;
   4. goes to live mode, and writes the first export;
   5. prints a token for each user who has a task.
6. The PM sends each running agent its token and the path of `pm`, and merges the branch of step 3.

Nothing is lost in between: an agent that still writes the old way gets an error with the new command, not silence. Steps 5.1 to 5.5 take minutes; no agent has to stop.

### 11.4 Export

- The server writes the ledger's own format back to `.claude/ledger`: task files, `gates.tsv`, `returns.tsv`, `scores.tsv`, `burn.tsv`, `row-ids.md`, `found.md`; and new files `pm/users.tsv`, `pm/sprints.tsv`, `pm/questions.md` for what the old format cannot hold. No token and no hash is among them.
- It is written one minute after a change, only the files that differ. The present board works on it until the new screens are there.
- Once a day and at the close of a sprint it is committed: only these paths, only on `main`, and not while a merge is going on there. It is pushed with the next batch, as today.
- A file changed by hand is seen by its hash. It is not overwritten: `pm wake` shows `FOREIGN` with the difference until the PM has taken it over or thrown it away.

### 11.5 Way back

`pm switch --back` writes the full export, gives the files their write permission and puts the old scripts back from git. The work goes on with the files at once. What is lost to the old scripts: runs, tokens, questions and versions of texts; they stay in the database and in `pm/`. The way back is tried before the switch (section 12) and stays open until slice 4 is in use.

### 11.6 Backup

| What | When | Kept |
| --- | --- | --- |
| `VACUUM INTO` a new file, a consistent copy of the running database ([sqlite.org](https://www.sqlite.org/lang_vacuum.html)) | Every hour with changes; before each change of the table structure | 48 hourly, 30 daily, in `~/.cobaltite/pm/backup` |
| Copy outside of this machine | Daily | [Question 5](#15-open-questions-for-the-user) |
| Export in git | Daily | For ever |

`pm restore <file>` works with the server stopped, and moves the present database aside. Every backup is opened and checked (`integrity_check`, number of the last change) right after it was written; a failure is a line in `pm wake`.

## 12. Tests

| What | Proof |
| --- | --- |
| Each rule of 4.2 | A table of cases: a small set of data, a request, the expected status, code, message and unchanged data. One row where it refuses and one just beside it where it does not. The test fails if a code has no row |
| Permissions | Each permission of `roles.toml` with each role: the answer is the table of 2.6 |
| One task for one user | Two dispatches to one user, and to the last free user, at the same time: one succeeds. States free, working, waiting along a whole task with a return |
| Not the own work | Each pair of duties of the template with the same and with two users of one role; also after a retirement and with a new run |
| Tokens | Void after the end of the run, after a new run and after a retirement. No token in database, log or export |
| Act as the human | Every request that only the human may send, with every kind of agent token |
| History | For each request that changes: exactly one row more in `change`; the rows replayed from an empty database give the same tables |
| Concurrency | 20 clients with random requests for a minute: no lost append, no number twice, no rule broken in the end state |
| A lost answer | Each changing request sent twice with one key: changed once |
| Templates | Each template file is read; one task of each goes from start to end; a template with a fault is refused with its line |
| Same as the old scripts | All 1,841 lines of `gates.tsv` go through the new rules. The state of each step equals `gate.py json`; each line which a rule would refuse today is listed with its reason |
| Computed figures | Points against `score.py` for all open tasks; critical path against `network.js`; burn against `burn.tsv` |
| Import | The counts of 11.1; a small folder with one file for each line of 11.2 and its expected result |
| There and back | Import, export, import again: same tables. Export: the old `gate.py`, `score.py` and `wake.py` give the same output on it as on the original |
| Switch | On a copy, with a program that goes on writing to the files: each of its lines is in the database or was refused to it |
| Backup | Restore of an hourly file; the server starts and has the last change |
| Screens | Vitest for the parts which compute; Playwright for one way through each screen against a server with test data, among them a refusal and an event from another client |

The first two rows and "Same as the old scripts" are written before the code they test.

## 13. Slices

Hours are active working hours of agents, reviews and corrections included. They rest on this ledger: large tasks took 1.3 hours in the middle and up to 3.3 hours for 85 of 100. The range is honest for a first estimate; the middle is used for planning.

| Slice | Content | Usable for | Hours | Needs |
| --- | --- | --- | --- | --- |
| 1a | Crates, tables, users, tokens, permissions, rules, templates, changes and events | – | 2 to 4 | Answers to questions 1, 2 and 4 |
| 1b | Import, mirror, comparison, export, backup, way back | Search over all tasks and the comparison with the files | 1.5 to 3 | 1a |
| 1c | Command line; wake, next, points, report; a plain page for sign-in and for allowing the PM | All commands on a copy | 1 to 2 | 1a |
| 1d | Texts of skills and agents, trial of the switch and of the way back, the switch | **Import, API and command line in use.** The present board goes on, on the export | 1 to 2, and a day in mirror mode beside other work | 1b, 1c; a pushed batch |
| 2 | Screens: frame, board, task, team; live events | Replaces the present board for daily looking | 2 to 4 | 1a; best after 1d |
| 3 | Changing on the screens: dragging, planning a sprint, reviews, questions, dispatch | The user works without the PM as a go-between | 1.5 to 3 | 2 |
| 4 | WBS tree and Gantt with critical path and forecast | Replaces `wbs.py`, `network.js`; `web/` is removed | 1.5 to 3 | 2 |
| 5 | Machines: bookings, cost, `pool.sh` asks for permission | Replaces `ec2.md`, `pool-queue.md` | 0.5 to 1.5 | 1d, 2 |
| 6 | Statistics: burn, flow, estimates, returns, users, sprints | Replaces `burn.py`, `flow.py` and the reading of `estimates.md` | 1 to 2 | 2 |
| | **Slice 1 together** | | **5.5 to 11** | |
| | **All** | | **12 to 24.5, middle about 18** | |

- The estimate of 40 hours in the task is replaced by about 18.
- 1b and 1c can be written at the same time by two engineers, after 1a; so can 4, 5 and 6.
- Each slice is a task with the template `software`. Until the switch it is kept in the present ledger.

## 14. If other people or machines use it later

The data model holds for this: users, roles, permissions and history are there. What is missing:

| Missing | Because today |
| --- | --- |
| Encrypted connection (TLS) and an address other than `127.0.0.1` | Everything stays on this machine |
| Proof for reading, and who may see what | Reading is open here |
| Stronger sign-in: passkeys or the accounts of an organisation; lost passphrase without access to the machine; limit of attempts for each person | One human, who has the machine |
| More projects in one service; members of a project | One project |
| Rules between humans: who may retire whom, who accepts templates, substitutes | There is one human with all rights |
| Signs of life of agents on other machines | The server reads their transcripts on this disk. A small program there would have to report |
| Linked files, worktrees and check programs on other machines | They are read by local path; they would have to come from git |
| A separate account for the server | Section 2.4 |
| Time zones of each person, other languages of the screens, messages by mail or chat | One place, Chinese |
| Protection of personal data: deleting a person from the history | The only person is the user |
| Watching and restarting the service from outside, backups in another place, a promise of availability | A user unit on a workstation |

One server for several machines is no problem for SQLite, because the clients speak HTTP. Several servers would need another database.

## 15. Open questions for the user

| No. | Question | Recommendation |
| --- | --- | --- |
| 1 | How large is the team, and may the PM enlarge it? | Start with 22 specialists: 3 runtime, 2 Pro*COBOL, 2 Java, 1 grammar engineer; 2 designers, 2 design reviewers, 2 code reviewers; 1 each of investigator, feasibility checker, test reviewer, researcher, docs writer, integration designer, merge tester, WBS planner. The PM may add up to 24 in all, for example a helper; above that it asks you. Then at most as many tasks are in work as the team has people; 40 stays the limit for all begun tasks, with the blocked ones and those waiting for the merge |
| 2 | Shall the server run under a Unix account of its own? Only then can no agent get at the database or act as you by force. It needs root once (a new account and a system service) | Not now. Begin under your account, with the hook as protection; the change later needs no new design |
| 3 | The two network pictures AOE and AOV of the present board: may they go, once the Gantt shows dependencies and the critical path? | Yes. The same data would otherwise be drawn three times |
| 4 | May this tool be built and tested on the development machine, as the present board is? The rule sends other builds to the pool | Yes. It is small, has no part of the COBOL program in it, and must run here |
| 5 | Shall a daily copy of the database go to the private S3 bucket which already holds the backup of `reference/`? | Yes. Otherwise a broken disk takes everything since the last push |
