# When a statement finds its operands

Cases: [cases/evaluate-when.tsv](cases/evaluate-when.tsv). STRING, UNSTRING and INSPECT have their own page, [string-subscripts.md](string-subscripts.md).

## 1. Purpose and limits

A statement can change, by itself, what one of its later operands depends on: `MOVE C(I) TO I G`. **One place in `cobaltite-ir` says for a statement whether subscripts, reference modification, lengths and values are found once at the start or at the time of use. The lowerer holds what has to be found before, so `run`, compiled programs and Java get the same operations.**

This page has the mechanism, and its use for MOVE, for MOVE, ADD and SUBTRACT CORRESPONDING, STRING, UNSTRING and INSPECT, and in section 12 for INITIALIZE. Every other statement has the answer `Unasked`: its operations stay as they are, and nothing is compared (section 10).

The one place is `crates/cobaltite-ir/src/when.rs`, and `held.rs` beside it holds. Not yet: the looks of Java which belong to the turn of a receiver, which come with [calls.md](calls.md) (sections 6 and 11).

Others have:

- which checks an operation has, and their order: [checks-of-operations.md](checks-of-operations.md);
- operands which share storage without a subscript between them: `Operation::Shares` and the guide on [overlapping operands](../docs/using/overlapping-operands.md);
- how a look of Java is written: [calls.md](calls.md). When it is taken is said here, in section 6.

## 2. Parts

| File | What it does |
| --- | --- |
| `crates/cobaltite-ir/src/when.rs` | `When`, the answer for each statement, what each operation is sent and changes, the check of the finished list, and `known` for the looks |
| `crates/cobaltite-ir/src/held.rs` | the only code which holds, asked by `when.rs` |
| `crates/cobaltite-ir/src/statements.rs` | lowers a MOVE to one or several operations; asks `held.rs` to hold an operand before the first operation is added |
| `crates/cobaltite-java/src/missing.rs`, `unknown.rs`, `undefined.rs` | the looks at places; ask `known` when to look |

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

pub enum Statement { Move, MoveCorresponding, ArithmeticCorresponding, Characters, Arithmetic, Set, Initialize, Search, Perform, Into, From, Call, Others, Single }

/// `is_plain`: an item without a subscript and without reference modification.
pub enum Role { Sent { is_plain: bool }, Received }

