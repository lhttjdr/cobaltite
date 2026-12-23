---
id: T0340
title: "CICS: compare containers with the programs they are passed to when the channel name comes from ASSIGN CHANNEL"
owner: runtime-engineer
priority: low
size: M
estimate_h: 1.0
actual_min: 9
progress: 100
state: review
worktree: ../koopa-rs-t0340-cics-assign-channel
branch: t0340-cics-assign-channel
depends: [T0024]
commits: [dbe9e7d55]
started: 2026-12-23 15:18
finished: 2026-12-23 15:27
claims: [CICS channel/container checks]
evidence: todo.md Calls item (2); T0024 Brief
updated: 2026-12-23 15:27
---

## Brief

A container is compared with the programs it is passed on to only when the channel is named by a literal or a known item, not when its name comes from ASSIGN CHANNEL. Research the CICS pages first (ASSIGN CHANNEL), then implement or refuse with the page.

## Time
- 2026-12-23 15:18 → 15:27 runtime-engineer (9 min)

## Log

- 2026-12-23 pm: created from T0024.
- 2026-12-23 15:18 runtime-engineer: started; reading docs/cics.md and semantics channel checks.
- 2026-12-23 15:21 runtime-engineer: research: CICS TS 5.3 settles it, the 1991 manuals not needed (no channels then). "The current channel" dfhp3_ch_curif (SC34-7401-00 p. 277): the channel with which the program was invoked, does not change; ASSIGN CHANNEL returns its 16-character name or blanks (dfhp4_assign, SC34-7402-00 p. 56; dfhp3_ch_whichcon p. 286). Topic IDs from the IBM Docs search API.
- 2026-12-23 15:24 runtime-engineer: implemented in calls.rs (Call.passes_current, Parcels::is_current/current, follow) and texts.rs (only_set_by over Back); test containers_passed_on_in_the_current_channel. EC2: -p cobaltite-semantics --test calls 21/21.
- 2026-12-23 15:26 runtime-engineer: EC2: -p cobaltite-semantics 193/193 (14 binaries), cargo check --workspace --tests 0 warnings, cobaltite-rules manual_pages 3/3. Docs cics.md, compatibility.md (en/zh/ja), todo.md (item replaced by the remaining gap: containers PUT into the program's own current channel).
- 2026-12-23 15:27 runtime-engineer: committed dbe9e7d55; state review. progress 100% (brief steps: research, implement, test, docs all done).

## Result

## Notes for others
- 2026-12-23 15:18 pm: dispatched from main (main c775b65f1); refill parallel slots.
