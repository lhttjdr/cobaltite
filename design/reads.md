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
| `crates/cobaltite-ir/src/undefined.rs`, `unknown.rs` | `uses`, `stored_into`, `places`, `end_uses`, `end_places`, `called`: what an operation or the end of a block uses |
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
| The targets of MOVE, arithmetic and INITIALIZE, RECEIVE, the places of `stored_into`, RETURNING, the targets of EXEC CICS | a write |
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
| `facts` | what the statement has beside the name and an arm asks: a CD, GIVING, FROM, REPLACING, CONVERTING, UPDATE, and TO, UP or DOWN behind it |

`by_place(&Place) -> Option<Answer>` has the arms. `Answer` is `Uses(Access)` or `NoUse(reason)`; `None` is a place which nobody has decided. It knows no tree, so a test can ask it for a place which no program has. What depends on the item itself stays in `Finder`: `Length` of an item with DYNAMIC LENGTH is `Read`, and SET SIZE OF one is `Update` (below).

- **Each answer which is right today stays.** An arm with `_` for the part or the words takes what no one has looked at, but most of what it takes it answers rightly. So each such arm is written out: the parts which fall into it today are named in it, with the answer which it gives, and then the `_` goes. They are those of ACCEPT, ADD to DIVIDE, INSPECT, STRING, UNSTRING, START, SET, XML and JSON GENERATE, INVOKE, ALLOCATE, DECLARE, ENTER, FREE, EXIT, GOBACK and STOP. Which parts these are, the walk below tells before anything is changed, and [the count](#what-has-an-answer-today) has them.
- **The general rules are no arms with `_`**: what is in a subscript, a reference modifier, an argument of a function, an expression, a condition, or in the subject and the objects of EVALUATE is read (`VALUES`); after LENGTH OF it is `Length`; after ADDRESS OF it is `Any`. They stay as they are.
- **A phrase counts by its words, and by all of them.** `UNSTRING ... LEFTOVER IN X` must not become a target as it stands behind INTO. An arm which asks the words has the list of those which it knows; a word before the name which is not on it gives `None`.
- **A second operand counts only where the arm says so**: `many` for a list as the receivers of MOVE. `RETRY FOR N M SECONDS` gives `None` for M.
- **`NoUse` is an answer too** (RDS-029): the statement does not use the item on purpose, or the name is none of an item. It gives no `USES`, no `any` and no `form`, and `Finder` asks it in place of the rules which it skips today by their names:

  | Place | Why it has no use |
  | --- | --- |
  | NAME OF of JSON and XML, TYPE OF, SUPPRESS of JSON GENERATE and XML GENERATE, IGNORING JSON NULL | they say how or whether an item of the group is taken; the group has the use |
  | **SUPPRESS of JSON PARSE** | "exclude items ... from assignment" (SC27-8713-03, p. 389; 5REaL_eZtlBY1RU2381z3w (VC 12.0 en)). Today it is `write` |
  | a mnemonic name: UPON, FROM, the convention of CALL, CHAIN, ENTER and ENTRY, SEND, WRITE | a device or a convention. Where it is resolved to an item, as in ACCEPT A FROM B, it is `Read` by an arm of its own, as today |
  | a name of a section or paragraph, a number too: PERFORM, GO TO, ALTER, RESUME, SORT, MERGE, XML PARSE, USE FOR DEBUGGING | no item |
  | GENERATE, USE BEFORE REPORTING | a report or a report group; `report_groups.rs` has its uses |

  The walk counts 29 of these for each statement, all shown by the 311 statements or the programs of the tests. They are lines of `forms.tsv` with "no use" and the reason, never of `open-places.tsv`.
- **`Uses(Any)` is an answer, and `None` is none.** Only `None` gives `form`. These are meant, each in an arm of its own (DFL-1051):
  - CORRESPONDING of MOVE, ADD and SUBTRACT: the pairs tell it, and `Finder` gives each item its own access;
  - an item after ADDRESS OF and before a pointer reference: its address is used;
  - by reference: CALL, INVOKE, ENTER, the arguments of a method and of a PERFORM of a section, and the item of INVOKE AS;
  - ALLOCATE of an item, which gets an address; names of a prototype; what USE FOR DEBUGGING watches.
- ACCEPT ... FROM WINDOW (Hitachi) has `Any` today without a page or a reason: it has no arm any more, so it is open.
- **`by_place` knows no dialect.** The grammar lets a phrase through only where a dialect has it, so an answer for a phrase is one for these dialects. Where two of them differ it is the union, so that no use is missing: CURSOR of ACCEPT and the name after ON EXCEPTION, which cobc 3.2 calls not implemented. What a rule or setting tells stays in `Finder`, as GIVING of CALL in RM/COBOL and RETURNING of Micro Focus. Known limits names the two.
- `any.tsv` has no line left; `reads.rs` goes on asking it (RDS-005).

### What has an answer today

Counted by a model of the grammar with the arms of today; the test counts anew with the real `by_place` (RDS-025), and its numbers go in here. A place in a rule which several statements share, as `retryPhrase`, is counted for each statement, as each can have an answer of its own.

| | For each statement |
| --- | --- |
| places in the grammar, from the statements down (547), by the statement which has them, without words and names of files | 608 |
| with a use today, and right | 349 |
| with a use today which changes | 6 |
| an `any` which is meant | 40 |
| no use, with a reason | 29 |
| without an answer | 184 |
| **of all these, shown by nothing**: neither by the 311 statements nor by a program of the tests | 264 |
| with a use today, and right; which changes; meant; without an answer | 122; 3; 3; 136 |

- The other 76 of the 271 places which nothing shows are none of their own: words and names of files, screens, reports and types, a name within the name around it, and the statements which are left out.
- **Each of the 349 which are right has a page, a general rule or "ours"** ([table](#where-the-answers-of-today-come-from)), and the line of `forms.tsv` which shows it names it; RDS-030 fails for one without. "A general rule" is a reason only for an expression, a condition, a subject or object of EVALUATE and a length.
- **These answers of today change, as the page says otherwise.** They were found by giving 90 more statements to `analyze`, beside the 311 of the study, and by reading the list:

  | Statement | Today | Then | Page |
  | --- | --- | --- | --- |
  | SET LENGTH OF L TO, UP BY, DOWN BY | `read` | `update` | djy1776928851455 (VC 12.0 en); IBM SC27-8713-03, p. 446 |
  | SET SIZE OF L TO, L with DYNAMIC LENGTH, PREFIXED or DELIMITED | `write` | `update`, as with UP BY and DOWN BY today. An array of managed COBOL stays `write` | djy1776928851455 (VC 12.0 en) |
  | ACCEPT ... ON EXCEPTION M, and ON ESCAPE: RM/COBOL, ACUCOBOL-GT; GnuCOBOL has the phrase too | `read` | `write` | RM/COBOL Language Reference 12, p. 262; ACUCOBOL-GT Reference Manual 8.1.3, pp. 6-66, 6-76: "key-dest" |
  | ACCEPT ... CURSOR M | `read` | read and written. DISPLAY ... CURSOR stays `read` | RM/COBOL Language Reference 12, p. 261: "is also returned to the program in identifier-5"; ACUCOBOL-GT Reference Manual 8.1.3, p. 6-75 |
  | JSON PARSE ... SUPPRESS X | `write` | no use | SC27-8713-03, p. 389 |

  So a MOVE before SET SIZE reaches a read behind it, and DAT001 and DAT003 can change for M, and for X. The guide has a line for each.
- Of the 136 without an answer the arms below close 24: RETRY with a constant, both pointers of WAIT, CHAIN, ENCODING of JSON, a constant after POSITIONING and in WRITE KEY, BEFORE TIME of RECEIVE, and ENTRY, whose names are `Any` on purpose. The other 112 are open, most of them of ACUCOBOL-GT, ILE, Hitachi and managed COBOL: 13 of PERFORM through collections and threads, 17 of SET, 24 of the format of a screen file in READ, WRITE and REWRITE of ILE, 19 of windows in ACCEPT, DISPLAY and REPLY. With those which a statement shows and nobody has answered, as VALIDATE and SERVICE RELOAD, there are about 125.
- So no use, no `REACHES` and no remark of `check` which is right today is lost (DFL-1050).
- **A place which gets its first answer can bring a new problem of `check`**: an item with CONSTANT which the statement changes is refused ([data-descriptions.md](data-descriptions.md)). That holds for the new `Write` and `Update`: RETURNING and STATUS of WAIT, OPEN of a synchronization item, CATCH, CREATE and RESET (DFL-1053). A place which is open gives none.

### `form`

`forms_unknown` of `data.rs` gives a statement the reason `form`, once:

1. for each name in it, up to the next statement in it, for which `by_place` has no answer;
2. for text which the grammar skipped: a node `unknown` in it with a word or a number. `MOVE A TO B 5 C` has no `USES` of C (RDS-023). `check` says "not understood" only for some of these;
3. for WRITE FILE and REWRITE FILE, whose record is not found by the name of the file (GnuCOBOL).

Not inside of EXEC SQL, CICS and HTML: `embedded.rs`, `cics_options.tsv` and `sql.rs` have reasons of their own. `check` and `lint` go on taking `Any` as a use and as a value, and say nothing of `form`.

**`form` is a new word of `unknown`, so the format of the graph rises with it**: a graph of an older format which does not tell it would look complete. It is 28, as for the `PASSES` of RETURNING, since both come in one release; no graph of format 28 without `form` is given out. `FORMAT`, the guide in three languages (title, list of `unknown`, table of older graphs), `units.md` and the test of a refused base have the same number (RDS-027).

**It is no noise.** Of the 15,595 statements in the 1,590 programs of `tests/compile`, `tests/flow/programs` and `tests/graph/cases`, 278 outside of EXEC SQL have a place which the first 311 statements of `forms.tsv` do not show: 61 INVOKE, 35 SET, 34 EXEC DLI, 31 PERFORM, 17 GOBACK, 15 WRITE, 14 ACCEPT, 11 JSON PARSE and 60 others, at about 60 different places. These places get lines too, and all of them have an answer today or by the table below. So no program of the tests has `form`, but those which are about it (RDS-021), and none outside of EXEC SQL has skipped text.

### The test over the grammar

`forms.rs` in `crates/cobaltite-semantics/tests` works on the model, without lowering.

| File in the folder `forms` | Columns |
| --- | --- |
| `forms.tsv` | dialect with options, items of its own, statement, uses expected (as in `expected.tsv` of the graph cases), page or `ours:`, places where the key alone does not tell |
| `open-places.tsv` | statement, place, dialects |
| `answers.tsv` | statement, place, facts, the answer of `by_place`: written by the test with `COBALTITE_WRITE_FORMS_ANSWERS=1` |
| `names.tsv` | each rule whose body is `justAName`: `item`, or why it is none (a file, an index of a class, a word) |

**A place of the grammar is one `Ref` to a kind of name** in the `Expr` of a rule: `identifier`, `identifier_format2`, `qualifiedDataName`, `dataName`, `integer`, `operand`, `arithmeticExpression`, `condition`, or a rule which `names.tsv` has as an item. So each operand which is added is one more, whatever its words are. There are 547, from the statements down; the statements of `compiler...`, `databaseStatement`, `declareStatement`, `identifiedByStatement`, `selectStatement` and `specialNameStatement`, and the grammars SQL and CICS are left out.

- *The walk*: `cobaltite_kg::parse_grammar` reads `Cobol.kg` to a `GrammarDef`. It starts at the alternatives of `statement` and goes through `Expr` with a match without `_`. A private or hiding rule and a `Helper` are part of the rule around them; a public rule, `Tagged`, `As` and `Tree` begin a new one. A tag reaches to the end of its alternative. A repetition is walked until nothing new comes. `Not`, `At` and `SkipTo` are not walked: what `SkipTo` takes is the node `unknown`.
- *Its keys*: on the way it carries what `Place` has, with the last two words since the operand before. That is what a tree and the grammar are compared by: `unstringStatement TALLYING IN 1 identifier`. One `Ref` has several where words are optional.
- *Its name in the files*: the rule, the words in front of it with the optional ones, the number and the kind, with `~2` for the second `Ref` which reads the same.
- All words of a rule would be a key of its own for each choice of optional phrases, more than 26,000. The number of the `Ref` closes the kind without them.

**The checks:**

1. Each line of `forms.tsv` is parsed without an error in a program with the items which it needs. Its uses are those of the line, exactly, and it has no `form`.
2. A line shows a place if a name of its tree has a key of that `Ref` alone. Where two have the key, as the two branches of COMPUTE, the line names the one which it is for.
3. The walk goes **from each statement down to each name**, and keeps the rules on the way: `rules` of `Place` is that way, since the same `Ref` has another answer in another statement (`timeLimit` is read in START, and nobody has decided it in READ). It goes into no rule twice, and ends at what the general rules answer. For each way, 718 in the model, and each key it makes a `Place` with the shortest words which lead there, once with and once without each of the `facts` which the alternative of the grammar can have, and asks `by_place`:
   - an answer: a line has to show this `Ref` in this statement. For a phrase which one rule has for several statements, one line for each statement, or one line which names the others in its last column; these are asked by `by_place` and compared with the answer of the line;
   - none: the statement and the `Ref` have to be in `open-places.tsv`, and in no other case.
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

The first `forms.tsv` has the 311 statements tried for the study, lines for the 60 places of the programs of the tests, for the 125 and for the 24 above. One statement can show several: that of DFL-1050 has nine. A place leaves the list of open ones with an arm and a line; `tools/dev/precheck.sh` refuses a list which grew, as for `design/open-forms`.

**The order of the work**, so that nothing is lost on the way:

1. `place` and `by_place` with the arms as they are, `_` included, the conditions on the statement as `facts`. The graphs of all programs of the tests stay the same, byte for byte.
2. The walk. It writes what this `by_place` answers for each way to `answers.tsv` in the folder `forms`: statement, place, facts, access or `-`. **This file is made by the real code before any arm changes**, and is committed with step 1. It is the list of the lines to write. A copy of the arms in another language is no source for it: one which left out two conditions of `decided` counted eight places as answered which are not.
3. The lines, each with its page or the general rule. One which is red shows a wrong answer of today: that arm is corrected, and the row says so.
4. The `_` go. The test compares `by_place` with `answers.tsv` for each way: the same answer, but for the lines which the test names with their row (the table above). A place which had an answer and has none fails always.
5. The new arms, `form`, and `open-places.tsv`, which is what the walk finds without an answer. `answers.tsv` stays, with the new answers: a later change of an arm shows in it.

### The arms which are new

| Statement | Place | Access | Row |
| --- | --- | --- | --- |
| OPEN, READ, WRITE, REWRITE, DELETE | `retryPhrase` | `Read` | DFL-1012 |
| CHAIN | USING, by reference and by content: "moves the value" | `Read` | DFL-1013 |
| ON | the three numbers | `Read` | DFL-1013 |
| WAIT | the pointer | `Read` | DFL-1014 |
| WAIT | RETURNING | `Write`, which may keep: only a success gives the value | DFL-1014 |
| WAIT | STATUS | `Write`: zero after a success, else a return code | DFL-1014, 1052 |
| OPEN of a synchronization item | the item | `Write` | DFL-1016 |
| TRY | CATCH | `Write`, which may keep | DFL-1017 |
| RAISE, SYNC | the object | `Read` | DFL-1017 |
| CREATE; RESET | the collection | `Write`; `Update` | DFL-1018 |
| WRITE | KEY IS, with PROCESSING-INSTRUCTION and PLAIN-TEXT too | `Read` | DFL-1019 |
| WRITE | a constant after POSITIONING and TO LINE | `Read`, as the item there today | RDS-025 |
| JSON GENERATE, JSON PARSE | ENCODING | `Read` | DFL-1024 |
| RECEIVE (ACUCOBOL-GT) | BEFORE TIME: "the specified (timeout) number of hundredths of seconds" (Reference Manual 8.1.3, p. 6-307) | `Read` | DFL-1054 |
| SET LENGTH OF, SET SIZE OF | the item, for SIZE by `Finder` if its length can change; what is after TO and BY | `Update`; `Read` | DFL-1020 |
| XML GENERATE, XML PARSE | ENCODING | `Read` | DFL-1024 |
| ACCEPT | ON EXCEPTION, ON ESCAPE | `Write` | DFL-1027 |
| ACCEPT | CURSOR | `ReadWrite` | DFL-1064 |
| SERVICE RELOAD, DISPLAY MESSAGE BOX, SORT of a table with USING | | none: `any` and `form` | DFL-1025 |

- RETURNING of WAIT and CATCH may keep: only a success, or an exception, gives the value. So an earlier write still reaches a read behind them. STATUS gets a value whichever way the statement ends, so it ends the earlier write: `always_stores` has WAIT for this item alone (DFL-1052).
- SET LENGTH stands before `measures`, which has `Length` for every name after LENGTH OF. The item is the one directly in `setTarget`.

### Where the answers of today come from

| Places | Page |
| --- | --- |
| subject, objects and expressions in EVALUATE, PERFORM BY, CALL, ENTER, INVOKE, GOBACK; positions which are an expression | general rule: a value |
| LENGTH OF in CALL and INVOKE | general rule: the length |
| ACCEPT and DISPLAY: colours; PROMPT; SIZE; CONTROL; SCROLL; BEFORE TIME; TIME-OUT; UNIT; positions | HRLHLHPDF503, 50B; 50N; 50S; 509; 801, 80D (ED 2.1 en). ACUCOBOL-GT Reference Manual 8.1.3, pp. 6-36, 6-44, 6-52, 6-77. RM/COBOL Language Reference 12, p. 261 |
| DISPLAY WINDOW: title, size, lines, colours | BKUIUIWNSYS003F002 (VC 11.0 ja); ACUCOBOL-GT, pp. 6-143 to 6-145 |
| ACCEPT FROM STANDARD OBJECT; SEND TO THREAD; STOP THREAD; SIZE of START | ACUCOBOL-GT, pp. 6-71; 6-325; 6-355; 6-350 |
| KEY of ENABLE and DISABLE; SEND, RECEIVE, ACCEPT MESSAGE COUNT | Micro Focus COBOL Language Reference - Additional Topics (HP-UX and MPE/iX 5.0), The Communication Module |
| INSPECT with LEADING, TRAILING, ALL, BEFORE and AFTER; UNSTRING DELIMITED BY ALL; INVOKE; SET UP and DOWN BY; STOP RUN | HRLHLHPDF90C, HRLHLHPDFC0B, HRLHLHPDF90D, HRLHLHPDFC03, HRLHLHPDFC06 (ED 2.1 en) |
| JSON GENERATE; JSON PARSE with CONVERTING and INDICATING; XML | SC27-8713-03, pp. 369 to 377; 382 to 391; 479, 491 |
| RAISING of EXIT and GOBACK | ISO/IEC FCD 1989:20xx (2010), 14.9.13, 14.9.17, pp. 481, 489 |
| the second key of READ, START with FIRST KEY and more keys | NetCOBOL Language Reference V12.2, pp. 338, 363, 364; RM/COBOL Language Reference 12, p. 416 |
| START of ILE: FORMAT, NULL-KEY-MAP | ILE COBOL Reference 6.1, p. 481 |
| START of ILE: STARTING, ROLLING, TERMINAL, INDICATORS | ours: the page of START has none of them and the grammar takes them there; the value as in WRITE and READ, pp. 518, 519, 436 to 440 |
| START of NonStop: TIME LIMIT, AFTER POSITION | HPE COBOL Manual for TNS/E and TNS/X, wait-time of LOCKFILE, and START |
| WRITE AFTER POSITIONING; KEY of WRITE and REWRITE for a dictionary | SC27-8713-03, p. 478; ours for the dictionary: a value |
| DEPENDING ON and SIZE in a picture of ACCEPT and DISPLAY; ACCEPT FROM SCREEN SIZE; what stands behind a parameter of a copybook which is not replaced; PAGE CONTROL of SEND (Hitachi); the index of a key in START | ours: by the words of the phrase, no page was read. A line of `forms.tsv` says so |

## Known limits

- CURSOR of ACCEPT and the name after ON EXCEPTION have one answer for all dialects which take the phrase: in GnuCOBOL there can be a write too much.
- `ACCEPT A CONTROL KEY IN B` of ACUCOBOL-GT is read as `CONTROL` with the item `KEY IN B`: `check` says that KEY OF B is not defined. Not yet in the grammar.

- **EXEC SQL**: cobaltite-ir does not tell its host variables before a run, so the folders `db2`, `oes` and `ora` are left out. A run is compared in [flow-trace.md](flow-trace.md).
- **Screens**: ACCEPT and DISPLAY on the screen have no places.
- **XML and JSON**: only what finds their items is told, not the items.
- **`either`**: a file statement, SORT of a table, EXEC CICS and EXEC DLI, and an argument have the item, but a wrong direction is not seen.
- **CALL**: what the called program uses by a GLOBAL or EXTERNAL name is not a use of the CALL here.
- **Two mistakes alike**: what both sides lack is not found. A run finds it where one comes there.
