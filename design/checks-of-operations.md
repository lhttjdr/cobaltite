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

1. The whole of `before`, in the order `Open`, `Defined`, `Known`, for each place of the operation, also for one which the statement then does not come to. So an undefined subscript of the third item of `UNSTRING` stops the run when there are only two pieces: subscripts are evaluated "only once, at the beginning of the execution" of `UNSTRING` (Language Reference of Enterprise COBOL 6.4, p. 471), `STRING` (p. 459) and `INSPECT` (p. 360). An argument which is missing is no use at the beginning, so it stops the run only where its bytes are come to. Nor is a place which cannot be found a use: it says nothing before the statement, and step 2 ends the run where the operation comes to it. A receiver whose place an earlier one can change is looked at when its turn comes. Both are in "When an operand is asked" below, with what is not yet so. Compiled programs refuse a description with `rest = "unknown"` at their start (CALLS-1369).
2. For each place, where the operation comes to it: `Passed` or `Address`; the subscripts from the left, each evaluated with its own checks and then compared; `Count`; `Part`, the start and then the length; `Reach`; `Number` where the bytes are read as one.
3. The operands are done from the left, and then the receiving items one by one: a target is found after the one before it was filled.
4. `May` holds what is left out: the receiving items after a size error, the items of `UNSTRING` without a piece, those of `STRING` after an overflow, the right side of a division by zero, `INTO` at the end of the file.

### When an operand is asked

**While some bytes are undefined or not known, a statement does what it does without them, until it uses one of these bytes.** So a look may stop the run for one reason alone: bytes which it found are undefined or not known. Two rules follow.

- **A. A look passes over a place which it cannot find.** The statement finds the place itself where it comes to it, and tells its own error then, or never comes to it.
- **B. An operand which an earlier one of the same operation can move is looked at when its turn comes**, and so is each operand behind it. Before the operation nothing is asked about these. An earlier operand moves it by changing a subscript, a part, a count or the address of its record, or gives it its value.

A without B is wrong: `ADD 1 TO K TN(K)` with K = 0 would pass over TN(0) and then add to TN(1) without asking whether that is known (CHK-032).

**State: Java has A, and B for MOVE and arithmetic. It has not B for INSPECT, UNSTRING and STRING of GnuCOBOL nor for SET ADDRESS OF: there it shows a wrong result (CHK-099, 103, 118). `run` and compiled programs have neither rule yet.** All these rows are `defect`. "Order of the work" at the end of this part has the commits.

What the rules rest on:

- B is the page. An arithmetic statement first computes, and then goes through its receivers from left to right as if each was a statement of its own, `ADD temp TO c`, `ADD temp TO d(c)` (HRLHLHDPF60RU032 of Enterprise Developer 2.1; "Multiple results", pp. 298 and 299 of the Language Reference of 6.4). A MOVE evaluates the subscript of a receiver "immediately before the data is moved" to it (HRLHLHPDFA02 of Enterprise Developer 2.1; p. 401).
- For INSPECT TALLYING, STRING and UNSTRING it depends on `run.string-subscripts` ([string-subscripts.md](string-subscripts.md)). IBM, ISO 1985 and Micro Focus find all operands once, before anything changes (`once`); the lowering puts what the statement changes into hidden items, so nothing can move and no operand waits (CHK-115). That holds also for `STRING "abcdef" EX(TN(2)) ... INTO A` with TN in LINKAGE: TN(2) is held, and stops there (CHK-067). GnuCOBOL finds each in its turn (`in-turn`, measured with cobc 3.2), and there B holds (CHK-099 to 114).
- A record which SET gives an address is at the new one for the next receiver. "The address is found once" is about the sender alone.
- A is ours. No page tells when `E(K)` behind `1 / K` is looked at: HRLHLHPDF60T and pp. 296 and 297 tell only what a size error does to the results. The reason is that a byte elsewhere in storage must not change what a statement does. The guide does not call such a program right by the manual.
- A place which is found stops the run before the statement also if the statement would not come to it (CALLS-1224, CHK-013, CHK-060). That stays.

#### What "cannot be found" is

