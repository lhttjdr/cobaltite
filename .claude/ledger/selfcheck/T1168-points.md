# T1168 review points: GnuCOBOL, a counter of INSPECT, STRING, UNSTRING which has too few digits

Written from the brief, NUM-691, STF-360, the code of main (`statements::put_integer`, its callers) and `returns.tsv` of T1133 and T1126, before the design was read.

P1 Usage of the counter: DISPLAY, COMP, COMP-5, COMP-X, BINARY-CHAR/SHORT/LONG, COMP-3 (even and odd digits), COMP-6, COMP-1/2: is the result of each a measured line, and are "cut to the digits", "cut to the bytes" and "keeps the old value" told apart by it?
P2 -std and options: `binary-truncate` (default yes; -std=mf, ibm, mvs and others no, guide of cobc), `binary-size`, `-fno-trunc`, -debug. `run.binary = "bytes"` of GC+MF, GC+IBM, GC+MVS: 11 into `PIC 9 COMP` there and by default. By which rule key is it switched?
P3 Each statement by itself: INSPECT TALLYING (adds to the counter), POINTER of STRING, POINTER of UNSTRING, TALLYING of UNSTRING, COUNT IN. Is one rule taken for all because one was measured?
P4 The counter during the statement: STRING with POINTER P PIC 9 at 9 into 12: is the position cut only at the end, or after each item, so that later items go to another place? INSPECT with one counter in two TALLYING phrases: 95 + 5 + 7. UNSTRING whose P is also an INTO field.
P5 The next statement: a P cut to 0 or 1 is used again (STRING in a loop, UNSTRING until P > n): 0 is ON OVERFLOW, 1 writes over the beginning. Is that a row, with the loop that never ends on cobc?
P6 ON OVERFLOW and NOT ON OVERFLOW: which is taken when only the pointer does not fit? Is the pointer written after an overflow too?
P7 Sign: a signed counter, SIGN SEPARATE and LEADING, a negative start of INSPECT TALLYING (-5 + 11), an unsigned item with a sign in its bytes. The sign after the cut (T1133: half byte of COMP-3 with an even number of digits, NUM-629).
P8 Decimals and scale: `9V9`, `99P`, `P9` as a counter: does cobc take them, does the parser or `check` refuse them, is it told?
P9 The other callers of `put_integer`: LINAGE-COUNTER, RECORD DEPENDING ON, the length after RETURN, statuses of CBL_ routines and RETURNING, JSON/XML COUNT, SQL. The new rule must not change them by accident; each is named with its result or "not of this task".
P10 Other dialects: MF, IBM, ISO, RM still stop with "P is too small for 11", at the same place, with the same words. Is the rule a key of the rule files (GC only, and which GC+x), with `rules --why` and its evidence?
P11 Every way: interpreter, `cobaltite-native`/llvm (`strings.rs:40`, `lib.rs:1986`), Java. One function for the cut, or three copies? Is a program which `check` warns about (`check.string.pointer`, IBM and MF text) told anything with GC?
P12 Existing programs: what ran and stopped, runs now and gives a wrong-looking number. Does the guide (en, zh, ja) say who is affected, old, new, and what to do; is `--debug`/EC-SIZE of cobc mentioned if it stops there?
P13 Proof: is the probe in `design/probes` complete (program, generator, output, cobc version), can a line of it be run again here with the same result, and does each row name the line it rests on? No row expects what our code gives instead.
P14 The brief also takes over ten lines of found.md (ADD ROUNDED to COMP-3, P, large literals, MOVE of the half byte F, BINARY-LONG UNSIGNED, `MOVE N TO N`). Is each said to be in or out of this design, and does any of them change a result that the counter rule relies on (ADD of INSPECT is an addition)?
P15 Base: the design was written on the state of T1133; do its rows, ids (STF-400 to 422, NUM-691) and the "Known limits" text still fit main?
