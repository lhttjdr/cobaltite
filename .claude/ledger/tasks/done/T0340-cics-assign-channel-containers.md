---
id: T0340
title: "CICS: compare containers with the programs they are passed to when the channel name comes from ASSIGN CHANNEL"
owner: runtime-engineer
priority: low
size: M
estimate_h: 1.0
actual_min: 13
progress: 100
state: merged
worktree: ../koopa-rs-t0340-cics-assign-channel
branch: t0340-cics-assign-channel
depends: [T0024]
commits: [dbe9e7d55, c70d8c325]
started: 2026-12-23 15:18
finished: 2026-12-23 15:39
claims: [CICS channel/container checks]
evidence: todo.md Calls item (2); T0024 Brief
updated: 2026-12-23 15:39
---

## Brief

A container is compared with the programs it is passed on to only when the channel is named by a literal or a known item, not when its name comes from ASSIGN CHANNEL. Research the CICS pages first (ASSIGN CHANNEL), then implement or refuse with the page.

## Time
- 2026-12-23 15:18 → 15:27 runtime-engineer (9 min)
- 2026-12-23 15:34 → 15:39 runtime-engineer (5 min)
- 2026-12-23 15:31 → 15:35 rules-reviewer (4 min)

## Log

- 2026-12-23 pm: created from T0024.
- 2026-12-23 15:18 runtime-engineer: started; reading docs/cics.md and semantics channel checks.
- 2026-12-23 15:21 runtime-engineer: research: CICS TS 5.3 settles it, the 1991 manuals not needed (no channels then). "The current channel" dfhp3_ch_curif (SC34-7401-00 p. 277): the channel with which the program was invoked, does not change; ASSIGN CHANNEL returns its 16-character name or blanks (dfhp4_assign, SC34-7402-00 p. 56; dfhp3_ch_whichcon p. 286). Topic IDs from the IBM Docs search API.
- 2026-12-23 15:24 runtime-engineer: implemented in calls.rs (Call.passes_current, Parcels::is_current/current, follow) and texts.rs (only_set_by over Back); test containers_passed_on_in_the_current_channel. EC2: -p cobaltite-semantics --test calls 21/21.
- 2026-12-23 15:26 runtime-engineer: EC2: -p cobaltite-semantics 193/193 (14 binaries), cargo check --workspace --tests 0 warnings, cobaltite-rules manual_pages 3/3. Docs cics.md, compatibility.md (en/zh/ja), todo.md (item replaced by the remaining gap: containers PUT into the program's own current channel).
- 2026-12-23 15:27 runtime-engineer: committed dbe9e7d55; state review. progress 100% (brief steps: research, implement, test, docs all done).
- 2026-12-23 15:34 rules-reviewer: review dbe9e7d55: findings. (1) texts.rs:657-671 only_set_by ignores an address escape: `SET P TO ADDRESS OF CH` (Access::Any, argument None; uses.rs:625) before the ASSIGN, then `SET ADDRESS OF LK TO P`, `MOVE 'D' TO LK`, then `LINK ... CHANNEL(CH)`: Back::last sees only the ASSIGN, passes_current=true, and the container is compared along a channel that CH no longer names. Texts::writes (texts.rs ~266) already treats Any-without-argument as `elsewhere`; only_set_by should return false the same way (except changes_only_then), with a test. (2) containers_passed_on_in_the_current_channel (tests/calls.rs) does not pin: a group or REDEFINES move over CH (code right via uses::of_storage overlap), ASSIGN in a PERFORMed paragraph reached on some paths only (right via Back::last from_start), an item longer than 16 such as X(20) (accepted). Doubt, pre-existing: whether `changes` of a reached program covers a callee LINKed with the current channel that PUTs X before the follow-on LINK. Docs en/zh/ja, compatibility rows, todo.md, page IDs, #[test] placement: OK.

- 2026-12-23 15:39 runtime-engineer: review fixes: only_set_by refuses an ADDRESS OF use (Access::Any without argument, except changes_only_then) like Texts::writes; tests for pointer escape, group/REDEFINES move (with positive controls), CH20 accepted, PERFORM on all/some paths. Optional doubt confirmed (pre-existing, also for literal channels): changes of a program only count its own commands; noted in todo.md. EC2: semantics 14 binaries all ok, check 0 warnings. Commit c70d8c325.

## Result
Commits dbe9e7d55, c70d8c325 in t0340-cics-assign-channel. Review fix: an ADDRESS OF use of the channel item stops the follow. A container is now also compared with the programs it is passed on to when the channel is named by an item which only ASSIGN CHANNEL set before the command (the current channel; dfhp3_ch_curif, dfhp4_assign, dfhp3_ch_whichcon). Not followed: items that can still have another value, items shorter than 16, PUT CONTAINER into the own current channel (left in todo.md). Tests: semantics 193/193, check 0 warnings, manual_pages 3/3. Docs: cics.md, compatibility.md en/zh/ja, todo.md.

## Notes for others
- 2026-12-23 15:18 pm: dispatched from main (main c775b65f1); refill parallel slots.
- 2026-12-23 15:31 pm: verified dbe9e7d55 (clean, trailer); sent to rules-reviewer.
- 2026-12-23 15:34 pm: review findings (pointer escape in only_set_by, 3 test cases) sent back to author.
- 2026-12-23 15:39 pm: c70d8c325 verified (pointer escape fixed, 5 cases pinned); small targeted fix round accepted without second review; ready-to-merge.
- 2026-12-23 15:48 pm: in batch 231.
- 2026-12-23 16:01 pm: merged in batch 231 (main 445a59191, pushed).
