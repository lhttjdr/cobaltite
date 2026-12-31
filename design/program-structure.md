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

- **An entry of comments ends with its line in free format**, and in fixed format with the next word in area A (HRLHLHPDFX01).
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

A data description entry or a constant entry with text which the grammar skips (`PIC X(20) VALU "A"`, `PIX X(20)`, `78 G ?.`) is told by `check`, `lint` and their `--json` with the words and the place of `run`: `PART.cpy:1:16: problem: not understood: "A"`. It is an error, with status 1. It is uncertain, with the same words and status 0, where a text manipulation which was not done could have changed it. HRLHLHCOMP02 makes copied text part of the program; the words, the place and that the other dialects do the same are choices of ours.

`skipped_entries` in `crates/cobaltite-semantics/src/lib.rs`, called from `analyze_by` directly behind `skipped_clauses`, so that its lines stand before those of the layout and count in `doubt`. For each `not_understood` of the tree:

1. **In a data entry:** `within`, or a node above it, is `dataDescriptionEntry` or `constantEntry`. Nothing else: statements, screen and report entries, and what `skipped_clauses` tells stay as they are.
2. **The program** is the nearest node above `within` which is the node of one of `model.programs`. Without one (a copybook alone) nothing is told.
3. **The certainty:** `Certainty::Sure` where the last token of the entry stands before the first place which was not done, else `Certainty::Unsure`.
4. **The issue:** `ids::SYNTAX_NOT_UNDERSTOOD` (`check.syntax.not-understood`, "text of a data entry which the grammar does not know, and skips", directly behind `check.syntax.skipped` in `ids.rs`), at the leaf `within.find(&tokens[0])`, not at `within`, which is the entry in the program; text `format!("not understood: {}{}", n.text(), n.advice())`.
5. **Once for a source:** one place of one file (file, line, column) with one text is told at the first time only, as a copybook copied twice has it twice. The first is the most certain.

**The first place which was not done** is found once for the tree, in the order of its tokens, by `first_not_done` beside `skipped_entries`. The grammar can leave such a statement anywhere: as a node, as skipped text (in SPECIAL-NAMES, inside an entry) or as tokens of no node of their own (a REPLACE before FD), so neither `gaps` nor the skipped runs are asked. It is the earliest of:

- a node for which `is_left` holds (`cobaltite_core::trees`: COPY, REPLACE, COPY in a block of EXEC);
- an EXEC SQL INCLUDE which was not applied, other than of SQLCA and SQLDA: `is_include`, which moves from `cobaltite-parser/src/preprocessing/left.rs` to `trees.rs` and is asked by both;
- a `-INC` or `++INCLUDE` which was not applied: `library_include(node)` in `trees.rs`, the `mf`/`inc` or `mf`/`include` statement of a directive, which `take_all` of `cobaltite-semantics/src/options.rs`, `copy_include.rs` and `old_copy.rs` of the parser ask in place of their own lookup; not applied is `!is_applied()`. This holds without LIBRARIAN or PANVALET, and at level 1 without preprocessing, as no file was taken;
- among the other tokens of program text which are no comment, in any letters: `REPLACE` with no `OFF` behind it (HRLHLHCOMP03: it changes the text behind it); `COPY` with a name (a word or a literal, not `RESOURCE`) behind it; `EXEC` or `EXECUTE`, `SQL`, `INCLUDE` and a name other than SQLCA and SQLDA.

The words of these do not count:

- **Comment text**, which has no tag of a comment: `commentEntry`, `commentEntryAfterProgramName`, `noteText` and `paragraphNote`, as `REMARKS. TO REPLACE THE OLD PROGRAM.`. The list is `is_comment_text` in `number_signs.rs`, which `is_other` there asks too; the rest of `is_other` is program text for this rule.
- **EXEC statements which IGNOREEXEC makes comments** (GUID-BD48A3B0) are not in the tree: the parser takes them out (`Dialect::drop_ignored_exec`, the list which `statements_not_read` asks as `ignored_exec`).
- **An applied COPY or REPLACE statement** (the nodes in it are looked at), and **a block from EXEC to END-EXEC which is a node of its own**, where only the first two points count: `REPLACE` is a function of SQL there.

`COPY` alone, `INCLUDE` alone, `COPY-X` and `"COPY"` count for nothing.