impl Statement {
    /// By the name of the node. `None` is an internal error when the statement is lowered.
    fn of(statement: &Tree) -> Option<Statement>;
}
/// What the page wants, and the page.
fn wanted(statement: Statement, role: Role, rules: &Rules) -> (When, &'static str);
/// What an operation uses, and what it changes, with what the user functions in it can change.
fn operands(operation: &Operation) -> Uses;
struct Uses<'a> {
    /// What is sent, with what tells where it is.
    sent: Vec<&'a Place>,
    is_plain: bool,
    /// What tells where the receivers are.
    found: Vec<&'a Place>,
    /// The receivers, in the order in which they are stored.
    changed: Vec<&'a Place>,
}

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
/// Which operand of an operation.
pub enum Which {
    Sent,
    /// By its number, in the order in which they are stored.
    Receiver(usize),
}
/// `operations`: those of the statement in their order, without `Shares`. `operation`: the one which uses the operand.
/// `place`: the operand, or an item in its subscript, position or length.
pub fn known(statement: &Tree, operations: &[&Operation], operation: usize, which: Which, place: &Place, look: Look) -> Known;
```

- `wanted` is a `match` on the statement, and in each arm a `match` on the role. Neither has a `_`, and they are nested, as clippy's `wildcard_enum_match_arm`, which the file denies, does not look into a `match` on a pair. `operands` is a `match` on the operation without `_`. A new statement in the type, role or operation does not compile without an answer.
- `Statement::of` is a `match` on names, which the compiler cannot check. A statement with a name it does not have is an internal error when it is lowered (WHN-125), but only after it was lowered without another error: a statement which is not supported keeps its own message. And a unit test goes through all names in `lower_statement_itself`. A statement whose answer is `Unasked` has a name, and so is no error. SET is one: what it finds once is held where it is lowered ([shared-storage](shared-storage.md#8-decisions)), and the check of the finished list passes it by (WHN-167).

### What is held

| What a receiver changes | What is held | Where |
| --- | --- | --- |
| Only what tells where the sender is, or how long: subscript, position, length, the item after DEPENDING ON | These numbers, each in a hidden item; the sender is read where it is | `hold`, as for STRING |
| Bytes of the sender itself, or both | Its bytes, copied as characters, which changes none of them | a hidden item as long as the longest sender |
| An argument of a function which is sent, or what tells where that argument is | The result of the function | a hidden item for each receiver, of its kind and longest size, filled by one operation |
| An argument of a function in a subscript, position or length | An integer function: its value, as any number there. One which can have decimals: the bytes of its argument; with the subscript ALL those of the whole table | a hidden item, to which the argument then points |

- **A value is held as its bytes, never as a number.** The place in the hidden item has the kind of the sender (its PICTURE, USAGE and sign), its size, and its length of the beginning where it has an OCCURS DEPENDING ON. So a group gets the sign, the half bytes and characters which are no digits as they were, and a number is read from them by the rules of the sender, with the same message where it is not valid.
- **Everything whose answer is `Once` can be held**, also where two items of LINKAGE only might be one. No valid program meets the internal error of section 5 (WHN-138, 140), and where they are one the result is right (WHN-139), and STRING, UNSTRING and INSPECT do not refuse a function with decimals any more (WHN-141).
- A user function in a subscript is called once; what it returns is held in an item with the description of its RETURNING item.
- A part with a length is copied alone, as a parameter can be shorter than its description says.
- **A copy has the longest size which is known before the run, and nothing is cut.** That is the size of the item, or the length of the part if that is a literal and longer (WHN-182). A part of a LINKAGE item can be longer in the run, as it can go on behind the item (Micro Focus, `can_leave_item` of the part). Then the run stops when the copy is taken, before any receiver is changed: `not supported yet: Q(1:2) is longer than the copy of 1 characters which this statement needs of it` (WHN-185).
  - It counts for each copy of bytes, that of an argument too, also in STRING, UNSTRING and INSPECT (WHN-185, 188).
  - The looks at the place come first: start and length, is it given, the end of the storage (WHN-183). Then the size of the copy, and then the looks at the bytes. Where the part starts is asked of the part: the whole item can be longer than what a parameter was given (WHN-294).
  - The part in the copy starts at 1 and does not leave it, so `can_leave_item` is not set there.
  - A Java variable has no fixed size, but Java stops there too, with the same words.
- **The first operation reads the sender where it is**: nothing is changed yet. The zoned sender of GnuCOBOL below is the exception.
- **GnuCOBOL holds no plain sender**: it reads it again for each receiver (WHN-130, 145). It holds one with a subscript or with reference modification.
- **A zoned sender of GnuCOBOL with a subscript goes to several receivers from a copy, the first one included**, also where no receiver can change it (`run.zoned-moves = "by-characters"`; `is_sent_from_copy` in `held.rs`). cobc 3.2 makes a sign which is not valid valid in the copy, for the receivers after that one, and not in the item; and a receiver which overlaps the item gets what was sent (WHN-280 to 285, measured with `-std=default`, `ibm` and `mf`). With one receiver, and for a plain sender, the item itself is corrected and the overlap refused.
- **The check of shared storage (URR061) keeps the original place.** The lowerer remembers of which item a hidden one is the copy; `Operation::Shares` compares that place, with the held subscript, and not the copy. A receiver whose subscript an earlier operation of the same MOVE changes is looked at when its turn comes, as within one operation.
- In a recursive program a hidden item belongs to the call.
- In Java a hidden item is a local variable: a number for a number, and for bytes one variable for each way they are read.

### How it is held, for the code

- **Names.** A hidden item has no item of the program, lies in the storage of the program, and has one of these names, constants of `held.rs`: a number which tells where something is, the bytes of a sender, the bytes of an argument, the result of a function. Java and `known` find them by these.
- **Whether a function depends on what is changed is asked for all occurrences** of an argument with the subscript ALL. `checks.rs` gives the first one only, so `held.rs` adds the range of the tables: `stride * (max - 1)` more bytes for each (WHN-171).
- **The copy of a table with ALL** starts where the first occurrence does and has the whole range. The argument points into it with its own subscripts and strides. With one table, no other subscript and a count of its own, the copy is only as long as the count says, as a parameter can be shorter than its description.
- **A function in Java** whose argument is held gets one variable with its value. It is declared behind the variables of the hidden numbers, before the first receiver is stored: Java has no storage for a copy of bytes to compute with. `held.rs` gives the functions of an operation which use a held argument (`located_functions`), those in the subscripts of receivers too.
  - **A function which a receiver needs again is evaluated at its turn** (WHN-291), as `run` does. `NumberCall::copies` has the addresses of the copies which the arguments of a held function are read from, and is empty for any other. So Java, where both read the item itself, tells the two apart: a held one has its variable, known by the function and its copies, and the other is written where the receiver is.
- **A hidden number in Java** has the Java type of the item, `BigDecimal` for one with more than 18 digits or with P. So a MOVE is not refused in Java for its subscript (WHN-172). For STRING, UNSTRING and INSPECT that refusal stays (SSC-036).
- **The result of a function which is sent**, where the receivers are stored one by one: one operation computes the function once and gives it to one hidden item for each receiver, with the kind and size of that receiver. So the alignment of a JUSTIFIED item is that of its own size (WHN-179). A receiver with reference modification or an OCCURS DEPENDING ON has a hidden item of its longest size, which is not justified, and gets as many characters from the left as it then has. A number goes on as a number of the same kind. All other results go on as bytes, so that nothing is edited or aligned twice.
- **`Operation::Shares` in Java**: a pair which is asked at the turn of a receiver belongs to the operation behind the check, and its receivers are numbered in that one. A MOVE of several operations so has several such checks.

## 4. The statements

The general rule is that of ANSI X3.23-1985, IV-18: subscripts and reference modification are evaluated "only once as the first operation of the execution of that statement", "unless otherwise specified by the rules for a statement". Enterprise COBOL 6.4 has it on p. 67, RM/COBOL 12 in its Language Reference, PDF p. 195. Micro Focus does not repeat it ([search](../docs/evidence/README.md#subscript-of-returning)). What the table says of ISO 1985 counts for RM/COBOL too.

| Statement | Sent | Received | Page | Now |
| --- | --- | --- | --- | --- |
| MOVE | once, before the first receiver; its length too. GC reads a plain item again for each receiver, with the length of that moment | each at its turn, from left to right | HRLHLHPDFA02; IBM p. 401; ANSI VI-103; measured | **wrong** if the receivers need several operations: a number and a group, edited, national. Refused if sender and subscript are in one record. **Wrong** with TRUNC"ACU", where COMP-5 receivers are stored last |
| MOVE CORRESPONDING | the subscripts of the group once, before the first pair. RM: again for each group which receives. GC: for each pair | the subscripts of a group once, before its first pair. GC: for each pair | IBM pp. 67, 787; ANSI IV-18 with FCD 2001, p. 824; HRLHLHPDFA02; RM p. 354; measured | **wrong**: found again for each pair; right for GC |
| ADD, SUBTRACT CORRESPONDING | the subscripts of the group once. GC: for each pair | the same | IBM pp. 67, 787; ANSI IV-18 with FCD 2001, p. 824; measured | **wrong**: found again for each pair; right for GC |
| STRING, UNSTRING, INSPECT | once | once | [string-subscripts.md](string-subscripts.md) | right |
| INITIALIZE | the subscripts and the reference modification of the items after BY once, before the first item is set. GC: `Unasked` | those of each identifier-1 once, before the first item is set. GC: `Unasked` | ANSI IV-18, VI-93; IBM pp. 67, 352; HRLHLHPDF90B; RM pp. 195, 350 (PDF) | right, but for GC (section 12) |
| SET of index-names, index data items and numbers | once, before the first receiver: its value. GC: again for each | each at its turn | HRLHLHPDFC03; IBM PDF p. 470; ANSI VI-128; RM pp. 195, 216, 423 (PDF); Hitachi: FCD 2001, PDF p. 549; measured | right (WHN-167; HIT-363) |
| SET of pointers and object references | once | by format and dialect: [shared-storage](shared-storage.md#8-decisions) | there | right, but for the subscripts of IBM in a record which the same SET moves (SHS-223, 226) |
| All others | `Unasked` | `Unasked` | | as they are |

An operation is right by itself. **A result is wrong where one statement becomes several operations**: the second finds again what the first has changed.

## 5. Steps

1. `lower_statement` notes which statement it is, by `Statement::of`. A statement inside another one has a note of its own.
2. Before the first operation: does an operand whose answer is `Once` depend on a place which an operation before its own changes? `held.rs` answers by the addresses, as for STRING. Two items of LINKAGE count as dependent where they could be one. A user function which the operation evaluates changes what it can reach: its arguments BY REFERENCE, and EXTERNAL and shared items; everything where that is not known. Only then it is held.
3. If it does, what section 3 says goes into hidden items, before the first operation.
4. If a receiver goes through a number of its own (COMP-5 with TRUNC"ACU", RETURN-CODE of an untold size) and what is in one receiver tells where another one is, there is one operation for each receiver, in the order of the statement. Otherwise these come after the others, as one group. Receivers of characters stay together in one operation in any other case, also where one of them is in the sender (WHN-129, 144).
   - CORRESPONDING: `corresponding` in `statements.rs` gives the pairs for MOVE, ADD and SUBTRACT. Behind it, and before the first operation of a group which receives, the subscripts are held which a receiver of an earlier pair can change, each in one hidden item for all pairs. What is sent is held before the first group, but in RM/COBOL before each. Bit items and pointers have the same places.
5. Checks of shared storage stand behind what is held, as `check_after_held` does.
6. **The check of the finished list.** `add`, through which every operation goes, notes the operation. At the end of the statement each operation is compared with what those before it changed, by the same question as in step 2, user functions included. If one is sent such a place, or finds a place by it, and `wanted` says `Once`, that is an internal error with the name of the operand and the page, and the program is refused. It shows a gap in steps 2 to 4 instead of a wrong result.
   - Hidden items are left out: they are no operands of the statement.
   - `Shares` changes nothing, and so does not need `add`.
   - `Late` and `Unasked` are passed over.
   - For CORRESPONDING only the subscripts are compared, for a group which receives from its own first pair on, and in RM/COBOL so for what is sent too.
   - For STRING, UNSTRING and INSPECT only where the operands are is compared, and not what is in them: the text after a counting is that of then. A function which is an operand itself is left out, as [string-subscripts.md](string-subscripts.md) refuses it where it depends on a counter. RM/COBOL is not compared there, as it has no value for the rule.
   - For INITIALIZE as for CORRESPONDING, with reference modification too (section 12).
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
| An operand of ADD, SUBTRACT, MULTIPLY, DIVIDE, COMPUTE and SET | as the lines above, by the finished operations | the same |
| An operand of another statement with the answer `Unasked` | `Before`: only the rule of [calls.md](calls.md) says when | the same |

- **Of several lines the latest moment counts**, in the order `Before`, `Filled`, `Evaluated`, `Turn`.
- **No look comes before that of an operand which `run` uses earlier.** The order is the sender, then the receivers as the operations store them. If the sender is `Filled`, a receiver which would be `Before` is `Filled` too, and its look stands behind that of the sender (WHN-169). A receiver behind one with a `Turn` is looked at in its own turn (WHN-170). At the same moment the looks stand in that order.
- **A user function counts as a change** of what it can reach, as in step 2 of section 5. In `MOVE F(I) TO T(I)` the place of T(I) is known after F; that MOVE is refused (WHN-168). A look never calls a function: it uses the value which the operation got.
- **`known` needs no rules and does not ask `wanted`.** It reads the finished operations: a hidden item is filled by the first of them, and what each changes comes from `operands`. A sender which is not held and which an earlier operation changes was `Late` for the lowerer, else it would be held. So it cannot say something else than what the lowerer did.
- **A plain sender of GnuCOBOL which one operation reads again for each receiver**: `Which::Sent` is its first reading, before the first receiver of the operation. For the reading at receiver n the caller asks with `Which::Receiver(n)` and the place of the sender: the answer is that `Turn` if an earlier receiver changes the place, or its bytes for `Look::Bytes`, and else that of the first reading. Whether an operation reads again tells `Operand::is_read_again`, which Java asks already (WHN-175).
- **At the turn of a receiver behind the first one of its operation the order is that of `run`:** given, reach, subscript, and then known and defined. A program without its parameter stops for the parameter, not for a subscript in it (WHN-161).
- A look at `Filled` is after the variables of the hidden items have their values. The look at the subscript itself, which fills them, stays `Before`.
- A held sender is looked at once, when it is copied: a MOVE which holds has a receiver that uses it. So no mark of undefined or unknown bytes has to go with the copy, and what a receiver gets is defined and known (WHN-155, 156, 158).
- **`Unasked` says that nothing is held and nothing compared, not that every place is known before the statement.** In arithmetic the operations tell it as in a MOVE: the receivers are stored from left to right, each found just before that. A SET with several items is one operation for each, in their order. So `known` answers for `Statement::Arithmetic` and `Statement::Set` as for a statement with an answer; `is_asked` and `wanted` stay as they are, and so do steps 2 to 6 of section 5.
  - `ADD 1 TO K SN(K)`: K is `Before`, SN(K) has its `Turn` (WHN-270). `COMPUTE I SN(I) = 5` is the same (WHN-271).
  - The remainder is the second receiver of its operation, behind the quotient: `GIVING Q REMAINDER SN(Q)` gives SN(Q) its `Turn` (WHN-272).
  - What is computed for a receiver alone, as the old SN(K) in `ADD 1 TO K SN(K)`, is asked with the number of that receiver. The value for all of them is `Sent`.
  - With CHECKDIV"ACOS" a DIVIDE has the operations of two branches, of which one is executed. `known` takes them one after the other, so an answer in the second one can be a `Turn` where `Before` would do. That is never too early (WHN-273).
  - `SET K SN(K) UP BY 1`: the second operation has the `Turn` of its receiver 0, for what it is sent too (WHN-278). For SET `operands` gets an arm for `Point { to, at }`, `PointBy { pointer, by }`, `SetObject { to, from, .. }` and `SetClass { to, .. }`: each receiver is changed. A place in `Address::In` or `Address::Of`, `from`, the pointer of `PointBy` and what is in `by` are sent, with what tells where they are. `Address::Null` and `Address::Program` send nothing, and `Switch` neither sends nor changes an item.
- **The `Turn` of receiver 0 is the moment before its operation, for the sender too.** `of_sent` gives it where an earlier operation changes what tells where the sender is, or what is in it: the group which is sent by a later pair in GnuCOBOL (WHN-276).
- **`known` alone tells which receivers have a turn; the writer of Java has no question of its own for it.** So `can_share`, by which `known` compares two places, has to find at least what `can_touch` of the Java writer finds. It does: in one area both compare addresses, and two areas can be one storage only if one of them is a parameter, based or at an address, for which `can_share` always says yes. If it ever finds less, `can_share` is what is corrected.
- `run` needs no `known`: it holds by the same operations, and looks where it uses.

Rows WHN-150 to 162, 168 to 170 and 270 to 278. The variables, lambdas and conditions of a look at a turn are those of [calls.md](calls.md).

## 7. check, lint and the graph

**`check`, `lint`, `analyze` and the graph with the data flow stay as they are.** They read the syntax tree; `cobaltite-semantics` and `cobaltite-lint` do not depend on `cobaltite-ir`. So no hidden item is in their output, and a finding names the operands of the source (WHN-166).

`check --for run,compile,java` lowers the program, and so tells what is refused before the run:

| Case | What it says |
| --- | --- |
| URR061 which only the run can see, as the subscript decides (WHN-091, 018) | nothing. Where the descriptions alone tell it, `check.storage.shared`, as now |
| The refusal of section 9 (WHN-100, MF) | refused by run, compile and java |
| TRUNC"ACU" with COMP-5 (WHN-007, 101) | nothing: it runs, in Java with a local variable ([move-arithmetic](move-arithmetic.md), "MOVE", step 5) |
| Sender and subscript in one record (WHN-010) | nothing: it runs |

## 8. Decisions

- **The lowerer holds, not the three executors.** What is held in each of them has to be written three times.
- **The order of the receivers is that of the statement.** One operation finds each of its receivers just before it stores it, so receivers of one kind stay together. A receiver which goes through a number of its own comes after the others only if no receiver tells where another one is (step 4).
- **CORRESPONDING finds the subscripts of its groups once, in MOVE, ADD and SUBTRACT** (WHN-020, 021, 023 to 025). That "the results are the same as if" each pair had a statement of its own (IBM p. 401, ANSI VI-103) is no time of its own for the subscripts:
  - Enterprise COBOL 6.4 Language Reference, p. 787, also 5.2, p. 619: "the evaluation of subscripts for the implied statements is done only once, at the start of the execution of the actual ADD, MOVE, or SUBTRACT statement. The previous COBOL standard implied this, but was not specific."
  - FCD 2001, D.1 (16), p. 824, says the same of the standard of 1985; its rule is on pp. 408 and 486.
  - Micro Focus has no page on it, so ANSI counts, as for the item after RETURNING. HRLHLHPDFA02 has the subscript of what is sent evaluated "only once" for all formats.
  - GnuCOBOL finds them again for each pair, measured (WHN-026, 027, 189).
- **Only the subscripts are found once there.** The contents and the length of what a pair sends are those at its turn, as in a statement of its own (WHN-193, 194).
- **Several groups which receive:** each is found at its turn, after the one before has its items (WHN-022). What is sent is found once for all of them in Micro Focus (WHN-190), and once for each in RM/COBOL (WHN-191).
- **Each receiver of a MOVE has the rule for shared storage which it has as the only receiver, no stricter one.** So IBM fills an item with one character also where a copy is sent (section 9).
- **A sender which shares storage with a receiver stays the point URR061** for MF and IBM, also where it is held and where an earlier receiver brings the later one there. ISO 1985 calls the result undefined (VI-69), and Cobaltite does not look at it there: the MOVE runs (WHN-090, 133).
- **A function which is sent is computed once**, before the first receiver, so CURRENT-DATE gives all receivers one moment (WHN-101, 134).

What falls away with MOVE:

- the refusal "moving … to itself or to what is in the same record, and to groups as well", but for section 9;
- the refusal of STRING, UNSTRING and INSPECT "a function which can have decimals in a subscript, with an argument which this statement can change", with its rows, its test and its lines in the guide and in [string-subscripts.md](string-subscripts.md);
- nothing in `crates/cobaltite-java/src/sent.rs`: `is_taken` stays. It does not decide when a statement finds its sender; it is how Java writes one operation, which reads its sender once for all its receivers (WHN-011). A copy which `held.rs` makes needs no refusal for bytes which READ left undefined.

## 9. Refusals and changed programs

| Where | What | Why |
| --- | --- | --- |
| MOVE, MF | A MOVE of several operations changes the sender, and a later one moves its characters to an item which starts behind its first byte and within it (WHN-100). Refused today too | Characters go one by one there, and what is there then is sent: no copy has that |
| MOVE, STRING, UNSTRING and INSPECT, MF; at run time | A copy is needed of a part of a LINKAGE item which is longer than the item, with a length which only the run knows (WHN-185, 188): the argument of a function in a subscript, position or length. A MOVE which sends such a part is one operation for numbers, groups and edited items, and needs no copy (WHN-181, 186, 187) | The copy has a size known before the run. "Not yet" |
| Java | A function which goes to RETURN-CODE and to an edited item, or one in floating point, whose place RETURN-CODE tells (WHN-173) | Java has no variable for such a result. It ran before, with a wrong result. Message: `MOVE of a function to E, which is edited or in floating point, and to RETURN-CODE, which numbers it` |

**Refused before the run only for Micro Focus, and where sender and receiver are certainly in one storage:** in one record of the program, by the addresses. Within that record a receiver whose subscript or position is no literal counts as one which can start behind the first byte, as today. A MOVE of one operation is never refused for this.

**That two operands might share storage makes a copy or a second evaluation, and nothing else: it changes neither the result nor a stop.** A stop or a refusal needs storage which certainly is one before the run, or an overlap which the run finds. This holds for `run`, compiled programs and Java. These four stop with a message although nothing may overlap; none gives a wrong result:

- WHN-185 and WHN-188 (MF): the argument of a function in a subscript is a part which goes on behind the end of its LINKAGE item, and its bytes are held in a copy, which is too short.
- WHN-100 (MF): `MOVE A TO A TG(I)` is refused before the run also where TG(I) is clear of A, as I is only known then.
- WHN-292 (Java, CHECKDIV"ACOS"): DIVIDE with REMAINDER into an item which the quotient numbers, "not yet".

**Two items which only might be one storage, as in LINKAGE, refuse nothing before the run (WHN-176).** If a CALL or an address makes them overlap, the check of shared storage finds it at the turn of the receiver, with the original place of the sender. Where a copy is sent, a receiver which starts behind the first byte of the original and within it is looked at before it is changed:

- IBM: the rule of a MOVE with one receiver, also where they are certainly in one storage (WHN-197).
  - **It goes on as a fill** if the receiver is not longer than what is sent, and the characters before it are all the same: always so if it starts at the second byte. The receiver gets that character all over, taken from the copy: `1111zz` (WHN-195; IBM APAR PI92022). The copy itself would give `1123zz`, so `Allows` has a value for a copy whose answer is stop, send the copy, or fill.
  - Else the run stops with URR061 (WHN-177, 196). With `unguaranteed` there is the warning, and the characters go one by one if the sender still has those of the copy, `11111 `, as if no copy was made (WHN-177, 197). If an earlier receiver changed it, the receiver gets the held bytes.
- Micro Focus: what counts is whether the receivers before this one changed the sender. At the turn of the receiver its bytes are compared with the copy: they differ only if one of them really overlaps it.
  - **They are the same: the MOVE is as if no copy was made** (WHN-180, 295, 296). With BYTE-MODE-MOVE the characters go one by one, `11111 `; without it the run stops with the words of a MOVE with one receiver. An overlap which left the bytes as they were does not count, as the result is the same.
  - An item behind that one in the same operation stops with the words of CALLS-577, `to more items after one which starts within it`, as without a copy (WHN-299).
  - **They differ: the run stops** with a message of its own, `not supported: a MOVE from P, of which a copy is sent, to an item which starts within it`, which no level accepts (WHN-298). A copy does not have what is there then. `Allows::Copy` is the value of the pair, as the page settles this MOVE with BYTE-MODE-MOVE and so it is not URR061. With the default of URR061 only a group within the sender can have changed it; any other receiver there has stopped before.
- ISO 1985 and GC have no such check and run it (WHN-178).

ISO 1985 and GC run WHN-100, as WHN-143.

**Must keep running:** the rows `no-test` of the table, and these, which have tests: NUM-047, NUM-048, CALLS-560 to CALLS-567; STF-071, STF-097, STF-242 to STF-244, STF-248, all rows of `design/cases/string-subscripts.tsv` but the refusal above, INS-002 to INS-018; CHK-013.

**Programs whose result changes, and who tells it.** A page `docs/using/move-subscripts.md` (en, zh, ja) has the old and the new result, with an example which a test runs, and a line in `docs/using/other-results.md`; the commit has `Changed-results:` lines.

- Another result: MOVE to receivers of several kinds (all dialects), TRUNC"ACU" (MF). MOVE, ADD and SUBTRACT CORRESPONDING where a pair changes a subscript of the groups (MF, IBM, ISO 1985, RM): WHN-020, 021, 023 to 025, 190, 191 and 192, silently, so the page has a part of its own with WHN-020 (`273456`, was `223756`) and the way to the result of before: one statement for each pair.
- Another result in Java only, which was wrong: WHN-291 (`27273040`, was `20273040`; `2212111`, was `2515111`) and WHN-293.
- Runs now, was refused or stopped: WHN-197 with 3 bytes, WHN-198 (the first pair of CORRESPONDING makes the subscript too large, which counts no more), WHN-010, 019, 092 to 097, 102, 103, 127, 128 with `unguaranteed`, 141, 143, 147, 155, 156, 158, 171; in Java also 162, NUM-529 and NUM-580.
- **Stops now, ran before: WHN-091**, `MOVE X TO I G C(I)` where X is PIC 9 and on C(1), with URR061 (MF, IBM). With BYTE-MODE-MOVE also WHN-298, `MOVE P TO G1 N G2`, only where a CALL or an address puts two receivers within the sender (MF): it gave N = 1111 and `11111z`. In Java also WHN-173, which ran with a wrong result. The guide names the three.
- **Stops though a part behind the end of a LINKAGE item is accepted elsewhere: WHN-185 and 188** (MF). The page `move-subscripts.md` and the part on SSRANGE in `docs/using/directives.md` (en, zh, ja) tell it with the message and the way out, which a test runs:
  - The part is the argument of a function in a subscript, position or length: put the value of the function into a numeric item first (WHN-188).
- With the looks at a turn, which come with [calls.md](calls.md): Java runs WHN-150, 151, 153, 270 and 272, stops for WHN-152, 175, 274 and 276, where `run` stops already, and has the message of `run` for WHN-170 and 271. The page [calls.md](../docs/using/calls.md) of the guide tells it.

A program without a dependent operand keeps its operations as they are. The list of results of run ([three-ways.md](three-ways.md)) shows it.

## 10. Known limits

- INITIALIZE in GnuCOBOL: section 12, known limits.
- Statements with the answer `Unasked` find their operands as their operations do, and a result can be wrong where one of them becomes several operations. Each gets its answer with its page and its rows; until then nothing of it is changed or refused.
- A user function which can change what tells where a receiver is, is refused before the run (WHN-168, [functions of the user](mf-user-functions.md)), so nothing counts as changed by a function here.
- `MOVE F(I) TO T(I)`, where F can change I, is refused: WHN-168 has the words of MUF-279, whose test is that of both.
- A copy of a part which is longer than its item in the run, for the argument of a function: WHN-185 and 188.
- CORRESPONDING with a function in a subscript which gives another value each time, as RANDOM: it is held only if a pair can change its argument, and so evaluated for each pair.
- An argument of a user function is not `Sent`: arguments are found from left to right, and one BY REFERENCE is the storage itself. It gets a `Role` and a `Which` of its own with user functions.
- Whether an operand depends on what is changed is asked of the addresses, with the limits of [string-subscripts.md](string-subscripts.md#known-limits).
- A user function which is sent is evaluated before the subscript of a receiver (WHN-168, MUF-132). One in the subscript of a receiver is evaluated at the turn of that receiver; what it changes there for later receivers has no rows, as user functions are refused.

## 11. Tests

- `apps/cobaltite-cli/tests/evaluate_when.rs`: a program for each row, with `run`, compiled and Java, and the examples of the guide. A row for `check` runs `check --json --for run,compile,java`.
- `when.rs` has unit tests for what no program reaches (WHN-124, 125, 148), and for `known`: one for each row WHN-150 to 162, 169, 170, 174, 175 and 270 to 278, from the lowered program.
- **The border to [calls.md](calls.md) for the looks of Java:**

| Answer of `known` | With this page | With calls.md |
| --- | --- | --- |
| `Before` | the look stays where it is | whether control comes there |
| `Filled`, in MOVE, ADD and SUBTRACT CORRESPONDING, STRING, UNSTRING and INSPECT | all five looks go behind the variables of the hidden items, the sender first, before the check of shared storage and the first receiver | how such a look is written |
| `Turn` | the look stays before the statement, but behind that of a sender which is `Filled` | it goes to its turn |

- So these rows are right in Java with this page: WHN-154 to 159, 162, 169 and 174. **No program which Java translates today is refused for a held operand** (WHN-174), but that of WHN-173, whose result was wrong.
- These are right in Java with the looks of calls.md: WHN-150 to 153, 170, 175, 270 to 274, 276 and 278. WHN-275 and 277 are right with this page alone, WHN-160 and 161 without it. The unit tests of `known` for them come with this page.
- With WHN-141 the row SSC-030, its test in `string_subscripts.rs`, the line in `docs/using/string-subscripts.md` (en, zh, ja), and in [string-subscripts.md](string-subscripts.md) the refusal and the first known limit change in the same commit.
- With WHN-177 two pages (en, zh, ja) get the exception from "each step takes what is in the storage at that time": `docs/using/overlapping-operands.md`, under "Go on with the steps in order", and the line on `URR061` in `docs/unspecified-behaviour.md`. It is a MOVE to receivers of several kinds, one of which changes the sender: what is sent is that of the start. The value of the point stays `in-order`.
- WHN-181 to 188 need parts which can go behind their LINKAGE item (`can_leave_item`), and WHN-168 the refusal MUF-279. `evaluate_when.rs` runs each of them.
- With CORRESPONDING the part of [the search](../docs/evidence/README.md#subscripts-by-the-general-rule) on ADD and SUBTRACT CORRESPONDING takes in MOVE and the pages of section 8, in the same commit.

## 12. INITIALIZE

**In MF, IBM, ISO 1985 and RM/COBOL an INITIALIZE finds the subscripts and the reference modification of all its operands once, before it sets the first item: those of every identifier-1, and those of the items after BY.** In GnuCOBOL the answer is `Unasked`, and nothing changes there.

An INITIALIZE which is one operation with one receiver needs nothing held. Something can have to be held where there are several operations, or one with several receivers, as each finds the place again:

| Kind | Operations | Code (`strings.rs`, `bits.rs` of `cobaltite-ir`) |
| --- | --- | --- |
| No REPLACING, or REPLACING by literals; VALUE, DEFAULT | one `Fill` for each identifier-1 | `initialize` |
| An item after BY; a number after BY with the directive COMP; NCHAR by an alphanumeric literal | one for each elementary item | `initialize_by_moves` |
| Bit items in the group | one or more behind the `Fill` | `initialize_bits` |
| REPLACING of pointers or object references | one or more behind the others | `set_pointers_in`, `set_objects_in` |
| FASTINIT, with a table of groups in the item | copies before the `Fill` | `spread_first_elements` |
| Several identifier-1 | those of each, in their order | `initialize` |

### Pages

- The general rule (section 4) counts "unless otherwise specified by the rules for a statement", and no page of INITIALIZE specifies it: ANSI X3.23-1985, VI-92 and VI-93; Enterprise COBOL 6.4 Language Reference, pp. 350 to 352; HRLHLHPDF90B; RM/COBOL 12 Language Reference, PDF p. 350. "As if a series of MOVE statements" is no such rule: IBM p. 787 and FCD 2001, D.1 (16), read the same words so for CORRESPONDING. For INITIALIZE this is a conclusion.
- What is set is "contained within the group" which identifier-1 references (HRLHLHPDF90B; ANSI VI-92, "within the data item referenced by identifier-1"). That is one group. An item of another occurrence is in none.
- Several identifier-1: the pages tell the order in which they are **set**, from left to right (ANSI VI-93, rule 6; HRLHLHPDF90B). The general rule is for the whole statement, so `INITIALIZE K C(K)` sets the C of the K of before.
- Micro Focus has no page for the subscript of an item after BY. ANSI counts, as for the item after RETURNING.

### Data

- `wanted(Statement::Initialize, …)`: for both roles `Unasked` where `rules.surroundings` is `GnuCobol`, else `Once` with these pages: `ANSI X3.23-1985, IV-18 and VI-93; Enterprise COBOL 6.4 Language Reference, pp. 67 and 352; HRLHLHPDF90B`. `is_asked` says yes.
- `operands` has an arm for `Point { to, at }` and one for `SetObject { to, from, .. }`: each receiver is changed. A place in `Address::In` or `Address::Of`, and `from`, is sent, with what tells where it is. `Address::Null`, `Address::Program` and `Address::Outermost` send nothing here.
- `Found` takes the start and the length of the reference modification beside the subscripts, and no count of OCCURS DEPENDING ON.

### Steps of `initialize`

It has four parts. **The operations are listed first, and only what one of them uses is held.**

1. **The phrases.**
2. **List.** The identifiers are gone through with all their checks and refusals. What is to be done goes as a step (`Step` in `initialize.rs`) into one list for the whole statement, in their order and with the places as they are written:
   - the check of the occurrences (`CheckOccurrences`), a copy of FASTINIT, a `Fill`, a MOVE of a value to one item, a MOVE to bit items, a `Point`, a `SetObject`;
   - each step has its receivers, and what it sends, if that is a place: the item after BY, that in `Address::In` or `Address::Of`, the object reference, **and the source of a copy of FASTINIT**. That has the subscript of identifier-1 and gets the held one too, or the second copy could read from another occurrence (WHN-261).
   - What needs no operation has no step: an identifier-1 of which nothing is set (no item of a category named, or a pointer which is left alone), and an item after BY whose category no item has.
3. **Hold**, unless the answer is `Unasked`. For each distinct subscript, start or length in the places of the steps:
   - `changed` is what can be changed before its last use: the receivers of all steps before the **last** step which uses it, and in that step the receivers before the last receiver which uses it. One MOVE to several bit items and one `Point` to several pointers find each receiver at its turn (WHN-259, 260). A `Fill` has one receiver and finds it once, so it needs nothing held. What a step sends is found before its first receiver.
   - If something in `changed` can share storage with what it uses, it is held once, for all steps which use it. No earlier step loses by that, as the value is that of before the statement.
   - They are held in the order of their first use, so `run` names the same operand first as it did.
   - `Found` in `held.rs` has the distinct subscripts, starts and lengths, each with its last use, and the receivers in their order. `hold_found` holds them, and `NowHeld::give` puts what is held into the places of the steps.
   - The bytes which FASTINIT copies have no item of their own. As receivers they count as the item which the INITIALIZE names, so that a subscript in another parameter is held (WHN-223).
   - If an operation was added, `check_after_held` follows, so the check of URR061 stands behind it and before the first change.
4. **Set.** Each step adds its operation (`add_steps`, by `add`, `move_to`, `move_bits`, `point`), with the held places.

- `move_to` can refuse too, in part 4, so its message comes after those of part 2 for all identifiers. That matters only for which message a statement with two faults gets. Nothing runs in either case.
- The check at the end (`check_turns`) compares each distinct subscript once with the same `changed`, the earlier receivers of its own operation included, and not each operation with all before it: an INITIALIZE can have 100000. The branch of CORRESPONDING compares whole operations only, so INITIALIZE gets a function of its own beside it, with the unit test of a MOVE to two bit items and of a `Point` to two pointers whose second one finds a changed subscript.
- `run` and compiled programs need nothing of their own: `Fill`, `Move`, `Point` and `SetObject` find their places when they run.

### Decisions

- **Nothing is held where there is only one `Fill`**: neither for `INITIALIZE GE(I)` with I in GE (WHN-203) nor where only the last receiver changes a subscript (WHN-212, 213).
- **Only the places are compared at the end, never the contents.** `INITIALIZE GE(2) REPLACING NUMERIC BY A(2)` sends what an earlier item of the same statement got. The pages call that undefined (ANSI VI-93, rule 7; HRLHLHPDF90B), it is URR061 for MF and IBM, and ISO 1985 and RM/COBOL run it (WHN-214). So `check_turns` compares for INITIALIZE only the subscripts and the reference modification of what is sent and of what receives, from the first operation on. The branch of MOVE, which compares contents, would refuse this program with an internal error.
- **The contents of an item after BY are those at the turn of each item**, as in a series of MOVE statements.
- **The number of occurrences is that at the turn** of its identifier-1 (WHN-237). It is looked at behind what is held, so a subscript without a valid number is told first (WHN-207). The general rule names subscripting and reference modification, and HRLHLHPDF40F and ANSI VI-28 have the number "at the start of the operation". So it is for the pairs of CORRESPONDING too (WHN-194).
- **A subscript is read, what is set is not.** One whose contents are not known stops the run where it is held (WHN-264), and an item which the statement sets is known behind it, its neighbours not (WHN-268).
- **What no operation uses is not evaluated**, as an item after BY whose category no item has (WHN-243), an identifier-1 of which nothing is set (WHN-250), or a parameter which is OMITTED in the subscript of such an item (WHN-251). The result is the same whatever the subscript is, so these programs run on.
- **Two items of LINKAGE which only might be one are held**, as in section 3, and the result is right in both cases (WHN-232 to 234). Nothing is refused, so no point is needed.

### USE FOR DEBUGGING

**The section for an item gets the occurrence which the INITIALIZE has set, and what is in it when control passes to the section (MF, ISO 1985).** "If the reference to a data item that causes the debugging section to be executed is subscripted or indexed, the occurrence number of each level is entered in DEBUG-SUB-1" (ANSI X3.23-1985, XV-8, rule 14; HRLHLHDEBU0A). The subscripts of the reference are those of before the statement.

- `debug_one` and `first_of` in `debugging.rs` find the item by `place_found`, which gives it the held numbers, and DEBUG-SUB-1 to 3 get these (WHN-263, 265).
- The section is one more use behind the last receiver. So where the statement names an item which has a section, each number is held which any receiver changes (WHN-266). A program without such a section holds nothing more. No new stop comes from it: each number is used by a step anyway.
- One section for the statement, for the reference which is set first (WHN-265).
- GnuCOBOL holds nothing, and cobc 3.2 tells the item of the new subscript (WHN-269).
- IBM has the sections for procedures only, and RM/COBOL none.

### Java

The names are those of `crates/cobaltite-java/src/held.rs`.

- `holds` names INITIALIZE too. So the variables of the held numbers are declared before the check of shared storage and before the first line of the statement.
- **Where INITIALIZE holds a number, the looks at all its other operands stand behind the variables**, without asking `known` for each: `run` fills the hidden items first (WHN-235, 236). Without a held number the looks stay where they are.
- `declare_number` takes an item with P or with more than 18 digits for INITIALIZE as for MOVE (WHN-221, 222).
- `initialize` in `statements.rs` goes through the operations without those which keep a number and without the marks of copies (`after_held`), and so does not meet a `Compute`. `element_of`, `area_of`, `path`, `point` and `set_object` take a subscript which is a hidden item as any other.
- **FASTINIT of a table in a parameter** is translated as that of any other group: `fast_copy` finds the copies in every area, and the bytes are copied inside the area of the parameter (WHN-223b).
- **`initialize_replacing` gets the place of the `Fill`, not only the item**, in both of its calls. The place of each item which it sets has the subscripts and the area of that place. The item named may have an OCCURS of its own then, as its subscript is given (WHN-206, 246). A group with an OCCURS or a REDEFINES below it is in bytes, and gets them in its area (WHN-245). An item named which redefines another is not yet translated (WHN-246).
- **A `Fill` which Java writes in several lines has its subscripts in local variables** (`found_once`): the place is found once, and the first line can change them (WHN-320 to 322, 324). With GnuCOBOL each line finds it again, as cobc 3.2 does for each item (WHN-327). `run` and compiled programs find the place of a `Fill` once anyway.
- Not yet in Java: OMITTED in a CALL (WHN-251), DBCS characters (WHN-255), FASTINIT with an item after BY (WHN-224), bit items (WHN-229, 230, 259), the directive COMP (WHN-231), VALUE and DEFAULT (WHN-247), and an item named which redefines another (WHN-246). Bit items and the directive COMP are not yet compiled either.

### check, lint and the graph

They stay as they are (section 7). `check --for` refuses nothing new. The graph takes the subscripts of a statement with the values from before it, so it has been right for `INITIALIZE K C(K)`, and `run` now does the same (WHN-248).

### Programs whose result changes

No program is newly refused before the run. `Changed-results:` lines go into the commit for those which the list of results names.

| Who | Before | Now | Rows |
| --- | --- | --- | --- |
| A group whose subscript, or the subscript of the item after BY, is in the group, with an item after BY (MF, IBM, ISO 1985, RM); with bit items, pointers or object references after REPLACING, FASTINIT, VALUE with an item after BY, NCHAR by an alphanumeric literal, or COMP (MF) | the items after the first change went to, or came from, another occurrence | one occurrence | 200, 201, 223 to 225, 228, 230, 231, 233, 247, 255, 259, 261 |
| Several identifier-1, one of which is the subscript or position of a later one or of the item after BY | the new subscript | that of before the statement | 204, 206, 210, 211, 215, 216, 219, 221, 226, 227, 235, 237 to 240, 253, 254 |
| Either, where the new subscript, position or length was not valid | the run stopped | runs | 205, 217, 220, 222, 229, 256, 259, 260 |
| Either, where the subscript of before is used and not valid: 0, beyond the table, behind the end of a parameter which is too short, an item which has no number yet (0 in ISO 1985), or one whose contents are not known, as in new memory of CBL_ALLOC_MEM (UCA072) | ran with the new one | **the run stops** at the INITIALIZE | 207 to 209, 252, 262, 264 |
| USE FOR DEBUGGING, with `--debugging`, for an item whose subscript the INITIALIZE changes, by a later item or in its own group too (MF, ISO 1985) | the section got the occurrence of the new subscript | that of the reference | 263, 265, 266 |
| Java: REPLACING by a literal of an item in a table | javac refused the class, or the translation was refused | as `run` | 206, 244 to 246 |

**The guide**, in en, zh and ja:

- `docs/using/move-subscripts.md` has a part "`INITIALIZE`" with the rule, a line for each group of the table above, the program below, and what to write. The test of the guide runs the program and the ways out (WHN-249, 258).
- `docs/using/other-results.md` has one line for the subscripts and one for Java.
- `docs/dialects/compatibility/execution.md`, row `MOVE`, `INITIALIZE`, `SET`: subscripts once for MF, IBM, ISO 1985 and RM/COBOL, not yet as cobc 3.2 for GnuCOBOL.
- `docs/translation/java.md`, "INITIALIZE with REPLACING": the subscripts of the item named go to each item.
- `docs/evidence/README.md` (en) has [a part on INITIALIZE](../docs/evidence/README.md#subscripts-of-initialize) beside [that on CORRESPONDING](../docs/evidence/README.md#subscripts-by-the-general-rule), with the pages above, what was searched, and what cobc does.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RESETS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  K PIC 9 VALUE 3.
       01  ALL-N VALUE "13542".
           05  N PIC 9 OCCURS 5 TIMES.
       PROCEDURE DIVISION.
           INITIALIZE K N(K) REPLACING NUMERIC BY 2
           DISPLAY K " " ALL-N
           GOBACK.
```

