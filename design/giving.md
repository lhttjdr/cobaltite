# What GOBACK, EXIT PROGRAM and STOP RUN give back

Cases: [cases/giving.tsv](cases/giving.tsv). What a user sees: [execution.md](../docs/dialects/compatibility/execution.md), and the guide on the [status of a run](../docs/using/status.md).

## Purpose and limits

What a program gives back with `GIVING` or `RETURNING` (the two are equivalent), to a program which called it or to the operating system.

- For Micro Focus, where the values go through the system area (`ByValue::SystemArea`). The other dialects refuse the phrase when it is executed; strict mode knows what cobc 3.2 and ACUCOBOL-GT take.
- Left to others: `RETURNING` in the header of a program and what check and graph know of it ([returning-item-flow.md](returning-item-flow.md)), methods and the convention 1024.

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `Cobol.kg`: `returningPhrase`, `stopStatement`, `gobackStatement` | One operand; the marks are those of strict mode | all |
| `cobaltite-ir/src/statements.rs`: `give_back`, `system_area_with`, `item_in_system_area`, `refuse_in`, `Roles` | Decides what can be given, and fills the area | run, compiled, Java |
| `cobaltite-ir/src/calls.rs`: `system_area`, `is_of_type` | The area as a number; whether the item of the `CALL` can take what was given | run, compiled, Java |
| `cobaltite-ir`: `End::Leave { given }`, `End::Stop { given }` | The end of the statement, with the filled place | run, compiled, Java |
| `cobaltite-interp/src/lib.rs`: `leave`, `given_back` | Reads the place at the end, gives it to the caller | run |
| `cobaltite-llvm/src/emit.rs` | `@sa<n>`, the area of a program, and `@sak<n>`, which statement filled it; `check_given_type`, `refuse_characters_given` | compiled |
| `cobaltite-java/src/calls.rs`: `give_back`, `end_giving`, `never_given` | One Java statement from the operations of the IR | Java |
| `cobaltite-semantics`: flow and uses | What follows the statement, and the use of the item | check, lint, graph |

## Data and states

- **System area**: `COMP-5` in the size of an address, 4 or 8 bytes (HRLHLHPDF804). A temporary of the statement in the IR.
- **Status of the run**: in the size of `RETURN-CODE`, 2, 4 or 8 bytes by `RTNCODE-SIZE` (HRLHLHPDFC06, HRCDRHCDIR5S). It is a number in the area; the process gets the low 4 bytes.
- **Roles** of a statement:

| Statement | Called program | Program which runs first |
| --- | --- | --- |
| `STOP RUN` | status | status |
| `GOBACK` | area for the caller | status |
| `EXIT PROGRAM` | area for the caller | goes on; status with `EXITPROGRAM"GOBACK"` |

- The `RETURN-CODE` of the program is not changed. Without `GIVING` the area gets it as a `MOVE` to `COMP-5`.

## Steps

1. `EXIT PROGRAM` in a program which was not called goes on before anything of the operand is evaluated.
2. The operand is read as an integer, an item or an address. Pointers which it dereferences are followed first.
3. For each role the statement can have: the size, then the usage. What is wrong in every role is an error before the run. What is wrong in one role ends the run there (`Operation::Fail`), under `Condition::Called`.
4. A length which is computed is compared when the statement is reached.
5. For a caller the bytes of the item go to the area. For the system the item is moved to the area by the rules of `MOVE`.
6. `STOP RUN`, and `GOBACK` in the first program, end the run with the value. It is taken before the files are closed, so the item can be in a record area with `HOSTFD`.
7. When a called program comes back, the item after `GIVING` of the `CALL` needs the type and usage of what was given, or the run ends with a message (HRLHLHPDF804). Without that phrase, `RETURN-CODE` of the calling program gets it as a `MOVE`.

Java knows when it translates whether a program is called. `never_given` leaves out the blocks of the other role, so `give_back` sees one way through the statement.

## Decisions

- **Two sizes, not one.** HRLHLHPDFC06 has the size of the declaration depend on `RTNCODE-SIZE`; HRLHLHPDF804 has the area of a caller as a pointer. An item which fits one of the two runs in that role, as a program can be used in both. Ruled out: one size for both, which refuses S9(4) `COMP-5` with `RTNCODE-SIZE"2"`.
- **The status is moved, what a caller gets is copied.** "The run unit operates as if a MOVE statement had been executed" (HRLHLHPDFC06); the item after `GIVING` of the `CALL` needs the same type and usage (HRLHLHPDF804), so the bytes are right for it.
- **Another usage than `COMP-5`, or one with decimals or `P`, is a registered point, `UCA041`.** The page wants what the operating system expects and does not tell what it gets otherwise. Accepted, it is the `MOVE`; a group is moved by its bytes, as `COMP-5` of the size of the status.
- **An integer** is a numeric literal without decimals, `H"nn"` included (HRLHLHCLANU014F002). `ZERO` stands for a numeric literal (HRLHLHCLANU014F004). `0` is in the example `goback returning 0` (GUID-3F646409).
- **`GOBACK GIVING ADDRESS OF` in the first program runs**: "an arbitrary returned value is set in the system area" (HRLHLHPDF908).

## Refusals

| What | Where | Code |
| --- | --- | --- |
| Another literal, a figurative constant | before the run | none |
| An item or integer which fits no role by its size | before the run | none |
| One which fits only the other role; a computed length | when it is reached | none |
| The status from an item which is not `COMP-5`, or not an integer | `STOP RUN` before the run, else when it is reached | `UCA041` |
| The status from a pointer; `STOP RUN GIVING ADDRESS OF` | as above, at every level | none |
| `SIZE` after the integer of `STOP RUN`, `NULL`, a section used as a function | before the run | none |
| A program with `RETURNING` in its header, for `GOBACK` and `EXIT PROGRAM` | before the run | none |

## Known limits

- Not yet in compiled programs: characters, a pointer or an address given back to a `CALL` without `GIVING`; they end there. Java refuses them when it translates.
- Not yet: a part of an item whose end depends on `OCCURS DEPENDING ON`, as its length is only known when it runs.
- With `RM`, text cannot be the status also where `UCA041` is accepted: the pages show the `MOVE` of characters to a number for `USAGE DISPLAY` only.
