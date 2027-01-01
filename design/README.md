# Detailed design

How each area works inside, and every case it has to handle. People and agents read this before they change an area, and change it in the same commit as the code.

| Where | What |
| --- | --- |
| `design/<area>.md` | The design of an area: parts and files, data and states, steps and their order, decisions with their reason, what is refused and where |
| `design/cases/<area>.tsv` | The cases of the area, one per line, each with its expected result, its source and the test that holds it |
| `design/open-forms/<area>.txt` | The forms of the syntax diagrams which no case names yet |
| `design/interfaces.md` | The shared surfaces of the project: their contract, their consumers, and the tests or tables that pin each consumer side |
| `design/interfaces.tsv` | The same inventory as a machine-readable table, read by `tools/dev/tests-for.py` and cited by task designs |
| `docs/` | What a user sees. Not repeated here: link to it |

English only, as `docs/unspecified-inventory.tsv`. Conclusions only: no history, no ids of ledger tasks.

## An area's page

1. **Purpose and limits**: what it does, for which dialects, what it leaves to others.
2. **Parts**: files and types, and which of run, compiled programs, Java, check, lint and graph use them.
3. **Data and states**: formats on disk and in memory, the states and what changes them.
4. **Steps**: the order of the work, locks and failures in the middle included.
5. **Decisions**: each with its reason and page ID, and what was ruled out.
6. **Refusals**: what is refused, at which place, with which code.
7. **Known limits**: "not yet" with the reason.
8. **Interfaces touched**: the surface ids of [interfaces.md](interfaces.md) which the change touches or relies on, one line each with its consumers and the tests or tables that pin each consumer; `none` with the reason when no shared surface is touched. A surface not in the inventory yet is added to [interfaces.tsv](interfaces.tsv) and the tables of [interfaces.md](interfaces.md) in the same commit.

