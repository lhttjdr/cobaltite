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
| `cobaltite-ir`: `Program::as_first`; `cobaltite-rules`: `mf_status_has_rtncode_size` | What refuses a run which starts with the program, and the points accepted for it; the release from which `RTNCODE-SIZE` counts | run, compiled, Java |
| `cobaltite-ir/src/calls.rs`: `system_area`, `is_of_type`, `holds_returning_subscripts`, `returned_size` | The area as a number; whether the item of the `CALL` can take what was given | run, compiled, Java |
| `cobaltite-ir`: `End::Leave { given }`, `End::Stop { given }` | The end of the statement, with the filled place | run, compiled, Java |
| `cobaltite-interp/src/lib.rs`: `leave`, `given_back` | Reads the place at the end, gives it to the caller | run |
| `cobaltite-llvm/src/emit.rs` | `@sa<n>`, the area of a program, and `@sak<n>`, which statement filled it; `check_given_type`, `moves_area_from` | compiled |
| `cobaltite-java/src/calls.rs`: `give_back`, `end_giving`, `never_given` | One Java statement from the operations of the IR | Java |
| `cobaltite-semantics`: flow and uses | What follows the statement, and the use of the item | check, lint, graph |

## Data and states

- **System area**: `COMP-5` in the size of an address, 4 or 8 bytes (HRLHLHPDF804). A temporary of the statement in the IR.
- **Status of the run**: a number in the area; the process gets the low 4 bytes. Its size (`status_sizes`):
  - from Visual COBOL 3.0 on, level 19, that of `RETURN-CODE`, 2, 4 or 8 bytes by `RTNCODE-SIZE` (HRLHLHPDFC06, HRCDRHCDIR5S);
  - before, S9(9), 4 bytes, or the size of the system area, that of an address.
- **Roles** of a statement:

| Statement | Called program | Program which runs first |
| --- | --- | --- |
| `STOP RUN` | status | status |
| `GOBACK` | area for the caller | status |
| `EXIT PROGRAM` | area for the caller | goes on; status with `EXITPROGRAM"GOBACK"` |

- A **test suite** of `cobaltite test` (`Program::is_suite`, set by `lower_suite`) is no first program, though it has no caller in COBOL: the test runner calls it. Its area is that for a caller, filled by a `MOVE`.
- The `RETURN-CODE` of the program is not changed. Without `GIVING` the area gets it as a `MOVE` to `COMP-5`.

## Steps

1. `EXIT PROGRAM` in a program which was not called goes on before anything of the operand is evaluated.
2. The operand is read as an integer, an item or an address. Pointers which it dereferences are followed first.
3. For each role the statement can have: the size, then the usage. What is wrong in every role is an error of the program. What only a caller cannot get ends the run there (`Operation::Fail`), under `Condition::Called`. What only cannot be the status is in `Program::as_first`: the start of the run refuses it, `compile` does not compile it, and `main` of the Java class ends with it.
4. A length which is computed is compared when the statement is reached. So is the status of a program which has no caller and is not the first: one started by `EXEC CICS LINK`, or a Java class called by another translation.
5. For a caller the bytes of the item go to the area. For the system the item is moved to the area by the rules of `MOVE`.
6. `STOP RUN`, and `GOBACK` in the first program, end the run with the value. It is taken before the files are closed, so the item can be in a record area with `HOSTFD`.
7. When a called program comes back, the item after `GIVING` of the `CALL` needs the type and usage of what was given, or the run ends with a message (HRLHLHPDF804). Without that phrase, `RETURN-CODE` of the calling program gets it as a `MOVE` of what was given, by its description; characters which are no number end the run with error 163.
8. For Micro Focus the subscripts of the item after `GIVING` or `RETURNING` of the `CALL` are evaluated once, before the program runs (`holds_returning_subscripts`), and their numbers are kept. The item is found with them when the program has come back. For IBM and GnuCOBOL they are evaluated only then.

Java knows when it translates whether a program is called. `never_given` leaves out the blocks of the other role, so `give_back` sees one way through the statement.

