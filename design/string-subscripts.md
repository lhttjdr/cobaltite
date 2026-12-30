# When STRING and UNSTRING evaluate their operands

Cases: [cases/string-subscripts.tsv](cases/string-subscripts.tsv). What a user sees: [the guide](../docs/using/string-subscripts.md). Evidence: [search record](../docs/evidence/micro-focus.md#string-subscripts).

## Purpose and limits

A statement which changes, by itself, what its operands depend on: a subscript, reference modification, a count of OCCURS DEPENDING ON or the argument of a function. INSPECT TALLYING too; its TRAILING is in [inspect.md](inspect.md).

## Parts

| Part | What | Used by |
| --- | --- | --- |
| Rule `run.string-subscripts` | `once` (IBM, ISO 1985, MF) or `in-turn` (GC, measured by PROBE70) | all |
| `crates/cobaltite-ir/src/held.rs`: `add_with_held` | Puts what the statement can change into hidden items before it, and uses them in the operands | run, compiled, Java |
| the same file: `add_tally` | INSPECT TALLYING: with `once`, and where no rule is needed (RM/COBOL), all is kept before; with `in-turn` the counters are found phrase after phrase | run, compiled, Java |
| the same file: `add_tally_and_replace` | INSPECT with TALLYING and REPLACING: with `once`, and for RM/COBOL, what the REPLACING phrase depends on is kept before the counting | run, compiled, Java |
| `crates/cobaltite-interp/src/strings.rs`, `crates/cobaltite-llvm/src/emit.rs` | Evaluate the functions of STRING first with `once`; find the three places of an INTO of UNSTRING before the piece is moved | run; compiled |
| `crates/cobaltite-java/src/strings.rs`: `after_held`, `no_later_place` | The hidden items as local variables; what is refused with `in-turn` | Java |

## Steps

1. The places which the statement changes: INTO of STRING; the receiving items, DELIMITER, COUNT, POINTER and TALLYING of UNSTRING. The pointer of STRING is written last, so it changes nothing which is read later.
2. An operand depends on one of them if a number in its subscripts, reference modification or length can share bytes with it. Two places share bytes by their addresses in one area; a parameter or an item based on a pointer can be any item with a name. That is for what is kept, which is right in any case.
   A refusal asks for more (`shares`): the two overlap, or one is based on a pointer and the other is too or has its address taken.
3. With `once` each such item is kept before the statement, with its decimals, and the operand computes with it. With `in-turn` only those of the pointer, of INTO of STRING and of the delimiter of the first phrase, which cobc finds before anything is changed.
4. Without a dependent operand nothing is added.
5. The check whether two operands share storage (`URR061`, `shared.rs`) stands after what is kept and before the statement, as it asks where the operands are. What is kept changes no item of the program, so nothing is changed when the check refuses. Java declares its variables before the check too (`hold_for_check`).

### An operand which is not there

**`STRING` and `UNSTRING` ask whether an operand is there when they come to it, and not before.** Its subscripts have the numbers of the beginning, or for GnuCOBOL those of its turn; whether the table has that element, the item that part, and the record an address, is asked at the turn. The three ways do so (CALLS-1221, 1222, 1720 to 1731).

In Java two questions of `missing.rs` tell which operands wait, with the same code as for parameters which the first program was called without:

- `place_can_fail(place)`, and `can_fail(operand)` for each place in an operand, those in the arguments of functions too: it `can_be_nowhere` (`looks.rs`: a subscript, start, length or count which is no literal, a place that slides, a record at an address) or is a parameter of the first program (`areas_in_place`).
- A function can fail by the value of its argument too, as `FUNCTION CHAR (Z)` with 0 in Z (CALLS-1731). So each function counts, but `TRIM`, `UPPER-CASE`, `LOWER-CASE` and `REVERSE` of operands which cannot fail, without a number and without a part: they take any characters (`takes_any_characters`).
- The characters of a number which are no digits are no fault here: `STRING` and `UNSTRING` take them as they are.

| Where in `strings.rs` | With it |
| --- | --- |
| `takes_in_turn` | such a sender or delimiter behind a possible overflow, or with a `POINTER`: `string_by_items`. A function counts there without a `POINTER` only with `in-turn`, as with `once` it is evaluated at the beginning in any case. Where nothing can overflow by the sum of the lengths, the text is put together at once; a figurative constant counts with the bytes of its character, and a part which can leave its item (`can_leave_item`) has no known length. `take_clearing` and `reach_of_string` follow |
| `string_by_items`: `hold`, and what stands in `if (!string.overflows())` | such an operand is no local variable before the statement, but is found at its turn. The target is found first, as `run` does also with a `POINTER` which is not in it, if `place_can_fail`: a parameter too (CALLS-1727 l to o). Of two functions which can end the run and are evaluated once the delimiter is evaluated before its item, and in turn the item before its delimiter (CALLS-1727 p). A function with `once` is evaluated before, if the `POINTER` is in the target; with `in-turn` it waits |
| `unstring`: `is_late` | with a `POINTER`, all delimiters are found within `if (pieces.hasNext())`. The text of each is made there too, also that of a function which GnuCOBOL evaluates once for several receivers (`delimiters`) |
| `unstring`: the counter of `TALLYING` | one which can fail, or which holds more than it can be given, is stored only where the `POINTER` is in the text: where there was a piece, `pieces.count() > 0`. The size of the sender does not tell it, as a function can give fewer characters |
| `piece`: `may_stay` | such a receiver gets the form with `if (pieces.hasNext())` |

- What the statement itself changes is held already: the lowering has put those numbers into hidden items, which are local variables before the statement (step 3). GnuCOBOL's cases in which a place depends on `INTO` stay refused in Java.
- `target_is_first` and the looks at parameters (`reach_of_operands`, `reach_of_places`) are only for the first program. They tell the fault of the target before that of another parameter; that a target which is a parameter is there at all, also where nothing is put into it, is asked by the line for the target in `string_by_items`. No lambda is added, so a variable of a loop stays one.
- With literals in all subscripts and parts, and no record at an address, no operand waits. With others a `STRING` which can overflow has one step for each sender.
- A parameter which a `CALL` leaves out, or gives too short, stays refused at that `CALL` (SHS-113, 114).
- With GnuCOBOL and bytes which are not known, `run` and compiled programs still look at all operands before the statement and stop; Java goes on (CALLS-1730).
- Not yet, for `STRING` only: characters which are not known, in an item which is there. `can_fail` does not count them, so Java looks at them where it checks them eagerly although the statement does not come to the item, such as the argument of `TRIM` with the `POINTER` not in the target or an item up to its delimiter behind an overflow; with `FUNCTION UPPER-CASE` of it the message names the result of the function. In other cases, and in `UNSTRING`, Java goes on as `run` does (CALLS-1730).
- Where nothing waits and the text is put together at once, Java evaluates an item before its delimiter. If neither can be evaluated both ways stop, and the words can differ.

Who is affected: translated programs which stopped at such a statement go on, as with `run`; translate them again. The test before the statement, `IF K > 0`, is not needed for it.

## Decisions

- **Hidden items, not copies of the operands**: a subscript which is out of range is told only when its operand is used, as before.
- **Micro Focus is `once`** although rule 21 of UNSTRING reads otherwise: rule 22 has the mark ANS85, and the directive OLDSTRSUB, off by default, is what makes it late.

- **The items are kept, not what is computed with them**: a position such as `J / 2` which is no integer is told as in any other statement.
- **INSPECT with TALLYING and REPLACING is two statements, but one evaluation.** X3.23-1985 says it (VI-99, rule 15). For IBM and Micro Focus the rule "only once as the first operation in the execution of the INSPECT statement" is one for all formats, and "as if" two statements does not take it back. The contents of an operand are those after the counting.

## Refusals

| What | Where |
| --- | --- |
| A dialect without a value for the rule (RM/COBOL), if an operand depends on what is changed | before the run |
| `in-turn`: several items before one DELIMITED BY whose place can change, after the first phrase, or which is a function whose value can change | before the run |
| `in-turn`: INSPECT TALLYING whose pattern, BEFORE or AFTER depends on a counter of an earlier phrase | before the run |
| `once`: a function after REPLACING which depends on a counter of the same INSPECT | before the run |
| `once` in Java: a subscript, a position or a length which the statement changes, of an item with P or with more than 18 digits | at the translation |
| `in-turn` in Java: STRING whose items depend on INTO; DELIMITER and COUNT which depend on what the same INTO got | at the translation |

## Known limits

- Two parameters are taken for two items where it decides on a refusal: if a CALL gives the same item for both, GnuCOBOL's order is not followed where the table above would refuse. The same for a parameter and a GLOBAL item of the program around, given to it.
- Whether two places overlap is asked for the addresses with all occurrences. Behind a table with OCCURS DEPENDING ON whose length moves what follows (ODOSLIDE), a redefinition can overlap elsewhere; and NOBOUND lets a receiver reach beyond its table. Neither is seen.
- The address of a based item which the statement itself changes, through the pointer which holds it, is not kept.
