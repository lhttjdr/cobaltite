---
id: T0834
title: A sequential file whose buffered records cannot be written at CLOSE (full disk, status 34) loses them without the warning of T0830
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 13
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-locks
branch: r284-locks
depends: [T0831]
claims: [CLOSE of sequential files in the runtimes]
commits: [684034918]
---

## Brief

Found by reading in T0831, in run, compile and Java. Confirm with /dev/full; find what the manuals say of a WRITE that is buffered (status of WRITE or of CLOSE); the same warning as for keyed files, with a text that says what is certain (records written since the last flush may be missing). Tests in the three ways, docs in execution.md.
Also from T0831: win.sh leaves a link `tests/sql/C:` which makes manual_pages fail in that folder: correct win.sh (C:/Users/lhttjdr/.cobaltite/ec2) so that it cleans up.

## Time

- 2026-12-27 13:51 → 13:58 runtime-engineer (code first)
- 2026-12-27 16:11 → 17:04 runtime-engineer (build, tests, commits of T0835, T0834, T0836, T0837, T0843, T0674 together; 5 min counted here)

## Log

- 2026-12-27 13:51 pm: created.

- 2026-12-27 13:58 runtime-engineer: code, tests and docs written, nothing compiled or run. Needs EC2. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0834.patch, on 1f20366b7; the same changes are uncommitted in the worktree.
  Runs: `check --locked --workspace --tests`; `-p cobaltite-runtime --lib`; `-p cobaltite-cli --test two_runs --test json --test unit_test --test compile`; `-p cobaltite-interp -p cobaltite-native -p cobaltite-java`; `-p cobaltite-rules --test manual_pages`. Once `win.sh r284-locks build '-p cobaltite-runtime --lib'`, then manual_pages again in that folder: the link must be gone.
- 13:58: win.sh (outside the repo, not in the patch): the link `tests/sql/C:` is removed by a trap when the remote build ends, also after a failed one. Only `bash -n` was run.
- 2026-12-27 14:16 runtime-engineer: 34 pinned for Micro Focus changed to 9/007 with T0836. Before that change: check without warnings, two_runs 29, unit_test 24, json 34, compile 12, manual_pages 3, runtime 192, interp + native + java 88 binaries, all passed.
- 2026-12-27 15:07: needs EC2: on tree 7faa4be7 (all of T0834 to T0837) the rest of the runs, `cargo test --locked -p cobaltite-java` from `mf_record_locks` on, `-p cobaltite-llvm`, `-p cobaltite-native`. Green on it: check of the workspace, cobaltite-runtime, -rules, -semantics, -ir, -interp, cobaltite-cli two_runs 38, unit_test 12, compile 29, json 24, manual_pages 3, cobaltite-java before `mf_record_locks`. The box is stopped since about 15:01. Nothing committed. Patch: C:/Users/lhttjdr/.cobaltite/patches/T0834-T0837.patch (HEAD 1f20366b7 to 7faa4be7), after T0835.patch.
- 2026-12-27 15:17: patch file is now T0834-T0836-T0837.patch; series in the log of T0835.
- 2026-12-27 15:34: its patch is saved again for T0837 (tree dca3805f); nothing of this task changed.
- 2026-12-27 15:39: patch series saved again, trees in the log of T0835; nothing of this task changed.
- 2026-12-27 17:04: committed in 684034918 with T0836 and T0837; tests in the log of T0835. manual_pages is green in a folder after win.sh built there, so the link is gone.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

- What the manuals say: modifications may be buffered by the COBOL system or the operating system and flushed later; WRITETHRU=ON flushes before each operation ends, default OFF (fhcnfg, Server Express 2.0; HRFLRHEXFH26). So WRITE with 00 and CLOSE with the failure is allowed.
- Sequential files, run, compile and Java: when CLOSE cannot write the buffer, one warning for each file and path in the run, that records may be missing although their WRITE was successful. Also at the end of the run, CANCEL and GIVING. Not for devices and pipes.

### Review

2026-12-27 cobol-reviewer, T0834.patch on 1f20366b7, by reading only, nothing compiled: **PASS** once it compiles and the tests pass. The status itself (34 or 9/007) is left to T0836.

- The warning comes only where CLOSE could not write the buffer. A WRITE that fails with nothing left in the buffer (the long record) gives none; reading, I-O, devices and pipes give none, in Rust and Java alike.
- All ways to close take it: CLOSE, GIVING, CANCEL, the end of the run, retired levels in compile, and after a run-time error. Once in the run for each file and path, forgotten at the end of a run as for keyed files.
- The text says only what is certain ("may be missing"). HRFLRHEXFH26 (read) says that changes can be kept in a buffer and flushed later, default OFF, so WRITE 00 and CLOSE with the failure agree with it.
- Buffers of Rust and Java have the same size (8,192), and both keep what they could not write, so the same statement has the status.

Small, docs: the new item is in the section "Two runs of Micro Focus with one relative or indexed file". Who looks for sequential files does not find it there; a line with a link where sequential files are told would do.

Depends on the run: OPEN EXTEND of /dev/full, and the long record in Java. win.sh: the trap is there; not run.

### Review of the combined patch

2026-12-27 cobol-reviewer, T0834-T0837.patch, by reading only: **PASS**. Nothing of the part reviewed above got worse. The warning now follows a status of 9/007 too, WRITETHROUGH leaves nothing to warn of, and the section on sequential files has its link in the table.

- T0834-T0837.patch already contains T0835.patch: it applies to 1f20366b7 alone (tree 7faa4be7), then T0843.patch. After T0835.patch it fails in four files.

## Notes for others

- From reading, for the PM, both older than this task:
  - Micro Focus, status of a full disk: we give 34. The manuals of Micro Focus give 34 only for "externally defined boundaries of a sequential file", and have run-time error 007 "Disk space exhausted", which the example of fhfsta (Server Express 2.0) takes from FILE STATUS as 9/007 beside the status codes of ANSI'85. So 9/007 looks right for the MF dialects, for keyed files too. Not searched in other versions yet; it needs a task.
  - WRITETHRU=ON and the directive WRITETHROUGH are accepted without effect. With them the failure belongs to the WRITE, not to CLOSE.
