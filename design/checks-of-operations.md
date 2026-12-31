# The checks of an operation

## 1. Purpose and limits

Before a statement reads or writes storage, the run looks whether it may: whether the storage is there, whether the subscript is in the table, whether the bytes are a number. **One list in `cobaltite-ir` tells for each operation which checks it has and in which order. `run`, compiled programs and Java take them from there, and none has a list of its own.**

Built is what is looked for before an operation begins: undefined bytes (`Defined`) and bytes which are not known (`Known`). The checks on the way are not yet in the list; until then the three have them as section 4 tells. The cases: [checks-of-operations.tsv](cases/checks-of-operations.tsv).

It leaves to others:

- What a check says when it fails, and the points which no manual settles: [unspecified-behaviour.md](unspecified-behaviour.md).
- How marks for undefined and unknown bytes come and go: [unknown-contents.md](unknown-contents.md) and the head of `crates/cobaltite-ir/src/undefined.rs`.
- Checks of the runtime which no place tells: a file which is not open, a key which is there twice, a size error.
- Statements which Java refuses as a whole: the screen, messages, SORT of a table, XML PARSE, EXEC CICS and EXEC DLI.

## 2. Parts

| File | Now | With the checks on the way |
| --- | --- | --- |
| `crates/cobaltite-ir/src/checks.rs` | the list of `Defined` and `Known` | the whole list |
| `crates/cobaltite-ir/src/undefined.rs`, `crates/cobaltite-ir/src/unknown.rs` | `uses`, `condition_uses`, `end_uses`, `places`, `end_places` are filters of the list | the same |
| `cobaltite-interp`, `cobaltite-runtime` | `Defined` and `Known` from the list; the other checks are in the functions which find and read a place | the same; in tests what they did is compared with the list |
| `cobaltite-llvm` | `before_operation` and `before_end` emit those of the list; `place` and `evaluate` have the others | the same; what was emitted is compared with the list at the end of each operation |
| `cobaltite-java` | `undefined.rs` and `unknown.rs` take the list for the operations of a statement; `missing.rs` and `assigned.rs` have the others by hand | one place settles each check of the list, or the program is refused |

## 3. Data

Built are `Defined` and `Known`, as a list without steps. The rest is how it will be:

```rust
pub enum Check<'a> {
    Open(FileId),                 // HOSTFD: the record area is there only while the file is open
    Defined(Cow<'a, Place>),      // no byte which READ left undefined
    Known(&'a Place),             // no byte whose value is not known
    Passed(&'a Place),            // a parameter which has an argument
    Address(&'a Place),           // a based item which has an address
    Subscript(&'a Place, usize),  // the subscript of this number is where its `Within` lets it reach
    Count(&'a Place),             // the OCCURS DEPENDING ON which cuts or moves the place is in its bounds
    Part(&'a Place),              // reference modification is inside the item
    Reach(&'a Place),             // the place ends inside the storage which was passed or is addressed
    Number(&'a Place),            // the bytes are a number of the item's description
}
pub enum Step<'a> {
    Check(Check<'a>),
    Puts(&'a Place),              // from here on storage is changed
    May(Skip),                    // the steps up to the matching End are done only then
    End,
}
pub enum Skip { SizeError, Overflow, NoPiece, AtEnd, DivisionByZero }
pub struct Checks<'a> { pub before: Vec<Check<'a>>, pub steps: Vec<Step<'a>> }

pub fn of_operation<'a>(program: &'a Program, operation: &'a Operation) -> Checks<'a>;
pub fn of_end<'a>(program: &'a Program, end: &'a End) -> Checks<'a>;
pub fn of_condition<'a>(program: &'a Program, condition: &'a Condition) -> Checks<'a>;
```

- `before` has `Open`, `Defined` and `Known`, for all places of the operation. `steps` has the rest, where the operation comes to it.
- `of_condition` is for one comparison. For NOT, AND and OR it is empty: their parts are evaluated in turn, and only as far as they matter.
- `Subscript` is not "from 1 to the number of occurrences" for all. `Subscript::within` of the place tells: the table for most; for Micro Focus the composite subscript, which may leave its table while it stays in the outermost one (`BOUND`, HRCDRHCDIR1H), in what an assumed size allows (`NOBOUND`, HRCDRHCDIR1I) or in the record with the length before it (`RDW`, HRCDRHCDIR95). The check has that `Within`, so that Java cannot take the wrong one: what it does not have of it is refused.
- `Reach` is a check of its own, after `Passed` or `Address`: a parameter can be there and be shorter than its description (`beyond_parameter`), and storage of `ALLOCATE` or an address can end before the item does (`beyond_address`).
- `LINAGE` has a list of its own, `of_page`: the items are used at `OPEN OUTPUT` and `OPEN EXTEND`, and then only "at the time a WRITE statement with the ADVANCING PAGE phrase is executed or a page overflow condition occurs" (Language Reference of Enterprise COBOL 6.4, p. 190; HRLHLHPDF40E). `WRITE` asks the file whether it goes to the next page, and only then checks and reads them. A file which is not open has no page, so its status comes first.
- A subscript which is a literal inside its table, and an item which is no parameter and not based, give no check. So the list is short, and what is in it is to be done.

## 4. What each has today

R: `run`, C: compiled programs, J: Java. A letter which is absent has no check there; `j`: Java refuses the program; `–`: the operation has nothing of the kind; `?`: not looked at. The first column is for the first program of a run, which is called by nobody; a `CALL` with fewer arguments than the program called uses in a way that `cannot_miss` does not follow is refused in the translation. Undefined and unknown are from the list, except where the cell says otherwise. Compiled programs follow unknown bytes only from EXEC SQL ([unknown-contents.md](unknown-contents.md)): `c`.

