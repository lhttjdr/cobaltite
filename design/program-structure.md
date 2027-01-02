# The structure of programs

## Purpose and limits

What a source of Micro Focus consists of: its programs with their divisions, sections and paragraphs, the entries of the Identification and Environment Divisions, and which program, item or procedure a name means.

- Cases: [cases/program-structure.tsv](cases/program-structure.tsv). Each row is a program in `apps/cobaltite-cli/tests/structure_cases.txt`; `structure_cases` runs it with `run`, compiled and in Java, asks `check --json --for run,compile,java`, and looks for programs, sections, paragraphs and items in the graph of `analyze`; `rows_and_programs` keeps table and programs the same.
- The pages are those of Enterprise Developer 2.1 in English, unless another edition is named.
- Not here: the entries of the Data Division ([data-descriptions.md](data-descriptions.md)), what a `CALL` passes ([calls.md](calls.md)), how control goes through paragraphs ([control-flow.md](control-flow.md)), FILE-CONTROL and I-O-CONTROL ([files.md](files.md)), and classes.

## Parts

| File | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-grammars/kg` | Which divisions, sections and clauses there are, and their order | all |
| `crates/cobaltite-semantics/src/build.rs` | The programs of a source, their items, procedures and the names of SPECIAL-NAMES | all |
| `crates/cobaltite-semantics/src/source_units.rs` | Units which do nothing, and sources without one | check, lint, analyze, the editor, and the lowering of the three ways |
| `crates/cobaltite-semantics/src/resolve.rs` | What a name means: qualifiers, GLOBAL, the program around | all |
| `crates/cobaltite-ir/src/environment.rs`, `nested.rs`, `programs.rs` | Alphabets, classes, switches and mnemonic-names; contained programs; which program a CALL can reach | run, compiled, Java |
| `crates/cobaltite-java/src/nest.rs`, `sections.rs` | Contained programs and sections with parameters as methods | Java |

## Steps

1. The source is read as programs, one after the other or in each other. An end marker ends the innermost open one.
2. The entries of SPECIAL-NAMES are read before the pictures, since CURRENCY SIGN, DECIMAL-POINT and NUMERIC SIGN change them. They hold in the contained programs too, not in the next program (HRLHLHPDF205).
3. A name is looked for in its own program, then among the GLOBAL ones of the programs around it. Qualifiers only make it unique; a name which nobody uses can be there twice.
4. The first program of the source starts. A prototype is never executed (HRLHLHPDF101).

## Decisions

- **An entry of comments ends with its line in free format**, and in fixed format with the next word in area A (HRLHLHPDFX01). What stands behind the program name is another thing: [below](#a-header-behind-the-program-name).
- **The first program of a file without PROGRAM-ID has the name of the file**, without its extension: with `CASE` as the file is written (CALLS-1356), else in upper case (HRLHLHPDFX01, HRCDRHCDIR1R). A program without a Procedure Division does nothing (HRLHLHPDF601). One of sentences alone is refused, so that it is not taken for such a program.
- **A function without the word FUNCTION** needs its name with INTRINSIC, or ALL INTRINSIC, in the REPOSITORY paragraph of the program or one around it (HRLHLHPDF206). No name which the program or one contained in it declares (item, condition, index, constant, procedure, file, mnemonic name, alphabet, class) can be that of such a function then: it is refused. The functions are those of Micro Focus at the version set, not those of other dialects; for level 13 it is not known whether it has BOOLEAN-OF-INTEGER and INTEGER-OF-BOOLEAN, so such a name is refused there with a message of its own (tests `every_kind_of_name_of_a_function_is_refused_hrlhlhpdf206`, `names_of_functions_which_the_version_does_not_have_hrlhlhpdf206`).
- **MEMORY SIZE and SEGMENT-LIMIT are documentary.** Segment-numbers from 50 on are not: an independent segment gets its altered `GO TO` back when control comes from another one (HRLHLHSEGM01S008F001).
- **HIGH-VALUE and LOW-VALUE follow the program collating sequence**, and where characters share the last or first position, the last or first of them is it (HRLHLHPDF205).

## Units which do nothing

In Micro Focus each part of a program can be left out: the Identification Division and PROGRAM-ID (HRLHLHPDF101, HRLHLHPDFX01) and the Procedure Division (HRLHLHPDF601). So the parser takes any division before the header of a program for a program of its own, the first of the source. `crates/cobaltite-semantics/src/source_units.rs` decides what such units are, after the model is built and once for all commands:

| Unit without a Procedure Division | Result | Why |
| --- | --- | --- |
| No PROGRAM-ID, and it contains another source unit or has no end marker before one | refused in the source which starts: `check.program.lost-text`; another source: below | The divisions have one order (HRLHLHPDF101), so the text is meant for the unit behind it |
| No PROGRAM-ID, alone or with its end marker | runs, with a warning: `check.program.does-nothing` | Valid, but nothing says that it is meant so |
| PROGRAM-ID, and it contains another program or has no end marker before one, unless it takes in the next PROGRAM-ID (below: refused) | runs, with the same warning | HRLHLHPDF102 asks for the marker, but the name says that it is a program |
| PROGRAM-ID, alone or with its end marker | runs, no word | HRLHLHPDF601 |

- **The rule is about the unit, not about the words it begins with**, so it holds for each division, section and paragraph, and for each kind of unit behind it. The grammar is not changed: `analyze`, `flow` and `uses` show both units.
- It holds where `types.optional-procedure-division` of the rules is true: Micro Focus alone. The other dialects refuse a unit without PROGRAM-ID (`why_no_program`), with a page only where it is one of theirs. Where the rules of Micro Focus only stand in for those of a dialect which has none (`Rules::stand_in`, in `check`), they do not count for this.
- **A unit in which a COPY or REPLACE is left over** is told for that alone, since what it lacks can be there.
- A unit without PROGRAM-ID which does not have the name of the file, and a program of sentences alone, are refused by the lowering. `check`, `lint`, `analyze` and the editor have the same text as uncertain (`check.program.not-executed`).
- **A source without any unit is valid** (HRLHLHPDF101: "zero, one, or more source units"), so `check` and `lint` warn and end with 0 (`check.program.none`), and `run`, `compile` and `java`, which have nothing to execute, refuse it. The warning names the way out, as a copybook can have the extension of a program (`CUSTNAME.cob` for `EXEC SQL INCLUDE`). Nothing is told of a copybook: by its extension, or in a folder of copybooks without a PROGRAM-ID, as in the list of the files of a project.
- **A copybook which cannot be read alone is no fault** (HRLHLHCOMP02: "The syntactic correctness of the library text cannot be independently determined"; a COPY can stand "anywhere a character-string or a separator can occur"). `check` and `lint` end with 0 and say nothing; with `--json`, and in the manifest of `analyze` where the copybook is a unit (a source in a folder of COBCPY), it is one `info`, `check.syntax.copybook-part`, with the message and place of the parser, so that a mistake is not passed over.
  - `ParseResults::is_only_part` has the condition: the one error is that the text was not read to its end, and no source unit begins in it. A source unit can be read alone, so its error stays one, and so does any other error, as two directives on a line with GnuCOBOL.
  - `begins_unit` (`crates/cobaltite-grammars/src/source_units.rs`) looks for the header of a division (IDENTIFICATION, ENVIRONMENT, DATA, PROCEDURE) or the paragraph with the name of a unit, one for each alternative of `sourceUnit` in the grammar, which a test compares. Micro Focus needs neither a name nor the Identification Division (HRLHLHPDF101, HRLHLHPDFX01), so every division counts: a copybook as `PROCEDURE DIVISION USING A.` with an error stays an error. `UNITS` of `long_words.rs` answers another question, where names and comment entries stand, and is a list of its own.
  - A heading stands at the start, also behind a sequence number and behind lines of the compiler (CBL, TITLE, EJECT, *CONTROL), or behind a period; not in a comment, a literal or EXEC to END-EXEC. Behind an EXEC without END-EXEC a division header counts, and a name with its period, as `T.PROGRAM-ID` is a column.
  - Free format read as fixed: a heading which begins in the sequence number area counts too.
  - A program of Micro Focus without any heading, of sections or sentences alone, cannot be told from a copybook: in a folder of copybooks it is one, and its error is information. The header of a division, a PROGRAM-ID or another folder makes it an error again; the message names the possibility, and the guide the ways out.
  - Whether the file is a copybook is asked at one place for all readers (`is_copybook` in `crates/cobaltite-backend/src/session.rs`): by its extension, or in a folder in which COPY of the dialect looks (`-I`, `paths`, and `Dialect::copy_later`: COBCPY as given or as COBOPT sets it, COPYPATH, COPYDIR), without PROGRAM-ID. An empty folder is the current one, as for COPY; a dialect which does not read COBCPY has no copybook by it.
  - In `analyze` the unit stays `incomplete`, as its lines are not all of the file, so that an upper layer keeps what the base has. A copybook which is a unit, can be read and has no program is not told `check.program.none`, as in `check`.
  - All dialects take this path. The page is one of Micro Focus; for the others it is a choice of ours, as the program which completes the text is not known there either.
  - A mistake cannot be told from a part. In the program which copies the text (`--preprocess`, `--project`) one in a statement is an error. One in a data entry is an error too ([Text skipped in a data entry](#text-skipped-in-a-data-entry)).
  - `run`, `compile`, `java` and `check --for` are given sources, and `layout`, `flow` and `uses` have nothing to show: they refuse the file.
  - `format`, `unknown` and `detect` name the copybook and end with 0 (`is_part` in `apps/cobaltite-cli/src/reading.rs`). The language server and the desktop application get it from `Session::parse` as a message of `Severity::Info`, with `ParseResult::is_only_part`, by which the file has no error in the overview; the application counts no information as a problem (`isProblem` in `apps/cobaltite-gui/src/project.ts`).
  - `parse`, `query`, `dialects` and `batch` are asked for the tree of each file, or for numbers of it, and have none: they refuse the copybook as before, or count it as failed, with status 1.
- **A source of the run which does not start it goes on as without this rule**, but for two things (`model_of` in `apps/cobaltite-cli/src/run.rs`, for `run`, `compile`, `java` and `check --for`, which takes the first file for the one which starts): the text before its first unit, which would be a program with the name of the file, is told as a warning, and no `CALL`, `CANCEL` or `SET` finds it by that name (`is_not_the_start` marks the unit, `Program::is_text`; the lowering gives it a name which no statement can have). Its tree and the units behind it stay: a class, a function and a program without the header of the Identification Division are found; a program with that header is contained in the text, and is not. What the lowering refuses anyway stays refused: text behind another program, a PROGRAM-ID which the text takes in, a prototype behind the text, a source without a program. `check` has the text as a problem wherever the source stands, as it does not know which one starts.
- **What counts is whether PROGRAM-ID has the header of its own division.** With it, any text before it is a unit of its own. Without it, each section and paragraph of the Environment Division, and FILE and SCREEN SECTION, take the word in: the grammar skips it up to the next division, and the program goes on without a name. The header `ENVIRONMENT DIVISION` alone and the other sections of the Data Division leave it, and are a unit of their own.
- **`taken_in` knows such a word by its place alone**: in the Environment or Data Division, behind a period, with a name behind it. So the special register, an entry of comments (also `REMARKS. SEE THE MANUAL. PROGRAM-ID. X IS THERE.`) and a data-name (`REMOVE"PROGRAM-ID"`) are none, nor is text which is no COBOL: EXEC to END-EXEC of each kind, and what REPLACE replaces. Such programs run. The period behind the word can be left out, as in a heading. Nothing is told where a COPY or REPLACE is left over, which can have the end of the unit; that is told alone.
- **A program with a name takes in the next PROGRAM-ID in the same way**, if it has no END PROGRAM before it (HRLHLHPDF102): the same refusal, with the end marker as remedy.
- Each of these is one refusal with one ID, and nothing else is told of the unit (`cause`), nor of the divisions behind it which are another unit in the tree then (`is_rest`). For the other dialects `check` tells it as uncertain where the grammar does not tell the word itself.
- **Another dialect with `--rules MF`** is treated as Micro Focus, but no message has a page of it (`Rules::read_as`).
- **The remedy is one sentence**: the text goes behind the PROGRAM-ID, each part into its division, and each division is there once (HRLHLHPDF101). It names no division, as only the author knows where the text ends.
- `check --for` gives the refusal of the commands in place of the warning.

## Text skipped in a data entry

A data description entry or a constant entry with text which the grammar skips (`PIC X(20) VALU "A"`, `PIX X(20)`, `78 G ?.`) is told by `check`, `lint` and their `--json` with the words and the place of `run`: `PART.cpy:1:16: problem: not understood: "A"`. It is an error, with status 1. It is uncertain, with the same words and status 0, where the reading of the source found anything up to the end of the entry, as the program can then have another one. HRLHLHCOMP02 makes copied text part of the program; the words, the place and that the other dialects do the same are choices of ours.

`skipped_entries` in `crates/cobaltite-semantics/src/lib.rs`, called from `analyze_by` directly behind `skipped_clauses`, so that its lines stand before those of the layout and count in `doubt`; `settle_skipped_entries` gives the certainty at the end of `analyze_by`, once all is reported. For each `not_understood` of the tree:

1. **In a data entry:** `within`, or a node above it, is `dataDescriptionEntry` or `constantEntry`. Nothing else: statements, screen and report entries, and what `skipped_clauses` tells stay as they are.
2. **The program** is the nearest node above `within` which is the node of one of `model.programs`. Without one (a copybook alone) nothing is told.
3. **The certainty:** `Certainty::Sure` where the last token of the entry stands before the first place where the reading found something, and each token of the entry is known, else `Certainty::Unsure`.
4. **The issue:** `ids::SYNTAX_NOT_UNDERSTOOD` (`check.syntax.not-understood`, "text of a data entry which the grammar does not know, and skips", directly behind `check.syntax.skipped` in `ids.rs`), at the leaf `within.find(&tokens[0])`, not at `within`, which is the entry in the program; text `format!("not understood: {}{}", n.text(), n.advice())`.
5. **Once for a source:** one place of one file (file, line, column) with one text is told at the first time only, as a copybook copied twice has it twice. The first is the most certain.

**The first place which was not done** is found once for the tree, in the order of its tokens, by `Order` beside `skipped_entries`. The grammar can leave such a statement anywhere: as a node, as skipped text (in SPECIAL-NAMES, inside an entry) or as tokens of no node of their own (a REPLACE before FD), so neither `gaps` nor the skipped runs are asked. It is the earliest of:

- a token or directive where the reading found something ([below](#what-the-reading-reported));
- a node for which `is_left` holds (`cobaltite_core::trees`: COPY, REPLACE, COPY in a block of EXEC);
- an EXEC SQL INCLUDE which was not applied, other than of SQLCA and SQLDA: `is_include` in `trees.rs`;
- among the other tokens of program text which are no comment, in any letters, by `left_as_words` in `trees.rs`, the search of [the graph](graph-inclusions.md#steps) in these words, a word being what has no space in it: `REPLACE` with no `OFF` behind it (HRLHLHCOMP03: it changes the text behind it); `COPY` with a name (a word or a literal, not `RESOURCE`) behind it; `EXEC` or `EXECUTE`, `SQL`, `INCLUDE` and a name other than SQLCA and SQLDA.

The words of these do not count:

- **Comment text**, which has no tag of a comment: `commentEntry`, `commentEntryAfterProgramName`, `noteText` and `paragraphNote`, as `REMARKS. TO REPLACE THE OLD PROGRAM.`. The list is `is_comment_text` in `number_signs.rs`, which `is_other` there asks too; the rest of `is_other` is program text for this rule.
- **EXEC statements which IGNOREEXEC makes comments** (GUID-BD48A3B0) are not in the tree: the parser takes them out (`Dialect::drop_ignored_exec`, the list which `statements_not_read` asks as `ignored_exec`).
- **An applied COPY or REPLACE statement** (the nodes in it are looked at), and **a block from EXEC to END-EXEC which is a node of its own**, where only the first two points count: `REPLACE` is a function of SQL there.

`COPY` alone, `INCLUDE` alone, `COPY-X`, `MY_COPY T1`, `REPLACE_A` and `"COPY"` count for nothing: `_` and `#` are tokens of their own, so the words beside one are parts of another word.

