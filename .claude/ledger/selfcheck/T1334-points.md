# T1334 review points (root K only: REWRITE of a missing record in GC, Java)

P1 Is the diff only the return of "21" in `KeyedFile.replace`, and nothing of root Z (T1371): no `sign-of-zero`, `texts.rs`, `filled.rs`?
P2 Is the question asked only where `isGnuCobol && !isRelative` and the result is 23? IBM, ISO:1985 and Micro Focus must still give 23, relative files 24, 00 or 23 (`withoutRecord`).
P3 `isTaken(own, record)` and not another key: record 2 is missing, alternate `x` belongs to 1: 22; `y` free: 21.
P4 Two alternate keys, the first WITH DUPLICATES and equal, the second free: 21; the second taken: 22 (`feas/rw2.cob`).
P5 ACCESS RANDOM and DYNAMIC both have a row; ACCESS SEQUENTIAL gives no 23 and stays 21 in this task, though cobc has 22: is that said as a known limit and not as right?
P6 A READ NEXT after the failed REWRITE goes on where run goes on (`rw2.cob`: `3xq`, then `5zr`): `lastRead = null` must stay.
P7 INVALID KEY is taken for 21 and 22, NOT INVALID KEY for neither; without the phrase and with a FILE STATUS the same status is shown.
P8 DELETE of a missing record stays 23: `remove` must not get the question.
P9 The expected values come from cobc 3.2 (GC is no page): does the row say "measured", with run, compiled and Java `yes`, each run by its test?
P10 No seed other than 1 to 8 is made fixed in the full test by this diff; 9001 is red until T1371.
P11 The guide row says what cobc does with the record which was read where a changed prime key is taken (it loses it; here it stays), as decided for FILES-1503?
