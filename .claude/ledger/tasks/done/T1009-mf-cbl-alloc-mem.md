---
id: T1009
title: Micro Focus - CBL_ALLOC_MEM and CBL_FREE_MEM
short: MF：内存分配库例程
state: merged
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: ../koopa-rs-t1009-alloc-mem
branch: t1009-alloc-mem
depends: [T0988]
claims: [library routines of cobaltite-interp, native, Java]
progress: 100
batch: 297
actual_min: 256
started: 2026-12-29 22:15
commits: [fe4fc3049, 507ad680f]
updated: 2026-12-30 05:28
---

## Brief

HRLHLHEXAM04 (EXIT PROGRAM RETURNING a pointer) needs CBL_ALLOC_MEM, which run and compiled do not have; Java also refuses its LINKAGE records. Pages of the call-by-name routines, flags, status, sizes; memory reached by SET ADDRESS OF; CBL_FREE_MEM; then see which other CBL_ routines the examples in ~/.cobaltite/patches/examples/micro-focus.tsv use and which of them are missing, as a list with estimates.

## Log
- 2026-12-30 PM: takes over K4: the order of the looks before a routine, in run, compiled and Java, is described here only (t1118/design-review-5.md, points 1, 3, 4, 5, 6).

- 2026-12-29 22:18 pm: step 1: case table, reviewed before the code.
- 2026-12-29 22:26 runtime-engineer: step 1 committed, fe4fc3049: 94 cases MLM-001 to 094, design page, evidence. progress 20: step 1 of table, code, tests, docs. Checked: precheck.py text, and ids and columns of the table by a script; the test design_cases not run (no machine). The binary of Dec 29 00:53 was used for `run` and `java` of small programs.
- 2026-12-29 22:58 runtime-engineer: step 2 written, **no Rust of it was ever compiled and no Rust test ran**. Review points and missing rows: 507ad680f (docs only). Code, tests, guide, compatibility tables: `~/.cobaltite/patches/batch297/t1009/code.patch` on 507ad680f, also uncommitted in the worktree. progress 70: what is left is compiling, the tests and what they show. Checked on this machine: precheck.py text; rustfmt reads each file; javac takes the runtime, and address reuse, joining and 157 with a full heap (-Xmx64m) work in a small Java program; `check` of the build of 2026-12-29 00:53 takes the syntax of 118 of the 125 case programs (the last seven were not tried with it).
  - Tomorrow, on a pool machine, in this order:
    1. `cargo check --locked --workspace --tests` (expect type errors), then `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified` (Unspecified.java was made by a script).
    2. `cargo test --locked --no-fail-fast -p cobaltite-runtime -- pointer memory`; `-p cobaltite-rules` (libraries, unspecified, docs_contents, manual_pages, design_cases).
    3. `COBALTITE_CASES=<ids of apps/cobaltite-cli/tests/library_memory_cases.txt> cargo test --locked --no-fail-fast -p cobaltite-cli --test library_routines --test library_routines_java` (native options have to be there: grep Skipped).
    4. `cargo test --locked --no-fail-fast -p cobaltite-java --test pointers --test objects`; `-p cobaltite-interp --test objects --test pointers`; `-p cobaltite-semantics`.
    5. The rest of `python3 tools/dev/tests-for.py main`, `results_of_run` of three_ways for `Changed-results`, `tools/dev/precheck.sh main`.
  - Expected values to look at first: mlm-003 (exit status 0 though RETURN-CODE of sub2 was 157), mlm-100 in Java (CBL_READ_FILE into memory which is not known), the name FIRST-NODE in the message of the guide.
  - `Meta::VERSION` is 48: another task of the batch can have the same number.
- 2026-12-29 23:16 runtime-engineer: review 2 corrected by reading, nothing compiled by cargo. (1) `Executed::only_written`: run and compiled skip those arguments (`only_written`, `check_known_given`, `cbl_library_only_writes`), MLM-105 (literal, item, after two failures: that last one also stopped in Java, corrected). (2) `can_allocate` searches the literals of the statements and EBCDIC names; `run` asks `can_arise` once, as compiled does, MLM-009-moved; a name made of parts is UCA072 at the CALL, MLM-106. (3) `Area.fill` without a copy; MLM-102 with -Xmx512m, which failed with the code of before (tried with javac and java). (4) INVOKE which can reach `malloc` sets the limit first, not the start of the run, as `startAgain` resets it, MLM-107. New cases for 024, 044, 060, 062, 076, 099, 100, 103; 104 GETMAIN in cics.rs; 091 to 093 in the graph test; 075, 080 name the tests there are.
  Expected result changed: MLM-093 (the links from before stay, as a CALL which fails keeps the address; `address` is told). Design text changed: order of freed addresses after joining, what is only written, names in literals. New rows 103 to 107.
  First to look at when it is compiled: MLM-093, MLM-103 and MLM-107 in Java, MLM-105-item.
- 2026-12-29 23:27 runtime-engineer: review 3, **design and rows only; the code is not changed for it**. One table of the bytes which each routine reads and writes: design/mf-library-memory.md, "The bytes which a routine uses" (30 routines, 7 of Pro*COBOL, 4 of unit tests; the input of T1017 was compared with the runtime: names count to their end and split reads only param-length, flag1 and split-buf-len, not the whole group). Rows MLM-108 to 119 (108 to 118 `defect`, 119 `no-test`), 010, 075, 080, 093 corrected; 075 is `no-test` until its case with 0, 1, 2 and CANCEL is there. Limit of Java: a static initializer of each class. `design-review4.patch` has the design alone, `code.patch` all. Checked: precheck.py text. For the code: the table, `library::known`, `CobolLibrary.known`, `Changed` with a start, `Area.part` for `text()`, cases for 075 and 108 to 119.
- 2026-12-29 23:31 runtime-engineer: review 4, **design and rows only, no code changed**. The table of read bytes is gone; each routine reads through one accessor (design/mf-library-memory.md, "The bytes which a routine uses"), the table of parameters keeps the count, its argument, whether it goes behind the item, and the address. Compared with the code: no routine has to write before it has read all. Three things the code needs with it: the interpreter's SQLLIB routines find the place of a later argument after the first was written (MLM-130); SQLLIB in run and compiled, and the unit test routines, read without a check of their own; `Changed` needs a start. Rows MLM-120 to 137 new, 119 rewritten. Checked: precheck.py text. `design-review5.patch` has the design alone.
- 2026-12-29 23:39 runtime-engineer: design corrected for review 5, docs only, nothing compiled. Page: accessor of Java, numbers BY VALUE, item after RETURNING, copies BY CONTENT, one order of read and write. Rows 110, 127, 130, 131, 134, 135 changed, 138 to 148 new. Diff of the design: `~/.cobaltite/patches/batch297/t1009/design-review6.patch`. For who writes the code: "For the implementer" below.
- 2026-12-29 23:46 runtime-engineer: design corrected for review 6, docs only. Who makes the third check (table), copies BY CONTENT in Java, row 146; the sentences about existing code read again at their places. Found by that: answers of `[[calls]]`, known only in the run, must keep the check also for a literal (row 150); the byte of the end belongs to what the accessor gives; UCA077 before UCA076; limits of LINKAGE in Java. Rows 149, 150 new. `design-review7.patch`.
- 2026-12-29 23:51 runtime-engineer: design corrected for review 7, docs only. Undefined bytes in 137, 139, 147, 149, 150 come from UCA052 or UCA059, which Java makes too; 131 and 132 need STICKY-LINKAGE in the suite (a suite is a called program in Java); 139 was not possible in any way (`cobaltite test` takes no --input). End of a name as the code has it, rows 151, 152. `design-review8.patch`.
- 2026-12-30 01:19 implementer (loop 2), since 00:43: first compile check clean. First run of the rows: run and compiled 10 of 265 cases different, Java 160; corrected in the code: what gets a value (`SET` of a pointer, `ALLOCATE`, `ACCEPT`) need not be known before and is known after; `INITIALIZE` leaves unknown `FILLER` unknown (run, compiled); Java: counter of `PERFORM TIMES`, copies among the numbers BY VALUE, a pointer given back by a program whose parameter is a `Cobol.Area`, `CobolLibrary` also for programs with files and for unit tests. Wrong cases corrected: MLM-007, 008, 012, 021, 025, 047, 081, 137, 164, 165. Tests added: MLM-075, 119, 134, 135, 136 named, the guide example HELD, EMPTIED. progress 90; the tests of tests-for.py run now.
- 2026-12-30 02:20 implementer (loop 2): done, state review. Found by the tests of tests-for.py and corrected: Java programs with files did not get `CobolLibrary` (javac failed); a test gave `malloc` a signed item. An earlier run of mine filled the quota of /tmp for a moment (01:21), other tasks can have lost output then.
- 2026-12-30 02:24 implementer: design review of the late rows, points 2, 3, 4, 6 corrected (words of MLM-081, 134; test of MLM-163 for the second program too; the "Now" columns of design/mf-library-memory.md removed, they told the state before the code). Tests: loop_around 1/1, library_reads 2/2, design_cases 5/5, manual_pages 3/3. Patches saved again, commit-message.txt written.
- 2026-12-30 03:21 implementer: code review of loop 2 corrected, all four points. ACCEPT gone through form by form (line, date, INDD, command line, environment, screen), each with a case under MLM-044. Found by it and corrected too: compiled programs looked at an item of the screen for its length (UCA072 with MS, where the field starts empty), and marked a whole receiver of XML GENERATE known (MLM-045). A field of the screen without MS shows what the item has, so it is UCA072 at the ACCEPT. Tests: rows (all library cases), compile, mf_indd, the suites of tests-for.py for cli, interp, Java, runtime, rules, semantics; three_ways for the named programs; results_of_run 41848 programs, 0 changed. The first run of these suites was before the correction for the screen and XML; after it the rows, compile, json, mf_indd and three_ways ran. One line more in differences.tsv (UCA053 position, a new program of the semantics test).

## Time

