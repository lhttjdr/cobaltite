# Library routines of Micro Focus: text and bits

What `CBL_TOUPPER`, `CBL_TOLOWER`, the logic routines (`CBL_AND`, `CBL_OR`, `CBL_XOR`, `CBL_NOT`, `CBL_EQ`, `CBL_IMP`) and `X"F4"`, `X"F5"` do, and what holds for the CALL of every library routine. Not yet built: a CALL of them ends with "there is no program". Cases: [cases/mf-library-text-logic.tsv](cases/mf-library-text-logic.tsv). Sources: [search record](../docs/evidence/micro-focus.md#mf-library-text-logic).

## Purpose and limits

- Routines which only change storage: no files, no state between calls.
- `CBL_NOR` and `CBL_NIMP` are of other products and are not taken. `PC_WIN_SET_CHARSET` is for Windows only.

## Data and states

| Routine | Parameters | Written | Status |
| --- | --- | --- | --- |
| `CBL_TOUPPER`, `CBL_TOLOWER` | string `X(n)`, by value length | string | 0 |
| `CBL_AND`, `CBL_OR`, `CBL_XOR`, `CBL_EQ`, `CBL_IMP` | source, target, by value length | target | 0 with `RETURNING`; `RETURN-CODE` stays |
| `CBL_NOT` | target, by value length | target | as above |
| `X"F4"` | byte `X COMP-X`, array `X COMP-X OCCURS 8` | byte | 0 |
| `X"F5"` | byte, array | array | 0 |

The length is `X(4) COMP-5`, in 64-bit programs also `X(8) COMP-5`, or a literal.

## The CALL of a routine

For all groups of routines, [byte streams](mf-library-byte-streams.md) and [files](mf-library-files.md) too:

1. **The name** is looked up without regard to case and to the spaces behind it, from a literal or an item.
2. **The parameters** are compared with the one form of the page before the program runs, where the name is a literal; else at the CALL. Number, `OMITTED`, `BY VALUE`, and an item shorter than the routine reads or writes are refused. Another type of the right size is taken by its bytes.
3. **The routine** checks everything it refuses before it changes anything.
4. **The status** goes to the item of `RETURNING`, and `RETURN-CODE` stays; without `RETURNING` it goes to `RETURN-CODE`, unless bit 2 of the call convention is set. The CALL itself succeeded, whatever the status: `NOT ON EXCEPTION` is performed.

## Decisions

- **The logic routines leave RETURN-CODE as it is** (HRCLRHCALL0E), but `RETURNING` gets 0 by the key (HRCLRHCALL18).
- **Lower case is taken**, though the key asks for upper case: the default call convention disregards the case (HHMXCHMIXL19), and an example of the vendor uses it (HRCLRHCALL79).
- **The operators B-AND and so on are defined by these routines** (HRLHLPDF603 of Visual COBOL 2.3 Update 2), so both use the same truth tables.
- **`CHARSET"EBCDIC"`** excludes the text routines (HRCLRHCALL13), not the logic routines.

## Refusals

| Point | Rows | With `unguaranteed` |
| --- | --- | --- |
| a byte above 127 within the length of `CBL_TOUPPER` or `CBL_TOLOWER` | MLT-007, 035 to 037 | the byte, and a character of several bytes, stays |
| these two with the directive `NLS` | MLT-006 | none |
| their length goes over the end of the item, within its storage | MLT-009 | the bytes behind it are used |
| source and target overlap | MLT-024 | byte by byte from the left |
| a program of the user has the name of the routine | MLT-049 | the program of the user |

A length which leaves the storage of the program is refused at every level (MLT-021, 039).

## Known limits

- None of the routines: not yet.
