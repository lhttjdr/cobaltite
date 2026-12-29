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
| `once`: a function which can have decimals, with a text or an ALL which the statement changes, in a subscript | before the run |
| `in-turn`: INSPECT TALLYING whose pattern, BEFORE or AFTER depends on a counter of an earlier phrase | before the run |
| `once`: a function after REPLACING which depends on a counter of the same INSPECT | before the run |
| `once` in Java: a subscript, a position or a length which the statement changes, of an item with P or with more than 18 digits | at the translation |
| `in-turn` in Java: STRING whose items depend on INTO; DELIMITER and COUNT which depend on what the same INTO got | at the translation |

## Known limits

- A function which can have decimals, with a text or an ALL which only might be what the statement changes (a parameter, or an item at an address): it is not kept, and is evaluated in its turn.
- Two parameters are taken for two items where it decides on a refusal: if a CALL gives the same item for both, GnuCOBOL's order is not followed where the table above would refuse. The same for a parameter and a GLOBAL item of the program around, given to it.
- Whether two places overlap is asked for the addresses with all occurrences. Behind a table with OCCURS DEPENDING ON whose length moves what follows (ODOSLIDE), a redefinition can overlap elsewhere; and NOBOUND lets a receiver reach beyond its table. Neither is seen.
- The address of a based item which the statement itself changes, through the pointer which holds it, is not kept.