- 2026-12-29 22:15 → 2026-12-29 22:26 runtime-engineer (11 min, step 1, no machine)
- 2026-12-29 22:32 → 2026-12-29 22:58 runtime-engineer (26 min, step 2 without a machine)
- 2026-12-29 23:03 → 2026-12-29 23:16 runtime-engineer (13 min, corrections of review 2, no machine)
- 2026-12-29 23:21 → 2026-12-29 23:27 runtime-engineer
- 2026-12-29 23:28 → 2026-12-29 23:31 runtime-engineer
- 2026-12-29 23:33 → 2026-12-29 23:39 runtime-engineer (6 min, design for review 5)
- 2026-12-29 23:43 → 2026-12-29 23:46 runtime-engineer (3 min, design for review 6)
- 2026-12-29 23:49 → 2026-12-29 23:51 runtime-engineer (2 min, design for review 7)
- 2026-12-29 23:59 → 2026-12-30 00:31 implementer (loop 2, first author, 32 min; the end is the time of the last file it wrote)
- 2026-12-30 00:43 → 2026-12-30 02:20 implementer (loop 2, second author; 97 min, of it more than half waiting for the pool)
- 2026-12-30 02:23 → 2026-12-30 02:24 implementer (1 min, late rows)
- 2026-12-30 02:25 → 2026-12-30 03:21 implementer (56 min, corrections of the code review; most of it waiting for the pool)

## Result

Step 1 (table before the code): fe4fc3049 in t1009-alloc-mem. design/mf-library-memory.md, design/cases/mf-library-memory.tsv, docs/evidence/micro-focus.md#mf-alloc-mem.

- Nine new points, UCA069 to UCA077 (066 to 068 are used by T0886 and CHAIN; nothing registered yet). Only size 0 (069) and the frees (075, 076) are covered by the PM decision; the other six are new: reserved bits, shared over 64000, contents before a write, pointer after a failure, pointer below level 01, INITIAL program.
- Java: HRLHLHEXAM04 stays refused, as a called program with a LINKAGE record that gets an address is refused in crates/cobaltite-java/src/lib.rs ("each call of Micro Focus unlinks"). First programs run.
- To look at in the review: MLM-025 (level 01), 042 (contents), 068 (shared over CANCEL rests on the HP manual), 073 (HRLHLHPDF907 against HRLHLHPDF805).
- Found, not part of this: ALLOCATE without INITIALIZED gives zeros in the dialect MF (docs/dialects/compatibility/execution.md), but GUID-EE81BF4C (ED 11.0 ja) calls the contents undefined.

Step 2 (code, not built): design/mf-library-memory.md has the parts. New: crates/cobaltite-runtime/src/memory.rs, apps/cobaltite-cli/tests/library_memory_cases.txt (142 cases). UCA069 to UCA077 registered in calls.toml, Unspecified.java, inventory and docs.

- Rows without a test: MLM-002 and 051 (wait for T1017). MLM-075 and 104 are tested in run only. MLM-030 without its P64 part.
- MLM-063 cannot be reached: MFU_GET_FILE is refused.
- ALLOCATE without INITIALIZED stays with zeros (line in found.md): it would change programs which run today.
- The states `ok` in the table are what the tests are to show; none of them ran.

Loop 2 (code): `~/.cobaltite/patches/batch297/t1009/code-loop2.patch`, `design-loop2.patch`, both on 507ad680f, not committed; the worktree has the same.

- Tests, all in the pool: rows of the task (265 cases, run and compiled, Java) green; runtime, rules, semantics; the named suites of cli, interp, Java, graph, ir, parser; three_ways for the named programs; `results_of_run`: 41838 programs, 0 changed; `statements_of_pro_cobol` against Oracle. After corrections only what was red ran again. Not run: the whole workspace, golden, NIST.
- Rows: each has a test but MLM-002 and 051, which wait for T1017. MLM-104 is tested in run only.
- Design changed beside the columns: expected of MLM-081 (Java refuses EBCDIC data) with a line in "Known limits"; MLM-130 without the note on the old result; editions of two sources (MLM-080, 133). To be looked at in the review.
- Also changed, not named by the design: `INITIALIZE` leaves unknown `FILLER` unknown, and `SET` of a pointer and `ACCEPT` make their item known, also for a parameter with `rest = "unknown"` (docs/using/other-results.md, program EMPTIED).
- three_ways: three lines in not_yet.tsv (refused by run too), two in differences.tsv (position of UCA053 at STOP RUN, cause known before).

## For the implementer

Start: `code.patch` in `~/.cobaltite/patches/batch297/t1009/` on 507ad680f (also uncommitted in the worktree). No Rust of it was ever compiled. The target is design/mf-library-memory.md; the order of commands is in the log, 22:58.

**In the patch, stays:**
- rules: `Does::AllocMem`, `FreeMem`, `is_memory`, `Fault::Pointer`, `below_level_01`; UCA069 to 077 in `calls.toml` and `Unspecified.java`; `libraries.tsv` without the two.
- ir: `can_allocate` and what it needs in `library.rs`, `Argument::below_01`, `pointer_size`, `can_arise`.
- runtime: `memory.rs`; `pointer.rs` with origin, owner, freed addresses, limit.
- interpreter, native, llvm: `call_memory`, `memory_call`, `memory_outlives`; `Meta::VERSION` 48 (another task can have the same number).
- Java: `memory_call`, `allocate`, `free`, `leaves`, `Cobol.Addresses`, `notKnown`, `tracks_unknown`.
- semantics, graph; the docs in three languages; 142 cases in `library_memory_cases.txt`.

**In the patch, goes:**
- `Executed::only_written` (rules), `only_written` (interp `library.rs`, `lib.rs`), `cbl_library_only_writes` (native) with its branches in `check_known_given`, the argument `written` of `check_given` (Java): the design leaves out the arguments BY REFERENCE and BY CONTENT instead.
- `Cobol.Addresses.pointers(..)` before INVOKE (`java/src/objects.rs`), the size of a pointer given to `allocate`, and `limit = Long.MAX_VALUE` in `Addresses.startAgain`: a static initializer of each class sets the limit.

**Not in the patch, to write:**
- the accessor and `Changed` with a start (Rust and Java), all routines moved to it, `Arguments` with the names of the items;
- check of numbers BY VALUE for the unit test routines in Java; the new kind of `Check`, left out only where a routine is executed (table in the design; `cbl_library_only_writes` asks this in the run today and is the place to start from);
- the item after RETURNING found first (interpreter three times, Java three times; `held_returning` is private to `calls.rs`); `hasStorage` before the call line; the item in the block which is freed;
- copies BY CONTENT in Java with the ranges of EXEC SQL, for every `Cobol.Area` and without `has_sqlca`; places first in `oracle_put`;
- `count` and `address` in the table of parameters, the list `answered`, `reaches_behind`, `gives_address`;
- cases for MLM-075, 108 to 152 that have no test, and the two tests MLM-134 and 135; then the columns `run`, `compiled`, `java`, `test`, `state` of the rows;
- guide, en, zh and ja, table of earlier builds: `SQLNUL` and the others with an output as subscript (MLM-130), RETURNING whose subscript the routine changes (MLM-142); `Changed-results` in the commit for what `results_of_run` names.

## Notes for others

- T1017: `Executed::parameters` with `usage`, `bytes`, `count` (argument, start and size of the number, and whether it may go behind the item) and `address`; `reaches_behind(argument)` gives the argument of the number, also if its value is not known, and `gives_address(argument)`. SQLLIB and the unit test routines are in a second list (`answered`). In neither list means "not known".
- PM: `MQPUT`, `MQGET`, DL/I and OpenTP1 have the same defect (arguments known whole, BufferLength not looked at). It is a known limit of the design; a task of its own is proposed.

- 2026-12-29 07:22 manual-researcher: evidence is in commit c801085f7 in t0997-mf-research (worktree koopa-rs-t0997-mf-research), docs/evidence/micro-focus.md#mf-alloc-mem and #mf-refmod-beyond.
  Cases to pin:
  - HRLHLHEXAM04 (ED 11.0 ja, with link-size): "Contents of new area: Hello!" and 58 spaces (worked out, the page shows no output).
  - status 0 in RETURNING and in RETURN-CODE; 157 when there is no memory; 181 for bit 1 with bit 2 or 3 (prcblr of Server Express 2.0).
  - memory freed by CANCEL without bit 2, kept with bit 2; CBL_FREE_MEM by value.
  - not told: size 0; CBL_FREE_MEM of a null, freed or foreign pointer.
  - reference modification behind a LINKAGE item: with NOSSRANGE (default) and SSRANGE"1" the bytes at the address, inside the memory (HRLHLHCLANU045F005, HRCDRHCDIR6Q); with SSRANGE"2" and "3" an error (COBRT232); NOBOUND and NOCHECK do not matter for it (HRCDRHCDIR1H, HRCDRHCDIR8E); leaving the memory, or an item of WORKING-STORAGE: undefined.

### PM, 2026-12-29

Research accepted (c801085f7). Size 0 and the freeing of a null, freed or foreign pointer are registered points, refused by default. The rule on reference modification is T1017. The list of other missing CBL_ routines is still to be made.

### Library routines which Cobaltite does not have (manual-researcher, 2026-12-29 07:35)

None of the 229 CBL_ and PC_ routines below is executed: the crates have no CALL of one, only names for the detection of the dialect. Today, by the build of 2026-12-29 00:53 with `--dialect MF`, tried with CBL_TOUPPER, CBL_ALLOC_MEM and PC_PRINT_FILE, the others by reading:

- run is loud, but only when it reaches the CALL: `there is no program "CBL_TOUPPER"`, exit 3, after the output of the statements before it. The message does not say that it is a library routine which is not supported.
- **silent with ON EXCEPTION:** the program takes that branch and ends with exit 0.
- **silent in check, `check --for run,compile,java` and lint:** no finding, "complete": true.
- by number: `X"AF"` has function 1 for some keys, else a clear refusal. `X"E5"`, `X"91"` and `X"F4"` stop with "bytes X'E5' at offset 0 are no character of UTF-8", which misleads.
- compiled programs and Java were not tried.

136 routines whose page or a list with their purpose is in reference/:

