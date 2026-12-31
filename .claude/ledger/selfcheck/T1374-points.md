# T1374: points of the review (feasibility-checker, part B of studies/T1278.md and its section Checked)

P1 FALSE on UNIX, LOCK MODE AUTOMATIC, F and G on one path: is READ by F and then by G 00 and 00, for an indexed, a relative and a sequential file, in run and compiled? REWRITE and DELETE of that record by G too?
P2 Does F then read what G wrote, and does a third OPEN after CLOSE in both orders find every change of both? `is_told = false` loses them for an indexed file: is `with_one_store` still true?
P3 Two run units in one run (service groups of OpenTP1) with FALSE: is a record locked by the other unit still 9/068, and its OPEN still 9/065? The test is `l.unit == run_unit()`, not the whole table.
P4 A second run (`cobaltite run` twice) with FALSE in both: is a record locked by F still 9/068 there, after G of the first run has read it?
P5 D6: INPUT then OUTPUT, and I-O twice without LOCK MODE: UFI024 by default; what does `unguaranteed` give for an indexed OPEN OUTPUT, which gets a store of its own (`keyed.rs:1191`)? Is a change lost there without a word?
P6 D7: G is closed while F has a lock: does this run go on, and is another run which reaches the record told the point?
P7 D7 with a run in Java as the other one: does `doubted` of `CobolFile.java` know the new bit? One it does not know counts as no lock.
P8 Do the words of UFI024 (`what`, `searched`, `why`) name FALSE with the later versions, not only COBOL 3.2 and Object COBOL 4.1, in three languages and the Java copy?
P9 Windows, and no platform given: still URR048, at every level?
P10 `same_proc_excl_detection=TRUE` with FALSE: refused or followed (`mgrunt`)? Without FALSE as today?
P11 COBOL 3.2 and Object COBOL 4.1 with FALSE, where the versions do not look at the run unit: which result, and which page?
P12 READ WITH WAIT and RETRYLOCK of a record locked in the same run: 00 at once, no waiting? T1282 changes the same place.
P13 UNLOCK of G while F has locks (UFI036): as with TRUE, or a row which says why not?
P14 Are articles 14653 and 21346 in `reference/` with their lines in SHA256SUMS?
