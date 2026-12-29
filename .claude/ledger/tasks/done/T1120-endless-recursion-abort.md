---
id: T1120
title: Endless recursion of a program or function with LOCAL-STORAGE aborts with a core dump instead of a message
short: 无限递归时崩溃而不是报错
state: merged
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1120-recursion-limit
branch: t1120-recursion-limit
depends: []
claims: []
progress: 100
batch: 296
commits: [8fc13aec2]
---

## Brief

Seen in the built binary of t0870-audit-hostvars (2026-12-29), to be checked on main. run, compiled and Java: a limit with a message which names the program. The page on the stack limit first (runtime switch, 114/153?). Also MUF-157: a LOCAL-STORAGE item without VALUE shows blanks without a word.

## Log

- 2026-12-29 12:22 stopped by the coordinator before anything was read.
- 2026-12-29 12:39 written in its worktree (uncompiled). prlimi of Server Express 2.0, 4.1.2: CALL nesting "limited by the stack space allocated by the operating system", so no number: `run` stops at 1 GiB for the calls, compiled programs at the end of the stack, Java names the program from the trace of the full stack. Rows CALLS-664 to 667; guide control-flow.md. MUF-157 not looked at yet.
- 2026-12-29 13:30 on i-0b8a0116242c19232: check without errors; call_cases 1/1 (420 cases, 664 to 667 in the three ways), design_cases, docs_contents, manual_pages green. CALLS-664 is a method which invokes itself (Java names the class of a method by its outer ones, C$Factory$Again); a RECURSIVE program without LOCAL-STORAGE is refused for MF before the run. Time in run: 2 s, 2 s, 7 s (IBM), 0.2 s. User functions do not run yet, so they need no case. Goes on top of the commit of the joined tree.
- 2026-12-29 14:24 committed on 65bfe80e8. Green: check, call_cases, calls, compile, runtime performs, interp micro_focus, programs and probes, five Java test files, three_ways recurs and rc-, design_cases, docs_contents, manual_pages; the last edits of the guide and its test ran again. Precheck has not run on it.
- 2026-12-29 14:28 review returned two points; corrected by reading, NOT compiled: ~/.cobaltite/patches/batch296/t1120-count-what-calls-take.patch on 8fc13aec2 (also uncommitted in the worktree). `run` counts the frames and what `activation` gave to open calls (`for_calls`, taken back in `leave` and in `unwind` of CICS); CALLS-669 is the reviewer's deep.cbl, three ways; control-flow.md has a section on how deep calls can go (en, zh, ja); status.md of T1119 says all others but MF. To run once batch 295 is on main: merge, check, call_cases, calls, interp, Java recursion and objects, design_cases, docs_contents, manual_pages, precheck.
- 2026-12-29 16:05 main 71a5ff7b3 taken into the tree of ten tasks (merge staged in the worktree, NOT committed, nothing compiled): ~/.cobaltite/patches/batch296/joined-296-on-main-71a5ff7b3.patch, with the three patches in it. Tests: joined-296-tests.txt beside it, and java_names. To look at first: hashes.tsv and Unspecified.java are joined by hand (generate them again); the words of `--- not yet` for FILES-739 and 875, and `java yes` of TABLE-618 to 622 and CALLS-661 to 663 are by reading.
- 2026-12-29 18:17 batch 296, failures of the first full test which belong to no single patch: general-failures-on-join29.patch in ~/.cobaltite/patches/batch296 (worktree koopa-rs-general-296, on refs/join296/29, not committed). New rule types.sort-registers; scan/check.txt and options_dump/hashes.tsv written anew. Runs: gen296 on i-096d382107f05f1da.
- 2026-12-29 18:26 batch 296, on join31: loop of cobaltite-plsql (always ends, rewritten), guide of CURSOR IS, totals of the inventory removed; patch plsql-loop-guide-totals-on-join31.patch, not committed. plsql, rules, check_for: 519 of 520, red only design_cases (MDV-137, 145, 186, not of this patch).
- 2026-12-29 19:17 batch 296, on join43: Java DIVIDE by zero (literal, order of reads), INITIALIZE REPLACING of a group; NUM-546 to 550; patch java-divide-zero-initialize-on-join43.patch, not committed. programs 42/42, design_cases 5/5, arithmetic_cases 14/15 (red: the_table_has_the_cases, as rows NUM-543 to 545 of base 43 have no program), three_ways of the divide and INITIALIZE programs green.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 12:19 → 2026-12-29 12:22 runtime-engineer (reading only)
- 2026-12-29 12:36 → 2026-12-29 12:40 runtime-engineer
- 2026-12-29 13:30 → 2026-12-29 14:24 runtime-engineer (with T1105)
- 2026-12-29 14:24 → 2026-12-29 14:28 runtime-engineer (review points)

