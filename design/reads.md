# The data flow graph against the lowered program

## Purpose and limits

Cases: [cases/reads.tsv](cases/reads.tsv).

What a statement reads and writes is known twice. `access` in `cobaltite-semantics` (`uses.rs`) decides it from the nodes of the grammar, for `check`, `lint` and the graph. `cobaltite-ir` has it as places of the lowered program, for all ways to run it: a statement which reads an item without having it there could not run. A test lowers each program and compares the two, statement by statement, without a run. So it also sees the statements which no run comes to.

- A use which the lowered program has and the graph lacks is a defect of the graph, unless `unknown` of the graph tells it.
- A use which only the graph has is not looked at.
- Which write reaches which read is not compared here: [flow-trace.md](flow-trace.md) does that with a run. The ways of the control flow are not compared by either where no run takes them.

## Parts

| Where | What |
| --- | --- |
| `crates/cobaltite-ir/src/undefined.rs`, `unknown.rs` | `uses`, `forgotten`, `places`, `end_uses`, `end_places`, `called`: what an operation or the end of a block uses |
| `crates/cobaltite-semantics/src/uses.rs` | `access`, and `undecided`, which gives the statement and its part where `access` has no answer |
| `crates/cobaltite-interp/src/memory.rs` | `named` and `statement_of`: a place and a statement as the recorder of a run names them |
| `apps/cobaltite-cli/src/flow_trace.rs` | With `COBALTITE_READS=<file>`, `cobaltite run` lowers the programs with its options, writes the graph of each source and the uses of the lowered programs, and executes nothing. For tests, not in the user's documentation |
| `apps/cobaltite-cli/tests/reads.rs` | The programs, and the checks of the lists |
| `apps/cobaltite-cli/tests/flow/mod.rs` | The comparison, the same as for a run |
| `apps/cobaltite-cli/tests/flow/known.tsv` | The known defects, one list for this test and for the runs |
| `apps/cobaltite-cli/tests/reads/any.tsv` | The parts of statements for which `access` has no answer, in the programs of this test |
| `forms.rs` and the folder `forms` in `crates/cobaltite-semantics/tests` | Each place of a name in the grammar, with a statement or as open ([below](#each-place-of-a-name-in-the-grammar)) |
| `apps/cobaltite-cli/tests/reads/not-lowered.tsv` | The programs which are refused before they are lowered, with a part of the message |

## Data

- **The file** has the lines of the graph as `analyze` writes them, with the special registers and the areas which statements use without naming them, and one object as the record of a run has it, without `reaches`. `any` has the pairs of `undecided`.
- **How a place is used**: `read` and `write` where cobaltite-ir tells it, else `either`.

| The lowered program has | The graph needs |
| --- | --- |
| The places of `uses`, of a condition with all its parts, of `end_uses`, the name of what is called, what an argument BY VALUE is made from | a read |
| What a place depends on: subscripts, reference modification, the numbers of occurrences | a read; those of the numbers of occurrences are marked `count` |
| The targets of MOVE, arithmetic and INITIALIZE, RECEIVE, the places of `forgotten`, RETURNING, the targets of EXEC CICS | a write |
| Every other place of `places` and `end_places`, arguments, the areas of EXEC CICS and EXEC DLI | any use |

- **The programs**: `tests/compile` and `tests/flow/programs` with their options, and the folders `gc`, `ibm`, `mf` and `rm` of `tests/graph/cases`.

## Steps

1. For each operation and each end of a block the innermost statement around its position is looked up, as in a run.
2. Each place becomes the item and the bytes which it can have, with all occurrences of its tables.
3. The graph has the use if the statement has a `USES` with that access to an item with some of the bytes; `update` is both.
4. What is left is a finding, unless `unknown` tells it or a line of `known.tsv` covers it.
5. Each pair of `any` needs a line in `any.tsv`.

## Decisions

- **One list of defects.** A line of `known.tsv` with `reads` in a ninth column is only seen here, and its program has to show it here. The others have to be shown by a run and cover what is found here too, as it is the same defect.
- **A line which is not needed fails**, in each of the three lists. `known.tsv` has no line for what is behind a table with DEPENDING ON. That of SORT and MERGE for the item of RECORD VARYING has `write` as what the graph has, as the lowered program looks at the item and the page disregards it. That of RETURNING stays: the read at GOBACK is told by `PASSES`, which the graph of one source does not have.
- **A finding has the edge `use`** where the graph has nothing and the lowered program does not tell the direction. A line for a read or a write covers it.
- **`any` is a finding** where the lowered program knows the direction: `any` says that the graph does not.
- **A kind of statement without an answer is found by its name in the grammar**, not by a list of kinds which someone keeps: a new statement falls to `undecided` with the first program which has it.
- **What a statement wrote itself** is no read of it: RELEASE FROM does not read its record, and READ INTO and RETURN INTO not theirs. It counts in one block and only for bytes which the statement filled whole.
- **Checks look at more than a statement uses**, and what only they look at is left out: the item with the name of a file at another statement than OPEN, the record at DELETE and START, the arguments of a CALL, INVOKE, LINK or XCTL and the records of GLOBAL files at a CALL. An argument stays any use.
- **A number of EXEC CICS in an item** is any use: a command can take it, give it back or both, as LENGTH.
- **STRING and UNSTRING keep** what they do not fill. The checks of cobaltite-ir look at these items before the statement; the statement does not read them, and the graph has that the write may keep them.
- **A special register** is asked for as in [flow-trace.md](flow-trace.md#decisions).
- **What is right although the edge is missing**: only the rule `index-name` of [flow-trace.md](flow-trace.md#what-is-right-although-the-edge-is-missing). The others need a fact of a run, so reports and arguments of FUNCTION LENGTH stay lines of `known.tsv`. An argument of a CALL which the graph lost is found here also where the called program does not touch it.
- **Options from the command, not from the test**: the programs are lowered as `run` does it, with their directives, rules and copybooks.

## Each place of a name in the grammar

**The test above sees a statement only if a program of the tests has it and is lowered.** A second test closes the kind: it goes through the grammar. `forms.rs` in `crates/cobaltite-semantics/tests` does it on the model, without lowering, for every dialect.

| File in the folder `forms` | Columns |
| --- | --- |
| `forms.tsv` | dialect with options, items of its own, statement, uses expected (as in `expected.tsv` of the graph cases), reason of each `any`, page |
| `open-places.tsv` | place, dialects, why it has no line yet |
| `names.tsv` | each rule whose body is `justAName`: `item` or why it is none (a file, an index of a class, a word) |

**A place** is a key of three parts: the innermost named rule or tag around the name, the last word before the name in it, and the kind of the name: `identifier`, `identifier_format2`, `qualifiedDataName`, `dataName`, `integer`, `operand`, `arithmeticExpression`, `condition`, or a rule which `names.tsv` has as an item. `waitStatement RETURNING identifier` is one, `retryPhrase FOR identifier` another.

- *From the grammar*: `cobaltite_kg::parse_grammar` reads `Cobol.kg` to a `GrammarDef`. The walk starts at the alternatives of `statement`, goes through `Expr`, and into each rule which a `Ref` names. A private or hiding rule and a `Helper` are part of the rule around them; a public rule, `Tagged`, `As` and `Tree` begin a new one. The last word is a set, as alternatives and optional parts leave several, and a repetition is walked a second time with the words which its end leaves (`COMPUTE A ROUNDED B`). A tag reaches to the end of its alternative. `Not`, `At` and `SkipTo` are not walked. It ends at `statement`, at the kinds of names and at literals. The match over `Expr` has no `_`.
- *From a tree*: the same key, from the parents of a name and the tokens before it. What is inside of a condition, an expression or an operand belongs to that one name.
- Left out: the statements of `compiler...`, `selectStatement`, `specialNameStatement`, and the grammars SQL and CICS, whose names `embedded.rs` and `cics_options.tsv` have.

**The checks** (RDS-012 to 019):

1. Each line of `forms.tsv` is parsed in a program with the items which it needs, without an error of the parser. Its uses are those of the line, exactly.
2. A use `any` has a reason in the line. There is none otherwise.
3. Each place of the grammar is in a tree of a line, or in `open-places.tsv`. Else the test prints the key and the line of the grammar.
4. A place in `open-places.tsv` which a line shows, or which the grammar no longer has, fails.
5. Each key of a tree is in the list from the grammar. So the two ways to make a key cannot drift apart.

There are about 740 places. The first `forms.tsv` has 311 statements of all dialects, which show about 180 of the places. The others stand in `open-places.tsv`, by the test, with "not looked at". **None of these is open**: the statements of Micro Focus and IBM which `cobaltite run` executes, SORT and MERGE of any dialect. A place which leaves the list needs its line; `tools/dev/precheck.sh` refuses a list which grew, as for `design/open-forms`.

`any.tsv` stays the list for the programs of `reads.rs` (RDS-005); its four parts have a line with the same reason in `forms.tsv`.

### The arms of `decided`

| Statement | Place | Access | Row |
| --- | --- | --- | --- |
| OPEN, READ, WRITE, REWRITE, DELETE | `retryPhrase` | `Read` | DFL-1012 |
| CHAIN | USING, by reference and by content: "moves the value" | `Read` | DFL-1013 |
| ON | the three numbers | `Read` | DFL-1013 |
| WAIT | the pointer | `Read` | DFL-1014 |
| WAIT | RETURNING, STATUS | `Write`, which may keep | DFL-1014 |
| OPEN of a synchronization item | the item | `Write` | DFL-1016 |
| TRY | CATCH | `Write`, which may keep | DFL-1017 |
| RAISE, SYNC | the object | `Read` | DFL-1017 |
| CREATE; RESET | the collection | `Write`; `Update` | DFL-1018 |
| WRITE | KEY IS | `Read` | DFL-1019 |
| SET LENGTH OF, SET SIZE OF | the item; what is after TO and BY | `Update`; `Read` | DFL-1020 |
| XML GENERATE, XML PARSE | ENCODING | `Read` | DFL-1024 |
| SERVICE RELOAD, DISPLAY MESSAGE BOX, SORT of a table with USING | | `Any`, with the reason of DFL-1025 | DFL-1025 |

- `Finder::may_keep` gets WAIT and CATCH: only a success, or an exception, gives the value.
- SET LENGTH stands before `measures`, which has `Length` for every name after LENGTH OF. The item is the one directly in `setTarget`.
- The arms `acceptStatement _`, `addStatement ... _` and `startStatement _` stay: `forms.tsv` has a line for each place which falls into them.

## Known limits

- **EXEC SQL**: cobaltite-ir does not tell its host variables before a run, so the folders `db2`, `oes` and `ora` are left out. A run is compared in [flow-trace.md](flow-trace.md).
- **Screens**: ACCEPT and DISPLAY on the screen have no places.
- **XML and JSON**: only what finds their items is told, not the items.
- **`either`**: a file statement, SORT of a table, EXEC CICS and EXEC DLI, and an argument have the item, but a wrong direction is not seen.
- **CALL**: what the called program uses by a GLOBAL or EXTERNAL name is not a use of the CALL here.
- **Two mistakes alike**: what both sides lack is not found. A run finds it where one comes there.
