# Describing the input of a program

The file that describes the input of a program for `cobaltite run` (`ACCEPT`, files, parameters, the date, missing programs), and how `EXEC SQL` is executed: the rules of Pro*COBOL, a real Oracle database, the PL/SQL interpreter, OpenESQL, finding dynamic SQL and the directives of Micro Focus.

Related: [precompilers](precompilers.md) · [cics](cics.md) · [dli](dli.md) · [communication](communication.md) · [all docs](README.md)

`cobaltite run --input case.toml PROG.cbl` executes a program with what a file
describes: what `ACCEPT` gets, where files are, what the program is called with, the
date and time, what switches are at first, and what programs do which are not there.

![What a program gets from outside](input-model.svg)

Each thing a program uses from outside is answered by a key of the description. For some the description can choose the real thing instead (the computer, files on disk, an Oracle Database) or a stand-in of Cobaltite (the PL/SQL interpreter, the queues of `cobaltite-mcs`); programs among the given sources are executed.

**What the file does not tell is an error as soon as the program needs it.** Nothing is
made up. If something else should happen, the file has to say so, as below.

```toml
format = 1                            # has to be there
name = "a customer with one order"    # for reports; else the path of this file

accept = ["4711", "Y"]                # one for each ACCEPT
now = 2024-12-31T08:30:00+01:00       # stays the same while the program runs
switches = "101"                      # UPSI-0 and UPSI-2 are on
debugging = false                     # no USE FOR DEBUGGING

[files]                               # by the name after ASSIGN, from the folder of this file
CUSTIN = "data/customers.dat"
REPORT = "out/report.txt"

[[parameters]]                        # in the order of PROCEDURE DIVISION USING
name = "LK-REQUEST"
rest = "initialized"
[parameters.values]
LK-FUNCTION = "READ"
"LK-KEY OF LK-CUSTOMER" = 4711
"LK-PRICE(2)" = -12.50

[[calls]]                             # of a program which is not there
program = "GETRATE"
return-code = 0
[calls.sets]
WS-RATE = 1.0825
```

The key `format` is the version of the format, as in [rule files](semantic-rules.md). Any key
which is not known is an error. After the program, what was in the file but not needed is
reported, as it can be a mistake.

| Key | Without it | What can be there |
| --- | --- | --- |
| `accept` | an `ACCEPT` is an error | a list of texts, or `"standard-input"`, from which `STOP` with a literal then also takes a line |
| `keys` | an `ACCEPT` on the screen needs a terminal | a list of texts, one for each `ACCEPT` on the screen, see [below](#keys) |
| `arguments` | using the command line is an error | a list of texts, for `ACCEPT` from `ARGUMENT-VALUE`, `ARGUMENT-NUMBER` and `COMMAND-LINE` |
| `environment` | asking for an environment variable is an error, unless the program has set it | a table with the text of each, or `false` for one which is not there: `environment = { HOME = "/home/me", DEBUG = false }` |
| `now` | asking for the date or time is an error | a date and time with the difference to Greenwich, or `"computer"` |
| `tick` | the time stays the same | how many seconds pass each time that the program asks for the date or time, for programs which wait by that; only with a date and time as `now` |
| `switches` | testing a switch is an error, unless the program has set it | a text with 0 or 1 for each, from `UPSI-0` or `SWITCH-0` on; those after it are off |
| `debugging` | it is an error as soon as a section with `USE FOR DEBUGGING` could be performed | `true` or `false`: whether it is, as with `COB_SET_DEBUG` for GnuCOBOL and the run-time option `DEBUG` for IBM |
| `files` | opening a file which is not in it is an error | the paths |
| `other-files` | | `"environment"`: files which are not in `files` are found as without a description |
| `parm` | | the text of `PARM` in the job control. The program gets its length in two bytes, and then the text |
| `parameters` | using a parameter is an error; for `cobaltite sql` what is in it is not known | see below; not together with `parm` |
| `calls` | calling a program which is not there is an error, also with `ON EXCEPTION` | see below |
| `communication` | a program with a `CD` needs `--mcs` | see below |
| `sql` | executing SQL is an error | see below |
| `other-sql` | SQL without an answer in `sql` is an error | see below |
| `error-maps` | `ERRORMAP` of OpenESQL is an error | the error maps, see "OpenESQL" below |
| `bfiles` | opening or reading a BFILE of Pro\*COBOL is an error | the files of BFILEs, see "LOBs of Pro\*COBOL" below |
| `not-found` | 100, and with `--sql oracle` that of END_OF_FETCH: 1403, or 100 with MODE=ANSI | the `SQLCODE` if there is no row (left); see the options of Pro\*COBOL below (Pro\*COBOL Programmer's Guide 10.2, 14-14) |

An environment variable which the program asks for and which is not in `environment` stops the run;
one which is not set is written as `false`: `environment = { "SEC-ENV" = false }`. The message says so.

Files which the program writes are written. `DISPLAY` is not changed by the description, except for the screen.

## The encoding of the source

`--encoding Shift_JIS` (or `encoding` of a project, or `COBALTITE_ENCODING`) tells the encoding in which the sources and copybooks are read; UTF-8 is the default.

- An encoding which is not known is refused, never read as UTF-8: `--encoding` with "Unknown encoding", and `COBALTITE_ENCODING` with "Unknown encoding in COBALTITE_ENCODING", before any file is read (exit code 2).
- In the language server, a file outside any project and a project without a `cobaltite.toml` refuse their files for such a `COBALTITE_ENCODING`, told once; a project with one tells it in place of the warning of a different encoding ([copybooks in an encoding of their own](#copybook-encodings)).
- An alphanumeric literal has the bytes which it has in the source, also in VALUE, MOVE and comparisons, and `DISPLAY` and the files give the bytes of the items as they are, without converting them.
- N and G literals and `PIC N` of Micro Focus are not changed by this.
- The text of host variables of Pro*COBOL is in the character set of NLS_LANG instead, see [the answers of Pro*COBOL](#the-sqlca-and-the-answers-of-procobol).
- For `SOURCE-ENCODING` and `RUNTIME-ENCODING` of Micro Focus see [compatibility.md](compatibility.md).

The columns of fixed and variable format count bytes of the encoding of the source, UTF-8 included, for the dialects MF, IBM and GC, and wherever Pro\*COBOL reads the source. So a katakana of half width takes one column in Shift_JIS and two in EUC, § in Shift_JIS two, é in UTF-8 two and あ three ([evidence.md](evidence.md#euc-halfwidth-kana-columns), [evidence.md](evidence.md#utf8-source-columns)):

- Micro Focus: FLAGEUC, message 1092, a Shift_JIS katakana of half width expands to two bytes in EUC and moves the source code (Visual COBOL 8.0, HRCDRHCDIRCH); a line of variable format has "250 single-byte or 125 double-byte characters" (HRLHLHINTR01U999).
- IBM: a column is "a byte position within a print line or within a reference format line" (Enterprise COBOL 6.4 Language Reference, SC27-8713-03, glossary, p. 809).
- GnuCOBOL: cobc 3.2 counts bytes, measured with `-std=default`, `mf`, `ibm`, `cobol85`, `cobol2002`, `cobol2014`, `rm`, `mvs`, `bs2000`, `xopen`, `ibm-strict`, `mf-strict` and `rm-strict`, and in variable format (`-fformat=variable`).
- Pro\*COBOL: bytes, as the user decided on 2026-12-22 (see [COMP5 and FORMAT](#comp5-and-format)).
- Copybooks of `COPY` and members of `EXEC SQL INCLUDE` are counted as the program is. So is variable format, whose columns 1 to 6 and 7 are the sequence number and the indicator as in fixed format.
- UTF-8 (since 2026-12-22): MF, IBM and GC count its bytes too, not characters and not the widths of Koopa ([evidence.md](evidence.md#utf8-source-columns)):
  - Micro Focus, on indirect evidence (◐): no page gives the unit of a column of fixed format in a UTF-8 source. Its only measure of a Unicode source line is "256 bytes of source when represented in UTF8 encoding" in free format (Visual COBOL 12.0, `qEqyn_rdUHZxTI1S~ofKyA`; `HRLHLHINTR01U008` from 3.0), and its glossary makes a column the storage of one character of USAGE DISPLAY (`UlZubuEfG3a7MzmmzMWEYg`).
  - IBM: COBOL for Linux on x86 1.2 compiles in the code page of the locale, UTF-8 among them (SC28-3118-01, pp. 201 and 205), and a column is "a byte position" (SC28-3117-01, p. 648). Enterprise COBOL for z/OS reads only EBCDIC sources (SC27-8714-03, p. 353).
  - GnuCOBOL: cobc 3.2 counts bytes of UTF-8 with `-std=default`, `mf` and `ibm`, in fixed and variable format (measured).
  - Pro\*COBOL from 11.1 on still refuses any character of UTF-8 which is not ASCII, and only its message is given for such a line (test `pro_cobol_utf8_non_ascii_still_refused_once`).
  - Tests: `utf8_columns_count_bytes`, `utf8_characters_across_an_area_are_refused` (apps/cobaltite-cli/tests/input.rs), `source_columns_count_bytes_of_utf_8` (crates/cobaltite-cobol), `github_30_full_width_characters` (crates/cobaltite-parser/tests/issues.rs).
- A tab goes to its stop counted in these bytes, so a character of two bytes before a tab takes two of the columns up to the stop ([evidence.md](evidence.md#mf-tab-stops-in-bytes)):
  - Micro Focus, on indirect evidence (◐): `SOURCETABSTOP` pads a tab to "the next specified tab position" (HRCDRHCDIRCE), the tabs are expanded before the areas are told (GUID-66D06BD6), and the columns are bytes (HRCDRHCDIRCH).
  - IBM: no page tells how a tab is read; the tab length and tab stops of the project count in its columns, bytes.
  - GnuCOBOL: cobc 3.2 stops a tab at a multiple of 8 counted in bytes of UTF-8 and Shift_JIS, with `-std=default`, `mf` and `ibm` (measured).
  - Tests: `tab_stops_count_bytes_of_the_encoding` (apps/cobaltite-cli/tests/input.rs), `tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce` (crates/cobaltite-core).
- The other dialects (ILE, ACU, RM, FUJITSU, HITACHI, TANDEM, ISO) keep the columns of Koopa in every encoding: one for a character of half width, two for one of full width. No manual of those dialects was found to say.
- The formatter (`cobaltite format`) counts the same columns (docs/formatter.md, encodings and widths). The language server needs no column of the reader: the places it gets count characters within a line (tests `definitions_after_euc_half_width_katakana_are_at_the_name` and `definitions_after_utf8_characters_are_at_the_name`, apps/cobaltite-lsp/tests/server.rs).
- Tests: `fixed_format_columns_count_bytes_of_the_encoding`, `byte_columns_in_copybooks_includes_and_variable_format` and `pro_cobol_columns_of_euc_and_shift_jis` (apps/cobaltite-cli/tests/input.rs), `source_columns_count_bytes_of_the_encoding` (crates/cobaltite-cobol), `columns_count_bytes_by_dialect` (crates/cobaltite-grammars).

A program is not executed when the area of some text of a line in fixed or variable format is not known; commands which only read it give a warning instead ([evidence.md](evidence.md#characters-across-the-end-of-an-area)):

- A character other than a space or a tab across the end of an area: after column 6, 7 or 72 in fixed format, after 6, 7 or 250 in variable format (6 or 7 in a comment line), after 1 in TANDEM. On a line of a block of Pro\*COBOL in fixed format the rule of Pro\*COBOL applies instead ([area ends in a block](#procobol-block-area-ends)). Tests `characters_across_the_end_of_an_area`, `characters_across_in_copybooks_and_warnings`, `variable_format_ends_at_column_250`.
  - Where the columns are bytes (MF, IBM and GC, Pro\*COBOL), no page found tells in which area the compiler takes a character split so. Micro Focus, searched from Object COBOL 4.1 to Visual COBOL 12.0, says only that the programmer keeps the two halves of a DBCS code together (HRLHLHDBCS01S015; Server Express 4.0 SP2, `lhdbcs01.htm`) and that area B ends at column 72 in bytes (COBCH0570, `qfg1742953180060`); Enterprise COBOL lets no DBCS word, literal or comment run onto the next line (SC27-8713-03, pp. 12, 48, 58 and 117); for GC, cobc 3.2 with `-std=default`, `mf` and `ibm` rejects such a line after column 6 or 7 ("invalid indicator"), and after column 72 keeps the first bytes of the character, which are no character: a word which is not defined outside a literal, compiled into a literal which goes on (measured, in EUC-JP and Shift_JIS as in UTF-8).
  - A character of UTF-8 split so is refused in MF, IBM and GC as well (test `utf8_characters_across_an_area_are_refused`). Micro Focus has no rule for a split sequence of UTF-8; IBM COBOL for Linux on x86 lets no word or literal with a multibyte character run onto the next line (SC28-3117-01, pp. 12 and 48); cobc 3.2 gives "invalid indicator" after column 6 or 7, and after column 72, or 250 in variable format, keeps the first bytes of the character, which are then no character (measured). Cobaltite executes no such bytes.
  - Elsewhere (ILE, ACU, RM, FUJITSU, HITACHI, TANDEM, ISO) the columns of such a character are Cobaltite's own convention, two for one of full width, which no page of these dialects gives. The refusal rests on that convention, not on the pages above.
  - Not refused: the end of column 72 in a comment line (`*` or `/` in column 7), whose text is all comment; a whole line of comment by `*` or a control character in column 1 of Micro Focus (GUID-66D06BD6); an ideographic space (U+3000) across column 72, which is blank on both sides, where no literal is open there: the line leaves none open and is no continuation line. A literal is taken up to column 72, so a space across it inside a literal is refused. A debugging line (`D`) is program text WITH DEBUGGING MODE and is checked.
  - In a block of EXEC SQL in FIXED, Pro\*COBOL refuses such a character with its own message ([COMP5 and FORMAT](#comp5-and-format)), and only that message is given (test `pro_cobol_refuses_a_character_across_an_area_once`).
- Where the columns are bytes, a character whose bytes are not known, before the end of column 72 (250 in variable format; 7 in a comment line): U+FFFD for bytes which are no character of the encoding (UTF-8 too), a character of JIS X 0212 in EUC-JP (three bytes, which are not encoded back), or one which sequences of different lengths stand for. Such a character is taken when only blanks follow it and it ends before that column however many bytes it has. Test `characters_of_unknown_bytes_in_the_areas`, `characters_of_unknown_bytes_in_variable_format`.
- Where the columns are bytes, fixed and variable format in UTF-16 (`--encoding UTF-16LE`, `UTF-16BE`): no manual tells what a column is there, where a character has two or four bytes. Micro Focus reads such sources (`SOURCE-ENCODING"UTF16"`, GUID-8D8BB85B), and its page says nothing of columns. Its only measure of a Unicode source line is 256 bytes of UTF-8 in free format (Visual COBOL 12.0, `qEqyn_rdUHZxTI1S~ofKyA`). Free format runs. Test `fixed_format_in_utf_16`.

The program text of variable format ends at column 250, counted as the columns above; the text after it is no program text ([evidence.md](evidence.md#variable-format-column-250)):

- GC: ignored, as cobc 3.2 does (measured with `-fformat=variable` and `-std=default`, `mf` and `ibm`: `'B'` in columns 248 to 250 is displayed, in 251 to 253 not).
- MF: refused. Micro Focus restricts a line of variable format to "250 single-byte or 125 double-byte characters" (HRLHLHINTR01U999; Visual COBOL 12.0, `OBGYGeKWSP4ZyaeXvNcpBQ`), and no page found tells what the compiler does with text after that.
- IBM: refused. IBM has no variable format: its extended source format, whose area B ends at column 252 (COBOL for Linux on x86 1.2, SC28-3117-01, p. 45, `SRCFORMAT`), is another format, which Cobaltite does not support. `SRCFORMAT` in a `PROCESS` or `CBL` statement is refused: it can only be given to cob2, in COBOPT or in a configuration file (SC28-3118-01, p. 284).
- Other dialects: refused, as no page of theirs gives the length of such a line. Pro\*COBOL gives its own message instead (IRECLEN, see [COMP5 and FORMAT](#comp5-and-format)).
- Not refused: blanks after column 250, and comment lines (`*` or `/` in column 7). A tab counts as the columns it reaches, a copybook as the program; free format has no such end.
- Test `variable_format_ends_at_column_250` (apps/cobaltite-cli/tests/input.rs).

In the dialect IBM a literal with a multibyte character, one of more than one byte in the encoding of the source, is not continued: a continuation line which goes on with such a literal is refused, whether the character is before or after the line break.

- "The following items cannot be continued: ... Alphanumeric literals containing multibyte characters; National literals containing multibyte characters" (COBOL for Linux on x86 1.2, SC28-3117-01, p. 48). Enterprise COBOL 6.4 says the same of DBCS characters (SC27-8713-03, p. 58).
- Literals in hexadecimal notation may be continued; they hold no such character.
- A DBCS literal (`G"`) is not continued either (p. 48), nor a blank line or a comment line between taken as an end (blank lines may be anywhere, SC28-3117-01, p. 51).
- Micro Focus continues a mixed literal, an alphanumeric one with DBCS characters: "A mixed literal cannot be continued across lines. This restriction has been removed" (HRLHLHDBCS01S015). It refuses to continue an N literal, which "can not be split over two lines" (HRLHLHDBCS01S012), and a DBCS literal (`G"`), which "cannot be continued across lines" (HRLHLHDBCS01S013; the same in the Japanese pages up to Visual COBOL 11.0).
- GC continues all of them; cobc 3.2 does (measured, [evidence.md](evidence.md#utf8-source-columns)).
- Test `ibm_literals_with_multibyte_characters_are_not_continued` (apps/cobaltite-cli/tests/input.rs).

Bytes which are no character of the encoding are told wherever they are read: in the source, a copybook (COPY), a member of `-INC` or `++INCLUDE`, and a member of EXEC SQL INCLUDE. The reader puts one U+FFFD in their place, as Koopa does, so the parse and the raw tree stay as they were.

- The message names the bytes and the encoding at the place of their U+FFFD, the line and column of the parser's other messages: `` BOOK.cpy:1:29: bytes X'8A' are no character of UTF-8, the encoding of the sources (--encoding, or `encoding` of the project) ``.
- Parsing and `check` warn. When executing (`run`, `compile` and every other execution), bytes in program text (areas A and B, literals, pictures, names, copybook text which is no comment) refuse the program, which executes nothing. Bytes in a comment line, an inline comment (`*>`), a comment entry, or the sequence number or identification area cannot change what runs: they stay a warning, whose text ends with "; in a comment, which does not change what runs". Old code often has garbled comments. The same in every dialect.
- `--json` gives it the ID `check.encoding.bytes` ([json.md](json.md)) and `in`, `comment` or `program`; `analyze` lists it under `bad_bytes` of the unit in the manifest ([graph-export.md](graph-export.md)). Each file is told once, however often it is copied.
- `cobaltite format` refuses such a file, naming the first bytes and their line.
- The grammar files (`.kg`) are UTF-8 whatever the encoding of the sources: bytes which are no character of UTF-8 are an error naming the file.
- The language server compares the text of an open document, which the editor decoded in its own encoding, with the file on disk read in the encoding of the project, and warns where they differ (test `editor_text_against_the_file_in_the_encoding_of_the_project`, apps/cobaltite-lsp/tests/server.rs):
  - the same text: the bytes on disk which are no character of the encoding, named in hex at their U+FFFD;
  - the bytes decoded in another encoding (UTF-8, Shift_JIS, EUC-JP, GBK, Big5, EUC-KR, windows-1252, UTF-16LE) give the text: the editor reads the file in that encoding, while `check`, `run` and its copybooks read it in that of the project; the warning is at the first line that differs;
  - a U+FFFD of the text which no such bytes explain, as one the editor put in or which was typed.
- Tests: `crates/cobaltite-parser/tests/bad_bytes.rs` (Shift_JIS read as UTF-8, EUC-JP read as Shift_JIS, copybooks, -INC and EXEC SQL INCLUDE), `apps/cobaltite-cli/tests/bad_bytes.rs` (`check --json`, `run --json`, `analyze`), `shift_jis_stays_shift_jis` (apps/cobaltite-cli/tests/format.rs).

Refused, as the bytes of the source are then not known:

- a literal with bytes which are no character of the encoding, as when a file in Shift_JIS is read as UTF-8 without `--encoding`;
- a character which more than one sequence of bytes of the encoding stands for, where the code which the source has is not known (see the next paragraph).
- the same in the name of `WHENEVER ... DO CALL` of Pro\*COBOL, which goes with the bytes of the source as the literal of a CALL does: ｱ is X'B1' in Shift_JIS, not the bytes of UTF-8 (test `whenever_do_call_in_the_encoding_of_the_source`);
- the same in the text of a statement of Pro\*COBOL, but only where the database keeps its bytes ([the same character set as the database](#the-same-character-set-as-the-database)).

A character which the encoding of the source has more than one code for keeps, in a literal, the code which the source has. In Shift_JIS ≒ is X'8790' (NEC row 13) and X'81E0' (JIS X 0208), and 纊 is X'ED40' (NEC-selected IBM extension) and X'FA5C' (IBM extension); decoding makes one character of each pair.

- For Micro Focus the two codes are two characters: DBCS characters are compared by their bytes (HRLHLHDBCS0ZU902, HRLHLHDBCS01S007), and a literal is not converted while RUNTIME-ENCODING is the encoding of the source (SOURCE-ENCODING GUID-8D8BB85B, RUNTIME-ENCODING GUID-12D27CD2). So `MOVE '≒'` of X'8790' does not equal a literal of X'81E0'.
- The reader records the code of each such character by its place, in the source and in every copybook; a literal takes those of its own tokens, through continued literals, COPY and COPY REPLACING. One literal may have both codes.
- This holds in the interpreter for alphanumeric literals in VALUE, 88 values, MOVE, comparisons, DISPLAY, WRITE FROM, `ALL` and 78 constants. Compiled programs and Java take the same bytes from the IR and show and write the same; the text of EXEC SQL is not yet covered (T0273).
- The graph of `analyze` tells the two codes apart: a `Statement` whose text has a code which encoding the text does not give has `bytes`, the hex of the text as the source has it ([graph-export.md](graph-export.md#characters-with-two-codes)).
- Refused: text not read from a file (as the language server has it from the editor); a character which the node of the literal has in more places with different codes, so that which is the literal's is not known (a 78 constant whose name has 纊 of X'ED40' and whose literal has X'FA5C'); a national literal (`N"…"`) with such a character, as its value at run time comes from a conversion whose table no page names (HRLHLHCLANU014F003).
- Tests: `crates/cobaltite-interp/tests/two_code_literals.rs`; compiled, `apps/cobaltite-cli/tests/compile/two-codes-mf.cbl` with its bytes in `two-codes-mf.bytes`; Java, `crates/cobaltite-java/tests/two_code_literals.rs`.

<a id="characters-written-as-another"></a>

Text which Cobaltite writes in the encoding of the source from characters gets only codes which decode back to the same character: a character whose code from the encoder decodes to another character gets no code and is refused, naming the encoding as it was given (`sjis` stays `sjis`).

- Shift_JIS and EUC-JP: ¥ (U+00A5), ‾ (U+203E) and − (U+2212).
- ISO-2022-JP: − and the 63 katakana of half width, U+FF61 to U+FF9F, which its encoder writes as the katakana of full width of JIS X 0208 (ｱ as ア, decoded as U+30A2; 12.2.2 "ISO-2022-JP encoder", index ISO-2022-JP katakana).

- This holds for the texts of a description (CICS input, `cics.assign` and the like), the names which the class library gives, and everything else that `encode_with` of cobaltite-core encodes; `encoded_length` and `encoder_bytes` know no code for them either.
- The encoders of the WHATWG Encoding Standard write X'5C' for ¥, X'7E' for ‾ and the code of － (U+FF0D) for −, X'817C' and X'A1DD' (12.1.2 "EUC-JP encoder", 12.3.2 "Shift_JIS encoder", version of 2026-12-21).
- Its decoders read those codes as `\`, `~` and －, as the mapping of CP932 does (unicode.org MICSFT/WINDOWS/CP932.TXT, 0x5C, 0x7E, 0x817C), so the bytes would come back as other characters.
- The Java runtime refuses them the same way (`Cobol.bytesIn`, the names of the class library), as its codes come from its decoder.
- `\`, `~` and － themselves are written as before. ISO-2022-JP has codes of its own for ¥ and ‾ (JIS X 0201 Roman), which decode back to them; Shift_JIS and EUC-JP have the katakana of half width (X'B1' and X'8EB1' for ｱ).
- Tests: `characters_written_as_another_are_not_encoded_whatwg_12_3_2_and_12_2_2` (crates/cobaltite-core), `cics_texts_with_characters_written_as_another_are_refused_whatwg_12_3_2` (crates/cobaltite-interp/tests/cics_names_in_source_encoding.rs), `class_names_in_the_encoding_of_the_source_clbase06` for the name of the encoding in Java (crates/cobaltite-java/tests/names_in_source_encoding.rs). Search record: [evidence.md](evidence.md#characters-written-as-another).

`cobaltite java` refuses sources of one program with different encodings, as it lowers the literals of all in one.

A name which a literal gives is the characters of the literal in the encoding of the source, the same as the program names written there. `ENTRY "日本語"` in a source read with `--encoding Shift_JIS` is the entry point 日本語.

- This holds for ENTRY (HRLHLHPDF902), EXTERNAL data, METHOD-ID (HRLHLHOOXT07), the file of a class in CLASS-CONTROL, the Java name of a class, the MAP of EXEC CICS, and the name which MAPNAME makes (HRCDRHCDIR8X).
- A national literal in CALL or CANCEL is passed in the encoding of the source too.
- The limit of 127 bytes for the name of an entry point (HRPGRHPROG03) counts the bytes in the encoding of the source: 60 kanji are 120 bytes in Shift_JIS, but 180 in UTF-8.
- With `CHARSET"EBCDIC"` the name is the ASCII characters of the EBCDIC literal, as CALL takes it (HRCDRHCDIR1T). Bytes beyond ASCII are refused: no page tells which characters they are in a name (HRCDRHCDIR1T and prnals 8.11 of Server Express 2.0 were read).
- Refused with MAPNAME: a name of characters other than ASCII in more than 8 bytes, in PROGRAM-ID, ENTRY, CALL and CANCEL. MAPNAME keeps the "first eight characters", and no page tells whether a character of two bytes counts as one or as two (HRCDRHCDIR8X of Visual COBOL 11.0; cyadir of Object COBOL 4.1 and Server Express 2.0 to 5.0). A name of 8 bytes or less is the same either way.
- A national literal (`N"…"`) in a source which is not UTF-8 is its characters; it no longer stops the lowering with an internal error.
- Refused when the program is lowered: a name with bytes which are no character of the encoding, as a hexadecimal literal can give: `ENTRY X"81FD": bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read`.
- Test file `crates/cobaltite-interp/tests/names_in_source_encoding.rs` (Shift_JIS and EUC-JP).

`cobaltite run` reads the names which a program gives at run time in the encoding of its source too, so `CALL "日本語"` or `CALL N` with N holding 日本語 finds the program 日本語.

- This holds for CALL and CANCEL (a program or an entry point), INVOKE (a method), the name of a file in ASSIGN, the name and the value of an environment variable, the names which "respondsTo", "implements" and the methods of Callback and SortedCollection take, and the KEY of ENABLE and DISABLE.
- The name of a file goes to the file system as the bytes of the program on UNIX, unchanged: Shift_JIS `ASSIGN "データ.txt"` opens the file whose name is X'8366815B835E2E747874', not the UTF-8 name. On Windows the file system gets the characters. The bytes are still checked: those of no character of the encoding are refused.
- So is a path which the program sets in an environment variable, which the filename mapping of Micro Focus reads (BKFHFHNAMEU002). A path from the environment of the run is joined to the rest of the name as bytes.
- The names and values of environment variables are bytes on UNIX too: `DISPLAY "dd_日本" UPON ENVIRONMENT-NAME`, ACCEPT FROM ENVIRONMENT and the variables which the filename mapping looks up (`dd_` and the element, COBDATA, MFEXTMAP, COBDIR) have the bytes of the program. The folders of COBDATA (HRENRHENVV01) are probed, and mfextmap.dat (BKFHFHNAMES016, BKFHFHNAMES017) is read, with these bytes, and the contents of mfextmap.dat are bytes as well. On Windows the names are UTF-8, so mfextmap.dat is matched as UTF-8 there.
- Separators, `$`, the quote and the escape of the run-time configuration (`filename_quote_char`, `filename_escape_char`) and the letters whose case is ignored are found only where a character of the encoding starts: the second byte of a character of Shift_JIS, such as the X'5C' of 表 or the X'5E' of タ, is none of them.
- Refused before the statement does anything: a name with bytes which are no character of the encoding, such as `CALL X"81FD"` in Shift_JIS: `not supported: the name of the program: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read`. An item is named in the message (`the name of the program in N`), and so are the variable and the file.
- Compiled programs (`cobaltite compile`) read them the same way and refuse the same names with the same message: the encoding of the source goes into the program. Test cases `names-shift-jis-mf` (CALL and CANCEL of a PROGRAM-ID and an ENTRY in Japanese, by literal and by item, a file in ASSIGN) and `names-shift-jis-oo-mf` (INVOKE of a METHOD-ID in Japanese, the file of a class) in `apps/cobaltite-cli/tests/compile`.
- The names in the area of a CD of the [communication module](communication.md) (SYMBOLIC QUEUE, SUB-QUEUE-1 to 3, SOURCE, TERMINAL, DESTINATION) are read in it too, as they are items of 12 character positions (atcomm of Server Express 4.0 SP2). Bytes which are no character of the encoding are refused before the statement asks the message control system: `not supported: the SYMBOLIC QUEUE of INQ: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read`. Names put there (`--started-by`, `--started-by-terminal`, and those of a message received) are written in it; one which the item cannot hold in 12 bytes of the encoding, or with a character which the encoding does not have, is refused rather than cut. The same in compiled programs (test cases `mcs-names-shift-jis` and `mcs-names-euc-jp`); test file `crates/cobaltite-interp/tests/communication_names_in_source_encoding.rs`.
- Not yet: `cobaltite java`.
- Test file `crates/cobaltite-interp/tests/run_time_names_in_source_encoding.rs` (Shift_JIS and EUC-JP).

<a id="copybook-encodings"></a>

**Copybooks in an encoding of their own.** An `[[override]]` of a `cobaltite.toml` with `encoding` applies to copybooks and members (COPY, `-INC`, `++INCLUDE`, EXEC SQL INCLUDE) by their own paths, not only to the programs it names. Such a member is read in its encoding, and its columns are bytes of that encoding.

- The last `[[override]]` which has the path wins. A member which none has is read in the encoding of the program that copies it, as before.
- A member whose encoding is that of the program by another label (`sjis` and `Shift_JIS`) has none of its own.
- Bytes which are no character of the member's encoding are told as above, naming that encoding.
- When executing (`run`, `compile`, `java`), a program is refused when such a member has characters other than ASCII in program text. Cobaltite would convert its literals into the encoding of the program, but no compiler does that. Micro Focus reads all files of a compilation in one `SOURCE-ENCODING`, which only a byte order mark of a file overrides (GUID-8D8BB85B, Visual COBOL 11.0), and no manual tells of a copybook in another encoding. Comments do not count. Parsing and `check` give a warning.
- Without a `cobaltite.toml`, the encoding of a project is only guessed from its programs, so `COBALTITE_ENCODING` is taken instead. With one, the encoding it gives a file is kept; a different `COBALTITE_ENCODING` gets a warning on standard error, once. `--encoding` is refused together with `--project`, as before.
- Tests: `copybooks_in_encodings_of_their_own_guid_8d8bb85b`, `names_of_the_same_encoding` and `a_detected_project_gives_no_encoding` (crates/cobaltite-project); `shift_jis_copybook_under_a_utf8_program_guid_8d8bb85b`, `utf8_copybook_under_a_shift_jis_program_guid_8d8bb85b`, `the_same_encoding_by_another_label` and `cobaltite_encoding_and_the_encoding_of_the_project` (apps/cobaltite-cli/tests/project_encoding.rs).

<a id="byte-order-mark"></a>

**A byte order mark of UTF-8 makes its file UTF-8.** A program, copybook or member which begins with the bytes X'EFBBBF' is read in UTF-8, whatever the encoding of the project, `--encoding` or an `[[override]]` says. Its columns are bytes of UTF-8. `SOURCE-ENCODING` of Micro Focus "can be overridden if the source file includes a Unicode byte order mark (BOM) for UTF-8, UTF-16" (GUID-8D8BB85B, Visual COBOL 11.0; `eY4vVVGe4sV0CftO_viVtA`, 12.0).

- A program file with the mark is a program in UTF-8: `check`, `run`, `compile` and `java` read and run it as UTF-8, and its literals are UTF-8, as with `SOURCE-ENCODING"UTF8"`.
- The mark counts for its own file only. Copybooks without it are still read in the encoding of the sources.
- Where a file and its program differ in this way, characters other than ASCII in the file's program text are refused when executing, as for a copybook with an `[[override]]` (above); no manual tells what such literals are. This holds for a copybook with the mark under a program without it, and for one without the mark under a program file with it. Comments do not count; parsing and `check` give a warning. Give both the mark, or neither.
- Where the sources are UTF-8 anyway, the mark changes nothing.
- Bytes which are no character of UTF-8 are told as "no character of UTF-8, the encoding of the file by its byte order mark".
- `cobaltite format` reads and writes such a file in UTF-8 and keeps the mark.
- The language server reads the file as editors do, so it tells no difference for it. It also tells, on the first line of a document, a `COBALTITE_ENCODING` which is not the encoding the `cobaltite.toml` gives the file, as the command line does on standard error; for a file with the mark the message says so.
- A file which begins with the byte order mark of UTF-16 (X'FFFE' little endian, X'FEFF' big endian) is refused, naming the mark, unless it is read in that UTF-16 anyway (`--encoding` or `encoding`), where the mark is left out of the text. Micro Focus would read it in UTF-16; reading it in another encoding would make text of bytes which are none.
- Tests: `byte_order_mark_makes_a_file_utf8_guid_8d8bb85b` and `byte_order_mark_of_utf16_guid_8d8bb85b` (crates/cobaltite-core); `copybook_with_a_byte_order_mark_is_utf8_guid_8d8bb85b`, `bad_bytes_of_a_copybook_with_a_byte_order_mark_guid_8d8bb85b` and `program_with_a_byte_order_mark_is_utf8_guid_8d8bb85b` (crates/cobaltite-parser/tests/source_bytes.rs); `copybook_with_a_byte_order_mark_under_a_shift_jis_program_guid_8d8bb85b`, `program_with_a_byte_order_mark_guid_8d8bb85b` and `byte_order_mark_of_utf16_is_refused_guid_8d8bb85b` (apps/cobaltite-cli/tests/project_encoding.rs); `a_byte_order_mark_keeps_utf8_under_shift_jis_guid_8d8bb85b` (apps/cobaltite-cli/tests/format.rs); `byte_order_mark_of_utf8_in_a_shift_jis_project_guid_8d8bb85b` (apps/cobaltite-lsp/tests/server.rs) and `cobaltite_encoding_against_the_project` (apps/cobaltite-lsp/tests/environment.rs).

## Keys

`keys` has what is typed for each `ACCEPT` on the screen, which `--dialect MF`
[has](compatibility.md#the-screen-of-micro-focus), and `--dialect GC` [too](compatibility.md#the-screen-of-gnucobol):

```toml
keys = ["4711{Tab}Smith{Enter}", "{F3}"]
```

Characters are typed as they are. `{{}` is a brace, and the others are `{Enter}`, `{Tab}`, `{BackTab}`, `{Left}`, `{Right}`,
`{Up}`, `{Down}`, `{Home}`, `{End}`, `{Backspace}`, `{Delete}`, `{Insert}`, `{ClearField}`, `{ClearToEnd}`, `{Undo}`, `{Esc}`,
`{PgUp}`, `{PgDn}` and `{F1}` to `{F12}`. It is an error if the `ACCEPT` ends before all of them are typed, or does not end.

The screen has 25 lines of 80 columns then. It is written to the standard output as text, as it is at each
`ACCEPT` and at the end. Colours are not in there. With `keys = []` a program can be executed which only displays something.

## Values

Items are named as in COBOL: `A`, `"A OF B"`, `"A(1, 2)"`. TOML needs the quotes if there is
more than one word. A number needs a number, and all others need a text. A text gets spaces
after it as with `MOVE`. An edited item gets its characters as they are.

A value has to fit: it is an error if characters or digits would be lost. `{ hex = "000C" }`
gives the bytes as they are for any item, and needs exactly as many as that has.

With `CHARSET"EBCDIC"` of Micro Focus texts and numbers are put in EBCDIC, as all data; a text beyond ASCII is
refused before the run starts ([compatibility](compatibility.md), `CHARSET"EBCDIC"`).

<a id="texts-of-the-description"></a>
These texts of a description go into the data of a program as the bytes of their characters in the encoding of its source (`--encoding`), as its literals have them. Micro Focus does not convert a literal while RUNTIME-ENCODING is the encoding of the source (GUID-12D27CD2, SOURCE-ENCODING GUID-8D8BB85B), and what a program gets from outside is in that encoding too.

- So with `--encoding Shift_JIS` or `EUC-JP`, `accept = ['日本語']` fills `PIC X(6)`, and equals the literal `"日本語"`; in UTF-8 it has 9 bytes.
- This holds for the values for `ACCEPT` (HRLHLHPDF801), `parm`, whose length counts these bytes (also when the description is read: 11000 kanji fit in Shift_JIS, though they have 33000 bytes in UTF-8), the values of `parameters`, what `calls` set and return (CALL, HRLHLHPDF902, and `LINK` of EXEC CICS), and `environment` (ENVIRONMENT-VALUE, HRLHLHPDF80D). The texts of `cics` are in [cics.md](cics.md#values-and-characters).
- A character which the encoding has no code for (한), or more than one (∪ is X'81BE' and X'879B' of Shift_JIS), is refused, naming it, before the program gets anything of it: `not supported: "∪" for the value 1 for ACCEPT has '∪', for which Shift_JIS, the encoding in which the source of the program is read, has no code, or more than one`. `parm` and `parameters` are refused before the program starts.
- `{ hex = "..." }` stays as it is. ASCII has the same bytes in every encoding of a source.
- Compiled programs do the same. So does Java with `parm` and the values of `parameters` (`CobolSql.textBytes`, the same refusals and messages, see [java.md](java.md)); it refuses `accept` and `calls`.
- `arguments` (ACCEPT FROM ARGUMENT-VALUE and COMMAND-LINE) go in the same way; one which cannot is refused before the program starts. The arguments of the command line of `cobaltite run` itself stay as the system gives them.
- So do the messages of `communication` (`text` and `segments`), when the message control system is made: `日本語ソ表` has 10 bytes in Shift_JIS.
- So do the texts of `ims`: the segments of `records`, which DL/I gives the I/O area and whose keys it compares with those which the program gives byte by byte, and the `messages`. Their lengths are counted in these bytes: `"表01日本語"` is a segment of 10 bytes in Shift_JIS, of 14 in UTF-8. The basis is that of all these texts, GUID-12D27CD2 on the encoding of `PIC X` data, the I/O area being such data; it says nothing of DL/I itself, and `reference/` has no manual of IMS.
- So do the keys typed for `ACCEPT` on the screen (`keys`, and what is typed on a terminal): `'日本{Enter}'` fills `PIC X(4)`. Left, Right, Backspace and Delete go over whole characters of the encoding, also over 表, X'955C' in Shift_JIS, whose second byte is the backslash of ASCII. No part of a character stays: Backspace while typing over brings back all of what was typed over, and an insert drops all of a character which it pushes beyond the end. A key of the description which the encoding has no code for, or more than one, is refused naming it (`` not supported: "∪" for value 1 of `keys` has '∪', ... ``); one typed on a terminal rings the bell and is not taken.
- Tests `description_texts_*` (crates/cobaltite-interp/tests/description_texts_in_source_encoding.rs), compiled `description-texts-shift-jis-mf`, `description-parameters-euc-jp-mf`, `description-texts-refused-mf`, `description-arguments-refused-mf`, `description-parm-long-shift-jis-mf`, `description-messages-shift-jis` and `cics-web-texts-shift-jis-mf` (apps/cobaltite-cli/tests/compile); for `ims` and `keys` the tests `ims_texts_*` and `screen_keys_*` (crates/cobaltite-interp/tests/dli_and_screen_texts_in_source_encoding.rs), `texts_in_the_encoding_of_the_source_guid_12d27cd2` (crates/cobaltite-runtime/src/screen.rs), and compiled `dli-texts-shift-jis-mf`, `screens-keys-shift-jis-mf`, `screens-keys-cut-shift-jis-mf` and `screens-keys-refused-mf`; for `communication` also `description-messages-refused-shift-jis`.

## Parameters

Each has the name of a parameter, and either `value` for all of it, or `values` for the items
in it. If these are not all of it, `rest` tells what is in the rest: `"spaces"`,
`"low-values"`, `"initialized"` for zeros in numbers and spaces in all others, or `"unknown"`.
Without that it is an error. Parameters at the end can be left out; then the program is called
without them, except for `cobaltite sql` (see below).

What is `"unknown"` can only be moved on as characters; what it is moved to is then not known
either. What does so, as long as what it does does not depend on what is not known:

- MOVE of characters to characters which are not JUSTIFIED.
- STRING of characters into characters. It keeps what is not known of its target where it puts
  nothing. With `DELIMITED BY`, where the delimiter is has to be known: it is found without looking
  at what is not known, as when it is before that.
- UNSTRING of characters. Where each piece ends has to be known in the same way, so with
  `DELIMITED BY` the delimiter has to be found before what is not known; without it the pieces are
  as long as the fields. A piece moves what is not known on into a field of characters; into one of
  a number it ends the program. `DELIMITER IN`, `COUNT IN`, `POINTER` and `TALLYING` are known.
- INSPECT of characters. Where BEFORE and AFTER put the region has to be known. TALLYING counts
  only if what it finds is the same whatever is not known: it must not have to compare a character
  which is not known, so `FOR LEADING` which stops before it and `FOR CHARACTERS` count, but
  `FOR ALL` over it does not. REPLACING replaces in the same case, and what it puts there is then
  known; if each phrase is `CHARACTERS` or `ALL` of one character, each character is replaced by
  what it is, so it replaces the known ones and those which are not known stay so. CONVERTING does
  that too.
- The functions UPPER-CASE, LOWER-CASE, REVERSE and TRIM of one item of characters, in MOVE or
  STRING, without reference modification of what they give. TRIM needs its first character which
  is not a space (LEADING), or its last (TRAILING), or both, to be known.

Any other use of it ends the program with an error which names the parameter: a comparison,
arithmetic, DISPLAY, the same of national characters or numbers, a delimiter, POINTER or pattern
which is not known, other functions, a call of a program which is not in the run, or a statement
for files. It can be put into the text of a dynamic SQL statement, which is then known only in
part (see below). Compiled programs do not have it.

A `COMMAREA` is described in the same way, if the program has it after `USING`.
For a program with `EXEC CICS` it is in `cics.commarea` instead.

## CICS

The table `cics` has what `EXEC CICS` gives: files, queues, what comes from the terminal, and more. See [cics.md](cics.md).

## IMS

The table `ims` has what DL/I gives to `EXEC DLI`, `CALL 'CBLTDLI'` and `CALL 'AIBTDLI'`: the PCBs, the databases with their
segments and records, and the input messages. See [dli.md](dli.md). The PCBs are the parameters of the program, so such a
description has no `parameters` or `parm`.

## OpenTP1

The services of Hitachi OpenTP1, which programs call by `CALL`, are not executed yet; only their copybooks are known.
Until they are, each call can be answered as that of a program which is not there ([Calls](#calls)), with the status
code in `sets`. What the manuals say, for the implementation, is below; the search record is in
[evidence.md](evidence.md#hitachi-opentp1).

Manuals (Japanese, on itpfdoc.hitachi.co.jp; page IDs are the names of their HTML pages):

- OpenTP1 Version 7 プログラム作成リファレンス COBOL言語編, 3000-3-D55-A0, April 2024 (PCBL….HTM).
- OpenTP1 Version 7 プロトコル TP1/NET/TCP/IP編, 3000-3-D70-50, April 2024 (TCPI….HTM), for the message calls which the first sends there.

How a call looks:

- **By `CALL`.** "OpenTP1のライブラリにある関数に対応したCOBOL-UAP作成用プログラムをCALL文で呼び出します" (PCBL0027).
- **Programs.** CBLDCADM, CBLDCADT, CBLDCDAM, CBLDCDMB, CBLDCIST, CBLDCJNL, CBLDCJUP, CBLDCLCK, CBLDCLOG, CBLDCMCF, CBLDCPRF, CBLDCRAP, CBLDCRPC, CBLDCRSV, CBLDCRTS, CBLDCTAM, CBLDCTRN, CBLDCUTO (PCBL0032 to PCBL0147) and CBLDCXAT (PCBL0190).
- **Request code.** The first item of the first parameter, `PIC X(8)`, says what is asked, such as `'CALL    '` or `'BEGIN   '` (PCBL0114, PCBL0139).
- **Status code.** The next item, `PIC X(5)`, gets five digits: "COBOL言語のステータスコードは5けたの数字列で，USING句で指定する最初の一意名に含まれます" (PCBL0027). `00000` is success, the first row of the table of each request code, such as "00000 正常に終了しました。" (PCBL0114; also PCBL0139, PCBL0043, PCBL0083).
- **Exceptions.** CBLDCDAM has `'DCDAMSVC'` as the request code and the function, such as `'READ'`, in the second parameter (PCBL0043); CBLDCDMB has `'DCDAMINT'` and the function, such as `'OPEN'` or `'BSEK'`, likewise (PCBL0049, PCBL0055). TAM has a code of four characters, then the status code (PCBL0134).

Status codes, each page with its own list:

| Service | Codes | Pages |
| --- | --- | --- |
| RPC | 003nn: 00301 a wrong value, 00302 no `OPEN`, 00307 no answer in time, … | PCBL0114, PCBL0124 |
| Transactions | 009nn | PCBL0139, PCBL0140 |
| Locks | 004nn | PCBL0069 |
| Message log | 019nn | PCBL0073 |
| DAM | 016nn | PCBL0043 |
| TAM | 017nn | PCBL0134 |
| MCF | 71nnn, 72nnn | PCBL0083, TCPI0073 |

The services and programs:

- **RPC.** `CBLDCRPC('CALL    ')` passes the service group, the service name, the input with its length, and room for the answer with its length. Data name C is the kind: 0 synchronous, 2 asynchronous, 1 without an answer, 4 chained, and 32 added for no transaction (PCBL0114).
- **Service programs.** They get the input, its length, the answer and its length as the four items of `PROCEDURE DIVISION USING`, and set the answer and its length. They have no status code: "ステータスコードはありません。OpenTP1でもステータスコードを参照しません。" (PCBL0030).
- **Service names.** "サービス名は，サービスプログラムのプログラムIDに対応させます", in the user service definition (PCBL0030, PCBL0011). A service program among the sources can thus be executed, and the description has to say which program a service name is.
- **Main programs.** A SUP calls `CBLDCRPC('OPEN    ')`, `CBLDCADM('COMPLETE')` and `CBLDCRPC('CLOSE   ')`. An SPP calls `OPEN`, `CBLDCRSV('MAINLOOP')` and `CLOSE`. An MHP calls also `CBLDCMCF('OPEN    ')`, `('MAINLOOP')` and `('CLOSE   ')`. They end with `STOP RUN`, not `EXIT PROGRAM` (PCBL0029).
- **Not from service programs.** `OPEN`, `COMPLETE`, `MAINLOOP`, `CLOSE`, and `CBLDCMCF('RECEIVE ')` (PCBL0030).
- **Messages.** The formats of `SEND`, `REPLY`, `SENDRECV`, `SENDSYNC`, `RECVSYNC` and `RESEND` are in the protocol manuals: "形式については，マニュアル「OpenTP1 プロトコル」の該当するプロトコル編を参照してください" (PCBL0088). For TCP/IP they are TCPI0068 to TCPI0086.
- **XATMI and TX.** The COBOL calls of X/Open: `TPCALL` and the others with TPSVCDEF, TPTYPE and TPSTATUS (PCBL0163, PCBL0168), and the TX calls with TX-RETURN-STATUS, whose values are TX-OK 0, TX-ROLLBACK -2 and so on (PCBL0179).
- **DML.** MCF can also be used by a communication section with clauses of OpenTP1 (`FOR … STORAGE`, `JOURNAL`, `PROGRAM`, `COMMAND`, `MAP NAME`, `SYNCHRONOUS MODE`, …) and the statements `RECEIVE`, `SEND`, `DISABLE`, `COMMIT` and `ROLLBACK [WITH STOPPING]`, with TP1/Server Base only (PCBL0149). That it is not the communication module of the standard is our inference, as PCBL0149 does not compare the two: the CD entry of ANSI X3.23-1985 (XIV-2 to XIV-4, Communication Description Entry, formats 1 to 3) has none of these clauses, and the module has no `COMMIT` or `ROLLBACK`.

## Calls

Programs which are among the given sources are executed. Each entry for another one is for one
call of it, in the order of the file. With `repeat = true` it is for all calls from then on.

`sets` has items of the program which calls, or `GLOBAL` ones of those around it. They have to
be in what it passes `BY REFERENCE`. What is not in `sets` keeps its value.
`return-code` goes into `RETURN-CODE`; it is 0 if it is not there, as for a program which does
not set it. If the `CALL` has `RETURNING` with an item, `returning` has the value for that, and there is no
`return-code`, as `RETURN-CODE` is not set then. With `missing = true` the program cannot be called, as for `ON EXCEPTION`.

## Messages

For programs with the [communication module](communication.md), the messages which are there before
the program starts:

```toml
[communication]
configuration = "mcs.toml"            # the queues, terminals and destinations
started-by-queue = ["ORDERS", "EAST"] # only for a CD with INITIAL; or started-by-terminal

[[communication.messages]]
queue = ["ORDERS", "EAST"]            # all names of the queue; or terminal = "T1" for a CD FOR I-O
source = "T1"                         # the terminal which it is from; not known without it
text = "ONE ORDER"
times = 3                             # three of them; one without it

[[communication.messages]]
queue = ["ORDERS", "EAST"]
segments = ["A MESSAGE ", "WITH TWO SEGMENTS"]
ends-group = true
```

This needs `now`, as a message has the date and time when it arrived. Messages for a queue, or from a terminal, which
is disabled arrive when the program enables it. What the program did not receive is reported after it. So is what it sent
to destinations without a file or queue.

## SQL

Without `[database]` there is no database, and nothing here knows what a statement does: `EXEC SQL` gets what the
file has for its text; with it, an Oracle Database executes the statements of Pro\*COBOL, see
[A database for Pro\*COBOL](#a-database-for-procobol). Without a description, programs with it are not executed.

```toml
other-sql = { sqlcode = 0, row-count = 1 }   # for INSERT, COMMIT, PREPARE...

[[sql]]
statement = "SELECT TABNAME INTO ... FROM CONFIG WHERE ..."
rows = [["CUST2024"]]

[[sql]]                                      # opens a cursor
statement = "SELECT NAME, CITY FROM CUST2024"
rows = [["SMITH", "BERN"], ["MEIER", { null = true }]]

[[sql]]
statement = "DELETE FROM CUST2024 ..."
sqlcode = -911
sqlstate = "40001"
```

`statement` is compared word by word, without regard to upper and lower case, spaces and line
ends; `...` stands for any words. It can be the statement as it is in the program, such as
`OPEN C1` or `EXECUTE S1 ...`, or the one which that executes: the query of the cursor, or the
text given to `PREPARE` or `EXECUTE IMMEDIATE`. Each entry is for one execution, in the order of
the file, and with `repeat = true` for all from then on.

| Statement | What it needs |
| --- | --- |
| `SELECT ... INTO`, `VALUES ... INTO`, `SET :A = ...` | `rows` with one row, or with none for "not found" |
| `OPEN` | `rows`, which the `FETCH` statements get one after another |
| `FETCH`, `CLOSE` | nothing, if the cursor is open; but can have its own entry |
| `DESCRIBE`, `PREPARE ... INTO` | `columns`, see below |
| `CALL` with host variables | `sqlcode`, and `sets` with those which it changes: `sets = { WS-RATE = 1.08 }` |
| `EXECUTE BEGIN ... END;` of Pro*COBOL, a block of PL/SQL | the same as `CALL`: `statement = "EXECUTE BEGIN ..."`; and `opens` with the rows of the cursor variables which it opens, see below |
| `CALL ... INTO` of Pro*COBOL | the same as `CALL`, and `rows` with one row for the value which is returned, or with none |
| `INSERT`, `UPDATE` or `DELETE` with `RETURNING ... INTO` of Pro*COBOL | the same as `SELECT ... INTO`: `rows` with one row, or with none for "not found" |
| Any other | `sqlcode`; if it has no entry, what `other-sql` says |

With `rows`, `sqlcode` is 0 if it is not there. A row has a value for each host variable, for a
structure one for each item in it. Tables get one row in each occurrence. `{ null = true }` needs an indicator, and leaves the variable as
it was. These can be there as well:

- `sqlstate`: without it `00000` or `02000` for 0 and "not found". For any other `SQLCODE` it is
  an error if it is not there, and one of the programs uses `SQLSTATE`.
- `row-count`: for `SQLERRD(3)`, with the same rule, after `INSERT`, `UPDATE`, `DELETE` and `MERGE`.
- `rowid`: Pro*COBOL, the ROWID of the last row which the statement inserted, updated or selected, which `CALL "SQLROWIDGET"` gives (G 10.2, 4-27).
- `message`: for `SQLERRM`, which is empty without it.

An entry can be for certain values in the host variables which the statement uses, and for
`OPEN` also those in the query of the cursor. The others with the same text are for other values:

```toml
[[sql]]
statement = "SELECT NAME INTO ... FROM CUST WHERE ID = :WS-ID"
with = { WS-ID = 5 }                         # a text, a number, true, false or { null = true }
rows = [["SMITH"]]
```

A name in `with` is written as in the statement; one of a table is `"NAMES(2)"`, one in a
structure `"REC.ID"`. It is an error if the statement does not use it.

In `OPEN ... USING`, the names in `with` are those of the host variables of the query of the cursor. A table
of `USING` gives a value for each of its elements, `NAME(1)` to `NAME(n)`: `n` is the number of `FOR :n OPEN`,
and without it all the elements of the smallest table. The answer can be written with or without the `FOR :n`.
A scalar is a table of one element, and the smallest table counts (G 7-10, 7-7): with a scalar in `USING` as
well only `NAME(1)` is given, and `FOR :n` can only be 1, as it must not exceed the smallest table (G 7-12).
The same holds for `FOR :n OPEN` without tables, and for INSERT with tables and scalars in `VALUES`, which
Pro*COBOL executes for the first element of the tables with a warning (G 7-10); so does Cobaltite.

### Several rows, and not the next one

`FETCH` with `PRIOR`, `FIRST`, `LAST`, `CURRENT`, `BEFORE`, `AFTER`, `ABSOLUTE` and `RELATIVE` needs a
cursor with `SCROLL`. For Pro\*COBOL, with answers as with a database, a scrollable cursor follows OCI
(under "A database for Pro\*COBOL" below). For the others, where it is after a `FETCH` beyond the ends
is as in the SQL Reference of Db2. That tells two things about `NEXT` after the last row and `PRIOR`
before the first one, so a `FETCH` for which it matters needs its own entry then.

| | Db2: `FETCH NEXT ROWSET FROM C FOR :N ROWS INTO ...` | Oracle and HiRDB: `FETCH C INTO ...` with tables |
| --- | --- | --- |
| Rows | as `FOR` says, or else as many as the last rowset | as many as the shortest table has, or as `FOR :N FETCH` says |
| Less than these are left | they are put into the tables, and it is "not found" | the same |
| `SQLERRD(3)` | the rows of this `FETCH` | all rows of the cursor up to now |

The form of the statement decides, not `--sql`. Rowsets need `WITH ROWSET POSITIONING` at the cursor.
`PRIOR ROWSET` gives the `SQLCODE` 20237 if there are less rows before it.

After the last row, and after `FETCH LAST`, Db2 tells how many rows a cursor with `INSENSITIVE` or
`SENSITIVE STATIC` has, in `SQLERRD(1)` and `SQLERRD(2)`. Only `SQLERRD(2)` is set to that number. A
program which looks at `SQLERRD(1)` then is stopped: the SQL Reference says that it has the number as
well, other documents that both are one doubleword. It is stopped as well if it looks at either
of them when it is not clear whether Db2 tells it there:

- after another `FETCH` which ends on the last row;
- for a cursor without `INSENSITIVE` and `SENSITIVE STATIC`, for which it depends on Db2;
- after a `FETCH` which has its own entry.

`SELECT ... INTO` with tables needs `sqlcode` if there are less rows than occurrences, as the
documents do not tell it. `INSERT`, `UPDATE`, `DELETE` and `EXECUTE` with tables are one
execution, for as many rows as the shortest table, `FOR :N INSERT`, `FOR :N ROWS` (Db2) or `BY :N ROWS`
(`EXECUTE` of HiRDB) say. For `INSERT ... VALUES` the `row-count` is that number if its own entry does
not have one. `statement` can leave out the `FOR :N` before the statement.

### Keywords of Pro*COBOL as names

A variable may have the name of one of the keywords of Pro*COBOL (G appendix B on B-1 to B-3; 256 words, the same in 10.1, 10.2 and 11.2); such names are not refused.

- Appendix B says that such a name cannot be "used as variables in your program(s)", but 2-5 says that "any valid COBOL identifier can be used as a host variable identifier".
- The manual's own programs and examples declare variables with these names and use them in SQL: `CONTEXT` (`EXEC SQL CONTEXT ALLOCATE :CONTEXT`) in the Sample Program ORACON (chapter 12 of 10.1, 10.2, 11.2 and 26), `PRECISION` and `SCALE` in Sample Program 10 (11-33), `FILENAME` and `DIRECTORY` (13-6, 13-19), `DATA` (10-15), and `HOUR` and `MINUTE` (4-17).
- "An error may result if they are used as the name of a database object such as a column" (B-1) is the database, which is not here.

All versions say the same (checked 2026-12-18):

- The rule is in appendix C of the Programmer's Guide 8.1.5 to 9.2 ("should not be used" in 8.1.5 and 8.1.6, "cannot" from 9.0) and appendix B of 10.1 to 26, whose lists all have HOUR, PRECISION, SCALE and CONTEXT.
- The guides of 8.0.5 to 26 have the host variables HOUR, PRECISION and SCALE in their examples, from 8.1.6 on `:CONTEXT` too.
- The guide of 8.0.5 lists only the reserved words of Oracle8 (appendix C), for "database objects", and the Precompilers 1.8 Programmer's Guide (appendix B) the reserved words of Oracle, which "cannot be redefined", and its keywords, which "can be redefined"; neither has the rule.

The names of programs are not refused either: Table B-1 (B-3) of "Reserved Namespaces" asks to "avoid" names of subprograms which begin as those of the libraries of Oracle (O, S, L, NS...), "because of potential name conflicts" when they are linked; it names no symbols.

#### Reserved words of PL/SQL in SQL

In SQL it is the reserved words of PL/SQL which Pro\*COBOL refuses as names: it "generates an error when PL/SQL reserved words are used in SQL statements", unless they are in double quotes (SQLCHECK: 14-28 of the Programmer's Guide 10.2, the same in 8.1.5 to 26; 7-35 of 8.0.5 and chapter 6 of the Precompilers 1.8 Programmer's Guide with SQLCHECK=SYNTAX or SEMANTICS, SYNTAX being its default).

- With SQLCHECK=NONE of 1.8 and 8.0.5, in `precompiler-options`, with `--precompiler-option`, or in EXEC ORACLE OPTION from where it is on, they are not reported.
- From 8.1.5 on SQLCHECK has no NONE (14-28 of 10.2), which is then refused.
- SQLCHECK in the program cannot be higher than from outside it (7-35 of 8.0.5).

Strict mode with `--sql oracle` reports them with the list of the PL/SQL of the same release:

- appendix E or F of the PL/SQL User's Guide and Reference 2.3 (for 1.8), 8.0, 8.1.5, 8.1.6 (8.1.6 and 8.1.7), 9.0.1 and 9.2 (9.2 and 10.1), and Table D-1 of 10.2;
- Table D-1 of the PL/SQL Language Reference 11.1 and 11.2 to 26 (85 words, the same in all of them).

The list of 9.0.1 breaks off after TYPE, at "UI", in its HTML, its PDF and the copy of the Wayback Machine; up to there it is that of 9.2 word for word, and the 21 words of 9.2 after TYPE are in the lists of 8.1.6 and 9.2 both, so they are taken for 9.0 too. That of 2.3 is an image.

Where they are reported:

- Reported where a name names a database object: a table, its schema and alias, the alias of a column, and the columns of DECLARE TABLE, of the lists of INSERT and SET and of expressions.
- Not reported: the pseudocolumns and functions without arguments which are reserved words, CURRVAL, LEVEL, NEXTVAL, ROWID (also after a table), ROWLABEL, ROWNUM, SYSDATE, UID and USER (Tables 3-2 and 3-3 of the Precompilers 1.8 Programmer's Guide); a host variable; anything in PL/SQL.
- Those of later releases, as ORA_ROWSCN or SYSTIMESTAMP, are not reserved words, and a column may have their names.

#### SQLCHECK of Pro\*COBOL

Strict mode follows SQLCHECK as the page of the option says: with SYNTAX, the default, a block of PL/SQL is reported; with SEMANTICS (or FULL) the names of the data manipulation statements are checked against DECLARE TABLE. Running a program does not depend on SQLCHECK.

- "When SQLCHECK=SYNTAX ... No semantic checking is done. DECLARE TABLE statements are ignored and PL/SQL blocks are not allowed" (Programmer's Guide 19c, 14.7.54, GUID-314BF652; 10.2, 14-28; 8.0.5, 7-35, also for NONE; chapter 6 of the Precompilers 1.8 Programmer's Guide). "You must specify SQLCHECK=SEMANTICS when precompiling a program with an embedded PL/SQL block" (6.1.4, GUID-10E4FE55). CALL is no block and is not reported.
- With SEMANTICS the tables of SELECT, INSERT, UPDATE, DELETE and the query of DECLARE CURSOR (the statements which 14.7.54 names) must be in a DECLARE TABLE unless USERID is given: "every table referenced in a data manipulation statement or PL/SQL block must be defined in a DECLARE TABLE statement" (D.3.1.2, GUID-5667B44F).
- With USERID Pro*COBOL reads the other tables from the data dictionary, which strict mode does not; but "A DECLARE TABLE definition overrides a data dictionary definition", so the columns of a declared table are still checked (D.3, GUID-A93A8256).
- A column is reported when it is not in the DECLARE TABLE of its table: qualified by the table or its alias, or unqualified where every table of the statement is declared with its columns.
- SQLCHECK lowered in the program (EXEC ORACLE OPTION) holds from where it stands.
- Test `sqlcheck_semantics_of_pro_cobol`.

Not checked, and why:

- Statements with AT, as "Pro*COBOL checks only the syntax of remote data manipulation statements"; tables of a database link (`@`).
- The names in a block of PL/SQL, which may be those of the block itself; MERGE and the other statements, which 14.7.54 does not name.
- Unqualified columns beside a table of the data dictionary, a common table expression, a derived table or JSON_TABLE, whose columns strict mode does not know.
- The pseudocolumns of chapter 3 of the SQL Language Reference 19 and the functions without arguments (CURRENT_DATE, SYSTIMESTAMP and the others), and the aliases of the select list.
- 14.7.54 and 6.1.4 also ask for USERID with a block of PL/SQL, while D.3.1.2 says a check without connecting works "as long as your program does not call any stored procedures or functions from an anonymous PL/SQL block". Strict mode cannot tell such calls from the block's own subprograms, so it does not ask for USERID.

MAXLITERAL in the program counts once, before the first EXEC SQL statement: "Otherwise, Pro*COBOL issues a warning message, ignores the extra or misplaced EXEC ORACLE statement" (14.7.31, GUID-EF5CB1FC). Strict mode reports such a statement; it changes nothing when the program runs.

### EXEC SQL VAR and ARRAYLEN of Pro*COBOL

`EXEC SQL VAR` gives a host variable an external datatype of Pro*COBOL (G 4-34 to 4-36, E-66), which changes what it sends and what it receives. A host variable of `PIC N` or `PIC G` cannot have a VAR.

- `CHARF` keeps trailing blanks, `VARCHAR2` strips them, `STRING` and `CHARZ` end with LOW-VALUE, and `RAW` sends the bytes as they are.
- `VARCHAR`, `VARRAW`, `LONG VARCHAR` and `LONG VARRAW` have a length field before the data (which a group can hold as its first item).
- The scale of `DECIMAL` and `DISPLAY` rounds the value.
- ANSI dynamic SQL takes its type code and length from the VAR when `TYPE` and `LENGTH` are not set.
- `NUMBER` and `VARNUM` hold the internal format of Oracle numbers (an exponent byte and up to 20 base-100 digits, G 8.0.5 4-13, Table 4-13 on 4-38 of 10.2), which a number of the description is put in. Only the bytes of the number are set, after a length byte for VARNUM, and the rest stays as it was. On input NUMBER takes all bytes of the host variable, VARNUM as many as its length byte says.
- `DATE` holds the 7 bytes of Table 4-3 on 4-4, which a text `YYYY-MM-DD` or `YYYY-MM-DD HH:MI:SS` of the description is put in (a negative year is before the Common Era), and which input gives as `YYYY-MM-DD HH:MI:SS`.
- `{ hex = ... }` puts its bytes as they are into any of them.
- `ROWID` keeps the bytes of the description and of the host variable as they are: the manuals say that one "can assume nothing about its contents" (10.2, 4-7) and that its size is system-specific (8.0.5, 4-14).
- `CONVBUFSZ` has no effect, as there is no conversion between character sets.

`EXEC SQL ARRAYLEN` names the host variable which holds the dimension of a host table (G 6-12, 6-13): a statement uses that many elements, or fewer if the table is shorter.

- When a host table of `EXECUTE ... USING` has `ARRAYLEN ... EXECUTE`, each host variable there has to be such a table or a scalar, else the program is in error, as Pro*COBOL gives an error when it precompiles (6-13).
- A host table in a block of PL/SQL (`EXEC SQL EXECUTE BEGIN ... END; END-EXEC`) is passed whole, or as many elements as ARRAYLEN says, and the block is executed once (6-11, 6-12): `with` gives the elements, as `NAMES(1)`.
- A block, or a procedure it calls, can also give such a table back, OUT or IN OUT, as Sample Program 9 does
  (6-10, 6-18 to 6-21): `sets` gives its elements, as `"NAMES(2)" = "X"`, and those it does not give keep their
  values. `sets` cannot give the table itself, nor an element beyond those passed.

A block of PL/SQL, or `CALL`, which gives back NULL has `{ null = true }` in `sets`, as `sets = { COMM = { null = true } }`. It is the same with `[database]`.

- With an indicator the host variable is left as it is and the indicator gets -1, as a value sets it to 0 (G 6-2, 6-9).
- Without one it is ORA-01405 with SQLSTATE 22002, whatever UNSAFE_NULL is, as the option "has no effect on host variables in an embedded PL/SQL block" (14-30). The host variable is left. As the manual does not tell what the other host variables of the block get then, none is set, and the interpreter ends a program which uses one of them before it is given a value (a compiled program refuses the block when it gives back others as well).

Pro*COBOL treats a group of two items at level 49 as a VARCHAR only with `VARCHAR=YES`; with the default `VARCHAR=NO` it is a group of two host variables. A VARCHAR of `PIC N` or `PIC G` is refused (G 4-21, 14-31).

The indicator of a host group can be a group (of which there can be fewer than the items, the first ones) or an elementary indicator table; for a table of groups it can be one elementary indicator table (G 4-20, 7-15). A shorter elementary indicator table for an elementary host table is refused.

`EXPLAIN PLAN`, `AUDIT`, `NOAUDIT`, `ANALYZE` and `COMMENT ON` are parsed. AUDIT, NOAUDIT, ANALYZE and COMMENT are data definition statements, which commit before and after themselves as the other data definition statements do (SQL Language Reference 23, chapter 10).

`CALL "SQLGLM"` and `CALL "SQLGLS"` work in the interpreter and in compiled programs:

- `CALL "SQLGLM"` gives the full message of the last answer with `message` (`SQLERRMC` holds its first 70 bytes and `SQLERRML` their length), cut to MAX-SIZE and at most 512 bytes, blank-padded in MSG-TEXT, with its length in MSG-LENGTH. The Programmer's Guide of 8.0.5 to 26 gives no format of the message beyond that of SQLERRMC; the message is what `message` of the description has.
- `CALL "SQLGLS"` gives the text of the most recently parsed SQL statement — of a prepared statement after PREPARE, or the dynamic statement of EXECUTE IMMEDIATE and EXECUTE — blank-padded in SQLSTM, its length in STMLEN (0 if there is none or the buffer is invalid), and its SQL function code of Table 8-8 in SQLFC (0 for CONNECT, COMMIT, FETCH, ROLLBACK and RELEASE).
  - SQLSTM gets the bytes which Pro\*COBOL has for the text, in the interpreter, compiled programs and Java alike (T0300). These are the bytes of the source or of the host variable of dynamic SQL, in the character set of NLS_LANG (12.2, 4-33; GUID-50BE1BB8), cut before a character; STMLEN counts bytes.
  - A character which the encoding has at two codes keeps the code of the source (GUID-372A5104): X'8790' of Shift_JIS for ≒ comes back as X'8790', not as X'81E0', the code of JA16SJIS.
  - Refused where those bytes are not known, two codes of one character in the text or a text not read from a file, but only when such a character lies within the bytes given (STMLEN); the bytes before it are given. A prepared statement keeps its codes until EXECUTE and OPEN.
  - Also refused: a text with characters other than ASCII when the description does not tell NLS_LANG, and a character which the set of NLS_LANG does not have (US7ASCII when NLS_LANG is not set). A static text meets this only with a host variable whose name is not ASCII: the name is in the text which Pro\*COBOL has, but not in the one which goes to the database (T0301). Test: `statement_bytes_with_a_host_name_not_in_nls_lang_8_16_8_22` (also in Java).
  - Tests: `sqlgls_gives_the_codes_of_the_source_8_16` (cobaltite-interp tests/sql/cases.rs, also in Java); tests/compile/sql-oracle-sqlgls-sjis.cbl (cobaltite-cli, compiled as with `run`).

`CALL "SQLROWIDGET" USING context rowid` puts the ROWID of the last row inserted, updated or selected in that runtime context into the universal ROWID `rowid` (G 10.2, 4-27). It works in the interpreter, in compiled programs and in Java:

- The ROWID comes from `rowid` in the answer of that statement, or with `[database]` from the database. Oracle Database Free 23 gives one after `INSERT`, `UPDATE` and `DELETE` (that of the last row), but none after a query, even `FOR UPDATE`, nor after a block of PL/SQL, so with `[database]` a call after those is refused. Tests: `sqlrowidget_of_pro_cobol` in crates/cobaltite-interp/tests/sql/cases.rs, apps/cobaltite-cli/tests/compile/sql-oracle-rowid and tests/oracle/rowidget.
- Both arguments must be allocated: the context by `CONTEXT ALLOCATE`, the ROWID by `ALLOCATE`. Otherwise the call is refused, as the manual says that they have to be, but not what happens then (4-27).
- Refused: a call after a statement which found no row or ended with an error, or whose answer has no `rowid`, or for which the database gave none. A call before any such statement in the context is refused too. The manual does not say what SQLROWIDGET gives then.

<a id="sqlrowidget"></a>

The default runtime context of `SQLROWIDGET` is a null address or 0 `BY VALUE`, and works in the interpreter and in compiled programs; Java refuses it. The guide passes `NULL`, or `BY VALUE` an item of `S9(9) COMP VALUE 0` "If your compiler does not allow using the figurative constant NULL in a CALL statement" (G 10.2, 4-27; 26ai, 4.8.1).

- `CALL "SQLROWIDGET" USING NULL rowid`, the form of the guide, where the dialect allows `NULL` as an argument: GnuCOBOL, which passes a null address for it ([compatibility.md](compatibility.md#null-as-an-argument-of-call)). Micro Focus, IBM, NetCOBOL, Hitachi, RM/COBOL, ISO 1985 and cobc `-std=cobol85` refuse it, each with its page.
- `CALL "SQLROWIDGET" USING BY VALUE NULL-CONTEXT BY REFERENCE rowid` with `01 NULL-CONTEXT PIC S9(9) COMP VALUE ZERO`, in every dialect which has `BY VALUE`. Another value `BY VALUE` is refused, as the guide passes only 0 so.
- `CALL "SQLROWIDGET" USING OMITTED rowid`, as `OMITTED` passes the null address that `NULL` stands for: "equivalent to passing a null address" (Micro Focus, HRLHLHPDF804); the program which is called finds the address of the parameter NULL (IBM, "Testing for OMITTED arguments", Enterprise COBOL 6.4 Programming Guide, p. 567; RM/COBOL Language Reference Manual, second edition, p. 281; cobc 3.2, measured).
- An item of `SQL-CONTEXT` which holds 0 (after `CONTEXT FREE`, E-15) passed `BY REFERENCE` is still a context which is not allocated, not the default one: the routine gets its address, not a null one.
- An item of `SQL-ROWID` or another handle without a `VALUE` starts null where pointers do, as with GnuCOBOL, whose items without a `VALUE` get a first value. Before T0023 that first value was refused for the handles, which made every GnuCOBOL program with `SQL-ROWID` fail to run.
- Java refuses the translation of a call with the context `BY VALUE`, and of any `CALL` with `OMITTED` or `NULL`, as `CobolSql.sqllib` is not told how an argument is passed yet.
- Tests: `sqlrowidget_in_the_default_context_of_pro_cobol` in crates/cobaltite-interp/tests/sql/cases.rs (GnuCOBOL with `NULL`, IBM and Micro Focus with `OMITTED` and 0 `BY VALUE`); apps/cobaltite-cli/tests/compile/sql-oracle-rowid-null-gc (GnuCOBOL, `NULL`) and sql-oracle-rowid-default (Micro Focus, 0 `BY VALUE` and `OMITTED`), each with a `.shows`; with Oracle Database Free tests/oracle/rowidget-default (IBM, 0 `BY VALUE`).

Without a `message`, a statement which ends with "no data found", SQLCODE +1403 or +100 with MODE=ANSI, gets `ORA-01403: no data found` in SQLERRMC and its length in SQLERRML, with answers and with `[database]`:

- SQLERRMC holds "the message text for the error code stored in SQLCODE" (Programmer's Guide 12.2, 8-9, 8-13; the same in 8.0.5 and 26).
- The text is that of Oracle Database Error Messages 8.0.5 (15-111), 11.2 (3-39), 12.2 (68-47) and 21 (72-59), the same in all of them.

A text of dynamic SQL which begins with `BEGIN` or `DECLARE` is a block of PL/SQL: in `PREPARE` and `EXECUTE ... USING`, all host variables are in USING, and the answer gives the output ones back with `sets`, named by the host variable of USING or by the placeholder of the block; the tables in the block are found from its statements (G 9-22).

### Pseudotypes of Pro*COBOL

`SQL-CURSOR`, `SQL-CONTEXT`, `SQL-ROWID`, `SQL-BLOB`, `SQL-CLOB`, `SQL-NCLOB` and `SQL-BFILE` are
pseudotypes of Pro*COBOL for host variables without a picture (G Table 4-6 on 4-12, 4-25, 6-23, 12-6, 13-5).
What the precompiler makes of them is mostly not told: a `SQL-CURSOR` variable "is implemented as a COBOL
group item in the code that Pro*COBOL generates" (6-22), without its fields, and the others are handles to
memory which `ALLOCATE` gives (E-7, E-37). Checked in the Programmer's Guide of 8.0.5 to 26, the Release Notes
of 12.1 to 23, the Precompilers 1.8 Programmer's Guide and the Pro*COBOL 1.8 Supplement: no version tells more.
Here they are opaque handles. `SQL-CONTEXT` has the 4 bytes of the `S9(9) COMP` items which the manual's
example passes to a subprogram that redeclares them as `SQL-CONTEXT` (12-5, 12-6), and counts as a signed
binary number of 9 digits. The others have the length of an address of the dialect, and count as pointer
items, so COBOL statements do not compute with them, and the description of the input puts no value into them.

### Handles and runtime contexts of Pro*COBOL

`ALLOCATE :v` and `FREE :v` take a host variable of `SQL-CURSOR`, `SQL-ROWID`, `SQL-BLOB`, `SQL-CLOB`,
`SQL-NCLOB` or `SQL-BFILE`, and `CONTEXT ALLOCATE :c` and `CONTEXT FREE :c` one of `SQL-CONTEXT` (E-7, E-14,
E-15, E-37, 13-6); another one is refused. None asks the database, except that with a database an internal
LOB of `ALLOCATE` is made empty there (see below): `ALLOCATE` puts a new handle into the
variable, which is not 0, and `FREE` gives it back. `CONTEXT FREE` puts a null pointer, 0, into the variable
(E-15); `FREE` does not, as the manual does not say so. `FREE` of a handle which is not allocated, or no
more, stops the run, as the manual only says that it has to be (E-15, E-37). `ALLOCATE` and `FREE` of a
table of locators are for as many elements as `FOR :n` says, or for all (13-6).

`CONTEXT USE :c` and `CONTEXT USE DEFAULT` count for the executable statements after them in the source, as
`WHENEVER` does (12-6, E-15). Each runtime context has its own connections (12-7, example 1), so here its own
prepared statements, open cursors and descriptors: a cursor opened in one is not open in another. A statement
after `CONTEXT USE :c` with a context which is not allocated stops the run (12-6, E-15).

A host variable of `SQL-CONTEXT` in any other SQL statement is refused: a runtime context has no external
datatype (Table 4-6 on 4-12), and the guide takes one only in `CONTEXT ALLOCATE`, `USE` and `FREE` and in
`CALL "SQLROWIDGET"` (12-6, 4-27, E-14, E-15). Test: `handles_of_pro_cobol` in
crates/cobaltite-interp/tests/sql/cases.rs.

`ENABLE THREADS` needs the precompiler option THREADS=YES, and is refused without it (E-27). It must be
executed once, before all other executable statements (12-6, E-27); a second one, or one after another
statement, stops the run, as the manual does not say which error it is. With THREADS=YES each executable
statement other than `ENABLE THREADS`, `CONTEXT ALLOCATE` and `CONTEXT FREE` must be after a `CONTEXT USE` of
a context, not of `DEFAULT`, or it is refused, as the precompiler does (12-5, 14-29). The threads themselves
are not started here: COBOL starts them, not SQL.

### Cursor variables of Pro*COBOL

A cursor variable, of `SQL-CURSOR`, is opened by a block of PL/SQL, directly with `OPEN :cv FOR ...` or by
a stored procedure which it calls (6-23, 6-24). Its answer gives the rows of the query in `opens`, by the name
of the host variable, which must have been allocated:

```toml
[[sql]]
statement = "EXECUTE BEGIN demo_cur_pkg.open_emp_cur(..."
sqlcode = 0
[sql.opens]
EMP-CURSOR = [["ADAMS"], ["BLAKE"]]
```

Opening one which is open opens it again, as `OPEN ... FOR` of PL/SQL does. `FETCH :cv INTO ...` gets the next
row, or the next rows into tables, as `FETCH` of a cursor does: with NOT FOUND when there are fewer, and
SQLERRD(3) counting all which were fetched (6-24, 8-6); an answer for the `FETCH` itself is taken first. It has
no other form, nor a descriptor (6-24). `CLOSE :cv` closes it (6-25), and `FREE :cv` too. `FETCH` of a cursor
variable which is not allocated or not open stops the run, as the manual only says that it cannot be done
(6-25). After `COMMIT` or `ROLLBACK` a `FETCH` needs an answer, as whether the cursor variable is still open
depends on its query, which Pro*COBOL does not see. A cursor variable in `USING` of dynamic SQL is refused, and
so is `opens` in the answer of a block of dynamic SQL: "Cursor variables are not supported in dynamic SQL" (6-27).

### LOBs of Pro*COBOL

A locator of `SQL-BLOB`, `SQL-CLOB` or `SQL-NCLOB` gets an empty LOB from `ALLOCATE` (13-5); one of `SQL-BFILE` has no file until `LOB FILE SET` or a statement gives it one (13-6). NULL is a locator which is not initialized, and needs no indicator (13-8).

- A statement which gets a LOB into such a host variable takes it from its answer: the text of a CLOB or NCLOB, a text or `{ hex = "..." }` for a BLOB, and `"directory/filename"` for a BFILE, split at the first `/`.
- The other way round, a locator in `VALUES` or `WITH` gives the database the text of the CLOB, the bytes of the BLOB in hexadecimal, two upper-case digits each, or `directory/filename`, and NULL if it is not initialized.
- A host variable of `SQL-ROWID` keeps the text which an answer gives it in the same way.
- A block of PL/SQL, also one of dynamic SQL, sets a locator through the `sets` of its answer, as an OUT or IN OUT parameter, which the manual implies when it allows only IN for a locator written through the LOB Buffering Subsystem and not flushed (13-7). Such a locator, and `SELECT` into a locator for which buffering is enabled, stop the run.

The files of BFILEs are in the description of the input, by the alias of their `DIRECTORY` and their `FILENAME`
as `LOB FILE SET` or `BFILENAME` give them, which must be the same, also in case:

```toml
[[bfiles]]
directory = "LOB_DIR"
filename = "image.gif"
content = { hex = "474946383961" }  # or a text
```

The statements of LOBs (13-8 to 13-19, E-42 to E-50) are executed without asking the database. Amounts and
offsets are of bytes for BLOBs and BFILEs, of characters for CLOBs and NCLOBs, and an offset starts at 1, which
is also its default (13-7, 13-8):

- `READ` reads from the offset into the buffer, whose length is `WITH LENGTH`, else that of the host variable,
  the text of `VARCHAR`, or what follows the length field of `EXEC SQL VAR`; characters are put in as UTF-8,
  and only as many as fit. An amount of 0, or one larger than the buffer, reads by polling: each `READ` gives
  the next piece, and the one which reaches the end gives NOT FOUND, 1403 or what MODE makes of it, with the
  amount of that last piece (13-15, 13-20). Read at once, NOT FOUND comes only when the offset is after the
  end. A CLOB is padded with spaces in a buffer of fixed length; for a BLOB the rest of the buffer is left as
  it was. A BFILE must have been opened by that locator (13-16).
- `WRITE` writes the buffer at the offset, or at the end with `APPEND`, with zero bytes or spaces before it if
  that is after the end; `ONE`, the default, writes the amount, which the buffer must have; `FIRST`, `NEXT` and
  `LAST` write each piece after the one before, and `LAST` puts the sum into the amount, which must not be
  less than that of `FIRST` (13-17). `NEXT` and `LAST` with an offset are refused, as the manual does not
  have one there.
- `COPY` and `LOAD FROM FILE` stop at the end of the source without an error, and fill a gap with zero bytes
  or spaces (13-10, 13-14). `LOAD` puts the bytes of the file into a CLOB or an NCLOB as AL16UTF16, pairs
  of bytes, big-endian, as the database reads them (below), without converting them, and drops a byte left
  over; it needs a BFILE which that locator opened, as `READ` does; the manual does not say so for `LOAD`.
- `ERASE` overwrites with zero bytes or spaces up to the end, and returns how many (13-12); `TRIM` to a
  length larger than the current one is an error (13-17); `APPEND` adds a LOB of the same type (13-8).
- `ASSIGN` makes both locators refer to the same LOB, or file (13-9); a BFILE is open only by the locator
  which opened it (13-14).
- `CREATE TEMPORARY` gives an empty temporary LOB, and `FREE TEMPORARY` frees it and leaves the locator not
  initialized (13-10, 13-13).
- `OPEN` opens a LOB READ ONLY, its default, or READ WRITE, and `CLOSE` closes it; for an internal LOB that is
  of the LOB, for a BFILE of the locator (13-14). At most 32 LOBs and 10 BFILEs are open at once, the latter
  being the default of `SESSION_MAX_OPEN_FILES`. `FILE CLOSE ALL` closes all BFILEs (13-12).
- `DESCRIBE` puts the attributes into their host variables, and SQLERRD(3) tells how many (13-18, 13-19).
  `DIRECTORY` and `FILENAME` are cut to fit, and their indicator gets their length then. `CHUNKSIZE` is
  refused, as the database chooses it.
- `ENABLE BUFFERING`, `DISABLE BUFFERING` and `FLUSH BUFFER` follow whether buffering is enabled; writes are
  made at once, but as with the LOB Buffering Subsystem, other statements than `ASSIGN`, `READ` and `WRITE`
  with such a locator, writing after the end, `DISABLE BUFFERING` before `FLUSH`, and `COMMIT` before it,
  are refused (13-7, 13-11).

The manual calls these errors, without saying which; they stop the run:

- a LOB or BFILE which is not initialized; a locator which is not allocated;
- types which differ in `APPEND`, `ASSIGN` and `COPY`;
- a BFILE where only an internal LOB is meant, or the other way round;
- writing to a LOB opened READ ONLY, or to a BFILE;
- closing what is not open;
- `COMMIT` while a LOB is open (13-9);
- locators of different databases in one statement (13-7);
- an amount or offset beyond 4 gigabytes (13-7).

What the manual leaves open stops the run as well:

- changing the empty LOB of `ALLOCATE`, which is in no table;
- changing a LOB of a table whose row was not locked, by `FOR UPDATE` or by the `INSERT` or `UPDATE` whose `RETURNING` gave it (13-5);
- a locator of a LOB of a table after its transaction ended, by `COMMIT`, `ROLLBACK` or a data definition statement (13-3);
- opening what is open.

`ROLLBACK` discards the LOBs which are open (13-9).

### COMMIT of Pro*COBOL

`COMMIT` has `COMMENT 'text'` and `FORCE 'text' [, integer]` as alternatives, and `RELEASE` comes after
`COMMIT [WORK]` or after `COMMENT`, not after `FORCE` (G E-11):
`COMMIT [WORK] [COMMENT 'text' [RELEASE] | FORCE 'text' [, integer] | RELEASE]`.
`COMMIT` with `COMMENT` ends the current transaction as `COMMIT` does; `COMMIT FORCE` commits only the
in-doubt transaction and leaves the current one, so it does not close a cursor which is FOR UPDATE (G 3-17, E-11).

### DESCRIBE

Only the `SQLDA` of Db2 is filled, with the names of columns:

```toml
[[sql]]
statement = "SELECT NAME, PRICE FROM CUST"   # or "DESCRIBE S1 ..."
columns = [{ name = "NAME", type = 448, length = 20, ccsid = 37 }, { name = "PRICE", type = 485, length = [7, 2] }]
```

`type` and `length` are `SQLTYPE` and `SQLLEN`, for decimal numbers the precision and the scale. A
statement which is not a query has `columns = []`. An entry with `columns` is only for `DESCRIBE`, so
`OPEN` needs another one with `rows`. If `SQLN` is less than the number of columns, only
`SQLD` tells that; add `sqlcode = 236` if the database does so. A column of characters or graphic
characters (`SQLTYPE` 448 to 473) needs its `ccsid`, which goes into the last two bytes of `SQLDATA`; it is 65535
for `FOR BIT DATA`. Large objects are refused. `OPEN`, `FETCH` and `EXECUTE` with a
descriptor need `SQLDATA` and `SQLIND` which are pointers. A `SQLNAME` of 8 bytes which starts with `X'0000'` and has
the flag `X'0001'` in bytes 5 and 6 describes a host-variable array, with the number of its elements in bytes 7 and 8:
a `FETCH` of a rowset needs them, a `FETCH` of one row fills the first elements, and `EXECUTE ... FOR n ROWS` takes `n`
of each. Its last `SQLVAR` is for the number of rows, and has the flag `X'0002'`.

### Descriptors of Pro*COBOL

With `--precompiler-option DYNAMIC=ANSI`, or `MODE=ANSI`, Pro*COBOL keeps the descriptors of ANSI dynamic SQL (Pro\*COBOL Programmer's Guide 10.2, chapter 10). Without the option they are refused.

- Taken: `ALLOCATE`, `DEALLOCATE`, `SET` and `GET DESCRIPTOR`, `DESCRIBE INPUT | OUTPUT ... USING [SQL] DESCRIPTOR`, and `USING [SQL] DESCRIPTOR` of `EXECUTE` and `OPEN`, and `INTO [SQL] DESCRIPTOR` of `FETCH`.
- Refused: `INTO DESCRIPTOR` of `EXECUTE` and `OPEN`, as the manual does not say which descriptor the host variables of `RETURNING` belong to.
- The descriptors live as long as the program runs; `GLOBAL` ones are known to all files, `LOCAL` ones (the default) only to the file which allocated them.

`DESCRIBE OUTPUT` needs an answer with `columns`, each with what the database tells about the column:

```toml
[[sql]]
statement = "DESCRIBE OUTPUT S1 ..."
columns = [
  { name = "ENAME", oracle-type = 1, oracle-length = 10, nullable = 1 },
  { name = "EMPNO", oracle-type = 2, oracle-length = 22, precision = 4, scale = 0, nullable = 0 },
]
```

`oracle-type` is the type code which the database gives: an Oracle type with `TYPE_CODE=ORACLE`, an ANSI code of Table 10-1 or the negative of an Oracle code with `TYPE_CODE=ANSI`. `oracle-length` is `LENGTH`, in characters for NCHAR and otherwise in bytes. The others are optional:

- `precision`, `scale`;
- `nullable` (1 if the column can have NULL values);
- `octet-length`, `internal-length`, `character-set`;
- `national-character` (2 for NCHAR or NVARCHAR2, 1 for a character column, 0 otherwise).

A column has either `type` and `length` of Db2 or these, not both. `DESCRIBE INPUT` tells `COUNT` and the names of the bind variables, as the text of the statement has them.

The DATA of an item is converted by its TYPE as the codes of Table 11-2 (11-12) have it: TYPE_CODE=ORACLE takes those codes, TYPE_CODE=ANSI those of Table 10-1 (10-3) and the negative of an Oracle code. With value semantics TYPE has to be set before DATA. For a host variable of `PIC X(n)`, as `EXEC SQL VAR` gives them (4-6 to 4-8):

- VARCHAR (9) and VARRAW (15) have a length field of two bytes before the data;
- LONG VARCHAR (94) and LONG VARRAW (95) one of four;
- RAW (23) and LONG RAW (24) are the bytes as they are;
- NUMBER (2) is the bytes of the internal format of Oracle (4-7), as with `EXEC SQL VAR ... IS NUMBER`: Table
  11-2 gives it `PIC X(n)`.

VARCHAR2 (1) is for a `PIC X(n)` with any MODE. Table 11-2 tells which COBOL datatype goes with a code ("PIC X(n)
when MODE=ANSI" is the one which is VARCHAR2 by itself), not which codes may be set: "you must set the type to be
the external type of your host variable" (10-12). Sample Program 12 sets 1 for a `PIC X(80)` with DYNAMIC=ANSI only
(10-22 to 10-25), and the samples of Method 4 coerce to 1 (11-16). The guides of 8.1.5 to 26 have the same table
and samples; 8.0.5 has no ANSI dynamic SQL.

An output item needs only TYPE and LENGTH before the `FETCH`, set or from `DESCRIBE OUTPUT`. Without DATA the
`FETCH` keeps each value in the item, by its TYPE and LENGTH, and `GET DESCRIPTOR ... DATA` copies it into its
host variable, as into any host variable: a number as characters for a `PIC X`, and cut with `SQLWARN1` if it does
not fit. The guide says to set the outputs "before doing a FETCH", and "After the FETCH of the output descriptor,
use GET DESCRIPTOR to access the returned data" (10-4); ANSI value semantics "makes a copy", which only `REF DATA`
does not (10-5). Sample Program 12 does this (10-24, 10-25), in all the guides of 8.1.5 to 26.

What is refused, as the manuals do not tell it:

- VARNUM (6) and DATE (12), whose internal formats of Oracle no COBOL datatype has (Table 4-3 on 4-4),
  and the ANSI types NUMERIC, SMALLINT, REAL, DOUBLE PRECISION, DATE and CHARACTER VARYING, as the manual does not
  say which COBOL datatypes they are for;
- LENGTH without a value with TYPE_CODE=ANSI (the default lengths are not in the manual); RETURNED_LENGTH for
  anything but VARCHAR2 (1) and LONG (8), as it is "undefined for fixed-length character types" (10-12, 10-19);
  RETURNED_LENGTH in `PIC S9(9) COMP`, which 10-4 does not allow and the example on 10-6 has;
- what the runtime errors are: ALLOCATE of a descriptor which is allocated, DEALLOCATE of one which is not (10-10,
  10-11), SET VALUE n with n above COUNT, OPEN or EXECUTE with a descriptor whose COUNT is not the number of the bind
  variables, OPEN without USING for a statement which has them (10-18), and an item number which is not above 0
  (10-11). Table 8-4 has "07008 invalid descriptor count" and "07009 invalid descriptor index", but not which
  statements give them.
  - Looked for in the Programmer's Guide 8.1.5 to 26 (chapter 10, appendix E, Table 8-4), the
  Release Notes 12.1 to 23, Getting Started 8.1.6 to 10.2, the Pro\*COBOL Supplement and the Pro\*C/C++ Programmer's
  Guide 1.8, and the SQL Language Reference 19, 23 and 26;
- INTO DESCRIPTOR of EXECUTE and OPEN, which is for the returning clause of DML (10-17, 10-18): no manual says which
  descriptor the host variables of RETURNING belong to, nor has an example (the Programmer's Guide 8.0.5 to 26, the
  SQL Language Reference 19, 23 and 26, the Pro\*C/C++ Programmer's Guide 19).

`FETCH ... USING DESCRIPTOR` is taken as `INTO DESCRIPTOR`: the example on 10-7 writes USING, the syntax on 10-19
INTO.

#### The SQLDA of Method 4

The SQLDA of Oracle dynamic SQL Method 4 is a group item of the program, named without a colon or quotes (Pro\*COBOL Programmer's Guide 10.2, chapter 11):

- `DESCRIBE [SELECT LIST FOR] statement INTO group` and `DESCRIBE BIND VARIABLES FOR statement INTO group`;
- `USING DESCRIPTOR group` of `OPEN`, `EXECUTE` and `FETCH`.

How these statements get their data:

- `DESCRIBE BIND VARIABLES FOR` takes the names of the placeholders from the text of the prepared statement, so it needs no answer.
- `DESCRIBE SELECT LIST FOR` needs one with `columns`, as for `DESCRIBE OUTPUT`; for the SQLDA `nullable` is required, and `precision` and `scale` for a NUMBER column.
- `OPEN` and `EXECUTE ... USING DESCRIPTOR` take the values of the bind variables from the buffers which the SQLDA addresses, and match an answer by their names in the text of the statement.
- `FETCH ... USING DESCRIPTOR` puts the rows into those buffers, with the types and lengths of the SQLDA.

The buffers, by external datatype:

- NUMBER (2), FLOAT (4), VARNUM (6), VARCHAR (9), ROWID (11), DATE (12), VARRAW (15), RAW (23), LONG RAW (24), LONG VARCHAR (94) and LONG VARRAW (95) have the format which EXEC SQL VAR gives them (Table 11-2 on 11-12 refers to chapter 4 for it), with the length field of VARCHAR and the like in the buffer; with little-endian rules that length field is in the byte order of the machine, unlike EXEC SQL VAR (see below). So a NUMBER column which is not coerced is fetched in the internal format of Oracle (11-14).
- DECIMAL (7) needs a conversion format string, `PP.+SS` or `PP.-SS` at the address in SELDFMT or BNDDFMT with its length in SELDFMTL or BNDDFMTL, which gives its precision and scale (11-7, 11-8). The format is only read for it, as the manual has formats only for packed decimals, and a negative scale is refused.
- Refused: STRING (5) and CHARZ (97), as Table 11-2 has them for EXEC SQL VAR only; UNSIGNED (68), as it has it as not supported; DISPLAY (91), as the SQLDA has no scale for it.

More of Method 4, as it is here:

- The SQLDA is found by the names of its fields (11-4 to 11-10): SQLDNUM, SQLDFND, and a table which
  OCCURS (SELDVAR or BNDDVAR) of SELD*/BNDD* V, FMT, VLN, FMTL, VTYP, I, H-VNAME, H-MAX-VNAMEL,
  H-CUR-VNAMEL, and optionally I-VNAME, I-MAX-VNAMEL and I-CUR-VNAMEL. SELDFCLP/BNDDFCLP and
  SELDFCRCP/BNDDFCRCP (reserved, zero, 11-10) are not looked at. `DESCRIBE statement INTO group` is
  `DESCRIBE SELECT LIST FOR` (11-17).
- `CALL "SQLADR"` stores the address of BUFFER in ADDRESS (11-10); `CALL "SQLPRC"` and `CALL "SQLPR2"`
  give the precision and scale of a length (11-14, 11-15); `CALL "SQLNUL"` clears the high bit of a datatype
  code and gives the NULL status (11-15). They work in the interpreter and in compiled programs, as the
  SQLDA does.
- DESCRIBE BIND VARIABLES FOR sets SQLDFND (negative when there are more than SQLDNUM, 11-5), the names of
  the placeholders and their lengths (and those of indicators, written `:NAME:IND`), and the datatype codes
  to zero (11-11). A `?` placeholder, whose name is not told, gets `?`. A name longer than MAX-VNAMEL is
  refused, as the manual does not tell what Oracle writes then (11-9). A statement with RETURNING ... INTO
  is refused: Method 4 does not support DML RETURNING (11-1).
- DESCRIBE SELECT LIST FOR sets SQLDFND, the names, the internal datatype codes of Table 11-1 with the high
  bit set when the column allows NULL (11-8, 11-15), and SELDVLN: `oracle-length`, or for NUMBER the
  precision in the next-higher byte and the scale in the low byte (11-7, 11-14). The manual does not tell how
  a negative scale is written there; here the low byte is a signed byte of two's complement. Not told either
  in the Programmer's Guide 10.1 to 26, the Pro*COBOL Supplement 1.8 or the Pro*C/C++ Programmer's Guide 1.8.
- SQLPRC gives zero for "certain SQL datatypes" (11-15): here those whose scale is -127, which Table 11-4 on
  11-15 has for FLOAT, FLOAT(n), REAL and DOUBLE PRECISION; SQLPR2 gives them back.
- FETCH left-justifies characters and right-justifies numbers (11-28), and sets the indicator to -1 for a
  NULL, 0, or the length when a text is cut (11-8). A NUMBER of the rows of the description goes into a
  character buffer as the description writes it, as the rows do not tell the scale of the column: 482.50 in
  a NUMBER(7,2) column is 482.5 there.
- The indicator at SELDI/BNDDI is written as a fullword of 4 bytes: Figure 11-1 (11-4) declares PIC S9(4)
  COMP, the examples on 11-18 and 11-26 PIC S9(9) COMP. With `FOR :n` of EXECUTE and FETCH, the element for
  the next row of item j is SELDVLN(j)/BNDDVLN(j) bytes after the one before it (11-29), and its indicator 4
  bytes after the one before it, which is not told either.
- The buffers of INTEGER (3) and the indicators are read and written in the byte order of the machine, which the rules tell (`run.byte-order`); without that rule the program is refused.
  - "For byte-swapped platforms, use COMP5 instead of COMP when declaring a SQLDA" (10.2, 11-3; 26, GUID-55C667BD), and Table 11-2 (11-12) has COMP5 for INTEGER there.
  - So with the rules of IBM (big-endian) COMP works as in Figure 11-1; with those of Micro Focus (little-endian) the buffers are COMP-5. A COMP buffer there holding 1 is read as 16777216, as SQLLIB would read it.
  - The type is not taken from the USAGE of the buffer: SQLADR gives only an address.
  - The fields of a COMP-5 SQLDA hold whatever fits their bytes, as those of COMP do, so the high bit which DESCRIBE sets in SELDVTYP for a column which allows NULL (11-8) fits there.
  - Pinned by `oracle_method_4_integer_byte_order` in `crates/cobaltite-interp/tests/sql/cases.rs`, which the Java runtime runs too, and with a database by `apps/cobaltite-cli/tests/oracle/method4mf.cbl`, `method4.cbl` with COMP-5 and the rules of Micro Focus.
- The length fields of VARCHAR (9), VARRAW (15), LONG VARCHAR (94) and LONG VARRAW (95) in such a buffer are read and written in the same byte order of the machine.
  - Note 2 of Table 11-2 (11-12): "Include the n-byte length field". Pro*COBOL declares it `PIC S9(4) COMP` (10.2, 4-21).
  - With `COMP-5=yes` the items which the precompiler generates are COMP-5, and with `COMP-5=no` "precompiled files generally do not run on Intel platforms" (Getting Started for Windows 10.2, 2-2). So SQLLIB reads the length field in the order of the machine.
  - With the rules of Micro Focus the length field therefore has to be COMP-5. A buffer of `CALL "SQLADR"` which is a group beginning with a COMP, BINARY or COMP-4 item of 2 or 4 bytes is refused before the program runs, whatever it holds: read byte-swapped, 256 would be 1, and the manual does not tell what happens with `COMP-5=no`.
  - `PIC X(n) VARYING` makes its -LEN COMP here, as the option COMP5 is refused (see "COMP5 and FORMAT"), so under those rules a VARYING item given to `CALL "SQLADR"` is refused in the same way.
  - EXEC SQL VAR keeps the high-order byte first: no page says whether `COMP-5=yes` converts a length field which the program declares itself ("potential host variables").
- A buffer of FLOAT (4) is COMP-1 or COMP-2 of the program (Table 11-2 on 11-12): hexadecimal with the rules of IBM, binary with those of Micro Focus (`run.floating-point`).
  - "set SELDVTYP(J) to 4 and SELDVLN(J) to the length of COMP-1 numbers on your system" (10.2, 11-14).
  - Before 2026-12-22 it was read as binary floating point under every rule set.
- Both are pinned by `oracle_method_4_length_fields` and `oracle_method_4_float` in `crates/cobaltite-interp/tests/sql/cases.rs`, and host variables of COMP-1 and COMP-2 outside Method 4 by `comp_1_and_comp_2_host_variables`. The Java runtime runs all three and gives the same bytes.
- Open: the fields of the SQLDA itself (SQLDNUM, SELDV, SELDVLN and the others) are read by their USAGE, so a COMP SQLDA also works with little-endian rules, although the same note of 11-3 asks for COMP5 there. Real SQLLIB on such a platform would probably misread it; no page says what it does, so here it is more forgiving than SQLLIB.
- OPEN or EXECUTE when the number of placeholders is not SQLDNUM is refused, as the manual does not tell
  what happens then.
- The names SELLN, SELTYP, SELPREC, SELSCL, SELNUL and SELNAM, which a short list of the fields of Method 4
  had, are in no SQLDA of Method 4 of the Programmer's Guide 8.0.5 to 26: SELTYP, SELPREC, SELLEN and SELNAME
  are items of ANSI dynamic SQL (10-6), and SELSCL and SELNUL do not occur at all.

### WHENEVER of Pro*COBOL

The scope of a `WHENEVER` is positional: it holds to the end of the source file, also for the SQL
statements of the program units after the one it is in, until another `WHENEVER` for the same
condition replaces it (G 8-15, E-69). Its action is put at the statement, so the paragraph its label
names is one of the program with the statement; with none of that name there, it is not defined. A name
which is not defined is refused before the run, where a statement in the scope uses it: `DO PERFORM`
puts a PERFORM after each statement in the scope (Pro*COBOL Programmer's Guide 12.2, 8-14), with "the
usual rules for PERFORMing a paragraph" (8-15), and an action which names what is not in the program
unit is an error "at compile or run time" (8-17); the guides and the Error Messages do not have a
message of the precompiler for it, so it is the compiler which reports it. Without a statement in the
scope there is no PERFORM, and nothing is refused.

A `DO PERFORM` or `GOTO` whose paragraph the program does not have stays refused before the run, and the message says why and what to do: define the section or paragraph. There is no option to defer the refusal to the moment the action would fire, as no compiler accepts such a program.

- Pro\*COBOL generates a plain PERFORM there, to which "the usual rules for PERFORMing a paragraph or section apply" (Programmer's Guide 26, GUID-CA276F71; 19c 8.3.9.1, 8-15); `GOTO` "branches to the specified paragraph or section" (GUID-3BA38460; 19c 8.3.8.9, 8-14).
- The COBOL compiler refuses an undeclared procedure name as COBCH0348 (Visual COBOL 12.0 Messages, ovb1742952362934; SE 4.0 SP2 emsynt 0348). A serious error is one for which "the compiler will not generate code unless corrected" (SE 4.0 SP2 emsynt), and CHANGE-MESSAGE cannot lower a serious error unless a directive raised it to serious (Object COBOL Developer Suite 4.2 and SE 4.0 SP2, cyadir.htm, CHANGE-MESSAGE).
- A deferred refusal for test doubles was considered and rejected (user, 2026-12-22): it is not what the compiler accepts, and no manual grounds it.
- `cobaltite check` reports it before any run, as an error with the ID `check.names.no-procedure` and the same text, at the label of the WHENEVER (a warning, with a note, when text of the program was not understood). The interpreter, Java and native code share the refusal: it comes from the lowering they all use. Tests: `whenever_of_pro_cobol`, `check_a_whenever_of_pro_cobol_without_its_paragraph`. Search record: [evidence.md](evidence.md#procobol-areas-tabs-host-whenever).

### A subquery as the table of Pro*COBOL

The table of INSERT, UPDATE and DELETE can be a subquery (G E-23, E-40, E-64), whose rows are those of its base table, as with a view.

The SQL Language Reference 23 (CREATE VIEW, "Notes on Updatable Views", and DELETE) lets the rows of a view be changed only through INSTEAD OF triggers, which a subquery does not have, if its query has:

- a set operator, DISTINCT, an aggregate or analytic function;
- a GROUP BY, ORDER BY, CONNECT BY or START WITH clause;
- a subquery in its list of columns.

The subquery of these statements cannot have ORDER BY at all (DELETE). The database refuses such a statement, so its answer must be an error (a negative SQLCODE); one with another SQLCODE is an error of the description.

- HAVING counts as GROUP BY does, as its rows are groups.
- The aggregate functions are those of the list in that manual ("Aggregate Functions"), with an analytic one known by `OVER`.
- A query in `FROM` is looked at as well.

For these the answer tells what happens, as it depends on the database: what the rows of a join, of other functions (the database may have aggregates of the user) and of expressions come to. That is on which tables are key-preserved (CREATE VIEW, and ORA-01752 of DELETE), which functions are aggregates, and what an UPDATE which refers to an expression does, of which the manual says only that it cannot "update base table rows". The Oracle Database Administrator's Guide 19c, 24.1.5 ("DML Statements and Join Views"), gives the same rules with ORA-01779 for UPDATE and ORA-01776 for INSERT, and the SQL Language Reference 26 ("Using Subqueries") says that a subquery may stand in place of a table in `INSERT`, `UPDATE` and `DELETE`. So a subquery over more than one table is not refused, by its answer or by the database.

A subquery with a `FOR UPDATE` or `FOR READ ONLY` clause, or with what is not parsed in it, such as a MODEL clause or `WITH READ ONLY`, is one of which the manual does not tell whether its rows can be changed. Without a database the statement is refused when it is executed.

- Of `FOR UPDATE` the SQL Language Reference 23 (SELECT) says only that it is "in general not supported on views", and that it can succeed where the optimizer merges the view.
- Only the database of [`[database]`](#a-database-for-procobol) decides it, and an answer cannot stand for it.
- Oracle Database Free 23 gave ORA-00907 to `FOR UPDATE` and `FOR READ ONLY` there, ORA-42399 to `WITH READ ONLY` and ORA-01732 to MODEL (apps/cobaltite-cli/tests/oracle/subquery.cbl).

### What statements and directives of Pro*COBOL do here

These statements and directives are executed as the Pro\*COBOL 10.2 Programmer's Guide ("G") says. Each was checked against the 10.2 and 10.1 Guides, the Pro\*COBOL 1.8 Supplement and the Precompilers 1.8 Programmer's Guide where they say more (2026-12-16), and each has a test.

| Statement or directive | What it does here | Pages | Tests |
| --- | --- | --- | --- |
| `EXEC ORACLE OPTION` | Left out where it only tells how the precompiler works; refuses the program where it changes what the program does, in any division ([options](#options-of-procobol)) | G 14-5 to 14-7 | `oracle_options`, `options_of_pro_cobol_in_strict_mode` |
| `EXEC ORACLE DEFINE`, `IFDEF`, `IFNDEF`, `ELSE`, `ENDIF` on a line of their own | Directives. CMS, MVS, UNIX and VMS, which Pro\*COBOL may define itself, refuse the program unless `--define` defines them; other symbols count as not defined, with a remark. Which symbols a Pro\*COBOL defines is not known beyond these four | G 2-18 | `conditional_precompilation` |
| `PIC X(n) VARYING` | A VARCHAR, also as the text of a dynamic statement | | `varying_of_pro_cobol` |
| NULL without an indicator | SQLCODE -1405 and SQLSTATE 22002, and no more rows are put; SQLERRMC as in [options](#options-of-procobol) | G 14-30, 7-4, 7-7, 8-9 | `null_without_indicator`, `defaults_of_pro_cobol` |
| `ROLLBACK TO sp`, with or without SAVEPOINT; `ROLLBACK FORCE` | End no cursor | G E-56, E-57 | `defaults_of_pro_cobol`, `rollback_force_of_pro_cobol` |
| `COMMIT`, `ROLLBACK` | End only the cursors which are FOR UPDATE, or of CURRENT OF anywhere in the source, with CLOSE_ON_COMMIT=NO; with YES all without WITH HOLD. A FETCH of such a cursor then needs an answer. From 11.2 on ROLLBACK also ends those WITH HOLD, unless CWH_SQL99=NO | G 3-11, 3-12, 5-11, 14-11; 11.2, What's New xxvii; 26, E.14 | `defaults_of_pro_cobol`, `cursors_after_commit`, `cwh_sql99_rollback_closes_held_cursor` |
| ALTER, ANALYZE, AUDIT, COMMENT, CREATE, DROP, GRANT, NOAUDIT, RENAME, REVOKE, TRUNCATE | End cursors as COMMIT does, also when they fail. Table 2-1 is not a complete list of data definition statements, and does not tell ALTER SESSION apart | G 3-11, E-57, Table 2-1; SQL Language Reference 23, chapter 10 | `defaults_of_pro_cobol` |
| `OPEN` of an open cursor | Opens it again, except with MODE=ANSI | G 14-22, 5-11 | `defaults_of_pro_cobol` |
| The end of the rows | SQLCODE +1403 with `--sql oracle`, or as END_OF_FETCH says, unless the description says `not-found` | G 14-14 | `defaults_of_pro_cobol` |
| `SQLERRD(3)` | 1 or 0 after SELECT INTO; the running total after FETCH | G 8-6 | `defaults_of_pro_cobol` |
| `MINUS`, `START WITH`, `CONNECT BY`; `LOCK TABLE` of one or more tables | Parsed and executed | G E-60, 3-17 | `start_with`, `sql_of_oracle`, `oracle_sql_of_pro_cobol` |
| `EXECUTE IMMEDIATE` | Its text may be without quotes, or a host variable without its colon | G E-32, 10-17 | `execute_immediate_of_pro_cobol` |
| `WHENEVER ... DO PERFORM`, `DO CALL ... USING`, `STOP`, `NOTFOUND` | As the Guide says ([WHENEVER](#whenever-of-procobol)) | G E-68, 8-11 to 8-13 | `whenever_of_pro_cobol` |
| `RETURNING ... INTO` of INSERT, UPDATE and DELETE | Gives a row back as `SELECT ... INTO` does, and is NOT FOUND without one | G 5-7, E-23, E-40, E-64, 8-15 | `returning_of_pro_cobol` |
| `FOR :n OPEN` | Tells how many elements of the tables of `USING` are processed ([SQL](#sql)) | G 7-12, E-51, 9-21 | `for_of_open`, `open_with_scalars_of_pro_cobol` |
| `CALL ... INTO` | Receives the value which the function returns, with its indicator | G E-9, 6-16 | `call_into_of_pro_cobol` |
| `COMMIT ... COMMENT`, `COMMIT ... FORCE` | COMMENT ends the current transaction as `COMMIT` does; FORCE commits only the in-doubt transaction and leaves the current one ([COMMIT](#commit-of-procobol)) | G E-11, 3-17 | `commit_of_pro_cobol` |
| `PARTITION (p)` of the table of INSERT, UPDATE and DELETE | Changes the rows of that partition of the table | G E-23, E-40, E-64 | `partition_of_pro_cobol` |
| A subquery as the table of INSERT, UPDATE and DELETE | Changes the rows of its base table as that of a view ([subquery](#a-subquery-as-the-table-of-procobol)) | G E-23, E-40, E-64 | `subquery_as_the_table` |
| A database link after a table or a procedure | Told apart from its name ([finding dynamic SQL](#finding-dynamic-sql)) | | `database_links` |

### Statements of Pro*COBOL which are refused

These are refused, with the reason, because the manuals do not say what they do. "G" is the
Pro\*COBOL 10.2 Programmer's Guide.

- `WHENEVER ... DO CALL` of a name without quotes. The manual says only that the name "may have to be
  in double quotes" (G 8-13), and its example has them. The Programmer's Guide of 8.1.5 to 26 has the
  same sentence and example (8.0.5 has no DO CALL); the Japanese guides of 11.1 and 26 have the same
  ("二重引用符で囲むことが必要な場合があります"); the Release Notes of 12.1 to 23, the Getting Started
  guides and the Pro\*COBOL 1.8 Supplement do not mention it, and in the Precompilers 1.8 Programmer's
  Guide DO CALL is for FORTRAN. Checked again on docs.oracle.com on 2026-12-21: the Pro\*COBOL
  Programmer's Guide of 26ai, 21c, 19c, 12c, 11.2 and 9.2 has the same sentence (Error Handling and
  Diagnostics; 26ai, Embedded SQL Statements and Precompiler Directives: "The subprogram to be
  executed. It may have to be inside quotes"); the Pro\*FORTRAN Supplement 21c has `EXEC SQL WHENEVER
  <condition> DO CALL <subroutine_name>` with names of FORTRAN subroutines; Pro\*C/C++ has no DO CALL.
  None says what a name without quotes is in COBOL.
- Tables of host variables in `RETURNING ... INTO`. The manual does not tell how they are used (G 5-7,
  E-23, E-40, E-64), nor do its versions of 8.1.5 to 26 (8.0.5 has no RETURNING), the FOR clause and
  the chapter on host tables (G 7-12; also the Japanese guide of 26), or the tables of ANSI dynamic
  SQL, whose `INTO DESCRIPTOR` of EXECUTE implements RETURNING ("Using Tables for Bulk Operations",
  26). The SQL Language Reference of 19, 23 and 26 says only that with several rows the values go "in
  bind arrays". Checked again on docs.oracle.com on 2026-12-21: the Pro\*COBOL Programmer's Guide 26ai
  has the same words for the DML Returning Clause (Embedded SQL), and its chapter Host Tables lists
  host tables only as "input variables in the INSERT, UPDATE, and DELETE statements and as output
  variables in the INTO clause of SELECT and FETCH statements", not mixed with scalars "in the VALUES,
  SET, INTO, or WHERE clause", with no word of RETURNING; the Pro\*C/C++ Programmer's Guide 26ai says
  the same of Host Arrays, and of the DML Returning Clause that "Support for DML statements with a DML
  returning clause that affects more than a single row is not supported by ANSI DYNAMIC SQL"; the SQL
  Language Reference 26ai repeats "in bind arrays" for INSERT, UPDATE and DELETE. The array interface
  for DML RETURNING is that of OCI (Oracle Call Interface Programmer's Guide, "Array Interface for DML
  RETURNING Statements in OCI"), not Pro\*COBOL. None tells how host tables are used in
  `RETURNING ... INTO`.
- A statement with `q'...'` or `nq'...'`, the literals of Oracle with a quote of their own, with or
  without `--strict`. No guide of Pro\*COBOL says how the precompiler reads them, and the tokens of
  COBOL split such a literal at each quote in it, so what follows it, up to `END-EXEC`, cannot be
  relied on. PL/SQL has them from 10.1 (2-6 of the PL/SQL User's Guide and Reference 10.1). Searched,
  without a find:
  - the Programmer's Guides of Pro\*COBOL 1.8 and 8.0.5 to 26 (PDF and HTML, English and Japanese),
    their Release Notes and Getting Started;
  - the Pro\*C/C++ Programmer's Guide 19;
  - for `q'[`, `q'{`, `q'(`, `q'<`, `q'!`, `nq'`, "quoting mechanism" and "alternative quoting".

  Only Q or NQ right before a string in apostrophes is looked at; the tokens of other dialects and
  other precompilers are as before (test `q_quotes_of_pro_cobol` of the interpreter).

### REQUEST BEGIN, REQUEST END and BOOLEAN of Pro*COBOL

`REQUEST BEGIN` and `REQUEST END` of 23.6, with `AT` or without it, are answered by the description of
the input as other statements are (5.10 of the guide 26). `REQUEST END` rolls back a transaction which
is not committed, and `REQUEST BEGIN` replaces the connection by a new one if a planned maintenance was
notified or the connection does not answer. Whether that happens only the database knows: so after
`REQUEST END` the cursors which `ROLLBACK` may close may be closed, after `REQUEST BEGIN` all of them, and
a `FETCH` of them needs its own answer; a locator of a LOB of a table is no more known to be for it.
With a LOB open they stop, as `ROLLBACK` discards it (13-9). The ORACA does not get their text.

A BOOLEAN column of 23 is `true` or `false` in an answer. A `PIC 9` gets 1 or 0, a `PIC X` "a true or
false value" (5.4 of the guide 23; Table 4-3 has `PIC 9(1)` and `PIC X(5)`), which is `TRUE` or `FALSE`
with spaces after it, as a CAST of BOOLEAN to CHAR(n) gives it; a `PIC X` too short for it stops, as the
CAST is an error then (SQL Language Reference 23, Boolean Data Type). Other external datatypes of `VAR`
are refused for it, and so are descriptors, for which the guide tells BOOLEAN of C only (9.18). A host
variable of `EXEC SQL VAR ... IS BOOLEAN` gives TRUE for "TRUE", "true" and an integer other than 0, and
FALSE for "FALSE", "false" and 0; other values stop (4.1.2.24). Table 4-2 gives BOOLEAN no length and no
code, so `BOOLEAN(n)` and BOOLEAN in Method 4 are refused. In `with` of an answer `true` and `false` match
a text as the database takes it: the literals of Table 2-6 of the SQL Language Reference 23 (`true`,
`yes`, `on`, `1`, `t`, `y` and the others) in any case, and numbers.

### SQL99 in the SQL of Pro*COBOL

The SQL of a version of Pro\*COBOL is that of the SQL Reference of the same release. With `--strict` and
`--sql oracle:V` the 41 features of the appendix "Oracle and Standard SQL" of the SQL Language Reference
11.1 (Tables B-1 to B-6: Core SQL:2003 and the optional features of SQL/Foundation:2003) whose syntax is in
`SELECT`, `INSERT`, `UPDATE`, `DELETE`, `MERGE` or the query of a cursor were checked in the SQL References
8.0 to 26 (`reference/oracle`). A form is reported for V before the first release whose SQL Reference has
it. From 11.1 on it is also reported without COMMON_PARSER=YES ("SQL99 Syntax Support", 2-8, and 14-13 of the
guide 11.1) if it is new in SQL99: in Table B-1 or B-2 of the SQL Reference 9.0.1 (Core SQL:1999, B-3 to
B-7), not in what the SQL References 8.0 and 8.1.5 say of SQL92 (Entry SQL, and Table B-1 of 8.1.5 on
B-2), and with a syntax of its own, not the call of a function. The test is `forms_of_sql99_of_pro_cobol`
of the parser; the pages of each form are in `crates/cobaltite-grammars/src/pro_cobol/forms.rs`.

| Feature | Form | First release | New in SQL99 |
| --- | --- | --- | --- |
| E021-09 | `TRIM` | 8.1.5 | no: SQL92 Transitional 7 |
| E071-03, F302 | `EXCEPT`, `INTERSECT ALL`, `MINUS ALL` | 20 | no |
| F051 | `DATE` and `TIMESTAMP` literals; `CURRENT_DATE`, `CURRENT_TIMESTAMP`, `LOCALTIMESTAMP` | 9.0 | yes |
| F052 | interval literals | 8.1.6 | no: not Core SQL:1999 |
| F201 | `CAST` to a built-in type (8.0 casts only to a collection type, 3-84) | 8.1.5 | yes |
| F221 | `DEFAULT` as a value of `INSERT` and `UPDATE` | 9.0 | yes |
| F261 | searched `CASE` 8.1.6; simple `CASE` 9.0; `NULLIF` and `COALESCE` 9.0 | 8.1.6, 9.0 | yes; `NULLIF` and `COALESCE` no, as calls of functions |
| F312 | `MERGE`; with one of `WHEN MATCHED` and `WHEN NOT MATCHED`, or with `DELETE`, 10.1 | 9.0, 10.1 | no |
| F411 | `AT TIME ZONE`, `AT LOCAL` | 9.0 | no |
| F421 | `N'text'` | 8.0.5 | no: SQL92 Intermediate 42 |
| F471 | a scalar subquery in `VALUES` 8.1.7, as an expression 9.0 | 8.1.7, 9.0 | yes |
| F571 | `IS TRUE`, `IS FALSE` | 23 | no |
| S111 | `ONLY` | 9.0 | no |
| S151 | `IS OF` | 9.0 | no |
| S161 | `TREAT` | 9.0 | no |
| T121, T122 | `WITH` | 9.0 | no |
| T431, T432 | `ROLLUP` and `CUBE` 8.1.5; `GROUPING SETS` 9.0 | 8.1.5, 9.0 | yes |
| T611 | `OVER` | 8.1.6 | yes |
| T612 | `WITHIN GROUP` 9.0; `WIDTH_BUCKET` 9.0 (T612.b in Table B-2 of 9.0.1) | 9.0 | `WITHIN GROUP` yes; `WIDTH_BUCKET` no, a function |

In no release, so reported in all: E021-06, `SUBSTRING (... FROM ...)` (only `SUBSTR`), and E021-11,
`POSITION (... IN ...)` (only `INSTR`): Table B-2 of 11.1, B-5, and the same in 9.0.1 to 26; E051-08, `AS`
before the alias of a table, in `FROM` and after the table of `UPDATE`, `DELETE` and `MERGE` (also the
exceptions of F312 and F591 in Table B-6): no `AS` before `t_alias` in `table_reference` of 8.0 to 26.

E121-17, `WITH HOLD` of `DECLARE CURSOR`, is of the precompiler, before `FOR`, so not of the body of the
cursor which COMMON_PARSER has: it is reported before 8.0.5 ("Starting with Pro\*COBOL 8.0", 8-5 of the
guide 8.0.5; no `HOLD` in the Precompilers 1.8), with the statements (test `versions_of_pro_cobol`).

The joins, F041, F401, F402 (`USING`) and F403 (the partitioned outer join, `PARTITION BY` in a join, of 10.1:
"What's New", p. xxxvi, and 19-4 of its SQL Reference), are reported as the joins of SQL99 (note ¹⁵ of
compatibility.md): before 11.1, which is after 10.1, and from it without COMMON_PARSER=YES.

Not reported, as the Oracle8 SQL Reference 8.0 has them already, or they have no syntax of their own:

- T641, `SET (column, ...) = (subquery)` of `UPDATE` (diagram, 4-543).
- F591, a subquery in `FROM` (4-532).
- F281, `LIKE` with a pattern which is a value, and `ESCAPE` (3-8).
- T631, `IN` of a list of one: `expr_list` (3-91).
- T441 and T621: `ABS`, `CEIL`, `EXP`, `FLOOR`, `LN`, `MOD`, `POWER`, `SQRT` (3-18 to 3-24); the
  `WIDTH_BUCKET` of T621 in SQL:2003 is T612.b in 9.0.1, above.
- F831, `FOR UPDATE` with `ORDER BY`: "FOR UPDATE Clause" (4-503) lists what it "cannot be used with", and
  `ORDER BY` is not among them. Silence only, so not reported.
- F441, F442 and F801, the set functions of an expression, with `DISTINCT` and with outer references;
  F481, `IS NULL` (SQL92 Intermediate 48 in Table B-1 of 8.1.5); F561, full value expressions; F555, the
  fractions of seconds, only in the datetime types and literals of 9.0, reported as F051 and in
  `DECLARE TABLE`: none has a syntax of its own.
- E021-04 and E021-05, `CHARACTER_LENGTH` and `OCTET_LENGTH`, which Oracle has as `LENGTH` and `LENGTHB`
  (Table B-2 of 9.0.1 and 11.1): a call of a function, which may be one of the user.

### Oracle's own SQL in Pro*COBOL

The forms of Oracle's own SQL in the same statements are reported in the same way, before the first
release whose SQL Reference has them, by its "What's New" (to 11.2) or "Changes in This Release" (from
12.1) and the syntax diagram of the statement (test `oracle_sql_of_pro_cobol` and `versions_of_pro_cobol`; the pages are in
`crates/cobaltite-grammars/src/pro_cobol/forms.rs` and `pro_cobol.rs`). The SQL References were compared for each word
(`reference/oracle`, 8.0 to 26):

| Form | First release |
| --- | --- |
| `SAMPLE` | 8.1.5 (`sample_clause`, 7-542; the `SAMPLE` of 8.0 is that of `ANALYZE`) |
| `ORDER SIBLINGS BY`; `INSERT ALL` and `INSERT FIRST` | 9.0 (17-10; 16-56) |
| `AS OF SCN`, `AS OF TIMESTAMP` | 9.2 (18-4, 18-6) |
| `VERSIONS BETWEEN`; `MODEL`; `CONNECT BY NOCYCLE`; `CONNECT_BY_ROOT` | 10.1 (19-6; 19-10; 9-3; 4-6) |
| `LOG ERRORS` | 10.2 (17-44) |
| `PIVOT`, `UNPIVOT`; `SKIP LOCKED` | 11.1 (19-7; 19-13) |
| the recursive `WITH`: a list of columns after the name of a query | 11.2 (19-5) |
| `WITH FUNCTION` and `PROCEDURE`; `LATERAL`; `CROSS APPLY`, `OUTER APPLY`; `OFFSET` and `FETCH FIRST` or `NEXT` in a query; `MATCH_RECOGNIZE`; `IS JSON`; `JSON_TABLE` | 12.1 (19-17; 19-22; 19-32; 19-41; 19-44; 6-21; 7-154) |
| `WINDOW` | 20 (p. xxxii) |
| `GRAPH_TABLE`; `SELECT` without `FROM`; `FROM` or `USING` of `UPDATE` and `DELETE`; `OLD` and `NEW` in `RETURNING`; `GROUP BY ALL` | 23 |
| `QUALIFY` | 26 |
| `NULLS FIRST`, `NULLS LAST` of `ORDER BY` | 8.1.6 (`order_by_clause`, 7-580 of the Oracle8i SQL Reference 8.1.6) |
| `WAIT n` of `FOR UPDATE` | 9.0 (`for_update_clause`, 17-11 of the Oracle9i SQL Reference 9.0.1) |
| `CREATE MATERIALIZED VIEW` | 8.1.5 (`CREATE MATERIALIZED VIEW / SNAPSHOT`, 7-300 of the Oracle8i SQL Reference 8.1.5) |
| `GLOBAL TEMPORARY TABLE`, and `ON COMMIT` of it | 8.1.5 (`CREATE TABLE`, 7-359 of the Oracle8i SQL Reference 8.1.5) |
| a virtual column, `GENERATED ALWAYS AS (...)` | 11.1 (`virtual_column_definition::=`, 12-9 of the SQL Language Reference 11.1) |
| `GENERATED ... AS IDENTITY` | 12.1 (`identity_clause::=`, 12-13 of the SQL Language Reference 12.1) |
| `PARTITION BY HASH`; `PARTITION BY LIST` | 8.1.5 (`hash_partitioning::=`, 7-365 of the Oracle8i SQL Reference 8.1.5); 9.0 (`list_partitioning::=`, 14-15 of the Oracle9i SQL Reference 9.0.1) |
| an index on an expression (a function-based index) | 8.1.5 (`CREATE INDEX`, 7-273 of the Oracle8i SQL Reference 8.1.5) |
| `REGEXP_LIKE` as a condition | 10.1 (p. xxxix, 6-27) |
| `LISTAGG ... WITHIN GROUP` | 11.2 (5-136) |
| `CONTAINERS` in `FROM`; `JSON_EXISTS` and `JSON_TEXTCONTAINS` as conditions; `JSON_VALUE` and `JSON_QUERY` with their clauses | 12.1 (19-6, 19-9; 6-24, 6-27; 7-162, 7-147) |
| `HIERARCHIES` of an analytic view; `ON OVERFLOW` of `LISTAGG`; `JSON_ARRAY`, `JSON_ARRAYAGG`, `JSON_OBJECT` and `JSON_OBJECTAGG` with their clauses | 12.2 (19-43; 7-191; 7-153 to 7-159) |
| `SHARDS` in `FROM`; `ANALYTIC VIEW` in `FROM`; `OVER (HIERARCHY ...)`; `JSON_EQUAL` as a condition | 18 (p. xxxii, 19-47; 19-41, 19-43; 5-4; 6-26) |
| `JSON_MERGEPATCH`, `JSON_SERIALIZE` and `JSON_TRANSFORM` with their clauses | 19 (pages 151, 165 and 177 of chapter 7, E96310-34) |
| `JSON_SCALAR` with its clauses | 20 (7-176) |
| `TRUE`, `FALSE`, a name or a host variable as a condition (`BOOLEAN`); `VECTOR_EMBEDDING` with `USING`; `<->`, `<=>` and `<#>` | 23 (p. ii, page 34 of chapter 2; page 490 of chapter 7; page 2 of chapter 4) |
| `WITH READ ONLY`, `WITH CHECK OPTION` of a view | 8.0.5 (CREATE VIEW, 4-364 of the Oracle8 SQL Reference 8.0.5) |
| `WITH READ ONLY`, `WITH CHECK OPTION` of the subquery of `DELETE`, `INSERT` and `UPDATE` | 8.1.5 (DELETE, `dml_table_expression_clause::=`, 7-438 of the Oracle8i SQL Reference 8.1.5) |
| `ORGANIZATION HEAP` and `INDEX` of `CREATE TABLE` | 8.0.5 (CREATE TABLE, 4-308 of the Oracle8 SQL Reference 8.0.5) |
| `CREATE SEQUENCE` with `KEEP`, `NOKEEP`, `SESSION` or `GLOBAL`; `SHARING`; `SCALE`, `EXTEND`, `NOEXTEND` or `NOSCALE`; `SHARD`, `NOSHARD` or `IF NOT EXISTS` | 12.1 (`create_sequence::=`, 15-97 of the SQL Language Reference 12.1); 12.2, 18 (15-3); 19 (page 3) |

`ROLLBACK ... FORCE` and `ALTER SESSION SET` are older than 8.0: the Precompilers 1.8 Guide has them
(appendix F, "ROLLBACK (Executable Embedded SQL)"; chapter 3, ALTER SESSION SET), as the Oracle8 SQL
Reference 8.0.5 does, and so does `CREATE SEQUENCE` without the options above (4-281). These and the
rows of `WITH READ ONLY`, `ORGANIZATION` and `CREATE SEQUENCE` above are of the test
`versions_of_pro_cobol`.

The last rows are checked by the test `versions_of_pro_cobol`; the common SQL of the diagram names
of the SQL Language Reference 23ai, which `SELECT`, the DML and the DDL must understand, is tested by
`common_sql_of_oracle_is_understood` (crates/cobaltite-parser/tests/sql_syntax.rs).

The SQL/JSON functions of this table have rules of the grammar; their clauses, each by its own
release, and what PL/SQL forbids in its expressions are in
[compatibility-notes.md](compatibility-notes.md#the-other-sqljson-functions).

The `FETCH` of the precompiler (`FETCH NEXT C`, `FETCH NEXT ROWSET FROM C FOR n ROWS`) is not the row
limiting clause, nor `QUALIFY(...)` of the analytic views (12.2) the `QUALIFY` of 26. The grammar takes the
flashback clause (`AS OF`, `VERSIONS BETWEEN`) and the partition of a join after a table, so neither is
taken for an alias; `PRIOR` of `CONNECT BY`, `ALL` of `INSERT ALL` and `GROUP BY ALL`, and the `FROM` or
`USING` of a join of `UPDATE` and `DELETE` are not names, so not reported as reserved words of PL/SQL.

The rest of what was listed here as not checked was decided on 2026-12-19 by the SQL Reference of each release (test `oracle_sql_of_pro_cobol`).

Reported, as no name has this syntax:

- A call of a function "with its clauses": a word right after a value, or a word right before a string, in its parentheses, as `JSON_VALUE(D, '$.a' RETURNING NUMBER)`. A function of the user is `name ( [DISTINCT | ALL] expr, ... )` and cannot have that (user_defined_function::=, 6-222 of the SQL Reference 9.2).
- A call of `REGEXP_LIKE`, `JSON_EXISTS`, `JSON_TEXTCONTAINS` or `JSON_EQUAL` as a condition. Before 23 no function of the user can be one: "Oracle SQL does not support calling of functions with boolean parameters or returns" (6-222 of 9.2).
- `TRUE`, `FALSE`, a name or a host variable alone as a condition, as `WHERE TRUE` or `CASE WHEN :X THEN`: before 23 no value is a condition.
- `CONTAINERS(...)` and `SHARDS(...)` as a table of `FROM`, `HIERARCHIES (...)`, `ANALYTIC VIEW (...)` and `OVER (HIERARCHY ...)`: before their releases no table reference or window has that form.

Not reported, as they may be names, which the precompiler takes and the database judges:

- Calls with only expressions in their parentheses, as `REGEXP_SUBSTR(A, 'x')`, `JSON_VALUE(D, '$.a')` or `VECTOR_DISTANCE(A, B, COSINE)`. A function of the user has the same syntax, "anywhere SQL functions can appear" (6-222 of 9.2).
- `CONNECT_BY_ISCYCLE` and `CONNECT_BY_ISLEAF` (10.1), and `TRUE` and `FALSE` as values (23). None is in the reserved words of the releases before (Appendix C, C-1 to C-4 of 9.2), so each can be a column or a function without parameters (Name Precedence, 6-224 of 9.2).
- From 23 on, a call of any function as a condition, as a function can then give a `BOOLEAN`.

The other functions of chapter 7 of the SQL Language Reference 26 with clauses of their own are reported in the same way, by the first release whose SQL Reference has each with its clauses (2026-12-19; same test, pages in `forms.rs`). A call with only expressions is not reported, as above.

| Function or clause | First release |
| --- | --- |
| `TRANSLATE ... USING`, `CHR ... USING NCHAR_CS` | 8.0.5 (3-48, 3-25 of the Oracle8 SQL Reference 8.0) |
| `EXTRACT (datetime)`, as `EXTRACT(YEAR FROM D)`; `KEEP (DENSE_RANK FIRST ...)` | 9.0 (6-57; 6-59) |
| `XMLAGG`, `XMLCOLATTVAL`, `XMLELEMENT` and its `XMLATTRIBUTES`, `XMLFOREST` | 9.2 (6-210 to 6-217) |
| `IGNORE NULLS` in the parentheses of `FIRST_VALUE` and `LAST_VALUE` | 10.1 (7-79) |
| `PREDICTION`, `PREDICTION_COST`, `PREDICTION_DETAILS`, `PREDICTION_PROBABILITY`, `PREDICTION_SET`, `CLUSTER_ID`, `CLUSTER_PROBABILITY`, `CLUSTER_SET`, `FEATURE_ID`, `FEATURE_SET`, `FEATURE_VALUE` with `USING`; `XMLPARSE`, `XMLPI`, `XMLQUERY`, `XMLROOT`, `XMLSERIALIZE`, `XMLTABLE` | 10.2 (5-29 to 5-126; 5-227 to 5-232) |
| `COLLECT ... ORDER BY`, `PREDICTION_BOUNDS`, `XMLCAST`; `XMLEXISTS` as a condition | 11.1 (5-49, 5-179, 5-334; 5-344) |
| `RESPECT NULLS`, and `IGNORE NULLS` after the arguments or in `LAG` and `LEAD`; `FROM FIRST` or `LAST` of `NTH_VALUE` | 11.2 (5-103, 5-124, 5-167) |
| `CLUSTER_DETAILS`, `CLUSTER_DISTANCE`, `FEATURE_DETAILS`; the data mining functions with `OVER` | 12.1 (7-44, 7-48, 7-111; p. xxxiii) |
| `DEFAULT ... ON CONVERSION ERROR` and a format in `CAST`; `VALIDATE_CONVERSION`, `APPROX_MEDIAN`, `APPROX_PERCENTILE` (`DETERMINISTIC`), `FEATURE_COMPARE` | 12.2 (p. xxxvi, 7-51; 7-395, 7-30, 7-33, 7-119) |
| `APPROX_RANK` with `PARTITION BY` and `ORDER BY` | 18 (7-40) |
| `FROM_VECTOR`, `VECTOR_SERIALIZE` (`RETURNING`), `VECTOR_CHUNKS`, `TIME_BUCKET` (`ON OVERFLOW`) | 23 (pages 168, 493, 477 and 412 of chapter 7) |
| `GRAPHQL` with `PASSING` | 26 (page 194 of chapter 7) |

The other functions of that chapter have only expressions, or strings, in their parentheses, as `DATEADD (DAY, 1, D)` and `CALENDAR_YEAR (D)` (26). The words of these clauses which the grammar takes as names, the field of `EXTRACT`, `ASC` and `DESC` after `ORDER BY` in a call, and `INTO` of a data mining function, are not reported as reserved words of PL/SQL.

The SQL macros (19) are declared by `SQL_MACRO`, which "can appear in the following SQL statement: CREATE FUNCTION Statement" ("SQL_MACRO Clause", page 154 of chapter 13 of the PL/SQL Language Reference 19, E96448-09). A program can embed `CREATE FUNCTION` ("Creating Stored Subprograms", 6-16 of the Programmer's Guide 19, the same in 8.0.5 to 26), so there:

- `SQL_MACRO` is reported before 19;
- `SQL_MACRO (SCALAR)` and `SQL_MACRO (TABLE)`, with or without `TYPE =>`, before 21 (14-166 of the PL/SQL Language Reference 21c);
- the call of a macro is not reported, as it is that of any function, in `FROM` (a table macro) or, from 21, where other functions can be (a scalar macro).

Pro*COBOL embeds `CREATE [OR REPLACE] [EDITIONABLE | NONEDITIONABLE] PACKAGE [BODY]` (Pro\*COBOL Programmer's Guide 23, "Creating Stored Subprograms", 6-16, the CALL Example, 6-18, and SQLWARN5, 8-10; PL/SQL Language Reference 23, "CREATE PACKAGE Statement", 15-35 to 15-39, and "CREATE PACKAGE BODY Statement", 15-39 to 15-41). The grammar takes the package with the rules of PL/SQL, so `:=` is an assignment and not a host variable, and a host variable is bound by its name as in a block of PL/SQL. The database gets the text with the semicolon after its last `END`, which the grammar leaves outside the statement as it does for a block. Tests: `create_package_and_body_of_pro_cobol` (parser), `create_package_body_of_pro_cobol` (interpreter and Java), and tests/oracle/packagebody.

Not reported either, by decision:

- `GROUP BY` by an alias or a position (23). Its syntax, a name or a constant, is that of the older releases; before 23 the database judges the name and takes the constant as a value, and from 23 a position counts only with the parameter `group_by_position_enabled`, which is false by default ("Changes in This Release", p. ii, and "Restrictions on the GROUP BY Clause" of SELECT, chapter 19 of the SQL Language Reference 23ai).

### Programs of one source

Cursors and prepared statements can be used by all programs in the same source file, and a
cursor can only be declared once in it. The documents of all three precompilers tell that.
`OPEN` in another program than the one with the `DECLARE` is refused if the query has
host variables, as it is not told which ones are meant there, unless `OPEN` has `USING`. Its host
variables give the values of those of the query, one for one, as in `DECLARE CURSOR` of the SQL
Reference of Db2; in an entry they still have the names of the query.

### After COMMIT, and the SQLCA

After `COMMIT` a cursor without `WITH HOLD`, and after `ROLLBACK` any, can be closed or not,
depending on the database. So a `FETCH` needs its own entry then. Opening a cursor which
is open is an error for the same reason.

The copybook of the `SQLCA` has to be found, with `--preprocess`, and `--sql` for the built-in one.
With `--sql hirdb` it is there without a copybook, as the preprocessor of HiRDB adds it; it is the
same one in all programs. It is refused for dialects with addresses of 64 bits, where its numbers
depend on the operating system.

### The SQLCA and the answers of Pro*COBOL

With MODE=ORACLE and ANSI13 the status is in the SQLCA, which has to be in the scope of the SQL statements (G 2-7, 2-20, in the Programmer's Guide of 8.0.5 to 26); a program with an `SQLCODE` of its own and no SQLCA is refused. Only 8-9 hints otherwise ("if you have explicitly declared SQLCODE and not included SQLCA"), and it is about SQLGLM.

- With NESTED=YES, the default, the SQLCA, ORACA and SQLDA of `EXEC SQL INCLUDE` are GLOBAL, so a nested program without its own has them (2-17, 14-23).
- One which the program declares itself is as it is written, and with NESTED=NO none is GLOBAL.
- `EXEC SQL INCLUDE SQLCA.ANX` gives an SQLCA which is EXTERNAL (2-20); a file of that name is found before `SQLCA.cpy`.

#### The ORACA

With ORACA=YES the ORACA is filled after each statement (8-17 to 8-21); it then has to be in the scope of the statements, from `EXEC SQL INCLUDE ORACA` (14-24), or the program is refused. ORACA=YES and NO can be given as the other options below, and in `EXEC ORACLE OPTION` in the source, where it holds from there to the end of the file (14-6).

- ORASTXTF tells when the text of the statement is saved: 0 never, 1 on SQLERROR, 2 on SQLERROR or SQLWARNING, 3 always (8-19); another value stops the program, as the manual says nothing of it.
- ORASTXTC holds the bytes which `CALL "SQLGLS"` gives, at most 70, and ORASTXTL the number of bytes of the whole text (19, 8.4.5.8, 8-22: "At most, the first 70 characters of text are saved" into the PIC X(70) of Figure 8-3).
  - So a character which the encoding has at two codes keeps the code of the source, and the text is cut before a character, in the interpreter, compiled programs and Java alike (T0315).
  - Where those bytes are not known, or a character is not in the set of NLS_LANG, the fields are not known instead of refused as SQLGLS is: the statement runs, and a program which reads them stops. Only ORASTXTL is not known when such a character lies after the 70 bytes. ORASTXT and the ORACA, which have them, are not known either (test `oraca_groups_with_orastxtc_not_known_8_22`); Java stops there too, but names the field, not the group (not yet in Java).
  - Tests: `orastxtc_holds_the_bytes_which_sqlgls_gives_8_22` and `statement_bytes_with_a_host_name_not_in_nls_lang_8_16_8_22` (cobaltite-interp tests/sql/cases.rs, also in Java); tests/compile/sql-oracle-orastxtc-sjis.cbl (cobaltite-cli, compiled as with `run`); `oraca_text_not_known_stops_a_compiled_program_8_22` (cobaltite-cli tests/compile.rs: a compiled program stops at the statement).
- CONNECT, FETCH, COMMIT and ROLLBACK are parsed by Pro\*COBOL, so their text is not saved (8-20). EXECUTE IMMEDIATE, PREPARE, EXECUTE, OPEN and the other statements sent to Oracle save theirs; the samples of methods 2 and 3 show the text of a prepared statement after a failed EXECUTE or OPEN (9-11 to 9-17). For CLOSE, DESCRIBE and the like the manual does not tell whether Oracle parses them, so the text fields are not known after them.
- ORASFNMC has the name of the source file without its folder, at most 70 bytes, and ORASFNML the number of bytes stored (19, 8.4.5.9, 8-23: "At most, the first 70 characters are stored"). ORASLNR has the line where `EXEC SQL` starts (the manual says "at (or near)", 8-20).
  - The bytes are those of the name in the encoding of the source, as a literal has them, cut before a character; NLS_LANG plays no part, as only the program which Pro\*COBOL generated has the name when SQLLIB fills the ORACA. The Guide does not say which bytes; the interpreter, compiled programs and Java do the same (T0319).
  - Where a character in the 70 bytes has no code in that encoding, or more than one (≒, X'81E0' and X'8790' of Shift_JIS), both fields are not known: the statement runs, and a program which reads them stops. Java refuses a name other than ASCII in an encoding other than UTF-8, Shift_JIS, EUC-JP, ISO-8859-1 and US-ASCII.
  - Tests: `orasfnmc_holds_the_bytes_of_the_name_of_the_file_8_23` (cobaltite-interp tests/sql/cases.rs, also in Java); `orasfnmc_in_the_encoding_of_the_source_compiled_8_23` (cobaltite-cli tests/compile.rs, 顧客更新.cbl in Shift_JIS, compiled as with `run`).
- The statistics of the cursor cache (ORAHOC, ORAMOC, ORACOC, ORANOR, ORANPR, ORANEX) are what SQLLIB did with the database, which is not here: after COMMIT or ROLLBACK, which set them (8-20), they are not known.
- ORACCHF, ORADBGF and ORAHCHF only make SQLLIB check itself, which does nothing here.
- ORACAID and ORACABC are left as the program has them, as the manual does not say when SQLLIB sets them.

In a compiled program bytes cannot be marked as not known, so a program which reads such a field there stops, with the reason, where the field becomes not known.

#### Warnings and cut text

An answer can set the flags SQLWARN2 to SQLWARN4 of the SQLCA (8-8, 8-9), which then set SQLWARN0:

```toml
[[sql]]
statement = "SELECT AVG(SAL) ..."
rows = [[1500]]
sqlwarn = [2]          # NULLs were left out of a group function
```

- SQLWARN1 is set when a text is cut, and SQLWARN5 to 7 are not in use.
- `WHENEVER SQLWARNING` is for SQLWARN0 too, also with `sqlcode = 0` (8-11).
- A text longer than its host variable is cut, with its length in the indicator; for `PIC N` and `PIC G` both count in characters (4-30).

#### Numbers

- A number too large for its host variable is an error of Oracle, SQLSTATE 22003 with ORA-01438 or ORA-01455 (4-31, Table 8-4 on 8-24), which the guide does not tell apart: the answer has to give it as `sqlcode` and `sqlstate`, and a row with such a number is refused.
- What `PIC N` sends are its characters.
- A number for a character host variable (`PIC X`, `VARCHAR`, and CHAR, CHARF, LONG, LONG VARCHAR, VARCHAR and VARCHAR2 of `EXEC SQL VAR`) becomes its characters, left-justified and blank-padded, and if they do not fit, scientific notation as in the guide's example, 123456789 in 6 characters as `1.2E08` (4-8 of 12.2; the same from the Precompilers 1.8 guide to 26).
- A number with more decimals than a host variable of `COMP`, `COMP-4`, `COMP-5`, `BINARY`, `COMP-3` or `PACKED-DECIMAL` has, which the guide declares as INTEGER and DECIMAL (Table 4-6 on 4-12 of 12.2), loses those decimals: "digits after the decimal point are truncated" (4-5, 4-6).
- Numbers in `rows` and from the database can have up to 38 digits and an exponent from -130 to 125, as Oracle's NUMBER (SQL Language Reference 23, 2-12); one beyond that is refused.

What the guides do not show is refused:

- for a number as characters: whether a number between -1 and 1 has a 0 before its point, whether the digits left out are rounded or cut where that makes a difference, an exponent of three digits, a host variable shorter than the form `d.dEdd` of the example, and CHARZ and STRING, whose terminator may count;
- for a numeric `DISPLAY` item, the cutting of decimals, which the guide does not tell.

#### Character sets

Pro*COBOL takes the text of host variables in the character set of NLS_LANG, and that of `PIC N` in the one of NLS_NCHAR, or of NLS_LANG when NLS_NCHAR is not set (12.2, 4.9.7, 4-33 and 4-34).

- The description gives them in `environment`, such as `environment = { NLS_LANG = "JAPANESE_JAPAN.JA16SJIS" }`, and `NLS_LANG = false` for one which is not set, which is then AMERICAN_AMERICA.US7ASCII (Database Globalization Support Guide 19 and 23, "Choosing a Locale with the NLS_LANG Environment Variable").
- The bytes of host variables are read and written in that character set, whatever the encoding of the source; text which is only ASCII needs neither.
- The character sets are US7ASCII, AL32UTF8, UTF8 (characters beyond U+FFFF refused), JA16SJIS, JA16SJISTILDE, JA16EUC, JA16EUCTILDE and, for NLS_NCHAR, AL16UTF16. NLS_LANG must name its character set, as the default one of each language is not used.
- `PIC N` holds UTF-16 here, so its character set must be AL16UTF16; another is refused.

A `PIC N` host variable goes to the database as an NVARCHAR2, a national text, which the database converts to its national character set. CHARSET_PICN=NCHAR_CHARSET, the default and the only value taken, converts "the PIC N bind or define buffer ... according to server-side National Character Set" (Developer's Guide 26, 14.8.5; 12.2, 4.9.6.2 on 4-34).

- So each of its characters reaches the database, also one which the set of NLS_LANG does not have, such as é or U+1F600 with JA16SJIS. What a block of PL/SQL gives back to it comes back whole.
- The same with the interpreter of PL/SQL (the bind variable is an NVARCHAR2 there, also in the SQL of the block, such as `INSERT ... VALUES (:K)`), in compiled programs, and in Java (`setNString`).
- The log of COBALTITE_DATABASE_LOG writes its value as the bytes of its AL16UTF16, `["bytes","00E9"]`, with the kind `National`.
- Refused: a host table of `PIC N` in a block of PL/SQL, as a PL/SQL table of national texts is not bound yet; a `PIC N` item as the DATA of an item of a descriptor, whatever its TYPE, as Table 11-2 on 11-12 (10.2) gives no Oracle type for `PIC N`: the character types are for `PIC X(n)` and NUMBER (2) is for `PIC X(n)` which holds its bytes.
- Only a bind variable takes a `PIC N` item, so no character of it is used as one of the set of NLS_LANG: the precompiler refuses `PIC N` for the DIRECTORY and FILENAME of LOB FILE SET (13-7, 13-15), for CHARACTER_SET_NAME of SET DESCRIPTOR (10-12, 10-13) and for VAR, so for VAR ... IS BOOLEAN (4-34).
- Tests: `national_texts_are_al16utf16_4_32` and `texts_are_bytes_of_the_connection_guid_372a5104` (sql/database.rs), `texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104` and `pic_n_is_refused_where_no_bind_takes_it_14_8_5` (cobaltite-interp tests/sql/cases.rs), and with Oracle Database Free `pic_n_goes_as_nvarchar2_14_8_5` (sql/oracle.rs, connected in JA16SJIS), tests/oracle/picn-nvarchar2.cbl (run, compiled, with the interpreter of PL/SQL beside the database, and in Java) and tests/oracle-refused/picn-table-block.cbl and picn-descriptor-number.cbl.

What the database gives into a `PIC N` host variable comes in the national character set too, as CHARSET_PICN=NCHAR_CHARSET defines the PIC N buffer by it (26, 14.8.5; 12.2, 4.9.6.2 on 4-34). So é or U+1F600 of a VARCHAR2 comes whole, where the set of NLS_LANG would put another character (JA16SJIS makes é `e` and U+1F600 X'8148').

- SELECT INTO and FETCH: each column which goes into `PIC N` is defined as an NVARCHAR2, so the database converts it to the national character set; also a DATE, RAW or BINARY_FLOAT, which the database makes characters. For a cursor, OPEN defines the columns which any FETCH of the program puts into `PIC N`.
- The size of that NVARCHAR2 is in characters, as many as the column has bytes (Java: those of a text bind), so a VARCHAR2(2 CHAR) with é and U+1F600, three UTF-16 codes, is not cut.
- A cursor variable, which a block of PL/SQL or a stored procedure opens, is fetched "as you would from a static cursor" (10.2, 6-25). The block defined its columns, so its first FETCH defines again those which it puts into `PIC N`, before it fetches a row; opened again, it starts anew.
  - Rust: `ResultSet::define` of the patched `oracle` crate (vendor/oracle/README.cobaltite.md).
  - Java: the driver gives CHAR data as Unicode characters, which the database converted, and `getNString` takes them. The driver does not define the columns of a cursor variable again ("ORA-17028: Cannot do new defines until the current ResultSet is closed", measured with ojdbc11 23.26.4), so a DATE, BINARY_FLOAT or BINARY_DOUBLE goes back to the database as it is, which converts it with CAST to an NVARCHAR2, and RAW becomes hexadecimal digits in Java (`CobolDatabase.convertedCell`, [java.md](java.md), T0344).
  - The log of COBALTITE_DATABASE_LOG writes `nationals` with the cursor and the list of those columns.
- RETURNING ... INTO `PIC N`: an NVARCHAR2 bind variable. Java registers a VARCHAR of the national form of use (`setFormOfUse`) and reads it with `getNString`, as the JDBC driver refuses NVARCHAR there (ORA-17068, measured with ojdbc11 23.26.4); so an NVARCHAR2 column keeps é at a database in JA16SJIS, as with `run`.
- The same with the interpreter of PL/SQL beside the database, in compiled programs, and in Java (`defineColumnType` with the national form of use, `getNString`). Bytes which are no character of the database come as Oracle converts them: X'FF' of AL32UTF8 is U+FFFD (measured on Oracle Database Free 23.26.4). The log of COBALTITE_DATABASE_LOG adds to `open` the list of those columns, where there are some, and writes `National` for such a column of `returning`.
- Refused, before anything is fetched:
  - a LONG, a LONG RAW or a CLOB into `PIC N`, which is not defined as national and would come in the set of NLS_LANG (TO_NCHAR makes it national), with the same message in Rust and Java;
  - a FETCH into `PIC X` of a column which another FETCH of the same cursor puts into `PIC N`, as OPEN got it as national characters, not as the bytes of NLS_LANG;
  - a FETCH into an ANSI descriptor or an SQLDA of a cursor which another FETCH puts into `PIC N`, for the same reason;
  - a later FETCH of a cursor variable into `PIC X` of a column which its first FETCH put into `PIC N`, as with a cursor;
  - a later FETCH of a cursor variable into `PIC N` of a column which its first FETCH did not put into `PIC N`, where the set of NLS_LANG lacks characters of the database (neither Unicode nor the set of the database), as that column was not defined as national and comes in the set of NLS_LANG.
- Refused when it comes: CHAR data of an ANSI descriptor which GET DESCRIPTOR puts into `PIC N`, where the set of NLS_LANG lacks characters of the database. The descriptor got it in that set, as its TYPE says (10.2, 10-4), so Oracle has already replaced those characters. The same in Java, which marks the texts of CHAR data that the driver gives in the set of NLS_LANG.
- Not a case: Method 4 writes the bytes of the external datatype which SELDVTYP names into the item of SELDV (11-12, Table 11-2), and no code of that table is national, so nothing there is received as a `PIC N` host variable.
- Tests: `pic_n_is_fetched_in_the_national_character_set_14_8_5` (sql/oracle.rs, connected in JA16SJIS), tests/oracle/picn-receive.cbl (SELECT INTO, FETCH and RETURNING; run, compiled, with the interpreter of PL/SQL beside the database, and in Java), tests/oracle/picn-curvar.cbl (cursor variables of a block and of a stored procedure, two FETCHes, opened again; run, compiled and Java) and picn-curvar-date.cbl, picn-curvar-raw.cbl, picn-curvar-bfloat.cbl and picn-curvar-bdouble.cbl (a DATE in the NLS format, RAW as hexadecimal digits, BINARY_FLOAT and BINARY_DOUBLE as 1.5E+000; the same in Java), picn-binary.cbl (BINARY_FLOAT and BINARY_DOUBLE of a cursor and of SELECT INTO, and NULL), tests/oracle-refused/picn-clob.cbl, picn-longraw.cbl, picn-fetch-mixed.cbl, picn-descriptor-mixed.cbl, picn-descriptor-char.cbl, picn-variable.cbl, picn-variable-mixed.cbl and picn-variable-clob.cbl (also in Java), and at a database in JA16SJIS tests/oracle-sjis/picn-8790.cbl (X'8790' of a VARCHAR2 into `PIC N` is U+2252, which the bytes of NLS_LANG would not tell from X'81E0') picn-variable-8790.cbl (the same through a cursor variable) and picn-returning.cbl (RETURNING of an NVARCHAR2 with é), run, compiled and Java.
- Text cut for a host variable is cut before a character of the client character set, and the indicator gets its length in bytes of it, as real Oracle does (tests/oracle/nls.cbl).
- SQLERRMC has the start of the message of an error and SQLERRML its length in bytes of that character set, cut before a character, and so do MSG-TEXT and MSG-LENGTH of `CALL "SQLGLM"` (19, 8.3.4.4, 8-11; 10.2, 8-9, 8-10). A message which is not ASCII needs NLS_LANG in the description (test `sqlerrmc_and_sqlglm_in_bytes_of_nls_lang`).
- For the other precompilers, text which is not ASCII is refused with an encoding other than UTF-8.

The Globalization Support Guide does not give the mappings of the Japanese sets, only that JA16SJISTILDE and JA16EUCTILDE differ from JA16SJIS and JA16EUC in the wave dash and the tilde (19 and 23, Table A-4, GUID-9529D1B5); the guide 19 says that Oracle "does not document individual code page layouts" (GUID-344E34CA). So they are those of Oracle AI Database 26ai Free 23.26.4.0.0, taken for every code and every character of the BMP (UTL_I18N, and SQL*Plus with NLS_LANG for some):

- JA16SJISTILDE is Shift_JIS as Windows has it, with the NEC and IBM extensions and the characters of users (X'F040' to X'F9FC', U+E000 to U+E757), and JA16SJIS the same with X'8160' U+301C instead of U+FF5E.
- JA16EUC has JIS X 0208, half-width katakana and JIS X 0212, with X'A1C1' U+301C (U+FF5E in JA16EUCTILDE), X'A1C2' U+2016 and X'A1DD' U+2212, and not the rows of NEC and IBM.
- A character goes to its code, some more to the code of one like them as Oracle does (U+FF5E and U+301C both to X'8160', U+2016 to X'8161', U+00A5 to X'5C', U+00C0 to X'41'), and any other to the replacement character X'8148' or X'A1A9'; bytes which are no character are U+FFFD.
- Refused: X'EAA5' to X'EAFC' of Shift_JIS, for some of which Oracle Free gives characters which are no mapping, and the characters which it puts as those (such as U+00EA); and bytes of JA16EUC which are not one code, which were not measured, as Oracle does not document the layout of its sets (GUID-344E34CA).
- A first byte of JA16SJIS without its second is taken as Oracle converts it, measured through OCI with NLS_LANG in JA16SJIS at a database in AL32UTF8 for each of the 55 first bytes, as the server converts it to UTF-8 for JDBC too (GUID-B53EF51C). This is what the interpreter of PL/SQL and the answers of the description get, and what Java sends as characters (`CobolSql.sjisLeadWithoutTrail`, T0337), which refuses one alone also at a database of another set, where Oracle makes it NULL (tests/oracle `sjiscut`); at a database of the set of NLS_LANG the bytes stay, so there such a text is refused with the interpreter of PL/SQL (GUID-372A5104).
  - Before a byte which cannot follow it (X'00' to X'3F', X'7F', X'FD' to X'FF'), both bytes are one U+FFFD: X'822041' is U+FFFD A.
  - At the end of the text it is dropped: X'4182' is A.
  - Before the blanks at the end of a `PIC X` with PICX=VARCHAR2, and of VARCHAR2 and STRING of `EXEC SQL VAR`, it is at the end, so it is dropped: Cobaltite takes the blanks away from the bytes before it reads their characters, as Pro\*COBOL takes them away before it sends them (PICX=VARCHAR2, 10.2, 4-23, 14-25). X'82A08220' of `PIC X(4)` is あ; X'8220' of `PIC X(2)` is X'82' alone (T0342).
  - Refused: one alone, which Oracle makes NULL, but a database of the set of NLS_LANG keeps; and one before blanks which are read with it, as with a `PIC X` with PICX=CHARF, the default, and CHARF of `EXEC SQL VAR`. These send their blanks (4-23, T0352), and Oracle converts the first byte with the first blank to U+FFFD at a database in AL32UTF8 (tests/oracle `sjiscut`: X'8220' of `PIC X(2)` is stored as X'EFBFBD'), but a database of the set of NLS_LANG keeps the bytes, which the characters read here do not tell.
  - With the interpreter of PL/SQL, one before a byte which cannot follow it is refused too: X'822041' is U+FFFD A, which Oracle stores as X'EFBFBD41' at a database in AL32UTF8 (tests/oracle `sjiscut`), but a database of the set of NLS_LANG keeps as X'822041', and the interpreter, which has characters, does not know these bytes. Tests: tests/oracle-refused `sjiscut-fffd-interpreter` and `sjiscut-fffd-block-interpreter` (T0342).
  - Tests: `a_first_byte_without_its_second_t0335` (sql/nls.rs), `blanks_go_before_the_characters_are_read_14_25` (interpreter and Java), tests/oracle `sjisend` and `sjispad` (also with the interpreter of PL/SQL), `sjislead` and `sjiscut` (X'8220' of `PIC X(2)` with PICX=CHARF is U+FFFD) ([evidence](evidence.md#ja16sjis-first-byte)).
- At a database in JA16SJIS with NLS_LANG in JA16SJIS, the codes where tables of Shift-JIS differ (X'8160', X'815F', X'817C', X'8191', X'8192', X'81CA'), the characters of users X'F040' and X'F9FC', and bytes which are no character keep their bytes, put in by SQL or from a host variable and fetched, in `run` and compiled programs, as the database keeps them (GUID-372A5104). Java gets them as they are from the CHAR and VARCHAR2 columns of queries, which it takes from the server (UTL_RAW.CAST_TO_RAW, GUID-E837A246, T0337), and sends those of a host variable as a RAW in UTL_RAW.CAST_TO_VARCHAR2 in SQL statements (T0350); by RETURNING, from blocks and from LONG columns it still gets characters, where it does not yet see a first byte at the end of a text, which the server drops when it converts to UTF-8 for the JDBC driver (GUID-B53EF51C). Tests: tests/oracle-sjis `round-*`, `invalid-*` and `raw-*`, `jdbc_gets_what_the_server_converts_guid_b53ef51c` ([evidence](evidence.md#ja16sjis-round-trip)).

#### The language and territory of the session

With a database each session gets the language and territory of NLS_LANG of the description after CONNECT, or those of the instance without it, in Rust and in Java alike. Neither the environment of the process, which OCI reads, nor the locale of the JVM, which the JDBC driver takes, decides them. One block after CONNECT sets them (`ALTER SESSION SET NLS_LANGUAGE = ... NLS_TERRITORY = ...`) and asks for the character set of the database.

- They set the language of the messages of the database, the names of days and months, and the default formats of dates and numbers (Database Globalization Support Guide 19, "Choosing a Locale with the NLS_LANG Environment Variable", GUID-86A29834; "Overriding Default Values for NLS_LANGUAGE and NLS_TERRITORY During a Session", GUID-7ADAF88C).
- NLS_TERRITORY also sets NLS_DATE_FORMAT, NLS_NUMERIC_CHARACTERS and NLS_CURRENCY, so dates as text and conversions between text and numbers in SQL follow the territory of the description. Host variables of numbers are sent as NUMBER, which no territory changes.
- Without the language (`_JAPAN.JA16SJIS`) it is AMERICAN, as the guide says; with only the character set (`.JA16SJIS`) AMERICAN_AMERICA (NLS_LANG FAQ of Oracle, item 5; SQL*Plus User's Guide 19, 11.2).
- NLS_LANG not set (`false`), or not in the description: those of the instance, NLS_LANGUAGE and NLS_TERRITORY of NLS_INSTANCE_PARAMETERS. The client takes them over only "if the client is OCI-based and the NLS_LANG client setting (environment variable) is defined" (Database Reference 19, NLS_LANGUAGE GUID-0DD64F19, NLS_TERRITORY GUID-161ABCAF; "Overriding Language and Territory Specifications", GUID-1344B558). The JDBC driver would take the locale of the JVM instead (Installation Guide 19, GUID-78A71337).
- Without the territory (`JAPANESE.JA16SJIS`, `JAPANESE_.JA16SJIS`) it is refused: the guide says that it "is derived from the language value", but no guide says which territory that is ([evidence.md](evidence.md#procobol-the-language-and-territory-of-the-session-t0249-2026-12-23)).
- The names of Tables A-1 and A-3 of the guide have letters and blanks; one with a quote or a period is refused.
- Tests: `session_language_and_territory_from_nls_lang_guid_86a29834` (crates/cobaltite-description), and with Oracle Database Free apps/cobaltite-cli/tests/oracle/nlssession.cbl.

#### The same character set as the database

Cobaltite connects to Oracle Database in the character set of NLS_LANG, as OCI does for Pro\*COBOL, and sends and gets the bytes of host variables as they are. Where that is the character set of the database, Oracle converts nothing: it stores the bytes as they are and gives back those which the database has (Database Globalization Support Guide 19, "Should the NLS_LANG Setting Match the Database Character Set?", GUID-372A5104). Where it is another, the database converts.

- In that set go: the text of statements; the values of CHAR, VARCHAR2, LONG and CLOB data (bind variables, elements of host tables bound to PL/SQL tables, rows, what blocks and RETURNING give back, the pieces of LOB READ and WRITE); the names of columns of DESCRIBE, which go into the SQLDA of Method 4 in this set too (11-9); and the messages of errors (ODPI-C `dpiCommonCreateParams.encoding`; [vendor/oracle/README.cobaltite.md](../vendor/oracle/README.cobaltite.md)). NCHAR, NVARCHAR2 and NCLOB data, and `PIC N` host variables, which go as NVARCHAR2 (see [Character sets](#character-sets)), stay in UTF-8.
- Codes which would not come back as they are from their characters reach the database as they are: X'8790' of the NEC row 13 (U+2252, which X'81E0' is too), X'ED40' (U+7E8A, also X'FA5C'), and bytes which are no character. The values of host variables, and the pieces of LOB WRITE, go as the bytes of the item; LOB WRITE sends the bytes of the AMOUNT characters (10.2, 13-17). Tests: `lob_write_from_a_varchar_in_the_bytes_of_nls_lang_4_33` (cobaltite-interp tests/sql/cases.rs), `the_bytes_of_the_first_characters_13_17` (sql/nls.rs), and with Oracle Database Free tests/oracle/lobvarchar.cbl (AL32UTF8: AMOUNT 1 of a VARCHAR stores the three bytes of あ, LENGTH 1, shown by DUMP).
- What the database gives back stays bytes too: CHAR data of rows and of FETCH, what blocks and RETURNING give back, the pieces of LOB READ, the names of columns of DESCRIBE, and the messages of errors in SQLERRMC and CALL "SQLGLM" (12.2, 4-33; 10.2, 8-9).
  - A `PIC X` or VARCHAR host variable, and the external datatypes of characters, get those bytes as they are, cut before a character, never inside one, as the set reads its codes (4-19); the indicator and SQLERRML count the bytes. With a database in JA16SJIS, which keeps the bytes, X'8790' comes back as X'8790'; an AL32UTF8 database stored U+2252, which comes back as X'81E0' (`texts_go_as_bytes_guid_372a5104`).
  - A number, and NUMBER, VARNUM and DATE of EXEC SQL VAR get the characters, read strictly: bytes which are no character, or a code which is not the only one of its character, are refused, as the character is not known.
  - No character stands for bytes inside Cobaltite any more: a character of the private use planes 15 and 16 is an ordinary character, which a set that lacks it puts as its replacement character, as Oracle converts it (X'8148' of JA16SJIS). Measured on Oracle Database Free 23.26.4 for U+100041, U+F0000, U+1F600 and U+0E01, by UTL_I18N.STRING_TO_RAW and by the connection in JA16SJIS ([evidence](evidence.md#plane16-ja16sjis)); test `characters_which_ja16sjis_does_not_have_are_x8148_guid_372a5104` (sql/oracle.rs).
  - With CHARSET"EBCDIC" a text of the database which is ASCII is converted to EBCDIC, as a text of the description is; another is refused. Test: `texts_of_a_database_with_charset_ebcdic_hrcdrhcdir1t` (given.rs).
  - The elements of a host table bound to a PL/SQL table, which a block gives back, are bytes too, as OCI gives them (10.2, 6-10 to 6-13). Test with Oracle Database Free: tests/oracle/samecharset-table.cbl (AL32UTF8, PICX=VARCHAR2: X'E38182FF' of a VARCHAR2 column comes into an element as it is, and an element sent as あい comes back as it went; `run` and compiled). Refused there: in Java, as the JDBC driver gives the elements as characters (`tableTexts`), and with the interpreter of PL/SQL beside the database, which works in characters (tests/oracle-refused/samecharset-table-interpreter.cbl).
  - Tests: `bytes_as_they_are_guid_372a5104` (sql/nls.rs), `pic_n_with_the_bytes_of_nls_lang_4_33` and `messages_in_the_bytes_of_nls_lang_8_9` (sql.rs), `texts_go_as_bytes_guid_372a5104` (sql/oracle.rs), and with Oracle Database Free tests/oracle/nchar-plane16-picx.cbl and nchar-plane16-picn.cbl (U+100041 of NVARCHAR2 into `PIC X` is X'8148', into `PIC N` its UTF-16).
- Without NLS_LANG, or with one which is not supported, the connection is in UTF-8: CHAR data and the messages of errors come as characters, and one which is not ASCII is refused, as the bytes which Pro\*COBOL gives are not told. Tests with Oracle Database Free: tests/oracle-refused/nls-not-told-char.cbl (SELECT UNISTR('\3042') INTO a `PIC X`) and nls-not-told-message.cbl (SQLERRMC).
- A host variable of EXEC SQL VAR ... IS ROWID holds the text of a ROWID, which is ASCII (SQL Language Reference 23, "ROWID Pseudocolumn"): another byte in it is refused, named. Test: `var_rowid_of_pro_cobol_is_ascii_4_7` (cobaltite-interp tests/sql/cases.rs).
- The text of a static statement is not converted from the encoding of the source. Pro\*COBOL sends the bytes of the source, which Oracle takes as bytes of the character set of NLS_LANG (Database Globalization Support Guide 19, GUID-50BE1BB8; for Pro\*C/C++, GUID-302CBDBC), while Cobaltite has the characters. So a text which goes to the database with a character other than ASCII runs only where NLS_LANG has the bytes of the source (T0301).
  - Runs: JA16SJIS or JA16SJISTILDE with a source in Shift_JIS, JA16EUC or JA16EUCTILDE with one in EUC-JP, and text in ASCII with any set.
  - Refused with UTF8 or AL32UTF8, for any source, UTF-8 too: "Pro*COBOL does not support source code written with Unicode" (Programmer's Guide 19, 4.9, GUID-E8EED541).
  - Refused with any other set, US7ASCII too, as no page tells what becomes of the bytes then ([evidence](evidence.md#procobol-sql-text-not-nls)).
  - Refused without NLS_LANG in the description, also without a database, as the set is not known.
  - The texts checked are those which go to the database: the static text, CALL included, without its host variables and INTO, the query of the cursor of OPEN, and the literal of PREPARE and EXECUTE IMMEDIATE. The text of dynamic SQL in a host variable and the values of host variables are bytes of the set of NLS_LANG (GUID-50BE1BB8, GUID-1AEFC772); they are not refused for the source.
  - Tests: `static_text_not_converted_to_nls_lang_guid_e8eed541_guid_302cbdbc_guid_50be1bb8` (cobaltite-interp tests/sql/cases.rs, also in Java), and with Oracle Database Free tests/oracle-refused/twocodes.cbl (Shift_JIS, AL32UTF8) and sqltext-other-set.cbl (Shift_JIS, JA16EUC), with `run`, compiled and in Java.
- The text of a static statement, and the query of the cursor which OPEN opens, go with the codes which the source has for characters which its encoding has at more than one code (`Sql::codes`). The reader records the code of each such character (T0276), and the lowering keeps those which are not the one the character set gives: X'8790' of the NEC row 13 reaches the database as X'8790', X'81E0' as itself.
  - Tests: `static_text_with_the_codes_of_the_source_guid_372a5104` (cobaltite-interp tests/sql/cases.rs, also in Java with the answers), and with Oracle Database Free `static_text_with_the_codes_of_the_source_guid_372a5104` (cobaltite-cli tests/oracle.rs: INSERT, SELECT and the query of OPEN, logged as X'8790'; run with the database and with the interpreter beside it).
- Refused where the database has the character set of NLS_LANG: a statement whose codes in the source are not known. That is a text not read from a file in the encoding of the source (as an editor gives it), and one character with two codes in one statement (X'8790' and X'81E0', or X'ED40' and X'FA5C'), which only such a database keeps apart; elsewhere such a character goes as the character, as in a text of dynamic SQL. The message names the character and its codes.
  - Pro\*COBOL sends the text with the bytes of the source, which such a database keeps. Cobaltite has only the characters: ≒ (U+2252) is X'81E0' of JIS X 0208 or X'8790' of the NEC row 13 in Shift_JIS, 纊 (U+7E8A) X'ED40' or X'FA5C'.
  - Executed where the database has another character set than NLS_LANG, while NLS_LANG has the bytes of the source (JA16SJIS or JA16SJISTILDE for Shift_JIS, JA16EUC or JA16EUCTILDE for EUC-JP), as the database converts either code to the same character; also with the answers of the description, which are for the characters. Where NLS_LANG does not have the bytes of the source, the rule above refuses the text first: a source in Shift_JIS with ≒, NLS_LANG AL32UTF8 and a database in JA16SJIS is refused.
  - Tests: `statement_text_with_two_codes_guid_372a5104` (cobaltite-interp tests/sql/cases.rs, also in Java), and with Oracle Database Free tests/oracle-refused/twocodes2.cbl (X'8790' and X'81E0' in one statement, AL32UTF8 on both sides; `run`, compiled and in Java).
- Refused wherever it is executed: bytes which are no character of the encoding of the source in the text of a static statement or the query which OPEN sends, as in a text of dynamic SQL. Test: `statement_text_with_two_codes_guid_372a5104`.
- Refused with a database: a code of the source which is no code of its character in the character set of NLS_LANG, in which Pro\*COBOL would send those bytes (`nls::encode_coded`). In static text the rule above refuses such a text first: a source in Shift_JIS with NLS_LANG AL32UTF8 is refused for its characters other than ASCII (tests/oracle-refused/twocodes.cbl).
- The text of dynamic SQL in a host variable (PREPARE, EXECUTE IMMEDIATE) goes to the database with the bytes of the host variable. Cobaltite reads it as characters and keeps, for each character which the set has at more than one code, the code which the text has; the text goes with those codes.
  - X'8790' of the NEC row 13 reaches the database as X'8790', not as X'81E0'. The AL32UTF8 database of the tests converts it to U+2252, which comes back as X'81E0'.
  - The text of a static statement goes the same way with the codes which the source has (above). A prepared statement keeps its codes until EXECUTE or OPEN sends it.
  - Refused: bytes which are no character of the set (a lone X'85'), and a code which is not one of its character in the set of NLS_LANG.
  - Two codes of one character in one text (X'8790' and X'81E0') are refused only where the database has the character set of NLS_LANG, which would keep them apart. Elsewhere the database converts both to the same character, and the answers of the description are for the characters, so the characters go.
  - The answers of the description are for the characters. The interpreter of PL/SQL has the character: a text with such a code is executed where the database has another character set, and refused where it has that of NLS_LANG, which would keep the bytes.
  - Java keeps the codes too (T0271 S4a), static and dynamic, with the same refusals, but gives JDBC the characters of the text. Where the database has another character set it converts each code to its character, so Java executes the text as `run` does. Where it has that of NLS_LANG, which would keep the code, Java refuses a text with such a code ("not supported in Java"), as the JDBC driver takes the text of a statement only as a `java.lang.String`, while it keeps bytes only of bind values ([evidence](evidence.md#jdbc-bytes)).
    - Tests: `dynamic_text_with_its_codes_guid_372a5104` and `static_text_with_the_codes_of_the_source_guid_372a5104` (cobaltite-interp tests/sql/cases.rs, also in Java with the answers); with Oracle Database Free `dynamic_text_with_other_codes_in_java_guid_372a5104` (cobaltite-cli tests/oracle.rs, AL32UTF8 database).
    - At a database in JA16SJIS (T0293): tests/oracle-sjis/static-8790.cbl and dynamic-8790.cbl store X'8790' with `run` and compiled, and are refused in Java; dynamic-two.cbl (X'8790' and X'81E0' in one text) is refused in all three.
  - `CALL "SQLGLS"` gives the text with these codes (T0300, see the SQLLIB routines above).
  - Tests: `statement_texts_with_their_codes_guid_372a5104` (sql/nls.rs, also every code of JA16SJIS, JA16EUC and their TILDE sets); `dynamic_text_with_its_codes_guid_372a5104` and `dynamic_text_with_its_codes_by_the_interpreter_guid_372a5104` (cobaltite-interp tests/sql/cases.rs); with Oracle Database Free `dynamic_text_with_its_codes_guid_372a5104` (cobaltite-cli tests/oracle.rs, run with the database and with the interpreter beside it).
- A `PIC N` host variable gets national characters instead ([character sets](#character-sets)); refused: a user name or password which is not ASCII.
- The statement cache of ODPI-C is off. The same text prepared once with and once without locators of LOBs got the statement of the other, and the server answered ORA-03106 (measured on Oracle Database Free 23.26.4).
- With the interpreter of PL/SQL (`plsql = "interpreter"`), which has characters, not bytes, Cobaltite connects in UTF-8, as before. Then it refuses what would not stay the same bytes where the database has the character set of NLS_LANG. Going in: bytes which do not come back from their characters. Coming back: a character which more than one code of the set is read as (U+7E8A, at X'ED40' and X'FA5C'), and U+FFFD. This is only for values which the database gives into host variables, not for the text of the program, such as that of the ORACA. Test with Oracle Database Free: tests/oracle-refused/samecharset-fffd-interpreter.cbl (U+FFFD at AL32UTF8 with the interpreter).
- The interpreter of PL/SQL takes the texts of the program as Oracle does: as bytes of the character set of NLS_LANG, which it reads strictly. Characters which no item holds as such bytes, those of the text of a statement, are encoded in that set as Oracle converts them (a `PIC N` value is an NVARCHAR2, with all its characters), and refused where the set refuses them. Bytes which are no character of the set are refused. U+FFFD of its own bytes in AL32UTF8 (X'EFBFBD') is a character, and passes.
  - With JA16SJIS, é becomes e and ā becomes X'8148' (？), as Oracle Database Free 23.26.4 converts them; with US7ASCII (`NLS_LANG = false`) é is refused.
  - Tests: `texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104` (cobaltite-interp tests/sql/cases.rs), `the_interpreter_takes_the_bytes_of_nls_lang_guid_372a5104` (sql/interpreted.rs).
- The message of an error of the database loses the white space at its end, as characters of the set of NLS_LANG (U+3000 is X'8140' of JA16SJIS; test `messages_without_the_white_space_at_their_end` in sql/nls.rs).
- Java sends and gets the bytes as they are at such a database in AL32UTF8 too (not in JA16SJIS, below). Its guide says that the JDBC driver handles all character data in UCS2 (JDBC Developer's Guide 19, 4.4.3, GUID-CFA6BCB6), but the driver sends an `oracle.sql.CHAR` in the set of the database with its bytes and gives those of a column by `getBytes` (measured, [evidence](evidence.md#jdbc-bytes)).
  - Going in (T0292): the bytes of host variables, as `run` sends them, also bytes which are no character of the set, such as X'E38182FF' in AL32UTF8 (T0323, tests/oracle/samecharset-bytes.cbl); in blocks of PL/SQL they stay refused where they would change or are no characters.
  - Coming back (T0314): CHAR, VARCHAR2 and LONG columns of rows and of FETCH, what RETURNING gives, and what a block or CALL gives back in a bind variable, into the same host variables as with `run`, and refused into the same ones (PIC N, numbers).
  - Still refused where the bytes are not known: a CLOB, of a row or by LOB READ, and the elements of host tables which a block gives back, both of which the driver gives as characters, and the codes in the text of a statement (above).
  - Tests with Oracle Database Free, `run`, compiled and in Java: tests/oracle/samecharset-bytes.cbl (X'E38182FF' at AL32UTF8 through SELECT, FETCH, RETURNING, a block, a VARCHAR and a cut), samecharset-paths.cbl (WHERE CURRENT OF, CHARF and STRING of EXEC SQL VAR, Method 4, a CLOB of characters), samecharset-ansi.cbl (an ANSI descriptor), samecharset-fffd.cbl and samecharset-bytes-picn.cbl (into `PIC N`, in the national character set: X'FF' is U+FFFD, as Oracle converts it), and tests/oracle-refused/samecharset-number.cbl; samecharset-clob.cbl and samecharset-lobread.cbl (a CLOB with U+FFFD) are refused in Java only.
- The character set of the database is NLS_CHARACTERSET of NLS_DATABASE_PARAMETERS, asked at each CONNECT in the block which sets the session.
- Tests: `bytes_as_they_are_guid_372a5104` and `codes_which_do_not_come_back_as_they_are_guid_372a5104` (sql/nls.rs), `pic_n_with_the_bytes_of_nls_lang_4_33` (sql.rs), `the_connection_is_in_the_character_set_of_nls_lang_guid_372a5104` (sql/database.rs), `a_user_name_or_password_which_is_not_ascii_dpi_common_create_params` (sql/oracle.rs), and the name of JA16SJIS in `oracle_method_4` (cobaltite-interp tests/sql/cases.rs). With Oracle Database Free, which is AL32UTF8: `texts_go_as_bytes_guid_372a5104` and `clobs_and_the_statement_cache` (sql/oracle.rs, connected in JA16SJIS, so the database converts), tests/oracle/nls.cbl, samecharset-fffd.cbl (AL32UTF8 on both sides, U+FFFD comes as its bytes), lobvarchar.cbl, and nchar-plane16-picx.cbl and nchar-plane16-picn.cbl (U+100041 of NVARCHAR2).
- Tests with a database in JA16SJIS, which converts nothing (`COBALTITE_ORACLE_CHARSET=JA16SJIS bash tools/oracle-db.sh`): tests/oracle-sjis (tests/oracle_sjis.rs), with `run`, compiled and in Java (T0293). `run` and compiled keep the bytes, although JA16SJIS reads X'8790' and X'81E0' as one character, and X'ED40' and X'FA5C' too:
  - X'8790', X'81E0', X'ED40' and X'FA5C' from host variables, from a host table, back by RETURNING, and stored by SQL, are stored and fetched with their bytes.
  - A message of the database (SQLERRMC, `CALL "SQLGLM"`) and the name of a column in an ANSI descriptor have X'8790' as it is.
  - A block of PL/SQL gets the bytes of its host variables; with the interpreter of PL/SQL it is refused, naming the first host variable which would change.
  - A CLOB column is the exception: X'8790' comes back as X'81E0' with `run` and compiled, as the database converts it, and Java refuses to fetch it (measured; the Globalization Support Guide 19, "Programming with Unicode", says of NCLOB that it is kept in a form compatible with UCS-2).
  - Java cannot keep these bytes: the JDBC driver converts them at a database in JA16SJIS and gives columns in UTF-8 ([evidence](evidence.md#jdbc-bytes)). So there Java sends and gets texts as characters, with orai18n.jar or without, and refuses what would differ from `run` (T0323):
    - X'8790' and X'ED40' from a host variable or host table of a block of PL/SQL or a CALL, which would be stored as X'81E0' and X'FA5C'; in SQL statements they go as RAWs in UTL_RAW.CAST_TO_VARCHAR2, up to 2000 bytes, and are stored as in `run` (T0350, bind-8790, table-8790);
    - ≒ and 纊, characters of two codes, in the part of the message of an error which SQLERRMC or MSG-TEXT holds, and in the name of a column;
    - any text of a host table which a block gives back and of a CALL, of a LONG column of more than 32767 bytes or of a scrollable cursor or beside a column of another type than CHAR, VARCHAR2, LONG and NUMBER, and of a cursor variable with such a column, which the driver gives only as characters, so that a first byte at the end would be lost without a sign (GUID-B53EF51C); RETURNING and what a block gives back in a host variable come as their bytes (T0353, returning-4182, block-4182), and other LONG columns and cursor variables through DBMS_SQL (T0357, longcolumn-4182, curvar-4182, dbms-4182).
  - In Java X'81E0' and X'FA5C' from host variables are stored as in `run`, and a CLOB or NVARCHAR2 which holds U+2252 comes back as X'81E0', Oracle's one code of it, as in `run` (held-8790). Each program of tests/oracle-sjis does in Java what `run` does or is refused (`<name>.java.out`).

### Options of Pro*COBOL

The options of Pro*COBOL which change what a program does are given as on its command line:
`--precompiler-option MODE=ANSI`, which can be repeated, or `precompiler-options = ["MODE=ANSI"]` in
`[source]` or in an `[[override]]` of a `cobaltite.toml`. They are only for `sql = "oracle"`, as is
`pro-cobol = "8.0.5"` there, the version whose SQL `--strict` checks (`--sql oracle:8.0.5`, see
[compatibility.md](compatibility.md#precompilers)). Those
of the command line come after those of the project. MODE sets the options of its Table 14-1, unless
they are given at the same level or a later one (Pro\*COBOL Programmer's Guide 10.2, 14-3). Without
any, they are those of MODE=ORACLE.

A `cobaltite.toml` can also give the version in `sql`, as the command line does: `sql = "oracle:19"` is `sql = "oracle"` with `pro-cobol = "19"`, in `[source]` and in an `[[override]]`.

- The versions are those of `--sql oracle:V`; another one is refused with the list of them.
- A `pro-cobol` beside it with another version is refused, as the two disagree.
- `kind = "oracle:23"` in the `[database]` of a description is something else: the major version of the server, which CONNECT checks (see [A database for Pro\*COBOL](#a-database-for-procobol)).

| Option | What it changes |
|---|---|
| `MODE` | ORACLE, ANSI, ANSI14 or ANSI13 (also ISO, ISO14, ISO13) sets the others (Table 14-1). With ANSI and ANSI14 the status variables are `SQLCODE`, `SQLSTATE` or the SQLCA, by which of them are declared, and where, as Table 8-5 says (8-28); what it does not support is refused. With ANSI an open cursor is not opened again (5-11), and a text cut without an indicator is no error (5-5). |
| `CLOSE_ON_COMMIT` | YES: COMMIT and ROLLBACK close all cursors without WITH HOLD (5-11, 14-11). |
| `CWH_SQL99` | From 11.2 on. YES, the default: ROLLBACK closes cursors WITH HOLD too; NO keeps them open, as all releases before 11.2 do (Programmer's Guide 11.2, What's New xxvii, E-18; 26, Table 14-2, E.14). COMMIT is not changed. Refused for an older release, and in `EXEC ORACLE OPTION`, as it is a "command-line option" (11.2, E-18). Tests `cwh_sql99_values`, `cwh_sql99_rollback_closes_held_cursor`. |
| `DECLARE_SECTION` | YES: only items in a Declare Section are host variables (2-15, 14-13). So a name in an SQL statement is looked for only among those: an item of the same name outside one neither makes it ambiguous nor, in a nested program, hides a GLOBAL one of the program around it (2-17, 2-18). A name which several host variables have is refused, as Pro\*COBOL refuses it with PCB-00224 "Ambiguously referenced variable": it has to be qualified as `GROUP.ITEM` (4-17, 4-18; the same in every Guide from 8.0.5 to 26). With NO, the default, all items count. |
| `END_OF_FETCH` | 100 or 1403: the `SQLCODE` when there is no row (14-14). `not-found` of the description wins. |
| `DYNAMIC`, `TYPE_CODE` | ANSI: for the descriptors of ANSI dynamic SQL (10-9). |
| `UNSAFE_NULL` | YES: a NULL without an indicator leaves the host variable as it was, which is then not known (5-4, 14-30). Only with MODE=ORACLE. |
| `VARCHAR` | YES: a group of two items at level 49 is a VARCHAR; NO is the default, and it is then two host variables (4-21, 14-31). |
| `ASSUME_SQLCODE` | YES: with MODE=ANSI or ANSI14, `SQLCODE` is a status variable also outside the Declare Section, and has to be declared (Table 8-6 on 8-29). Not with DECLARE_SECTION=NO (8-28). |
| `DBMS` | V7 or V8: a text cut without an indicator is no error (7-4). For a host table without an indicator table it is refused, as the Guide of 8.0.5 says that this stops with ORA-01406 (10-6). |
| `PICX` | CHARF, the default, sends a `PIC X` host variable with its trailing blanks, also one of only blanks, and through a database as a CHAR of the size of the item, which Oracle compares blank-padded with a CHAR and nonpadded with a VARCHAR2 (T0352); the elements of a host table go so too, each a CHAR of its size, which a block gets in a table of CHAR (6-11, Table 6-1); the user and the password of CONNECT go without them; a block of PL/SQL gets a scalar with them as a VARCHAR2 (todo.md). VARCHAR2 sends it without them, as a VARCHAR2, so one of only blanks is empty, which Oracle takes as NULL. With VARCHAR2 `EXEC SQL VAR ... IS CHAR` is VARCHAR2 (1), which strips trailing blanks, and the type code of a PIC X in ANSI dynamic SQL is 1 (4-23, 4-37, 14-25). TYPE of an ANSI descriptor and BNDDVTYP of the SQLDA decide it for their values whatever PICX says: VARCHAR2 (1) strips the blanks, LONG (8) and CHARF (96) keep them, and CHARF goes as a CHAR (10-3, Table 11-2 on 11-12; `descriptor_texts_1_8_96_and_their_blanks_4_23`, tests/oracle `ansicharf`). Java binds the CHAR by setFixedCHAR; where the bytes go as they are (setCHAR, or a RAW at a database in JA16SJIS) it casts them to `CHAR(n BYTE)` in the text of the statement, so that they compare blank-padded too, and refuses there more than the 2000 bytes of a CHAR, and bytes which end with the first byte of a JA16SJIS character alone, which Oracle Free 23.26.4 drops in that cast (tests/oracle `samecharset-charf`, tests/oracle-sjis `charf-82a0`, `invalid-82`, `invalid-4182`). The answers are matched without trailing blanks either way. |
| `SELECT_ERROR` | NO: a `SELECT ... INTO` which finds more rows than it can hold gives no error; with ORDER BY it takes the first ones, without it the rows are not known, so the answer has to give those which it gets (14-27). |
| `COMMON_PARSER` | YES: a host variable without its colon is refused (Programmer's Guide 11.2, 14-33). Its other restrictions there are of the precompiler with a database, which is not here. |
| `DEFINE` | A symbol of `EXEC ORACLE IFDEF` (2-18, 14-14), as `--define` is. |
| `NESTED` | NO: the SQLCA, ORACA and SQLDA of `EXEC SQL INCLUDE` are not GLOBAL (2-17, 14-23); see above. |
| `ORACA` | YES: the ORACA is filled (8-17); see above. Also in `EXEC ORACLE OPTION`. |
| `THREADS` | YES: `ENABLE THREADS` is allowed, and each executable statement must be after a `CONTEXT USE` of a runtime context (12-5, 14-29). Not a micro option of MODE; the default is NO. |
| `MEMFORPREFETCH` | Nothing, as `PREFETCH`: the memory for the rows which OPEN fetches ahead, for the speed of single row fetches, no default (Programmer's Guide 12.2, 14-35, 14-36). Also in `EXEC ORACLE OPTION`. From 12.1 on, so refused for an older release (`--sql oracle:11.2`); 0 to 4294967294 (the tables of options of 12.1 to 26). Only the last one counts (26, 14.3.1). |
| `PREFETCH` | Nothing: it only saves round trips to the server, as OPEN fetches rows ahead (10.2, 5-13; 26, 14.8.50). Also in `EXEC ORACLE OPTION`. No guide from 8.1.5 to 26 says that an error of a later row then comes at the OPEN. It came with 8.1.3 (Programmer's Guide 9.2, xli; 8.1.5, A-2), so it is refused for 8.0.5 and 1.8. 0 to 9999 (8.1.5, 5-20; 10.2, 5-13). From 11.1 on a second section, under Scrollable Cursors, gives 0 to 65535 (11.1, 5-16; 26, 5.6.3) against the 9999 of the first (11.1, 5-13; 26, 5.5.9), and the page of the option gives no range in any guide, so 10000 to 65535 are refused (test `prefetch_ranges_by_release`), also in `PREPROCESS(cobsql)`, where the release is not known yet, as every release refuses them. Only the last one counts (26, 14.3.1). |
| `FORMAT`, `IRECLEN`, `ORECLEN` | How Pro\*COBOL reads the lines of the source, which has to agree with the format in which Cobaltite reads them: see [COMP5 and FORMAT](#comp5-and-format). Not in `EXEC ORACLE OPTION`. FORMAT=TERMINAL and COMP5 are refused. |

With UNSAFE_NULL=NO, the default, a NULL without an indicator ends the statement with SQLCODE -1405 and
SQLSTATE 22002 (14-30, 7-4, 7-7). SQLERRMC then has the text of ORA-01405 in the Oracle Database Error Messages
of the release of `pro-cobol`: `ORA-01405: fetched column value is NULL` for 8.0.5 to 19 (8.0.5, 15-112; 19,
72-58; the manuals of 10.1 to 11.2 do not have it, and those before and after them agree), `ORA-01405: The
fetched column returned a NULL value.` for 26 (its page of error help). With 1.8, 20, 21 and 23 a program which
uses SQLERRM is refused then: there is no such manual of 1.8, 20 and 23 here, and that of 21 (72-59) does not
agree with its page of error help for 21c. A program which uses SQLERRD is refused as well, as SQLERRD(3) is
undefined after a statement which failed, and for host tables the manual does not tell whether the row with the
NULL counts (8-9).

Options which only change the listing, the messages, the generated code or how fast the program runs do nothing. The other options of chapter 14 are decided one by one in the table below, each refusal with its reason and page, as are values which the manual does not allow together.

- A name in none of the tables of options of the guides 8.0.5 to 26 is refused (26, 14.7, Table 14-2).
- An abbreviation of a name is the option it stands for; an ambiguous one is refused with the names it could stand for: "You can abbreviate the names of options unless the abbreviation is ambiguous" (26, 14.3; 10.2, 14-3).
  - This holds on the command line, in a configuration, in `PREPROCESS(cobsql)` and in `EXEC ORACLE OPTION`.
  - Abbreviations are resolved among the names of all the guides 8.0.5 to 26, so one which only an older release makes unique (PIC for PICX before 11.1) is refused as ambiguous.
  - Tests `option_abbreviations_by_14_3`, `cobsql_prefetch_range_and_abbreviations`, `inline_options_by_table_14_2`.
- An option of YES or NO also takes TRUE and 1 for YES, FALSE and 0 for NO: "Some options take Boolean values, which you can represent with the strings YES or NO, TRUE or FALSE, or with the integer literals 1 or 0, respectively" (26, 14.3; 10.2, 14-2).
  - Every guide says so, from Precompilers 1.8 (chapter 6, "Precompiler Options") and 8.0.5 to 26, so it holds for every release.
  - It holds on the command line, in a configuration, in `PREPROCESS(cobsql)` and in `EXEC ORACLE OPTION`; messages show YES or NO.
  - The options are those of `{YES | NO}` (Table 14-2). OUTLINE and PLAN_BASELINE, which also take a name, and the options of numbers keep the value as given. Test `boolean_values_by_14_3`.
- Of an option given more than once only the last one counts, and only its value is checked (26, 14.3.1), PREFETCH and MEMFORPREFETCH included (test `prefetch_checked_at_the_last_one_by_14_3_1`). DEFINE and INCLUDE are the exceptions: each occurrence adds a symbol or a folder ([INCLUDE](#procobol-include-option)).
- An option of a later release than `pro-cobol` is refused for it.
- `EXEC ORACLE OPTION` in the source can have the options whose page does not say "Cannot be entered inline" (26, 14.8), when they do nothing. ORACA is followed where it stands; SELECT_ERROR, DEFINE and INCLUDE other than empty are refused there, as an inline option holds for the statements after it in the source (26, 14.6; 10.2, 14-7).
- Messages show USERID without its password.

| Option | Taken | Refused, and why | 26, 14.8 |
|---|---|---|---|
| `ERRORS`, `HOLD_CURSOR`, `LTYPE`, `MAXLITERAL`, `MAXOPENCURSORS`, `RELEASE_CURSOR`, `SQLCHECK`, `XREF` | the values of their pages: YES or NO; LTYPE LONG, SHORT or NONE; MAXLITERAL and MAXOPENCURSORS a whole number, without a range, as none is given; SQLCHECK SEMANTICS, FULL, SYNTAX or LIMITED, NONE in 1.8 and 8.0.5 | other values (19c, 14.7; test `values_of_the_options_which_do_nothing`); MAXLITERAL inline after the first EXEC SQL statement or a second time is reported by strict mode ([SQLCHECK](#sqlcheck-of-procobol)) | .16, .20, .29, .31, .32, .51, .54, .60 |
| `ASACC`, `LNAME`, `ONAME`, `PAGELEN`, `USERID` | any value it allows | inline | .1, .27, .36, .41, .58 |
| `LRECLEN` | up to 132; below 80 counts as 80 | above 132, as "an error occurs"; inline | .28 |
| `FIPS`, `LITDELIM` | YES, NO; APOST, QUOTE: the flagger only warns, the delimiters are those of the generated code | | .18, .26 |
| `FILE_ID`, `STMT_CACHE` | 0 to 65535 | before 11.1 (11.1, 14-18, 14-34) | .17, .55 |
| `IMPLICIT_SVPT` | YES, NO: it only acts on a buffered insert | before 11.1 | .22 |
| `OUTLINE`, `OUTLNPREFIX` | NO, NONE; others with SQLCHECK=SEMANTICS or FULL, as they only write a file of SQL | others without it, as Pro\*COBOL gives an error; before 11.1; inline other than NO and NONE, as where an inline SQLCHECK holds is not followed | .39, .40 |
| `RUNOUTLINE` | NO | YES, as the precompiler executes CREATE OUTLINE in the database | .52 |
| `PLAN_BASELINE`, `PLAN_PREFIX`, `PLAN_FIXED`, `PLAN_ENABLED`, `PLAN_RUN` | any value; without SQLCHECK=FULL they "are ignored" | PLAN_RUN=YES with PLAN_BASELINE and SQLCHECK=FULL, which executes the plan in the database; before 12.1 (12.1, 14-31); inline PLAN_RUN=YES, as where an inline SQLCHECK holds is not followed | .44 to .48 |
| `AUTO_CONNECT` | NO | YES, which logs on as OPS$ and the user's name at the first statement; inline | .3 |
| `CHARSET_PICX` | DB_CHARSET | NCHAR_CHARSET, a conversion by the national character set; before 10.2; inline | .4 |
| `CHARSET_PICN` | NCHAR_CHARSET | DB_CHARSET, a conversion by the database character set; before 10.2; inline | .5 |
| `DATE_FORMAT` | LOCAL | ISO, USA, EUR, JIS and format models (Table 14-3); inline | .9 |
| `DB2_ARRAY` | NO | YES, the array syntax of DB2; before 11.1 | .10 |
| `HOST` | COBOL | COB74, as no page tells what it changes; values of a platform; inline | .21 |
| `MAX_ROW_INSERT` | 0 | 1 to 1000, a buffered insert, which moves where an error of a row is told; before 11.1 | .30 |
| `NLS_LOCAL` | NO | YES, with which SQLLIB pads and strips blanks itself; inline | .35 |
| `PICN_ENDIAN` | BIG | OS, UCS2 in the byte order of the machine, where PIC N is AL16UTF16 here; before 11.1 | .42 |
| `INAME` | | always: the source is the one given to Cobaltite | .23 |
| `INCLUDE` | any folder, each occurrence one, empty adds none: the folders of `EXEC SQL INCLUDE` ([below](#procobol-include-option)) | a list in parentheses, the syntax of Pro\*C/C++; inline other than empty | .24 |
| `CONFIG` | | always: the file is not read; give its options as `precompiler-options` | .8 |

Tests: `listing_and_output_options_do_nothing`, `options_which_only_check_or_speed`, `default_values_accepted_others_refused`, `outline_and_plan_options`, `options_by_release`, `unknown_option_reason_names_its_page` (crates/cobaltite-rules/src/oracle.rs) and `inline_options_by_table_14_2` (sql/cases.rs, so Java runs it too).

With MODE=ANSI14 the
manual says on 3-11 and 3-12 that COMMIT and ROLLBACK close all cursors, but its Table 14-1 that
CLOSE_ON_COMMIT is NO: such a cursor may be closed, and a FETCH of it needs an answer in the
description.

<a id="procobol-include-option"></a>

#### INCLUDE: the folders of EXEC SQL INCLUDE

INCLUDE= gives the folders in which `EXEC SQL INCLUDE` looks for its members, after the current folder and before the standard files; `COPY` does not look there, as COPY is the compiler's (Programmer's Guide 19c, 14.7.24, GUID-FEDE115B; 2.3.3.2, GUID-29FE45D4; 26, 14.8.24).

- The order: the current folder (in a project its folder, otherwise the one Cobaltite runs in), the folders of INCLUDE= in the order given, the folders of copybooks (`-I`, those of the project), and last the built-in SQLCA, ORACA and SQLDA. "Pro\*COBOL searches first in the current directory, then in the directory named by path1, then in the directory named by path2, and finally in the directory for standard INCLUDE files" (GUID-FEDE115B).
- The folders of copybooks in this search are a rule of Cobaltite, not of Pro\*COBOL, whose pages name only the current directory, INCLUDE and the standard files: they were searched before INCLUDE= was taken and still are (test `pro_cobol_include_option_guid_fede115b_29fe45d4`).
- Taken on the command line (`--precompiler-option`), in `precompiler-options` of a `cobaltite.toml` and of its `[[override]]`, and between END-C and ENDP of `PREPROCESS(cobsql)`; also as an abbreviation (`INC=`). Each occurrence adds a folder, unlike other options, of which the last counts.
- An empty value (`include=`) adds no folder. A relative folder is of the current folder, as "the syntax for specifying a directory path is system-specific" (GUID-FEDE115B).
- Refused, each with its reason:
  - with INCLUDE= at more than one level (a configuration and the command line), a member which the readings find as different files, or which one of them does not find: the folders added, the lower level first; added, the higher level first; and replaced by those of the highest level. The guides order the folders of the command line only, and 14.3.1 says that the command line overrides a configuration, but not whether INCLUDE= adds to it or replaces it. Where all three give the same file it is taken.
  - `INCLUDE=(path1,path2)`, the list of Pro\*C/C++ (its Programmer's Guide 9.2, INCLUDE), as Pro\*COBOL shows only `INCLUDE=path`.
  - `EXEC ORACLE OPTION (INCLUDE=...)` other than empty: Table 14-2 allows it inline, where it holds for the `EXEC SQL INCLUDE` after it, but the members are copied in before the options are read.
- What was searched about the levels: [evidence.md](evidence.md#procobol-include-levels).
- Tests: `include_option_guid_fede115b_29fe45d4` (crates/cobaltite-rules/src/oracle.rs), `pro_cobol_include_option_guid_fede115b_29fe45d4` (apps/cobaltite-cli/tests/input.rs), `inline_options_by_table_14_2` (sql/cases.rs).

#### COMP5 and FORMAT

COMP5 is refused, with either value, as an option of the command line or a project and in `EXEC ORACLE OPTION`: it changes the USAGE of items which the manuals do not name, and what NO does is not told. Search record in [evidence.md](evidence.md#procobol-comp5-format).

- No Programmer's Guide from 1.8 to 26 has COMP5 in its table of options; each only says that "on byte-swapped platforms the option COMP5 governs the use of certain COMPUTATIONAL items" and points to the manuals of the platform (10.2, the note before Table 14-2 on 14-7, and A-2; 26, GUID-AFBB4EE2 and GUID-1DC74BAF).
- Only the Getting Started for Windows describes it, as `COMP-5= yes | no` (`comp5` in 8.1.6) in the file `pcbcfg.cfg` (8.1.6 A73024-01, 2-3; 9.0.1 A90168-01, 2-3; 9.2 A96113-01, 2-3; 10.2 A96113-04, 2-2; Japanese E05651-01, `build.htm#sthref64`).
- YES: "All COMP data items (if they are potential host variables) are converted to COMP-5", and the items which the precompiler generates are COMP-5. That changes the byte order and how far such an item holds values, which REDEFINES, group moves and files show. No manual says which items are "potential host variables".
- NO: "The precompiler ignores COMP-5 host variables" and "Precompiled files generally do not run on Intel platforms". This does not say what such a program does.
- From 26 on, COMP5 "is not supported on SPARC Solaris 64 bit Computers" (GUID-AFBB4EE2), and "The COMP5 precompiler option is not available on SPARC Solaris 64 bit computers" (GUID-2A80FF01).
- Still to be tested: whether the SQLDA needs the option here. Its fields are found by their names and read by their own USAGE, so `sqlda5.cob` (COMP-5) and `sqlda.cob` (COMP) should give the same values; no test pins this yet.

FORMAT, the format in which Pro\*COBOL reads the source, has to agree with the format in which Cobaltite reads it, `--format` or `format` of `[source]`, as Cobaltite reads the source only once. A program whose lines Pro\*COBOL would read otherwise is not executed.

- `run`, `compile`, `java`, `sql` and `ir` refuse it, naming the first such line and how many more there are.
- `check`, `lint` and the other commands execute nothing and read the source as they are told.
- The lines of the source and of the members of `EXEC SQL INCLUDE` are checked, also of a member of a member: "each EXEC SQL INCLUDE statement is replaced by a copy of the file named in the statement" (26, 2.3.3, GUID-807D6563; 10.2, 2-15), and FORMAT and IRECLEN cannot be entered inline, so they hold for the whole input. A refusal names the member and its line (test `pro_cobol_line_rules_in_include_members`).
- The lines of copybooks of COPY, also in a member, are not checked for FORMAT and IRECLEN, as "Copy statements are not parsed by Pro\*COBOL" (26, 2.2.8, GUID-0499C071; 10.2, 2-10). What Pro\*COBOL would need from them, a block of EXEC SQL or a host variable, is refused instead (below).

<a id="procobol-exec-sql-in-copy"></a>

A block of `EXEC SQL` (or ORACLE, TOOLS, IAF) in a copybook of COPY is refused, also in a copybook of a member of `EXEC SQL INCLUDE`: Pro\*COBOL never reads it, so it is neither precompiled nor expanded and would reach the COBOL compiler as it is. `run`, `compile`, `java`, `sql` and `ir` name the copybook and the line where the block starts (test `pro_cobol_exec_sql_in_a_copybook_of_copy`).

- 9.0 to 26: "Copy statements are not parsed by Pro\*COBOL. Therefore, files included with the COPY command should not contain definitions of Host variables or contain embedded SQL statements. Instead, use the INCLUDE precompiler statement" (26, 2.2.8, GUID-0499C071; 9.0 and 9.2, 2-14; 10.2 and 11.1, 2-10; 12.2 to 23, 2-11).
- 8.1.5 and 8.1.6: "Copy statements are not supported by Pro\*COBOL. Instead, use the INCLUDE precompiler statement" (8.1.6, 2-14).
- 8.0.5: "If a file contains embedded SQL, you must INCLUDE it because only INCLUDEd files are precompiled" (8.0.5, INCLUDE Statements, 2-12).
- `EXEC SQL` in a member of `EXEC SQL INCLUDE` runs, and so does a copybook which names EXEC SQL only in a comment or a literal. Without `--sql oracle` nothing changes. A block in a branch of `$IF` which is not compiled is not refused in a copybook, as the compiler drops it there.
- Programs with `PREPROCESS(cobsql)` of Micro Focus run as programs of Pro\*COBOL, with what [COBSQL](compatibility.md#cobsql-of-micro-focus) refuses.
- A host variable whose entry is in a copybook of COPY is refused where an SQL statement uses it, as the same sentence forbids "definitions of Host variables" there. This holds also for an indicator, for a group with an item from a copybook, for a copybook of a member, and with DECLARE_SECTION=YES and NO alike, as the precompiler does not read the entry either way. The message names the copybook and the line of the entry. An item of a copybook which no SQL statement uses stays the compiler's (test `pro_cobol_host_variables_in_a_copybook_of_copy`).
- For the same reason, an item in a copybook of COPY does not make a host name ambiguous for Pro\*COBOL, within the program where the name is found (the innermost one with any). The entry it takes must then also be unique for the COBOL compiler in the code Pro\*COBOL generates, which passes a host variable as `CALL "SQLADR" USING item IN group ...`, qualified by the groups it parsed (README bugs 634854, 693570 and 631374; [evidence.md](evidence.md#procobol-areas-tabs-host-whenever)). The compiler needs a set of qualifiers no other entry of the name has (Object COBOL 4.1, 2.6.5.1; Enterprise Developer 2.1, HRLHLHCLANU045F001). Tests `host_name_in_source_group_with_copy_twins_passes`, `host_name_level01_with_copy_twins_is_refused`, `host_name_group_outside_declare_section_is_not_a_qualifier`, `pro_cobol_host_variables_in_a_copybook_of_copy`:
  - one entry in the program or in a member of `EXEC SQL INCLUDE`, below groups Pro\*COBOL reads whose names make it unique against all entries, COPY ones included (`G-PROG.H` beside `G-COPY.H`): it runs;
  - an item of level 01 with twins in copybooks, an item whose groups Pro\*COBOL does not see (in a copybook, or outside a Declare Section with DECLARE_SECTION=YES or MODE=ANSI), or groups that do not make it unique: refused, naming the qualification rule;
  - two entries Pro\*COBOL reads: ambiguous, PCB-00224 (Error Messages 9.2, A96525-01, p. 43-9);
  - only entries in copybooks: refused as above. In a nested program a GLOBAL item of the program around it does not stand in for them, and DECLARE_SECTION=YES with only the copybook's entry in a Declare Section is refused too.
  - Two inferences, which no page states: an item of level 01 is generated without qualifiers (the examples show groups only), and groups in copybooks of COPY are left out of the chain (from GUID-0499C071, as bug 634854 shows for groups outside the Declare Section).

| Value | Manual | What Cobaltite does |
|---|---|---|
| `ANSI`, the default | Columns 1 to 6 for a sequence number, 7 the indicator, area A 8 to 11, area B 12 to 72 (26, Coding Areas, GUID-776F3ADD; 10.2, 2-8). 8.0.5 adds: "You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)" (Programmer's Guide 8.0.5, 3-2); the later guides drop the parenthesis and do not speak of columns 73 to 80 | Only the format FIXED, whose program text ends at column 72 too. Columns 73 to 80 are ignored, as 8.0.5 says, the older guide counting where the later ones are silent; FIXED leaves them out as well, so nothing is told about them (a lint rule which shows text there is open in todo.md). Also when FORMAT is not given (decided by the user, 2026-12-22). A line read in the format FREE, VARIABLE or TANDEM is refused, also after a `$SET SOURCEFORMAT` of Micro Focus |
| `TERMINAL` | 1.8 and 8.0.5: columns 1 to 6 "are dropped" ("are omitted" in 8.0.5), "making column 7 the leftmost column" (Pro\*COBOL Supplement 1.8, A42524-1, chapter 1, Coding Area; Programmer's Guide 8.0.5, 3-2). 8.1.5 to 26: "COBOL statements can begin in column 1 (the left-most column), or column 1 can be the indicator area" (8.1.5, 2-12; 26, GUID-776F3ADD) | Refused: the releases describe it in two ways, and Cobaltite does not read the format TERMINAL (see [compatibility.md](compatibility.md)) |
| `VARIABLE` | From 11.1 on (11.1, 14-17; 26, GUID-B054DAC4). "Pro\*Cobol now supports B area length up to 253 when a Pro\*Cobol application is precompiled with the FORMAT=VARIABLE IRECLEN=300 options" (26, 5.7 Flexible B Area Length, GUID-B871F7A4; 11.1, 5-16). The manual gives no length for VARIABLE alone, so the length of a line is that of IRECLEN | The format VARIABLE: set where no format is given; a line read in another format is refused. Refused before 11.1 (`--sql oracle:10.2`). A line has IRECLEN columns, 80 by default |

Without FORMAT, ANSI applies, as the manual gives it as the default (26, GUID-B054DAC4; 10.2, 14-16). The user decided so on 2026-12-22.

<a id="procobol-ireclen"></a>

IRECLEN, the length of the input lines, is taken as the guides give it. ORECLEN, the length of the output lines, is taken only for the check below, as it changes nothing else here.

| | Manual | What Cobaltite does |
|---|---|---|
| Syntax and default | `IRECLEN=integer`, default 80, "Specifies the record length of the input file" (8.0.5, 7-25; 9.2, 14-25; 10.2, 14-19; 11.1, 14-20; 26, 14.8.25, GUID-251BA944; Programmer's Guide to the Oracle Precompilers 1.8, A42525-1, chapter 6) | 80 when not given |
| Inline | "Cannot be entered inline" (the same pages; for ORECLEN 10.2, 14-24 and 26, GUID-0CB1B401) | IRECLEN, ORECLEN and FORMAT are refused in `EXEC ORACLE OPTION` |
| Values | "The maximum value allowed is system-dependent": no page gives a maximum | Any positive whole number |
| With ORECLEN | "The value you specify for IRECLEN should not exceed the value of ORECLEN" (the same pages); ORECLEN has a default of 80 (26, GUID-0CB1B401) | IRECLEN above ORECLEN is refused (decided by the user, 2026-12-22). The example of FORMAT=VARIABLE gives IRECLEN=300 without ORECLEN (26, GUID-B871F7A4), which contradicts this; here it needs ORECLEN=300 or more |

- Text after column IRECLEN is refused, as no page tells what Pro\*COBOL does with it. With FORMAT=ANSI and the default of 80 a line has its identification area in columns 73 to 80 and nothing after it.
- No page tells in which column the text after a tab is, so a tab in a line of a block of EXEC SQL is refused, also where Micro Focus has made it spaces, even a single one. A tab after column 7 of a comment line of a block is taken, as all that text is comment ([below](#procobol-block-area-ends)).
- Columns, IRECLEN and ORECLEN count bytes of the encoding in which the source is read (`--encoding`), as the user decided on 2026-12-22. The evidence is indirect, as no page says it of input lines ([evidence.md](evidence.md#procobol-multibyte-columns)):
  - bugs 265143 and 606918 (READMEs of 8.0.5 and of 10.1) cut the generated lines by bytes, "72 *bytes* not columns";
  - Pro\*C reads its source as bytes of the character set of NLS_LANG (COMP_CHARSET, Pro\*C/C++ 9.2);
  - the coding areas "can be overridden by your compiler's rules" (26, GUID-776F3ADD).
- So a line in Shift_JIS or EUC runs when its bytes fit: text up to column IRECLEN in bytes. Cobaltite reads such a source in bytes as well ([the encoding of the source](#the-encoding-of-the-source)), so a katakana of half width in EUC takes two columns and the text after it can move into columns 73 to 80 of a block, which are ignored; the same line in Shift_JIS keeps it in area B (test `pro_cobol_columns_of_euc_and_shift_jis`; [evidence.md](evidence.md#euc-halfwidth-kana-columns)).
- A character across 6/7, 7/8 or 72/73 of a line of a block, such as one of full width or § of Shift_JIS in columns 72 and 73, is refused, as no guide tells in which area Pro\*COBOL takes it ([comment lines and area ends](#procobol-block-area-ends) tells what is not refused). A character whose bytes are not known (U+FFFD for bytes which were no character, or one which the encoding does not have, such as U+FFE8 to U+FFEE in Shift_JIS) is refused in any line, as the column of the text after it is not known.
- A source read as UTF-8 has only ASCII from 11.1 on, comments included: "Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code" (11.1, B28428-03, 4-30; 26, GUID-E8EED541). A kind without a version takes this rule too. Before 11.1 (`oracle:10.2` and lower) a line in UTF-8 counts its bytes, as in any other encoding. The text of an SQL statement which goes to the database is still refused there with a character other than ASCII and NLS_LANG UTF8 or AL32UTF8: the manuals of 10.2 and lower have no such page, so what Pro\*COBOL sends is not known, and Cobaltite refuses what is not known (design.md; [the same character set as the database](#the-same-character-set-as-the-database), test `static_text_not_converted_to_nls_lang_guid_e8eed541_guid_302cbdbc_guid_50be1bb8`). Cobaltite reads a source of Pro\*COBOL in bytes of UTF-8 as well, so only text after IRECLEN and a character across the end of an area of a block are refused.
- In a project without `format`, FORMAT=VARIABLE gives the format of each file by its own `sql` and options, those of `--precompiler-option` included; another precompiler, or options without FORMAT=VARIABLE, keep the format of `[source]`.
- The 253 columns of VARIABLE only hold "with the FORMAT=VARIABLE IRECLEN=300 options". Cobaltite's own VARIABLE format ends at column 250 (see [compatibility.md](compatibility.md)), a limit which rests on no Oracle page: with a larger IRECLEN, text after column 250 is refused by that limit.
- The FORMAT page leaves the rest to the platform: "The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler."
- Tests: `comp5_is_refused`, `format_values`, `ireclen_values` and `input_line_problems_by_format_and_ireclen`, `input_line_problems_by_counting` (crates/cobaltite-rules), `oracle_options` (crates/cobaltite-interp/tests/sql), `pro_cobol_format_and_ireclen` and `pro_cobol_line_rules_in_include_members` (apps/cobaltite-cli/tests/input.rs), `pro_cobol_format_variable` (crates/cobaltite-project).

<a id="procobol-block-area-ends"></a>

In a block of EXEC SQL only three area ends change what Pro\*COBOL reads: 6/7, 7/8 and 72/73. Comment lines are not checked after column 7, and a character across 72/73 inside an SQL comment is read ([evidence.md](evidence.md#procobol-areas-tabs-host-whenever)).

- **11/12, the end of area A.** Not checked. EXEC SQL belongs in area B, "columns 12 through 72" (26, Coding Areas, GUID-776F3ADD; 19c, 2.2.4, 2-10), but the only message about area A is where the keyword begins: "PCB-00403 EXEC statement cannot begin in Area A" (Error Messages 9.2, A96525-01, p. 43-19; 11.2, E17766-03, p. 108-15). A character of more than one byte is never the E of EXEC, so it reads the same in either area.
- **Comment lines.** A line of a block with `*` in column 7, counted in bytes, is not checked for area ends or for a tab after column 7: "COBOL comment lines start with an asterisk (*) in the indicator area" (26, Comments, GUID-EA15DD4C; 19c, 2.2.6, 2-10), so all its text is comment. A tab before column 7 still moves the indicator and is refused. A line with `/` in column 7 is checked as SQL text, as the page names only the asterisk.
- **SQL comments.** A character across 72/73 inside an SQL comment is read: after `--` or `*>` which the line opens outside a literal, or inside `/* ... */`, also one opened on an earlier line of the block. The comment means nothing whichever bytes Pro\*COBOL keeps, as "columns 73 through 80 are ignored" (8.0.5, 3-2). Only columns 8 to 72 open or close a comment. A literal goes on to the next line only on a continuation line, from its quotation mark (26, Continuation Lines, GUID-11119814; 19c, 2.2.7, 2-10), and Cobaltite reads it so. After END-EXEC the text is COBOL ("END-EXEC.    -- illegal Comment", GUID-EA15DD4C), so no comment is taken there.
- **Still refused:** a character across 6/7 or 7/8 in any line; one across 72/73 in a literal, in a word (`--` inside a word such as `:A--B` starts no comment) or after END-EXEC.
- **The COBOL side.** Pro\*COBOL comments the lines of a block out before the compiler reads the source, so the check of the columns for the compiler ([the encoding of the source](#the-encoding-of-the-source)) leaves a character across an area end on a block line in fixed format to the rule above. There is one rule for such lines, so the two checks cannot differ.
- Tests: `pro_cobol_comment_lines_of_a_block_have_no_area_check`, `pro_cobol_multibyte_across_72_in_an_sql_comment_is_read` and `pro_cobol_sql_comments_over_lines_of_a_block` (crates/cobaltite-rules), `pro_cobol_comment_lines_of_a_block_are_read` (apps/cobaltite-cli/tests/input.rs, through `run`).

### A database for Pro\*COBOL

`[database]` says which Oracle Database the statements of Pro\*COBOL (`--sql oracle`) are for, and what
executes the blocks of PL/SQL:

```toml
[database]
kind = "oracle:23"                    # "oracle", or with the major version of the server
connect = "//localhost:1521/FREEPDB1" # where CONNECT connects without USING
plsql = "database"                    # "database", "interpreter" or "mock"
```

- `kind` is `"oracle"`, or `"oracle:"` with the major version, such as `"oracle:23"`. Oracle AI Database 26ai
  is release 23.26, of major version 23.
  - With the version, `CONNECT` checks that the server has it, and refuses another one with both versions in
    the message.
- With `connect` the database executes the statements.
  - `CONNECT ... USING` of the program comes before `connect`.
  - The old name `default` is refused, with a message which says `connect`.
- Without `connect` the answers of the file (`[[sql]]`, `other-sql`) stand for the database, and a statement
  without an answer is refused.
- `plsql` says what executes the blocks of PL/SQL:
  - `"database"`, the default with `connect`: the database. Refused without `connect`.
  - `"interpreter"`: Cobaltite's own interpreter, see [The interpreter of PL/SQL](#the-interpreter-of-plsql).
  - `"mock"`, the default without `connect`: the answers of the file.
- With `connect` the file has no `[[sql]]` and no `other-sql`, except with `plsql = "mock"`, where they answer
  the blocks.
- `[database.session]` gives USER, UID and SYS_CONTEXT('USERENV', ...) to the interpreter without a database;
  it needs `plsql = "interpreter"` and is an error with `connect`, see
  [The interpreter of PL/SQL](#the-interpreter-of-plsql).
- Tests: `a_description_with_a_database` (crates/cobaltite-description), `a_database_for_pro_cobol`
  (crates/cobaltite-interp/tests/sql), and with Oracle Database Free `the_version_of_kind_is_that_of_the_server`.

`CONNECT :USR IDENTIFIED BY :PWD [USING :DB]`, or `CONNECT :USR-PWD` with `user/password`, connects as the
program says. The database gets the text of each statement with its host variables as bind variables:
those of numeric items as `NUMBER`, the others as texts, and NULL where the indicator is negative. What it
gives is put into the host variables, the SQLCA and `SQLSTATE` as with an answer; an error `ORA-n` is the
`SQLCODE` `-n`, with its message, and the `SQLSTATE` of Table 8-4 of the Programmer's Guide.

What is sent to the database can be logged: with the environment variable `COBALTITE_DATABASE_LOG` naming
a file, `run` and compiled programs write into it a line of JSON for each call, as
`["execute","UPDATE T SET N = :1",[["5","Number"]]]`: the text, each bind variable's value (null for NULL)
and the type it is sent as: `Text` (a VARCHAR2), `Number`, `Date`, `Boolean` or `Raw` (a RAW, as the hexadecimal characters of its bytes), and `Blob`, `Clob`, `Nclob` or `Bfile` for a locator of a LOB. The Java translation, through JDBC, writes the same lines with the
system property `cobaltite.database.log` ([java.md](java.md#a-database-through-jdbc)).

The log has the bytes which the database gets. A text which is ASCII is a JSON string; any other text (of the statement, a value,
an element of a host table, a piece of a CLOB) is `["bytes","<hex>"]`, its bytes in the character set of NLS_LANG, in which the
connection is made (UTF-8 without one), as X'8790' of JA16SJIS is `["bytes","8790"]` (Pro*COBOL Programmer's Guide 12.2, 4-33;
Globalization Support Guide 19, GUID-372A5104). The text of an NCLOB, which goes in UTF-8, is a JSON string. With
`plsql = "interpreter"` the log is that of the inner connection of the interpreter, which is made in UTF-8: its texts are the
bytes of UTF-8.

- `OPEN` executes the query and fetches nothing; each `FETCH` fetches its own row then. So an error of a row
  comes with the `FETCH` of that row, and `NEXTVAL` in the select list is only for the rows which are
  fetched. `SQLERRD(3)` counts the rows fetched so far.
- A cursor declared `SCROLL` is a scrollable cursor of OCI (Pro\*COBOL Programmer's Guide 23, 5.6.1.3).
  - `FETCH` `FIRST`, `PRIOR`, `NEXT`, `LAST`, `CURRENT`, `ABSOLUTE n` and `RELATIVE n` move it to a row and
    fetch that row. Rows are numbered from 1 and `CURRENT` is `RELATIVE 0` (OCI Programmer's Guide 19c,
    "About Using Scrollable Cursors in OCI", OCIStmtFetch2). `BEFORE` and `AFTER` are of Db2 and refused.
  - A `FETCH` which gets no row is NOT FOUND: +1403, or +100 with MODE=ANSI, ANSI14 or ANSI13. Oracle
    Database Free gives that for `ABSOLUTE 0` and `ABSOLUTE -1` too.
  - `SQLERRD(3)` is the largest number of a row which the cursor fetched since `OPEN` (Pro\*C/C++ Programmer's
    Guide 19c, 8.4.4, of the same runtime).
  - After a `FETCH` beyond the rows, where the cursor is is refused, with answers as with a database: no
    guide tells. Through ODPI-C Oracle Free gave NOT FOUND to `CURRENT` and then row 4 to `PRIOR` after a
    `NEXT` beyond 5 rows, which is ODPI-C's own count (`dpiStmt_scroll`), not Oracle's. Checked and silent:
    OCI Programmer's Guide 19c, `OCIStmtFetch2`; Pro\*C/C++ Programmer's Guide 19c, 6.6.1.3, 8.4.4;
    Pro\*COBOL Programmer's Guide 8.1.5 to 26, 23, 5.6.1.3. A `FETCH` which does not depend on the position
    (`FIRST`, `LAST`, `ABSOLUTE`) goes on.
  - Tests: apps/cobaltite-cli/tests/oracle/scroll.cbl and oracle-refused/scroll-beyond.cbl.
- A column of a date, a time, an interval, a LOB, RAW or BOOLEAN goes into a character host variable as the
  database converts it, as Pro\*COBOL makes it convert for a character host variable:
  - `DATE`, `TIMESTAMP`, `TIMESTAMP WITH TIME ZONE` and the intervals are texts in the formats of the
    session: `NLS_DATE_FORMAT`, `NLS_TIMESTAMP_FORMAT` and `NLS_TIMESTAMP_TZ_FORMAT` (Pro\*COBOL
    Programmer's Guide 10.2, 4-36, "Explicit Control Over DATE String Format"; 23, 4.12). A character host
    variable in a `DATE` column is converted by the database too, with the same format (10.2, 4-36).
  - A `CLOB` or `NCLOB` is its whole text (SQL Language Reference 23, Table 2-9), cut to its host variable as
    any text is, with its length in the indicator (G 4-19); Oracle Free gave 5000 for one of 5000 characters.
  - `RAW` and `LONG RAW` become hexadecimal characters, as `RAWTOHEX` gives them (Pro\*COBOL Programmer's
    Guide 23, 4.13.5).
  - A `BLOB` has no conversion to characters (Table 2-9): the database gives ORA-00932.
  - A `BOOLEAN` of Oracle 23 goes into a `PIC 9` as 1 or 0, and into a `PIC X` as `TRUE` or `FALSE` (23, 5.4).
  - Tests: apps/cobaltite-cli/tests/oracle/datetime.cbl.
- Each connection is a session of its own, with its own transaction and NLS settings: the default one, and
  one for each name of `AT`, in each runtime context (G 3-3 to 3-6, 12-7).
  - `AT name CONNECT ...`, `CONNECT ... AT name USING ...` and `AT :host` connect and use the connection of
    that name (3-3 to 3-5, E-12); the host variable of `AT` names it and is no bind variable.
  - `OPEN`, `FETCH` and `CLOSE` are at the connection of the `DECLARE` of their cursor (3-5).
  - `COMMIT`, `ROLLBACK` and `RELEASE` end the transaction of their own connection; `RELEASE` ends that
    connection only.
  - A statement at a connection which is not there, or no more, gets ORA-01012 "not logged on", as one
    before the first `CONNECT` does.
  - After `CONTEXT USE :c` the statements are at the connections of that runtime context, and a cursor of
    one context is not one of another (12-7).
  - Tests: apps/cobaltite-cli/tests/oracle/at.cbl.
- Statements which change no rows:
  - `UPDATE` and `DELETE` of no rows are NOT FOUND: +1403, or +100 with MODE=ANSI, ANSI14 or ANSI13
    (G 8-7, 8-15). This holds for static and dynamic SQL.
  - `INSERT` of no rows is +100 with MODE=ANSI, ANSI14 or ANSI13 (8-7). With MODE=ORACLE it ends well.
  - `MERGE` of no rows ends well. The manual has no `MERGE`.
- `INSERT`, `UPDATE` and `DELETE` with `RETURNING` or `RETURN ... INTO` put what the database returns
  into the host variables of `INTO`, as `SELECT ... INTO` gets its row (G 5-7, E-24, E-42, E-65).
  - A NULL sets the indicator to -1.
  - With no rows, the host variables keep their values, and `UPDATE` and `DELETE` are NOT FOUND.
  - More than one row is refused, with the answers as with a database. What host variables which
    are not tables get then is decided by SQLLIB, Pro*COBOL's runtime, not by the server: the server
    returns every row, and ODPI-C gets them all without an error. Checked and silent:
    - "DML Returning Clause" of the Programmer's Guides 8.1.5 to 26 (10.2, 5-7; 23, 5.3.3); 8.0.5 has
      no RETURNING.
    - DELETE, INSERT and UPDATE of Appendix E (10.2, E-24, E-42, E-65).
    - SQL Language Reference 23, returning_clause, which has bind arrays for several rows.
    - Pro*C/C++ Programmer's Guide, of the same runtime: "The DML Returning Clause" of 19c (6.4) and 23ai,
      whose only word on several rows is for ANSI dynamic SQL, and "Host Arrays" of 8.0, 8.1.5, 9.2 and 19c.
    - SELECT_ERROR, SQL-02112 and ORA-01422 (Pro*COBOL and Pro*C guides, Error Messages 8.0.5 to 21):
      each is for `SELECT ... INTO` only.
    - The Programmer's Guide to the Oracle Precompilers 1.8 and the Pro*COBOL Supplement 1.8: no RETURNING.
    - OCI Programmer's Guide 9.2 and 19c, "Array Interface for DML RETURNING Statements": a buffer of one
      row which gets more gives OCI_SUCCESS_WITH_INFO, with the DML done. Whether SQLLIB passes that on,
      and which row the host variable keeps, no page tells.
- `CURRENT OF` is the row which the cursor fetched last (G 4-6, 5-12).
  - A cursor which `CURRENT OF` names gets `FOR UPDATE` if it has none, as Pro*COBOL adds it (3-16).
    Its query brings the ROWID of each row with it.
  - A `FETCH` from a cursor `FOR UPDATE` after `COMMIT` or `ROLLBACK` gets what the database gives:
    ORA-01002 "fetch out of sequence" (3-16).
  - `CURRENT OF` a cursor which is not open, or which has no current row, is SQL-02118 "Invalid row for
    a WHERE CURRENT OF operation", SQLSTATE 24000, and changes no rows. The cursor has no current row
    when no `FETCH` has been done or the last one found nothing. The manual says only that this
    "results in an error and processes no rows" (5-12); the code is from Database Error Messages, the
    SQLSTATE from Table 8-4.
  - `CURRENT OF` a cursor of more than one table (a join, a list of tables, `UNION`) is not allowed,
    with the answers as with a database: "You cannot use the CURRENT OF clause with a cursor declared
    with a join" (5-12). Tests: apps/cobaltite-cli/tests/oracle-refused.
- `SELECT ... INTO` fetches one row more than it takes: none is "not found", two are `-2112` with `21000`
  (SQL-02112 of Table 8-4), or with `SELECT_ERROR=NO` the first.
- A block of PL/SQL (`EXECUTE BEGIN ... END; END-EXEC`) and `CALL` give back what they assign to their host
  variables; in the block a host variable is one bind variable wherever it is. `CALL` is the CALL of SQL,
  as it is (G E-9), so that a name which is not there is ORA-06576; with `INTO` the value which the
  function returns goes into its host variable as a row of a query does, NULL as well (6-16).
- `COMMIT`, `ROLLBACK` and `RELEASE` end the transaction and the connection. `COMMIT COMMENT 'text'`, also
  with `RELEASE`, `ROLLBACK TO SAVEPOINT`, and `COMMIT` and `ROLLBACK FORCE`, which end an in-doubt
  distributed transaction and leave the current one (G E-11, E-56), are given to the database as they are. Oracle
  Database Free 23 gives ORA-00922 to `FORCE 'text', integer`, which its SQL Language Reference 23 has
  (COMMIT, FORCE Clause). Dynamic SQL of methods 1 to 3 is executed as well; `PREPARE` only keeps the
  text, which the database parses when it is executed.

- `FETCH` into host variables of `EXEC SQL VAR`: what it gets goes through the external datatype, as with an
  answer (G 4-34 to 4-38). This also holds for the host variables of the query of a cursor.
- What a statement sends of `VAR` is its text or number.
  - `NUMBER` and `VARNUM` send the number which their bytes are (4-7, 4-8, Table 4-13 on 4-38).
  - `RAW`, `LONG RAW`, `VARRAW` and `LONG VARRAW` send the hexadecimal characters of their bytes. The database
    makes them the same RAW where it wants one, and RAW is the same characters where it wants characters (SQL
    Language Reference 23, "Implicit Data Conversion"). Oracle Free gave this for a `RAW`, a `LONG RAW` and a
    `VARCHAR2` column, and for `WHERE` with a `RAW` column.
  - `ROWID` sends the text of the ROWID which a statement put into it, without the spaces which fill it. The
    manuals tell nothing of its bytes ("you can assume nothing about its contents", 4-7), and the database
    gives a ROWID as a text (Table 4-7 on 4-14, note 6). Oracle Free took it in `WHERE ROWID =`.
  - The answers of a description compare a `RAW`, `LONG RAW`, `VARRAW` or `LONG VARRAW` as bytes. Bytes which are a
    text in UTF-8 match that text in `with`; any bytes match `{ hex = "..." }`, such as X'0102ABFF', or the bytes of
    日 in a source in Shift_JIS (`{ hex = "93FA" }`). They are not read as U+FFFD, which other bytes would be too, and
    a statement which does not compare them goes on (varsend.cbl).
  - A `ROWID` is its text in ASCII; other bytes are refused, naming them.
  - Test `raw_bytes_compared_as_bytes_and_rowid_as_ascii_g_4_6`, which the Java translation runs too.
  - `DATE` sends a DATE of the database, from its 7 bytes (4-4); `BOOLEAN` a BOOLEAN, TRUE for "TRUE", "true"
    and integers other than 0, FALSE for "FALSE", "false" and 0 (Programmer's Guide 23, 4.1.2.24). A block of
    PL/SQL gives them back as such. Oracle Free took them in `INSERT` and `WHERE`, and gave back a DATE plus 1 and
    `NOT` of a BOOLEAN; a `PIC X(5)` of BOOLEAN then has `FALSE`.
  - Refused: the raws in a block of PL/SQL, which would give back characters, and a host table of `DATE` or
    `BOOLEAN` in a block, which would be bound to a PL/SQL table of characters.
  - Tests: tests/oracle/varsend, varrowid and vardate (also with the interpreter of PL/SQL); `var_rowid_of_pro_cobol` in
    crates/cobaltite-interp/tests/sql/cases.rs.
- `FETCH` into host tables gets as many rows as they have, or `ARRAYLEN` says; the last batch, with fewer rows,
  ends with NOT FOUND, and `SQLERRD(3)` counts all rows so far (G 7-4 to 7-7). Test: tests/oracle/fetchvar.
- `INSERT`, `UPDATE`, `DELETE` and `MERGE` with host tables, also of `USING` in dynamic SQL, are one execution
  for all elements, or for those of `FOR :n` (G 7-9 to 7-12).
  - `SQLERRD(3)` has the rows processed, of all elements together. An error stops at its row, and
    `SQLERRD(3)` then has the rows before it (7-6): Oracle Free gave 1 for a duplicate key in the second row.
  - `UPDATE` and `DELETE` which find no row for any element are NOT FOUND, as without tables (8-7, 8-15).
  - Host tables with `CURRENT OF` are not allowed (7-5).
- `SELECT INTO` host tables gets as many rows as the smallest table has (7-5, 7-7).
  - No row is NOT FOUND, as without tables. More rows than that are SQL-02112, or with `SELECT_ERROR=NO` the
    first ones (7-5, 14-40).
  - Fewer rows than the tables have, but some, are refused with a database, as what Pro\*COBOL gives then no
    guide tells; an answer has to give its `sqlcode`. `FETCH` is NOT FOUND then (7-6).
    Checked and silent: Pro\*COBOL Programmer's Guide 8.1.5 to 26, "Selecting into Tables" (10.2, 7-5);
    Pro\*C/C++ Programmer's Guide 19c, 8.4; OCI Programmer's Guide 19c, `OCIStmtExecute`.
  - What `SQLERRD(3)` has after SQL-02112 is not known: a program which reads it ends there, with why,
    with answers as with a database. The manuals call it "undefined" after an error, except for an error
    "during a table operation", where it has the rows processed before the row of the error; they do not
    tell whether SQL-02112 is such an error, nor at which row. Checked: Pro\*COBOL Programmer's Guide
    8.0.5, 10.2 and 23 (7-5 to 7-7, 8-9, SELECT_ERROR 14-27); Programmer's Guide to the Oracle Precompilers
    1.8 (chapters 8 and 9); SQL-02112 (ORA-02112) of Error Messages 8.0.5 and 19. Test:
    `more_precompiler_options`. Without tables it keeps the value of the statement before, as after
    other errors.
- Tests: tests/oracle/tables and oracle-refused/select-fewer.
- A host table in a block of PL/SQL is bound to a PL/SQL table (`INDEX BY BINARY_INTEGER`) of the procedure
  which the block calls, IN, IN OUT or OUT, and the block is executed once (6-10 to 6-12).
  - All its elements are passed, or as many as `ARRAYLEN` says (6-12).
  - After the block, the host table gets as many elements as the PL/SQL table has; the elements after them
    keep their values. Oracle Free gave this for Sample Program 9 (6-18 to 6-21): its last batch of 1 row left
    the 2 rows of the batch before.
  - A numeric host table is a table of NUMBER. A `PIC X` one is CHARF, which "can only be mapped to PL/SQL
    tables of type CHAR", or VARCHAR2 with `PICX=VARCHAR2` (6-11, Table 6-1). Against a table of VARCHAR2 with
    the default, Oracle Free gives ORA-06550 with PLS-00418, "array bind type must match PL/SQL table row
    type".
  - Dynamic SQL binds them so with `ARRAYLEN ... EXECUTE` (6-13).
  - Without it the block "will be executed multiple times", once for each element (6-13).
    - It runs as many times as the smallest table has, or `ARRAYLEN` says; each time takes its own elements.
    - What a time gives back goes to its elements.
    - An error stops it at that time. The elements of the times before keep what those gave back, as
      "processing stops at the row that caused the error" (7-6). Oracle Free gave ORA-00001 at the second
      time, with the row of the first inserted.
    - A scalar beside the tables is refused, as "simple host variables are treated as host tables of
      dimension one" (7-10).
    - `SQLERRD(3)` is not set, as after any block.
    - Test: tests/oracle/dynblock, the example of 6-13.
  - Tests: tests/oracle/calldemo (with `PICX=VARCHAR2`, as Sample Program 9 says) and calldemo-charf.
- A cursor variable (`SQL-CURSOR`) works with a database as with answers: a block of PL/SQL, or a procedure
  which it calls, opens it, and `FETCH` and `CLOSE` take it (6-23 to 6-25).
  - The block binds it as a REF CURSOR. After the block it is a cursor of the database, from which each
    `FETCH` gets its own rows, as from a cursor of the program.
  - `FETCH` gets one row, or into a host table as many rows as the table has. After the last row it gives
    NOT FOUND, and `SQLERRD(3)` counts all the rows so far (6-24, 7-6). `FREE` closes it too.
  - Refused: a block given a cursor variable which is still open, as it would be passed IN as well, which is
    not done yet. Close it first, as Sample Program 11 does.
  - Refused as without a database: a cursor variable in dynamic SQL (6-27).
  - Tests: tests/oracle/curvar (Sample Program 11 with its `OPEN_CUR`, then `OPEN :cv FOR` in the block) and
    oracle-refused/curvar-open.
- A universal ROWID (`SQL-ROWID`) is the text which the database gives for a ROWID. `SELECT ROWID INTO` and a
  block of PL/SQL set it, and `WHERE ROWID = :rid` sends it back, which the database converts (4-25, 4-26).
  - It works for a physical ROWID of a heap table and for a logical one of an index-organized table.
  - It is bound as any text is, of up to 32767 bytes, which PL/SQL takes as a `VARCHAR2`; a ROWID "requires
    from 18 to 4000 bytes" (Table 4-7 on 4-14, note 6). A bind of more than 32767 bytes is a `CLOB` in the
    SQL of a block, and Oracle Free 23 gives ORA-00932 for a ROWID into it.
  - Test: tests/oracle/rowid (static SQL, a block, and a block of dynamic SQL with the ROWID in `USING`).
- The descriptors of ANSI dynamic SQL and the SQLDA of Method 4 work with a database as with answers.
  - `DESCRIBE INPUT` and `DESCRIBE BIND VARIABLES` take the names from the text, as without one.
  - `DESCRIBE OUTPUT` and `DESCRIBE SELECT LIST` ask the database to describe the query without executing it
    (OCI describe only).
  - `USING DESCRIPTOR` sends the values of the items or buffers by their external datatype (Table 11-2
    on 11-12): as a NUMBER for NUMBER, INTEGER, FLOAT, VARNUM, DECIMAL and DISPLAY; as a text (VARCHAR2)
    for the character types, and for ROWID (11), whose text the database makes a ROWID (4-6, 4-7, 4-25);
    as a DATE for DATE (12), from its 7 bytes (4-4, Table 4-3); and as a RAW for RAW (23), LONG RAW (24),
    VARRAW (15) and LONG VARRAW (95), the bytes themselves (with the length field of VARRAW and LONG
    VARRAW). The host variable is that of the external datatype: by `EXEC SQL VAR`, or the COBOL datatype
    of Table 11-2 on 11-12 (PIC X(n) with its bytes in the format of the type, 4-4, 4-6 to 4-8: the
    ROWID as its text, 4-25, 4-26). With `TYPE_CODE=ANSI`, the negative of the Oracle code gives these
    types too (10-3).
  - `FETCH ... INTO DESCRIPTOR` and `FETCH ... USING DESCRIPTOR` get the rows, and NOT FOUND after the last one
    (11-27).
  - Tests: tests/oracle/ansidyn (Sample Program 12, 10-21 to 10-25), method4 (Sample Program 10, with an
    `UPDATE` of `INTEGER` binds) and descvals (ROWID, DATE, RAW, VARRAW and LONG RAW values, with a NULL).
- `FOR n` with a descriptor or an SQLDA, Oracle's bulk operations (10-7; "Using Host Tables with Method 4", 11-29
  to 11-33), takes n values of each item, one for each row:
  - `FOR n EXECUTE` of a prepared `INSERT`, `UPDATE`, `DELETE` or `MERGE` is one execution of n rows of binds,
    as with host tables (7-9 to 7-12). `SQLERRD(3)` is the rows processed.
  - `FOR n FETCH ... INTO DESCRIPTOR` and `FOR n FETCH ... USING DESCRIPTOR` get n rows. A last batch with fewer
    rows is "no data found", with `SQLERRD(3)` the rows so far, as with host tables (7-7, 8-6).
  - An indicator of -1 sends a NULL, and a NULL fetched sets the indicator to -1.
  - Tests: tests/oracle/ansifor and method4for (as the program DYN4INS, 11-29 to 11-31), with the database, with
    the answers and in Java.
- What `DESCRIBE` gives for each column, from the database:
  - TYPE: the code of Table 11-1 on 11-11, as the guides of 10.2 to 26 have it: `VARCHAR2` 1, `NUMBER` 2,
    `DATE` 12, `RAW` 23 and `CHAR` 96.
  - LENGTH and OCTET_LENGTH: the maximum length in bytes for `VARCHAR2`, `CHAR` and `RAW` (11-6, 10-12).
    A `NUMBER` has 22, which OCI describes it with (OCI Developer's Guide 19c, Table 8-13, `OCI_ATTR_DATA_SIZE`).
    A `DATE` has 7, "fixed at 7 bytes" (Table 4-1 on 4-2).
  - PRECISION and SCALE of a `NUMBER` as the database gives them: Oracle Free gave 0 and -127 for one
    without a precision.
    `SELDVLN` has them in its two low bytes (11-7), and INTERNAL_LENGTH has the same value as it (10-13).
  - NULLABLE and the NULL bit of `SELDVTYP` (11-15) as the database tells; NATIONAL_CHARACTER 1 for
    `VARCHAR2` and `CHAR`, 0 for the others (10-13).
  - `NCHAR` and `NVARCHAR2` of an ANSI descriptor: TYPE 96 and 1, LENGTH in characters, OCTET_LENGTH and
    INTERNAL_LENGTH in bytes, NATIONAL_CHARACTER 2 (Table 10-4 on 10-12, 10-13, Table 10-5). Oracle Free gave
    10 and 20 bytes for NCHAR(5) and NVARCHAR2(10), of AL16UTF16. Test: tests/oracle/ansinat.
  - CHARACTER_SET_NAME is not set, as no guide tells which name it has (10-13); GET of it is refused.
- Refused with a database, each with the pages checked:
  - `DESCRIBE` of `LONG`, `ROWID` and `LONG RAW`, whose length no guide tells (10-12, 11-6, 11-7, Table 4-1 on
    4-2), nor OCI (Table 8-13).
  - `FLOAT`, for which SQLPRC and SQLPR2 give different precisions (11-14, Table 11-4).
  - `NCHAR` and `NVARCHAR2` into the SQLDA of Method 4 (`DESCRIBE SELECT LIST`): NCHAR columns are an Oracle
    extension of ANSI dynamic SQL (10.4), and for Method 4 the guides tell `SELDVLN` in bytes for `CHAR` only
    (11-8). Checked: Pro\*COBOL Programmer's Guide 10.2, 23 and 26, chapter 11. Test:
    tests/oracle-refused/describe-nchar-method4.
  - The types which are not in Table 11-1, such as `TIMESTAMP`, `CLOB` and `BINARY_FLOAT`.
  - `DESCRIBE OUTPUT` with `TYPE_CODE=ANSI`: the code is that of ANSI "when ANSI type exists" (Table 10-3 on
    10-9), but no guide tells which one a `NUMBER`, a `CHAR` or a `DATE` column gets. Checked: Pro\*COBOL
    Programmer's Guide 10.2 to 26 (10-3, 10-9, 10-12); Pro\*C/C++ Programmer's Guide 19c (14.2, 14.4,
    14.5.3).
  - `FOR n OPEN` with a descriptor or an SQLDA, for n more than 1: each bind variable of the query would get n
    values, and what the query does with them no guide tells. `FOR` is not allowed in a `SELECT`, as "its
    meaning is unclear" (7-13), and for `OPEN` the guides tell only the size (10-7). Checked: Pro\*COBOL
    Programmer's Guide 10.2 (7-12, 7-13, 10-7, 11-29 to 11-33). Also `FOR` in a `FETCH` of a scrollable cursor.
  - A block of PL/SQL with a descriptor or an SQLDA.
  - Tests: tests/oracle-refused/describe-rowid, typecode-ansi and descriptor-for-open.
- A compiled program keeps the items which `SET DESCRIPTOR` gives (`DATA`, `INDICATOR`, `RETURNED_LENGTH`)
  at their addresses, for the statements after it (10-4, 10-5). Test: tests/compile/sql-ansi-descriptors-ibm.

Not yet, and refused with the reason: host tables in other statements than these, and the locators of LOBs
which are not got by `SELECT INTO` or `FETCH` (below).

Locators of LOBs with a database refer to the LOBs of the database (G 10.2, 13-5 to 13-19). Test:
tests/oracle/lob, which runs with the database and with the answers of lob.toml.

- `SELECT INTO` and `FETCH` get them, and more rows than one give SQL-02112, and no locator gets a LOB
  (Table 8-4): into a scalar when there are no host tables, and into a host table of locators, one LOB of a
  row for each element (7-5, 7-6, 13-6; tests/oracle/lobtab). A cursor which a program's `FETCH` gets into a
  locator is opened with that column as a locator.
- A host table of locators which a statement sends is one locator for each element, as the host tables of
  INSERT and UPDATE are (7-10; tests/oracle/lobtab). Its elements are the handles which `ALLOCATE :table`
  gives as far as `FOR` says, or for all of them (13-6).
- `ALLOCATE` gives a BLOB, CLOB or NCLOB which is empty on the database, and of no table (13-5), as the
  answers give it an empty LOB; `FREE` drops it.
- A statement sends a locator as the LOB of the database which it holds, or NULL of the type of the locator
  when it holds none (13-5, 13-8). `RETURNING ... INTO` a locator gets the LOB of the row (5-7, 13-5).
- The statements of LOBs work on the database: `DESCRIBE`, `READ`, `WRITE`, `WRITE APPEND`, `TRIM`, `ERASE`,
  `APPEND`, `COPY`, `ASSIGN`, `OPEN`, `CLOSE`, `CREATE TEMPORARY` and `FREE TEMPORARY`. They go through
  DBMS_LOB in blocks of PL/SQL, as the crate counts positions in a CLOB in UTF-16 units; `ASSIGN` is the
  assignment of PL/SQL, which copies a temporary LOB (13-9).
- An error of the database is the SQLCODE, where the answers refuse (the codes are below).
- Refused with the reason:
  - a host table of locators in a block of PL/SQL, as Table 6-1 of the Programmer's Guide 10.2 (6-11) has no
    PL/SQL table of LOBs, and a block of PL/SQL with a locator as a bind variable when the interpreter of
    PL/SQL executes it, as the LOB is that of the Pro\*COBOL locator of the description or of the database,
    not one which the interpreter holds (Pro\*COBOL binds a SQL-CLOB locator in a block: measured on Oracle Database
    Free 23.26.4, `DBMS_LOB.SUBSTR(:L, 10, 1)` reads its text, SQLCODE 0; 13-5 to 13-8);
  - the LOB Buffering Subsystem (`ENABLE BUFFERING`, `DISABLE BUFFERING`, `FLUSH BUFFER`; 13-7), as ODPI-C has no buffering.
- `FILE SET` is tested by tests/oracle/lobfile, which has a BFILE locator whose DIRECTORY is not an
  object of the database and whose file is not on the box: it checks what `FILE SET` and `DESCRIBE` give,
  and a BFILE which a statement sends, a query gets and `RETURNING ... INTO` gives.
- `LOAD FROM FILE` and `FILE CLOSE ALL` are tested by tests/oracle/lobload: the BFILE is `image.gif` of the
  DIRECTORY `CBL_LOB_DIR`, which `tools/oracle-db.sh` makes in the container, holding `HELLO`. It loads
  it into a BLOB, and into a CLOB: the database takes the bytes of the file as AL16UTF16 (below).

What Oracle Database Free 23 did through the `oracle` crate (OCI):

- Writing after the end fills the gap with spaces in a CLOB and zero bytes in a BLOB, as the answers do (13-10, 13-12).
- The errors which the manual names without their codes: TRIM to more than the length gives ORA-22926, a second
  OPEN ORA-22293, CLOSE of a LOB which is not open ORA-22289, and READ after the end ORA-01403. With a database
  these are the SQLCODEs, where the answers refuse. Through DBMS_LOB an offset of 0 gives ORA-21560; Cobaltite
  refuses an offset of 0 as the answers do. Test: tests/oracle/loberr, which has no toml and so is refused
  without the database.
- A locator which `SELECT` got without `FOR UPDATE` can be written: the database does not ask for the lock
  which the manual says is needed (13-5). The answers refuse such a write. Test: tests/oracle/loberr.
- The chunk size of a CLOB of a table was 8060. Test: tests/oracle/loberr.
- A temporary LOB can be bound in `INSERT ... VALUES`, which inserts its value. Test: tests/oracle/loberr.
- An empty NCLOB, which `ALLOCATE` gives, is `CAST(EMPTY_CLOB() AS NCLOB)`: `TO_NCLOB(EMPTY_CLOB())` is a
  temporary LOB, which `ISTEMPORARY` reports as one. Test: tests/oracle/lob.
- `LOAD FROM FILE` into a CLOB took the bytes of the file as AL16UTF16, pairs of bytes, big-endian: `AB`
  gave U+4142, `ABCD` U+4142 U+4344 and `HELLO` U+4845 U+4C4C, and a byte left over was dropped. The manual
  says that no character set conversion is made (13-14). Test: tests/oracle/lobload.

The sample programs of the Programmer's Guide 12.1 (in Japanese, the HTML in `reference/`) run with `run` against
Oracle Database Free in the test `samples_of_the_guide` of `apps/cobaltite-cli/tests/oracle.rs`, which
`tools/oracle-test.sh` runs. The test takes the programs from the guide, together with the tables DEPT and EMP
and their rows ("DEPT表およびEMP表のサンプル") and the packages of CALLDEMO.SQL and SAMPLE11.SQL. It makes them
again for the user SCOTT before each program; the samples log on as SCOTT/TIGER, which `tools/oracle-db.sh`
makes. It then compares what each program displays with `tests/oracle-samples/<name>.out`, typing
`<name>.in`. Without the guide it prints why and does nothing else.

- Run, doing what Oracle does with the rows of the guide: 1, 2, 3, 6, 7, 8, 9, 10, 11 and 14. Sample 2 stops
  with ORA-01405 at TURNER, whose COMM is NULL in the guide and which it fetches without an indicator.
- Run up to what is refused:
  - 4, up to the display of an image. A LONG RAW longer than the host variable without an indicator is an
    error on 4-20 of the guide and not on 5-5.
  - 12, refused at `GET DESCRIPTOR` of PRECISION, which no `SET DESCRIPTOR` gave.
- One correction of the text: the guide sets the first comment lines of 1 and 4 without the six columns of the
  sequence area, so `*` is in column 1; the test puts them in column 7, as in the other samples.
- Refused: ORACON, with ORATHRD2, THREAD-1 and THREAD-2 of chapter 12, as they need `START` of a thread of
  Micro Focus, which is refused. The runtime contexts which they use are done (unit 9;
  [handles and runtime contexts](#handles-and-runtime-contexts-of-procobol)).
- Not run: Sample Program 5, an Oracle Forms user exit (13-9 of the 8.0.5 guide, 12-9 of 8.1.5; later guides
  have no Sample Program 5), and Sample Program 13, of which the guide gives only "See SAMPLE13.PCO in the demo
  directory" (2.4.1.2 "Nested Program Example", 2-20 of 12.2), no text.

The interpreter and compiled programs need the cargo feature `oracle`, and Oracle Instant Client when they
run. `tools/oracle-test.sh` starts Oracle Database Free in a container and runs the programs of
`apps/cobaltite-cli/tests/oracle` with it, interpreted and compiled, and with their answers instead of it:
each does the same. A program without answers is of what only the database decides, and is refused without
it. With `COBALTITE_ORACLE_KEEP=1` the container stays for the next run. It also runs the cases of the
interpreter of PL/SQL with Oracle. `tools/oracle-db.sh` alone starts the database and keeps it (container
`cobaltite-oracle`): Oracle Database Free 23.26.4, by a fixed image, as the cases were measured with it. The
merge test runs `tools/oracle-test.sh` as well.

A database in JA16SJIS is a second container, for `tests/oracle_sjis.rs`: `COBALTITE_ORACLE_CHARSET=JA16SJIS
bash tools/oracle-db.sh` builds its image from oracle/docker-images the first time on a machine (some 30 to 40
minutes; the image of gvenzl has AL32UTF8 only) and keeps the container `cobaltite-oracle-ja16sjis` on port
1522, in `COBALTITE_ORACLE_JA16SJIS`. `tools/oracle-test.sh` starts it too with `COBALTITE_ORACLE_JA16SJIS=start`;
without that database those tests are skipped.

The tests of the database run at once, not one after another. Each program of `tests/oracle` makes and drops
its own tables (`CBL_...`), and the tests that run the programs do them on up to 16 threads, the programs
which share a table (`nothing` and `nothing-ansi`) one after the other. `with_the_database_and_with_the_answers`
and `in_java_with_the_database` run the same programs as user COBALTITE and wait for each other: that user
stays, as `loop` and `tables` print the name of its schema in an error of the database
(`COBALTITE.CBL_EMP_PK`).

Measured on the EC2 build machine, 2026-12-21:

- Before, a program at a time, 330 s: `in_java_with_the_database` 162 s,
  `with_the_database_and_with_the_answers` 131 s, `refused_with_the_database` 21 s, `samples_of_the_guide`
  9 s, `host_length_with_the_database` 2.5 s, the cases of `cobaltite-description` 2 s.
- Now, all at once: `apps/cobaltite-cli/tests/oracle` 24–30 s, the cases of `cobaltite-description` 1 s.

### Databases of COBOL

Which of these a program reaches is told by its precompiler, not by its dialect: see [precompilers.md](precompilers.md).

What COBOL programs commonly use for data, how they reach it, and its procedural language, if it has
one:

| Database | How COBOL reaches it | Procedural language |
|---|---|---|
| Oracle | Pro\*COBOL (`EXEC SQL`) | PL/SQL |
| Db2 for z/OS and Db2 LUW | SQL precompiler for COBOL | SQL PL |
| Informix | ESQL/COBOL | SPL |
| PostgreSQL | GnuCOBOL by OCESQL; ODBC or JDBC | PL/pgSQL (also other PL/\*) |
| MySQL, MariaDB | OCESQL; ODBC or JDBC | stored programs (SQL/PSM style) |
| SQL Server, Sybase | Micro Focus OpenESQL (ODBC), T-SQL dialect | T-SQL |
| SQLite | GnuCOBOL and others by an SQL interface or an extension | none of its own |
| IMS | DL/I calls of COBOL | none (DL/I, not SQL) |
| IDMS | DML of the IDMS COBOL dialect | none (its DML) |
| VSAM under CICS; Micro Focus, ACUCOBOL-GT Vision and RM/COBOL files | file I/O and runtime calls | none |
| Fujitsu NetCOBOL, Hitachi COBOL2002 | ODBC or JDBC to the databases above; Hitachi also HiRDB | of the database |

Cobaltite's interpreter of PL/SQL covers only Oracle's PL/SQL, the blocks of Pro\*COBOL. It does not
execute the procedural languages of the other databases: Db2 SQL PL and Informix and Teradata SPL
are their own languages; T-SQL through OpenESQL is the SQL of Micro Focus's OpenESQL (see
"OpenESQL" below); PostgreSQL PL/pgSQL and MySQL stored programs are not interpreted by Cobaltite;
and ISO/IEC 9075-4 (SQL/PSM), the standard's procedural language, is none of them as such.

For a general tool which reads, runs and tests COBOL programs from many places, the order of those
to support, by what COBOL programs use:

1. Oracle PL/SQL (Pro\*COBOL): the interpreter here, with procedures, functions, packages, cursors,
   collections and static SQL of blocks.
2. Db2 SQL PL (Db2 for z/OS and Db2 LUW): the first SQL database of mainframe COBOL; compound
   statements, handlers, cursors and dynamic SQL are close to PL/SQL, but the semantics, SQLCODE
   and SQLSTATE are Db2's, so it is an interpreter of its own, not one more mode of the PL/SQL
   interpreter.
3. Micro Focus OpenESQL, its options, and the T-SQL which SQL Server takes: this is the
   precompiler's SQL and statements (see "OpenESQL" below), not a procedural language; a T-SQL
   interpreter only for the procedures which COBOL calls (variables, IF and WHILE, TRY/CATCH,
   functions, temporary tables), as far as measurements ask for it.
4. Informix SPL (ESQL/COBOL): the stored procedures of Informix, kept in older financial systems.
5. PostgreSQL PL/pgSQL, then the stored programs of MySQL and MariaDB: rare in COBOL, mostly in
   migrations to open-source databases.
6. ISO/IEC 9075-4 (SQL/PSM): no database runs it as it is; it is the standard's reference only.
7. IMS DL/I, IDMS DML, and the files of VSAM and the vendors (Micro Focus, ACUCOBOL-GT Vision,
   RM/COBOL): not procedural languages; a general tool needs their calls, DML dialect and file
   semantics, which the sections of CICS and IMS and of the input describe.

The Pro\*COBOL frame (host variables, SQLCA, answers, embedded SQL) is shared; each procedural
language has its own crate, following the manual and the error codes of its database. Oracle
Database Free 23.26.4 is the database used here for checking; PostgreSQL and MySQL/MariaDB can be
run as open databases; Db2, SQL Server, Informix and the mainframe systems are followed by their
manuals, error codes and samples of real programs.

### The interpreter of PL/SQL

PL/SQL is Oracle's own name for its procedural SQL, not a generic term; `plsql = "interpreter"`
here is for Oracle's PL/SQL only. The SQL standard's procedural language is SQL/PSM (ISO/IEC
9075-4); other databases have their own names:

- PostgreSQL: PL/pgSQL (also PL/Python, PL/Perl, PL/Tcl and others, PL/*);
- SQL Server and Sybase: T-SQL, whose stored procedures are part of the language;
- Db2: SQL PL; MySQL and MariaDB: stored programs (stored routines), in SQL/PSM style;
- Informix: SPL (with SQL/PSM too); Teradata: SPL; SAP HANA: SQLScript; Snowflake: Snowflake
  Scripting; BigQuery: GoogleSQL scripting.

With `plsql = "interpreter"` Cobaltite's own interpreter (crates/cobaltite-plsql) executes the blocks of
PL/SQL instead of the database:

```toml
[database]
kind = "oracle:23"
plsql = "interpreter"
```

- Only then: without `[database]`, or with another `plsql`, a block goes where any statement goes (to the database with `connect`, to the answers without).
- With `connect` the other statements go to the database; without it the answers of the file have them.
- The interpreter is of the version of `kind`, not of the release of Pro\*COBOL. It is for 19, 21, 23 and
  26: the texts of 19 and 21 are those of their error help pages and of Database Error Messages of each, and
  those of 23 and 26 are measured on Oracle AI Database 26ai Free (23.26.4)
  ([evidence.md](evidence.md#plsql-versions)). `kind` without a version, or with another one, is refused with
  the versions it is for. For 19, the extended iterators of `FOR` and `OTHERS` of a qualified expression,
  which came with 21c, are refused.
- Static SQL in a block goes the same way, to the database or to the answers (below).
- Stored procedures, functions and packages (CREATE [OR REPLACE] PROCEDURE, FUNCTION, PACKAGE and
  PACKAGE BODY, and DROP, of Pro\*COBOL 6-16) are kept in the session of the connection: the blocks
  call them, and CALL of SQL runs one; their statements of SQL go as a block's do. Overloads are
  resolved by the types of the arguments ([evidence.md](evidence.md#plsql-stored),
  [evidence.md](evidence.md#plsql-overloads)). NOCOPY, AUTHID and clauses of CREATE other than OR
  REPLACE and EDITIONABLE are refused.
- DBMS_LOB works on the internal LOBs of a block, without the database or answers: CLOB, BLOB and NCLOB variables, temporary LOBs (CREATETEMPORARY and FREETEMPORARY), assignment of text to CLOB or NCLOB, and OPEN, CLOSE, ISOPEN, GETLENGTH, READ, WRITE, WRITEAPPEND, APPEND, ERASE, TRIM, SUBSTR, INSTR, COPY and COMPARE ([evidence.md](evidence.md#plsql-dbms-lob)). A locator of a LOB as a bind variable of a block is refused, as the LOB is of the description or of the database.
- Time zones: TIMESTAMP WITH TIME ZONE and TIMESTAMP WITH LOCAL TIME ZONE variables and literals with an offset, SESSIONTIMEZONE, DBTIMEZONE, CURRENT_TIMESTAMP, LOCALTIMESTAMP, SYSTIMESTAMP, FROM_TZ, SYS_EXTRACT_UTC, TZ_OFFSET, AT TIME ZONE and AT LOCAL, and EXTRACT of TIMEZONE_HOUR, TIMEZONE_MINUTE, TIMEZONE_REGION and TIMEZONE_ABBR ([evidence.md](evidence.md#plsql-time-zones)). A block reads the session's and the database's time zones from the database when its text has a word of time zones; without a database they are `+00:00`. A time zone region (Europe/Paris, US/Eastern) is refused where its offset is needed, as it needs the time zone file of the database.
- What it does not do yet, and what the manual does not tell, is refused with `not supported yet`; nothing
  is guessed ([evidence.md](evidence.md#plsql-number-arithmetic)).
- A message of an error is that of the release of `kind`: those of 19 and 21 without the `Help:` line, and
  those of 23 and 26 with it ([evidence.md](evidence.md#plsql-versions)).
- Tests: `blocks_of_pl_sql_by_the_interpreter` (crates/cobaltite-interp/tests/sql), and
  apps/cobaltite-cli/tests/oracle/plsql, with answers and the interpreter, and with the database.

Static SQL in a block (SELECT INTO also with a WITH clause, INSERT, UPDATE, DELETE, MERGE, COMMIT,
ROLLBACK, SAVEPOINT, LOCK TABLE, SET TRANSACTION) goes, with `connect`, to the database. Without it,
it goes to the answers of the description of the input; a statement without an answer is refused.

- With a database, the database parses each statement when the block is compiled, as Oracle does: a
  name of PL/SQL in it which is no column becomes a bind variable (LR 23, Appendix B); errors of the
  compilation of SQL, such as ORA-00904, ORA-00942 and ORA-00932 and the syntax errors ORA-00936,
  ORA-00907, ORA-00923, ORA-03047 and ORA-03049, are given with Oracle's line, column and message;
  ORA-00979 and ORA-00937 are raised at execution, as Oracle raises them. Other errors of the
  compilation, which no page explains, are refused
  ([evidence.md](evidence.md#plsql-static-sql)).
- With answers, an answer is found by the text of the statement as the block has it, with the names
  of the host variables, and by `with`. A query gets `rows`; INSERT, UPDATE, DELETE and MERGE need
  `row-count`; INSERT, UPDATE and DELETE with RETURNING INTO get `rows`, the values which it
  returns, and `row-count`; an error is `sqlcode` with `message`, which SQLERRM gives. A variable of
  PL/SQL in the statement is a bind variable of it, by its name in `with` (a table column of the
  same name is in the text of the answer):

  ```toml
  [[sql]]
  statement = "SELECT S INTO :NAME FROM T WHERE K = :N"
  with = { N = 2 }
  rows = [["two"]]
  ```

- An answer with `columns` (as for `DESCRIBE OUTPUT`, below) also tells the columns of a query of SQL without a database: a `%ROWTYPE` of a table (`SELECT * FROM T`), of an explicit cursor and the implicit record of a cursor FOR loop take their fields from it. Without such an answer a `%ROWTYPE` is refused with the reason.

- SELECT INTO raises NO_DATA_FOUND without a row and TOO_MANY_ROWS with more than one, after the
  first row went into its targets; SQL%ROWCOUNT, SQL%FOUND, SQL%NOTFOUND and SQL%ISOPEN are as
  Oracle gives them. Columns and targets of different counts are ORA-00947 or ORA-00913 at the
  token after the targets (FROM, WHERE or the semicolon).
- SELECT INTO with a WITH clause is a query, and a variable of PL/SQL in the WITH clause is a bind
  variable as elsewhere. LOCK TABLE and SET TRANSACTION change no rows: SQL%ROWCOUNT is 0 and
  SQL%FOUND FALSE, and with answers neither needs `row-count`. The database parses both when the
  block is compiled, and raises ORA-01453 for a SET TRANSACTION which is not first in its transaction
  ([evidence.md](evidence.md#plsql-static-sql)).
- BULK COLLECT INTO a collection (LR 23, ch. 13, "BULK COLLECT Clause"): the query gives all its
  rows, which replace the elements of each collection (an associative array loses the indexes it
  had; a null nested table or varray is initialized). With no row no exception is raised: the
  collection is empty and not found. SQL%ROWCOUNT is the number of rows. The columns are converted
  to the element type as an assignment converts them (a number into a VARCHAR2, a text which is a
  number into a NUMBER). A host table `:T` whole is the target as any collection. An associative
  array indexed by VARCHAR2 is PLS-00657 at the target, with ORA-03056 and Statement ignored; a
  target which is no collection is refused ([evidence.md](evidence.md#plsql-static-sql)).
- RETURNING ... INTO of INSERT, UPDATE and DELETE (LR 23, ch. 14, "RETURNING INTO Clause"): the
  values go into variables, a record, or host variables, converted as an assignment converts them.
  With no row the targets keep their values and SQL%ROWCOUNT is 0. More than one row is
  TOO_MANY_ROWS (ORA-01422 with "DML Returning: Too many rows"): the first row goes into the
  targets, the statement's changes are undone as a failing statement of PL/SQL is, and SQL%ROWCOUNT
  is 2 for UPDATE and DELETE (also of three rows), 0 for MERGE (dynamic MERGE; a static MERGE with
  RETURNING INTO is refused).
  The database gets `RETURNING expr INTO :placeholders` and gives the values back. An undeclared
  target is PLS-00201 and a constant PLS-00403, each with ORA-03057 at the target; too few or too
  many targets for the expressions of RETURNING is ORA-00947 or ORA-00913 at the semicolon after the
  statement, and the same for the fields of a record. A record among more than one target (also a
  collection of records in BULK COLLECT INTO) is PLS-00494 at the DML statement with ORA-03057 at
  the first target, before the count of the values; a wrong target before the record gives only its
  own errors. Targets of types other than numbers, texts and dates are refused
  ([evidence.md](evidence.md#plsql-static-sql)).
- RETURNING ... BULK COLLECT INTO collections (LR 23, ch. 13, "BULK COLLECT Clause"; ch. 14,
  "RETURNING INTO Clause"), in static DML, in FORALL and in `EXECUTE IMMEDIATE ... RETURNING BULK
  COLLECT INTO`. The rules:
  - Each collection gets the values of every row, converted to its element type, and is replaced
    whole. More than one row is no error. With no row the collection is empty and SQL%ROWCOUNT is 0.
  - In FORALL the rows of all the iterations go in together. When an iteration fails, the rows of
    the iterations before it still go in.
  - Element types: numbers, texts, DATE, RAW and BOOLEAN.
  - More rows than a varray's LIMIT is ORA-22165. The varray keeps the elements which fit, and the
    statement (in FORALL, that iteration) is undone, while SQL%ROWCOUNT still counts its rows.
  - At compile time: a scalar or record target is PLS-00497; an associative array indexed by
    VARCHAR2 is PLS-00657; an undeclared target is PLS-00201; a constant is PLS-00308 with
    PLS-00403. In static DML each comes with ORA-03057.
  - Too few or too many targets is ORA-00947 or ORA-00913 at the semicolon.
  - Details: [evidence.md](evidence.md#plsql-static-sql).
- FORALL (LR 23, ch. 13, "FORALL Statement"): INSERT, UPDATE, DELETE or MERGE runs for each
  index; the iteration variable may appear in the DML statement only as the subscript of a
  collection, `a(i)`, or a field of its record element, `a(i).f`, which is bound as an array
  (elsewhere it is PLS-00430 at it and PLS-00435 at the statement; none is PLS-00435 alone). The
  bounds are `low .. high`, `INDICES OF` a collection [BETWEEN], or `VALUES OF` a collection of
  PLS_INTEGER. SQL%ROWCOUNT is the rows of all the
  iterations; an error stops it, keeping the rows of the iterations before and not running those
  after. SQL%BULK_ROWCOUNT(i) gives the rows of the iteration with index i of the last FORALL
  (ORA-06532 outside its bounds, ORA-06531 before any FORALL).
  - `SAVE EXCEPTIONS` saves the error of each iteration and goes on; if there was one, after the
    iterations ORA-24381 "error(s) in array DML" is raised. SQL%BULK_EXCEPTIONS.COUNT is their
    number; SQL%BULK_EXCEPTIONS(i).ERROR_INDEX is the iteration counted from 1, also for INDICES
    OF, and `.ERROR_CODE` its positive ORA code. A NULL index is ORA-06502, an index outside 1 to
    COUNT ORA-06532, and before any FORALL both are ORA-06531.
  - A range whose lower bound is above its upper bound does nothing at all: SQL%ROWCOUNT,
    SQL%BULK_ROWCOUNT and SQL%BULK_EXCEPTIONS stay as they were. `VALUES OF` an empty collection
    runs no iteration: SQL%ROWCOUNT is 0, SQL%FOUND FALSE, and SQL%BULK_ROWCOUNT and
    SQL%BULK_EXCEPTIONS are empty.
  - INDICES OF and VALUES OF (LR 23, ch. 14, "FORALL Statement", 14-106 and 14-107): each error
    is followed by `PL/SQL: Statement ignored` at the keyword INDICES or VALUES, and the DML
    statement is not checked. A name which is not declared is PLS-00201 at it; a variable which
    is no collection, or an associative array indexed by VARCHAR2, is PLS-00668 at it. VALUES OF
    also takes no varray of any element: PLS-00707 at VARRAY of its type; and no collection whose
    element is other than PLS_INTEGER, BINARY_INTEGER or one of their subtypes: PLS-00667 at
    TABLE of its type.
  - An element which the collection does not have, of any kind (no key, a deleted element, past
    the end, index 0 of a varray, a collection not initialized), is ORA-22160 "element at index
    [i] does not exist" at its iteration: SQL%ROWCOUNT is the rows of the iterations before it.
    A NULL value of `VALUES OF` is ORA-22160 "element at index [null] does not exist" at its
    iteration in the same way; `SAVE EXCEPTIONS` saves both as any other error.
  - RETURNING INTO scalars or a record in FORALL: the first iteration may give back one row, the
    later ones none. A later iteration with a row (also when the first had none) is TOO_MANY_ROWS:
    its changes are undone and the targets keep what the first iteration gave. SQL%ROWCOUNT then
    adds 1 for UPDATE and DELETE and 0 for INSERT and MERGE. With SAVE EXCEPTIONS each such
    iteration is saved with code 1422.
  - After an error which stops a FORALL, SQL%BULK_ROWCOUNT is 0 for that iteration and the ones
    after it ([evidence.md](evidence.md#plsql-static-sql)).
- WHERE CURRENT OF in UPDATE and DELETE (LR 23, ch. 14, "UPDATE Statement Extensions", "DELETE
  Statement Extension"; ch. 7, 7-53, "SELECT FOR UPDATE and FOR UPDATE Cursors"): the cursor must
  be an explicit cursor declared with FOR UPDATE, and the statement changes the row which its last
  FETCH got, also again without another FETCH and after COMMIT or ROLLBACK. Before a FETCH, or
  after one which got no row, that is ORA-01410; of a cursor which is not open or which was closed,
  ORA-01001. A cursor without FOR UPDATE is PLS-00404, an undeclared one PLS-00201 and a cursor
  variable PLS-00413, each at its name with ORA-03058 and SQL Statement ignored. With a database
  the cursor query selects ROWID as an extra column and the statement has `ROWID = :placeholder`;
  with answers the cursor query gives its columns and the answer of UPDATE or DELETE has the
  statement as written. Stored subprograms take the same way ([evidence.md](evidence.md#plsql-static-sql)).
- Static SQL takes variables and columns of DATE, TIMESTAMP, RAW, ROWID and BOOLEAN (LR 23,
  ch. 4): SELECT INTO, BULK COLLECT and RETURNING INTO put them into variables of those types (a
  DATE or TIMESTAMP from the default formats of the database; RAW as hexadecimal characters, with
  ORA-06502 "raw variable length too long" beyond 2n; ROWID as its characters; BOOLEAN), and
  variables of RAW, DATE and BOOLEAN are bound as those types in the SQL. With answers the values
  are texts which fit the same way, and stored subprograms go the same way
  ([evidence.md](evidence.md#plsql-static-sql)).
- A text bind variable of a block takes 8191 characters (32764 bytes): LENGTH(:1) of them is
  8191, SELECT INTO a column or ROWID writes into it, WHERE ROWID = :1 is ORA-01410, WHERE
  DUMMY = :1 is ORA-01722, and a date text padded with spaces to 8191 characters into a DATE
  variable equals that date ([evidence.md](evidence.md#plsql-static-sql)).
- NCHAR and NVARCHAR2 variables (national character set AL16UTF16, sizes in characters) and, in
  expressions, SOUNDEX, COMPOSE, DECOMPOSE, NCHR and CAST (SQL Language Reference 23, ch. 7,
  Table 7-1 on p. 61). A CAST is `CAST(expr AS type)` with no length, precision or scale in
  PL/SQL; the conversions it takes, the character sets of its results and the errors are in
  [evidence.md](evidence.md#plsql-national-functions).
- NLS_UPPER, NLS_LOWER, NLS_INITCAP, NLSSORT (BINARY and BINARY_CI), NLS_CHARSET_NAME,
  NLS_CHARSET_ID, NLS_CHARSET_DECL_LEN and EXTRACT of datetimes and intervals (SQL Language
  Reference 23, ch. 7); an NLS_SORT which Oracle does not have is ORA-06502, and a linguistic
  sort of NLSSORT is refused ([evidence.md](evidence.md#plsql-nls-functions)).
- Characters other than ASCII in the functions: UPPER, LOWER and INITCAP use the case tables of
  Oracle (by code point, for AL32UTF8 and AL16UTF16; the database character set keeps a case which
  would make the character longer), ASCII gives the bytes or the UTF-16 units, CHR above 127 the
  bytes of the number in AL32UTF8 (ORA-29275 when they end in the middle of a character),
  SUBSTRB which cuts a character spaces its bytes (and in NCHAR or NVARCHAR2 takes whole UTF-16
  units), NEXT_DAY reads the day in LOWER's case, and a format of ROUND or TRUNC of a date with a
  character other than ASCII is ORA-01821 ([evidence.md](evidence.md#plsql-other-characters)).
- Static SQL takes columns and variables of INTERVAL YEAR TO MONTH and DAY TO SECOND, NCHAR and
  NVARCHAR2, UROWID, CLOB and NCLOB, and in a statement a field `r.f` of a record or an element
  `c(i)` of a collection ([evidence.md](evidence.md#plsql-static-sql),
  `tests/cases/static_types.toml`):
  - INTERVAL columns go into INTERVAL variables, %ROWTYPE fields and collection elements by
    SELECT INTO, BULK COLLECT and FETCH, and an INTERVAL variable in WHERE is bound as its text;
    an INTERVAL column into a VARCHAR2 is its default format (`+01-02`,
    `+03 04:05:06.700000`). A %ROWTYPE field has the precision of its column, and a value too
    wide for it is ORA-01873.
  - A %ROWTYPE field of an NCHAR or NVARCHAR2 column is NCHAR or NVARCHAR2, with the size in
    characters; such fields are compatible with each other and not with CHAR or VARCHAR2 fields
    (PLS-00382).
  - SELECT INTO a text variable gets a UROWID, CLOB or NCLOB column, converted as Oracle does
    (a UROWID is its rowid characters, a CLOB or NCLOB its text). A text too short for a UROWID,
    CLOB or NCLOB column is ORA-06502 without its detail, unlike one too short for a text or
    ROWID column.
  - A whole record or an associative array in a statement of SQL is PLS-00382 at its name, a
    nested table or varray of the block PLS-00642 at its name, each with no SQL Statement
    ignored; the compilation goes on.
- ROWID is a type of its own: a ROWID and a VARCHAR2 go into each other, a ROWID and a RAW do not
  (PLS-00382 in an assignment). SELECT INTO a record or variable of a column which does not fit
  (a ROWID into a RAW, a RAW or NUMBER into a ROWID, a DATE into a NUMBER) is ORA-00932 at the
  column; a DATE column goes into a TIMESTAMP field at midnight (measured on Oracle Free 23.26.4;
  [evidence.md](evidence.md#plsql-records)).
- Refused still: columns or variables of other types than numbers, texts, DATE, TIMESTAMP, RAW,
  ROWID, BOOLEAN, INTERVAL YEAR TO MONTH, INTERVAL DAY TO SECOND, UROWID, CLOB and NCLOB;
  columns of other types than numbers, texts, DATE, TIMESTAMP, RAW, ROWID, BOOLEAN, NCHAR,
  NVARCHAR2 and INTERVALs into records; a number or a text into a BOOLEAN field; BLOB columns
  (measured: into a RAW they give their bytes, and into a VARCHAR2 their bytes as characters); a
  UROWID variable (measured: it takes only a valid rowid, ORA-01410 otherwise); and errors of the
  compilation other than ORA-00904, ORA-00932, PLS-00382, PLS-00642 and the counts of targets.

Cursors and dynamic SQL are in the interpreter (LR 23, ch. 7 "PL/SQL Cursors", ch. 8 "PL/SQL
Dynamic SQL", ch. 13 "BULK COLLECT Clause", ch. 14 "Explicit Cursor Declaration and Definition",
"OPEN Statement", "OPEN FOR Statement", "FETCH Statement", "CLOSE Statement", "Named Cursor
Attribute", "EXECUTE IMMEDIATE Statement", "Cursor FOR LOOP Statement"):

- Explicit cursors: DECLARE with parameters and defaults, OPEN (positional and named arguments),
  FETCH (also `FETCH c BULK COLLECT INTO collections [LIMIT n]`), CLOSE, `%ISOPEN`, `%FOUND`,
  `%NOTFOUND` and `%ROWCOUNT`, and `FOR r IN c` loops. A cursor FOR loop over a query in
  parentheses, `FOR r IN (SELECT ...)`, or over a cursor, describes its columns for the implicit
  record.
- Cursor variables: weak `REF CURSOR` types, `SYS_REFCURSOR`, and strong `REF CURSOR RETURN
  rowtype`; `OPEN cv FOR` a static query or a dynamic string `[USING ...]`, the same attributes,
  assignment (the cursor is shared) and reopening. For a strong cursor, a static `OPEN FOR` query
  must match the count and assignability of the RETURN record fields (PLS-00382), and a dynamic
  `OPEN FOR` is PLS-00455; a RETURN type which is not a record or not declared is PLS-00362 or
  PLS-00201. A weak cursor variable fits any cursor type, a strong one only its own type
  (PLS-00382 in an assignment, PLS-00306 as a parameter, PLS-00382 in a RETURN). A FOR loop over
  a cursor variable uses the strong cursor's row type, or an explicit iterand type (record or
  scalar); a weak cursor variable without a type is PLS-00859, the cursor variable stays open
  after the loop, and ROWTYPE_MISMATCH (ORA-06504) is not caught by an exception handler
  (measured).
- BULK COLLECT: `FETCH` into collections fills each with the column values and replaces its
  elements, with `LIMIT n` (a number greater than zero; PLS-00438 for an invalid LIMIT, PLS-00439
  without BULK, runtime ORA-06502 for 0 or a negative number and ORA-06500 for a NULL variable);
  `%ROWCOUNT` counts the rows fetched and `%FOUND` is true when LIMIT rows were fetched and false
  when the cursor ended first or LIMIT was absent. A scalar target is PLS-00497 and an
  associative array by VARCHAR2 key is PLS-00657. `EXECUTE IMMEDIATE ... BULK COLLECT INTO`
  works as well; `OPEN FOR` a static query with BULK COLLECT or INTO is refused because Oracle
  rejects it as SQL syntax (ORA-03049).
- BULK COLLECT into a collection of records: `SELECT ... BULK COLLECT INTO`, `FETCH ... BULK
  COLLECT INTO ... [LIMIT n]` and `EXECUTE IMMEDIATE ... BULK COLLECT INTO ... [USING ...]` make
  each row one record of the collection, its fields by position.
  - Errors of the compilation: fewer or more columns than fields is ORA-00913 or ORA-00947 (SELECT)
    or PLS-00394 (FETCH of an explicit cursor or strong cursor variable); a collection of records
    with another target is PLS-00494 (SELECT) or PLS-00597 (FETCH, EXECUTE IMMEDIATE); FETCH of
    an explicit cursor whose column types do not fit is PLS-00386.
  - Errors when it runs: a weak cursor variable opened FOR a string, or EXECUTE IMMEDIATE, with
    fewer columns is ORA-01007, with more ORA-00932; more rows than a varray's limit is ORA-22165;
    a value too long is ORA-06502 "Bulk Bind: Truncated Bind", a number beyond its precision
    ORA-06502 "Bulk bind: Error in define".
  - Refused: a field which is a record or a collection, a conversion to or from BOOLEAN, and a
    value which does not convert ([evidence.md](evidence.md#plsql-cursors),
    `tests/cases/bulk_records.toml`).
- Dynamic SQL: `EXECUTE IMMEDIATE` with `INTO`, `USING [IN | OUT | IN OUT]`, `RETURNING INTO`,
  `BULK COLLECT INTO`, and a dynamic PL/SQL block; `OPEN cv FOR` a dynamic string; a `SELECT`
  with no `INTO` never runs. Repeated placeholder names are separate binds in a SQL statement and
  one bind in a PL/SQL block. Missing or extra arguments are ORA-01008 and ORA-01006; an IN bind
  at an OUT position or an OUT bind at an IN position is ORA-06536 or ORA-06537; OUT and IN OUT
  with `INTO` or with `OPEN FOR` a string are PLS-00254. A dynamic DML with `RETURNING INTO` more
  than one row leaves the first row in its target and raises TOO_MANY_ROWS, whose caught SQLERRM
  is that of DML Returning; SQL%ROWCOUNT is 2 for UPDATE and DELETE and 0 for MERGE.
- With a database, cursors use real database cursors through `Sql::open`, `fetch`, `close`,
  `describe` and `execute_returning`; without one, the answers of the description give the rows
  of a query, and a dynamic statement is matched by its text and placeholders.
- Refused still: `OPEN FOR` a static query with `USING`, BULK COLLECT or INTO (Oracle rejects them as ORA-03049), and other cursor expression forms.
- Tests: `crates/cobaltite-plsql/tests/cases/cursors.toml`, checked against Oracle Database Free
  23.26.4, and `cursors_and_dynamic_sql_by_the_interpreter` (crates/cobaltite-interp/tests/sql).

Records and %ROWTYPE (LR 23, ch. 5, "Using %ROWTYPE"; ch. 6, "PL/SQL Collections and Records";
ch. 14, "%ROWTYPE Attribute", "Record Variable Declaration"): a RECORD type and collections are
those of ch. 6; `T%ROWTYPE` of a table or view, `c%ROWTYPE` of an explicit cursor and `v%ROWTYPE` of
a strong REF CURSOR are records whose fields have the names and types of the columns (NUMBER,
VARCHAR2, CHAR, DATE, TIMESTAMP, RAW, ROWID and BOOLEAN; NCHAR and NVARCHAR2, with the size in
characters; INTERVAL YEAR TO MONTH and INTERVAL DAY TO SECOND, with the precision of years or days
and fractional seconds); a weak REF CURSOR or SYS_REFCURSOR has no row type (PLS-00320 at the
variable, which ends the compilation). Without a database the columns of `SELECT * FROM T` and of a
cursor's query come from an answer with `columns` (above); without one, %ROWTYPE is refused with
the reason. Two %ROWTYPE records, and a cursor FOR loop's record, are compatible when their fields
have the same kinds in the same order, also with a RECORD type of the same kinds (NCHAR and
NVARCHAR2 are kinds of their own, compatible with each other and not with CHAR or VARCHAR2); two
TYPE RECORD types are not. SELECT INTO, RETURNING INTO, FETCH INTO and EXECUTE IMMEDIATE INTO put a row into a
record's fields by position, converted as an assignment converts them: fewer columns than fields is
ORA-00913 at the token after the INTO list, more is ORA-00947; a record with another target is
PLS-00494 with ORA-03056 (SELECT INTO) or PLS-00597 (FETCH); an explicit cursor or strong cursor
variable with other columns is PLS-00394. An unknown table is PLS-00201 at its name
([evidence.md](evidence.md#plsql-records), `tests/cases/rowtype.toml`).

RAW values in a block (SQL Language Reference 23, HEXTORAW and RAWTOHEX; PTR 23, chapter UTL_RAW):

- HEXTORAW and RAWTOHEX in expressions, and the functions of UTL_RAW (also SYS.UTL_RAW) with their
  constants BIG_ENDIAN, LITTLE_ENDIAN and MACHINE_ENDIAN: the bit, byte, compare, concatenation,
  translation, copy, overlay and range functions, the casts to and from texts, BINARY_INTEGER, NUMBER,
  BINARY_FLOAT and BINARY_DOUBLE, and CONVERT between AL32UTF8, UTF8, WE8ISO8859P1 and US7ASCII.
  Errors inside the package carry the line of SYS.UTL_RAW which Oracle gives
  ([evidence.md](evidence.md#plsql-utl-raw)).
- Refused: bytes which are not valid UTF-8 (CAST_TO_VARCHAR2) or AL16UTF16 (CAST_TO_NVARCHAR2), NaN
  and infinity, and other character sets.
- Tests: crates/cobaltite-plsql/tests/cases/utl_raw.toml, checked against Oracle Database Free 23.26.4.

BINARY_FLOAT and BINARY_DOUBLE in a block (LR 23, ch. 3; SQL Language Reference 23, ch. 2 and 7):

- The types, SIMPLE_FLOAT and SIMPLE_DOUBLE, the literals `1.5f` and `2d`, and the constants such as BINARY_FLOAT_NAN and BINARY_DOUBLE_INFINITY.
- IEEE arithmetic and comparisons with NaN and the infinities, IS [NOT] NAN and IS [NOT] INFINITE.
- Conversions to and from NUMBER, PLS_INTEGER and text in Oracle's text form (`1.5E+000`), TO_BINARY_FLOAT, TO_BINARY_DOUBLE, NANVL, TO_CHAR and TO_NUMBER, and a DATE plus a number of days.
- Their variables and columns in static SQL.
- Refused: an infinity or a value of 1.0E+126 or more into a NUMBER (Oracle makes a NUMBER which it shows as `~`), the other SQL functions of these types, CAST, and BULK COLLECT of their columns ([evidence.md](evidence.md#plsql-binary-float)).
- Tests: crates/cobaltite-plsql/tests/cases/binary_float.toml, checked against Oracle Database Free 23.26.4.

The session functions USER, UID, SYS_CONTEXT and SYS_GUID (SQL Language Reference 23, chapter 7)
take their values from the database with `connect`, and from `[database.session]` without it:

```toml
[database]
kind = "oracle:23"
plsql = "interpreter"

[database.session]
user = "COBALTITE"        # USER, and SYS_CONTEXT('USERENV', 'SESSION_USER')
uid = 136                 # UID, and SYS_CONTEXT('USERENV', 'SESSION_USERID')

[database.session.userenv]
CURRENT_SCHEMA = "APP"    # SYS_CONTEXT('USERENV', 'CURRENT_SCHEMA')
PROXY_USER = false        # false is NULL
```

- `user` is a text and `uid` an integer of 32 bits. `userenv` has a text, or `false` for NULL, for each
  parameter of USERENV which the program asks; the name is in upper or lower case, once.
- A name of `userenv` which is not a parameter of USERENV (SQL Language Reference 23, SYS_CONTEXT,
  Table 18, as Oracle Database Free 23.26.4 takes it) is an error when the file is read: that call
  raises ORA-02003.
- Only two values come from others, as the manual says they are the same: SESSION_USER is `user` and
  SESSION_USERID is the digits of `uid` ("the session user (the user who logged on)" of Table 18,
  whom USER and UID name), unless `userenv` gives them.
- Refused without a database, with the reason: SYS_GUID (only the database makes one), another
  namespace than USERENV, and a value which the file does not give.
- `[database.session]` with `connect` is an error when the file is read (the database answers then),
  and so is it without `plsql = "interpreter"`.
- What the interpreter does itself, with the database or without: ORA-02003 for a parameter which is
  not one, the conversion of the length (ORA-01722 with Oracle's details), NULL for a NULL argument or
  a length outside 1 to 4096, the bytes which a length keeps, and the errors of the compilation
  (PLS-00306, PLS-00221, PLS-00321, PLS-00382) ([evidence.md](evidence.md#plsql-session-functions)).
- The Java runtime reads `[database.session]` with the same keys and refuses the same with the same
  messages; it has no interpreter of PL/SQL yet (todo.md, item 39).
- Tests: crates/cobaltite-plsql/tests/cases/session.toml, checked against Oracle Database Free 23.26.4
  (its `database = true` cases run the interpreter with the database); `session_functions_by_the_interpreter`
  (crates/cobaltite-interp/tests/sql); `session_values_of_the_description` (crates/cobaltite-description);
  `database_and_its_session_read_the_same_in_rust_and_java` (crates/cobaltite-java/tests/descriptions.rs).

Host tables in a block (Pro\*COBOL Programmer's Guide 10.2, 6-10 to 6-13) are PL/SQL tables of
`INDEX BY BINARY_INTEGER`: the elements 1 to n of a host table are those of its PL/SQL table, and
the block gives back as many elements as the PL/SQL table has after it.

- The block reads and writes `:T(i)` as an element, also in a statement of SQL of the block (as a
  value, or as the target of `SELECT ... INTO`); `:T` alone is the whole table (Pro\*COBOL binds
  it to the table of a subprogram). The interpreter takes `:T(i)` in a block and in the statements
  of the grammar of a block (SQL.kg: `plsqlHostParameter`, and the INTO targets of `comparand` and
  of SELECT).
- The elements are those which the database binds (Pro\*COBOL Programmer's Guide 10.2, 6-11, Table
  6-1): NUMBER for a numeric host table, CHAR(2000) for a PIC X one (CHARF) and VARCHAR2(8000) for
  PICX=VARCHAR2 or EXEC SQL VAR VARCHAR2.
  - A CHAR element keeps the length of the value which OCI gave it, and of a copy from another
    element of the same table; an assignment of any other value pads it to 2000 characters
    (measured: LENGTH(:T(3)) of "C" is 1; :T(2) := 'ZZ' gives 2000 characters).
  - Reading an element outside 1 to n is NO_DATA_FOUND. Writing one is ORA-06513 when the block
    gives the tables back, and no bind variable is given back then (measured).
  - The database path (OCI) also gives ORA-01405 when an element after the first is padded to 2000
    characters and the first is not, which no page tells; the interpreter keeps the semantics of
    PL/SQL there ([evidence.md](evidence.md#plsql-host-tables), open in todo.md item 40).
- Statements outside the blocks which have host tables (SELECT INTO, FETCH, INSERT, UPDATE, DELETE,
  MERGE) go where they went before: to the database with `connect`, to the answers of the
  description of the input without it. With `connect` the interpreter executes the blocks, and
  those statements the database.
- Tests: `host_tables_in_blocks_by_the_interpreter` (crates/cobaltite-interp/tests/sql),
  `host_tables_in_blocks` (crates/cobaltite-parser/tests/plsql.rs, the grammar), and
  apps/cobaltite-cli/tests/oracle/hosttab, with the answers, the database, and the interpreter
  beside the database.

The cases of the interpreter, which Oracle Database runs as well, are in
`crates/cobaltite-plsql/tests/cases/*.toml`; a second implementation can run them too. Each `[[case]]` has:

| key | meaning |
|---|---|
| `name`, `manual` | what it shows, and the release and page of the manual |
| `block` | the text of the block, with bind variables `:1`, `:2` ... in the order of their first places |
| `binds` | one for each bind variable, in that order: `type = "number"`, `"text"`, `"date"` (`YYYY-MM-DD HH:MI:SS`), `"boolean"` (`TRUE`, `FALSE`) or `"raw"` (hexadecimal characters), `value` as text, left out for NULL |
| `gives` | what the bind variables are after the block: `{ value = "..." }`, `{}` for NULL |
| `error`, `message` | the ORA code, and the lines of its message; a line ending in `...` is the beginning of a line, and a last line `...` stands for any lines after |
| `refused` | a part of the `not supported yet` message; Oracle Database does not run the case |
| `oracle = false` | a case which the manual decides and Oracle Database Free 23.26.4 does otherwise; Oracle Database does not run it |
| `database = true` | a case whose SQL needs a database: the interpreter runs it with Oracle Database, and the statements `setup` and `cleanup` at the top of the file make and drop its tables |

### The interpreter of T-SQL

Researched, not planned now: the user shelved the implementation on 2026-12-22, and the design below is kept for when it is taken up. It is an interpreter of T-SQL for the stored procedures of SQL Server which an OpenESQL program calls with `CALL` or `EXECSP` (iaq1742951816041, gmc1742952483983). It would follow the model of the PL/SQL interpreter, in a crate of its own. Research, scope, versions, tests and refusals: [evidence.md](evidence.md#tsql).

- `[database] tsql = "database" | "interpreter" | "mock"` (proposed name), as `plsql` is for Pro\*COBOL. `"interpreter"` needs `kind = "sqlserver:2017"`, `"sqlserver:2019"`, `"sqlserver:2022"` or `"sqlserver:2025"`. These are the versions of the Transact-SQL reference on Microsoft Learn and the versions OpenESQL of Visual COBOL 12.0 was tested with (txg1742951277566).
- The interpreter runs the body of the procedure: variables, IF and WHILE, RETURN, EXECUTE of other procedures, TRY...CATCH, RAISERROR, THROW and PRINT, the built-in functions of its version. The statements of SQL in the body, temporary tables included, go to the database with `connect` and to the answers without it. There is no SQL engine of our own.
- The procedure gives the program the return status (`:R = CALL`), output parameters, result sets (a cursor of the CALL, `GET NEXT RESULT SET`) and messages. They follow SQL Server's rules: PRINT is SQLSTATE 01000, RAISERROR of severity 11 or more is 42000 (SQLCODE 1 and -10000 by OpenESQL's rule, fne1742952527671). These SQLSTATEs come from pages of SQL Server Native Client for 2017 and 2019; for 2022 and 2025 they are an inference.
- Refused from the start: RETURN of NULL (no page gives the SQLSTATE of its warning), cursor output parameters, the output host variables of a procedure called as a cursor, the SQLSTATE of THROW and of errors that the interpreter raises itself, and comparing texts without a database except in a binary collation.

### OpenESQL

With `sql = "openesql"` (`--sql openesql`) the statements of OpenESQL, the precompiler of Micro Focus, are executed as well. So they are with the directive `SQL` in the source, as `DBMAN=ODBC` is its default (HRDBRHSQLO0H of Visual COBOL 11.0); the built-in `SQLCA` still needs `sql = "openesql"`.

#### Options which change what statements give

- `CHECKSINGLETON`, `NOCHECKSINGLETON` and `ANSI92ENTRY` (below).
- `CLOSE_ON_COMMIT=NO` and `CLOSE_ON_ROLLBACK=NO` keep the cursors open after `COMMIT` and `ROLLBACK` (GUID-A6D23CA1, GUID-773F494B), but `ANSI92ENTRY` closes those which are not `WITH HOLD` (HRDBRHSQLO05).
- `OPEN` of a cursor which is open closes it and opens it again, and with `CHECKDUPCURSOR` gives -19516 and `24000` without asking the description, but with `ANSI92ENTRY` it is refused, as the page does not tell what happens then (HRDBRHSQLO0A).
- A `PIC X` host variable is sent up to its first NUL, and with `ALLOWNULLCHAR` whole (HRDBRHSQLO04).
- With `CURSORCASE` the names of cursors are told apart by case, as they are written, and without it they are not (HRDBRHSQLO0F).
- `BEHAVIOR` chooses whether a cursor which is not declared `SCROLL`, `KEYSET`, `DYNAMIC`, `STATIC` or `FORWARD` scrolls: with `OPTIMIZED` and `MAINFRAME`, the default, it is read only unless it is `FOR UPDATE`, with `ANSI` updatable unless it is `FOR READ ONLY` (or `READ ONLY` in `DECLARE`); a read only one only goes forward, while an updatable one is `KEYSET` or `DYNAMIC` and scrolls (HRDBRHSQLO08, GUID-F656FCDD, GUID-0B03FC41).
- After `BEHAVIOR` and `TARGETDB` its primitive directives `DEF_CURSOR`, `RO_CURSOR` and `UPD_CURSOR` change that, and those for prefetching, concurrency and isolation change nothing here; one before them is refused, as it only works after them (RHDBRHSQLO09F008).
- `BEHAVIOR=UNOPTIMIZED` brings back what earlier products did: a cursor which is not declared read only scrolls and is updatable, and the cursors stay open after `COMMIT` and `ROLLBACK`, whatever `CLOSE_ON_COMMIT` and `CLOSE_ON_ROLLBACK` say. Refused with it:
  - a `FETCH` which scrolls a cursor `FOR READ ONLY`, as no page tells whether it scrolls;
  - the primitive directives, as the tables of `BEHAVIOR` have no column for `UNOPTIMIZED`;
  - `ANSI92ENTRY`, which closes the cursors at the end of a transaction, as no page tells which of the two wins;
  - `SET SCROLLOPTION`, which only then chooses at run time whether the cursors declared after it scroll (HRDBRHESQL0Y), and `SET CONCURRENCY READONLY`, which then makes them read only (HRDBRHESQL0V).
  - That these cursors scroll follows the default `DYNAMIC` of `SET SCROLLOPTION`; HRDBRHESQL0Y adds that it is `FORWARD` when the ODBC driver has no `DYNAMIC`, and HRDBRHESQL0V that the concurrency is `READONLY` when it has no `LOCKCC`. With a description there is no driver, so a program that counts on such a driver is not one this runs as it would.
  - Pages: HRDBRHSQLO08, GUID-643BE97C and GUID-F83D3B45 (Enterprise Developer 2.3), GUID-A6D23CA1, GUID-773F494B, HRDBRHSQLO05.
- `AUTOCOMMIT`, `TRANSACTION=AUTO` and `ESQLVERSION=2.0` commit each statement after it; `ESQLVERSION=2.0` also sets `CURSORCASE`. Whether that commit closes the cursors which are open no page tells, so a `FETCH` of one then needs an answer of its own, as after `COMMIT`.
  - `SET AUTOCOMMIT OFF` and `ON` override the directive for the connection; `BEGIN TRANSACTION` starts a transaction in autocommit mode, which the next `COMMIT` or `ROLLBACK` ends.
  - Each connection follows its own mode: `CONNECT` starts one with the mode of the directives, `SET CONNECTION` and `AT` choose it, `DISCONNECT` and `CONNECT RESET` end it. A connection named by a host variable is not followed, so `CONNECT`, `SET CONNECTION` and `DISCONNECT` with one are refused once a connection has its own mode, and `SET AUTOCOMMIT` and `BEGIN TRANSACTION` are refused after one chose the current connection.
  - `ESQLVERSION` with another value after `2.0` is refused, as the page tells what each value sets but not whether a later one takes back `AUTOCOMMIT` and `CURSORCASE`.
  - Other statements are executed as without it.
  - Pages: HRDBRHSQLO06, GUID-89019343, HRDBRHSQLO0K.

#### Options which change nothing here

- `DBMAN=ODBC`, `NOAUTOCOMMIT`, `STMTCACHE`, `PREFETCH`, `CONNECTIONPOOL`, `THREAD` (there is one thread), and the traces (`CTRACE`, `HSFTRACE`, `ODBCTRACE`, `TRACELEVEL`).
- What is only for compiling: `CHECK`, `FIPSFLAG`, `DB`, `PASS`, and `USER-SQLDA`, which only keeps the precompiler from taking an SQLDA for a host variable (GUID-80529280).
- `PICXBINDING`, as it only changes the spaces at the end of what a `PIC X` host variable sends, or sends an empty text for one of only spaces, which the answers do not tell apart (that Oracle keeps that as NULL is what the database does); but with `ALLOWNULLCHAR` only `PICXBINDING=DEFAULT` is taken (GUID-B62C5427).
- `TARGETDB`, which in what a program gets only keeps or removes a `FOR READ ONLY` which OpenESQL adds itself (HRDBRHSQLO12). It also decides which other options are taken: `BEHAVIOR` needs `DB2` or `ORACLE` before it, and `ORACLE` excludes `UPD_CURSOR=DYNAMIC` (refused below); `MSSQLSERVER`, `PGSQL` and `PGSQLAWS` are refused.
- `DECDEL`, the decimal point of the text of a number for ODBC, as the answers compare numbers by value (HRDBRHSQLO0I).
- `ARRAYCHECK` and `NOARRAYCHECK`, which only decide whether the precompiler reports COBES0125 and COBES0112, which it may give wrongly for an indicator table with a host variable which is not a table (GUID-3970CF2B, GUID-5C18BD3D, HRDBRHSQLE0L); a group then gets the indicators in order, as BKDBDBEDB2S011 has it.

#### Options which are refused

- `DBMAN=JDBC`, as it is for JVM COBOL.
- `NIST`, as its page tells only that it keeps to the NIST interpretation of ANSI 92 entry level (HRDBRHSQLO0R; so does Server Express 4.0 SP2, and a search on 2026-12-17 found no more in the pages of Visual COBOL 2.3 to 5.0).
- `TARGETDB=MSSQLSERVER`, as `AUTOFETCH` is on then with `BEHAVIOR=OPTIMIZED`, the default, and its page tells that an error of `OPEN` is put off to the next `FETCH`, once only on UNIX and once without that (HRDBRHSQLO07).
- `BEHAVIOR` without `TARGETDB` of `DB2`, `ORACLE` or `MSSQLSERVER` before it, which is an error (COBES0201, GUID-34A47026).
- `UPD_CURSOR=DYNAMIC` with `TARGETDB=ORACLE`, in either order, which is an error (COBES0208, GUID-BE5DA735).
- `TARGETDB=PGSQL` and `TARGETDB=PGSQLAWS`, which Visual COBOL 12.0 adds (qqt1742952490982), as the rules here follow 11.0, which does not have them.
- `ODBCV3`, as its page tells that SQLCODE and SQLSTATE may differ but not which, while OpenESQL itself gives `02000`, `21000` and `24000`, and the page of `ANSI92ENTRY` has `ODBCV3` change one `24000` to `07005` (HRDBRHSQLO0U, HRDBRHSQLO05).

The other options are after `ERRORMAP` below.

#### Answers

Their answers are those of the table above:

| Statement | What it needs |
| --- | --- |
| `BEGIN TRAN`, `SYNCPOINT`, `RESET CONNECTION`, `BIND CONNECTION`, `SET AUTOCOMMIT`, `SET SCROLLOPTION` and the other settings | `sqlcode`, or what `other-sql` says |
| `SET :H = CURRENT CONNECTION`, `GET HDBC INTO :H`, `CONNECT ... RETURNING :H`, `INTO :H DELETE ... OUTPUT ...` | `rows` with one row |
| `:R = CALL P(...)` | as `CALL ... INTO`: `rows` with one row, and `sets` for its parameters |
| `EXECSP P :A OUTPUT` | as `CALL`: `sqlcode`, and `sets` |
| `OPEN` of a cursor of `CALL`, `EXECSP`, `QUERY ODBC` or `INSERT ... OUTPUT` | `rows`, with that statement as `statement` |
| `GET NEXT RESULT SET FOR C` | nothing: the result sets after the first one are in `result-sets` of the answer of `OPEN` |
| `FOR :N CALL P(:A, :B)` with tables | one answer, as `INSERT` with tables: `with` gives the elements (`"A(1)"`), and `sets` elements of the rows which it is for |

```toml
[[sql]]
statement = ":RC = CALL GETDEPT(:EMP IN, :DEPT OUT)"
rows = [[0]]
sets = { DEPT = "SALES" }
```

A stored procedure can give several result sets (GUID-B5756FC8, BKDBDBESQLS017):

- `rows` has the first, and `result-sets = [[["C"]], []]` those after it, each a list of rows.
- After the last row of one, `FETCH` gives 100 until `GET NEXT RESULT SET` makes the next one available, with 0; when there is none it gives 100 and `02000`.
- `AT` before it is refused, as the page tells only that without it the statement is at the database of the cursor.

A cursor of several queries, each followed by `;`, gives a result set for each (GUID-F76DC9CA). Its `statement` is the
whole text of the queries, as `"SELECT A FROM T; SELECT B FROM U;"`; the answer of its `OPEN` has the first result
set in `rows`, and the others in `result-sets`.

#### Dates and times

A date, a time or a timestamp of the database is `{ date = "2026-12-07" }`, `{ time = "13:05:09" }` or `{ timestamp = "2026-12-07 13:05:09.123456" }`, as ISO 8601 has it, in rows and in `with`; it is only for OpenESQL, and only a `PIC X` host variable gets one. By default it gets it as written (GUID-E8BBD698, GUID-33CA5D04, GUID-E47A78EC, GUID-CEFF4D8D, GUID-B051F24F, GUID-297498B4):

- `DATE` (`USA` mm/dd/yyyy, `EUR` dd.mm.yyyy) and `DATEDELIM` change a date.
- `TIME` (`ISO` and `EUR` hh.mm.ss, `USA` hh:mm AM or PM) and `TIMEDELIM` change a time. `TIME=USA` refuses a time before 1 AM, as its page has 00:00 AM as a special case but does not tell whether such a time is put as 12 or as 00.
- `TSTAMPSEP` changes the character between the date and the time of a timestamp, which with `TSTAMPSEP='-'` is yyyy-mm-dd-hh.mm.ss; the fraction is as the cell has it, as how many digits there are depends on the platform.

With `DETECTDATE` (`CLIENT` or `PICX`) a `PIC X` host variable which is sent with a date, a time or a timestamp in those forms sends it as ISO 8601 has it, which is what `with` is for; with `TIME=USA` the minutes may be left out, and AM and PM are of either case after a space (HRDBRHSQLO0J).

- `DETECTDATE=SQLTYPE` is only for `SQLTYPE` host variables, which no longer depend on it.
- `DETECTDATE=SERVER` is refused, as it asks the database which host variables are for columns of dates and times.

#### Error maps

With `ERRORMAP=NAME` a statement which ends with another SQLCODE than 0 or another SQLSTATE than `00000` gets its SQLCODE, SQLSTATE and message from the error map `NAME` in `error-maps`, its name as written (GUID-E6B632EE, GUID-7736738D). `WHENEVER` looks at the new SQLCODE.

- The records are those of the .emap file, each a text: the SQLCODE, the SQLSTATE, what the message has to have, the new SQLCODE, the new SQLSTATE and, if there is one, the new message.
- 0 and `00000` are for any SQLCODE and SQLSTATE, and an empty part of the message for any message; what it has to have is looked for in its case, and a value in single or double quotes may have commas and keeps its spaces.
- The first record which is for the statement is taken; `~` as the new message leaves the message as spaces with an `SQLERRML` of 0, and without one it is kept.
- Refused: `~` as what the message has to have, as the page tells `~` only as what the message becomes; and `SET ERRORMAP`.

```toml
[error-maps]
PgMap = ["1, 21000, , -811, 21000", "0, 00000, 'duplicate', -803, 22002, Unique constraint violation"]
```

#### The other options

The other options (HRDBRHSQLO03). An option which OpenESQL does not have is refused.

Taken, with what they do here:

- `PICXBINARY` lets a `PIC X` host variable get the bytes of a binary column (`{ hex = "..." }`) as they are, as many as it has; without it, the default, that is refused, as the page does not tell what it gets then, but an item `SQL TYPE IS BINARY(n)` gets them (GUID-4C913416).
- `TESTSQLSTATE` has `WHENEVER` go by the class of SQLSTATE, as its example has it: 01 is `SQLWARNING`, any other than 00, 01 and 02 `SQLERROR`. The answer of an error then needs `sqlstate`, and `WHENEVER NOT FOUND` other than `CONTINUE` is refused, as the example has no code for it (GUID-299C4668).
- With `GEN-HV-FROM-GROUP` a group of groups after `INTO` of `FETCH` or a singleton `SELECT` is its elementary items, in their order; without it, and elsewhere, it is refused, as the precompiler gives COBES0103 (GUID-244188B3).
- `GEN-SQLCA` gives the program the SQLCA that `EXEC SQL INCLUDE SQLCA` would, without the statement (GUID-F3AFCCF2; test `gen_sqlca_of_open_esql_guid_f3afccf2`):
  - its layout and values are those of the SQLCA data structure (HRDBRHESQL15), and its names can be qualified by the groups around them;
  - refused where the program declares `SQLCA` itself: more than one definition is the error COBES0003 (HRDBRHSQLE01), and STDSQL(YES), which the page calls equivalent, forbids it too (Db2 12 SQL Reference SC27-8859-02, "SQL standard language");
  - where the program declares `SQLCODE` or `SQLSTATE` itself at level 01 or 77, those names mean its items, which receive the values of the SQLCA's fields after each `EXEC SQL` statement; the SQLCA keeps its own under other names, and defines the one of the two that the program does not declare (BKDBDBESQLS015; GUID-F3AFCCF2, "equivalent to STDSQL(YES)"; Db2 12 SQL Reference SC27-8859-02, "SQL standard language", p. 334-335; tests `gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015`, `gen_sqlca_own_sqlcode_sqlstate_defined_by_sqlca_guid_f3afccf2`; [evidence](evidence.md#openesql-gen-sqlca));
  - refused where that `SQLCODE` is not `PIC S9(9)` `BINARY`, `COMP`, `COMP-4` or `COMP-5`, that `SQLSTATE` not `PIC X(5)`, either has `OCCURS`, is in a group, is declared twice or is outside the WORKING-STORAGE and LOCAL-STORAGE SECTION: no Micro Focus page gives their pictures, and these are the rules of Db2 with STDSQL(YES) (Db2 12 Application Programming and SQL Guide SC27-8845-02, p. 323-324; test `gen_sqlca_own_sqlcode_picture_refused_db2z_definesqlcommunicationcobol`);
  - refused where the program then names the SQLCA's own field, as `SQLCODE OF SQLCA`: it has another name there (SQLCADE in Db2), which no Micro Focus page gives;
  - refused where the program declares any other name of that SQLCA (`SQLERRD`, `SQLWARN0`, `SQLEXT` and so on), or brings it with `EXEC SQL INCLUDE SQLCA`: the name is then declared twice, and no page tells which one it means;
  - refused in nested programs, which OpenESQL does not support (COBES0004);
  - not yet in Java, which refuses such a program.

These change nothing here:

- `ACCESS` and `BIND`, which make stored procedures of SQL Server of the statements (GUID-1C2B755B, GUID-ABD2838D);
- `ALLOWSERVERSELECT`, which passes a `SELECT` that the precompiler does not know on to the server, as the answers are for the text as it is written (GUID-800C6712);
- `CONCAT=33` and `NOT=172`, the defaults;
- `DESCRIBEDTCHAR`, `DESCRIBEDTREC`, `DESCRIBEVARCHAR49` and `DESCRIBEVARCHARPICX`, as `type` in `columns` is the SQLTYPE which `DESCRIBE` puts (GUID-158F8CE2, GUID-D9FDAD96, GUID-AE7E4012, GUID-56744C9F);
- `ESQLVERSION=1.0`, `3.0` (the default) and `3.1`, as only 2.0 changes the defaults of `SET CONCURRENCY` and `SET SCROLLOPTION` (HRDBRHESQL0V, HRDBRHESQL0Y), and 3.1 only gives longer messages (HRDBRHSQLO0K); `ESQLVERSION=2.0` is above;
- what only shapes the code of the precompiler, `GEN-CC2`, `GEN-CLASS-VAR`, `IGNORE-NESTED`, `JIT`, `PRE` and `OPTPER` (GUID-0891C8D3, GUID-8D21CEC7, HRDBRHSQLO0O, HRDBRHSQLO16, HRDBRHSQLO0X, GUID-5F42D98C);
- `IGNORESCHEMAERRORS`, for `CHECK` at compile time (GUID-5F8603A6);
- `INIT=PROT`, which protects the database when the program ends abnormally (HRDBRHSQLO0P);
- `MARS`, `PARAMARRAY` and `RESULTARRAY`, how SQL Server sends result sets and how ODBC binds arrays (HRDBRHSQLO17, HRDBRHSQLO0V, HRDBRHSQLO10);
- `ODBCVER=20`, the default (GUID-0D50DB78);
- `OPTIMIZECURSORS=YES`, memory and locks (GUID-9800783A);
- `OPTION=`, which is the option it names (GUID-B3314EA8);
- `QUALFIX`, the names of host variables in the messages of the database (GUID-A06C691A);
- `SAVE-RETURN-CODE`, as the statements do not change `RETURN-CODE` (GUID-9EF40673);
- `TRANSACTION=LOCAL`, the default (GUID-89019343);
- `USECURLIB`, the cursor library of ODBC (HRDBRHSQLO15);
- `WHERECURRENT`, what PostgreSQL and MySQL need for positioned `UPDATE` and `DELETE` (GUID-DC52546D).

Refused:

- `CONCAT` and `NOT` with other codes, as their pages do not tell what the character then becomes in the statement, and that of `CONCAT` gives 33, which is `!`, for `|` (HRDBRHSQLO0C, HRDBRHSQLO0S);
- `GEN-INIT-FLAG`, as no page tells the picture or the values of SQL-INIT-FLAG (HRDBRHSQLO0N);
- `INIT`, which connects at the start, as its page does not tell what the program gets when that fails;
- `JNDI` and `JNDIENC`, which are only for `DBMAN=JDBC` (GUID-32A34C25);
- `ODBCVER=30` and `38`, as `ODBCV3` is;
- `OPTIMIZECURSORS=NO`, which does what Visual COBOL did before 3.0;
- `OPTION=OPTIMIZESPCURSORS`, which its page only names;
- `NOSAVE-RETURN-CODE`, as its page does not tell what `RETURN-CODE` then gets;
- `SPDISPLAY`, which writes the information messages of SQL Server, which the answers do not have (GUID-542FD1FD);
- `TRANSACTION=GLOBAL` and `MIXED`, with a distributed transaction manager (GUID-89019343);
- `XAID`, the connection of an XAR of an Enterprise Server region (GUID-61CB4D2C).

#### Where OpenESQL differs from Db2

The rows of `OPEN` are those which the `FETCH` statements get, also for a `KEYSET` or `DYNAMIC` cursor,
which shows what is changed in the rows while it is open. Where OpenESQL differs from Db2:

- `WHENEVER SQLWARNING` is for the SQLCODE +1; another positive one than 100 is for none of the conditions.
- A `SELECT ... INTO` whose answer has more rows keeps the first, with SQLCODE +1, `SQLSTATE` `21000` and
  `SQLWARN4`, unless the answer has `sqlcode`; with `NOCHECKSINGLETON` with 0 and `00000` (HRDBRHSQLO0B). With
  `CHECKSINGLETON` (-811) or `ANSI92ENTRY` (-1) it is refused without `sqlcode`, as the pages do not tell what
  the host variables get then.
- `FETCH` puts the rows which it got into `SQLERRD(3)`, also with `FOR :N` and tables.
- An item `MFSQLMESSAGETEXT` of its own, `PIC X(n)`, gets the whole `message` of the answer whenever SQLCODE is
  not 0, also beyond the 70 bytes of `SQLERRMC`, and stays as it is otherwise (BKDBDBESQLS015).
- `SQLERRD(1)` and `SQLERRD(2)` are the number and the severity of an error of the server. A program which
  looks at them is refused, as the description does not give them.
- `sqlwarn` can set `SQLWARN2` to `SQLWARN4`, as for Pro*COBOL.

What is still refused is in [compatibility.md](compatibility.md#precompilers).

#### A database through ODBC

OpenESQL does not fix the database: a native program reaches whatever database its ODBC data source names at run time. So Cobaltite needs `[database] kind` to know it. This is researched (2026-12-22) but not built: `sql = "openesql"` still runs only with the answers. Search record: [evidence.md](evidence.md#openesql-odbc).

How OpenESQL finds the database:

- Native code goes through ODBC. `DBMAN=ODBC`, the default for native code, "Uses any ODBC drivers and data providers" and "Connects to one or more ODBC data sources" (ivi1742952477591 and lnp1742952472170 of Visual COBOL 12.0, GUID-59EAB9A1 of 11.0). OpenESQL "supports access to relational databases using ODBC 3.0-compliant drivers" (txg1742951277566).
- The database is the one of the data source which `CONNECT` names: a DSN, a connection string of ODBC, or "the default ODBC data source" when it names none (bcj1764777205979 of 12.0, HRDBRHESQL07 of 11.0).
- With `INIT` the program connects at the start, to the data source which `DB` names, with the login of `PASS`.
  - Net Express 3.0, OpenESQL, 7.4 Database Connections: "the compiler inserts a call at the start of the program to automatically connect the program to the data source specified in the DB option of the SQL Compiler directive using the login information specified in the PASS option" (dbesql.htm).
  - `DB` is "The name of the data source to connect to" (Net Express 3.0 to 4.0, Server Express 2.0 to 5.1 rhsqlo0g) and "An ODBC DSN" for the ODBC run time (HRDBRHSQLO0G of 11.0, njx1742952484881 of 12.0, also in the Linux/UNIX book of 12.0).
  - `INIT` takes no name: its values are `INIT`, `INIT=PROT` and `INIT=P`, and "you can use it with the DB and PASS SQL compiler directive options" (ibk1742952485065 of 12.0, HRDBRHSQLO0P of 8.0).
  - `INIT=S` and `INIT=X` are refused. The Comments of ibk1742952485065 name them ("instead of using INIT, INIT=S or INIT=X"), but they are values of the `INIT` of the Db2 preprocessor, `INIT[={[PROT|P] | S | X}]`: `INIT=S` connects in shared mode as `INIT` does, and `INIT=X` "Generates a CONNECT statement in exclusive mode" (pev1742952501134 of 12.0).
  - The syntax of the OpenESQL `INIT` has neither, in any version: ibk1742952485065, HRDBRHSQLO0P of 3.0 to 11.0, `[NO]INIT` in Server Express 4.0 SP2 dbesql.htm and 5.1 WP2 rhsqlo0p.
  - The overview page Database Connections has "INIT - to identify the data source name" and "DB - to identify the database" (GUID-CFEF4211 of 8.0 and 11.0, nbj1742952474252 of 12.0). It is the only page that says so, and `INIT` has no value with which it could name one, so the pages of the options win.
- No directive chooses the database. `TARGETDB` only tunes for one: "Set this directive if you want to optimize performance for a specific data source", default `NOTARGETDB` (HRDBRHSQLO12; qqt1742952490982 of 12.0, which adds `PGSQL` and `PGSQLAWS`). These two are refused, as the rules here follow 11.0.
- What `TARGETDB` changes: `FOR READ ONLY` is kept only with `DB2`; `AUTOFETCH` works only with `MSSQLSERVER` (HRDBRHSQLO07); `BEHAVIOR` needs `TARGETDB` of `DB2`, `ORACLE` or `MSSQLSERVER` before it (COBES0201, GUID-34A47026); `UPD_CURSOR=DYNAMIC` is an error with `ORACLE` (COBES0208, GUID-BE5DA735). Both errors are refused here, the second in either order (test `behavior_of_open_esql`).
- `DIALECT` of Enterprise Developer (HCOSS, HCOPG) rewrites Db2 SQL into T-SQL or PostgreSQL (tko1742951800123, ogr1742952786371 of Enterprise Developer 12.0). `DIALECT=NONE`, the default, is "Equivalent to not specifying DIALECT" and is taken. `MAINFRAME` and `MIXED` are refused.
- `DIALECT` is an option of Enterprise Developer only, not of Visual COBOL.
  - Enterprise Developer 12.0 lists it under "SQL Compiler Directive Options - HCOSS" (rtw1742951807493) and "- HCOPG" (aod1742952786018), not in the general list (iog1742952486558), which both products share.
  - The contents of Visual COBOL 12.0, for Visual Studio and for Eclipse on Linux/UNIX, have neither `DIALECT` nor those two lists.
  - "Enterprise Developer also provides tooling that enables you to migrate DB2 to SQL Server. For details, see HCO for SQL Server (HCOSS)" (rme1742952214503 of Enterprise Developer 12.0).
- Statement prefixes (`EXEC SQL [prefix] ...`) are syntax of Enterprise Developer. `[NOPLAN]` is taken as Enterprise Developer takes it with `DIALECT=NONE`; `[MAINFRAME]` and `[NODIALECT]` are refused, as `DIALECT` is `NONE`.
  - The prefixes are `[NOPLAN]`, `[MAINFRAME]` and `[NODIALECT]` (omn1742951800388, HCOSS); HCOPG has only `[MAINFRAME]` and `[NODIALECT]` (pul1742952785439).
  - Both pages: "Statement prefixes must be used in conjunction with the DIALECT compiler directive option". `DIALECT` is an option of Enterprise Developer only (above), and no page of Visual COBOL has `NOPLAN` or `DIALECT`.
  - `NONE` "Supports only the [NOPLAN] statement prefix" (tko1742951800123). With `NONE`, `[MAINFRAME]` and `[NODIALECT]` "cause compilation errors"; "However, you can specify the [NOPLAN] prefix on statements of your choice" (yke1742951800539). These pages speak of `NONE` itself, "Equivalent to not specifying DIALECT", so for `[NOPLAN]` they win over the line on dependencies.
  - Cobaltite does not tell Visual COBOL from Enterprise Developer. No page says what Visual COBOL does with a prefix.
  - `[NOPLAN]`: "The SQLStatement is not written to a DBRM even if SQL(DBRMLIB) is specified, but instead treats the statement as dynamic SQL at run time" (omn1742951800388). Its Example 1 adds the bind script of `BIND` and the stored procedures of `ACCESS`.
  - Cobaltite writes none of these outputs, and every statement goes to the database when it runs, so a `[NOPLAN]` statement runs as the others do. This is Cobaltite's decision: no page says how a statement treated "as dynamic SQL at run time" differs in its results from the same statement without the prefix.
  - With `TARGETDB` of PostgreSQL (`POSTGRESQL`, `PGSQL`, `PGSQLAWS`, qqt1742952490982) `[NOPLAN]` is refused too: the `DIALECT` page of HCOPG lists no prefix for `NONE`, and its prefix page has no `[NOPLAN]` (ogr1742952786371, pul1742952785439). The two `DIALECT` pages differ here, and no page says which one holds for `NONE`.

What `kind` decides, as planned:

| `kind` | Data source | What it decides |
| --- | --- | --- |
| `"sqlserver"` | Microsoft ODBC Driver for SQL Server | a real SQL Server only; `AS db_name` of `CONNECT` is also the database (bcj1764777205979) |
| `"sqlserver:V"`, as `"sqlserver:2022"` | the same | also allows Cobaltite's T-SQL interpreter, built from the T-SQL reference of that version |
| `"postgresql"` | psqlODBC | `ALLOWNULLCHAR` is refused, as PostgreSQL does not take NUL in `CHAR` (HRDBRHSQLO04); positioned `UPDATE` and `DELETE` need the pseudo-column `oid` (GUID-DC52546D) |
| `"mysql"` | MySQL Connector/ODBC | positioned `UPDATE` and `DELETE` need `_rowid` (GUID-DC52546D) |
| `"db2"` | IBM Db2 ODBC driver | Db2's SQL |

- OpenESQL takes only the statements it knows, and inside them the SQL is the server's. It removes a `FOR READ ONLY` which it adds itself unless `TARGETDB=DB2` (HRDBRHSQLO12), and a `SELECT` which it does not recognise is an error with `NOALLOWSERVERSELECT`, the default, and goes to the server as written with `ALLOWSERVERSELECT` (GUID-800C6712).
  - With `NOALLOWSERVERSELECT` a `SELECT` which Cobaltite's grammar does not know is refused, as no page lists which `SELECT`s OpenESQL recognises.
- Stored procedures differ by database: "stored procedure calls are much less portable between data sources than other OpenESQL statements" (yiw1742952217328).
- `kind` does not change SQLSTATE or SQLCODE (below): they are OpenESQL's rules for every driver.
- Oracle through ODBC is out of scope, not a gap: the pages allow it, but Oracle has Pro\*COBOL (`sql = "oracle"`).

The forms of `CONNECT` (bcj1764777205979, HRDBRHESQL07):

| Form | What the driver gets |
| --- | --- |
| 1 `CONNECT TO ds [AS name] USER u[.p]` | the DSN `ds` with user `u` and password `p` |
| 2 `CONNECT u IDENTIFIED BY p [AT name] [USING ds]` | the same |
| 3 `CONNECT WITH PROMPT` | refused |
| 4 `CONNECT RESET [CURRENT \| DEFAULT \| ALL]` | disconnects |
| 5 `CONNECT DSN conn`, 6 `CONNECT USING conn [AS name]` | the text `conn` as an ODBC connection string |

- `WITH NO PROMPT` is taken and connects as the same form without the clause does; neither prompts. This is Cobaltite's decision: no page in any version describes `WITH NO PROMPT`, nor says whether a form without `WITH PROMPT` prompts. The clause is only in the syntax diagrams (Server Express 2.0 to 5.1, Visual COBOL and Enterprise Developer 3.0 to 12.0).
  - Prompting is stated only of `WITH PROMPT`: "To cause the ODBC run-time module to prompt at run-time for entry or confirmation of connection details, use CONNECT WITH PROMPT" (bcj1764777205979 of 12.0, rhesql07 of Server Express 5.1 WP2).
  - The explicit `NO` hints that the default could differ, as ODBC itself has a mode that prompts only for missing details. No OpenESQL page says what a form without the clause asks of the driver.
  - The sample connect.app of Net Express 3.0 and 3.1 (dbesql.htm) shows a dialog only in its fifth test, after "Four tests which perform connects and disconnects using a variety of syntax options"; the page does not say which syntax each test uses.
- `WITH PROMPT`, which forms 1, 2 and 6 may have too, is refused in every form. The manuals leave its effect to the platform: a dialog of the ODBC run time on Windows, "no effect" on UNIX in Server Express 2.0 to 4.0, and nothing said for UNIX in Server Express 5.1 and the Linux/UNIX book of Visual COBOL 12.0. Cobaltite does not pick one platform's rule.
  - On Windows the ODBC run time prompts, a dialog (the sentence above).
  - "The WITH PROMPT option has no effect in a UNIX environment" (Server Express 2.0, 2.0.11 SP1, 2.2 SP1 and 4.0, dbembe.htm). Server Express 5.1 and the Linux/UNIX book of Visual COBOL 12.0 have the same syntax without that note.
  - With Oracle OCI, "WITH PROMPT parameter on CONNECT statement (not available on UNIX)" is among what is not supported (dbesql.htm of Net Express 5.0, 5.0 WS3, 5.1 WP1 and 6.0, and of Server Express 2.0, 2.0.11 SP1, 2.2 SP1, 4.0 SP2, 5.0 and 5.1 WP2). Net Express 4.0 has the item without "(not available on UNIX)".
  - "The CONNECT WITH PROMPT syntax is not supported for applications compiled with SQL(DBMAN=ADO)" (bcj1764777205979).
- `CONNECT RESET` takes `CURRENT`, `DEFAULT` or `ALL`, which the page lists for `name`; another name is refused, though the page says "Resets (disconnects) the specified connection".
- `RETURNING :out` gets the connection string which the driver gives back.
- OS authentication, a user of one `/` with spaces or no password, or no user at all, is stated "When using Oracle, DB2 or SQL Server". With `kind = "postgresql"` or `"mysql"` it is refused.
- `connect` of `[database]` is then the default data source: for `CONNECT` without one, and for `INIT`.
- `INIT` is taken with the database: a failed connection at the start gives SQLCODE -1, "Autoconnect failure" (hqm1742952528237, HRDBRHESQL17). Those pages give no SQLSTATE for it, so a program which reads SQLSTATE after a failed `INIT` is refused.
- The errors of OpenESQL itself (hqm1742952528237 of the messages of 12.0): -19701 and -19702, a connection which does not exist; -19703, the connection could not be made; -19707, a name used twice.

SQLCODE and SQLSTATE come from the diagnostics of the driver:

- SQLSTATE is what the driver gives. Class `01` is a warning with SQLCODE 1; any other class but `IM` is an error with SQLCODE -10000 (fne1742952527671 of the messages of 12.0, HRDBRHESQL16 of 11.0, rhesql16 of Server Express 5.1 WP2).
- The SQLCODE page has "database-provided SQLCODE values", but its only value for an error of ODBC is -10000, with the first message of `SQLError` (hqm1742952528237; HRDBRHESQL17 from 8.0 on). So an error of the driver is -10000.
- No more rows is 100 with `02000`, an exception to the classes above: `FETCH` (HRDBRHESQL0I; wyi1742952484157 of 12.0) and `GET NEXT RESULT SET` (GUID-B5756FC8).
- `ANSI92ENTRY`, `CHECKDUPCURSOR` and `CHECKSINGLETON` "can affect" SQLCODE, SQLSTATE and SQLWARN (hqm1742952528237). They do so as in [Options which change what statements give](#options-which-change-what-statements-give) and [Where OpenESQL differs from Db2](#where-openesql-differs-from-db2), and what is refused there stays refused with the database.
- The message goes to `SQLERRMC`, 70 bytes, and to `MFSQLMESSAGETEXT` as for an answer (BKDBDBESQLS015). `ERRORMAP` is applied after it (rzl1742952189757).
- Refused: class `IM`, as no page gives its SQLCODE; and a program which reads `SQLERRD(1)` or `SQLERRD(2)`, "SQL server error number" and "SQL server severity" (iaf1742952518103 of 12.0, rhesql15 of Server Express 5.1 WP2), as no page says what of the diagnostics of ODBC they get.

Host variables:

- Output follows the table of HRDBRHESQL13 (uie1742952528511 of 12.0), from the ODBC type to the COBOL item:
  - `SQL_CHAR(n)` and `SQL_VARCHAR(n)`: `PIC X(n)`; `SQL_NCHAR(n)` and `SQL_NVARCHAR(n)`: `PIC X(n)` or `PIC N(n)`.
  - `SQL_LONGVARCHAR`: `PIC X(max)` or `SQL TYPE LONG-VARCHAR(max)`; `SQL_NTEXT`: `PIC X(max)` or `PIC N(max)`.
  - `SQL_DECIMAL(p,s)` and `SQL_NUMERIC(p,s)`: `PIC S9(p-s)V9(s) COMP-3`. An unsigned packed decimal is refused: "OpenESQL doesn't support using unsigned packed decimal host variables".
  - `SQL_SMALLINT`, `SQL_BIT` and `SQL_TINYINT`: `PIC S9(4) COMP-5`; `SQL_INTEGER`: `PIC S9(9) COMP-5`; `SQL_BIGINT`: `PIC S9(18) COMP-3`.
  - `SQL_REAL`: `COMP-1`; `SQL_FLOAT` and `SQL_DOUBLE`: `COMP-2`.
  - `SQL_BINARY(n)`, `SQL_VARBINARY(n)` and `SQL_LONGVARBINARY`: `SQL TYPE BINARY(n)`, `VARBINARY(n)` and `LONG-VARBINARY(max)`.
  - `SQL_DATE` and `SQL_TYPE_DATE`: `PIC X(10)` or `SQL TYPE DATE`, yyyy-mm-dd.
  - `SQL_TIME`, `SQL_TYPE_TIME` and `SQL_SS_TIME2`: `PIC X(8)`, `SQL TYPE TIME` or `SQL TYPE TIME-RECORD`, hh:mm:ss.
  - `SQL_TIMESTAMP` and `SQL_TYPE_TIMESTAMP`: `PIC X(29)`, `SQL TYPE TIMESTAMP` or `SQL TYPE TIMESTAMP-RECORD`.
  - `SQL_SS_TIMESTAMPOFFSET`: `PIC X(34)`, with the offset +/-hh:mm.
  - The options of [Dates and times](#dates-and-times) apply to the `PIC X` forms.
- Input, from the COBOL item to the SQL type, follows "COBOL to SQL Data Type Mapping" (djy1742952468182 of 12.0) and the pages of SQL Data Types which it names (vup1742952488715).

What executes the procedures, as `plsql` does for Pro\*COBOL:

- `"database"`: the database, through `CALL` or `EXECSP`.
- `"interpreter"`: Cobaltite's T-SQL interpreter, only with a versioned kind such as `"sqlserver:2022"`.
- `"mock"`: the answers of the file.
- The name of this key is still to be chosen with the T-SQL interpreter.

Which database checks it:

- PostgreSQL with psqlODBC and unixODBC: open, so it can run on the build machine; first. `WHERECURRENT`, which PostgreSQL and MySQL need, holds on Linux too.
  - Its page is in the Linux/UNIX book of Visual COBOL 12.0 (hff1742952527287 of `visualcoboleclux_ug_120`), with no note of the platform.
  - The note "本トピックは Windows 環境にのみ該当します" (this topic applies to Windows only) is shown on the Japanese page of Visual COBOL and Enterprise Developer 4.0 (GUID-DC52546D). From 5.0 to 11.0 it is inside an HTML comment, not shown; the Japanese pages of 9.0 and the English pages of 5.0 to 12.0 do not have it. The later manuals win.
- SQL Server, Microsoft's container for Linux with its ODBC driver: for T-SQL and the rules of SQL Server.
- Db2 Community Edition: later.
- The Java translation uses each database's JDBC driver, as Pro\*COBOL does, and the cross-check tests keep it equal to the Rust side. `DBMAN=JDBC` itself, OpenESQL's own JVM path, stays refused.

## Finding dynamic SQL

The desktop application does the same with **Execute to find SQL…** under **Data**, and
shows the tables in its picture. The line to a table found so tells, when the pointer is on it,
the inputs, the text of each statement it was found from, with `…` for a part which is not known,
and whether it was only found from such a part. The API has these as `inputs`, `texts` and
`partial` of a `DataTransfer`. On the command line,
`cobaltite sql --input a.toml --input b.toml PROG.cbl` executes the program once for each
description, and prints the statements which it has put together, and their tables:

```
PROGRAM PROG
  PROG.cbl:21:5: EXECUTE IMMEDIATE :TXT
      DELETE FROM CUST2023
          with a.toml
      DELETE FROM CUST2024
          with b.toml
  PROG.cbl:28:5: PREPARE S1 FROM :TXT
      was not executed
  Tables, as the program itself tells:
      MAIN reads CONFIG
      CLEAR writes SQL which is not known
  Tables, only known from these inputs:
      CLEAR writes CUST2023, with a.toml
      CLEAR writes CUST2024, with b.toml
```

The first tables always hold. The last ones are only what these inputs lead to: others can lead
to other SQL, so what is not known stays there as such. What the program displays is
not shown. Files which it writes are written, and are there for the next input.

If a description lacks something, the program ends there with an error. What was found up to
that is still printed, and the exit status is 3. Often that is the way to write a description: the
error tells what it needs next. With `--all` every SQL statement is printed as well, in the
order in which they were executed, with the values of its host variables.

A parameter which the description does not have is there for `cobaltite sql`, as if it had
`rest = "unknown"` for all of it. A dynamic statement whose text is partly from such bytes is
printed with `…` for each part which is not known, and its tables are found from the rest, as
`CLEAR writes CUST2023, from part of the text, with a.toml`. Nothing is guessed for the rest: what
the statement does is not known, so neither is what it puts into the SQLCA or into host variables,
and using that, as WHENEVER does, ends the program. A cursor for such a statement cannot be opened,
nor can it be described. A statement which is all from such bytes is SQL which is not known.

In a block of PL/SQL of Pro*COBOL (`EXEC SQL EXECUTE BEGIN ... END; END-EXEC`), the tables of
its `EXECUTE IMMEDIATE` are among those which the program itself tells, when the text is one of
these: a literal; a host variable, with the texts which the program can have put into it, as for
`EXEC SQL EXECUTE IMMEDIATE :TXT`; or a variable of the block which is given only literals, in its
declaration or with `:=`, and is named nowhere else, as after `INTO` or as an argument. Any other
text, as one put together with `||`, is SQL which is not known.

The structure of such a block is parsed (PL/SQL Language Reference 23, chapter 13). The PL/SQL is parsed only for this: it is not executed, and its errors are not reported.

- Parsed: its declarations (variables and constants with their values, cursors, procedures and functions, and TYPE, SUBTYPE and PRAGMA as they are), its statements (`:=`, IF, CASE, LOOP, WHILE and FOR, EXIT and CONTINUE, nested blocks, calls, OPEN, FETCH and CLOSE, `EXECUTE IMMEDIATE` with INTO, USING and RETURNING, RETURN, RAISE, GOTO, NULL, labels and the statements of SQL) and its exception handlers.
- Expressions are not parsed: only their host variables, their parentheses and the queries in those are known.

What a block does to its host variables:

- A host variable which the block only reads, as in a condition or in the WHERE of a query, is the same after it.
- One which it can change, as the target of `:=` or `INTO`, an argument, which a procedure can change, a bind of USING or a cursor variable, is not known after it until the program puts something else into it; neither is any host variable of a stored procedure.

A block whose structure is not understood is taken as before: its statements of SQL and its host variables are known, and every host variable may be changed. Such blocks are one with a CASE expression in a condition, a statement which none of these is and which has one of their words in it, or a statement of PL/SQL which is not in this list and has its own statements.

For Pro*COBOL (`--sql oracle`), a table or a procedure after which `@` names a database link, as
`SCOTT.EMP@REMOTE.EXAMPLE.COM`, is shown as `SCOTT.EMP through the database link
REMOTE.EXAMPLE.COM`. For other databases `@` is part of the name.

For Pro*COBOL, `AT` and the database go before the statement which an answer is for: `AT REMOTE
DELETE FROM T1` needs `statement = "AT REMOTE DELETE ..."`, as an answer for `DELETE ...` is for
the default database. With `AT :DB-NAME` it is `"AT :DB-NAME DELETE ..."`, and `with = { DB-NAME =
"ORACLE1" }` tells the databases apart. `OPEN` of a cursor has the `AT` of its `DECLARE`, and
`PREPARE`, `EXECUTE` and `DESCRIBE` that of the `DECLARE STATEMENT` of their statement. `COMMIT` and
`ROLLBACK` close only the cursors at their own database. A table is shown as `EMP at the database
REMOTE`.

For Pro*COBOL this was tried on a batch program as one from practice would be: fixed format, the
ORACA, WHENEVER, and statements of methods 1, 2 and 3 put together with STRING from what the
operator gives (the test `pro_cobol_dynamic_sql_of_a_batch_program`); and on the samples of the
Guide for these methods (G 9-7 to 9-17), which have `EXEC ORACLE OPTION (ORACA=YES)`. Those run
alike, and with an error of Oracle in the description they display the text, the file and the line
from the ORACA, as the program of the test does.

## Directives of Micro Focus

The project files of the IDE of Micro Focus (`.cblproj`, `.mfproj`) are not read, and the
settings of its project properties are not either, such as the `DIALECT` there. What such a
setting says is written as a directive of Micro Focus, each a text as after `$SET`, in
`cobaltite.toml` or on the command line. They are only for the dialect `mf`.

```toml
[source]
dialect = "mf"
directives = ['DIALECT"OSVS"', 'USE"proj"']
```

```
cobaltite check --dialect MF --directives 'DIALECT"OSVS" USE"proj"' PROG.cbl
```

`DIRECTIVES"file"`, `DIR"file"` and `USE"file"` read a file of directives where they are. A
file is looked for in the folder of the project (on the command line: the current folder)
and then in the folder of the environment variable `COBDIR`; a name without an extension is
tried with `.dir` first. Where no folder is known, as when the analysis is called as a library without
directives from outside, they are refused (HRCDRHCDIR74, HRCDRHCDIR2R; the test `micro_focus_rest_of_the_list` in
cobaltite-rules).

The directives count in the order of the manual of Micro Focus (GUID-BC811861 of Visual
COBOL 8.0), and what comes later overrides what comes before it:

1. `cobol.dir`, in the current folder and then in `etc` below `COBDIR`, unless `NOCOBOLDIR`
   is given.
2. The options `-C` in `$COBDIR/etc/cobopt`, then those in the environment variable `COBOPT`.
   The manual has these for UNIX only, so they are read only where `platform` of the rules is `"unix"`,
   whichever machine runs Cobaltite; without `platform`, either of them is an error.
3. The directives of `cobaltite.toml` and those of the command line.
4. `$SET` in the source.

**How the files of directives are read.** `cobol.dir`, `$COBDIR/etc/cobopt` and the files of `USE` and `DIRECTIVES` are read in the encoding of the sources (`--encoding`), such as Shift_JIS or EUC-JP. Details: [evidence.md](evidence.md#mf-directive-files).

- Bytes which are no characters of that encoding are an error that names the file; they are never read as U+FFFD.
- A file name in single quotes, as `USE'name'`, is refused: the pages searched put a parameter in double quotes or parentheses (HRCDRHCDIR0X), and none takes single quotes.
- Any other parameter in apostrophes, as `OOCTRL'-W'`, is refused too, in `$SET`, in files of directives and inside the text of `-C` of `cob`; quotes around the whole text of `-C` are taken. `-C name=value` in `cobopt` or `COBOPT` is read as `name(value)`, as `cob` maps it (cycomp 6.5.1 of Server Express 4.0 SP2). Details: [evidence.md](evidence.md#mf-directive-quotes).
- A directive of `cobol.dir` which the books of the chosen level do not have is passed over with the remark `PRT002` at Enterprise Developer 2.1 to 2.3 (`MF:2.1` to `MF:2.3`, levels 16 to 18) and Server Express 4.0 SP2 (`MF:SX4.0SP2`): their compilers go on without it (HHBUCHCOMP09; 10.2.6.2.1 of cycobc). At the other levels it is refused; from 3.0 on the compiler ends compilation (HHBUCHCOMP09 of 3.0 to 11.0). Wrong values and the directives of files which `cobol.dir` names are refused at every level.
- Tests: `files_in_the_encoding_of_the_sources`, `names_of_files_in_single_quotes_hrcdrhcdir0x`, `equals_in_options_of_cob_cycomp` and `directives_of_cobol_dir_itself_hhbuchcomp09` (`directives.rs`), `rejected_directive_of_cobol_dir_hhbuchcomp09` and `parameters_in_apostrophes_hrcdrhcdir0x` (`mf_directives.rs`), `rejected_directive_of_cobol_dir_hhbuchcomp09` (cobaltite-semantics), `cobol_dir_by_the_encoding_hhbuchcomp09` (cobaltite-project).

**Where the `$` goes.** A line of `$SET`, `$IF`, `$ELSE`, `$END` or `$DISPLAY` of Micro Focus has its `$` in column 7 in fixed and variable format and in column 1 in free format. With the dialect `mf`, such a line with its `$` elsewhere is refused: a program with it is not executed, and an analysis warns of it. Details: [evidence.md](evidence.md#mf-dollar-column).

- Column 7: "the $ character must be in column 7" (HHBUCHCOMP08 of Visual COBOL 11.0); "a dollar ($) in column 7 in fixed-format source, or column 1 in free-format source" (Conditional Compilation, HRLHLHCOMP0J of Enterprise Developer 2.1, dWJcfTu5q8~Ds0KaT3rEyw of Visual COBOL 11.0). Variable format has the areas of fixed format (OBGYGeKWSP4ZyaeXvNcpBQ of Visual COBOL 12.0).
- Column 1 in free format, the indicator area, where `$` marks a "special line (for example, directive, conditional compilation)" (Free Format, qEqyn_rdUHZxTI1S~ofKyA of Visual COBOL 12.0).
- Refused: a `$` in column 8 or further right, also after a tab (column 9 with `SOURCETABSTOP"8"`), an indented `$` in free format, in the source or in a copybook. No page tells what the compiler does with such a line.
- Taken: a sequence number in columns 1 to 6 before a `$` in column 7.
- GnuCOBOL (`gc`) takes the `$` further right in fixed and variable format, as cobc 3.2 does (measured); without a dialect the lines are read so as well.
- An indented line of free format is no directive, as in the tests of Koopa, and as a `$` line of PL/SQL in a block of `EXEC SQL` has it. Outside such a block it is refused for every dialect, never left out without a word: cobc 3.2 takes it as a directive (measured), and no page of Micro Focus tells what its compiler does.
- One rule for the column, `cobsql::dollar_column` of cobaltite-rules, for the reader, the look for `PREPROCESS(cobsql)` before parsing and the semantics. Test `mf_dollar_column` (cobaltite-parser).
- The look before parsing reads the lines of directives in the encoding of the sources (`--encoding`, or that of
  the project). Bytes which are no character of it, and a character which column 72 of fixed format cuts in two,
  are refused with the line and column, not read as U+FFFD (HHBUCHCOMP08; test
  `cobsql_pre_scan_in_shift_jis_and_euc_jp_hhbuchcomp08`, cobaltite-rules).
