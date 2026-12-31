# T1125 code, review 2: RETURN for ONE LINE (point 1). With it changed, the run of tomorrow is free; no third reading before it.
Read: what changed since review 1 (work-r2-before.patch against work-now.patch, 498 KB, 17:14), each arm of `stored_into` with its store in run, compiled and Java, the new rows and the guide. The new code was not run. Docs tests, run by me now: green (code-local-check.log is older and red, for CHK-149; its mark is there now). "main" = target/debug/cobaltite of 12-30 12:41.

## Holds the run
1. **Java stops a valid program: `point_to` (java/src/pointers.rs) defines AFTER it stores.** `Cobol.defines(area)` finds the place again, and the store can have changed its subscript. New in this round for a SET with one receiver, as `n > 0` went.
   - p1.cbl (`~/.cobaltite/scratch-moved/T1125/review-code-1/`), IBM, a file with short records: M(2) redefines TP(2), M(2) = 2, `SET TP(M(2)) TO ADDRESS OF K`. On main run and Java show "2 set", M(2) = 65536, and end with 0. Now Java looks for TP(65536) and stops for the subscript. By reading. With an address or NULL which gives a valid subscript the mark of ANOTHER element would go in silence.
   - `run` (`put_address_at`) and compiled (`cbl_put_address`) find the place once: right.
   - Cure: `self.defines(..)` directly before `self.put_pointer(..)`. Add p1.cbl as a row, all three ways.

## Binding for the commit, not for the run
2. Design, "Where marks are taken away": the bold sentence says "never before the statement"; the table under it has four rows where marks go before it (SORT and the like, the arguments of a CALL, RETURNING, ACCEPT and SET of objects in Java). Say "but for the rows below which say so".
3. The same table, and the comment in java/src/undefined.rs: "it gets a value or the run ends" is not so for ACCEPT from INDD at the end of the file with UDI078 accepted: the item keeps its rest, and Java has taken the mark of all of it. run and compiled define only what was filled. Correct the sentence and name it as not yet, or define at the store.
4. ir/src/undefined.rs, head of the file (lines 16 to 21): still says that the marks of what `stored_into` tells are forgotten before the operation.
5. Guide, "Not yet so" (en, zh, ja): name the case which stays silent, `CALL ... RETURNING` whose item is there and gets nothing (CHK-146, 147). The page tells the stop for the item which is not there, so a reader takes the other for safe.
6. CHK-137 is `defect` ("00302, as without the memory"), CHK-148 is `ok` for the same stop. One answer for both.
7. CHK-149 is ignored without the MQ client. Run tomorrow/mq.sh before the commit, or the call in `call_mq` is still untested.
8. Self-check: the lines are DRAFT; renew "32 of the 104", "119 of 120" and the controls after the run.

## Points of review 1
| Point | State |
| --- | --- |
| 1 marks | done for SET and ALLOCATE, but for point 1 above; RETURNING told as `defect`, joins with T0048 |
| 2, 3 remedy and place of the message | done; MOVED and its three steps are run by `the_guide` |
| 4 calls.md | done, both kinds named |
| 5 `look_for_arguments` | done (CHK-148, 149), see 7 |
| 6 `the_guide` | done; the row on RETURNING and SET Q1 rests on CHK-142 to 145, and the comment says so |
| 7, 8, 9 | done; `first` is handed on |

## Looked at, no finding
- Every arm of `stored_into` has its store: ACCEPT (line, first input, file, clock, escape key), command line, count, next argument, variable, SET of pointers, objects and classes, ALLOCATE also without storage. `defines` does all that `knows` did.
- STRING, UNSTRING and INSPECT: each receiver is in the list of uses, but those which were defined at the store before too. So nothing had a mark to take.
- Java refuses ACCEPT from the command line and the environment before this place, so nothing is missing there.
- `used_at` without the exception: CHK-139 and 140 follow from the turns; Java leaves out the same places by `waits_for_turn`.
- zh and ja say the same as en.
