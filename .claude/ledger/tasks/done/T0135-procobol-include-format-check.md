---
id: T0135
title: Pro*COBOL — check EXEC SQL INCLUDE file lines against FORMAT/IRECLEN
owner: procobol-engineer
priority: 2
size: S
estimate_h: 1.1
actual_min: 8
progress: 100
state: dropped
worktree: ../koopa-rs-t0135-procobol-include-format
branch: t0135-procobol-include-format
depends: [T0123, T0163]
claims: [Pro*COBOL line check of T0123, EXEC SQL INCLUDE handling]
evidence: [see tasks/T0123-procobol-format-ireclen.md and tasks/done/T0069-*.md]
commits: []
updated: 2026-12-22 19:07
---

## Brief

From T0123 (Open): lines of files brought in by EXEC SQL INCLUDE are not checked against FORMAT/IRECLEN, because copybook lines cannot yet be told apart from INCLUDE lines. Find what the Pro*COBOL guide says applies to INCLUDE files (FORMAT, IRECLEN; the precompiler reads them, COPY files are read by the compiler), mark INCLUDE origins where the source is assembled, and apply the same per-line check; tests naming the pages. Estimate raw 2 h × 0.26 (procobol factor not applied yet; raw kept small).

## Time
- 2026-12-22 18:59 → 19:07 procobol-engineer (8 min)

## Log

- 2026-12-22 02:00 pm: created from T0123

- 2026-12-22 19:02 procobol-engineer: T0176 (5f607763b, eb6356e71) and T0178 (28e0316c6 …) are ancestors of the worktree HEAD aca22121d; the brief's goal is already implemented: CompilerDirectives::check_precompiler_line (cobaltite-cobol compiler_directives.rs:294) checks a line of a copybook when it and every Replaced holding it are EXEC SQL INCLUDE members (PrecompilerMembers, filled by SqlInclude, wired in cobaltite-parser tokens.rs:63/111); COPY copybooks skipped; refusal names the member file.
- 2026-12-22 19:03 procobol-engineer: guide re-checked (12.2 ja in reference/oracle): 2.3.3 GUID-807D6563 "each EXEC SQL INCLUDE is replaced by a copy of the file"; FORMAT 14.7.19 GUID-B054DAC4 and IRECLEN 14.7.25 GUID-251BA944 "cannot be entered inline" (hold for the whole input, members included); 2.2.8 GUID-0499C071 COPY not parsed by Pro*COBOL. Docs already say this (docs/input.md lines ~1313-1314, en/zh/ja via T0176). Nothing left; no code or doc change; progress 100 (basis: every point of the brief is covered by existing code+tests).

## Result

Nothing left: the work was done by T0176 (5f607763b, eb6356e71) and T0178 (28e0316c6, 8659c5227, efa8d6cbf), both in main. No commits from T0135; the worktree koopa-rs-t0135-procobol-include-format is unchanged and can be removed.

- Evidence (Programmer's Guide 12.2 ja, reference/oracle/pro-cobol-12.2-programmers-guide-ja; same IDs in 26): 2.3.3 GUID-807D6563 (each INCLUDE is replaced by a copy of the file, so its lines are precompiler input); 14.7.19 FORMAT GUID-B054DAC4 and 14.7.25 IRECLEN GUID-251BA944 "cannot be entered inline", so one value holds for the whole input; 2.2.8 GUID-0499C071 COPY files are not parsed by Pro*COBOL, so their lines are not checked.
- Code in place: cobaltite-cobol sources/compiler_directives.rs check_precompiler_line + PrecompilerMembers; cobaltite-parser preprocessing/sql_include.rs with_members, tokens.rs:63/111.
- Tests that prove it (in main, green in their batch): apps/cobaltite-cli/tests/input.rs pro_cobol_line_rules_in_include_members (IRECLEN=72 overflow in a member refused naming M.cob; COPY copybook runs; COPY inside a member runs; nested member N.cob named; one message counted across member and program; same member twice; $SET SOURCEFORMAT"FREE" in a member with FORMAT=ANSI refused; FORMAT=TERMINAL; Shift_JIS character across col 72/73 in EXEC SQL of a member; missing member), pro_cobol_exec_sql_in_a_copybook_of_copy, pro_cobol_format_and_ireclen; cobaltite-rules input_line_problems_by_format_and_ireclen, input_line_problems_by_counting.
- Docs: docs/input.md (+zh/ja) already state member lines are checked and COPY lines are not; compatibility.md note 17 unchanged (no support change).
- EC2 commands for a re-run (not needed, nothing changed): `cargo test --locked --no-fail-fast -p cobaltite-cli --test input pro_cobol_`; `cargo test --locked --no-fail-fast -p cobaltite-rules input_line_problems`.
- Still open elsewhere, by design since T0123: check/lint do not report these line refusals; only executing commands refuse.
- Overlap T0218: no edits, no conflict.

## Notes for others
- 2026-12-22 PM: now also depends on T0122 (both may touch crates\/cobaltite-parser preprocessing).

- 2026-12-22 18:59 pm: dispatched (user approved). Write with the box down, uncommitted; pre-review, then test in the next box round. Overlap: T0218 (uncommitted) edits cobaltite-cobol sources/program_area.rs and source_characters.rs; merge its commit first in the test round.
- 2026-12-22 19:07 pm: verified tests in main (input.rs:1398, 1469; oracle.rs:1151; compiler_directives.rs:294). Dropped: already done by T0176/T0178. Worktree removed.
