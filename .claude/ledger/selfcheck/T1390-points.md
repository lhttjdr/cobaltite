# T1390 review points (feasibility-checker, 2027-01-01)

From studies/T1390.md, "Feasibility". Programs: `~/.cobaltite/scratch-moved/T1390-feas/programs/` and `t1390-study/`. Slice A: P1 to P9; slice B: P10 to P13.

P1 `programIdComment` (base.rs:580): is the whole form asked (division, period or USING, CHAINING, RETURNING; section, period; paragraph, period)? `v1`, `v6`, `v14`, `d8`, `e1`, `v11` run as today.
P2 A comment in the form of a header whose division begins later in area A stays a comment: `v3`, `v9`, `v15`, `v17`. Does the search stop at the next PROGRAM-ID and END PROGRAM (`n2`: B in A has its own PROCEDURE DIVISION, A still runs), and what does it cost for a long program?
P3 `v2`, `v10` stop with a message, not in silence; the guide names them and the remedy (`*` in column 7; PROGID-COMMENT for MF), and the remedy was tried.
P4 COPY and REPLACE behind the name: `e8`, `e9`, `c1` with and without `--preprocess` (T1323 gives the rest of the line back as a line); `v5`, `v8` run as today.
P5 PROGID-COMMENT on: `w1` stays a comment, by `%only` and `%except` in Cobol.kg and not by a guess in base.rs. Also OSVS and FLAG: does the marking for `--strict` and FLAG still name the comment, and no longer a header?
P6 The comment before the period (Cobol.kg:329) asks the same function: `p1` (`PROGRAM-ID. A` without a period, then a header) runs in the trial, cobc refuses it. Is that meant, and what does strict mode say?
P7 `commentEntry` with `<= 11`: `q1` runs, `v16` is told; is NOTE, `Places` and `programIdComment` the same column now? NC113M and golden full.
P8 Each dialect and format: MF, IBM, GC, ISO 1985; fixed, variable, free unchanged (`f1`). Run, compiled, Java for `a1`, `a3`, `d1`, `e6`, `h5`, `m1` (2 2), `h2` (now stops), `m3`.
P9 Strict mode says "area A" for IBM and ISO 1985 (decision 2), and not for MF (HRLHLHCPRO01U984 to 986). Diagrams and `Changed-results:` are in the commit.
P10 A program without PROCEDURE DIVISION whose comment has such a header is told at that place: `a4`, `b1`, `b3`, `e4`, `w1`, `d7`; in run, compiled, Java, check, `check --json`, lint and graph. Is it a warning with status 0 for MF, and does the refusal of the other dialects name the place?
P11 `PROGRAM-ID. E.` alone still gives no word (`a_program_which_does_nothing_is_told`), nor a comment without a header in a program which has its PROCEDURE DIVISION.
P12 A called program is told too (`e6` with AUTHOR before the header), once and not at each CALL.
P13 The guide (en, zh, ja) has who runs now, who stops now (`v2`, `h2`, `v16`) and the message; `docs/evidence/README.md` has what was searched, and that the web was not.
P14 (design review) A header in area A behind `PROGRAM-ID. A. AUTHOR. ME.` which is not in the list of `commentEntry` (WORKING-STORAGE, LINKAGE, LOCAL-STORAGE, FILE SECTION, SPECIAL-NAMES, without its division): it runs today, as `programIdComment` ends at every word in area A; does it run still? HRLHLHPDFX01: "the next line commencing in area A begins the next non-comment entry"; the list is the rule of OSVS alone.
P15 (design review) A paragraph header behind the name whose text is no such paragraph (`PROGRAM-ID. A. SPECIAL-NAMES. NONE.`), in every dialect: ran, stops: row, page and way out.
P16 (design review 2) DOSVS: the icon OSVS stands for DOS/VS COBOL too (HRLHLHDDVS01, head of dialects.rs), and `word_directives.osvs` is false with DOSVS: does a comment-entry of AUTHOR go on in area A with $SET DOSVS as with OSVS?
P17 (design review 2) What is told for free text in area A behind AUTHOR (STR-403)? Not "Incomplete parse. Last successful match: replaceStatement", but why the line is no comment, the page and the way out, at the line, in every command.
P18 (design review 3) Free format: `AUTHOR. ME.` and `JOHN SMITH OF LONDON.` on the next line, and `AUTHOR. ME. PROCEDURE DIVISION.` with statements below: `textInAreaA` takes these too. Is the message true there (no area A, no column 12, no * in column 7)?
P19 (for the coder, small) `12 HIGH STREET, LONDON.` in area A behind AUTHOR: it ran; now `level 12 item without a level 01 item`. Can that message name the comment-entry before it, where no DATA DIVISION and no 01 stands between?
P20 (for the coder) STR-382 waits for T1306, with DOSVS too: `has_no_copy_in_comment_entries` asks OSVS alone, and with DOSVS nothing is told today.
P21 (design review 4, words, for the coder) `1 MAIN STREET.` and `77 HILL ROAD.` in area A behind AUTHOR stay items with a message of the item, by the design: let the row STR-413 have one of them, so that it is known and not a surprise. The page for the columns 2 to 5 of TANDEM format: cite the one which has the words on area A beside the figure.

Added by the code review of 8eae5ebdc0:

P22 `AUTHOR. ME.` and `78 X VALUE 5.` in area A of the next line, without DATA DIVISION: the design says that 01, 77 and 78 begin a part there. The code refuses it as text ("it is no header"), as `levelNumber` of `typeBodyStart` and `is_level_number` have no 78; without AUTHOR it runs (5). Row in each dialect which has 78.
P23 `AUTHOR. ME.` and `OPTIONS.` with its clauses in area A of the next line: it ran, and is refused as "no header" with the advice to make it a comment line. cobc 3.2 takes it, against "cobc 3.2 refuses each" in kind 3 of the design. Which dialects have the paragraph behind AUTHOR, is it then read, and what is told in the others?
