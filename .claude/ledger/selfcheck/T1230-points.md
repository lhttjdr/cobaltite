# T1230 review points: bytes behind a short record after SORT, MERGE and RETURN

Study: `studies/T1230.md`; table `T1230-matrix.tsv`.

P1 Fixed or variable is decided by the SD, not by the file of USING. Which condition says it, and is it the same in run, compiled and Java (`smallest == size`)?
P2 Slice 1: FILES-1113 has a value worked out from the page (`56` and two spaces in 9(9) COMP), not copied from our output, and names X3.23-1985 XI-17, with the sentence that IBM is silent.
P3 A web search was made and recorded before the point is called settled or unsettled for IBM.
P4 MERGE, and GIVING a longer fixed file: the same rule, a row each. MF: HRLHLHPDFC04, HRLHLHPDFA01. GC as cobc.
P5 A record of USING longer than the SD, and one shorter than the smallest of a variable SD: as today.
P6 The limit in design/files.md:214 and the row state `defect` go; T0948's page names (p. 444) are corrected where they stand for case 1.
P7 Slice 2: marks at RETURN for RELEASE of a shorter record, for RECORD VARYING, for OCCURS DEPENDING ON; V1, V3 stop with the words of READ but naming RETURN; IBM and HOSTFD (UFI041 at its levels).
P8 The next RETURN of a longer record takes the marks away; AT END; a second SORT; RETURN of another SD; SAME SORT AREA.
P9 The marks are not forgotten by what goes before RETURN, SORT and MERGE (T1228, T1125), and those of other records are not lost by it.
P10 INTO with several descriptions follows p. 444 rules 1 and 2 (T0948 slice 2); only one of the two tasks changes `got_record`.
P11 MF without HOSTFD, ISO:1985 and GC give the bytes of today.
P12 Who stops from now on is in the guide beside READ (other-results.md, read-into.md), with a remedy tried with an SD, en, zh, ja.

## Code review, round 1 (82f399c39, read with 5a4c471be of T1226 on it; by reading, programs tried with the executable of main, no pool): RETURN, words of the guide only

Right: X3.23-1985 XI-17 rule 1, XI-20, XI-9 and XI-12 rule 12 read in the PDF, HRLHLHPDFC04 and HRLHLHPDFA01 (ED 2.1 en) too: space filled on the right, for an SD with records of one length. The values follow from it: X"35362020" = 892739616, X"39393939" = 960051513, 12 digits of 9(10)V99; X"353620" is no packed number. No code of the product changed. "Not yet" of an SD with records of several lengths stands in en, zh, ja, and the guide test pins it (089273961600, IBM and HOSTFD). The three languages say the same; the programs are compared by the test.

P13 (cause: claim, when) read-into.md, "What to do": "the program shows `000000005600`" and "This program shows `000000005600`" name no dialect, in a section for MF, ISO:1985, IBM and GC. Tried: ISO:1985 shows 0000000056.00 for both; GC shows 0000000000.00 for the first (INTO takes the characters of the binary record, so the remedy makes a right result wrong) and refuses the second (`select s assign to "s.wrk"`). Say: with IBM and MF; ISO:1985 with its point; with GC nothing is to be done, as the program shows 56 already. en, zh, ja; ISO:1985 for both remedies into the guide test (only the log has it).
P14 (cause: claim) "A binary or packed item in it then has the bytes of spaces, and the number is not the one ...", and further down only a packed KEY stops. A packed item which is no key stops too, where it is used: SD group with k pic x(2), n pic 9(3) comp-3, MOVE N: "N does not have a valid number in it, but X"2020"" (IBM, MF). Say: a binary item has another number; a packed one has none, so the run stops at the SORT if it is the key, else at its use. A line in the guide test.
B1 (binding) "The key has to be in all of them": the message is `R is not in all records of S` (tried with `key r`); no line of this test has it (FILES case at file_cases.txt:20335 has it for another file). Add the run, or name that row in the comment.

## Code review, round 2 (5a4c471be..18a825ebf, 2026-12-30, by reading): PASS
P13, P14 and B1 answered in en, zh, ja alike: each remedy and value names its dialects, GC has nothing to do and the page says why the first remedy is wrong there; the packed item stops at the SORT or at its use; the refusal for a key which is not in all records is quoted. Each has its run in the guide test (ISO:1985 for both remedies, GC for the first, not-key in three dialects, key_in_one with run, compile and java), and round2.log has the same programs in the three ways. The parts of T1226 in this diff are not judged here. The tests have not run.
