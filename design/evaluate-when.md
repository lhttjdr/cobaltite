# When a statement finds its operands

Cases: [cases/evaluate-when.tsv](cases/evaluate-when.tsv). STRING, UNSTRING and INSPECT have their own page, [string-subscripts.md](string-subscripts.md).

## 1. Purpose and limits

A statement can change, by itself, what one of its later operands depends on: `MOVE C(I) TO I G`. **One place in `cobaltite-ir` says for each statement whether subscripts, reference modification, lengths and values are found once at the start or at the time of use. The lowerer holds what has to be found before, so `run`, compiled programs and Java get the same operations and cannot differ.**

Built are the parts for STRING, UNSTRING and INSPECT (`crates/cobaltite-ir/src/held.rs`) and for the item after RETURNING. The type `When` and the one place are not yet built. Section 4 says what each statement does now.

Others have:

- which checks an operation has, and their order: [checks-of-operations.md](checks-of-operations.md);
- operands which share storage without a subscript between them: `Operation::Shares` and the guide on [overlapping operands](../docs/using/overlapping-operands.md).

## 2. Parts

| File | Now | With the one place |
| --- | --- | --- |
| `when.rs` in `cobaltite-ir` | not there yet | `When`, the answer for each statement and for each operation |
| `crates/cobaltite-ir/src/held.rs` | holds for STRING, UNSTRING, INSPECT, each with its own decision | the only code which holds, asked by `when.rs` |
| `crates/cobaltite-ir/src/statements.rs`, `searching.rs`, `strings.rs`, `objects.rs` | lower a statement to one or several operations, and each decides by its shape when an operand is found | hand the operations of a statement to `held.rs` before they are added |
| `cobaltite-interp`, `cobaltite-llvm`, `cobaltite-java` | find a place where the operation uses it; RETURNING is held in each of them | find a place where the operation uses it, and hold nothing |

## 3. Data

```rust
pub enum When {
    /// Before the statement changes anything.
    Once,
    /// At its own turn, just before it is used or stored.
    Late,
    /// In each round or test again.
    Each,
}
pub struct Answer { pub when: When, pub page: &'static str }

/// The statements which have more than one place, or a place and a value.
pub enum Statement { Move, MoveCorresponding, Arithmetic, ArithmeticCorresponding, Divide, SetTo, SetBy, SetTrue, SetObject,
    SetAddress, Initialize, Search, PerformVarying, PerformTimes, Into, String, Unstring, Inspect, Call, Command, Screen, Markup, Allocate, Single }
pub enum Role { Sent, Received, Group, Counted, Argument, Returned }

/// What the page wants.
pub fn wanted(statement: Statement, role: Role, rules: &Rules) -> Answer;
/// When `run`, compiled programs and Java find the operands of this operation.
pub fn done(operation: &Operation, role: Role) -> When;
pub fn done_at_end(end: &End, role: Role) -> When;
```

- All three are a `match` without `_`, under `#![deny(clippy::wildcard_enum_match_arm)]`, as `crates/cobaltite-ir/src/checks.rs`. A new operation or statement does not compile without an answer.
- `Single` is for a statement with one place and nothing that is changed before it is used: no time makes a difference.
- A pair of statement and role which cannot be (`Search` with `Returned`) is an internal error, told by a test which goes through all pairs, and not a silent `Once`.
- `wanted` takes the rules, as the dialects differ. The rule `run.string-subscripts` stays for the three statements it is about. A second rule, `run.sender-subscripts`, has `once` (MF, IBM, ISO 1985, RM/COBOL) and `in-turn` (GC, measured) for SET, arithmetic with one item sent, ADD and SUBTRACT CORRESPONDING, INITIALIZE and SEARCH VARYING.

## 4. The statements

