# MOVE, arithmetic, numbers and editing

## Purpose and limits

How numbers and texts are kept, moved, computed, edited and compared, for programs of Micro Focus with the default directives and with those that change it (TRUNC, NOTRUNC, IBMCOMP, COMP-5, SIGN, HOSTARITHMETIC, CHECKDIV, BYTE-MODE-MOVE, SPZERO).

- Cases: [cases/move-arithmetic.tsv](cases/move-arithmetic.tsv). Each row is a program in `apps/cobaltite-cli/tests/arithmetic_cases.txt`; `arithmetic_cases` runs it with `run`, compiled and in Java, and `the_table_has_the_cases` keeps table and programs the same.
- The pages here and in the table are those of Enterprise Developer 2.1 in English, those of directives of its Japanese edition, and those of the run-time system of Visual COBOL 11.0 in Japanese, unless another edition is named.
- The rules by dialect, with their pages: [semantic-rules.md](../docs/execution/semantic-rules.md), "Moves and comparisons" and the run rules.
- Not here: DBCS items, bits, functions, the screen, the computed fields of files and SQL. Of national items, STRING, UNSTRING and INSPECT there are only the cases NUM-463 to NUM-468.

## Parts

| File | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-semantics/src/types.rs`, and `moves.rs` beside it | Which category can be moved to and compared with which; the words where a MOVE cannot be | check, and the refusals of the three ways |
| `crates/cobaltite-ir/src/operands.rs`, `conditions.rs`, `statements.rs` | Operands, expressions, conditions; what is refused when the program is lowered | run, compiled, Java |
| `moved.rs` of `cobaltite-ir`, new | An item moved to an item: the two kinds with which the bytes are moved, or the refusal; what stops it at run time | run, compiled, Java |
| `crates/cobaltite-ir/src/bitwise.rs` | B-AND, B-OR, B-XOR and B-NOT: which operands, the size of B-NOT; a call of `NumberFunction::Bits` | run, compiled, Java |
| `crates/cobaltite-ir/src/arithmetic.rs` | Which kind of numbers an expression is computed in | run, compiled |
| `crates/cobaltite-ir/src/os_vs.rs` | Digits of intermediate results with ARITHMETIC"OSVS" | run, compiled, Java |
| `crates/cobaltite-runtime/src/number.rs` | `Number`: usage, sign, digits and scale; `put` stores, `cuts` tells what would be lost | run, compiled |
| `crates/cobaltite-runtime/src/edit.rs` | `Editing`: the picture as symbols; editing and de-editing | run, compiled |
| `crates/cobaltite-runtime/src/moves.rs` | MOVE, comparison, class test, DISPLAY | run, compiled |
| `crates/cobaltite-runtime/src/forty.rs`, `decimal.rs`, `exact.rs`, `float.rs`, `floating.rs` | The kinds of numbers: 40 digits (Micro Focus), 30 or 31 digits, without limit, hexadecimal and binary floating point | run, compiled |
| `crates/cobaltite-java/src/numbers.rs`, `places.rs`, `Cobol.java` | A second implementation of all of it | Java |

A rule changed in `cobaltite-runtime` therefore has to be changed in `Cobol.java` too. The rows run all three ways for this reason.

## Data and states

| Usage | Bytes | What it holds |
| --- | --- | --- |
| DISPLAY | one for each 9; the sign in bit 40h of the first or last digit, or a character of its own | the digits of the picture |
| COMP-3 | half a byte for each digit and the sign: F without a sign, C or D with one; the unused half is zero, else the point UAR020 or UAR027; for GC see below | the digits of the picture |
| COMP, BINARY, COMP-4 | the fewest which hold the digits, or 2, 4, 8, 16 with IBMCOMP; the high byte first | the digits of the picture; the bytes with NOTRUNC |
| COMP-X, COMP-5 | the same; COMP-5 in the order of the machine | what the bytes hold |
| COMP-1, COMP-2 | 4 and 8, IEEE | computing with them is the point UAR001, but for a COMPUTE of one item alone ([mf-move-floating.md](mf-move-floating.md)) |

## Steps

### An arithmetic statement

1. The operands are read. Bytes that are no number end the run with error 163. An item is read before the division it is in is looked at, so such bytes come before a division by zero, which is a size error; what is after that division is not read. Java has a test for it (`Cobol.isRead`), since it tests the divisors before it computes.
2. The value is computed once, each intermediate result cut to 40 digits; for the dialects of the IBM mainframe to the digits which the compiler plans for it, 30 or 31 at most.
3. For each receiving item in turn, its subscripts are evaluated, the value is rounded or cut to its decimals, and the size is checked after that.
4. A result that fits is stored. With ON SIZE ERROR the picture of a NOTRUNC binary item decides, not its bytes (HRLHLHCLANU939); with NOT ON SIZE ERROR alone the picture only decides whether the phrase is carried out. Where it does not fit, the item keeps its value if the statement has ON SIZE ERROR. Without the phrase the value is undefined, so the run stops, except where a page gives the value (HOSTARITHMETIC, TRUNC, and NOTRUNC, COMP-5 and COMP-X while the bytes hold it).
5. After the last item, one of the phrases is carried out, once.

### A bitwise operator

1. Each operand is lowered as any expression. Its items have to be COMP-5 or COMP-X, without decimals.
2. B-NOT becomes B-XOR with the number whose bits are all those of its operand (`bytes_of`): an item, or the result of bitwise operators, which has the size of the largest item in it. A literal within that size does not change it.
3. The two values are computed; one below zero stops the run. The result is an integer without a sign.

### MOVE

1. What is sent is evaluated once, before the first item.
2. For each receiving item its subscripts are evaluated just before its own move, then the value is converted by the category of the item.
3. A group on either side makes it a move of bytes. A level 66 of several items is one, and one of a single group (`is_group_item`; HRLHLHPDF40L, Enterprise COBOL 6.4 Language Reference, PDF p. 257), by the rule `run.renames-moves`; not for GnuCOBOL, as cobc 3.2 converts there (NUM-786 to NUM-789). For an item as the sender this and every other question about the pair (`SIGNDISCARD`, `DE-EDIT"1"`, `RM`, DBCS, `check_move`, `UAR021`) is `of_items` of `moved.rs` of `cobaltite-ir`, which needs no `Lowerer`: `move_to` calls it for each receiver, and `CHAIN USING`, whose receiver is in another program, calls it at the statement ([calls.md](calls.md#the-values-of-chain-using)). The guard of `HOST-NUMMOVE` (`stops`) and the packed number of `TRUNC"ACU"` (`cut_number`) are there too, for `check_moved` and `cut_numbers`.
4. A text literal, or `ALL` with one, to a number or an edited item becomes a number in the lowering (`number_of_literal`), so the three ways share it. What it is decides `text_as_number` of `cobaltite-semantics` (`texts_as_numbers.rs`), which `check` asks too for `MOVE` and `INITIALIZE … REPLACING`, and `Settings::texts_are_integers` whether the rule holds (not with RM). A literal which is no integer becomes zero, and the error of the page goes into `Program::reported`, which `run`, `compile` and `java` tell as a warning.
5. With `TRUNC"ACU"` a `COMP-5` receiver gets its number through a packed temporary, which cuts it to the picture (`cut_numbers`). **The receiver behind the temporary is the one that `URR061` asks for**: `cut_numbers` keeps which place each temporary stands for, and `check_shared` of `ir/src/shared.rs` puts that place into the operation before it makes the pairs, so the sender is held against it as without the directive (`MOVE S2 TO S` with S2 REDEFINES S is refused, FILES-1267). The move from the temporary to the item has no pair. An item moved to itself stays allowed, as the two are one item of one kind. `MOVE`, `MOVE CORRESPONDING`, `INTO` and `FROM` have the one function, so all four are asked.
   - **A group is not cut.** A group on either side makes it a move of bytes (3), so `cut_comp_5` and `cut_numbers` get the sender and leave its receivers as they are (`is_group_of`). Through the packed number its characters would be no number, and the run would stop (FILES-1340).
   - **One entry for other implicit moves**: `move_checked(from, to, s)` in `ir/src/statements.rs` is `check_moved`, then `move_to_all`: the guard of `HOST-NUMMOVE`, the cut and `URR061`. The end of `move_one` and `move_into` of `files.rs` call it. A statement which stores by the rules of `MOVE` and has a place and an operand calls it in place of `move_to`; it does not ask the table of kinds, which is `can_move` of the check. Which statements do, and what is special in each: [below](#moves-which-another-statement-makes).
   - **Java has the packed number as a local variable.** `declare_number_for_return_code` of `java/src/sections.rs` takes the places of the cut too: no item, storage of the program, packed, and the rule `run.comp-5-moves = "picture"`. One predicate says it, `is_cut_number` of `Translator` (`java/src/sections.rs`). `declare_temporaries` declares it before the `Move` or `Compute` which fills it, with the type for `storage(n)`: the digits alone where the picture has `P`, for which `field_type` has none. `stored` cuts to the digits, with the decimals of the picture, and keeps the sign. The `Move` behind it reads the variable as any packed number; its value fits the bytes of the item, so `storing a large number in …, which is COMP-5` is not reached.
     - `move_statement`, `moves_of_into` and `write` of `java/src/files.rs` each declare before the operation. An operation is written in its place, so a loop and a branch have a declaration of their own, and a second statement gets another name (`names.add`).
     - Receivers in turn need nothing more: the lowering gives one operation for each. No variable is read in a lambda: those ask where a sender or receiver lies (`numberIfThere`, `ifThere`), and it lies nowhere.
     - The refusal in `places.rs` and its part in `refuse_unheld` go. None of the kinds is refused in its place.
     - Tried without a build: 14 pictures by 18 senders through a written `COMP-3` item gave in Java the bytes of `run` with the directive (238 pairs; the 14 with a group stop in both), and receivers in turn, `CORRESPONDING`, functions, a loop and branches with the fields made local variables by hand.

### Moves which another statement makes

Cases: MDR-700 to MDR-728 of [cases/mf-directives.tsv](cases/mf-directives.tsv), SCR-300 to SCR-306 of [cases/screens.tsv](cases/screens.tsv).

**A statement whose page has it store by `MOVE` asks what a written `MOVE` asks: the guard of `HOST-NUMMOVE` and the cut of `TRUNC"ACU"`.** Neither page of the two directives names a statement but `MOVE` (HRCDRHCDIR8U; qeb1742953133537 of VC 12.0: "Truncate in decimal when the target of a MOVE operation is a COMP-5 field"), so the page of the statement decides:

| Statement | Its page | Guard | Cut | How |
| --- | --- | --- | --- | --- |
| `READ`, `RETURN INTO`; `WRITE`, `REWRITE`, `RELEASE FROM` | [files.md](files.md) | yes | yes | `move_checked` |
| `INITIALIZE … REPLACING … BY` an item | "the implicit statement is: MOVE sending-operand TO receiving-operand", HRLHLHPDF90B | yes, once for each sender, below | yes | `Step::Move` in `add_steps` |
| `INITIALIZE … REPLACING … BY` a literal alone | the same | a literal has no characters to ask | yes, when the program is lowered | `initial` |
| `SOURCE` and a sum counter of a report | "the implicit MOVE statement that the RWCS executes", HRLHLHRWRI0Z | yes | a printable item has `USAGE DISPLAY` (HRLHLHRWRI12) | `move_checked` in `print_line` |
| Screen `FROM` and `USING`, at `DISPLAY`, and at `ACCEPT` with `ACCEPTREFRESH` | "moves data from the associated data item to the screen item", HRLHLHPDF50C; for `USING` with `ACCEPTREFRESH` an implicit `MOVE`, HRCDRHCDIR10 | yes | an item of the screen has `USAGE DISPLAY` or `DISPLAY-1` (HRLHLHPDF50V) | `check_moved` in `move_to_screen` |
| `ACCEPT … FROM DATE`, `DAY`, `DAY-OF-WEEK`, `TIME` | "according to the rules of the MOVE statement", HRLHLHPDF801 | the date is always a number | yes | an `Accept` into the packed number, and a move |
| `STOP RUN`, `EXIT PROGRAM GIVING` an item | "as if a MOVE statement had been executed", HRLHLHPDFC06 | yes | `RETURN-CODE` is not `COMP-5` here | `check_moved` |
| `PERFORM VARYING`, `AFTER`: `FROM` | "is set to literal-1 or the current value of the data item", HRLHLHPDFB01; no `MOVE` | no | no | `assign`, as it is (MDR-710) |
| `ACCEPT … FROM ARGUMENT-NUMBER` | "receives the number of arguments", HRLHLHPDF801; no `MOVE` | no | no | `Outside::CountArguments`, as it is |
| `UNSTRING INTO`, screen `TO` and `USING` at the end of `ACCEPT`, `CHAIN USING` | HRLHLHPDFC0B, HRLHLHPDF50T, HRLHLHPDF806: each a move | not yet | not yet | they have no operand and place in the lowering |

One rule, without exceptions by statement: who calls `move_to` for a move which a page calls one, calls `move_checked`. What has no operand of the program calls `cut_comp_5` alone. Without the two directives nothing changes: `check_moved` and `cut_comp_5` then add no operation.

**1. `INITIALIZE` with an item after `BY`.** `add_steps` of `ir/src/initialize.rs`, the arm of `Step::Move`:

- It calls `check_moved(&from, s)` and `move_to_all(from, [(to, node)], s)` in place of `move_to`. Subscripts are held before, as today, so the guard asks the element which is sent (MDR-714). `URR061` is asked for the item behind the packed number (`check_shared`), so `BY` an item which redefines the receiver is refused as without the directive (MDR-705).
- **The guard is asked once for each sender of the statement, and again only where something else of it can have changed the sender.** `asked` has the nodes after `BY` (`Rc::ptr_eq`) whose guard was written. `check_moved` is called for a step whose node is not in it. A step takes a sender out of `asked` if one of its receivers can be the storage of that sender (`held::can_share`), unless it is a move of that sender itself. So an item of the group which gets a number first makes the sender valid (MDR-715), and one which gets letters makes it invalid (MDR-715, the third program), also where only the `CALL` gives both as one (MDR-728).
- A sender's own receiver does not count: if the two are one storage, `URR061` is asked right before that move and ends the run. Accepted with `unguaranteed`, the result is not guaranteed.
- The reason: Java writes a method for each paragraph, with one line for each item of a table, and a method has at most 65535 bytes. Tables of 3000 `PIC X(4)`, 1200 groups with two senders, and 2500 items or 1400 such groups in the `LINKAGE SECTION` are translated and run. With a guard before each move `javac` ends with `code too large` (MDR-716, 726, 727).
- A literal beside an item after another `BY` comes here too, as a number, and is cut by `move_to_all` (MDR-703).

**2. `INITIALIZE` with only literals after `BY`.** `initial` of `ir/src/strings.rs` makes the bytes when the program is lowered. It must not become `initialize_by_moves`: that refuses a group of variable length and more than 100000 items, and Java then refuses `FASTINIT`, all of which run today (MDR-702).

- For `Given::Replacing` alone: where `cuts_comp_5_moves` holds and `moved::is_comp_5(item, &kind)`, `cut = moved::packed_number(n)` of the number `n` in `kind`. Then `number_of_literal` and `check_move` get `Kind::Number(cut)` and its size, `digits / 2 + 1`, in place of the kind and size of the item, as `MOVE` gives them the temporary. Then the runtime moves the value into bytes of that kind, and from there, as `Source::Item`, to the item. `Given::Value` and `Given::Default` stay: `VALUE` has to be in the range of the picture (HRLHLHPDF40R), and the default is zero.
- The result is that of `MOVE` of the literal, with sign and decimals, also in a table (MDR-701), and `COMP`, `COMP-X` and all without the rule stay.

**3. The two questions of the cut** are free functions of `moved.rs` of `cobaltite-ir`, because `initial` has a `DataItem` and no `Place`:

- `is_comp_5(item: &DataItem, kind: &Kind) -> bool`: `USAGE COMP-5`, a numeric picture, and `Kind::Number`.
- `packed_number(n: &Number) -> Number`: packed, with the digits and scale of `n`, signed if `n` is or if it wraps, `Signs::Ascii`.
- `is_cut_comp_5` and `cut_numbers` of `statements.rs` call them and lose their own copy, so there is one place which makes the packed number. Whoever asks for a pair of places, as `cut_number` for `CHAIN USING`, asks these two.

**4. `SOURCE`.** `print_line` of `ir/src/reports.rs` calls `move_checked` with the node of the clause. So the `$SET` which counts is the last one before the clause, not before `GENERATE` (MDR-720). With `GROUP INDICATE` the guard is inside the condition, and an item which is not printed is not asked (MDR-719). The lines before it are in the file.

**5. The screen.** `move_to_screen` of `ir/src/screens.rs` calls `check_moved(&from, s)` first for each item, with the statement `DISPLAY` or `ACCEPT`; so here the last `$SET` before the statement counts (SCR-302, SCR-303). All moves come before the operation which shows the screen: nothing of it is shown. The bare `Operation::Move` stays, as `move_to` has rules for pairs which are not asked for the screen today.

**6. `ACCEPT FROM DATE` and the others.** At the end of `accept` in `ir/src/functions.rs`, for `from.clock().is_some()` alone: `cut_comp_5(None, [(to, target)], s)`; `Accept` goes into the place which comes back, and `move_to` moves each packed number to its item. `check_move` before it stays, and so do a typed line, `INDD` and all other sources. The clock is read once.

**7. Java.**

- `initialize` of `java/src/statements.rs`: an `Operation::Fail` whose text is `no_valid_number` of the sender of a `Move` of the statement is the guard, and is left out; the next `Move` then gets `host_num_move_guard` as a line before it. **Java leaves out a guard which the IR asks again only because two places in different areas could be one**, where no `CALL` of the run makes them one: it keeps the same `asked` by the operations, and there a receiver takes a sender out if `can_share` holds and the areas are the same or `world.has_aliases(self.id, sender)`. So a sender in `WORKING-STORAGE` or in a parameter of its own is asked once. Any other `Fail` is refused as today. Before each `Move` stands `declare_number_for_return_code`, which declares the packed number. The guard and the declaration come before both ways to write the move, that for an element (`element_of`) and `operation`.
- Not reached by the rule: a statement with several senders in turn, whose sender is a parameter which a `CALL` of the run gives together with the group, has one guard for each move, beside a look for `URR061` which it has today. A table a few items below the limit of `javac` can pass it then. HRLHLHPDF90B calls the result undefined where the sender is storage of the group.
- `accept` of `java/src/strings.rs` takes `[Accept, Move]` beside `[Accept]`: the declaration, the line of the clock, the move. `declare_number_for_return_code` and `declare_temporaries` of `java/src/sections.rs` get an arm for `Accept`.
- `routine_block` of `java/src/reports.rs` sets `self.method.lines.current` to the place of each operation, and to that of the end of the block. Without it the guard of a report stops in Java without a position, where `run` tells that of the clause.
- Nothing for the screen: Java refuses it.

**Tests.** Each `MDR` row is one or more programs of `directive_cases.txt`, which runs the three ways. The `SCR` rows need a test function of their own in `screen_cases.rs`, for `run` and compiled programs: `STOPS` of `screen_cases.txt` is for the points of the screen alone, and three of the programs have no `ACCEPT`.

**What stops, and when.** The words are those of `MOVE`: `not supported: moving S with HOST-NUMMOVE, as its characters are not a valid number`, when the statement is executed, before the receiver changes. With `SPZERO` spaces have the second text of `check_moved`; `run` alone, as the others refuse `SPZERO` (MDR-723, SCR-306). A `SOURCE` clause is no statement, and `SPZERO` is not asked for it: spaces have the first text there (MDR-725). Asked is an elementary number of `USAGE DISPLAY` as a whole; a part, a group, a counter and a number of another usage are not.

| Who is affected | Before | Now | Remedy, tried |
| --- | --- | --- | --- |
| `HOST-NUMMOVE`, also by `DIALECT"ENTCOBOL"`, `"OS390"` and `"COBOL370"`: a `PIC 9` item with spaces or letters after `BY`, in `SOURCE` or in `FROM` of the screen, to an **alphanumeric** item | the characters | the run stops | the group around the item, or a part of it such as `S(1:4)`, as sender; or `NOHOST-NUMMOVE` behind the dialect (MDR-713, MDR-718, MDR-722) |
| the same to a number or an edited item | the run stopped with error 163 | it stops with the words of `MOVE` | valid digits |
| `TRUNC"ACU"`, also by `DIALECT"ACU"`: a number with more digits than the picture of the `COMP-5` item, by `INITIALIZE … BY` or `ACCEPT … FROM DATE` and the others | all of it, or what the bytes hold: 1234567, and -0617 for 1234567 in `S9(3)` | the digits of the picture: 34567, 567 | a picture with room |
| Java with `TRUNC"ACU"`: these statements with a number of more digits | refused | run | nothing |

### A comparison of a number with characters

1. An integer of any usage becomes its digits, without the sign, as MOVE to characters gives them (HRLHLHPDF60C, HRLHLHPDFA02). A number with decimals is refused before the run, and so is an item of BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE, which can only be moved to numbers (HRLHLHPDFA02).
2. Bytes that are no number end the run with error 163.
3. The digits are compared with the text as characters, the shorter side extended with spaces.

### A comparison of packed items (GnuCOBOL)

One rule for `run`, compiled programs and Java, `cobaltite_ir::unused_half`. It starts from the items which cobc compares with their bytes, found once for each side; every later step takes this list and does not search the expression again.

1. `sources` goes through a side: `* 1`, `1 *`, `/ 1`, `+ 0`, `0 +` and `- 0` are dropped. A packed item gives itself. ABS, MAX, MIN, MEAN and MEDIAN give what each of their arguments gives, in this way, all arguments and not the first one. Anything else gives nothing: another function, as SUM or INTEGER, computes with its arguments, so nothing within it counts.
2. Each item found keeps whether it has the subscript ALL.
3. Where one side gives nothing, the half byte is left out. So it is for two items, neither from a function, which are integers of up to 18 digits, but not both COMP-6 with the same odd number of digits.
4. Else the items with an unused half byte count. If one of them has the subscript ALL, the program is refused before the run, with the name of the first such item (NUM-678, 680 to 685). Otherwise a digit in the half byte of one ends the run at the comparison, after both sides were read (NUM-687).

An item with ALL and no unused half byte (`PIC 9(5) COMP-3`) is in the list, as it makes the half byte of the other side count, and refuses nothing by itself (NUM-679, 682).

Check, lint and graph:

- `check --for run,compile,java` tells the refusal of the subscript ALL, for each command, as it lowers the program as they do. `check` alone and `lint` say nothing of it and end with 0: they tell what is wrong in the source, not what is not yet done. The graph has the same nodes and uses as for a comparison with one element (`check_for.rs::a_refused_comparison_with_all_gnucobol`).
- What depends on the contents, a digit in the half byte, none of them tells: they read no contents (`check_for.rs::contents_of_an_unused_half_byte_are_not_told_uar020_uar027`).

### A single integer added to a binary item, for GnuCOBOL

cobc 3.2 adds one small integer to a binary item in its bits: `SUBTRACT 1 FROM N` with `N PIC 9(4) COMP-5` and 0 gives 65535, and not 1. All of it is measured, with 82 kinds of receiver, 160 statements and ten `-std` ([receivers](probes/gc-add-below-zero/receivers.txt), [operands and places](probes/gc-add-below-zero/cobc-3.2.txt)).

**One integer** is: a literal without a decimal point from -2147483648 to 2147483647 (for `SUBTRACT` from -2147483647), a constant of level 78, `LENGTH OF`, `FUNCTION LENGTH` and `BYTE-LENGTH`; an item without decimals and `P` of up to 9 digits, or binary of up to 4 bytes, `INDEX` too. Several literals count as their sum, and an item with the literal 0 behind it as the item; not with `-std=acu` and `realia`, where these are two operands. Not one integer: 10 digits, 8 bytes, decimals, `P`, `COMP-1`, `COMP-2`, 0 before an item, any other function. The figurative constant `ZERO` alone counts as the literal 0, with its rules (NUM-772).

**Two rules**, for each receiver by itself:

| Rule | Statement | Receiver | Phrases |
| --- | --- | --- | --- |
| 1. The sum is made in the bits of the receiver | `ADD`, `SUBTRACT` of one integer, both with `CORRESPONDING`, `SET UP BY`, `DOWN BY` | an integer in binary which is not cut to its picture: `COMP-5`, `BINARY-CHAR` to `BINARY-DOUBLE`, `INDEX`; `COMP`, `COMP-4`, `BINARY` where `run.binary` is `"bytes"` | none. Not `ON SIZE ERROR`, not `ROUNDED`, and not `NOT ON SIZE ERROR` alone, see below |
| 1a. The same | the step of `PERFORM VARYING` with one integer | the same, and `COMP`, `COMP-4`, `BINARY` which is cut too | |
| 2. The integer counts as a signed number of 32 bits: 4000000000 in four bytes without a sign is -294967296 | as 1 | every receiver, also with decimals, zoned, `COMP-6`, `COMP-1`, `COMP-2` and packed up to 9 digits; not a binary one which is cut, and not a packed one of 10 or more digits, see below | as 1 |

Everything else stores the absolute value in an item without a sign, as before: `COMPUTE`, `GIVING`, `MULTIPLY`, `DIVIDE`, `MOVE`, two operands, `ON SIZE ERROR`, `ROUNDED`.

**`NOT ON SIZE ERROR` alone** leaves every statement as it is today: `SUBTRACT 1 FROM N` with 0 gives 1. That is right for `COMP`, `COMP-4` and `BINARY`; for `COMP-5`, `BINARY-CHAR` and the like cobc stores the bits (65535), and a result which is too large with its last bytes, in every arithmetic statement: not yet ([measured](probes/gc-add-below-zero/not-alone.txt)).

**What is cut is a rule of each dialect, for `COMP` and for `COMP-5` apart:**

| `-std` | rule set | `COMP`, `COMP-4`, `BINARY` | `COMP-5` |
| --- | --- | --- | --- |
| `default`, `acu`, `rm` | `GC`, `GC+ACU`, `GC+RM` | cut | not cut |
| `cobol2002`, `cobol2014` | `GC` | cut | no word there |
| `mf`, `ibm` | `GC+MF`, `GC+IBM` | not cut | not cut |
| `mvs`, `realia` | `GC+MVS` | not cut | not cut |
| `bs2000` | `GC+BS2000`, see below | cut | not cut |
| `gcos` | `GC+GCOS`, no rules to run | `COMP` is packed, the others cut | packed |
| `cobol85`, `xopen` | `GC+COBOL85`, no rules to run | cut | not there |

**`GC+BS2000` is a rule set of its own**: `SUBTRACT 1 FROM` a `COMP` item with 0 gives 1 with `-std=bs2000`, and 65535 with `GC+MVS`.

- `rules/GC+BS2000.toml` is `GC+MVS.toml` with two other values: `run.binary = "picture"`, and `run.performs-left = "stay-active-with-one-count"`, as with `-std=default`. The evidence of both is `measured`. All else is what cobc shows for both: sizes, data without a value, `DISPLAY` with the digits of the bytes, `MOVE` of decimals, names of files (40 programs, [bs2000](probes/gc-add-below-zero/bs2000.txt)).
- `GC+MVS` keeps its values, for `mvs` and `realia`; its first lines no longer name `bs2000`.
- The name goes into `BUILT_IN` of `lib.rs`, the lists of `tests/files.rs` (the one of `performs-left` with the sets that stay with one count) and `rules_of` in `compare_cobc.rs`, which takes `bs2000` out of the line of `mvs`.
- `docs/dialects/gnucobol-layout.md`, en, zh, ja: a row of its own, `GC,GC+BS2000`, with the layout of `mvs`; and the sentence on the sets which run.

**A difference which stays.** A packed item (`COMP-3`) of 10 or more digits and an operand in four bytes without a sign: `SUBTRACT D FROM N`, 5 less 1, gives 4294967300 with cobc, and an operand above 2147483647 leaves the item as it was with a phrase or `ROUNDED`, for `COMP-6` too. Here the sum is the arithmetically right one, 4 (NUM-758). It is in the list of what differs from cobc.

How it is reached:

1. `adds_to_half` in `statements.rs` of the lowering becomes `adds_single_integer`: the bits `ADDS_SINGLE` and `ADDS_SMALL`, set where `unused_half` is `LeftOut`, which is GnuCOBOL. New in it: -2147483648; `BYTE-LENGTH`; the literal 0 behind an item; the two dialects which do not add literals together (`run.literals-of-add = "apart"`, in `GC+ACU`; `realia` has the set of `mvs` and stays with the others, see Known limits); an item with `P` counts only for a packed receiver, whose rule stays. `SET UP BY`, `PERFORM VARYING` and `CORRESPONDING` go through the same function; the step of `VARYING` has a bit `STEPS` for rule 1a.
2. `store_result` in the runtime asks `Number::add_in_bits` before `add_with_half`. It answers for `ADDS_SMALL` without `ROUNDED`, and only where the statement has no phrase, not even `NOT ON SIZE ERROR` alone:
   - the amount is the sum less what the item has, taken as a signed number of 32 bits (rule 2);
   - a receiver of rule 1 gets its old bits and the amount, modulo its bytes;
   - with `STEPS` (rule 1a) so does a binary one which is cut;
   - otherwise a binary one which is cut, and a packed one of 10 or more digits, give no answer; nor does a packed one whose unused half byte is not zero (`add_with_half` has that case);
   - any other gets the sum with that amount, stored as before.
3. Compiled programs call `cbl_store` for a `Compute` with `ADDS_SMALL` and a receiver without a sign, or an operand of 4 bytes without one; the inline form is for the others, whose bits are the same.
4. Java: `numbers.rs` has `Math.abs` where a number loses its sign. Under rule 1 it is `(value & mask)`, for 8 bytes `Cobol.lowestBits`; under rule 2 an operand of 4 bytes without a sign is cast to `int` first. The note says `a number below zero becomes a large one here`.

`Repr::Wrapped`, which is Micro Focus, does this in every statement and does not come here. `COMP-X` of GnuCOBOL is refused: not yet; cobc has it as `COMP-5` in both rules.

**Further results of the same work:**

- `DISPLAY` of a cut `BINARY` item whose bytes hold more than its picture shows the last digits of its picture, as cobc 3.2: `PIC 9(4) COMP` with 123456 shows 3456, with 65535 shows 5535, with 4000000000 shows 0000 (NUM-774). Its decimals are those of the picture, also where the value has fewer: 0.07 in `S9(2)V9(3)` shows +00.070 (NUM-777). With `GC`, `GC+ACU` and `GC+MF` (`unused-half-byte = "left-out"` in the runtime); `GC+IBM`, `GC+MVS`, `GC+BS2000` and `GC+RM` show the digits of the bytes, 65535; Micro Focus keeps what its bytes hold under USQ097=unguaranteed (`sql::arithmetic_with_what_binary_items_hold`).
- `JSON GENERATE` and `XML GENERATE` of a `COMP-5` item whose bytes hold more than its picture write only the digits of its picture (5535 for 65535), for GnuCOBOL, IBM and ISO 1985 (NUM-771); Java does too.
- The figurative constant `ZERO` in `ADD`, `SUBTRACT`, `SET ... UP BY` counts as the literal 0 alone, with the rules of one integer and of the unused half byte of a packed receiver that literal 0 has (NUM-772): without a phrase the half byte stays, and with ON SIZE ERROR or NOT ON SIZE ERROR alone a digit there is a size error.
- `COMP-1` and `COMP-2` DISPLAY show the exponent without a leading zero (E+8, E-6) for GnuCOBOL and ISO 1985, as cobc 3.2 (NUM-751, NUM-776).

Programs which change, for [other results](../docs/using/other-results.md), GnuCOBOL alone:

| Who | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| A counter without a sign which is counted below zero: `COMP-5`, `BINARY-SHORT UNSIGNED` and the like; `COMP` with `GC+MF`, `GC+IBM`, `GC+MVS`; `COMP` of any set in `PERFORM VARYING` | It held 1. A loop which waits for a number above its start never ended | 65535, as with cobc; the loop ends | `COMPUTE N = N - 1` keeps the old result; or describe the item with `S` |
| `PERFORM VARYING N` which counts upward to the largest number of the picture: `UNTIL N > 99`, `N PIC 99 COMP`; the same for `COMP-4` and `BINARY`, with `GC`, `GC+ACU` and `GC+RM` | 0 came after 99, and the loop never ended | N is 100 and the loop ends, as with cobc. `N` keeps 100, which its picture does not have; `DISPLAY` shows 00 with `GC`, 00100 with `GC+RM` and `GC+BS2000`, a `MOVE` to a larger item gives 100 | Nothing |
| `-std=bs2000`, for which `GC,GC+MVS` was the advice | `COMP` past its picture kept its bytes, and `PERFORM` ended as on the mainframe | `GC,GC+BS2000` cuts `COMP` and has the `PERFORM` of `-std=default`, as cobc. With `GC,GC+MVS` a `COMP` item counted below zero holds 65535 now | Write `GC,GC+BS2000` |
| An operand of four bytes without a sign, above 2147483647, in `ADD` or `SUBTRACT` | The number itself | The number less 4294967296, as with cobc | `COMPUTE`, or an operand of `PIC 9(10)` |
| `DISPLAY` of a `COMP`, `COMP-4` or `BINARY` item whose bytes hold more than its picture, with `GC` and `GC+ACU` | All digits of its bytes | The last digits of its picture, as with cobc (NUM-774) | Use a larger picture or `MOVE` to `9(6)` |
| `JSON GENERATE` and `XML GENERATE` of a `COMP-5` item whose bytes hold more than its picture, GnuCOBOL, IBM and ISO 1985 | All digits of its bytes | The digits of its picture (5535 for 65535), in Java too (NUM-771) | Use a larger picture |
| `COMP-1` or `COMP-2` DISPLAY with an exponent below 10, GnuCOBOL and ISO 1985 | `1.2345679E+08` | `1.2345679E+8`, as with cobc (NUM-751, NUM-776) | Nothing, or change a record or comparison |

## Decisions

- **The register has 40 digits and is truncated, not rounded** (HRLHLPDF603S005): `1 / 3 * 3` is below 1. A numeric function result of an approximation is cut to 39 digits; see [strings-functions.md](strings-functions.md).
- **REMAINDER is computed from the quotient as it is stored**, cut and not rounded (HRLHLHPDF80E). So with `P` in its picture the last digits do not count, in every dialect and with each `ARITHMETIC` of Micro Focus, which tells only of expressions (HRLHLPDF603S005; `statements::quotient_scale`). Where the page does not tell the place of the last digit it is a point, decided when the program is lowered:
  - UAR025, `REMAINDER"2"` with `P`: "enough digits" (HRCDRHCDIR96) can be the last ones too, which the item lacks. Without `P` nothing is open: an item has every digit before its last place, and that place is the one of identifier-3 (HRLHLHPDF80E).
  - UAR026, IBM with `P` and `ROUNDED` or editing: the quotient is in an intermediate field without places (Language Reference of Enterprise COBOL 6.4, p. 338). Without them it is "identifier-3, the quotient". Its sign and first digits count also where identifier-3 has not got them (HRCDRHCDIR96), so the field of X3.23-1985, p. VI-81, with the digits and the sign of identifier-3, is not that of IBM, and its decimal point is no evidence for IBM either.
- **A size error without ON SIZE ERROR stops the run**, because the page calls the value undefined (HRLHLHPDF60TU902). Storing some digits was ruled out: the program would go on with a value nobody promised.
- **IBM: an intermediate result with more than 30 digits, or 31 with ARITH(EXTEND), loses its first ones** and is no size error; a warning tells it once in a run, as the message of the vendor does (Programming Guide of Enterprise COBOL 6.5, pp. 837-840; Language Reference 6.4, p. 297: SIZE ERROR "applies only to final results"). One whose plan has fewer digits can only be exceeded by a binary item whose bytes hold more than its picture, which stays a size error (`decimal::carried`, `HexFloat.carried`). The quotient of DIVIDE with REMAINDER is such a result (Language Reference 6.5, p. 347: it is "in an intermediate field"), and so are, by us, the product and the difference for the remainder: `limited_division` cuts the rounded quotient, the exact one, the product and the difference, each with 30 digits less its own decimals before the point, and the Java does the same (`carried_quotient`, `carried_remainder`; NUM-710 to NUM-715, NUM-719). Known limit: the places before the point are 30 less the decimals of the quotient alone; `dmax` (p. 836) would count those of the dividend and of the remainder too, and no page tells whether it does for this field. With a dividend `9(13)V9(5)` of 10**12 and a divisor of 10**-14 the statement has a size error with `REMAINDER`, and none without it, in each way. The product has as many decimals as the quotient and the divisor together, 30 at most, where the table of p. 837 leaves it 30 less its places before the point: the remainder can differ in its last digits when they are more than 30 (NUM-725, a defect in each way; the guide has what is shown). Two things are not so: `**` with more than 30 digits is not done yet and stays a size error, as the page does not tell how many digits the internal results of a power have (p. 839, NUM-475); and `ARITHMETIC"VSC2"` and the like of Micro Focus have a size error, as no page of Micro Focus tells of cutting (HRLHLPDF603S005, NUM-472).
- **Positions of a national item are characters** in reference modification, STRING, UNSTRING and INSPECT (Language Reference of Enterprise COBOL 6.4, pp. 75, 358, 459, 466). Java keeps the item as its bytes, and has one `char` for each position while such a statement works.
- **MOVE to an item without a sign gives the absolute value, but COMP-X and COMP-5 get the complement of two** (HRLHLHPDFA02, HRLHLHCLANU943).
- **The sign of a number is left out when it is compared with characters.** The page has the number moved to a DISPLAY item, but its first rule makes the comparison one of characters, and MOVE of a signed number to characters does not move the sign (HRLHLHPDF60C, HRLHLHPDFA02).
- **Bytes that are no number end the run with error 163 in all three ways.** The vendor has this for intermediate code, and for generated code with CHECKNUM (HRRTRHRTSW0E, switch F, on by default); without CHECKNUM, the default, a generated program goes on with an undefined result (HRCDRHCDIR1V).
- **De-editing follows the picture of the item which is sent** (HRCDRHCDIR2K, DE-EDIT"2"). With DE-EDIT"1" its digits count as they stand ([mf-directive-values.md](mf-directive-values.md)).
- **COMP-5 and COMP-X of `X(n)` are moved to characters with the digits of their type**, 2, 4, 7, 9, 12 and so on; digits before them are lost (HRLHLHPDF40Q and the vendor's forum, [evidence](../docs/evidence/micro-focus.md#mf-binary-beyond-picture)). Showing all digits of the value was ruled out by the output which the vendor gives.
- **A numeric picture has no such page**, so a value with more digits than the picture is the point UAR013, asked where the characters are needed (`Number::characters`, `Cobol.digitsOfPicture`): DISPLAY, arithmetic and moves to numbers have all digits.
- **Bitwise operators work on values, not on bytes.** The smaller operand is moved to an item of the size and type of the larger one (HRLHLPDF603S002), so its value counts; for integers without a sign the size changes the result of B-NOT only.
- **A literal larger than the items is refused with B-OR and B-XOR**: with a result of "the size of the largest item used" its high bits are lost, with one of its own size they are not, and no page tells. With B-AND both give the same. A computed operand counts with its value, and is looked at when the program has it: `Bits` then has the largest value of the largest item used anywhere in the operands as its third number. So `N2 B-XOR N3 + 1` of the page runs.
- **B-NOT takes the size of the storage**, 65533 for 2 in two bytes, not the digits of the picture (HRLHLPDF603S002).
- **The rule for the operands wins over the examples of 6.0 to 12.0**, which have a DISPLAY item ([evidence](../docs/evidence/micro-focus.md#mf-bitwise-operands)).
- **Operands which share storage** are the point URR061 for Micro Focus and IBM (HRLHLHDPF60RU031; pp. 326 and 327 of the Language Reference of Enterprise COBOL 6.4; [evidence](../docs/evidence/micro-focus.md#overlapping-operands)). `Operation::Shares` stands at the start of the statement with the pairs which may meet, so nothing is done before the refusal; whether a byte is shared is asked with the places of that moment.
  - Bit items share storage only by a common bit: two in one byte beside each other do not (NUM-581, 582; HRLHLHPDF40V). Where a subscript which is no literal moves an item of several bytes, a pair which could have a common bit at some distance is asked by whole bytes, so that it can be refused without one.
  - Micro Focus excepts operands of one data description entry in MOVE, STRING and arithmetic. The pages of UNSTRING, INSPECT, INITIALIZE and the files have no such exception. A redefinition is another entry, also where it starts at the same byte (NUM-574), and so are a group and its first item.
  - IBM has no such exception, but tells two forms of MOVE: both operands start at the same byte (NUM-446), but not to a justified item (NUM-505), and the fill with one character (NUM-447).
  - `unguaranteed` does the steps of the statement in order.
  - MOVE and arithmetic find each receiver when its turn comes (HRLHLHPDFA02, HRLHLHDPF60RU032; IBM pp. 429, 326 and 366). A pair whose receiver an earlier receiver numbers, as in `MOVE X TO I T(I)`, is therefore asked right before that receiver is changed (`Pair::late`; NUM-484, 485, 488 to 491, 516 to 523, 527 to 529 and 580). The receivers before it have their values then. Its check stands right before the operation, which asks it; the sender is found at the start. A receiver is no pair with itself, as in `ADD 1 TO I T(I)`, where `I` can be 0 before (NUM-524 to 526). Java refuses a MOVE of a number whose receivers are such items and a group (NUM-529, 580).
  - STRING, UNSTRING and INSPECT find all operands at the start, so the pairs are asked with the numbers of then (NUM-492 to 495).
  - INTO, DELIMITER IN and COUNT IN of one UNSTRING are no pairs among themselves, as they only get something (HRLHLHPDFC0B; NUM-426, 427, 458, 565, 506, 507), nor are two counters of INSPECT (NUM-508, 509).
  - Two items which get the result of an arithmetic statement are a pair for IBM, whose rule names all operands (p. 326; NUM-500, 502, 503). For Micro Focus each is a statement of its own (HRLHLHDPF60RU032; NUM-501).
  - A function is no storage of the program (NUM-498, 499).
  - STRING of Micro Focus within one entry goes one character at a time (NUM-422, HRLHLHPDFC07). Whether its delimiter is looked for before the characters are moved is the point URR068, asked only where that changes the result (NUM-496, 497).
  - Characters which are not known after a statement of SQL stay so where they go one by one (`unknown::moved_over`), and the fill of IBM needs the characters before the item to be known, unless it is one (`characters_not_known_which_are_moved_again_usq076_hrcdrhcdir8g_hrlhlhpdfc07` in `guide_sqlerrd.rs`).
  - GnuCOBOL has no point: what cobc 3.2 does is the rule (NUM-444, NUM-445).
- **A COMP-3 item holds 38 digits at most.** Its bytes have room for one more, which is error 163 as other bytes that are no number.

- **A text literal which is no integer is reported, and the program goes on with zero** (HRLHLHPDFA02: "an error is reported, and zero moved to the target"). `check` has it as an error; refusing the run was ruled out, as the page gives the result.
- **A numeric VALUE of an edited item is edited without BLANK WHEN ZERO** (HRLHLHPDF40R), also in a report, and is the value of a level 88 as characters (`edited_value`), so SET and IF agree. SET with the literal 0 for an item with BLANK WHEN ZERO is UDT061 ([control-flow.md](control-flow.md)). A text of a level 88 goes into the item unedited (HRLHLHPDFC03).
- **An edited item whose characters do not fit its picture is zero as a number** (HRLHLHPDFA02), for Micro Focus only (`Editing::with_zero_for_others`).
- **The sign is moved independently of the digits which are cut** (HRLHLHDPF60RS005): `Number::put_result` and `Editing::edit_signed` take the sign of the whole value, before rounding and cutting. Only MOVE and arithmetic statements do so, which the page names; what else stores a number (SQL, the screen, XML) does not. Items without a sign, binary items and `BLANK WHEN ZERO` show none.
- **A zero with that sign is moved to a number with its sign** ("the sign of the sending item is placed in the receiving item", HRLHLHPDFA02), and is zero in arithmetic and comparisons. Only an edited item is the point UAR022.
- **In Java such a zero is a `Cobol.NegativeZero`**, a `BigDecimal`. An `int` cannot hold it, so `Translator::find_signed_zeros` finds the items which can get one: they are `BigDecimal` fields, and all others stay as they are.
- **BINARY-CHAR, BINARY-SHORT, BINARY-LONG and BINARY-DOUBLE are refused as the source of a MOVE to characters**, also to a group (HRLHLHPDFA02).
- **8 bytes of `COMP-X` have 18 digits up to 3.0**; from 4.0 on the page has 18 and 19, the point UAR021 (`Rules::mf_eight_bytes_have_18_digits`).

## Refusals

| What | Where | Code |
| --- | --- | --- |
| COMP-1 and COMP-2 in an expression with another operand or in a comparison, or as a receiver where the nearest number and the cut one can be told apart ([mf-directive-values.md](mf-directive-values.md#stores-into-comp-1-and-comp-2)) | before the run | UAR001 |
| An exponent that may not be an integer; a COMP-1 or COMP-2 item is one, also where UAR001 is accepted | before the run | UAR004 |
| A bitwise operator with an item which is not COMP-5 or COMP-X, or B-NOT next to another unary operator | before the run | - |
| An operand of a bitwise operator with a sign; one computed and below zero | before the run; at the statement | UAR016 |
| B-NOT of a literal or of an arithmetic result; B-OR and B-XOR with a literal larger than the items | before the run | UAR017 |
| B-OR and B-XOR with a computed operand larger than the largest item used; B-AND with such a result | at the statement | UAR017 |
| An operand of a bitwise operator which may have decimals, or with P | before the run | UAR018 |
| A computed operand of a bitwise operator with more than 127 bits | at the statement | - |
| Division by zero without ON SIZE ERROR | at the statement | - |
| A size error without ON SIZE ERROR whose value no page gives | at the statement | - |
| An index-name or index data item as an operand of MOVE | before the run | - |
| A numeric VALUE with a sign for an edited item | before the run | - |
| A text literal of digits with a sign or with spaces, moved to a number | before the run | UAR014 |
| ALL with a literal, moved to a number not of USAGE DISPLAY or NATIONAL, where the result depends on the count of positions | before the run | UAR015 |
| Characters that are no number | at the statement, error 163 | - |
| A binary item with a numeric picture and more digits than it, moved to or compared with characters | at the statement | UAR013 |
| `DIVIDE` with `REMAINDER` into an item with `P` after its digits, with `REMAINDER"2"` | when lowered | UAR025 |
| The same for IBM, with `ROUNDED` or a numeric-edited item | when lowered | UAR026 |
| A statement whose operands share a byte (Micro Focus, IBM), see Decisions | at the statement, before it changes anything; for a receiver which an earlier one numbers, before that receiver is changed | URR061 |
| STRING of a part of an item into the item, where the moved characters cover or make its delimiter (Micro Focus) | when the turn of that item comes | URR068 |
| `COMP-3` or `COMP-6` whose unused half byte is a digit but not zero, read or tested for NUMERIC (not tested: RM) | at the statement | UAR020 for MF, UAR027 for IBM, RM and ISO 1985 |
| The same for GC, ADD or SUBTRACT of a single number to an item with P at the end of its PICTURE; there also a sum past the picture with ON SIZE ERROR | at the statement, not yet (`Fault::UnusedHalfWithP`, NUM-645 to 649, 692 to 694) | cobc 3.2 counts the half byte for some amounts only (measured) |
| The same for GC, a comparison of two packed items of which one has a digit there, with decimals or P in one of them, over 18 digits, or both COMP-6 with the same odd number of digits; and of a packed item with ABS, MAX, MIN, MEAN or MEDIAN of one | at the statement, not yet (`Fault::UnusedHalfCompared`, `cobaltite_ir::unused_half`, NUM-651, 652, 670 to 673, 675, 676) | cobc 3.2 counts it over 18 digits, between such COMP-6, with decimals and with a copy by such a function, drops `* 1` and `/ 1`, and `+ 0` in some programs only; for COMP-3 and COMP-6 with other scales it does neither (measured) |
| The same for GC, where one of the items which such a comparison looks at (below) has the subscript ALL and an unused half byte | when lowered (`unused_half::refused`, NUM-678, 680 to 685) | cobc 3.2 does not compile the subscript ALL |
| The same for GC otherwise | nothing is refused: read without the half byte, also in a comparison with an item which is not packed, a literal or an expression (NUM-656, 677), and of two packed integers of up to 18 digits (NUM-650, 653 to 655, 674; all pairs measured); MOVE to a packed item and ADD or SUBTRACT of a single number treat it as cobc 3.2 (`Number::moved_with_half`, `Number::add_with_half`); a key of SORT or MERGE counts it as one more digit (`Number::order_of_keys`, NUM-657 to 663) | measured |
| RM/COBOL, any program, in Java alone | when translated: Java has only the signs of SIGN"ASCII" in digits, the dialect has those of EBCDIC (`embedded-sign`) | not yet; with a rule file which has `embedded-sign = "ascii"` it is translated and does as `run` (NUM-610, 636, 637 without, NUM-688 to 690 with it) |
| An unused half byte of A to F, read | at the statement, not for GC | no valid number |
| `X(8)` of `COMP-X` or `COMP-5` moved to or compared with characters, from 4.0 on | before the run | UAR021 |
| Zero with the sign of a negative number, moved to an edited item which shows signs or from one | at the statement | UAR022 |
| BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE moved to characters or a group | before the run | - |

Java refuses, before it translates: NOTRUNC binary items, the signs of SIGN"EBCDIC", changing some digits of a number, a currency string. Compiled programs refuse SPZERO, and Java does too.

## Known limits

- `-std=realia` does not add literals side by side together before it adds them to the item; it has the rule set `GC+MVS`, which does: not yet.
- `NOT ON SIZE ERROR` alone with `COMP-5`, `BINARY-CHAR` and the like: not yet, see [there](#a-single-integer-added-to-a-binary-item-for-gnucobol).
- `SUBTRACT -2147483648 FROM N` takes that number away in cobc, whose sign cannot be turned in 32 bits; here it is added, by arithmetic.
- `ADD` or `SUBTRACT` of two operands to an item with decimals or in floating point changes nothing with `-std=ibm` and `mvs` in cobc 3.2; here the sum is added.

- The same of INTO, where the READ or RETURN sets what numbers the element (HRLHLHPDFB02, HRLHLHPDFB04; IBM p. 453 and 459): checked where every element is within the record (FILES-548 to 551), else not.
- ACCEPT, JSON and XML statements of IBM (p. 327) are not checked for operands which share storage.
- Java refuses a MOVE of IBM between a group with OCCURS DEPENDING ON and an item later in it.
- `check` tells an overlap (`check.storage.shared`) only for whole items, by their descriptions; not for parts, tables, addresses, the fill of IBM or two items which one statement changes. Of a statement for a file it compares only the record with `FROM` or `INTO`, not `FILE STATUS`, `ADVANCING`, keys or the length of the record.
- Java does not translate INITIALIZE with FILLER, VALUE or DEFAULT yet (NUM-413): the methods which it writes for INITIALIZE set zero and spaces, and none puts the VALUE of an item back. It is refused before anything is written.
- External floating-point pictures (`+9.9(3)E+99`) are taken for Micro Focus with the pictures, `VALUE`, exact `MOVE`, `DISPLAY` and reference modification of [mf-external-floating.md](mf-external-floating.md); zero, a last digit cut or rounded, an exponent outside ±99, invalid bytes, elementary text moves, arithmetic, comparisons and the statements listed there are refused "not yet". IBM and GnuCOBOL refuse the picture. So are items of more than 8 bytes as operands of bitwise operators, and these operators with ARITHMETIC"OSVS".
- The rows with the state `defect` in the table are known to differ from the page.
- A counter of INSPECT TALLYING of GnuCOBOL which gets too small stops the run, where cobc 3.2 keeps its last digits (NUM-691); the same for a POINTER of STRING (STF-360, [strings](strings-dialects.md)).
- Rows with the state `unsettled` rest on no page. Where such a program is accepted, the three ways agree with each other, which is no evidence.
