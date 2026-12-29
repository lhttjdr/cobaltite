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
- **The first program of a file without PROGRAM-ID has the name of the file**, without its extension, in upper case (HRLHLHPDFX01). A program without a Procedure Division does nothing (HRLHLHPDF601). One of sentences alone is refused, so that it is not taken for such a program.
- **A function without the word FUNCTION** needs its name with INTRINSIC, or ALL INTRINSIC, in the REPOSITORY paragraph of the program or one around it (HRLHLHPDF206). No name which the program or one contained in it declares (item, condition, index, constant, procedure, file, mnemonic name, alphabet, class) can be that of such a function then: it is refused. The functions are those of Micro Focus at the version set, not those of other dialects; for level 13 it is not known whether it has BOOLEAN-OF-INTEGER and INTEGER-OF-BOOLEAN, so such a name is refused there with a message of its own (tests `every_kind_of_name_of_a_function_is_refused_hrlhlhpdf206`, `names_of_functions_which_the_version_does_not_have_hrlhlhpdf206`).
- **MEMORY SIZE and SEGMENT-LIMIT are documentary.** Segment-numbers from 50 on are not: an independent segment gets its altered `GO TO` back when control comes from another one (HRLHLHSEGM01S008F001).
- **HIGH-VALUE and LOW-VALUE follow the program collating sequence**, and where characters share the last or first position, the last or first of them is it (HRLHLHPDF205).

## Units which do nothing

In Micro Focus each part of a program can be left out: the Identification Division and PROGRAM-ID (HRLHLHPDF101, HRLHLHPDFX01) and the Procedure Division (HRLHLHPDF601). So the parser takes any division before the header of a program for a program of its own, the first of the source. `crates/cobaltite-semantics/src/source_units.rs` decides what such units are, after the model is built and once for all commands:

| Unit without a Procedure Division | Result | Why |
| --- | --- | --- |
| No PROGRAM-ID, and it contains another source unit or has no end marker before one | an error: `check.program.lost-text` | The divisions have one order (HRLHLHPDF101), so the text is meant for the unit behind it |
| No PROGRAM-ID, alone or with its end marker | runs, with a warning: `check.program.does-nothing` | Valid, but nothing says that it is meant so |
| PROGRAM-ID, and it contains another program or has no end marker before one | runs, with the same warning | HRLHLHPDF102 asks for the marker, but the name says that it is a program |
| PROGRAM-ID, alone or with its end marker | runs, no word | HRLHLHPDF601 |

- **The rule is about the unit, not about the words it begins with**, so it holds for each division, section and paragraph, and for each kind of unit behind it. The grammar is not changed: `analyze`, `flow` and `uses` show both units.
- It holds where `types.optional-procedure-division` of the rules is true: Micro Focus alone. The other dialects refuse a unit without PROGRAM-ID (`why_no_program`), with a page only where it is one of theirs. Where the rules of Micro Focus only stand in for those of a dialect which has none (`Rules::stand_in`, in `check`), they do not count for this.
- **A unit in which a COPY or REPLACE is left over** is told for that alone, since what it lacks can be there.
- A unit without PROGRAM-ID which does not have the name of the file, and a program of sentences alone, are refused by the lowering. `check`, `lint`, `analyze` and the editor have the same text as uncertain (`check.program.not-executed`).
- **A source without any unit is valid** (HRLHLHPDF101: "zero, one, or more source units"), so `check` and `lint` warn and end with 0 (`check.program.none`), and `run`, `compile` and `java`, which have nothing to execute, refuse it. Nothing is told of a copybook: by its extension, or in a folder of copybooks without a PROGRAM-ID, as in the list of the files of a project.
- `check --for` gives the refusal of the commands in place of the warning.

## Units which do nothing

