# T1298 review points: FIL003, a plain WRITE beside a WRITE with ADVANCING (Micro Focus)

Study: `studies/T1298.md`, section 9. The dangers: a printer file reported, an affected file silent, two lists which drift apart.

P1 The comparing test (A3): does it compare the function of semantics with `ir::File::plain_write == WholeArea` for each file of each program, count what it compared, and fail when ir refuses a program it should have compared? It has a program for each line of the table in section 9, not only `file_cases.txt`.
P2 KEYBOARD or DISPLAY before a name with `MF:OC-4.1` and a version from Server Express, UFI029 at `unguaranteed`: line sequential, so silent; with plain `MF` the same program is reported.
P3 ORGANIZATION beside the directives: SEQUENTIAL"LINE", RM and RM"ANSI", SEQUENTIAL"ADVANCING", each with no clause, SEQUENTIAL, RECORD SEQUENTIAL and BINARY SEQUENTIAL. RECORD SEQUENTIAL with SEQUENTIAL"ADVANCING" is reported.
P4 Format: RECORDING MODE V, RECORD VARYING, RECMODE"V" and "OSVS", OCCURS DEPENDING ON below a group and in the second record: silent. RECORDING MODE F with OCCURS DEPENDING ON, and RECORD CONTAINS 2 TO 4: reported. CHARSET"EBCDIC": silent.
P5 Is the phrase found by the words of the `writeStatement` itself? `WRITE R FROM R-AFTER`, and a PERFORM WITH TEST AFTER in a phrase below it, are not ADVANCING; `AFTER 0`, PAGE and a mnemonic-name are. TAB and FORMFEED are refused by run ("not supported"): does the design say what the lint does there?
P6 Names (D4): "/dev/stdout", "//dev/stdout", "LPT1", "lpt2", ":CO:", "stdout", ">cat" are silent, also as the word in ASSIGN TO EXTERNAL and as the literal in VALUE OF FILE-ID, which counts and not ASSIGN; "LPT1.txt" and "/device/a" are reported. Is `Program::name_of_file` asked, and do runtime and semantics share one test of these names?
P7 A name in an item, DYNAMIC, or mapped by dd_: reported, and the text says "if the file is on disk".
P8 GLOBAL: the phrase inside and the plain WRITE outside, and the other way; the remark stands in the program of the plain WRITE, and the settings are those of the program which describes the file. `R OF F` beside `R OF G`.
P9 EXTERNAL in one source: the phrase in one program, the plain WRITE in the other, both fixed: reported (FILES-1201). One of RECORDING MODE V: silent (FILES-1225). Names in another case follow `external_files_have_case`. The guide names the limit of D3.
P10 The text: is "keeps the bytes of before" left out for EXTERNAL, where the run stopped with UFI052? Does it say that LINE ADVANCING FILE gives other bytes and wants a name behind it? Both remedies are run as the message says them, and then lint is silent.
P11 Dialects: GC, IBM, ISO 1985 and RM are silent for the same program; MF with DIALECT"RM", which run refuses, has its answer in the design.
P12 check and lint, text and JSON: remark and info with exit code 0 in check, warning with exit code 1 in lint; `allow-next`, `allow-file`, `--rule FIL003=off`; the place in a copybook.
P13 run, compile and java print nothing of it: a row, not only the sentence.
P14 "No message tells it" in `docs/using/files.md` (en, zh, ja) is corrected, and lint.md, other-results.md and compiled.md say the same; no sentence says that every changed file is reported.
P15 `plain_record` in ir calls the shared conditions and has no second copy of them; the rows of T1217 stay green.
P16 (found in the design review) ASSIGN TO DISK FROM an item: `Program::device` is `None` there, so the condition for the last part of the text holds; LINE ADVANCING FILE is not understood before or behind DISK FROM. The remedy is left out, with a program.
P17 (found in the design review) A file in a method of a class: the program runs today and T1217 changes it; a row with check and lint.
P18 (found in the design review) An EXTERNAL file with both kinds of WRITE in this source and a description of variable format in another source: told although the bytes stay; named as a limit in design and guide.
P19 (found in the code review) ASSIGN TO DISPLAY or KEYBOARD without a name, plain MF: console output and input (HRLHLHPDF209), which run refuses and check takes with exit code 0. `Program::device` is Console, `name_of_file` is Unknown, so it is told as a file on disk. Go through each form which run refuses and check takes: RECORDING MODE U (documentary, HRLHLHPDF40J: told) and S too.
P20 (found in code review 2) PRINTER? with plain MF: sjz1742952238557 is about compiling WITHOUT DIALECT"RM" and says that it "will not be treated as" a printer. The silence needs another reason than "a printer".
