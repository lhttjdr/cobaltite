---
id: T0430
title: "IDXFORMAT: EXTERNAL file across programs; compile case for GLOBAL/EXTERNAL propagation"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 0.5
actual_min: 26
progress: 100
state: merged
updated: 2026-12-25 06:30
worktree: ../koopa-rs-t0430-idxformat-external-followups
branch: t0430-idxformat-external-followups
depends: [T0416]
claims: [crates/cobaltite-ir (IDXFORMAT of EXTERNAL files), crates/cobaltite-interp (start-time IDXFORMAT check), crates/cobaltite-llvm/src/emit.rs (opened()), crates/cobaltite-runtime/src/connection.rs (refused_by_handler), apps/cobaltite-cli compile cases extfh-*, docs IDXFORMAT paragraph en/zh/ja]
commits: [363cf7ad1]
---

## Brief

After T0416 merges: an EXTERNAL indexed file declared in program A without IDXFORMAT and opened only in B with IDXFORMAT: native refuses, interpreter runs; make them agree (find the page that says which declaration governs, else refuse in both). Add a compile case covering is_opened propagation into GLOBAL owners and EXTERNAL groups. Source: tasks/T0416-idxformat-extfh.md (Log 04:21).

## Time
- 2026-12-25 05:05 → 05:20 runtime-engineer (15 min)
- 2026-12-25 06:19 → 06:30 runtime-engineer (11 min)

## Log

- 2026-12-25 04:22 pm: created from the review of T0416.
- 2026-12-25 05:10 runtime-engineer: started. Cause: native merges an EXTERNAL group into the first declarer's shape (index_format_given of that program); interp checks each opening program's own file.
- 2026-12-25 05:13 runtime-engineer: search. No page settles which program's IDXFORMAT an EXTERNAL file is opened with: HRLHLHPDF409 (EXTERNAL clause, 2.3U2) refers to file handling manuals; HRLHLHPDF209 and COBOL for UNIX 5.0 user-guide-63 list only clauses (PADDING, keys) that must match; HRCDRHCDIR3N silent; local BKFHFHNAME*/HHFLCHNAME* cover only ASSIGN TO EXTERNAL. Playwright (headless Chromium 1255) Bing/DDG/Google, 6 queries en/ja/zh: only IDXFORMAT pages, SimoTime, FCD pages, Rocket community "Scope of inline usage of IDXFORMAT" (no EXTERNAL). Recorded in docs/evidence/README.md (T0430 section, en/zh/ja). → refuse in both.
- 2026-12-25 05:18 runtime-engineer: coded (uncommitted, worktree): (1) start-time check, both back ends: an EXTERNAL keyed file opened by any program counts as opened for every description; refused (existing handler message, HRFLRHEXFH15) if any description lacks IDXFORMAT while extfh.cfg has a format not done here. Native: emit.rs opened() ANDs index_format_given over the group; interp start() now scans files by Keyed::is_opened plus EXTERNAL group (name = first describing program's, as native). (2) call-time: externals::difference adds "the option IDXFORMAT" (formats other than 0/8 compared; none≡0≡8), so both back ends refuse at CALL like other EXTERNAL differences (Java check_external also via not_same_file). Compile cases: extfh-idxformat-external-mf (A none/B 8 opens), extfh-idxformat-external-first-mf (A 8/B none opens), extfh-idxformat-global-mf (GLOBAL opened only in nested), external-idxformat-differs-mf (B IDXFORMAT"3" not opening → refused at CALL, BEFORE shown), external-idxformat-same-mf (none vs 8, runs); B sources in tests/compile/extfh-idxformat/. Docs execution.md en/zh/ja paragraph + test list; compatibility README cells unchanged (no level change, cell links execution.md).
- 2026-12-25 05:20 runtime-engineer: waiting for box (stopped). Remaining: on EC2 `cargo check --locked --workspace --tests`; `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile compiled_programs_do_what_run_does`; `-p cobaltite-ir -p cobaltite-interp --test micro_focus --test gnucobol`; `-p cobaltite-rules --test manual_pages`; then commit.
- 2026-12-25 06:30 runtime-engineer: EC2: check --workspace --tests 0 warnings; cli compile compiled_programs_do_what_run_does 1/1 (all cases incl. the 5 new); cobaltite-ir + cobaltite-rules all binaries ok (rules lib 78, manual_pages 3); interp micro_focus 178 (4 ignored), gnucobol, mf_run_time_directives 9 ok. target/tmp removed. Commit 363cf7ad1. Progress 100% (code, tests, docs done).

## Result

363cf7ad1: EXTERNAL indexed files whose programs differ in IDXFORMAT are refused in both back ends (start, with an extfh.cfg format not done here and a description without IDXFORMAT; CALL, when formats other than 0/8 differ). No page settles which declaration governs (search in docs/evidence/README.md, T0430). 5 compile cases incl. GLOBAL propagation; docs execution.md + evidence en/zh/ja. Tests in Log 06:30.

## Notes for others
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
- 2026-12-25 05:20 runtime-engineer: the new refusals are plain refusals like T0416's, not registered unspecified points (files.toml has no points yet); register them when the files area moves to the registry.
- 2026-12-25 05:20 pm: waiting for box. Note: edits docs/{,zh/,ja/}evidence/README.md, which T0435 also claims: resolve at batch time.
- 2026-12-25 06:30 pm: 363cf7ad1 checked; review dispatched.
- 2026-12-25 06:32 reviewer: PASS for 363cf7ad1 (read-only, no cargo). Start-time refusal: interp start() (lib.rs:201-220) and native opened() (emit.rs:3901) agree. Both treat an EXTERNAL group as opened if any member opens it, and as without IDXFORMAT if any member lacks it. GLOBAL copies are clones of the owner (nested.rs describe_outer_files), so the AND is a no-op there. The refusal comes before the first statement and is tested by the 3 extfh-* cases (`!BEFORE`, HRFLRHEXFH15 text). CALL-time: externals::difference adds IDXFORMAT with none≡0≡8; interp files.rs:63 and native emit.rs:768 share it; external-idxformat-differs-mf checks BEFORE, the message, and !IN B/!AFTER; same-mf pins the equivalence. Evidence section is append-only (en/zh/ja +9 lines at the end); docs en/zh/ja consistent; the en anchor matches the heading. Notes (not must-fix): (1) cobaltite-java/src/files.rs:275 check_external also calls not_same_file, so Java translation now refuses differing IDXFORMAT ("its description"). That Java refusal path has no test at all, before or after this change. Add one when Java files get tests. (2) These are plain refusals, not registered unspecified points: T0367 migrates them. (3) The search record names local pages and Playwright Bing/DDG/Google. It does not mention the amc mf-toc walk or Wayback; the claim is still credible. (4) `git diff origin/main..363cf7ad1` shows unrelated ledger noise; review used origin/main...363cf7ad1.
- 2026-12-25 06:32 pm: review passed; ready-to-merge. Untested Java refusal (files.rs:275 check_external, pre-existing) noted in T0367.
- 2026-12-25 06:43 pm: merged in batch 248 (main f863807b4), moved to done.
