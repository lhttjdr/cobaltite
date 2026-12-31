# T1278: points of the review (feasibility-checker, part A of the study and its section Checked)

P1 `CALL "P1" USING x10 RETURNING results` beside `P1 IS PROTOTYPE`, as in article 27962: does it run in run, compiled and Java without a message, P1 in a second file and in the same source?
P2 The second CALL of the article (an argument too many): UCA030 before anything runs, and do the words say program prototype, not "call prototype"?
P3 STR-043 (`structure_cases.txt`): is its output still 0012 in all ways?
P4 D2: the program in the same source, an argument too many, runs today: does it stop with UCA030, does the guide (en, zh, ja) say who is affected, and was `UCA030=unguaranteed` tried?
P5 D4: which rows have a CALL whose result depends on the prototype for BY VALUE, for the call convention 1024, DELIMITED, a numeric literal and RETURNING? `Prototyped` takes all five; each has to stay UCA037.
P6 D4 the other way round: BY VALUE written in the CALL and in the prototype: does it run?
P7 `PX AS 'P1'`: is `CALL "P1"` checked, and `CALL "PX"` one without a prototype (D5)? With CASE and with NOCASE?
P8 `$SET PROTOTYPE"REQUIRED"` and only IS PROTOTYPE: is COBCH1956 still told, and by which words of HRCDRHCDIR7K?
P9 A contained program P1 beside `P1 IS PROTOTYPE`, `CALL "P1"`: is it left unchecked, as the CALL reaches the contained one?
P10 IS EXTERNAL and IS PROTOTYPE of one name which differ, and two program prototypes with one AS: UCA032?
P11 A name in an item: still no check, remark CAL002?
P12 UCA037 stays for D4 only: are its `what`, `why` and value right then, in calls.toml, Unspecified.java, the inventory and unspecified-behaviour in three languages? `unchecked` was wrong.
P13 `compatibility/README.md:165` and `execution.md:190`: do they say that a level below 12 reads the form and only `--strict` tells it?
P14 Is article 27962 in `reference/` with its line in SHA256SUMS, and is it cited by a test?
P15 (design review) Same source, a parameter of a class which the rules do not name (PIC A(4), argument PIC X(4)): runs today, UCA034 afterwards: row, table of what stops, text of UCA034?
P16 (design review) Same source, a numeric parameter and an argument described otherwise (a group, PIC X(4), 9(9) for S9(9)): runs today, UCA030 with COBCH1059: row, table?
P17 (design review) IS EXTERNAL X(10) and IS PROTOTYPE X(8), argument X(10): fits both, runs today: why UCA032? HRLHLHPDFX02, format 3: the call prototype "will be used ... to determine the validity and nature of CALL literal statements".
P18 (design review) CASE, `P1 IS PROTOTYPE`, a contained P1, CALL "p1": does `contained` find it (`called` is in capitals, `call_name` is not)?
P19 (design review) What cannot be compared (X10 (1:N)) runs: who tells it? And why is a numeric literal BY REFERENCE, which takes nothing either, UCA035?
P20 (design review, round 2) `of_library` (semantics calls.rs:3170) drops `misused` when the called program is among the files: how is CAL002 told then in the rows, where P1 is given?
P21 (design review, round 2) ANY and REPEATED in a program prototype: the same syntax rule as DELIMITED (format 2 only): refused, or run and told? Rows?
P22 (design review, round 3) ANY with an argument of another class (PIC 9(4) for X(4)) and REPEATED with two arguments, P1 in the same source: both run today; with the first remedy of the message they are UCA030. Only IS EXTERNAL keeps them: do the message, the table and the guide say so, and is each remedy tried on these two?
For the coder: `ir/src/lower.rs` 1994 to 2010 and 2942 search `issues` by node or id: the new remark at a CALL or an argument must not be taken there for a reason to refuse (rows 1994, 1996 by run).
For the coder: in the guide, "REPEATED with more or fewer arguments ... with IS EXTERNAL it does what it did" holds inside the range integer-1 TO integer-2 only; outside of it IS EXTERNAL gives UCA030 too.
Verdict on the rows changed by the code (design review, 6dad4898fe against 7558e79054): CALLS-1995, 1997, 1998 and 2005 right (1997: run --strict ends with status 1 and starts nothing, tried; 2005: "5 is binary, but V of P1 is DISPLAY" is there without the check of the prototype too). CALLS-2007: the stop is right by D4, its message is not, see P23.
P23 (design review, round 5) A convention of the program prototype which is not supported (8): UCA037 says "say it in the CALL, or describe PX by PROGRAM-ID. PX IS EXTERNAL". Both are refused as not supported (tried: CALL RMC "PX"; IS EXTERNAL). What does the message say then, and was that remedy run? (Without the mnemonic name in the header of the prototype the CALL takes nothing.)
P24 (code review, round 1) A CALL which does not fit and is never reached, P1 in the same source: BY CONTENT for a parameter BY VALUE (UCA030) and an argument which would take BY VALUE (UCA037) ran to the end before, and stop before the run now. Do the guide (row of UCA037: "refused, or ended at the CALL", en, zh, ja) and the design table say so, as a rule and not as a list?
P25 (code review, round 1) What does not fit and is not named in the row of UCA030: a pointer for PIC X(10) (ran, reached), another phrase than the prototype. Does the row state the rule (whatever does not fit), with the kinds as examples?
For the coder (design review, 5d11bda27a; not a condition): "Whatever does not fit is refused before anything runs" in the guide (en, zh, ja) and the design is without exception, while PROTOTYPE"WARNING" and "INFO" let it run, as the next section and the last rows of the table say: add "but with PROTOTYPE"WARNING" or "INFO", see below".

Note of the PM, 2027-01-01 03:07: the code reviewer read a31a76e6d6 too (words, one row, two test programs) and found it right, on condition of a green log: T1278-logs/unit.log is of that commit, 67 binaries, 0 red.
