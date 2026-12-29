# INSPECT: TRAILING, functions, subscripts

Cases: [cases/inspect.tsv](cases/inspect.tsv). When the subscripts are evaluated: [string-subscripts.md](string-subscripts.md). What a user sees: [the guide](../docs/using/string-subscripts.md).

## Purpose and limits

INSPECT TALLYING with counters which depend on each other, TRAILING, and a function as the item. The other phrases, BEFORE and AFTER are not described here.

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `crates/cobaltite-ir/src/strings.rs`: `inspect`, `has_trailing`, `check_trailing` | The item (a function for TALLYING only), which dialects have TRAILING, and its format of Micro Focus | run, compiled, Java |
| `crates/cobaltite-ir/src/held.rs`: `add_tally`, `add_tally_and_replace` | What is evaluated once | run, compiled, Java |
| `crates/cobaltite-runtime/src/text.rs`: `Search::Trailing`, `trailing` | Counts and replaces from the end | run, compiled |
| `crates/cobaltite-native/src/strings.rs`: `cbl_inspect_start_text` | The start with a text instead of an item | compiled |
| `crates/cobaltite-java/src/Cobol.java`: `countTrailing` | The same in Java | Java |

## Decisions

- **TRAILING has to reach the end of the region.** Format 5 of Micro Focus does not say it; the pages of the extension it is from do (TnbI2WyBZwb62_BIGhsACg of ACUCOBOL-GT 9.2.5).
- **Micro Focus has TRAILING from level 16 on**, that of Visual COBOL and Enterprise Developer 2.1. Net Express 5.1 has no such format.
- **A function only sends**, so REPLACING and CONVERTING of one are refused.

## Refusals

| What | Where |
| --- | --- |
| TRAILING of a dialect without it | before the run |
| MF: TRAILING with BEFORE, AFTER or another phrase, or with more than one character | before the run |
| REPLACING or CONVERTING of a function | before the run |
| A function after REPLACING which depends on a counter of the same statement | before the run |

## Known limits

- A function after REPLACING which depends on a counter of the same statement is refused.
- TRAILING of RM/COBOL 12, whose BEFORE and AFTER count from the end, is not there.
- For GnuCOBOL, LEADING with AFTER and another phrase can count one less than cobc 3.2.
