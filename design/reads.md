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
5. Each pair of `any` needs a line in `any.tsv`; a program which is about `form` has one.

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

**The test above sees a statement only if a program of the tests has it and is lowered.** So two more things hold for every statement of the grammar and every dialect:

- **A name in a place which nobody has decided is told**: `form` in `unknown` of the statement, and `any` for the name.
- **A test goes through the grammar**: each place has a statement with the uses which its page tells, or is on the list of open places, and that list is just what `form` catches.

### What is decided

`decided` of `uses.rs` takes its answer from a `Place`, which `place(node)` makes from the tree:

| Part of `Place` | What |
| --- | --- |
| `rules` | the named rules and tags from the statement down to the name |
| `words` | all words before the name in its rule |
| `number` | which operand it is since the last word: 1, 2, or more. A literal counts |
| `next` | the word behind it, for `INVOKE A AS` |

`by_place(&Place) -> Option<Access>` has the arms. It knows no tree, so a test can ask it for a place which no program has.

- **No arm takes what it does not name.** The arms with `_` for the part or the words go: those of ACCEPT, ADD to DIVIDE, INSPECT, STRING, UNSTRING, START, SET, XML and JSON GENERATE, INVOKE, ALLOCATE, DECLARE, ENTER, FREE, EXIT, GOBACK and STOP. Each names its parts.
- **A phrase counts by its words, and by all of them.** `UNSTRING ... LEFTOVER IN X` must not become a target as it stands behind INTO. An arm which asks the words has the list of those which it knows; a word before the name which is not on it gives `None`.
- **A second operand counts only where the arm says so**: `many` for a list as the receivers of MOVE. `RETRY FOR N M SECONDS` gives `None` for M.
- The arms which give `Any` on purpose are written: CALL USING by reference, the arguments of a PERFORM of a section, names of a prototype, and what USE FOR DEBUGGING watches. `None` is never such a case, so `any.tsv` has no line left; `reads.rs` goes on asking it (RDS-005).
- A place which today falls into an arm with `_` and gets no line has no answer then: `check` and `lint` take it as a use and a value, and lose a remark on that item. The program which shows it gets its line, not the arm back.

### `form`

`forms_unknown` of `data.rs` gives a statement the reason `form`, once:

1. for each name in it, up to the next statement in it, for which `by_place` has no answer;
2. for text which the grammar skipped: a node `unknown` in it with a word or a number. `MOVE A TO B 5 C` has no `USES` of C (RDS-023). `check` says "not understood" only for some of these;
3. for WRITE FILE and REWRITE FILE, whose record is not found by the name of the file (GnuCOBOL).

Not inside of EXEC SQL, CICS and HTML: `embedded.rs`, `cics_options.tsv` and `sql.rs` have reasons of their own. `check` and `lint` go on taking `Any` as a use and as a value, and say nothing of `form`.

**It is no noise.** Of the 15,595 statements in the 1,590 programs of `tests/compile`, `tests/flow/programs` and `tests/graph/cases`, 278 outside of EXEC SQL have a place which the first 311 statements of `forms.tsv` do not show: 61 INVOKE, 35 SET, 34 EXEC DLI, 31 PERFORM, 17 GOBACK, 15 WRITE, 14 ACCEPT, 11 JSON PARSE and 60 others, at about 60 different places. These places get lines too. So no program of the tests has `form`, but those which are about it (RDS-021), and none outside of EXEC SQL has skipped text.

### The test over the grammar

`forms.rs` in `crates/cobaltite-semantics/tests` works on the model, without lowering.

| File in the folder `forms` | Columns |
| --- | --- |
| `forms.tsv` | dialect with options, items of its own, statement, uses expected (as in `expected.tsv` of the graph cases), page or `ours:`, places where the key alone does not tell |
| `open-places.tsv` | place, dialects |
| `names.tsv` | each rule whose body is `justAName`: `item`, or why it is none (a file, an index of a class, a word) |

**A place of the grammar is one `Ref` to a kind of name** in the `Expr` of a rule: `identifier`, `identifier_format2`, `qualifiedDataName`, `dataName`, `integer`, `operand`, `arithmeticExpression`, `condition`, or a rule which `names.tsv` has as an item. So each operand which is added is one more, whatever its words are. There are 547, from the statements down; the statements of `compiler...`, `databaseStatement`, `declareStatement`, `identifiedByStatement`, `selectStatement` and `specialNameStatement`, and the grammars SQL and CICS are left out.