| Routine | Page (Enterprise Developer 11.0) | Read in | Purpose |
| --- | --- | --- | --- |
| `CBL_ALLOC_DYN_MEM` | HRCLRHCALL1A | prcblr of server-express-2.0 | Allocates memory, and can tie it to the calling program. |
| `CBL_ALLOC_MEM` | HRCLRHCALL1B | prcblr of server-express-2.0 | Dynamically allocates memory. |
| `CBL_AND` | HRCLRHCALL1E | prcblr of server-express-2.0 | Does a logical AND between the bits of two data items. |
| `CBL_CFGREAD_DYNFH` | HRCLRHCALLAH | HRCLRHCALL0A of enterprise-developer-11.0-ja | Says whether the file handler reads the configuration of configurable custom file handlers again. |
| `CBL_CFGREAD_EXTFH` | HRCLRHCALL1G | HRCLRHCALL0A of enterprise-developer-11.0-ja | Makes the file handler read its configuration file again. |
| `CBL_CHANGE_DIR` | HRCLRHCALL1H | fhdire of server-express-2.0 | Changes the current directory. |
| `CBL_CHECK_FILE_EXIST` | HRCLRHCALL1I | fhdire of server-express-2.0 | Checks whether a file exists and returns details if it does. |
| `CBL_CLEAR_SCR` | HRCLRHCALL1J | uicblr of object-cobol-4.1 | Clears the whole screen to a specified character and attribute. |
| `CBL_CLOSE_FILE` | HRCLRHCALL1K | fhbyte of server-express-2.0 | Closes a file opened for byte-stream operations. |
| `CBL_CLOSE_VFILE` | HRCLRHCALL1L | prcblr of server-express-2.0 | Closes a heap. |
| `CBL_COPY_FILE` | HRCLRHCALL1M | fhdire of server-express-2.0 | Copies a file. |
| `CBL_CREATE_DIR` | HRCLRHCALL1N | fhdire of server-express-2.0 | Creates a subdirectory. |
| `CBL_CREATE_FILE` | HRCLRHCALL1O | fhbyte of server-express-2.0 | Creates a file for byte-stream operations. |
| `CBL_CULL_RUN_UNITS` | HRCLRHCALL1P | prcblr of server-express-2.0 | Clears any dead run-units. |
| `CBL_DEBUGBREAK` | HRCLRHCALL1Q | udcblr of server-express-4.0-sp2 (classic) | Lets a program start Animator. |
| `CBL_DELETE_DIR` | HRCLRHCALL1R | fhdire of server-express-2.0 | Deletes a directory. The directory is deleted only if it is empty. |
| `CBL_DELETE_FILE` | HRCLRHCALL1S | fhdire of server-express-2.0 | Deletes a file. |
| `CBL_DIR_SCAN_END` | HRCLRHCALL7H | HRCLRHCALL0A of enterprise-developer-11.0-ja | Ends the search. |
| `CBL_DIR_SCAN_READ` | HRCLRHCALL7I | HRCLRHCALL0A of enterprise-developer-11.0-ja | Finds the next entry of the search. |
| `CBL_DIR_SCAN_START` | HRCLRHCALL7G | HRCLRHCALL0A of enterprise-developer-11.0-ja | Begins a search for files or directories. |
| `CBL_EQ` | HRCLRHCALL1T | prcblr of server-express-2.0 | Does a logical EQUIVALENCE between the bits of two data items. |
| `CBL_ERROR_PROC` | HRCLRHCALL1U | prcblr of server-express-2.0 | Installs or removes an error procedure to be invoked automatically when a run-time system error occurs. |
| `CBL_EXEC_RUN_UNIT` | HRCLRHCALL21 | prcblr of server-express-2.0 | Creates an asynchronous run-unit. |
| `CBL_EXIT_PROC` | HRCLRHCALL22 | prcblr of server-express-2.0 | Installs or removes a closedown procedure to be invoked automatically when the application terminates. |
| `CBL_FFND_REPORT` | none | udcblr of server-express-4.0-sp2 (classic) | Lets a program start FaultFinder. |
| `CBL_FILENAME_CONVERT` | HRCLRHCALL23 | HRCLRHCALL0A of enterprise-developer-11.0-ja | Converts a file name between space-terminated and null-terminated. |
| `CBL_FILENAME_MAX_LENGTH` | HRCLRHCALL24 | HRCLRHCALL0A of enterprise-developer-11.0-ja | Gives the longest file name which the system can handle. |
| `CBL_FLUSH_FILE` | HRCLRHCALL25 | fhbyte of server-express-2.0 | Ensures all file buffers for a file are written to disk. This includes both run-time system buffers and operating system buffers. |
| `CBL_FREE_DYN_MEM` | HRCLRHCALL26 | prcblr of server-express-2.0 | Frees memory dynamically allocated by the CBL_ALLOC_DYN_MEM routine. |
| `CBL_FREE_MEM` | HRCLRHCALL27 | prcblr of server-express-2.0 | Frees dynamically allocated memory. |
| `CBL_FREE_RECORD_LOCK` | none | fhbyte of server-express-2.0 | Releases a record lock on a file. |
| `CBL_GET_CSR_POS` | HRCLRHCALL2B | uicblr of object-cobol-4.1 | Returns the cursor position. |
| `CBL_GET_CURRENT_DIR` | HRCLRHCALL2C | fhdire of server-express-2.0 | Returns the current directory. |
| `CBL_GET_KBD_STATUS` | HRCLRHCALL2E | uicblr of object-cobol-4.1 | Checks whether there is a character waiting to be read from the keyboard. |
| `CBL_GET_MOUSE_MASK` | HRCLRHCALL2F | uicblr of object-cobol-4.1 | Returns the mouse event mask. |
| `CBL_GET_MOUSE_POSITION` | HRCLRHCALL2G | uicblr of object-cobol-4.1 | Returns the screen position of the mouse pointer. |
| `CBL_GET_MOUSE_STATUS` | HRCLRHCALL2H | uicblr of object-cobol-4.1 | Finds out the number of events in the queue. |
| `CBL_GET_OS_INFO` | HRCLRHCALL2I | prcblr of server-express-2.0 | Returns information about the current operating system and environment. |
| `CBL_GET_PROGRAM_INFO` | HRCLRHCALL2J | prcblr of server-express-2.0 | Returns information for a named program, or a program in the current call stack. |
| `CBL_GET_RECORD_LOCK` | HRCLRHCALL2K | fhbyte of server-express-2.0 | Acquires a record lock on a file. |
| `CBL_GET_SCR_GRAPHICS` | HRCLRHCALL2L | HRCLRHCALL10 of visual-cobol-8.0-ja | Gives the codes of graphics characters, independent of the operating system. |
| `CBL_GET_SCR_LINE_DRAW` | HRCLRHCALL2M | HRCLRHCALL10 of visual-cobol-8.0-ja | Gives a table of the values for line-draw characters. |
| `CBL_GET_SCR_SIZE` | HRCLRHCALL2N | HRCLRHCALL10 of visual-cobol-8.0-ja | Gives information on the size of the screen. |
| `CBL_GET_SHMEM_PTR` | HRCLRHCALL2O | prconc of server-express-2.0 | Reads a named value. |
| `CBL_HIDE_MOUSE` | HRCLRHCALL2P | uicblr of object-cobol-4.1 | Makes the mouse pointer invisible. |
| `CBL_IMP` | HRCLRHCALL2Q | prcblr of server-express-2.0 | Does a logical IMPLIES between the bits of two data items. |
| `CBL_INIT_MOUSE` | HRCLRHCALL2R | uicblr of object-cobol-4.1 | Initializes mouse support. This routine must be called before other mouse routines can be called. |
| `CBL_JOIN_FILENAME` | HRCLRHCALL2S | fhdire of server-express-2.0 | Joins path, basename and extension to a file name. |
| `CBL_LOCATE_FILE` | HRCLRHCALL2T | fhdire of server-express-2.0 | Expands an environment variable in a file name; tells where OPEN INPUT would find the file. |
| `CBL_NLS_CLOSE_MSG_FILE` | HRCLRHCALL3A | prcblr of server-express-2.0 | Closes a National Language Support (NLS) message file. |
| `CBL_NLS_COMPARE` | HRCLRHCALL3B | prcblr of server-express-2.0 | Compares two strings. |
| `CBL_NLS_INFO` | HRCLRHCALL3C | prcblr of server-express-2.0 | Gets/sets national language information. |
| `CBL_NLS_OPEN_MSG_FILE` | HRCLRHCALL3D | prcblr of server-express-2.0 | Open a National Language Support (NLS) message catalog. |
| `CBL_NLS_READ_MSG` | HRCLRHCALL3E | prcblr of server-express-2.0 | Read a message from a National Language Support (NLS) message catalog. |
| `CBL_NOT` | HRCLRHCALL3F | prcblr of server-express-2.0 | Does a logical NOT on the bits of a data item. |
| `CBL_OPEN_FILE` | HRCLRHCALL3G | fhbyte of server-express-2.0 | Opens an existing file for byte-stream operations. |
| `CBL_OPEN_VFILE` | HRCLRHCALL3H | prcblr of server-express-2.0 | Opens a heap. |
| `CBL_OR` | HRCLRHCALL3I | prcblr of server-express-2.0 | Does a logical OR between the bits of two data items. |
| `CBL_PUT_SHMEM_PTR` | HRCLRHCALL3J | prconc of server-express-2.0 | Creates or updates a named value. |
| `CBL_READ_DIR` | none | fhdire of server-express-2.0 | Returns the current directory or path. |
| `CBL_READ_FILE` | HRCLRHCALL3K | fhbyte of server-express-2.0 | Reads bytes from a file. |
| `CBL_READ_KBD_CHAR` | HRCLRHCALL3L | uicblr of object-cobol-4.1 | Waits until a character is typed and then reads it with no echo. |
| `CBL_READ_MOUSE_EVENT` | HRCLRHCALL3M | uicblr of object-cobol-4.1 | Reads the mouse event queue and returns information about an event. |
| `CBL_READ_SCR_ATTRS` | HRCLRHCALL3N | uicblr of object-cobol-4.1 | Reads a string of attributes from the screen. |
| `CBL_READ_SCR_CHARS` | HRCLRHCALL3O | uicblr of object-cobol-4.1 | Reads a string of characters from the screen. |
| `CBL_READ_SCR_CHATTRS` | HRCLRHCALL3P | HRCLRHCALL10 of visual-cobol-8.0-ja | Reads a string of characters and their attributes from the screen. |
| `CBL_READ_VFILE` | HRCLRHCALL3Q | prcblr of server-express-2.0 | Reads bytes from a heap. |
| `CBL_RENAME_FILE` | HRCLRHCALL3R | fhdire of server-express-2.0 | Changes the name of a file. |
| `CBL_SCR_ALLOCATE_COLOR` | HRCLRHCALL3S | uiattr of server-express-4.0-sp2 | Gives the index in the system colormap for RGB values. |
| `CBL_SCR_ALLOCATE_VC_COLOR` | HRCLRHCALL3T | prmigr of object-cobol-4.1 | Store colors in the virtual colormap. |
| `CBL_SCR_CREATE_VC` | HRCLRHCALL3U | prmigr of object-cobol-4.1 | Create an alternative colormap. |
| `CBL_SCR_DESTROY_VC` | HRCLRHCALL3V | prmigr of object-cobol-4.1 | Reinstate the system colormap. |
| `CBL_SCR_GET_ATTRIBUTES` | HRCLRHCALL3X | uiattr of server-express-4.0-sp2 | Reads entries of the attribute table. |
| `CBL_SCR_GET_ATTR_INFO` | HRCLRHCALL3W | uiattr of server-express-4.0-sp2 | Gives information on the display and its colours. |
| `CBL_SCR_NAME_TO_RGB` | HRCLRHCALL3Y | uiattr of server-express-4.0-sp2 | Translates the name of a colour to RGB values. |
| `CBL_SCR_QUERY_COLORMAP` | HRCLRHCALL3Z | uiattr of server-express-4.0-sp2 | Gives the RGB values of colormap entries. |
| `CBL_SCR_SET_ATTRIBUTES` | HRCLRHCALL44 | uiattr of server-express-4.0-sp2 | Sets the characters and colours of COBOL attributes. |
| `CBL_SCR_SET_PC_ATTRIBUTES` | HRCLRHCALL45 | prcblr of server-express-2.0 | Sets up the current COBOL attribute table so as to emulate, as closely as possible, the IBM-PC attribute table. |
| `CBL_SET_CSR_POS` | HRCLRHCALL4A | uicblr of object-cobol-4.1 | Moves the cursor. |
| `CBL_SET_MOUSE_MASK` | HRCLRHCALL4B | uicblr of object-cobol-4.1 | Sets the mouse event mask. |
| `CBL_SET_MOUSE_POSITION` | none | uicblr of object-cobol-4.1 | Moves the mouse pointer. |
| `CBL_SHOW_MOUSE` | HRCLRHCALL4C | uicblr of object-cobol-4.1 | Makes the mouse pointer visible. |
| `CBL_SPLIT_FILENAME` | HRCLRHCALL4D | HRCLRHCALL0A of enterprise-developer-11.0-ja | Splits a file name into path, basename and extension. |
| `CBL_SUBSYSTEM` | HRCLRHCALL4E | prcblr of server-express-2.0 | Declares or deallocates subsystems. |
| `CBL_SWAP_SCR_CHATTRS` | HRCLRHCALL4F | uicblr of object-cobol-4.1 | Swaps a string of characters and their attributes with a string from the screen. |
| `CBL_TERM_MOUSE` | HRCLRHCALL4G | uicblr of object-cobol-4.1 | Terminates mouse support, releasing internal resources. |
| `CBL_TEST_RECORD_LOCK` | HRCLRHCALL4H | fhbyte of server-express-2.0 | Tests for an existing record lock on a file. |
| `CBL_THREAD_CREATE` | HRCLRHCALL4I | mtwrit of server-express-4.0-sp2 | Creates a thread. |
| `CBL_THREAD_DETACH` | HRCLRHCALL4K | mtwrit of server-express-4.0-sp2 | Detaches a thread handle. |
| `CBL_THREAD_EXIT` | HRCLRHCALL4L | mtwrit of server-express-4.0-sp2 | Ends the running thread. |
| `CBL_THREAD_IDDATA_ALLOC` | HRCLRHCALL4M | mtwrit of server-express-4.0-sp2 | Allocates identification data of a thread. |
| `CBL_THREAD_IDDATA_GET` | HRCLRHCALL4N | mtwrit of server-express-4.0-sp2 | Gives the identification data of a thread. |
| `CBL_THREAD_KILL` | HRCLRHCALL4O | mtwrit of server-express-4.0-sp2 | Ends another thread. |
| `CBL_THREAD_LIST_END` | HRCLRHCALL4P | mtwrit of server-express-4.0-sp2 | Ends the list of threads. |
| `CBL_THREAD_LIST_NEXT` | HRCLRHCALL4Q | mtwrit of server-express-4.0-sp2 | Gives the next thread of the list. |
| `CBL_THREAD_LIST_START` | HRCLRHCALL4R | mtwrit of server-express-4.0-sp2 | Begins a list of the known threads. |
| `CBL_THREAD_PROG_LOCK` | HRCLRHCALL4T | mtwrit of server-express-4.0-sp2 | Takes the lock of a program, for its first initialization. |
| `CBL_THREAD_PROG_UNLOCK` | HRCLRHCALL4U | mtwrit of server-express-4.0-sp2 | Gives the lock of a program back. |
| `CBL_THREAD_SELF` | HRCLRHCALL4W | mtwrit of server-express-4.0-sp2 | Gives the handle of the running thread. |
| `CBL_THREAD_WAIT` | HRCLRHCALL50 | mtwrit of server-express-4.0-sp2 | Waits for a thread. |
| `CBL_TOLOWER` | HRCLRHCALL52 | prcblr of server-express-2.0 | Converts a string of letters to lower case. |
| `CBL_TOUPPER` | HRCLRHCALL53 | prcblr of server-express-2.0 | Converts a string of letters to upper case. |
| `CBL_WRITE_FILE` | HRCLRHCALL57 | fhbyte of server-express-2.0 | Writes bytes to a file. |
| `CBL_WRITE_SCR_ATTRS` | HRCLRHCALL58 | uicblr of object-cobol-4.1 | Writes a string of attributes to the screen. |
| `CBL_WRITE_SCR_CHARS` | HRCLRHCALL59 | HRCLRHCALL10 of visual-cobol-8.0-ja | Writes a string of characters to the screen. |
| `CBL_WRITE_SCR_CHARS_ATTR` | HRCLRHCALL5A | uicblr of object-cobol-4.1 | Writes a string of characters to the screen, giving them all the same attribute. |
| `CBL_WRITE_SCR_CHATTRS` | HRCLRHCALL5B | HRCLRHCALL10 of visual-cobol-8.0-ja | Writes a string of characters and their attributes to the screen. |
| `CBL_WRITE_SCR_N_ATTR` | HRCLRHCALL5C | uicblr of object-cobol-4.1 | Writes a specified attribute to a string of positions on the screen. |
| `CBL_WRITE_SCR_N_CHAR` | HRCLRHCALL5D | uicblr of object-cobol-4.1 | Writes a specified character to a string of positions on the screen. |
| `CBL_WRITE_SCR_N_CHATTR` | HRCLRHCALL5E | uicblr of object-cobol-4.1 | Writes a specified character and attribute to a string of positions on the screen. |
| `CBL_WRITE_SCR_TTY` | HRCLRHCALL5F | uicblr of object-cobol-4.1 | Writes a string of characters to the screen starting at the current position and scrolling. |
| `CBL_WRITE_VFILE` | HRCLRHCALL5G | prcblr of server-express-2.0 | Writes bytes to a heap. |
| `CBL_XOR` | HRCLRHCALL5H | prcblr of server-express-2.0 | Does a logical XOR between the bits of two data items. |
| `CBL_YIELD_RUN_UNIT` | HRCLRHCALL5I | prcblr of server-express-2.0 | Yields the remainder of a run-unit's time-slice. |
| `PC_FIND_DRIVES` | HRCLRHCALL5Q | fhdire of object-cobol-4.1.20-unix | Returns all the valid drives on a PC. |
| `PC_GET_MOUSE_SHAPE` | none | uicblr of object-cobol-4.1 | Returns information about the shape of the mouse pointer. |
| `PC_PRINTER_CLOSE` | HRCLRHCALL5S | prcblr of object-cobol-4.1 | Closes a previously opened printer channel. |
| `PC_PRINTER_CONTROL` | HRCLRHCALL5T | prcblr of object-cobol-4.1 | Sends a print command to a printer. |
| `PC_PRINTER_FREE_BMP` | HRCLRHCALL5X | prcblr of object-cobol-4.1 | Frees a bitmap from memory, releasing its image and palette back to the operating system. |
| `PC_PRINTER_INFO` | HRCLRHCALL60 | prcblr of object-cobol-4.1 | Returns a native HDC, HPS, and other information that can be used to enhance the printing of a document by calling native graphics functions. |
| `PC_PRINTER_LOAD_BMP` | HRCLRHCALL61 | prcblr of object-cobol-4.1 | Loads a bitmap into memory ready for the PC_PRINTER_WRITE_BMP function. |
| `PC_PRINTER_OPEN` | HRCLRHCALL62 | prcblr of object-cobol-4.1 | Opens a printer channel, giving it a document title, and optionally displaying the dialog boxes for printer control, font selection, and. |
| `PC_PRINTER_SET_COLOR` | HRCLRHCALL64 | prcblr of object-cobol-4.1 | Sets the color on the printer. |
| `PC_PRINTER_SET_FONT` | HRCLRHCALL66 | prcblr of object-cobol-4.1 | Sets the font on the printer. |
| `PC_PRINTER_WRITE` | HRCLRHCALL67 | prcblr of object-cobol-4.1 | Writes a text string to the printer. |
| `PC_PRINTER_WRITE_BMP` | HRCLRHCALL68 | prcblr of object-cobol-4.1 | Write a loaded bitmap to a printer at a specified position with a given size. |
| `PC_PRINT_FILE` | HRCLRHCALL5R | prcblr of object-cobol-4.1 | Sends the specified file to the printer. |
| `PC_READ_DRIVE` | HRCLRHCALL69 | fhdire of object-cobol-4.1.20-unix | Returns the current default drive letter. |
| `PC_SET_DRIVE` | HRCLRHCALL6A | fhdire of object-cobol-4.1.20-unix | Sets the default drive letter. |
| `PC_SET_MOUSE_HIDE_AREA` | none | uicblr of object-cobol-4.1 | Defines an area ("collision area") where the mouse is to be invisible. |
| `PC_SET_MOUSE_SHAPE` | none | uicblr of object-cobol-4.1 | Sets the shape of the mouse pointer. |
| `PC_TEST_PRINTER` | none | prcblr of object-cobol-4.1 | Returns information about the status of a printer. |
| `PC_WIN_ABOUT` | none | system-reference-1-87 of cobol-for-unix-hp-mpeix-5.0 | Provides an "About" box for a Windows application. |
| `PC_WIN_HANDLE` | HRCLRHCALL76 | system-reference-1-87 of cobol-for-unix-hp-mpeix-5.0 | Returns the handle of the window used for screen I/O. |
| `PC_WIN_INIT` | HRCLRHCALL6C | system-reference-1-87 of cobol-for-unix-hp-mpeix-5.0 | Returns the four Windows startup values. |
| `PC_WIN_YIELD` | none | system-reference-1-87 of cobol-for-unix-hp-mpeix-5.0 | Processes all outstanding Windows messages that have been sent to an application that is running but does not yield to Windows. |

