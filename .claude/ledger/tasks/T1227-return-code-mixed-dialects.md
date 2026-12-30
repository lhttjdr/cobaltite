---
id: T1227
title: "run panics when a GC program calls an IBM one, or the reverse (RETURN-CODE length, interp lib.rs:1796)"
short: "GC 程序调用 IBM 程序时 run 崩溃"
state: running
priority: high
size: S
estimate_h: 2.5
actual_min: 65
depends: []
claims: []
batch: 304
branch: t1227-calls
worktree: /home/demo/Workspaces/koopa-rs-t1227-calls
commits: [eaf94b798]
progress: 70
updated: 2026-12-30 21:20
---

## Brief

Found by T0702. Table: each pair of dialects, run, compiled, Java; and Java's null error when a GC program opens a relative file that an MF program of the run has open.

## Affected

What the guide has to tell (calls.md, other-results.md; en, zh, ja).

| Programs | Way | Old | New | What to do |
| --- | --- | --- | --- | --- |
| IBM calls GnuCOBOL or ISO 1985, and back; GnuCOBOL or ISO 1985 calls RM/COBOL | run | crash when the called program comes back, also if nobody names RETURN-CODE | goes on, RETURN-CODE has the number | nothing |
| the same pairs of IBM (with DYNAM) | compiled | 1792 for 7, 102N for -5; an IBM caller also had two bytes of WORKING-STORAGE overwritten | the number, nothing overwritten | compile all programs of the run again; look at data which such a run wrote |
| two programs with another `byte-order` by a rule file | run, compiled | 117440512 for 7 | 7 | compile again |
| IBM calls a program that gives more than 9999 or less than -9999 | Java | 70007, no value of S9(4) | 7, the first digits are lost, as with `run` | translate again; give numbers of up to four digits |
| Micro Focus calls GnuCOBOL or ISO 1985 | Java | ran, 7 | stops at the CALL: the size of the system area of B is not known, as `run` and compiled programs do | no way executes this pair: compile both with one dialect |
| Micro Focus calls IBM | Java | stopped, RTNCODE-SIZE | stops with the words of `run` | as above |
| GnuCOBOL or ISO 1985 calls, without RETURNING, a program whose header has RETURNING with an item of another size than 4 bytes | run | crash | stops when the program comes back: B has RETURNING in its header, and is called without it | RETURNING in the CALL, with a numeric item described as that of the header, or PIC 9 of its length for digits as characters |
| the same with 4 bytes, and all of them compiled | run, compiled | runs | as before (the values are the second part) | nothing |

Not affected: programs of one dialect; GnuCOBOL and ISO 1985 with each other; a called program of Micro Focus but for the line on Java.

## Time