Each error of `Machine::range` but `Problem::Output`, as for a pair of shared storage ([shared-storage.md](shared-storage.md), "When a pair is asked"): a subscript, count or part out of range or without a valid number, a division by zero in one of them, a missing parameter, no address, storage which is gone, a place which goes beyond its storage. `range_if_there` of the interpreter and `if_there` of the compiler answer it. **There is no second form of it**: the looks use these two.

**A look leaves nothing behind.** `range_if_there` puts back `random` and `zero_power` as they were, whatever it found; `cbl_ask` notes both and `cbl_asked` puts them back. Without that a look at `E(FUNCTION INTEGER(FUNCTION RANDOM * 3) + 1)` takes a random number away from the statement (CHK-087).

#### Which operands wait

One function in `when.rs`, for all three:

```rust
/// The number of the first step of this operation whose looks wait for its turn, with each step behind it. `usize::MAX` if none does.
pub fn first_at_turn(operation: &Operation) -> usize
```

A **step** is what the operation finds at one time. These are all operations with more than one:

| Operation | Steps, in the order in which `run` does them | What a step can be moved by |
| --- | --- | --- |
| `Move`, `Compute`, `Divide` | each receiver; the remainder is the second | the receivers before it |
| `Point`, `Allocate` | each pointer or record which gets the address | the same |
| `Tally` | each counter, with the number in it | the counters before it |
| `Unstring` | each field, its three places together (item, DELIMITER, COUNT); then the item of TALLYING, with the number in it | the places of the fields before it |
| `String` | each item with its delimiter, with what is in them | the item of INTO |

- What `Tally`, `Unstring` and `String` find first is no step and never waits: what is inspected, the sender, all patterns and delimiters of `Tally` and `Unstring`, POINTER, INTO of `String`. The lowering holds these for GnuCOBOL too, or refuses the program (`held.rs`). POINTER is stored at the end where it was found at the start.
- Every other operation gives `usize::MAX`, each by its name and without `_`.
- **Step n >= 1 waits if something of it can be changed by what stands in the last column for it.** Two questions, and no other:
  1. `can_share` of a changed place with what tells where a place of the step is (`Look::Place`); for the steps marked "with what is in them" also `overlap` with the place itself: an earlier operand gives it its value, `UNSTRING W ... INTO TN(1) A TALLYING IN TN(1)` (CHK-110). `overlap` is of one area alone. With `can_share` each number in LINKAGE which STRING sends would wait, and Micro Focus would go on after an overflow where it stops now; so two parameters which are one storage stop at the look, which is loud.
  2. **A changed place which is a pointer moves every place which is at an address** (`Area::Based`, `OuterBased`, `Address`), the step's own or one which tells where it is. `can_share` cannot tell this: the pointer of a record is no item of the program. SET and ALLOCATE come to each of their receivers, so one which waits without need stops for the same bytes (CHK-123).
- Hidden items are left out of what is changed (`is_held_item`). So one function serves `once` and `in-turn`, and asks for no dialect.
- "Can" and not "does": an item of LINKAGE can be the storage of an item of the program. So `DIVIDE 5 BY K GIVING C E(TN(2))` with TN in LINKAGE asks for TN(2) at the turn, and with K = 0 it does ON SIZE ERROR (CHK-061); `UNSTRING W ... INTO K EX(TN(3))` of GnuCOBOL with one piece goes on (CHK-114). An answer by real addresses would need a second rule.
- What is computed for a receiver alone (`Store::with`) needs no question about its bytes. It has the receiver itself, and an earlier receiver which gives that a value was itself read before (`ADD 1 TO TN(1) TN(1)`).
- `Late` of `shared.rs` is another question, whether a *pair* waits, and stays as it is. A test in `when.rs` holds the two together: for the statements of `a_receiver_of_arithmetic_is_known_at_its_turn` and MOVE, a pair with `second: n` which waits because of its own operation has `n >= first_at_turn`.

#### Statements which keep the look of today

Rule A needs to know that nothing moves unseen. `checks.rs` says it for each operation and end, `passes_over`, without `_`. **`false`: a place which is not there ends the run at the look, as now.** That is loud, never a wrong result.

