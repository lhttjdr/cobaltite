# T0048 slice 1 review points: what a CALL uses of a record with undefined bytes (IBM)

The danger is on both sides: a valid CALL stops today, and undefined bytes must not be read in silence. Programs: `~/.cobaltite/scratch-moved/t0048-study/p`. Study: studies/T0048.md, slice 1.

P1 `CALL 'SUB' USING R3` with a parameter as long as R3, shorter, and longer. Which length counts: that of the argument, of the 01 of the parameter, or the most of OCCURS DEPENDING ON or UNBOUNDED in it?
P2 How is the program called known in each way: a literal, a name in an item, ENTRY, a contained program, a separately compiled one, `[[calls]]`, one which is not there with ON EXCEPTION? Where it is not known, does the CALL still stop?
P3 A program called which passes the parameter on, with a longer one in the third program; one which reads behind it by A(1:N) or a subscript without SSRANGE. Is that told, or read in silence?
P4 Addresses: ADDRESS OF the parameter in SUB, or in another program of the run which never sees the record. Is `refused_calls` left as it is, and does the design say so (slice 3)?
P5 Two arguments of one record, one all read and one with undefined bytes; R(1:3), a subscripted item, one whose subscript is itself undefined; BY CONTENT and BY VALUE beside BY REFERENCE; OMITTED. Is only the bad one named, with its own name and not "F"?
P6 After the CALL: the marks behind the argument stay, those of the argument go. DISPLAY R afterwards stops; with SUB filling its longer parameter (T0468)?
P7 The record of a GLOBAL file and a contained program: that CALL still stops (`options.rs:793`, 760). Is the condition for GLOBAL apart from the one which changes?
P8 The other callers of `call_uses`: INVOKE, LINK and XCTL with COMMAREA, functions of the user, routines of the library, and for MF the RELATIVE KEY after a lock (`numbers`, UFI037) and HOSTFD (UFI041). Each gives what it gave; a row for each.
P9 Run, compiled and Java from one place, stopping at the same statement with the same words. Each existing test which pins today's stop (UKC-025; `options.rs` 727, 759; `files_and_calls.rs`) is changed with a page, not dropped; `undefined-passed-ibm.cbl` passes all of R and still has to stop.
P10 `design/unknown-contents.md` (CALL, Refusals), the comment of `call_uses` ("the whole record is used then") and the guide tell the new rule in en, zh and ja.
P11 SUB describes 3 bytes and passes A on to SUB2 with 6, by a literal, by a name in an item and from a contained program: does the CALL of SUB stop? No way checks a CALL inside SUB. Does the reach end for a program which passes A(2:) to itself?
P12 CALL of a program which is not there, with and without ON EXCEPTION, literal and item: does ON EXCEPTION run now, and does a CALL which `[[calls]]`, DL/I or MQ answers still stop?
P13 A parameter with 01 B REDEFINES A longer than A, OCCURS DEPENDING ON, UNBOUNDED (Java lets this one through); more arguments than parameters; a program of CICS, whose arguments shift by DFHEIBLK.
P14 Slice 2: does a run with SET ADDRESS OF and a CALL with a record of one length still start (`g/keepone`)? Does compiled arithmetic stay inlined?
P15 (design review) Java: each question "does a program behind the one called pass its parameter on" asked for the argument of THIS CALL alone: a CALL by an item with a longer program which is never called, a chain which passes something else, A(1:N) within its length. Does the message say what is true?
P16 (design review) A place taken out of `call_forgotten` is also read by `looks.rs` (`read_by_looks`): RETURNING E(I) in PERFORM VARYING I in Java still translates?
P17 (code review) The item of RETURNING is a group with OCCURS DEPENDING ON whose number is outside of it: do run and compiled take the marks from the same bytes (those it has now), or from its maximum length?
P18 (code review) Each thing which the guide names beside `[[calls]]` (DL/I, MQ): a row, and a test or `read` with the reason? Each remedy of the guide run as it is written, also in Java?
P19 (code review) What the guide says of Java for a longer parameter: by a literal, by a name in an item, and where the program called does not use what is longer?