93 routines of which only the title is in reference/ (toc.tsv of Enterprise Developer 11.0), so the purpose is not given here: `CBL_ABORT_RUN_UNIT` (HRCLRHCALL19), `CBL_ALLOC_SHMEM` (HRCLRHCALL1C), `CBL_ALLOC_THREAD_MEM` (HRCLRHCALL1D), `CBL_CANCEL` (HRCLRHCALL78), `CBL_CANCEL_PROC` (HRCLRHCALL1F), `CBL_CODESET_SET_MAPPING` (GUID-42BAFA47-2659-45E4-B8D2-73824B73511E), `CBL_CREATE_CORE` (GUID-D692AA36-38BE-476A-A428-E460CCF092A7), `CBL_CREATE_STACKDUMP` (GUID-F665E85D-0FF2-4F9A-9576-2822AB51A6DC), `CBL_CTF_COMP_PROPERTY_GET` (HRCLRHCALL7R), `CBL_CTF_COMP_PROPERTY_SET` (HRCLRHCALL7S), `CBL_CTF_DEST` (HRCLRHCALL83), `CBL_CTF_EMITTER_PROPERTY_GET` (HRCLRHCALL7T), `CBL_CTF_EMITTER_PROPERTY_SET` (HRCLRHCALL7U), `CBL_CTF_LEVEL` (HRCLRHCALL7V), `CBL_CTF_TRACE` (HRCLRHCALL7W), `CBL_CTF_TRACER_GET` (HRCLRHCALL7X), `CBL_CTF_TRACER_LEVEL_GET` (HRCLRHCALL7Y), `CBL_CTF_TRACER_NOTIFY` (HRCLRHCALL7Z), `CBL_DEBUG_START` (HRCLRHCALL7E), `CBL_DEBUG_STOP` (HRCLRHCALL7F), `CBL_EVENT_CLEAR` (HRCLRHCALL1W), `CBL_EVENT_CLOSE` (HRCLRHCALL1X), `CBL_EVENT_OPEN_INTRA` (HRCLRHCALL1Y), `CBL_EVENT_POST` (HRCLRHCALL1Z), `CBL_EVENT_WAIT` (HRCLRHCALL20), `CBL_FREE_SHMEM` (HRCLRHCALL29), `CBL_FREE_THREAD_MEM` (HRCLRHCALL2A), `CBL_GET_ERROR_INFO` (GUID-32E1D4D0-8375-435A-9527-3B9FB5AFD93B), `CBL_GET_EXIT_INFO` (HRCLRHCALL2D), `CBL_MANAGED_SESSION_GET_USERDATA` (GUID-A9CF198B-0C1B-47C5-B9DA-AE447CC63E64), `CBL_MANAGED_SESSION_SET_USERDATA` (GUID-CB920D5F-D90A-4153-9981-F15ECE0A5E55), `CBL_MEM_STRATEGY` (HRCLRHCALL7N), `CBL_MEM_VALIDATE` (HRCLRHCALL7O), `CBL_MONITOR_BROWSE` (HRCLRHCALL2U), `CBL_MONITOR_BROWSE_TO_READ` (HRCLRHCALL2V), `CBL_MONITOR_BROWSE_TO_WRITE` (HRCLRHCALL2W), `CBL_MONITOR_CLOSE` (HRCLRHCALL2X), `CBL_MONITOR_OPEN_INTRA` (HRCLRHCALL2Y), `CBL_MONITOR_READ` (HRCLRHCALL2Z), `CBL_MONITOR_RELEASE` (HRCLRHCALL30), `CBL_MONITOR_UNBROWSE` (HRCLRHCALL31), `CBL_MONITOR_UNREAD` (HRCLRHCALL32), `CBL_MONITOR_UNWRITE` (HRCLRHCALL33), `CBL_MONITOR_WRITE` (HRCLRHCALL34), `CBL_MONITOR_WRITE_TO_BROWSE` (HRCLRHCALL35), `CBL_MUTEX_ACQUIRE` (HRCLRHCALL36), `CBL_MUTEX_CLOSE` (HRCLRHCALL37), `CBL_MUTEX_OPEN_INTRA` (HRCLRHCALL38), `CBL_MUTEX_RELEASE` (HRCLRHCALL39), `CBL_RUNTIME_ERROR` (GUID-82D0457D-27C6-4356-8977-62BDADB6FA9E), `CBL_SCR_RESTORE` (HRCLRHCALL40), `CBL_SCR_RESTORE_ATTRIBUTES` (HRCLRHCALL41), `CBL_SCR_SAVE` (HRCLRHCALL42), `CBL_SCR_SAVE_ATTRIBUTES` (HRCLRHCALL43), `CBL_SCR_SET_KEISEN_COLOR` (GUID-5CC17AE6-CE89-4E07-B69F-6D536B47CB42), `CBL_SEMAPHORE_ACQUIRE` (HRCLRHCALL46), `CBL_SEMAPHORE_CLOSE` (HRCLRHCALL47), `CBL_SEMAPHORE_OPEN_INTRA` (HRCLRHCALL48), `CBL_SEMAPHORE_RELEASE` (HRCLRHCALL49), `CBL_SRV_SERVICE_FLAGS_GET` (GUID-EED6B9D2-CFAA-4A93-A589-801C7C293D51), `CBL_SRV_SERVICE_FLAGS_SET` (GUID-0BDFDC65-DCD0-4973-AD46-CD0EAA73516E), `CBL_STRING_CONVERT` (GUID-7334059D-682F-4BC9-87F6-AD81F05A2B88), `CBL_THREAD_CREATE_P` (HRCLRHCALL4J), `CBL_THREAD_LOCK` (HRCLRHCALL4S), `CBL_THREAD_RESUME` (HRCLRHCALL4V), `CBL_THREAD_SLEEP` (HRCLRHCALL4X), `CBL_THREAD_SUSPEND` (HRCLRHCALL4Y), `CBL_THREAD_UNLOCK` (HRCLRHCALL4Z), `CBL_THREAD_YIELD` (HRCLRHCALL51), `CBL_TSTORE_CLOSE` (HRCLRHCALL54), `CBL_TSTORE_CREATE` (HRCLRHCALL55), `CBL_TSTORE_GET` (HRCLRHCALL56), `PC_ISAPI_GET_EXT` (HRCLRHCALL77), `PC_PRINTER_DEFAULT_FONT` (HRCLRHCALL5U), `PC_PRINTER_DEFAULT_NAME` (HRCLRHCALL5V), `PC_PRINTER_DEFAULT_PROPERTIES` (HRCLRHCALL5W), `PC_PRINTER_DRAW_RECTANGLE` (HRCLRHCALL87), `PC_PRINTER_ENUM_CLOSE` (GUID-A39634FA-9F5F-4E27-8CB8-8FFCA6CE42C1), `PC_PRINTER_ENUM_NEXT` (GUID-96E0813D-5CAD-4F26-8984-A1D82B5E8A59), `PC_PRINTER_ENUM_START` (GUID-ED14EC08-66AD-41D6-A8A8-542932C470ED), `PC_PRINTER_GET_BMP_INFO` (HRCLRHCALL89), `PC_PRINTER_GET_COLOR` (HRCLRHCALL5Y), `PC_PRINTER_GET_FONT` (HRCLRHCALL5Z), `PC_PRINTER_INFO_DOTNET` (GUID-D1483EF3-D18A-454E-BC18-BD2343F88E4E), `PC_PRINTER_LINE_FROM_TO` (HRCLRHCALL86), `PC_PRINTER_REDIRECTION_PROC` (HRCLRHCALL63), `PC_PRINTER_SET_BACKGROUND_MIX_MODE` (HRCLRHCALL88), `PC_PRINTER_SET_DEFAULT` (HRCLRHCALL65), `PC_PRINTER_SET_PEN` (HRCLRHCALL84), `PC_PRINTER_SET_POSITION` (HRCLRHCALL85), `PC_WIN_CHAR_TO_OEM` (HRCLRHCALL6B), `PC_WIN_OEM_TO_CHAR` (HRCLRHCALL6D), `PC_WIN_SET_CHARSET` (HRCLRHCALL7P).

