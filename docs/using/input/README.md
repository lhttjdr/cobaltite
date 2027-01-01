# Describing the input of a program

The file that describes the input of a program for `cobaltite run` (`ACCEPT`, files, parameters, the date, missing programs), and how `EXEC SQL` is executed: the rules of Pro*COBOL, a real Oracle database, the PL/SQL interpreter, OpenESQL, finding dynamic SQL and the directives of Micro Focus.

Related: [precompilers](../../execution/precompilers.md) · [cics](../../execution/cics.md) · [dli](../../execution/dli.md) · [communication](../../execution/communication.md) · [all docs](../../README.md)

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

The key `format` is the version of the format, as in [rule files](../../execution/semantic-rules.md). Any key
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

ORACLE_HOME in the environment of Cobaltite itself matters for Pro\*COBOL: the options in the `pcbcfg.cfg` of that Oracle count, so the same program can give other results, or be refused, on a machine where it is set. How to see, override or leave out the file: [With ORACLE_HOME set](procobol-options.md#procobol-oracle-home).

Files which the program writes are written. `DISPLAY` is not changed by the description, except for the screen.

## The encoding of the source

`--encoding Shift_JIS` (or `encoding` of a project, or `COBALTITE_ENCODING`) tells the encoding in which the sources and copybooks are read; UTF-8 is the default.

- An encoding which is not known is refused, never read as UTF-8: `--encoding` with "Unknown encoding", and `COBALTITE_ENCODING` with "Unknown encoding in COBALTITE_ENCODING", before any file is read (exit code 2).
- In the language server, a file outside any project and a project without a `cobaltite.toml` refuse their files for such a `COBALTITE_ENCODING`, told once; a project with one tells it in place of the warning of a different encoding ([copybooks in an encoding of their own](#copybook-encodings)).
- An alphanumeric literal has the bytes which it has in the source, also in VALUE, MOVE and comparisons, and `DISPLAY` and the files give the bytes of the items as they are, without converting them.
- N and G literals and `PIC N` of Micro Focus are not changed by this.
- The text of host variables of Pro*COBOL is in the character set of NLS_LANG instead, see [the answers of Pro*COBOL](sqlca.md#the-sqlca-and-the-answers-of-procobol).
- For `SOURCE-ENCODING` and `RUNTIME-ENCODING` of Micro Focus see [compatibility.md](../../dialects/compatibility/README.md).

The columns of fixed and variable format count bytes of the encoding of the source, UTF-8 included, for the dialects MF, IBM and GC, and wherever Pro\*COBOL reads the source. So a katakana of half width takes one column in Shift_JIS and two in EUC, § in Shift_JIS two, é in UTF-8 two and あ three ([evidence.md](../../evidence/micro-focus.md#euc-halfwidth-kana-columns), [evidence.md](../../evidence/README.md#utf8-source-columns)):

- Micro Focus: FLAGEUC, message 1092, a Shift_JIS katakana of half width expands to two bytes in EUC and moves the source code (Visual COBOL 8.0, HRCDRHCDIRCH); a line of variable format has "250 single-byte or 125 double-byte characters" (HRLHLHINTR01U999).
- IBM: a column is "a byte position within a print line or within a reference format line" (Enterprise COBOL 6.4 Language Reference, SC27-8713-03, glossary, p. 809).
- GnuCOBOL: cobc 3.2 counts bytes, measured with `-std=default`, `mf`, `ibm`, `cobol85`, `cobol2002`, `cobol2014`, `rm`, `mvs`, `bs2000`, `xopen`, `ibm-strict`, `mf-strict` and `rm-strict`, and in variable format (`-fformat=variable`).
- Pro\*COBOL: bytes, as the user decided (see [COMP5 and FORMAT](procobol-options.md#comp5-and-format)).
- Copybooks of `COPY` and members of `EXEC SQL INCLUDE` are counted as the program is. So is variable format, whose columns 1 to 6 and 7 are the sequence number and the indicator as in fixed format.
- UTF-8: MF, IBM and GC count its bytes too, not characters and not the widths of Koopa ([evidence.md](../../evidence/README.md#utf8-source-columns)):
  - Micro Focus, on indirect evidence (◐): no page gives the unit of a column of fixed format in a UTF-8 source. Its only measure of a Unicode source line is "256 bytes of source when represented in UTF8 encoding" in free format (Visual COBOL 12.0, `qEqyn_rdUHZxTI1S~ofKyA`; `HRLHLHINTR01U008` from 3.0), and its glossary makes a column the storage of one character of USAGE DISPLAY (`UlZubuEfG3a7MzmmzMWEYg`).
  - IBM: COBOL for Linux on x86 1.2 compiles in the code page of the locale, UTF-8 among them (SC28-3118-01, pp. 201 and 205), and a column is "a byte position" (SC28-3117-01, p. 648). Enterprise COBOL for z/OS reads only EBCDIC sources (SC27-8714-03, p. 353).
  - GnuCOBOL: cobc 3.2 counts bytes of UTF-8 with `-std=default`, `mf` and `ibm`, in fixed and variable format (measured).
  - Pro\*COBOL from 11.1 on still refuses any character of UTF-8 which is not ASCII, and only its message is given for such a line (test `pro_cobol_utf8_non_ascii_still_refused_once`).
  - Tests: `utf8_columns_count_bytes`, `utf8_characters_across_an_area_are_refused` (apps/cobaltite-cli/tests/input.rs), `source_columns_count_bytes_of_utf_8` (crates/cobaltite-cobol), `github_30_full_width_characters` (crates/cobaltite-parser/tests/issues.rs).
- A tab goes to its stop counted in these bytes, so a character of two bytes before a tab takes two of the columns up to the stop ([evidence.md](../../evidence/micro-focus.md#mf-tab-stops-in-bytes)):
  - Micro Focus, on indirect evidence (◐): `SOURCETABSTOP` pads a tab to "the next specified tab position" (HRCDRHCDIRCE), the tabs are expanded before the areas are told (GUID-66D06BD6), and the columns are bytes (HRCDRHCDIRCH).
  - IBM: no page tells how a tab is read; the tab length and tab stops of the project count in its columns, bytes.
  - GnuCOBOL: cobc 3.2 stops a tab at a multiple of 8 counted in bytes of UTF-8 and Shift_JIS, with `-std=default`, `mf` and `ibm` (measured), and has spaces up to there, [in literals too](../other-results.md#a-tab-in-a-literal-of-gnucobol).
  - Tests: `tab_stops_count_bytes_of_the_encoding` (apps/cobaltite-cli/tests/input.rs), `tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce` (crates/cobaltite-core).
- The other dialects (ILE, ACU, RM, FUJITSU, HITACHI, TANDEM, ISO) keep the columns of Koopa in every encoding: one for a character of half width, two for one of full width. No manual of those dialects was found to say.
- The formatter (`cobaltite format`) counts the same columns (docs/using/formatter.md, encodings and widths). The language server needs no column of the reader: the places it gets count characters within a line (tests `definitions_after_euc_half_width_katakana_are_at_the_name` and `definitions_after_utf8_characters_are_at_the_name`, apps/cobaltite-lsp/tests/server.rs).
- Tests: `fixed_format_columns_count_bytes_of_the_encoding`, `byte_columns_in_copybooks_includes_and_variable_format` and `pro_cobol_columns_of_euc_and_shift_jis` (apps/cobaltite-cli/tests/input.rs), `source_columns_count_bytes_of_the_encoding` (crates/cobaltite-cobol), `columns_count_bytes_by_dialect` (crates/cobaltite-grammars).

A program is not executed when the area of some text of a line in fixed or variable format is not known; commands which only read it give a warning instead ([evidence.md](../../evidence/README.md#characters-across-the-end-of-an-area)):

- A character other than a space or a tab across the end of an area: after column 6, 7 or 72 in fixed format, after 6, 7 or 250 in variable format (6 or 7 in a comment line), after 1 in TANDEM. On a line of a block of Pro\*COBOL in fixed format the rule of Pro\*COBOL applies instead ([area ends in a block](procobol-options.md#procobol-block-area-ends)). Tests `characters_across_the_end_of_an_area`, `characters_across_in_copybooks_and_warnings`, `variable_format_ends_at_column_250`.
  - Where the columns are bytes (MF, IBM and GC, Pro\*COBOL), no page found tells in which area the compiler takes a character split so. Micro Focus, searched from Object COBOL 4.1 to Visual COBOL 12.0, says only that the programmer keeps the two halves of a DBCS code together (HRLHLHDBCS01S015; Server Express 4.0 SP2, `lhdbcs01.htm`) and that area B ends at column 72 in bytes (COBCH0570, `qfg1742953180060`); Enterprise COBOL lets no DBCS word, literal or comment run onto the next line (SC27-8713-03, pp. 12, 48, 58 and 117); for GC, cobc 3.2 with `-std=default`, `mf` and `ibm` rejects such a line after column 6 or 7 ("invalid indicator"), and after column 72 keeps the first bytes of the character, which are no character: a word which is not defined outside a literal, compiled into a literal which goes on (measured, in EUC-JP and Shift_JIS as in UTF-8).
  - A character of UTF-8 split so is refused in MF, IBM and GC as well (test `utf8_characters_across_an_area_are_refused`). Micro Focus has no rule for a split sequence of UTF-8; IBM COBOL for Linux on x86 lets no word or literal with a multibyte character run onto the next line (SC28-3117-01, pp. 12 and 48); cobc 3.2 gives "invalid indicator" after column 6 or 7, and after column 72, or 250 in variable format, keeps the first bytes of the character, which are then no character (measured). Cobaltite executes no such bytes.
  - Elsewhere (ILE, ACU, RM, FUJITSU, HITACHI, TANDEM, ISO) the columns of such a character are Cobaltite's own convention, two for one of full width, which no page of these dialects gives. The refusal rests on that convention, not on the pages above.
  - Not refused: the end of column 72 in a comment line (`*` or `/` in column 7), whose text is all comment; a whole line of comment by `*` or a control character in column 1 of Micro Focus (GUID-66D06BD6); an ideographic space (U+3000) across column 72, which is blank on both sides, where no literal is open there: the line leaves none open and is no continuation line. A literal is taken up to column 72, so a space across it inside a literal is refused. A debugging line (`D`) is program text WITH DEBUGGING MODE and is checked.
  - In a block of EXEC SQL in FIXED, Pro\*COBOL refuses such a character with its own message ([COMP5 and FORMAT](procobol-options.md#comp5-and-format)), and only that message is given (test `pro_cobol_refuses_a_character_across_an_area_once`).
- Where the columns are bytes, a character whose bytes are not known, before the end of column 72 (250 in variable format; 7 in a comment line): U+FFFD for bytes which are no character of the encoding (UTF-8 too), a character of JIS X 0212 in EUC-JP (three bytes, which are not encoded back), or one which sequences of different lengths stand for. Such a character is taken when only blanks follow it and it ends before that column however many bytes it has. Test `characters_of_unknown_bytes_in_the_areas`, `characters_of_unknown_bytes_in_variable_format`.
- Where the columns are bytes, fixed and variable format in UTF-16 (`--encoding UTF-16LE`, `UTF-16BE`): no manual tells what a column is there, where a character has two or four bytes. Micro Focus reads such sources (`SOURCE-ENCODING"UTF16"`, GUID-8D8BB85B), and its page says nothing of columns. Its only measure of a Unicode source line is 256 bytes of UTF-8 in free format (Visual COBOL 12.0, `qEqyn_rdUHZxTI1S~ofKyA`). Free format runs. Test `fixed_format_in_utf_16`.

The program text of variable format ends at column 250, counted as the columns above; the text after it is no program text ([evidence.md](../../evidence/README.md#variable-format-column-250)):

- GC: ignored, as cobc 3.2 does (measured with `-fformat=variable` and `-std=default`, `mf` and `ibm`: `'B'` in columns 248 to 250 is displayed, in 251 to 253 not).
- MF: refused. Micro Focus restricts a line of variable format to "250 single-byte or 125 double-byte characters" (HRLHLHINTR01U999; Visual COBOL 12.0, `OBGYGeKWSP4ZyaeXvNcpBQ`), and no page found tells what the compiler does with text after that.
- IBM: refused. IBM has no variable format: its extended source format, whose area B ends at column 252 (COBOL for Linux on x86 1.2, SC28-3117-01, p. 45, `SRCFORMAT`), is another format, which Cobaltite does not support. `SRCFORMAT` in a `PROCESS` or `CBL` statement is refused: it can only be given to cob2, in COBOPT or in a configuration file (SC28-3118-01, p. 284).
- Other dialects: refused, as no page of theirs gives the length of such a line. Pro\*COBOL gives its own message instead (IRECLEN, see [COMP5 and FORMAT](procobol-options.md#comp5-and-format)).
- Not refused: blanks after column 250, and comment lines (`*` or `/` in column 7). A tab counts as the columns it reaches, a copybook as the program; free format has no such end.
- Test `variable_format_ends_at_column_250` (apps/cobaltite-cli/tests/input.rs).

In the dialect IBM a literal with a multibyte character, one of more than one byte in the encoding of the source, is not continued: a continuation line which goes on with such a literal is refused, whether the character is before or after the line break.

- "The following items cannot be continued: ... Alphanumeric literals containing multibyte characters; National literals containing multibyte characters" (COBOL for Linux on x86 1.2, SC28-3117-01, p. 48). Enterprise COBOL 6.4 says the same of DBCS characters (SC27-8713-03, p. 58).
- Literals in hexadecimal notation may be continued; they hold no such character.
- A DBCS literal (`G"`) is not continued either (p. 48), nor a blank line or a comment line between taken as an end (blank lines may be anywhere, SC28-3117-01, p. 51).
- Micro Focus continues a mixed literal, an alphanumeric one with DBCS characters: "A mixed literal cannot be continued across lines. This restriction has been removed" (HRLHLHDBCS01S015). It refuses to continue an N literal, which "can not be split over two lines" (HRLHLHDBCS01S012), and a DBCS literal (`G"`), which "cannot be continued across lines" (HRLHLHDBCS01S013; the same in the Japanese pages up to Visual COBOL 11.0).
- GC continues all of them; cobc 3.2 does (measured, [evidence.md](../../evidence/README.md#utf8-source-columns)).
- Test `ibm_literals_with_multibyte_characters_are_not_continued` (apps/cobaltite-cli/tests/input.rs).

Bytes which are no character of the encoding are told wherever they are read: in the source, a copybook (COPY), a member of `-INC` or `++INCLUDE`, and a member of EXEC SQL INCLUDE. The reader puts one U+FFFD in their place, as Koopa does, so the parse and the raw tree stay as they were.

- The message names the bytes and the encoding at the place of their U+FFFD, the line and column of the parser's other messages: `` BOOK.cpy:1:29: bytes X'8A' are no character of UTF-8, the encoding of the sources (--encoding, or `encoding` of the project) ``.
- Parsing and `check` warn. When executing (`run`, `compile` and every other execution), bytes in program text (areas A and B, literals, pictures, names, copybook text which is no comment) refuse the program, which executes nothing. Bytes in a comment line, an inline comment (`*>`), a comment entry, or the sequence number or identification area cannot change what runs: they stay a warning, whose text ends with "; in a comment, which does not change what runs". Old code often has garbled comments. The same in every dialect.
- `--json` gives it the ID `check.encoding.bytes` ([json.md](../json.md)) and `in`, `comment` or `program`; `analyze` lists it under `bad_bytes` of the unit in the manifest ([graph-export.md](../../ai/graph-export/README.md)). Each file is told once, however often it is copied.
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
- the same in the text of a statement of Pro\*COBOL, but only where the database keeps its bytes ([the same character set as the database](sqlca.md#the-same-character-set-as-the-database)).

A character which the encoding of the source has more than one code for keeps, in a literal, the code which the source has. In Shift_JIS ≒ is X'8790' (NEC row 13) and X'81E0' (JIS X 0208), and 纊 is X'ED40' (NEC-selected IBM extension) and X'FA5C' (IBM extension); decoding makes one character of each pair.

- For Micro Focus the two codes are two characters: DBCS characters are compared by their bytes (HRLHLHDBCS0ZU902, HRLHLHDBCS01S007), and a literal is not converted while RUNTIME-ENCODING is the encoding of the source (SOURCE-ENCODING GUID-8D8BB85B, RUNTIME-ENCODING GUID-12D27CD2). So `MOVE '≒'` of X'8790' does not equal a literal of X'81E0'.
- The reader records the code of each such character by its place, in the source and in every copybook; a literal takes those of its own tokens, through continued literals, COPY and COPY REPLACING. One literal may have both codes.
- This holds in the interpreter for alphanumeric literals in VALUE, 88 values, MOVE, comparisons, DISPLAY, WRITE FROM, `ALL` and 78 constants. Compiled programs and Java take the same bytes from the IR and show and write the same; the text of EXEC SQL is not yet covered.
- The graph of `analyze` tells the two codes apart: a `Statement` whose text has a code which encoding the text does not give has `bytes`, the hex of the text as the source has it ([graph-export.md](../../ai/graph-export/README.md#characters-with-two-codes)).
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
- Tests: `characters_written_as_another_are_not_encoded_whatwg_12_3_2_and_12_2_2` (crates/cobaltite-core), `cics_texts_with_characters_written_as_another_are_refused_whatwg_12_3_2` (crates/cobaltite-interp/tests/cics_names_in_source_encoding.rs), `class_names_in_the_encoding_of_the_source_clbase06` for the name of the encoding in Java (crates/cobaltite-java/tests/names_in_source_encoding.rs). Search record: [evidence.md](../../evidence/README.md#characters-written-as-another).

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
- In ISO-2022-JP the bytes of a kanji are bytes of ASCII after ESC $ B (WHATWG Encoding Standard 12.2.1), so they are no separator, quote or `$` either: `filename_quote_char` `|` around 日, ESC $ B F| ESC ( B, quotes it. A name which keeps a kanji with the byte X'2F' is refused on UNIX when OPEN maps it, before anything is opened: UNIX takes that byte as the separator of folders, so 渥.dat, ESC $ B 0/ ESC ( B .dat, would be another file (`not supported: the file 渥.dat, a character of whose name has the byte X'2F' among its bytes, which UNIX takes as the separator of folders (UFI015 ...`), at every level, as no page tells how such a name is given to UNIX (the point `UFI015`; search in [evidence](../../evidence/README.md#iso-2022-jp-outside-cobsql-t0567)). On Windows the file system gets the UTF-8 of the characters, so the rule does not apply there. An element which `dd_渥` maps is no matter. Tests `mapping_in_bytes_of_the_system_iso_2022_jp_whatwg_12_2_1` (crates/cobaltite-runtime/src/files.rs) and `run_time_names_assign_kanji_with_separator_byte_refused_bkfhfhnameu002`.
- Refused before the statement does anything: a name with bytes which are no character of the encoding, such as `CALL X"81FD"` in Shift_JIS: `not supported: the name of the program: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read`. An item is named in the message (`the name of the program in N`), and so are the variable and the file.
- Compiled programs (`cobaltite compile`) read them the same way and refuse the same names with the same message: the encoding of the source goes into the program. Test cases `names-shift-jis-mf` (CALL and CANCEL of a PROGRAM-ID and an ENTRY in Japanese, by literal and by item, a file in ASSIGN) and `names-shift-jis-oo-mf` (INVOKE of a METHOD-ID in Japanese, the file of a class) in `apps/cobaltite-cli/tests/compile`.
- The names in the area of a CD of the [communication module](../../execution/communication.md) (SYMBOLIC QUEUE, SUB-QUEUE-1 to 3, SOURCE, TERMINAL, DESTINATION) are read in it too, as they are items of 12 character positions (atcomm of Server Express 4.0 SP2). Bytes which are no character of the encoding are refused before the statement asks the message control system: `not supported: the SYMBOLIC QUEUE of INQ: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read`. Names put there (`--started-by`, `--started-by-terminal`, and those of a message received) are written in it; one which the item cannot hold in 12 bytes of the encoding, or with a character which the encoding does not have, is refused rather than cut. The same in compiled programs (test cases `mcs-names-shift-jis` and `mcs-names-euc-jp`); test file `crates/cobaltite-interp/tests/communication_names_in_source_encoding.rs`.
- Not yet: `cobaltite java`.
- Test file `crates/cobaltite-interp/tests/run_time_names_in_source_encoding.rs` (Shift_JIS and EUC-JP).

<a id="placeholders"></a>

**Placeholders which nothing filled in.** `WS-(TAG)-X` in a program is an error unless `COPY REPLACING` or `REPLACE` fills in `(TAG)`: without that, it reads as a difference of three names. This concerns a source with such names which other programs copy and which is checked by itself as a program.

- The message ends with `(TAG) looks like a placeholder which COPY REPLACING or REPLACE fills in, and nothing filled it in: check a source which others copy through a program which copies it`.
- Check the program which copies it, with `--preprocess`, or give the source the extension of a copybook (`.cpy`), as a copybook by itself may have placeholders.
- With `01 WS-(TAG)-X PIC X.` in `REC.cpy`, this gives `WS-A-X`:

  ```cobol
  COPY REC REPLACING ==(TAG)== BY ==A==.
  ```
- Tests: `a_placeholder_which_nothing_filled_in_hrlhlhcomp02` (crates/cobaltite-interp), `the_placeholder_of_the_user_guide_hrlhlhcomp02` (crates/cobaltite-parser).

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

<a id="line-endings"></a>

**A source whose lines all end in CR LF, or all in LF, is read as it is; one which mixes the two, or has a CR which ends no line, is a point of [behaviour no manual settles](../../unspecified-behaviour.md#registered-points), refused by default: `USR001` in the dialects of Micro Focus, `USR002` in the others but GC.** For GC the reading of GnuCOBOL below is the rule.

- The reading of GnuCOBOL: each LF ends a line, with a CR before it or not, and a lone CR ends none. GnuCOBOL 3.2 reads so (measured: LF and CR LF end lines in either kind of file; a lone CR inside a comment line makes the rest of the line comment; a file of CRs only is one line).
- Micro Focus settles it for one format: under `SOURCEFORMAT"TERMINAL"` "the line ends when a carriage-return or new-line is found" (GUID-69AC447D). Such a source is therefore no point; the format itself is refused, as it is not read here (HRCDRHCDIR63).
- For its formats FIXED, VARIABLE and FREE no page of Micro Focus speaks: `USR001`. `--unspecified USR001=unguaranteed` (or `[unspecified]` of `cobaltite.toml`) reads as that page does: a CR, an LF and CR LF each end a line. The warning names the page. A file of CRs only then ends all its lines alike, but as the policy chose, so it gets the warning too (by default it is refused at its first CR).
- The other dialects: ISO leaves lines to the implementor (ISO/IEC FCD 1989:2001, 6 Reference format, rule 1c), and no page of their compilers speaks: `USR002`. `--unspecified USR002=unguaranteed` reads as GnuCOBOL does, with a warning which says that this is not guaranteed.
- The pages of the file handler of Micro Focus are about line sequential files, not source. The search is in [evidence](../../evidence/README.md#the-line-endings-of-a-source-t0411-2026-12-25).
- Refused, `run`, `compile`, `java` and `test` execute and translate nothing of the file. `check`, `lint`, `flow`, `uses` and `layout` tell the refusal as the error of the file and nothing else of it: no diagnostic of a reading which is refused. The place is that of the first other ending or lone CR.
- The reading goes with the dialect of each file, as its encoding does: in a project whose `[[override]]` gives some files another dialect, each file is read and decided with its own (`Dialect::cr_ends_lines`, set for the parse of the file).
- `COBALTITE_LINE_ENDINGS` gives the line endings itself: they are read, and no point is asked, so no warning names GUID-69AC447D for a reading which is not used.
- `analyze`, `export` and `find` read through the backend, which decides it as the command line does: a refused file gives no graph and no index, only the refusal, at its place, as the error of the file. Accepted, it is read as `run` reads it.
- The warning of an accepted point is in the manifest of `analyze`, not in the graph: the list `warnings` of the unit, each as the diagnostic of `check --json` (`id` `USR001`, `kind` `unspecified`, `name`, `class`, `level`, `source`, `position`), and on standard error. The warning `check.source.lone-cr` is there too ([units.md](../../ai/graph-export/units.md)). `export` and `find` write no document, so they tell the warning on standard error.
- `parse`, `query`, `batch`, `unknown` and `dialects` decide it as `check` does: refused, the refusal is all that is told of the file (no tree, hit or row), and the run fails (exit 1, `batch --expected` too). They take no `--unspecified`, so only GC reads such a file there. The parse and the batch of the desktop application decide it too: refused, they show only the refusal; accepted, the warning is among the messages. The text of an editor is read with the reading of a lone CR of its own settings.
- Where a lone CR is read as no end of a line (GC, or `USR002` accepted), one with text after it on its line gets the warning `check.source.lone-cr`. That text is part of the line, so after the indicator of a comment it is comment, though an editor may show it on a line of its own.
- Before, the first ending of a file was the only one, so after a lone LF in a file of CR LF the lines were told one short.
- The places of bytes which are no character of the encoding count lines the same way, with the line endings of `COBALTITE_LINE_ENDINGS` where it is set.
- The language server maps the places of the parser by the lines of the parser, read as the dialect of the file reads them: as GnuCOBOL does, or with a lone CR ending a line where `USR001` is accepted. An editor ends a line at a lone CR too (as the protocol of the language server does), so where a lone CR ends no line, a place after it shows on a later line of the editor. It tells neither `USR001` nor `USR002`.
- `[parser]` `line-endings` of `cobaltite.toml` is `"13-10,10"` by default, which is the reading above (with a lone CR where `USR001` is accepted), and `sticky-line-endings` is false. The tokens of the grammars keep the endings of Koopa (CR LF, CR, LF, sticky).
- Tests:
  - apps/cobaltite-cli/tests/line_endings.rs: `mixed_endings_are_refused_by_default_usr001_usr002`, `mixed_endings_unguaranteed_usr002`, `micro_focus_unguaranteed_ends_lines_at_a_cr_usr001_guid_69ac447d`, `every_command_decides_the_line_endings_usr001_usr002`, `the_refusal_comes_before_the_parse_usr001_usr002`, `a_project_decides_each_file_with_its_dialect_usr001_usr002`, `cobaltite_line_endings_asks_no_point`, `terminal_format_ends_lines_at_a_cr_guid_69ac447d`, `terminal_format_from_outside_guid_69ac447d`, `gnucobol_reads_mixed_endings_as_measured`, `a_copybook_with_mixed_endings_usr002`, `analyze_decides_the_line_endings_usr001`, `export_decides_the_line_endings_usr001`, `parse_and_query_decide_the_line_endings_usr001_usr002` and `bad_bytes_follow_cobaltite_line_endings`.
  - crates/cobaltite-core: `cobol_source_ends_lines_at_lf_and_cr_lf_usr002`, `mixed_endings_and_lone_cr_are_found_usr001`, `micro_focus_ends_lines_at_a_lone_cr_guid_69ac447d` and `reading_checked`; the goldens of Koopa (tests/golden.rs).
  - Others: `indexes_follow_the_lines_of_the_reader` (crates/cobaltite-parser); `mixed_line_endings_usr002` (crates/cobaltite-backend/tests/backend.rs, the defaults of `[parser]`) and `the_parse_of_a_file_decides_the_line_endings_usr001_usr002` (the parse and the batch of the desktop application) and `the_text_of_an_editor_is_read_as_its_settings_say_usr001_guid_69ac447d`; `places_of_the_parser_after_a_lone_cr_and_mixed_endings` and `places_of_the_parser_where_a_cr_ends_a_line_usr001_guid_69ac447d` (apps/cobaltite-lsp).

## The BASIS mechanism of Micro Focus

<a id="the-basis-mechanism"></a>

**Micro Focus: with `PREPROCESS(BASIS)` from outside the source, the file parsed is an edit control file, and what is compiled is its edit of the subject program which its first line names.** Its `INSERT` and `DELETE` statements edit that program by the sequence numbers in columns 1 to 6. The result goes on as any source, through `COPY`, `REPLACE` and the directives, and each line keeps its own file and line for the messages.

- The pages: The BASIS Mechanism, The BASIS Statement, The DELETE Statement and The INSERT Statement (HRLHLHCOMP0C to 0F of Enterprise Developer 2.1 to 11.0; VXx5lDb2L5_aJr7hhpO9UQ, vTyNVv4vLDFqVfCDM8LkGA, XgQvFVBOD_q4sctJW7NFmA and Eyib1hIrzBjB2zK04Q40MQ of Visual COBOL 12.0), and Sequence Numbers (HRLHLHCPRO01U979).
- `BASIS` is the first line. Each statement starts in columns 1 to 66, after an optional sequence number in columns 1 to 6 followed by a space; the identification area is not read.
- Columns are bytes of the source, as in fixed format elsewhere: a double-byte character of Shift_JIS takes two columns.
- A text-name is folded to upper case; a literal is in quotation marks, and one with its folder is read as it is. A literal in apostrophes is an error: the manual has the quotation mark and the apostrophe as two characters (HRLHLHCLANU002) and delimits nonnumeric literals by "quotation marks or apostrophes" (HRLHLHCLANU014F001), so "enclosed in quotation marks" does not say that apostrophes are taken.
- `DELETE` takes numbers of 6 digits and ranges `n-m`, with commas between them; the lines after it go in place of the last line omitted. A `DELETE` wholly in area B which no valid number follows is a COBOL `DELETE`.
- `INSERT n` puts the lines after it after the line numbered `n`; at least one line must follow.
- The statements are in upper case, each on one line, in fixed format only. A statement which breaks these rules is an error at its line, and nothing is compiled.
- Numbers of `INSERT` and `DELETE` not in ascending order give COBCH0019 "BASIS line number sequencing error" (puk1742953141611; HRERRHSERR0Y), and nothing is compiled.
- `COPY` in the edited program finds its copybooks as for the edit control file, the file compiled.
- `PREPROCESS(BASIS)` in a `$SET` is refused, as the BASIS statement must be the first line. Without the directive, `BASIS`, `INSERT` and `DELETE` are not taken, as the pages require it from 5.0 on.

**What no page settles is a point of [behaviour no manual settles](../../unspecified-behaviour.md), refused by default.** Refused, nothing of either file is compiled, and the error names the point and its search.

| Code | What | With `unguaranteed` |
| --- | --- | --- |
| `UDI069` | the mechanism before 5.0 (`MFLEVEL` below 20), whose pages name no directive which turns it on | as from 5.0 on: `PREPROCESS(BASIS)` from outside the source |
| `USR003` | a literal without a folder, or with a relative one | in the working folder |
| `USR004` | the file of a text-name | the name in upper case, with no extension added, in the working folder |
| `USR005` | a number of `INSERT` or `DELETE` which no line of the subject program has | the lines go after the last line with a lower number |
| `USR006` | a subject program, edited by `INSERT` or `DELETE`, whose columns 1 to 6 are not numbers of 6 digits in ascending order | none: refused at every level |
| `USR007` | lines between `BASIS` and the first `INSERT` or `DELETE` | before the first line of the subject program |
| `USR008` | `PREPROCESS(BASIS)` with another preprocessor | the edit first, then the other preprocessor |
| `USR009` | what the compiler makes of a file after COBCH0019, whose severity no page gives | none: refused at every level |
| `USR010` | a source compiled with `PREPROCESS(BASIS)` whose first line is no BASIS statement | compiled as it is |

- The search: [evidence](../../evidence/README.md#micro-focus-the-basis-mechanism-t0483-2026-12-25).
- The levels before 5.0: 3.0 and 4.0 are `MFLEVEL` 19, 5.0 is 20 (`releases/MF.toml` in crates/cobaltite-rules).
- Tests: crates/cobaltite-parser/tests/basis.rs (each statement and each point, at the default level and at another); `micro_focus_basis_and_insert_in_fixed_format_hrlhlhcomp0d` and `micro_focus_library_includes` (crates/cobaltite-parser/tests/dialects.rs); the cases of `PREPROCESS(BASIS)` in crates/cobaltite-rules/src/options.rs; `basis_points_follow_the_policy_of_the_settings_usr007` (crates/cobaltite-backend/tests/backend.rs).

## Keys

`keys` has what is typed for each `ACCEPT` on the screen, which `--dialect MF`
[has](../../dialects/compatibility/screens.md#the-screen-of-micro-focus), and `--dialect GC` [too](../../dialects/compatibility/screens.md#the-screen-of-gnucobol):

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

<a id="digits-of-numbers"></a>
A number keeps all the digits which are written, up to 38, and is refused otherwise.

- With a point or an exponent: `9223372036854775808.0`, `123456789.123456789`, `1.25e1`. Zeros at the end count for nothing, so `12.50` is 12.5.
- An integer without a point has the 64 bits of TOML. A larger one is refused with its line; write it with `.0` at its end.
- A number which needs more than 38 digits, those after the point included, is refused with its line. In `rows` and `sets` of an answer for Pro*COBOL it can be [each NUMBER of Oracle](sqlca.md#numbers), of up to 40 digits.
- The same in Java. Tests: `numbers_keep_their_digits_t0653`, `numbers_of_answers_keep_their_digits_t0653_4_5_4_31`, `numbers_with_too_many_digits_t0653`.

With `CHARSET"EBCDIC"` of Micro Focus texts and numbers are put in EBCDIC, as all data; a text beyond ASCII is
refused before the run starts ([compatibility](../../dialects/compatibility/README.md), `CHARSET"EBCDIC"`).

<a id="texts-of-the-description"></a>
These texts of a description go into the data of a program as the bytes of their characters in the encoding of its source (`--encoding`), as its literals have them. Micro Focus does not convert a literal while RUNTIME-ENCODING is the encoding of the source (GUID-12D27CD2, SOURCE-ENCODING GUID-8D8BB85B), and what a program gets from outside is in that encoding too.

- So with `--encoding Shift_JIS` or `EUC-JP`, `accept = ['日本語']` fills `PIC X(6)`, and equals the literal `"日本語"`; in UTF-8 it has 9 bytes.
- This holds for the values for `ACCEPT` (HRLHLHPDF801), `parm`, whose length counts these bytes (also when the description is read: 11000 kanji fit in Shift_JIS, though they have 33000 bytes in UTF-8), the values of `parameters`, what `calls` set and return (CALL, HRLHLHPDF902, and `LINK` of EXEC CICS), and `environment` (ENVIRONMENT-VALUE, HRLHLHPDF80D). The texts of `cics` are in [cics.md](../../execution/cics.md#values-and-characters).
- A character which the encoding has no code for (한), or more than one (∪ is X'81BE' and X'879B' of Shift_JIS), is refused, naming it, before the program gets anything of it: `not supported: "∪" for the value 1 for ACCEPT has '∪', for which Shift_JIS, the encoding in which the source of the program is read, has no code, or more than one`. `parm` and `parameters` are refused before the program starts.
- `{ hex = "..." }` stays as it is. ASCII has the same bytes in every encoding of a source.
- Compiled programs do the same. So does Java with `parm` and the values of `parameters` (`CobolSql.textBytes`, the same refusals and messages, see [java.md](../../translation/java.md)); it refuses `accept` and `calls`.
- `arguments` (ACCEPT FROM ARGUMENT-VALUE and COMMAND-LINE) go in the same way; one which cannot is refused before the program starts. The arguments of the command line of `cobaltite run` itself stay as the system gives them.
- So do the messages of `communication` (`text` and `segments`), when the message control system is made: `日本語ソ表` has 10 bytes in Shift_JIS.
- So do the texts of `ims`: the segments of `records`, which DL/I gives the I/O area and whose keys it compares with those which the program gives byte by byte, and the `messages`. Their lengths are counted in these bytes: `"表01日本語"` is a segment of 10 bytes in Shift_JIS, of 14 in UTF-8. The basis is that of all these texts, GUID-12D27CD2 on the encoding of `PIC X` data, the I/O area being such data; it says nothing of DL/I itself, and `reference/` has no manual of IMS.
- So do the keys typed for `ACCEPT` on the screen (`keys`, and what is typed on a terminal): `'日本{Enter}'` fills `PIC X(4)`. Left, Right, Backspace and Delete go over whole characters of the encoding, also over 表, X'955C' in Shift_JIS, whose second byte is the backslash of ASCII. No part of a character stays: Backspace while typing over brings back all of what was typed over, and an insert drops all of a character which it pushes beyond the end. A key of the description which the encoding has no code for, or more than one, is refused naming it (`` not supported: "∪" for value 1 of `keys` has '∪', ... ``); one typed on a terminal rings the bell and is not taken.
- ACCEPT of fields on the screen is refused, before anything is typed, for a program whose source is read in ISO-2022-JP, at every level: a kanji there is bytes of ASCII after ESC $ B (WHATWG Encoding Standard 12.2.1), so the escape sequences are bytes of the items, and no page tells where the cursor goes over one or what typing over one does (BKCICIADISS008 tells only that an item takes as many places as bytes, except in encodings such as EUC; GUID-12D27CD2). It is the point `USC047` (`not supported: ACCEPT of fields on the screen, as the source of the program is read in ISO-2022-JP, whose escape sequences are bytes of the items: ...`); the search is in [evidence](../../evidence/README.md#iso-2022-jp-outside-cobsql-t0567). Test `screen_keys_in_iso_2022_jp_refused_bkciciadiss008_guid_12d27cd2`.
- Tests `description_texts_*` (crates/cobaltite-interp/tests/description_texts_in_source_encoding.rs), compiled `description-texts-shift-jis-mf`, `description-parameters-euc-jp-mf`, `description-texts-refused-mf`, `description-arguments-refused-mf`, `description-parm-long-shift-jis-mf`, `description-messages-shift-jis` and `cics-web-texts-shift-jis-mf` (apps/cobaltite-cli/tests/compile); for `ims` and `keys` the tests `ims_texts_*` and `screen_keys_*` (crates/cobaltite-interp/tests/dli_and_screen_texts_in_source_encoding.rs), `texts_in_the_encoding_of_the_source_guid_12d27cd2` (crates/cobaltite-runtime/src/screen.rs), and compiled `dli-texts-shift-jis-mf`, `screens-keys-shift-jis-mf`, `screens-keys-cut-shift-jis-mf` and `screens-keys-refused-mf`; for `communication` also `description-messages-refused-shift-jis`.

## Parameters

Each has the name of a parameter, and either `value` for all of it, or `values` for the items
in it. If these are not all of it, `rest` tells what is in the rest: `"spaces"`,
`"low-values"`, `"initialized"` for zeros in numbers and spaces in all others, or `"unknown"`.
Without that it is an error. With `"spaces"` and `"initialized"` a pointer or an object
reference is NULL. Parameters at the end can be left out; then the program is called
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

A statement for something outside of the program ends it only if an item which it reads has a part
which is not known: DISPLAY and ACCEPT of a screen, EXEC CICS, EXEC DLI, INVOKE, and those for JSON,
XML and messages. What it puts into an item is known. Java does the same for INVOKE, JSON and XML,
and does not translate the others. For INVOKE and for what one CICS task leaves to the next, see
[The SQLCA as a whole](sql.md#the-sqlca-as-a-whole).

A `COMMAREA` is described in the same way, if the program has it after `USING`.
For a program with `EXEC CICS` it is in `cics.commarea` instead.

## CICS

The table `cics` has what `EXEC CICS` gives: files, queues, what comes from the terminal, and more. See [cics.md](../../execution/cics.md).

A program which cancels its abend exit and then says `HANDLE ABEND RESET` gets the next abend at that exit; the task does not end with it. `RESET` reactivates an exit which `HANDLE ABEND CANCEL` canceled, or which CICS made inactive because an abend went there (SC34-7402-00, p. 315). For an exit which has to stay off, leave out the `RESET`: this program shows `exit after LATE`, and without the `RESET` it ends with `the task ends with the abend LATE`.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. RESETS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 CODE-OF-ABEND PIC X(4).
PROCEDURE DIVISION.
    EXEC CICS HANDLE ABEND LABEL(ABEND-EXIT) END-EXEC
    EXEC CICS HANDLE ABEND CANCEL END-EXEC
    EXEC CICS HANDLE ABEND RESET END-EXEC
    EXEC CICS ABEND ABCODE('LATE') END-EXEC
    GOBACK.
ABEND-EXIT.
    EXEC CICS ASSIGN ABCODE(CODE-OF-ABEND) END-EXEC
    DISPLAY 'exit after ' CODE-OF-ABEND
    GOBACK.
```

The same holds in the program which `HANDLE ABEND PROGRAM` names: after its `RESET` the next abend starts it again, with new WORKING-STORAGE (SC34-7401-00, p. 372). So let such a program say `RESET` only under a condition, as here with the code of the abend, or it runs without end. This one shows `cleanup after ORD1` and `cleanup after CLN1`; without the `RESET` it ends with `the task ends with the abend CLN1`.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. ORDERS.
PROCEDURE DIVISION.
    EXEC CICS HANDLE ABEND PROGRAM('CLEANUP') END-EXEC
    EXEC CICS ABEND ABCODE('ORD1') END-EXEC
    GOBACK.
END PROGRAM ORDERS.
IDENTIFICATION DIVISION.
PROGRAM-ID. CLEANUP.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 CODE-OF-ABEND PIC X(4).
PROCEDURE DIVISION.
    EXEC CICS ASSIGN ABCODE(CODE-OF-ABEND) END-EXEC
    DISPLAY 'cleanup after ' CODE-OF-ABEND
    IF CODE-OF-ABEND = 'ORD1'
        EXEC CICS HANDLE ABEND RESET END-EXEC
        EXEC CICS ABEND ABCODE('CLN1') END-EXEC
    END-IF
    EXEC CICS RETURN END-EXEC.
END PROGRAM CLEANUP.
```

## IMS

The table `ims` has what DL/I gives to `EXEC DLI`, `CALL 'CBLTDLI'` and `CALL 'AIBTDLI'`: the PCBs, the databases with their
segments and records, and the input messages. See [dli.md](../../execution/dli.md). The PCBs are the parameters of the program, so such a
description has no `parameters` or `parm`.

### An I/O area which is filled in part

**A `CALL` of DL/I asks only for the bytes which it uses, and only what DL/I writes gets a value.** A message segment needs a value up to its length LL, a segment of a database as many bytes as the DBD has, a segment search argument up to its blank or its `)`. An I/O area which only receives needs none. All of it is asked for before the call does anything. Bytes without a value are the rest of a record after a shorter `READ` and, for Micro Focus, new memory of `CBL_ALLOC_MEM`.

This program sends 5 characters from a record of 40 bytes, of which `READ` filled 9. It shows `YES` and then the line of the message, `DL/I message to PRINTER1: 'HELLO'`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLIES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT TEXTS ASSIGN TO TEXTS.
       DATA DIVISION.
       FILE SECTION.
       FD TEXTS RECORDING MODE V
           RECORD VARYING FROM 5 TO 40 DEPENDING ON REC-LEN.
       01 OUT-SEG.
          05 OUT-LL PIC S9(4) COMP.
          05 OUT-ZZ PIC XX.
          05 OUT-TEXT PIC X(36).
       WORKING-STORAGE SECTION.
       01 REC-LEN PIC 9(4) COMP.
       01 GET-UNIQUE PIC X(4) VALUE 'GU'.
       01 INSERT-SEG PIC X(4) VALUE 'ISRT'.
       LINKAGE SECTION.
       01 IO-PCB PIC X(64).
       01 PRINTER-PCB PIC X(12).
       PROCEDURE DIVISION USING IO-PCB PRINTER-PCB.
           OPEN OUTPUT TEXTS
           MOVE 9 TO REC-LEN OUT-LL
           MOVE LOW-VALUES TO OUT-ZZ
           MOVE 'HELLO' TO OUT-TEXT
           WRITE OUT-SEG
           CLOSE TEXTS
           OPEN INPUT TEXTS
           READ TEXTS
           CALL 'CBLTDLI' USING INSERT-SEG PRINTER-PCB OUT-SEG
           CALL 'CBLTDLI' USING GET-UNIQUE IO-PCB OUT-SEG
           DISPLAY OUT-TEXT(1:3)
           GOBACK.
```

```toml
format = 1
now = 2024-12-31T08:30:05.25+01:00
files = { TEXTS = "texts.dat" }

[ims]
[[ims.pcbs]]
type = "io"
[[ims.pcbs]]
type = "alternate"
name = "PRINTER"
destination = "PRINTER1"
[[ims.messages]]
terminal = "LTERM1"
text = "YES"
```

These programs have another result than in older versions:

| In the program | Older versions | Now |
| --- | --- | --- |
| the example | ends at `ISRT`: `OUT-SEG is used, but READ left it undefined` | `YES`, `DL/I message to PRINTER1: 'HELLO'` |
| the example with `DISPLAY OUT-TEXT` before `GOBACK` | ends at `ISRT` | `YES`, then the run ends there: the message has 3 characters, and the last 31 of `OUT-TEXT` have no value. `MOVE SPACES TO OUT-SEG` before `GU` gives them one |
| `PURG` with an I/O area whose LL is wrong, and an express PCB | the finished message goes out, then the run ends | the run ends, nothing goes out |
| `DLET` without an I/O area; with `OMITTED` for it | the program crashes; the segment is deleted | the run ends: `DLET needs an I/O area`. Name the area of the Get Hold |
| `GU` of the I/O PCB without an I/O area while a message is there, with `mode = "single"` | the replies go out, then the run ends | the run ends, nothing goes out |
| unknown bytes which the program moved into a field of a PCB that DL/I does not set, looked at after `EXEC DLI` | shown as `x"00"` | the run ends at the look |

Micro Focus: **an argument reaches to the end of its record**, so a call can read bytes behind a short item. If these are new memory of `CBL_ALLOC_MEM`, programs which ran end at the `CALL` now ([UCA072](../../unspecified-behaviour.md#registered-points)). `A(1:n)` is a part of such memory in which only these n bytes were filled:

| In the program | Older versions | Now | The way out |
| --- | --- | --- | --- |
| `ISRT` or `PURG` of `A(1:4)` with LL 9 | `x"00"` is sent for the 5 bytes behind | the run ends | fill the memory: 5 blanks are sent |
| `LOG` of `A(1:5)`, up to its code, with LL 9 | `x"00"` is written for the 4 bytes behind | the run ends | fill the memory: 4 blanks are written |
| `ISRT` or `REPL` of a segment of 6 bytes from `A(1:4)` | `x"00"` goes into the database | the run ends | fill the memory: blanks go into the database |
| `CHKP` with an ID, `CHNG` with a destination or a MODNAME in fewer than 8 bytes | the name has `x"00"` at its end | the run ends | fill the memory |
| an area length of `CHKP` or `XRST` in 2 bytes | not looked at | the run ends: the page has 4 bytes | an item of 4 bytes, `PIC S9(9) COMP` |
| the function `GU` in `A(1:2)` | `AD` | the run ends | fill the memory |
| a segment search argument `CUST` in 4 or 8 bytes | `AC`, `AJ` | the run ends | fill the memory |
| a segment search argument without its `)` | `AJ` | the run ends | write the `)`. In filled memory it is `AJ` again |
| a segment search argument which ends with `*Q` | `GL` | the run ends | write the class and a blank behind it, `*QA `. In filled memory it is `GL` again |

"Fill the memory" is `MOVE SPACES TO` the whole record before the program puts its values there. A function, segment, field or operator of which the known bytes fit no name ends with its status as before, and `DLET` with a short area deletes as before.

## OpenTP1

With `[opentp1]` in the description, `cobaltite run` executes part of the `CALL` interface of Hitachi OpenTP1: RPC to
services which the description answers or a service program of the run executes, the main loop of an SPP, transactions,
locks, the message log, user journals, DAM files and TAM tables, the message calls of `CBLDCMCF` on TP1/NET/TCP/IP in an MHP service group ([MCF](#opentp1-mcf)), and the calls of [XATMI and TX](#opentp1-xatmi). Every other program and request code
is refused with its page. Without `[opentp1]`, each call can still be answered as that of a program which is not there
([Calls](#calls)), with the status code in `sets`. The search record is in
[evidence.md](../../evidence/README.md#hitachi-opentp1).

```toml
[opentp1]
atomic-update = true        # the UAP has the transaction attribute (atomic_update), which CBLDCTRN needs
jnl-max-datasize = 32000    # jnl_max_datasize of the system journal service, 32000 where nothing says it

[[opentp1.services]]        # a service which the program calls by CBLDCRPC('CALL    ')
group = "SVGRP"             # data name F, the service group name
name = "GREET"              # data name E, the service name
answer = "HELLO"            # its answer, put into data name J with its length in I; or answer-hex = "C1C2"

[[opentp1.services]]
group = "SVGRP"
name = "SLOW"
status = "00307"            # or a status code of PCBL0114 which OpenTP1 gives instead
atomic-update = false       # atomic_update of the service group; true if no service of the group says it (DEFI0133)

[[opentp1.services]]
group = "SVGRP"
name = "ORDER"
program = "ORDERPGM"        # the PROGRAM-ID of a service program of the run, which is executed (PCBL0030)

[[opentp1.requests]]        # what CBLDCRSV('MAINLOOP') gets, in this order; requests = [] in [opentp1] for none
group = "SPPGRP"            # the group which the run itself is; its services need program
name = "ADDUP"              # the service name
input = "00120034"          # the input for data name A; or input-hex
answer-length = 32          # the room of the client for the answer, data name D; or no-answer = true
in-transaction = true       # the client requests it in its transaction; needs atomic-update in [opentp1]
ends = "commit"             # what the client does with that transaction then, or "rollback"; needed with dam or tam

[[opentp1.dam]]             # a DAM file, a logical file of CBLDCDAM; dam = [] in [opentp1] for none
name = "ACCOUNT"            # data name C, the logical file name
file = "account.dam"        # the file of the host with its blocks
block-length = 504          # 512 times n less 8, 504 to 32760
recoverable = true          # false for damfile -n; then also cacheless = true for -f; or deferred = true for -d
physical-name = "/dam/acct" # what STAT gives as the physical file; needed only for that

[[opentp1.tam]]             # a TAM table of CBLDCTAM; tam = [] in [opentp1] for none
name = "RATES"
file = "rates.tam"          # the file of the host with its records
record-length = 40          # -r of tamcre: a record of the file, with its key
key-length = 4              # -l
key-offset = 0              # -k: the bytes before the key
records = 1000              # -m: the most records of the table
index = "hash"              # or "tree", -t
access = "write"            # -a of tamtable: "read" (the default), "rewrite", "write" or "reclck"
key-in-data = true          # false for -s: the program gets and gives a record without its key
```

A run is one process of OpenTP1, such as a SUP or a client of RPC. The status codes are those of the pages:

- **CBLDCRPC** ('OPEN    ', 'CLOSE   ', 'CALL    '; PCBL0124, PCBL0115, PCBL0114). OPEN again gives 00302, also after an OPEN which failed; CLOSE is called then too and gives 00000. CALL without any OPEN before it gives 00302, a data name C or a request code which is none 00301. C can be 0 (synchronous), 1 (no answer: I and J are not set) or 4 (chained), each also with 32 added. An answer longer than I gives 00309, or 00326 as part of a transaction; one without a byte, or of more than 1 MB, gives 00319. Without an answer, I is ignored, also 0 or more than 1 MB (PCBL0114, (1)). A CALL with 32 added to a service group whose chained RPC (C = 4) is open as part of the transaction gives 00367; the end of the transaction, or a synchronous CALL to the group (without the operand `rpc_extend_function`), ends the chain.
- **An OPEN which failed was called**: this one reading holds for every program. OPEN again gives 00302 and CLOSE 00000; every other program but TXOPEN is refused (`UTP001`), as the codes of CALL (00302), CBLDCLOG (01901) and CBLDCJNL (01105) are for an OPEN which was not called.
- **A CALL is part of the transaction** when it is made in one, without 32, to a group with the transaction attribute (PCBL0114, PROG0061 of 3000-3-D51-A0). After 00311, 00317, 00319 or 00323 to 00326 from such a CALL the transaction can only roll back: C-COMMIT and U-COMMIT give 00902 (PCBL0140, PCBL0144), C-ROLL and U-ROLL 00000.
- **CBLDCADM('COMPLETE')** (PCBL0034): 00000, 01831 for Z not 0, and 01833 once the start was reported complete.
- **CBLDCTRN** ('BEGIN   ', 'C-COMMIT', 'C-ROLL  ', 'U-COMMIT', 'U-ROLL  ', 'INFO    '; PCBL0139 to PCBL0145). BEGIN in a transaction, and a commit or rollback outside one, give 00905; C-COMMIT and C-ROLL start the next transaction, U-COMMIT and U-ROLL do not; INFO gives 00001 in a transaction, 00000 outside; a request code which is none gives 00908.
- **CBLDCLCK** ('GET     ', 'RELALL  ', 'RELNAME '; PCBL0069 to PCBL0071). Only service programs outside the transaction contend (see below), so GET otherwise always locks; with 'TEST  ' it locks nothing. Outside a transaction 00455, a wrong value 00401, nothing locked to release 00456. The end of a transaction releases its locks.
- **CBLDCLOG('PRINT   ')** (PCBL0073): the message ID, the program ID and the text, up to its length or a NUL, go as one line to the messages of the run, without the line header, date and node of the message log file. 01901 without any OPEN before it, 01900 for a wrong message ID, program ID, Z or H, or a length below 1.
- **CBLDCJNL('UJPUT   ')** (PCBL0063): each UJ record goes at the call, as one line, to the messages of the run: `OpenTP1: user journal, UJ code 1, 5 bytes: HELLO`; bytes which are not printable ASCII as `X"00FF"`.
  - That is where the run puts what the system journal file gets. Data name Z, 0 or 1, says only when that file gets it, and a rollback does not take it back, so neither changes the line.
  - 01101 for another Z, a UJ code which is not 0 to 255 or a request code which is none; 01102 for the length 0; 01103 for one above `jnl-max-datasize` - 8, 31992 where nothing says it (システム定義 3000-3-D52-E0, システムジャーナルサービス定義); 01105 without any OPEN before it.

User files, DAM files and TAM tables (3000-3-D55-A0 with the guide 3000-3-D51-A0):

- **What they are.** A DAM file is a file of the host with its blocks one after another, a TAM table one with its records, without anything between them. The tables `[[opentp1.dam]]` and `[[opentp1.tam]]` have the operands of `damfile`, `tamtable` (DEFI0107, DEFI0109) and of the commands `damload` and `tamcre` (OPER0423, OPER0586 of 3000-3-D53-C0). The files have to be there before the run; their lengths and keys are checked then, and nothing is executed if they are wrong. `dam = []` or `tam = []` in `[opentp1]` is for a system without them.
- **When they are written.** What a transaction changes goes to the files when it commits. A rollback, or a run which fails, leaves them as they were. A transaction which is still open when the run ends normally is committed, as OpenTP1 does (PROG0060). Blocks of a DAM file with `recoverable = false` go to the file at once.
  - A commit writes all files of the transaction or none. It opens every one for writing before it changes the first, and puts back what it changed if a later one fails; then the run fails.
  - The run has no journal from which OpenTP1 would recover. If it is killed during a commit, some blocks and records can be new and others old, and files can be left beside a TAM table: `<name>.<process>.old`, a copy of the table before the commit, and `<name>.<process>.new`, which may not be whole. They hinder no later run. A table from which records are deleted is replaced as a whole, so it is the old one or the new one.
  - If a commit fails and a table which it replaced cannot be put back, the old one stays beside it as `<name>.<process>.old`, and the message names it. Blocks and records which are changed in their place have no such copy; the message says so.
- **Two separate runs** have a DAM file or TAM table together only as long as both only read it.
  - Beside a run which updates a file, or locks it for an update, every use of its data by another run is refused at the call, with `which another run has: separate runs can have it together only as long as all of them read it`. So is an update of a file which another run reads. Nothing of the call is done. The refused run fails: what it did not commit is not in the files, and its blocks of a DAM file with `recoverable = false` stay.
  - A run has a file from its first use of it until the run ends, also after a commit or a rollback. No page tells of two systems with one file, so there is no status code for it, and the run does not wait. Start such runs one after the other, or give each one copies of the files.
  - The lock is the one on `<name>.cobaltite-lock` beside the data, by which runs keep files of Micro Focus programs apart too: an OPEN in another run which does not go with it has the status 9/065 (HRLHLHPDFA07). The system frees it however the run ends. It goes by the name: two hard links of one file are not seen as one.
  - A program of GnuCOBOL, IBM or ISO 1985 which has the file in another run as a relative or indexed file goes by the lock too ([61, 93, or the run stops](../other-results.md#a-relative-or-indexed-file-which-another-run-has-open)). One which has it as a sequential file does not look at the lock: do not run it at the same time.
  - Changes of a relative or indexed file of Micro Focus which a killed run left in `<name>.cobaltite-records` are not in the data file. The first call which uses such a DAM file or TAM table is refused, with `has changes of Micro Focus programs which are not in the data file yet, and this program cannot apply them`. Open the file `I-O` and close it in a program of Micro Focus first: that puts the changes into it. A `<name>.cobaltite-records` of a later version, or one which cannot be read, is refused as at an `OPEN`.
  - Where no file can be made beside the data, the run goes on without the lock, and an update gives a warning.
- **CBLDCDAM** (PCBL0039 to PCBL0048): OPEN, CLOS, READ, REWT, WRIT, STAT, and STRT and END for files which are not recoverable.
  - A recoverable file is changed only in a transaction; outside one only READ for reference without a lock is possible, all else gives 01600 (PROG0143).
  - The order of the calls is that of tables 4-1 and 4-3 (PROG0143, PROG0147), which go by the last call for the block: REWT gives 01605 unless that is READ for update, and WRIT of a recoverable block gives it if it is. After READ for update and then for reference REWT gives 01605, and WRIT is possible.
  - STAT needs spaces in H, I, J and K before the call, also before a second STAT; else it gives 01612 (PCBL0046).
  - A descriptor opened in a transaction ends with it (01603 after that).
- **CBLDCTAM** (PCBL0133, PCBL0134, PCBL0137): reading, updating, adding and deleting records, in a transaction only (01721 else). A tree table has the searches by greater and smaller keys, a hash table those for the first and the next record; the other ones give 01729. The request codes V, W, Y and Z are for records of more than 32767 bytes.
- **Locks** contend between the client and its services. A DAM block or file belongs to a branch of the transaction (PROG0146), a TAM record or table to the whole transaction (PROG0155), a DAM file which is not recoverable to the process (PROG0147). A call which does not wait gives 01602 or 01736. One which waits is refused, as for CBLDCLCK.
- **Processes.** A service whose branch used these files keeps its process until the transaction ends (PROG0062), unless the client used a file of the same kind too or `all-linked = true` says that all programs are linked with the resource managers (PROG0063).
- **MAINLOOP.** With `dam` or `tam`, a request with `in-transaction` needs `ends`, as the client decides what the files have after it.
- **SELECT.** An OPEN of such a file as a file of COBOL is refused: only the calls of OpenTP1 use it.

Keys of `[opentp1]` for them, all optional. `tam_tbl_lock_mode` has no key, as a program cannot see it, nor has `dam_ex_refer_read`, which is `none` here.

| key | operand of the system definition | values, the default first | what it is for |
| --- | --- | --- | --- |
| `dam-update-block` | `dam_update_block` (DEFI0104) | 8, 1..32768 | how many blocks a transaction, or a process with files which are not recoverable, can read for update and write; more give 01613 or 01648 |
| `dam-update-block-over` | `dam_update_block_over` (DEFI0104) | `"error"`, `"flush"` | `"flush"`: only blocks read for update and not yet rewritten count |
| `dam-transaction-access` | `dam_transaction_access` (DEFI0104) | `"branch"`, `"global"` | `"global"`: the branches of a transaction share their DAM locks; a lock of the whole file gives 01600 |
| `tam-cbl-level` | `tam_cbl_level` (DEFI0108) | 0, 1, 2 | 0: a locked record is waited for; 1: 01736; 2: data name I of the call decides |
| `all-linked` | (PROG0063) | `false`, `true` | every program is linked with the resource managers of DAM and TAM |

Service programs, those of a service with `program`:

- **What it gets and gives** (PCBL0030, PCBL0114). It is called with the input, its length, the area for the answer and the length which the client gave for it. What it puts into the last two goes back into data names J and I. A length above I gives 00309 (00326 as part of a transaction), one below 1 or above 1 MB 00319, and J and I keep their values. RETURN-CODE is not looked at.
- **RPC without an answer** (C = 1) executes it too, at the CALL, so that what it displays always comes at the same place. It has no area for an answer and no length.
- **A service group is a process of its own** (PCBL0114, (9)): its programs have storage, EXTERNAL records and files of their own. The storage stays from one service to the next, but for an INITIAL program (PCBL0030). Its files are closed at the end of the run.
- **Its main program is not executed** and needs not be among the sources. PCBL0029 lets it initialize the process before CBLDCRSV('MAINLOOP'); that does not happen, and the messages of the run say so where the process starts: `OpenTP1: the process of the service group SVGRP starts without its main program: …`
- **A file which one process has open** and another one opens too (USING and GIVING of SORT count as well): two processes which only read it share it. Else, with Micro Focus from Net Express 3.0 and Server Express 1.0 on, the second OPEN has the status 9/065, as within one run unit ([Two files of Micro Focus open on one path](../../dialects/compatibility/execution.md#two-files-of-micro-focus-open-on-one-path)). With other versions and dialects the run is refused there. Closed files are there for all.
  - With `AUTOLOCK`, `FILESHARE`, `MS`, `LOCK MODE` or `SHARING` the processes have the file together where one run unit could, and lock its records against each other: a record which one has locked gives another one 9/068 ([Locks for records](../../dialects/compatibility/execution.md#locks-for-records-of-micro-focus)).
  - A lock stays when the service program comes back. It goes with the next I/O of its own process on that file other than `START`, or, where the file locks several records at a time (`LOCK ON MULTIPLE RECORDS`), only with `UNLOCK`, `COMMIT`, `ROLLBACK` or `CLOSE` of its own process (HRLHLHPDF209). What another process does frees nothing.
  - `READ WITH WAIT`, or a `READ` with `RETRYLOCK`, of a record which another process has locked is refused: that process goes on only when this one gives back control, so it would wait for ever. Without them the status is 9/068.
  - `SORT` with `USING` of a file which another process has open to write is refused with these settings.
- **A service program which fails** ends the run, with its position. OpenTP1 would end the process and go on: the client gets 00307, 00314 where its `watch_time` has no limit, or 00378 with the operand `rpc_extend_function` (PCBL0114, (3) and (7)), and nothing for C = 1. A `status` in the description of the service gives a client such a code.
- **Transactions.** Called as part of the client's transaction, it is a branch of that: INFO gives 00001, BEGIN and all other ends 00905, and U-ROLL 00000, after which the transaction can only roll back (PCBL0139 to PCBL0145). Otherwise it is outside and can have a transaction of its own.
- **A CALL in a transaction which can already only roll back** executes the service and gives 00000, as in any other. That is our reading: PCBL0114 tells of no other code for it.
- **Locks** belong to the whole transaction (PCBL0069). A service outside it contends with the clients which called it: GET with NOWAIT gives 00450, unless both only read; one which waits is refused, as the run goes on with the client only after the service and has no time of the lock service.
- **One process for a group**, `parallel_count` = 1 as where nothing sets it (DEFI0133). A CALL which needs a second one is refused: to a group which executes a service that waits (PROG0044), which a chained RPC keeps (PROG0043), or which is part of the transaction after a call without an answer or in more than one branch, those of all CALLs of a chained RPC counted together (PROG0062, PROG0063). RPC without an answer could wait for the process, but the run executes it only at the CALL and refuses it then.

CBLDCRSV('MAINLOOP') (PCBL0129), for a run which is an SPP (PCBL0029):

- It executes the service programs of `[[opentp1.requests]]` in their order, in the process of the main program, and then gives 00000, as if the end of the SPP was asked for. All requests are for one group.
- What each request gives its client goes to the messages of the run: `OpenTP1: the service ADDUP of the group SPPGRP gives its client 00000, 5 bytes: HELLO`; bytes which are not printable ASCII as `X"00FF"`.
- 00302 without OPEN before it, or when it was called already; 00301 for a data name C which is not 0 or a request code which is none.

<a id="opentp1-mcf"></a>MCF on TP1/NET/TCP/IP, the message calls of `CBLDCMCF` (PCBL0074 to PCBL0105; the forms of the message calls are those of TP1/NET/TCP/IP, TCPI0068 to TCPI0086). A run which is an MHP service group has its main program call `CBLDCRPC('OPEN    ')`, `CBLDCMCF('OPEN    ')`, `CBLDCMCF('MAINLOOP')`, `CBLDCMCF('CLOSE   ')` and `CBLDCRPC('CLOSE   ')` (PCBL0029). `CBLDCMCF('MAINLOOP')` gets the messages of `[[opentp1.mcf-messages]]` in their order; for each, the MHP service program of its application (`[[opentp1.mcf-applications]]`) runs in the process of the run, without parameters and with the transaction attribute of `[opentp1]` (`atomic-update`; PROG0112 of 3000-3-D51-A0).

- **Calls executed.** `OPEN`, `CLOSE`, `MAINLOOP`, `RECEIVE`, `SEND`, `REPLY`, `COMMIT`, `ROLLBACK` with `'RTN '`, `CONTEND`, `TEMPGET` and `TEMPPUT` (PCBL0077, PCBL0078, PCBL0079, PCBL0081, PCBL0082, PCBL0083, PCBL0085, PCBL0087, PCBL0088, PCBL0096, PCBL0097; TCPI0068, TCPI0069, TCPI0071, TCPI0073). Every other request code is refused with its page (PCBL0075 to PCBL0105), and every protocol other than TCP/IP is refused when the description is read.
- **The description.** `[[opentp1.mcf-applications]]` has `name` (1 to 8 ASCII letters and digits, the application name; PROG0106), `program` (the PROGRAM-ID of its MHP service program; PCBL0031), `type` (`"noans"`, `"ans"` or `"cont"`, the application type; PROG0104) and, for `"cont"`, `tempsize` (bytes of its temporary memory, 1 to 32000; 4096 where the description does not say it; PCBL0096). `[[opentp1.mcf-terminals]]` has `name` (1 to 8 ASCII characters, a logical terminal; TCPI0069), `protocol` (only `"tcp/ip"`, the default; TCPI0068 to TCPI0086) and `reply` (`true` for a connection with `replymsg`, which REPLY needs; default `false`; TCPI0071). `[[opentp1.mcf-messages]]` has `application`, `terminal` (the input logical terminal, data name P), `data` or `data-hex` (one segment, at most 1 MB; TCPI0069), and optionally `date` (YYYYMMDD) and `time` (HHMMSS00); where they are omitted, `now` of the description gives data names E and F of RECEIVE. `mcf-messages = []` is for none. `[opentp1]` needs `atomic-update` with these tables.
- **MHPs for MCF events are not carried out.** MCF starts them itself, and what they receive has values which the description does not give, such as the connection name, the service group and the identifier of the transaction branch (tables 5-4 and 5-5 of 5.2.4 of 3000-3-D70-60).
  - **When an event comes.** An `"ans"` or `"cont"` MHP which ends without REPLY, and an MHP of any type, `"noans"` too, whose transaction rolls back at its end, give `ERREVT3`, or `ERREVT2` before RECEIVE of the first segment (3.7.1 (3) and 3.10 of 3000-3-D51-A0). An MHP for the event can send messages, and can go on with a continuation query response (2.3.5 (6)(a) of 3000-3-D70-60).
  - **The system has no MHP for any event:** write `mcf-events = []` in `[opentp1]`. The run goes on with the next message, and a continuation query response ends there (2.3.5 (6)(b)). It is also that of a system which does not schedule the MHP again (`reschedulecnt` 0, the default; 3000-3-D52-E0) and checks that an `"ans"` MHP replies (`replychk=yes` of `mcfaalcap`, the default; 3000-3-D70-60).
  - **The system has one, or you do not know:** leave `mcf-events` out. The run stops where such an end comes (`… ended without REPLY, which gives the MCF event ERREVT3 …`); what happens after it is not carried out.
  - **An application named after an event** needs `kind`, as `kind` of `mcfaalcap` (3000-3-D52-E0): `kind = "user"` for an application of your own, which runs like any other. `kind = "mcf"`, the MHP of the event, is refused before anything is executed; take it out to run the other applications. The names are `ERREVT1` to `ERREVT4`, `ERREVTA`, `SERREVT`, `SCMPEVT`, `CERREVT`, `VERREVT`, `COPNEVT`, `VOPNEVT`, `CCLSEVT`, `VCLSEVT` (3.10 of 3000-3-D51-A0), `RHLDEVT` and `MDELEVT` (5.2.1 of 3000-3-D70-60).
  - **SEND which asks for `SCMPEVT`**, the event of a message sent, stops the run before the message is put out, unless `mcf-events = []` is there, with which the bit has no effect. Data name V asks for it with the bit `X"10"` of one byte (pp. 238 and 239 of 3000-3-D70-60): byte 8 of format 1 and byte 2 of format 2 on AIX and HP-UX, byte 5 and byte 1 on Linux and Windows. The description does not tell the platform, so either byte counts. LOW-VALUE and spaces do not ask for it.
  - **The other events**, such as `COPNEVT` for a connection, do not stop the run: it does not show what their MHPs do.
- **RECEIVE** (TCPI0069): `'FRST'` gives the segment in W, its length in U (format 2: length + 4), the terminal in P, and the date and time in E and F. Data name G is the length of the area for the segment: format 1 holds G-8 bytes of data (W starts at byte 12, after U and V) and the third parameter needs 4+G bytes; format 2 holds G-4 bytes (at most 32763) and needs G bytes. A longer segment is truncated with 72013; 72036 when G is below 9 (format 1) or 5 (format 2); 72025 for another C, 72016 for D, N, T or M7, and 72024 for O. A second `'FRST'` gives 71000; `'SEG '` after the single segment 71001, and after that any call 72000, as before `'FRST'`. Data names H to M3, R, and M4 to M6 which the page asks to be spaces or 0 are refused as UTP031 when they are not.
- **SEND** (TCPI0073) and **REPLY** (TCPI0071): format 1 has U 9(9) COMP, V X(8) and W at byte 12; format 2 (`M7 = '2'`) has U 9(4) COMP, V X(2) and W at byte 4, U the length + 4. The segment goes to the messages of the run at the commit or at the end of the MHP without rollback: `OpenTP1: MCF SEND to TERM1, 5 bytes: HELLO` or `OpenTP1: MCF REPLY to TERM1, 5 bytes: HELLO`; bytes which are not printable ASCII as `X"00FF"`. SEND needs a terminal of `mcf-terminals` and RECEIVE before it; REPLY needs a terminal with `reply = true`, an application which is not `"noans"`, and RECEIVE before it (72000, 72001). M4 = 16 raises the limit to 1048576 bytes (72016 with format 2, 71002 above the limit); 72041 for U 0 or negative (format 2: 0 to 4); 72026 H, 72020 I, 72016 for J, M1, M4, M7, N or T of SEND, 72017 K, 72019 M6, 72024 for O of SEND. Data names C, D, G, L, M2, M3 and M5 which their TCP/IP pages ask to be spaces or 0 (and J, M1, O, P and Q of REPLY, Q and R of SEND) are refused as UTP031 when they are not. Data name R of REPLY is the next-start application: 72011 when an application not of type `"cont"` sets it, 72045 for an application of another type named by it, 72046 for another than the first such name, 72047 for one not in `mcf-applications`, and 72044 after CONTEND.
- **COMMIT** (PCBL0078) is only for `"noans"` with `atomic-update = true` after RECEIVE: it commits, starts the next transaction and gives 00000, or 70906 when the transaction could only roll back and then sends nothing which SEND and REPLY put out (PROG0107); another call gives 72000. **ROLLBACK** (PCBL0087) with `'RTN '` rolls back and returns 00000 with a new transaction; `'RTRY'` and `'NRTN'` are refused as not executed, as the MHP process ends or is rescheduled; 72027 C, 72016 D, 72000 before RECEIVE or without the transaction attribute.
- **CONTEND, TEMPGET and TEMPPUT** (PCBL0079, PCBL0096, PCBL0097; TCPI0068) are for `"cont"`. Temporary memory has `tempsize` zero bytes at the start and is kept by logical terminal until the continuation query response ends: by CONTEND, by an MHP which ends without REPLY, or by one whose transaction rolls back at its end (3.6.6 (3) and (4) of 3000-3-D51-A0). ROLLBACK with `'RTN '` cancels TEMPPUT and CONTEND of the MHP: the response goes on with the data as it was before (PCBL0087; 2.3.5 (4)(d) of 3000-3-D70-60). 72101 for another type, 72106 before RECEIVE, 72000 CONTEND before RECEIVE, 72107 CONTEND twice or these calls after CONTEND, 72111 CONTEND after REPLY with a next-start application, 72105 TEMPPUT before TEMPGET, 72035 for a TEMPPUT length below 1 (format 2: not above 6) or above `tempsize`, 72013 when TEMPGET truncates, 72036 for G below 9 (format 1) or 7 (format 2), and 72016 for N or S. Data names C, D, H to M6 and O to R which the pages ask to be spaces or 0, M7 of TEMPGET and TEMPPUT which is not `'1'` or `'2'`, and G of TEMPPUT which is not 0 are refused as UTP031 when they are not.
- **Transactions.** With `atomic-update = true`, each MHP service program is a transaction of its own: an `"ans"` or `"cont"` service which ends without REPLY rolls back (PROG0104); otherwise it commits unless the transaction can only roll back. Without the transaction attribute COMMIT and ROLLBACK give 72000.
- **In a service program of an SPP**, RECEIVE, REPLY, COMMIT, ROLLBACK, CONTEND, TEMPGET and TEMPPUT give 72000, as CBLDCMCF RECEIVE cannot be called there; SEND gives 72000 outside a transaction and is refused as not executed in one. CBLDCTRN in the service function of an MHP is refused as UTP007 (PROG0112 of 3000-3-D51-A0). A message call in the main program, outside the service function of an MHP, gives 72000, as the pages give for a UAP which is not an MHP (PCBL0078, PCBL0087; TCPI0068, TCPI0071, TCPI0073).

An example, `mhp.toml`:

```toml
format = 1
[opentp1]
atomic-update = true

[[opentp1.mcf-terminals]]
name = "TERM1"
reply = true

[[opentp1.mcf-applications]]
name = "GREET"
program = "GREETPGM"
type = "ans"

[[opentp1.mcf-messages]]
application = "GREET"
terminal = "TERM1"
data = "WORLD"
date = "20261228"
time = "12345600"
```

The main program, `MHP.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MHPMAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RPC-AREA.
          02 RPC-CODE PIC X(8).
          02 RPC-STATUS PIC X(5).
          02 FILLER PIC X(3).
          02 RPC-C PIC S9(9) COMP VALUE 0.
       01 MCF-OPEN-CLOSE.
          02 OC-CODE PIC X(8).
          02 OC-STATUS PIC X(5).
          02 FILLER PIC X(3).
          02 OC-C PIC S9(9) COMP VALUE 0.
          02 OC-D PIC X(12) VALUE LOW-VALUE.
       01 MCF-MAIN.
          02 MM-CODE PIC X(8) VALUE 'MAINLOOP'.
          02 MM-STATUS PIC X(5).
          02 FILLER PIC X(3).
          02 MM-C PIC X(16) VALUE LOW-VALUE.
       PROCEDURE DIVISION.
           MOVE 'OPEN    ' TO RPC-CODE
           CALL 'CBLDCRPC' USING RPC-AREA
           MOVE 'OPEN    ' TO OC-CODE
           CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
           CALL 'CBLDCMCF' USING MCF-MAIN
           DISPLAY 'MCF ' MM-STATUS
           MOVE 'CLOSE   ' TO OC-CODE
           CALL 'CBLDCMCF' USING MCF-OPEN-CLOSE
           MOVE 'CLOSE   ' TO RPC-CODE
           CALL 'CBLDCRPC' USING RPC-AREA
           STOP RUN.
```

The service program, `GREETPGM.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GREETPGM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 MCF-RECV.
          02 MF-CODE PIC X(8).
          02 MF-STATUS PIC X(5).
          02 FILLER PIC X(3).
          02 MF-C PIC X(4) VALUE 'FRST'.
          02 FILLER PIC X(4).
          02 FILLER PIC X(8).
          02 FILLER PIC X(8).
          02 MF-G PIC S9(9) COMP VALUE 1024.
          02 MF-H PIC X(4) VALUE SPACES.
          02 FILLER PIC X(4).
          02 FILLER PIC X(4).
          02 FILLER PIC X(4).
          02 FILLER PIC X(8).
          02 FILLER PIC X(4).
          02 FILLER PIC X(8).
          02 FILLER PIC X(4).
          02 MF-M4 PIC S9(9) COMP VALUE 0.
          02 MF-M5 PIC S9(9) COMP VALUE 0.
          02 FILLER PIC X(1).
          02 MF-M7 PIC X(1) VALUE '1'.
          02 FILLER PIC X(14) VALUE LOW-VALUE.
       01 MCF-ID2.
          02 FILLER PIC X(4) VALUE SPACES.
          02 MF-TERM PIC X(8) VALUE SPACES.
          02 FILLER PIC X(8) VALUE SPACES.
          02 FILLER PIC X(8) VALUE SPACES.
          02 FILLER PIC X(28) VALUE LOW-VALUE.
       01 MCF-SEG.
          02 MF-U PIC S9(9) COMP VALUE 0.
          02 FILLER PIC X(8) VALUE LOW-VALUE.
          02 MF-DATA PIC X(1024) VALUE SPACES.
       PROCEDURE DIVISION.
           MOVE 'RECEIVE ' TO MF-CODE
           CALL 'CBLDCMCF' USING MCF-RECV MCF-ID2 MCF-SEG
           IF MF-STATUS = '00000'
               MOVE 'REPLY   ' TO MF-CODE
               MOVE SPACES TO MF-C MF-TERM
               MOVE 0 TO MF-G
               MOVE 'EMI ' TO MF-H
               MOVE 5 TO MF-U
               MOVE 'HELLO' TO MF-DATA
               CALL 'CBLDCMCF' USING MCF-RECV MCF-ID2 MCF-SEG
           END-IF
           EXIT PROGRAM.
```

The command and what it shows:

```
cobaltite run --preprocess --dialect MF --input mhp.toml MHP.cbl GREETPGM.cbl
```

It displays `MCF 00000` and writes `OpenTP1: MCF REPLY to TERM1, 5 bytes: HELLO` to the messages.

<a id="opentp1-xatmi"></a>XATMI and TX, the calls of X/Open (PCBL0163 to PCBL0188): TPCALL, TPSVCSTART, TPRETURN and all calls of TX are executed. The copy files of their areas are built in, with TPRETURN, which ends a service program. A program which uses them needs in its description:

- **For TPCALL**, each service in `[[opentp1.xatmi-services]]`, and the length of each record of X_COMMON in `[[opentp1.records]]`; the run knows neither from the program.
- **For TX**, `atomic-update`, unless the program calls TXOPEN.
- **For TXINFORM with `xatmi-services`**, `trn-expiration-time`: OpenTP1 wants another value than 0 for XATMI (PROG0190). Without `xatmi-services` it is 0 where nothing says it.

An example, `orders.toml`:

```toml
format = 1

[opentp1]
atomic-update = true           # the UAP has the transaction attribute, so that it need not call TXOPEN
trn-expiration-time = 180      # trn_expiration_time: what TXINFORM gives until TXSETTIMEOUT; not 0 with XATMI

[[opentp1.records]]            # a record of X_COMMON
subtype = "order"              # its SUB-TYPE
length = 14                    # its bytes

[[opentp1.xatmi-services]]
name = "STOCK"                 # SERVICE-NAME, 1 to 15 characters; one service only has it
group = "STOCKGRP"             # its service group, which has no services of CBLDCRPC
accepts = ["X_COMMON order"]   # the types of its service clause; ["ALL"] for ALL, [] for void
program = "STOCKPGM"           # the PROGRAM-ID of a service program of the run
atomic-update = true           # of the service group, as for CBLDCRPC; true where nothing says it

[[opentp1.xatmi-services]]
name = "PRICE"
group = "PRICEGRP"
accepts = ["X_OCTET"]
answer = "000980"              # what the service gives, without a program; or answer-hex
type = "X_OCTET"               # its type, X_OCTET where nothing says it; or "X_COMMON order"
appl-code = 0                  # APPL-RETURN-CODE, 0 where nothing says it
fail = false                   # true: TPESVCFAIL

[[opentp1.xatmi-services]]
name = "CLOSED"
group = "CLOSEDGRP"
accepts = ["ALL"]
status = "TPESYSTEM"           # or TPENOENT, TPEOS, TPEPROTO, TPESVCERR, TPETIME
rollback-only = true           # only with TPESYSTEM, and needed there: whether the transaction can only roll back then
```

The client, `CLIENT.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CLIENT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 RPC-AREA.
          02 RPC-CODE PIC X(8).
          02 RPC-STATUS PIC X(5).
          02 FILLER PIC X(3).
          02 RPC-FLAGS PIC S9(9) COMP VALUE 0.
       01 TX-RETURN-STATUS.
          COPY TXSTATUS.
       01 TPSVCDEF-REC.
          COPY TPSVCDEF.
       01 ORDER-TYPE.
          COPY TPTYPE.
       01 ORDER-REC.
          02 ORDER-ITEM PIC X(10) VALUE 'APPLES'.
          02 ORDER-COUNT PIC 9(4) VALUE 12.
       01 REPLY-TYPE.
          COPY TPTYPE.
       01 REPLY-REC.
          02 REPLY-ITEM PIC X(10).
          02 REPLY-COUNT PIC 9(4).
       01 TPSTATUS-REC.
          COPY TPSTATUS.
       PROCEDURE DIVISION.
           MOVE 'OPEN' TO RPC-CODE
           CALL 'CBLDCRPC' USING RPC-AREA
           CALL 'TXBEGIN' USING TX-RETURN-STATUS
           INITIALIZE TPSVCDEF-REC ORDER-TYPE REPLY-TYPE TPSTATUS-REC
           MOVE 'STOCK' TO SERVICE-NAME
           MOVE 'X_COMMON' TO REC-TYPE OF ORDER-TYPE
           MOVE 'order' TO SUB-TYPE OF ORDER-TYPE
           MOVE 14 TO LEN OF ORDER-TYPE LEN OF REPLY-TYPE
           CALL 'TPCALL' USING TPSVCDEF-REC ORDER-TYPE ORDER-REC
               REPLY-TYPE REPLY-REC TPSTATUS-REC
           IF TPOK
               CALL 'TXCOMMIT' USING TX-RETURN-STATUS
               DISPLAY 'LEFT ' REPLY-COUNT
           ELSE
               CALL 'TXROLLBACK' USING TX-RETURN-STATUS
               DISPLAY 'NO STOCK'
           END-IF
           MOVE 'CLOSE' TO RPC-CODE
           CALL 'CBLDCRPC' USING RPC-AREA
           STOP RUN.
```

The service program, `STOCKPGM.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOCKPGM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 STOCK-LEFT PIC 9(4) VALUE 100.
       01 TPSVCDEF-REC.
          COPY TPSVCDEF.
       01 TPTYPE-REC.
          COPY TPTYPE.
       01 DATA-REC.
          02 ORDER-ITEM PIC X(10).
          02 ORDER-COUNT PIC 9(4).
       01 TPSTATUS-REC.
          COPY TPSTATUS.
       01 TPSVCRET-REC.
          COPY TPSVCRET.
       PROCEDURE DIVISION.
           MOVE 14 TO LEN
           CALL 'TPSVCSTART' USING TPSVCDEF-REC TPTYPE-REC DATA-REC
               TPSTATUS-REC
           MOVE 0 TO APPL-CODE
           IF ORDER-COUNT > STOCK-LEFT
               SET TPFAIL TO TRUE
           ELSE
               SUBTRACT ORDER-COUNT FROM STOCK-LEFT
               MOVE STOCK-LEFT TO ORDER-COUNT
               SET TPSUCCESS TO TRUE
           END-IF
           COPY TPRETURN.
```

The command:

```
cobaltite run --preprocess --dialect MF --input orders.toml CLIENT.cbl STOCKPGM.cbl
```

It displays:

```
LEFT 0088
```

What the calls do:

- **TPCALL** (PCBL0168) gives TP-STATUS, and with TPOK and TPESVCFAIL the answer, its type and LEN, and APPL-RETURN-CODE. An answer longer than LEN of OTPTYPE-REC is cut, with TPTRUNCATE. With the other statuses only TP-STATUS changes.
  - TPEINVAL is for a flag which is not 0 or 1, no SERVICE-NAME, LEN below 1 of OTPTYPE-REC, and a negative LEN of the input.
  - TPESYSTEM is for a type which the service does not take; a transaction can then only roll back, also with TPNOTRAN. Only a REC-TYPE of SPACES is no type and sends no data: LOW-VALUES, or a name after a space, is a wrong type.
  - TPEOTYPE is for TPNOCHANGE and an answer of another type, and TPETRAN for a group with `atomic-update = false` called with TPTRAN in a transaction.
- **A service program** (PCBL0176, PCBL0174) has no parameters. It calls TPSVCSTART first, which gives it the input, and ends with TPRETURN, after which only EXIT PROGRAM or GOBACK can come. If it ends without TPRETURN, the client gets TPESVCERR. Its process is as [above](#opentp1) for CBLDCRPC: storage and files of its own, one process for a group, no main program.
- **Transactions.** With TPTRAN the service is a branch of the client's transaction. TPESVCFAIL, TPESVCERR and TPEOTYPE from it make the transaction only roll back: TXCOMMIT gives TX-ROLLBACK. With TPNOTRAN, or outside a transaction, the service can have a transaction of its own.
- **TX** (PCBL0180 to PCBL0188). The transactions are those of CBLDCTRN, so CBLDCRPC, CBLDCLCK, CBLDCDAM and CBLDCTAM join them.
  - TXOPEN before CBLDCRPC('OPEN    ') gives TX-ERROR (PROG0197). A UAP which calls it needs no transaction attribute (PROG0196); without both, and after TXCLOSE, the other calls give TX-PROTOCOL-ERROR.
  - TXBEGIN and TXCLOSE in a transaction, TXCOMMIT and TXROLLBACK outside one, and TXCOMMIT in a branch give TX-PROTOCOL-ERROR. TXROLLBACK in a branch makes the transaction only roll back.
  - In an MHP, that is in its service program and in the main program which calls CBLDCMCF('MAINLOOP'), a transaction is not controlled with TX, and TPCALL is not to be called (table 4-2, PCBL0163). TXCLOSE, TXCOMMIT, TXROLLBACK, TXINFORM, TXSETCOMMITRET, TXSETTIMEOUT and TXSETTRANCTL give TX-PROTOCOL-ERROR there, as does TXBEGIN in the transaction of the message; TPCALL gives TPEPROTO. They change nothing, and the transaction of the message goes on. End it with CBLDCMCF('COMMIT  ') or CBLDCMCF('ROLLBACK').
  - TXSETTRANCTL with TX-CHAINED makes TXCOMMIT and TXROLLBACK begin the next transaction. TXSETCOMMITRET takes TX-COMMIT-COMPLETED only, and gives TX-NOT-SUPPORTED for the other value.
  - TXINFORM gives 1 in a transaction and 0 outside. XID-DATA has the numbers of the transaction and of the branch in the run, not an identifier of OpenTP1.
  - TRANSACTION-STATE is TX-ROLLBACK-ONLY in a branch which called TXROLLBACK, also in the next CALL of a chained RPC, and in the client which began the transaction. In a branch which another branch made only roll back, no page tells it, and TXINFORM stops the run (`UTP033`).
- **Time limits are not observed**: neither TRANSACTION-TIMEOUT nor the blocking timeout ends anything. `status = "TPETIME"` gives a client the blocking timeout.

What stops the run:

- **Before it starts**: a `program` which is not among the programs of the run, or is the one it starts with; `[mq]` with a `program` of a group which the run itself is not; `EXEC SQL`, `EXEC CICS`, `EXEC DLI` or the communication module in any program of the run with such a `program`, as its process would need them for itself; a request with `in-transaction` in a run with `EXEC SQL`; a service program of `mcf-applications` which is not among the programs of the run or is the one it starts with, an MHP service program with parameters (`UTP008`), a transactional MHP in a run with `EXEC SQL`, and a `CALL` by a literal of a program of which nothing is executed ever (CBLDCADT, CBLDCDMB, CBLDCIST, CBLDCJUP, CBLDCPRF, CBLDCRAP, CBLDCRTS, CBLDCUTO, CBLDCXAT, TPACALL, TPGETRPLY, TPCANCEL, TPADVERTISE, TPUNADVERTISE, TPCONNECT, TPDISCON, TPSEND, TPRECV). Also a run unit whose data are EBCDIC, as the codes are taken as ASCII. A `CHAIN` in any program of the run, also one which is not reached, is refused as well: `not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 process`. Without `[opentp1]` it is executed ([CHAIN](../calls.md#chain)).
- **At the call**, as the request code is known only then: the refused request codes (CBLDCRPC POLLANYR, DISCARDF, DISCARDS, GETERDES, CLTSEND, GETCLADR, GETGWADR, GETSVPRI, SETSVPRI, GETWATCH, SETWATCH, SVRETRY; CBLDCADM COMMAND, STATUS; CBLDCTRN RMSELECT; CBLDCDAM HOLD, RLES; CBLDCTAM GST, INFO; CBLDCMCF ADLTAP, APINFO, EXECAP, RECVSYNC, RESEND, SENDRECV, SENDSYNC, TACTCN, TACTLE, TDCTCN, TDCTLE, TDLQLE, TIMERCAN, TIMERSET, TLSCN, TLSCOM, TLSLE, TLSLN, TOFLN, TONLN), asynchronous RPC (C = 2), a group with a domain (256 added), an input or answer of more than 1 MB, a service which `services` does not answer, a `status` which a CALL without an answer never gives (PCBL0114, (9)), and such a program called by an identifier.
- **At the call**, where the program breaks a rule of a page which gives no status code for it. These are [points no manual settles](../../unspecified-behaviour.md#registered-points), refused at every level: a call without a successful CBLDCRPC('OPEN    ') before it (`UTP001`, PCBL0124), any call after CBLDCRPC('CLOSE   '), whatever its request code (`UTP002`, PCBL0115), CBLDCTRN with `atomic-update = false` (`UTP003`, PCBL0139), another number of parameters (`UTP004`), and a parameter shorter than the data names of its page (`UTP005`, PCBL0027).
- **At a call of CBLDCMCF on TCP/IP**, where its pages state something with no status code for breaking it, refused at every level: the order of `OPEN`, `MAINLOOP` and `CLOSE` (`UTP030`, PCBL0077, PCBL0081, PCBL0082), data name C of `CLOSE` and `COMMIT` and data name M7 of `TEMPGET` and `TEMPPUT` (`UTP031`, PCBL0077, PCBL0078, PCBL0096, PCBL0097), and in an MHP service program `UTP006`, `UTP007` and `UTP008` (PCBL0031).
- **At a call of XATMI or TX**, where the pages forbid something or leave it open, refused at every level but for `UTP032` and `UTP034`:
  - `UTP024`: CBLDCTRN and TX in one process, which cannot be used together (PROG0197). That is all nine calls of TX, also TXCLOSE and TXINFORM.
  - `UTP025`: TXOPEN in a transaction or in an MHP (PCBL0163). Earlier builds gave `TX-OK` for it in an MHP outside a transaction, as in its main program after CBLDCRPC('OPEN    '). Take TXOPEN out of the MHP: its transactions are ended with CBLDCMCF.
  - `UTP026`: a record of X_OCTET with LEN 0, but to a service with `accepts = []` (PCBL0168, PCBL0174).
  - `UTP027`: TPSVCSTART or TPRETURN in a service program which CBLDCRPC called (PCBL0215).
  - `UTP028`: TPRETURN in a program which the service program called, and anything after TPRETURN but the end of the service program, such as a REWRITE or DISPLAY (PCBL0174, PROG0192).
  - `UTP029`: TPNOCHANGE and an answer of another type which has no data or comes with TPFAIL (PCBL0168).
  - `UTP032`: TXBEGIN in an MHP outside a transaction, in its main program or without the transaction attribute. Table 4-2 allows it (PCBL0163), and its page and the guide forbid it (PCBL0180, PROG0195). `--unspecified UTP032=unguaranteed` executes it as in an SPP, with a warning, and the calls of TX in its transaction too. Earlier builds did so without a word. In an MHP the other calls of TX now give `TX-PROTOCOL-ERROR` (-5) and TPCALL gives TPEPROTO; TXINFORM gave 0 or 1 before.
  - `UTP033`: TXINFORM in a branch of a transaction which another branch, or the client, made only roll back (PCBL0183, PCBL0185). Earlier builds gave 1 there, with the TRANSACTION-STATE TX-ACTIVE (0), or TX-ROLLBACK-ONLY (2) in a branch which had itself called the one that rolled back. Call TXINFORM in the client which began the transaction instead: it gets TX-ROLLBACK-ONLY.
  - `UTP034`: CBLDCTRN with `BEGIN` or `U-ROLL`, TXBEGIN or TXROLLBACK in a service program of an SPP which the service program of an MHP called, or which such an SPP called. The guide forbids it in an SPP which an MHP calls (PROG0059, PROG0112), and the pages of the calls allow it in every SPP (PCBL0139, PCBL0145, PCBL0180, PCBL0185); no page tells whether it is forbidden in an SPP which that SPP calls. In an SPP which the main program of an MHP calls, before or after CBLDCMCF('MAINLOOP'), these calls are executed (PROG0112). Take these calls out of a service which an MHP calls: give the error back in the answer, and let the MHP call CBLDCMCF('ROLLBACK'). Without a change of the programs, `--unspecified UTP034=unguaranteed` executes the calls as in every SPP, with a warning. Earlier builds did so without a word.
- **At a call of XATMI or TX**, what the description does not tell or the run cannot do: a service which `xatmi-services` does not have; a record of X_COMMON which `records` does not have, for a service with `["ALL"]` and in TPRETURN; more than 500000 bytes (PROG0190); `status = "TPETIME"` in a transaction or with TPNOTIME (PCBL0168); and TX without TXOPEN where `atomic-update` is not given, or in a service program of a group with `atomic-update = false` (PROG0196); and TXINFORM with `xatmi-services` and without `trn-expiration-time` (PROG0190). A service of XATMI in `requests` is refused when the description is read, as not there yet.
- **In or for a service program**, where PCBL0030 (SPP) or PCBL0031 (MHP) forbids something or is silent, also refused at every level:
  - `UTP006`: a statement which ends the run unit, such as STOP RUN.
  - `UTP007`: CBLDCRPC OPEN or CLOSE, CBLDCADM COMPLETE or CBLDCRSV MAINLOOP.
  - `UTP008`, before the run starts: other parameters than the four of its page, or any for a service program of XATMI (PCBL0176).
  - `UTP009`: a use of the input beyond its length, of the area for the answer beyond the client's length, or of the answer or its length for RPC without an answer.
  - `UTP010`: a use of the area for the answer before it is set, also as part of the answer.
  - `UTP011`: a transaction which it began and leaves open, or CBLDCRSV('MAINLOOP') in a transaction (PCBL0129).
- **At a call of CBLDCDAM or CBLDCTAM**, what their pages leave open, the points `UTP012` to `UTP023`. `UTP015`, blocks which count against `dam_update_block` by one reading only, does not come up if `dam-update-block` is large enough for all readings. Only `UTP018`, the order of a hash table, can be accepted: `--unspecified UTP018=unguaranteed` takes the order of the keys.
- **At a call of CBLDCDAM or CBLDCTAM**, what the description does not tell: `dam`, `tam`, `atomic-update`, or `physical-name` for STAT; and a DAM call with the name of a TAM table (PROG0158).
- **At the call**, CBLDCTRN with a description which does not give `atomic-update` (PCBL0139).
- **At the call**, what the run cannot do exactly: the end of a transaction, by CBLDCTRN or TX, in a run with `EXEC SQL`, whose database would be a resource manager of the transaction; CBLDCRSV('MAINLOOP') without `requests` in the description; a text of the message log of more than 222 bytes, as OpenTP1 takes 444 on Linux and 222 on other OSs (PCBL0073); for MCF, `CBLDCMCF('MAINLOOP')` in a transaction, `ROLLBACK` with `'RTRY'` or `'NRTN'`, `SEND` in a transaction of an SPP service program; CBLDCTRN in an MHP service function is refused (`UTP007`, PROG0112 of 3000-3-D51-A0).
- **At the first change** of a recoverable DAM file (REWT with 'U', WRIT) or a TAM table (MFY, MFYS, STR, ERS, ERSR and their forms for long records) in a run with `EXEC SQL`, as no end of its transaction could be executed. Whether a call changes something is known only then, not before the run. What the run did before it stays: rows which `EXEC SQL` committed, output, files, and blocks of a DAM file with `recoverable = false`. Reading, a cancel and such DAM files are possible in such a run.

Compiled programs execute the single-process base of `[opentp1]`: descriptions without `requests`, a service program of RPC or XATMI, MCF or `[[opentp1.dam]]`/`[[opentp1.tam]]` files (CBLDCRPC OPEN, CLOSE and CALL to services the description answers, CBLDCADM COMPLETE, CBLDCTRN, CBLDCLCK, CBLDCLOG PRINT, CBLDCJNL UJPUT, CBLDCDAM, CBLDCTAM and CBLDCMCF calls that need no file of the host or MCF table, described TPCALL and all calls of TX), with the same output, messages, positions and exit status as `cobaltite run`. A description outside this base is refused before a compiled program starts, whole, with `not supported: [opentp1] in the description of a compiled program: it has requests, a service program of RPC or XATMI, MCF, or DAM/TAM files, which compiled programs do not execute yet; nothing was executed`. Programs translated to Java refuse `[opentp1]` before they start, as not there yet. Programs of the dialect HITACHI execute by the rules of `HITACHI-run.toml`, but `run.program-names` and `run.by-value` still have no value, so these calls still run with the rules of another dialect, such as `--dialect MF`.

What the manuals say about the whole interface, for the rest of the implementation:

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
| User journals | 011nn | PCBL0063 |
| DAM | 016nn | PCBL0043 |
| TAM | 017nn | PCBL0134 |
| MCF | 71nnn, 72nnn | PCBL0083, TCPI0073 |

The services and programs:

- **RPC.** `CBLDCRPC('CALL    ')` passes the service group, the service name, the input with its length, and room for the answer with its length. Data name C is the kind: 0 synchronous, 2 asynchronous, 1 without an answer, 4 chained, and 32 added for no transaction (PCBL0114).
- **Service programs.** They get the input, its length, the answer and its length as the four items of `PROCEDURE DIVISION USING`, and set the answer and its length. They have no status code: "ステータスコードはありません。OpenTP1でもステータスコードを参照しません。" (PCBL0030).
- **Service names.** "サービス名は，サービスプログラムのプログラムIDに対応させます", in the user service definition (PCBL0030, PCBL0011). The `program` of a service in the description says it.
- **Main programs.** A SUP calls `CBLDCRPC('OPEN    ')`, `CBLDCADM('COMPLETE')` and `CBLDCRPC('CLOSE   ')`. An SPP calls `OPEN`, `CBLDCRSV('MAINLOOP')` and `CLOSE`. An MHP calls also `CBLDCMCF('OPEN    ')`, `('MAINLOOP')` and `('CLOSE   ')`. They end with `STOP RUN`, not `EXIT PROGRAM` (PCBL0029).
- **Not from service programs.** `OPEN`, `COMPLETE`, `MAINLOOP`, `CLOSE`, and `CBLDCMCF('RECEIVE ')` (PCBL0030).
- **Messages.** The formats of `SEND`, `REPLY`, `SENDRECV`, `SENDSYNC`, `RECVSYNC` and `RESEND` are in the protocol manuals: "形式については，マニュアル「OpenTP1 プロトコル」の該当するプロトコル編を参照してください" (PCBL0088). For TCP/IP they are TCPI0068 to TCPI0086.
- **XATMI and TX.** The COBOL calls of X/Open: `TPCALL` and the others with TPSVCDEF, TPTYPE and TPSTATUS (PCBL0163, PCBL0168), and the TX calls with TX-RETURN-STATUS, whose values are TX-OK 0, TX-ROLLBACK -2 and so on (PCBL0179).
- **DML.** MCF can also be used by a communication section with clauses of OpenTP1 (`FOR … STORAGE`, `JOURNAL`, `PROGRAM`, `COMMAND`, `MAP NAME`, `SYNCHRONOUS MODE`, …) and the statements `RECEIVE`, `SEND`, `DISABLE`, `COMMIT` and `ROLLBACK [WITH STOPPING]`, with TP1/Server Base only (PCBL0149). That it is not the communication module of the standard is our inference, as PCBL0149 does not compare the two: the CD entry of ANSI X3.23-1985 (XIV-2 to XIV-4, Communication Description Entry, formats 1 to 3) has none of these clauses, and the module has no `COMMIT` or `ROLLBACK`.

## Files which another run has open (Micro Focus)

For the relative and indexed files of GnuCOBOL, IBM and ISO 1985 see [A relative or indexed file which another run has open](../other-results.md#a-relative-or-indexed-file-which-another-run-has-open).

A program of Micro Focus whose file another run has open gets the file status 9/065 at `OPEN`, or its run ends there. The rules are in [Two runs of Micro Focus with one relative or indexed file](../../dialects/compatibility/execution.md#two-runs-of-micro-focus-with-one-relative-or-indexed-file). The status 9/065 is the character `9` and a byte with the value 65, `X"3941"`.

Who is affected with a sequential file. "Shared" is a file with `LOCK MODE IS MANUAL` or `AUTOMATIC`, or without any clause in a program with `AUTOLOCK`, `FILESHARE` or `RM"ANSI"`. `SHARING WITH ALL OTHER` in the `SELECT` or the `OPEN` shares a record sequential file too, but to write it the file needs one of these two `LOCK MODE` clauses as well; `SHARING WITH READ ONLY` lets in only runs which read. **Two runs which have one sequential file open without sharing it, and of which one writes it, do not go together**: this is so for a program which sets nothing at all.

| This run | The other run | What happens |
| --- | --- | --- |
| `EXTEND`, shared, such as a common log | `EXTEND` or `INPUT`, shared | 00 for both |
| `I-O`, shared, not `LINE SEQUENTIAL` | any mode but `OUTPUT`, shared | 00 for both, with locks for records: `READ`, `REWRITE` and `DELETE` of a record which the other run has locked have 9/068 |
| relative or indexed, `I-O`, shared | `I-O` or `INPUT`, shared | 00 for both, with locks for records: 9/068 as for a sequential file |
| `I-O`, `EXTEND` or `OUTPUT`, not shared | any | 9/065 for the second |
| `INPUT`, not shared | `INPUT` | 00 for both |
| `INPUT`, not shared | `I-O`, `EXTEND` or `OUTPUT` | 9/065 for the second |
| `LOCK MODE IS EXCLUSIVE`, `OPEN ... WITH LOCK`, or with `MS` `LOCKING IS EXCLUSIVE` or `NO LOCKING` | any | 9/065 for the second |

For a `LINE SEQUENTIAL` file `LOCK MODE` and `RM` do nothing: only `AUTOLOCK` and `FILESHARE` share it, with `I-O` too, as its records are never locked. The directive `RM` without `"ANSI"` makes every sequential file line sequential, also one with `ORGANIZATION SEQUENTIAL`. `OPEN ... WITH LOCK` works for these files too.

With 9/068, `X"3944"`, nothing is written, and the next `READ` comes to the same record. What locks a record and what frees it is as for [a file which one run opens twice](#a-file-which-one-run-opens-twice-micro-focus), other than that `READ` can wait here: with `WITH WAIT`, or with `RETRYLOCK`, which `RM` sets too, it goes on when the other run has let the record go. This holds for record sequential, relative and indexed files open `I-O` with `LOCK MODE IS MANUAL` or `AUTOMATIC` (or `AUTOLOCK`, `FILESHARE`, `MS`, `RM`). **Two runs which wait for each other never end**: read the records in the same order in every program, or leave out what waits and ask for 9/068.

A run which something stops in the middle of a `READ` or `REWRITE` of such a file, such as Ctrl+Z or a debugger, keeps the other runs which have the file open waiting, without a limit. Let it go on, or end it: then they go on too.

The locks for records are in a file beside the data, `<name>.cobaltite-records`. For a relative or indexed file it also holds the changes of each run which has the file open `I-O`, in a header and one entry for each `WRITE`, `REWRITE` and `DELETE`, so that a reader sees each change whole and no change is lost while several runs have the file open. Its header begins with `cobrec2` when it has entries. The data file is not touched while any run has it open; the last run which can write puts the changes into the data file at `CLOSE` and removes the side file. A run which is killed keeps its changes there: a half entry at the end is cut off, and the next run reads them; one of another dialect, or a program which cannot apply them, refuses at `OPEN` with `has changes of Micro Focus programs which are not in the data file yet, and this program cannot apply them`. If the data file does not have the length and checksum which it had when the changes were written, `OPEN` is refused with `does not have the length and checksum`. If `CLOSE` on a full disk cannot write the data file, the changes stay in the side file and the next run writes them. A run which only reads never writes the data file: if it closes the file last, the changes stay in the side file and the data file stays as it was until the next run which opens it `I-O` closes it. What happens if the side file cannot be used, as the disk is full or something else has that name:

- With `I-O` the run has the file alone and warns: `warning: no other run can have the file F (data) open until it is closed: no locks for records can be had at ...`. If another run has the file, the `OPEN` is refused with `and no locks for records can be had at` in the message.
- With `INPUT` and `EXTEND`, and `I-O` of a `LINE SEQUENTIAL` file, the run goes on together with others and warns: `warning: the file F (data) is open without the locks between runs`. A `READ` can then give a part of a record which another run writes, or an old one.
- If the message has `is of a later version of Cobaltite and can have changes which are not in the file yet`, for any file and in any dialect, open the file with that version. Do not delete `<name>.cobaltite-records`: the changes in it would be lost.
- If the message has `cannot be read, and it can have changes which are not in the file yet`, for any file and in any dialect, the user who runs the program may not read `<name>.cobaltite-records`. Without it a program would read old records, so no `OPEN` opens the file. Give that user the permission to read and write it, or run the program as the user who made it. Do not delete it.
- A relative or indexed file which the run has for itself needs no locks for records, so it opens as always if something else has the name. That file is neither changed nor removed. A program of Micro Focus warns: `warning: ...data.cobaltite-records, beside the file F (data), ` and `is not a file of changes of Cobaltite, and stays as it is`. Give it another name to end the warning.

A relative or indexed file which another run has open `I-O` with `LOCK MODE IS MANUAL` or `AUTOMATIC` (or `AUTOLOCK`, `FILESHARE`, `MS`, `RM`) opens together with it, with locks for its records. Two runs which describe the records differently end with exit code 3 and a message which begins with `not supported: OPEN I-O of the file F (data), which another run has open, and the two do not describe its records in the same way, in the keys, in the record length, or in whether it is relative or indexed`. An indexed file which [has the record of its keys](../indexed-files.md) gives 39 to the one whose keys are others. `SHARING` without a `LOCK MODE` clause on a file open `I-O` beside another run is the point `UFI033`: refused by default, and `unguaranteed` makes it lock nothing. A side file which a run left behind and which described the records in another way is refused with `describes the records in another way, and the two do not describe its records in the same way, in the keys, in the record length, or in whether it is relative or indexed`. A sequential file which `SORT` reads by `USING` while another run has it open `I-O` still ends with exit code 3 and `not supported: OPEN I-O of the file F (data), which another run has open: with AUTOLOCK, FILESHARE, MS, RM, LOCK MODE or SHARING both may have it open`.

What to set:

- **A common log, to which several runs add records.** Share it and open it `EXTEND`: put `LOCK MODE IS AUTOMATIC` in its `SELECT`, as in the first example, or for a `LINE SEQUENTIAL` file compile the program with `AUTOLOCK`. Do so in every program which opens the file. Each record is written whole, and those of several runs are mixed in no particular order.
- **A file which each run needs for itself while it writes.** Open it `WITH LOCK` in each of them, and try again while the status is 9/065, as in the second example. This is safe for record sequential and line sequential files, with `RM`, `RM"ANSI"` or neither. Only leave out a `SHARING` clause, as it counts before `WITH LOCK`. The 100 tries take only a moment: if the other run keeps the file longer, end the loop by the time and not by a count.
- **A reader which has to read while another run adds records.** Share the file in both programs, as for the common log, and open it `INPUT` and `EXTEND`. After the end of the file, close it and open it again to find more.
- **A reader which can wait for the writer.** Open it `WITH LOCK` and try again in the same way.
- **A record sequential, relative or indexed file which several runs change with `REWRITE`.** Put `LOCK MODE IS AUTOMATIC` in its `SELECT` in every program, open it `I-O`, and read each record `WITH WAIT` before the `REWRITE`, as in the third example. The `READ` locks the record, and `REWRITE` lets it go. With `LOCK MODE IS MANUAL` a `READ` without `WITH LOCK` or `WITH WAIT` locks nothing, so that another run can change the record before the `REWRITE`, and its change is lost. A relative or indexed file which several runs have open `I-O` is written at the `CLOSE` of the last one.

`OPTIONAL` lets the first run make the file (status 05); with `RM` and `RM"ANSI"`, `OPEN EXTEND` is refused without it. Below level 19 (`MF:LEVEL-19`), a program with `RM` or `RM"ANSI"` and `FILE STATUS` is refused before it runs.

```cobol
       SELECT OPTIONAL LOG-FILE ASSIGN TO "app.log"
           ORGANIZATION SEQUENTIAL
           LOCK MODE IS AUTOMATIC
           FILE STATUS IS LOG-STATUS.
      *> ...
       01 LOG-STATUS PIC X(2).
      *> In the PROCEDURE DIVISION:
           OPEN EXTEND LOG-FILE
           WRITE LOG-RECORD
           IF LOG-STATUS NOT = "00"
               DISPLAY "app.log was not written"
           END-IF
```

```cobol
       SELECT OPTIONAL LOG-FILE ASSIGN TO "app.log"
           ORGANIZATION SEQUENTIAL
           FILE STATUS IS LOG-STATUS.
      *> ...
       01 LOG-STATUS PIC X(2).
       01 TRIES PIC 9(3).
      *> In the PROCEDURE DIVISION:
           PERFORM WITH TEST AFTER VARYING TRIES FROM 1 BY 1
               UNTIL LOG-STATUS NOT = X"3941" OR TRIES = 100
               OPEN EXTEND LOG-FILE WITH LOCK
           END-PERFORM
           IF LOG-STATUS = X"3941"
               DISPLAY "app.log is in use"
```

```cobol
       SELECT COUNTER-FILE ASSIGN TO "counter.dat"
           ORGANIZATION SEQUENTIAL
           LOCK MODE IS AUTOMATIC
           FILE STATUS IS COUNTER-STATUS.
      *> ...
       01 COUNTER-STATUS PIC X(2).
      *> In the PROCEDURE DIVISION:
           OPEN I-O COUNTER-FILE
           READ COUNTER-FILE WITH WAIT
           IF COUNTER-STATUS = "00"
               ADD 1 TO COUNTER
               REWRITE COUNTER-RECORD
           END-IF
           CLOSE COUNTER-FILE
```

## A file which one run opens twice (Micro Focus)

One run can have a file open by two `SELECT`s, in one program or in two. Clauses and directives for locks decide whether the second `OPEN` succeeds. If it does, a record which one of them has locked gives the other one the file status 9/068: the character `9` and a byte with the value 68, `X"3944"`. The rules are in [Locks for records of Micro Focus](../../dialects/compatibility/execution.md#locks-for-records-of-micro-focus).

What a program does by what is set for its files. Each of the two files has to allow the other one, so set it for both; `OUTPUT`, and `EXTEND` of a relative or indexed file, always have the file alone. A sequential file open `EXTEND` locks nothing, and neither does a `LINE SEQUENTIAL` file, for which only `AUTOLOCK` and `FILESHARE` count:

| Set | Second `OPEN` | Records which are locked |
| --- | --- | --- |
| nothing | 9/065, unless both are `INPUT` | none |
| `LOCK MODE IS EXCLUSIVE`, or with `MS` [`LOCKING IS EXCLUSIVE` or `NO LOCKING`](../directive-results.md#locking-is-exclusive-with-ms) | 9/065, also for `INPUT` | none |
| `AUTOLOCK` or `FILESHARE` | 00 | the one which was read last by a file open `I-O`, until the next statement for that file |
| `LOCK MODE IS AUTOMATIC` | 00 | the same. With `LOCK ON MULTIPLE RECORDS` all which were read, until `UNLOCK`, `COMMIT`, `ROLLBACK` or `CLOSE` |
| `LOCK MODE IS MANUAL` | 00 | only those read `WITH LOCK` or `WITH KEPT LOCK` |
| `WRITELOCK`, also set by `FILESHARE` | as without it | those written too, but only with `LOCK ON MULTIPLE RECORDS` |
| `RETRYLOCK`, also set by `RM` | as without it | the same; a `READ` behind it waits for a locked record, which ends the run, see below |

What the other file gets for a locked record: `READ`, `REWRITE` and `DELETE` have 9/068, and nothing is written. A program without `FILE STATUS` ends with `failed with the status 9/068`. **A loop with `READ NEXT` which only asks for `AT END` never ends**: 9/068 is not the end of the file, and the next `READ NEXT` comes to the same record.

What to set:

- **A file which only reads.** Open it `INPUT` and read `WITH IGNORE LOCK`: it reads locked records too. That is for indexed files, and for relative ones read in sequence. To change no statement, compile the program with `NODETECTLOCK`: each `READ` which locks nothing then reads locked records.
- **A file which changes records.** Set `LOCK MODE IS MANUAL`, read `WITH LOCK`, and ask for `X"3944"`, as below. Trying again does not help inside one run: the lock stays until the other file has its next statement. `REWRITE` frees the record.
- **To have the file alone.** Set `LOCK MODE IS EXCLUSIVE`, or leave out the clause and the directives (`NOAUTOLOCK`, `NOFILESHARE`). The second `OPEN` then has 9/065, and no `READ` has 9/068.
- **With `RETRYLOCK` or `RM`.** Add `NORETRYLOCK` after it. A program with `FILE STATUS` and a `USE` which names the file does not need that in two cases, as its `READ` does not wait: with `RM` from 3.0 (level 19) on, and with `RETRYLOCK` up to 2.3. Up to level 18 `FILE STATUS` with `RM` is refused. Each `READ` goes by the last directive before it: [`RETRYLOCK` for some `READ`s only](../directives.md#directives-in-the-middle-of-a-program).

```cobol
       SELECT CUSTOMERS ASSIGN TO "customers.dat"
           ORGANIZATION INDEXED ACCESS DYNAMIC
           RECORD KEY CUSTOMER-ID
           LOCK MODE IS MANUAL
           FILE STATUS IS CUSTOMER-STATUS.
      *> ...
       01 CUSTOMER-STATUS PIC X(2).
      *> In the PROCEDURE DIVISION:
           READ CUSTOMERS WITH LOCK
           EVALUATE CUSTOMER-STATUS
               WHEN "00"
                   MOVE "paid" TO CUSTOMER-STATE
                   REWRITE CUSTOMER-RECORD
               WHEN X"3944"
                   DISPLAY "the customer is in use"
           END-EVALUATE
```

A run which ends with exit code 3 and one of these messages:

| Message | What to do |
| --- | --- |
| `so it would wait for ever` | the `READ` has `WITH WAIT`: leave that out and ask for 9/068 |
| `with NORETRYLOCK its status is 9/068` | set `NORETRYLOCK` |
| `as it is not known whether another file of the run unit still has it locked` | no manual tells whether the lock is still there after `UNLOCK` of the other file, after a statement which failed, or after `WITH IGNORE LOCK` in a file with `LOCK MODE IS AUTOMATIC`. End the lock with `COMMIT` or `CLOSE`. Or add the code of the message, such as `--unspecified UFI036=unguaranteed`: the record then counts as free |
| `as it is not known whether another run still has it locked` | the same between two runs: no manual tells whether the lock is still there after `UNLOCK` of another file of that run on the same path, or after a statement which failed. End the lock there with `COMMIT` or `CLOSE`. Or add the code of the message, such as `--unspecified UFI035=unguaranteed`, to the run which is refused: the record then counts as free |
| `UFI033` | the file has `SHARING` and no `LOCK MODE`: add `LOCK MODE IS MANUAL` or `AUTOMATIC` |
| `no page tells whether its RELATIVE KEY has the number of that record` | no manual tells whether the `RELATIVE KEY` of a relative file has the number of the locked record after `READ NEXT` with 9/068, and the statement uses the item. The `READ` and the statements up to this one are done, also what they wrote. Put a number into it before, or read until the record is free. Or add `--unspecified UFI037=unguaranteed`: the item stays as it was |
| `as its RELATIVE KEY has another number` | the same, at the `READ` itself, as the later uses of the item are not followed there: another program, a pointer or a statement for the screen can reach it. If the program does not use the item then, add `--unspecified UFI037=unguaranteed`: it stays as it was. Or leave the `RELATIVE KEY` out of a file which is only read in sequence |
| `with locks for each record, which are not done here` | there are no locks for records in this case: two files of different organizations, a version before Server Express 5.0 or level 13, `SORT` with `USING`, two hard links to one file, or an indexed file which another program changed while the first file has it open. Close the first file before the second `OPEN` |
| `the two do not describe its records in the same way` | two sequential files: give both the same `ORGANIZATION`, the same `RECORDING MODE` and the same record length |
| `they are gone, as something else removed the file` | `<name>.cobaltite-records` was deleted while programs had the relative or indexed file open: it has the changes which are not in the data file yet. Do not delete or move the files `<name>.cobaltite-…` while a program runs; restore the data file if changes are missing |
| `which had them, and the file was opened or changed without them since` | a warning at `CLOSE`, with the status 30: `<name>.cobaltite-records` was deleted while this program and others had the relative or indexed file open, and the changes of these programs were in it. Another program has gone on with the data file without them. They are not in the data file. Run the program again, and do not delete or move the files `<name>.cobaltite-…` while a program runs |
| `the system does not tell whether these are two names, hard links, of one file` | on Windows, for a drive whose files have no index, such as some network drives: two files are open at once and one of them can be changed. Copy one of the files to a local drive and run the program with that copy |

**A loop which uses the `RELATIVE KEY` after `READ NEXT`** stops at a locked record, after what it has written. If the second order is locked, this one has written the lines of the first and of the second order to the report and displayed `0001`. It stops at the second `DISPLAY ORDER-NUMBER`, with exit code 3:

```cobol
       SELECT ORDERS ASSIGN TO "orders.dat"
           ORGANIZATION RELATIVE ACCESS DYNAMIC
           RELATIVE KEY ORDER-NUMBER
           LOCK MODE IS MANUAL
           FILE STATUS IS ORDER-STATUS.
      *> ...
       01 ORDER-NUMBER PIC 9(4).
       01 ORDER-STATUS PIC X(2).
      *> In the PROCEDURE DIVISION:
           PERFORM UNTIL ORDER-STATUS = "10"
               READ ORDERS NEXT WITH LOCK
               IF ORDER-STATUS NOT = "10"
                   WRITE REPORT-LINE FROM ORDER-RECORD
                   DISPLAY ORDER-NUMBER
               END-IF
           END-PERFORM
```

Ask for the status before you use the number. This loop writes the first order, displays `0001` and `the order is in use`, and ends well:

```cobol
           PERFORM UNTIL ORDER-STATUS = "10"
               READ ORDERS NEXT WITH LOCK
               EVALUATE ORDER-STATUS
                   WHEN "00"
                       WRITE REPORT-LINE FROM ORDER-RECORD
                       DISPLAY ORDER-NUMBER
                   WHEN X"3944"
                       DISPLAY "the order is in use"
                       MOVE "10" TO ORDER-STATUS
               END-EVALUATE
           END-PERFORM
```

## A full disk (Micro Focus)

When the disk is full, a program of Micro Focus gets the file status 9/007: the character `9` and a byte with the value 7, `X"3907"`. It is not 34, so a program which asks for `"34"` does not find it. `AT END` and `INVALID KEY` do not take it. A program without `FILE STATUS` ends with [exit code 255](../status.md#a-run-time-error-ends-with-255) (32 on Windows) and `failed with the status 9/007`. The rules are in [the status of a full disk](../../dialects/compatibility/execution.md#the-status-of-a-full-disk).

`WRITE` can have the status 00 and `CLOSE` then 9/007, as a file is written to the disk later. So ask for the status after `CLOSE` too, for each file which the program writes.

To have the status at the statement itself:

- **For one file.** Put `$SET WRITETHROUGH` before its `SELECT` and `$SET NOWRITETHROUGH` after it, as below.
- **For all files of a program.** Compile it with the directive `WRITETHROUGH`.
- **For all files of a run.** Set `WRITETHRU=ON` under `[XFH-DEFAULT]` in `extfh.cfg`. Write `ON` or `OFF` in capitals. Any other value, `on` too, stops the run before it starts, with exit code 3 and `not supported: the line "WRITETHRU=on" of the file handler configuration file extfh.cfg, as WRITETHRU is ON or OFF (HRFLRHEXFH26)`. That is a rule of Cobaltite, as for `SEARCHONCREATE`: the manual gives only these two values and does not tell what another one does.

**Where `extfh.cfg` is.** Name it in the environment variable `EXTFH`, or put it in the current folder or in `etc` below `COBDIR`. If `COBDIR` has several folders and one of them has `etc/extfh.cfg`, name the file in `EXTFH`. Without that the run stops before it starts, with exit code 3 and, for example, `not supported: COBDIR has several paths, /opt/cobol:/opt/app, and there is /opt/app/etc/extfh.cfg, but no page tells whether the file handler configuration file is looked for in each of them`. A `COBDIR` whose folders have no such file stops nothing. It is the same with `etc/cobconfig` (`cobopt.cfg` on Windows), which `COBCONFIG` names; programs in Java do not read that file.

Each `WRITE`, `REWRITE` and `DELETE` then waits for the disk. For a relative or indexed file each of them writes the whole file, so leave it out for a large one which a program fills record by record, and ask for the status after `CLOSE`.

```cobol
      $SET WRITETHROUGH
           SELECT INVOICES ASSIGN TO "invoices.dat"
               FILE STATUS IS INVOICE-STATUS.
      $SET NOWRITETHROUGH
      *> ...
       01 INVOICE-STATUS PIC X(2).
      *> In the PROCEDURE DIVISION:
           WRITE INVOICE
           IF INVOICE-STATUS = X"3907"
               DISPLAY "no room for the invoice"
           END-IF
```

<a id="a-pipe-left-open-whose-command-fails"></a>
## A pipe left open whose command fails (Micro Focus)

A file whose name starts a command, such as `">cat >report.txt; exit 3"`, can still be open when the program ends or is canceled. The end of the run and `CANCEL` close it as `CLOSE` does, and look at the exit code of the command.

This concerns programs of Micro Focus which end, or are canceled, without `CLOSE` of such a file, and whose command ends with another exit code than 0. The run ends with exit code 3, not with that of the program, and with `not supported: closing the file REPORT-FILE, whose command cat >report.txt; exit 3, which has done its work and does it again when the program is run again, ended with the exit code 3`. The command has already had all the records. The example ends so:

```cobol
           OPEN OUTPUT REPORT-FILE
           WRITE REPORT-LINE FROM 'TOTAL'
           STOP RUN.
```

What to do:

- Correct the command, if it should not fail.
- If its exit code does not matter, add `--unspecified UFI020=unguaranteed`. The run then has the exit code of the program, and a warning tells of the command.

See [pipes of Micro Focus](../../dialects/compatibility/execution.md#pipes-of-micro-focus).

<a id="converted-file-statuses"></a>
## Converted file statuses (Micro Focus)

Micro Focus can give the file statuses to a module, such as `hoststat`, which changes them to those of the mainframe. Cobaltite does not call such a module. A run which names one stops with exit code 3: before its first statement, if the module is named when the run starts. If a program sets the variable itself, the run stops at that statement. A Java program which was translated separately stops the run when it is called. The rules are in [the directive COBFSTATCONV](../../dialects/compatibility/option-effects.md#cobfstatconv).

**A line in `extfh.cfg`.** It stops every run which reads the file, also of programs translated to Java and of programs without the directive:

```ini
[XFH-DEFAULT]
CONVERTSTATUS=hoststat
```

The message is `not supported: the line "CONVERTSTATUS=hoststat" of the file handler configuration file extfh.cfg, as what CONVERTSTATUS does is not done here (HRFLRHEXFH0V)`. Take the line out, or name another file in `EXTFH`.

**The environment variable `COBFSTATCONV`.** It stops a run with a program which was compiled with the directive `COBFSTATCONV`. The message is, for example, `not supported: the environment variable COBFSTATCONV is hoststat, and PAYROLL was compiled with the directive COBFSTATCONV: the module which the variable names converts the file statuses (HRCDRHCDIR1W, BKFHFHFSTAS007), and it is not called here; unset the variable, or compile with NOCOBFSTATCONV`. There are two ways to go on:

- Unset the variable, or give it no text.
- Compile the program without the directive. If it comes from outside of the source, such as from `cobol.dir`, put this in the first line of the source:

```cobol
      $SET NOCOBFSTATCONV
```

The variable counts too where a description of the input has it in `environment`. With `false`, as here, the description names no module. That does not take back the variable of the computer: while that one has a text, the run stops all the same, so unset it too.

```toml
format = 1
other-files = "environment"
environment = { COBFSTATCONV = false }
```

The program then gets the statuses of Micro Focus, such as 9/065 for a file in use. If it asks for the statuses of the mainframe instead, change those places.

## Reading a file backwards (Micro Focus)

`READ ... PREVIOUS` reads relative and indexed files backwards. At the start of the file it performs `AT END`. A program which then goes forwards with `READ NEXT` ends with exit code 3 and `not supported: READ NEXT of the file CUSTOMERS after READ PREVIOUS found no record before the first one`, as no manual tells which record that reads. There are two ways to go on:

- In the program: position the file with `START` before `READ NEXT`, as here.
- Without a change of the program: add `--unspecified UFI038=unguaranteed`. `READ NEXT` then reads the first record.

```cobol
           READ CUSTOMERS PREVIOUS
               AT END
                   MOVE LOW-VALUES TO CUSTOMER-ID
                   START CUSTOMERS KEY >= CUSTOMER-ID
           END-READ
           READ CUSTOMERS NEXT
```

After `READ NEXT` came to the end of the file, `READ PREVIOUS` has the status 46. Use `START` with `KEY <=` first. See [READ PREVIOUS of Micro Focus](../../dialects/compatibility/execution.md#read-previous-of-micro-focus).

<a id="record-areas-of-files-while-open-micro-focus"></a>
## Record areas of files while open (Micro Focus)

With `HOSTFD` the record area of a file is there only while the file is open (HRCDRHCDIR8S); EXTERNAL and SORT files and files of `SAME RECORD AREA` are not affected. Using the area before `OPEN` or after `CLOSE` stops a run with exit code 3 and `not supported: FR is used, but the file F is not open (HOSTFD, HRCDRHCDIR8S)`, and bytes of it which nothing has filled since `OPEN` stop it with `not supported: FB is used, but nothing has filled it since the file F was opened (HOSTFD, HRCDRHCDIR8S)`: no page tells that COBRT203 or COBRT114 always come, nor what the area holds after `OPEN`. After a `READ` which gives a record shorter than the area, using what is after the record stops it with `not supported: FB is used, but READ left it undefined, as the record of F was shorter (HOSTFD, HRLHLHPDFB02)`, as `READ` calls it undefined; `READ INTO` moves only the record. There are two ways to go on:

- Compile the program without the directive: put `$SET NOHOSTFD` in the first line of the source.
- Without a change of the program: add `--unspecified UFI039=unguaranteed --unspecified UFI040=unguaranteed --unspecified UFI041=unguaranteed`. The points are then accepted with a warning, and the area is used as without `HOSTFD`.

```cobol
           MOVE 'XYZ' TO FR
           OPEN OUTPUT F
           DISPLAY '[' FB ']'
           CLOSE F
```

Without `HOSTFD`, the default, what is after a record shorter than the area is spaces, and no message tells of it. `READ` calls these bytes undefined there too (HRLHLHPDFB02 of Enterprise Developer 2.1), so a program should not rely on the spaces.

The rules are in [the directive HOSTFD](../../dialects/compatibility/option-effects.md#hostfd).

## A record which another file of the run deleted

This holds for the relative files of every dialect, and for the indexed files of Micro Focus, IBM and ISO 1985. When two such files of one run are open `I-O` on one path, `REWRITE` or `DELETE` with sequential access of a record which the other file deleted after the `READ` ends the run with exit code 3 and `not supported: REWRITE of the record of the file F which was read last, as another file deleted it meanwhile`. No manual tells the status. To go on, add `--unspecified UFI028=unguaranteed` (23, nothing changed), or with GnuCOBOL `--unspecified UFI030=measured` (00, nothing changed).

<a id="a-point-accepted-for-some-files-only"></a>
## A point accepted for some files only

An `[[override]]` accepts a point only for the statements in its own files. When a program of `batch/` calls one of `lib/`, a point which a statement of `lib/` reaches needs the level for `lib/`, whichever program started the run or opened the file.

This concerns a run of several programs whose files have different levels in `cobaltite.toml`:

- The level accepts the point only for the file of the first program: the run stops at the statement of the other file, with exit code 3.
- The level accepts the point only for the file of the statement: the run goes on with a warning.
- The points are those of calls (`UCA001`, `UCA002`, `UCA018`, `UCA040`), the digits of a binary item beyond its picture in a `MOVE` to characters or a comparison with them (`UAR013`), the order of a hash table at a `CALL` of `CBLDCTAM` of OpenTP1 (`UTP018`), and those of files, where several programs share an `EXTERNAL` file. A level under `[unspecified]` or in `--unspecified` holds for all files, so nothing is to be done there.

In this example `batch/MAIN.cbl` opens the `EXTERNAL` file `CUSTOMERS` and calls `lib/EDGES.cbl`, which has these statements:

```cobol
           READ CUSTOMERS PREVIOUS
               AT END
                   DISPLAY 'NONE BEFORE'
           END-READ
           READ CUSTOMERS NEXT
```

With the level for `batch/` only, the run stops with `lib/EDGES.cbl:18:12: not supported: READ NEXT of the file CUSTOMERS after READ PREVIOUS found no record before the first one`, and the point `UFI038` in brackets after it:

```toml
[[override]]
files = "batch/**"
unspecified = { rules = { UFI038 = "unguaranteed" } }
```

To go on, add the level for the file which the message names:

```toml
[[override]]
files = "lib/**"
unspecified = { rules = { UFI038 = "unguaranteed" } }
```

`READ NEXT` then reads the first record, with a warning. For all files: `--unspecified UFI038=unguaranteed`. The rules are in [Configuration](../../unspecified-behaviour.md#configuration).

## Calls

Programs which are among the given sources are executed. Each entry for another one is for one
call of it, in the order of the file. With `repeat = true` it is for all calls from then on.

`sets` has items of the program which calls, or `GLOBAL` ones of those around it. They have to
be in what it passes `BY REFERENCE`. What is not in `sets` keeps its value.
`return-code` goes into `RETURN-CODE`; it is 0 if it is not there, as for a program which does
not set it. If the `CALL` has `RETURNING` with an item, `returning` has the value for that, and there is no
`return-code`, as `RETURN-CODE` is not set then. With `missing = true` the program cannot be called, as for `ON EXCEPTION`.

A name in `[[calls]]` follows the letters of the program's rules ([which program a CALL finds](../program-names.md)): with the default `CASE` on UNIX from level 16 and with `MF` alone, a name in other letters no longer answers, and `NOCASE` or the same letters restores it.

A routine of the compiler's library which is called by number has its number as in the source, with capital digits:
`program = 'X"91"'`. [Routines of the compiler's library](../library-routines.md) tells when an answer is needed.

## Messages

For programs with the [communication module](../../execution/communication.md), the messages which are there before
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

- [SQL](sql.md)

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

## ASSIGN

For Micro Focus, the `ASSIGN` clause can say more than the name of one file.

### Several names

Of several names only the first counts (HRLHLHPDF209). The others are not opened or created, and need not be declared. Nothing has to be set. If the program should use another of them, put that one first.

```cobol
           SELECT CUST ASSIGN TO "cust.dat" "backup.dat".
```

The file is `cust.dat`.

### A qualified name with ASSIGN"EXTERNAL"

A name such as `FNAME OF PATHS` is a data item with the name of the file. With the directive `ASSIGN"EXTERNAL"` a name in the clause is one for the operating system instead, and no manual says what a qualifier does there.

- Who is affected: programs with `ASSIGN"EXTERNAL"` (in `$SET`, `cobaltite.toml` or `cobol.dir`) and a name with `OF` or `IN` in `ASSIGN`.
- The message, before anything runs:

  ```
  not supported: a file assigned to FNAME OF PATHS with ASSIGN"EXTERNAL", which makes the name one for the operating system … (UFI026 unspecified.files.assign-qualified-external, unknown: … no level accepts it)
  ```

- What to do: no setting accepts it, so the program has to say which is meant.
- What to write, if the name is the data item: `ASSIGN"DYNAMIC"`, the default, before the program, or the word `DYNAMIC` in the clause, as `ASSIGN TO DYNAMIC FNAME OF PATHS`. Either overrides the directive of `cobaltite.toml` and `cobol.dir`. The file is then the one which the item names, here `list.prt`.

  ```cobol
        $SET ASSIGN"DYNAMIC"
         IDENTIFICATION DIVISION.
        * …
             SELECT LISTING ASSIGN TO PRINTER FNAME OF PATHS.
        * …
         WORKING-STORAGE SECTION.
         01  PATHS.
             05  FNAME           PIC X(20) VALUE "list.prt".
  ```

- What to write, if the name is one for the operating system: one word without a qualifier. With `ASSIGN"EXTERNAL"` the file is `PRTLIST`.

  ```cobol
             SELECT LISTING ASSIGN TO PRINTER PRTLIST.
  ```

- How to run it. For a version whose storage rules are not known, such as `MF:SX-4.0-SP2`, `run` also needs `--rules MF`, or `rules = ["MF"]` under `[source]` in `cobaltite.toml`.

  ```
  cobaltite run --dialect MF PROG.cbl
  ```

### A device before the name

`DISK`, `DISK FILE`, `KEYBOARD` and `DISPLAY` before a name are ignored (HRLHLHPDF209): the file is the one with that name, not the keyboard or the screen, and its organization is that of the other clauses. Nothing has to be set.

```cobol
           SELECT CUST ASSIGN TO DISK "cust.dat".
```

In older versions the manuals disagree on `KEYBOARD` and `DISPLAY`: one makes the file line sequential, the other ignores the word.

- Who is affected: programs with `KEYBOARD` or `DISPLAY` and a name, for Object COBOL 4.1 or Server Express 2.0 to 5.1 (`MF:OC-4.1`, `MF:SX-2.0` to `MF:SX-5.0`, `MF:LEVEL-10`, `MF:LEVEL-11`). Visual COBOL and Enterprise Developer are not.
- The message, before anything runs:

  ```
  not supported: ASSIGN TO KEYBOARD or DISPLAY with the name of a file for CUST, which the language reference of this version ignores … and its chapter on devices makes line sequential … (UFI029 unspecified.files.assign-console-with-name, unknown: …)
  ```

- What `run` needs besides: a rule file, here `unix.toml`. The storage rules are not known for these versions, so it takes those of the dialect. It also names the platform, as the lines which a program writes end with x"0A" on UNIX and with x"0D0A" on Windows (BKFHFHORGSS005); for Windows write `platform = "windows"`. The platform also makes `CASE` the default for program names from level 16 and with `MF` alone ([program names](../program-names.md#the-default-on-unix)).

  ```toml
  format = 1
  name = "unix"
  extends = ["MF"]
  platform = "unix"
  ```

- What to write, if the file has lines, each ended by a line feed:

  ```cobol
             SELECT CUST ASSIGN TO KEYBOARD "cust.dat"
                 ORGANIZATION LINE SEQUENTIAL.
  ```

  and run it:

  ```
  cobaltite run --dialect MF:SX-4.0-SP2 --rules unix.toml PROG.cbl
  ```

- What to write, if the file has records of a fixed length without line feeds: leave the word out, as in `ASSIGN TO "cust.dat"`.
- What to set, if the source should not change and the files have lines. It gives a warning, as no manual guarantees it. In `cobaltite.toml`:

  ```toml
  [source]
  dialect = "MF:SX-4.0-SP2"
  rules = ["unix.toml"]

  [unspecified]
  rules = { UFI029 = "unguaranteed" }
  ```

  and run the project:

  ```
  cobaltite run --project . PROG.cbl
  ```

  or on the command line:

  ```
  cobaltite run --dialect MF:SX-4.0-SP2 --rules unix.toml --unspecified UFI029=unguaranteed PROG.cbl
  ```

### A word which the program does not declare

In `SELECT CUST ASSIGN TO OUT-FILE` the word `OUT-FILE` is not the name of the file. It is a data item, also when the program does not declare it, and the program moves the name of the file to it before `OPEN` (HRLHLHPDF209, BKFHFHNAMES005). A program which never does that has no name for the file, and the manuals of the versions disagree on what happens then.

- Who is affected: programs with `ASSIGN TO` and a word without quotation marks, which is not declared and stands nowhere else in the program. Not affected: a program with `ASSIGN"EXTERNAL"` or with `EXTERNAL` before the word, and one whose word is the name in its own `SELECT`, as `SELECT CUST ASSIGN TO CUST`, which opens `CUST` (HRCDRHCDIR1E).
- The versions 2.3 Update 1, 2.3 Update 2 and 6.0 open the file with the name of the word. If the program is for one of them, name the version, and the program needs no change. `check` and `lint` then give the warning `PRT004`, as the program would not do the same in another version.

  ```
  cobaltite run --dialect MF:VC-2.3-U2 PROG.cbl
  ```

  or in `cobaltite.toml`:

  ```toml
  [source]
  dialect = "MF:VC-2.3-U2"
  ```

  ```
  cobaltite run --project . PROG.cbl
  ```

  For 6.0, `run` also asks for the storage rules, which are not known for that version. Those of the dialect are `--rules MF`, or `rules = ["MF"]` under `[source]`:

  ```
  cobaltite run --dialect MF:VC-6.0 --rules MF PROG.cbl
  ```

- In all other versions, and with `MF` alone, the message before anything runs is:

  ```
  not supported: a file assigned to OUT-FILE, which the program neither declares nor has anywhere else, so that it never gets the name of a file: if OUT-FILE is the name, write the literal "OUT-FILE" in place of the word, else declare OUT-FILE and move the name to it before OPEN … (UFI027 unspecified.files.assigned-word-only, unknown: …)
  ```

- At Micro Focus 9.0 (`--dialect MF:VC-9.0`), the message is another one: the compiler makes an item of `PIC X(255)` for the word, which the program must set before `OPEN`, and the message names the literal, the declared item and `EXTERNAL`. The ways out below are the same at 9.0 as at the other versions.

  ```
  cobaltite run --dialect MF:VC-9.0 PROG.cbl
  ```

  ```
  not supported: a file assigned to OUT-FILE, which the program neither declares nor has anywhere else: at 9.0 the compiler makes an item of PIC X(255) for it, and the program must set it before OPEN (eci1743705375553, HRLHLHPDF209). Write the literal "OUT-FILE" in place of the word, declare OUT-FILE and move the name to it before OPEN, or write EXTERNAL before OUT-FILE (HRLHLHPDF209) … (UFI027 unspecified.files.assigned-word-only, unknown: …)
  ```

- What to write, if the word is the name of the file: the same name as a literal. It works in every version, and the file is the same, here `OUT-FILE`. Only the word is replaced: a `PRINTER` before it stays, as in `ASSIGN TO PRINTER "OUT-FILE"`, as without it the file has other bytes.

  ```cobol
             SELECT CUST ASSIGN TO "OUT-FILE".
  ```

- What to write, if the program should choose the file: declare the item, and move the name to it before `OPEN`.

  ```cobol
             SELECT CUST ASSIGN TO OUT-FILE.
        * …
         WORKING-STORAGE SECTION.
         01  OUT-FILE            PIC X(255).
        * …
             MOVE "OUT-FILE" TO OUT-FILE
             OPEN OUTPUT CUST
  ```

- What to set, if the source should not change: it opens the file with the name of the word, with a warning, as no manual guarantees it. In `cobaltite.toml`:

  ```toml
  [source]
  dialect = "mf"

  [unspecified]
  rules = { UFI027 = "unguaranteed" }
  ```

  and run the project:

  ```
  cobaltite run --project . PROG.cbl
  ```

  or on the command line:

  ```
  cobaltite run --dialect MF --unspecified UFI027=unguaranteed PROG.cbl
  ```

- `EXTERNAL` before the word is accepted too, but can open another file: the name is in upper case, and from Net Express 3.0 and Server Express 1.0 on only what follows the last hyphen counts (HRLHLHPDF209). In COBOL 3.2, Object COBOL 4.1 and at level 10 a word with a hyphen is refused at `OPEN` unless an environment variable gives its file, as their manuals do not tell which file it is. `ASSIGN"EXTERNAL"` (HRCDRHCDIR1D) does the same for every `SELECT` after it, also for those with a declared item, whose value is then not used.

  | Clause, from Net Express 3.0 and Server Express 1.0 on | File |
  | --- | --- |
  | `ASSIGN TO "OUT-FILE"` | `OUT-FILE` |
  | `ASSIGN TO EXTERNAL OUT-FILE` | `FILE` |
  | `ASSIGN TO "listing"` | `listing` |
  | `ASSIGN TO EXTERNAL listing` | `LISTING` |

### The size of an undeclared item before level 10

The item which the compiler makes for an undeclared word is `PIC X(255)`, and `PIC X(65)` in COBOL 3.2 and Object COBOL 4.1. A longer name is cut. For the levels 1 to 9 no manual tells the size.

- Who is affected: programs with `--dialect MF:LEVEL-1` to `MF:LEVEL-9`, whose `ASSIGN` has a word, also after `DYNAMIC`, which is not declared.
- The message, before anything runs:

  ```
  not supported: a file assigned to OUT-FILE, which the program does not declare, in a level before 10, as no page tells the size of the item which the compiler then makes, to which a longer name is cut: declare OUT-FILE … (UFI032 unspecified.files.assigned-item-size, unknown: …)
  ```

- What to write: declare the item with the size you need, as in the example above.
- What to set, if the source should not change: it takes `PIC X(65)`, with a warning. `run` also needs the storage rules, which are not known for these levels: here those of the dialect, `MF`. In `cobaltite.toml`:

  ```toml
  [source]
  dialect = "MF:LEVEL-9"
  rules = ["MF"]

  [unspecified]
  rules = { UFI032 = "unguaranteed" }
  ```

  ```
  cobaltite run --project . PROG.cbl
  ```

  or on the command line:

  ```
  cobaltite run --dialect MF:LEVEL-9 --rules MF --unspecified UFI032=unguaranteed PROG.cbl
  ```

### An item which has no name in it yet

The program has to put the name of the file into the item of `ASSIGN` before `OPEN` (BKFHFHNAMES005). Without it the name is only spaces, and no manual says what `OPEN` does then.

- Who is affected: programs which open a file whose item in `ASSIGN` was never set or has only spaces, with the environment variable `COBDATA` set or not. `FILE STATUS` does not change it: the program gets no status, such as 37, to go on with.
- The message, at the `OPEN`, which ends the run:

  ```
  not supported: opening CUST, as its name is only spaces, and it is not known what the compiler does then
  ```

- What to write: move the name to the item before every `OPEN` which can come first. No setting accepts a file without a name.

  ```cobol
             SELECT CUST ASSIGN TO CUST-NAME
                 FILE STATUS IS CUST-STATUS.
        * …
         WORKING-STORAGE SECTION.
         01  CUST-NAME           PIC X(40).
         01  CUST-STATUS         PIC XX.
        * …
             MOVE "cust.dat" TO CUST-NAME
             OPEN OUTPUT CUST
  ```

- How to run it. With `COBDATA` set, `run` needs the platform, which tells how the folders in it are separated (HRENRHENVV01): here the rule file `unix.toml` of [a device before the name](#a-device-before-the-name).

  ```
  cobaltite run --dialect MF --rules unix.toml PROG.cbl
  ```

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
cobaltite check --dialect MF --directives "DIALECT(OSVS) USE(proj)" PROG.cbl
```

For a value with spaces the quotation marks depend on the shell: see [quotation marks on the command line](#quotation-marks-on-the-command-line).

For copybooks which are not found, and where to write `FOLDCOPYNAME` and `COPYEXT`, see [copybooks](../copybooks.md).

`DIRECTIVES"file"`, `DIR"file"` and `USE"file"` read a file of directives where they are. A
file is looked for in the folder of the project (on the command line: the current folder)
and then in the folder of the environment variable `COBDIR`; a name without an extension is
tried with `.dir` first. Where no folder is known, as when the analysis is called as a library without
directives from outside, they are refused (HRCDRHCDIR74, HRCDRHCDIR2R; the test `micro_focus_rest_of_the_list` in
cobaltite-rules).

The directives count in the order of the manual of Micro Focus (GUID-BC811861 of Visual
COBOL 8.0), and what comes later overrides what comes before it:

1. `cobol.dir`, in the current folder and then in `etc` below `COBDIR` or, [by version](../directives.md#cobol-dir-and-cobopt-by-version), in `COBDIR` itself, unless `NOCOBOLDIR`
   is given.
2. From 9.0 on, `directives.mf` in the current folder and those above it, by the name of the source ([directives.mf](../directives.md#directives-mf)).
3. The options `-C` in `$COBDIR/etc/cobopt`, then those in the environment variable `COBOPT`, or in the file which it names.
   The manual has these for UNIX only, so they are read only where `platform` of the rules is `"unix"`,
   whichever machine runs Cobaltite; without `platform`, either of them is an error.
4. The directives of `cobaltite.toml` and those of the command line.
5. `$SET` in the source.

**`COBDIR` with several folders** (apart by `:` or `;`): where one of them has a `cobol.dir`, a `cobopt` or a file of `USE` which would count, the command is refused with a message that names it, as no page tells whether each folder is looked in. What to do: [COBDIR with several folders](../directives.md#cobdir-with-several-folders).

**How the files of directives are read.** `cobol.dir`, `$COBDIR/etc/cobopt` and the files of `USE` and `DIRECTIVES` are read in the encoding of the sources (`--encoding`), such as Shift_JIS or EUC-JP. Details: [evidence.md](../../evidence/micro-focus.md#mf-directive-files).

- Bytes which are no characters of that encoding are an error that names the file; they are never read as U+FFFD.
- A file name in single quotes, as `USE'name'`, is refused: the pages searched put a parameter in double quotes or parentheses (HRCDRHCDIR0X), and none takes single quotes.
- Any other parameter in apostrophes, as `OOCTRL'-W'`, is refused too, in `$SET`, in files of directives and inside the text of `-C` of `cob`; quotes around the whole text of `-C` are taken. `-C name=value` in `cobopt` or `COBOPT` is read as `name(value)`, as `cob` maps it (cycomp 6.5.1 of Server Express 4.0 SP2). Details: [evidence.md](../../evidence/micro-focus.md#mf-directive-quotes).
- A directive of `cobol.dir` which the books of the chosen level do not have is passed over with the remark `PRT002` at Enterprise Developer 2.1 to 2.3 before 2.3 Update 1 (`MF:VC-2.1`, `MF:VC-2.2`, `MF:VC-2.2-U1`, `MF:VC-2.2-U2`, `MF:VC-2.3`, and levels 16 and 17) and Server Express 4.0 SP2 (`MF:SX-4.0-SP2`): their compilers go on without it (HHBUCHCOMP09; 10.2.6.2.1 of cycobc). At the other levels it is refused; from 2.3 Update 1 on (`MF:VC-2.3-U1`, `MF:VC-2.3-U2`, `MF:LEVEL-18`) the compiler ends compilation (HHBUCHCOMP09 of ED23U1, VC23U2 and of 3.0 to 11.0). Wrong values and the directives of files which `cobol.dir` names are refused at every level.
- Tests: `files_in_the_encoding_of_the_sources`, `names_of_files_in_single_quotes_hrcdrhcdir0x`, `equals_in_options_of_cob_cycomp` and `directives_of_cobol_dir_itself_hhbuchcomp09` (`directives.rs`), `rejected_directive_of_cobol_dir_hhbuchcomp09` and `parameters_in_apostrophes_hrcdrhcdir0x` (`mf_directives.rs`), `rejected_directive_of_cobol_dir_hhbuchcomp09` (cobaltite-semantics), `cobol_dir_by_the_encoding_hhbuchcomp09` (cobaltite-project).

**Where the `$` goes.** A line of `$SET`, `$IF`, `$ELSE`, `$END` or `$DISPLAY` of Micro Focus has its `$` in column 7 in fixed and variable format and in column 1 in free format. With the dialect `mf`, such a line with its `$` elsewhere is refused: a program with it is not executed, and an analysis warns of it. Details: [evidence.md](../../evidence/micro-focus.md#mf-dollar-column).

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

### Quotation marks on the command line

**Write a directive whose value has no spaces with parentheses: that form is the same in every shell.** Parentheses mean the same as quotation marks (HRCDRHCDIR0X), but a value in them cannot have spaces (HHBUCHCOMP08).

```
cobaltite check --dialect MF --directives "FOLDCOPYNAME(LOWER)" PROG.cbl
```

A value with spaces needs the quotation marks, which each shell passes on in its own way.

bash, sh, and PowerShell 7.3 or later:

```
cobaltite check --dialect MF --directives 'PROTOTYPE"REQUIRED WARNING"' PROG.cbl
```

`cmd.exe` and batch files:

```
cobaltite check --dialect MF --directives "PROTOTYPE\"REQUIRED WARNING\"" PROG.cbl
```

Windows PowerShell 5.1, with `--%` right after `cobaltite`, which passes the rest of the line on as it is, so a variable such as `$dir` in it is not replaced:

```
cobaltite --% check --dialect MF --directives "PROTOTYPE\"REQUIRED WARNING\"" PROG.cbl
```

- In `cmd.exe` and Windows PowerShell 5.1 the form of bash loses its quotation marks: a message on `PROTOTYPEREQUIRED` tells it.
- `directives` in `cobaltite.toml`, a `cobol.dir` and `$SET` go through no shell. Use one of them where several people with different shells work on the programs.
- Tried in sh, bash, `cmd.exe`, Windows PowerShell 5.1 and PowerShell 7.6. Not tried: zsh, and PowerShell 7.0 to 7.2.

### The level: LANGLEVEL, MFLEVEL and MF

`LANGLEVEL"n"`, also written `MFLEVEL"n"` or `MF"n"`, makes Micro Focus COBOL compatible with the level `n` (HRCDRHCDIR4E). Set it for a program of an older product which uses a word that was reserved later as a data name. Before 2.1 the directive is called `MFLEVEL` or `MF` only.

- `n` is a number from 1 to the level of the release: 24 for `MF`, 18 for `MF:VC-2.3`. Others are refused.
- It chooses the reserved words up to that level. `"7"` sets `DBCS"2"`; higher levels set `DBCS"3"` and `DBSPACE`. Up to `"7"` the default is `NODBSPACE`.
- At the levels 10 and 11 of a release (`MF:OC-4.1`, `MF:SX-2.2`) `"11"` is refused, as it needs `EARLY-RELEASE` (cyadir), which is not supported. So it is with `MF:NE-3.0` and `MF:NE-3.1`, whose book of directives was not found.
- It has to come before the first line of code. A later `$SET` with it is refused, also `$SET MF` without a level, `$SET NOMF`, `$SET NOMFLEVEL` and `$SET NOLANGLEVEL`.
- Below `"15"`, and with `NOMF`, which the mainframe dialects such as `DIALECT"ENTCOBOL"` set, `INITIALIZE` leaves pointers and object references as they are. From `MF:VC-2.1` on add `INITPTR` if it has to set them to `NULL` (GUID-71314EC2); the products before have no such directive.
- Give the number: `MF` without one after another level, `DBCS` or `DBSPACE` is refused, as no page tells what it sets. Only `MF:OC-4.1`, `MF:SX-2.0` and `MF:SX-2.2` take it, as `MF"10"` (cyadir).
- Up to `"10"` data names are cut to 30 characters, but not with `MF:SX-2.2` and the other products of level 11. Cobaltite does not cut them, so it refuses a program with a longer one and executes nothing:

```cobol
      $SET LANGLEVEL"10"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER-NAME-FOR-THE-INVOICE-2 PIC X(5) VALUE "SMITH".
       PROCEDURE DIVISION.
           DISPLAY CUSTOMER-NAME-FOR-THE-INVOICE-2
           STOP RUN.
```

```
cobaltite run --dialect MF PROG.cbl
```

```
not supported: the name CUSTOMER-NAME-FOR-THE-INVOICE-2, which has more than 30 characters, of which only so many count with MF, MFLEVEL or LANGLEVEL "10" and below (HRCDRHCDIR4E)
```

Shorten the name everywhere. If the program does not need the words of level 10, set `LANGLEVEL"11"` or higher instead: remove the line `$SET`, which overrides the project, and write in `cobaltite.toml`:

```toml
[source]
dialect = "mf"
directives = ['LANGLEVEL"11"']
```

With the products up to level 10, such as `MF:OC-4.1` and `MF:COBOL-3.2`, a name of more than 30 characters is refused with any level and without one, as a word has at most 30 characters there. The program above, without its line `$SET` (`--rules MF` gives the storage rules, which are not known for these products):

```
cobaltite run --dialect MF:OC-4.1 --rules MF PROG.cbl
```

```
not supported: the name CUSTOMER-NAME-FOR-THE-INVOICE-2, which has more than 30 characters, the most a word has in the books of the products up to level 10 (lrclan of Object COBOL 4.1)
```

Shorten the name, or choose the product which the program is compiled with today: `MF:SX-2.2` takes 31 characters.

`INITIALIZE` of a pointer or an object reference is refused where the books do not tell whether it becomes `NULL`: with `MF:LEVEL-13` and `MF:LEVEL-14`, whose books do not agree, and for object references with the products up to level 11 (`UDI072`), whose books do not name them:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P USAGE POINTER.
       01 A PIC X.
       PROCEDURE DIVISION.
           SET P TO ADDRESS OF A
           INITIALIZE P
           STOP RUN.
```

```
cobaltite run --dialect MF:LEVEL-14 --rules MF PROG.cbl
```

```
not supported: INITIALIZE of P, which is or has a pointer or an object reference, as the books of level 14 do not agree on whether it sets it (lhpdf90b, HRLHLHPDF90B) (UDI071 unspecified.directives.initialize-pointers-level-14, unknown: …)
```

Write `SET P TO NULL` if that is what the program needs. Or accept the point with a warning: `UDI071` then sets `NULL`, and `UDI072` leaves the object reference as it is ([behaviour no manual settles](../../unspecified-behaviour.md#registered-points)):

```
cobaltite run --dialect MF:LEVEL-14 --rules MF --unspecified UDI071=unguaranteed PROG.cbl
```
