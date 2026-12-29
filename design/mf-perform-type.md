# PERFORM-TYPE (Micro Focus)

Which end of a procedure brings which `PERFORM` back. Cases: [cases/mf-perform-type.tsv](cases/mf-perform-type.tsv). Sources: [evidence](../docs/evidence/micro-focus.md#mf-perform-type-section-ends).

## Purpose and limits

- The directive `PERFORM-TYPE` of Micro Focus only. The flow which the graph shows is in [dataflow.md](dataflow.md) (DFL-312).

## Parts

- `cobaltite-rules`: `directives/MF.toml` has the types with their releases and the setting `perform_depth`.
- `cobaltite-ir`, `lower.rs`: the ends of paragraphs and sections. run and compiled programs use them. Java has the same in `procedures.rs` and in `Performs` of `Cobol.java`.

## Steps

1. With `MF` only the end of the innermost active `PERFORM` counts.
2. With the others the end of any active `PERFORM` counts. Among those with the same end the last one comes back first.
3. Before a `PERFORM` starts, those with the same end are counted: two may be active with the mainframe types, one with `RM`.
4. The end of a section is another place than the end of its last paragraph, but for the mainframe types up to Server Express 4.0 SP1.

## Decisions

- **English pages win over their Japanese translation.** The Japanese pages of 2.1 to 4.0 have the text of an older release: the end of a section as "the same" place, `COB370`, no `OS390`. The English page of 3.0 has a separate place, `COBOL370` and `OS390`. `OS390` is taken from level 12 on, as `DIALECT"OS390"` of these releases sets it.
- **Deeper than allowed is refused where it happens.** The page says that they "do not return correctly", and not what they do.

## Refusals

| Place | Rows |
| --- | --- |
| the `PERFORM` which is one too many | MPT-008 to 010, 012 |
| a `PERFORM` executed again before it came back | MPT-013 |
| the directive, before the run | MPT-017, 020 to 022 |
| Java | MPT-024, MPT-026 |

## Known limits

- `DIALECT"RM"` sets the type, but a program with it is refused for what else that dialect changes (MPT-023).
- Java: a type other than `MF` not yet with `DECLARATIVES`, `ENTRY` or parameterized sections, nor for a `PERFORM` which comes back after the one it was executed in (MPT-024, MPT-026).