| `false` for | Why |
| --- | --- |
| XML and JSON GENERATE and PARSE | the runtime finds COUNT IN and the items of the group while it writes; what it wrote can be a subscript of the next one (CHK-127) |
| INVOKE | the item of RETURNING is found when the method came back, which can have changed its subscript (CHK-126) |
| EXEC CICS, EXEC DLI | the options are found one by one in the runtime, behind what the command put into others |

All others are `true`: they have one place which is stored, or their steps are above, or they store nothing of the program before they have found all. EXEC SQL and the screen have no look before the statement, so the question does not come. The item of RETURNING of a CALL is not in the list at all (CHK-027).

#### The list by moments

`checks.rs` tells for each check when it is asked:

```rust
pub enum Moment { Before, Turn(usize) }

pub(crate) fn of_operation(operation, program) -> Option<Vec<Check>>          // as now: all of them
pub(crate) fn at(operation, program: &Program, moment: Moment) -> Vec<Check>  // those of one moment, in the same order
```

- Both come from one walk over the operation. `List` has the moment of what is added now; the arms of the operations with steps set it before each step: `Turn(n)` if `n >= first_at_turn(operation)`, else `Before`. The list keeps its order. All other arms never set it. So a check cannot be in one list and missing in the other.
- `undefined::used_at(program, operation, moment)` is `used` over `at`: the same for what a MOVE carries and for the bytes which it cuts off. `number_uses` belongs to `Before`. `used` stays for Java.
- What `moved_on` leaves out of the looks stays left out at a turn: the characters which STRING and UNSTRING only move.
- `unknown::checked(operation, program, moment)` gets the moment; only `run` and compiled programs call it.
- The lists which the recorder of `run` compares with (`memory.listed`) stay whole. It asks what was read and not when, so `unlisted.tsv` gets no line. If `flow_trace` wants one, that is a defect of the change.

#### `run`

1. `check_all` and `check_known` find each place with `range_if_there` and go on with the next one if it is not there; for an operation or end with `passes_over` `false` with `range`, as now. `range_if_there` is `pub(crate)`.
2. `operation` asks `used_at(.., Before)` and `checked(.., Before)`, undefined bytes first, as now.
3. `look_at_turn(operation, n)` is new: nothing if `n < first_at_turn(operation)`; else `check_all(used_at(.., Turn(n)))`, then `check_known(checked(.., Turn(n)))`, each if there are such bytes at all.
4. It stands directly before `shares_late(n)`, at each of its places: the loop of MOVE, `compute`, `divide` and the division with a limited quotient; and where there is no pair at a turn: in `point` and `allocate` before each `put_address`; in `tally` before each counter; in `unstring` for each field behind `has_more` and the reading again, and before the item of TALLYING; in `string` before each item. These functions get the operation for it. **Bytes first, then the pair, then the place itself**: the order of Java's `shares_late`, which calls `look_late` first.
   - The remainder is looked at only where control comes to it, so behind the test of the quotient.
   - Nothing is asked for a receiver after a size error of the value, as `compute` has returned.
5. `first_at_turn` is computed once for each operation, and only if it has two steps or more and there are undefined or unknown bytes when it begins. None can come up later in it: a MOVE only moves on what is there.
6. The place which is compared with zero in `condition` is found with `range_if_there` too.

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

`forget_changed` and `forget_places` have the rule already: a place which is not there forgets all marks of the program.

#### Compiled programs

