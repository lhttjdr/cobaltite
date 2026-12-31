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
