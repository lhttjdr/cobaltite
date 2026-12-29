# STRING, UNSTRING, INSPECT, reference modification and functions

## Purpose and limits

How characters are joined, taken apart, counted and replaced, how a part of an item is taken, and what the intrinsic functions give, for programs of Micro Focus with the default directives.

- Cases: [cases/strings-functions.tsv](cases/strings-functions.tsv). Each row is a program in `apps/cobaltite-cli/tests/strings_cases.txt`; `strings_cases` runs it with `run`, compiled and in Java, and `the_table_has_the_cases` keeps table and programs the same.
- The pages here are those of Visual COBOL 11.0 in Japanese, and in the table too where a row names no other edition. Rows with `not looked at` have not run that way.
- Not here: moves and numbers ([move-arithmetic.md](move-arithmetic.md)), items of dynamic length, other dialects ([strings-dialects.md](strings-dialects.md)), the level of Micro Focus from which a function exists ([national-dbcs.md](../docs/dialects/compatibility/national-dbcs.md)), which forms of the diagrams are parsed.

## Parts

| File | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-ir/src/strings.rs` | The three statements, and what is refused in them | run, compiled, Java |
| `crates/cobaltite-ir/src/functions.rs` | Which function a dialect has, its arguments and the kind of its result | run, compiled, Java |
| `crates/cobaltite-ir/src/operands.rs` (`modifier`, `subscript`) | Reference modification and subscripts | run, compiled, Java |
| `crates/cobaltite-interp/src/strings.rs`, `lib.rs` (`part`) | The statements at run time | run |
| `crates/cobaltite-native/src/strings.rs`, `calls.rs`, `lib.rs` (`cbl_part`) | The same for compiled programs | compiled |
| `crates/cobaltite-runtime/src/functions.rs`, `statements.rs` (`reference_part`) | The values of the functions; the limits of a part | run, compiled |
| `crates/cobaltite-java/src/strings.rs`, `texts.rs`, `functions.rs`, `Functions.java` | A second implementation of all of it | Java |

## Data and states

| Statement | What it keeps while it runs |
| --- | --- |
| STRING | the relative position, in the item of POINTER if there is one; it is raised by 1 for each character moved, and by nothing else |
| UNSTRING | the relative position, the number of receivers which got something, and for each of them what was examined and the delimiter |
| INSPECT | the ranges of BEFORE and AFTER, fixed before the first comparison; which characters were matched already |
| RANDOM | the seed; 0 if the first reference has none |

A function gives an item of its own, with its own length: MAX and MIN that of the argument chosen, TRIM what is left, which can be 0.

## Steps

### STRING (HRLHLHPDFC07)

1. The senders are taken in their order, each up to its delimiter or its end.
2. Before each character the position is compared with the receiver. Below 1 or behind its end, the statement stops there with ON OVERFLOW.
3. The rest of the receiver keeps its characters; nothing is filled.

### UNSTRING (HRLHLHPDFC0B)

1. A position below 1 or behind the item is an overflow, and nothing is changed.
2. For each receiver the characters are examined up to a delimiter; the delimiters are tried in their order at each place. Without DELIMITED BY as many are taken as the receiver has.
3. What was examined is moved as MOVE does, also into a number of any usage and into an edited item, then DELIMITER IN and COUNT IN are filled.
4. Receivers used up with characters left are an overflow; what was moved stays.

### INSPECT (HRLHLHPDF90C)

1. The ranges of BEFORE and AFTER are found.
2. At each place the texts are compared in the order of the statement. The first one that fits counts or replaces, and the next place is behind it.
3. TALLYING with REPLACING is one after the other on the same item. CONVERTING is a REPLACING ALL for each character.

### Reference modification (HRLHLHCLANU045F005)

1. The subscripts are evaluated, right after them the start and the length.
2. The part has to be within the item.
3. A start or length which is no integer is cut if it is in fixed point, and rounded if it is in floating point: a COMP-1 or COMP-2 item, NUMVAL-F, a function of UAR012, and NUMVAL, NUMVAL-C, MAX, MIN, RANGE, REM and SUM where their result is no integer (STF-291, 307, 308) (`position_in_item`).
4. The part is alphanumeric, also of a number or an edited item, and not justified.

## Decisions

- **A part which is not within its item stops the run.** The page calls the result undefined and says that other items can be destroyed. Nothing is destroyed here, and the message has the three numbers.
- **An argument which the page does not allow stops the run**: the value is undefined (HRLHLHPDF790).
- **A text is no number for NUMVAL**, and spaces are none: TEST-NUMVAL gives a place for both (GUID-BDDC067E), so they do not conform.
- **The delimiters of UNSTRING are tried in their order**, not the longest first (HRLHLHPDFC0B): with `";" OR ";;"` the second one is never found.
- **The subscripts of a receiver of UNSTRING are evaluated right before its transfer**, as the general rule says. Rule 22, marked ANS85, has them evaluated once right before the search for the delimiter. The two differ only where a receiver changes the subscript of a later part of the statement; these rows are `unsettled`.
- **A counter of INSPECT which is too small stops the run.** The page does not tell what it gets (`unsettled`).
- **INSPECT with TALLYING and REPLACING evaluates the subscripts of the second part after the first one has counted.** The page has every subscript evaluated once at the start, and the statement executed as two statements one after the other (HRLHLHPDF90C). The two sentences differ only where a counter is a subscript in REPLACING, or that of the item. They stand together in every edition from Net Express 3.0 (`lrpdf9.htm`) to Visual COBOL 12.0, so these rows are `unsettled`. Among the counters of one TALLYING nothing speaks against the start: that is a defect.
- **The rules of CONVERTING for equal lengths, figurative constants and a character given twice** stand in "Syntax rules for format 4", which the books have up to 6.0 and not from 7.0 on. Equal lengths are asked for at every release; a character given twice counts the first time (`unsettled` from 7.0 on, a defect up to 6.0, where it is forbidden).
- **STRING looks at the position only before it moves a character**, so that an empty sender behind a full receiver is no overflow. A pointer of 0 breaks another rule, that it is 1 or more at the start, and no page tells what follows where nothing is moved: we take it as an overflow (`unsettled`).
- **Results which are no integers keep all their digits.** The pages of NUMVAL, NUMVAL-C, MAX, MIN, SUM, RANGE and REM have them in floating point, and none tells its digits. Only a result with more digits than floating point has can differ.
- **Items which overlap** are undefined where two entries describe them (HRLHLHDPF60RU031); the pages of UNSTRING and INSPECT have it so for one entry too, that of STRING does not say so, and its characters go one at a time. By default the run stops there (URR061, [operands which share storage](move-arithmetic.md)).

- **UNSTRING without DELIMITED BY into a number which is not DISPLAY is refused at every level (UAR019).** The page takes as many characters as the receiver has, and does not tell how many a COMP-3 or COMP item has.
- **NUMVAL, NUMVAL-C, MAX, MIN, RANGE, REM or SUM among other operands in a start or length** is in floating point only where its own result has decimals: `NUMVAL("5") / 2` is cut to 2, `NUMVAL("2.6") * 1` rounded to 3.

- **The rules for the target, the POINTER, DELIMITER IN and COUNT IN, REVERSE, UPPER-CASE and LOWER-CASE hold for every dialect of Micro Focus**: each edition read has them, Object COBOL 4.1, Net Express 3.0 to 5.1, Server Express 1.0 to 5.1, Visual COBOL and Enterprise Developer 2.1 to 12.0. The rule of TRIM is in those from 7.0 on, the first with its page.
- **A function of the user named as one of these** is not checked.
- **A part of a group is an elementary item**, so `STRING ... INTO G(1:5)` is allowed (HRLHLHCLANU045F005). A national group is treated as an elementary item.
- **A POINTER is measured by its digits, or by its bytes** where nothing cuts it to its picture: COMP-5, COMP-X, and COMP with NOTRUNC. The run stops where a COMP-5 or COMP-X item described with 9s gets more digits than its picture has, as no page tells that it holds them (`unsettled`). A size which is not always the same is not checked.

## Refusals

| What | Where | Page |
| --- | --- | --- |
| A sender, receiver or counter of another class or usage than its rule allows | before the run, `strings.rs` in `cobaltite-ir` | HRLHLHPDFC07, HRLHLHPDFC0B, HRLHLHPDF90C |
| STRING into a group; a POINTER which cannot hold the size and 1; DELIMITER IN or COUNT IN without DELIMITED BY (Micro Focus) | before the run, an error of `check`: `types.rs` in `cobaltite-semantics` | HRLHLHPDFC07, HRLHLHPDFC0B |
| REVERSE, UPPER-CASE, LOWER-CASE and TRIM of a number (Micro Focus) | the same | HRLHLHPDF71A, HRLHLHPDF71H, HRLHLHPDF70S, GUID-9DE0BF67 |
| Texts of two lengths in REPLACING and CONVERTING; BEFORE or AFTER twice | before the run | HRLHLHPDF90C |
| Functions with approximate results, UAR012: `unguaranteed` gives 40 digits | before the run, `functions.rs` in `cobaltite-ir` | [unspecified-behaviour.md](../docs/unspecified-behaviour.md) |
| UNSTRING without DELIMITED BY into a number which is not DISPLAY, UAR019, at every level | before the run, `strings.rs` in `cobaltite-ir` | HRLHLHPDFC0B |
| NUMVAL-F of a number whose exponent has no sign, or with more than 16 digits before it | when the statement is reached | GUID-5166B535, HRLHLHPDF790 |
| A start or length outside the item: a literal, or a value | before the run; when the statement is reached | HRLHLHCLANU045F005 |
| An argument outside its range | when the statement is reached | HRLHLHPDF790 |

## Known limits

- National items and their functions are not executed for Micro Focus: its manuals do not tell their bytes.
- LENGTH-AN, UUID4 and the functions of UTF-8 text (ULENGTH, UPOS, USUBSTR, USUPPLEMENTARY, UVALID, UWIDTH) are not executed yet.
- Java does not have TEST-NUMVAL, TEST-NUMVAL-C, TEST-NUMVAL-F, a part of the result of TRIM, ALL for functions of characters, items of class DBCS, nor the characters of a number with decimals yet.
- Items which share storage in one of the three statements are the point URR061 for Micro Focus and IBM (`cobaltite_ir::shared`, [move-arithmetic](move-arithmetic.md)). GnuCOBOL has no point: UNSTRING reads the sender and the delimiters again for each item (NUM-445); where they are is found once (NUM-510), and a function as delimiter is evaluated once (NUM-515).
- The rows with the state `defect` in the table are known to be wrong.