1. `check_used` and `check_known` of `emit/undefined.rs` write **one `if_there` for each place**, and in it the call of `cbl_used` or `cbl_known`. One for the whole list would hide the next place behind the first one which is missing (CHK-062). The question whether there are such bytes at all stays around the list. A place which is always there has the code of now.
2. `look_at_turn(operation, n)` of `Gen` is as in `run`, and stands directly before each `shares_late(&mut late, n)`: in MOVE, `Compute` and twice in each of the two divisions; before each `put_address` of `Point` and `Allocate`; before each `cbl_inspect_tallied`; in `unstring` before the `cbl_unstring_field` of a field, behind `cbl_unstring_more` and `cbl_unstring_again`, and before the `cbl_unstring_count` of TALLYING; in `string` before the source of each item. `cbl_ask` forgets a fault which is pending; there is none at these places, as each is behind `cbl_computed` or before anything is computed. Compiled programs meet INSPECT, STRING and UNSTRING of GnuCOBOL with unknown bytes after EXEC SQL alone (CHK-116).
3. `Compute` is not written inline if `follows_not_known` and `first_at_turn` is a receiver of it. With undefined bytes nothing is inline already (`inlines`).
4. `forget` asks with `if_there` too. If a place is not there, it calls `forget_own` and leaves the rest of the list, as `forget_changed` of `run`. Without this the statement still ends for the place behind the corrected look (CHK-079, 080). `if_there` gets a second closure for this, what to do if a place is not there; the other callers give an empty one.
5. `is_routine_called` finds the name with `if_there`; not there is "no routine" (CHK-075).
6. `check_known_given` of `emit/library.rs`: the same `if_there` for each argument (CHK-070).
7. `before_condition` with `cbl_used_with_zero`: `if_there`.
8. The code size grows only in programs which have these looks at all, and only for places with a number, a parameter or an address.

What stays: an item without an address or argument behind a size error ends a compiled program without any look (`cbl_based` is not skipped, CALLS-889, SHS-061, CHK-056), and a function in a subscript which fails ends it (SHS-127).

#### Java

Java shows a wrong result where B is missing. This is corrected in the commit of `run`, as both take `first_at_turn`:

1. `receivers` of `looks.rs` goes; `Turn` has the number of a step and takes its places from `checks::at(.., Turn(n))`, so it can have the three places of a field, or a counter with its number. `turns_of` asks `first_at_turn` in place of `when::known` for each receiver. It keeps `sent` (a sender which GnuCOBOL reads again) and `Divide` with `bytes: false`.
   - For one operation of MOVE or arithmetic the answers are those of today. In a statement with several, a receiver which only an earlier *operation* moves is looked at before its own operation, which is behind that one: the same storage, the same result.
2. `turns_of` takes `inspectStatement`, `unstringStatement` and `stringStatement` too. They stay without looks of their own for each operation (`has_own_looks`), but `waits` leaves out what has a turn, and `inspect`, `unstring` and `string_by_items` set `moving`.
3. `look_late(n)` stands: in `tally` before the statement which adds to counter n (for counters which are one sum, before the sum, with the first number of it); in `piece` inside `if (pieces.hasNext())`, before its places are found, so the short form without that `if` is not taken for a field with a turn; before the item of TALLYING; in `string_by_items` before item n. A STRING with a step which waits is written by `string_by_items`.
4. **INSPECT with TALLYING and REPLACING of GnuCOBOL has two operations**, and Java looks at both before the statement. The looks of `Replace` stand behind the `Tally` (CHK-117).
5. `point_to` calls `look_late` already; question 2 gives it the turns (CHK-118 to 122). ALLOCATE goes the same way.
6. Java refuses STRING of GnuCOBOL where INTO changes what tells where an item is (`no_later_place`, CHK-109). That stays.

Two defects of Java are no part of this: it stops where `STRING` or `UNSTRING` does not come to an item (CALLS-1221, 1222, CHK-063 to 066), and it does ON SIZE ERROR in `COMPUTE C = E(K) + 1 / K` of Micro Focus, where E(K) is come to first (CHK-059).

**Two faults at one turn:** `run` and compiled programs ask for the bytes and then find the place. Java finds a missing parameter first, by the order in [calls.md](calls.md), "At a turn". Both stop; which fault is named can differ. No program of the rows has it.

#### Old and new

