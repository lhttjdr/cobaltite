# Coverage of runs

## Purpose and limits

Cases: [cases/coverage.tsv](cases/coverage.tsv). What a user sees is in [docs/execution/coverage.md](../docs/execution/coverage.md).

Counts which statements, procedures and branches a run executed, and what the simple conditions of its decisions gave. This page has the rule on conditions which are taken apart.

## Parts

| Where | What |
| --- | --- |
| `crates/cobaltite-ir/src/statements.rs` | `Operation::Count` for each statement, procedure and edge; `counted` makes a decision of the condition of a counted branch |
| `crates/cobaltite-ir/src/conditions.rs` | `observed` puts `Condition::Observed` around each simple condition |
| `crates/cobaltite-interp`, `crates/cobaltite-llvm`, `crates/cobaltite-native` | Count in the interpreter and in compiled programs |
| `crates/cobaltite-semantics/src/flow.rs` | `Flow::statements_in_text` numbers the statements of each section and paragraph, for the graph and for coverage |
| `apps/cobaltite-cli/src/ids.rs` | Makes the ids of coverage of these numbers and the names of the graph |

Check, lint and graph do not lower with coverage.

## Data and states

- `Condition::Observed` is there only with `Options::coverage`. Its `decision` is `usize::MAX` until a counted branch numbers it; one which stays so is evaluated and not recorded.
- `Statement::number` is the number in the text. The list `Program::statements` keeps the order of the lowering, which differs: SEARCH comes to WHEN before AT END, CALL to NOT ON EXCEPTION before ON EXCEPTION, an arithmetic statement to ON SIZE ERROR before NOT ON SIZE ERROR however they are written, and USE is not lowered.

## Steps

Each statement and each edge of a counted branch adds one to its count when control comes to it. The condition of a counted branch is a decision, whose simple conditions are numbered in the order of the text.

Adding a file to another (`added`, in `cobaltite-cli` and in `cobaltite-native`): programs are the same by id, file, hash and session, unless a place has another statement id in the one than in the other; then both are kept. Entries are joined by id or statement, case and place, and what is only in one is taken over.

## Decisions

- **The graph is the measure of the ids**: an index keeps them. Nothing but `statements_in_text` numbers a statement. One which the flow of control does not have is an internal error with coverage, not a number of its own.
- **Not joined by the order of the lists**: `coverage jacoco` leaves out what it does not know, so the lists of two files differ.
- **What takes a condition apart looks through `Condition::Observed`**, so that a program is taken or refused alike with coverage and without. SEARCH ALL needs the parts of its WHEN (`split` in `searching.rs`) and drops the marks: SEARCH counts no branch, so they are in no decision.

## Refusals

None of its own. The WHEN which SEARCH ALL refuses is refused in the same words.

## Known limits

- SEARCH has no counted branches and no conditions: the statements of AT END and WHEN tell where control went.
- A statement of a copybook copied several times in one program has the id of its first copy and the counts of all, so coverage does not tell which copy was executed (COV-023).
