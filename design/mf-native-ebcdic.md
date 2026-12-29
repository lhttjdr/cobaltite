# NATIVE"EBCDIC" with ASCII data

`NATIVE"EBCDIC"` without `CHARSET"EBCDIC"`: comparisons and sort keys go by the order of EBCDIC, and the data stay ASCII. Cases: [cases/mf-directive-values.tsv](cases/mf-directive-values.tsv), the rows named below. What was searched: [the pages](../docs/evidence/micro-focus.md#mf-native-ebcdic-alone), [the web](../docs/evidence/micro-focus.md#mf-native-ebcdic-web).

## Purpose and limits

- For the dialect MF, where `NATIVE"EBCDIC"` holds at the end of the directives and `CHARSET"EBCDIC"` does not. With `CHARSET"EBCDIC"` the bytes are EBCDIC and their own order is right: nothing changes there.
- Not here: `EBC-COL-SEQ"2"` (refused), keys of indexed files (always ASCII, HRCDRHCDIR4I), the order of a database, DBCS and national items (by their bytes).
- The work has three slices. Each stands alone, and what a later one opens is refused before the run until then.

| Slice | What it does | Rows |
| --- | --- | --- |
| 1 | The order, its point, relations, level 88, `EVALUATE`, `SEARCH ALL`, `SORT`, `MERGE`, `MAX`, `MIN`, `ORD-MAX`, `ORD-MIN`, `ORD`, `CHAR`, `HIGH-VALUE`, `LOW-VALUE` | MDV-025 to 028, 030 to 033, 115, 118 to 132, 168 to 173, 201, 203, 204, 206 to 237; MDR-028 |
| 2 | `ALPHABET` with literals or `NATIVE`, `CLASS` with `THROUGH` or a number, `SYMBOLIC CHARACTERS`, `CODE-SET` with `NATIVE` | MDV-029, 117, 164 to 167, 202, 205 |
| 3 | `ALPHABET ... IS EBCDIC` everywhere; `COLLATING SEQUENCE` of `SORT` and `MERGE` moves from code page 37 to this table | MDV-116, 200 |

The rest of this page is slice 1.

## Data and states

**One order.** `Collation` of cobaltite-runtime has the places. For this order it also has a range for each byte: the lowest and the highest place which the pages leave open for it. Run, compiled programs and Java take both from there.

**Places.** Every byte has a place of its own, 0 to 255: that of `TO_EBCDIC` in `crates/cobaltite-runtime/src/charset.rs` (code page 437 to 37), with nine changes:

| Byte | Place | Why |
| --- | --- | --- |
| X"14", X"15" | X"3C", X"3D" | DC4 and NAK in the table of HRLHLHACHA01 |
| X"1A", X"1C", X"7F" | X"3F", X"1C", X"07" | SUB, FS (IFS) and DEL there |
| X"FF" | X"FF" | `HIGH-VALUE` is this byte (HRLHLHCLANU014F004) and the highest character (HRLHLHPDF205) |
| X"B0", X"B1", X"C9" | X"B6", X"B5", X"41" | these three have no place in the table; they take the places which X"14", X"15" and X"FF" left free, so that no two bytes share one |

The 124 characters with a place in the table, in its order; X"FF" comes after them and is not in the list. This list is from the page and is the expected value of the unit test:

```
00010203097F0B0C0D0E0F101112130818191C1D1E1F0A171B05060716041415
1A202E3C282B2621242A293B2D2F2C255F3E3F603A2340273D22616263646566
6768696A6B6C6D6E6F7071727E737475767778797A7B4142434445464748497D
4A4B4C4D4E4F5051525C535455565758595A30313233343536373839
```

**Ranges.**

| Byte | Range |
| --- | --- |
| the 124 of the list and X"FF" | its place alone |
| X"7C", the vertical bar | X"4F" to X"FA": the table prints it at X"4F", X"6A" and X"FA" |
| `[`, `]`, `^` and X"80" to X"FE" | X"01" to X"FE": no page gives a place; below X"FF" and above X"00", which are the highest and the lowest |

**Decided or not.** The order of two different bytes is *decided* if their ranges have no place in common. Else it is *undecided*, and whoever needs the direction asks the point. So `|` is behind a space, `.`, `<`, `(` and `+` by every reading, and kanji are below `HIGH-VALUES`, and these programs run.

**The point** `UDI084`, `unspecified.directives.native-ebcdic-place`, class `unknown`, scope `MF`, in `crates/cobaltite-rules/unspecified/directives.toml`:

- what: "the place in the order of NATIVE\"EBCDIC\" of [, ], ^, | and the bytes above X\"7F\", where it decides a comparison, a sort, FUNCTION ORD or FUNCTION CHAR"
- searched: HRLHLHACHA01 and zvn1742953023759 (the table), HRCDRHCDIR4I, GUID-AFB39961 (EBC-COL-SEQ), prnals 7.9.3 of Object COBOL 4.1, the web; docs/evidence/micro-focus.md#mf-native-ebcdic-web
- values: `code-page-37`; `unguaranteed` takes it: "the places of code page 37, to which the converter of the vendor maps code page 437 by default (HHDATHCONF03, prnals 7.9); no page says that NATIVE uses them for these bytes"

## Parts

| Part | Change |
| --- | --- |
| `crates/cobaltite-runtime/src/collation.rs` | `Collation` gets the ranges, none for an order made by `Collation::new`. `Collation::native_ebcdic()` makes this order. `is_native()`. `has_place(byte)`: its range is one place. `undecided(a, b)`: nothing if the bytes are the same or decided, else the pair (byte without a place, the other one); if neither has a place, the smaller byte is the first. `Saved` gets the ranges, empty or 256 of them. The three texts below, and `ask`, which asks `decide("UDI084", …)` of `running.rs` and `noted()` |
| `crates/cobaltite-runtime/src/moves.rs` | `compare_and_tell`: the body of `compare`, gives the order and the undecided pair of the first two bytes whose places differ. `compare`: its order alone; it never asks. `compare_for(a, b, collation, holds)`: asks if the pair is there and the relation needs a direction, that is `holds(Less) != holds(Greater)`. `compare_mixed` see Steps |
| `crates/cobaltite-runtime/src/lib.rs` | `Fault::NoPlace { byte, against }`, told as `Fault::BeyondPicture` is |
| `crates/cobaltite-runtime/src/sorting.rs` | `compared`: today's `order`, with the undecided pair. `order`: `compared`, and asks. `in_order` see Steps; `used` keeps calling `order` |
| `crates/cobaltite-runtime/src/calls.rs` | `place_of_text`, `Ord` and `Character` |
| `crates/cobaltite-ir/src/environment.rs` | `program_order`, `alphabet`, `ebcdic_order`, `class_of_program`, `character_of_symbol` |
| `crates/cobaltite-ir/src/operands.rs` | `literal_text`: with the native order `HIGH-VALUE` and `LOW-VALUE` stay `Figurative::HighValue` and `LowValue`, X"FF" and X"00" |
| `crates/cobaltite-ir/src/lower.rs` | the arm which refuses `NATIVE"EBCDIC"` goes |
| `crates/cobaltite-interp/src/lib.rs` | `Condition::Texts` calls `compare_for` with its relation |
| `crates/cobaltite-llvm/src/emit.rs`, `crates/cobaltite-native/src/lib.rs` | `cbl_compare` gets the code of the relation as its last argument, as `cbl_compare_mixed` has it, and calls `compare_for`; `VERSION` in `crates/cobaltite-native/src/meta.rs` goes up by one |
| `crates/cobaltite-java/src/Cobol.java` | `Order` and what uses it, see Java |
| `crates/cobaltite-java/src/CobolSort.java` | the keys, see Java |
| `crates/cobaltite-java/src/texts.rs`, `functions.rs`, `sorting.rs`, `data.rs` | what they write for the native order, see Java |

Not changed, as they only need equality and call `compare`: `SUPPRESS` of `JSON GENERATE` and `XML GENERATE` (`crates/cobaltite-description/src/markup.rs`, `CobolMarkup.java`), and report groups. `INSPECT`, `STRING`, `UNSTRING` and indexed files do not use the order. `check`, `lint` and `graph` do not depend on it: a comparison reads the same items in any order. `check --json --for run,compile,java` tells the refusals before the run, as they come from lowering.

## Steps

### Which order a program has

`program_order`, in this order:

1. `PROGRAM COLLATING SEQUENCE` is there: its alphabet. `STANDARD-1`, `STANDARD-2` and `ASCII` are the order of the bytes, also with `NATIVE"EBCDIC"`.
2. Else, in a contained program or a method: that of the outer unit, also if that is the order of the bytes.
3. Else, with `native_ebcdic` and without `CHARSET"EBCDIC"`: `Collation::native_ebcdic()`.
4. Else none.

`SORT` and `MERGE` take their `COLLATING SEQUENCE`, else this order. That is as today and needs no change, for tables too.

### A comparison

1. Everything which `compare` does today before it looks at the characters: faults of numbers, national and DBCS items, boolean items without an order, figurative constants, spaces behind the shorter one.
2. The first two bytes with different places give the order. None: equal.
3. `=` and `NOT =`: done. The point is never asked.
4. `<`, `<=`, `>`, `>=`: if these two bytes are undecided, the point is asked. Refused: the run ends at the statement. Accepted: a notice, and the order of the places counts.

Each relation is asked alone: `A < B OR A > B` stops, though its result is the same either way. `SEARCH ALL` asks `=` first and then `<`, so it stops only where the direction of the search is undecided.

`compare_mixed` (`DBSPACE"MIXED"`): the order and the pair first. Equal, or not `mixed_equal`: as in 3 and 4. Else, `defined`: equal. Else the point is asked if the relation needs a direction, and then today's rule with `MixedSpaces`.

### A sort

`in_order`:

1. Each record is compared with itself, as today, which finds keys that are no numbers.
2. The records are sorted by `compared`, without asking. The places are 256 different ones, so this order is total and the sort cannot fail.
3. Each record is compared with the next one by `order`, from the first pair on, which asks for each undecided pair. The first refusal is the error of the sort.

This finds an undecided pair exactly if there is one among all pairs. At the first byte where two records differ, all records between them have the same bytes before it, and their places go up step by step. If every step is decided, each range lies wholly before the next, so the first lies wholly before the last. The same holds for several keys and for descending ones. So all three ways tell the same pair, whatever their sort algorithm does.

A refusal comes after the files of `USING` were read and closed and before those of `GIVING` are opened or the output procedure begins; a table is not written back.

`MERGE` also asks while it reads: `used` compares each record of a file with the one before by `order`.

### Functions

- `MAX`, `MIN`, `ORD-MAX`, `ORD-MIN` (`place_of_text`): first the place of the result, by `compare`, as today. Then each other argument, from the first, is compared with the result, and an undecided pair asks the point. So `MAX` of two kanji and X"FF" is X"FF" and runs.
- `ORD`: a byte without `has_place` asks the point; then its place plus 1. X"00" is 1, X"FF" is 256.
- `CHAR`: a number from 1 to 256 whose byte has no `has_place` asks the point. Other numbers are the error of today.

### Java

- `Cobol.Order` gets a second constructor `(positions, characters, lowest, highest, point)`; `lowest` and `highest` are strings of 256 characters like `positions`, `point` is what `decided_point("UDI084")` gives. The first constructor stays for the other orders.
- `order_of` writes the second one for a native order, with `new String[] {…}` for the point in the call itself. Not a constant of its own: the field `collation` is initialised before the constants at the end of the class, and would get `null`.
- `Order.inOrder(a, b)`: `compare`, and asks at the first two characters whose places differ. `compare_texts` writes it for `<`, `<=`, `>` and `>=` with a native order; with another order it writes `compare`, as today.
- `compareMixed`, `placeOfText`, `character` and a new `Order.ord(char)` follow the steps above. `functions.rs` writes `ord` for a native order. The relation of `compareMixed` is there already.
- `CobolSort`: a key is an object of a small class `Key` with its part of the record, its comparison, its order or none, and whether it descends. `text`, `number` and `floating` give one, `reversed()` turns it, `begin` takes them. So the code which `sorting.rs` writes stays the same. `sort()` does the three steps, and `readAll` asks for each pair. A comparator which throws inside `List.sort` is not used: it would tell another pair.
- A refusal is an `IllegalStateException` with the text and the refusal in brackets behind it; an accepted one goes to `Cobol.noted`. Both as `digitsOfPicture` does it.

## Decisions

- **The point is not asked inside `compare`.** `SUPPRESS`, and every `=`, would stop then, though no order is needed.
- **Ranges, not a list of bytes without a place.** A refusal asks for what is certain: where every reading of the table gives the same order, the program runs.
- **X"01", X"02" and X"03" against a byte without a place are undecided.** That they are the lowest after X"00" would follow only if no two characters share a place, which no page says.
- **`.` is at X"4B".** The second one, at X"70", stands where the table has a blank in other editions; the character is ours to choose there, and X"4B" lies between the cent sign and `<` in every edition.
- **The braces are at X"C0" and X"D0"**, where the table prints `(` and `)`, which it has at X"4D" and X"5D" too (HRLHLHCLANU933, ED 2.1 ja).
- **Bytes of `COMP`, `COMP-3` and `COMP-5` in a group count as characters.** The vendor calls the results of such comparisons "likely to produce meaningless results" (prnals 7.9.3 of Object COBOL 4.1) and does not forbid them. They run where characters of the table decide.
- **The order of a refusal does not depend on the policy.** The records are sorted by the same places at every level; the level only says whether an undecided pair stops the run.
- **Ruled out:** refusing by the description of the items before the run, which would stop every sort by a group with `COMP-3`; stopping at the first byte without a place, which would stop equality and records which differ earlier.

## Refusals

Before the run, from lowering, so that nothing is executed or translated. They are "not yet", no points, and no level accepts them. Only what a statement or another clause uses is looked at: an alphabet, class or symbolic character which nothing uses is not refused.

| What | Where | Text |
| --- | --- | --- |
| an alphabet other than `STANDARD-1`, `STANDARD-2` and `ASCII`, as `PROGRAM COLLATING SEQUENCE`, in `SORT` or `MERGE`, for `CODE-SET`, or behind `IN` of `SYMBOLIC CHARACTERS` | `alphabet`; `ebcdic_order` gives nothing with the native order, so that `alphabet` is asked | `not supported: the order of characters of {name}, which is {its words}, with NATIVE"EBCDIC": only STANDARD-1, STANDARD-2 and ASCII are done with it so far` |
| a class condition whose `CLASS` has `THROUGH` or a number; literals of characters and figurative constants alone run | `class_of_program` | `not supported: the class {name} with NATIVE"EBCDIC", as its THROUGH or number goes by the native order (HRLHLHPDF205), which is not done here yet` |
| a symbolic character without `IN` | `character_of_symbol` | `not supported: the symbolic character {name} with NATIVE"EBCDIC", as its number goes by the native order (HRLHLHPDF205), which is not done here yet` |

While the program runs, at the statement, by the point `UDI084`; the text of the refusal follows in brackets. Bytes are written as X"8A".

| What | Text |
| --- | --- |
| a relation, a sort or merge, `MAX`, `MIN`, `ORD-MAX`, `ORD-MIN` | `not supported: the order of {byte} and {other} with NATIVE"EBCDIC", as no page gives {byte} one place (HRLHLHACHA01)` |
| `ORD` | `not supported: FUNCTION ORD of {byte} with NATIVE"EBCDIC", as no page gives it one place (HRLHLHACHA01)` |
| `CHAR` | `not supported: FUNCTION CHAR of {number} with NATIVE"EBCDIC", as no page tells which byte has this place (HRLHLHACHA01)` |

`{byte}` is the first of the pair which `undecided` gives. The text is the same with the operands the other way round, as Java turns them where the first is a constant.

## Tests

- Rows of slice 1: a case each in `apps/cobaltite-cli/tests/directive_cases.txt`, run, compiled and in Java, named after the row (`mdv-025`), unless the row says otherwise. The rows of slices 2 and 3 get their case there too, with `no` for the three ways and the words of the refusal behind `--- not yet`: that is the test of the refusals before the run. `mdr-028` changes from `wrong` to `yes`, and the refusal in `crates/cobaltite-interp/tests/ebcdic.rs` goes.
- `directive_cases.rs` gets a part `--- unspecified <code>=<level>`, given as `--unspecified` to the three commands, for MDV-120 and 226.
- MDV-227 is a test in `apps/cobaltite-cli/tests/policy_of_file.rs`, MDV-236 in `apps/cobaltite-cli/tests/check_for.rs`, MDV-237 in `crates/cobaltite-interp/tests/sql.rs`.
- Unit tests in `collation.rs`: 256 different places; the list above; the ranges; `Saved` there and back. In `sorting.rs`: for sets of records from a fixed seed, with one and two keys, up and down, the sort asks exactly if some pair is undecided.

## Documents which change with the code

- `docs/using/directives.md` (en, zh, ja): a section "The order of characters with NATIVE"EBCDIC"", and a row in "From the message to the remedy". It says: such programs were refused before the run and run now; which order; which bytes stop a comparison or a sort, with the message; what to do: `--unspecified UDI084=unguaranteed`, or `COLLATING SEQUENCE` of an alphabet which is `STANDARD-1` for that `SORT`. Its example, a table of names with a kanji one, is run by `apps/cobaltite-cli/tests/guide_directives.rs` with both remedies.
- `docs/dialects/compatibility/option-effects.md`, `docs/unspecified-behaviour.md` (en, zh, ja), `docs/unspecified-inventory.tsv`, the version tables of `docs/dialects/compatibility/README.md` where they name `NATIVE`, `Unspecified.java` (written by its test), and "Known limits" of [mf-directives.md](mf-directives.md) and [mf-directive-values.md](mf-directive-values.md).

## Which programs change

- None which runs today stops or gives another result: `NATIVE"EBCDIC"` alone is refused before the run now.
- `SORT` with `COLLATING SEQUENCE` of an alphabet which is `EBCDIC`, without `NATIVE"EBCDIC"`, keeps the order of code page 37 until slice 3.

## Known limits

- All of this: not yet.
- Java does not sort tables, whatever the order.