The general rule is that of ANSI X3.23-1985, IV-18: subscripts and reference modification are evaluated "only once as the first operation of the execution of that statement", "unless otherwise specified by the rules for a statement". Enterprise COBOL 6.4 has it on p. 67, RM/COBOL 12 in its Language Reference, PDF p. 195. Micro Focus does not repeat it ([search](../docs/evidence/README.md#subscript-of-returning)).

What the tables say of ISO 1985 counts for RM/COBOL too: its Language Reference 12 has the general rule (PDF p. 195) and that of SET (PDF p. 423), and `run` gives the same results.

"Now" is what `run` does, and Java where a row of the table says so. Compiled programs are lowered from the same operations.

| Statement | Sent | Received | Page | Now |
| --- | --- | --- | --- | --- |
| MOVE | once, before the first receiver; its length too | each at its turn | HRLHLHPDFA02; IBM p. 401; ANSI VI-103 | **wrong** if the receivers need several operations: a number and a group, edited, national. Refused if sender and subscript are in one record. **Wrong** with TRUNC"ACU", where COMP-5 receivers are stored last (refused in Java) |
| MOVE CORRESPONDING | each pair at its turn, as a MOVE of its own | the same | the same pages | right |
| ADD, SUBTRACT, MULTIPLY, DIVIDE, COMPUTE | once, in a temporary | each at its turn | HRLHLHDPF60RU032; ANSI VI-69 | right for MF, IBM, ISO 1985; **wrong for GC** with one item sent |
| DIVIDE REMAINDER | once | after the quotient is stored | HRLHLHPDF80E; IBM p. 338; ANSI VI-82 | right |
| ADD, SUBTRACT CORRESPONDING | the group once | the group once | general rule | **wrong**: each pair at its turn; right for GC |
| SET TO, UP BY, DOWN BY | value of the beginning | each at its turn | HRLHLHPDFC03; IBM p. 442; ANSI VI-128 | **wrong**: the value is found again for each receiver; right for GC |
| SET condition-names | | each as a SET of its own | HRLHLHPDFC03; IBM p. 442 | right |
| SET of pointers | once | in the order of the statement | HRLHLHPDFC03 | right |
| SET of object references | once | in the order of the statement | HRLHLHPDFC03 | not looked at: one operation for each receiver |
| INITIALIZE | the item after BY for each implicit MOVE | each identifier-1 once, at its turn | HRLHLHPDF90B; IBM p. 352; ANSI VI-93 | **two answers**: BY a literal finds identifier-1 once, BY an item finds it for each elementary item |
| PERFORM VARYING, AFTER, UNTIL | each time | each time | HRLHLHPDFB01; IBM pp. 418-420; ANSI VI-113 | right |
| PERFORM TIMES | once | | HRLHLHPDFB01; ANSI VI-113 | right |
| SEARCH VARYING | | once | general rule | **wrong**: at each step; right for GC |
| READ INTO, RETURN INTO | | after the record is there, before the move | HRLHLHPDFB02, HRLHLHPDFB04; IBM pp. 425, 431; ANSI VII-45 | right |
| STRING, UNSTRING, INSPECT | once | once | [string-subscripts.md](string-subscripts.md) | right |
| CALL, INVOKE: arguments | once | | general rule | right by reading |
| CALL, INVOKE: RETURNING | | MF once before the CALL; IBM and GC when the program has come back | general rule; IBM pp. 323, 401; measured | right |
| EXEC CICS | once | once, before the command | CICS TS 5.3 Application Programming Guide, PDF p. 117: a command is a CALL of DFHEI1 | right; refused in Java |
| EXEC SQL | no subscript of a host table | none | Pro*COBOL Programmer's Guide 19, 7.3.1.1 | no case can arise |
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
| `Accept`, `Display`, `Pause`, `SetObject`, `SetClass`, `PointBy`, `Free`, `Fill`, `Outside`, `Send`, `SwitchPaths`, `MessageCount`, `Purge`, `Cancel`, `SortTable`, `Release`, `Rewrite`, `Write`, `Print`, `Start`, `Read`, `Leave`, `Stop` | one place is changed at most, after all is found: `Single` |
| `Count`, `Unlock`, `FreeRecordLocks`, `ForgetException`, `CheckOccurrences`, `Switch` of the operations, `Alter`, `Open`, `Close`, `PrintPage`, `Shares`, `Fail`, `SaveFrame`, `RestoreFrame`, `Delete`, `SortBegin`, `SortUsing`, `SortRecords`, `SortGiving`, `SortDeclared`, `SortEnd`, `Return`, `Jump`, `Altered`, `End::Return`, `Declare`, `StopSort` | they have no operand of the statement which another could change: `Single` |

An operation is right by itself. **A result is wrong where one statement becomes several operations**: the second finds again what the first has changed.

## 5. Steps

1. The lowerer builds all operations of a statement in a list, with the role of each operand, and hands it over once.
2. For each operation after the first, and each operand in it whose answer is `Once`: does it depend on a place which an operation before it changes? `depends` and `shares` of `held.rs` answer, as for STRING.
3. If it does, what it depends on goes into hidden items before the first operation, and the operand computes with them. If a value is sent, and not only its subscript, the value is held.
4. Where the answer is `Late` and the operation finds the operand at once, there is one operation for each receiver, in the order of the statement.
5. Checks of shared storage stand behind what is held, as `check_after_held` does.
6. Without a dependent operand nothing is added.

## 6. Decisions

- **The lowerer holds, not the three executors.** What is held in each of them has to be written three times.
- **The order of the receivers is that of the statement.** Receivers of one kind are grouped into one operation only if no receiver holds what another depends on. TRUNC"ACU" and a RETURN-CODE whose size is not told keep their own number and lose their place at the end.
- **MOVE CORRESPONDING is late, ADD and SUBTRACT CORRESPONDING are once.** Only the page of MOVE says that each pair is as a statement of its own. The draft FCD 2010 of ISO says once for all of them; it counts for no dialect here.
- **INITIALIZE finds identifier-1 once, at its turn.** The implicit MOVEs of HRLHLHPDF90B go to the items inside "the data item referenced by identifier-1", so that item is there before the first of them. The item after BY is what each implicit MOVE sends, and so is found for each.
- **SEARCH VARYING is once** by the general rule: its page says when the item is counted up, and nothing of its subscript.
- **GnuCOBOL is measured** (cobc 3.2, `-std=default`): an item which is sent is read again for each result in ADD, SUBTRACT, MULTIPLY and DIVIDE without GIVING. A sum, GIVING and COMPUTE are computed once.

## 7. What falls away

- `holds_returning_subscripts` and the code of the three executors which holds the subscripts of RETURNING.
- `add_with_held`, `add_tally` and `add_tally_and_replace` as places which decide; they stay as the way to hold.
- The refusal "moving … to itself or to what is in the same record, and to groups as well": the sender is held.
- The part of `crates/cobaltite-java/src/sent.rs` which asks whether a sender is taken before it is changed.

## 8. Refusals

No new one. Those of [string-subscripts.md](string-subscripts.md) stay, and count for each statement which holds: a dialect without a value for the rule, and a function which cannot be held.

## 9. Programs which must keep running

The rows `no-test` of the table, and these, which have tests:

- MOVE: NUM-047, NUM-048, CALLS-560 to CALLS-567. Arithmetic: NUM-114, NUM-215, NUM-216.
- PERFORM: CTL-111, CTL-112. READ INTO: FILES-062.
- RETURNING: CALLS-161, GIV-052 to GIV-056.
- STRING, UNSTRING, INSPECT: STF-071, STF-097, STF-242 to STF-244, STF-248, all rows of `design/cases/string-subscripts.tsv`, INS-002 to INS-018.
- Undefined items: CHK-013.

A program without a dependent operand keeps its operations as they are. The list of results of run ([three-ways.md](three-ways.md)) shows it.

## 10. Known limits

- Whether an operand depends on what is changed is asked of the addresses, with the limits of [string-subscripts.md](string-subscripts.md#known-limits).
- The time of a user function with side effects in a receiver is not settled here: MUF-132.
- Screens, XML, JSON, EXEC DLI, ALLOCATE with several places, parameterized sections and SET of object references have rows without a test, as nobody has looked at them yet.
