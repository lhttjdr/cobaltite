# Library routines of Micro Focus: text and bits

What `CBL_TOUPPER`, `CBL_TOLOWER`, the logic routines (`CBL_AND`, `CBL_OR`, `CBL_XOR`, `CBL_NOT`, `CBL_EQ`, `CBL_IMP`) and `X"F4"`, `X"F5"` do, and how a CALL of a routine which is executed goes. Cases: [cases/mf-library-text-logic.tsv](cases/mf-library-text-logic.tsv). Sources: [search record](../docs/evidence/micro-focus.md#mf-library-text-logic). Routines which are not executed: [library-routines.md](library-routines.md). For users: [docs/using/library-routines.md](../docs/using/library-routines.md).

## Purpose and limits

- Routines which only change storage: no files, no state between calls.
- `CBL_NOR` and `CBL_NIMP` are of other products: missing programs. `PC_WIN_SET_CHARSET` is for Windows only and not executed.

## Parts

| Part | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-rules/src/libraries.rs` | the routines which are executed (`executed`), their parameters, what is wrong with a CALL (`Executed::fault`), the first bytes of characters of two (`leads`) | all |
| `crates/cobaltite-ir/src/library.rs` | what is refused before the run (`refused_routines`) | run, compiled, Java |
| `crates/cobaltite-runtime/src/library.rs` | what a routine does (`execute`), the points | run, compiled |
| `crates/cobaltite-interp/src/library.rs`; `crates/cobaltite-native/src/library.rs`, `crates/cobaltite-llvm/src/emit/library.rs` | the places of the arguments, the store of the result, the status | run; compiled |
| `crates/cobaltite-java/src/library.rs`, `crates/cobaltite-java/src/CobolLibrary.java` | the same in Java, a second implementation | Java |
| `misused` and `of_routine` in `crates/cobaltite-semantics/src/calls.rs` | the findings on a CALL, and what it reads and writes | check, lint, data flow |
| `library_direction` in `crates/cobaltite-graph/src/data.rs` | the `access` of `USES`, and `REACHES` | graph |

## Data and states

| Routine | Parameters | Written | Status |
| --- | --- | --- | --- |
| `CBL_TOUPPER`, `CBL_TOLOWER` | string `X(n)`, by value length | string | 0 |
| `CBL_AND`, `CBL_OR`, `CBL_XOR`, `CBL_EQ`, `CBL_IMP` | source, target, by value length | target | 0 with `RETURNING`; `RETURN-CODE` stays |
| `CBL_NOT` | target, by value length | target | as above |
| `X"F4"` | byte `X COMP-X`, array `X COMP-X OCCURS 8` | byte | 0 |
| `X"F5"` | byte, array | array | 0 |

The length is `X(4) COMP-5`, in programs with addresses of 8 bytes also `X(8) COMP-5`, or a literal, or `LENGTH OF`, with `SIZE 4` too. BY VALUE passes `COMP`, `COMP-4`, `BINARY` and `COMP-X` as `COMP-5` with the same contents (HRLHLHPDF804), so those of 4 bytes are lengths as well.

Only the bytes which a routine reads in a call have to be known: [the accessor of all routines](mf-library-memory.md#the-bytes-which-a-routine-uses).

## Steps

1. **The name** is looked up without regard to case and to the spaces behind it, from a literal or an item. A program or an entry point which the user gives, and then an answer of `[[calls]]`, come before the routine.
2. **The parameters** are compared with the one form of the page before the program runs, where the name is a literal; else at the CALL. Number, `OMITTED`, `BY VALUE`, the type of the length, an item shorter than a fixed size, and an item of `RETURNING` which is no fixed-point number are refused. Another type of the right size is taken by its bytes.
3. **The routine** checks everything it refuses before it changes anything. The storage of an argument ends with its record; a copy, BY CONTENT or of a literal, ends with its last byte.
4. **The status** goes to the item of `RETURNING`, and `RETURN-CODE` stays; without `RETURNING` it goes to `RETURN-CODE`, but not from the logic routines. The CALL itself succeeded, whatever the status: `NOT ON EXCEPTION` is performed.

## Decisions

- **The logic routines leave RETURN-CODE as it is** (HRCLRHCALL0E), but `RETURNING` gets 0 by the key (HRCLRHCALL18).
- **Lower case is taken**, though the key asks for upper case: an example of the vendor calls a routine so (HRCLRHCALL79). This is ours, also with `CASE`.
- **A program of the user wins**, as for the routines which are not executed ([evidence](../docs/evidence/README.md#mf-library-name-clash)).
- **The operators B-AND and so on are defined by these routines** (HRLHLPDF603 of Visual COBOL 2.3 Update 2), so both use the same truth tables.
- **`CHARSET"EBCDIC"`** excludes the text routines (HRCLRHCALL13), not the logic routines.

## Refusals

| Where | What | Rows |
| --- | --- | --- |
| before the run, and check | a fault of the parameters (step 2) | MLT-041, 052 to 054, 062, 063 |
| before the run, and check | a text routine with `CHARSET"EBCDIC"` | MLT-045 |
| before the run | the directive `NLS` | MLT-006 |
| before the run | a call convention other than 0 and 1024, and with 1024 the point `UCA021`. For a CALL of a routine of the library, one of `libraries::executed`, the text ends, before the point, with `; with CALL-CONVENTION 0 IS STD in SPECIAL-NAMES, CALL STD "CBL_OR" calls it by the standard call convention`, with the name of the routine; the routines for unit tests, DL/I, SQLLIB, OpenTP1 and the MQI need more than the convention, and `INVOKE`, a header with RETURNING and `X"AF"` are refused elsewhere: these have no remedy in the text | MLT-051, MLT-068 |
| at the CALL, at every level | a length which is negative, or goes over the end of the storage | MLT-021, 039, 061 |
| at the CALL, Java only | a length over the end of a parameter, a parameter with `OCCURS DEPENDING ON` in it (before the run where the length is a literal), a name in an item | MLT-048, 069, 072, 073 |
| at the CALL, the point `UCA042` | a character of two bytes (Shift_JIS, GBK, Big5) whose second byte is a letter that the text routine would change. Without an encoding, or with UTF-8: such a letter behind any byte above 127, if the bytes are not UTF-8. `unguaranteed`: the character, or the letter, stays | MLT-035, 077 |
| at the CALL, the point `UCA044` | two arguments overlap without being the same storage. `unguaranteed`: byte by byte from the left | MLT-024, 070, 071 |

## Known limits

- Java: a CALL by a name in an item ends the run; an argument whose place depends on `OCCURS DEPENDING ON`, or whose length does and which is itself a parameter, and a length over the end of an item of the `LINKAGE SECTION`, are refused, as the class has no storage behind them.
- SET ... TO ENTRY of a routine ends the run.
- The graph takes the `access` of an argument from the page also if a program in another file has the name of the routine.
