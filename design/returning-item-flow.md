# The item after RETURNING in the data flow

Cases: [cases/returning-item-flow.tsv](cases/returning-item-flow.tsv). What a user sees: [the graph export](../docs/ai/graph-export/README.md).

## Purpose and limits

It tells what a CALL and the program which it calls do with the item after RETURNING or GIVING of the CALL: whether a value given before the CALL is used, whether the CALL gives one, and which item of the called program it is.

- Micro Focus only (`Settings::passes_returning`). In every other dialect the item is only given a value.
- It executes nothing. How the item is passed at run time is in `cobaltite-ir`.
- The rule for one storage at several places of a CALL holds for every dialect and for USING too.

## Parts

| Where | What |
| --- | --- |
| `cobaltite-semantics/src/calls.rs` | `Call` and `Entry` with their items of RETURNING, `agrees`, the linker between programs |
| `cobaltite-semantics/src/uses.rs` | The use of the item in the calling program, the remarks which depend on other programs, the effect of a program on its items |
| `cobaltite-semantics/src/prototypes.rs` | Whether the call convention is 1024 |
| `cobaltite-semantics/src/dataflow.rs` | The transfers between the item and the program |
| `cobaltite-graph/src/calls.rs` | `PASSES` between the two items |

`check`, `lint` and the language server give the remarks, `graph` the edges. Run, compiled programs and Java do not use this.

## Data and states

- `Call::returned`: the item. `None` without RETURNING and for ADDRESS OF, which names no item that the program changes; `Call::has_returning` tells the two apart.
- `Call::returning_is_first`, `Entry::returning_is_first`: the convention 1024. `None`: it cannot be executed, or no page tells what an ENTRY gives back.
- `Entry::returned`: the item of RETURNING in the header. `Entry::returns_unknown`: there is one, in a dialect which does not tell what a CALL of Micro Focus gets.
- `Call::shared`: the pairs of places whose items share storage.
- `ArgumentId (call, RETURNED)`: the item as an argument of its own, beside those of USING, which keep their numbers.
- `Does`, for each item of each entry: `reads`, `writes`, `needs` (it uses the value from before the CALL), `is_needed` (so whatever other places of the CALL have the same storage), `takes` (it may use the value from before the CALL, if only to change it), `is_guess` (not known).
- `Pending`: a remark with its conditions on arguments: none reads, none writes, one is needed, one is given a value.

## Steps

1. Each program alone: its uses, its calls, its entries, and for each item of an entry the effect, which can depend on calls of its own.
2. A remark which depends on a called program becomes `Pending`; every other one is told at once.
3. The linker finds the programs of each CALL, by the rules of nested programs first, and repeats the effects until none changes.
4. For each CALL and each entry `agrees` decides whether it is known what the two do with their items. If not, the arguments are not compared and the effect is unknown.
5. A `Pending` remark is told if all its conditions hold. Of one item the first one that holds is told.
6. The graph joins the two items, each way, if both have RETURNING and one convention.

## Decisions

- **The item is passed, not only written.** The item of the header has the storage of that of the CALL (HRLHLHDPF602); with 1024 it is the first parameter (HHMXCHMIXL19). A program without RETURNING in its header gives it a value (HRLHLHPDF804).
- **Parameters with one storage are judged together.** A value which a program needs of one can be that which it gives another. If it gives any other place a value, on any path, nothing is told: whether that comes first is not looked at, so `DISPLAY P. MOVE 2 TO Q.` for `USING A A` gives no remark. Ruled out: judging each parameter alone, which reports right programs.
- **An item which only RETURNING gives a value, and which nothing uses, is told as never used** if the program is known, gives it a value, and neither reads nor needs it. An unknown program may read it.
- **Unknown is not "no RETURNING".** ADDRESS OF, an ENTRY with RETURNING, two conventions and another dialect each make the effect unknown.
- **`PASSES` from an item to itself** has `<` in the id of the return edge, so that each edge has its own id. Two entries of one program which join the same two items give one edge.

- **The way into a program is `takes`, not `reads` or `needs`.** `needs` asks that no statement can give a value before the use, `takes` that not every path does. A statement ends the old value if it surely gives all of the item another (`surely_sets`): MOVE, SET, INITIALIZE of one item, what PERFORM varies, and arithmetic where the dialect cannot keep the old value: not with ON SIZE ERROR, not with NOT ON SIZE ERROR alone where that keeps it (`run.not-on-size-error-alone`), and not with a division or a power where the program goes on after one which cannot be calculated (`run.division-by-zero`, as in GnuCOBOL; for Micro Focus and RM/COBOL only a power). Every other one leaves it possible, and two fields which make up a group are not added up, so a way may be told which no run takes.
- **The system area is given after the program.** A program without RETURNING in its header gives the item of the CALL its value when it comes back (HRLHLHPDF804), so that is no value for what the program reads through USING.

## Refusals

None: this area reports. A convention which cannot be executed is refused where the CALL is lowered.

## Known limits

- The item after RETURNING of INVOKE is taken as only written: not yet, as methods are not linked to their INVOKE.
- One item at several places of a CALL, of which the program gives any a value: no remark, also where the item is read first (RIF-039). Places which share only a record (`T(1)` and `T(2)`, a group and one of its fields) count as one storage too, so a remark on the other bytes is not given.
- Two programs of one name: it is not known which is called, so no remark is given.
