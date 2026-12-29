# Binary items of more than 8 bytes at SQL and CICS

What happens to a binary item of Micro Focus with 19 to 38 digits, or `X(9)` to `X(16)`, where a command of SQL or CICS takes at most 8 bytes. What a user sees: [the guide of SQL](../docs/using/input/sql.md), [CICS](../docs/execution/cics.md) and [the compatibility tables](../docs/dialects/compatibility/README.md). Cases: [cases/mf-long-binary-items.tsv](cases/mf-long-binary-items.tsv).

## Purpose and limits

- Which digits and bytes the items have is in the rules (`storage.*` of `MF.toml`) and in [rules-as-data.md](rules-as-data.md).
- `CALL` and `BY VALUE`: [calls.md](calls.md).

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `crates/cobaltite-ir/src/sql.rs`: `expanded` | Refuses a host variable by its bytes, itself or in a group | run, compiled, Java |
| `crates/cobaltite-ir/src/cics.rs`: `known_integer` | The value of a number of literals, for the refusal before the run | run, compiled |
| `crates/cobaltite-description/src/cics/exec.rs`: `count` | The value of an item at the command | run, compiled |

## Data and states

None of its own.

## Steps

1. The number of an option is worked out when the program is lowered, if it is made of literals and constants with `+`, `-`, `*` and a `/` without remainder. Beyond 8 bytes the program is refused.
2. Else its value is looked at when the command runs.

## Decisions

- **SQL without the options of a precompiler: none which it can be for takes a longer integer.** The message names Db2 (`S9(4)`, `S9(9)` and `S9(18)` only, SC27-8845-02, p. 328), OpenESQL (BKDBDBDTYPS008) and Pro*COBOL (10.2, 4-5).
- **HiRDB has a message of its own.** Its UAP Development Guide could not be read ([evidence](../docs/evidence/sql.md#hirdb-binary-host-variables)), so it says that no manual at hand gives a longer integer.
- **Java has no `EXEC CICS`,** so the numbers of commands concern run and compiled programs.
- **The bytes decide and not the value.** An item of 9 bytes with the value 1 is refused as a host variable: no type of the database fits it.

## Refusals

- A host variable of more than 8 bytes: before the run, without a code.
- A number of a command beyond 8 bytes: before the run for literals, at the command for an item.

## Known limits

None.