- 2026-12-30 18:12 → 18:39 task-investigator (T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 18:40 → 2026-12-30 19:26 feasibility-checker (from the first trial; check and design of T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 19:29 → 2026-12-30 20:00 feasibility-checker (round 2 of T1257, T1258, T1227 in one session)
- 2026-12-30 20:12 → 2026-12-30 21:11 runtime-engineer (59 min, about 35 of them waiting for the local queue)
- 2026-12-30 21:14 → 2026-12-30 21:20 runtime-engineer (6 min, round 2 of the code, paused)

## Log

- 2026-12-30 18:39: study: also compiled programs give a wrong number (1792 for 7) and write 4 bytes into 2 (IBM with DYNAM). lib.rs:1832, emit.rs:4703, calls.rs:2419. The null error of Java is cured by T0702 (batch 303). 2 h. Decisions D1 to D3. studies/T1227.md, selfcheck/T1227-points.md, T1227-matrix.tsv.
- 2026-12-30 19:24: study passed (section 9). Design: design/calls.md step 2, CALLS-1740 to 1749; programs selfcheck/T1227-programs.txt, results of today selfcheck/T1227-logs. CALLS-1748 (byte order) and 1749 (header with RETURNING) are beyond the study: same copy of bytes. For the code: the lines `told` and `control` of selfcheck/T1227-design.tsv.
- 2026-12-30 19:26 PM: yes to CALLS-1749 (stop with the remedy RETURNING in the CALL); the MF case with S9(9) COMP-5 which gives 7 today is told in Affected.
- 2026-12-30 19:30 PM: the yes to CALLS-1749 is taken back: no stop at the CALL; RETURN-CODE is unknown where the sides do not agree, and the stop is where it is looked at.
- 2026-12-30 20:00: round 2: P14 to P18: CALLS-1749 no longer stops a program which runs; "Affected" above; the header with RETURNING is cut off as a second part (studies/T1227.md, section 10, about 4 h, decision on the status of the run). First part 2 h.
- 2026-12-30 20:01 PM: second part is T1275; status at the end of the run: the called program's RETURN-CODE, with a warning, in all ways.
- 2026-12-30 20:12 runtime-engineer: code started in koopa-rs-t1227-calls (88eeb9a61).
- 2026-12-30 21:11 runtime-engineer: eaf94b798 in t1227-calls (base 88eeb9a61). cargo check of cli, ir, interp, llvm, java with tests in the pool: 0 warnings. Docs tests 11 of 11, precheck commit and text ok. No test of the new code has run: they wait for the review ("Pool commands"). Progress 70: code, tests, docs done, the run is left.
- 2026-12-30 21:11 runtime-engineer: my folder in the scratchpad was gone at 21:01, not deleted by me; nothing needed was in it.
- 2026-12-30 21:20 runtime-engineer: PAUSED (user's wish), round 2 after the return of eaf94b798. State stays running.
  - Done, UNCOMMITTED in koopa-rs-t1227-calls (14 files): P19 `refused_returning_item` gets `given.len()`; P20 "not yet" for Java with the remedy in calls.md, compatibility README, java.md (en, zh, ja) and design/calls.md; 7 new cases (58 in all) in rows CALLS-1749, 1755 and the new defect row CALLS-1766.
  - Tried with the program of before: the 7 cases (selfcheck/T1227-logs/cases-before-round2.log); the remedy MOVE 7 TO RETURN-CODE and GOBACK gives 7 in all three ways for callers GC and IBM.
  - Not done: this round is not compiled, no docs test since the change, no test of the new code has ever run.
  - Next: lines in T1227-matrix.tsv (length of now: 2 and 4 bytes; GOBACK GIVING), "Affected" (4 bytes means the length of now) and T1227-code.tsv for P19, P20; local-run.sh docs; cargo check in the pool; commit; precheck text with base eaf94b798; `gate.py submit T1227 code`. After the second reading: "Pool commands".
  - For the PM: CALLS-1766 is not in row-ids.md; I took it as no worktree has it. Please register or change it.

## Pool commands

For the first run, after the code review. `R=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh`, `W=/home/demo/Workspaces/koopa-rs-t1227-calls`, one after the other.

1. The rows and the guide (51 cases in three ways; no `Skipped` may be there):
   `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test call_cases -- --nocapture mixed_dialects_cases the_guide_on_return_code_of_another_dialect'`
2. Tests which share the changed places (programs of two dialects, all CALLs of Micro Focus, IBM and GnuCOBOL):
   `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test policy_of_file external_file_of_two_dialects -- --nocapture; cargo test --locked --no-fail-fast -p cobaltite-cli --test call_cases -- --nocapture; cargo test --locked --no-fail-fast -p cobaltite-cli --test library_routines programs_of_two_dialects; cargo test --locked --no-fail-fast -p cobaltite-cli --test two_runs dialects; cargo test --locked --no-fail-fast -p cobaltite-java --test mixed_sources'`
3. The readers of the case files and of the guide pages:
   `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways selection; cargo test --locked --no-fail-fast -p cobaltite-cli --test arithmetic_cases the_guide_on_other_results; cargo test --locked --no-fail-fast -p cobaltite-cli --test hitachi_cases; cargo test --locked --no-fail-fast -p cobaltite-cli --test address_beside_parameters'`
4. Once, with everything committed, the base being the commit of the designs:
   `$R any $W 'tools/dev/precheck.sh 88eeb9a61'`

One case alone: `COBALTITE_CASES=CALLS-1740 cargo test --locked -p cobaltite-cli --test call_cases -- --exact mixed_dialects_cases`.

## Result

- Code eaf94b798: `is_same_number`, `refused_returning_item`, `check_return_codes` in cobaltite-ir; `leave`, `call_program` (LLVM), `call_one` (Java).
- Tests: `mixed_dialects_cases` (51 cases, CALLS-1740 to 1753, 1755, 1756), `the_guide_on_return_code_of_another_dialect`; `policy_of_file.rs` had a CALL of Micro Focus to GnuCOBOL in Java with status 0 and expects the stop now.
- Before the change 51 cases with the older program: selfcheck/T1227-logs/cases-before.log.
- For T1275: the cases of CALLS-1749, 1753, 1755 have the marks `wrong` for what is not yet right; they turn red when it is done.

## Notes for others

- Defect, not of this task, no row: Java, a caller of GnuCOBOL or IBM and a program of Micro Focus with `GOBACK GIVING 7`: RETURN-CODE stays 0, `run` gives 7. crates/cobaltite-java/src/calls.rs, `call_one`: `area` is only for callers of Micro Focus, and the line which sets returnCode leaves out programs which give (`!gives`).
- To look at: GC calls Micro Focus with RETURNING X, X `S9(4) COMP-5` and the item of the header `S9(4) COMP`: 1792 for 7 with `run`, without a word; the same for S9(9). Described alike it is right, as the new message asks for.
- crates/cobaltite-java/src/calls.rs is shared with T1257, T1258 and T1188 (same base).