In Micro Focus each part of a program can be left out: the Identification Division and PROGRAM-ID (HRLHLHPDF101, HRLHLHPDFX01) and the Procedure Division (HRLHLHPDF601). So the parser takes any division before the header of a program for a program of its own, the first of the source. `crates/cobaltite-semantics/src/source_units.rs` decides what such units are, after the model is built and once for all commands:

| Unit without a Procedure Division | Result | Why |
| --- | --- | --- |
| No PROGRAM-ID, and it contains another source unit or has no end marker before one | an error: `check.program.lost-text` | The divisions have one order (HRLHLHPDF101), so the text is meant for the unit behind it |
| No PROGRAM-ID, alone or with its end marker | runs, with a warning: `check.program.does-nothing` | Valid, but nothing says that it is meant so |
| PROGRAM-ID, and it contains another program or has no end marker before one | runs, with the same warning | HRLHLHPDF102 asks for the marker, but the name says that it is a program |
| PROGRAM-ID, alone or with its end marker | runs, no word | HRLHLHPDF601 |

- **The rule is about the unit, not about the words it begins with**, so it holds for each division, section and paragraph, and for each kind of unit behind it. The grammar is not changed: `analyze`, `flow` and `uses` show both units.
- It holds where `types.optional-procedure-division` of the rules is true: Micro Focus alone. The other dialects refuse a unit without PROGRAM-ID (`why_no_program`), with a page only where it is one of theirs.
- **A unit in which a COPY or REPLACE is left over** is told for that alone, since what it lacks can be there.
- A unit without PROGRAM-ID which does not have the name of the file, and a program of sentences alone, are refused by the lowering. `check`, `lint`, `analyze` and the editor have the same text as uncertain (`check.program.not-executed`).
- **A source without any unit is valid** (HRLHLHPDF101: "zero, one, or more source units"), so `check` and `lint` warn and end with 0 (`check.program.none`), and `run`, `compile` and `java`, which have nothing to execute, refuse it. Nothing is told of a copybook: by its extension, or in a folder of copybooks without a PROGRAM-ID, as in the list of the files of a project.
- `check --for` gives the refusal of the commands in place of the warning.

## Refusals

| What | Where |
| --- | --- |
| Divisions in another order, statements behind an end marker, a prototype behind a program | the parser, before anything runs |
| An alphabet with a character twice, or with a number outside 1 to 256; signs which a currency string or a PICTURE SYMBOL cannot have | `check` and the three ways |
| Text before a program, which is one of its own without a name and a Procedure Division | `check`, `lint` and the three ways, at the text (HRLHLHPDF101) |
| A program without PROGRAM-ID which is not the first of its file | `run`, compiled and Java, at its first word (HRLHLHPDFX01) |
| A name which is not unique, a wrong qualifier, a name of another program | where it is used |

## Known limits

- Unsettled: whether a RECURSIVE program without a Local-Storage Section can call itself. HRLHLHPDFX02 allows it, and HRLHLHPDF306 of version 11.0 does not. Such a program is refused.
- RECURSIVE where HRLHLHPDFX02 forbids it is executed, if the program has a Local-Storage Section: in a contained program, in a program which contains another, and in an INITIAL one.
- PROGRAM-ID with AS: the outside name is not found, and the inside one is, against HRLHLHPDFX02.
- Not yet, and refused: a program of sentences alone, without the header of its Procedure Division, functions of the user, SYMBOLIC and collating sequences of EBCDIC, currency strings in Java, switches of several programs in compiled programs and in Java, ADDRESS OF PROGRAM, CHAIN with CHAINING, EXEC of a text-name.
- Not yet found, and executed: end markers with a wrong name or without one, two contained programs of one name, numbers outside their range in SYMBOLIC CHARACTERS, CLASS, SEGMENT-LIMIT and segment-numbers, and the other rows of state `defect` whose expected result is a refusal.
- Definitions of classes, interfaces, delegates, enumerations and value types, their constraints and attributes, XML-SCHEMA, and qualified names of screens and reports are on the list of open forms.
