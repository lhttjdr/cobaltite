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
- **A line which is not needed fails**, in each of the three lists. `known.tsv` has no line for what is behind a table with DEPENDING ON. That of SORT and MERGE for the item of RECORD VARYING has `-` as what the graph has (no use for GIVING in Micro Focus, the page disregards it), as the lowered program looks at the item. That of RETURNING stays: the read at GOBACK is told by `PASSES`, which the graph of one source does not have.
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
| `phrase` | the words of the phrase the name stands in: those directly before it in its rule, back to the operand before, at most the last two. A second name of a list keeps those of the first, and `number` tells it. A rule which begins with the name, as `numeric` in RECEIVE, has those before the rule |
| `words` | all words before the name, of earlier phrases too. Only an arm of [the table below](#which-arms-ask-for-a-word) may ask it |
| `number` | which operand it is since the last word: 1, 2, or more. A literal counts |
| `next` | the word behind it, for `INVOKE A AS` |
| `facts` | what the statement has beside the name and an arm asks: a CD, GIVING, FROM, REPLACING, CONVERTING, UPDATE; the first of TO, UP and DOWN which stands behind the name (SET of RM/COBOL has several groups); `ALONE` for an argument of ENTER which is one name and no expression |

`by_place(&Place) -> Option<Answer>` has the arms. `Answer` is `Uses(Access)` or `NoUse(reason)`; `None` is a place which nobody has decided. It knows no tree, so a test can ask it for a place which no program has. What depends on the item itself stays in `Finder`: `Length` of an item with DYNAMIC LENGTH is `Read`, and SET SIZE OF one is `Update` (below).

- **Each answer which is right today stays.** An arm with `_` for the part or the words takes what no one has looked at, but most of what it takes it answers rightly. So each such arm is written out: the parts which fall into it today are named in it, with the answer which it gives, and then the `_` goes. They are those of ACCEPT, ADD to DIVIDE, INSPECT, STRING, UNSTRING, START, SET, XML and JSON GENERATE, INVOKE, ALLOCATE, DECLARE, ENTER, FREE, EXIT, GOBACK and STOP. Which parts these are, the walk below tells before anything is changed, and [the count](#what-has-an-answer-today) has them.
- **The general rules are no arms with `_`**: what is in a subscript, a reference modifier, an argument of a function, an expression, a condition, or in the subject and the objects of EVALUATE is read (`VALUES`); after LENGTH OF it is `Length`; after ADDRESS OF it is `Any`. They stay as they are.
- **A place whose way is in doubt is `None`**: `any` for the name and `form` for the statement, never a guess of read or write. A more exact answer comes with an arm, its page and its line.
- **A name is asked by the phrase it stands in, not by a word somewhere before it.** Phrases which come in any order, or a list with several targets, put the words of one phrase before the name of another: in `RECEIVE A FROM THREAD H BEFORE TIME N STATUS IN S` the word BEFORE stands before S too. An arm asks `phrase` for the words which it knows; another word gives `None`. [Which arms ask for a word](#which-arms-ask-for-a-word) has each of them.
- **A second operand counts only where the arm says so**: `many` for a list as the receivers of MOVE. `RETRY FOR N M SECONDS` gives `None` for M.
- **`NoUse` is an answer too** (RDS-029): the statement does not use the item on purpose, or the name is none of an item. It gives no `USES`, no `any` and no `form`, and `Finder` asks it in place of the rules which it skips today by their names:

  | Place | Why it has no use |
  | --- | --- |
  | NAME OF of JSON and XML, TYPE OF, SUPPRESS of JSON GENERATE and XML GENERATE, IGNORING JSON NULL | they say how or whether an item of the group is taken; the group has the use |
  | **SUPPRESS of JSON PARSE** | "exclude items ... from assignment" (SC27-8713-03, p. 389; 5REaL_eZtlBY1RU2381z3w (VC 12.0 en)). Today it is `write` |
  | a mnemonic name: the convention of CALL and ENTRY, the file mnemonic behind OF in CALL and ENTER (HP NonStop), UPON of EXHIBIT and REPLY, ADVANCING of SEND and WRITE | a device, a convention or an object file. No page takes an item there. Where the name is one of an item, the graph has `any` today for the convention of CALL and ENTRY, UPON of EXHIBIT and REPLY, and the file mnemonic behind OF in CALL; `write` in ENTER (DFL-1109). A name or integer after ADVANCING of WRITE and SEND is the number of lines, at `writeStatement/identifier` and `sendStatement/integer`, a read (matrix row 142); it is not this place. **FROM of ACCEPT and UPON of DISPLAY are not in this row** ([below](#an-item-behind-from-and-upon)) |
  | a name of a section or paragraph, a number too: PERFORM, GO TO, ALTER, RESUME, SORT, MERGE, XML PARSE, USE FOR DEBUGGING of a procedure | no item |
  | GENERATE, USE BEFORE REPORTING | a report or a report group; `report_groups.rs` has its uses. A name after GENERATE which is an item has `any` today (DFL-1109) |

  There are 25 of these in the table of `no use`, and two more among the 11 which change their answer (SUPPRESS of JSON PARSE and OF of ENTER, both `write` today): 27 NoUse places in all. Eight of the 27 had a use or `any` today (the six `any` above and the two `write`); the two `read` which were counted before for ADVANCING of WRITE and SEND belong to other places (`writeStatement/identifier` and `sendStatement/integer`, as today). All are shown by the 311 statements or the programs of the tests. They are lines of `forms.tsv` with "no use" and the reason, never of `open-places.tsv`.
- **`Uses(Any)` is an answer, and `None` is none.** Only `None` gives `form`. These are meant, each in an arm of its own (DFL-1051); in the graph `Finder` gives an argument by reference and the item of INVOKE AS `update`, as today:
  - CORRESPONDING of MOVE, ADD and SUBTRACT: the pairs tell it, and `Finder` gives each item its own access;
  - an item after ADDRESS OF and before a pointer reference: its address is used. After ADDRESS OF PROGRAM it is `Read`: its content is the name of the program (HRLHLHCLANU045F012);
  - by reference: CALL, INVOKE, ENTER, the arguments of a method and of a PERFORM of a section, and the item of INVOKE AS. What CALL and INVOKE pass by value or by content is `Read`;
  - **`ENTER ... USING A`**, A one data item, also subscripted or reference-modified: "the compiler generates code to pass the address of the data item's storage space to the called routine" (HPE COBOL Manual for TNS/E and TNS/X, p. 342), so the routine can fill it. Whether it is by reference or by value the routine decides, which the program does not show. `(A)`, `- A` and `N + 1` are expressions and `Read`, as is an expression in the arguments of PERFORM. The grammar has `arithmeticExpression` for all of them, so this arm stands before `VALUES` and asks `ALONE`: the expression has one node below it, an `identifierAtom`. The name is not in a subscript, a reference modifier or a function (DFL-1103). **An argument of a function is read**, also where the function alone is the argument of ENTER or of PERFORM: `ENTER C "f" USING FUNCTION UPPER-CASE(A)` and `PERFORM Q-S (FUNCTION UPPER-CASE(A))` pass the value of the function, not A. That is the general rule, and `ALONE` does not take it away; of FUNCTION LENGTH(A) it is the length (DFL-1107, DFL-1108);
  - the item which ALLOCATE names, as it gets an address. `ALLOCATE N CHARACTERS` and INITIALIZED TO are `Read`, RETURNING is `Write`;
  - names of a prototype; what USE FOR DEBUGGING watches.

#### Which arms ask for a word

RDS-031 asks `by_place` for each place of the walk:

- with the shortest words which lead there, and then once more for each phrase which can stand earlier. That phrase is put whole, in its own order, in front of the shortest words, one phrase at a time: S of RECEIVE is asked with `RECEIVE FROM THREAD STATUS IN`, and with `BEFORE TIME` in front of that. All words at once would hide a fault, as an arm which takes the last of PROGRAM and PROCEDURE sees only one of them, and ADDRESS OF has to stay together. A phrase is what stands between two operands, also in the rules around, and phrases in any order count as earlier for each other;
- on each way: two ways with the same name and facts have one answer.

With the arms which ask a word anywhere before the name, the first names RECEIVE, WAIT, INVOKE, WRITE and REWRITE (KEY), SET (SIZE) and FREE (after ADDRESS OF), the second CALL PROGRAM with ADDRESS OF, and WRITE and REWRITE again. With the arms below neither names any. What neither can see is a fact of the whole statement (TO, UP and DOWN of SET) and the second name of a list (FREE ADDRESS OF LB P1): the lines of `forms.tsv` for DFL-1104 have them.

The walk keeps the earlier phrases of each state as a set, with a number for each phrase: compared as texts it took 110 seconds, without them 12 to 23.

| Arm | Verdict |
| --- | --- |
| RECEIVE: BEFORE | **wrong**, the phrases come in any order. `phrase` has BEFORE: `Read` (ACUCOBOL-GT Reference Manual 8.1.3, p. 6-307). THREAD, SIZE, STATUS, the message and the thread behind FROM: `None` (DFL-1101) |
| WAIT: STATUS, RETURNING | **wrong**, as RECEIVE. `phrase` has STATUS or RETURNING: `Write`, one answer for both formats (HRLHLHPDFC0D; ACUCOBOL-GT, p. 6-384, rule 7). BEFORE, THREAD and SIZE: `None` (DFL-1102). `keeps_value` asks `phrase` for RETURNING |
| INVOKE: NAMED | **wrong**, it stands before each later phrase. `phrase` has NAMED and `number` is 1: `None` |
| WRITE, REWRITE: KEY | **wrong**, it stands before the phrases of ILE. The arm asks no word, but the part: `qualifiedDataName` or `dataName`, which only KEY has. FORMAT, STARTING, ROLLING, TERMINAL, INDICATORS and NULL-KEY-MAP stay `None` |
| SET: SIZE, here and in `Finder` (`is_set_size`) | **wrong**, SET has several targets. `phrase` has SIZE and `number` is 1: `Update`, and `Finder` asks the same place; N in `SET SIZE OF L N TO 3` is `Write`, and `Update` with UP and DOWN BY (DFL-1104) |
| SET: `TO`, `UP`, `DOWN` as facts of the whole statement | **wrong** for the groups of RM/COBOL: the first of them behind the name (DFL-1104) |
| FREE: ADDRESS OF | **wrong** for the names after it. `phrase` has ADDRESS and `number` is 1: `Any`; else `Update` (DFL-1104) |
| ADDRESS OF: the last of PROGRAM, PROCEDURE, FUNCTION | **wrong**, `CALL PROGRAM "S" USING ADDRESS OF A` has PROGRAM before. Only the fact `PROGRAM_ADDRESS`, of the node `addressOf` itself (DFL-1104) |
| JSON PARSE: SUPPRESS, the last word of all | right: the other phrases have words of their own, or a rule of their own, after it in any order; X and Y of `SUPPRESS X Y` both have it |
| MOVE CONVERSION: TO; ACCEPT: FROM; STRING: POINTER, INTO; UNSTRING: TALLYING, POINTER, INTO; SEARCH: VARYING; SEND: RECEIVING; TRANSFORM: FROM; XML and JSON GENERATE: NAMESPACE, COUNT, FROM; JSON PARSE: INTO; ALLOCATE: RETURNING, TO | right: the grammar has one order, and the arm asks for the last phrase first |
| INVOKE: the last of GIVING, RETURNING, VALUE, CONTENT, REFERENCE, USING; START of a thread: the last of RETURNING, IDENTIFIED, STATUS | right: the last word of these is that of the phrase, or of the list which goes on |
| EXEC DLI: KEYFEEDBACK, FEEDBACKLEN, SEGLENGTH, LENGTH, KEYS | right: each option is a node of its own |
| `role`: RANDOM, DYNAMIC, NEXT and the like | right: it asks the access mode of the file and the whole READ, not a name |

**NAMED of INVOKE (Hitachi) is not in the tree.** NAMED is a word of the grammar only behind the phrases of USING, and the identifier after USING takes it before: in `INVOKE OB "m" USING BY CONTENT A NAMED B` the tree has an item NAMED, which `check` says is not defined, and B as one more argument in the phrase of A: `r:B` after BY CONTENT and BY VALUE, by reference `any` by `by_place` and `update` in the graph, as each such argument. The statement has no `form` (DFL-1105). The place of the grammar is on the open list, and no program reaches it.

#### An item behind FROM and UPON

**`ACCEPT A FROM B` and `DISPLAY A UPON B`, B an item, have one answer: `Read`** (DFL-1110, 1111). It is an arm for `mnemonicName` in ACCEPT and DISPLAY.

- UPON has an item in ACUCOBOL-GT: `UPON new-window`, "a USAGE HANDLE or PIC X(10) data item that contains a valid floating window handle" (Reference Manual 8.1.3, pp. 6-56, 6-137, 6-139). With no use the graph would lack this read.
- FROM has none in any page which was read: a mnemonic name or a function name (HRLHLHPDF801; ACUCOBOL-GT, p. 6-69; RM/COBOL Language Reference 12, p. 251). There the answer is ours: that of UPON, since a value is all which such a name can give. `cobaltite run` refuses both statements: `not supported: ACCEPT A FROM B`, `not supported: UPON B`.
- Today they are `write` and `any`. So `check` says "B is given a value, but it is never used" of ACCEPT A FROM B, which is false.
- A mnemonic name of SPECIAL-NAMES or a device, as CONSOLE, has no use, as today.

#### Other places without a page, and dialects

- ACCEPT ... FROM WINDOW (Hitachi) and the SET forms of Hitachi (`SET FIELD A TO ATTRIBUTE`, `SET A TO B WITH C`) have `Any` today by an arm without a page or a reason: no arm now, so they are open (`any` and `form`) (DFL-1113).
- PIC ... DEPENDING ON N (GnuCOBOL) and LOCALE SIZE IS N (GnuCOBOL, ILE, Hitachi, ISO 2002 and later) in ACCEPT and DISPLAY are names inside a picture clause. `resolve.rs` skips `pictureClause`, so no statement has a `USES` of them today, although the arm of `acceptScreenFormat` would give `Read`. They are open: `resolve.rs` stops skipping a `pictureClause` of a procedure statement (it still skips the picture clauses of the DATA DIVISION), so the name is resolved and `uses.rs` asks `access` for it, which is `None` (open); the graph has `any` for the name and the statement `form`; `check` tells an undefined name there as elsewhere.
- **`by_place` knows no dialect.** The grammar lets a phrase through only where a dialect has it, so an answer for a phrase is one for these dialects. Where two of them differ it is the union, so that no use is missing: CURSOR of ACCEPT and the name after ON EXCEPTION, which cobc 3.2 calls not implemented. What a rule or setting tells stays in `Finder`, as GIVING of CALL in RM/COBOL and RETURNING of Micro Focus. Known limits names the two.
- `any.tsv` has no line left; `reads.rs` goes on asking it (RDS-005).

### What has an answer today

Counted by a model of the grammar with the arms of today; the test counts anew with the real `by_place` (RDS-025), and its numbers go in here. A place in a rule which several statements share, as `retryPhrase`, is counted for each statement, as each can have an answer of its own.

| | For each statement |
| --- | --- |
| places in the grammar, from the statements down (547), by the statement which has them, without words and names of files | 608 |
| with an answer today, and right | 336 |
| with a use or `any` today which changes to another answer | 11 |
| with a use today, or an arm, and open then | 33 |
| an `any` which is meant | 26 |
| no use, with a reason; nine of them had a use or `any` today where the name is one of an item | 25 |
| without an answer | 177 |
| **of all these, shown by nothing**: neither by the 311 statements nor by a program of the tests | 264 |
| right; which changes; open then; meant; no use; without an answer | 114; 4; 14; 3; 0; 129 |

The model counted 15 more as right. Their pages do not draw the phrase, so they are open, and are in the 33:

- `DISPLAY`: `CURSOR`, `PROMPT CHARACTER`, `PROMPT IS`, `BEFORE TIME`, `TIME-OUT` with a name and with a number, `FIRST FIELD`;
- `START`: `STARTING`, `TERMINAL`, and `ROLLING` with its three names (`LINES`, `THROUGH`, `DOWN`);
- the name after `ON EXCEPTION` behind the `FROM` forms of `ACCEPT` (command line, mnemonic name, others).

- The other 76 of the 271 places which nothing shows are none of their own: words and names of files, screens, reports and types, a name within the name around it, and the statements which are left out.
- **Each of the 351 which the model counted as right was given to `analyze` and `check` in a statement**, and has a page or a picture with the phrase (290), a general rule (38) or "ours" (23) ([table](#where-the-answers-of-today-come-from)). The line of `forms.tsv` which shows it names it; RDS-030 fails for one without. "A general rule" is a reason only for an expression, a condition, a subject or object of EVALUATE and a length; the address rows have a page or "ours" (see the table below).
- **These answers of today change**, as the page says otherwise or the answer was one of an arm with `_`:

  | Statement | Today | Then | Page |
  | --- | --- | --- | --- |
  | SET LENGTH OF L TO, UP BY, DOWN BY | `read` | `update` | djy1776928851455 (VC 12.0 en); IBM SC27-8713-03, p. 446 |
  | SET SIZE OF L TO, L with DYNAMIC LENGTH, PREFIXED or DELIMITED | `write` | `update`, as with UP BY and DOWN BY today. An array of managed COBOL stays `write` | djy1776928851455 (VC 12.0 en) |
  | ACCEPT ... ON EXCEPTION M of an ACCEPT from the screen: RM/COBOL, ACUCOBOL-GT; GnuCOBOL has the phrase too | `read` | `write` | RM/COBOL Language Reference 12, p. 262; ACUCOBOL-GT Reference Manual 8.1.3, pp. 6-67, 6-77: "key-dest" |
  | ACCEPT ... CURSOR M | `read` | read and written. DISPLAY ... CURSOR is open, as no page has the phrase there | RM/COBOL Language Reference 12, p. 261: "is also returned to the program in identifier-5"; ACUCOBOL-GT Reference Manual 8.1.3, p. 6-75 |
  | JSON PARSE ... SUPPRESS X | `write` | no use | SC27-8713-03, p. 389; 5REaL_eZtlBY1RU2381z3w (VC 12.0 en) |
  | ACCEPT A FROM B, B an item | `write`, and `check` says that B is given a value | `read` | ours, as UPON ([above](#an-item-behind-from-and-upon)) |
  | DISPLAY A UPON B, B an item | `any` | `read` | ACUCOBOL-GT Reference Manual 8.1.3, pp. 6-56, 6-137, 6-139 |
  | ENTER "f" OF B USING A, B an item | `write` | no use | HPE COBOL Manual for TNS/E and TNS/X, p. 340: "file-mnemonic" of SPECIAL-NAMES |
  | CALL ... BY VALUE LENGTH OF (A), with the parentheses | `read` | `length`, as LENGTH OF A today: `measures` gets `lengthOfLiteral` | general rule: its length |
  | PERFORM Q-S (N + 1), PERFORM Q-S (FUNCTION UPPER-CASE(A)): a name in an expression or a function in the arguments of a section | `any` | `read`; an item alone stays `any` | general rule: an expression and an argument of a function are values (DFL-1108) |
  | ENTER ... USING FUNCTION UPPER-CASE(A) | `any` for A | `read` | general rule: an argument of a function is a value (DFL-1107) |
  | RECEIVE ... BEFORE TIME N; WAIT ... STATUS N (ACUCOBOL-GT) | `any` | `read`; `write` | ACUCOBOL-GT Reference Manual 8.1.3, pp. 6-307, 6-384 |
  | START ... INDICATORS (ILE); a name after ON EXCEPTION of INVOKE and of START of a thread; ACCEPT ... FROM WINDOW (Hitachi); SET FIELD and SET ... WITH (Hitachi) | `read`; that of the phrase before it; `any`; `any` | open: `any` and `form` | no page tells it, as below; no page read (DFL-1113) |
  | REPLY A (Hitachi) | `any` | open: `any` and `form` | no arm yet (DFL-1106, Known limits) |
  | PIC ... DEPENDING ON N (GnuCOBOL) and LOCALE SIZE IS N (GnuCOBOL, ILE, Hitachi, ISO 2002 and later) in ACCEPT and DISPLAY | no `USES`: the name is not looked up; an arm would say `Read` | open: `any` and `form`; the name is looked up (Other places without a page) | no page read |

  ENTER ... USING A does not change but for the argument of a function, which is no place of its own and not in the counts: `any` for an item and `read` for an expression, today and then (DFL-1103).

  So a MOVE before SET SIZE and SET LENGTH reaches the SET, and the SET the read behind it, as with ADD; and the remarks of `check` change ([the guide](#what-the-guide-gets)).
- **INDICATORS of START is open, as in READ and WRITE** (DFL-1113). WRITE names with it "which indicators are to be used when a data record is written", READ "which indicators are to be read when a data record is read" (ILE COBOL Reference 6.1, pp. 519, 439); START has no such phrase (pp. 479 to 483), so nobody can say which of the two it is. The name after ON EXCEPTION has no answer in CALL and the other statements either.
- Of the 129 without an answer the arms below close 22: 10 of RETRY with a constant, both pointers of WAIT, three of CHAIN by value, ENCODING of JSON in two statements, a constant after POSITIONING and TO LINE and a name after PLAIN-TEXT in WRITE, KEY IS of REWRITE, and BEFORE TIME of RECEIVE. The other 107 are open, most of them of ACUCOBOL-GT, ILE, Hitachi and managed COBOL: 13 of PERFORM through collections and threads, 17 of SET, and the format of a screen file in READ, WRITE and REWRITE of ILE. With the 33 which are open then, and those which a statement shows and nobody has answered, as VALIDATE and SERVICE RELOAD, there are about 162.
- With places named as in [the test](#the-test-over-the-grammar), the walk has 726: 561 with an answer, of which 164 are in `unshown.tsv`, and 165 open. No place is both. Punctuation is no operand in the walk, as it is none in a tree.
- So no use, no `REACHES` and no remark of `check` which is right today is lost (DFL-1050).
- **What is new in telling the data flow stops no program.** The refusals of a write to an item with CONSTANT ask the writes they asked before and no new one ([data-descriptions.md](data-descriptions.md), DFL-1053, DFL-1080, DFL-1116). A new write has a role of its own (`Use::told_only`), which graph, lint and `check` read and no refusal does:
  - explicit: `SET LENGTH OF L` (TO, UP BY, DOWN BY), `ACCEPT ... ON EXCEPTION M` and `CURSOR M`, the items of WAIT, OPEN of a synchronization item, CATCH, CREATE, RESET, MOVE CONVERSION;
  - implicit: the length of RECORD VARYING and the relative key which SORT and MERGE write;
  - whether a page asks a refusal for such a write is open. Not yet.
  - A refusal which is lost: `ACCEPT A FROM B` (B `Write` -> `Read`), `ENTER "f" OF B` (B `Write` -> no use), `JSON PARSE ... SUPPRESS X` (X `Write` -> no use; the write of the group G does not count X, which SUPPRESS excludes from assignment, so neither X nor G is refused for X, `forbidden.rs` skips an item named in SUPPRESS of that statement), and `START` of a thread or `INVOKE` with a name after ON EXCEPTION (now open);
  - `SET SIZE OF L TO` is refused as before.

### `form`

`forms_unknown` of `data.rs` gives a statement the reason `form`, once:

1. for each name in it, up to the next statement in it, for which `by_place` has no answer;
2. for text which the grammar skipped: a node `unknown` in it with a word or a number. `MOVE A TO B 5 C` has no `USES` of C (RDS-023). `check` says "not understood" only for some of these;
3. for WRITE FILE and REWRITE FILE, whose record is not found by the name of the file, where the dialect has the phrase (GnuCOBOL among them).

Not inside of EXEC SQL, CICS and HTML: `embedded.rs`, `cics_options.tsv` and `sql.rs` have reasons of their own. `check` and `lint` go on taking `Any` as a use and as a value, and say nothing of `form`.

`forms_unknown` walks `Program::references` once: each reference is grouped under its nearest enclosing `statement` wrapper, with the embedded and not-a-place rules decided in the same walk, and each step looks its answer up by that wrapper's pointer. The work is linear in the references, not statements × references: `analyze` of a 45,505-line program with 15,000 statements and about 46,000 references takes 22.3 s, against 21.8 s before `form` existed (debug build, same machine).

**`form` is a new word of `unknown`, so the format of the graph rises with it**: a graph of an older format which does not tell it would look complete. It is 29: format 28, which has the `PASSES` of RETURNING, does not tell `form`. `FORMAT`, the guide in three languages (title, list of `unknown`, table of older graphs), `units.md` and the test of a refused base have the same number (RDS-027).

**It is no noise.** Of the 15,595 statements in the 1,590 programs of `tests/compile`, `tests/flow/programs` and `tests/graph/cases`, 278 outside of EXEC SQL have a place which the first 311 statements of `forms.tsv` do not show: 61 INVOKE, 35 SET, 34 EXEC DLI, 31 PERFORM, 17 GOBACK, 15 WRITE, 14 ACCEPT, 11 JSON PARSE and 60 others, at about 60 different places. These places get lines too, and all of them have an answer today or by the table below. So no program of the tests has `form`, but those which are about it (RDS-021), and none outside of EXEC SQL has skipped text.

### The test over the grammar

`forms.rs` in `crates/cobaltite-semantics/tests` works on the model, without lowering.

| File in the folder `forms` | Columns |
| --- | --- |
| `forms.tsv` | dialect with options, items of its own, statement, uses expected (as in `expected.tsv` of the graph cases) and the word `form` where the statement has it, page or `ours:`, places where the key alone does not tell |
| `open-places.tsv` | statement, rules, phrase and number, dialects |
| `unshown.tsv` | statement, rules, phrase and number of an answered place which no line of `forms.tsv` shows |
| `answers.tsv` | statement, rules, phrase and number, facts (with `AS` where the word behind the name is AS), the one answer of `by_place`: written by the test with `COBALTITE_WRITE_FORMS_ANSWERS=1` |
| `names.tsv` | each rule whose body is `justAName`: `item`, or why it is none (a file, an index of a class, a word) |

**A place of the grammar is one `Ref` to a kind of name** in the `Expr` of a rule: `identifier`, `identifier_format2`, `qualifiedDataName`, `dataName`, `integer`, `operand`, `arithmeticExpression`, `condition`, or a rule which `names.tsv` has as an item. So each operand which is added is one more, whatever its words are. There are 547, from the statements down; the statements of `compiler...`, `databaseStatement`, `declareStatement`, `identifiedByStatement`, `selectStatement` and `specialNameStatement`, and the grammars SQL and CICS are left out.

- *The walk*: `cobaltite_kg::parse_grammar` reads `Cobol.kg` to a `GrammarDef`. It starts at the alternatives of `statement` and goes through `Expr` with a match without `_`. A private or hiding rule and a `Helper` are part of the rule around them; a public rule, `Tagged`, `As` and `Tree` begin a new one. A tag reaches to the end of its alternative. A repetition is walked until nothing new comes. `Not`, `At` and `SkipTo` are not walked: what `SkipTo` takes is the node `unknown`.
- *Its keys*: on the way it carries what `Place` has, with the last two words since the operand before. That is what a tree and the grammar are compared by: `unstringStatement TALLYING IN 1 identifier`. One `Ref` has several where words are optional.
- *Its name in the files and the tests*: the rules from the statement down, which end with the kind; then the phrase and the number, as `receiveStatement/identifier` and `STATUS IN 1`. Of the phrases which optional words make, it is the longest, of equal ones the last in the alphabet, with the smallest number; `~2` is the second place which reads the same. A place is told apart by the `Ref` on each step of the way, not by the rules alone: SIZE and BEFORE of RECEIVE both lead to `receiveStatement/numeric/integer`. Two ways with the same rules and the same keys are one place, as `Place` cannot tell them apart either.
- *Phrases in any order* (`![...]`): each is walked after none and after all others. *A fact which each alternative behind the name has* is not left out: a target of SET is asked with TO, UP or DOWN, never without.
- All words of a rule would be a key of its own for each choice of optional phrases, more than 26,000. The number of the `Ref` closes the kind without them.

**The checks:**

1. Each line of `forms.tsv` is parsed without an error in a program with the items which it needs. Its uses are those of the line, exactly, and it has `form` if the line says so, and only then. A use belongs to the statement in which its name stands, not to the step of the flow: BY of PERFORM VARYING is read in a step of its own.
2. A line shows a place if a name of its tree has a key of that `Ref` alone. Where two have the key, as the two branches of COMPUTE, the line names the one which it is for.
3. The walk goes **from each statement down to each name**, and keeps the rules on the way: `rules` of `Place` is that way, since the same `Ref` has another answer in another statement (`timeLimit` is read in START, and nobody has decided it in READ). It goes into no rule twice, and ends at what the general rules answer. For each way, 718 in the model, and each key it makes a `Place` with the shortest words which lead there, once with and once without each of the `facts` which the alternative of the grammar can have, and asks `by_place`:
   - an answer: a line shows this `Ref` in this statement, or it is in `unshown.tsv` (4). For a phrase which one rule has for several statements, one line for each statement, or one line which names the others in its last column; these are asked by `by_place` and compared with the answer of the line;
   - none: the place has to be in `open-places.tsv`, and in no other case. A place has one answer for the same facts, or none for all of them.
4. So the list and what the graph tells cannot differ, and **what is open is told by `form` in each program which has it**.
   - A place with an answer which no line shows is in `unshown.tsv`. The test fails for one which is not listed, for a line which is shown, gone or open, for a place in both lists, and when the number of lines is another than `UNSHOWN_LINES` in the test, 164. So a new place needs a statement: a line more fails, and the number only goes down.
   - Ordinary forms have a statement and are not in the list: CALL BY CONTENT and BY REFERENCE, SET TO an item, an expression and an address, PERFORM VARYING FROM, BY and AFTER with an item and with an expression, RETRY in each statement, ENCODING of JSON, INSPECT with BEFORE and AFTER, UPON with an item. 
     | What is left | Places |
     | --- | --- |
     | `integer`: only a constant can stand there | 46 |
     | names of sections and paragraphs, which have no use | 14 |
     | ACCEPT 12 and DISPLAY 4 (positions, colours, SCROLL, ON EXCEPTION); INVOKE 23 (pointers, sub-arrays and AWAIT of managed code); CALL 12 (ADDRESS OF PROGRAM and PROCEDURE, LENGTH OF); EVALUATE 10 (ALSO, a class, ADDRESS OF); SET 10 (pointers and sub-arrays of managed code); INSPECT 5 (OR); INITIALIZE 3 (ADDRESS OF); USE 3; CHAIN, EXEC DLI, JSON GENERATE, JSON PARSE, PERFORM and SEND 2 each; one each of ALLOCATE, COMPUTE, DIVIDE, EXIT, FREE, READ, RECEIVE, UNSTRING, WAIT and WRITE | 104 |

     Some are a second alternative of the grammar for a form which has a statement: `DISPLAY A UPON B` is shown at `uponClause/mnemonicName/identifier`, and `displayStatement/mnemonicName/identifier` is left; so are the `identifier` of EVALUATE, of REMAINDER, of TALLYING and of `eventPointer`.
5. Each key of a tree is one of the walk, so the two ways to make it cannot drift apart. Names inside of a condition, an expression or an operand belong to that one.
   - The answer for a name of a tree of `forms.tsv` is exactly the answer of the walk for the same phrase and number. The facts of the tree are among those of the way; a name whose facts are not the same as those of any way is named in `facts-differ.tsv`, and a new one fails.
   - **The walk is not checked only against its own lists** (RDS-032): each statement and each name of the trees of the programs of the tests is in it. It reads the `.cbl` and `.cob` files of the command and of four crates, not the programs inside case files and Rust sources, each in fixed and in free form, with the parser without a dialect and with MF, IBM, GC, ACU, RM, FUJITSU, HITACHI, TANDEM, ILE and ISO:2002.
   - For this the walk reads the words of a rule without a node of its own also where the rule has no name (ROUNDED, METHOD).
   - Of a `managedExpression` which a statement itself has, the walk takes the names which are its own and not those of the forms of managed code inside it (AWAIT, RUN, METHOD, the arguments and indexes): these are walked without end, and each has the one arm of arguments and indexes, which always answers, so none of them can be a place without an answer.
   - A name inside a literal (`MOVE LENGTH OF A TO N`), or behind LENGTH OF inside a `name` or an `integer`, is no place of the walk: it is measured wherever it stands, which RDS-013 and RDS-032 ask of each such name. RDS-032 asks too that each name below a `name` or an `integer` is looked up.
6. A line of the list or a place in `forms.tsv` which the grammar no longer has fails.

| Change | What fails | Tried in a model of the grammar |
| --- | --- | --- |
| `RETRY FOR id id SECONDS` | one place more, `retryPhrase FOR 2 identifier`, without line and answer | 548 places |
| `UNSTRING ... [LEFTOVER IN id]` | one more, `unstringStatement LEFTOVER IN 1 identifier` | 548 |
| `UNSTRING ... [LEFTOVER id]` | one more, `unstringStatement LEFTOVER 1 identifier` | 548 |
| the lines with UNSTRING TALLYING IN taken out | that place, with OR, COUNT, POINTER and DELIMITER, as the same lines show them | these five |
| the arm of TALLYING gives `Read` instead of `Update` | check 1, in each of these lines: `u:` expected, `r:` found | |

The first `forms.tsv` has the 311 statements tried for the study, lines for the 60 places of the programs of the tests, for the 122 with an answer which nothing shows and for the 22 above. One statement can show several: that of DFL-1050 has nine. A place leaves the list of open ones with an arm and a line; `tools/dev/precheck.sh` refuses a list which grew, as for `design/open-forms`.

**The order of the work**, so that nothing is lost on the way:

1. `place` and `by_place` with the arms as they are, `_` included, the conditions on the statement as `facts`. The graphs of all programs of the tests stay the same, byte for byte.
2. The walk. It writes what this `by_place` answers for each way to `answers.tsv` in the folder `forms`: statement, place, facts, access or `-`. **This file is made by the real code before any arm changes**, and is committed with step 1. It is the list of the lines to write. A copy of the arms in another language is no source for it: one which left out two conditions of `decided` counted eight places as answered which are not.
3. The lines, each with its page or the general rule. One which is red shows a wrong answer of today: that arm is corrected, and the row says so.
4. The `_` go. The test compares `by_place` with `answers.tsv` for each way: the same answer, but for the lines which the test names with their row (the table above). A place which had an answer and has none fails, but for the 33 places which are open then: the eighteen of the table are named one by one in the test, with the reason, and the 15 named under the counts are lines of `open-places.tsv`.
5. The new arms, `form`, and `open-places.tsv`, which is what the walk finds without an answer. `answers.tsv` stays, with the new answers: a later change of an arm shows in it.

### The arms which are new

| Statement | Place | Access | Row |
| --- | --- | --- | --- |
| OPEN, READ, WRITE, REWRITE, DELETE | `retryPhrase` | `Read` | DFL-1012 |
| CHAIN | USING, by reference, by content and by value: "moves the value" | `Read` | DFL-1013 |
| ON | the three numbers | `Read` | DFL-1013 |
| WAIT | the pointer | `Read` | DFL-1014 |
| WAIT | RETURNING | `Write`, which may keep: only a success gives the value | DFL-1014 |
| WAIT | STATUS | `Write`: zero after a success, else a return code | DFL-1014, 1052 |
| OPEN of a synchronization item | the item | `Write` | DFL-1016 |
| TRY | CATCH | `Write`, which may keep | DFL-1017 |
| RAISE, SYNC | the object | `Read` | DFL-1017 |
| CREATE; RESET | the collection | `Write`; `Update` | DFL-1018 |
| WRITE; REWRITE | KEY IS, in WRITE with PROCESSING-INSTRUCTION and PLAIN-TEXT too | `Read` | DFL-1019 |
| WRITE | a constant after POSITIONING and TO LINE | `Read`, as the item there today | RDS-025 |
| JSON GENERATE, JSON PARSE | ENCODING | `Read` | DFL-1024 |
| RECEIVE (ACUCOBOL-GT) | BEFORE TIME: "the specified (timeout) number of hundredths of seconds" (Reference Manual 8.1.3, p. 6-307) | `Read` | DFL-1054 |
| SET LENGTH OF, SET SIZE OF | the item, for SIZE by `Finder` if its length can change; what is after TO and BY | `Update`; `Read` | DFL-1020 |
| XML GENERATE, XML PARSE | ENCODING | `Read` | DFL-1024 |
| ACCEPT | ON EXCEPTION | `Write` | DFL-1027 |
| ACCEPT | CURSOR | `ReadWrite` | DFL-1064 |
| ACCEPT; DISPLAY | a mnemonic name which is one of an item: FROM; UPON | `Read` | DFL-1110, 1111 |
| ENTER | a mnemonic name behind OF | no use | DFL-1112 |
| CALL | BY VALUE LENGTH OF ( ) | `Length`, by `measures` | DFL-1114 |
| SERVICE RELOAD, DISPLAY MESSAGE BOX, SORT of a table with USING | | none: `any` and `form` | DFL-1025 |

- RETURNING of WAIT and CATCH may keep: only a success, or an exception, gives the value. So an earlier write still reaches a read behind them. STATUS gets a value whichever way the statement ends, so it ends the earlier write: `always_stores` has WAIT for this item alone (DFL-1052).
- SET LENGTH stands before `measures`, which has `Length` for every name after LENGTH OF. The item is the one directly in `setTarget`.

### Where the answers of today come from

| Places | Page. "Picture" is a format whose words the page has only there |
| --- | --- |
| subject, objects and expressions in EVALUATE, PERFORM BY, CALL, ENTER, INVOKE, GOBACK; positions which are an expression | general rule: a value |
| LENGTH OF in CALL and INVOKE | general rule: the length. WITH LENGTH of START is an expression, so a value (ISO/IEC FCD 1989:20xx, p. 575) |
| ADDRESS OF an item in CALL, CHAIN, EXIT, GOBACK, INVOKE, SET and STOP; ADDRESS IN of RM/COBOL | HRLHLHCLANU045F011 (ADDRESS of identifier-1); the pages of the statements: HRLHLHPDF804, 907, 908, 90D, C03, C06 (ADDRESS OF phrase or clause); RM/COBOL Language Reference 12, pp. 405, 408 (ADDRESS [IN|OFF] identifier-5). ADDRESS OF PROGRAM of GC/MF is `Read` by picture HRLHLHCLAN36IMG and HRLHLHCLANU045F012; ADDRESS OF PROCEDURE or FUNCTION of GC/ISO is `Any` by our rule (no page read) |
| ACCEPT: the target; AT, LINE and COLUMN; SIZE, CONTROL, TIME-OUT; PROMPT; colours | pictures HRLHLHPDF801IMG, 802IMG, 804IMG, 805IMG and HRLHLHPDF801; HRLHLHPDF50N, 50S, 509, 503, 50B (ED 2.1 en) |
| ACCEPT: COLOR, SCROLL, BEFORE TIME, FROM STANDARD OBJECT | ACUCOBOL-GT Reference Manual 8.1.3, pp. 6-65 and 6-25; 6-52; 6-77; 6-68, 6-92 |
| ACCEPT: CONTROL; SIZE; BEFORE TIME and UNIT | RM/COBOL Language Reference 12, pp. 258; 267; 268 |
| ACCEPT: FROM ENVIRONMENT; PROMPT with an item in NetCOBOL; the position in parentheses | picture GUID-8DFE6307 (ED 11.0 ja); NetCOBOL Language Reference V12.2, p. 492; HRLHLHDMSO01U908 (ED 2.1 en) |
| DISPLAY: AT, LINE and COLUMN, SIZE, CONTROL; colours, COLOR, SCROLL; UNIT | HRLHLHPDF80D and pictures HRLHLHPDF820IMG, 822IMG (ED 2.1 en); ACUCOBOL-GT, pp. 6-137 to 6-139; RM/COBOL, p. 310 |
| DISPLAY WINDOW; CLOSE WINDOW | BKUIUIWNSYS003F003 with picture BKUIUIWNSY01IMG; BKUIUIWNSYS003F002 (VC 11.0 ja) |
| SEND TO THREAD; STOP THREAD | ACUCOBOL-GT, pp. 6-325; 6-354, 6-355 |
| KEY of ENABLE and DISABLE; SEND, RECEIVE, ACCEPT MESSAGE COUNT | Micro Focus COBOL Language Reference - Additional Topics (HP-UX and MPE/iX 5.0), additional-topics-13; RM/COBOL, pp. 300, 320 |
| CANCEL MESSAGE; WITH of DISABLE and ENABLE; BEFORE RECEIVING and PAGE CONTROL of SEND | pictures in 3021-3-605-60 (Hitachi), pp. 286; 143, 144; 145 |
| INSPECT; TRAILING | pictures HRLHLHPDF917IMG, 918IMG, 920IMG; the rules of HRLHLHPDF90C (ED 2.1 en) |
| INVOKE; CALL; CHAIN; STOP RUN; START of a thread and SIZE of START | pictures HRLHLHPDF922IMG; SOLARHRLHLHPDF810IMG; 812IMG; C20IMG; C45IMG, C18IMG (ED 2.1 en) |
| STOP RUN and STOP with an item; WITH NORMAL STATUS | RM/COBOL, p. 424; ISO/IEC FCD 1989:20xx (2010), 14.9.38, p. 579 |
| ADD to DIVIDE, COMPUTE, MOVE, INITIALIZE, STRING, UNSTRING, TRANSFORM, SEARCH, SORT, MERGE, READ, WRITE, REWRITE, RELEASE, RETURN, PERFORM, GO TO, EXIT, GOBACK, EXAMINE | the picture of the statement in its page (ED 2.1 en) |
| SET TO; UP BY and DOWN BY; CONTENT OF | pictures HRLHLHPDFC10IMG, C12IMG; C11IMG, C13IMG; GUID-924AD690 (ED 2.1 en) |
| JSON GENERATE; JSON PARSE; XML GENERATE; XML PARSE; ALLOCATE; FREE | SC27-8713-03, pp. 370, 374, 378; 383, 384, 386, 389, 390; 479, 482; 489; 313, 315; 345 |
| RAISING of EXIT and GOBACK | ISO/IEC FCD 1989:20xx (2010), 14.9.13, 14.9.17, pp. 481, 489 |
| the second key of READ; more keys and FIRST in START; FIRST RECORD; KEY IS FIRST, WHILE | NetCOBOL Language Reference V12.2, pp. 338; 363, 364; 503; RM/COBOL, pp. 416, 417, 420 |
| START of ILE: FORMAT, NULL-KEY-MAP | ILE COBOL Reference 6.1, p. 481 |
| START and ENTER of NonStop: TIME LIMIT, AFTER POSITION, GIVING; KEY of READ REVERSED | HPE COBOL Manual for TNS/E and TNS/X, pp. 478, 477 and 485, 341; 429 |
| POSITIONING and ADVANCING of WRITE; TO LINE; KEY of a dictionary in WRITE and REWRITE; INDEX of a key in START | pictures HRLHLHPDFC32IMG, C31IMG (ED 2.1 en); RM/COBOL, p. 436; pictures GUID-C13D0E12, GUID-7FC564F6 (ED 11.0 ja); HRLHLHXMLS12IMG (ED 2.1 en) |
| WHERE and SEGLENGTH of EXEC DLI | SC18-9698-01, p. 305 |
| STARTING, ROLLING and TERMINAL in START of ILE; CURSOR, PROMPT, BEFORE TIME and TIME-OUT in DISPLAY; FIRST FIELD in DISPLAY of Hitachi; a name after ON EXCEPTION behind the FROM forms of ACCEPT | the page of the statement does not draw the phrase: open, `any` and `form` |
| ACCEPT FROM LINES and COLUMNS | measured with cobc 3.2: N gets the lines of the terminal (LINES=33 gives 0033), FROM COLUMNS the columns |
| NOT of a boolean expression | NetCOBOL Language Reference V12.2, p. 242: the identifiers of a boolean expression are its operands |
| what stands behind a parameter of a copybook which is not replaced | no page: open, `any` and `form` |

### What the guide gets

`docs/using/unused-values.md` (en, zh, ja) has a line for each remark of `check` which changes. "Today" and "then" were run:

| Statement | Today | Then |
| --- | --- | --- |
| ACCEPT A FROM B, B an item | `B is given a value, but it is never used` (DAT001), which is false | nothing; `B is used, but never given a value` (DAT003) if nothing gives B one, but for GnuCOBOL, which has a first value |
| DISPLAY A UPON B, B an item, also a handle of ACUCOBOL-GT | nothing | DAT003 as for ACCEPT |
| ACCEPT ... ON EXCEPTION M of an ACCEPT from the screen | DAT003 for M if nothing gives it a value | nothing; DAT001 if M is not used after |
| DISPLAY ... CURSOR, PROMPT, BEFORE TIME, TIME-OUT or FIRST FIELD M; START ... STARTING, ROLLING or TERMINAL M; ON EXCEPTION M behind a FROM form of ACCEPT (ENVIRONMENT, ESCAPE KEY, STANDARD OBJECT) | DAT003 for M if nothing gives it a value | nothing (`any`) |
| SET N TO LENGTH OF A, A named by nothing else | `lint`: DAT010 for A | nothing: the name below `name` is looked up (DFL-1115) |
| WAIT ... RETURNING A STATUS N, A and N not read after (MF) | nothing from `check`; `lint`: DAT010 for a pointer nothing else names | DAT001 for A and for N; no DAT010 |
| JSON PARSE D INTO G SUPPRESS X OF G | DAT001 for X when the rest of G is used | nothing |
| DISPLAY or ACCEPT ... PIC ... DEPENDING ON N (GnuCOBOL) | the name is not looked up: no USES, so DAT001 for a MOVE to N; an undefined N is not told | any:N counts as a use and a value: DAT001 gone; check tells N is not defined if it is not described |
| DISPLAY or ACCEPT ... PIC ... LOCALE SIZE IS N (GnuCOBOL, ILE, Hitachi, ISO 2002 and later) | the same: the name is not looked up, DAT001 for a MOVE to N, an undefined N is not told; and DAT003 for a read of N elsewhere while N has no value (ILE, Hitachi, ISO 2002 and later; GnuCOBOL has no DAT003) | the same: any:N counts as a use and a value, DAT001 gone, check tells N is not defined if it is not described, and the DAT003 at a read of N elsewhere (as `DISPLAY N`) is gone |
| ENTER "f" OF B USING A, B an item | DAT001 for B if nothing else uses it (the write gives B a value) | nothing when nothing else gives or reads B; DAT003 if B is read and nothing gives it a value (not in GnuCOBOL). A MOVE before keeps its DAT001 if nothing reads B |
| EXHIBIT A UPON B; REPLY A UPON B (Hitachi); CALL "S" OF B (Tandem); GENERATE N; CALL N "S" or ENTRY N "E1" (a convention, no SPECIAL-NAMES entry): the name is one of an item | nothing (the graph has `any`, which counts as a use and a value) | DAT001 if the item is given a value and never read; DAT003 if it is read and never given a value (not in GnuCOBOL) |
| CALL ... BY VALUE LENGTH OF (A) | DAT003 for A if nothing gives it a value | nothing, as for LENGTH OF A |
| PERFORM Q-S (A N + 1) and PERFORM Q-S (FUNCTION UPPER-CASE(N)); ENTER ... USING FUNCTION UPPER-CASE(N) | nothing (`any`) | DAT003 for N if nothing gives it a value; A, an item alone, stays `any` |
| WAIT, RETRY, CATCH, CREATE, RESET, OPEN of a synchronization item, RECEIVE ... BEFORE TIME and the other new arms | nothing (open, `any`) | DAT001 for a new write which is not read, DAT003 for a new read which gets no value (DFL-1026) |
| START ... INDICATORS ARE B (ILE) | DAT003 for B if B gets no value | nothing (open: `any`) |
| INVOKE ... ON EXCEPTION N (Fujitsu, IBM) and START of a thread ... ON EXCEPTION N (MF) | without a phrase before it: DAT003 for N if N gets no value; with RETURNING or GIVING (INVOKE), or RETURNING, IDENTIFIED or STATUS (START), before it: DAT001 for N if N is not read after | nothing (open: `any`) |

No remark changes for ENTER ... USING A or USING N + 1: an item stays `any`, and an expression is read today too. No remark changes for REPLY A. No remark changes for ACCEPT ... CURSOR M: an M without a value has DAT003 today, and the item after POINTER of STRING, which is read and written too, has it as well. No remark changes for SET LENGTH OF and SET SIZE OF on an item with DYNAMIC LENGTH: `check` has no remark for such an item, its length not being known (their constant refusals are below).

`docs/using/data-descriptions.md` (en, zh, ja) has a line for each refusal of a CONSTANT item which changes:

| Statement | Today | Then |
| --- | --- | --- |
| ACCEPT A FROM B, B CONSTANT | refused (Write) | nothing (Read) |
| ENTER "f" OF B, B CONSTANT | refused (Write) | nothing (no use) |
| JSON PARSE D INTO G SUPPRESS X, X of a type with CONSTANT | refused for X, and for G (X in it would change) | nothing: SUPPRESS excludes X from assignment, so the write of G does not count X and `forbidden.rs` skips an item named in SUPPRESS of the statement |
| START of a thread ... ON EXCEPTION N (MF) and INVOKE ... ON EXCEPTION N (Fujitsu, IBM), N CONSTANT, with a write phrase before it (RETURNING or GIVING of INVOKE; RETURNING, IDENTIFIED or STATUS of START) | refused (Write) | nothing (open: `any`) |

No statement gets a new refusal.

The guide of the graph (`docs/ai/graph-export/README.md`, en, zh, ja) has the changed answers of [the table above](#what-has-an-answer-today) in its table of older graphs, and names:
- the six places which had `any` today and lose their `USES` `any` edge: CALL N "S" (a call convention), ENTRY N "E1" (a convention), CALL "S" OF B (a file mnemonic after OF, Tandem), EXHIBIT A UPON B, REPLY A UPON B (Hitachi, the name B), GENERATE N;
- ENTER "f" OF B, whose `write` is gone;
- ACCEPT A FROM B (`write` -> `read`), DISPLAY A UPON B with an item (`any` -> `read`), ACCEPT ... ON EXCEPTION M of an ACCEPT from the screen (`read` -> `write`), ACCEPT ... CURSOR M (`read` -> `update`), DISPLAY ... CURSOR, PROMPT, BEFORE TIME, TIME-OUT and FIRST FIELD and STARTING, ROLLING and TERMINAL of START (open), JSON PARSE ... SUPPRESS X (`write` -> none), SET LENGTH OF ... and SET SIZE OF ... TO (`read`/`write` -> `update`), CALL ... BY VALUE LENGTH OF (A) (`read` -> `length`);
- the places which become open: `form` in `unknown` (format 29), with `any` for the name (START ... INDICATORS, ON EXCEPTION of INVOKE and START, REPLY A, PIC ... DEPENDING ON and LOCALE SIZE, ACCEPT ... FROM WINDOW, SET FIELD and SET ... WITH of Hitachi);
- PERFORM Q-S (N + 1) and a function's argument in the arguments of PERFORM and ENTER (`any` -> `read`), RECEIVE ... BEFORE TIME N (`any` -> `read`), WAIT ... STATUS N (`any` -> `write`);
- NAMED of INVOKE, not among the open places, but as a sentence at `form`: "`INVOKE ... USING A NAMED B` of Hitachi has no `form`: NAMED is taken for the name of an item, which `check` says is not defined, and B for one more argument, passed as A is."

## Known limits

- ACUCOBOL-GT: THREAD, SIZE and STATUS of RECEIVE, BEFORE, THREAD and SIZE of WAIT, and the message of RECEIVE have pages (Reference Manual 8.1.3, pp. 6-305 to 6-307, 6-382 to 6-384), but no arm: `any` and `form`. Not yet.
- ACUCOBOL-GT: an item which is qualified or subscripted after BEFORE TIME, or qualified after SIZE IN, of RECEIVE is not parsed (`BEFORE TIME NW OF WG`, `BEFORE TIME NW(2)`, `SIZE IN NW OF WG`: Incomplete parse), although timeout and size-item are data items, and only size-item may not be indexed (Reference Manual 8.1.3, p. 6-306). `(numeric | identifier)` takes NW as a constant. Not yet in the grammar.
- REPLY A of Hitachi: "the same as DISPLAY and then ACCEPT of the same identifier" (3021-3-605-60, p. 291, rule 3), so it is read and written, but it has no arm: `any` and `form`. Not yet.
- INVOKE ... NAMED of Hitachi is not parsed as its phrase ([above](#which-arms-ask-for-a-word)). Not yet in the grammar.
- CURSOR of ACCEPT and the name after ON EXCEPTION have one answer for all dialects which take the phrase: in GnuCOBOL there can be a write too much.
- `ACCEPT ... ON ESCAPE M` of RM/COBOL (p. 262) and ACUCOBOL-GT (p. 6-67) is not parsed: the grammar has a name only after EXCEPTION. Not yet in the grammar.
- JSON PARSE ... SUPPRESS X: the group is written, so the graph has an edge from the parse to a read of X, which is one too much. A MOVE to X before the parse reaches that read, as it has to (DFL-1065).
- `ACCEPT A CONTROL KEY IN B` of ACUCOBOL-GT is read as `CONTROL` with the item `KEY IN B`: `check` says that KEY OF B is not defined. Not yet in the grammar.

- **EXEC SQL**: cobaltite-ir does not tell its host variables before a run, so the folders `db2`, `oes` and `ora` are left out. A run is compared in [flow-trace.md](flow-trace.md).
- **Screens**: ACCEPT and DISPLAY on the screen have no places.
- **XML and JSON**: only what finds their items is told, not the items.
- **`either`**: a file statement, SORT of a table, EXEC CICS and EXEC DLI, and an argument have the item, but a wrong direction is not seen.
- **CALL**: what the called program uses by a GLOBAL or EXTERNAL name is not a use of the CALL here.
- **Two mistakes alike**: what both sides lack is not found. A run finds it where one comes there.
