---
id: T0114
title: "MQ step 1: recognize MQI CALLs (CALL 'MQxxx' with CMQV copybooks) in CFG/DFD export"
owner: runtime-engineer
state: merged
priority: high
size: M
estimate_h: 2
actual_min: 33
progress: 70
started: 2026-12-22 01:27
finished:
worktree: ../koopa-rs-t0114-mq-export
branch: t0114-mq-export
depends: []
claims: [crates/cobaltite-graph (MQI calls in CFG/DFD), docs/{,zh/,ja/}graph-export.md MQ section]
  - crates/cobaltite-graph/**
  - crates/cobaltite-semantics/src/** (MQI call recognition only)
  - docs/{,zh/,ja/}graph-export.md
evidence:
  - IBM MQ 9.4 q023750_, q023730_
  - IBM MQ 9.1 q101740_ (MQCLOSE)
  - IBM MQ 9.3 q101710_ (MQBUFMH)
  - IBM MQ 9.3 q097780_ (MQMDE: names MQPUT, MQPUT1, MQGET)
commits: [54b3e561a, 34b634977]
updated: 2026-12-22 02:01
---

## Brief

User-approved follow-up of T0072 (details and page IDs: tasks/T0072-mq-opentp1-mcs-implementations.md, Result). AI goal: the indexer's CFG/DFD JSON should show MQI calls (MQCONN, MQOPEN, MQPUT, MQGET, …) as such, with queue names/handles as data flow where the CMQV copybooks give the layout. Tests naming the MQ manual pages. EC2 needed (approved for the round). Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 01:27 → 01:55 runtime-engineer (28 min)
- 2026-12-22 01:56 → 02:00 runtime-engineer (5 min)
- 2026-12-22 01:56 → 01:59 reviewer (review, 10 min incl. reading)

## Log

- 2026-12-22 00:48 pm: created

- 2026-12-22 01:25 pm: dispatched; EC2 approved by the user for this round; worktree from main

- 2026-12-22 01:40 runtime-engineer: IBM MQ pages: ibm.com/docs answers 403 to curl; Wayback had only MQCLOSE (9.1 q101740_) and MQBUFMH (9.3 q101710_) of the MQI call pages; further Wayback fetches were then blocked by the session permission classifier, so no more pages. Parameter directions only for those two; other calls (MQCONN, MQOPEN, MQGET, MQPUT, ...) recognised by name from the pages that name them (q101740_, q101710_, q097780_)
- 2026-12-22 01:47 runtime-engineer: crates/cobaltite-graph/src/mq.rs (table, unit tests), lib.rs (mqi, mq-arguments, FORMAT 10), calls.rs (Routine kind mq), data.rs (USES access/mq_parameters, REACHES by direction); fixture apps/cobaltite-cli/tests/graph/mq + test mq_calls_q023750_q101740 (graph.rs is unclaimed by any running task); progress 50 (code and tests written, not yet run; docs left)
- 2026-12-22 01:52 runtime-engineer: EC2: cobaltite-graph 3/3, cobaltite-cli --test graph 27 passed 2 ignored (ArcadeDB), mq expected.jsonl written and read; check --workspace --tests 0 warnings
- 2026-12-22 01:55 runtime-engineer: committed 54b3e561a; ec2 line removed (box left up, others in use); progress 70 (names of 14 calls, parameters of 2 of them, docs, tests; parameters of the other calls and the MQOD fields wait for pages)

- 2026-12-22 01:56 pm: 54b3e561a (70%); partial sent to review. Rest (MQCONN/MQOPEN/MQPUT/MQGET parameters, MQOD layout) waits for the user's approval to fetch IBM MQ pages (the agent's Wayback fetches were blocked by the permission classifier; asked the user)

- 2026-12-22 01:59 reviewer: verdict on 54b3e561a: PASS with notes, no confirmed bug. Code matches the docs: 14 names, MQCLOSE/MQBUFMH directions (5 and 9 parameters) as cited; the other calls keep `update` and claim no direction; mq-arguments keeps the arguments `update` (test pins it); FORMAT 9 -> 10 with the manifest assert; an empty `mq_parameters` is dropped by the property filter (lib.rs:56), so other fixtures are unchanged; edge ids keep their form. Notes: (1) evidence rule 3: the two Wayback pages read (q101740_, q101710_) were not saved to reference/ with README row and SHA256SUMS, so the name attributions (e.g. MQBEGIN to q101710_, MQCB/MQDISC to q101740_) cannot be re-checked; save them or record why not. (2) graph-export.md Unknown list (en/zh/ja) says the edges that would have been made are left out, but for mq-arguments they are kept as `update`: add the exception. (3) "A program of the project with the name of a call is called as a program" holds for CALLS only; the statement still gets `mqi` and MQ directions on USES/REACHES (the per-unit analysis cannot see the project): say so. (4) Commit sits on 9bf1b791b, not aa797490d (difference is ledger only). CJK spacing ok; warnings not re-checked here (no cargo; engineer reports 0).
- 2026-12-22 02:00 runtime-engineer: review notes fixed in 34b634977 (docs en/zh/ja: mq-arguments keeps USES/REACHES; same-named project program changes only CALLS; evidence names the saved pages); the two Wayback pages saved to reference/ibm-mq/ in the main checkout (uncommitted), no new fetch

- 2026-12-22 02:01 pm: review passed; doc fixes 34b634977; ready-to-merge (batch 190) as the 70% part. Rest waits for the user's approval to fetch IBM MQ pages

## Result

Commit 54b3e561a (branch t0114-mq-export), graph export format 10:
- crates/cobaltite-graph/src/mq.rs: 14 MQI call names, each with the page that names it (9.1 q101740_, 9.3 q101710_, 9.3 q097780_); parameters and directions for MQCLOSE (q101740_) and MQBUFMH (q101710_).
- Statement `mqi`; links: Routine kind `mq` with `page`, CALLS to it, no not-found; USES access from the direction + `mq_parameters`; REACHES by direction (no kill); unknown `mq-arguments` when arguments do not fit.
- Tests: mq.rs unit tests mq_close_parameters_q101740, mq_bufmh_parameters_q101710, mq_calls_named_by_pages_q101740_q101710_q097780; apps/cobaltite-cli/tests/graph.rs mq_calls_q023750_q101740 + fixture tests/graph/mq (expected.jsonl); manifest format assert 9 -> 10.
- Docs: graph-export.md en/zh/ja (format 10, Routine/Statement/USES rows, ### IBM MQ, mq-arguments, tests list), evidence.md en/zh/ja `#ibm-mq-calls`, todo.md MQ item narrowed. compatibility.md unchanged: execution support did not change, and the graph export is not in its version tables.
- Outside the claims (no running task claims them): apps/cobaltite-cli/tests/graph.rs and tests/graph/mq, docs/evidence.md (3), docs/todo.md (MQ line). Merge note: the title/status line of graph-export.md (format 10) sits next to T0125's opener insertion; FORMAT const may collide with another bump (take highest + 1).

Open: parameters of MQCONN, MQOPEN, MQPUT, MQGET and the rest, and MQOD field layout (queue name as its own field). ibm.com/docs gives 403 to curl; the Wayback Machine had only MQCLOSE and MQBUFMH; further Wayback fetches were blocked by the session's permission classifier. Needs the pages: user approval for fetching the IBM MQ pages from the Wayback Machine (or another approved way, e.g. WebFetch as in T0072), then a short follow-up fills the table in mq.rs.

## Notes for others

- PM: two IBM MQ pages saved (uncommitted) in the main checkout, for T0106-style registration:
  - reference/ibm-mq/mq-9.1-q101740_-mqclose.html, http://web.archive.org/web/2024id_/https://www.ibm.com/docs/en/ibm-mq/9.1.x?topic=calls-mqclose-close-object, SHA-256 0c3bdcb7d7131b0607f420ddc08c4078a46fc52af1bf2d3fd4324ad050163d96
  - reference/ibm-mq/mq-9.3-q101710_-mqbufmh.html, http://web.archive.org/web/2024id_/https://www.ibm.com/docs/en/ibm-mq/9.3?topic=calls-mqbufmh-convert-buffer-into-message-handle, SHA-256 34ee364adb29c1042ebb439749352bbff0fbd78190bab81bd1bcfa3dadd1a690

- 2026-12-22 02:45 pm: merged in batch 190 (main ef4ee06f5).
