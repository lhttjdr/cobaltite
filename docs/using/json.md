# Machine-readable output (`--json`)

The JSON output of `check`, `lint`, `run`, `test` and `rules`, for tools and AI agents.

Related: [graph-export](../ai/graph-export/README.md) · [lint](lint.md) · [ai-loop](../ai/ai-loop.md) · [all docs](../README.md)

`cobaltite check --json`, `cobaltite lint --json`, `cobaltite run --json`, `cobaltite test --json` and `cobaltite rules --json` write their outcome as
one JSON document on standard output, for tools and for AI agents which develop COBOL. Positions and names are written as in the CFG/DFD export
(docs/ai/graph-export/README.md, "Ids" and "Positions"), so the two can be joined.

The tests are `apps/cobaltite-cli/tests/json.rs`; that of rules is in `input.rs` there.

## The document of check

```json
{
  "version": 1,
  "command": "check",
  "files": ["src/MAIN.cbl"],
  "diagnostics": [
    {
      "severity": "error",
      "kind": "problem",
      "id": "check.names.undefined",
      "text": "UNDEFINED-ONE is not defined",
      "position": {
        "file": "src/INNER.cpy", "line": 1, "column": 22, "end_line": 1, "end_column": 34,
        "copy": [
          { "file": "src/MAIN.cbl", "line": 7, "column": 12 },
          { "file": "src/OUTER.cpy", "line": 2, "column": 14 }
        ]
      }
    }
  ],
  "summary": { "errors": 1, "warnings": 0, "infos": 0 },
  "exit": 1
}
```

- `version`: the version of the format, now 1. It changes only when a field changes its meaning or
  goes away. New fields can come without a new version, so a reader should ignore fields it does
  not know.
