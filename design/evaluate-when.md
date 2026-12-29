# When a statement finds its operands

Cases: [cases/evaluate-when.tsv](cases/evaluate-when.tsv). STRING, UNSTRING and INSPECT have their own page, [string-subscripts.md](string-subscripts.md).

## 1. Purpose and limits

A statement can change, by itself, what one of its later operands depends on: `MOVE C(I) TO I G`. **One place in `cobaltite-ir` says for a statement whether subscripts, reference modification, lengths and values are found once at the start or at the time of use. The lowerer holds what has to be found before, so `run`, compiled programs and Java get the same operations.**

This page has the mechanism, and its use for MOVE, MOVE CORRESPONDING, STRING, UNSTRING and INSPECT. Every other statement has the answer `Unasked`: its operations stay as they are, and nothing is compared (section 10).

Built are the parts for STRING, UNSTRING and INSPECT (`crates/cobaltite-ir/src/held.rs`) and for the item after RETURNING. The type `When` and the one place are not yet built.

Others have:

- which checks an operation has, and their order: [checks-of-operations.md](checks-of-operations.md);
- operands which share storage without a subscript between them: `Operation::Shares` and the guide on [overlapping operands](../docs/using/overlapping-operands.md);
- how a look of Java is written: [calls.md](calls.md). When it is taken is said here, in section 6.

## 2. Parts

| File | Now | With the one place |
| --- | --- | --- |
| `when.rs` in `cobaltite-ir` | not there yet | `When`, the answer for each statement, what each operation is sent and changes, the check of the finished list, and `known` for the looks |
| `crates/cobaltite-ir/src/held.rs` | holds for STRING, UNSTRING, INSPECT, each with its own decision | the only code which holds, asked by `when.rs` |
| `crates/cobaltite-ir/src/statements.rs` | lowers a MOVE to one or several operations, and its shape decides when an operand is found | asks `held.rs` to hold an operand before the first operation is added |
| `crates/cobaltite-java/src/missing.rs`, `unknown.rs`, `undefined.rs` | look at all places before the statement | ask `known` when to look |

## 3. Data

```rust
pub enum When {
    /// Before the statement changes anything.
    Once,
    /// At its own turn, just before it is used or stored.
    Late,
    /// No answer yet: the operations stay as they are.
    Unasked,
}

pub enum Statement { Move, MoveCorresponding, Characters, Arithmetic, Set, Initialize, Search, Perform, Into, From, Call, Others, Single }

/// `is_plain`: an item without a subscript and without reference modification.
pub enum Role { Sent { is_plain: bool }, Received }

impl Statement {
    /// By the name of the node. `None` is an internal error when the statement is lowered.
    fn of(statement: &Tree) -> Option<Statement>;
}
/// What the page wants, and the page.
fn wanted(statement: Statement, role: Role, rules: &Rules) -> (When, &'static str);
/// What an operation is sent, and what it changes, with what the user functions in it can change.
fn operands(operation: &Operation) -> (Vec<&Place>, Vec<&Place>);

/// What a look asks of a place.
pub enum Look {
    /// Where it is: is it given, does it reach too far, is its subscript right.
    Place,
    /// What is in it: is it known, is it defined.
    Bytes,
}
/// The earliest moment at which that is known, in the order of time.
pub enum Known {
    /// Before the statement.
    Before,
    /// After the hidden items are filled, before the first receiver.
    Filled,
    /// After the user functions of the sender are evaluated, before the first receiver.
    Evaluated,
    /// Just before this receiver of this operation is stored.
    Turn { operation: usize, receiver: usize },
}
pub fn known(operations: &[Operation], operation: usize, place: &Place, look: Look) -> Known;
```

- `wanted` is a `match` on the statement, and in each arm a `match` on the role. Neither has a `_`, and they are nested, as clippy's `wildcard_enum_match_arm`, which the file denies, does not look into a `match` on a pair. `operands` is a `match` on the operation without `_`. A new statement in the type, role or operation does not compile without an answer.
- `Statement::of` is a `match` on names, which the compiler cannot check. A statement with a name it does not have is an internal error when it is lowered (WHN-125), and a unit test goes through all names in `lower_statement_itself`. A statement whose answer is `Unasked` has a name, and so is no error (WHN-167).

### What is held