| Statement, while some bytes are not known or undefined | `run` and compiled, old | New |
| --- | --- | --- |
| `ADD 1 TO K E(K)`, K = 0, also SUBTRACT, MULTIPLY, DIVIDE INTO | stops: a subscript of E is 0 | goes on |
| `SUBTRACT 1 FROM K TN(K)`, K = 2, TN(1) known, TN(2) not; `COMPUTE K E(TN(K)) = 2`, `MOVE 2 TO K E(TN(K))` and REMAINDER alike | stops for the TN of the old K | goes on |
| `MOVE 2 TO TN(1) E(TN(1))`, TN(1) not known before | stops for TN | goes on: the statement gives it a value first |
| `COMPUTE C = 1 / K + E(K) ON SIZE ERROR`, K = 0, and a bad count, part or digit there; a missing address in `run` alone | stops for the bad place | ON SIZE ERROR |
| `STRING "abcdef" E(K) DELIMITED BY SIZE INTO A`, A of 3 characters, K = 0 | stops: a subscript of E is 0 | overflow, goes on |
| `CALL "NOSUCH" USING E(K) ON EXCEPTION`, K = 0 | stops | ON EXCEPTION |
| GnuCOBOL: `INSPECT W TALLYING K FOR ALL "b" TN(K) FOR ALL "a"`, `UNSTRING W ... INTO K EX(TN(K))`, `INTO K A` with `TALLYING IN`, `DELIMITER IN` or `COUNT IN` by TN(K), STRING into K; the TN of the new K known, that of the old not | stops for the old TN, or for the subscript 0; Java too for the bytes | goes on |
| `SET ADDRESS OF NM E(TN(1)) TO ADDRESS OF OLD`, TN in NM, known only in OLD | stops for TN, or as NM has no address | goes on |
| `FUNCTION RANDOM` in a subscript | the sequence has other numbers | the numbers of a run without such bytes |
| **`ADD 1 TO K TN(K)`, K = 1, TN(2) not known, binary**; SUBTRACT, MULTIPLY, DIVIDE INTO alike | **goes on with what is in the bytes: a wrong result without a word** | **stops**: TN is used, but what is in it is not known (or: READ left it undefined) |
| **GnuCOBOL: INSPECT TALLYING and UNSTRING TALLYING as above, the TN of the new K not known** | **goes on, in Java also with K = 0** | **stops** for TN |
| **Micro Focus: `SET ADDRESS OF NM E(TN(1) + 1) TO PT`, PT at new memory** | **goes on if NM had an address, in Java always** | **stops** for TN |
| `COMPUTE K E(TN(K)) = 2`, `MOVE`, REMAINDER, the TN of the new K not known | stops: a subscript of E is 0, or 8224 | stops for TN |
| `COMPUTE C = 1 / K + E(K)` without ON SIZE ERROR | stops for the subscript | stops for the division by zero |

Only the rows in bold newly stop programs. For ADD and the like: Micro Focus with new memory of `CBL_ALLOC_MEM`, IBM after a shorter record, with `COMP`, `COMP-5` and the like, and GnuCOBOL with `rest = "unknown"` also for `DISPLAY`. Micro Focus and IBM stopped already for `DISPLAY` and `COMP-3`, with "does not have a valid number in it". Way out: give the item a value before the statement. For new memory `UCA072=unguaranteed` takes the bytes as x"00".

What turns the looks on, and how far they reach:

| Marks | From | Places which are looked for | Rows |
| --- | --- | --- | --- |
| not known | new memory of `CBL_ALLOC_MEM` | any item of the program, until all of it is filled or freed | CHK-029 to 077 |
| | a copy of the SQLCA without a row count, also with GnuCOBOL (CHK-116); INTO of a PL/SQL block after an exception; `UNSAFE_NULL=YES` | any item | CHK-091 to 093 |
| | `rest = "unknown"` (`run`, Java) | any item | CALLS-1220 to 1231, 1364, 1365, CHK-094, 099 to 115, 117 |
| | the answer area of a service program of OpenTP1 (`run`) | any item | CHK-095 |
| undefined | a shorter record of IBM; HOSTFD | only items in the record | CHK-075, 078 to 089, 098 |
| | `ACCEPT ... FROM ENVIRONMENT` without the variable | only items in the storage of the receiver | CHK-090 |
| | a `RELATIVE KEY`, JSON-STATUS, the status of a routine for files, the result of a user function | only that item | none: it has no subscript, so it can always be found |

