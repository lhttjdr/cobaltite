# T1318: review points (feasibility-checker, 2026-12-31; study section 9)

P1 Is the cut at one place for every kind of file (the private constructor of `CobolFile`, `KeyedFile` by inheritance), and not at some calls of `java/src/files.rs`?
P2 Does it take the same characters as `trimmed_name` (`runtime/src/outside.rs:115`): space and x"00", at the end only? `" o.dat"` and `"a b "` keep the others (D03, Y11).
P3 Hitachi (`cutAsWritten`: the name ends at the FIRST space or null): the same result as before for `"a b"` and `"a "`?
P4 A name of only spaces, literal and `z"  "`: the words of `run` in MF, IBM and ISO 1985, status 31 in GnuCOBOL; at OPEN OUTPUT, OPEN INPUT and DELETE FILE, with and without FILE STATUS (Y03 to Y07)? The row closes T1210.
P5 DISK FROM an item of spaces still takes the name after SELECT (Y13).
P6 A literal beyond ASCII with a space at its end goes by `to_open`, not by the constructor: a row (Y10)?
P7 `"stdout "`, `z"stdout"`, `":CO: "`, `"LPT1 "`: do FILES-1371q and 1371u run in Java now, no longer `n/a`, and is the second cut for LPT1 in `CobolFile` of t1298 gone?
P8 The mapping: `"myf "` with `dd_myf`, `DD_myf` and `DD_MYF` finds the variable (D13), and messages show the name without the space (D17).
P9 SORT USING and GIVING, DELETE FILE, VALUE OF FILE-ID, indexed, relative and EXTERNAL each have a row or a reason (D09, D15, D16, D18, D20).
P10 Pages: Micro Focus rests on the filename area (`hul1742952286914`, BKFHFHEXFHS007) and `compatibility-guide-12.htm`; IBM and ISO are told as not settled. Does no sentence say that a page tells it for the literal in ASSIGN, or that no page of Micro Focus was found? Is the search in `docs/evidence/README.md`, with "no web search" unless one is made?
P11 Guide (en, zh, ja): a Java program opens another file than before (OPEN INPUT gives 35); is the renaming tried by a test?
P12 Slice 2, graph (`assign_of`): `"o.dat"`, `"o.dat "`, `z"o.dat"` and `"o.dat" & x"00"` are one file node; a blank name is none, and by the rule of the lowering, not by a third cut of its own?
P13 EXTERNAL with `"o.dat"` and `"o.dat "` is still refused in all three ways (D21): is that told as not yet?
