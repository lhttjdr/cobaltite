---
name: pm-methods
description: "Project management theory applied to Cobaltite - Little's law, Kanban flow metrics, theory of constraints, small batches, WSJF, critical path and critical chain, scheduling with limited resources, earned value, inspections - each with the figure to read here, the threshold and the action. Use when work slows down, does not converge or is returned often, when a batch or the order of work is planned, and in retrospectives."
---

# Methods, and what each decides here

Commands run in `.claude/ledger`. First the figures (`python3 -I flow.py 3`, `python3 -I burn.py`), then the method whose sign is seen, then ONE change, then the same figures after the next batch.

## Which method for which sign

| Sign | Method | Do |
| --- | --- | --- |
| Tasks take ever longer, many are half done | Little's law, limit of work | lower the number in work, no new starts |
| Open work grows | burn chart (total and closed) | close before starting; corrected at once or a common root, not one task for each finding |
| Everybody is busy, little gets out | theory of constraints | find the one bottleneck, order everything by it |
| A batch fails or waits as a whole | small batches | cut it |
| Several things seem urgent | WSJF | points ÷ hours, not the loudest |
| "When is it ready?" | critical path, critical chain | the chain with its resources, one buffer at the end |
| Estimates are wrong | earned value figures, factors | correct by the measured factor, not by feeling |
| Many returns, the same fault again | inspection with entry and exit criteria | the gate before it lets too much through: correct that gate |

## Little's law

Mean number in work = throughput × mean time in work. It needs a steady state: about as many tasks start as end, nothing is left lying for ever. Mass closing of old tasks makes throughput look too good.
- Read: `in work`, `throughput`, and the time they give, beside the measured `cycle time`.
- Act: a wish for shorter times is a wish for fewer tasks in work. Limit 40, aim 20.

## Flow metrics (Kanban Guide)

Four figures: work in progress, throughput (a count, not hours), cycle time (of the finished), age (of the unfinished). An expectation has a time and a probability ("85 % within …").
- Read: the 85 % line; the tasks older than it; flow efficiency (time worked ÷ cycle time); waits for a review.
- Act: a task older than the 85 % line is looked at the same day: cut, unblock, or put back with the reason. Low flow efficiency means waiting, so more agents do not help.

## Theory of constraints

1. Identify the bottleneck: where work piles up in front (`$PM wake`: reviews waiting, tasks through; `$PM machines`). 2. Exploit it: no idle minute, nothing sent there that a cheaper check could have refused. 3. Subordinate: others produce only what it can take. 4. Elevate: more capacity, money last. 5. Look again: it has moved.
- Here it has been the pool (hours and dollars of a day), the design review, or the PM, who dispatches the next step. A report not answered is a bottleneck too.

## Small batches

The best size balances the fixed cost of a batch (full test, docs check) against the cost of holding (late feedback, conflicts, a red commit that blocks all). At most 25 tasks; smaller when the last one had many failures of joining; the fixed cost is lowered first (narrow tests, warm builds).
Queues grow steeply near full use: machines and agents planned at 100 % leave no room for returns. Plan about a fifth less.

## WSJF: value of not waiting ÷ duration

`$PM next --points` holds the value (`priority.md`: consequence, met again, reach, grows, goal) and weights it by the remaining hours. Between tasks of the same threshold the short one goes first; a large valuable task is cut so that its valuable part becomes short. Roots carry the points of what waits for them.

## Critical path, critical chain, limited resources

- AOV shows what must come first, AOE how long (`network.md`, `network-aov.svg`, `network-aoe.svg`). Slack 0 = critical. Only shortening a critical activity shortens the end; look for the new critical path afterwards.
- The path forgets that two tasks need the same machine, file or person. The chain counts these too: `after:` in the task file for the same files, and the pool as a resource.
- Order for a free machine or agent: ready tasks with the least slack first; at equal slack the one that more tasks wait for.
- Single estimates carry no safety; one buffer stands at the end of the batch. Buffer used faster than the chain is done: act (cut the scope of the batch), do not wait for the end.
- No second task for somebody who has an unfinished one, except while it waits for a machine.