| What a receiver changes | What is held | Where |
| --- | --- | --- |
| Only what tells where the sender is, or how long: subscript, position, length, the item after DEPENDING ON | These numbers, each in a hidden item; the sender is read where it is | `hold`, as for STRING |
| Bytes of the sender itself, or both | Its bytes, copied as characters, which changes none of them | a hidden item as long as the longest sender |
| An argument of a function which is sent, or what tells where that argument is | The result of the function | a hidden item for each kind of receiver, of its longest size, filled by one operation |
| An argument of a function in a subscript, position or length | An integer function: its value, as any number there. One which can have decimals: the bytes of its argument; with the subscript ALL those of the whole table | a hidden item, to which the argument then points |

- **A value is held as its bytes, never as a number.** The place in the hidden item has the kind of the sender (its PICTURE, USAGE and sign), its size, and its length of the beginning where it has an OCCURS DEPENDING ON. So a group gets the sign, the half bytes and characters which are no digits as they were, and a number is read from them by the rules of the sender, with the same message where it is not valid.
- **Everything whose answer is `Once` can be held**, also where two items of LINKAGE only might be one. No valid program meets the internal error of section 5 (WHN-138, 140), and where they are one the result is right (WHN-139), and STRING, UNSTRING and INSPECT do not refuse a function with decimals any more (WHN-141).
- A user function in a subscript is called once; what it returns is held in an item with the description of its RETURNING item.
- A part with a length is copied alone, as a parameter can be shorter than its description says.
- **The first operation reads the sender where it is**: nothing is changed yet.
- **GnuCOBOL holds no plain sender**: it reads it again for each receiver (WHN-130, 145). It holds one with a subscript or with reference modification.
- **The check of shared storage (URR061) keeps the original place.** The lowerer remembers of which item a hidden one is the copy; `Operation::Shares` compares that place, with the held subscript, and not the copy. A receiver whose subscript an earlier operation of the same MOVE changes is looked at when its turn comes, as within one operation.
- In a recursive program a hidden item belongs to the call.
- In Java a hidden item is a local variable: a number for a number, and for bytes one variable for each way they are read.

## 4. The statements

