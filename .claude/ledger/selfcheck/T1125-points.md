# T1125 review points, slice 1: run says nothing before a statement about a place that cannot be found

Rule: before an operation, a condition or an end, run asks only about the bytes which are there. A place whose subscript, part, count or address is not valid is passed over, and the statement ends the run if it comes to it (design/checks-of-operations.md, section 5, step 1; Java does so). From studies/T1125.md, H1. Compiled programs are slice 2.

P1 Both looks have the rule: `check_known` (`interp/src/unknown.rs:32`) and `check_all` (`files.rs:789`); and each caller is looked at: conditions, ends, `page_uses`, RETURN-CODE, `known_range_at`, screens, markup, DL/I. Which must still end the run, and why?
P2 Only the error of finding is passed over. A place that is found and has unknown or undefined bytes stops as today, also one the statement does not come to (CALLS-1224, CHK-013).
P3 Nothing is lost: a place passed over is asked for its unknown and undefined bytes when its turn comes. `ADD 1 TO K TN(K)` with K = 0 (TN(1) known: goes on) and K = 1 (TN(2) not known: "is not known", CALLS-1231), in MF, IBM and GnuCOBOL.
P4 The old place is found but not known, the new one is known, and the reverse (CALLS-1364, 1365). The same for MOVE, SET, DIVIDE REMAINDER, INITIALIZE, SUBTRACT.
P5 An unrelated table: CBL_ALLOC_MEM was called, then `ADD 1 TO K E(K)` and `COMPUTE C = 1 / K + E(K) ON SIZE ERROR` with E in WORKING-STORAGE (`keep/t2.cbl`, `early2.cbl`); for IBM a short READ before it (`early.cbl`). Result as without the CALL or READ.
P6 Each cause of "cannot be found" has a row: subscript 0 and too large, invalid digits in a subscript (CALLS-1223), part, count, no address, parameter not passed (CALLS-1225), beyond the bytes given.
P7 Order of messages with two errors in one statement: CALLS-1225, 1227, 1228 as the rows say, and no worse message for a program that stops today.
P8 The rows CALLS-1220, 1221, 1223, 1225, 1227, 1230, 1231, 1236, 1364, 1365: which become `ok` for run, which stay `defect` for compiled or Java; the line of `looks_at_new_memory` in differences.tsv goes, and a line for compiled has its reason.
P9 `flow_trace` is green without a new line in `unlisted.tsv` that excuses an item by name; `Changed-results:` names each program whose result changed.
P10 The guide: "Where run stops and Java goes on" (calls.md, en, zh, ja, tested by CALLS-1249), `design/calls.md` "Not yet" and `design/checks-of-operations.md` sections 5 and 9 tell the new state; compiled programs are named as not yet.

Added by feasibility-checker, 2026-12-30 (studies/T1125.md, "Feasibility"). P2 does not hold for a receiver whose place an earlier receiver can change: P11.

P11 In the same commit as P1: such a receiver is asked at its turn, not before. COMP-5 items in new memory, Micro Focus: `ADD 1 TO K TN(K)` with K = 0, TN(1) not known (stops today for the subscript, must not go on), K = 1 with TN(2) not known (goes on today: wrong), `SUBTRACT 1 FROM K TN(K)` with K = 2 (must go on), MULTIPLY; IBM the same with COMP after a short READ. Is the set of these receivers the one of Java's `turns_of`?
P12 `CALL "NOSUCH" USING E(K) ON EXCEPTION` after CBL_ALLOC_MEM goes to ON EXCEPTION as without it; a CALL of a program which is there still stops for E(0).
P13 The other sources of unknown bytes have a row: a copied SQLCA without `row-count` (run, compiled), `rest = "unknown"`. A look leaves `random` and `zero_power` as they were.
P14 Slice 2: `if_there` of T1127 for each place alone; two places, the first missing, the second not known: stops for the second. A function in a subscript stays a defect (SHS-127), told.
P15 Slice 3: only Micro Focus; `CALL "NOPE" RETURNING LN ON EXCEPTION` with LN without address still goes to ON EXCEPTION; IBM still runs the program called; nothing of the program called is seen before the stop, also with GIVING, LE(I1), a part.

Added by design-reviewer, 2026-12-30 (could have been named before):

P16 GnuCOBOL finds the operands of INSPECT TALLYING, STRING and UNSTRING in turn: a counter, receiver or TALLYING item which an earlier one moves is passed over before the statement and then used without a look. `INSPECT W TALLYING K FOR ALL "b" TN(K) FOR ALL "a"`, K = 0, two b, TN(2) not known: has to stop in run and Java.
P17 `SET ADDRESS OF NM E(TN(1) + 1) TO PT`, Micro Focus, NM without an address, TN in NM, PT at new memory: the first receiver moves TN(1), but its register is no item, so `can_share` says no. Has to stop for TN in run, compiled and Java; also where NM had an address before.

Added by design-reviewer, round 2 (P18 was visible in round 1: missed before):

P18 UNSTRING stores POINTER before it finds the item of TALLYING: `UNSTRING W DELIMITED BY "a" INTO A C POINTER K TALLYING IN TN(K)`, GnuCOBOL, K = 1, TN(3) not known: run and Java go on and change TN(3). cobc 3.2 finds TN(K) with the old K (UP.cbl): the order is wrong too.
P19 A statement which keeps the look of today can still move an operand which the look did find: EXEC CICS RECEIVE INTO(R) LENGTH(L(TN(K) + 1)), K in R (CX.cbl): goes on without a word. Each such statement: a row `defect` and a line under known limits.

Added by design-reviewer, round 3 (new in 4669ba7e7):

P20 A CALL of OpenTP1 without any undefined or unknown byte does what it does today: `CALL "CBLDCRPC" USING UA UB(K) UC`, K = 0, before OPEN (OT.cbl) gives status 00302 and goes on. The question for the place of each argument in `call_mq` and `call_opentp1` is asked only while there are such bytes.

Added by code-reviewer, 2026-12-30 (could have been named before):

P21 Marks are taken only where a statement stores. The old place is found but gets nothing: `SET Q1 TP(N + 1) TO NULL`, N = 1 redefines Q1, then TP(2) (a1.cbl); `CALL "NOSUCH" RETURNING E(1) ON EXCEPTION`, then E(1) (c1.cbl); RETURNING E(K) where the program called changes K (b2.cbl). Each later use has to stop in run, compiled and Java.

Added by code-reviewer, 2026-12-31, round 2 (could have been named before):

P22 A sentence "an earlier Cobaltite went on" is run on the base, for each kind of mark it names. `forget_reads` keeps the marks of HOSTFD (`Cause::Rest`, `Cause::Opened`): with HOSTFD a use behind SET ... UP BY stopped before too; only that of ACCEPT ... FROM ENVIRONMENT went on. And for which programs does a MOVE carry (`carries_marks`: not with CALL, INSPECT, STRING, UNSTRING, ACCEPT ... FROM ENVIRONMENT)?

Added by code-reviewer, 2026-12-31, round 3 (new with 7b384b8d4):

P23 Where a mark is no longer taken before a statement, every place which stores the value takes it, in each way: RETURNING of a CALL (item or system area), of INVOKE of a method of the user, of NEW, and of each method of the class library (`put_returning`: `interp/src/objects.rs:2394` defines, `native/src/objects.rs:1393` does not). A row with a value given back for each.