- *The walk*: `cobaltite_kg::parse_grammar` reads `Cobol.kg` to a `GrammarDef`. It starts at the alternatives of `statement` and goes through `Expr` with a match without `_`. A private or hiding rule and a `Helper` are part of the rule around them; a public rule, `Tagged`, `As` and `Tree` begin a new one. A tag reaches to the end of its alternative. A repetition is walked until nothing new comes. `Not`, `At` and `SkipTo` are not walked: what `SkipTo` takes is the node `unknown`.
- *Its keys*: on the way it carries what `Place` has, with the last two words since the operand before. That is what a tree and the grammar are compared by: `unstringStatement TALLYING IN 1 identifier`. One `Ref` has several where words are optional.
- *Its name in the files*: the rule, the words in front of it with the optional ones, the number and the kind, with `~2` for the second `Ref` which reads the same.
- All words of a rule would be a key of its own for each choice of optional phrases, more than 26,000. The number of the `Ref` closes the kind without them.

**The checks:**

1. Each line of `forms.tsv` is parsed without an error in a program with the items which it needs. Its uses are those of the line, exactly, and it has no `form`.
2. A line shows a place if a name of its tree has a key of that `Ref` alone. Where two have the key, as the two branches of COMPUTE, the line names the one which it is for.
3. For each `Ref` the walk makes a `Place` for each of its keys, with the shortest words which lead there, and asks `by_place`:
   - an answer for all of them: a line has to show the `Ref`;
   - none for one of them: the `Ref` has to be in `open-places.tsv`, and in no other case.
4. So the list and what the graph tells cannot differ, and **what is open is told by `form` in each program which has it**.
5. Each key of a tree is one of the walk, so the two ways to make it cannot drift apart. Names inside of a condition, an expression or an operand belong to that one.
6. A line of the list or a place in `forms.tsv` which the grammar no longer has fails.

| Change | What fails | Tried in a model of the grammar |
| --- | --- | --- |
| `RETRY FOR id id SECONDS` | one place more, `retryPhrase FOR 2 identifier`, without line and answer | 548 places |
| `UNSTRING ... [LEFTOVER IN id]` | one more, `unstringStatement LEFTOVER IN 1 identifier` | 548 |
| `UNSTRING ... [LEFTOVER id]` | one more, `unstringStatement LEFTOVER 1 identifier` | 548 |
| the lines with UNSTRING TALLYING IN taken out | that place, with OR, COUNT, POINTER and DELIMITER, as the same lines show them | these five |
| the arm of TALLYING gives `Read` instead of `Update` | check 1, in each of these lines: `u:` expected, `r:` found | |

The first `forms.tsv` has the 311 statements tried for the study, which show 215 places, the 60 of the programs of the tests, and those of the table below. The other 260 or so are open: `by_place` has no answer for them, and `form` tells it. A place leaves the list with a line and its arm; `tools/dev/precheck.sh` refuses a list which grew, as for `design/open-forms`. Closed in any case are the statements which a row of [dataflow.tsv](cases/dataflow.tsv) names.

### The arms which are new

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
| ACCEPT (RM/COBOL) | ON EXCEPTION | `Write` | DFL-1027 |
| SERVICE RELOAD, DISPLAY MESSAGE BOX, SORT of a table with USING | | none: `any` and `form` | DFL-1025 |

- WAIT and CATCH may keep: only a success, or an exception, gives the value.
- SET LENGTH stands before `measures`, which has `Length` for every name after LENGTH OF. The item is the one directly in `setTarget`.

## Known limits

- **EXEC SQL**: cobaltite-ir does not tell its host variables before a run, so the folders `db2`, `oes` and `ora` are left out. A run is compared in [flow-trace.md](flow-trace.md).
- **Screens**: ACCEPT and DISPLAY on the screen have no places.
- **XML and JSON**: only what finds their items is told, not the items.
- **`either`**: a file statement, SORT of a table, EXEC CICS and EXEC DLI, and an argument have the item, but a wrong direction is not seen.
- **CALL**: what the called program uses by a GLOBAL or EXTERNAL name is not a use of the CALL here.
- **Two mistakes alike**: what both sides lack is not found. A run finds it where one comes there.
