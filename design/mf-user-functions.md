# User functions of Micro Focus

What a function defined by `FUNCTION-ID` does, and a reference to it, where both are in one source, in run and in compiled programs. Not yet built: such a source ends with "ADDUP is not a program". Cases: [cases/mf-user-functions.tsv](cases/mf-user-functions.tsv). Sources: [search record](../docs/evidence/micro-focus.md#mf-user-functions).

## Purpose and limits

- The function stands in front of the units that refer to it; no external repository is needed then (HRLHLHPDF206).
- From Net Express 3.1 and Server Express 2.0 on. Other dialects have rules of their own, which are not here.

## Parts

- `crates/cobaltite-semantics/src/prototypes.rs` and `prototypes/called_as.rs` compare the descriptions of arguments and parameters for prototypes; functions need the same comparison.
- `crates/cobaltite-ir/src/calls.rs` has the CALL of a program. The refusals of today are in `crates/cobaltite-ir/src/lower.rs` and `crates/cobaltite-ir/src/functions.rs`.
- `crates/cobaltite-semantics/src/uses.rs` already takes an argument of a function of the user as one that can be changed.

## Data and states

- **A function** has its own data like a program. `WORKING-STORAGE` and files keep their last state in the run (HRLHLHCPRO01U955); the ranges of `PERFORM` and `ALTER` begin anew at each activation (`lyz1742953030681`).
- **The returning item** is a formal description. Its storage belongs to the unit which refers to the function, and is undefined until the function sets it.
- **An argument** arrives in one of three ways, chosen by the parameter and the argument:

| Parameter | Argument | Way |
| --- | --- | --- |
| `BY REFERENCE`, or nothing written | can receive a value | by reference: one storage |
| the same | literal, expression, function, constant | by content: a copy described as the parameter, filled by `COMPUTE` without `ROUNDED` or by `MOVE` |
| `BY VALUE` | numeric | by value: a copy |

## Steps

1. The name: `REPOSITORY` of the unit or of one around it, or the function itself. With `INTRINSIC` there, or without an entry, it is the intrinsic function.
2. Before the run: the header has `RETURNING`; number and descriptions of the arguments; the class of the result where it stands.
3. At the reference: the arguments from left to right, with their subscripts and lengths.
4. The function runs until `EXIT FUNCTION`, `GOBACK` or its end.
5. The result is an item described as the returning item, used once by the statement.

## Decisions

- **Without `REPOSITORY` the name is refused, also behind the word `FUNCTION`** (HRLHLHCLANU013, HRLHLHCLANU045F004). `DIALECT"ENTCOBOL"` takes it with the word (`qve1742953075164`).
- **A function of the user goes before the intrinsic one of the same name** when `REPOSITORY` names it without `INTRINSIC` (HRLHLHEXAM05).
- **An argument by reference is described as the parameter,** else the source is refused before it runs (HRLHLHPDF620S004). The remedy is a copy described alike, or an expression for a numeric item.
- **Too many arguments are ignored; one that is missing is run-time error 203 at the look** (HRLHLHPDF620S001, HRLHLHCLANU045F004).
- **A numeric result stands where an intrinsic numeric function can stand:** in expressions and as the source of `MOVE`, not in `DISPLAY`.
- **The example of the chapter shows `000010`,** though the page prints `000.010`: `DISPLAY` of `PIC 999V999` has no point.
- **The directive `REPOSITORY"UPDATE ON"` is taken and writes no file** (HRCDRHCDIR5N). The vendor compiles its examples with it, and the function is found in the source without the file.
- **The first program of the source is started,** never a function in front of it.

## Refusals

| Point | Rows | With `unguaranteed` |
| --- | --- | --- |
| `ENTCOBOL`: a function of the user has the name of an intrinsic one, without `REPOSITORY` | MUF-016 | the function of the user |
| `CALL` or `CANCEL` of the name of a function | MUF-032 | none |
| `BY VALUE` with an argument described in another way | MUF-056 | as `COMPUTE` |
| the returning item before it has a value | MUF-072, 073 | zero, spaces |
| `RETURN-CODE` after a reference | MUF-079 | stays |
| a function with effects behind a condition which already decides | MUF-080 | not activated |
| an item and a function that changes it in one expression | MUF-081 | from left to right |

The rows with "refused before the run" are errors in the source by the page they name.

## Known limits

None of it is built yet. What the first step leaves out, each refused with its name:

- **Second step:** a function that refers to itself, `LOCAL-STORAGE`, and Java. Several activations need their own `LOCAL-STORAGE`, linkage and `PERFORM` ranges, and share `WORKING-STORAGE`.
- **Third step:** prototypes, a function in another source, `AS` in `REPOSITORY`, `OPTIONAL` and `OMITTED`. They need the outside name and the omitted-argument condition (HRLHLHPDF60L).
- **Not planned:** reading and writing the external repository, `ANY LENGTH`, object references and pointers, parameters in `WORKING-STORAGE`, `CONTENT-OF`, EXEC SQL and EXEC CICS in a function.
