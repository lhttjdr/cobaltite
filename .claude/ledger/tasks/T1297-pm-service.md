---
id: T1297
title: PM service like Jira: screens and API (tools/pm)
short: 任务管理服务：画面和 API
state: doing
priority: high
size: L
estimate_h: 39
owner: general-purpose (design)
worktree: /home/demo/Workspaces/koopa-rs-t1297
branch: t1297-pm-service
depends: []
claims: []
progress: 0
---

## Brief

User 2026-12-31: a service like Jira for the PM to manage tasks, with screens and an API; it holds more than Jira (gates, agents, estimates, delivery). Decided: tools/pm, its own Cargo workspace outside the main one; server actix-web + SQLite; screens TypeScript with React and existing components; used on this machine by the user and the agents, no login. Design first: tools/pm/DESIGN.md. Estimate is a raw guess until the design has cut it.

## Log

- 2026-12-31 15:17 general-purpose: design written, tools/pm/DESIGN.md, commit 43ec86f64 on t1297-pm-service. The user's two later decisions are in it: agents are users; each worker is a named user with one task at a time, runs are only the work log below it. Counts for the import measured on the ledger of today; versions and licences of the libraries read from npm, crates.io and GitHub.
- 2026-12-31 15:17 general-purpose: estimate of the whole after the cut: 12 to 24.5 h, middle about 18 (was 40); slice 1 5.5 to 11 h. Open: five questions to the user, section 15. Not reviewed yet.
- 2026-12-31 15:20 design-reviewer: design 43ec86f64 RETURN, round 1: 20 points (7 severe: login against the decision, PM token used by whoever leaves out -t, open work at the switch, old scripts stubbed before their replacement, writes lost at the switch, last writer wins in the command line, dispatch token stored by the idempotency key). Text of the points: report to the PM. gate.py did not take the return: "design cannot be returned, study is open".
- 2026-12-31 15:33 general-purpose: design corrected, commit 8077dd987: the 20 points of review 1 (answers: selfcheck/T1297-review-1.md) and three additions of the user (cost, test machines and load; sprint and delivery apart with the coach; comments). Hours: slice 1 12.5 to 21.5, all 28.5 to 50. To be reviewed again.
- 2026-12-31 15:35 design-reviewer: design 8077dd987 RETURN, round 2, one point: 11.5 makes the folder .claude/ledger read-only, and then git cannot replace its README or scripts: the merge of step 6, and each later push which changes a rule there, stops half done (tried: "unable to unlink old", exit 1, other files already changed, HEAD unmoved). Proposal: lock only tasks/ and tasks/done; in the top folder files at 444 and the hash check. The 20 points of round 1 are answered; everything else is a note for the coder, in the report to the PM.
- 2026-12-31 15:38 general-purpose: review 2 answered, commit 724618c8d: the return of 11.5 and the notes; six cuts, slice 1 now 9 to 15 h, all 29 to 48.5 h. Changed in sections 3 and 4: see the report and selfcheck/T1297-review-1.md, "Round 2".
- 2026-12-31 15:39 design-reviewer: design 724618c8d PASS, round 3, by reading: 11.5 locks only tasks/ and tasks/done/, the merge after the switch and the pause of the export commits have test rows, the table of slice 1 agrees with 6.1, 11.1, 11.6 and 11.7. Note for the coder: after the first 8 hours a replaced file in the top folder is found within an hour, not a minute; 11.5 should say so.
- 2026-12-31 16:02 general-purpose: slice 1a and the two recorders written, not reviewed; branch t1297-1a: 002d66ee3 (pool-run.sh), 6d2ff148b (usage.py), ef690f106 (api, core), cb8b2129b (server). Tests on this machine: tools/pm 29/29, clippy without warnings, pool_run_test.py 7/7, usage_test.py 6/6. usage.py ran once: 2128 agents kept. Beyond the design: crate core; columns role.short, role.single, item.field_versions, section.changed, change.items/fingerprint/answer; key of section is item and position.
- 2026-12-31 16:16 code-reviewer: slice 1a (ef690f106, cb8b2129b) RETURN, round 1, one point: the tables cannot take what 11.1 imports in 1c, and SQLite changes these conditions only by building the tables again (tried on 0001.sql). (a) `review`: step, round, at are NOT NULL, but the 1,061 lines of returns.tsv have no time and no round, and 222 closed tasks with such lines get no steps; section 3.3 lacks this kind too. (b) `item`: a step cannot be `unrecorded` (11.1; no such row today). (c) `delivery.opened` NOT NULL: batches.tsv has no time. (d) `mark`: `at` NOT NULL, scores.tsv has none; item only, 3.3 says item or finding. Correct 0001.sql and 3.3 with one test that writes and replays each such row. Data and history hold: 29/29 in a copy of cb8b2129b; full disk and 5 kill -9 lost nothing acknowledged, history replays to the same tables. Recorders: 6/6 and 7/7, nothing to return. To be decided in the design before 1c: a mirror pass rebuilds tables and history (11.4), the history refuses deletion. Notes for 1b and 1c: report to the PM.
- 2026-12-31 16:42 general-purpose: review of 1a answered and first part of 1b written, e398b6dc9 on t1297-1a. 0001.sql: review (kind, item, delivery; round and time may be empty), step state `unrecorded`, delivery.opened and mark.at empty, mark of a finding; one test writes and replays each such row. DESIGN.md 3.3, 4.1, 7, 11.4, 13 follow. Found on the way: the history of an item lacked changes of a row which names it only in another column (withdraw, stop); corrected, with a test. Tests 63/63, clippy clean. checks/proof.py against gate.py proof on 78 steps: 76 equal, T1145 and T1182 differ by the exemption by date in gate.py (they need a waiver at the import).
- 2026-12-31 16:50 code-reviewer: e398b6dc9 (answer to 1a, first part of 1b) RETURN, round 2, two points. The return of 1a is answered: every imported row has its place, with a test that replays it. (1) The PM has no way back from `merge-queue` or `done`: tried, merge-queue -> doing, blocked, todo refused ("only dropped"); done -> todo goes, but no step can be dispatched (all done) and the PM may not return one; only the human can. The ledger had this 16 times since 2026-12-24 (ready-to-merge -> running 7, blocked 5, review 4). The code follows DESIGN 2.6 and 4.1, so both change: the PM opens a passed step again with a reason (no verdict), and may block a task in merge-queue. (2) `many_with_random_requests_break_no_rule` is red in 6 of 12 runs of the built test, and in all 4 runs through cargo: "did not get far", 2 to 5 passes, more than 5 wanted; with PM_RANDOM_REQUESTS=400 green twice, so no rule was broken: only its floor hangs on the order of the threads. Holds: no agent could set a state, dispatch, or pass its own work; the PM passes nothing and exempts nobody from own_work; tokens void after their run, kept nowhere. checks/proof.py against gate.py: 63 of 65 open steps equal, the other two T1145 and T1182 as told. Missing in this Log: the list of choices "where the design was silent"; not reviewed as such. Notes: report to the PM.
- 2026-12-31 16:59 general-purpose: 1b complete, 66a3ddd33 on t1297-1a: answer to round 2 and the second part (sprint, delivery, marks, wake, next, load in the answer of dispatch). (1) `pm reopen` for the PM, `merge-queue` -> `blocked`; the open delivery is told. (2) the random test is two: at the same time (rules and nothing lost, no floor), and the same clients one after the other (floor certain); 12 of 12 runs green, and with 300 requests each. Notes of the review taken. Tests with `--no-fail-fast`: 92 of 92, the 11 HTTP ones among them; clippy clean.
- 2026-12-31 16:59 general-purpose: where the design was silent, all of 1b, to be reviewed as such:
  1. A sprint and a delivery are rows of `item` (state, title, texts); their steps lie below them; columns `template_version` in both.
  2. `order` lifts no refusal for claims, only a waiver does. Waivable: depends_open, estimate_missing, claim_missing, claim_overlap, role_conflict, own_work (human only), cause_missing, check_failed.
  3. A return which names an earlier step raises the round of both; one sent by the author of a later step only that of the step at fault. The common cause is asked for at the step to which two returns went.
  4. The section Brief is written by who may create tasks (PM, WBS planner, human).
  5. The WBS planner gets its token by `pm resume wbs --new`; the report of a sprint is assigned to the PM at its end.
  6. A `finish` dependency is over when the other item is done, dropped, skipped, pushed, given up, closed or cancelled.
  7. An assignment that ends ends the run and the token with it. The last call of a run is kept in memory, not in the database, and written at its end.
  8. A single task in work may be dispatched to a reviewer before the hand-over; the verdict is refused until then.
  9. The first sprint begins on the day of the first goal; a day on which the service was away gets no sprint unless planned.
  10. A task done before its planned sprint begins is taken out of the plan; one done in a sprint without being chosen counts as "not chosen".
  11. Added to a delivery: cases and test again; taken out or dropped: the test again. An open test in review counts as passed for this.
  12. Only the PM and the human enter the commit of a join; it is emptied when a step is opened again.
  13. Priorities are set at a push for tasks with points; one the user put first is not touched.
  14. A paused task is `blocked` with a dependency on what it waits for (`--until`).
  15. DEAD-RUN: no end in the spool, no such process, and no act of the agent later than 10 minutes after it asked.
  16. The last sprint below 60 % is a warning in the plan of the next; without a closed sprint 15 tasks are proposed.
