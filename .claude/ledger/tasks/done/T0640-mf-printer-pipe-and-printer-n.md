---
id: T0640
title: "Micro Focus on UNIX: dd_LPT1=\">lp\" (pipe to a printer or command) is refused at OPEN; ASSIGN TO PRINTER-1 without a name (LPT2) unsupported"
owner: runtime-engineer
priority: high
size: M
estimate_h: 0.8
actual_min: 71
progress: 100
commits: 6b4ba0156
state: merged
updated: 2026-12-26 10:02
worktree: ../koopa-rs-t0640-mf-printer-pipe
branch: t0640-mf-printer-pipe
depends: T0638
claims: crates/cobaltite-interp/src/files.rs, crates/cobaltite-ir/src/files.rs, Java file runtime, docs of file name mapping
---

## Brief

Left by T0638. Documented Micro Focus code still refused; downstream is UNIX.
1. Names that start a process (">cmd", "<cmd", "|cmd") from dd_ values and literals: find every page (file handler, file name mapping) and its rules on status, CLOSE and the exit code; then run them on UNIX, in Java too, or refuse with the page.
2. ASSIGN TO PRINTER-1 (and further) without a name: LPT2 ... on UNIX by the pages.
Check first what is really refused today (read from the code only).

## Time
- 2026-12-26 05:31 → 06:02 runtime-engineer (31 min)
- 2026-12-26 06:03 → 06:08 reviewer (5 min)
- 2026-12-26 08:31 → 08:41 runtime-engineer (10 min, review points)
- 2026-12-26 08:44 → 08:47 reviewer (3 min)
- 2026-12-26 08:54 → 08:56 reviewer (1 min)
- 2026-12-26 09:01 → 09:03 reviewer (1 min)
- 2026-12-26 08:47 → 08:54 runtime-engineer (4 of 7 min, together with T0641; second review)
- 2026-12-26 08:56 → 09:01 runtime-engineer (1 of 5 min, T0640 and T0641 together; re-review)
- 2026-12-26 09:32 → 10:02 runtime-engineer (15 of 30 min; EC2 round, both tasks)

## Log
- 2026-12-26 05:43 runtime-engineer: manuals and web searched; record in docs/evidence/README.md#mf-pipes-t0640. 11 pages fetched from amc into reference/ of the main checkout (VC 2.3 U2 and ED 11.0; sources.tsv there, README row and SHA256SUMS in the worktree). Google and DuckDuckGo refused (429, challenge), not bypassed.
- 2026-12-26 05:55 runtime-engineer: code in runtime, interp, native, ir, semantics and Java; points UFI019 to UFI023 registered.
- 2026-12-26 06:02 runtime-engineer: tests, docs en/zh/ja, inventory and totals (373 points, 596 rows) written. Checked so far only: rustfmt parses every Rust file touched, git diff --check, sha256 of the pages, each page cited in the docs is named in a test. NOTHING WAS COMPILED OR RUN: compile errors and wrong expectations are possible. Basis of 80 %: all but the EC2 round. Patch: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0640/T0640-alone.patch (against 43bb80a51, with the new files). Estimate of what remains: 0.3 h with the box.
- 2026-12-26 08:41 runtime-engineer: the 7 points of the review and the reader thread are written; new point UFI025 (375 points, 598 rows). Checked: rustfmt parses each Rust file, git diff --check, counts of toml and inventory. NOTHING WAS COMPILED OR RUN, Java included. Patch on top of T0641: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0640/T0640-review-on-T0641.patch. Progress 80 %: all but the EC2 round. Remaining: 0.4 h with the box.
  1. `run --json`, `test --json` and `cobaltite sql` keep the standard output and error of a command (`pipes::keep_output`, files without a name) and pass them on at CLOSE; tests in json.rs and mf_pipes.rs.
  2. unspecified.rs expects 3.
  3. No page settles it: fhname 3.4.1.3 (NE 3.0, SE 1.0, 2.0) has `| sort`, WRITE, READ without a marker or CLOSE. UFI025: refused after 30 s without output while the input is open; `unguaranteed` ends the input then. It cannot be told from a slow command, so COBALTITE_PIPE_WAIT sets the seconds (0: no end).
  4. The | of the table is escaped (en, zh, ja).
  5. An unquoted item with spaces stays refused (HRRTRHRTCF11 requires the quotes); said in the docs and tested.
  6. UFI020: message and docs say that the command has done its work, and name the level.
  7. GnuCOBOL and IBM start nothing (mf_pipes.rs); SORT with pipes in Java (pipes_of_sort_*) and compiled (pipes-mf.cbl).
  8. Reader thread for two-way pipes in pipes.rs and CobolFile.java: at most 1 MiB ahead, without a limit during a WRITE; it ends at CLOSE, so `| yes` gets SIGPIPE.