## Result

A program or method which is called again until no stack is left ends with a message in run (1 GiB), compiled (`ulimit -s`) and Java (512 MB). Guide control-flow.md; CALLS-664 to 667. 8fc13aec2.

## Notes for others
- 2026-12-29 12:44 MUF-157 is a row of T1047 (branch t0997-mf-research, b0567461e): a point to register there (the page says undefined), so it is not part of this task.

## Review 1 (RETURN)

Batch 296, worktree /home/demo/Workspaces/koopa-rs-t1120-recursion-limit: **T1120 RETURN (one line of code and the guide). T1119 PASS. T1105 PASS. Both patches PASS by reading.** I built nothing. The patches are not compiled, and precheck has not run on 8fc13aec2. I did not write review-T1120.md, as I may not write report files; all details are here.
**T1120, 8fc13aec2**
1. crates/cobaltite-interp/src/lib.rs:914 stops valid programs which run on main. It counts `callers.len() * (Frame + memory of the program now called)`, so every open call of any program is charged with this one's memory, WORKING-STORAGE included.
   - Program: /tmp/claude-1000/s/124976812947/scratchpad/t1120/deep.cbl. A (LOCAL-STORAGE) calls itself 1000 deep, then A and B call each other 3 times; B has 2 MB of WORKING-STORAGE and a LOCAL-STORAGE SECTION. Main's binary ends it right in run and compiled.
   - By reading, the new run stops at the second call of B: about 1000 x 2 MB = 2 GB is counted, about 6 MB is used. Compiled counts only B's own open calls (cobaltite-native/src/programs.rs:359) and goes on.
   - prlimi 4.1.2 limits by the space really taken. Count that (what `activation` added, plus the frames), and add this program as a case. C6 M0 R6 G0 U6 = 36.
2. docs/using/control-flow.md:47 (en, zh, ja) gives only `ulimit -s` for compiled programs. They also stop at 1 GiB of LOCAL-STORAGE per program, and at 1 GiB of stack with `ulimit -s unlimited` (runtime/src/performs.rs:55), so raising it does not help there. In Java the heap (`-Xmx`) counts too: running out of memory gives the same message. C4 M0 R6 G0 U6 = 30.
Right: 60000 calls deep still run compiled with 8 MB of stack (main's binary; the new check keeps back 256 KiB). Files are closed on this end in compiled and Java, and output shown before stays. Java's extra thread hands errors and STOP RUN on as before.
Notes: Java gives no file:line and, with A and B calling each other, names the first in its list, not the one which found no room. A full Java stack can strike inside a WRITE, while run and compiled stop only at a CALL. Any OutOfMemoryError with two open calls of one program in the trace is told as "called again". Very large environments (over 256 KiB) use up the compiled reserve.
**T1119, part of 65bfe80e8:** HRLHLHPDF409 rule 2 and HRLHLHPDF40K support the longest redefinition for MF; CALLS-659 to 663 fit, and the guide has old, new and remedy in three languages. Note: the refusal holds for every dialect but MF, while the guide names only IBM, ISO and GC.
**T1105:** answered. json-tables.md says "record", and has the shape with the item behind the group, old and new, in three languages, with tests (micro_focus.rs:583, 629). -1, 5 and `UXJ002` are told too.
**ir-named-variants.patch:** only names the variants; the compiler proves it complete.
**json-xml-subscripts-outside.patch:** TABLE-618 to 622 are right by hand (e(5) is the 8 of z, e(0) the 6 of a, e(1 4) the 4, PARSE gives 719) and follow HRCDRHCDIR1H and 1I. Java still ends the run, not silently; docs/using/table-bounds.md:11 says so for every such subscript, and the cases have `java wrong`. That is an older gap and does not hold this up.
