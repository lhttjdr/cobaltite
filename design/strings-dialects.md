# STRING, UNSTRING, NUMVAL and reference modification in IBM, ISO 1985, RM/COBOL and GnuCOBOL

## Purpose and limits

What the four rules for strings of `run.` have for each dialect. Micro Focus: [strings-functions.md](strings-functions.md).

- Cases: [cases/strings-dialects.tsv](cases/strings-dialects.tsv), STF-320 to 363, run by `apps/cobaltite-cli/tests/strings_dialects.rs`.
- Sources: [string-rules-of-other-dialects](../docs/evidence/README.md#string-rules-of-other-dialects).

## Parts

`position_in_item` and `cut_operands` (`crates/cobaltite-ir/src/operands.rs`), `NumberFunction::Position` (`crates/cobaltite-runtime/src/calls.rs`), `Cobol.position` (Java), `string_operands` (`crates/cobaltite-semantics/src/types.rs`).

## Rules

| Rule | IBM | ISO 85 | RM/COBOL | GnuCOBOL |
| --- | --- | --- | --- | --- |
| `fractional-position` | `cut-or-nearest` | `not-supported` | `not-told` | `operands-cut` |
| `unstring` | `display-and-functions` | `display-and-functions` | `display-only` | `any-usage-and-floating` |
| `numval-comma` | `exchanged` | `exchanged` | `not-supported`: no functions | `exchanged-and-passed-over` |
| `string-operands` | `groups-allowed` | `no-parts` | `no-parts-any-pointer` | `not-checked` |

- **Hitachi COBOL2002** has `not-supported`, `display-and-functions`, `exchanged` and, of its own, `no-parts-of-target`: a reference modification of the target of `STRING` alone is an error ([hitachi-execution.md](hitachi-execution.md), 4.7).
- **IBM's Language Reference** demands an integer as the position. Its Programming Guide tells what happens with another value, and that decides.
- **An elementary receiver of STRING** is a rule of Micro Focus alone.
- **Two points, refused at every level at the statement:** UAR023, a position in floating point which ends in exactly .5 (IBM), and UAR024, a position with decimals (RM/COBOL).
- **A position in GnuCOBOL** is computed with integers: each item and each function is cut, and each quotient. A literal with decimals, and an item with decimals which is not of USAGE DISPLAY, is refused before the run.

## Known limits

- A POINTER of GnuCOBOL which gets too small stops the run, where cobc 3.2 keeps its last digits (STF-360). So does a counter of INSPECT TALLYING (NUM-691).
- Not yet in Java: `UNSTRING` into floating point, `STRING` into an edited or JUSTIFIED item, and `TEST-NUMVAL`, `TEST-NUMVAL-C`, `TEST-NUMVAL-F`.
