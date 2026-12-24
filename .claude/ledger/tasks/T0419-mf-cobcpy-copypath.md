---
id: T0419
title: "MF copybook search: COBCPY / COPYPATH as explicit settings, full search order (HHBUCHCOMP0D)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0419-mf-cobcpy
branch: t0419-mf-cobcpy
depends: T0417 (same util::find / copybook search; start from its tip once reviewed)
claims: copybook search (crates/cobaltite-cobol/src/util.rs and resolver), CLI/project settings for copybook paths (coordinate: T0415 edits cli main/run and project config on another branch), tests, docs en/zh/ja
---

## Brief

From T0417 (tasks/T0417-mf-copybook-relative.md Result): MF looks for a copybook in this order (VC 11.0/10.0 ja HHBUCHCOMP0D "Copybook search order"; ED 2.3 URL 404 — search the 2.3 ja editions in reference/ and record): the library-name folder, the folder of the main source program, the project's copybook paths, then the COBCPY folders in order. Cobaltite does not read COBCPY (the process environment is not read by design), and has no COPYPATH directive (HRCDRHCDIRCQ, `COPYPATH($COBCPY)`). Goal: a user can give the COBCPY value explicitly (CLI option and cobaltite.toml / input description, not the process environment), COPYPATH is executed per its page, and the MF search follows HHBUCHCOMP0D's order, with tests for each place and the order between them; GC: measure cobc 3.2 for COBCPY/-I order and follow it as the GC rule. Docs (sources.md, configuration) en/zh/ja; compatibility rows with sources.

## Time

## Log

- 2026-12-25 pm: created from T0417 Needs.

## Result

## Notes for others
- 2026-12-25 02:48 pm: dispatched from t0417 tip c338459bb. Also from T0417 review: save HHBUCHCOMP0D (VC110/VC100 ja) into reference/ (README row + SHA256SUMS), record the ED 2.3 404 in docs/evidence/README.md, pin the recorded folder "." in read-inputs JSON.