By number (uicblr, prcblr, fhdire of Object COBOL 4.1 and 4.1.20): X"84" to X"88" and X"94" to X"97" DOS interrupt, memory and ports; X"91" functions 46 to 49, 52, 53, 69 null and tab insertion, record terminators, scan of a directory; X"A7" functions 16, 17, 18, 25 user attribute, cursor type, console I/O, screen type; X"AF" functions 1, 18, 22, 26 Adis, display character, alarm, get character; X"B0" functions 0, 2, 4 function-key table, shift keys, keyboard interrupts; X"E5" bell; X"F4", X"F5" pack and unpack bytes.

The examples in ~/.cobaltite/patches/examples/micro-focus.tsv name CBL_TOLOWER and CBL_TOUPPER (UOO037).

### PM, 2026-12-29

The list of the missing routines is done: T1020 (told, not silent), T1021 to T1023 (the common ones). This task keeps CBL_ALLOC_MEM and CBL_FREE_MEM and comes after T1020.
- 2026-12-29 22:31 pm: table in review. Decided: the Java refusal of called programs whose LINKAGE record gets an address is a task of its own.

## Review 1 (PASS)

T1009 case table fe4fc3049: **GO WITH CHANGES** (points 1 to 6 before the code). I read the pages. Nothing was built; I ran two small ALLOCATE programs with target/debug/cobaltite of Dec 29 00:53.

**Must change**
1. MLM-034 cannot pass as designed. "An address is never given twice" uses up 4-byte addresses after 4 GiB in total. ALLOCATE/FREE of 1 MiB, 5000 times, dialect MF without a platform, ends today with "there are no more addresses for P". 100000 times 1 MiB is 97 GiB, and a valid long-running loop stops the same way. Decide on reuse of freed addresses (then MLM-058, 060, 072 change) or state the limit; have rows for 4 and 8 bytes.
2. MLM-031 has the wrong limit. Each block counts as the next power of two (`room_for`, runtime `pointer.rs`): three blocks of 300,000,000 bytes give NULL at the third, though they are under 1 GiB together. Count real bytes, or write the real limit in row and design.
3. MLM-025: the source is wrong. HP does ask ("Must be an 01-level data item", On Exit, system-reference-1-82), and so does Object COBOL 4.1 (prconc 14.3.2). Only prcblr of SE 2.0 is silent (I did not read the Japanese one of SE 4.0 SP2). Correct the row, the design ("older chapters do not ask") and the evidence.
4. MLM-039: "no page tells it" is wrong. Bit 1 is "fixed": "no effect on UNIX, OS/2 or Windows" (HP), "DOS only" (prconc 4.1). Later pages only say "Must be set to zero". The point can stay, but source and message must say this; `unguaranteed` then rests on a page.
5. MLM-073: add CBL_FREE_MEM by the caller after the INITIAL program ended (is that the "next use", UCA077, or status 0?), and GOBACK beside EXIT PROGRAM.
6. MLM-055 in Java: the called program puts a LINKAGE record on the pointer, which MLM-079 refuses. The row must say so. Check 065 to 074 for the same.

