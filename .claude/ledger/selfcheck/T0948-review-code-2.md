# T0948 code (staged on 40389c849), review 2: RETURN
Read, not run. "main" = target/debug/cobaltite of 12-30 12:41, tried; programs in `~/.cobaltite/scratch-moved/T0948-review/`. Points 1 to 7 of review 1 are answered by reading; 8 but for the row of point 2 below.

## Must change
1. **IBM: a valid program stops; new with this correction.** ir/src/files.rs:1908: a group or X record into a DBCS item is `Sent::Value`, `bytes` is `None` (a DBCS item is no group), so 1840 compares the length read with `item.size`, for OCCURS DEPENDING ON the GREATEST size, and ends the run with "is used, but READ left it undefined". og.fre: a group of 3 to 10 bytes, 4 written and read, into `G(6)`: INTO and MOVE both run on main. A fixed group which is read short stops too (sgg.fre, runs on main), against the design ("characters and groups are cut to the length read") and the guide. The Fail is for values only; characters and groups keep the cut, or have the short branch. Rows: IBM, OCCURS DEPENDING ON group into G, and a short group into G. into_moves.rs cannot find it: `OF_DBCS` and `TO_DBCS` are for MF only and all records are whole.
2. **Row FILES-1157 will be red.** It says Java `yes`; Java refuses each DISPLAY-1 item (java/src/lib.rs:472; tried on main: "not supported in Java: R, which has DBCS characters"). `java no`, with the `--- not yet` words, and the reason in design/files.md beside 1048 and 1154.
3. **IBM, Java: a national record into a part of a national item, `READ F INTO N(2:2)`.** `moved_from_text` gives the characters in `self.sent`, but `moved_national_part` (java/src/texts.rs:782) takes `self.text_of(p)`, not `self.text(from, ..)`: that reads the record cut by the hidden length, which Java does not keep. Runs on main in Java as in run (nx.fre). Use `text(from, to.size)` as 783 does, and add a reference-modified receiver to `TO_NATIONAL`.
4. **Not in the guide:** MF with HOSTFD, a short `PIC X` or group record into a DBCS item. sg.fre and sgg.fre run on main (the bytes read, then DBCS spaces); now UFI041. The row says only "the same, and a DBCS record". Tell it, or take the bytes which were read as for every other receiver, which the sentence "Characters ... are moved as far as they were read" promises. The second is better.

## Before the run tomorrow
5. **into_moves.rs fills the disk.** `translated` leaves the runtime of Java in each folder (4 MB), about 2900 pairs, two folders each, deleted only at the end and never after a failure: 10 GB and more. Remove the folder of a pair when it is compared; keep one that differs.
6. Nothing was compiled. `local-run.sh <worktree> check cobaltite-ir` and `check cobaltite-java` are allowed on this machine and cost no pool time: do it first.

## Asked, no finding
- Short branch for numbers and edited items: the whole record goes to `move_into`, the short one to the bytes; the order of the operations is the one `for_into` expects; URR061 is asked once.
- Fail in Java: only the text of `undefined::message` is the short record; RETURN_CODE_BEYOND has its condition; HOST-NUMMOVE has its guard; any other is refused.
- HOST-NUMMOVE (1165): in the guide in the three languages, right for whole records; short ones into X or a group are moved as bytes, not asked.
- UFI041 for a short DBCS record: in the guide. SIGNDISCARD, BINARY-LONG, INDEX, X0XX, RECORD CONTAINS with decimals, X into national: in the guide.
- check of RM, Fujitsu and Hitachi: as on main, with a test. Order record before subscript: rows 1160, 1161.

## For the PM
FILES-1048 and 1154 are `defect` with Java `no`; no task names them. WRITE, REWRITE and RELEASE FROM ask neither HOST-NUMMOVE nor TRUNC"ACU" (told by the author): a task.

Common cause of 1, 3, 4: a new combination (DBCS receiver, part of a national item) was tried only with a whole record or not at all. Cross each receiver of into_moves.rs with a short record and with OCCURS DEPENDING ON, by reading.