- 2026-12-31 17:02 code-reviewer: 66a3ddd33 (answer to round 2, second part of 1b) RETURN, round 3, one point. The two points of round 2 are answered; 92 of 92 with --no-fail-fast in a copy. **The PM can leave out every review and test with `skip`**: tried, B001.1 and B001.2 skipped by the PM, push accepted, its task `done`, no integration case and no full test; and a `software` task with all four steps skipped goes to merge-queue. Against the ledger README: "Done is only: four loops passed, integration test green", "The batch full merge test itself is never skipped", and today's gate.py push. DESIGN 4.1 allows it, and for tasks the code had it in round 2 already (missed before): design and code both change. Proposal: the PM leaves out only steps which the template names for it (study of a small task), none of a delivery; the human any. Tables: sprint and delivery as rows of `item` hold for what 1c imports, no change seen that is forced later. Sprint, delivery, points (against score.py by reading) follow README and design. The 16 choices: agreed, but 6 (a delivery given up counts as over, so a task paused until its push is told RESUME). Notes on next, wake and the first plan of a day: report to the PM.

## Time

- 2026-12-31 15:05 → 15:17 general-purpose (12 min; start = the worktree was made)
- 2026-12-31 15:20 → 15:33 general-purpose (13 min; corrections of review 1 and additions; start = time of the return)
- 2026-12-31 15:35 → 15:38 general-purpose (3 min; corrections of review 2; start = time of the return)
- 2026-12-31 15:36 → 15:55 general-purpose (19 min; recorders and slice 1a, until the session ended)
- 2026-12-31 15:57 → 16:02 general-purpose (5 min; slice 1a, server)
- 2026-12-31 16:03 → 16:42 general-purpose (39 min; review of 1a, first part of 1b)
- 2026-12-31 16:43 → 16:59 general-purpose (review 2, second part of 1b)

## Result

## Notes for others
- 2026-12-31 15:22 pm: answers of the user to DESIGN.md section 15: (1) no limit of the team's size, the PM adds users as needed; (2) no separate Unix account now; (3) AOE and AOV pictures go; (4) built and tested on the development machine; (5) daily database copy to the private S3 bucket. Estimate 18 h (12 to 24.5) from the design.
- 2026-12-31 15:32 pm: design returned (20 points, sent to the designer; no login decided; runs outside gate.py). Estimate 30 h (22 to 40).
- 2026-12-31 15:33 pm: design round 2 (8077dd987) to review; estimate 39 h (28.5 to 50) with the additions of the user.
- 2026-12-31 15:36 pm: design round 2: one point (11.5) returned; the six cuts of slice 1 taken (9 to 15 h); slice 1a and the two recorders start on t1297-1a.
- 2026-12-31 16:02 pm: slice 1a written in 24 minutes of work (estimate 1.5 to 2.5 h with reviews), cb8b2129b; review next, 1b begins beside it.