**The four questions**
- 025: a point is right. ED 7.0, VC 12.0, SE 5.1, OC 4.1 and HP demand level 01; none tells what happens else. I found no page or example with a lower one: HRLHLHEXAM04, base.cbl and persist.cbl all have 01. It will stop real programs (`03 next-ptr`), so message and guide need the way out: allocate into an 01, then SET.
- 042: supported ("not initialized to any value") and in line with unknown-contents.md. Keep it.
- 068: right, and better supported than cited: prconc of Object COBOL 4.1 also has shared memory "owned by the COBOL run-unit". Cite it.
- 073: a point is right. HRLHLHPDF805 has the program canceled; "does not free any memory" (HRLHLHPDF907) may mean only the program's own memory (last rule of 805). That favours "freed", but no page says it.

**Missing rows**
- NODYNAM: CANCEL is ignored (HRCDRHCDIR8O), so the memory stays. A table (OCCURS) on the memory with a subscript, inside and over the end.
- UCA072: WRITE, or CBL_WRITE_FILE, of a record whose FILLER is not filled; CBL_READ_FILE into the memory, also a short read.
- `ADDRESS OF` a WORKING-STORAGE item, or one below 01, for CBL_ALLOC_MEM: as BY CONTENT (HRLHLHPDF804), so the address is lost. Look-alike of 026.
- MLM-037: several shared blocks together over the limit; the sister page HRCLRHCALL1C speaks of the "maximum total size".

**Doubt:** Java takes `char[]`, 2 GB for 1 GiB: is a full heap 157 or a crash? **For cases.md:** "Addresses or numbers never used again: how many until they run out, with 4 bytes, in a loop which frees?"
- 2026-12-29 22:59 pm: a trial join on refs/join297/3 has 8 conflicts (Cobol.java storage(), java unknown.rs known_text with text_if_there of T1118, lists): the author joins after the review.

## Review 2 (RETURN)

T1009 code, first review by reading only (uncommitted on 507ad680f; nothing compiled or run): **RETURN**. Table points 1 to 6 are met in code and design, except as named below.

**Confirmed by reading**
1. `interp/src/lib.rs:1190` and `llvm/src/emit.rs:3731`: all arguments must be known before `library_call`, also those which the routine only writes. Java skips these (`calls.rs`, `written`); run and compiled do not. So these stop:
   - a second CBL_ALLOC_MEM with the same pointer after 157 or 181 (smaller size, try again), if it was not NULL before;
   - CBL_READ_FILE into new memory.
   Your cases mlm-008 (third CALL) and mlm-100 should be red in both.
2. `ir/src/library.rs:45` (`can_allocate`): `MOVE "CBL_ALLOC_MEM" TO NM. CALL NM` is refused at the CALL with UCA072, after earlier output. `has_text` looks only at the initial storage, and the literal of a MOVE is not there (seen with `cobaltite ir`). A usual, valid CALL. Search the literals of the operations too, or follow whenever a Micro Focus program calls by an item. Only VALUE is tested (mlm-009-item).
3. `CobolLibrary.allocate` with `Cobol.notKnown` (`Cobol.java`, after `unknownChar`): `String.repeat` makes a second copy outside the `catch (OutOfMemoryError)`. A heap with room for the array only crashes instead of giving 157; exactly 1 GiB always does (UTF-16 length limit of `repeat`). Use `Arrays.fill` on the array. MLM-102 tests only a failing first array.
4. `Cobol.java:14418` (`malloc`): `Addresses.allocate` without the pointer size, so `limit` stays unset if no ALLOCATE or CBL_ALLOC_MEM ran before. A `malloc`/`dealloc` loop with 4 bytes ends in Java after 4 GiB, but goes on in run and compiled. Set the limit at the start of the run.

**Rows marked `ok` or `unsettled` which claim more than their tests**
- MLM-044: READ INTO, ACCEPT, FETCH. MLM-099: WRITE, and the filled record. MLM-100: the short read at the end of the file. MLM-060: freed by CANCEL. MLM-061: GETMAIN. MLM-024: a pointer in LINKAGE. Add the cases or split the rows.
- MLM-062: compiled and Java are only `read`, though both have new code for it.
- MLM-075, 076, 080, 091 to 093: no test, and neither table nor design gives a reason. 076 is still `defect`.

**Docs**
- Guide (en, zh, ja), "Each use of memory which is gone stops the run": not so with 4-byte addresses once they are given again. Say it there, as execution.md does.
- The guide does say who is affected (unreached branch, ALLOCATE loop, sizes), with an example; zh and ja match.

**Small**
- After `join_gone` the order is by address, so "the one gone longest ago first" no longer holds (`pointer.rs`, design, execution.md).
- `interp/src/library.rs`: `can_allocate` runs at each CALL, and searches all storage for a name in an item. Compute it once.
- `CobolLibrary.java`: the new code stands between `point` and its comment.

**No fault found in:** a block in use is never given again; FREE and `dealloc` by origin; CANCEL, contained and INITIAL programs in all three ways; ON EXCEPTION; RETURNING; refusals of a literal CALL before output; UCA069 to 077 at the default, and at `unguaranteed` where the point has it (076 has none).
**Next:** correct 1 to 4 with a case each, compile, then send commit and counts. **For cases.md:** "A new kind of unknown bytes: does each CALL which only writes an argument accept them?"

## Review 3 (RETURN)

T1009, second review, by reading only (worktree on 507ad680f; I compared code.patch only in its first lines). I compiled and ran nothing.

**(1) Design and rows: RETURN**
1. **MLM-093: the result can stay, but the reason and the source are wrong.** HRLHLHPDF804 (ED 2.1 en) says only that `ADDRESS OF` passes a pointer item set from the record, and that a WORKING-STORAGE item or one below 01/77 is passed as a copy. It does not say what the address is after a status that is not 0. The row ("it has the address from before") and design "Known limits" ("as it keeps its address when the status is not 0") contradict UCA073 and MLM-033, which say no page tells it. Write `ours:`: the old links stay because the graph may not drop a possible one, and `address` is told as unknown.
2. **Design "Known limits", "In Java the whole buffer ... has to be known, not only the bytes which it writes", is wrong.** Run and compiled do the same (see (2) 1). A row is missing: a 64-byte record with 4 bytes filled, then `CBL_WRITE_FILE` with byte-count 4. MLM-099 only has too few bytes filled, or all of them.
3. **MLM-075 claims more than its test.** `run_time_configuration` sets only `default_cancel_mode=0` and has no CANCEL of a program with memory. The row says 0, 1 and 2 and "free it", with run `yes`. Add the case or narrow the row.
4. **"Holds for all storage which has an address" is not true of Java** (see (2) 2).

In order: MLM-103 to 107 (104 is honestly `read` for compiled and Java); the order of freed addresses, the same in design, execution.md, Rust and Java; "only writes need not be known"; names in literals. No row says "not looked at". Doubt: MLM-010 and 080 are refused before the run but have check `n/a`; say whether check tells them.

**(2) Code: RETURN**
1. **High, missed before. A valid program is refused in all three ways.** `interp/src/lib.rs:1191-1196`, `llvm/src/emit/library.rs:29` (`check_known_given`) and Java `check_given` check the whole item of each argument that is read. Allocate 64 bytes, `MOVE "abcd" TO a(1:4)`, `CBL_WRITE_FILE` with byte-count 4 and buffer `a`: it stops with UCA072, though all four bytes to write are known. HRCLRHCALL57: byte-count is "the number of bytes to write". Filling the start of a large buffer is usual. The routines with a length (CBL_TOUPPER, CBL_AND and the like) go through the same check. Check only the bytes that byte-count or length names, with a case for each way.
2. **Medium. Defect 4 is corrected for `malloc` only.** Java sets `Addresses.limit` only in ALLOCATE, CBL_ALLOC_MEM and before an INVOKE (`java/src/objects.rs:502`). Run and compiled set it from the start. With 4-byte pointers and none of these three, a loop that calls a program which takes `ADDRESS OF` its LOCAL-STORAGE, or CANCELs one which takes that of its storage, goes on in run and compiled. In Java it ends after 4 GiB with "there are no more addresses" (about 4100 calls with 1 MiB). Set the limit where Java first gives an address too, or state the limit in design and guide.

**Your four defects and your own finds**
- Defect 1 (arguments only written): corrected in run and compiled. Answers of `[[calls]]` still have all arguments checked. mlm-008, 100 and 105 cover it.
- Defect 2 (`MOVE` of the name): corrected for MOVE, STRING, UNSTRING, REPLACE, INITIALIZE and ALLOCATE. SET of a condition-name becomes a MOVE, as far as I read it. `can_arise` is asked once.
- Defect 3 (second copy in Java): corrected; `Area.fill` makes none, and the -Xmx512m run tests it.
- Defect 4: `malloc` corrected, mlm-107 covers it; the rest is point 2.
- Second failed CALL in Java: right (`unknownWhy(...) == null` before `leaves`), mlm-105-twice.
- Limit before each INVOKE: right, as `startAgain` resets it; a method name in an item is covered too.

**Rows without a test:** 024, 044, 060, 062, 076, 099, 100, 103 and 104 now have cases that fit them; 091 to 093 are in the graph test. Only 002 and 051 have none, with the reason (T1017) in the task file. 075 is above.
**Guide:** en, zh and ja agree, and all three now say when a freed address can be valid again.
**Next:** correct both, compile, run the table, then send the commit with counts. **For cases.md:** "A CALL with a length: are only the bytes it names checked, or the whole item?"

## Cause of the returns (pm, 2026-12-29 23:21)

What each library routine does with its arguments is known in pieces (written only, in one list; lengths nowhere). T1017 meets the same gap in lint. Decided: ONE table in the code, per routine and argument: read, written, whose length is in which argument, address given out. T1009 builds it and uses it for the check of known bytes in run, compiled and Java (from one source); T1017 uses it for lint and graph and comes after T1009 in the join.
The Java limit: set where Java first gives any address, not at single statements.

## Review 4 (RETURN)

T1009, design and rows only (design/mf-library-memory.md, mf-library-memory.tsv in the worktree; read against the ED 7.0 pages and the runtime code, nothing run): **RETURN**. All points of my last review are met; the new table of bytes has one hole and is too wide in three places.

