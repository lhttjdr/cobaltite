# The item after RETURNING in the data flow

Cases: [cases/returning-item-flow.tsv](cases/returning-item-flow.tsv). What a user sees: [the graph export](../docs/ai/graph-export/README.md).

## Purpose and limits

It tells what a CALL and the program which it calls do with the item after RETURNING or GIVING of the CALL: whether a value given before the CALL is used, whether the CALL gives one, and which item of the called program it is.

- What `check` and `lint` say of it is for Micro Focus only (`Settings::passes_returning`). In every other dialect the item is only given a value; in RM/COBOL it is one more argument.
- Which items `PASSES` joins is told for every dialect ([below](#passes-by-dialect)).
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
6. The graph joins the two items by the way of the dialect ([below](#passes-by-dialect)), or tells `parameter`.

## PASSES by dialect

**One question, `Rules::result_of_call()` in `cobaltite-rules/src/lib.rs`, says how the item comes back.** It goes by the dialect of the source, as `source_is_of_micro_focus`: `stands_in_for`, else `read_as`, else `syntax`, up to the colon. The rules do not tell it: a source of ACUCOBOL-GT or ILE COBOL can have those of Micro Focus, and `passes_returning` is true for it. It is matched without `_`, so that a new dialect has to be decided.

| `ResultOfCall` | Dialect | `PASSES` with `order` 0 and `passing` `returning` | The header has no such item | Page |
| --- | --- | --- | --- | --- |
| `Storage` | MF | both ways, if both have one call convention | nothing told: the item gets the system area | HRLHLHDPF602, HRLHLHPDF804 (VC 11.0 ja) |
| `Argument` | RM | both ways | nothing told: the phrase "is ignored" | RM/COBOL Language Reference 12, pp. 189, 190, 283 |
| `Back` | IBM, ILE, FUJITSU, HITACHI, ISO from 2002 on | from the item of the header to that of the CALL, with `back` | `parameter`: the header "must specify" it | Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 323; ILE COBOL Reference 6.1, pp. 241, 242, 322, 323; B1WD-3304-05ENZ0, p. 64; 3021-3-605-50, pp. 324, 326 of the PDF; ISO/IEC FCD 1989:20xx (2010), p. 419 |
| `Unknown` | GC, ACU, TANDEM, ISO:1985 and what else there is | none | `parameter` | none tells what comes back between two programs. ACUCOBOL-GT moves RETURN-CODE to the item (Reference Manual 8.1.3, p. 6-116) |

**What the two sides give.**

- `Header::gives` and `Entry::gives`: the name after RETURNING or GIVING of the header, or of the ENTRY, in every dialect. `returned` stays what it is, for Micro Focus. `result_name` of `headers` has the name already.
- The summary of a program has `results` (`storage`, `argument`, `back`, `unknown`), and each entry `result`, the id of that item, if it is a record of level 01 or 77 of the LINKAGE SECTION of this program. `returning` (with `first`) stays for Micro Focus.
- The CALL has `returning` or `result` as before. A CALL without the phrase, with ADDRESS OF there, or of CICS has neither, and nothing of this is asked.

**The links**, for a CALL which has the item and each entry which it can go to, in this order:

1. `returns_elsewhere` of the entry: `parameter`, as before.
2. The ways of the two programs differ: `parameter`.
3. `storage`: both have `returning` with one `first`: both ways. The header has no item and both have the standard convention: nothing. Else `parameter`: two conventions, 1024 with the phrase on one side only, an ENTRY with it, a convention which cannot be executed.
4. `argument`: the entry has `result`: both ways; else nothing.
5. `back`: the entry is no ENTRY statement and has `result`: one edge; else `parameter`.
6. `unknown`: `parameter`.

The format of the graph is 28: the summaries have new fields, and a base without them would lose these edges. `parameter` is told once for a statement, also if only one of several programs asks for it. `PASSES` is made anew from all summaries in each run, so a layer above a base has what a new base has.

**`GIVING Q` alone in a header is never a list of parameters.** The grammar reads it as `using`. `is_giving` in `headers` asks for the word alone, in each dialect, and no longer for `is_passed`; `returns_unknown` is true for it too outside of Micro Focus, as for RETURNING. So `check` counts no parameter, and does not compare Q with the first argument.

**Who read these before, and what changes for each:**

| Reader | Change |
| --- | --- |
| `check`, `lint`, language server: `calls.rs` (`compare`), `agrees` | RIF-066, 067: the false "uses 4 bytes of Q" goes, CAL002 comes, for GIVING alone outside of Micro Focus. Nothing for RETURNING |
| `calls::parameters`, asked by `again.rs` | takes the item of `gives` in every dialect: its storage is new in each call |
| `is_called` in `again.rs` | asks `gives` instead of `returned` (RIF-075) |
| `gives_item` in `return_code.rs` | not with the way `argument`: the register of RM/COBOL is given back as always (RIF-076) |
| `declared` in `uses.rs` | takes the name of `gives` too, so the name in the header is no use of its own |
| `prototypes.rs`, `dataflow.rs`, `cobaltite-ir`, run, compiled programs, Java | none: they ask the tree or have code of their own |

`USES` of the CALL stays: `update` for Micro Focus and RM/COBOL, else `write`. With the rules of Micro Focus standing in for another dialect it is `update` too, which is one read too much.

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

- The item after RETURNING of INVOKE is taken as only written: not yet, as methods are not linked to their INVOKE. No `PASSES` joins it (RIF-078).
- GOBACK has no `USES` of the item of the header: `PASSES` starts at that item (RIF-074).
- One item at several places of a CALL, of which the program gives any a value: no remark, also where the item is read first (RIF-039). Places which share only a record (`T(1)` and `T(2)`, a group and one of its fields) count as one storage too, so a remark on the other bytes is not given.
- Two programs of one name: it is not known which is called, so no remark is given.