| Operation | Passed, address, reach | Subscript | Count | Number | Undefined | Unknown |
| --- | --- | --- | --- | --- | --- | --- |
| `Move`, `Display` | RCJ | RCJ | RCJ | RCJ | RCJ | RcJ |
| the `Move` of `READ INTO` | RCJ | RCJ | RCJ | RCJ | RC: Java leaves out the subscript | R, Java refuses an unknown subscript with the length of the record |
| `Compute` without division | RCJ | RCJ | RCJ | RCJ | RCJ | RcJ |
| `Compute` with a division or `ON SIZE ERROR`, `Divide` | RCJ | RCJ | RCJ | RCJ | RCJ | RcJ |
| `Fill`, `CheckOccurrences` | RCJ | RCJ | RCJ | – | RCJ | RcJ |
| `Accept` | RCJ | RCJ | RCJ | – | RCJ | RcJ |
| `String`, `Unstring` | RCJ | RCJ | RCJ | RCJ | RCJ | RcJ |
| `Tally`, `Replace`, `Convert` | RCJ | RCJ | RCJ | RCJ | RCJ | RcJ |
| `Point`, `PointBy`, `SetObject`, `SetClass` | RCJ; `ADDRESS OF` a parameter without an argument is `NULL` | RCJ | RCJ | RCJ | RCJ | RcJ |
| `Allocate`, `Free` | RCj | ? | ? | ? | RCJ | RcJ |
| `Open`, `Write`, `Print`: `LINAGE`, `ADVANCING` | RCJ | RCJ | RCJ | RCJ | RCJ; `LINAGE` only where a page begins | RcJ, the same |
| `Read`, `Write`, `Rewrite`, `Delete`, `Start`, `Release`, `Return`: record and keys | RCJ | – | RCJ | RCJ | RCJ | RcJ; for `FROM` Java looks at all of the item, the others at what is moved |
| `Close` | – | – | – | – | – | RcJ: the name of the file, for a message |
| `SortUsing`, `SortGiving`: the name and the length of the file | RCJ | RCJ | RCJ | RCJ | RCJ | RcJ |
| `SortTable` | RCj | j | j | j | RCj | Rcj |
| `Markup`: JSON and XML GENERATE, JSON PARSE | RCj | ? | ? | ? | RCJ, the items where they are read; what `SUPPRESS` without `WHEN` leaves out is not read | RcJ, the same |
| `Markup`: XML PARSE, and `XmlEvent` | RCj | RCj | RCj | – | RCj | Rcj, the document where it is read |
| `Sql` | in the storage of SQL | the same | the same | the same | the same | the same |
| `Outside`, `Cancel`, `Pause` | RCj | ? | ? | ? | RCJ | RcJ |
| screen, messages | RCj | RCj | RCj | RCj | not followed | Rcj |
| `Branch`: numbers, texts, classes | RCJ | RCJ; Java looks at all of an AND or OR first | the same | RCJ | RCJ | RcJ |
| `Branch`: pointers, objects | RCJ | RCJ | RCJ | – | RCJ | RcJ |
| `Switch` (`GO TO … DEPENDING ON`) | RCJ | RCJ | RCJ | RCJ | RCJ | RcJ |
| `Call`, `Invoke` | RCJ | RCJ | RCJ | RCJ | RCJ | RcJ |
| `Cics`, `Dli` | RCj | RCj | RCj | RCj | RCj, of LINK and XCTL the arguments | Rcj, the storage where it is read |
| `Perform`, `Return`, `Jump`, `Altered`, `Declare` | – | – | – | – | – | – |
| `Leave`, `Stop` with `GIVING` | RCJ | RCJ | RCJ | RCJ | RCJ | what is given back is looked at where the program which called gets it; nobody gets that of the first program |

What this table shows:

- **Java's gaps are where a place is not in the statement which the check stands before**, or where a part of the statement may be left out.
- **Lists which all share do not help where the list itself is wrong**: a match which ends in `_` leaves out a use in all three. Only the compiler can ask for the missing line.

## 5. Steps

1. The whole of `before`, in the order `Open`, `Defined`, `Known`, for each place of the operation, also for one which the statement then does not come to. So an undefined subscript of the third item of `UNSTRING` stops the run when there are only two pieces: subscripts are evaluated "only once, at the beginning of the execution" of `UNSTRING` (Language Reference of Enterprise COBOL 6.4, p. 471), `STRING` (p. 459) and `INSPECT` (p. 360). An argument which is missing is no use at the beginning, so it stops the run only where its bytes are come to. Nor is a place which cannot be found a use: it says nothing before the statement, and step 2 ends the run where the operation comes to it. Some statements are excepted. A receiver whose place an earlier one can change is looked at when its turn comes. Both are in "When an operand is asked" below, with what is not yet so. Compiled programs refuse a description with `rest = "unknown"` at their start (CALLS-1369).
2. For each place, where the operation comes to it: `Passed` or `Address`; the subscripts from the left, each evaluated with its own checks and then compared; `Count`; `Part`, the start and then the length; `Reach`; `Number` where the bytes are read as one.
3. The operands are done from the left, and then the receiving items one by one: a target is found after the one before it was filled.
4. `May` holds what is left out: the receiving items after a size error, the items of `UNSTRING` without a piece, those of `STRING` after an overflow, the right side of a division by zero, `INTO` at the end of the file.

### When an operand is asked

**While some bytes are undefined or not known, a statement does what it does without them, until it uses one of these bytes.** So a look may stop the run for one reason alone: bytes which it found are undefined or not known. **While there are none, nothing of this part is asked, and no program stops which goes on today.** Two rules follow.

- **A. A look passes over a place which it cannot find.** The statement finds the place itself where it comes to it, and tells its own error then, or never comes to it.
- **B. A receiver which an earlier receiver of the same operation can move is looked at when its turn comes**, and so is each receiver behind it. Before the operation nothing is asked about these. An earlier receiver moves it by changing a subscript, a part, a count or the address of its record.

