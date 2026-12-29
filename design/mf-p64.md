# The size of addresses of Micro Focus by platform

`P64` is the default on 64-bit UNIX, `NOP64` on Windows. What a user sees: [the guide](../docs/using/directives.md#the-size-of-pointers-and-return-code). Cases: [cases/mf-p64.tsv](cases/mf-p64.tsv). Evidence: [mf-p64-default](../docs/evidence/micro-focus.md#mf-p64-default).

## Purpose and limits

- What decides between 4 and 8 bytes for pointers, the system area and `RETURN-CODE`, and what happens where nothing decides.
- What the directives `P64` and `RTNCODE-SIZE` do when they are given: [option-effects.md](../docs/dialects/compatibility/option-effects.md).

## Parts

| Part | What |
| --- | --- |
| `Settings::new` in `crates/cobaltite-rules/src/options/settings.rs` | Sets `P64` by the platform, or `address_untold` and `return_code_untold` |
| `crates/cobaltite-semantics/src/address_size.rs` | Which items depend on an untold size, and what `layout`, the graph and the editor show of them |
| `Lowerer::needs_address_size` in `crates/cobaltite-ir/src/operands.rs` | Refuses such an item as an operand |
| `Lowerer::length`, `fits_untold_area`, `check_untold_return_code` in `cobaltite-ir` | The other places where the size shows |

## Data and states

| Platform | Level | State |
| --- | --- | --- |
| `unix` | from 16 on, or none | `P64`, before all given directives |
| `windows` | any | `NOP64` |
| any | up to 15 | `NOP64` |
| none | from 16 on, or none | 4 bytes, marked as untold |

`P64` and `NOP64` end the mark. A size of `RETURN-CODE` from `RTNCODE-SIZE` or `XOPEN` ends that of `RETURN-CODE` alone. A rule file with `storage.address` says the size itself, so neither the default nor the mark applies.

## Steps

1. The settings of a source start with the default, then come the directives from outside and those of the source.
2. Each use of an item is asked while the program is lowered, so run, compiled programs and Java refuse the same, before anything runs.
3. Only a `RETURN-CODE` beyond 4 bytes is found while the program runs: a `MOVE`, `SET`, `PERFORM VARYING` or `STOP RUN` of `RM` compares the number first. Characters, numeric-edited items and numeric functions go to a temporary of 31 digits first, which is compared.

## Decisions

- Refused only where the size shows: a program which only sets and compares pointers does the same in both modes.
- `INITIALIZE` of a group and `SET ADDRESS OF` it do not show the size, so lists of records with a pointer to the next one run.
- `RETURN-CODE` moved to a group, or a group moved to `RETURN-CODE`, is refused: the 4 or 8 bytes go as they are. So are characters which can be more than 31, and those of a function.
- An MQOD or MQPMO `BY REFERENCE` of `MQOPEN`, `MQPUT` or `MQPUT1`, named by a literal, goes on: the call takes version 1 only, of 168 and 128 bytes, and no pointer of the group may be before that end (`mq_structure`). The refusal is kept in `Program::untold_arguments`, and run, compile and java tell it before the run where a program or an entry point of the run has that name, as that gets the whole group.
- Object references keep 4 bytes with `P64` (HRLHLHPDF40Q), also those which no item describes, `SELF`, `SELFCLASS`, `NIL` and a class (`Lowerer::reference_size`), as a method gets them as parameters (MDR-583).
- An item which shares its storage with a pointer by `REDEFINES` or `RENAMES` is refused as the group is.

## Refusals

One text, `Settings::address_untold_why`: `P64` and `NOP64` as the defaults of the two systems, and what to set, `NOP64` or `platform`. `P64` is not advised, as `RETURN-CODE` is refused with it where the platform is not told. An arithmetic statement whose result does not fit in 4 bytes stops with the words for a size error.

## Known limits

- `DISPLAY RETURN-CODE`, a `MOVE` of it to characters and `WRITE FROM` it take 9 digits without a platform, where `P64` gives 18: a warning (`check.layout.return-code`) of `check`, `run`, `compile` and `java`, not a refusal.
- `RTNCODE-SIZE"8"` without a platform, `P64` or `NOP64`: `RETURN-CODE` has 8 bytes and the system area 4, so a caller gets the low 4 bytes of a larger value, as with `NOP64`, without a warning.
- A `LINKAGE` group with a pointer in it, where the caller passes characters: what is behind the pointer is read as with 4 bytes, without a warning.
- A pointer passed to a parameter which is not a pointer is not found without a platform.
- The SQLCA which HiRDB adds and the graph of MQ take pointers of 4 bytes without a platform.
- `$IF P64 SET` does not know the default yet.
