# T1223 review points: names as written with CASE; the file name; UCA052, UCA021

From studies/T1223.md and selfcheck/T1223-matrix.tsv, before design and code. Expected results come from the pages, not from our output.

P1 Each matrix line whose change is not `none` has a row, with run, compiled and Java, literal and item, with and without phrase.
P2 "SUB" for `PROGRAM-ID. sub.`: a CALL without phrase ends the run, one with a phrase executes it, SET TO ENTRY and ADDRESS OF PROGRAM as for `"sub"` in quotation marks. A CALL before does not change a CALL after it.
P3 Two files: caller NOCASE and program CASE, and the reverse, with and without FOLDCALLNAME.
P4 No level of UCA082 changes a CALL, CANCEL or SET with CASE. `unguaranteed` gives no warning there and Java takes the program. Rows 1308, 1309, 1310, 1352, 1403, 1432, PRT-052, 053 need another point or go.
P5 What stays of UCA082 (NOCASE, FOLDCALLNAME"LOWER", capital letter in SET TO ENTRY, ADDRESS OF PROGRAM) keeps code, words, page and remedy; its text no longer speaks of PROGRAM-ID or CASE; the inventory and Unspecified.java agree.
P6 File name: which program of a file with several; a contained one never; a name which a program, an ENTRY, a routine or the description has goes before it; both names of one file (D3); extension or folder in the name ("abc.gnt", "c:\programs\abc"); letters on UNIX and Windows; `END PROGRAM`; a source from standard input or a copybook.
P7 File name in all readers: run, compiled, Java (class names), check, lint, graph, CANCEL, and the refusal "there is no program". Only Micro Focus: IBM, GnuCOBOL and the others do not change, each with a row.
P8 A program which has ON EXCEPTION and runs it today because only the file has the name now calls the program: guide with message, old and new, remedy, tested.
P9 Programs which stop newly (`sub` called as "SUB", caller NOCASE) are in the guide in en, zh, ja with the same letters and NOCASE as remedies, each run by a test.
P10 Prototypes `f`, `pp`, AS, MAPNAME, TRUNCCALLNAME, entryCallback, WHENEVER ... DO CALL, OpenTP1, DL/I, MQ and unit tests: each has its row of the matrix.
P11 Evidence: article 480 is called an article of the vendor without a run; the pages for and against, JAVA-CALLABLE, the Japanese sentence on contained programs and the two articles on Windows are recorded.
P12 UCA052: DISPLAY, MOVE, CBL_WRITE_FILE, CALL by item BY REFERENCE and BY CONTENT, MFU_ASSERT_FAIL show the bytes from before; a buffer without a value is still not known; UCA059 beside it stays.
P13 UCA021: the remedy of the message is tried as it is written, in each way which supports the convention; for INVOKE with RETURNING and a header with 1024 the message names it only if it holds there.
P14 Slice 4: a search shows no `Reading`, `settled`, `name_in_capitals` left without a use; `results_of_run` has no difference to slice 3; META version and the class list of Java are right.