## Decisions

- **The size of the status depends on the release.** Only the books from Visual COBOL 3.0 on have the declaration depend on `RTNCODE-SIZE`; Enterprise Developer 3.0 and 4.0 have it in the edition for Visual Studio 2017. The books before, Server Express and Net Express have "typically" S9(9) `COMP-5`, and an item as long as the area. Ruled out: `RTNCODE-SIZE` at every release, which refuses S9(9) `COMP-5` with `RTNCODE-SIZE"2"` where the book asks for it.
- **Refused before the run, not at the statement**, so that no output, file or database is changed by a run which cannot end as it says. A program which is only called keeps running.
- **The point before the size.** An item which is `UCA041` as the status, and has not the size for a caller, is refused with the code: another size alone would not help.
- **For Micro Focus the subscripts of the item count before the `CALL`.** They are evaluated "as the first operation of the execution of that statement" (ANSI X3.23-1985, 4.3.8, page IV-18), and its `CALL` has no rule of its own (HRLHLHPDF804).
- **For IBM subscripts, place and length count after the `CALL`.** The value is assigned by the rules of `MOVE` or `SET` (Enterprise COBOL 6.4 Language Reference, p. 323), which evaluate them "immediately before the data is moved into that receiving field" (p. 401; p. 442 for `SET`). Ruled out: the general rule of p. 67, "as the first step in executing that statement", which holds "unless otherwise specified by the rules for a statement". cobc 3.2 does the same as IBM (measured).
- **Nothing else of the item counts before the `CALL`**, as the page of ANSI names only subscripting and reference modification: not the address of an item of the `LINKAGE SECTION`, which the program can set, nor what an `OCCURS DEPENDING ON` leaves out. Ruled out: to find the whole item first, which stops a program whose item gets its address in the `CALL`. This is for a value from the system area. Where the called program has `RETURNING` in its header, the item is found whole at the `CALL`, as its storage is that of the item of the header (HRLHLHDPF602, `place_returning`): an address which the program sets does not move the value, and an item without one ends the run there. For Micro Focus the maximum length is used (HRLHLHPDF620S007).
- **A part of the item (reference modification) goes by the dialect** (`check_part_returned`). Micro Focus allows it wherever an alphanumeric item can be (HRLHLHCLANU045F005), and RM/COBOL has the item as an argument (Language Reference 12, p. 283); IBM forbids it (Enterprise COBOL 6.4 Language Reference, p. 323), and cobc 3.2 does not take it. For Micro Focus the size of the part (`returned_size`) is that of the item, and its start counts before the `CALL`, as a subscript does. A length which no number in the program tells is evaluated once, with the start, before the `CALL`, and compared then with the size of what is given back (`not_of_size`) and of the system area (`beyond_system_area`), which end the run before the program. Compiled programs do that with `cbl_fail_number`, Java in `settled_part`.
- **`INVOKE` of Micro Focus takes a part as `CALL` does.** Its page does not forbid it (HRLHLHPDF90D), and the class library of Personal COBOL 1.1 does it. There is no system area, so `UCA022` does not count. A method of the class library gets the address and the length of the part, found before it runs (`Frame::invoke_held`), and may give less than the part has, as with a whole item.
- **The item after `RETURNING` of `INVOKE` is found once, although the `INVOKE` is executed again.** That happens after a class is initialized and after each method in COBOL which the class library asks ("hash", "equal"), and these can change the subscripts. `run` keeps the values in the frame of the program with the `INVOKE`, so that one inside such a method has its own; compiled programs find the item before the label `again`, Java before `send` (`held_for_invoke`). Ruled out: one place in the machine for the values, which an `INVOKE` inside overwrites.
- **Two sizes, not one.** HRLHLHPDFC06 has the size of the declaration depend on `RTNCODE-SIZE`; HRLHLHPDF804 has the area of a caller as a pointer. An item which fits one of the two runs in that role, as a program can be used in both. Ruled out: one size for both, which refuses S9(4) `COMP-5` with `RTNCODE-SIZE"2"`.
- **The status is moved, what a caller gets is copied.** "The run unit operates as if a MOVE statement had been executed" (HRLHLHPDFC06); the item after `GIVING` of the `CALL` needs the same type and usage (HRLHLHPDF804), so the bytes are right for it.
- **Another usage than `COMP-5`, or one with decimals or `P`, is a registered point, `UCA041`.** The page wants what the operating system expects and does not tell what it gets otherwise. Accepted, it is the `MOVE`; a group is moved by its bytes, as `COMP-5` of the size of the status.
- **`RETURN-CODE` after `GIVING` is the statement without `GIVING`**, in each size: "goback returning return-code" (GUID-82574520), and the area gets the register as a `MOVE` to `COMP-5` (HRLHLHPDFC06, HRLHLHPDF907). Ruled out: to look at its size and usage as those of an item, which refuses the register of 2 bytes.
- **The test runner is a caller.** It calls the entry points (GUID-E6B7EBE0), and a code which is not 0 fails the test case (GUID-338FFB06); no page of the framework asks for a usage. So it gets what `RETURN-CODE` gets after a `CALL` without `GIVING` (HRLHLHPDF804), and `EXIT PROGRAM` goes back to it. Ruled out: the status of a run, which stops a whole suite for one test case.
- **An integer** is a numeric literal without decimals, `H"nn"` included (HRLHLHCLANU014F002). `ZERO` stands for a numeric literal (HRLHLHCLANU014F004). `0` is in the example `goback returning 0` (GUID-3F646409).
- **`GOBACK GIVING ADDRESS OF` in the first program runs**: "an arbitrary returned value is set in the system area" (HRLHLHPDF908).

