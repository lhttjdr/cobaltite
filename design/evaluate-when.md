# When a statement finds its operands

Cases: [cases/evaluate-when.tsv](cases/evaluate-when.tsv). STRING, UNSTRING and INSPECT have their own page, [string-subscripts.md](string-subscripts.md).

## 1. Purpose and limits

A statement can change, by itself, what one of its later operands depends on: `MOVE C(I) TO I G`. **One place in `cobaltite-ir` says for each statement whether subscripts, reference modification, lengths and values are found once at the start or at the time of use. The lowerer holds what has to be found before, so `run`, compiled programs and Java get the same operations.**

Built are the parts for STRING, UNSTRING and INSPECT (`crates/cobaltite-ir/src/held.rs`) and for the item after RETURNING. The type `When` and the one place are not yet built. Section 4 says what each statement does now. Two places of the executors still decide for themselves until section 7 is done: RETURNING in all three, and `is_taken` in `sent.rs` of Java.

Others have:

- which checks an operation has, and their order: [checks-of-operations.md](checks-of-operations.md);
- operands which share storage without a subscript between them: `Operation::Shares` and the guide on [overlapping operands](../docs/using/overlapping-operands.md).

## 2. Parts

| File | Now | With the one place |
| --- | --- | --- |
| `when.rs` in `cobaltite-ir` | not there yet | `When`, the answer for each statement, what each operation is sent and changes, and the check of the finished list |
| `crates/cobaltite-ir/src/held.rs` | holds for STRING, UNSTRING, INSPECT, each with its own decision | the only code which holds, asked by `when.rs` |
| `crates/cobaltite-ir/src/statements.rs`, `searching.rs`, `strings.rs`, `objects.rs` | lower a statement to one or several operations, and each decides by its shape when an operand is found | ask `held.rs` to hold an operand before the first operation is added |
| `cobaltite-interp`, `cobaltite-llvm`, `cobaltite-java` | find a place where the operation uses it; RETURNING is held in each of them | find a place where the operation uses it, and hold nothing |

## 3. Data

```rust
pub enum When {
    /// Before the statement changes anything.
    Once,
    /// At its own turn, just before it is used or stored, and in each round or test again.
    Late,
}

/// The statements whose operands one of them can change for another.
pub enum Statement { Move, MoveCorresponding, Arithmetic, ArithmeticCorresponding, Set, Initialize, Search, Perform,
    Into, From, Characters, Call, Command, Others, Single }

/// `is_plain`: an item without a subscript and without reference modification.
pub enum Role { Sent { is_plain: bool }, Received }

impl Statement {
    /// By the name of the node. `None` is an internal error when the statement is lowered.
    fn of(statement: &Tree) -> Option<Statement>;
}
/// What the page wants, and the page.
fn wanted(statement: Statement, role: Role, rules: &Rules) -> (When, &'static str);
/// What an operation is sent, and what it changes.
fn operands(operation: &Operation) -> (Vec<&Place>, Vec<&Place>);
```

- `wanted` is a `match` on the statement, and in each arm a `match` on the role. Neither has a `_`, and they are nested, as clippy's `wildcard_enum_match_arm`, which the file denies, does not look into a `match` on a pair. `operands` is a `match` on the operation without `_`. A new statement in the type, role or operation does not compile without an answer.
- `Statement::of` is a `match` on names, which the compiler cannot check. A statement with a name it does not have is an internal error when it is lowered, and a unit test goes through all names in `lower_statement_itself`.
- `Single` is for a statement with one place and nothing that is changed before it is used. `From` is WRITE, REWRITE and RELEASE: they are not `Single`, as FROM is a MOVE before them.
- `wanted` takes the rules, as the dialects differ. The rule `run.string-subscripts` stays for the three statements it is about. A second rule, `run.sender-subscripts`, has `once` (MF, IBM, ISO 1985, RM/COBOL) and `in-turn` (GC, measured) for SET, arithmetic with one item sent, ADD and SUBTRACT CORRESPONDING, INITIALIZE and SEARCH VARYING.

### What is held

| What a receiver changes | What is held | Where |
| --- | --- | --- |
| Only what tells where the sender is, or how long: subscript, position, length, the item after DEPENDING ON | These numbers, each in a hidden item; the sender is read where it is | `hold`, as for STRING |
| Bytes of the sender itself, or both | Its bytes, copied as characters, which changes none of them | a hidden item as long as the longest sender |

