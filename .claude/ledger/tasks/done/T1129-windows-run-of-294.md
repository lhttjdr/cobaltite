---
id: T1129
title: Windows - 5 tests of batch 294 fail; Java does not see that an indexed file was removed and made anew
short: Windows：Java 发现不了索引文件被删后重建
state: merged
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1129-windows-294
branch:
depends: []
claims: []
progress: 100
batch: 296
---

## Brief

GitHub run 52443809547 of batch 294, log ~/.cobaltite/logs/windows-52443809547.log. The failures of T1037 are gone; these are left:
1. PRODUCT, first: two_runs.rs:3506, 3550, 3560 (IND-Java only): expected 30 and status 1, Java gives 00 and status 0. An indexed file which another run removed and made anew is not noticed. Guess, to be checked: Java takes the fileKey, which is null on Windows. Find an identity which holds on Windows in pure Java, or refuse; no silent loss. Look at the other file kinds in Java too.
2. compile.rs:223 needs-description-commarea-ibm: only the separator of the path differs between run and compiled.
3. compile.rs:1371 static_items_are_refused...: DISPLAY BANK::T[1]; read the page GUID-CF8F85BD and the test, see whether it is the path or line ends.
4. interp micro_focus.rs:966 item_o_before_a_literal...: unwrap of None when it reads the guide, probably CR LF.
We cannot run Windows: make each cause testable on Linux where possible (CR LF file, an identity without fileKey); the GitHub run after the push confirms.

## Log

- 2026-12-29 14:31 Written on 2c9673b1c in koopa-rs-t1129-windows-294, uncommitted, not compiled and not run (no machine). Patch: ~/.cobaltite/patches/batch296/t1129-windows-294.patch. Text precheck of a throwaway commit: ok.
- The log has 11 failures, not 5: besides the five of the brief 2 of java `markup` and 4 of java `micro_focus`. All are treated.
- 2026-12-29 14:35 The three points of the review are corrected; patch remade. `there` is closed in a `finally`; a file which is not known counts as removed, so OPEN tells why it cannot open it; where the data file seems to have the lock too (one number for all files) the answer is "not known", as in Rust. New test a_file_which_is_not_known_is_not_taken_for_the_open_one_… On the devbox: javac 17 with -Xlint:all -Werror on the whole runtime, no warnings; the Java part of the two new tests done by hand, results as wanted. A name clash in the test's own Java class was found and corrected so. The Rust part is not compiled.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 14:26 → 2026-12-29 14:31 runtime-engineer (written, not compiled)
- 2026-12-29 17:31 → 2026-12-29 17:40 runtime-engineer (the 6 of batch 295; not compiled)

## Result

| Failure | Wrong | Cause and correction |
| --- | --- | --- |
| two_runs, 2 tests, relative files too | product | `fileKey` is null on Windows, as guessed. `RunRecords.isTheOpenOne`: a shared lock of its own byte on the open channel, then on a second channel of the path; the JVM refuses it if both are one file. The creation time is no help: Windows gives a new file that of the removed one with the same name for some seconds |
| compile, needs-description-commarea-ibm | product, on every system | a message with `:0:0:` showed the canonical path of the first place in compiled programs (or a copybook), `run` the name as given. Now the source as given |
| compile, static_items | test | CR LF of the source |
| interp micro_focus, item_o_before_a_literal | test | CR LF of the guide |
| java markup, 2 | test | its JVM had no `stderr.encoding`; now `compiler::JAVA_FLAGS` |
| java micro_focus, 4 (INDD, OUTDD) | test | the element `tmp` of the folder is mapped by the variable TMP, as names of variables have no case on Windows (BKFHFHNAMEU002) |

Other uses in Java: `isSameFile` works on Windows; the `Stamp` of indexed files has length and time there without a number, as in Rust.

To run: `python3 tools/dev/tests-for.py 2c9673b1c` names the commands; first java `run_records` (new test, takes the number away on Linux), cli `compile` with the new test, `two_runs`. Then precheck. Windows itself only on GitHub after the push.

## Notes for others

- T1092 (paths with \\\\?\\) is not touched.

## Review 1 (RETURN)

