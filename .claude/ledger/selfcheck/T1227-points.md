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
