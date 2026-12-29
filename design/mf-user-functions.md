# User functions of Micro Focus

What a function defined by `FUNCTION-ID` does, and a reference to it, where both are in one source, in run and in compiled programs. Not yet built: such a source ends with "ADDUP is not a program". Cases: [cases/mf-user-functions.tsv](cases/mf-user-functions.tsv). Sources: [search record](../docs/evidence/micro-focus.md#mf-user-functions).

## Purpose and limits

- The function stands in front of the units that refer to it; no external repository is needed then (HRLHLHPDF206).
- From Net Express 3.1 and Server Express 2.0 on. The main rows run at Visual COBOL 2.3 U2 and 12.0, whose pages have the same rules; `run` has no storage rules for Net Express 3.1 and Server Express 2.0, so these two are checked only. Other dialects have rules of their own, which are not here.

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
| `BY VALUE` | numeric, object or pointer | by value: a copy. The parameter is at most 4 bytes for 32 bits and 8 bytes for 64 bits, and not `COMP-1` or `COMP-2`; Visual COBOL 2.3 U2 has only the limit of 8 bytes |

## Steps

1. The name: `REPOSITORY` of the unit or of one around it, or the function itself. With `INTRINSIC` there, or without an entry, it is the intrinsic function.
2. Before the run: the header has `RETURNING`; number and descriptions of the arguments; the class of the result where it stands; no ring of functions that name each other, nor one which names itself.
3. At the reference: the arguments from left to right, with their subscripts and lengths.
4. The function runs until `EXIT FUNCTION`, `GOBACK` or its end.
5. The result is an item described as the returning item, used once by the statement. The subscripts of a receiver of `MOVE` are evaluated after it (HRLHLHPDFA02).

## Decisions

- **Without `REPOSITORY` the name is refused, also behind the word `FUNCTION`** (HRLHLHCLANU013, HRLHLHCLANU045F004). `DIALECT"ENTCOBOL"` takes it with the word (`qve1742953075164`).
- **A function of the user goes before the intrinsic one of the same name** when `REPOSITORY` names it without `INTRINSIC` (HRLHLHEXAM05).
- **An argument by reference is described as the parameter,** else the source is refused before it runs (HRLHLHPDF620S004). The remedy is a copy described alike, or an expression for a numeric item.
- **Too many arguments are ignored; one that is missing is run-time error 203 at the look** (HRLHLHPDF620S001, HRLHLHCLANU045F004).
- **A numeric result stands where an intrinsic numeric function can stand:** in expressions and as the source of `MOVE`, not in `DISPLAY`.
- **The example of the chapter shows `000010`,** though the page prints `000.010`: `DISPLAY` of `PIC 999V999` has no point.
- **The directive `REPOSITORY"UPDATE ON"` is taken and writes no file** (HRCDRHCDIR5N). The vendor compiles its examples with it, and the function is found in the source without the file.
- **The first program of the source is started,** never a function in front of it.
- **A condition stops where its value is known.** The operands of `AND` and `OR` are evaluated from left to right, and the rest is not evaluated once the left side decides. One rule holds for functions, subscripts and reference modifiers, and for `IF`, `PERFORM UNTIL`, `EVALUATE` and `SEARCH`.
  - The pages: "in the order in which they occur. Therefore, put the conditions that are most likely to produce a false result before others" (`vir1742952952903`), and "until the final truth value is determined" (`pbj1742953047391`).
  - The feature table of the vendor's Compatibility Guide has both rules: "evaluated left-to-right" and "evaluation ends when value found" (compatibility-guide-97, HP MPE/iX 5.0). It names no statement, so they hold for all.
- **`RETURN-CODE` counts where the program looks at it.** A program that never names it runs to its end. If the function set it, the exit status is the value from before the reference, with a warning that names the point.
- **An integer operand takes a function whose result is described without decimals.** One with decimals is refused, whatever its value: "even though a particular reference ... might yield an integer value" (HRLHLHCLANU045F004).
- **A phrase whose page excludes a function is an error in the source; one whose page is silent is "not yet".** `CALL` excludes identifier-7 to identifier-10, and wants data items for identifier-4 and identifier-6 (HRLHLHPDF804).
- **A reference is an edge `CALLS`** with `via` = `function`, from the statement to the function, and `PASSES` for the arguments. `find callers` lists it with the calls.

## Refusals

| Point | Rows | With `unguaranteed` |
| --- | --- | --- |
| `ENTCOBOL`: a function of the user has the name of an intrinsic one, without `REPOSITORY` | MUF-016 | the function of the user |
| `CALL` or `CANCEL` of the name of a function | MUF-032 | none |
| `BY VALUE` with an argument described in another way | MUF-056 | as `COMPUTE` |
| the returning item before it has a value | MUF-072, 073 | zero, spaces |
| `RETURN-CODE` after a reference | MUF-079 | stays |
| an item and a function that changes it in one expression, also through an EXTERNAL item | MUF-081, 131 | from left to right |

The rows with "refused before the run" are errors in the source by the page they name.

## Known limits

None of it is built yet. What the first step leaves out, each refused with its name:

- **Recursion, `LOCAL-STORAGE` and Java.** A function that refers to itself, directly or through others of the source, is refused before the run; one that comes back through a `CALL` by an item is refused at the second activation, as it is known only there. Several activations need their own `LOCAL-STORAGE`, linkage and `PERFORM` ranges, and share `WORKING-STORAGE`.
- **Functions in a source of their own:** prototypes, `AS` in `REPOSITORY`, `OPTIONAL` and `OMITTED`. They need the outside name and the omitted-argument condition (HRLHLHPDF60L).
- **Statements whose page neither allows nor excludes a function:** `SET`, `RETURNING` of `GOBACK` and `STOP RUN`, `SEARCH ALL`. The remedy is a `MOVE` to an item.
- **Not planned:** reading and writing the external repository, `ANY LENGTH`, object references and pointers, parameters in `WORKING-STORAGE`, `CONTENT-OF`, EXEC SQL and EXEC CICS in a function.

## Tests

- The rows for run and compiled programs compare output, exit status and the files written, in both ways.
- A refused program has no output and writes no file. A refusal before the run is also a finding of `check` on the same line.
- A row with "the same at VC 2.3 U2" runs at both releases.
- The user's side is a page `functions.md` in the folder `docs/using`, in three languages. It is not there yet, as it is written with the code: the `REPOSITORY` paragraph, the points with their settings, and what is not there yet, each with a tested example.
