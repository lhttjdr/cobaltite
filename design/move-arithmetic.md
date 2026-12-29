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
| `crates/cobaltite-semantics/src/types.rs` | Which category can be moved to and compared with which | check, and the refusals of the three ways |
| `crates/cobaltite-ir/src/operands.rs`, `conditions.rs`, `statements.rs` | Operands, expressions, conditions; what is refused when the program is lowered | run, compiled, Java |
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
| COMP-3 | half a byte for each digit and the sign: F without a sign, C or D with one; the unused half is zero | the digits of the picture |
| COMP, BINARY, COMP-4 | the fewest which hold the digits, or 2, 4, 8, 16 with IBMCOMP; the high byte first | the digits of the picture; the bytes with NOTRUNC |
| COMP-X, COMP-5 | the same; COMP-5 in the order of the machine | what the bytes hold |
| COMP-1, COMP-2 | 4 and 8, IEEE | computing with them is the point UAR001, but for a COMPUTE of one item alone ([mf-move-floating.md](mf-move-floating.md)) |

## Steps

### An arithmetic statement

1. The operands are read. Bytes that are no number end the run with error 163.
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
3. A group on either side makes it a move of bytes.
4. A text literal, or `ALL` with one, to a number or an edited item becomes a number in the lowering (`number_of_literal`), so the three ways share it. What it is decides `text_as_number` of `cobaltite-semantics` (`texts_as_numbers.rs`), which `check` asks too, and `Settings::texts_are_integers` whether the rule holds (not with RM). A literal which is no integer becomes zero, and the error of the page goes into `Program::reported`, which `run`, `compile` and `java` tell as a warning.

### A comparison of a number with characters

1. An integer of any usage becomes its digits, without the sign, as MOVE to characters gives them (HRLHLHPDF60C, HRLHLHPDFA02). A number with decimals is refused before the run, and so is an item of BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE, which can only be moved to numbers (HRLHLHPDFA02).
2. Bytes that are no number end the run with error 163.
3. The digits are compared with the text as characters, the shorter side extended with spaces.

## Decisions

- **The register has 40 digits and is truncated, not rounded** (HRLHLPDF603S005): `1 / 3 * 3` is below 1.
- **REMAINDER is computed from the quotient as it is stored**, cut and not rounded (HRLHLHPDF80E).
- **A size error without ON SIZE ERROR stops the run**, because the page calls the value undefined (HRLHLHPDF60TU902). Storing some digits was ruled out: the program would go on with a value nobody promised.
- **IBM: an intermediate result with more than 30 digits, or 31 with ARITH(EXTEND), loses its first ones** and is no size error; a warning tells it once in a run, as the message of the vendor does (Programming Guide of Enterprise COBOL 6.5, pp. 837-840; Language Reference 6.4, p. 297: SIZE ERROR "applies only to final results"). One whose plan has fewer digits can only be exceeded by a binary item whose bytes hold more than its picture, which stays a size error (`decimal::carried`, `HexFloat.carried`). Two things are not so: `**` with more than 30 digits is not done yet and stays a size error, as the page does not tell how many digits the internal results of a power have (p. 839, NUM-475); and `ARITHMETIC"VSC2"` and the like of Micro Focus have a size error, as no page of Micro Focus tells of cutting (HRLHLPDF603S005, NUM-472).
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
- **A COMP-3 item holds 38 digits at most.** Its bytes have room for one more, which is error 163 as other bytes that are no number.

- **A text literal which is no integer is reported, and the program goes on with zero** (HRLHLHPDFA02: "an error is reported, and zero moved to the target"). `check` has it as an error; refusing the run was ruled out, as the page gives the result.
- **A numeric VALUE of an edited item is edited without BLANK WHEN ZERO** (HRLHLHPDF40R), also in a report, and is the value of a level 88 as characters (`edited_value`), so SET and IF agree. SET with the literal 0 for an item with BLANK WHEN ZERO is UDT061 ([control-flow.md](control-flow.md)). A text of a level 88 goes into the item unedited (HRLHLHPDFC03).
- **An edited item whose characters do not fit its picture is zero as a number** (HRLHLHPDFA02), for Micro Focus only (`Editing::with_zero_for_others`).

## Refusals

| What | Where | Code |
| --- | --- | --- |
| COMP-1 and COMP-2 in an expression with another operand or in a comparison, or as a receiver where the nearest number and the cut one can be told apart ([mf-directive-values.md](mf-directive-values.md#stores-into-comp-1-and-comp-2)) | before the run | UAR001 |
| An exponent that may not be an integer | before the run | UAR004 |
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

Java refuses, before it translates: NOTRUNC binary items, the signs of SIGN"EBCDIC", changing some digits of a number, a currency string. Compiled programs refuse SPZERO, and Java does too.

## Known limits

- A bitwise operator in a subscript is read as the name of one more subscript, so `E(I B-OR 1)` is refused.
- External floating-point pictures (`+9.9(3)E+99`) are not there yet: programs with them are refused. So are items of more than 8 bytes as operands of bitwise operators, and these operators with ARITHMETIC"OSVS".
- The rows with the state `defect` in the table are known to differ from the page.
- Rows with the state `unsettled` rest on no page. Where such a program is accepted, the three ways agree with each other, which is no evidence.
