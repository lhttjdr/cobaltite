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
- `run`, `compiled`, `java`: `yes` (a named test runs it that way, or tests the code before the three ways part), `read` (known only from reading the code: no named test runs it that way), `no` (refused there as not yet), `n/a`. In a row of state `defect` without a test, `yes` means that the defect was seen by hand.
- `test`: the test that fails when the result is wrong, as `path/of/the/file.rs::name_of_the_function`; several with `; ` between them. Empty for `no-test`, and allowed to be empty for `defect` and `unsettled`.
- `state`: `ok`, `defect`, `no-test`, `refused`, `unsettled`.

The test `design_cases` of `cobaltite-rules` checks the tables: header, ids, words of the fixed columns, a source in each row, and that the named test is there.

Rows are written from the manual before the code. The list of cases that were missed before is `.claude/skills/task-work/cases.md`.
