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
