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
  - A mistake cannot be told from a part. In the program which copies the text (`--preprocess`, `--project`) one in a statement is an error. One in an entry is only uncertain in `check`, at the entry of the program, with status 0; `run` refuses it at its place in the copybook.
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

## A COPY before the program which was not read

The page says `COPY "cblproto.cpy".` stands before the Identification Division of the program (HHCLCHCALL17), and Micro Focus lets the Identification Division and PROGRAM-ID be left out (HRLHLHPDF101, HRLHLHPDFX01). So a source may begin with COPY statements and then `PROGRAM-ID`, or `IDENTIFICATION DIVISION`, or the divisions of a program without PROGRAM-ID. Rows: MLF-120 to MLF-123 of [cases/rules-to-code.tsv](cases/rules-to-code.tsv), which is where the rows of this piece stay until the code takes them into this page.

**Answers:** `crates/cobaltite-grammars/kg/Cobol.kg`, rule `programDefinition` (the first alternative of the second branch):

- Add `(copyStatement)*` at the start of the `identificationDivision` group, before its `[ header: ... ]` item, with a comment naming HHCLCHCALL17 and HRLHLHPDFX01. Nothing else in the grammar changes.
- The group already ends in `%notempty`: leading COPY statements alone make the group match, and the program goes on with the divisions that follow (environment, data, procedure), with no PROGRAM-ID.
- That alternative is before `omittedIdentificationDivision ( environmentDivision ... )`, so a leading COPY is no longer taken as a `copyStatement` in a `fileControlEntry` of the INPUT-OUTPUT section (the `fileControlParagraph` and `ioSection` headers are optional in the grammar). In the environment and data divisions it still is, as today.
- No `%only` or `%except` mark: one grammar parses every dialect (`crates/cobaltite-grammars/src/dialects.rs`), and no dialect rule refuses the form. The change applies to all dialects alike.
- The COPY stays a child of the `programDefinition` (inside `identificationDivision`), so `build::walk` keeps it in `Program::gaps` through `is_left`; the lowering refuses it with the same words as today (`crates/cobaltite-ir/src/syntax.rs`, `errors_of_gaps`). Nothing in `crates/cobaltite-semantics`, `crates/cobaltite-ir`, `crates/cobaltite-java` or `crates/cobaltite-llvm` changes.

**What it gives, without preprocessing, with `expand = false`, or with `--preprocess` and a copybook that is not found:**

| Source | Today | After |
| --- | --- | --- |
| `COPY "cblproto.cpy".` then `PROGRAM-ID. MYMAIN.` (example MYMAIN of HHCLCHCALL17; no IDENTIFICATION DIVISION), also in free format (`--free-format`) | one unit in `environmentDivision/ioSection/fileControlEntry`; `check` and `lint` report a problem `PROGRAM-ID. MYMAIN. is not known in the INPUT-OUTPUT SECTION: the grammar skips it` (status 1); the program has the file's name; `run`, `compile`, `java` add `something is missing here: PROGRAM-ID`, `MYMAIN` and `not supported: what starts here is not a program, as it has no PROGRAM-ID`; `check --for run` has that skipped problem with `refused 1, withheld 4`; `format` says `not formatted, as the parser did not understand the text at 2:8` | one program with a `programIdParagraph`; its name is `MYMAIN` everywhere (`check --json`, `analyze`, the graph, `export`, `missing-copybooks.csv`); `check` and `lint` exit with 0 and tell only the preprocessing warning; `check --for run` has only the run refusal at the COPY (`refused 1, withheld 0`); `run`, `compile`, `java` tell only `something is missing here: COPY "cblproto.cpy". (its text is not in the program: ...)`; `format` formats it unchanged (`0 would be changed, 0 not formatted`, as without COPY) |
| `COPY ...` then `IDENTIFICATION DIVISION. PROGRAM-ID. MYMAIN.` | two source units: a COPY-only unit named by the file, and the program; `lint` warns `SCP002` for both without END PROGRAM | one program `MYMAIN` with the COPY in its Identification Division; `lint` warns `SCP002` only for MYMAIN without END PROGRAM; `run`, `compile`, `java` tell only the COPY text |
| `COPY ...` then `ENVIRONMENT DIVISION.` with no PROGRAM-ID (valid Micro Focus, named by the file) | two source units: the COPY unit has the file's name, the program behind is refused as `not supported: what starts here is not a program, as it has no PROGRAM-ID, and only the first one of a file can have the name of the file (HRLHLHPDFX01)` (`check` uncertain, status 0; `run` refused) | one program named by its file; `check` and `lint` tell only the preprocessing warning; `run`, `compile`, `java` tell only the COPY text |
| `COPY ...` then `DATA DIVISION.` or `SPECIAL-NAMES ...` with no PROGRAM-ID | one unit named by the file; `check` only the preprocessing warning; `run` only the COPY text | the same (`identificationDivision` holds the COPY instead of `environmentDivision`) |
| `COPY ...` then `ENVIRONMENT DIVISION.` then `PROGRAM-ID. M.` | refused: `the text before PROGRAM-ID M is a program of its own without PROGRAM-ID and PROCEDURE DIVISION` (HRLHLHPDF101) | still refused, status 1: `PROGRAM-ID. M. is not known in the ENVIRONMENT DIVISION: the grammar skips it` (an invalid order in both readings) |
| `COPY ...` then a call prototype `PROGRAM-ID. P IS EXTERNAL.` or a program prototype `IS PROTOTYPE`, then the program | misread: the prototype's `PROGRAM-ID` is skipped in the INPUT-OUTPUT section | unchanged: `programIdParagraph` does not match `IS EXTERNAL` or `IS PROTOTYPE`, and `dataDivision`/`procedureDivision` do not follow, so the alternative fails and the parser takes the old path (MLF-130, slice C of [rules-to-code.md](rules-to-code.md)) |
| `REPLACE ...` before `PROGRAM-ID`, or no COPY, or a COPY inside a program | as today | the same |
| free format, two COPYs, a comment or a directive before or between them, other dialects (`GC`, `IBM`, `--dialect GC --rules MF`) | the same skipped problem as the MYMAIN row | the same as the MYMAIN row (no dialect mark) |
| `--preprocess` with a copybook found (own file, or the text of the page) | runs | the same (MLF-120) |

