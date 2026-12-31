# T1282 review points: RETRYLOCK belongs to the READ

Study: `studies/T1282.md`, section "Checked". The danger: the condition of the file is asked of the wrong program, or Java keeps the flag for the next READ.

P1 `RecordLocks` has no field `retries` any more, in Rust and Java, and nothing else in it depends on RETRYLOCK, so that `programs_differ` does not see it (`one_path.rs:903`, `CobolFile.java:856`).
P2 The flag stands beside the phrase: READ, READ WITH LOCK and READ WITH NO LOCK behind RETRYLOCK each wait as today; WITH WAIT keeps its own words; IGNORE LOCK does not look.
P3 Which USE counts for a GLOBAL file (decision 3 of the study)? Program: VC-2.3, one `$SET RETRYLOCK` at the top, `USE AFTER ERROR PROCEDURE ON G` without GLOBAL outside, READ G in the contained program: 9/068 today. From `file.declaratives` of the contained entry it waits.
P4 The same program from 2.3 Update 1 on with RM, FILE STATUS and that USE; and a USE for G in the contained program alone.
P5 GLOBAL both ways (RETRYLOCK only outside, only inside) and FILE STATUS only in the describing program: run, compiled, Java.
P6 EXTERNAL: RETRYLOCK in one program only, with and without a second file on the path; FILE STATUS in one only, at VC-2.3 and at the default. Java refuses the last one for FILE STATUS: does the row say so?
P7 The condition by the program with the READ (EXTERNAL) is ours: does the design say "ours", with the pages searched?
P8 Two runs, MDR-604: the first READ 9/068 and the second waits, and the reverse, for sequential, relative and indexed, with run, compiled and Java on each side; the waiting is shown by time, not by the end alone.
P9 Java: is the flag cleared where the phrase is (`CobolFile.java:6594`), also when the READ throws or is at end? Program: a READ behind RETRYLOCK, then one behind NORETRYLOCK of the same file.
P10 A READ inside a declarative, in PERFORM and in an IF gets the setting of its own place (`settings_at` of the READ).
P11 START, REWRITE, DELETE (MDR-606) and SORT USING do not wait. For SORT the reason is the page (OPEN WITH LOCK, HRLHLHPDFC04).
P12 The refusal of mixed READs and `reads_below` are gone, with every place that tells it: `directives.md:721, 723`, `option-effects.md:871`, `input/README.md:1150, 1159`, `design/mf-directives.md:110, 121`, MDR-490 and 600 to 606, the words of `programs_differ` in Rust and Java; en, zh, ja.
P13 The guide says whose program changes: a contained program with another RETRYLOCK than the outer one waits, or no longer waits; old and new, what to set, with a tested example.