## Earned value, for forecasts only

Earned = estimated hours × progress. CPI = earned ÷ hours worked; SPI = earned ÷ planned by now; estimate at completion = hours of the whole ÷ CPI. The factors in `estimates.md` are 1 ÷ CPI for each kind of task. Progress is only counted by passed gates (study 10, design 40, code 75, test 95, merged 100), not by the feeling of the author.

## Inspection (Fagan)

Each step has entry and exit criteria; what fails is reworked and looked at again before the next step begins; a fault costs more the later it is found. Here: the four loops, skill `task-flow`.
- Read: `passed the first time` for each loop. Under half: the step BEFORE is at fault (study for the design, design for the code) or its brief; find which kind of fault leads the returns and put it into the exit criteria of that step (`skills/task-work/cases.md`).
- A returned item that comes back a third time is cut or decided, not polished.

## What has been read

| Method | Source | Read |
| --- | --- | --- |
| Flow metrics, limit of work | kanbanguides.org, The Kanban Guide 2020.12 and 2025.5 | excerpts |
| Little's law | Little and Graves, "Little's Law" (chapter, PDF at ic.unicamp.br) | excerpts |
| Constraints | Goldratt, "The Goal", "Theory of Constraints" | second hand only (umbrex.com, splunk.com) |
| Small batches | dora.dev, capability "Working in small batches" | excerpts |
| Queues, cost of delay | Reinertsen, "The Principles of Product Development Flow" | second hand only; "a fifth less" is a blog's advice (scrum.org), not the book's |
| WSJF | framework.scaledagile.com/wsjf | excerpts |
| Critical chain | Goldratt 1997; pmi.org library 1102 (merits and pitfalls) | second hand only |
| Limited resources | Kolisch 1994, 1996: schedule schemes and priority rules | abstracts; the rules' ranking depends on the network |
| Earned value | DOE EVMS Gold Card 2019; nasa.gov/evm | formulas |
| Inspection | Fagan 1976, IBM Systems Journal; en.wikipedia.org | excerpts; the cost ratios differ much between sources and are not used here |

A rule of this file that figures here contradict is changed here.

## Scrum: the reference and where we differ

The whole text is in [references/scrum-guide-2020.md](references/scrum-guide-2020.md). Read the section before a rule about sprints, backlog or "done" is made or explained; quote it, not a blog. The guide calls itself immutable: taking parts of it is allowed, but it is then not Scrum. So each difference is known and has a reason.

| Guide | Here |
| --- | --- |
| A sprint has a fixed length, is planned at its start, and has one Sprint Goal | Same: one day, one goal, chosen at its start (ledger README, "Convergence") |
| Several increments in one sprint; an increment may be delivered before its end | A delivery (B###) is an increment; a sprint has several |
| An item which is not done returns to the Product Backlog and is ordered again; no automatic carry-over | Same, under the same task id with `from_sprint` |
| An item can be done in one sprint; work is cut to a day or less | Tasks over 2 h with several fronts are cut |
| Definition of Done: only what meets it counts | Four loops passed, integration test green, docs checked, pushed. No part marks |
| Product Owner is one person and may delegate the work, not the accountability; only he cancels a sprint | The user. The PM orders the backlog for him by `$PM next` |
| Scrum Master: removes impediments, sees that the events take place | The PM |
| Developers choose the items, their plan and who does what | Differs on purpose: agents have no memory between runs, so the PM assigns |
| Daily Scrum, 15 minutes | `$PM wake` every 15 minutes; reports to the user at each Daily Scrum, the KPT and each delivery push (workflow.md) |
| Review with stakeholders; retrospective whose best improvement is taken up at once | Report at the end of the sprint; retrospective by `process-coach`, who is not the PM |
| Typically 10 people or fewer, else several teams with one backlog | No limit (user, 2026-12-31); what waits for review and tests is the limit |
