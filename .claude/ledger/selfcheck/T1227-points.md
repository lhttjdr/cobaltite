# T1227: what the review of design and code will ask (from the study)

P1 Each pair of GC, IBM, ISO 1985, MF, RM in both directions, in run, compiled (IBM with CBL DYNAM) and Java; a refused way is named.
P2 Values 7, -5, 0, 9999, 70000, and a CALL where nobody names RETURN-CODE.
P3 Compiled, IBM caller: nothing behind RETURN-CODE is overwritten; the row shows the item behind it.
P4 Byte order: two registers of one size but another order are not copied. Which rule files give that?
P5 One function in ir says whether to copy or to move; no list of dialects.
P6 The status of the run: STOP RUN and GOBACK of the first program after such a CALL.
P7 Three levels: GC calls IBM calls GC; a nested program; CALL ON EXCEPTION; recursion.
P8 CALL RETURNING between dialects keeps its messages.
P9 MF as caller: message and moment in run and Java (D3); the marks of UCA051 and UCA053 (A3).
P10 The files of T0702: GC reads a relative and an indexed file which an IBM program of the run has open, in run and Java.
P11 Guide in en, zh, ja: compiled programs gave 1792; who has to compile again.
P12 Control: copy instead of move; which row turns red in each of the three?
P13 IBM calls GC, compiled, -5: the bytes of WORKING-STORAGE stay.

## Design review, round 1 (2026-12-30): RETURN. Programs: ~/.cobaltite/scratch-moved/T1227/review

P14 (cause: told) CALLS-1749 stops programs which run right today, and nothing tells it. Study section 5 says "Nothing which is right today changes", there is no "Affected" in the task file, and the `told` line has only "GC calling a program with RETURNING". Two kinds: (a) the MF header PIC S9(9) COMP-5, RETURN-CODE read: 7 with run, 0 compiled; (b) the same CALL where nobody reads RETURN-CODE: `back`, status 0 with run (folder n) and, by the code, compiled too: a program without any fault for its user. Write "Affected" with the message, earlier result, result, what to do, and the text of the guide (calls.md, other-results.md; en, zh, ja, an example with the CALL before and after). A row for (b).
P15 (cause: told) Java, a caller of Micro Focus and a called program of GC or ISO 1985: runs today and gives 7 (CALLS-1746 a), and stops then. Not in "Affected" and not in `told`. The self-check says "remedy: none": say in the guide that no way executes this pair.
P16 (cause: refusal) The remedy was tried for 1749 e alone, S9(9) COMP-5. For d, PIC X(4), RETURNING with an item of the same description is refused before the run: "V after RETURNING has to be a number" (folder d). With a numeric item it runs (V PIC 9(4), '0042': 0042). The guide and row say so: RETURNING with a number; and what is left for a header whose item is no number, a group for example: no remedy but to change the header. Try b, c and d with it, run and compiled.
P17 (cause: when) `ByValue::Integers` is ISO 1985 too (ISO1985.toml extends GC): an ISO caller of MF with such a header gives status 7 today (folder f) and stops then. The page and CALLS-1749 name GnuCOBOL alone. Add it to both.
P18 (cause: question; missing cells) Pairs of P1 without a line in the matrix: ISO 1985 calls RM (crashes today as GC does), ISO 1985 and MF both ways, MF calls RM, IBM calls RM (right today: 7, the two are alike), RM calls the others (URR042). And how the program is called: by an item, a pointer, an ENTRY of a program whose header has RETURNING. One line each; ISO 1985 with RM belongs into CALLS-1743.

Read and right: `is_same_number` by kind and size; the three places; A3; the MOVE for 70007; X(4) and S9(4) COMP of a header do not reach the copy any more.
Outside the task: IBM with TRUNC(BIN), MOVE 12345 TO RETURN-CODE gives 2345 in one program alone (rules.rs, `ReturnCode::Binary4` does not ask for TRUNC).

## Code review, round 1 (eaf94b798, 2026-12-30, by reading; nothing of the new code has run): RETURN. Programs in ~/.cobaltite/scratch-moved/T1227/review-code, tried with the executable of main of 12-30 12:41

P19 (cause: valid; missing dimension: an item whose length varies) `refused_returning_item` (ir/calls.rs) asks `item.size`, the largest length; `leave` copies `given`, which has the length of now (`self.range(from)`). Header RETURNING R, a group with OCCURS DEPENDING ON, caller GC, called IBM or MF:
  (a) odo7 (N PIC 9, T PIC X OCCURS 1 TO 7, N = 3: 4 bytes now, 8 at most): main goes on, `back`, status 0. New: stops, "R has 8 bytes". A program which runs today stops, and Affected says "the same with 4 bytes: runs as before".
  (b) odo3 (OCCURS 1 TO 3, N = 1: 2 bytes now, 4 at most): main crashes in copy_from_slice. New: the sizes are 4 and 4, so it is not refused, and lib.rs:1841 copies 2 bytes into 4: the same crash.
  Ask with `given.len()`, which `leave` has already, and name that length in the message. Rows for both under CALLS-1749 and 1755; a line in the matrix. The comment at lib.rs ("which have to be as many") is then true.
P20 (cause: claim, told) The guide is untrue for Java: calls.md "A program gets the RETURN-CODE of the program which it calls as a number, also where the two have different dialects" and "The other way round, a program of another dialect which calls one of Micro Focus, runs"; the compatibility README "in run, compiled programs and Java". GC or IBM calls a program of MF with `GOBACK GIVING 7`: run 7, Java 0, status 0, no word (giv-gc, giv-ibm). The author found it and noted it under Notes for others, but no user is told. The defect is of main and need not be corrected here: a "not yet" for Java in calls.md (en, zh, ja) with what to do (MOVE 7 TO RETURN-CODE and GOBACK in the called program), the README line not wider than that, and a row marked defect with a case `java wrong`.

Judged by the points: P1 to P7, P9 to P18 answered by reading, P14 but for P19 a. P8: messages of CALL RETURNING are as before.
"No program which runs right with run stops": holds but for P19 a. All other pairs with a header RETURNING and a CALL without it are refused before (IBM and MF as callers: "B has RETURNING, but is called without it"; a called GC program: refused in the header), tried.
Compiled: 4 bytes no longer go into 2. The copy stays only for equal size and kind; else cbl_move_to with the size of the caller's own RETURN-CODE. The branch of the system area was right before; no other place in emit.rs writes RETURN-CODE of the caller when a program comes back.
policy_of_file.rs: the new expectation is right: run and compiled stopped at this CALL before (cases-before.log, 1746-a), Java alone went on.
CALLS-1749 and 1753 `wrong` for compiled: told in calls.md, three languages ("A compiled program goes on without the phrase, and does not have the value of the item in RETURN-CODE: not yet as with run").
