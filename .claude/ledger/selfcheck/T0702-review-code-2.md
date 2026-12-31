# T0702 and T1209 code (T1209 with its design), review 2: RETURN

Read: only the uncommitted diff on de0472b73 (review1.patch). By reading; point 1 was also run in Java with the new runtime (~/.cobaltite/scratch-moved/T0702-review2/t.py). Rust was not run.
Round 1: points 1, 2, 3, 5 and 6 are answered. Point 4 (hard links) is answered on UNIX for one run alone; beside another run it opens point 1 below.

1. **A change is lost on Linux, in run, compiled and Java: one run has the file by two hard links, another one reads it.** `reader`; missed before (the skip of the own mark is older, but it can be reached since T0702).
   - Relative file, links `data` and `hard`, GC, IBM or ISO:1985. B: `FI` (data). A: `FI` (data), `GU` (hard), `GX1one`, `GC`, `FC`. B: `GU` (data), `GX2two`, `GC`, `FC`. Record 1 is old again, all statuses are 00. Run in Java: `001old 002two` in all three dialects. With an indexed file nothing is lost (the stamp), but `GU` of A has 00 beside the reader B there too.
   - Why: `apart_by_names` skips a mark whose path this run has too (`is_own`; Java `RunLock.ofThisRun(other) != null`). The mark `<data>-r` is held together by A and B, so A does not see B. The lock `hard.cobaltite-lock` is free. B then joins its own old store, as a relative one has no stamp.
   - Must be: `GU` of A has 61, 93 or the message, as by one name (FBR-160). One who writes has to ask whether ANOTHER run holds the own mark of the other name too. A row with both organizations, three ways, and the steps above.
2. **Windows: a lock which was lost is taken anew, and the old store with it.** `weaken`, `take`.
   - Relative, run A: `FI GU GC`. In the gap of `weaken` run B takes the file, keeps it longer than 0.2 s, changes a record and closes. A: `GU` again: `strengthen` gives `Ok(false)` with `Held::Lost`, `OnePath::take` falls through to `run_lock::take`, gets a new lock and joins the store of F: the CLOSE undoes the change of B.
   - Java gives `false` there (61) where B removed the lock file; where its size is still 0, `strengthen` gets the lock back with the same old store.
   - "Who only reads loses nothing by that" (comments of `weaken` and `giveAlone`, Known limits) is true only until the run opens the file to write.
   - Must be: a lock once lost is not had again while a file of the run which was open under it is open; an OPEN which writes is kept out until then. Rust and Java alike, and Known limits says it. By reading; no row can be driven on Linux (Rust changes the lock there without giving it back): a unit test which sets the lock to lost is enough.
3. **The guide promises hard links on Windows too.** `told`. "Two names of one file count as one" (other-results.md, compatibility README, en, zh, ja) excepts drives of a network only. By Known limits of the design CLOSE gives the name a new file on Windows, and the other name keeps the old records. Say it in the guide and the README.

Right by reading: `Alone` and its count, each way out of an OPEN which fails, `stays_alone` for Micro Focus, the order at CLOSE (the data is written before the lock is weakened), `store_at` by identity with the newest last, `MADE` by identity, UFI024 at both levels, OUTPUT beside INPUT, SORT with USE, rows FBR-195 to 202, 159 and 046, `execution.md` on UFI028.

After the correction only these three places are read again. The design of T1209 is right but for the words of points 2 and 3. The new tests have not run anywhere yet.