The general rule is that of ANSI X3.23-1985, IV-18: subscripts and reference modification are evaluated "only once as the first operation of the execution of that statement", "unless otherwise specified by the rules for a statement". Enterprise COBOL 6.4 has it on p. 67, RM/COBOL 12 in its Language Reference, PDF p. 195. Micro Focus does not repeat it ([search](../docs/evidence/README.md#subscript-of-returning)). What the table says of ISO 1985 counts for RM/COBOL too.

| Statement | Sent | Received | Page | Now |
| --- | --- | --- | --- | --- |
| MOVE | once, before the first receiver; its length too. GC reads a plain item again for each receiver, with the length of that moment | each at its turn, from left to right | HRLHLHPDFA02; IBM p. 401; ANSI VI-103; measured | **wrong** if the receivers need several operations: a number and a group, edited, national. Refused if sender and subscript are in one record. **Wrong** with TRUNC"ACU", where COMP-5 receivers are stored last (refused in Java) |
| MOVE CORRESPONDING | each pair at its turn, as a MOVE of its own | the same | the same pages | right |
| STRING, UNSTRING, INSPECT | once | once | [string-subscripts.md](string-subscripts.md) | right |
| All others | `Unasked` | `Unasked` | | as they are |

An operation is right by itself. **A result is wrong where one statement becomes several operations**: the second finds again what the first has changed.

## 5. Steps

1. `lower_statement` notes which statement it is, by `Statement::of`. A statement inside another one has a note of its own.
2. Before the first operation: does an operand whose answer is `Once` depend on a place which an operation before its own changes? `held.rs` answers by the addresses, as for STRING. Two items of LINKAGE count as dependent where they could be one. A user function which the operation evaluates changes what it can reach: its arguments BY REFERENCE, and EXTERNAL and shared items; everything where that is not known. Only then it is held.
3. If it does, what section 3 says goes into hidden items, before the first operation.
4. If a receiver goes through a number of its own (COMP-5 with TRUNC"ACU", RETURN-CODE of an untold size) and what is in one receiver tells where another one is, there is one operation for each receiver, in the order of the statement. Otherwise these come after the others, as one group. Receivers of characters stay together in one operation in any other case, also where one of them is in the sender (WHN-129, 144).
5. Checks of shared storage stand behind what is held, as `check_after_held` does.
6. **The check of the finished list.** `add`, through which every operation goes, notes the operation. At the end of the statement each operation is compared with what those before it changed, by the same question as in step 2, user functions included. If one is sent such a place, or finds a place by it, and `wanted` says `Once`, that is an internal error with the name of the operand and the page, and the program is refused. It shows a gap in steps 2 to 4 instead of a wrong result.
   - Hidden items are left out: they are no operands of the statement.
   - `Shares` changes nothing, and so does not need `add`.
   - `Late` and `Unasked` are passed over.
   - An implied MOVE (INTO, FROM, SOURCE, the arguments of a section) has one receiver, so no later operation finds its sender again. A second receiver there is an internal error (WHN-148).

**No cost without a dependency.** A statement with no operand that depends on an earlier receiver keeps its operations, their number and their grouping (WHN-123).

## 6. When Java looks at a place

`run` looks at a place when an operation uses it: is the parameter given, does it reach too far, is the subscript right, is what is in it known and defined. Java writes these looks into the program. **They stop where `run` stops, and not before.** Two rules decide that, and each has its place:

| Question | Who answers |
| --- | --- |
| What is the earliest moment at which the place, or what is in it, is known? | `known`, for `given_before`, `reach_before`, `unbounded_before`, `undefined_before` and `unknown_before` |
| Does control come to the operand at all, and where is it evaluated? | the rule of [calls.md](calls.md). **It can make a look later than `known` says, never earlier** |

So `Before` does not say that a look has to be before the statement. These rows of [cases/calls.tsv](cases/calls.tsv) stay true: CALLS-1100 and 1110 (a divisor of 0), CALLS-1106 (AND, OR, STRING, UNSTRING), CALLS-1111 (a receiver whose subscript the statement changes, also in ADD) and CALLS-1112 (the sender first).

What `known` answers:

| The place | `Look::Place` | `Look::Bytes` |
| --- | --- | --- |
| Nothing it depends on is changed before it is used, and it has no hidden item | `Before` | `Before` |
| Its subscript, position or length is held | `Filled` | `Filled` |
| Its bytes are held: the original place | `Before` | `Before`: the copy is taken from it |
| A user function in the sender can change what tells where it is, or is itself in its subscript, position or length | `Evaluated` | `Evaluated` |
| A user function in the sender can change its bytes alone | `Before` | `Evaluated` |
| A receiver, or a sender with the answer `Late`, whose subscript, position or length an earlier receiver changes | its `Turn` | its `Turn` |
| A sender with the answer `Late` whose bytes alone an earlier receiver changes | `Before` | its `Turn` |
| An operand of a statement with the answer `Unasked` | `Before`: only the rule of [calls.md](calls.md) says when | the same |

- **Of several lines the latest moment counts**, in the order `Before`, `Filled`, `Evaluated`, `Turn`.
- **No look comes before that of an operand which `run` uses earlier.** The order is the sender, then the receivers as the operations store them. If the sender is `Filled`, a receiver which would be `Before` is `Filled` too, and its look stands behind that of the sender (WHN-169). A receiver behind one with a `Turn` is looked at in its own turn (WHN-170). At the same moment the looks stand in that order.
- **A user function counts as a change** of what it can reach, as in step 2 of section 5. In `MOVE F(I) TO T(I)` the place of T(I) is known after F (WHN-168). A look never calls a function: it uses the value which the operation got.
- `known` reads the finished operations: a hidden item is filled by the first of them, and what each changes comes from `operands`. So it cannot say something else than what the lowerer did.
- **At a turn the order is that of `run`:** given, reach, subscript, and then known and defined. A program without its parameter stops for the parameter, not for a subscript in it (WHN-161).
- A look at `Filled` is after the variables of the hidden items have their values. The look at the subscript itself, which fills them, stays `Before`.
- A held sender is looked at once, when it is copied: a MOVE which holds has a receiver that uses it. So no mark of undefined or unknown bytes has to go with the copy, and what a receiver gets is defined and known (WHN-155, 156, 158).
- `run` needs no `known`: it holds by the same operations, and looks where it uses.

Rows WHN-150 to 162 and 168 to 170. The variables, lambdas and conditions of a look at a turn are those of [calls.md](calls.md).

## 7. check, lint and the graph

**`check`, `lint`, `analyze` and the graph with the data flow stay as they are.** They read the syntax tree; `cobaltite-semantics` and `cobaltite-lint` do not depend on `cobaltite-ir`. So no hidden item is in their output, and a finding names the operands of the source (WHN-166).

`check --for run,compile,java` lowers the program, and so tells what is refused before the run:

| Case | What it says |
| --- | --- |
| URR061 which only the run can see, as the subscript decides (WHN-091, 018) | nothing. Where the descriptions alone tell it, `check.storage.shared`, as now |
| The refusal of section 9 (WHN-100) | refused by run, compile and java |
| TRUNC"ACU" with COMP-5 (WHN-007, 101) | refused by java, by the rule `run.comp-5-moves` |
| Sender and subscript in one record (WHN-010) | nothing: it runs |

## 8. Decisions

- **The lowerer holds, not the three executors.** What is held in each of them has to be written three times.
- **The order of the receivers is that of the statement.** One operation finds each of its receivers just before it stores it, so receivers of one kind stay together. A receiver which goes through a number of its own comes after the others only if no receiver tells where another one is (step 4).
- **MOVE CORRESPONDING is late:** its page says that each pair is as a statement of its own.
- **A sender which shares storage with a receiver stays the point URR061** for MF and IBM, also where it is held and where an earlier receiver brings the later one there. ISO 1985 calls the result undefined (VI-69), and Cobaltite does not look at it there: the MOVE runs (WHN-090, 133).
- **A function which is sent is computed once**, before the first receiver, so CURRENT-DATE gives all receivers one moment (WHN-101, 134).

What falls away with MOVE:

- the refusal "moving … to itself or to what is in the same record, and to groups as well", but for section 9;
- the refusal of STRING, UNSTRING and INSPECT "a function which can have decimals in a subscript, with an argument which this statement can change", with its rows, its test and its lines in the guide and in [string-subscripts.md](string-subscripts.md);
- `is_taken` in `crates/cobaltite-java/src/sent.rs`, and the refusal of Java which goes with it: a sender which the MOVE changes and READ can leave undefined.

## 9. Refusals and changed programs

| Where | What | Why |
| --- | --- | --- |
| MOVE, MF and IBM | A MOVE of several operations changes the sender, and a later one moves its characters to an item which starts behind its first byte and within it (WHN-100). Refused today too | Characters go one by one there, and what is there then is sent: no copy has that |
| Java | TRUNC"ACU" with COMP-5 | As now, the rule `run.comp-5-moves` |

ISO 1985 and GC run WHN-100, as WHN-143.

**Must keep running:** the rows `no-test` of the table, and these, which have tests: NUM-047, NUM-048, CALLS-560 to CALLS-567; STF-071, STF-097, STF-242 to STF-244, STF-248, all rows of `design/cases/string-subscripts.tsv` but the refusal above, INS-002 to INS-018; CHK-013.

**Programs whose result changes, and who tells it.** A page `docs/using/move-subscripts.md` (en, zh, ja) has the old and the new result, with an example which a test runs, and a line in `docs/using/other-results.md`; the commit has `Changed-results:` lines.

- Another result: MOVE to receivers of several kinds (all dialects), TRUNC"ACU" (MF).
- Runs now, was refused or stopped: WHN-010, 019, 092 to 097, 102, 103, 127, 128 with `unguaranteed`, 141, 143, 147, 155, 156, 158; in Java also 150, 151, 153, 162, NUM-529 and NUM-580. Java stops with another message, that of `run`: WHN-170.
- **Stops now, ran before: WHN-091**, `MOVE X TO I G C(I)` where X is PIC 9 and on C(1), with URR061 (MF, IBM). In Java also WHN-152, where `run` stops already. The guide names both.

A program without a dependent operand keeps its operations as they are. The list of results of run ([three-ways.md](three-ways.md)) shows it.

## 10. Known limits

- Statements with the answer `Unasked` find their operands as their operations do, and a result can be wrong where one of them becomes several operations. Each gets its answer with its page and its rows; until then nothing of it is changed or refused.
- Whether an operand depends on what is changed is asked of the addresses, with the limits of [string-subscripts.md](string-subscripts.md#known-limits).
- A user function which is sent is evaluated before the subscript of a receiver (WHN-168, MUF-132). One in the subscript of a receiver is evaluated at the turn of that receiver; what it changes there for later receivers has no rows, as user functions are refused.
