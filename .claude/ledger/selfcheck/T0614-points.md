# T0614 review points: slices 1, 2a and 2b (Hitachi programs run)

Rule: `HITACHI-run.toml` gets each value which a page tells and a program has shown; what no page settles or no value fits is refused by name. From studies/T0614.md (second version), before design and code. H = 3021-3-602-50, X = 3021-3-605-60, S = ISO/IEC FCD 1989:2001. The programs of the study (`~/.cobaltite/scratch-moved/T0614/r2/`, `feas/`) become rows, with the result of the page.

Slice 1

P1 Each value of section 3 has its page in the file and in `[evidence]`, and a row or named test with the example of the page. A value taken from S, or from no page (data-without-value, configuration, length-digits, zoned-moves, performs-left), is not called "manual".
P2 The same in run, compiled and Java, with HITACHI and HITACHI64: + - * up to 30 digits, INSPECT with all 12 texts of H 94 to 96, SEARCH VARYING (item, index of another table, own index, at the end), OCCURS DEPENDING ON as receiver and sender, 88 with JUSTIFIED and edited, NUMVAL with the comma, collating sequence of a contained program.
P3 COMP, COMP-4, BINARY, COMP-5, COMP-X are refused before anything runs, with the reason (H 824): WORKING-STORAGE, LINKAGE, table, type, file record, BINARY-LONG. An index and RETURN-CODE run: can a program see their bytes?
P4 The new key for the order of COMP: IBM, MF, RM, GC with its layers and ISO1985 have a value and give what they gave. A rule file of the user without this key, or without one of the three keys which move into SELDOM_NEEDED, and without `extends`, still runs what does not need it.
P5 Without `run.arithmetic`: `/`, DIVIDE with each form, `**`, and a product over 30 digits are refused before the run, in IF and as an argument too; the words are not those of RM ("18 digits are guaranteed").
P6 `display-numbers` is a point of scope HI: at the default DISPLAY of ANY number is refused, unsigned USAGE DISPLAY too, while RM keeps its exemption (statements.rs:1751). Accepted: 033, -012, +012, 012- for TRAILING SEPARATE, with the warning. What of numeric literals, RETURN-CODE, functions, an item inside a group, UPON a device, STOP with an item?
P7 NOT before `>=`, `<=` and their words is refused only where a later operand takes the operator over or a parenthesis follows. These still run: NOT before `>`, `<`, `=`; `A NOT >= D`; `NOT A >= C OR D`. Also in PERFORM UNTIL, SEARCH WHEN, EVALUATE.
P8 `string-operands`: reference modification of what UNSTRING takes apart runs (S 551), of the target of STRING is refused (S 542, rule 3); the message names S, not ANSI X3.23. The other dialects are unchanged. check tells the same as run.
P9 An item without a VALUE: X'00', told once; FILLER, a group with some VALUEs, SIGN SEPARATE, LOCAL-STORAGE. Used as a number it stops: does the text say that it has no VALUE?
P10 The byte of a negative number is 7n (NTSO0086, NTSO0442, EY430072): seen through REDEFINES, a group move and a record; positive 3n; leading and trailing.
P19 The sign of a zero (H 837, 838): -10000 moved to S9(4) DISPLAY and COMP-3, seen through REDEFINES, a group and a record, in run, compiled and Java; the same by COMPUTE, ROUNDED, and -0.1 cut to an integer; it is equal to 0 and not below 0. IBM, RM, GC and Micro Focus unchanged. By COMPUTE and the other arithmetic it is a registered point, refused by default: is it refused only where the sign can be seen (group, REDEFINES, record), as both readings are 0 for a number? At which place, and before what effect?

Slices 2a and 2b