#### What the user is told

- [calls.md](../docs/using/calls.md), "Where run stops and Java goes on": the part goes, in en, zh and ja, with the two links to it. What is left of it, that a compiled program refuses `rest = "unknown"`, goes to the paragraph before the table of that page. Its line "the same with 1 in `K`" is wrong for Micro Focus with binary items: they went on.
- [other-results.md](../docs/using/other-results.md) gets two lines in its table and a part "Receivers and subscripts while bytes are not known" with the table "Old and new" in the words of a user, who is affected, the way out, and the example `LOOKS`, which now shows `size error` and `after` in each way.
- The tests go with them: `the_guide` of `looks.rs` (CALLS-1249) and the test of `unspecified.rs` for CALLS-1369 read the example from the new place.
- [design/calls.md](calls.md): the line on `run` under "Not yet" and the one under "At a turn" go. The rows CALLS-1220, 1223, 1227, 1230, 1231, 1364 and 1365 become `ok`; 1221 stays `defect` for Java alone; 1236 loses its line of `differences.tsv` (`looks_at_new_memory`). In `looks.rs` their rows go from `Design` to `Run`, and `Design` goes if none is left.
- No compatibility table names this.

#### Order of the work

The three commits stand on the one which brings `if_there` and `range_if_there` ([shared-storage.md](shared-storage.md)).

1. **`run` and Java**: `first_at_turn`, `passes_over`, `Moment`, `run`, and the part "Java". The cases of CHK-029 to 128 come here, with `compiled wrong` where the table has a defect.
2. **Compiled programs**: these become `yes`.
3. **The probe**, section 7. Last, or its list of differences is written twice.

`Changed-results:` names `looks.rs::looks_at_new_memory` and what else `results_of_run` tells.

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

**Not yet built.** Each statement of `generated.rs` meets each place which cannot be found, while some bytes are not known; and each statement which moves its own receiver meets known and unknown bytes. A check which one way forgets is a difference between the three. One which the shared list forgets is the same in all three, so `run` is also compared with what is certain without a list.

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
- The marks: Micro Focus calls `CBL_ALLOC_MEM` and puts nothing into the memory; no record is set to it, as Java refuses that in a program which is called. IBM reads a record of 1 byte into an area of 40, and the item of each number fault but `NoAddress` and `NotPassed` is in that record; these two cannot be, so with IBM they say nothing about the look, or the look would leave it out. GnuCOBOL has none.
- For IBM `BadPart` and `BadCount` are in the record too, the part and the group with its count behind the table, or the look leaves them out; the count itself is given its 9 before the statement.
- `NoAddress` of Micro Focus has `$SET STICKY-LINKAGE"2"` as the first line of its source, or Java refuses the program. `together` puts only snippets with the same first line into one source.
- `{s}` and `{t}` each, one snippet for each statement, side and fault, no seed: for `{t}` of `STATEMENTS` 41 x 6, for `{s}` 18 x 6, for `NUMBER_STATEMENTS` 45 x 4, so 534 for each dialect and 1602 in all. The other operand is `Alone` and valid.
- `LATE` is a new table beside the two, statements which need not come to their item, for the number faults: `COMPUTE R = 1 / Z0 + {t} ON SIZE ERROR ...`, `IF Z0 = 1 AND {t} = 1 DISPLAY 'YES' END-IF`, `STRING 'abcdef' {t} DELIMITED BY SIZE INTO X3`, `UNSTRING X1 DELIMITED BY ',' INTO Y1 {t}`, `CALL 'NOSUCH' USING {t} ON EXCEPTION ...`. 5 x 4 for each dialect.
- The name is `<dialect> <statement> <T or S> <fault>`, and ` after memory` or ` after a short record`.