- 2026-12-26 08:54 runtime-engineer: UFI025 and the timed refusal are removed (registry, inventory, docs, Unspecified.java; back to 374 points, 597 rows). A READ of a two-way pipe waits as long as the command runs; one warning after 30 s; COBALTITE_PIPE_WAIT, only when set, ends it. The docs say that the end of the run waits for the command. Patch: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0640/T0640-T0641-review2.patch. Checked only: rustfmt parses every Rust file touched, git diff --check, 374 points, 597 rows. NOTHING WAS COMPILED OR RUN.
- 2026-12-26 09:01 runtime-engineer: COBALTITE_PIPE_WARNING is in execution.md (en, zh, ja), and a wrong value of it is tested in run and Java. Patch: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0640/T0640-T0641-review3.patch. NOTHING WAS COMPILED OR RUN.
- 2026-12-26 10:02 runtime-engineer: EC2 round, commit 6b4ba0156. cargo check --workspace --tests: 0 warnings. All suites of runtime, rules, ir, semantics, interp, java (660), llvm, native, graph, lint; cli --test compile, unspecified, json, unit_test (65, nothing skipped): all pass. No older test changed its value by 9/065. Pipe and one-path tests 5 times on 4 processors with 16 busy loops: 215 of 215; no process left. Not run: golden full, NIST, the other cli tests (merge batch).
  Found by the tests and fixed: PRINTER-1 is two tokens in the tree, so ASSIGN TO PRINTER-1 was refused, and a word after it was "not defined" (cobaltite-ir files.rs, cobaltite-semantics resolve.rs); the points in pipes.rs were asked for by a helper which the registry scan does not see (renamed to decide); an unused parameter of open_pipe; two tests had the section name D, a debugging line in free format.

## Result

State: ready to merge, commit 6b4ba0156 in t0640-mf-printer-pipe; tests in the log of 10:02.

- Pipes on UNIX, for Net Express 3.0 / Server Express 1.0 and later: `>cmd` (OUTPUT, EXTEND), `<cmd` (INPUT), `|cmd` (I-O), as a literal, an item or the value of dd_/DD_/EXTERNAL variables, dd_LPT1 and dd_LPT2 too; `/bin/sh -c`, CLOSE waits. A write to a command which has ended: 9/042, then OPEN starts it again (HRERRHRERR18). Run, native and Java (its own implementation in CobolFile.java).
- ASSIGN TO PRINTER-1 without a name: LPT2 on UNIX (15.2.3 of prdevc), refused on Windows and without a platform. No PRINTER-2 exists (HRLHLHPDF209).
- Points, refused by default: UFI019 OPEN in another mode, UFI020 exit code at CLOSE (unguaranteed: 00), UFI021 marker X"1A" on UNIX (unguaranteed: ends the input), UFI022 REWRITE on a two-way pipe, UFI023 ASSIGN-PRINTER() with PRINTER-1 (unguaranteed: as PRINTER). T0641 takes UFI024 and on.
- Refused: Windows, no platform, relative/indexed/varying files, names of several elements or with $, COBOL 3.2, Object COBOL 4.1, levels up to 10.
- A READ of a two-way pipe waits as long as the command runs. After 30 s without output one warning on stderr names the marker X"1A" (BKFHFHNAMES015; COBALTITE_PIPE_WARNING sets its time, for the tests). COBALTITE_PIPE_WAIT=<seconds>, only when set, ends the READ with an error; 0 or no number is refused before the command starts. Nothing ends the input of the command by guess. A program can write any number of records before it reads.
- What a command writes is in the document of `run --json` and `test --json`.
- A test asserted before that dd_LPT1=">lp" is refused for MF and SX2.0; it is replaced, as that is now executed. The refusal stays asserted for OC4.1 and 3.2.

