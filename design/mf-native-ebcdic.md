# NATIVE"EBCDIC" with ASCII data

`NATIVE"EBCDIC"` without `CHARSET"EBCDIC"`: comparisons and sort keys go by the order of EBCDIC, and the data stay ASCII. Cases: [cases/mf-directive-values.tsv](cases/mf-directive-values.tsv), the rows named below. What was searched: [the pages](../docs/evidence/micro-focus.md#mf-native-ebcdic-alone), [the web](../docs/evidence/micro-focus.md#mf-native-ebcdic-web).

## Purpose and limits

- For the dialect MF, where `NATIVE"EBCDIC"` holds at the end of the directives and `CHARSET"EBCDIC"` does not. With `CHARSET"EBCDIC"` the bytes are EBCDIC and their own order is right: nothing changes there.
- Not here: `EBC-COL-SEQ"2"` (refused), keys of indexed files (always ASCII, see Decisions), the order of a database, DBCS items (by their bytes; Java refuses them, MDV-131), national items (refused before the run whatever `NATIVE` is, `national.rs`, MDV-230).
- The work has three slices. Each stands alone, and what a later one opens is refused before the run until then.

| Slice | What it does | Rows |
| --- | --- | --- |
| 1 | The order, its point, relations, level 88, `EVALUATE`, `SEARCH ALL`, `SORT`, `MERGE`, `MAX`, `MIN`, `ORD-MAX`, `ORD-MIN`, `ORD`, `CHAR`, `HIGH-VALUE`, `LOW-VALUE` | MDV-025 to 028, 030 to 033, 115, 118 to 132, 168 to 173, 201, 203, 204, 206 to 243, 245 to 259; MDR-028 |
| 2 | `ALPHABET` with literals or `NATIVE`, `CLASS` with `THROUGH` or a number, `SYMBOLIC CHARACTERS`, `CODE-SET` with `NATIVE` | MDV-029, 117, 164 to 167, 202, 205, 244 |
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
- values: `code-page-37`; `unguaranteed` takes it: "the places of code page 37, to which the converter of the vendor maps code page 437 by default (HHDATHCONF03, prnals 7.9), but X\"B0\", X\"B1\" and X\"C9\" at X\"B6\", X\"B5\" and X\"41\", as the places which code page 37 gives them belong to X\"14\", X\"15\" and X\"FF\" by HRLHLHACHA01 and HRLHLHPDF205; no page says that NATIVE uses any of them for these bytes"
- So at that level `CHAR(66)` is X"C9" and not X"FF", as code page 37 has it, and `CHAR(182)` and `CHAR(183)` are X"B1" and X"B0" (MDV-250). The guide says the same.

## Parts

| Part | Change |
| --- | --- |
| `crates/cobaltite-runtime/src/collation.rs` | `Collation` gets the ranges, none for an order made by `Collation::new`. `Collation::native_ebcdic()` makes this order. `is_native()`. `has_place(byte)`: its range is one place. `before(a, b)`: the range of `a` ends before that of `b` begins. `undecided(a, b)`: the bytes differ and neither is before the other. `told(a, b)`: the pair for a text, first the byte without a place, then the other one; if neither has a place, the smaller byte first. `Saved` gets the ranges, empty or 256 of them. The three texts below, and `ask`, which asks `decide("UDI084", …)` of `running.rs` and `noted()` |
| `crates/cobaltite-runtime/src/moves.rs` | `compare_and_tell`: the body of `compare`, gives the order and, if the first two bytes whose places differ are undecided, this pair in the order of the operands. `compare`: its order alone; it never asks. `compare_for(a, b, collation, holds)`: asks if the pair is there and the relation needs a direction, that is `holds(Less) != holds(Greater)`. `may_be_between`: see "A range". `compare_mixed` see Steps |
| `crates/cobaltite-runtime/src/lib.rs` | `Fault::NoPlace { byte, against }`, told as `Fault::BeyondPicture` is |
| `crates/cobaltite-runtime/src/sorting.rs` | `compared`: today's `order`, with the undecided pair. `order`: `compared`, and asks. `in_order` see Steps; `used` keeps calling `order` |
| `crates/cobaltite-runtime/src/calls.rs` | `place_of_text`, `Ord` and `Character` |
| `crates/cobaltite-ir/src/environment.rs` | `program_order`, `alphabet`, `ebcdic_order`, `class_of_program`, `character_of_symbol` |
| `crates/cobaltite-ir/src/lib.rs` | a leaf `Condition::MayBeBetween { low: Half, high: Option<Half> }`, `Half` being `(Operand, Operand, Option<Mixed>)`: the subject, the bound, and what `MixedTexts` has. Only lowering for the native order makes it |
| `crates/cobaltite-ir/src/conditions.rs` | a function `range(first, second)` which `named_condition` (level 88 with `THRU`) and `rangeExpression` of `selection_in` (`EVALUATE`) call instead of `and`, and the order of the values of a level 88, see "A range" |
| `checks.rs` (`of_condition`: the operands of the halves there), `hostfd.rs` (as `Texts`) and `show.rs` of `cobaltite-ir`; `statements.rs`, `nest.rs` and `data.rs` of `cobaltite-java` | the new leaf beside `Texts` in each list of conditions. The compiler asks for it in every one, as none ends in `_`: without the leaf in `condition` of `data.rs` Java loses the check for a parameter which was not passed and for a table without a limit (MDV-256), and without it in `condition_files` of `hostfd.rs` all three lose the check for the record of a file which is not open (MDV-259) |
| `crates/cobaltite-ir/src/operands.rs` | `literal_text`: with the native order `HIGH-VALUE` and `LOW-VALUE` stay `Figurative::HighValue` and `LowValue`, X"FF" and X"00" |
| `crates/cobaltite-ir/src/lower.rs` | the arm which refuses `NATIVE"EBCDIC"` goes |
| `crates/cobaltite-interp/src/lib.rs` | `Condition::Texts` calls `compare_for` with its relation, `MayBeBetween` prepares both halves as `Texts` does (`settled`, `source`) and calls `may_be_between` |
| `crates/cobaltite-llvm/src/emit.rs`, `crates/cobaltite-native/src/lib.rs` | `cbl_compare` gets the code of the relation as its last argument, as `cbl_compare_mixed` has it, and calls `compare_for`; a new `cbl_may_be_between`, see "A range"; `VERSION` in `crates/cobaltite-native/src/meta.rs` goes up by one |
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

Each relation which the program writes is asked alone: `A < B OR A > B` stops, and so does `A >= B AND A <= C`, though the result can be the same either way. A `THRU` is one question, see the next part. `SEARCH ALL` asks `=` first and then `<`, so it stops only where the direction of the search is undecided.

`compare_mixed` (`DBSPACE"MIXED"`): the order and the pair first. Equal, or not `mixed_equal`: as in 3 and 4. Else, `defined`: equal. Else the point is asked if the relation needs a direction, and then today's rule with `MixedSpaces`.

### A range

`THRU` in a level 88 and in `EVALUATE` is one question: it stops only where one reading of the table puts the subject inside and another one outside. So the level 88 `"[" THRU "5"` is false for `"9"`, which is behind `"5"` by every reading.

`range(first, second)` of lowering gets the comparisons `subject >= low` and `subject <= high`:

1. The order of the program is not the native one, or one of the two does not end in `Texts` or `MixedTexts`: `and(first, second)`, as today.
2. Else both are taken apart into the checks in front (`HOST-NUMCOMPARE`) and the comparison, and joined by `and` in this order: the checks of `first`; `MayBeBetween` with `low` alone; the checks of `second`; `MayBeBetween` with both; the comparison of `first`; that of `second`.
3. `ZEROLENGTHFALSE` puts a test of the length in front of a half: `not length = 0`, here `n1` and `n2`; a half without it has `true`. In 2 it stands with the checks of its half, `n1` before the first question.
4. `NOT a THRU b` of `EVALUATE`, with the native order: without `n1` and `n2` it is `not` of 2. With one of them the tests stay outside the `not`, as a comparison with a length of 0 is false whatever its relation is (HRCDRHCDIR7G). `Q1` is `MayBeBetween` with `low` alone, `R` is 2 without `n1` and `n2`, and `O` is the `or` of today, `(n1 and subject < low) or (n2 and subject > high)`:

   `(n1 and not Q1) or (n1 and n2 and not R) or (not (n1 and n2) and O)`

   In the last part one half of `O` is false by its length, so one relation is left and nothing is asked twice. `HOST-NUMCOMPARE` checks only numbers and `n1`, `n2` are only for groups, so no half has both.
5. Without the native order all stays the `or` of today.

A level 88 with several values: `named_condition` lowers them in the order written, so the errors stay the same. If one of them has a `MayBeBetween`, the values without `THRU` come first in the `or`, then those with `THRU`, each kind in the order written. A value without `THRU` is asked by `=`, which never needs the point, so `VALUE "[" THRU "5" "1"` is true for `"1"` (MDV-242). Only a value whose comparison is a `MixedTexts` stays with the ranges at its place, as its `=` can stop by the rule of `DBSPACE`.

`high` is looked at only if the subject is not below `low` for certain, so a wrong subscript in it is told in the same cases as with `NATIVE"ASCII"`.

`may_be_between` never asks the point. Each half is `compare_and_tell` of the subject and the bound, prepared as `compare` prepares them. A half with `Mixed` which `mixed_equal` makes equal is not certain: it has no pair and is neither less nor greater, so the comparison behind it decides, by its own rule. `X >= SPACES` with two DBCS spaces in X asks the point there, as in MDV-228 (MDV-253). In this order:

1. The subject is less than `low` and there is no undecided pair: no.
2. There is no `high`: yes.
3. The subject is greater than `high` and there is no undecided pair: no.
4. Both halves are undecided, with the pairs (a, b) and (c, d), where a and c are of the subject: no, if (b = d or d is before b) and (a = c or a is before c). Being inside would need b < a and c < d, and that contradicts it.
5. Else yes: the comparisons behind it are made, and the first undecided one asks the point.

A fault is told as `Texts` tells it today. The leaf meets it first: a number which is not valid is told with the name of its item, by `not_valid` in the interpreter and by the `name` of the half in `cbl_may_be_between` (MDV-257). So `may_be_between` gives back the fault and which half has it.

`cbl_may_be_between` gives a `bool`. Its arguments are `ctx`, `program`, then `low`, then `has_high` (`u32`, 1 or 0), then `high`. Each half is `at, ai, ap, al, bt, bi, bp, bl, name, space`: the first nine as in `cbl_compare`, and `space` the DBCS space as in `cbl_compare_mixed`, 0 if the half has no `Mixed`; no DBCS space is 0. With `has_high` 0 the arguments of `high` are 0 and null and are not read. `defined` is not passed: it is for `=` only.

| Subject, `low`, `high` | Answer |
| --- | --- |
| `9`, `[`, `5` | no, by 3 |
| `a`, `A`, `[` | no, by 1 |
| `[`, `9`, `A` | no, by 4: `A` is before `9` |
| `A`, `[`, `[` | no, by 4: the same byte twice |
| `AA`, `[A`, `[B` | no, by 4 |
| `[`, `A`, `9` | yes; asks |
| `1`, `[`, `5` | yes; asks for `[` and `1` |
| `[`, `[`, `9` | yes; asks for `[` and `9` |

`CLASS` with `THRU`, in slice 2, is one question too, for the whole item. Its ends can stand in either order (HRLHLHPDF205), and both belong to it. A byte is outside if it is no end and `may_be_between` says no for both orders of the ends; it is inside if it is an end or decided against both ends and between them; else it is open. The condition is false if a byte of the item is outside, true if all are inside, and else the first open one asks the point. So such a class is not refused before the run for its ends.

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
- `positions`, `lowest` and `highest` have 256 characters. A character above X"FF" is only the mark of a byte which a description of the input calls unknown (U+E000 to U+F8FF), and the check in front of a comparison refuses it. `position` gives such a character its own code, as today; `inOrder`, `mayBeBetween`, `CobolSort` and `ord` take this place as its range, so it is decided, behind all others, and no `charAt` goes past the end. All ask one private function `range(char)`.
- `Order.mayBeBetween(subject, low, space)` for `low` alone and `Order.mayBeBetween(subject, low, space, subject, high, space)` for both follow "A range". `space` is the DBCS space of the half, `null` without `Mixed`. With it the texts are those of `compareMixed`: `null` for `SPACE`, the others with all their characters. Without it `texts.rs` prepares them as for `Texts`, and does not turn them. What Java refuses for `Texts` or `MixedTexts` it refuses for the leaf with the same words. `leaves` gives false for the new leaf, so a level 88 with `THRU` gets no method of its own with the native order, and its condition is written where it is used.
- `compareMixed`, `placeOfText`, `character` and a new `Order.ord(char)` follow the steps above. `functions.rs` writes `ord` for a native order. The relation of `compareMixed` is there already.
- `CobolSort`: a key is an object of a small class `Key` with its part of the record, its comparison, its order or none, and whether it descends. `text`, `number` and `floating` give one, `reversed()` turns it, `begin` takes them. So the code which `sorting.rs` writes stays the same. `sort()` does the three steps, and `readAll` asks for each pair. A comparator which throws inside `List.sort` is not used: it would tell another pair.
- A refusal is an `IllegalStateException` with the text and the refusal in brackets behind it; an accepted one goes to `Cobol.noted`. Both as `digitsOfPicture` does it.

## Decisions

- **The point is not asked inside `compare`.** `SUPPRESS`, and every `=`, would stop then, though no order is needed.
- **Ranges, not a list of bytes without a place.** A refusal asks for what is certain: where every reading of the table gives the same order, the program runs.
- **The keys of indexed files stay in the order of ASCII.** HRCDRHCDIR4I says so without an exception, in 2.1 as in 11.0: "索引ファイルの場合は、キーが常に ASCII 照合順序で並べられています". prnals 7.9.3 of Object COBOL 4.1 names "writing data to indexed files" among the areas which a collating sequence affects. The later manual wins. Both can hold: records which a `SORT` puts in the order of EBCDIC are out of sequence for such a file (MDV-118).
- **A `THRU` is one question, several of them are not.** The ranges of a level 88, and the objects of the `WHEN`s, single ones too, are asked one after the other as they are written, like conditions with `OR`: `VALUE "[" THRU "5" "1" THRU "3"` stops for `"2"`. One question would need a second leaf, for "certainly between". The message has the way out: the certain one first (MDV-254).
- **The order of the values of a `THRU`** is not checked here. A check that `low` is less than `high` (HRLHLHPDF40R, ED 2.1 en) has to use the order of the program, and may refuse only a decided pair.
- **X"01", X"02" and X"03" against a byte without a place are undecided.** That they are the lowest after X"00" would follow only if no two characters share a place, which no page says.
- **`.` is at X"4B".** The second one, at X"70", stands where the table has a blank in other editions; the character is ours to choose there, and X"4B" lies between the cent sign and `<` in every edition.
- **The braces are at X"C0" and X"D0"**, where the table prints `(` and `)`, which it has at X"4D" and X"5D" too (HRLHLHCLANU933, ED 2.1 ja).
- **Bytes of `COMP`, `COMP-3` and `COMP-5` in a group count as characters.** The vendor calls the results of such comparisons "likely to produce meaningless results" (prnals 7.9.3 of Object COBOL 4.1) and does not forbid them. They run where characters of the table decide.
- **The order of a refusal does not depend on the policy.** The records are sorted by the same places at every level; the level only says whether an undecided pair stops the run.
- **Ruled out:** refusing by the description of the items before the run, which would stop every sort by a group with `COMP-3`; stopping at the first byte without a place, which would stop equality and records which differ earlier.

## Refusals

Before the run, from lowering, so that nothing is executed or translated. They are "not yet", no points, and no level accepts them. Only what a statement or another clause uses is looked at: an alphabet, class or symbolic character which nothing uses is not refused.

Each text ends with the way out.

| What | Where | Text |
| --- | --- | --- |
| an alphabet other than `STANDARD-1`, `STANDARD-2` and `ASCII`, as `PROGRAM COLLATING SEQUENCE`, in `SORT` or `MERGE`, or behind `IN` of `SYMBOLIC CHARACTERS`; `NATIVE` for `CODE-SET` | `alphabet`, which gets the use as an argument; `ebcdic_order` gives nothing with the native order, so that `alphabet` is asked | `not supported: the order of characters of {name}, which is {its words}, with NATIVE"EBCDIC": only STANDARD-1, STANDARD-2 and ASCII are done with it so far; {way out}` |
| a class condition whose `CLASS` has `THROUGH` or a number; literals of characters and figurative constants alone run | `class_of_program` | `not supported: the class {name} with NATIVE"EBCDIC", as its THROUGH or number goes by the native order (HRLHLHPDF205), which is not done here yet; write its characters in a literal, as "0123456789" for "0" THROUGH "9"` |
| a symbolic character without `IN` | `character_of_symbol` | `not supported: the symbolic character {name} with NATIVE"EBCDIC", as its number goes by the native order (HRLHLHPDF205), which is not done here yet; give it IN an alphabet which is STANDARD-1, with its number there, as 66 for "A"` |

The way out for an alphabet, by its use:

| Use | Way out in the text | Row which runs it |
| --- | --- | --- |
| `EBCDIC` or `NATIVE` as `PROGRAM COLLATING SEQUENCE` or in `SORT` or `MERGE`, where the order without the phrase is the native one ("Which order a program has", 2 to 4) | `leave out COLLATING SEQUENCE, as NATIVE"EBCDIC" gives this order without it` | MDV-246 |
| the same, where the order without it is another one | `do this in a separate program without PROGRAM COLLATING SEQUENCE, where NATIVE"EBCDIC" gives this order` | MDV-247 |
| an alphabet of literals in these places | `leave out NATIVE"EBCDIC" if the characters which {name} does not name may follow in the order of ASCII` | MDV-248 |
| `IN` of `SYMBOLIC CHARACTERS` | `take IN an alphabet which is STANDARD-1, with the number there, as 66 for "A"` | MDV-206 |
| `NATIVE` for `CODE-SET` | `leave out CODE-SET, as it translates nothing` | MDV-249 |

The class has MDV-245, the symbolic character MDV-206. `CODE-SET` of an alphabet which is `EBCDIC` or has literals is refused whatever `NATIVE` is; its messages do not change.

While the program runs, at the statement, by the point `UDI084`; the text of the refusal follows in brackets. Bytes are written as X"8A".

| What | Text |
| --- | --- |
| a relation, a `THRU`, a sort or merge, `MAX`, `MIN`, `ORD-MAX`, `ORD-MIN` | `not supported: the order of {byte} and {other} with NATIVE"EBCDIC", as no page gives {byte} one place (HRLHLHACHA01); {way out}`, and for a relation or a `THRU` behind it `; of several values or THRU with one result, write first the one which is certain` |
| `ORD` | `not supported: FUNCTION ORD of {byte} with NATIVE"EBCDIC", as no page gives it one place (HRLHLHACHA01); {way out}` |
| `CHAR` | `not supported: FUNCTION CHAR of {number} with NATIVE"EBCDIC", as no page tells which byte has this place (HRLHLHACHA01); {way out}` |

`{way out}` is in all three: `an alphabet which is STANDARD-1 as COLLATING SEQUENCE gives the order of ASCII instead` (MDV-251, 252). The refusal in brackets names the level which accepts the point.

`{byte}` is the first of the pair which `told` gives. The text is the same with the operands the other way round, as Java turns them where the first is a constant.

## Tests

- Rows of slice 1: a case each in `apps/cobaltite-cli/tests/directive_cases.txt`, run, compiled and in Java, named after the row (`mdv-025`), unless the row says otherwise. The rows of slices 2 and 3 get their case there too, with `no` for the three ways and the words of the refusal behind `--- not yet`: that is the test of the refusals before the run. `mdr-028` changes from `wrong` to `yes`, and the refusal in `crates/cobaltite-interp/tests/ebcdic.rs` goes.
- `directive_cases.rs` gets a part `--- unspecified <code>=<level>`, given as `--unspecified` to the three commands, for MDV-120, 226 and 250.
- MDV-227 is a test in `apps/cobaltite-cli/tests/policy_of_file.rs`, MDV-236 in `apps/cobaltite-cli/tests/check_for.rs`, MDV-237 in `crates/cobaltite-interp/tests/sql/cases.rs`, which Java runs too.
- Each refusal before the run has a case for each of its ways out, which compares the whole text (MDV-164, 205, 246 to 249, and 206 with `IN` an alphabet of literals), and the row of the way out runs in the three ways.
- Unit tests in `moves.rs`: the table of "A range", and a half with `Mixed`. Characters above X"FF" in Java have no case, as the checks in front keep them from `Order`.
- Unit tests in `collation.rs`: 256 different places; the list above; the ranges; `Saved` there and back. In `sorting.rs`: for sets of records from a fixed seed, with one and two keys, up and down, the sort asks exactly if some pair is undecided.

## Documents which change with the code

- `docs/using/directives.md` (en, zh, ja): a section "The order of characters with NATIVE"EBCDIC"", and a row in "From the message to the remedy". It says: such programs were refused before the run and run now; which order; which bytes stop a comparison or a sort, with the message; what to do: `--unspecified UDI084=unguaranteed`, or `COLLATING SEQUENCE` of an alphabet which is `STANDARD-1` for that `SORT`, or as `PROGRAM COLLATING SEQUENCE`. Its example, a file of names with a kanji one, is run by `apps/cobaltite-cli/tests/guide_directives.rs` with both remedies.
- The same section says that the two remedies give different results: `STANDARD-1` is the order of ASCII, digits before capitals before small letters, so it is another order than the one of the mainframe, for the characters of the table too; `unguaranteed` keeps the table and puts the open bytes where code page 37 has them, but for X"B0", X"B1" and X"C9".
- The same section has a table of the refusals before the run, each with its way out as in "Refusals" and an example which `guide_directives.rs` runs: `CLASS` with a literal, `SORT` and the program without `COLLATING SEQUENCE`, the separate program, no `NATIVE` with an alphabet of literals, a symbolic character `IN` a `STANDARD-1` alphabet, no `CODE-SET`.
- The same section says that of several `THRU` in a level 88 the certain one is written first, with the level 88 of MDV-254 as its example, which `guide_directives.rs` runs both ways.
- `docs/dialects/compatibility/option-effects.md`, `docs/unspecified-behaviour.md` (en, zh, ja), `docs/unspecified-inventory.tsv`, the version tables of `docs/dialects/compatibility/README.md` where they name `NATIVE`, `Unspecified.java` (written by its test), and "Known limits" of [mf-directives.md](mf-directives.md) and [mf-directive-values.md](mf-directive-values.md).

## Which programs change

- None which ran stops or gives another result: `NATIVE"EBCDIC"` alone was refused before the run.
- `SORT` with `COLLATING SEQUENCE` of an alphabet which is `EBCDIC`, without `NATIVE"EBCDIC"`, keeps the order of code page 37 until slice 3.

## Known limits

- Slices 2 and 3 are not done yet: what they open is refused before the run ("Refusals").
- Java does not sort tables, whatever the order.