It shows `2 13242` with MF, IBM, ISO 1985 and RM, and `2 12542` with GC and before. The ways out, which the guide has too:

- The result of before: `INITIALIZE K REPLACING NUMERIC BY 2`, and behind it `INITIALIZE N(K) REPLACING NUMERIC BY 2`. It shows `2 12542` in all dialects.
- The result of before within one group: one INITIALIZE for each item, `INITIALIZE A(I) REPLACING NUMERIC BY V` and behind it the same with `B(I)` (WHN-258).
- Where the run stops now, as K is 0 or has no value yet: the same two statements (WHN-258).
- **FASTINIT has no way back** (WHN-223, 224): before, the FILLER items were copied in one occurrence and the others set in another one. No statements are named for that; the guide says that the occurrence of before the statement is now the only one changed.

### Known limits

- **GnuCOBOL is not yet as cobc 3.2**, which finds the subscript again for each item. Only DISPLAY numbers next to each other which are set to zero without REPLACING are one there (measured with 12 layouts). `run` is right with an item after BY (WHN-241), and wrong with a literal or without REPLACING where the numbers are not next to each other (WHN-242, 327).
- **GnuCOBOL in Java:** nothing is held there, and the looks at each item stand before its operation, so Java goes on where `run` does ([calls.md](calls.md)).
- ISO 2002 and later do not run. The draft of 2010 (14.9.19, rule 3) has "a separate INITIALIZE statement" for each identifier-1, which would be another answer for several of them.
- USE FOR DEBUGGING ON ALL REFERENCES OF an item of which the INITIALIZE sets nothing: its subscript is not held, so the section gets the item of the new subscript (WHN-267). Not yet.
- A function as the item after BY is refused today, and stays so.

### Tests

- The programs of the rows are in `evaluate_when_programs.txt`, as for the other statements. WHN-263, 265 to 267 and 269 have a test which runs with `--debugging`. WHN-248 is a test of its own, with `check --json --for run,compile,java` and `analyze`, and so is WHN-255, whose source is in Shift_JIS.
- Unit tests in `when.rs`: the answer for INITIALIZE in each dialect which runs; the number of operations of WHN-203, 212, 213, 243, 250 and 251, which is one for each item or group set; the check of the finished list for a `Point` and a `SetObject` which find a changed subscript again, as no program reaches it.
- These pass through the changed code and stay as they are: NUM-099, 100, 238, 304, 311, 430, 549 and 572, CALLS-510, MDR-117 to 119, 556 and 557, the rows TABLE with INITIALIZE, `initialize_of_micro_focus` and `initialize_hrlhlhpdf90b` in `cobaltite-interp`.
