# T0702 and T1209 code (T1209 with its design), review 3: PASS by reading, for the run

Read: the difference between the patch of review 2 and the renewed review1.patch (17:15) on de0472b73, no more. I ran nothing; the scenario of review 2 in Java is in the author's selfcheck/T0702-logs/java-review2.log: `GU` by the hard link has 61, 93 or the message now. The new tests and the Rust part have not run anywhere: the gate waits for the run.

- Point 1 (hard link beside another reader): right. `apart_by_names`, `has_mark` and the look for `.cobaltite-shared` ask `is_with_others` for a mark of their own, in Rust and Java. One lock for each mark in a run (`taken_mark`) is needed for that and is there. FBR-203 has both organizations, three dialects, each way beside each, and that nothing is lost afterwards.
- Point 2 (lost lock): right. `strengthen` never gets a lost lock back, `take` and `isTaken` keep each mode out until the files under it are closed, also INPUT, which would join old records. FBR-204, unit tests in Rust and Java. Known limits tells it.
- Point 3 (Windows): guide and README say it, en, zh, ja.
- CBL_OPEN_FILE (FBR-205): right. Rust gives 14657 where the other run denies writing (it refused the call before), Java refuses where both could have it (it gave 14657 before); library-routines.md:265 stays true.

Before the gate of the code is recorded:
- The guide row for CBL_OPEN_FILE was not in the patch. It is a changed result, so it has to be in the commit, en, zh, ja, with old and new for run/compiled and for Java apart, as they differ. It does not hold the run (docs only).

Does not hold the run, for Known limits: in Java `isWithOthers` gives the lock of an own mark back for a moment. If the other run closes its file in just that moment, it removes the mark, and this run's mark is lost until its file is closed: a third run which comes by another hard link does not find this reader then. Three openings by two names and a gap of microseconds; Rust on UNIX has no such gap.

## Addition: the lock of CBL_OPEN_FILE (FBR-206, review3-passed.patch against review1.patch of 17:45): PASS by reading, it stays in the run

- Right: `Alone` is dropped before the lock and after the file is closed, on each way out of the call and at CBL_CLOSE_FILE, in Rust and Java. `Drop` of `Lease` keeps for OPEN what the count in `Alone` did before: the last file goes with the lock alone, else readers are let in. The last byte handle weakens the lock for a moment before it goes; its data is written by then, so nothing is lost.
- The guide rows (en, zh, ja) and the limit of Java are there. Words only, does not hold the run: the first row holds where the first handle lets others write (deny-mode 3); with deny-mode 1 the run itself denies the second one, 14657, before and now. Say "which the run reads with deny-mode 3".
- Nothing of it has run yet, FBR-206 neither.
