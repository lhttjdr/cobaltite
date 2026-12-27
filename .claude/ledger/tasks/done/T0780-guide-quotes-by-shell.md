---
id: T0780
title: User guide - directives with quotation marks on the command line, by shell (POSIX, cmd.exe, PowerShell 5.1 and 7)
state: merged
priority: medium
owner: docs-writer
size: S
estimate_h: 0.4
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0779-cobdata
branch: t0779-cobdata
depends: [T0777]
claims: [docs/using/calls.md, docs/using/input/README.md, docs/using/copybooks.md]
actual_min: 13
commits: [64b13eb32]
---

## Brief

`--directives 'PROTOTYPE"REQUIRED WARNING"'` works in a POSIX shell, fails in cmd.exe (single quotes do not quote) and in Windows PowerShell 5.1 (inner quotation marks are dropped). cmd.exe: `--directives "PROTOTYPE\"REQUIRED WARNING\""`. One place in the guide with the form for each shell (or a directives file, which needs none), linked from the pages that show such commands; en, zh, ja. The Windows forms are tried on the workstation with a program built on EC2 (run only).

## Time

- 2026-12-27 10:07 → 2026-12-27 10:24 runtime-engineer
- 2026-12-27 08:32 → 2026-12-27 08:34 runtime-engineer
- 2026-12-27 08:21 → 2026-12-27 08:28 runtime-engineer

## Log

- 2026-12-27 01:34 pm: created from the review of T0682.

- 2026-12-27 04:40 pm: dispatched, code first.

- 2026-12-27 08:28 runtime-engineer: docs and test written, not compiled; patch C:/Users/lhttjdr/.cobaltite/patches/T0780.patch on b0bfca94a, independent of T0779.patch. blocked: needs EC2.

- 2026-12-27 08:34 runtime-engineer: the review is done: the form of bash runs in cmd.exe and PowerShell 5.1 themselves; bash runs besides sh; `$dir` after `--%` has a test (and was tried here with node.exe in 5.1); the guide says that zsh and PowerShell 7.0 to 7.2 were not tried (this machine has neither); USE(...) has a test in the CLI and in directives.rs. No code outside tests changed. Patch refreshed; T0779 and T0780 apply alone and together. blocked: needs EC2.

- 2026-12-27 10:24 runtime-engineer: tested and committed on f1db4dcd2. guide_shells 2/2 on EC2 (sh, bash), 3/3 on this workstation (cmd.exe, PowerShell 5.1 and 7.6; nothing skipped); rules lib, docs_contents, manual_pages pass. Changed after the first run, tests only: check tells a refused directive on standard output as "uncertain" and ends with 0, so the tests read both outputs.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

- Section "Quotation marks on the command line" in docs/using/input/README.md (en, zh, ja), linked from calls, copybooks and compatibility/options.
- Parentheses are the same in every shell, but a value in them cannot have spaces (HHBUCHCOMP08). With spaces: sh, bash and PowerShell 7.3 or later `'P"A B"'`; cmd.exe `"P\"A B\""`; Windows PowerShell 5.1 the same after `cobaltite --%`.
- Measured here with node.exe as the program: cmd.exe, PowerShell 5.1.26100 and 7.6.11. `'P\"A B\"'` is split at the space by 5.1, and `--%` is wrong in 7.6. Not tried: PowerShell 7.0 to 7.2. "PowerShell 7.3 changed the way the command line is parsed for native commands" (about_Parsing of PowerShell 7.4, Microsoft).
- New test apps/cobaltite-cli/tests/guide_shells.rs runs each command in its shell (sh and bash on UNIX; the three others on Windows).

To run: -p cobaltite-cli --test guide_shells --test guide_copybooks --test guide_assign --test unspecified; -p cobaltite-rules --lib directives; -p cobaltite-rules --test manual_pages, docs_contents. Then on the workstation: win.sh t0779-cobdata build '-p cobaltite-cli --test guide_shells'; get cobaltite cli.guide_shells; run (read the output for "Skipped"); clean. the_form_of_bash_in_the_shells_of_windows runs only there.

## Notes for others
- 2026-12-27 08:01 pm: paused at 04:41 by the usage limit; begun work is in the worktree.

### Review

- 2026-12-27 08:31 reviewer, by reading only: **RETURNED**, for claims without a test or a mark. The four commands are run in sh, cmd, PowerShell 5.1 and 7 by guide_shells.rs, and are equal in en, zh and ja.
- "In cmd.exe and PowerShell 5.1 the form of bash loses its quotation marks": `the_form_of_another_shell_is_told` gives the program assumed arguments. Run the sh form in both shells and look for PROTOTYPEREQUIRED.
- Not marked as not tried: bash and zsh (only sh is run), PowerShell 7.0 to 7.2 (the task file says so, the guide does not), and that `$dir` is not replaced after `--%`.
- The new examples `"DIALECT(OSVS) USE(proj)"` and `"IBMCOMP USE(proj)"`: no test found has USE with parentheses (directives.rs has USE"..." and DIR(...)). Add one.
- Skips print "Skipped: no ..." and pass, seen only with --nocapture, as elsewhere in the repo (there with eprintln). Read that output on Windows.