- **No refusal is added or moved.** The existing refusal for a COPY whose text is not there (`something is missing here: COPY ...`, `crates/cobaltite-ir/src/syntax.rs::missing`) stays at its place, before anything runs; its remedy is the same: give `--preprocess` (or remove `expand = false`) and the folder of the copybook with `-I` or `[copybooks] paths`.
- **Where the same question is answered:** `crates/cobaltite-grammars/kg/Cobol.kg` (`programDefinition` only); `crates/cobaltite-semantics/src/build.rs` (`program()` reads `programName` from `identificationDivision`, `walk` collects the COPY as a gap, `left_in_text`); `crates/cobaltite-semantics/src/source_units.rs` (`taken_in`, `has_left_over`, `is_own_heading`: the skipped PROGRAM-ID no longer exists for the MYMAIN shape, so they are not reached; for the shapes with text before PROGRAM-ID they are reached as today); `crates/cobaltite-semantics/src/lib.rs::skipped_clauses` and `crates/cobaltite-semantics/src/water.rs` (nothing skipped); `crates/cobaltite-ir/src/lower.rs` (`heading`, `by_file`, `why_no_program`) and `crates/cobaltite-ir/src/syntax.rs` (`errors_of_gaps`); `crates/cobaltite-java` and `crates/cobaltite-llvm` (through the lowering); `check`, `lint`, `graph`, `analyze`, `export` (the model's `name`, `Program::gaps`); the formatter (tokens of a `copyStatement` are protected; the COPY line keeps its columns, the rest formats as without COPY).
- **Not yet:** the built-in copybooks themselves (slices B to E, rows MLF-124 to MLF-139 in the cut table of [rules-to-code.md](rules-to-code.md)), and a COPY before a call or program prototype (slice C).

## Refusals

| What | Where |
| --- | --- |
| Divisions in another order, statements behind an end marker, a prototype behind a program | the parser, before anything runs |
| An alphabet with a character twice, or with a number outside 1 to 256; signs which a currency string or a PICTURE SYMBOL cannot have | `check` and the three ways |
| Text before a program, which is one of its own without a name and a Procedure Division | `check` and `lint`; the three ways in the source which starts the run, at the text (HRLHLHPDF101) |
| A program without PROGRAM-ID which is not the first of its file | `run`, compiled and Java, at its first word (HRLHLHPDFX01) |
| A name which is not unique, a wrong qualifier, a name of another program | where it is used |

## Known limits

- Unsettled: whether a RECURSIVE program without a Local-Storage Section can call itself. HRLHLHPDFX02 allows it, and HRLHLHPDF306 of version 11.0 does not. Such a program is refused.
- RECURSIVE where HRLHLHPDFX02 forbids it is executed, if the program has a Local-Storage Section: in a contained program, in a program which contains another, and in an INITIAL one.
- PROGRAM-ID with AS: the outside name is not found, and the inside one is, against HRLHLHPDFX02.
- Not yet, and refused: a program of sentences alone, without the header of its Procedure Division, functions of the user in Java and some of their forms ([mf-user-functions.md](mf-user-functions.md)), SYMBOLIC and collating sequences of EBCDIC, currency strings in Java, switches of several programs in compiled programs and in Java, parts of ADDRESS OF PROGRAM ([mf-program-address.md](mf-program-address.md)), CHAIN with CHAINING, EXEC of a text-name.
- Not yet found, and executed: end markers with a wrong name or without one, two contained programs of one name, numbers outside their range in SYMBOLIC CHARACTERS, CLASS, SEGMENT-LIMIT and segment-numbers, and the other rows of state `defect` whose expected result is a refusal.
- Definitions of classes, interfaces, delegates, enumerations and value types, their constraints and attributes, XML-SCHEMA, and qualified names of screens and reports are on the list of open forms.