**Bytes.** `TURNS`, for Micro Focus (new memory) and IBM (a shorter record), TN binary, E `PIC 9 OCCURS 3`, EX `PIC X OCCURS 3`; and for GnuCOBOL with a copy of the SQLCA, as below:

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
| tallying | `INSPECT 'aab' TALLYING K FOR ALL 'b' TN (K) FOR ALL 'a'`, of an item | 1, 2 |
| unstring | `UNSTRING X2 DELIMITED BY ',' INTO K EX (TN (K))`, X2 is `2,7` | 1, 2 |
| delimiter | the same `INTO K Y1 DELIMITER IN EX (TN (K))`, X2 is `2,7,` | 1, 2 |
| count | the same `INTO K Y1 COUNT IN E (TN (K))` | 1, 2 |
| unstring-tallying | the same `INTO K Y1 TALLYING IN TN (K)` | 1, 2 |
| string | `STRING '2' EX (TN (K)) DELIMITED BY SIZE INTO KX`, K redefines the first character of KX | 1, 2 |

Each with the old and the new TN given a value or not: 14 x 4 for each dialect, `<dialect> turn-<name> old|new|both|none`. For Micro Focus the program has `STICKY-LINKAGE"2"` too, as its table is on the memory.

- **Which TN decides**: the new one. For the last six with Micro Focus and IBM, which find their operands once, it is the old one.
- **The own bytes of an operand** are what decides in add to divide, tallying and unstring-tallying; in the others it is a subscript or a part. `string`, `unstring`, `delimiter`, `count`, `part` and `move` have none, as they only write or only move the item.
- **SET ADDRESS OF**, Micro Focus: `SET ADDRESS OF NM PX (TN (1)) TO ADDRESS OF OLD` (PX is a table of pointers), and `TO PT` with new memory, NM without an address before, with one where TN(1) is known, and with one where it is not: 6 programs `MF turn-address ...`. The TN at the new address decides.
- **GnuCOBOL**: a source with EXEC SQL is left out by `three_ways`, a description of the input is not given there, and GnuCOBOL has nothing else which leaves bytes unknown. So its 14 x 4 programs run in a test of their own, `turns_of_gnucobol` in `unspecified.rs`, with `rest = "unknown"` for `run` and Java and with a copy of the SQLCA for `run` and compiled programs; both take the texts from `TURNS`. STRING is left out for Java, which refuses it.
- **What cannot be tried**: counts (OCCURS DEPENDING ON) of `Fault` for GnuCOBOL with marks, for the same reason; ALLOCATE in IBM, which leaves nothing unknown behind it. Both have rows (CHK-112, 122).

**Three tests:**

1. `three_ways` takes all of them as it takes the others (TWC-046). A known difference gets a line in `differences.tsv` with the whole name and its cause, never one with `*`: a `*` would also hide the next defect of that statement. No snippet of `TURNS` may have one. Expected are lines for STRING and UNSTRING of `LATE` in Java, for `NoAddress` and `NotPassed` behind a size error in compiled programs, and for `CALL ... RETURNING` in Java. The words of Java for a record without an address go into `messages.tsv`, one line.
2. `marks_change_nothing`, new in `three_ways.rs`, only with `run`: each snippet of `Fault` and `LATE` of Micro Focus and IBM runs also without its marks. Output, status and the message without its position have to be the same (TWC-047). It runs whole each time: about 2200 programs, as `results_of_run` does 42000 in 100 seconds.
3. `a_turn_asks_for_the_new_place`, new, only with `run`: a snippet of `TURNS` goes on if and only if the TN which decides was given a value; else the message has `TN is used, but` (TWC-048).

Tried by hand with the build before this change: 2 finds the defect of rule A (`1 / Z0 + {t}` with `Zero`, both dialects), and 3 fails for `old` and `new` of each arithmetic statement and of MOVE, 28 of 56 for Micro Focus and IBM; of the statements for characters it fails for GnuCOBOL alone.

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
- Two faults at one turn: Java can name the other one (section 5, "Java").
- XML and JSON GENERATE with a COUNT IN whose subscript is moved by the text which was written: `run` and compiled programs use the subscript without a look, Java finds the item before (CHK-127).
- Not looked at: the cells with `?` of `Allocate`, `Free`, `Outside`, `Cancel`, `Pause` and `Markup`. They are for checks which are not in the list yet.
