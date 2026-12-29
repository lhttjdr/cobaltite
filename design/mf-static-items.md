# STATIC on data items of Micro Focus

Where `STATIC` on an item changes nothing, and where it is not known what it does. What a user sees: [the guide](../docs/using/methods.md#static-on-an-item). Cases: [cases/mf-static-items.tsv](cases/mf-static-items.tsv)

## Purpose and limits

- The point UDT065: `STATIC` on an item of which each object or each call has a copy of its own.
- An item named by its class, `C::N`, belongs to [data flow](dataflow.md).

## Parts

| Part | What |
| --- | --- |
| `static_in_copies` in `crates/cobaltite-semantics/src/lib.rs` | Whether an item with the word has copies, and of which kind (`StaticInCopies`) |
| `Lowerer::static_in_copies` in `crates/cobaltite-ir/src/objects.rs` | Asks for UDT065 at each such item; run, compiled programs and Java have it from there |
| `items` in `crates/cobaltite-graph/src/data.rs` | `static` in `unknown` of the `DataItem` |

## Data and states

| Storage | Copies | STATIC |
| --- | --- | --- |
| directly below `CLASS-ID`, `CLASS-OBJECT` | one for the class | runs |
| `OBJECT`: `OBJECT-STORAGE`, `WORKING-STORAGE` with `OOCTRL(+W)` | one for each object (HRLHLHPDF305) | UDT065 |
| `OBJECT`: `WORKING-STORAGE` with `OOCTRL(-W)` | one for all objects | runs |
| `LOCAL-STORAGE` of a program or method, `WORKING-STORAGE` of a method with `OOCTRL(+W)` | one for each call (HRLHLHPDF306) | UDT065 |
| `WORKING-STORAGE` of a program with `INITIAL`, or contained in one | the initial state in each call (HRLHLHPDFX02) | UDT065 |
| `WORKING-STORAGE` of another program, or of a method with `OOCTRL(-W)` | one | runs |

## Steps

1. The point is asked for while the program is lowered, before anything runs, for each item with the word, used or not.
2. The word counts at any level of a record; a group with it is asked for once, at the group.

## Decisions

- Refused and not shared: the pages give each object or call its own copy without an exception ([search](../docs/evidence/micro-focus.md#mf-static-in-copies)).
- `unguaranteed` keeps the copies, as without the word.

## Refusals

UDT065, at the item. `check` alone says nothing, as for every refusal of run; `check --for` has it.

## Known limits

- `STATIC` on an item of the `LINKAGE`, `FILE` or `SCREEN SECTION` is accepted and changes nothing.
