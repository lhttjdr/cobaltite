# PIC X(n) with COMP-5 for GnuCOBOL

`PIC X(2) COMP-5` is a number for cobc 3.2, with one exception. What it holds and shows, which one place says so, and what stays refused. Cases: [cases/gc-comp5-characters.tsv](cases/gc-comp5-characters.tsv). Programs and what cobc showed: [probes/gc-comp5-characters](probes/gc-comp5-characters/cobc-3.2.txt). The bytes: [GnuCOBOL layout](../docs/dialects/gnucobol-layout.md). A `USAGE` with a number of bytes: [usage-bytes.md](usage-bytes.md).

## Purpose and limits

- `GC` and the rule sets on it, `-std=default`, `mf` and `ibm`; `acu`, `rm` and `mvs` show the same `UPON SYSERR`.
- `COMP-X` with GnuCOBOL stays refused: not yet, though cobc runs it.
- Micro Focus does not change: there the item is a number of all that its bytes hold (HRLHLHPDF40Q), with a level 88 too.

## The rule

**`PIC X(n) COMP-5` is `PIC 9(m) COMP-5`**, without a sign, with the bytes of the layout:

| n | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| m | 2 | 4 | 7 | 9 | 12 | 14 | 16 | 18 |

- It was measured by running each program with the one and with the other; they show the same in all.
- `DISPLAY` shows the digits which the bytes hold (`00065` for two bytes), and `MOVE` to characters gives the m digits (`0065`).
- **An item with a level 88 directly under it stays characters**: `MOVE 5` gives `5 `, X"3520", `ADD` is refused, and `VALUE 'AB'` at the level 88 is right. A level 88 at another item of the group changes nothing.
- n above 8 is refused by cobc, and by the layout here.

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `types.comp-5-characters` in `crates/cobaltite-rules/rules` | `"text"`, `"number"` (`MF`), `"number-without-level-88"` (`GC`); `common.toml` has `"text"` | the model |
| `crates/cobaltite-semantics/src/lib.rs`: `Program::is_number`, `DataItem::has_conditions` | The one answer | semantics, lowering, Java, check, lint, graph |
| `crates/cobaltite-ir/src/lower.rs`: `kind_of` | `Number` with m digits, `Number::digits_of_alphanumeric(n)`, where `run.comp-5` is `"by-bytes"`; `digits_held` where it is `"wraps"`, as now | run, compiled |
| `crates/cobaltite-java/src/data.rs`: `number_of_item` | The same | Java |
| `crates/cobaltite-semantics/src/types.rs`: `kind` | As now a number for each binary picture of `X`, `COMP-X` and ACUCOBOL-GT included; `Alphanumeric` only for `Program::stays_characters`: `"number-without-level-88"` and a level 88 | check, lint |
| `crates/cobaltite-ir/src/operands.rs`: `bytes_of_native` | The item as the characters of its bytes, for the statements of the next section | run, compiled, Java |
| `crates/cobaltite-ir/src/statements.rs`, `conditions.rs`, `strings.rs`, `functions.rs` | Ask it where they refuse a number today | run, compiled, Java |

- `is_number` asks the new key for `COMP-5` and `run.comp-5` for `COMP-X`, so `COMP-X` of GnuCOBOL does not come with it.
- `has_conditions` is set where a level 88 is added to the model, and goes with the copies of a `TYPEDEF`. A search through all conditions for each item would be slow.
- `GC+GCOS` has `"text"`: `COMP-5` is packed decimal there, and cobc refuses the picture.
- `prototypes.rs` asks `DataItem::is_number(true)`; it is for Micro Focus alone and stays.
- `calls.rs`, `number`: takes numeric pictures alone, for Micro Focus too; nothing is told for the size of such an argument, as today.