- **The words and the place are those of the lowering** (`lower.rs`, `prototypes.rs`): `check --for` merges an error with that of the command by place and text, and the lowering, which also gives each certain issue of the model, tells it once. An uncertain one is not merged: `--for` has it beside the error of the command.
- **A name with `#`** (`01 Y# PIC X.`) is told by `number_signs::check` alone: the `retain` there takes `SYNTAX_NOT_UNDERSTOOD` away where the entry around the issue's node has one of the `#` signs of the word. The entry, not the leaf: the skipped text can begin elsewhere than at the sign.
- **The line of the layout stays** (`the length of N is not known: part of this entry was not understood`, uncertain). A constant, a condition name and level 66 have none: there this line alone tells of the entry, certain or not.
- **`check --for`:** the error gets `refused_by`, and the other refusals of the commands in that source are withheld, as in any source with an error of `check`. For an item used in two statements each command has `refused` 1 and `withheld` 3.
- **The editor and the desktop application** have it through `semantics::messages`, for a copybook at the COPY with a link. No translation in `apps/cobaltite-gui/src/i18n`, as for `run`.
- **`run`, `compile`, `java` and `test`** print what they did. They gain the line only where the lowering stops at messages on user functions (`of_functions`), which gives the certain issues of the model and no skipped text.
- **A unit without PROGRAM-ID which is not the first of its file** has the error from `check` like any other program. The commands refuse the unit at its first word and tell nothing of its entries, so `--for` has the error without `refused_by`.

## Refusals

| What | Where |
| --- | --- |
| Divisions in another order, statements behind an end marker, a prototype behind a program | the parser, before anything runs |
| An alphabet with a character twice, or with a number outside 1 to 256; signs which a currency string or a PICTURE SYMBOL cannot have | `check` and the three ways |
| Text before a program, which is one of its own without a name and a Procedure Division | `check` and `lint`; the three ways in the source which starts the run, at the text (HRLHLHPDF101) |
| A program without PROGRAM-ID which is not the first of its file | `run`, compiled and Java, at its first word (HRLHLHPDFX01) |
| Text of a data entry which the grammar skips | `check` and `lint` ([above](#text-skipped-in-a-data-entry)); the three ways in the lowering |
| A name which is not unique, a wrong qualifier, a name of another program | where it is used |

## Known limits

- An entry in a form which the grammar does not have yet (`TYPE "System.DateTime"` of managed COBOL, `SPECIAL-NAMES CHART STATUS` of ACUCOBOL-GT) is an error of `check`, as `run` refuses it.
- Behind a COPY, REPLACE, EXEC SQL INCLUDE, `-INC` or `++INCLUDE` which was not done every skipped text of an entry is uncertain, also in another program of the source, and where the statement cannot change it.
- Text skipped in a statement (`MOVE 1 TO N B 5 C.`) is told by `run` alone.
- Unsettled: whether a RECURSIVE program without a Local-Storage Section can call itself. HRLHLHPDFX02 allows it, and HRLHLHPDF306 of version 11.0 does not. Such a program is refused.
- RECURSIVE where HRLHLHPDFX02 forbids it is executed, if the program has a Local-Storage Section: in a contained program, in a program which contains another, and in an INITIAL one.
- PROGRAM-ID with AS: the outside name is not found, and the inside one is, against HRLHLHPDFX02.
- Not yet, and refused: a program of sentences alone, without the header of its Procedure Division, functions of the user in Java and some of their forms ([mf-user-functions.md](mf-user-functions.md)), SYMBOLIC and collating sequences of EBCDIC, currency strings in Java, switches of several programs in compiled programs and in Java, parts of ADDRESS OF PROGRAM ([mf-program-address.md](mf-program-address.md)), CHAIN with CHAINING, EXEC of a text-name.
- Not yet found, and executed: end markers with a wrong name or without one, two contained programs of one name, numbers outside their range in SYMBOLIC CHARACTERS, CLASS, SEGMENT-LIMIT and segment-numbers, and the other rows of state `defect` whose expected result is a refusal.
- Definitions of classes, interfaces, delegates, enumerations and value types, their constraints and attributes, XML-SCHEMA, and qualified names of screens and reports are on the list of open forms.