EC2, each by `ec2.sh t0640-mf-printer-pipe '<cmd>'`:
1. `cargo check --locked --workspace --tests`
2. `cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-semantics -p cobaltite-runtime` (unspecified_files, manual_pages, unit tests of files.rs)
3. `cargo test --locked --no-fail-fast -p cobaltite-interp --test mf_pipes --test mf_assign_printer --test micro_focus --test micro_focus_2_3_files --test micro_focus_3_2_files --test micro_focus_probes`
4. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test unspecified --test files_and_calls`
5. `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test unspecified --test json --test unit_test` (compile needs clang; look for "Skipped"; new program pipes-mf)
Patch order on 43bb80a51: T0640-alone, T0641-on-T0640, T0640-review-on-T0641, T0640-T0641-review2, T0640-T0641-review3 (same folder; the worktree has them all).
Filter: `test result|FAILED|panicked|error:|overflow|signal|Skipped`.

## Notes for others
- 2026-12-26 06:02 runtime-engineer: for a task if wanted: pipes in COBOL 3.2, Object COBOL 4.1 and level 10, by a variable only, except several records and RECORDING MODE (2.3.6.1 of fhname; p. 51 of B2433-90044).
- 2026-12-26 06:02 runtime-engineer: paths touched beyond the claims: cobaltite-runtime (files, pipes, connection, outside, sorting), cobaltite-native, cobaltite-interp/src/sorting.rs, cobaltite-semantics/src/resolve.rs, cobaltite-rules/unspecified/files.toml, docs of the registry, reference/.
- 2026-12-26 04:14 pm: created from T0638.
- 2026-12-26 05:31 pm: dispatched from main 43bb80a51 in t0640-mf-printer-pipe, code first without the box (batch 280).
- 2026-12-26 06:03 pm: written; files beyond the claims accepted (no overlap with a running task except registry files); review of the patch dispatched.

## Review

2026-12-26 06:08 reviewer: **MUST-FIX** (patch T0640-alone.patch against 43bb80a51; read only, nothing compiled or run).

1. `cobaltite run --json`: the command inherits the real standard output (runtime pipes.rs, `Process::start`), while apps/cobaltite-cli/src/run.rs:467-474 keeps the output of the program for the document. With `>cat` or `>sort` the text of the command lands on the standard output in front of the JSON, and the document cannot be parsed (the standard error of any command bypasses the document too). `cobaltite test` runs the interpreter in the same process: check it too. Give the command's output to the writers of the run where these are not the standard streams (or refuse there, saying why), with a test of `run --json`.
2. apps/cobaltite-cli/tests/unspecified.rs, `run_keeps_the_order_of_a_pipe_...`: expects exit code 1 for the refusal at CLOSE. A failure while the program runs is 3 (end of `cmd_run` in run.rs: `result.map_or(ExitCode::from(3), ...)`; 1 is for refusals before the run). The test fails.
3. Two-way pipe, `"| sort"` with WRITE and then READ without a marker: this is the example of fhname 3.4.1.3 of Server Express 1.0 and 2.0 (`| cmd /c sort` in Net Express 3.0), which says that READ gets the record. Here READ waits for ever, at any size, as nothing ends the input of sort. The docs warn only of more than 64 KiB, and the evidence only notes the missing marker. Whether READ ends the input is told by no page (`| cat` of 2.2 works either way). Record the contradiction, and say in execution.md (en/zh/ja) that this program waits for ever, or make it a point of the registry. A hang without a message is the worst of these.
4. docs/dialects/compatibility/execution.md, zh and ja, table of the three forms: `` `|command` `` has an unescaped `|`, which splits the cell on GitHub. Write `\|command`, as README.md does.
5. The name in an item: a value with spaces has to be in quotes, so `MOVE ">lp -d x" TO W` is refused (files.rs, `literal_name_with`; HRRTRHRTCF11). It is refused with a clear message, and starts nothing, but execution.md says only "a literal or an item: the whole name is the command". Say it there, and test the refusal for an unquoted item.
6. UFI020: execution.md and unspecified-behaviour.md do not say that at this refusal the command has run and has all its input: a job may be printed, and a second run prints it again. Say so (en/zh/ja), with `UFI020=unguaranteed` as the way to go on.
7. No test shows that a name with `>`, `<` or `|` starts nothing in other dialects. By reading only the Micro Focus mapping reaches `pipe_of`; pin it for IBM and GnuCOBOL. "SORT reads and writes pipes" and "Java and compiled programs do the same" is tested for SORT in the interpreter only: add it to Java and to pipes-mf.cbl.

For the PM or the user:
- UFI020 at `refuse` follows the policy, and no page tells of an exit code. But it stops a job after its output was sent whenever `lp` fails. The downstream configuration probably wants `UFI020=unguaranteed`.
- The deadlock above 64 KiB: a thread which reads the output of the command into a channel avoids it cheaply (some 25 lines in Rust, the same in Java), if it ends when the file is closed, so that `| yes` still gets SIGPIPE. Recommended, not required. It does not help point 3.

Checked and right, by reading:
- Pages: the three forms, modes, LINE and RECORD SEQUENTIAL, 9/042 and opening again (BKFHFHNAMES012 to 015, HRERRHRERR18, fhname from Net Express 3.0 and Server Express 1.0 on); variables only in Object COBOL 4.1; LPT2 (prdevc). 2.3 (downstream) has pipes, and dd_LPT1=">lp".
- UFI019, UFI021, UFI022 and UFI023 are unsettled; each has a test at the default and at another level, and a reason where no level accepts.
- Nothing starts before a refusal at OPEN, nor in check, graph or compile.
- Processes: each end of the run and CANCEL closes and waits, also after a runtime error (interpreter `finish`, native `fail`, Java `finally`); each WRITE is flushed; SIGPIPE is ignored in the run and usual in the command; other pipes are not inherited.
- Windows: the tests that need a shell are `cfg(unix)`. No `fn` twice in the five test files; no compile error found. SHA256SUMS, README row, inventory and totals (373, 596) agree.
- 2026-12-26 06:07 pm: 7 MUST-FIX sent (after T0641). UFI020 stays refused by default by the project's policy; the user is told of the level.
- 2026-12-26 09:00 pm: written; sent to the MF files reviewer.

2026-12-26 08:47 reviewer, second review (T0640-review-on-T0641.patch; read only, nothing compiled or run): the 7 items of 06:08 are done. **One new MUST-FIX**, the time limit of UFI025.

1. runtime pipes.rs:160-168 and 306-337 (`longest_wait`, `waited`), CobolFile.java:926-933 and 1095: by default a READ of a two-way pipe is refused after 30 s without output. A valid command which is slow (a query, a batch step) is stopped, and the result depends on the speed of the machine. With `unguaranteed` it is worse: the input of a slow command is closed without need, and a later WRITE gets 9/042. A refusal by state is not possible either: `sort` and a slow command look the same, and closing the input at the first READ breaks `| cat` in turns.
   Better: without COBALTITE_PIPE_WAIT the READ waits without an end, and after about 30 s one warning on the standard error says that the command may wait for the end of its input, with the way out (the variable). Only a limit which the user sets refuses (UFI025), or ends the input with `unguaranteed`. 0 stays "no end, no warning". Change the texts of UFI025 (files.toml, both runtimes), execution.md and unspecified-behaviour.md in three languages; tests: not set and a command slower than the warning gives its record (make the time of the warning settable in the test), set and refused, set and `unguaranteed`.

NICE: after the refusal of UFI025 the end of the run still waits for the command (`Process::end`, child.wait), so a command which does not end holds the run longer than the limit. Say so in execution.md.

Right, by reading: the thread ends at CLOSE or at the end of the output, and every end of the run closes the files and waits for the process (interpreter, native, Java). The thread outlives CLOSE only if the command leaves a silent process behind which holds its output; the Java one is a daemon. UFI025 is tested at the default, `measured` and `unguaranteed`. The table row has `\|command` in the three languages. Nothing in the patches is outside T0640 and T0641: the 66 paths of the worktree are those of the patches.
- 2026-12-26 09:12 pm: 1 MUST-FIX each sent back. UFI025 is dropped: a READ waits, with a warning; COBALTITE_PIPE_WAIT ends it only when set.
- 2026-12-26 09:30 pm: fixes written (review2 patch); sent for re-review.

2026-12-26 08:56 reviewer, third review (T0640-T0641-review2.patch; read only, nothing compiled or run): code and tests **PASS**; one small MUST-FIX in the docs.

1. COBALTITE_PIPE_WARNING (pipes.rs, CobolFile.java `seconds`) is in no document: `grep PIPE_WARNING docs` finds nothing. A user's environment can set it, and a wrong value refuses the OPEN. Add one line beside COBALTITE_PIPE_WAIT in execution.md (en, zh, ja): the seconds before the warning, 30 if not set, for tests.

Right, by reading: without the variable a READ waits without an end; one warning for each OPEN, not when the input is ended; COBALTITE_PIPE_WAIT ends the READ with the same words in Rust and Java, and native uses the Rust one. 0 and no number are refused before the command starts. Nothing is left of UFI025 in crates, apps or docs; 374 points and 597 rows agree with the registry and the inventory. The tests need a command of 3 s to be slower than 1 s, and a run to take less than 30 s: a slow machine passes too, unless it stops for 2 s between OPEN and READ.
- 2026-12-26 09:42 pm: re-review: T0641 PASS, T0640 one docs line; EXTERNAL difference to be allowed as before. Then ready for the EC2 round.
- 2026-12-26 09:50 pm: review3 patch written; sent for a last look. EC2 start asked of the user, not approved yet.

2026-12-26 09:03 reviewer, last look (T0640-T0641-review3.patch; read only, nothing compiled or run): **PASS**. COBALTITE_PIPE_WARNING, and the refusal of a wrong value of both variables, are in execution.md in en, zh and ja; the wrong value is tested with run and Java.
- 2026-12-26 09:54 pm: last look PASS; ready for the EC2 round, waiting for the approval of the user.
- 2026-12-26 10:33 pm: batch 280 pushed, main df52d6b2f.