Every statement which takes a number follows from `Kind`, as for `9(m) COMP-5`. A sum below zero is the rule of [a single integer added to a binary item](move-arithmetic.md#a-single-integer-added-to-a-binary-item-for-gnucobol): `SUBTRACT 1 FROM N` with 0 gives 65535. It has to be there first.

## Statements which take characters

cobc takes a `COMP-5` integer without a sign where characters are asked for, in one of three ways, and `PIC X(n)` and `PIC 9(m)` alike. So the rules are for both, and `9(m) COMP-5`, which is refused in them today, runs too. Not for an item with `S`, with decimals or with another `USAGE`: not measured, refused as today.

**1. The characters of its bytes** (`bytes_of_native`: the same place as `Kind::Text`):

| Statement | Example with 65, whose bytes are `A` and X"00" |
| --- | --- |
| class condition: `NUMERIC` is true whatever the bytes are; `ALPHABETIC` and the like, and a class of `SPECIAL-NAMES`, by the bytes | `NUMERIC` true |
| comparison with `HIGH-VALUES`, `LOW-VALUES`, `SPACES`, `QUOTE` and `ALL` with a literal, `EVALUATE` too. `ZERO` and `ALL '0'` are the number 0 | `N > ALL '1'` true |
| a part, read or set: `MOVE`, `DISPLAY`, a condition, `EVALUATE`, `CALL`, `INSPECT` of it, `STRING … DELIMITED BY` it, `STRING … INTO` it, `UNSTRING` it, `BEFORE` and `AFTER` it in `INSPECT` | `N (1:1)` is `A`; `MOVE 'B' TO N (1:1)` gives 66 |
| `INSPECT N`, with `TALLYING`, `REPLACING` and `CONVERTING` | `CONVERTING 'A' TO 'B'` gives 66 |
| `STRING … INTO N`; `N` in `DELIMITED BY` of `STRING`; `UNSTRING N`; `CALL N` | `STRING '12' … INTO N` gives 12849 |
| `ORD` (the first byte), `NUMVAL`, `NUMVAL-C`, `NUMVAL-F`, the three `TEST-NUMVAL`, `CONCATENATE`, `CONCAT`, `STORED-CHAR-LENGTH`, `BIT-OF`, `HEX-OF` | `ORD` gives 66, `NUMVAL` 0 |
| `VALUE` of a literal of characters or in hexadecimal, `HIGH-VALUES`, `LOW-VALUES`, `QUOTE`, `ALL`: the bytes of a `PIC X` as long as the storage of the item, spaces behind the literal. `VALUE ZERO` is the number 0 | `VALUE 'AB'` gives 16961, X"4142"; `VALUE 'A'` 08257 |

**2. Its m digits, as `PIC 9(m)` of `USAGE DISPLAY`:** a comparison with a literal of characters, with an item or a group of characters, and `EVALUATE` with these. It is the way which Micro Focus has for any number (`any_usage` in `compared_as_is`), so that place is opened for this item. `N = '0065'` is true, `N = '65'` and `N = '00065'` are not; 12345 is `2345`.

**3. A function which gives back such an item** has its bytes, and who uses it says how they are read (`Reading` beside the text of the function, chosen in the lowering):

| Who uses it | Reading | `MIN (N 'A')`, `UPPER-CASE (N)` with 65 |
| --- | --- | --- |
| `MOVE` to characters, a comparison with characters, `EVALUATE` | the m digits | `0065` |
| `MOVE` to a number, a comparison with a number | the number | 65 |
| `DISPLAY` | the digits which the bytes hold | `00065` |
| `STRING`, `UNSTRING`, `INSPECT`, `CONCATENATE`, `CALL` | the bytes | `A`, X"00" |
| `FUNCTION LENGTH` | how many bytes | 2 |

- **`UPPER-CASE`, `LOWER-CASE`, `REVERSE`, `TRIM`** change the bytes first: `REVERSE` of 65 is 16640, `LOWER-CASE` 97; `TRIM` takes spaces (X"20") away and the rest is the number: `STRING FUNCTION TRIM (N)` gives `A` and X"00".
- **`MAX` and `MIN` with an argument of characters:** the arguments are compared as characters, the item by its m digits; of two which are equal the first wins. Where characters win, the result is that text, as today: `MAX (N 'A')` is `A`. Where the item wins, cobc reads it as the item in the table; here its digits are used instead (known limit, see below). `ORD-MAX` and `ORD-MIN` give the place by the same comparison. With numbers alone nothing changes.

**`MOVE` of a figurative constant to it:**

| Constant | `GC`, `GC+IBM` | `GC+MF` |
| --- | --- | --- |
| `ZERO`, `LOW-VALUES`, `ALL '0'` | 0 | 0 |
| `HIGH-VALUES`, `QUOTE` | each byte is that character: 65535, 08738 | 0 |
| `ALL` with digits | 38 digits of it as a number, of which the last bits stay: `ALL '1'` 29127 in two bytes | the same |
| `ALL` with other characters | the same with the low half of each character as its digit: `ALL 'ab'` as `ALL '12'` | 0 |
| `SPACES` | cobc refuses it, and so it is refused | 0 |

`GC+RM` gives 08224 for `SPACES`: each byte is a space.

`ACCEPT N FROM ENVIRONMENT` is a `MOVE` of the text: 0 where it is no number.

## Refusals

| Statement | Words | Why |
| --- | --- | --- |
| `STRING N` and `STRING N (1:1)` as what is joined; `UNSTRING … DELIMITED BY N` or a part of it; `INSPECT X` with `TALLYING FOR ALL N`, `REPLACING ALL N`, `BY N`, `CONVERTING N`, or a part of `N` there; `FUNCTION HEX-TO-CHAR (N)` | those of today for `9(m) COMP-5`; for the parts: `N (1:1) has to be of USAGE DISPLAY here: use an item PIC X(n) which redefines N (cobc 3.2, measured)` | cobc refuses it |
| `MOVE SPACES`, `VALUE SPACES`; `FILE STATUS IS N`; `ADD` and the like where a level 88 is under it; n above 8 | those of today; for `FILE STATUS`: `FILE STATUS N must be USAGE DISPLAY (cobc 3.2, measured)` | cobc refuses it |
| `DISPLAY FUNCTION TRIM (N)` | `not supported: DISPLAY of TRIM of N, a binary number, as the digits which it shows depend on the bytes which are left; MOVE it to an item first` | cobc shows 065 where one byte is left: not yet |
| a `VALUE` longer than n characters; a class condition for the result of a function | those of today | cobc cuts the first and answers the second: not yet, as today |

`DISPLAY FUNCTION TRIM (N)` showed the characters `65` here, which was wrong for every value. All others which ran go on, with the result of cobc, but for those which cobc refuses.

## Programs which change

For [other results](../docs/using/other-results.md), with examples which a test runs:

| Who | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| GnuCOBOL: an item of `PIC X(n) COMP-5` without a level 88 | `MOVE 65` stored the characters `65` and `DISPLAY` showed them; a number with more digits was cut on the right; `CORRESPONDING` left the pair out; `INITIALIZE` gave spaces | A number, as with cobc 3.2: X"4100", `00065` | Convert the files, see below; compile and translate again |
| the same: `ADD`, `PERFORM N TIMES`, a subscript, `VALUE 5`, `ACCEPT` | Refused | They run | Nothing |
| the same: a comparison with a text, as `N = '65'` | True for 65 | False; `N = '0065'` is true | Compare with the number |
| the same: a part, `INSPECT`, `STRING INTO`, `REVERSE` and the like | Took the characters `65` | Take the bytes of the number, as cobc | `MOVE N` to `PIC 9(4)` first, and take that |
| the same: `VALUE 'AB'` | The item was the characters `AB` | The same bytes, and the number 16961; `N = 'AB'` is false, `NR = 'AB'` for the item which redefines it is true | Nothing, or the redefinition |
| the same: `MAX` and `MIN` with characters | Compared the characters `65` | Compare the digits `0065`: `MIN (N '1')` is the item; where the item wins the result reads as its digits (DISPLAY width and LENGTH not yet those of the item) | Nothing |
| the same: `STRING N (1:1)`, `UNSTRING … DELIMITED BY N`, `N` as a pattern of `INSPECT`, `FUNCTION HEX-TO-CHAR (N)`, `MOVE SPACES`, `VALUE SPACES`, `FILE STATUS`, `DISPLAY FUNCTION TRIM (N)` | Ran | Refused | As under Refusals: an item `PIC X(n)` which redefines it |
| GnuCOBOL: `PIC 9(m) COMP-5` without a sign in these statements | Refused | They run | Nothing |
| Java: a program with such an item in `CORRESPONDING`, or redefined | The class did not compile | It compiles | Translate again |

`docs/execution/semantic-rules.md` gets the key `types.comp-5-characters`; [GnuCOBOL layout](../docs/dialects/gnucobol-layout.md) says that a level 88 leaves the item characters.

**Files.** Only a file which an earlier Cobaltite wrote has to be converted; one which cobc wrote is read right now. Tried in this order (GCX-027):

1. Describe the old record with the item as `PIC X(2)`, without `COMP-5`, and other names: its bytes are the characters `65`.
2. A program with two files moves it to the item of the new record, `PIC X(2) COMP-5`, and the other items one by one: `65` and `7 ` become 65 and 7.
3. Put the new file in the place of the old one. A key goes through `WRITE`, so that the order is made again.

A number of more than n digits was cut when it was stored, and cannot be had back.

The last paragraph of [CORRESPONDING](../docs/using/numbers.md#corresponding-with-binary-long-and-pic-xn-comp-x) says "not yet" of this pair and goes; so does the "not yet" in the comment of `Program::is_number`.

## Known limits

- `MAX`, `MIN`, `ORD-MAX` and `ORD-MIN` with characters run and compare the item by its m digits; where the item wins, its result is read as those digits: DISPLAY shows `0065` instead of `00065`, LENGTH is 4 instead of 2, and STRING gives digits instead of bytes. The result as the item is not yet done.
- `FUNCTION LENGTH (N (1:1))` is 2 with cobc, the length of the whole item, for a plain `PIC X(2)` too; here 1.
- `FUNCTION MEAN (N)` of one item shows `00065` with cobc and `000000065` here, for `9(4) COMP-5` too.

- `MOVE 'AB'` of characters which are no number to a `COMP-5` number gives 188 with `-std=ibm` and 0 here, for `9(4)` too. It is not of this item and has no row here.
- `VALUE 5` at an item with a level 88 is refused; cobc shows `5 `.
- Java has no `ON SIZE ERROR` for `COMP-5` of GnuCOBOL and no `SORT` of a table: not yet, for `9(4)` too.
