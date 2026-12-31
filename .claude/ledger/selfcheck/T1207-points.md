# T1207 review points: the MQI asks only for the bytes it uses (moved unchanged from T1141, written from the first study)

Rule: MQPUT, MQPUT1, MQGET, MQINQ and MQSET need known bytes only where they read, and only what they write becomes known; run and compiled. From studies/T1141.md, before design and code. Pages: IBM MQ 9.4, q101880_, q101890_, q101830_, q101840_, q101900_.

P1 Both kinds of marks: undefined (IBM, READ of a shorter record) and not known (MF, `CBL_ALLOC_MEM`; EXEC SQL). For each: Buffer filled up to BufferLength goes on; one byte less is refused with the name of the item and the reason, before anything goes to the queue.
P2 BufferLength 0, equal to the item, greater than the item (refused as today), negative; as an item, COMP-5, a literal, `LENGTH OF`. Its own four bytes have to be known.
P3 What is only written is never asked for: Buffer, DataLength, CompCode, Reason, Hobj of MQOPEN, Hconn of MQCONN, IntAttrs and CharAttrs of MQINQ. The loop at the start of `mq::execute` reads all MQLONGs, outputs too, to check their type: how is the type checked now?
P4 The structures: only up to the end of the version in them. An MQMD of version 1 in an item of 364 bytes whose rest is unknown goes on; an unknown byte within the version is refused. An item shorter than the structure, in a longer record, works as today.
P5 After the call: exactly what was written is known. MQGET of 5 bytes into 20: byte 5 is known, byte 6 is as before; a call which fails writes what the page says. Without `defines` in `set_bytes` and `set_long` the marks stay: a program for each.
P6 The argument is part of a record: a neighbour in the same record, a table element, `R1(1:5)`, an item in LINKAGE, BY CONTENT. Only the bytes of this call count, not the record.
P7 The check is left out only where the call is executed here: not without `[mq]`, with `[[calls]]` for the name, with a program or ENTRY of that name, or for a call which the mode refuses. The name in an item, in small letters, with spaces at the end.
P8 Run and compiled say the same words at the same place, with a client in the tests which both can use. Java still refuses, and a row says so.
P9 DL/I and OpenTP1 give what they gave (later slices). Lint and graph too: LKP-153 and DFL-834 are not changed here, and the text says "not yet".
P10 Told: mf-library-memory.md:326, mf-linkage-parts.md:98, communication.md:314, and the guide page on programs that stop: who is affected (programs which stopped at the CALL), the bytes behind a message of MQGET, which stay unknown, with an example which a test runs; en, zh, ja.
P11 (feasibility-checker, 2026-12-31) MQGET: MsgToken of an MQGMO of version 3 is asked for only with MQMO_MATCH_MSG_TOKEN (MQ94 356, 358), and none of the six selection fields with MQGMO_MSG_UNDER_CURSOR or MQGMO_BROWSE_MSG_UNDER_CURSOR (355), also with the first value of MatchOptions.
P12 What was written is not found by comparing with the bytes before: an output equal to the old, undefined bytes (spaces in ReplyToQ, a zero) is known afterwards, also with MQRC_TRUNCATED_MSG_ACCEPTED, a warning. A program for each of MQMD, MQGMO, MQPMO and the arrays of MQINQ.
P13 (design-reviewer, 2026-12-31, missed before) An output which is an MQLONG of its own and which the client does not write after MQCC_FAILED ("other parameters are unchanged, except where noted", MQ94 846): DataLength of MQGET, Hobj of MQOPEN. `Library::get` and `open` (description/src/mq.rs) begin with 0 of their own, so the program gets a 0 which nobody wrote, and it counts as known. Undefined before: its use after the failure has to stop, as MQI-018 and MQI-024 have it; 77 before: stays 77. Rows for both, with 2033 and a failed MQOPEN; the cell "MQOPEN, output not known, not written: none" of the matrix is not true.
P14 (the same) Hconn after a failed MQCONN or MQCONNX is undefined by the page (638, 641, 643; not 640; 658 says it of MQDISC only for z/OS, elsewhere MQHC_UNUSABLE_HCONN is set): what does the program get, and is it known? A row.

For the code (no return):
- Expiry can be more than 999 999 999 where the queue manager does not enforce the limit (395), so "no value of these fields" is not strictly true of the filler 1 019 435 685; say it, or fill Expiry with a negative number other than -1.
- DynamicQName at MQOPEN: with an ObjectType other than MQOT_Q it is certain that the name is no model queue, so it need not be asked for (446).
- First step stays `mq.sh` of T1228-fc: no program with a marked argument has come to the CALL yet.
- Round 2 (495aa13ae4), P13 and P14 answered. Look at DataLength for the filler BEFORE the refusal of a negative DataLength, else each 2033 ends the run with that message.
- `can_arise` with MQCONN: see what else it turns on or refuses in compiled programs which only CALL by an item (their output stays that of today); one such program in the unit test.