**T1129: RETURN, for one line which does not compile in the tests.** The design of the check holds. By reading; I ran only `javac` 17 on a small copy of the pattern.

1. **Holds up: `CobolFile.java:4191`.** `closed` is never used in the `try`, so `-Xlint:all -Werror` stops with "auto-closeable resource closed is never referenced" (confirmed). The java tests build the runtime with these flags (`tests/common/compiler.rs:69`, `common/mod.rs:560`, `markup.rs:57`, `sql.rs:200`), so they all fail. Close `there` in a `finally` on Windows. C8 M8 R6 G0 U8.
2. **The byte collides with nothing.** `BASE + 1` lies between the gate and the first area (`BASE + 2^20`), and nobody asks for it exclusively. Both locks are shared, so another process asking at the same moment does no harm. A second open in the same run shares the one `RunRecords` of `JOINED`. Two threads at once could get a wrong answer, but I saw no way for programs to do file I/O in two threads.
3. **POSIX:** Linux always has a `fileKey`, so it never goes this way; only the test does. The branch keeps the second channel open, which is right, but adds one per call.
4. **Read-only file:** a shared lock needs only READ. **File gone:** null, and `isRemoved` has asked `exists` before.
5. **Note, `isRemoved`, line 4143:** without a number, "not known" (file there but not openable) still counts as "not removed", as before. The run could then join a removed side file. Better: treat it as removed, so the OPEN fails with its reason. C2 M1 R1 G0 U3.
6. **Note, network drive with number 0:** Rust treats that as "not known" and compares the data (`one_path.rs:694`); Java says "the same file". The limit is written down. Locking the byte on the data file too would show that the numbers are worthless. C2 M1 R1 G0 U2.
7. **Messages of compiled programs: right.** The first source as given is what `run` shows. The new test covers `./` and a copybook, and the guide has it in three languages.
8. **Corrected tests: none only made green.** The log bears out the CR LF, `stderr.encoding` and TMP causes. BKFHFHNAMEU002 has each element of the name mapped, so moving the folder is right.

Windows' own path (close at once) is tested only on GitHub. You asked for no files: I made and removed one scratch folder, and `jshell` created its Java preferences folder in the home directory.

### 2026-12-29 16:07, on main (no build)

No conflict with main. `~/.cobaltite/patches/batch296/``t1129-windows-294-on-71a5ff7b3.patch` applies on e7eb9f5c9 too. Text precheck 0. It goes in first. Not compiled on main.
- 2026-12-29 17:33 pm: the Windows run of batch 295 (52468572663) has 6 more failures; given to a5d142a75b40892d7, patch t1129-windows-295.patch on refs/join296/26.

### The 6 new failures of batch 295 (run 52468572663), 2026-12-29 17:40

Patch `~/.cobaltite/patches/batch296/t1129-windows-295.patch` on refs/join296/26 (worktree koopa-rs-t1129-windows-295, uncommitted). Text precheck 0; not compiled, not run.

| Failure | Wrong | Cause and correction |
| --- | --- | --- |
| library_cases | product (Rust), and 15 expectations | A folder has no identity on Windows (opened without FILE_FLAG_BACKUP_SEMANTICS), so CBL_DELETE_DIR was refused for every folder as the current one: `one_path.rs`. 15 cases expected what UNIX does: `--- windows ...` sections with what the pages say (HRCLRHCALL2S, 4D, 0B, 2T, 2C, 1R) |
| library_cases_in_java | test | the same 15 cases |
| the_name_of_the_current_folder | test, and product (Rust) | The expectation had the `\\?\` of canonicalize; CBL_GET_CURRENT_DIR after CBL_CHANGE_DIR gave it too: `current_folder.rs` |
| the_example_splits_and_joins | test | it set environ "unix"; on Windows "dos", as printed |
| name_of_a_function_is_told..., the_guide_on_floating_moves | test | pages checked out with CR LF: docs/ and design/ LF in `.gitattributes`; a checkout with core.autocrlf=true on Linux has no CR in them |

Of batch 296 the same: `string_subscripts.rs` takes programs out of two sources by `\n`: LF in `.gitattributes`. The new accept-depending `.in` files are fine (ACCEPT drops the CR).