<a id="what-the-reading-reported"></a>
**What the reading found** is asked as one question, without its kind: was anything refused, unclear, missing or not done up to the end of the entry? Most of it `check` tells too, not all. A valid program told as wrong is worse than a mistake told as uncertain, and a list of kinds is never whole. A mistake in a source of which nothing is found is certain, in a copybook too.

- **The parser** tells each thing as a message, a `Problem` of the preprocessing or a `Report` (`cobaltite-core/src/data.rs`), which has its line. `Reported::note` (`preprocessing/reports.rs`), which `CobolParser` and `GrammarParser` of the backend call, notes the lines at the tokens of the tree (`Tree::set_reported`): all of them, whatever they say. One without a line, or whose line is not in the tree, counts for the whole source, so a new message which gives no line makes too much uncertain and never too little. Each token is set anew, as the editor keeps parts of the tree before.
- **The options and directives** tell theirs as issues at the directive, or at the tree for what comes from outside the source; what is refused (`Program::refused`) is one at the end of `analyze_by`. All count from their node on. What the settings of the command tell, as which of two encodings counts, is no report: the source is read by it.
- **The ends of the lines** (`line_endings::decide`): a file whose lines do not end alike, and a CR which ends no line, from their line on. In Micro Focus `check` refuses such a source before it tells anything else.
- **What no message tells** counts too (`CompilerDirectives::lines_not_told`): lines which Pro*COBOL reads otherwise by its FORMAT and IRECLEN, which only `run` tells, and a condition without a value. The parser does not tell of one on the platform, as `>>IF __unix DEFINED`: the semantics does ([conditions on the platform](copy-replace.md#conditions-on-the-platform)).
- **Statements which were not done** are looked for in the tree and among its words, as above, since not each of them is told.
- **Three things do not count from their line on:**
  - A byte which is no character of the encoding (U+FFFD): only its entry is open. In a comment it changes nothing.
  - A missing member SQLCA or SQLDA (`Problem::is_known`): its items are known without it, and most programs with `EXEC SQL` have it.
  - A directive of `cobol.dir` which the release rejects and passes over (`remarks::COBOL_DIR_REJECTED`): the compiler goes on without it (HHBUCHCOMP09 of Enterprise Developer 2.1 to 2.3; 10.2.6.2.1 of cycobc, Server Express 4.0 SP2), so it reads the same text. One which is refused there counts for the whole source.
- **A debugging line** is no report: `check` reads it as `run` does, as text behind `WITH DEBUGGING MODE` and else as a comment ([debugging-lines.md](debugging-lines.md)), so an entry with such a line is certain as any other. A `COPY`, `REPLACE` or `INCLUDE` on it which was not done counts as on any line. Where it is not known what the lines are, or one was read wrongly, the preprocessing tells it as a `Problem`, which counts from its line on.

- **The words and the place are those of the lowering** (`lower.rs`, `prototypes.rs`): `check --for` merges an error with that of the command by place and text, and the lowering, which also gives each certain issue of the model, tells it once. An uncertain one is not merged: `--for` has it beside the error of the command.
- **A name with `#`** (`01 Y# PIC X.`) is told by `number_signs::check` alone: the `retain` there takes `SYNTAX_NOT_UNDERSTOOD` away where the entry around the issue's node has one of the `#` signs of the word. The entry, not the leaf: the skipped text can begin elsewhere than at the sign (`01 A?B# PIC X.`).
- **The line of the layout stays** (`the length of N is not known: part of this entry was not understood`, uncertain). A constant, a condition name and level 66 have none: there this line alone tells of the entry, certain or not.
- **`check --for`:** the error gets `refused_by`, and the other refusals of the commands in that source are withheld, as in any source with an error of `check`. For an item used in two statements each command has `refused` 1 and `withheld` 3.
- **The editor and the desktop application** have it through `semantics::messages`, for a copybook at the COPY with a link. No translation in `apps/cobaltite-gui/src/i18n`, as for `run`.
- **`run`, `compile`, `java` and `test`** print what they did. They gain the line only where the lowering stops at messages on user functions (`of_functions`), which gives the certain issues of the model and no skipped text.
- **A unit without PROGRAM-ID which is not the first of its file** has the error from `check` like any other program. The commands refuse the unit at its first word and tell nothing of its entries, so `--for` has the error without `refused_by`.

## A header behind the program name

**A header which stands behind `PROGRAM-ID. A.` is a header, on the same line or on the next one in area B, as in free format; what else stands there is a comment, and a comment which has swallowed a header is told.** For every dialect which runs. The rows are STR-371 to STR-426; `program_headers_cases.txt` has their programs.

Pages:

- Micro Focus: a division header "must start in area A. It may start in area B" (HRLHLHCPRO01U984), and so section headers (HRLHLHCPRO01U985) and paragraph headers (HRLHLHCPRO01U986). A comment behind the program name is only in format 1 of PROGRAM-ID, which PROGID-COMMENT selects (HRLHLHPDFX02, HRCDRHCDIR94); the default is NOPROGID-COMMENT.
- The comment-entry of AUTHOR and its like stands in area B; where it may go on in area A too, the table "Where a comment-entry ends" has. So behind `AUTHOR. ME.` the words `PROCEDURE DIVISION.` in area B are a comment in every dialect.
- No other dialect has a comment behind the program name: format 2 of PROGRAM-ID (HRLHLHPDFX02); IBM, PDF p. 129; X3.23-1985, X-10. cobc 3.2 refuses it.
- IBM (p. 55) and the standard of 1985 (IV-43) want headers in area A. They run here all the same, as each other header in area B does, and strict mode tells it. cobc 3.2 runs them, and refuses them with `-std=cobol85`.
- The Procedure Division is optional for Micro Focus (HRLHLHPDF601), so a program which has lost its header is a valid one which does nothing. That is why it has to be told.

### What is a header there

`headers.rs`, a new file of `cobaltite-grammars`, has the one table which the grammar and the warnings ask: `header_at(words: &[&str], options_paragraph: bool) -> Option<Header>`, with the words in capitals from some place on. `Header` has the division it belongs to and its name. **The whole form is asked, not the first word:**

| Form | Names |
| --- | --- |
| name, `DIVISION`, period; for PROCEDURE also `USING`, `CHAINING` or `RETURNING` in place of the period | ENVIRONMENT, DATA, PROCEDURE. Not IDENTIFICATION: the program is in that division already, so the words are none of its headers (STR-383) |
| name, `SECTION`, period | of ENVIRONMENT: CONFIGURATION, INPUT-OUTPUT, OBJECT, EXTERNAL-PROGRAM; of DATA: FILE, WORKING-STORAGE, LOCAL-STORAGE, THREAD-LOCAL-STORAGE, OBJECT-STORAGE, EXTENDED-STORAGE, BASED-STORAGE, CONSTANT, LINKAGE, COMMUNICATION, REPORT, SCREEN, WINDOW, SUBSCHEMA: each `header:` of the grammar, as a test compares (STR-402) |
| name, period | of IDENTIFICATION: AUTHOR, INSTALLATION, DATE-WRITTEN, DATE-COMPILED, DATE-MODIFIED, SECURITY, REMARKS, and OPTIONS where the dialect has the OPTIONS paragraph (GnuCOBOL and ISO 2002 and later; below); of ENVIRONMENT: SOURCE-COMPUTER, OBJECT-COMPUTER, SPECIAL-NAMES, REPOSITORY, FILE-CONTROL, I-O-CONTROL |

So `PROCEDURE DIVISION OF THE OLD PROGRAM.`, `PROCEDURE DIVISION SECTION 5.` and `AUTHOR JOHN SMITH.` stay comments (STR-383).

**Behind a comment-entry, or behind the program name in fixed, variable or TANDEM format, `OPTIONS` is a header only where the dialect has the OPTIONS paragraph: GnuCOBOL and the standards from 2002 on.** On a line of its own after PROGRAM-ID, and in TANDEM format in columns 2 to 11 of the next line, the paragraph is parsed in every dialect as today, and its bare form too. Its header is `OPTIONS .`, two words with the period. Where a comment-entry ends in area A, or behind the program name in fixed, variable or TANDEM format, the line ends the comment and the OPTIONS paragraph with its clauses is read by `optionsParagraph`, as on a line of its own after PROGRAM-ID. **In free format, `OPTIONS` behind the program name, on its line or the next one, is the OPTIONS paragraph in every dialect**: the comment behind the program name ends before `OPTIONS` (`programIdComment` returns false at it in free format), so `optionsParagraph` parses it as on a line of its own after PROGRAM-ID, and `--strict` tells the dialects without the paragraph; behind a comment-entry the dialect rule above holds in free format too, and the words are text behind the comment in the dialects without the paragraph (STR-426). The pages settle the dialects:

| Dialect | Has the OPTIONS paragraph | Pages |
| --- | --- | --- |
| GnuCOBOL | yes, with ARITHMETIC, DEFAULT ROUNDED MODE, ENTRY-CONVENTION and INTERMEDIATE ROUNDING | GnuCOBOL grammar manual, "5.3 OPTIONS paragraph", p. 55 (all four clauses, and the two periods with clauses); measured with cobc 3.2: `AUTHOR. ME.` and in area A of the next line `OPTIONS.` with ARITHMETIC, DEFAULT ROUNDED MODE or ENTRY-CONVENTION, bare `OPTIONS.` and both periods compile and run; `OPTIONS. ARITHMETIC IS NONSENSE.` is refused at NONSENSE; in column 12 the line is a comment; `OPTIONS.` alone after PROGRAM-ID compiles. INTERMEDIATE ROUNDING rests on the manual p. 55 alone: cobc 3.2 refuses each of its four values (it expects one of the values and takes it for an identifier), so it is not measured (docs/evidence/README.md#the-options-paragraph) |
| ISO 2002 and later | yes; it has no AUTHOR paragraph and no comment-entries | ISO/IEC FCD 1989:2001, 11.1 (general format of the Identification Division), 11.8 (OPTIONS paragraph, p. 186), 11.8.2 (one separator period may be left out if no clause is specified); ISO/IEC 1989:2014, 11.9 (p. 218); ISO/IEC 1989:2023, 11.9 (p. 272). ISO 1985 has none |
| Micro Focus | no | HRLHLHPDFX01 lists the paragraphs of the Identification Division without OPTIONS; its context-sensitive words table puts ARITHMETIC in the OPTIONS paragraph under dialect I2 alone, which is ISO 2002 (HRLHLHARES04, HRLHLHARES01U005 of Enterprise Developer 3.0 and 2.3 ja); no page of Micro Focus has ARITHMETIC IS, DEFAULT ROUNDED, ENTRY-CONVENTION or INTERMEDIATE ROUNDING |
| IBM Enterprise COBOL 6.4 and 6.5, ILE 7.5 | no | Language Reference 6.4, pp. 101 and 102, and 6.5, p. 103, the format of the program Identification Division: PROGRAM-ID, AUTHOR, INSTALLATION, DATE-WRITTEN, DATE-COMPILED, SECURITY; OPTIONS only a potential reserved word, 6.4 p. 798; no page has the clause words |
| RM/COBOL, ACUCOBOL-GT, NonStop | no | `optionsParagraph` excludes them, and their language references have no OPTIONS paragraph; the comment-entry ends in area A for them (table below) |
| Fujitsu, Hitachi | no page read gives the paragraph | their comment-entry goes on in area A up to a header, so `OPTIONS.` there stays a comment, as today; nothing which runs is stopped. On a line of its own after PROGRAM-ID, and in TANDEM format in columns 2 to 11 of the next line, the paragraph is parsed as in every dialect (the paragraph is not gated by the dialect, as its clauses form already ran there today): bare `OPTIONS.` runs, and `--strict` says nothing, as no page is read and the mark excludes neither (STR-422, 425). In free format, behind the program name the paragraph is read as in every dialect; behind `AUTHOR. ME.` the next line is refused with the free-format message, as for the other dialects without the paragraph (STR-426) |

**How the parse knows it.** `Comments` (`cobaltite-core/src/parse.rs`) gets a third field, `options_paragraph`: `Dialect::comments` sets it true for `GC` and for `ISO` from 2002 on (`version != Some("1985")`), false for every other dialect and without one. `headers.rs` has `OPTIONS` as a paragraph of `IDENTIFICATION`; `header_at(words, options_paragraph)` asks the flag with the words, so `next_header` (`base.rs`) returns OPTIONS only where the dialect has it; `is_header_behind_name` and `skip_comment_entry` both take it through `next_header`. `source_units::lost` asks `header_at` with false: it tells divisions and sections alone, and OPTIONS is a paragraph. A new private native rule of `base.rs`, `optionsParagraphHere` (takes nothing), is true where `next_header` is OPTIONS. In `Cobol.kg`, `anyPart` of `metadata` gets `| optionsParagraphHere` and the loop of `metadata` gets `| optionsParagraphHere optionsParagraph` before `textBehindComment`. `optionsParagraph` takes one period when there is no clause, and the bare form is accepted only when the next token may follow the OPTIONS paragraph: an entry of `metadata` with its period (`AUTHOR`, `INSTALLATION`, `DATE-WRITTEN`, `DATE-COMPILED`, `SECURITY`, `REMARKS`, `DATE-MODIFIED`), `%at replaceStatement`, `%at copyStatement`, `%at includeHeader`, `paragraphStart`, `sectionStart`, `divisionStart`, `typeBodyStart`, `PROGRAM-ID`, the end marker (`%at endMarker`), or the end of the source (`eof`). So `OPTIONS . ( ( [arithmeticClause] [defaultRoundedClause] [entryConventionClause] [intermediateRoundingClause] . ) | %at ( <that list> ) )` (ISO 11.8.2; measured cobc `OPTIONS.`). A clause start behind `OPTIONS .` requires the clauses and their closing period; any word which may not follow, as `NONE.` or `FOO.` after `OPTIONS.`, fails the paragraph too, and the parse reports `Incomplete parse` at that word, as on a line of its own after PROGRAM-ID; a clause without its closing period is reported at the next word (`PROCEDURE DIVISION.` in the examples: 4:8 in fixed format, 4:1 in free format). It does not backtrack to bare `OPTIONS.` with the word left as text behind the comment, which would be told as a line in area A where it is not (STR-419, 421). The mark of `optionsParagraph` gets `MF`: `%except(IBM ILE TANDEM ACU RM MF ISO<2002)`, since Micro Focus has no such paragraph; `--strict` then tells it in Micro Focus too, as it already does in IBM and ISO 1985, and in RM/COBOL, ACUCOBOL-GT, NonStop and ILE (STR-425). Fujitsu and Hitachi keep the mark they have. Behind the program name in free format `programIdComment` returns false at the first word `OPTIONS` and at the end of the line, so the `[optionsParagraph]` after `programIdParagraph` parses the paragraph in every dialect; the flag gates `header_at` alone (behind a comment-entry, and behind the program name in fixed, variable or TANDEM format). In TANDEM format `programIdComment` ends at a word up to column 11 (area A is columns 2 to 5, and the comment behind the program name ends before column 12), so `OPTIONS` in columns 2 to 11 of the next line reaches the ungated `[optionsParagraph]` in every dialect, as on a line of its own in area A; from column 12 on it is behind the program name, with the dialect rule above.

**The form alone is not enough: the words stay a comment if the same thing begins later in area A of that program.** A program has each division once, so then they cannot be the header, and programs which run have such comments: `PROGRAM-ID. A. PROCEDURE DIVISION USING THE FILE.` with the real header on a line below (STR-384). `begins_later(parse, &Header)` reads on from there and says yes at the first of these up to column 11, or at the start of a line of free format (STR-415):

- the header of the same division, whatever stands behind `DIVISION`. For a section or a paragraph this is the header of its division; for a paragraph of the Identification Division there is none;
- the same section or the same paragraph.

It ends with no at the next `PROGRAM-ID`, at `END PROGRAM`, and at the end of the source: a contained program or the next one has its own divisions (STR-385). A copybook which was not read is passed over. All is put back. It is asked only where the form fits, so a source is read on at most once or twice for each such header.

**COPY and REPLACE count only as whole statements**: where `copyStatement` or `replaceStatement` of the grammar fits. `COPY OF THE OLD PROGRAM.` and `REPLACE THE OLD ONE.` stay comments.

### In the grammar

```
def commentEntryAfterProgramName =
    %only(PROGIDCOMMENT FLAGOSVS FLAGDOSVS FLAGVSC2 ICONMF) (%not headerAfterProgramName) programIdComment
end
private def headerAfterProgramName =
    hasNoProgramIdComment ( headerBehindName | %at copyStatement | %at replaceStatement )
end
```

- `headerBehindName` is a native rule of `base.rs`, which takes nothing: in every format but free, whether the next word of the program stands behind column 11 and begins a header by the two rules above. In area A it says no, as nothing is a comment there. In free format it says no too: `programIdComment` has its own rule there, which stays.
- **`hasNoProgramIdComment`, native too, takes nothing and is true unless PROGID-COMMENT is on.** With it on, the words stay a comment (STR-387). `%only(PROGIDCOMMENT)` and `%except` cannot decide this: the parser takes marked syntax in every dialect, and the marks are looked at when the parse is over (head of `dialects.rs`; only words which the source declares as names stop it). So the parse is told: `Parse::with_comments(Comments)`, beside `with_placeholders`, set in both places which build a parse, `cobaltite-parser/src/parser.rs` and `cobaltite-backend/src/parser.rs`, from `comments_of`, which asks `Dialect::comments(source)` of the dialect, or of that of `--strict` alone: `with_directives` of the source, as `Dialect::names` does it, and then `behind_program_name` is `word_directives.progid_comment`. Both are false without a dialect. `Kept` needs none of it: the units which are kept are sentences and record descriptions, which have no such comment (STR-401).
- The rule is asked at both places of the comment, behind the period and before it. `PROGRAM-ID. A` without a period and then a header runs too (STR-372), as the period can be left out (`paragraphPeriod`).
- A header further back in the comment, `PROGRAM-ID. A. THIS PROGRAM. PROCEDURE DIVISION.`, does not end it: only what stands directly behind the name is looked at. It is told, see below.
- `commentEntry` ends by the next part.

What is found is then parsed by the rules which are there: `[replaceStatement]`, `[metadata]` and the divisions of `programDefinition`. A COPY is left as a gap, which tells the missing copybook.

**`Places` (`cobaltite-cobol/src/sources/places.rs`) has to know the same AUTHOR.** It says where a comment-entry is, and takes AUTHOR only as the first word of a line. It takes it behind a period too: `first || self.last.0 == "."`, still only in the Identification Division. So in `PROGRAM-ID. A. AUTHOR. ME.` with `COPY THE BOOK.` in area B of the next line nothing is copied and nothing told (STR-382). RPL-092, 096 and 097 stay.

**What COPY and REPLACE are in a comment-entry is not decided here.** REPLACE is a word of the comment in every dialect ([copy-replace.md](copy-replace.md)). COPY is one for Micro Focus, IBM, GnuCOBOL and the standard of 1985 (HRLHLHCOMP02; Enterprise COBOL 6.4 Language Reference, printed p. 692; X3.23-1985, XII-2; cobc 3.2); with OSVS, and so with DOSVS (HRLHLHDDVS01), Micro Focus does it. The place is `Dialect::has_no_copy_in_comment_entries`.

With `--preprocess` COPY and REPLACE are gone before the grammar comes, as trees which it passes over, and the rest of their line keeps its columns ([copy-replace.md](copy-replace.md#what-stands-behind-a-statement-on-its-line)). So `PROCEDURE DIVISION.` behind them is the next word behind the name, and a header (STR-380, 381). Where the copybook ends in a comment-entry, as `AUTHOR. ME.`, the words behind the COPY are in that comment, and are told.

**Strict mode**: `programIdParagraph` ends with `[commentEntryAfterProgramName] [headerOutsideAreaA]`, and

```
private def headerOutsideAreaA = %except(IBM ISO<2002 FLAGOSVS FLAGDOSVS FLAGVSC2 ICONISO2002 ICONMF) %at headerBehindName end
```

takes nothing, as `omittedDataDivision` and its like. `words()` gets the ending `OutsideAreaA`, as it has `WithoutWith`, so it says `PROCEDURE: ISO standard COBOL does not have this header outside area A.` (STR-397). The mark takes nothing, so the check names the word behind it (`Words::behind`). Micro Focus and GnuCOBOL say nothing. The sentence "It may start in area B" has the icons ISO2002 and MF (HRLHLHCPRO01U984), so `FLAG` with OSVS, DOSVS or VSC2 reports it, as each other syntax with these icons. Only a header directly behind the name is told: the others in area B, also one behind a REPLACE, need a check of their own. The mark `PROGIDCOMMENT` stays on the comment, and so does what `FLAG` says of it.

### Where a comment-entry ends

In fixed, variable and TANDEM format by the page of each dialect. In free format there is no area A: the entry ends with its line, in every dialect (HRLHLHPDFX01; cobc 3.2 with `-free`). What the columns are says "By source format" below.

| The comment-entry ends | Who | Pages |
| --- | --- | --- |
| at each line which begins in area A, columns 8 to 11 | Micro Focus without OSVS and DOSVS | HRLHLHPDFX01, "restricted to area B of those lines; the next line commencing in area A begins the next non-comment entry"; HRLHLHPDFX09 for DATE-COMPILED; HRLHLHGLOS01 (VC 11.0 ja) and `lrglos` of Net Express 3.0, "or encountering any character in area A", with the icon MF |
| | IBM, ILE | Enterprise COBOL 6.4 Language Reference, p. 117, "must not be written in Area A"; ILE COBOL 7.5, PDF p. 98 |
| | the standard of 1985 | X3.23-1985, IV-42 and IV-43: an entry goes on "in area B of the next nonblank line" |
| | GnuCOBOL | cobc 3.2, measured with each `-std` |
| | RM/COBOL, ACUCOBOL-GT, NonStop | RM/COBOL 12 Language Reference, PDF p. 69; ACUCOBOL-GT 8.1.3 Reference Manual, PDF p. 23; COBOL Manual for TNS/E and TNS/X, PDF pp. 97 and 100 |
| at a header in area A, or at one of the nine words PROGRAM-ID, AUTHOR, INSTALLATION, DATE-WRITTEN, DATE-COMPILED, SECURITY, ENVIRONMENT, DATA, PROCEDURE there; other text in area A is comment | Micro Focus with OSVS or DOSVS | HRLHLHPDFX01, the part with the icon OSVS; HRLHLHCLANU919, "a division, section or paragraph name that is a reserved word"; DOS/VS COBOL is as OS/VS COBOL but for what HRLHLHDDVS01 lists |
| the same | Hitachi, Fujitsu, the standards from 2002 on, which have no comment-entries, and the parser without a dialect (the commands take IBM then) | no page read tells it (Hitachi: 3021-3-602-50, PDF pp. 806 to 808, has these paragraphs with `-Compati85,IDParag` and no word on areas), so nothing which runs is stopped |

In the last row the standards from 2002 on have the OPTIONS paragraph, so `OPTIONS .` in area A is a header there and ends the comment (STR-421); Hitachi and Fujitsu have no page which gives it, and there it stays a comment.

- **VSC2 changes nothing here**: its icon in HRLHLHPDFX01 is on SKIP1, SKIP2, SKIP3, EJECT and TITLE, which may stand alone on a line in the comment and do not end it. They are trees before the grammar comes, which `commentEntry` passes over in every dialect, also in area A (STR-408). MS, DG and RM have no page on comment-entries; the pages of BS2000 (HRLHLHDSNI01U915, U916) have none on areas.
- HRLHLHCLANU919 has the icon OSVS on "or encountering any character", against HRLHLHPDFX01 and the glossary, which has MF there. The page of the paragraphs counts: with the icon as it stands OSVS would be the stricter one, and HRLHLHPDFX01 lets just that one use area A.
- **In the last two rows a header is what `header_at` takes**, so `WORKING-STORAGE SECTION.` or `LINKAGE SECTION.` ends the comment with OSVS too; OPTIONS is one there only where the dialect has that paragraph (ISO 2002 and later; not OSVS and DOSVS). The nine words, and REMARKS and DATE-MODIFIED, count alone in columns 8 to 10; in column 11 a header is needed: `DATA IS SMALL.` there is comment.
- The parse is told by `Parse::with_comments(Comments { behind_program_name, in_area_a, options_paragraph })`, which takes the place of the one bool named above. `Dialect::comments` sets `in_area_a` for the last two rows of the table: `word_directives.osvs || word_directives.dosvs`, or a name of these dialects, and `options_paragraph` for GnuCOBOL and ISO 2002 and later (above). In `Dialect::comments` each name is written out, so that a new dialect gets its row only with its page.
- The end is by area and not by a list of words: with the nine words alone, `PROGRAM-ID. A. AUTHOR. ME.` with `WORKING-STORAGE SECTION.` on the next line would be one comment.

**Text behind a comment-entry which is no header is refused with its reason, by every command.** `metadata` in `Cobol.kg` is

```
entry ( entry | replaceStatement | an EXEC SQL INCLUDE | optionsParagraphHere optionsParagraph | (%not (anyPart | copyStatement | replaceStatement | an EXEC SQL INCLUDE)) textBehindComment )*
private def anyPart = (%not lowerLevel) ( paragraphStart | sectionStart | divisionStart | typeBodyStart | PROGRAM-ID | the name of an entry, period | eof ) | optionsParagraphHere end
def textBehindComment = --> (%at anyPart) end
```

so the parse goes on behind it and the tree has the node `textBehindComment`. A `REPLACE` or an `EXEC SQL INCLUDE` in area A between two paragraphs does not end them; one which was not done is told as elsewhere. `cobaltite-semantics` gives for each one an issue, `Certainty::Sure`, with the new ID `check.syntax.text-behind-comment` (`SYNTAX_TEXT_BEHIND_COMMENT`) at its first word, in `source_units::check`, and nothing else is told of the unit; the lowering passes over the node among what is not understood (`NotUnderstood::is_told_by_itself`), so it is told once. `format` leaves such a program alone and `unknown` lists the text, as of any text which was not read; `flow`, `layout` and `uses` show the rest, and tell it. A `Sure` issue is refused by the lowering, and is a problem of check, lint and the editor; the ID goes into `TOLD` for `analyze`. The text, of `text_behind_comment(paragraph, format, dialect)`:

```
this line begins in area A, so it ends the comment-entry of AUTHOR, and it is no header (HRLHLHPDFX01); begin it in column 12, or make it a comment line with * in column 7
```

In free format, where the entry has ended with its line:

```
in free format the comment-entry of AUTHOR ends with its line, and this line is no header (HRLHLHPDFX01); write *> before it
```

In TANDEM format it is the first text with `column 6` and `column 1`. The words for free format are used where the first word of the text or the word AUTHOR stands in a line of free format, by their tags; else the columns are those of the format of the text.

**Where the header of the statements is in that comment, the way out is another one**: `AUTHOR. ME. PROCEDURE DIVISION.` with `DISPLAY "RAN".` below, in free format, or with a paragraph in area A. If `lost_header` finds a header in the entry before the text, the end of both messages, from the semicolon on, is `; PROCEDURE DIVISION stands in that comment: begin it on a line of its own`, and for fixed, variable and TANDEM format `in area A`. The lost header is not told once more (STR-412).

The page is that of the dialect: `(HRLHLHPDFX01)`, `(Enterprise COBOL 6.4 Language Reference, p. 117)`, `(X3.23-1985, IV-43)`, `(RM/COBOL Language Reference 12, PDF p. 69)`; GnuCOBOL has none. Several lines up to the next header are one node and one message. COPY and REPLACE as whole statements there are done or told as missing, as everywhere; `END PROGRAM A.` ends the program, with its own message.

**A number is no item because it is a level number.** A division without its header begins with level 01, 77 or 78, so only these are parts there: `12 HIGH STREET, LONDON.` is text, and told as above (STR-413). A level 78 is one only where a separator ends it: `78TH STREET, LONDON.` and `78-80 MAIN STREET.` are one character-string each and no level number (ISO 1989:1985 4.2.1; HRLHLHCLANU904, HRLHLHCLANU905), so they are text, fixed and free; `level78` is a native rule which checks the next token as `levelNumber` does, and the three places there which match a level number (`typeBodyStart`, `omittedWorkingStorageSectionHeader` and `omittedMethodWorkingStorageSectionHeader`) use `(levelNumber | level78)`. `anyPart` starts with `(%not lowerLevel)`, a native rule which takes nothing and is true for a level number other than 01, 1, 77 and 78. A line as `1 MAIN STREET.` is still read as an item, and its message is that of the item.

### By source format

Each rule asks the format of the word which it looks at (`SourceFormat::for_token`), not that of the first word of the comment: a directive can change the format in the middle. One function has the columns, `SourceFormat::area_a` in `cobaltite-cobol`:

| Format | Area A | Header behind the program name | Comment behind it ends | Comment-entry of AUTHOR ends |
| --- | --- | --- | --- | --- |
| fixed, and no format given | 8 to 11 | on the same line, or behind column 11 | at a word in area A | by the table above |
| variable | 8 to 11 | the same | the same | the same |
| free | none | a header, COPY, REPLACE, OPTIONS and END end the comment (OPTIONS is then read as the OPTIONS paragraph in every dialect, STR-422); it ends with its line | with its line | with its line |
| TANDEM (NonStop, indicator in column 1; COBOL Manual for TNS/E and TNS/X, PDF p. 39, figure 1) | 2 to 5 | behind column 11; before that column nothing is a comment | at a word up to column 11 | at a line in columns 2 to 5; at a header or one of the nine words up to column 10 too |

- **TANDEM keeps what runs**: a header in column 6 behind `AUTHOR. ME.` is one, though area B begins there. Only text in columns 2 to 5 is refused, by COBOL Manual for TNS/E and TNS/X, PDF p. 97: "area A of those lines contains space characters only".
- **A line of free format behind an entry which began in fixed format ends it**, as each line there does: `>>SOURCE FORMAT IS FREE` or `$SET SOURCEFORMAT"FREE"` behind `AUTHOR. ME.` A header there counts in each column (STR-415). Text there is refused, with the words for free format; cobc 3.2 refuses it too.
- **A line of fixed format behind an entry which began in free format** is not in the entry: that has ended with its line. Text there, also in area B, is refused with `in free format the comment-entry of AUTHOR ends with its line`: as the word AUTHOR stands in free format (STR-415).
- **The formats which are not read stay refused** before all this: SOURCEFORMAT"TERMINAL", "CRT", "XOPEN" and the others (HRCDRHCDIR63).
- In free format the form of a header is not asked, and its division is not looked for later: `PROGRAM-ID. A. DATA DIVISION. SEE THE BOOK.` is refused there.
- `lost_header` works in each format; its way out names area A only where there is one: `begin it on a line of its own` in free format, `in area A, columns 2 to 5` in TANDEM format.
- A copybook can have a format of its own; its words have their own tags, so the same holds.

### What is told

`source_units::lost_header(p) -> Option<(Rc<Tree>, String)>` goes through the nodes `commentEntry` and `commentEntryAfterProgramName` of a program, not of those in it, and asks `header_at` at each word. The first header is told, that of the Procedure Division before all others, of which the program has no node: `dataDivision` for DATA DIVISION, also where its header was left out, `localStorageSection` for LOCAL-STORAGE SECTION, and so on. Paragraphs are not told, nor a section whose division has its header in the program: by the rule above the words are then no header. Where a copybook is not read (`is_whole`), nothing is.

| The program | What is told, at the first word of the header | Rows |
| --- | --- | --- |
| has no Procedure Division, and the header is PROCEDURE DIVISION | `A has no PROCEDURE DIVISION, so it does nothing: this one is in the comment behind AUTHOR (HRLHLHPDFX01); begin it in area A, columns 8 to 11, on a line of its own` | STR-390, 393 |
| lacks another division or section | `LOCAL-STORAGE SECTION is in the comment behind AUTHOR here, so it is no header, and B has no other (HRLHLHPDFX01); begin it in area A, columns 8 to 11, on a line of its own` | STR-394 |
| has no Procedure Division, no header in a comment, and a comment behind the program name, by PROGID-COMMENT or by any other text | `A has no PROCEDURE DIVISION, so it does nothing: this text behind the program name is a comment (HRLHLHPDFX02); write PROCEDURE DIVISION. in area A before its statements`, at the first word of the text | STR-392 |

- `behind AUTHOR` is the name of the paragraph, or `behind the program name`. With PROGID-COMMENT the page is HRCDRHCDIR94, and the sentence has `, which PROGID-COMMENT asks for` behind `comment`. `Settings::program_id_comment` has the directive for it; the other headers in such a comment are not told, as the directive asks for the comment. In free format the remedy is `begin it on a line of its own`.
- The pages are for Micro Focus alone, by `page`.
- **For Micro Focus it is a warning, and the status stays 0**: the comment and the missing division are both valid. `check` and `lint` tell it as `uncertain`.
- **The other dialects refuse a program without a Procedure Division, and the refusal stands at the header or the text and says why**: `A has no PROCEDURE DIVISION: this one is in the comment behind AUTHOR; begin it …`. `lower.rs` asks `lost_header` where it makes that error. `check` tells the same words as `uncertain` (STR-391).
- A new ID, `check.program.lost-header`, for all three: `PROGRAM_LOST_HEADER` in `ids.rs`, in `TOLD`, which `analyze` reads, in the list of `warn_as_check` in `run.rs`, which run, compile and java read, and in `json.md`. A program which a `CALL` finds is told once, as each program of a source is.
- One thing is told of a unit. The order in `check` is: what is told of any unit; before `does_nothing`, the first two rows; behind it, the third. So `PROGRAM-ID. E. THIS IS A COMMENT.` directly before `PROGRAM-ID. M.` has the words on the missing END PROGRAM (STR-398).
- No word: `PROGRAM-ID. E.` alone, and a comment in a program which has its divisions (STR-395).

### Who is affected

Runs now, or gives another result:

| Program, fixed or variable format | Old | New |
| --- | --- | --- |
| A header behind the program name | Micro Focus: nothing, status 0. Others: `A has no PROCEDURE DIVISION` | runs |
| `DATA DIVISION. LOCAL-STORAGE SECTION.` or `LINKAGE SECTION.` there | the items were in WORKING-STORAGE: a counter went on from CALL to CALL; for the others, `USING P` was refused | as described: the counter begins again |
| `SPECIAL-NAMES. DECIMAL-POINT IS COMMA.` there | left out | counts, as on a line of its own |
| `SPECIAL-NAMES. DECIMAL-POINT IS COMMA.`, `SOURCE-COMPUTER. PC WITH DEBUGGING MODE.`, `OBJECT-COMPUTER. PC MEMORY SIZE 1000 WORDS.`, `REPOSITORY. FUNCTION ALL INTRINSIC.` in area A behind `AUTHOR. ME.` | in the comment, and the clause did not count: `1,5` was not understood, `TRIM(" A ")` without `FUNCTION` was not supported, a debugging line was text without the clause | parsed as on a line of its own without AUTHOR: runs, the clause counts (`1,50`, `A` with Micro Focus, `12` for the debugging line), and a word which is no clause is refused as there (`SPECIAL-NAMES. NONE.`, `REPOSITORY. NONE.`) (STR-423) |
| `OPTIONS.` with its clauses, or bare, in area A behind `AUTHOR. ME.`, GnuCOBOL | before the change in the comment; in the first version refused with the text-behind-comment message | the comment-entry ends at the line and the OPTIONS paragraph is read: runs; a clause which is none of OPTIONS, or any word after bare `OPTIONS.` which may not follow (`OPTIONS. NONE.`, `OPTIONS. FOO.`), is refused by the parse at that word (`Incomplete parse`), not as text behind the comment; a clause without its closing period is refused at the next word (`PROCEDURE DIVISION.` at 4:8, `Incomplete parse`) (STR-419) |
| the same, ISO 2002 and later | in the comment (AUTHOR is outside the dialect; `--strict` tells it) | runs, and OPTIONS is read; a clause which is none, or a word after bare `OPTIONS.` which may not follow, is refused by the parse at that word (`Incomplete parse`); a clause without its closing period at the next word (`PROCEDURE DIVISION.` at 4:8, `Incomplete parse`) (STR-421) |
| the same, Micro Focus, IBM, ISO 1985, RM/COBOL, ACUCOBOL-GT, NonStop, ILE | before the rule in the comment; with the rule refused with the text-behind-comment message | refused as with the rule, with the page of the dialect: these dialects have no OPTIONS paragraph (STR-420) |
| `OPTIONS.` with its clauses, or bare, behind the program name on its line or from column 12 on in the next line, fixed, variable or TANDEM format: GnuCOBOL and ISO 2002 and later | a comment: ran, not read | the OPTIONS paragraph is read; a clause which is none is refused by the parse at that word (`Incomplete parse`) (STR-422) |
| `OPTIONS.` with its clauses, or bare, behind the program name on its line or the next line in free format: every dialect | the clauses were already read as the OPTIONS paragraph in every dialect (as on a line of its own); bare `OPTIONS.` stopped with `Incomplete parse` (two periods were asked); `--strict` did not tell Micro Focus | the paragraph is read in every dialect: clauses and bare `OPTIONS.` run, a clause which is none is refused by the parse at that word (`Incomplete parse`), a clause without its closing period at the next word (`PROCEDURE DIVISION.`); `--strict` tells Micro Focus too (as IBM, ISO 1985, RM/COBOL, ACUCOBOL-GT, NonStop and ILE), nothing for GnuCOBOL, ISO 2002 and later, Fujitsu and Hitachi (STR-422) |
| `OPTIONS.` alone on a line of its own in area A after PROGRAM-ID (in TANDEM format in columns 2 to 11 of the next line), bare `OPTIONS.` | stopped with Incomplete parse in every dialect (two periods were asked) | runs in every dialect, also Fujitsu and Hitachi: MF, IBM, ISO 1985, RM/COBOL, ACUCOBOL-GT, NonStop and ILE are marked outside for `--strict`; GnuCOBOL and ISO 2002 and later have the paragraph; no page read gives it for Fujitsu and Hitachi, where the clauses form already ran today and strict says nothing (STR-422) |
| `OPTIONS.` with its clauses, or bare, on the line after `AUTHOR. ME.` in free format: GnuCOBOL and ISO 2002 and later | before the change `not understood: OPTIONS...`; in the first version refused with the free-format message | runs, and OPTIONS is read; a clause which is none is refused by the parse at that word (`Incomplete parse`); a clause without its closing period at the next word (`PROCEDURE DIVISION.` at 4:1, `Incomplete parse`); on the line of AUTHOR it stays in the comment and runs (STR-426) |
| the same, Micro Focus, IBM, ISO 1985, RM/COBOL, ACUCOBOL-GT, NonStop, ILE, Fujitsu and Hitachi | before the change `not understood: OPTIONS...`; in the first version refused with the free-format message | refused with the free-format message of STR-411, at the first word of the line (`in free format the comment-entry of AUTHOR ends with its line, and this line is no header; write *> before it`) (STR-426) |
| `REPORT.` in area A behind `AUTHOR. ME.` | before the rule in the comment; with the rule refused with the text-behind-comment message | refused as with the rule: no dialect has a REPORT paragraph, and `REPORT SECTION.` is a section (STR-424) |
| Behind a comment-entry, in area A, a section or a level number without its division | in the comment: `X is not defined` | runs |
| COPY of a book which is not there, behind the program name | not told without `--preprocess` | told, as elsewhere |
| A program which lost its header to a comment | Micro Focus: silent | a warning, the status stays 0 |

**These three kinds ran and stop, each with a message:**

| Kind | Pages | Way out |
| --- | --- | --- |
| 1. A header of a section of the Data Division behind the program name, whose entries were read as WORKING-STORAGE and are none for that section: LINKAGE, used without `USING`; FILE, REPORT and COMMUNICATION with entries without FD, RD and CD; SCREEN where the dialect has none here, and with Micro Focus and GnuCOBOL `DISPLAY` of such an item, which then needs a screen (STR-379, 407) | LINKAGE: HRLHLHPDF307; IBM, PDF p. 193, "storage within the program is not reserved"; X3.23-1985, X-13. FILE: HRLHLHPDF302; IBM, PDF p. 212; X3.23-1985, VII-21; COMMUNICATION: XIV-2. The header: as above. For cobc 3.2 the program is one to be called: it ends without a word | write `WORKING-STORAGE SECTION`, or `USING` |
| 2. A comment behind the program name in the form of a header, where the program has no such division, section or paragraph below in area A: `DATA DIVISION. SEE THE BOOK.`, `WORKING-STORAGE SECTION. SEE THE BOOK.`, `SPECIAL-NAMES. NONE.` (STR-376, 386) | no dialect has a comment there: HRLHLHPDFX02; IBM, PDF p. 129; X3.23-1985, X-10; cobc 3.2 refuses each | a comment line, `*` in column 7; for Micro Focus also PROGID-COMMENT |
| 3. A line of the comment-entry of AUTHOR and its like which begins in area A, or in free format where the entry began in another one, and is no header which fits there: `THIS IS A COMMENT.`, a statement, COPY, `END PROGRAM`, a paragraph; in column 11 also a word of the old list (STR-389, 403, 409). In the dialects without the OPTIONS paragraph also `OPTIONS.` with its clauses and bare (STR-420) | the next line in area A is no comment: HRLHLHPDFX01; IBM, p. 117; X3.23-1985, IV-42 and IV-43; RM/COBOL 12, PDF p. 69; cobc 3.2 refuses text there (measured: `THIS IS A COMMENT.` in area A; `OPTIONS.` with its clauses it takes as the OPTIONS paragraph, which GnuCOBOL has). Not with OSVS, DOSVS and for Hitachi | the message says it: begin the line in column 12, or make it a comment line |

**That it is only these is tried by a test** (`program_headers_sweep.tsv`): 72 kinds of line (each division, section and paragraph, with its text, with a comment and with entries below; statements, items, own paragraphs and sections; comments; COPY, REPLACE, EXEC, END PROGRAM), behind `PROGRAM-ID. A.`, `PROGRAM-ID. A. AUTHOR. ME.` and `AUTHOR. ME.` on its line, each on the same line, in area B, in column 11 and at the start of area A, with Micro Focus, IBM, GnuCOBOL and ISO 1985. Behind `PROGRAM-ID. A. AUTHOR. ME.`, and in area B behind `AUTHOR. ME.`, none stops which ran. None of the three kinds is in NIST or `testdata`. With the OPTIONS paragraph, six rows of kind `OPTIONS` change: `OPTIONS.` behind `AUTHOR. ME.` or `PROGRAM-ID. A. AUTHOR. ME.` in column 11 and at the start of area A `runs` in GnuCOBOL (Micro Focus, IBM and ISO 1985 stay `stops TEXT`), and `OPTIONS.` alone on a line of its own after PROGRAM-ID `runs` in all four (was `stops Incomplete parse`); the other six stay `runs`. The strict mark tells the bare form in Micro Focus, IBM and ISO 1985, and not in Fujitsu and Hitachi, where no page is read.

RM/COBOL is as these four, and Hitachi too, but for kind 3 (STR-410).

**What the user is told.** [source-units.md](../docs/using/source-units.md#a-header-behind-the-program-name-or-in-a-comment) has these programs, each with its message and its way out. [docs/evidence/README.md](../docs/evidence/README.md#end-of-a-comment-entry) has what was searched, and what was measured with cobc 3.2, and [#the-options-paragraph](../docs/evidence/README.md#the-options-paragraph) the pages and measurements of the OPTIONS paragraph.

**Ruled out:**

- To refuse a header in area B for IBM and the standard: headers in area B behind other headers run there.
- To end the comment behind the name at the first header in it: `THE PROCEDURE DIVISION. IS SHORT.` is a comment of a program which runs.
- To refuse, for Micro Focus, a program whose header is in the comment of AUTHOR: both are valid by the pages.
- To refuse any comment behind the program name without PROGID-COMMENT, though format 2 has none: it stops programs which run.

## A COPY before the program which was not read

The page says `COPY "cblproto.cpy".` stands before the Identification Division of the program (HHCLCHCALL17), and Micro Focus lets the Identification Division and PROGRAM-ID be left out (HRLHLHPDF101, HRLHLHPDFX01). So a source may begin with COPY statements and then `PROGRAM-ID`, or `IDENTIFICATION DIVISION`, or the divisions of a program without PROGRAM-ID. Rows: MLF-120 to MLF-123 of [cases/program-structure.tsv](cases/program-structure.tsv). The study cut calls slice A MLF-123 alone; this design takes MLF-120 to MLF-123 (the leading COPY before the program, its valid controls, the IDENTIFICATION DIVISION shape and the unchanged controls) as the slice; slices B to E are MLF-124 to MLF-139.

**Answers:** `crates/cobaltite-grammars/kg/Cobol.kg`, rule `programDefinition`, the `identificationDivision` group of the first alternative of the second branch. The group gets two alternatives: the existing `%notempty ( <items> )` unchanged, and before it a branch for leading COPY statements:

```
( identificationDivision : %notempty (
    ( (copyStatement)+
      %not ( [(ID | IDENTIFICATION) DIVISION .] callPrototypeIdParagraph )
      %not ( [(ID | IDENTIFICATION) DIVISION .] programPrototypeIdParagraph )
      %not ( [(ID | IDENTIFICATION) DIVISION .] functionPrototypeIdParagraph )
      %notempty ( <the items of the identificationDivision group> )
    )
  | %notempty ( <the items of the identificationDivision group> )
  )
```

`<the items>` are the existing items written out in both places: `[ header: ... | omittedIdentificationHeader ]`, `[%only(MF) metadata (%at PROGRAM-ID)]`, `[programIdParagraph | omittedProgramId]`, `[replaceStatement]`, `[optionsParagraph]`, `[metadata]`. A private rule for them would change the node names in messages; write them out. A comment names HHCLCHCALL17 and HRLHLHPDFX01..

- `(copyStatement)+` takes the new branch only when COPY statements stand first; without COPY only the old alternative matches.
- The three `%not` guards are zero-width and hold the prototype paragraphs out of the new branch, so that the rule changes none of them. Without the guards `programIdParagraph` matches `PROGRAM-ID. P` and even `IS` and ends with its zero-width period (`%at (%not .)`), leaving `EXTERNAL` or `PROTOTYPE`; the compilation group fails and the parser falls back to `ParserKind::Copybook` (`crates/cobaltite-parser/src/parser.rs` lines 477 to 488, copybook rule of `Cobol.kg` lines 48-61). With the guards the prototype shapes keep the result they have, which is not one thing: without `IDENTIFICATION DIVISION` a call or program prototype parses the compilation group and gives the skipped problem (status 1); behind `IDENTIFICATION DIVISION` a call or program prototype falls back to `<copybook>` (check and lint exit 0; run prints `M` and exits 0 with a following MAIN, or the prototype-only message and exits 1 alone); a `FUNCTION-ID` prototype, with or without `IDENTIFICATION DIVISION`, stays a compilation group and gives `uncertain: not supported yet: the function F1 is a prototype; define the function in front of the program` in `check` (exit 0) and that message in `run` (exit 1, without a missing-COPY line), `lint` adding `SCP002`. The optional header in the guard sends `COPY ... IDENTIFICATION DIVISION. PROGRAM-ID. P IS EXTERNAL.` to that same path.
- The inner `%notempty ( <the items> )` stops COPY statements alone from satisfying the group. Without it a COPY before ENVIRONMENT DIVISION, DATA DIVISION, SPECIAL-NAMES or a class matches the new branch with empty items: `COPY ... ENVIRONMENT DIVISION. PROGRAM-ID. M.` would become two units and lose the refusal of HRLHLHPDF101; with it those shapes take the existing path unchanged.
- No `%only` or `%except` mark: one grammar parses every dialect (`crates/cobaltite-grammars/src/dialects.rs`), and no dialect rule refuses the form.
- The COPY stays a child of the `programDefinition` (inside `identificationDivision`), so `build::walk` keeps it in `Program::gaps` through `is_left`; the lowering refuses it with the same words (`crates/cobaltite-ir/src/syntax.rs`, `errors_of_gaps`). The product change is this rule alone; the parser fallback and the copybook rule are untouched, and the tests of MLF-123 show the new branch is never taken for a prototype (the call/program fallback behind IDENTIFICATION DIVISION and the FUNCTION-ID prototype message are unchanged).

**What it gives, without preprocessing, with `expand = false`, or with `--preprocess` and a copybook that is not found (tests `apps/cobaltite-cli/tests/copy_before_program.rs`):**

| Source | Before | Now |
| --- | --- | --- |
| `COPY "cblproto.cpy".` then `PROGRAM-ID. MYMAIN.` (example MYMAIN of HHCLCHCALL17; no IDENTIFICATION DIVISION), also free format (`--free-format`) | one unit in `environmentDivision/ioSection/fileControlEntry`; `check` and `lint` report a problem `PROGRAM-ID. MYMAIN. is not known in the INPUT-OUTPUT SECTION: the grammar skips it` (status 1); the program has the file's name; `run`, `compile`, `java` print `not understood: PROGRAM-ID. MYMAIN`, the COPY text, `something is missing here: PROGRAM-ID`, `something is missing here: MYMAIN` and the skipped problem (status 1); `check --for run` has that skipped problem with `refused 1, withheld 4`; `format` says `not formatted, as the parser did not understand the text at 2:8` | one program with a `programIdParagraph`; its name is `MYMAIN` everywhere (`check --json`, `analyze`, the graph, `export`, `missing-copybooks.csv`); `check` and `lint` exit with 0 and tell only the preprocessing warning; `check --for run,compile,java` has only the run refusal at the COPY (`refused 1, withheld 0`); `run`, `compile`, `java` tell only `something is missing here: COPY "cblproto.cpy". (its text is not in the program: ...)`; `format` formats it unchanged (`0 would be changed, 0 not formatted`, as without COPY) |
| `COPY ...` then `IDENTIFICATION DIVISION. PROGRAM-ID. MYMAIN.`, with and without END PROGRAM | two source units: a COPY-only unit named by the file, and the program; `check` tells only preprocessing; `lint` warns `SCP002` for the COPY unit (and for MYMAIN too without END PROGRAM); `run`, `compile`, `java` tell only the COPY text | one program `MYMAIN` with the COPY in its Identification Division; `check` and `lint` tell only the preprocessing warning and no `SCP002` with or without END PROGRAM (a single program without END PROGRAM has none); `run`, `compile`, `java` tell only the COPY text |
| `COPY ...` then `IDENTIFICATION DIVISION.` with no PROGRAM-ID (valid Micro Focus, named by its file) | two units: the COPY unit has the file's name, the program behind is `uncertain: not supported: what starts here is not a program, as it has no PROGRAM-ID, and only the first one of a file can have the name of the file (HRLHLHPDFX01)`; `lint` adds `DAT010` and `SCP002` twice; `run` tells the COPY text and the HRLHLHPDFX01 refusal | one program named by its file; `check` and `lint` tell only the preprocessing warning, no HRLHLHPDFX01, `DAT010` or `SCP002`; `run`, `compile`, `java` tell only the COPY text |
| `COPY ...` then `ENVIRONMENT DIVISION.` with no PROGRAM-ID (valid Micro Focus, named by the file) | two units: the COPY unit has the file's name; the program behind is `uncertain: not supported: what starts here is not a program, as it has no PROGRAM-ID, and only the first one of a file can have the name of the file (HRLHLHPDFX01)`; `run` tells the COPY text and the same refusal; `lint` adds `DAT010` and `SCP002` | the same (the guards keep this shape on the existing path) |
| `COPY ...` then `DATA DIVISION.` or `SPECIAL-NAMES ...` with no PROGRAM-ID | one unit named by the file; `check` only the preprocessing warning; `run` only the COPY text | the same |
| `COPY ...` then `ENVIRONMENT DIVISION.` then `PROGRAM-ID. M.` | `check` and `run` refuse: `the text before PROGRAM-ID M is a program of its own without PROGRAM-ID and PROCEDURE DIVISION` (HRLHLHPDF101), status 1 | the same (inner `%notempty` keeps it on the existing path) |
| `COPY ...` then a call prototype `PROGRAM-ID. P IS EXTERNAL.` or a program prototype `PROGRAM-ID. P IS PROTOTYPE.`, **without** IDENTIFICATION DIVISION | `check`: problem `PROGRAM-ID. P IS EXTERNAL.` (or `IS PROTOTYPE`) `is not known in the INPUT-OUTPUT SECTION: the grammar skips it`, status 1; `run` refuses with `not understood`, missing tokens and that problem, status 1 | the same (`%not` guards send it to the existing path, which gives the compilation group) |
| `COPY ...` then `IDENTIFICATION DIVISION. PROGRAM-ID. P IS EXTERNAL.` or `... IS PROTOTYPE.`, with a following MAIN or alone | parser falls back to `<copybook>` (`ParserKind::Copybook`): `check` and `lint` tell only preprocessing and exit 0; `run` prints `M` and exits 0 with MAIN, or `there is no program, only prototypes, which are never executed (HRLHLHPDF601)` and exits 1 alone | the same (`ParserKind::Copybook` fallback; the guard with the optional header sends it to the same path) |
| `COPY ...` then `FUNCTION-ID. F1 IS PROTOTYPE. END FUNCTION F1.`, with or without `IDENTIFICATION DIVISION.` | compilation group, not `<copybook>`: `check` `uncertain: not supported yet: the function F1 is a prototype; define the function in front of the program`, exit 0; `lint` adds `SCP002`; `run` that message, exit 1, with no missing-COPY line | the same |
| `COPY ...` alone | `procedureWithoutHeader` sentence; `check` only preprocessing; `run` `not supported: a program of sentences alone, without the header of its Procedure Division (HRLHLHPDF601)` | the same (branch 1 of `programDefinition` matches first) |
| `COPY ...` then `IDENTIFICATION DIVISION. CLASS-ID. FOO. END CLASS FOO.` | two units: a COPY unit named by the file (its COPY under `environmentDivision`) and the class; `check` only preprocessing, `lint` `SCP002` for the COPY unit, `run` the COPY text and the class error, status 1 | the same words and exit status; the COPY node is under `identificationDivision` |
| a main program with a leading COPY which contains a nested program | misread as the rows above, with the nested `PROGRAM-ID` uncertain | the main program is read; the nested program is what the same source without COPY gives (`PROGRAM-ID` of the nested program uncertain: the grammar reads a nested program with its header IDENTIFICATION DIVISION); a COPY before a nested program is unchanged |
| `REPLACE ...` before `PROGRAM-ID`, no COPY, or a COPY inside a program | unchanged | the same |
| two COPYs, a comment or a directive before or between them | the same skipped problem as the MYMAIN row | the same as the MYMAIN row |
| other dialects (`GC`, `IBM`, `--dialect GC --rules MF`) | the same skipped problem as the MYMAIN row | the same as the MYMAIN row (no dialect mark) |
| `--preprocess` with a copybook found (own file, or the text of the page) | runs | the same (MLF-120) |

- **No refusal is added or moved.** The existing refusal for a COPY whose text is not there (`something is missing here: COPY ...`, `crates/cobaltite-ir/src/syntax.rs::missing`) stays at its place, before anything runs; its remedy is the same: give `--preprocess` (or remove `expand = false`) and the folder of the copybook with `-I` or `[copybooks] paths`. The MYMAIN shape has no `check.syntax.skipped` problem and status 0; the refusals of HRLHLHPDF101 (`COPY ... ENVIRONMENT DIVISION. PROGRAM-ID. M.`), of the no-IDENTIFICATION-DIVISION prototypes and of COPY alone stay unchanged; the call and program prototypes behind IDENTIFICATION DIVISION keep the `<copybook>` fallback, and FUNCTION-ID prototypes their function-prototype message.
- **Where the same question is answered:** `crates/cobaltite-grammars/kg/Cobol.kg` (`programDefinition` and, read and untouched, the `%nokeywords copybook` rule); `crates/cobaltite-parser/src/parser.rs` (lines 477 to 488) (`ParserKind::Copybook` fallback, read and untouched; reached for the call and program prototypes behind IDENTIFICATION DIVISION, the same; FUNCTION-ID prototypes stay a compilation group; not reached for the new branch's shapes); `crates/cobaltite-semantics/src/build.rs` (`program()` reads `programName` from `identificationDivision`, `walk` collects the COPY as a gap, `left_in_text`); `crates/cobaltite-semantics/src/source_units.rs` (`taken_in`, `has_left_over`, `is_own_heading`: the skipped PROGRAM-ID no longer exists for the MYMAIN shape, so they are not reached; for the shapes with text before PROGRAM-ID they are reached the same); `crates/cobaltite-semantics/src/lib.rs::skipped_clauses` and `crates/cobaltite-semantics/src/water.rs` (nothing skipped in MYMAIN; unchanged in the old-path shapes); `crates/cobaltite-ir/src/lower.rs` (`heading`, `by_file`, `why_no_program`) and `crates/cobaltite-ir/src/syntax.rs` (`errors_of_gaps`); `crates/cobaltite-java` and `crates/cobaltite-llvm` (through the lowering); `check`, `lint`, `graph`, `analyze`, `export` (the model's `name`, `Program::gaps`); the formatter (tokens of a `copyStatement` are protected; the COPY line keeps its columns, the rest formats as without COPY).
- **Not yet:** the built-in copybooks themselves (slices B to E, rows MLF-124 to MLF-139 in the cut table of [rules-to-code.md](rules-to-code.md)); a COPY before a call, program or function prototype (slice C, MLF-130; each keeps the results above); a COPY before ENVIRONMENT DIVISION with no PROGRAM-ID (kept as two units).

## A comma between two digits in an argument (GUID-B798A606, HRLHLHCLANU904)

HRLHLHCLANU904 says that a comma is a separator only with a space after it, while example 4 of GUID-B798A606 (parameterized sections, Visual COBOL and Enterprise Developer 9.0) writes `display b(a(8,9 + c(5)))` without a space and gives the output of two arguments (`+0000000111`). **PM decision (5): the example wins in the places which are arguments, not globally.** `base.rs` `commaSeparatesDigits` (crates/cobaltite-grammars/src/base.rs (line 276-287)) for Micro Focus (`CommaBetweenDigits::SeparatesSubscripts`) returns true when the innermost of `argument`, `subscript`, `arg`, `nested`, `referenceModifier` (the rules around the comma, `Parse::innermost`) is `subscript` or `argument` (was `subscript` alone).

- **Arguments.** A comma right between two digits without `DECIMAL-POINT IS COMMA` separates arguments in every `argument` list of Micro Focus: a parameterized section called as a function (`a(8,9 + c(5))`, parsed as `identifier_format2` or `functionWithoutKeyword`; STF-528, STF-530, STF-532), a function of the user (`F(8,9)`; STF-547), an intrinsic function (`FUNCTION MAX(8,9)`; STF-532) and the same without `FUNCTION` when REPOSITORY names it (`MAX(8,9)`; STF-548), managed method arguments (`INVOKE OO "m1" USING 8,9`; STF-549), `tableContents` (`TABLE OF (1,2)`; STF-550), `index` (`L[1,2]`; STF-551), `contentValues` (`SET CONTENT OF L TO (8,9)`; STF-552) and the arguments of `functionWithoutKeyword` (STF-547, STF-548). The example's six lines give `+0000000024`, `+0000000029`, `+0000000016`, `+0000000028`, `+0000000037`, `+0000000111` (STF-528). The rows of the other places have the same result as their spaced controls: STF-547 `0017`; STF-548 `9`; STF-549 to STF-552 the refusal of the spaced form (`TABLE OF (1,2) is not an object reference, NULL or SELF`, `not supported: L[1,2]`, `(8,9) is not an object reference, NULL or SELF`), and STF-549 with the class/method program of `control_cases` (CTL-379) runs `SEEN` and `END`.
- **Not changed.** Subscripts: the innermost is `subscript`, so `t(1,2)` is two subscripts and gives `t needs 1 subscript, but has 2` as today (STF-534, STF-535); `a(8,9)` with two one-digit arguments already parsed as two subscripts and gives `+0000000017` (STF-531); `CALL "P" USING 8,9` uses the private `arg` rule, not `argument`, and stays `not understood: using 8,9` / `not supported: using 8,9` (STF-536); an arithmetic expression outside an argument (`nested`), a reference modifier, and `DISPLAY 8,9` outside an argument (`not understood: 8,9`) stay as today (STF-537); with `DECIMAL-POINT IS COMMA` the comma remains the decimal point of a literal (the `periodIsDecimalPoint` guard of `separated`, `CobolPreprocessing.kg:236-252`). GnuCOBOL separates everywhere as today (`CommaBetweenDigits::Separates`); IBM, ISO and the others as today (`Refused`).
- **The comments and the note.** `decimal_comma.rs:22-31` and the `delimited`/`separated` comments of `CobolPreprocessing.kg:230-250` say: for Micro Focus, a separator in subscripts and in arguments (GUID-B798A606 example 4). The compatibility README bullet on example 4 (en, zh, ja) changes from "`8,9` is a decimal here" to: example 4 runs as the page writes it, including `b(a(8,9 + c(5)))`, because in Micro Focus a comma right between two digits separates arguments in argument lists; outside them HRLHLHCLANU904 holds. `crates/cobaltite-interp/tests/micro_focus.rs` (`parameterized_sections`, its comment and the sixth line) gets the no-space line as the page writes it; the spaced line stays a check.
- **Programs which ran before:** none change. Programs refused before (`FUNCTION MAX(8,9)`, the no-space lines of example 4, STF-549..552) now parse as their spaced controls (STF-528, STF-530, STF-532, STF-549..552); the spaced lines and the subscript controls give the same result as today (STF-529, STF-531, STF-534, STF-535); STF-547, STF-548 and the spaced controls of STF-549..552 already ran today (their no-space forms did not) and stay.
- **Tests.** Grammar change: `COBALTITE_GOLDEN=full`, `-p cobaltite-semantics -p cobaltite-interp`, `three_ways` at the merge. New rows STF-528 to STF-537 and STF-547 to STF-552 in `design/cases/strings-dialects.tsv`, added with the code, with programs in the new test `apps/cobaltite-cli/tests/strings_dialects.rs::comma_in_arguments_guid_b798a606` (which runs `run`, compiled programs and Java through its `Folder`), since `strings_cases.rs` and `structure_cases.txt` write fixed headers and items; `micro_focus.rs::parameterized_sections` extended with the no-space sixth line; `test:rules:design_cases`.

## Refusals

| What | Where |
| --- | --- |
| A comma right between two digits in an argument list of another dialect than GnuCOBOL (`not understood: 8,9` / `not supported: …`), and outside an argument even of Micro Focus (STF-537); in `CALL ... USING` (STF-536) | before the run, `base.rs::commaSeparatesDigits` |
| Divisions in another order, statements behind an end marker, a prototype behind a program | the parser, before anything runs |
| An alphabet with a character twice, or with a number outside 1 to 256; signs which a currency string or a PICTURE SYMBOL cannot have | `check` and the three ways |
| Text before a program, which is one of its own without a name and a Procedure Division | `check` and `lint`; the three ways in the source which starts the run, at the text (HRLHLHPDF101) |
| A program without PROGRAM-ID which is not the first of its file | `run`, compiled and Java, at its first word (HRLHLHPDFX01) |
| Text of a data entry which the grammar skips | `check` and `lint` ([above](#text-skipped-in-a-data-entry)); the three ways in the lowering |
| A name which is not unique, a wrong qualifier, a name of another program | where it is used |

## Known limits

- An entry in a form which the grammar does not have yet (`TYPE "System.DateTime"` of managed COBOL, `SPECIAL-NAMES CHART STATUS` of ACUCOBOL-GT) is an error of `check`, as `run` refuses it.
- Behind anything which the reading found every skipped text of an entry is uncertain, also in another program of the source, and where it cannot change the entry.
- Text skipped in a statement (`MOVE 1 TO N B 5 C.`) is told by `run` alone.
- Unsettled: whether a RECURSIVE program without a Local-Storage Section can call itself. HRLHLHPDFX02 allows it, and HRLHLHPDF306 of version 11.0 does not. Such a program is refused.
- RECURSIVE where HRLHLHPDFX02 forbids it is executed, if the program has a Local-Storage Section: in a contained program, in a program which contains another, and in an INITIAL one.
- PROGRAM-ID with AS: the outside name is not found, and the inside one is, against HRLHLHPDFX02.
- Not yet, and refused: a program of sentences alone, without the header of its Procedure Division, functions of the user in Java and some of their forms ([mf-user-functions.md](mf-user-functions.md)), SYMBOLIC and collating sequences of EBCDIC, currency strings in Java, switches of several programs in compiled programs and in Java, parts of ADDRESS OF PROGRAM ([mf-program-address.md](mf-program-address.md)), CHAIN in Java and its forms left to the next slices ([calls.md](calls.md), "CHAIN and the CHAINING header"), EXEC of a text-name. `PROCEDURE DIVISION CHAINING` is `USING` for run, compiled programs and check (STR-189, CALLS-1809, CALLS-1810).
- Not yet found, and executed: end markers with a wrong name or without one, two contained programs of one name, numbers outside their range in SYMBOLIC CHARACTERS, CLASS, SEGMENT-LIMIT and segment-numbers, and the other rows of state `defect` whose expected result is a refusal.
- Definitions of classes, interfaces, delegates, enumerations and value types, their constraints and attributes, XML-SCHEMA, and qualified names of screens and reports are on the list of open forms.
- `$SET` and other directives look for AUTHOR and its like only at the start of a line (`Entries` in `compiler_directives.rs`), so behind the program name a line of its comment can be taken for a directive.
- `END PROGRAM A.` behind the program name on its line is a comment in fixed format, so the program goes on to the next one; the warning on the missing END PROGRAM tells it. Data entries there without a header are a comment too.
- With OSVS and DOSVS, and for Hitachi, REPLACE in area A of a comment-entry is done, though it is a word of the comment: `Places` ends the entry at every line in area A. A COPY is done there by the page.
- With PROGID-COMMENT and `--preprocess`, COPY and REPLACE in the comment behind the program name are done, though a comment can stand there (HRLHLHCOMP02): `Places` does not know that comment.

## Interfaces touched

- `grammar.cobol` — `crates/cobaltite-grammars/src/base.rs (line 276-287)` (`commaSeparatesDigits` adds `argument`), `crates/cobaltite-grammars/kg/Cobol.kg` (the `argument` lists of the rows); tests `test:parser`, `test:interp:micro_focus` (`parameterized_sections`), `test:cli:strings_dialects` (`comma_in_arguments_guid_b798a606`), rows STF-528..537 and STF-547..552.
- `grammar.preprocessing` — `crates/cobaltite-grammars/src/decimal_comma.rs (line 22-31)` (comment), `crates/cobaltite-grammars/kg/CobolPreprocessing.kg (line 230-252)` (comments); tests `test:parser`.
- `cases.tables` — rows STF-528..537 and STF-547..552 of `design/cases/strings-dialects.tsv`; tests `test:cli:strings_dialects`, `test:rules:design_cases`.