P11 Each file is refused until 2b gives `files.status`: 2a alone opens none with the shipped rules.
P12 Names (H 124, 125, 129): a literal and an item are the path itself; an environment variable `DD_<name>` or `<name>` changes nothing; cut at the first space or X'00'; `stdin`, `stdout`, `stderr` refused by name, `STDOUT` is a file. A word which is no item is refused and names `CBL_`. The message of a failed OPEN shows the cut name. In SORT USING and GIVING too.
P13 Refused before anything runs, each with its page and a remedy that was tried: ADVANCING, POSITIONING, LINAGE, REPORT; variable records (VARYING, DEPENDING ON, different lengths, RECORDING MODE V, U, S); RECORD CONTAINS longer than the record. A WRITE without ADVANCING to a file with none runs. A CLOSE, OPEN or READ alone of such a file?
P14 Statuses: 30 for a short last record (H 183), what the record area, the next READ, REWRITE and CLOSE then do; 90 for a folder in all four modes (H 1084); a missing folder; 05, 10, 35, 41, 42, 44, 46, 47, 48, 49 as tried. IBM, MF, RM, GC unchanged.
P15 READ at the end without AT END, USE and FILE STATUS goes on (H 131 note 3, 132, 458); with NOT AT END it is skipped; the record area is undefined then (S 504, rule 15), so no row expects the last record in it; INTO moves nothing; the next READ is 46; 35 without FILE STATUS still ends the run. One place in run and compiled, two in Java: `done` of CobolFile.java and the READ without a test which java/files.rs:968 writes.
P16 SORT and MERGE with a missing file and FILE STATUS: refused by name, not "failed with the status 35"; without FILE STATUS and USE the run ends (H 247).

Both

P17 `three_ways` takes in the HITACHI programs of the tests: each line which differs is explained; `results.tsv` is left to the batch. Places which ask for the dialect by name and never ran for HITACHI: national.rs:859, calls.rs:1218, lower.rs:2590, intrinsics.rs:319. pointers.rs:276, dynamic_length.rs:26, national.rs:428, programs.rs:499 are corrected, not weakened.
P18 Told in en, zh, ja: compatibility README lines 90, 733, 737, execution.md:18 and 357, using/input/README.md:919, semantic-rules.md: what runs, what does not yet (division first), how to accept the display of numbers. FUJITSU stays refused as a whole, and the text says so.

Added by the design review (2026-12-30); P20 to P24 could have been named before

P20 -0 leaves an item by a MOVE to a GROUP: `MOVE A TO G` copies the byte `p` (MF, tried: scratch-moved/T0614/rev/a.cbl). Does the question for URR071 see that way, and with SIGN LEADING and SEPARATE?
P21 The record area after a READ that failed or came to the end is undefined (S 504, rule 15): what does a program get which uses it, now that READ without a phrase goes on? No use of it without a word (T1186).
P22 STOP with a literal: H 225 has stderr and KCCC2003R-I; main writes the literal to stdout and goes on.
P23 Usual forms whose rule has no value: USE ON INPUT, OUTPUT, I-O, EXTEND (run.files.declaratives-after-close), INITIALIZE of a group with DEPENDING ON, SAME RECORD AREA, ORD and CHAR: each a row and a reason, or a value from S. LOCK MODE, OPEN WITH LOCK and status 93 (H 190 to 195).
P24 Each commit alone: with which rule file do the rows run while HITACHI is refused as a whole (lines 1 to 6), and which row turns red when a later line gives the value?

Added by the code review (2026-12-30); P25 to P27 could have been named before

P25 A rule taken out of the flag of Micro Focus: what does a program of Micro Focus called by one of IBM do now at every place that reads it, UAR022 too? A user's rule file with all keys of yesterday and no `extends`: which programs stop, which change without a word (edited receiver), and which page tells the line to add (rule-files.md)?
P26 With `sign-of-zero = "dropped"` and `binary-byte-order = "big-endian"` together: USAGE INDEX and BINARY-LONG. `MOVE A TO RETURN-CODE` as the only use. `NOT <>` and `NOT UNEQUAL TO`.
P27 While HITACHI is refused as a whole: does each sentence of semantic-rules.md, unspecified-behaviour.md and using/hitachi.md hold for somebody who tries it today?
