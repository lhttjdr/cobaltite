---
id: T0607
title: "OpenTP1: SPP service programs and MAINLOOP"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 41
commits: 50d22ca86
progress: 100
started: 2026-12-26 02:42
updated: 2026-12-26 03:24
state: review
worktree: ../koopa-rs-t0607-opentp1-spp
branch: t0607-opentp1-spp
depends: T0589
claims: crates/cobaltite-description/src/opentp1.rs, cobaltite-interp/src/opentp1.rs and its frame hook, cobaltite-rules/unspecified/opentp1.toml (UTP006 on), cli tests/opentp1.rs, docs using/input/README.md#opentp1
---

## Brief

Piece of the OpenTP1 split: tasks/T0589-opentp1-impl.md (Notes for others, sizes and pages) and tasks/done/T0066-*.md (Result). Builds on T0589 piece 1. Tests name the PCBL pages; docs en/zh/ja (docs/using/input/README.md#opentp1, compatibility row "Hitachi OpenTP1").

## Time
- 2026-12-26 02:42 → 03:23 runtime-engineer (41 min)

## Log

- 2026-12-26 pm: created from T0589's split.
- 2026-12-26 02:42 runtime-engineer: started; reading T0589 and the pages.
- 2026-12-26 03:23 runtime-engineer: committed 50d22ca86. EC2: check --workspace --tests 0 warnings; cli opentp1 24/24 (compiled test not skipped); description 77/77; java descriptions 4/4, unspecified 2/2; rules manual_pages 3/3, unspecified 21/21, docs_contents 3/3; cli unspecified 11/11; interp all 49 binaries ok, run before the last small edit of interp/src/opentp1.rs (the [mq] check moved to the description), after which it was only built and opentp1 rerun. No golden or NIST run.
- 2026-12-26 03:23 runtime-engineer: found on the way: a service program which uses ADDRESS OF its parameters failed ("the address of L-IN"); fixed in interp/src/pointers.rs, tested.
- 2026-12-26 03:23 runtime-engineer: choices to check in the review: RPC without an answer is executed at the CALL; the main program of another service group is not executed; MAINLOOP comes back after the last request of the description; one process a group (DEFI0133), refused beyond; a length above the client's gives 00309 (PCBL0114), a write beyond is UTP009.

## Result

- `program` of [[opentp1.services]]: CBLDCRPC('CALL    ') executes the service program, in a process of its group with own storage and files; answer, length and status go back as PCBL0030 and PCBL0114 say; branch of the client's transaction with the rollback rules of T0589; locks of the whole transaction.
- CBLDCRSV('MAINLOOP') executes [[opentp1.requests]] (PCBL0129).
- Points UTP006 to UTP011, refused at every level, tested at default, unguaranteed and measured. Java and compiled programs refuse before the start, tested with `program` and `requests`.
- Docs en/zh/ja: input README, compatibility row, unspecified-behaviour (357 points, 580 rows), evidence. The CALL in a rollback-only transaction is stated as our reading.

## Notes for others
- 2026-12-26 03:23 runtime-engineer: not done, refused with a message: service programs called by CBLDCRPC in a run with EXEC SQL, CICS, DLI, the communication module or [mq] (each process would need its own); in-transaction requests with EXEC SQL; more than one process a group; the main program of a called SPP; Java and native.
- 2026-12-26 03:23 runtime-engineer: crates/cobaltite-description/src/lib.rs (5 lines, not in the claims; no running task claims it) refuses [mq] with such a program.
- 2026-12-26 03:23 runtime-engineer: reference/hitachi/3000-3-d52-e0.pdf is in the main checkout (git-ignored); its README row and SHA256SUMS line are in the commit.
- 2026-12-26 01:29 pm: user put OpenTP1 first; dispatch as soon as T0589 passes review (branch from the T0589 tip; same file opentp1.rs: at most two pieces in parallel).
- 2026-12-26 02:07 pm: from T0589's review: a CALL in a transaction that is already rollback-only gives 00000 in run; PCBL0114 says nothing about it. State it as our reading in docs/using/input/README.md (en/zh/ja) while working on this.
- 2026-12-26 02:08 pm: 3000-3-D52-E0 (Jan 2026) is newer than D52-D0 in reference/; if this task cites the system definition, fetch E0 first (T0618 Open: defaults left out in DEFI0133, name characters in DEFI0138).
- 2026-12-26 02:41 pm: dispatched from main after batch 277 (t0607-opentp1-spp); estimate now 1.5 h.
- 2026-12-26 03:24 pm: 50d22ca86 verified; review dispatched.
