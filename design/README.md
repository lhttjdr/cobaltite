# Detailed design

How each area works inside, and every case it has to handle. People and agents read this before they change an area, and change it in the same commit as the code.

| Where | What |
| --- | --- |
| `design/<area>.md` | The design of an area: parts and files, data and states, steps and their order, decisions with their reason, what is refused and where |
| `design/cases/<area>.tsv` | The cases of the area, one per line, each with its expected result, its source and the test that holds it |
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

## A case table

Tab-separated, with this header:

`id	situation	expected	source	run	compiled	java	test	state`

- `id`: the area's prefix in capitals, a hyphen and a number (`FBR-012`), never used again.
- `source`: page ID of the manual, or `measured:` and the file of the measurement (its path in the repository). A choice of our own, which no page asks for, says `ours:` and why.
  - A page ID of Micro Focus or Rocket Software has its edition in brackets behind it, as one ID is another page in another edition: `HRLHLHPDFB03` is READ in Visual COBOL 2.3 Update 2 and RELEASE from 5.0 on. One pair of brackets is for all IDs since the pair before: `HRLHLHPDFA07, HRLHLHPDF209 (VC 11.0 ja)`, `HRLHLHPDFB03 (VC 2.3 U2 ja) is silent (UFI033)`. The names are those of the folders in `reference/micro-focus`: VC `visual-cobol`, ED `enterprise-developer`, SE `server-express`, NE `net-express`, OC `object-cobol`.
  - A `GUID-` of Oracle has its book in the brackets: `(Oracle Globalization Support Guide 19)`.
- `run`, `compiled`, `java`: `yes` (a named test runs it that way, or tests the code before the three ways part), `read` (known only from reading the code: no named test runs it that way), `no` (refused there as not yet), `n/a`, `not looked at`. A row `ok` or `refused` has a `yes` at least once, a row `no-test` has none. In a row of state `defect` without a test, `yes` means that the defect was seen by hand.
- `test`: the test that fails when the result is wrong, as `path/of/the/file.rs::name_of_the_function`; several with `; ` between them. Empty for `no-test`, and allowed to be empty for `defect` and `unsettled`.
  - A test that runs a folder of cases is named with the file, and the case if the file has several: `…/compile.rs::compiled_programs_do_what_run_does[undefined-ibm.cbl]`, `…/cases.rs::cases[control.toml/WHILE: the condition before each pass; NULL is not TRUE]`.
  - A test that runs only where something is there has a mark behind it: ` (ignored)` for `#[ignore]`, as those with a database, ` (windows)` for one only on Windows.
- `state`: `ok`, `defect`, `no-test`, `refused`, `unsettled`.

A table can have three more columns behind these, `forms	check	graph`. `check` (check and lint) and `graph` (`analyze`, and `sql`) have the words of `run`, for areas which are about them. `forms` is for the forms of the syntax diagrams and can be empty.

The expected result is what the page says, and not what the code does. Where the page says "undefined" or nothing, a value of ours is not `ok`: it is a refusal, a point of [unspecified behaviour](../docs/unspecified-behaviour.md), a `measured:` source or a `defect`. The situation has only what the named tests run; the rest is a row of its own with `no-test`.

The test `design_cases` of `cobaltite-rules` checks the tables: header, ids, words of the fixed columns, a source in each row, that each page ID is in the edition named, and that the named test, file and case are there. Of the pages it checks that the files, links and page IDs they name exist, that each links its table, and that each table has a page. The editions are in `crates/cobaltite-rules/tests/pages/editions.tsv`; after new manuals in `reference/` write it with `tools/dev/editions.py`.

Rows are written from the manual before the code. The list of cases that were missed before is `.claude/skills/task-work/cases.md`.
