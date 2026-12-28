# Library routines of Micro Focus: text and bits

What `CBL_TOUPPER`, `CBL_TOLOWER`, the logic routines (`CBL_AND`, `CBL_OR`, `CBL_XOR`, `CBL_NOT`, `CBL_EQ`, `CBL_IMP`) and `X"F4"`, `X"F5"` do. Not yet built: a CALL of them ends with "there is no program". Cases: [cases/mf-library-text-logic.tsv](cases/mf-library-text-logic.tsv). Sources: [search record](../docs/evidence/micro-focus.md#mf-library-text-logic).

## Purpose and limits

- Routines which only change storage: no files, no state between calls.
- `CBL_NOR` and `CBL_NIMP` are of other products and are not taken.

## Data and states

| Routine | Parameters | Written |
| --- | --- | --- |
| `CBL_TOUPPER`, `CBL_TOLOWER` | string `X(n)`, by value length `X(4) COMP-5` | string |
| `CBL_AND`, `CBL_OR`, `CBL_XOR`, `CBL_EQ`, `CBL_IMP` | source, target, by value length | target |
| `CBL_NOT` | target, by value length | target |
| `X"F4"` | byte `X COMP-X`, array `X COMP-X OCCURS 8` | byte |
| `X"F5"` | byte, array | array |

## Decisions

- **The logic routines leave RETURN-CODE as it is** (prcblr of Server Express 2.0). COBOL for UNIX 5.0 returned a status and had the directive LOGICOPT to avoid it; the later manual counts.
- **The operators B-AND and so on are defined by these routines** (HRLHLPDF603 of Visual COBOL 2.3 Update 2), so both use the same truth tables.

## Refusals

- The rows `unsettled` of the table.

## Known limits

- None of the routines: not yet.