A design is reviewed against the inventory: each surface id of its `Interfaces touched` block exists in [interfaces.tsv](interfaces.tsv), every named consumer has its consumer-side test or table (written in the change or already named in the row's `evidence`), and the `required` tests of the row are named in the test list of the change. A change of a shared path without its surface named is a return. The surfaces, the columns and how `tools/dev/tests-for.py` reads them are in [interfaces.md](interfaces.md). The integration designer reads [interfaces.md](interfaces.md) and [interfaces.tsv](interfaces.tsv) and lists, for each touched interface, its it-cases in the integration design (`it/B###.md`). There is no ledger journal file: the interface list is [interfaces.md](interfaces.md) and its table [interfaces.tsv](interfaces.tsv), and announcements of interface changes live in the PM service only, keyed by the surface ids of `design/interfaces.tsv`; the author reads the notices for the surfaces the change touches before coding.

## A case table

Tab-separated, with this header:

`id	situation	expected	source	run	compiled	java	test	state`

- `id`: the area's prefix in capitals, a hyphen and a number (`FBR-012`), never used again.
- `source`: page ID of the manual, or `measured:` and the file of the measurement (its path in the repository). A choice of our own, which no page asks for, says `ours:` and why.
  - A page ID of Micro Focus or Rocket Software has its edition in brackets behind it, as one ID is another page in another edition: `HRLHLHPDFB03` is READ in Visual COBOL 2.3 Update 2 and RELEASE from 5.0 on. One pair of brackets is for all IDs since the pair before: `HRLHLHPDFA07, HRLHLHPDF209 (VC 11.0 ja)`, `HRLHLHPDFB03 (VC 2.3 U2 ja) is silent (UFI033)`. The names are those of the folders in `reference/micro-focus`: VC `visual-cobol`, ED `enterprise-developer`, SE `server-express`, NE `net-express`, OC `object-cobol`.
  - A `GUID-` of Oracle has its book in the brackets: `(Oracle Globalization Support Guide 19)`.
- `run`, `compiled`, `java`: `yes` (a named test runs it that way, or tests the code before the three ways part), `read` (known only from reading the code: no named test runs it that way), `no` (refused there as not yet; a table of programs has the words of the refusal, `--- not yet`, in the case), `n/a`, `not looked at`. A row `ok` or `refused` has a `yes` at least once, or `n/a` in all of these columns if it is about no program (a script, a command); a row `no-test` has no `yes`. In a row of state `defect` without a test, `yes` means that the defect was seen by hand. `tools/dev/precheck.sh` refuses a new or changed row with a `yes` that its tests do not go, as far as their source tells (`python3 tools/dev/ways.py` for all tables). It cannot see whether the program of a test is that of the row: `python3 tools/dev/ways.py --confirm` lists each `yes` of the changed rows with its way and test, for the author to read.
- `test`: the test that fails when the result is wrong, as `path/of/the/file.rs::name_of_the_function`; several with `; ` between them. Empty for `no-test`, and allowed to be empty for `defect` and `unsettled`.
  - A test that runs a folder of cases is named with the file, and the case if the file has several: `…/compile.rs::compiled_programs_do_what_run_does[undefined-ibm.cbl]`, `…/cases.rs::cases[control.toml/WHILE: the condition before each pass; NULL is not TRUE]`.
  - A script which is a test is named with a text it has at the case: `tools/oracle-pdb-test.sh::No place`.
  - A test that runs only where something is there has a mark behind it: ` (ignored)` for `#[ignore]`, as those with a database, ` (windows)` for one only on Windows.
- `state`: `ok`, `defect` (wrong, or valid code which is refused), `no-test`, `refused` (refused on purpose, or not yet where the page leaves room), `unsettled` (no page decides it).

A table can have three more columns behind these, `forms	check	graph`. `check` (check and lint) and `graph` (`analyze`, and `sql`) have the words of `run`, for areas which are about them. `forms` names forms of the syntax diagrams (below) and can be empty.

**A case which says `graph yes` names what the graph has to have**, behind `--- items` in `table_cases.txt`, `data_cases.txt`, `structure_cases.txt`, `program_address_cases.txt`, `json_cases.txt` and `report_copy_cases.txt`: programs, sections and paragraphs, and the items with their lengths (`apps/cobaltite-cli/tests/graph_items/mod.rs`).

- A length is worked out from the picture, the usage and the page, never copied from the graph. `=?` is a length which no page gives: the graph must not tell one, and has to say `unknown`. `=unbounded` is a group with OCCURS UNBOUNDED: no length, and `unbounded`.
- Without items nothing would be compared, so `rows_and_programs` and `graph_has_items` refuse the case.
- Where the graph lacks a node or a length, the mark becomes `no`, and where it has another length, `wrong`. The items stay: it is a `defect`, and the row says which length is not there. This holds for a program which is refused too, as its graph is made all the same: a length which the picture or the page gives stays in the case, and only one which neither gives is `=?`.

The expected result is what the page says, and not what the code does. Where the page says "undefined" or nothing, a value of ours is not `ok`: it is a refusal, a point of [unspecified behaviour](../docs/unspecified-behaviour.md), a `measured:` source or a `defect`. The situation has only what the named tests run; the rest is a row of its own with `no-test`.

The test `design_cases` of `cobaltite-rules` checks the tables: header, ids, words of the fixed columns, a source in each row, that each page ID is in the edition named, and that the named test, file and case are there. Of the pages it checks that the files, links and page IDs they name exist, that each links its table, and that each table has a page. The editions are in `crates/cobaltite-rules/tests/pages/editions.tsv`; after new manuals in `reference/` write it with `tools/dev/editions.py`.

Rows are written from the manual before the code. The list of cases that were missed before is `.claude/skills/task-work/cases.md`.

## Running single cases

`COBALTITE_CASES=<id>,…` runs only these cases of a table; a command names the test function of its table:

```
COBALTITE_CASES=NUM-024,NUM-199 cargo test --locked -p cobaltite-cli --test arithmetic_cases -- --exact arithmetic_cases
```

- **Always name the function.** Without it the other tests of the file run as well.
- An id is that of the row, in capitals or not, with the hyphen before its number or without. `IXF-012` takes its parts `IXF-012a` and `IXF-012b` too, and `MLT-009` takes `mlt-009-lower`.
- The run says `n of m cases (COBALTITE_CASES)`. Ids of other tables are named behind it, and where the table has none of them it says `0 of m cases (COBALTITE_CASES), this table has none of: …` and runs nothing. An id which no table has fails: no program of a `*_cases.txt`, of `tests/compile` or `tests/flow/programs`, and no row here. `precheck.sh` gives one list to several tables and fails for an id which none of them ran; a changed row of which its tests have no program, or whose tests do not say what they ran, stands under "look at again". With `COBALTITE_GOLDEN=full`, the full test, a selection is refused.
- `graph_cases` analyses the whole folder of the selected case, as a class can inherit from that of another case (DFL-504 from DFL-512), and compares only the selected ones.
- The functions which compare a table with its programs look at the selected rows only. `COBALTITE_WRITE_CASES=1` with a selection writes only those rows.

| `--test` | Function which runs the cases | Function which compares the table |
| --- | --- | --- |
| `arithmetic_cases` | `arithmetic_cases` | `the_table_has_the_cases` |
| `strings_cases` | `strings_cases` | `the_table_has_the_cases` |
| `call_cases` | `call_cases` | |
| `cics_cases` | `cics_cases` (run, compiled, and that Java refuses them) | `rows_and_programs` |
| `control_cases` | `control_cases` | `rows_and_programs` |
| `directive_cases` | `directive_cases` | |
| `screen_cases` | `screen_cases` (run and compiled) | `the_table_has_the_cases` |
| `file_cases` | `file_cases`, for `files.tsv`, `indexed-file-format.tsv`, `checks-of-operations.tsv` and `files-between-runs.tsv` | `every_row_has_its_program`, `rows_of_indexed_files_have_their_programs`, `rows_of_checks_have_their_programs`, `rows_of_one_path_have_their_programs` |
| `table_cases` | `table_cases` | |
| `graph_cases` | `cases_of_the_table` | `rows_and_lines_agree` |
| `library_routines` | `library_cases` (run and compiled) | |
| `library_routines_java` | `library_cases_in_java` | |
| `dli_cases` | `dli_cases` (run, compiled, and what Java refuses) | `rows_and_programs` |
| `procobol_statements` | `programs_which_are_refused` for the rows with a `<id>.why`, `check_flow_and_uses_take_the_programs_which_run` for the others | `every_row_has_its_program_and_expectation`, always whole |
| `compile` | `compiled_programs_do_what_run_does` | |
| `flow_trace` | `the_graph_has_what_the_runs_show`, also for `tests/flow/programs` | |
| `format` | `the_programs_of_the_compile_tests_run_the_same`, each in the style which it has in the full test | |
| `graph_warnings` | `manifest_tells_what_check_tells_of_every_program`, then without the samples of `testdata/koopa` | |

In the last four the id is the name of the program in `tests/compile` without `.cbl`. What they check of all programs together, such as how many the formatter changes, is left out with a selection.

The other tests with cases, such as those of `cobaltite-interp` and `cobaltite-plsql`, have no selection: name the test function. A new table test takes the helper `apps/cobaltite-cli/tests/selection/mod.rs`.

## Forms

Each form of a syntax diagram of Micro Focus, OpenESQL and Pro*COBOL is named by a row, or stands on a list of open forms. The test `every_form` of `cobaltite-rules` takes them from the transcribed diagrams (`crates/cobaltite-parser/tests/diagrams`, folders `mf`, `openesql` and `procobol`) and fails for a form which is on neither. What the shortest text of a diagram has is one form; each of these is one more:

- each other alternative: `mf/HRLHLHPDF90AIMG:ELSE statement-2`;
- each optional part, when it is there; that it is absent is in the shortest text. A word which changes nothing but the parse (`[ IS ]`, `[ END-READ ]`) is none;
- a repetition, more than once: `… ...`;
- each class of an operand, by its name in the diagram:

| Operand | Classes |
| --- | --- |
| `identifier-1`, `numeric-identifier-1` and every other identifier, by other names too (`argument-1` of a function, `codepage`, `line-num`) | `qualified`, `subscripted`, `reference-modified` |
| `condition-name-1` in a statement, `pointer-1`, `pointer-name-1` and the pointers to procedures, threads, events, monitors, mutexes and semaphores, `delegate-instance-1`, `param` of `DO CALL` | `qualified`, `subscripted` |
| `data-name-1`, `record-name-1`, `screen-name-1` which an entry refers to, `procedure-name-1` | `qualified` |
| `:host_variable`, `:hvar`, `:result_hvar` and the like | `qualified`, `group`, `table` |
| `expr`, `column_expression`, `constant_expression`, `parm_list` | `host variable`, `host variable with an indicator`, `group`, `table` |
| `condition`, `search_conditions`, `select_options` | `host variable`, `host variable with an indicator`, `table` |
| `select_list` | `host variable`, `host variable with an indicator` |
| the number of `SET OPTION` and `GET DIAGNOSTICS CONDITION`; the names of `CONNECT`, `DISCONNECT`, `SET CONNECTION`, `QUERY ODBC` and `PERSIST`, which are a literal or a host variable | `host variable` |

Where a page forbids a class, its row has the refusal. Every other operand is on `crates/cobaltite-rules/tests/every_form/without-classes.txt` with its reason; the test fails for a name on neither. No classes have:

- a name which the entry itself defines, a parameter of the PROCEDURE DIVISION header and the name behind `REDEFINES`: they are never qualified;
- names of files, indexes, classes, programs and types, which are one word;
- `arithmetic-expression-1` and `condition-1`: their operands are in the diagrams of expressions and conditions;
- literals and numbers, and parts which have a diagram of their own;
- host variables with one use, which a diagram names by it: the name of a connection behind `AT` of another statement than `CONNECT`, `:host_integer` of `FOR`, a locator, a descriptor, an indicator.

Combinations of these are not asked for, nor several parts of `{| a | b |}` at once: a row for one which matters is written by whoever knows why it does. Not in the forms at all are types and usages of the operands, sizes and values, the rules in the text of a page, directives, and the statements of SQL and PL/SQL themselves, whose diagrams are in the books of Oracle Database.

A key is the diagram (`mf/HRLHLHPDF90AIMG`), and behind a colon the shortest text of the part. A part which begins with a name has the keyword before it (`COLOR integer-3`); the same text a second time ends with `~2`. Keys are copied from the lists, where the first line of each diagram has its shortest text behind a tab.

The column `forms` has the keys which a row answers, with `; ` between them, always together with `check` and `graph`. A form is answered when rows which name it say for each of `run`, `compiled`, `java`, `check` and `graph` how it goes there. `not looked at` answers nothing, and neither does a row without a test, whatever its state; only a `defect` which was seen, with `yes` at least once, needs none. A row names a form only when its test has that form in a program.

An answered form has to leave its list. The lists are written by the test, on a pool machine:

```
tools/dev/pool-run.sh <machine> . 'COBALTITE_WRITE_FORMS=<area> cargo test --locked -p cobaltite-rules --test every_form 1>&2; tar -cf - design/open-forms' | tar -xf -
```

It takes answered and vanished forms from all lists, names the vanished ones, and keeps the others where they are. An open form on no list goes to the list which has its diagram, or else to that of `<area>`. A conflict in a list when branches are merged is settled in the same way: keep the rows of both sides in `design/cases`, take either side of the lines, then write the lists.

`tools/dev/precheck.sh` holds the lists to these rules:

- They only get shorter: a form which is open now and was not before is refused, but for the new names of a diagram which was drawn anew. So a new diagram comes with its rows. The forms of a renamed diagram count as those of its old name.
- A merge loses no answer: a form which has its rows in either parent and is open in the merge is refused.
- A key is a place in a diagram and can mean another form when the diagram changes (`X~2` is the second `X`). The rows whose diagram changed are named at the end, under "look at again", and so are the forms which left the lists without a row. Read each of them again and say so in the report.
