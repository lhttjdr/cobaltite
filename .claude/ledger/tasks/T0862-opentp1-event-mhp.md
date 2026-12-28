---
id: T0862
title: OpenTP1 - event MHPs of MCF (ERREVT3 and others) are not modelled
state: running
worktree: ../koopa-rs-t0862-mcf-event-mhp
branch: t0862-mcf-event-mhp
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.8
actual_min: 18
progress: 90
depends: [T0608]
claims: [cobaltite-description opentp1/mcf.rs]
commits: [c51edc4e6, 99497edf5]
updated: 2026-12-29 00:21
---

## Brief

A run cannot define an MHP for an MCF event (ERREVT3), so a continuation query response always ends at a rollback as if none were defined (3000-3-D51-A0 3.6.6, 3.7.1; 3000-3-D70-60 2.3.5 (6)). Research first which events change the result of a program, then model them or refuse a description which names one.

## Time
- 2026-12-29 00:01 → 2026-12-29 00:14 runtime-engineer (13 min)
- 2026-12-29 00:16 → 2026-12-29 00:21 runtime-engineer (5 min)
- 2026-12-29 00:23 → (open) runtime-engineer

## Log

- 2026-12-28 23:04 pm: created from the report on batch 290 (T0608).

- 2026-12-29 00:03 runtime-engineer: read 3.6.6, 3.7.1, 3.10 of 3000-3-D51-A0, 2.3.5 and 5.2 of 3000-3-D70-60, mcfaalcap in 3000-3-D52-E0. A run can cause ERREVT2/ERREVT3; ERREVT1 (unknown application) is refused already. An MHP for an event gets the connection name, service group and branch ID, which the description lacks: refuse the 15 event names in mcf-applications. Code, test, docs en/zh/ja written; tests running.
- 2026-12-29 00:14 runtime-engineer: committed c51edc4e6; pool i-062e733718aeab4a7: opentp1 76/76, cobaltite-description 99/99, manual_pages 3/3, check of the workspace without cobaltite-gui: no warnings. Own directories on the machine deleted, machine left up.
- 2026-12-29 00:16 reviewer: RETURN c51edc4e6. (1) opentp1/mcf.rs:352-360 (end_service): a cont MHP which ends without REPLY or with a rollback drops the temporary memory with exit 0 and no message; the new refusal tells users who do have an ERREVT3 MHP to leave it out, so omission no longer means "none defined" and the run is silently that of another system (2.3.5 (6)(a)/(b) of 3000-3-D70-60). The run must say so or refuse there, with a test. (2) opentp1/mcf.rs:117: mcfaalcap has kind=user|mcf, default user, and names are unique only within a kind (3000-3-D52-E0 p. 711): a user application ERREVT3 is valid and is refused with a false statement; add kind, refuse only mcf, ask for kind where an event name has none. List of 15 names: complete. Read only, nothing built or run.
- 2026-12-29 00:18 runtime-engineer: return worked in: `kind`, `mcf-events = []`; an end which gives ERREVT2/ERREVT3 is refused without it, for every type (the event MHP can send messages, 3.10.3). Testing on the pool.
- 2026-12-29 00:21 runtime-engineer: committed 99497edf5; pool: opentp1 77/77, cobaltite-description 99/99, manual_pages 3/3, workspace check without cobaltite-gui no warnings.
- 2026-12-29 00:22 reviewer: RETURN 99497edf5, one defect; both earlier ones are fixed, ERREVT2/ERREVT3 and the place of the refusal are right. SEND ignores data name V (opentp1/mcf.rs, send and send_fields): its bit asks for SCMPEVT, invalid only where no MHP for it is defined (3000-3-D70-60 pp. 238-239, 2.3.1 p. 74). Without mcf-events = [] the run sends and ends with exit 0, silently. Refuse at SEND when the bit is set and mcf-events is not stated; with [] ignore it. Bit 0x10 of V: format 1 byte 7 (AIX, HP-UX) or 4 (Linux, Windows); format 2 byte 1 or 0; LOW-VALUE and spaces do not set it. Test both formats, with and without the key. COPNEVT: guide is enough. Same commit: guide names replychk=yes (default, D70-60 mcfaalcap) next to reschedulecnt. Missed in my first review. Read only, nothing built or run.

## Result

`kind` (user, mcf) in mcf-applications and `mcf-events = []` in [opentp1]. An end without REPLY or with a rollback, of any type, is refused where it comes unless mcf-events = [] is stated; it names application, terminal, ERREVT3 (ERREVT2 before RECEIVE) and the key. Tests: an_mhp_for_an_mcf_event_is_refused_…, an_end_which_gives_an_mcf_event_needs_mcf_events_… (9 ends, each with and without the key). Docs en/zh/ja: guide, compatibility row.
Stops programs which run on main: descriptions with such an end and no mcf-events. The events of connections and of sent messages (COPNEVT, SCMPEVT, …) do not stop the run; the guide says so. ROLLBACK 'NRTN' and 'RTRY' stay refused.