**Must change**
1. **`ByFlag` does not know quotation marks, so unknown bytes are used without a word.** Without the flag it ends at "a space". CBL_LOCATE_FILE takes names with spaces "in double quotation marks" (HRCLRHCALL2T), CBL_SPLIT_FILENAME "a quoted name, possibly containing embedded spaces" (HRCLRHCALL4D), and `text()` reads them with `name_of`.
   - Case: `"/a b/c.d"` in memory, known only up to the first space. The span ends there, the check passes, and split reads on into unknown bytes. With all known, the caller of MLM-119 refuses a right read.
   - Without the flag, split and locate need the end of a name outside quotation marks. x"00" is no end for them: it is UCA061. Only the parts of join end at a plain space.
   - Row: a quoted name with a space, in split and in locate; whole, and cut after the first space.
2. **CBL_READ_FILE with flags 128 needs too much.** The table reads file-offset (2) and byte-count (3) always. With 128, file-offset is where the size is returned (HRCLRHCALL3K), and `numbers()` uses neither for the result. A control block in new memory with only handle and flags filled would stop with UCA072. Read 2 and 3 only without 128 (`when` can say it), or write `ours:` why not. Row for it; MLB-042 (file-offset read) then changes too.
3. **CBL_JOIN_FILENAME needs too much, twice** (HRCLRHCALL2S):
   - flag2 "is ignored" if flag1 bit 1 is 1: read byte 4 only without that bit.
   - A part of length 0 has no bytes, and `part()` does not use its offset then. The table still reads all of bytes 1 to 16, so a join without a path stops if its offset is not filled. `when` tests a flag and cannot say "length not 0": the form needs it.
   - MLM-113 fills all fields of On Entry and does not see either. Add both.
4. **Lines of the table without a row or test.** MLM-119 is a test of the Rust runtime.
   - SQLGLM, SQLGLS, SQLNUL, SQLPRC, SQLPR2, SQLROWIDGET and the four MFU routines are executed in the interpreter, not there (`interp/src/sql.rs`, `testing.rs`), and Java has its own code. Only SQLADR has a row.
   - Add at least: SQLGLM with MSG-TEXT and MSG-LENGTH in unfilled memory (usual, stops today); SQLNUL or SQLPRC with outputs not filled; MFU_ASSERT_FAIL with a filled start and its length, MFU_ASSERT_FAIL_Z with x"00" and the rest unknown.
   - Say how the lines are held in Java: nothing in MLM-119 shows that Java reads no other byte.
   - Outputs into unfilled memory have no row for file-handle, file-details, CBL_READ_DIR, CBL_GET_CURRENT_DIR and X"F5". One row for all is enough.

**Samples that are right:** length of the text and logic routines, to the end of the storage; CBL_WRITE_FILE, and `Item` for its buffer (more is UCA055, which no level accepts); X"F4"/X"F5"; names of the other file routines, also one which fills its item; the bytes of the split group, On Entry and On Exit; path-flag of locate only with user-mode 2; SQLADR; ALLOC and FREE. Numbers first, then the spans, is right.

**Rows**
- 093, 075 (`no-test`), 010, 080: in order. I did not run `check --for` for 010 and 080.
- 108 to 111, 115 to 118: expected results are right and follow from the pages or are marked `ours`. 112 and 114 are right; they lack the quoted name of point 1.

**Java limit at class load:** right in principle: the main class sets the run-wide size before any statement, `startAgain` keeps it, and MLM-117 and 118 test it.

**T1141** (MQI, DL/I, OpenTP1) is a stated limit and not counted.

**For cases.md:** "A table of read bytes: for each flag and each length 0, which fields does the routine then not use? Does the end of a name know quotation marks?"

## Cause of the second return (pm, 2026-12-29 23:28)

A table that repeats what each routine reads is a second description of the routine, and goes wrong at each flag. Preferred: the check stands where the routine reads. Every routine reads its arguments through one accessor (Rust runtime for run and compiled; its counterpart in Java), which refuses unknown bytes (UCA072) at exactly the bytes asked for; a routine reads everything it needs before it changes anything. Then no hole and nothing too wide is possible. The table keeps only what must be known WITHOUT a run, for lint and graph (T1017): length in which argument, may it go behind the item, address given out.
If the code speaks against it (a routine that must write before it has read all), the author says where.

## Review 5 (RETURN)

T1009, design of the accessor and rows MLM-119 to 137 (read against the code and pages, nothing run): **RETURN**. The approach is right and settles all of my last review; the Java side as written does not hold.

**Must change**
1. **Java: `Area.part(from, count).text()` refuses neither memory of CBL_ALLOC_MEM nor undefined bytes.** The design rests on "`Area.text()` refuses unknown characters itself".
   - `Cobol.java:6044` calls `checkUnknown`, which knows only the list of ranges of the description. The memory has characters of `unknownChar` (`notKnown`, `Area.fill`); `text()` returns them as they are, and `bytes()` in ISO 8859-1 makes "?" of each. Undefined bytes (UCA052, MLM-137) are asked by `Cobol.used`, not by `text()`.
   - So without `check_given`, CBL_WRITE_FILE would write "????" with status 0. "A read which is too wide stops" is false too.
   - The accessor has to do what `m.bytes` of `CobolSql` does (line 1703): `unknownWhy`, `Cobol.used`, then the text. Correct the sentence as well.
2. **Numbers BY VALUE in Java have no accessor.** `length_of_library` (`java/src/library.rs:301`) and `java/src/unit.rs` read them in the translated code, which only `check_given` protects today, and MLM-135 looks at the runtime classes only.
   - This concerns length, name-length, mem-size, flags, the pointer of CBL_FREE_MEM and the length of MFU_ASSERT_FAIL. In compiled programs `cbl_unit_fail` reads its length unchecked too.
   - Say who checks them. MLM-110 has only "a length": add mem-size or flags, the pointer of CBL_FREE_MEM, and the length in MLM-131, each not filled.