## Refusals

| What | Where | Code |
| --- | --- | --- |
| Another literal, a figurative constant | before the run | none |
| An item or integer which fits no role by its size | before the run | none |
| One which fits only as the status, in a called program; a computed length | when it is reached | none |
| One which fits only for a caller, in the program which runs first | before the run | none |
| The status from an item which is not `COMP-5`, or not an integer | before the run | `UCA041` |
| Characters which are no number, a pointer or an address, given to the test runner | when it is reached, the test case errors | none |
| The status from a pointer; `STOP RUN GIVING ADDRESS OF` | before the run, at every level | none |
| `SIZE` after the integer of `STOP RUN`, `NULL`, a section used as a function | before the run | none |
| A part of the item of the `CALL`, for IBM and GnuCOBOL | before the run | none |
| A part whose length no number tells, of another size than what is given back, or not within its item | at the `CALL` or `INVOKE`, before the program | none |
| One which is longer than the system area, for a `CALL` | the same | `UCA022` |
| A part of the item of `INVOKE`, for IBM (Enterprise COBOL 6.4 Language Reference, p. 364) | before the run | none |
| A program with `RETURNING` in its header, for `GOBACK` and `EXIT PROGRAM` | before the run | none |
| An object reference, in Java, which has no bytes for it; `run` ends with error 163 where `RETURN-CODE` gets it | when the program is translated | none |

## Known limits

- `check --for` does not tell what only the program which runs first cannot do, as it does not know which one that is.
- Not yet: a part of an item whose end depends on `OCCURS DEPENDING ON`, as its length is only known when it runs.
- Java refuses, not yet: `ADDRESS OF` an item of the `LINKAGE SECTION` as an argument (GIV-075 to 077, 092, 093); an element which an `OCCURS DEPENDING ON` makes shorter (GIV-078, 079).
- Java does not read `calls` of a description of the input, so a program which only that has is not found (GIV-091, 094).
- Java refuses the call convention 1024, which Micro Focus has for native COBOL only (HRCDRHCDIR2M; GIV-088).
- With the call convention 1024 `INVOKE ... RETURNING` is refused, for a part too.
- With `RM`, text cannot be the status also where `UCA041` is accepted: the pages show the `MOVE` of characters to a number for `USAGE DISPLAY` only.
