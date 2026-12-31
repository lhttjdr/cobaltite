# T1258: what the review of design and code will ask (from the study)

P1 The bytes of the file are compared, not the status: sequential, relative, indexed; WRITE, WRITE FROM item and literal, REWRITE.
P2 MF without a clause, with RECORDING MODE F, with RECORD CONTAINS; IBM and ISO 1985 with RECORD CONTAINS.
P3 REWRITE after READ: the end of the old record stays (`AA345678`).
P4 Two WRITEs with N growing (`12345678` twice).
P5 A second, longer record of the same FD; an item of the record used elsewhere; the record as fields and as an area (A2).
P6 EXTERNAL file, OPEN EXTEND.
P7 Must stay: MODE V, records of several lengths (status 44), GC, line sequential, LINAGE, WRITE with ADVANCING, NCHAR and COMP-3 in the table.
P8 RELEASE and SORT GIVING with such a record: tried and said.
P9 Together with writeWhole of T1217: a file with mixed WRITEs has the same bytes in both ways.
P10 Bytes never set (FDCLEAR, records with undefined marks, HOSTFD): what does the area give, and does a refusal of `run` stay one?
P11 Guide in en, zh, ja with the remedy tried; design/files.md has the sentence once.
P12 Control: drop the cut from the condition; which row turns red?
P13 The line sequential file of IBM and ISO 1985 keeps the short record.

## Design review, round 1 (676064dba, 2026-12-30): RETURN. Programs in ~/.cobaltite/scratch-moved/T1258/review

P14 (cause: reader; missing dimension: the VALUE of the count) The number of occurrences is looked at only in the text which the design takes away: `r.text().substring(0, Cobol.occurrences(n, ...))`. With `area_text` alone the look is gone. Tried by changing the Java as the design says: N9 (N = 9 of 8), NSP (N no number), N0 with IBM (N = 0 of 1 to 8, URR060): run and Java of today stop with a message and write nothing; after the change all three WRITE, status 00, and go on. So a stop is lost and a wrong record is written without a word. `check_counts` (texts.rs:228) is there for it: before the WRITE, and behind the MOVE of FROM; also for REWRITE, and for a table in a table (`within`). Rows: N above, below (MF 1 to 8 with 0 is allowed, 2 to 8 with 0 is not), no number; URR060 at its default and accepted; WRITE, FROM, REWRITE; that nothing was written; the order beside a file which is not open.
   So A1 and A2 of the study ("the whole condition", proved) are not right: its programs had only valid counts. The trial `patched-*.tsv` has the same gap.
P15 (cause: question; missing dimension: where the count is) No program has N in the record itself, before the table, which is the most common form. IN1: `N PIC 9` in R, run `2xxxxxxx 2qqzzzzz 1p`, Java today spaces: WRITE FROM moves the greatest length then, so what is behind is that of the sender. A row for WRITE, FROM and REWRITE.
P16 (cause: told) The guide has to say what happens to the user's data, not only the bytes:
   - What stands behind the short record is often of an EARLIER record: LK writes `SECRET12`, then `AA` as `AACRET12`. Who gives the file to others has to know it.
   - The remedy is needed before EACH record is filled, not once (FILES-1311 has one WRITE): a row with two records in a loop. For REWRITE after READ it wipes what was read: say in which order (keep what is needed, spaces with the largest N, N, fill).
   - Files already written keep their spaces; a file which is extended or rewritten has both kinds; a comparison with an old file differs. Nobody has to write them again unless the end is read with a larger N.
   - RECORD CONTAINS, RECORDING MODE F, and for MF no clause at all: how a reader sees that it is about his file. Not affected: variable format, line sequential, GnuCOBOL, `run` and compiled programs.
   - The line of other-results.md on a record which is too short (status 44) stands beside it: say which of the two is for whom.
P17 Wording, binding: MF line sequential has no cell with a result (it stopped at a point): one with the point accepted. `patched` took `r.text()`, the design `area_text`: a row where the first record of the FD which is used is not the one written (FILES-1306 a has it if the 8-byte record is named first).

## Design review, round 2 (7b00e773f, 2026-12-30): PASS. P14 to P17 answered. Binding for the code

B1 The look at the count is a statement of its own only where the branch of `writes_whole_area` is taken; it stands behind `carried()` of FROM as well, and before what FDCLEAR does.
B2 The guide (en, zh, ja) has the four points of design/files.md, and the examples FILES-1319 b and d are run by a test.

## Code review, round 1 (61760c673, 2026-12-30, by reading; programs tried with the executable of main, /tmp/claude-1000/s/880630107846/scratchpad/T1257-review): RETURN, words of the guide and one row; the code is right by reading

P18 (cause: told, valid) Guide, en, zh, ja, "All records have one length: by RECORD CONTAINS n, by RECORDING MODE F, or with Micro Focus without any clause on the length". With Micro Focus `RECORD CONTAINS 1 TO 8 CHARACTERS` is such a file too: run writes AAxxxxxx (tried), Java of main AA and spaces, and writes_whole_area takes it now. "If all of this is so" tells that user that his file does not change. For IBM and ISO 1985 the same clause makes records of several lengths (tried), so it has to be said by dialect. No row of FILES-1300 to 1321 has the clause with a range: one for MF (changes), one for IBM (stays).
Held: the look at the count stands in the branch alone, behind the MOVE of FROM and carried(), before the file is asked and before FDCLEAR; a table of fewer bytes than the area gets the look too, which it did not have; no record with a table passes through FROM; RELEASE, lines, Print, RECORD VARYING and several lengths stay. The other dialects (RM, Fujitsu, Hitachi, ISO 2002) have no rules for files here, so naming MF, IBM and ISO 1985 is right.