3. **A stop with a half-done effect is possible: the item of RETURNING.** `byte_file_done` of the interpreter finds its place after `byte_files::execute`. CBL_CREATE_FILE or CBL_DELETE_FILE with `RETURNING RC(I)`, I out of range: the file is made or removed, then the run stops. Compiled programs find the place before the CALL (`llvm/src/emit/library.rs`). "The places of all arguments" must include RETURNING, in all routines. Row: the file is untouched, in all three ways.
4. **MLM-134 would miss the paths which fail.** Its list has flags and lengths 0 only. With a handle which is not open and a buffer not filled, Rust `write()` reads the buffer first (UCA072), but Java returns the status of the wrong mode first (`CobolByteFiles.write`), and also asks UCA054 before it reads. State one order (Rust's: read, then look at the handle) and put in the list: handle not open, wrong mode, offset behind the end. Java also reads offset and count twice; equal lists need one read each.

**Your questions**
- **All read before a change:** yes, for the arguments. Checked: split, join, locate, read, write, open, copy, rename, text and logic, SQLNUL, SQLPRC, SQLGLM, SQLGLS, SQLROWIDGET, MFU. "Comes back as a list" is true only in Rust; Java puts directly, but after its last read, which is enough.
- **Bypass in Rust:** not in the library routines, they get places and no memory. SQLLIB and MFU are written twice (interpreter and `native/src/sql.rs`, `unit.rs`, on raw bytes). MLM-134 has compiled `n/a` and cannot see these; only the cases 127 to 132 do. They lack SQLGLS with STMLEN not filled (127), and the length in 131.
- **Bypass in Java:** MLM-135 must name its classes, `CobolSql` (its SQLLIB part) and `CobolUnit` included. `rawBytes` there is used for the size only: allow it by name.
- **MLM-130:** the order is `ours`; 11-15 does not tell it. It is well supported: CALLS-161 has it for GIVING from ANSI X3.23-1985 IV-18, CALLS-450 for arguments. Cite these. `run` changes its result, so the guide needs a line on it.

**In order:** flags 128, join with length 0 and with flag2, the end of a quoted name, order of split and locate; what remains of the table, for lint and graph (`Item` and `Storage` match the refusals); MLM-119 to 129, 132, 133, 136, 137, but for the additions above.

**For cases.md:** "A check moved into the reading function: does that function refuse every kind of mark (range, character, undefined), and who reads the numbers BY VALUE and finds the item of RETURNING?"

Cause of the third return (pm): the design rested on a sentence about `Area.text()` which was not checked in the code. Roles from now: this agent stays the designer; the code is written by another.

## Review 6 (RETURN)

T1009 design, review 6 (design and rows only, by reading; nothing built or run): **RETURN**, for one false sentence that leads to wrong code. Point 2 is a gap the implementer would have to guess; point 3 is one cell.

**1. "Java refuses such a CALL before the run" is false** (end of "The order of every routine", "For a name in an item").
- What Java does: `call_by_item` (crates/cobaltite-java/src/calls.rs:1118-1268) makes a `switch` at the CALL. It calls the user's programs and entry points, and only `default` ends the run. Row MLM-106, the cases mlm-009-moved and mlm-106 (output `start`) and "Known limits" say the same.
- Why it matters: Java also makes the undefined-bytes check before such a CALL (java/src/undefined.rs:225-230 and 290-296, through `undefined::end_uses`). That function is `checks::defined(..)`, which keeps only `Check::Defined` (ir/src/checks.rs:35-37; ir/src/undefined.rs:906).
- Failure: if the arguments become a third value of `Check` and Java is told it needs nothing, `CALL NM USING BUF` with undefined bytes in BUF reaches a user's program without a word. Today the run ends there.
- Needed: Java makes the third check too. It can do so always, because no routine of the library runs there by a name in an item. Add a row for a user's program called by a name in an item with an undefined argument, in all three ways.

**2. Copies BY CONTENT: "as a CALL of a program has them" points to a helper that does not fit MLM-146.**
- That CALL uses `take_not_known` (java/src/calls.rs:1645, java/src/unknown.rs:246-254). It gives `None` unless the item is in a record of `has_sqlca` (java/src/sharing.rs:578). So for a host variable `text()` would still end the run, also with byte-count within what is known.
- Needed: say that the runtime calls (`Cobol.takeNotKnown`, `to`, `back`; Cobol.java:5194ff) are written for every item that is a `Cobol.Area`, without that condition. MLM-146 should name a host variable.

**3. MLM-146 has state `no-test`, but it is `defect`.** Byte-count within the known part is refused today: whole-argument check at interp/src/lib.rs:1191-1196, `check_given` at java/src/calls.rs:724-754. design/README.md:39 calls valid code that is refused a defect.

**Points of review 5: all met.** Accessor in Java, numbers BY VALUE, item after RETURNING (140-142), one order of read and write (143, 144), sources of 130 and classes of 135. The guide lines for 130 and 142 are in "For the implementer".

**MLM-148: refusing is right.** HRCLRHCALL27 (ED 7.0 en) has "On Exit: None" and nothing on this case. HRCLRHCALL18 says the status "is left in the data item specified in the RETURNING clause", and that item would be gone. "Ours" is honest, and no point of its own is needed, as with other uses of freed memory (MLM-058). Comparing before `give_back` works: `frees` decides first and changes nothing (runtime/src/memory.rs:89-99; interp/src/library.rs:96-98).

**Other sentences about existing code, proven:**
- The unit test branch does not call `check_given`: java/src/calls.rs:657-661; its only callers are 652 and 768.
- `Check` has two values: ir/src/checks.rs:27-32.
- `check_have_storage` leaves out parameters: java/src/pointers.rs:181. `hasStorage`: Cobol.java:6747. `size()` is only a field: Cobol.java:5778.
- `held_returning` exists and is private: java/src/calls.rs:2254.
- Undefined bytes do not go with a MOVE where there is a CALL: `carries_marks` needs `end_is_followed` or `end_forgotten`, and neither has `End::Call` (ir/src/undefined.rs:333-345, 822-829). So MLM-147 is right.
- UCA040 for SQLLIB and unit test routines: interp/src/sql.rs:247, testing.rs:105; java/src/calls.rs:664, unit.rs:28; llvm/src/emit/sql.rs:176, unit.rs:64.

Not checked: whether `Cobol.hasStorage` gives the right message for a parameter that was not passed (MLM-141); its test has to show it.

## Review 7 (RETURN)

T1009 design, review 7 (by reading; nothing built or run): **RETURN**, for two points. All else that changed passes.

**1. MLM-137, 147 and 149 cannot run in Java as written.** (149 is new; 137 and 147 I missed before.)
- They get undefined bytes from `ACCEPT` of an environment variable. Java refuses that statement when it translates: java/src/statements.rs:497, java/src/undefined.rs:246-247. docs/translation/java.md:979 says so, and a test in java/tests/pointers.rs:457-469 pins it for MF.
- The Java column says `read`, so the coder would get a refusal of the whole program. MLM-149 would then not test the Java `switch`, for which it was written.
- Needed: another source of undefined bytes, at least for Java. The buffer after `CBL_READ_FILE` with flags 128 (`UCA052`) fits: Java follows it (java/src/undefined.rs:34-36; ir/src/undefined.rs:262-283). It could serve all three ways.

**2. The byte which ends a name: the text gives another result than the code, though it says "as now".**
- The design says split and locate "refuse a name which `x"00"` ends (`UCA061`)". The code refuses only if the first `x"00"` comes before the first space anywhere in the buffer, also one inside the quotation marks (runtime/src/whole_files.rs:432-434). So `"a b"` followed by `x"00"` is accepted today. A coder who decides by the ending byte, which the accessor now gives, would refuse it.
- The design also has `x"00"` as an end only "outside quotation marks". `name_of` ends at `x"00"` inside them too (runtime/src/byte_files.rs:490). With an unclosed quotation mark, `x"00"`, and unknown bytes behind it, the accessor would go on and refuse with `UCA072`.
- Needed: say which result holds for `"a b"` + `x"00"` in split and locate, with one row. If it is the refusal, it is a changed result and needs its line in the guide. Correct the end to "a space outside quotation marks, or `x"00"` anywhere".

**My three points of review 6: met.**
- Third check: the table is right for each way. Java: `call_by_item`, java/src/calls.rs:1118ff. Letting `end_uses` still return the new kind is the safe side. Its callers are interp/src/lib.rs:1822 and 1825, llvm/src/emit/undefined.rs:167, java/src/undefined.rs:228.
- `takeNotKnown` for every `Cobol.Area`: `is_viewed` is at java/src/areas.rs:130. The refusal of an item which only has an area inside is at java/src/calls.rs:749.
- MLM-146: host variable named, state `defect`.

**What the author found: proven.**
- `[[calls]]` is known only in the run: interp/src/described.rs:369, interp/src/library.rs:27 and 35; native/src/programs.rs:186, native/src/library.rs:82 and 100. Java does not take such answers (CobolLibrary.java:96-97, comment at java/src/calls.rs:774-776), so `n/a` in MLM-150 is right.
- `UCA077` before `UCA076`: runtime/src/pointer.rs:271-277, called by `frees` before it decides `UCA076` (runtime/src/memory.rs:94-95).
- LINKAGE limit of Java: java/src/lib.rs:602-607.
- `can_allocate` is asked by `can_arise` and by Java: ir/src/unknown.rs:82, java/src/calls.rs:133.

## Review 8 (PASS)

T1009 design, review 8 (by reading; nothing built or run): **PASS**. I found nothing that a coder would have to guess or would build wrongly.

**Undefined bytes (MLM-137, 139, 147, 149, 150): met.**
- `UCA052` and `UCA059` are followed in all three ways: ir/src/undefined.rs:262-283 and `untold_buffer` (ir/src/library.rs:158-167); interp/src/library.rs:189; native/src/library.rs:275-294; java/src/library.rs:157, 167 and 212.
- The sources MLB-020 and MLF-005 are there, with `yes` in all three ways.
- After such a CALL only what the routine puts loses its mark (`call_forgotten`, ir/src/undefined.rs:522-526). So the MOVE of 4 bytes and byte-count 4 or 5 tell the two results apart.
- MLM-139 now ends at the MOVE of the copy, so it no longer tests the new `check_given` in Java's unit test branch. "The length in memory which is not filled" of MLM-131 does.

**End of a name (MLM-151, 152): met.** The text is what both runtimes do.
- `x"00"` ends a name anywhere: runtime/src/byte_files.rs:490; CobolByteFiles.java:585.
- `UCA061` if the first `x"00"` is before the first space: runtime/src/whole_files.rs:432-434; CobolWholeFiles.java, `text`.
- I followed the three names through that code: `"a b"` gives a b, `"ab"` gives `UCA061`, and the open quotation mark gives `UCA061` for split and locate and the file ab for `CBL_CHECK_FILE_EXIST`. The bytes up to the end are enough to decide it.
- States: `no-test` for 151 and `defect` for 152 are right, as whole items are read today.

**Suite of a unit test in Java (MLM-131, 132): right.**
- `called_by_runner` puts the suite among the called programs (java/src/calls.rs:328-333), so the refusal in java/src/lib.rs:602-607 holds for it.
- `unlinked` is set only where links are not kept (ir/src/pointers.rs:151), so `STICKY-LINKAGE` lifts it.
- The other refusal for `STICKY-LINKAGE` with ENTRY is only for programs called with copies (java/src/lib.rs:627-635, text at 150-151). The runner is no such call as far as I read; the cases of 131 and 132 will show it.

## Review 9 (RETURN)

T1009 code review (loop 2), by reading; the only thing run was main's old `target/debug/cobaltite` for point 2. The worktree matches the two patches. **RETURN**: points 1 to 3 are defects, 4 is small.
1. **High, confirmed: compiled programs refuse a valid program.** `cbl_accept_file` (`crates/cobaltite-native/src/lib.rs:2123-2147`; called from `crates/cobaltite-llvm/src/emit.rs:2228-2234`) never calls `knows`. `ACCEPT` with `INDD` into memory of `CBL_ALLOC_MEM` puts the record there, yet the next use stops with UCA072. `run` marks it known (`crates/cobaltite-interp/src/functions.rs:259`), and Java replaces the characters. MLM-044 claims ACCEPT in all three ways, but its case has only ACCEPT FROM DATE. Needed: the mark, plus a case with INDD.
   - Same place in `run`: line 259 marks the whole item known, also at the end of the file. With UDI078 `unguaranteed` ("kept"), bytes which no record gave then count as known (x"00") without UCA072. Mark only what a record gave, in both ways.
2. **Medium, confirmed: the graph loses reads for `CBL_READ_FILE` with the numeric literal `128`.** `asks_size` (`crates/cobaltite-semantics/src/calls.rs:433-436`) takes `128` like `X"80"`. A numeric literal is passed as 4 bytes COMP-X (HRLHLHPDF804), so the flags byte is x"00" and it is an ordinary read. Tried with offset 2 and count 3: `128` reads "CDE" and leaves the offset; `x"80"` gives size 8. The graph now has file-offset as only written and drops byte-count without a word. Take `128` out of the match and test it. MLM-136 and the design page (line 235) say "the literal 128": they should say `X"80"`.
3. **Medium, confirmed by reading: `run` refuses what compiled programs accept.** With `command_line_accept=TRUE`, the first `ACCEPT` goes through `put_converted` (`functions.rs:282`, 217-220), which does not mark the item known; compiled uses `put_outside`, which does. An item in new memory, or in a part with `rest = "unknown"`, stops at its next use. `other-results.md` says such a run goes on. Add the mark and a case.
4. **Small:** `design/cases/mf-statements.tsv` MFS-032 still says "the run ends at the CALL, as there is no such program". `docs/unspecified-inventory.tsv` UCA065 names `whole_files.rs:group`, now `flag_of_group`. In zh and ja `library-routines.md`, the bold ending in `：**` before a CJK character ("处结束：**大小", "終わるもの：**大きさ") does not close in CommonMark.
**No fault found in:** use behind the end, after free, freed twice or with a pointer inside; size 0, negative and very large; no access outside a block in compiled code; CANCEL, contained and INITIAL programs; status item in the freed block; order of the looks in all three ways, described once; UCA069 to 077, each with a case at the default, and at `unguaranteed` where it has one; remedies; INITIALIZE with FILLER, told in the guide in en, zh, ja with a tested example; compatibility rows.
**The 10 corrected case groups: none is bent to the output.** 008 (`end-display`), 025 (capitals), 021 and 047 (`nop64`) and 007 (status item X(4)) change only the source or the spelling. 012-nop64 now expects the earlier general BY VALUE refusal, which still fits its row. 137, 164 and 165 fit their rows; their earlier text was not in `code.patch`, so I could not compare it. Only 081 changes an expectation (Java refuses EBCDIC data): a stated limit, for the design reviewer.
**For cases.md:** "A new kind of unknown bytes: does each form of ACCEPT (line, INDD, command line, date, screen) mark what it puts, in each way, and only that?" and "A flag given as a numeric literal: which byte does the routine read?"
- 2026-12-30 05:28 pm: pushed with the second part of batch 297 (cd678f834).
