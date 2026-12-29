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

1. The whole of `before`, in the order `Open`, `Defined`, `Known`, for each place of the operation, also for one which the statement then does not come to. So an undefined subscript of the third item of `UNSTRING` stops the run when there are only two pieces: subscripts are evaluated "only once, at the beginning of the execution" of `UNSTRING` (Language Reference of Enterprise COBOL 6.4, p. 471), `STRING` (p. 459) and `INSPECT` (p. 360). An argument which is missing is no use at the beginning, so it stops the run only where its bytes are come to. Nor is a place which cannot be found, because of its subscript, its part or the address of its record: it says nothing before the statement, and step 2 ends the run where the operation comes to it. Java does so by [calls.md](calls.md), "How Java looks at places" (CALLS-1100 to 1105, 1220 to 1228). `run` does not yet: while any bytes are marked as not known or undefined, it finds the place before the statement and ends the run (CALLS-1220, 1221, 1223, 1225, 1227), and it asks about a receiver whose subscript the statement changes with the old subscript (CALLS-1230, 1231). Compiled programs also stop for a place which is not come to while some byte is undefined (CALLS-1221); while none is, they do not look for it before the statement (CALLS-1105). They refuse a description with `rest = "unknown"` at their start (CALLS-1369).
2. For each place, where the operation comes to it: `Passed` or `Address`; the subscripts from the left, each evaluated with its own checks and then compared; `Count`; `Part`, the start and then the length; `Reach`; `Number` where the bytes are read as one.
3. The operands are done from the left, and then the receiving items one by one: a target is found after the one before it was filled.
4. `May` holds what is left out: the receiving items after a size error, the items of `UNSTRING` without a piece, those of `STRING` after an overflow, the right side of a division by zero, `INTO` at the end of the file.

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
- What the compiler cannot see, a line which is there and wrong, the comparisons of section 6 find in each test program; and `three_ways/generated.rs` makes each statement with each kind of item and with contents which are no number, undefined, without an address, and outside the table.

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
- Not looked at: the cells with `?` of `Allocate`, `Free`, `Outside`, `Cancel`, `Pause` and `Markup`. They are for checks which are not in the list yet.