- **A value is held as its bytes, never as a number.** The place in the hidden item has the kind of the sender (its PICTURE, USAGE and sign), its size, and its length of the beginning where it has an OCCURS DEPENDING ON. So a group gets the sign, the half bytes and characters which are no digits as they were, and a number is read from them by the rules of the sender, with the same message where it is not valid.
- A part with a length is copied alone, as a parameter can be shorter than its description says.
- **The first operation reads the sender where it is**: nothing is changed yet.
- **The check of shared storage (URR061) keeps the original place.** The lowerer remembers of which item a hidden one is the copy; `Operation::Shares` compares that place, with the held subscript, and not the copy. A receiver whose subscript an earlier operation of the same MOVE changes is looked at when its turn comes, as within one operation.
- In a recursive program a hidden item belongs to the call.

## 4. The statements

The general rule is that of ANSI X3.23-1985, IV-18: subscripts and reference modification are evaluated "only once as the first operation of the execution of that statement", "unless otherwise specified by the rules for a statement". Enterprise COBOL 6.4 has it on p. 67, RM/COBOL 12 in its Language Reference, PDF p. 195. Micro Focus does not repeat it ([search](../docs/evidence/README.md#subscript-of-returning)).

What the tables say of ISO 1985 counts for RM/COBOL too: its Language Reference 12 has the general rule (PDF p. 195) and that of SET (PDF p. 423), and `run` gives the same results.

"Now" is what `run` does, and Java where a row of the table says so. Compiled programs are lowered from the same operations.

| Statement | Sent | Received | Page | Now |
| --- | --- | --- | --- | --- |
| MOVE | once, before the first receiver; its length too. GC reads a plain item again for each receiver | each at its turn | HRLHLHPDFA02; IBM p. 401; ANSI VI-103; measured | **wrong** if the receivers need several operations: a number and a group, edited, national. Refused if sender and subscript are in one record. **Wrong** with TRUNC"ACU", where COMP-5 receivers are stored last (refused in Java) |
| MOVE CORRESPONDING | each pair at its turn, as a MOVE of its own | the same | the same pages | right |
| ADD, SUBTRACT, MULTIPLY, DIVIDE, COMPUTE | once, in a temporary | each at its turn | HRLHLHDPF60RU032; ANSI VI-69 | right for MF, IBM, ISO 1985; **wrong for GC** with one item sent |
| DIVIDE REMAINDER | once | after the quotient is stored | HRLHLHPDF80E; IBM p. 338; ANSI VI-82 | right |
| ADD, SUBTRACT CORRESPONDING | the group once | the group once | general rule ([search](../docs/evidence/README.md#subscripts-by-the-general-rule)) | **wrong**: each pair at its turn; right for GC |
| SET TO, UP BY, DOWN BY | value of the beginning | each at its turn | HRLHLHPDFC03; IBM p. 442; ANSI VI-128 | **wrong**: the value is found again for each receiver; right for GC |
| SET condition-names | | each as a SET of its own | HRLHLHPDFC03; IBM p. 442 | right |
| SET of pointers | once | in the order of the statement | HRLHLHPDFC03 | right |
| SET of object references | once | in the order of the statement | HRLHLHPDFC03 | not looked at: one operation for each receiver |
| INITIALIZE | the item after BY: **not settled** where the statement changes its subscript | each identifier-1 at its turn, from left to right. Within one: **not settled** where the statement changes its subscript | HRLHLHPDF90B; IBM p. 352; ANSI VI-93; GC measured: for each item | **two answers**: BY a literal finds identifier-1 once, BY an item finds it for each elementary item |
| PERFORM VARYING, AFTER, UNTIL | each time | each time | HRLHLHPDFB01; IBM pp. 418-420; ANSI VI-113 | right |
| PERFORM TIMES | once | | HRLHLHPDFB01; ANSI VI-113 | right |
| SEARCH VARYING | | once | general rule ([search](../docs/evidence/README.md#subscripts-by-the-general-rule)) | **wrong**: at each step; right for GC |
| READ INTO, RETURN INTO | | after the record is there, before the move | HRLHLHPDFB02, HRLHLHPDFB04; IBM pp. 425, 431; ANSI VII-45 | right |
| WRITE, REWRITE, RELEASE | FROM: as a MOVE before the statement; ADVANCING after that MOVE | the record | HRLHLHPDFC0E; ANSI WRITE, general rule 3 | right |
| STRING, UNSTRING, INSPECT | once | once | [string-subscripts.md](string-subscripts.md) | right |
| CALL, INVOKE: arguments | once | | general rule | right by reading |
| CALL, INVOKE: RETURNING | | MF once before the CALL; IBM and GC when the program has come back | general rule; IBM pp. 323, 401; measured | right |
| EXEC CICS | once | once, before the command | CICS TS 5.3 Application Programming Guide, PDF p. 117: a command is a CALL of DFHEI1 | right; refused in Java |
| EXEC SQL, Pro*COBOL | no subscript of a host table | none | Pro*COBOL Programmer's Guide 19, 7.3.1.1 | does not apply |
| EXEC SQL, Db2 and OpenESQL | | | no page looked at yet | not looked at |
| SORT, MERGE, START, READ with KEY | | | | does not apply: no subscript of an operand which the statement changes |
| EVALUATE, IF | | | | does not apply: nothing is changed before the last operand is found |
| GENERATE | SOURCE and SUM as a MOVE for each printed item | | general rule | not looked at |
| RECEIVE | | once | general rule | right by reading |
| ACCEPT and DISPLAY of a screen, XML, JSON, EXEC DLI, ALLOCATE | once | once | general rule | not looked at |
| All others | one place, or nothing is changed before the last use | | | no difference |

### The operations

| Operations | When their operands are found |
| --- | --- |
| `Move`, `Compute`, `Divide`, `Point`, `Allocate` | what is sent once; each receiver just before it is stored |
| `String`, `Unstring`, `Tally`, `Replace`, `Convert` | what can change is held before |
| `Receive`, `End::Call`, `End::Cics`, `End::Dli`, `End::Invoke` | arguments and the place of the message before anything is changed; RETURNING by the dialect |
| `Switch`, `Perform`, `Debug` at the end of a block | at the moment of the end |
| `Branch` | each time the condition is tested |
| `AcceptOnScreen`, `DisplayOnScreen`, `CallForScreen`, `Markup`, `XmlEvent`, `Sql` | not looked at; each gets its answer with the code |
| `Accept`, `Display`, `Pause`, `SetObject`, `SetClass`, `PointBy`, `Free`, `Fill`, `Outside`, `Send`, `SwitchPaths`, `MessageCount`, `Purge`, `Cancel`, `SortTable`, `Print`, `Start`, `Read`, `Leave`, `Stop` | one place is changed at most, after all is found: `Single` |
| `Write`, `Rewrite`, `Release` | after the `Move` of FROM, so the lines of ADVANCING are those which the record then has |
| `Count`, `Unlock`, `FreeRecordLocks`, `ForgetException`, `CheckOccurrences`, `Switch` of the operations, `Alter`, `Open`, `Close`, `PrintPage`, `Shares`, `Fail`, `SaveFrame`, `RestoreFrame`, `Delete`, `SortBegin`, `SortUsing`, `SortRecords`, `SortGiving`, `SortDeclared`, `SortEnd`, `Return`, `Jump`, `Altered`, `End::Return`, `Declare`, `StopSort` | they have no operand of the statement which another could change: `Single` |

An operation is right by itself. **A result is wrong where one statement becomes several operations**: the second finds again what the first has changed.

## 5. Steps

1. `lower_statement` notes which statement it is, by `Statement::of`. A statement inside another one has a note of its own.
2. Before the first operation: does an operand whose answer is `Once` depend on a place which an operation before its own changes? `held.rs` answers by the addresses, as for STRING. Only then it is held.
3. If it does, what section 3 says goes into hidden items, before the first operation.
4. If a receiver goes through a number of its own (COMP-5 with TRUNC"ACU", RETURN-CODE of an untold size) and what is in one receiver tells where another one is, there is one operation for each receiver, in the order of the statement. Otherwise these come after the others, as one group.
5. Checks of shared storage stand behind what is held, as `check_after_held` does.
6. **The check of the finished list, for every statement, when it is lowered:** `add`, through which every operation goes, notes the operation. At the end of the statement each operation is compared with what those before it changed. If one is sent such a place, or finds a place by it, and `wanted` says `Once`, that is an internal error with the name of the operand and the page, and the program is refused. No program should get it: it shows a gap in steps 2 to 4 instead of a wrong result.
   - Hidden items are left out: they are no operands of the statement.
   - `Shares` changes nothing, and so does not need `add`.

**No cost without a dependency.** A statement with no operand that depends on an earlier receiver keeps its operations, their number and their grouping. Items of LINKAGE count as dependent only where one of the two is at an unknown address and the other could be there.

## 6. Decisions

- **The lowerer holds, not the three executors.** What is held in each of them has to be written three times.
- **The order of the receivers is that of the statement.** One operation finds each of its receivers just before it stores it, so receivers of one kind stay together. A receiver which goes through a number of its own comes after the others only if no receiver tells where another one is (step 4).
- **MOVE CORRESPONDING is late, ADD and SUBTRACT CORRESPONDING are once.** Only the page of MOVE says that each pair is as a statement of its own. The draft FCD 2010 of ISO says once for all of them; it counts for no dialect here.
- **INITIALIZE with a subscript which is in what it changes is a registered point.** HRLHLHPDF90B, IBM p. 352 and ANSI VI-93 have a series of implicit MOVE statements: by them identifier-1 and the item after BY are found for each, by the general rule once. No page decides. The point is refused by default, only where a subscript, a position or a length of identifier-1 or of the item after BY is in what the statement changes before; `unguaranteed` finds it at the turn of each implicit MOVE, with a warning. GC has its measured value. Each identifier-1 at its turn is no part of the point: the order of the statement tells it.
- **SEARCH VARYING is once** by the general rule: its page says when the item is counted up, and nothing of its subscript. For ADD and SUBTRACT CORRESPONDING the pages say "separately for each pair" of ROUNDED and the size error only.
- **A sender which shares storage with a receiver stays the point URR061** for MF and IBM, also where it is held and where an earlier receiver brings the later one there. ISO 1985 calls the result undefined (VI-69), and Cobaltite does not look at it there: the MOVE runs.
- **GnuCOBOL is measured** (cobc 3.2, `-std=default`): an item which is sent is read again for each result in ADD, SUBTRACT, MULTIPLY and DIVIDE without GIVING. A sum, GIVING and COMPUTE are computed once.

## 7. What falls away

- `holds_returning_subscripts` and the code of the three executors which holds the subscripts of RETURNING.
- `add_with_held`, `add_tally` and `add_tally_and_replace` as places which decide; they stay as the way to hold.
- The refusal "moving … to itself or to what is in the same record, and to groups as well": the sender is held.
- The part of `crates/cobaltite-java/src/sent.rs` which asks whether a sender is taken before it is changed.

## 8. Refusals

| Where | What | Why |
| --- | --- | --- |
| MOVE, MF and IBM | A sender which is no text goes to itself or its record, and then its characters to an item which shares storage with it (WHN-100) | Characters go one by one there, and what is there then is sent: no copy has that |
| MOVE, MF | A function whose argument the MOVE changes, where the receivers get their values one by one (WHN-101) | Not yet: the text of a function is not held |
| INITIALIZE, all but GC | The registered point of section 6 | No page |
| Java | A sender which the MOVE changes and READ can leave undefined | Not yet: the marks of undefined bytes do not go with a copy |
| Java | TRUNC"ACU" with COMP-5 | As before, the rule `run.comp-5-moves` |

Those of [string-subscripts.md](string-subscripts.md) stay, and count for each statement which holds: a dialect without a value for the rule, and a function which cannot be held.

## 9. Programs which must keep running

The rows `no-test` of the table, and these, which have tests:

- MOVE: NUM-047, NUM-048, CALLS-560 to CALLS-567. Arithmetic: NUM-114, NUM-215, NUM-216.
- PERFORM: CTL-111, CTL-112. READ INTO: FILES-062.
- RETURNING: CALLS-161, GIV-052 to GIV-056.
- STRING, UNSTRING, INSPECT: STF-071, STF-097, STF-242 to STF-244, STF-248, all rows of `design/cases/string-subscripts.tsv`, INS-002 to INS-018.
- Undefined items: CHK-013.

**Programs whose result changes, and who tells it.** A page `docs/using/move-subscripts.md` (en, zh, ja) with the old and the new result and an example which a test runs goes with MOVE; SET, CORRESPONDING, SEARCH VARYING, INITIALIZE and the arithmetic of GC get theirs with the code. Each has a line in `docs/using/other-results.md` and `Changed-results:` lines in the commit.

- Another result: MOVE to receivers of several kinds (all dialects), TRUNC"ACU" (MF), SET, ADD and SUBTRACT CORRESPONDING, SEARCH VARYING (MF, IBM, ISO 1985, RM/COBOL), arithmetic with one item sent (GC).
- Runs now, was refused or stopped: WHN-010, WHN-019, WHN-092 to WHN-097, WHN-102, WHN-103, NUM-529 and NUM-580 in Java.
- Stops or is refused now, ran before: WHN-091 (URR061), WHN-101, and INITIALIZE by the registered point.

A program without a dependent operand keeps its operations as they are. The list of results of run ([three-ways.md](three-ways.md)) shows it.

## 10. Known limits

- Until SET, CORRESPONDING, SEARCH VARYING, INITIALIZE and the arithmetic of GC are held, `When` has a third answer, `NotYetOnce`, which names the page and which the check of the finished list passes over. It goes with the last of them.
- Whether an operand depends on what is changed is asked of the addresses, with the limits of [string-subscripts.md](string-subscripts.md#known-limits).
- The time of a user function with side effects in a receiver is not settled here: MUF-132.
- Screens, XML, JSON, EXEC DLI, ALLOCATE with several places, parameterized sections and SET of object references have rows without a test, as nobody has looked at them yet.