- `command`: `check` (for lint, `lint`, see [The document of lint](#the-document-of-lint)).
- `files`: the files which were checked, as `file` of a position gives them.
- `diagnostics`: first those of the settings, which are of no file, then in the order of the files. In each file, first those of the parser, then those of
  the checks. After the files come the refusals of `--for`, and last those of the calls between the files.
- `for`: only with `--for`, see [What run, compile and java refuse](#what-run-compile-and-java-refuse).
- `summary`: how many diagnostics there are of each severity.
- `exit`: the exit code, which is also that of the process.
- The document is written on one line. Nothing else is written on standard output. Standard error
  only has the warnings about the settings (`check.dialect.patch-unlisted`, `check.dialect.cobcpy-replaced`, `check.encoding.environment-disagrees`), which are in the document too
  (of the last one standard error has only the first file, the document each),
  and what ends the command before there is a document (exit codes 2 and 3).

## Diagnostics

| Field | What it is |
|---|---|
| `severity` | `error`, `warning` or `info` |
| `kind` | the word of the text output: `syntax`, `dialect`, `preprocessing`, `problem`, `uncertain`, `remark`, `lint`, `unspecified` |
| `id` | what the diagnostic is about, which stays the same between versions (see "IDs"): `check.*` or `run.*` from the table there; for a remark and for a finding of `lint` the code of its rule, such as `FLW001` (`lint --json`, see [lint.md](lint.md)) |
| `name` | only for a remark and a finding of `lint`: the name of the rule, such as `lint.flow.never-executed` |
| `group` | only for a remark and a finding of `lint`: the group of the rule, such as `flow` |
| `source` | only for a remark and a finding of `lint`: where the rule comes from: `ISO`, `MF`, `IBM`, `CICS`, `Oracle`, `check`, `style` or `lint` |
| `text` | the message, as the text output has it |
| `position` | where it is (see below); only `file` and `copy` when it has no place in the file; `null` for what is told of the settings, which are of no file |
| `refused_by` | only with `--for`: the commands which refuse it, such as `["run", "compile"]` (see [What run, compile and java refuse](#what-run-compile-and-java-refuse)) |

How the kinds map to severities:

| Kind | Severity | Counted for exit code 1 | What it is |
|---|---|---|---|
| `syntax` | `error` | yes, when the file could not be parsed | the parser's errors, and "Could not parse FILE" |
| `syntax` | `warning` | no | the parser's warnings |
| `syntax` | `info` | no | a copybook which cannot be read alone, as it is only a part of an entry or a statement ([source-units.md](source-units.md#a-copybook-which-is-a-part-of-an-entry)); only with `--json`. It has one diagnostic in place of the errors |
| `dialect` | `error` | yes | what `--strict` finds which check counts as problems |
| `preprocessing` | `warning` | no | the preprocessor's problems, such as a missing copybook; without `--preprocess`, one for a file with statements which were not read ([copybooks](copybooks.md#a-copy-which-is-not-done-stops-the-program)) |
| `problem` | `error` | yes | a certain problem |
| `not-executable` | `error` | yes | what cannot be executed, compiled or translated: from `run`, and from `check` with `--for` |
| `not-executable` | `warning` | no | what ends a run only if it gets there: from `check` with `--for run` or `compile` (`run.program.shared-name`, `run.program.letters`, `run.program.routine-address`); the last also from `run` and `test` |
| `uncertain` | `warning` | no | a problem which may be due to missing copybooks or unsupported syntax, or what may be meant otherwise: no program in the source, or one which does nothing |
| `remark` | `info` | no | a remark |
| `lint` | the severity of the rule | yes for `error` and `warning` | a finding of a rule of the linter (`lint --json`, see [lint.md](lint.md)) |
| `unspecified` | `error` when refused, `warning` when accepted | yes for `error` | behaviour no manual settles, decided before the run (see below); a refusal of lowering has this kind instead of `not-executable` |

Related places and fixes are reserved, for the linter:

- `related`, when there is one: `[{"position": P, "text": "..."}]`.
- `fixes`, when there is one: `[{"text": "...", "edits": [{"position": P, "replacement": "..."}]}]`.
  An edit replaces the characters from `line`/`column` to `end_line`/`end_column`, both included.
  An empty replacement deletes them. An insertion has `end_column` = `column` - 1 on the same line.

## IDs

Every diagnostic has an ID, which stays the same between versions. Tools match diagnostics by it,
not by the text.

- An ID is `<tool>.<group>.<name>`, lowercase. `check.*` are those of reading and checking the
  sources, which run and test give as well; `run.*` are those of run and test only. The linter has
  codes such as `SQL003` as IDs, with names `lint.*`.
- An ID is kept once given; one which goes away is not used again.
- Several places in the checks can give the same ID, when they find the same kind of problem.
- `cobaltite_semantics::ids` has the table, and the tests keep it, the code and this table equal.
- The remarks of `check` are findings of the linter: their IDs are the codes of the rules of [lint.md](lint.md), not of the table here.

| ID | What it is about |
|---|---|
| `check.syntax.error` | an error of the parser |
| `check.syntax.warning` | a warning of the parser, such as a reserved word of Micro Focus 9.0 used as a name |
| `check.syntax.unparsable` | the file could not be parsed |
| `check.syntax.copybook-part` | a copybook which cannot be read alone, as it is a part of an entry or a statement, or has a mistake |
| `check.syntax.skipped` | a clause which the grammar does not know, and skips |
| `check.syntax.not-understood` | text of a data entry which the grammar does not know, and skips |
| `check.syntax.text-behind-comment` | text behind the comment-entry of AUTHOR and its like which is neither comment, as it begins in area A or on a line of its own in free format, nor a header ([what to do](source-units.md#three-kinds-of-programs-which-are-refused)) |
| `check.preprocessing.problem` | a problem of the preprocessor, such as a missing copybook, or `COPY`, `REPLACE` and `EXEC SQL INCLUDE` statements which were not read |
| `check.encoding.bytes` | bytes of a source, copybook or member which are no character of its encoding |
| `check.source.lone-cr` | a CR which ends no line, with text after it on its line |
| `check.dialect.strict` | syntax which the dialect does not have (--strict) |
| `check.dialect.storage-unchecked` | a version of the dialect at which its storage rules are not known to hold; check goes on with them |
| `check.dialect.patch-unlisted` | a patch of the dialect which is not listed, taken as the release before it ([rule files](rule-files.md#patches-which-are-not-listed)); of no file |
| `check.dialect.cobcpy-replaced` | COBCPY of the directives from outside the source, which counts in place of the folders given; of no file |
| `check.encoding.environment-disagrees` | `COBALTITE_ENCODING` is not the encoding which the `cobaltite.toml` gives a file; the file is read in that of the `cobaltite.toml`. One for each such file, which the text names |
| `check.program.none` | a source in which no program is found, nor a class or another source unit ([sources which execute nothing](source-units.md)) |
| `check.program.lost-text` | divisions of Micro Focus before the header of the program or class they are for, which are a program of their own that does nothing, or take in its PROGRAM-ID; and a program which takes in the PROGRAM-ID of the next one. `run`, `compile` and `java` refuse them in the source which starts. In another one they refuse a PROGRAM-ID which is taken in as well, and only warn of the others with this ID, kind `uncertain` |
| `check.program.not-executed` | text without a PROGRAM-ID which is no program, or a program of sentences alone, which are not executed |
| `check.program.lost-header` | a header in a comment of the Identification Division which the program lacks elsewhere, or a comment behind the program name where it has no Procedure Division ([what to do](source-units.md#a-header-behind-the-program-name-or-in-a-comment)) |
| `check.program.does-nothing` | a program of Micro Focus without a Procedure Division which has no name, or contains or precedes another one |
| `check.names.undefined` | a name which is not defined |
| `check.names.no-procedure` | a section or paragraph which is not there |
| `check.names.ambiguous` | a name with several definitions |
| `check.names.all-of-item` | ALL with a data item, not a symbolic character |
| `check.names.type-as-item` | a type where a data item is wanted |
| `check.names.prexml` | a name beginning PREXML--, which the XML preprocessor of Micro Focus keeps for itself |
| `check.names.number-sign` | a name of Micro Focus with # after its first character |
| `check.qualification.method` | `::` of NetCOBOL, which is an in-line method invocation |
| `check.qualification.level` | qualification with `::` which the level of Micro Focus does not have |
| `check.qualification.flag` | qualification with `::` which FLAG and FLAGAS refuse |
| `check.qualification.subscripts` | more subscripts in a qualification than tables |
| `check.literals.hexadecimal` | a hexadecimal literal which has none, or other characters than hexadecimal digits, or an odd number of them where the dialect does not take it |
| `check.literals.octal` | an octal literal, of HP COBOL or of Micro Focus |
| `check.dereference.level` | pointer dereferencing which the level of Micro Focus does not have |
| `check.dereference.flag` | pointer dereferencing which FLAG and FLAGAS refuse |
| `check.dereference.not-pointer` | an item which is no pointer where its address is read |
| `check.dereference.no-typedef` | AS with a TYPEDEF which is not in the program |
| `check.dereference.pointer-typedef` | a pointer which is TO a TYPEDEF which is not there |
| `check.dereference.outer-typedef` | the TYPEDEF of a pointer is of the program which contains this one, which is not supported |
| `check.dereference.untyped` | a pointer which has to be typed |
| `check.dereference.not-in-record` | a name which is not in the TYPEDEF at the address |
| `check.dereference.untyped-data` | DATA at the address in an untyped pointer, which is not supported |
| `check.dereference.types` | a pointer to one type assigned to a pointer to another |
| `check.dereference.subscripts` | subscripts on the pointer before `::` |
| `check.data.no-level-01` | an item of a level below 01 without an item of level 01 |
| `check.data.no-cd` | a record of the communication section without a CD |
| `check.data.cd-names` | more names in a CD than it has fields |
| `check.data.no-condition-item` | a level 88 without an item |
| `check.data.redefines` | REDEFINES of what is not an earlier item at the same level, or has other storage behind it |
| `check.data.level-78` | a level 78 which is used before its entry, or measures an item which comes later or is not complete |
| `check.data.constant-item` | CONSTANT of an item which cannot have it, or an item with it which could be changed |
| `check.data.value-place` | VALUE of an item which redefines another, or is in one which does, in a group with a VALUE, or in an EXTERNAL record |
| `check.data.external-place` | EXTERNAL of an item which is not of level 01 of the Working-Storage Section, has no name, or has REDEFINES or THREAD-LOCAL |
| `check.data.renames-record` | RENAMES of a whole record |
| `check.data.renames` | RENAMES of what is not in the record |
| `check.data.varying` | VARYING of Pro*COBOL with a picture which is not alphanumeric |
| `check.data.xd` | a clause which an item of an XD cannot have |
| `check.data.xd-constant` | a level 78 of an XD used outside it, or one used in an XD which does not describe it |
| `check.data.picture` | a picture string which is wrong or not understood, or a PICTURE clause of a group |
| `check.data.currency-sign` | a CURRENCY SIGN which cannot be one |
| `check.data.currency-symbol` | a currency symbol which cannot be one |
| `check.data.currency-case` | two currency symbols which differ only in case |
| `check.data.bwz-star` | BLANK WHEN ZERO of a picture with * under NOBWZSTAR |
| `check.data.blank-when-zero` | BLANK WHEN ZERO of a group, but not of one on the screen of Micro Focus, or of an item which is not an unsigned number of USAGE DISPLAY nor numeric-edited |
| `check.data.justified` | JUSTIFIED of an external floating-point item |
| `check.data.external-name` | two EXTERNAL entries of a program with the same external name |
| `check.types.typedef-level` | TYPEDEF of an item which is not of level 01 or 77 |
| `check.types.typedef-filler` | TYPEDEF without a name |
| `check.types.beside-typedef` | a clause which cannot be beside TYPEDEF |
| `check.types.value-in-type` | VALUE of an item in a type |
| `check.types.usage-above` | a type below an item with a USAGE clause |
| `check.types.several` | several types of the same name |
| `check.types.type-clause` | TYPE of Micro Focus, which is for .NET or JVM |
| `check.types.refused` | what an item which gets all from its type cannot have |
| `check.types.group-local` | a group TYPEDEF as the type of a local item |
| `check.layout.occurrences` | the number of occurrences is not known |
| `check.layout.length` | the length of an item is not known |
| `check.layout.return-code` | RETURN-CODE shown or moved to characters, where it is not known whether it has 4 or 8 bytes ([directives](directives.md#the-size-of-pointers-and-return-code)) |
| `check.layout.alignment` | SYNCHRONIZED, whose alignment depends on compiler settings |
| `check.layout.bits` | occurrences which do not start at a byte |
| `check.layout.boolean` | a boolean data item and a variable-length table in a record with ODOSLIDE |
| `check.layout.count-item` | the item of OCCURS DEPENDING ON after a variable-length table, or in the record of its own from the table on |
| `check.value.not-a-number` | a VALUE which is not a number, of a numeric item |
| `check.value.unsigned` | a negative VALUE of an item which is not signed |
| `check.value.edited` | a number as VALUE of a numeric-edited item |
| `check.value.no-literal` | a VALUE of a condition-name which is no literal nor constant |
| `check.value.alphabetic` | ZERO as VALUE of an alphabetic item |
| `check.moves.kinds` | a move between kinds of items which cannot be moved |
| `check.moves.literal` | a literal which cannot be moved to the item |
| `check.moves.not-integer` | a text literal which does not represent an integer, moved to a number, which gets zero |
| `check.moves.decimals` | a number with decimals moved where decimals are not taken |
| `check.storage.shared` | a statement which reads one item and changes another one that shares storage with it; on IBM only, also `INSPECT TALLYING` whose inspected item shares storage with a text after `BEFORE` or `AFTER` (identifier-4), even though neither is changed (Enterprise COBOL 6.4 Language Reference, PDF p. 387); for Micro Focus and IBM ([operands which share storage](overlapping-operands.md)) |
| `check.arithmetic.not-numeric` | what is not a number in arithmetic |
| `check.arithmetic.not-integer` | what is not an integer where one is needed |
| `check.compare.kinds` | a comparison of kinds of items which cannot be compared |
| `check.string.operand` | an item which cannot be used in STRING |
| `check.string.receiver` | a group as the target of STRING (Micro Focus: HRLHLHPDFC07) |
| `check.string.pointer` | a POINTER of STRING or UNSTRING which cannot hold 1 more than the size of the text (HRLHLHPDFC07, HRLHLHPDFC0B; IBM, ISO 1985, and for STRING RM/COBOL) |
| `check.string.delimited` | DELIMITER IN or COUNT IN of an UNSTRING without DELIMITED BY (HRLHLHPDFC0B; IBM, ISO 1985, RM/COBOL) |
| `check.string.part` | reference modification of the target of STRING or of what UNSTRING takes apart (ISO 1985, RM/COBOL) |
| `check.string.argument` | a number as the argument of REVERSE, UPPER-CASE, LOWER-CASE or TRIM (HRLHLHPDF71A, HRLHLHPDF71H, HRLHLHPDF70S, GUID-9DE0BF67; IBM, and ISO 1985 but for TRIM) |
| `check.inspect.lengths` | operands of INSPECT which have to be of the same length |
| `check.subscripts.not-table` | subscripts of an item which is not in a table |
| `check.subscripts.count` | not as many subscripts as tables |
| `check.subscripts.range` | a subscript beyond the occurrences |
| `check.reference.zero` | reference modification with the length 0 |
| `check.reference.range` | reference modification beyond the item |
| `check.sections.default-by-value` | a parameter with a default value which is not BY VALUE |
| `check.sections.default-order` | a parameter without a default value after one with one |
| `check.sections.perform-paragraph` | PERFORM of a paragraph in a parameterized section |
| `check.sections.typedef` | an argument of another TYPEDEF than the parameter BY REFERENCE |
| `check.sections.definition` | an argument of another definition than the parameter BY REFERENCE |
| `check.sections.arguments` | more arguments than parameters |
| `check.sections.missing` | a parameter without a default value and without an argument |
| `check.sections.by-content` | BY CONTENT for a parameter which is not BY REFERENCE |
| `check.calls.missing` | a parameter which is used, but not given or OMITTED |
| `check.calls.passing` | BY VALUE where BY REFERENCE is expected, or the other way |
| `check.calls.size` | an argument which is shorter than the parameter |
| `check.calls.parameter` | a parameter which is an item of another program, so that what is done with its argument is not known |
| `check.calls.numbers` | an argument whose number differs in form, decimals or byte order from the parameter |
| `check.calls.routine` | a call of a routine of the library of the compiler which its page does not allow |
| `check.calls.literal` | a constant as an argument which the compiler does not take or pass so |
| `check.calls.chain` | a CHAIN whose program or parameters the statement cannot have, which ends a run that gets there |
| `check.functions.name` | a function of the source which REPOSITORY does not name, or which is defined behind its reference ([functions](functions.md)) |
| `check.functions.header` | the header of a function without RETURNING, or with a returning item which its page does not allow |
| `check.functions.argument` | an argument of a function which does not fit its parameter |
| `check.functions.place` | a function as a receiver, or EXIT FUNCTION outside a function |
| `check.files.xml-phrase` | AT END or INVALID KEY of READ or WRITE for an XML file of Micro Focus |
| `check.files.file-id` | a file whose name in ASSIGN is overridden by VALUE OF FILE-ID of Micro Focus ([who is affected](file-id.md)) |
| `check.sort.place` | SORT or MERGE of a file in the declaratives or in a procedure of a SORT or MERGE |
| `check.sort.repeated` | a file which MERGE names twice |
| `check.objects.invoked` | a verb-signature of INVOKED without one of `<OBJECT>`, `<SELF>` and `<THIS>`, or with more than one (HRLHLHOOXT08) |
| `check.objects.invoked-place` | INVOKED in the PROCEDURE DIVISION header of a unit which is neither a method of an external class nor a call prototype (HRLHLHOOXT08) |
| `check.objects.inherited-data` | data which a class gets by WITH DATA and which is not known, as the source of the other class was not found, is one of several, could not be read, is the same source or gets data back, or cannot be inherited (15.2.1, HRLHLHOOXT02); also a class of whose source only the branches for one platform were read ([conditions](directives.md#conditions-of-if-and-if)) |
| `check.cics.commarea-size` | a COMMAREA of another length than DFHCOMMAREA |
| `check.sql.sqlca-not-filled` | the SQLCA moved as a whole or passed on, in which fields are not filled or can be not known ([SQL](input/sql.md#the-sqlca-as-a-whole)) |
| `check.unsupported.feature` | what Cobaltite does not support, or the rules do not tell |
| `run.program.letters` | a `SET ... TO ENTRY` or `ADDRESS OF PROGRAM` with a capital letter, with `NOCASE` and `FOLD-CALL-NAME"LOWER"`, which can end the run with `UCA082` |
| `run.program.shared-name` | a CALL, CHAIN, CANCEL, SET ... TO ENTRY or ADDRESS OF PROGRAM of a name which several programs or entry points have; not a CALL, CHAIN or CANCEL of Micro Focus where [one of the files has the name](program-names.md#a-copy-of-a-program) |
| `run.program.not-executable` | what the sources have which cannot be executed |
| `run.program.inherited-data` | data of a class which cannot be inherited |
| `run.rules.assumed` | rules which what the program does depends on, and which are only assumed |
| `run.call.library-routine` | a `CALL`, `SET ... TO ENTRY` or `ADDRESS OF PROGRAM` of a routine of the compiler's library which Cobaltite does not have ([library routines](library-routines.md)) |
| `run.program.not-given` | `ADDRESS OF PROGRAM` of a program which was not given, so that its value is `NULL` ([program-names.md](program-names.md#address-of-program)); from `run`, `test`, and `check` with `--for run` or `compile`; `compile` and `java` tell the same text |
| `run.program.routine-address` | `SET ... TO ENTRY` of a routine of the run-time system, such as `MQCONN`, which no pointer can call, so that a `CALL` of this address ends the run ([program-names.md](program-names.md#set-to-entry-of-a-routine)); from `run`, `test`, and `check` with `--for run` or `compile`; `compile` and `java` tell the same text |
| `run.input.unused` | what the description of the input has, and the program did not need |
| `run.data.undefined-bytes` | a use of bytes which `READ` of a shorter record or `ACCEPT ... FROM ENVIRONMENT` left undefined and `INITIALIZE` left as they were ([other-results.md](other-results.md#undefined-bytes-after-sort-cancel-initialize-and-other-statements)), or of an index which was not SET in this call ([calls.md](calls.md#the-index-of-a-table-in-local-storage-or-linkage)), or of `LOCAL-STORAGE` which has no value in this call ([other-results.md](other-results.md#local-storage-without-a-value)); from `run` and `test`; compiled programs and Java tell the same text (Java not yet for `LOCAL-STORAGE`) |
| `run.sql.sqlda-order` | an item or an indicator behind an SQLDA of OpenESQL or Db2 whose bytes are taken in the other order, as SQLTYPE is for another `USAGE` ([openesql.md](input/openesql.md#sqlda-order-of-bytes)); from `run` and `test` |
| `run.sql.not-done` | what an SQL statement asked for beside its result, and was not done, as a trace |

## Behaviour no manual settles

A point where no manual settles what a program does is a diagnostic of kind `unspecified` ([unspecified-behaviour.md](../unspecified-behaviour.md)). Its `id` is the code of the point, such as `UCI031`, not an ID of the table above.

```json
{"severity": "warning", "kind": "unspecified", "id": "URR035", "name": "unspecified.run.byte-order-mf",
 "class": "unknown", "level": "unguaranteed", "source": null, "text": "...", "position": {...}}
```

- `name`: the name of the point, `unspecified.<area>.<name>`.
- `class`: `undefined`, `unspecified` or `unknown`.
- `level`: the level which holds for the point: `refuse`, `measured` or `unguaranteed`. It is that of the policy, or the default of the point where the policy says nothing, as `unguaranteed` for `USC053`. A point refused at `measured` or `unguaranteed`, as it has no value for that level, has that level and severity `error`.
- `source`: `{"name", "version"}` of the source of a measured value, such as `{"name": "ibm-mq", "version": "9.4"}`; else `null`.
- `position`: where the point was decided. A point accepted while the sources are read or lowered has only the file, without a line.

The code travels in the text of the error, which the resolver wrote. The interpreter and `check` give it today (`check` for a point which the analysis refuses, as UCA017 and UDI008); Java and compiled programs read it from the same text, but no place there refuses a point yet.

- An error of lowering (`cobaltite_ir::Error::refused`) which refuses a point is this diagnostic, an `error`, instead of `not-executable`; `text` is that of the place with the refusal.
- A run which ends with a refused point has its code as `failure.id` (see the document of run); `test` gives it as `error.id`. With `--java` and `--compiled`, `error.id` is read from the failure text the same way; no point is refused there yet, so it is `null` today.
- The points accepted while running are the list `unspecified` of the document of run: `[{"id", "name", "class", "level", "source", "count", "position"}]`, each point once, with the position of the statement where it was first reached and how often it was reached. Without `--json` each is a line `warning: ... (reached N times)` on standard error, after what the program wrote.

## What run, compile and java refuse

`check --json --for run,compile,java` also tells everything which these commands refuse before anything is executed. Any of the three can be named alone. Nothing is executed, and neither clang nor javac is needed.

- Without `--for`, check only analyses: what cannot be executed does not change its result or its exit code, unless check finds it itself, as [text of a data entry which it does not understand](source-units.md#a-copybook-which-is-a-part-of-an-entry).
- With `--for`, a refusal is an `error` and gives exit code 1. An agent fixes all of them, or sets the policy ([unspecified-behaviour.md](../unspecified-behaviour.md)), before it runs the program.
- `--for` needs `--json`.

A program with two statements which no page of Micro Focus settles, `P.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. P.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4) VALUE 'AB'.
       01 Y PIC X(4) VALUE 'AB'.
       01 N PIC 9(4).
       PROCEDURE DIVISION.
           IF (X) = (Y) DISPLAY 'EQ' END-IF.
           STRING X DELIMITED BY SPACE INTO N.
           STOP RUN.
```

```sh
cobaltite check --json --dialect mf --for run,compile,java P.cbl
```

The parts of the document which matter here, with the texts cut:

```json
{
  "command": "check",
  "diagnostics": [
    {
      "severity": "error", "kind": "unspecified", "id": "UDT042", "level": "refuse",
      "text": "(X) is an arithmetic expression ...",
      "position": { "file": "P.cbl", "line": 9, "column": 15, "copy": [] },
      "refused_by": ["run", "compile", "java"]
    },
    {
      "severity": "error", "kind": "unspecified", "id": "UDT043", "level": "refuse",
      "text": "N cannot be the target of STRING ...",
      "position": { "file": "P.cbl", "line": 10, "column": 45, "copy": [] },
      "refused_by": ["run", "compile", "java"]
    }
  ],
  "for": {
    "run": { "refused": 2, "withheld": 0, "complete": false },
    "compile": { "refused": 2, "withheld": 0, "complete": false },
    "java": { "refused": 2, "withheld": 0, "complete": false }
  },
  "exit": 1
}
```

- A refusal has the kind, ID, text and place which `run --json` gives it: `unspecified` with the code of the point, else `not-executable`. The functions of the commands themselves say it. Where `compile` or `java` say the same of the same place in other words, there is one diagnostic, with the text of `run`.
- `refused_by` has the commands which refuse it. What only one of them does not do has only its name, as `["java"]`.
- An error which check finds itself, as a name which is not defined, is not repeated: it gets `refused_by`.
- A point which the policy accepts is a warning, as `run` gives it, and refuses nothing.
- A `CALL` of a [routine of the compiler's library](library-routines.md) which Cobaltite does not have refuses nothing, as the run ends only where it is reached. With `--for` its remark `CAL003` has the severity of the rule in `[lint]`, by default `warning`, and a warning or an error gives the exit code 1.
- A `CHAIN` of Micro Focus with a literal which is certain to end a run that gets there is an error of the kind `problem` (`check.calls.chain`), only with `--for run` or `compile`, and gives the exit code 1. It has no `refused_by` and does not count in `refused`: the commands start the program, and a run which does not get to the `CHAIN` ends as it should. "Certain" is meant for the files which are given: the number of the operands, `RETURNING` in the header, a parameter `BY VALUE` or without a fixed size, an entry point as the name, and an operand which `MOVE` cannot move to its parameter ([calls.md](calls.md#programs-whose-chain-using-stops-or-gives-another-value)). What depends on a value, a name in an item and a program which was not given are told by none.
- A `CALL`, `CHAIN`, `CANCEL`, `SET ... TO ENTRY` or `ADDRESS OF PROGRAM` with the name of several programs or entry points is a warning too (`run.program.shared-name`), without `refused_by`: the run ends only if it gets there ([program-names.md](program-names.md#as-with-the-name-of-another-program)).
- A `SET ... TO ENTRY` or `ADDRESS OF PROGRAM` whose name has a capital letter, with `NOCASE` and `FOLD-CALL-NAME"LOWER"`, is a warning (`run.program.letters`), without `refused_by`: a run which gets there can end with `UCA082` ([program-names.md](program-names.md#small-letters-with-case)). There is none where the policy accepts the point, nor for a name in an item. No `CALL`, `CANCEL` or `SET` with `CASE` has this warning: with `CASE` the name is as it is written. A name in `[[calls]]` of the description of the input follows the letters of the program's rules: under the default `CASE` on UNIX from level 16 and with `MF` alone, a name in other letters no longer answers, and `NOCASE` or the same letters restores it ([program names](program-names.md#the-default-on-unix)).

The object `for` has an entry for each command which was named:

| Field | What it is |
|---|---|
| `refused` | how many diagnostics have the command in `refused_by` |
| `withheld` | how many more it gives which may only follow from others, and which are not among the diagnostics |
| `complete` | `true` when the command refuses nothing; `false` when there may be more than the list has |

The list can be incomplete once something is refused. After the fixes, run the same command again until `complete` is `true`:

- Of a statement only the first refusal is told. The statements in the branches of an `IF` are looked at even if its condition is refused.
- What only `compile` or only `java` refuses is told when nothing else is refused in any of the files.
- `withheld` counts the uses of an item whose length is not known, or which has no storage for that reason, after the item itself, or the entry which is not understood, was told. In a file with errors of check it also counts the refusals which do not name by themselves what is not done.

The files are taken together, as the commands take them. What depends on more than the sources is told only by the commands themselves:

- which program starts the run: a program which another one has to call ([with `RETURNING`](calls.md#a-program-with-returning-which-was-given-first)) can be checked alone, and the [status which `GOBACK GIVING` gives](status.md) of the program which runs first is not told;
- the description of the input (`--input`), without which EXEC SQL, EXEC CICS and EXEC DLI are not executed;
- the message control system (`--mcs`), without which a program with a COMMUNICATION SECTION is not executed;
- the run-time configuration.

Programs with different characters (`CHARSET"EBCDIC"` and `CHARSET"ASCII"`) in one run are refused by `run` alone. `compile` accepts them, and the compiled program ends at its start with the same text, before it executes a statement.

The sources are read once for all commands which are named, on as many threads as `--jobs` gives; they are analysed and lowered once for `run` and `compile`, and once for `java`. `--jobs 1`, and a class which inherits or extends `WITH DATA`, make it go file after file, with the same result but slower. Java gets a reading of its own for a class and where the source names `__jvm` or `__native`.

## Positions

| Field | What it is |
|---|---|
| `file` | the file of the text: relative to the project (`--project`), else to the current folder, with `/`. When the text is in a copybook, it is the copybook. A file outside that folder keeps its full path |
| `line`, `column` | where the text starts. Both count from 1. The column is that of the character in the physical line, counted in characters (not UTF-8 bytes): in fixed form, area A starts at column 8 |
| `end_line`, `end_column` | the last character, included. Left out when it is not known, or when the text ends in another copybook |
| `copy` | the statements which copied the text in, the one in the program first: `COPY`, `EXEC SQL INCLUDE`, `-INC` and `++INCLUDE`. Each is `{"file", "line", "column"}` of the statement. `[]` when the text is not from a copybook |

The COPY chain needs `--preprocess`. Without it, copybooks are not read, and their text is not
checked.

## Exit codes

| Code | `check` |
|---|---|
| 0 | nothing counted: no certain problem, and every file could be parsed |
| 1 | a certain problem, a `dialect` diagnostic, a file which could not be parsed and is not such a [copybook](source-units.md#a-copybook-which-is-a-part-of-an-entry), or with `--for` a refusal |
| 2 | the command line or a description is wrong; nothing was checked, and there is no document |
| 3 | a file could not be read, or the output could not be written; there is no document |

These are the same with and without `--json`. `--json` with another command than `check`, `lint`,
`run`, `test` and `rules` is refused with code 2.

## The document of lint

`cobaltite lint --json` gives the document of check with `"command": "lint"` ([lint.md](lint.md), Output):

- `diagnostics` are those of check, as check gives them (`problem`, `uncertain`, `syntax`, `dialect`,
  `preprocessing`, with their [IDs](#ids)), and the findings of the rules: `kind` is `lint`, `id` is the code of the rule (with `name`, `group` and `source`),
  and `severity` its severity under the settings (`error`, `warning` or `info`; a rule which is `off`
  is not there). The remarks of check are among the findings of the rules, not of kind `remark`.
- `files` and `summary` as in check. `exit`: 1 when an error was found, or a finding of error or
  warning; a finding of info does not count.
- The order: in each file, the diagnostics of the parser, then the errors and uncertain findings,
  then the findings of the rules. After the files come the findings of the calls between the files,
  then the suppression comments which turned off nothing (`MET001`,
  `MET002`), for each file.

## The document of run

```json
{
  "version": 1,
  "command": "run",
  "files": ["FAIL.cbl"],
  "diagnostics": [],
  "end": "error",
  "return_code": null,
  "failure": {
    "text": "there is no program \"NOT-THERE\"",
    "id": null,
    "position": { "file": "FAILING.cpy", "line": 1, "column": 12, "copy": [{ "file": "FAIL.cbl", "line": 5, "column": 12 }] }
  },
  "unspecified": [],
  "sql": null,
  "output": "BEFORE\n",
  "errors": "",
  "exit": 3
}
```

- `version`, `command` (`run`), `files` and `exit` are as in the document of check.
- `diagnostics`: those of reading the sources, as check gives them, and `not-executable` for what
  the sources have which cannot be executed. `library`, a `warning` at each `CALL` of a routine of the
  compiler's library which Cobaltite does not have ([library routines](library-routines.md)). Then, as `info` without a position: `assumed` for the
  rules which what the program does depends on and which are only assumed, `unused` for what the
  description of the input has and the program did not need; and, as `warning` without a position,
  `not-done` for what an SQL statement asked for beside its result and was not done, as the trace of
  `SET TRACELEVEL` of OpenESQL.
- `end`: how the run ended.

| `end` | What happened | `exit` |
|---|---|---|
| `returned` | the run unit ended: STOP RUN, or GOBACK of the first program | the return code: its low 8 bits, on Windows [the whole number](status.md#the-exit-status-on-windows) |
| `error` | the program did something wrong, or what is not supported; `failure` tells what and where | 255, on Windows 32, for [a run-time error of Micro Focus](status.md#a-run-time-error-ends-with-255); else 3 |
| `input` | the description of the input does not fit the programs; nothing was executed | 3 |
| `output` | what the program displays could not be written | as for `error` |
| `not-run` | a source has mistakes, or what cannot be executed; nothing was executed | 1 |

- `return_code`: the return code (RETURN-CODE) when the run unit ended, else `null`.
- `failure`: `{"text", "id", "position"}` for `error`, `input` and `output`, else `null`. The
  position of a run-time error is that of the statement, with `copy` as in check, and without
  `end_line` and `end_column`. The position of the others is `null`, and so is that of a
  pipe which the end of the run or `CANCEL` closed and whose command failed (`error`, `UFI020`).
  - `id`: the code of the point of behaviour no manual settles which the run refused, such as `UMQ001`; else `null`.
- `unspecified`: the points of behaviour no manual settles which the run reached and accepted, see
  [Behaviour no manual settles](#behaviour-no-manual-settles); `[]` if none.
- `sql`: what the EXEC SQL statements which were executed ended with, see below; `null` if no EXEC
  SQL statement was executed.
- `output`: what the program displayed on standard output. `errors`: what it displayed upon
  SYSERR (standard error), and the warning about a file which `CLOSE` could not save
  ([execution.md](../dialects/compatibility/execution.md#two-runs-of-micro-focus-with-one-relative-or-indexed-file)). When the bytes are not UTF-8, the field is `null`, and
  `output_hex` or `errors_hex` has the bytes in hex.
- With `--json`, ACCEPT still reads standard input, and the console is not used, even when standard
  input and output are a terminal.

### What the EXEC SQL statements ended with

For finding out what went wrong with a database: how each statement ended, as the program got it
in the SQLCA, after the error map of OpenESQL (ERRORMAP), if there is one.

```json
"sql": {
  "executed": 4,
  "codes": [
    { "sqlcode": -404, "sqlstate": "22001", "count": 1 },
    { "sqlcode": 0, "sqlstate": null, "count": 2 },
    { "sqlcode": 100, "sqlstate": "02000", "count": 1 }
  ],
  "last_error": {
    "sqlcode": -404, "sqlstate": "22001", "message": "KFPA", "statement": "DELETE FROM T",
    "position": { "file": "m.cob", "line": 6, "column": 5, "copy": [] }
  }
}
```

- `executed`: how many EXEC SQL statements were executed, those which ended with an error too.
- `codes`: how many ended with each SQLCODE and SQLSTATE, ordered by SQLCODE, then SQLSTATE.
  - `sqlstate` is `null` when neither the description of the input nor the database gave one.
  - Both are `null` for a statement which got no outcome: the description of the input did not
    have what it needs, or only part of the text of the statement was known. The run then ends with
    `error`, as `failure` tells.
- `last_error`: the last statement which ended with SQLCODE below 0, else `null`. A password in it is `***`: that of a `CONNECT`, and those of the statements of Oracle, SQL Server and Db2 ([Passwords](input/sql.md#passwords-in-statements)).
  - `message`: SQLERRMC, `null` if none was given.
  - `statement`: its text, as it is in the program but for that password.
  - `position`: where it is, as for a run-time error, with `copy`.

The exit code of run is the return code, so 1, 2, 3, 32 and 255 can also be return codes. `end` tells
which it is. Without `--json`, the exit codes are the same: 2 for the command line or a
description which is wrong, and 3 for a source which cannot be read, without a document.

## The document of test

`cobaltite test --json` runs the test cases of the Micro Focus Unit Testing Framework as without
`--json` (mfunit.md), and tells each in the document instead of the lines on standard output.
The reports are still written as the options of the runner say.

```json
{
  "version": 1,
  "command": "test",
  "files": ["suite.cbl"],
  "diagnostics": [],
  "cases": [
    { "name": "MFUT_Passes", "outcome": "passed", "return_code": 0, "messages": [], "error": null,
      "millis": 3, "output": "fine\n", "errors": "", "unspecified": [] },
    { "name": "MFUT_Asserts", "outcome": "failed", "return_code": 0, "messages": ["Condition 6 has failed."],
      "error": null, "millis": 1, "output": "", "errors": "", "unspecified": [] },
    { "name": "MFUT_Errs", "outcome": "errored", "return_code": null, "messages": [],
      "error": { "text": "there is no program \"NoSuchProgram\"", "position": { "file": "suite.cbl", "line": 19, "column": 8, "copy": [] } },
      "millis": 1, "output": "", "errors": "before\n", "unspecified": [] }
  ],
  "summary": { "run": 3, "passed": 1, "failed": 1, "errored": 1 },
  "exit": 1
}
```

- `version`, `command` (`test`), `files` and `exit` are as in the document of check.
- `diagnostics`: as in the document of run.
- `cases`: the test cases in the order they ran.

| Field | What it is |
|---|---|
| `name` | the name of the entry point, as the reports have it |
| `outcome` | `passed`, `failed` or `errored` |
| `return_code` | the RETURN-CODE of the test case; `null` when it errored |
| `messages` | the messages of the unit test routines, such as MFU-ASSERT-FAIL-Z, in order |
| `error` | for `errored`: `{"text", "id", "position"}`, with `id` as `failure.id` of run; else `null` |
| `millis` | how long it ran, in milliseconds |
| `output`, `errors` | what it displayed, and displayed upon SYSERR, as in the document of run |
| `unspecified` | the points of behaviour no manual settles which it reached and a level accepted, a list as in the document of run; `null` with `--compiled` and `--java`, whose warnings are lines in `errors` |

- A test case fails with a return code which is not 0 (unless `-ignore-return-code`), or with a
  message of a unit test routine (GUID-338FFB06).
- `--java` starts `javac` and `java` with `-XX:-UsePerfData`, so that a JVM writes no warning about its performance file into the output; `jps` and `jstat` do not list these processes.
- With `--compiled` and `--java` each test case runs as a process of its own. Its output is taken
  into the document as well. The position of an error is then `null`, and its text starts with the
  place, as without `--json`.
- `summary`: how many test cases ran, passed, failed and errored.

The exit codes are those of the runner (GUID-C5A44CCA, mfunit.md), with and without `--json`:

| Code | `test` | Document |
|---|---|---|
| 0 | all passed | yes |
| 1 | one or more failed or errored | yes |
| 36 | the sources have errors | yes, with the diagnostics and no test case; not when the suite which was read cannot be compiled (`--compiled`) or translated (`--java`) |
| 32, 34, 35, 38, 42 | an invalid argument, no suite, no such test case, a report which cannot be written, what is refused | no; standard error tells why |

## The document of rules

The rules of the dialect, and with Pro\*COBOL the options in force ([Which options are in force](input/procobol-options.md#procobol-in-force)). In part:

```json
{
  "version": 1,
  "command": "rules",
  "rules": [{ "key": "storage.address", "value": "4", "evidence": "manual", "file": "IBM" }],
  "missing": [],
  "pro_cobol": "26",
  "options": [
    { "name": "END_OF_FETCH", "value": "100", "source": "file", "file": "home/precomp/admin/pcbcfg.cfg", "line": 2, "by_mode": "ANSI" },
    { "name": "NESTED", "value": "NO", "source": "command-line" }
  ],
  "files": [
    {
      "file": "p.cob",
      "pro_cobol": "26",
      "options": [{ "name": "NESTED", "value": "NO", "source": "command-line" }],
      "inline": [{ "name": "MAXOPENCURSORS", "value": "20", "position": { "file": "p.cob", "line": 4, "column": 12, "copy": [] } }]
    }
  ],
  "exit": 0
}
```

- `rules`: `key`, `value` (in TOML), `evidence` (`null` where the file tells none) and `file`. `missing`: the rules without a value. Both only without `--project`.
- `pro_cobol`: the version of Pro\*COBOL, `null` for another precompiler or none. `options` then is empty. At the top both are only there without `--project`; in `files` they are for each source.
- `options`: `value` is `null` for an option without a value and a default. `source`: `default`, `file` with `file` and `line`, `project`, `command-line` or `cobsql`. `by_mode`: the value of MODE, where MODE gives the value; `source` is that of MODE. `unspecified`: the point, such as `USQ080`, which the run meets in place of a value, as the pages disagree on it; `value` then is `null`.
- `files`: the sources given; without `--project` only with Pro\*COBOL. `inline`: their `EXEC ORACLE OPTION`, with `position` as [above](#positions).
- `exit`: 1 where a source could not be parsed, so that `inline` may lack some; 0 otherwise.

### The document of rules --why

`cobaltite rules --why run.quote --json` ([your own rule files](rule-files.md#where-a-value-is-from)):

```json
{
  "version": 1,
  "command": "rules",
  "release": "MF:VC-2.3-U2-OURS",
  "storage_checked": null,
  "why": [
    {
      "key": "run.quote",
      "value": "\"apostrophe\"",
      "evidence": null,
      "from": [
        { "value": "\"apostrophe\"", "file": "/work/our.toml", "line": 12, "since": "VC-2.3-U2-OURS", "comment": "Our handbook, page 7." },
        { "value": "\"quotation-mark\"", "file": "MF-run", "line": 247, "since": null, "comment": "" }
      ]
    }
  ],
  "exit": 0
}
```

- `release`: the release for which the values are, by the name of the rule file which adds it.
- `storage_checked`: whether the pages on storage of that release were read; `null` for a key outside `storage`, and without a version.
- `why`: one entry for a rule, and one for each rule of a section. `value` is `null` for a rule without a value. `from`: what each file says, the one which counts first; `since` is the release from which on it says it, and `comment` that of the file beside the value.
- A directive has `directive` in place of `key`, and in `from`: `file`, `line`, `page`, `has` (`null` where the file does not say it), `missing` (why the release does not have it) and `values`. Where no page tells whether the release has it, `has` is `null`, `untold` is what is not told and `point` the code which decides ([unspecified behaviour](../unspecified-behaviour.md)); else both are `null`. Each of `values` has `value` and the same `has`, `missing`, `untold` and `point`.
