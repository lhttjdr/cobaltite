---
id: T1119
title: A record that redefines a shorter EXTERNAL record panics the interpreter
short: EXTERNAL 记录被更长的 REDEFINES 时崩溃
state: merged
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1065-t1105-joined
branch: t1065-t1105-joined
depends: []
claims: []
progress: 100
batch: 296
commits: [65bfe80e8]
---

## Brief

Crash on main: 01 X PIC X(6) EXTERNAL. 01 Y REDEFINES X PIC X(12). crates/cobaltite-interp/src/lib.rs:1763, "range end index 16 out of range". Read the pages first (may a level 01 REDEFINES be longer, and with EXTERNAL), then run, compiled and Java, with rows.

## Log

- 2026-12-29 12:22 stopped by the coordinator before any code. Read so far: HRLHLHPDF40K lets a level 01 redefinition be longer, and room for the longer one is reserved. Lowerer::external (crates/cobaltite-ir/src/lower.rs) takes the size from the item alone, not from its redefinitions. Not read yet: the EXTERNAL page, and X3.23-1985 on the size of a redefinition of an EXTERNAL record.
- 2026-12-29 12:34 written in the joined tree. HRLHLHPDF409, general rule 2: a redefinition longer than the EXTERNAL record is allowed, and then every program needs it. So for MF the record is as long as its longest redefinition (`size_of_external`, cobaltite-ir lower.rs). X3.23-1985 VI-38 (syntax rule 6), Enterprise COBOL 6.4 p. 226 and cobc 3.2 (measured) forbid it: refused there. Rows CALLS-659 to 663; guide status.md. Not compiled yet.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 12:19 → 2026-12-29 12:22 runtime-engineer (reading only)
- 2026-12-29 12:30 → 2026-12-29 12:36 runtime-engineer

## Result

- 2026-12-29 14:05 Committed as 65bfe80e8 on t1065-t1105-joined (base f8c6d4dc7), with T0921, T1065, T1075, T1078, T1080, T1099, T1105, T1106, T1119. Pool runs: cargo check without warnings; every named test and changed table green (file_cases, table_cases, call_cases, arithmetic_cases, compile, interp, java and rules whole once and then what was red, lint, three_ways for the changed programs). size_of_external: for MF the longest redefinition; the others refuse it. CALLS-659 to 663.

## Notes for others

## Review 1 (PASS)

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
