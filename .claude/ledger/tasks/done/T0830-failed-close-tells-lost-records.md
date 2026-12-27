---
id: T0830
title: A CLOSE which cannot save the file loses the records written since OPEN without a word when the program has FILE STATUS and does not check it
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 5
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-locks
branch: r284-locks
depends: [T0829]
claims: [CLOSE of keyed files in the runtimes]
commits: [20c9addd5]
---

## Brief

From the review of T0829. The status stays what the manual says; in addition a warning on standard error, once per file, names the file and says that the changes since OPEN are not saved. Only where the save failed, not for other statuses of CLOSE. The same text in run, compile and Java, JSON output of run and test included. Tests by a folder which cannot be written (Linux) and a file held open (Windows); docs in execution.md (en, zh, ja).

## Time

- 2026-12-27 13:13 → 13:15 runtime-engineer (code first)

- 2026-12-27 13:18 → 13:21 runtime-engineer (corrections of the review; the tests ran with those of T0829)

## Log

- 2026-12-27 13:10 pm: created.

- 2026-12-27 13:15 runtime-engineer: written, not compiled, not committed; patch C:/Users/lhttjdr/.cobaltite/patches/T0830.patch, on 91fe02e7a + T0829.patch. Needs EC2.
  Runs, Windows first, together with T0829 (close_while_something_has_the_file_open checks the warning).
  Runs, Linux: those of T0829, and -p cobaltite-interp; -p cobaltite-native; -p cobaltite-cli --test json --test unit_test --test compile. The tests with a closed folder skip for the superuser: look for "Skipped".

- 2026-12-27 13:39 runtime-engineer: the three corrections of the review are in: told once in the run (also after CANCEL and for INITIAL programs); where another writer of the run has the same records: "lost unless another file of the run which has it open saves them at its CLOSE"; docs name 34.
  Committed 20c9addd5. Linux: workspace check 0 warnings; two_runs 32/32; runtime, description, mcs 322/322; cli json, unit_test, opentp1, mcs, compile 123/123; interp, native, java 2,498/2,498. Windows: see T0829.

- 2026-12-27 14:56 pm: merged with batch 287, main 2e8aa757f.

## Result

- When CLOSE could not save a relative or indexed file: "warning: the file F (data) could not be saved, so the changes made to it since OPEN are lost: <reason>" on standard error, once for each file and path. Status and end of the program are unchanged. All dialects, also at the end of the program, CANCEL and SORT GIVING.
- The text is the same in run, compile and Java up to the reason, which is in the words of the system or of Java.
- run --json and test --json have it in "errors". Sequential files are not concerned: they are not kept in memory until CLOSE.
- It also comes where the program ends with the error of CLOSE, as it has no FILE STATUS.

### Review

2026-12-27 cobol-reviewer, T0830.patch on T0829.patch, by reading only, nothing compiled: **PASS**, with one correction before the commit (1).

Right:
- Only where the save failed: the text is made in `save` alone (Rust and Java), so 42 and a CLOSE without changes give none.
- All ways to close a keyed file take it: CLOSE, SORT USING and GIVING, CANCEL, the end of the run, and retired levels in compile. It is told before the status is handled, so also where the run then ends with the error of CLOSE.
- The text up to the reason is the same in Rust and Java. It goes to the error stream of the program, so `run --json` and `test --json` have it in "errors".
- Tests reach it at its place: CLOSE twice, a file left open (MF and GC, each way), the file held open on Windows, and the JSON of run, test and test --java.

1. "Once for each file" does not hold after CANCEL or for an INITIAL program. What was told is kept in the file connector (`told` in keyed.rs, `unsavedAt` in CobolFile.java), which is made anew then (`cbl_enter` in programs.rs, `connected` in files.rs of the interpreter, a new object in Java). A subprogram which is INITIAL and is called 1,000 times gives 1,000 warnings. The same with one file name which goes from path A to B and back to A. Keep the paths for the whole run, as WARNED of `warn_unlocked` does, or change the docs (en, zh, ja) and the comments. With a test by CANCEL (T0831 has that test anyway).

Doubt, small: where two descriptions of the run have one relative file open, and CLOSE of the first cannot save it but CLOSE of the second can, the second saves the changes of both, as they share the records. The warning of the first said that they are lost.

Not tested yet: CANCEL and SORT GIVING (in T0831), and the reason "a record is too long ..."; whether a program can reach that one was not looked at.

Not run: any test.

### Second look

2026-12-27 cobol-reviewer, commit 20c9addd5 against the patch of the review, by reading only: **PASS**.

- Once in the run: the texts told are kept for the run (`UNSAVED` in keyed.rs and CobolFile.java), no longer in the connector. The interpreter forgets them at the end of a run, after all files are closed, so the next test case tells it again. `a_folder_which_cannot_be_written` has CANCEL and INITIAL, MF and GC, each way.
- Another writer with the same records: Rust counts the writers of the store, this one included; Java asks after this file is out of OPEN. Both give the same answer, also for files which have their records alone. The test has both texts, each once.
- By design a file can have two warnings in one run, one with each text ("lost" and "lost unless ..."), as the second tells something new.
- Status 34 and the new text are in the docs in en, zh and ja.

Still in T0831: a test by SORT GIVING. The uncommitted changes of the worktree (T0831) were not looked at. Not run: any test; the numbers in the log are those of the engineer.

## Notes for others

- Java, from reading, not run: a file which the program left open and which cannot be saved at its end gives exit code 0 if it has FILE STATUS; run and compile end with 3 and "F could not be written". With this patch Java at least warns.
- Java, from reading, not run: a full disk at CLOSE is status 30, in run and compile 34.
