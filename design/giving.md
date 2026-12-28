# What GOBACK, EXIT PROGRAM and STOP RUN give back

## Purpose and limits

`GIVING` or `RETURNING` of these three statements, for Micro Focus. What a program with `RETURNING` in its header gives back, and what check and graph know of it, is in [returning-item-flow.md](returning-item-flow.md).

Cases: [cases/giving.tsv](cases/giving.tsv).

## Parts

| File | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-ir/src/statements.rs` | `give_back` (GOBACK, EXIT PROGRAM), `system_area_with` (all three), `exit_program` | run, compiled, Java |
| `crates/cobaltite-ir/src/calls.rs` | `system_area`: the area as a number; `is_of_type`: whether the item of the CALL can take what was given | run, compiled, Java |
| `crates/cobaltite-interp/src/lib.rs` | `leave`, `given_back`, and the exit code at the end of the run | run |
| `crates/cobaltite-llvm/src/emit.rs` | The ends `Leave` and `Stop`, `check_given_type`, `refuse_characters_given` | compiled |
| `crates/cobaltite-java/src/calls.rs`, `statements.rs` | The same for translated programs | Java |

## Data and states

The system area has the size of an address, 4 or 8 bytes, and is COMP-5 of that size (HRLHLHPDF804). In the program it is a temporary item, the `given` of `End::Leave` and `End::Stop`. In a compiled program it is `@sa` of the program, and `@sak` tells which statement filled it, for its type and usage.

RETURN-CODE is not changed by `GIVING`. Without `GIVING` the area gets RETURN-CODE as a MOVE to COMP-5.

## Steps

1. The operand is looked at when the program is lowered: an identifier or an integer, `ZERO`, `H"nn"`, or `ADDRESS OF`.
2. An integer is moved to the area. An item puts its bytes there, whatever its description, and has to be as long as the area. Where only the run knows the length, `Operation::Fail` stands behind a condition before the move.
3. A program which was called comes back. The item after `GIVING` of the CALL must have the type and usage of what was given, or the program ends with a message. Without that phrase, RETURN-CODE of the calling program gets the area as a MOVE.
4. In the first program GOBACK and STOP RUN end the run, and the system gets the area as COMP-5. EXIT PROGRAM goes on there and reads nothing of its operand; with `EXITPROGRAM"GOBACK"` it is GOBACK (GUID-4C982429).

## Decisions

- **STOP RUN takes only COMP-5 items.** HRLHLHPDFC06 asks for an item of the type and usage the operating system expects, and does not tell what the system gets of another one.
- **GOBACK in the first program refuses a part of an item and a pointer when it is reached**, not before the run: the same statement is right in a program that is called.
- **`ZERO` is taken as an integer**, as it stands for a literal also where only a numeric one can be (HRLHLHCLANU014F004).

## Refusals

| What | Where |
| --- | --- |
| Text and other figurative constants, numbers with decimals, NULL, a section used as a function | when the program is lowered |
| An integer or a whole item which does not fit the area, a part whose known length does not, an item with OCCURS DEPENDING ON up to its end | when the program is lowered |
| `GIVING` in a program with `RETURNING` in its header, or in a method | when the program is lowered |
| STOP RUN with an item which is not COMP-5, with a part, a pointer or an address; with `SIZE` | when the program is lowered |
| A part whose computed length is not that of the area | the statement |
| A part or a pointer given to the system by GOBACK | the statement |

## Known limits

- A compiled program ends at a CALL without `GIVING` of a program which gave back characters or a pointer; `run` and Java move them to RETURN-CODE. Not yet, as the move of the runtime takes the area as a number.
- Java ends the run where a program gives a binary item of 8 bytes without a sign to a CALL without `GIVING` (`RTNCODE-SIZE"8"`). Not yet, as a `long` of Java has a sign.