**Where they hold:** B for MOVE, the arithmetic statements and SET of pointers and of `ADDRESS OF`, but for the subscripts of pointers of IBM, below. A for these, for all with one receiver or none, and for STRING, UNSTRING and INSPECT of IBM, ISO 1985 and Micro Focus. Statements which can move an operand in another way keep the look of today: "Statements which keep the look of today" below.

A without B is wrong: `ADD 1 TO K TN(K)` with K = 0 would pass over TN(0) and then add to TN(1) without asking whether that is known (CHK-032).

**`run`, compiled programs and Java have both rules.** What is not yet so is under "Known limits": the statements which keep the look of today, and those before which all marks of the program go.

What the rules rest on:

- B is the page. An arithmetic statement first computes, and then goes through its receivers from left to right as if each was a statement of its own, `ADD temp TO c`, `ADD temp TO d(c)` (HRLHLHDPF60RU032 of Enterprise Developer 2.1; "Multiple results", pp. 298 and 299 of the Language Reference of 6.4). A MOVE evaluates the subscript of a receiver "immediately before the data is moved" to it (HRLHLHPDFA02 of Enterprise Developer 2.1; p. 401).
- STRING, UNSTRING and INSPECT of IBM, ISO 1985 and Micro Focus find all operands once, before anything changes (`run.string-subscripts = "once"`, [string-subscripts.md](string-subscripts.md)). The lowering puts what the statement changes into hidden items, so nothing can move and A alone is enough (CHK-067, 131).
- SET of several pointers of IBM takes their subscripts "only once as the first step" (Enterprise COBOL 6.4 Language Reference, PDF p. 95, printed 67), also by hidden items ([shared-storage.md](shared-storage.md#8-decisions)). So a subscript which is not there or has no value stops the run before the first pointer is changed (CHK-139, 140, 143, 145). Not yet so where `ADDRESS OF` a record is among the receivers and the subscript is in that record. The formats for indexes have a rule of their own: a receiver is found "immediately before" it is changed (PDF p. 470), so B holds for index-names and index data items of IBM too (SHS-191, 192).
- A record which SET gives an address is at the new one when the next receiver is found: SET of Micro Focus does its receivers one after the other (ISO/IEC FCD 1989:2001, PDF p. 550, as HRLHLHPDFC03 is silent; CHK-077).
- A is ours. No page tells when `E(K)` behind `1 / K` is looked at: HRLHLHPDF60T and pp. 296 and 297 tell only what a size error does to the results. The reason is that a byte elsewhere in storage must not change what a statement does. The guide does not call such a program right by the manual.
- A place which is found stops the run before the statement also if the statement would not come to it (CALLS-1224, CHK-013, CHK-060). That stays.

#### What "cannot be found" is

Each error of `Machine::range` but `Problem::Output`, as for a pair of shared storage ([shared-storage.md](shared-storage.md), "When a pair is asked"): a subscript, count or part out of range or without a valid number, a division by zero in one of them, a missing parameter, no address, storage which is gone, a place which goes beyond its storage. `range_if_there` of the interpreter and `if_there` of the compiler answer it. **There is no second form of it**: the looks use these two.

**A look leaves nothing behind.** `range_if_there` puts back `random` and `zero_power` as they were, whatever it found; `cbl_ask` notes both and `cbl_asked` puts them back. Without that a look at `E(FUNCTION INTEGER(FUNCTION RANDOM * 3) + 1)` takes a random number away from the statement (CHK-087).

**`if_there` asks the runtime only where it must** (`found_in_code`). Where each way on which a place is not there can be a branch of the code, the compiled program takes that branch and tells nothing. So it does where the subscripts are literals or binary items which are always there, without a cut, a part, a slide or a `within`: a parameter which is missing or gone, a place beyond its storage and a subscript outside its table leave the look in the code, and a record at a pointer is asked for with `cbl_based_there`, which gives null for no address and for one without storage (CHK-169 to 171).

#### Which receivers wait

One function in `when.rs`, for all three:

```rust
/// The number of the first receiver of this operation whose looks wait for its turn, with each behind it. `usize::MAX` if none does.
pub fn first_at_turn(operation: &Operation) -> usize
```

- The receivers, in the order in which they are stored: those of `Move`, the stores of `Compute`, quotient and remainder of `Divide`, those of `Point`. Every other operation gives `usize::MAX`, each by its name and without `_`. The list moves here from `receivers` of Java's `looks.rs`.
- **Receiver n >= 1 waits if one of those before it can change where it is.** Two questions, and no other:
  1. `can_share` of the earlier receiver with what tells where this one is (`Moments::uses_any` with `Look::Place`), hidden items left out.
  2. **An earlier receiver which is a pointer moves every place which is at an address** (`Area::Based`, `OuterBased`, `Address`), this receiver or one which tells where it is. `can_share` cannot tell this: the pointer of a record is no item of the program. SET comes to each of its receivers, so one which waits without need stops for the same bytes (CHK-123).
- These operations store nothing else which could move a receiver. GnuCOBOL makes the sign of a zoned sender valid in its place (`run.zoned-moves`), but such a sender was known before.
- "Can" and not "does": an item of LINKAGE can be the storage of an item of the program. So `DIVIDE 5 BY K GIVING C E(TN(2))` with TN in LINKAGE asks for TN(2) at the turn, and with K = 0 it does ON SIZE ERROR (CHK-061). This is what Java does; an answer by real addresses would need a second rule.
- What is computed for a receiver alone (`Store::with`) needs no question about its bytes. It has the receiver itself, and an earlier receiver which gives that a value was itself read before (`ADD 1 TO TN(1) TN(1)`).
- `Late` of `shared.rs` is another question, whether a *pair* waits, and stays as it is. A test in `when.rs` holds the two together: for the statements of `a_receiver_of_arithmetic_is_known_at_its_turn` and MOVE, a pair with `second: n` which waits because of its own operation has `n >= first_at_turn`.

#### Statements which keep the look of today

`checks.rs` tells for each operation and end whether its looks pass over a place which is not there: `passes_over(operation, rules)`, `end_passes_over(end)`, without `_`. **`false`: such a place ends the run at the look, as now.** So rule A opens no new hole where an operand can move unseen.

| `false` for | What moves an operand there |
| --- | --- |
| STRING, UNSTRING and INSPECT with `in-turn` (GnuCOBOL) | each operand is found in its turn; an earlier one can have changed its subscript |
| ALLOCATE | the record has its new address when the item of RETURNING is found (CHK-122) |
| XML and JSON GENERATE and PARSE | the runtime finds COUNT IN and the items of the group while it writes (CHK-127) |
| INVOKE | a method of the class library finds its arguments one by one. The item of RETURNING is held: Micro Focus evaluates its subscripts before the method runs (`held_subscripts`, CHK-126) |
| EXEC CICS, EXEC DLI | the runtime finds each option when it needs it, behind what it put into others |

**This keeps what is loud today; it does not cure what is silent.** Where the look finds the place of before and the statement then moves it, nobody asks for the bytes at the new place, and the statement goes on with them: `EXEC CICS RECEIVE INTO(R) LENGTH(L(TN(K) + 1))` with K in R (CHK-132). These are defects of today, in section 9.

All others are `true`: they store one place, or their receivers are above, or they have found all before they store. **A CALL is `true`, but `run` finds the arguments of a CALL of the MQI or of OpenTP1 one by one.** So these two CALLs keep the look of today as well, in `call_mq` and `call_opentp1` before the call is executed:

- while some byte is not known, the place of each argument which is not OMITTED is asked for (`range`), and one which is not there ends the run (CHK-137);
- while some byte is undefined, the same for each argument which `is_watched`;
- **without such bytes nothing is asked.** `CALL "CBLDCRPC" USING UA UB(K) UC` with K = 0 before OPEN has the status 00302 and goes on, as OpenTP1 does not come to UB (CHK-136).

Compiled programs find all arguments of a CALL of the MQI first in any case, as today (`emit/mq.rs`). An argument which moves later stays a defect (CHK-134, 135).
EXEC SQL and the screen have no look before the statement. The item of RETURNING of a CALL is not in the list at all (CHK-027).

#### The list by moments

`checks.rs` tells for each check when it is asked:

```rust
pub enum Moment { Before, Turn(usize) }

pub(crate) fn of_operation(operation, program) -> Option<Vec<Check>>          // as now: all of them
pub(crate) fn at(operation, program: &Program, first: usize, moment: Moment) -> Vec<Check>  // those of one moment, in the same order
```

- Both come from one walk over the operation. `List` has the moment of what is added now; the arms of `Move`, `Compute`, `Divide` and `Point` set it before each receiver: `Turn(n)` if `n >= first_at_turn(operation)`, else `Before`. The list keeps its order. All other arms never set it. So a check cannot be in one list and missing in the other.
- `undefined::used_at(program, operation, first, moment)` is `used` over `at`: the same for what a MOVE carries and for the bytes which it cuts off. `number_uses` belongs to `Before`. `used` stays for Java.
- `unknown::checked(operation, program, first, moment)` gets the moment. `first` is the `first_at_turn` of the operation, which who asks has computed once; only `run` and compiled programs call it.
- The lists which the recorder of `run` compares with (`memory.listed`) stay whole. It asks what was read and not when, so `unlisted.tsv` gets no line. If `flow_trace` wants one, that is a defect of the change.

#### `run`

1. `check_all` and `check_known` find each place with `range_if_there` and go on with the next one if it is not there; for an operation or end which does not pass over, `check_places` and `check_known_places` find it with `range`. `range_if_there` is `pub(crate)`.
2. `operation` asks `used_at(.., Before)` and `checked(.., Before)`, undefined bytes first, as now.
3. `look_at_turn(turns, n)`, where `Turns` has the operation and its `first_at_turn`: nothing if `n` is less than that; else `check_all(used_at(.., Turn(n)))`, then `check_known(checked(.., Turn(n)))`, each if there are such bytes at all.
4. It stands directly before `shares_late(n)`, at each of its places: the loop of MOVE, `compute`, `divide` and the division with a limited quotient; and where there is no pair at a turn: in `point` before each `put_address`. These functions get the operation for it. **Bytes first, then the pair, then the place itself**: the order of Java's `shares_late`, which calls `look_late` first.
   - The remainder is looked at only where control comes to it, so behind the test of the quotient.
   - Nothing is asked for a receiver after a size error of the value, as `compute` has returned.
5. `run` computes `first_at_turn` once for each operation when there are undefined or unknown bytes as it begins; compiled programs ask it when they are compiled, where it is used. No such bytes can come up later in an operation: a MOVE only moves on what is there.
6. The place which is compared with zero in `condition` is found with `range_if_there` too, inside the test for undefined bytes which is there.

Every caller of the two functions was gone through; none needs its error of finding:

| Caller | After the look |
| --- | --- |
| `operation`, `next`, `condition` | the operation, end or comparison finds the place where it comes to it |
| the name of a CALL (`next`), `calls_routine` | the CALL finds the name. `calls_routine` says "no routine" for a name which is not there, as now: `callable` fails |
| arguments of a CALL which no program of the run answers (`call`) | `ON EXCEPTION`, or the library finds the argument. For a program which is there the CALL finds its arguments first, and ends for `E(0)` (CHK-073) |
| `given_back`, `check_all` of RETURN-CODE | found in the next line; RETURN-CODE is always there |
| `next_page` | `page` evaluates all of LINAGE in the next line |
| `markup.rs` (`occurrences`, `text`, `number_in`), `screens.rs` (`number_in`, `number`, `characters`), `pointer_in` of `cics.rs` | evaluated in the next line |
| `known_range_at` | looks only at what is inside, then `range_at` ends the run as now |

##### Where marks are taken away

**A mark of undefined bytes is taken away only where and when a value is stored there, never before the statement, but for the rows below which say so.** So what gets nothing keeps its marks, whether it was not there or is there and is passed over, and a later use still stops the run (CHK-141 to 145). `stored_into` of `undefined.rs` tells for an operation what it puts something into. `forget_changed` takes nothing for these.

| Operation or end | Where its marks go |
| --- | --- |
| MOVE, arithmetic, SET of numbers and indexes, READ INTO, WRITE FROM | at the store, as before |
| INITIALIZE | where a piece is put, so FILLER keeps the marks of HOSTFD, and in run and compiled programs of the returning item of a function. Not so those of READ and ACCEPT: they go in the whole item, FILLER too, though it stays as it was. Not yet |
| READ, OPEN, CLOSE | where the record area is filled, opened or gone |
| SET of pointers and of `ADDRESS OF`, also UP BY and DOWN BY, ALLOCATE ... RETURNING | at the store of each pointer, where it was found for that (IBM: with the subscript of the first step), as the address can change its subscript: `put_address`, `cbl_put_address`, `point_to` of Java (CHK-139, 140, 143, 145, 150, 155, 156) |
| ACCEPT, from the console, a file, the date and the time, the command line and the environment | at the store. At the end of the file of INDD only the bytes which it filled. Java takes them before the statement: the item is the only one, nothing moves it, and it gets a value or the run ends. **Not yet right in Java at the end of the file of INDD with UDI078 accepted**: the rest of the item keeps what it has and loses its marks (only with `HOSTFD`) |
| SET of an object reference or to a class | at the store. Java before the statement, for the same reason |
| STRING, UNSTRING, INSPECT | nothing to take: all of their receiving items are used, so each has to be defined before. The characters which they fill are defined there |
| EXEC SQL INTO, EXEC CICS INTO and SET, EXEC DLI INTO, JSON GENERATE and PARSE, XML GENERATE | at the store, in the storage of each (`bytes_mut`) |
| Each `None` of `stored_into`: SORT and MERGE (`SortBegin`, `SortUsing`, `SortRecords`, `SortDeclared`, `SortGiving`, `SortEnd`, `SortTable`), RETURN, FREE, CANCEL, the lines of reports (`Print`, `PrintPage`), PERFORM of a section with parameters (`SaveFrame`, `RestoreFrame`), RECEIVE, SEND, PURGE, ENABLE and DISABLE, ACCEPT MESSAGE COUNT, DISPLAY, ACCEPT and CALL for the screen. Of `end_forgotten`: XML PARSE (`XmlEvent`), STOP of a SORT by SORT-RETURN (`StopSort`) | **all marks of the program go before the statement**: nothing tells what these fill. Not yet: a later use is silent (CHK-152 to 154) |
| CALL, INVOKE, LINK, XCTL and functions: the arguments BY REFERENCE | before the program is entered: it does not tell the one which called what it fills. Of an argument which is not there none (CHK-138) |
| CALL and INVOKE ... RETURNING | where the item gets the value (`call_forgotten_before`, [unknown-contents.md](unknown-contents.md), "After the CALL"; CHK-142, 146, 147, 160 to 168), in `run`, compiled programs and Java, in a program which can have undefined bytes: a file whose record can be left short, HOSTFD, or an item of ACCEPT ... FROM ENVIRONMENT. A function gives its value into an item of its own, which no statement can name. Who stores the value clears the mark: `run` where it writes; compiled programs in `cbl_move_to`, with the copy from the system area (CHK-168), and where the runtime answered an INVOKE (class library, `new`); Java at the end of `call_one` for a CALL and of `invoke` for an INVOKE. A description of the input, and the routines of the library, mark what they put; DL/I, MQ, OpenTP1, Oracle and unit-test routines put nothing into the item |

#### Compiled programs

1. `check_used` and `check_known` of `emit/undefined.rs` write **one `if_there` for each place**, and in it the call of `cbl_used` or `cbl_known`. One for the whole list would hide the next place behind the first one which is missing (CHK-062). For an operation or end which does not pass over, `place` as now. The question whether there are such bytes at all stays around the list. A place which is always there has the code of now.
2. `look_at_turn(operation, n)` of `Gen` is as in `run`, each of its two lists behind `cbl_some_undefined` or `cbl_some_not_known`, and stands directly before each `shares_late(&mut late, n)`: in MOVE, `Compute` and twice in each of the two divisions; and before each `put_address` of `Point`. `cbl_ask` forgets a fault which is pending; there is none at these places, as each is behind `cbl_computed` or before anything is computed.
3. `Compute` is not written inline if `follows_not_known` and `first_at_turn` is a receiver of it. With undefined bytes nothing is inline already (`inlines`).
4. `forget`, for the arguments of a CALL, passes over a place which is not there as a look does, and leaves all other marks. The runtime defines what it stores (`defines`, no longer `knows` alone, in ACCEPT, SET of pointers and of objects).
5. `is_routine_called` finds the name with `if_there`; not there is "no routine" (CHK-075).
6. `check_known_given` of `emit/library.rs`: the same `if_there` for each argument (CHK-070).
7. `before_condition` with `cbl_used_with_zero`: `if_there`, behind `cbl_some_undefined`.
8. The code size grows only in programs which have these looks at all, and only for places with a number, a parameter or an address.

What stays: an item without an address or argument behind a size error ends a compiled program without any look (`cbl_based` is not skipped, CALLS-889, SHS-061, CHK-056), and a function in a subscript which fails ends it (SHS-127).

#### Java

1. `receivers` of `looks.rs` goes. `turns_of` asks `first_at_turn` for `is_behind` in place of `when::known` for each receiver. It keeps `sent` (a sender which GnuCOBOL reads again) and `Divide` with `bytes: false`.
   - For one operation of MOVE or arithmetic the answers are those of today. In a statement with several, a receiver which only an earlier *operation* moves is looked at before its own operation, which is behind that one: the same storage, the same result.
2. **SET ADDRESS OF: this corrects a wrong result of Java.** `point_to` calls `look_late` already, and question 2 gives it the turns (CHK-118 to 121, 124).
3. `passes_over` is not asked by Java. Its looks pass over every place, as today.
4. `definesIfFound`, for the arguments of a CALL, leaves all marks if the place is not there, and `point_to` defines each pointer where it is stored (CHK-142, 143, 145).

Not of this part: Java does ON SIZE ERROR in `COMPUTE C = E(K) + 1 / K` of Micro Focus, where E(K) is come to first (CHK-059).

**Two faults at one turn:** `run` and compiled programs ask for the bytes and then find the place. Java finds a missing parameter first, by the order in [calls.md](calls.md), "At a turn". Both stop; which fault is named can differ. No program of the rows has it.

#### Old and new

| Statement, while some bytes are not known or undefined | `run` and compiled, old | New |
| --- | --- | --- |
| `ADD 1 TO K E(K)`, K = 0, also SUBTRACT, MULTIPLY, DIVIDE INTO | stops: a subscript of E is 0 | goes on |
| `SUBTRACT 1 FROM K TN(K)`, K = 2, TN(1) known, TN(2) not; `COMPUTE K E(TN(K)) = 2`, `MOVE 2 TO K E(TN(K))` and REMAINDER alike | stops for the TN of the old K | goes on |
| `MOVE 2 TO TN(1) E(TN(1))`, TN(1) not known before | stops for TN | goes on: the statement gives it a value first |
| `COMPUTE C = 1 / K + E(K) ON SIZE ERROR`, K = 0, and a bad count, part or digit there; a missing address in `run` alone | stops for the bad place | ON SIZE ERROR |
| `STRING "abcdef" E(K) DELIMITED BY SIZE INTO A`, A of 3 characters, K = 0; not GnuCOBOL | stops: a subscript of E is 0 | overflow, goes on |
| `CALL "NOSUCH" USING E(K) ON EXCEPTION`, K = 0 | stops | ON EXCEPTION |
| `SET ADDRESS OF NM E(TN(1)) TO ADDRESS OF OLD`, TN in NM, known only in OLD | stops for TN, or as NM has no address | goes on |
| `FUNCTION RANDOM` in a subscript | the sequence has other numbers | the numbers of a run without such bytes |
| **`ADD 1 TO K TN(K)`, K = 1, TN(2) not known, binary**; SUBTRACT, MULTIPLY, DIVIDE INTO alike | **goes on with what is in the bytes: a wrong result without a word** | **stops**: TN is used, but what is in it is not known (or: READ left it undefined) |
| **Micro Focus: `SET ADDRESS OF NM E(TN(1) + 1) TO PT`, PT at new memory** | **goes on if NM had an address, in Java always** | **stops** for TN |
| **A shorter record (IBM; Micro Focus with HOSTFD) or ACCEPT ... FROM ENVIRONMENT without the variable: a CALL or INVOKE whose item of RETURNING gets nothing, or SET of pointers one of which moves another, and later a use of undefined bytes** | **goes on with what is in the bytes, in some of these cases** | **stops** at the later use (CHK-142, 144 to 147, 160 to 162); IBM: at the SET, if the subscript of before is not there or has no value (CHK-140, 143) |
| **Micro Focus: a program with SET of a pointer UP BY or DOWN BY, a use behind it of bytes which ACCEPT ... FROM ENVIRONMENT left undefined** | **goes on: all marks are forgotten before the SET** | **stops** at the use (CHK-155). The bytes which READ left undefined with HOSTFD stopped before too (CHK-159) |
| Micro Focus with HOSTFD: the same program does a MOVE from an item of characters or a group to such items of its own, without CALL, INSPECT, STRING, UNSTRING, JSON, XML and ACCEPT ... FROM ENVIRONMENT | stops at the MOVE | goes on, and the marks go with the bytes (CHK-156) |
| `COMPUTE K E(TN(K)) = 2`, `MOVE`, REMAINDER, the TN of the new K not known | stops: a subscript of E is 0, or 8224 | stops for TN |
| `COMPUTE C = 1 / K + E(K)` without ON SIZE ERROR | stops for the subscript | stops for the division by zero |

Only the rows in bold newly stop programs. For ADD and the like: Micro Focus with new memory of `CBL_ALLOC_MEM`, IBM after a shorter record, with `COMP`, `COMP-5` and the like, and GnuCOBOL with `rest = "unknown"` also for `DISPLAY`. Micro Focus and IBM stopped already for `DISPLAY` and `COMP-3`, with "does not have a valid number in it". Way out: give the item a value before the statement. For new memory `UCA072=unguaranteed` takes the bytes as x"00".

What turns the looks on, and how far they reach:

| Marks | From | Places which are looked for | Rows |
| --- | --- | --- | --- |
| not known | new memory of `CBL_ALLOC_MEM` | any item of the program, until all of it is filled or freed | CHK-029 to 077 |
| | a copy of the SQLCA without a row count; INTO of a PL/SQL block after an exception; `UNSAFE_NULL=YES` | any item | CHK-091 to 093 |
| | `rest = "unknown"` (`run`, Java) | any item | CALLS-1220 to 1231, 1364, 1365, CHK-094, 128 to 131 |
| | the answer area of a service program of OpenTP1 (`run`) | any item | CHK-095 |
| undefined | a shorter record of IBM; HOSTFD | only items in the record | CHK-075, 078 to 089, 098 |
| | `ACCEPT ... FROM ENVIRONMENT` without the variable | only items in the storage of the receiver | CHK-090 |
| | a `RELATIVE KEY`, JSON-STATUS, the status of a routine for files, the result of a user function | only that item | none: it has no subscript, so it can always be found |

#### What the user is told

- [other-results.md](../docs/using/other-results.md) has two lines in its table and the part "Receivers and subscripts while bytes are not known": the table "Old and new" in the words of a user, who is affected, and the way out.
- [calls.md](../docs/using/calls.md) tells at the beginning of "Translated programs which stop where run stops" that a compiled program refuses `rest = "unknown"`, and points to the page above.
- `the_guide` of `looks.rs` (CALLS-1249) runs the examples `LOOKS` and `TURN` of that page and the statements of its table, and the test of `unspecified.rs` for CALLS-1369 runs `LOOKS` compiled.
- No compatibility table names this.

## 6. How each takes it

- **`run`** makes the checks where it finds and reads storage, and goes on so: a second list to go through before each statement costs time and can only say the same. `before` is taken from the list. In tests the recorder of [flow-trace.md](flow-trace.md) proves it: each place which an operation, an end or a condition reads has to be in its list, once for `Defined` and once for `Known`; what may be read without a check is in `apps/cobaltite-cli/tests/flow/unlisted.tsv` with the reason. That list excuses no item by its name, but the role in which the run reads it, which the recorder notes: `after` (where the results of a statement go, found when it was done), `returning` (where the item after GIVING or RETURNING is) and `storage` (what EXEC CICS, EXEC DLI, JSON, XML and the like look at themselves). An item without a role has to be in the list of its operation, so a check which is taken out there is found. Each check on the way is noted in the same way when it comes into the list, without those of a `May` which was not done.
- **Compiled programs** emit `before` from the same filters as `run`, so what the recorder proves holds for them too. The checks on the way are emitted in `place` and `evaluate`, which will note what they emitted. At the end of `operation_as_is` the notes have to be the list; if not, that is a defect of the compiler, and it ends with an internal error which names the check, not with "not supported".
- **Java** starts with what is owed: all checks of the operations at the position of a statement. Each is settled in one of three ways, and what is left is refused before anything runs, `not supported in Java: …` with the check and the place:
  - *held*: the code which reads the item checks by itself, as `Cobol.Area` does for the address and an unset number, and a Java array for the subscript;
  - *emitted*: a line before the statement, for `before`; or in the expression, for a step inside a `May`;
  - *never*: it cannot fail, with the reason as a value of an enum: the program is always called with this argument, the item is in no storage which is watched, `VALUE` and each change of it are numbers.

- **Each check is proved when it comes into the list**, by the record of `run` and the notes of the compiler for this check, not at the end for all.
- Before a check of Java which is left over refuses programs, the programs of `three_ways` which run today and would stop are counted, and what they do is told in `docs/using`.

## 7. A new operation cannot forget its checks

- The three functions of `checks.rs` match `Operation`, `End` and `Condition` without `_`, and take each variant apart without `..`. A new variant, or a new field with a place in it, does not compile (E0004, E0027) until its line is there.
- `#![deny(clippy::wildcard_enum_match_arm)]` in the module, and a test which reads its source and fails for `..` in a pattern.
- What an operation does not have is written so, `field: _`, with the reason in a comment.
- What the compiler cannot see, a line which is there and wrong, the comparisons of section 6 find in each test program; and `three_ways/generated.rs` makes each statement with each kind of item and with contents which are no number. A place which cannot be found, and bytes which are not known, are the probe below.

### The probe for places and bytes

Each statement of `generated.rs` meets each place which cannot be found, while some bytes are not known; and each statement which moves its own receiver meets known and unknown bytes. A check which one way forgets is a difference between the three. One which the shared list forgets is the same in all three, so `run` is also compared with what is certain without a list.

**Places.** `Fault` in `generated.rs`:

| Fault | The item | Before the statement |
| --- | --- | --- |
| `NoAddress` | a record of LINKAGE | `SET ADDRESS OF TV TO NULL` |
| `NotPassed` | a parameter | the CALL has no USING |
| `Zero`, `Beyond` | an element of a table of 3 | `MOVE 0 TO I`, `MOVE 4 TO I` |
| `BadPart` | `TX (I:3)` of `PIC X(5)` | `MOVE 4 TO I` |
| `BadCount` | a group with OCCURS 1 TO 3 DEPENDING ON TN | TN has 9 |

- Number faults have a binary item, `COMP-5` for Micro Focus and GnuCOBOL and `COMP` for IBM, as it has no bytes which are not a number: with zoned ones a forgotten look shows as another message. `BadPart` and `BadCount` are of characters and meet `STATEMENTS` alone.
- **The name of a file has the `{id}` of its snippet**, or two snippets which run at once read the file of each other.
- The marks: Micro Focus calls `CBL_ALLOC_MEM` and puts nothing into the memory; no record is set to it, as Java refuses that in a program which is called. IBM reads a record of 1 byte into an area of 40, and the item of each fault but `NoAddress` and `NotPassed` is in that record, or the look would leave it out. These two cannot be in it, so with IBM they say nothing about the look. GnuCOBOL has no marks.
- For IBM `BadPart` and `BadCount` are in the record too, the part and the group with its count behind the table, or the look leaves them out; the count itself is given its 9 before the statement.
- `NoAddress` of Micro Focus has `$SET STICKY-LINKAGE"2"` as the first line of its source, or Java refuses the program. `together` puts only snippets with the same first line into one source.
- `{s}` and `{t}` each, one snippet for each statement, side and fault, no seed: for `{t}` of `STATEMENTS` 41 x 6, for `{s}` 18 x 6, for `NUMBER_STATEMENTS` 45 x 4, so 534 for each dialect and 1602 in all. The other operand is `Alone` and valid.
- `LATE` is a new table beside the two, statements which need not come to their item, for the number faults: `COMPUTE R = 1 / Z0 + {t} ON SIZE ERROR ...`, `IF Z0 = 1 AND {t} = 1 DISPLAY 'YES' END-IF`, `STRING 'abcdef' {t} DELIMITED BY SIZE INTO X3`, `UNSTRING X1 DELIMITED BY ',' INTO Y1 {t}`, `CALL 'NOSUCH' USING {t} ON EXCEPTION ...`. 5 x 4 for each dialect.
- The name is `<dialect> <statement> <T or S> <fault>`, and ` after memory` or ` after a short record`.

**Bytes.** `TURNS`, for Micro Focus (new memory) and IBM (a shorter record), TN binary, E `PIC 9 OCCURS 3`:

| Name | Statement | K before, after |
| --- | --- | --- |
| add | `ADD 1 TO K TN (K)` | 1, 2 |
| subtract | `SUBTRACT 1 FROM K TN (K)` | 2, 1 |
| multiply | `MULTIPLY 2 BY K TN (K)` | 1, 2 |
| divide | `DIVIDE 2 INTO K TN (K)` | 2, 1 |
| remainder | `DIVIDE 5 BY 2 GIVING K REMAINDER E (TN (K))` | 1, 2 |
| compute | `COMPUTE K E (TN (K)) = 2` | 1, 2 |
| move | `MOVE 2 TO K E (TN (K))` | 1, 2 |
| part | `MOVE 2 TO K X1 (TN (K):1)` | 1, 2 |

Each with the old and the new TN given a value or not: 8 x 4 for each dialect, `<dialect> turn-<name> old|new|both|none`. The new TN decides. For Micro Focus the program has `STICKY-LINKAGE"2"` too, as its table is on the memory.

- **The own bytes of a receiver** are asked in add, subtract, multiply and divide. In the others the receiver only gets a value, and what is asked is its subscript or part.
- **SET ADDRESS OF**, Micro Focus: `SET ADDRESS OF NM PX (TN (1)) TO ADDRESS OF OLD` (PX is a table of pointers), and `TO PT` with new memory; NM without an address before, with one where TN(1) is known, and with one where it is not: 6 programs `MF turn-address ...`. The TN at the new address decides.
- **Not in the probe**: GnuCOBOL, as `three_ways` gives no description of the input and leaves out EXEC SQL, and nothing else leaves bytes unknown there (its rows: CALLS-1231, 1365, CHK-094, 129, 130); a count (CHK-130); the statements which keep the look of today.

**Three tests:**

1. `three_ways` takes all of them as it takes the others (TWC-046). A known difference gets a line in `differences.tsv` with the whole name and its cause, never one with `*`: a `*` would also hide the next defect of that statement. No snippet of `TURNS` may have one. Expected are lines for `NoAddress` and `NotPassed` behind a size error in compiled programs, and for `CALL ... RETURNING` in Java. The words of Java for a record without an address go into `messages.tsv`, one line.
2. `marks_change_nothing`, only with `run`: each snippet of `Fault` and `LATE` of Micro Focus and IBM runs also without its marks. Output, status and the message without its position have to be the same (TWC-047). It runs whole each time: about 2200 programs, as `results_of_run` does 42000 in 100 seconds.
3. `a_turn_asks_for_the_new_place`, only with `run`: a snippet of `TURNS` goes on if and only if the new TN was given a value; else the message has `TN is used, but` (TWC-048).

## 8. Decisions

- **The checks stay where storage is read, and the list proves them.** Ruled out: one block of checks before each statement in all three. It would check what a size error or the end of a file leaves out, and a subscript which the statement itself changes, as in `UNSTRING X INTO N T(N)`.
- **Two phases, not one order for all.** Undefined and unknown bytes are looked for before anything is changed; the rest is found on the way. One order would change which message `run` gives first.
- **Java refuses what is left over.** Going on without the check is the wrong result which this is to end.
- **A place tells its checks; the operation tells its places and how it reads them.** So `Subscript`, `Count` and `Part` are written once for all operations.

## 9. Known limits

- Not yet built: the checks on the way in sections 3, 5 and 6, and `Open` as a line of the list.
- For EXEC SQL, EXEC CICS, EXEC DLI, JSON and XML how much of an item is read is known only when it is read. Their storage checks it there; the list has what finds that storage.
- Defects, not yet corrected: the count of a table before a FILE STATUS or RELATIVE KEY is read when the statement was done, and the subscripts and lengths of GIVING and RETURNING when the item is looked for. Neither is looked at for undefined or unknown bytes (CHK-026, CHK-027). `unlisted.tsv` has them with the roles `after` and `returning`.
- The recorder has no list for what a statement does after a program which it called has come back, and none for bytes without a place.
- Before the statements which section 5, "Where marks are taken away", names all marks of the program go.
- Two faults at one turn: Java can name the other one (section 5, "Java").
- **An operand which the statement moves after the look found it is used without a look.** Defects of today, in statements which keep the look: EXEC CICS (CHK-132), EXEC DLI (CHK-133), a CALL of the MQI or of OpenTP1 in `run` (CHK-134, 135), COUNT IN of XML and JSON GENERATE (CHK-127).
- STRING, UNSTRING and INSPECT of GnuCOBOL, which finds their operands in turn: the look stands before the statement, with the subscripts of before. So `run` and compiled programs stop for a place which is not there then, and use one which was moved without a look; Java passes over the first too, and goes on.
- Not looked at: the cells with `?` of `Allocate`, `Free`, `Outside`, `Cancel`, `Pause` and `Markup`. They are for checks which are not in the list yet.
