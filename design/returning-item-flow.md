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

**One question, `Rules::result_of_call()` in `cobaltite-rules/src/lib.rs`, says how the item comes back.** It goes by the dialect of the source, as `source_is_of_micro_focus`: `stands_in_for`, else `read_as`, else `syntax`, up to the colon. The rules do not tell `result_of_call`, but they do tell whether the item of the header is `returning`: a source of ACUCOBOL-GT or ILE COBOL can have those of Micro Focus, and `passes_returning` is true for it; a source of Micro Focus with the rules of another dialect has `Storage` but no `returning`, so it gives `parameter` and not both ways (RIF-107). A dialect is a text there, so `ResultOfCall::of` gives nothing for a name which nobody has decided, and the test `result_of_call_of_each_dialect` asks it for each of `DIALECTS` and its versions: a new dialect fails it (RIF-055).

| `ResultOfCall` | Dialect | `PASSES` with `order` 0 and `passing` `returning` | The header has no such item | Page |
| --- | --- | --- | --- | --- |
| `Storage` | MF | both ways, if both have one call convention, when `returning` is there (the rules of MF); with another dialect's rules standing in, `returning` is absent: no `PASSES`, `parameter` (RIF-107) | nothing told: the item gets the system area | HRLHLHDPF602, HRLHLHPDF804 (VC 11.0 ja) |
| `Argument` | RM | both ways | nothing told: the phrase "is ignored" | RM/COBOL Language Reference 12, pp. 189, 190, 283 |
| `Back` | IBM, ILE, FUJITSU, HITACHI, ISO from 2002 on | from the item of the header to that of the CALL, with `back` | `parameter`: the header "must specify" it | Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 323; ILE COBOL Reference 6.1, pp. 241, 242, 322, 323; B1WD-3304-05ENZ0, p. 64; 3021-3-605-50, pp. 324, 326 of the PDF; ISO/IEC FCD 1989:20xx (2010), p. 419 |
| `Unknown` | GC, ACU, TANDEM, ISO:1985 and what else there is | none | `parameter` | none tells what comes back between two programs. ACUCOBOL-GT moves RETURN-CODE to the item (Reference Manual 8.1.3, p. 6-116) |

**What the two sides give.**

- `Header::gives` and `Entry::gives`: the name after RETURNING or GIVING of the header, or of the ENTRY, in every dialect. `returned` stays what it is, for Micro Focus. `result_name` of `headers` has the name already.
- The summary of a program has `results` (`storage`, `argument`, `back`, `unknown`), and each entry `result`, the id of that item, if it is a record of level 01 or 77 of the LINKAGE SECTION of this program. `returning` (with `first`) stays for Micro Focus; an entry without it has the convention alone, `first`, and null where it cannot be told.
- **A header which is a COPY of a missing copybook is marked**: `Header::is_missing` and `Entry::is_missing` are true where the header of the procedure division has a `copyStatement` left, alone or behind USING; the entry in the summary then has `header_missing`. It is set on the entries of the program itself, for a CALL and for CICS, and not on an ENTRY, which has a list of its own. Neither the parameters nor the result are known then: `parameters` is `None`, as before, and `gives` too. `using: null` alone does not say it: a program with ANY or REPEATED, and one whose header the translator of CICS writes, have it too (RIF-099).
- The CALL has `returning` or `result` as before. A CALL without the phrase, with ADDRESS OF there, or of CICS has neither, and nothing of this is asked.

**A missing header comes first.** For each entry which a CALL, LINK or XCTL can go to: has it `header_missing`, the statement gets `parameter` if it has an item after RETURNING or GIVING, or an argument which is an item (`data`), and nothing else is asked of this entry: no `PASSES`, in no dialect. A CALL without both, or with literals only, gets nothing (RIF-079 to 085). In RM/COBOL and Micro Focus a header without the phrase means "ignored" and "system area"; of a missing one that is not known.

**The links**, for a CALL which has the item and each other entry which it can go to, in this order:

1. `returns_elsewhere` of the entry: `parameter`. It is set where the header names something which is no record of the linkage section of the program, also an item of its WORKING-STORAGE.
2. The ways of the two programs differ: `parameter`.
3. `storage`: both have `returning` with one `first`: both ways. The header has no item and both have the standard convention: nothing. Else `parameter`: two conventions, 1024 with the phrase on one side only, an ENTRY with it, a convention which cannot be executed.
4. `argument`: the entry has `result`: both ways; else nothing.
5. `back`: the entry is no ENTRY statement and has `result`: one edge; else `parameter`.
6. `unknown`: `parameter`.

The summaries of format 28 have these fields, and a base of an older format, which would lose the edges, is refused. `parameter` is told once for a statement, also if only one of several programs asks for it. `PASSES` is made anew from all summaries in each run, so a layer above a base has what a new base has.

**`GIVING Q` alone in a header is never a list of parameters.** The grammar reads it as `using`. `is_giving` in `headers` asks for the word alone, in each dialect, and no longer for `is_passed`; `returns_unknown` is true for it too outside of Micro Focus, as for RETURNING. So `check` counts no parameter, and does not compare Q with the first argument.

**Who read these before, and what changes for each:**

| Reader | Change |
| --- | --- |
| `check`, `lint`, language server: `calls.rs` (`compare`), `agrees` | RIF-066, 067: the false "uses 4 bytes of Q" goes, CAL002 comes, for GIVING alone outside of Micro Focus. The false "uses its parameter Q, which is not given" of a CALL without USING goes too (RIF-093, 094). Nothing for RETURNING |
| `calls::parameters`, asked by `again.rs` | takes the item of `gives` in every dialect: its storage is new in each call. `headers` itself takes the first `using` which is no GIVING, as RM/COBOL can have both |
| `is_called` in `again.rs` | asks `gives` instead of `returned` (RIF-075) |
| `gives_item` in `return_code.rs` | only with the ways `storage` and `back`: [below](#return-code-at-the-end-of-a-program) |
| `declared` in `uses.rs` | takes the name of `gives` too, so the name in the header is no use of its own |
| `prototypes.rs`, `dataflow.rs`, `cobaltite-ir`, run, compiled programs, Java | none: they ask the tree or have code of their own |

## RETURN-CODE at the end of a program

**An item in the header stands in place of the register only for the ways `storage` and `back`.** `gives_item` is `result_of_call()` is `Storage` or `Back`, matched by name, and an entry with `returned` or `returns_unknown`. For the others GOBACK and EXIT PROGRAM read RETURN-CODE, whatever the header has:

| Way | Header with RETURNING or GIVING | Why |
| --- | --- | --- |
| `storage`, `back` | GOBACK and EXIT PROGRAM do not read the register | the item is what the program gives back |
| `argument` (RM) | they read it | the item is an argument, beside the register (RM/COBOL Language Reference 12, pp. 21, 283) |
| `unknown`: GC | they read it | measured with cobc 3.2: `PROCEDURE DIVISION RETURNING Q`, `MOVE 3 TO RETURN-CODE`, then GOBACK, EXIT PROGRAM or the end of the program: the caller has 3. So with `-std=default`, `ibm`, `mf` and `rm` |
| `unknown`: ACU | they read it | the register "is shared by all programs of a run unit" (ACUCOBOL-GT Reference Manual 8.1.3, p. 6-116) |
| `unknown`: TANDEM, ISO:1985 | they read it | no page puts an item in its place. An edge too much is better than one which is lost |

- **STOP RUN reads the register in each dialect and with each header**, as before: it ends the run, and no caller gets an item (RIF-088).
- `hands_on_return_code` follows `gives_item`, for a program which does not name the register and has a CALL which can set it, and for one which comes to its end without a statement (RIF-090).
- `GIVING Q` alone sets `returns_unknown` now, so for IBM, Fujitsu and Hitachi the read goes (RIF-087).

## Older and now

"Older" is the graph and the `check` of the executable of main, which writes format 25 (a base built at 6fe2a84c4 writes format 27). Each line was tried on it for each source dialect and each set of rules standing in which it names; the trials are in the log of the task (`older-round4.log`, `newer-round4.log`). The guide tells the same lines, in en, zh and ja: those of the graph in [the graph export](../docs/ai/graph-export/README.md), "Older graph", those of `check` in [other results](../docs/using/other-results.md).

The first table is the source with the rules of its own dialect. ISO:2002, ISO:2014 and ISO:2023 have no rules of their own here: they are tried with the rules of IBM, which is what the standard says for a call result (RIF-055), and the table says so.

| In the source | Dialects | Older | Now | Rows |
| --- | --- | --- | --- | --- |
| RETURNING or GIVING on both sides | IBM, Fujitsu, Hitachi; ISO:2002, ISO:2014, ISO:2023 with the rules of IBM | no `PASSES` of the item, nothing told | from the program to the CALL | RIF-053, 054, 055 |
| the same | RM | the same | both ways | RIF-056 |
| the same | GC, ISO:1985 | the same | no `PASSES`, `parameter` | RIF-061, 093 |
| the same | ILE, and ISO:2002, ISO:2014, ISO:2023, with the rules of Micro Focus | both ways | from the program to the CALL only | RIF-055, 091 |
| the same | ACU, TANDEM, with the rules of Micro Focus | both ways | none, `parameter` | RIF-062, 091 |
| a CALL with the phrase, a header without it | IBM, Fujitsu, Hitachi, GC, ISO:1985; ISO:2002, ISO:2014, ISO:2023 with the rules of IBM | no `PASSES` of the item, nothing told | the same, and `parameter` | RIF-059, 061 |
| the same | MF, RM | the same | the same | RIF-057, 065 |
| a CALL with RETURNING of an ENTRY with RETURNING | MF | the same | the same, and `parameter` | RIF-064 |
| an item of WORKING-STORAGE after RETURNING of the header, a CALL with RETURNING | all dialects and rules | no `PASSES` of it, nothing told | the same, and `parameter` | RIF-064, 095 |
| a header which is a COPY of a missing copybook, a CALL with an item | all dialects and rules | no `PASSES`, nothing told | the same, and `parameter` | RIF-079 to 081 |
| header `GIVING Q` alone, `CALL "SUB" USING A` | RM, IBM, GC, Fujitsu, Hitachi, ISO:1985; ISO:2002, ISO:2014, ISO:2023 with the rules of IBM | `PASSES` between Q and A; `check`: "SUB uses 4 bytes of Q, but A has only 1 byte", status 1 | none; CAL002, a remark, status 0 | RIF-066, 067 |
| header `GIVING Q` alone, `CALL "SUB" USING A` | MF, and any source with the rules of Micro Focus | CAL002, a remark, status 0 | the same | RIF-066 |
| header `GIVING Q` alone, `CALL "SUB" GIVING R` | RM, IBM, Fujitsu, Hitachi, ISO:2002, ISO:2014, ISO:2023 with the rules of IBM | no `PASSES`; `check`: "SUB uses its parameter Q, which is not given", status 1 | `check` says nothing, status 0; RM both ways, IBM, Fujitsu, Hitachi and ISO:2002+ Q to R | RIF-093, 094 |
| header `GIVING Q` alone, `CALL "SUB" GIVING R` | GC, ISO:1985; ACU, TANDEM with the rules of IBM | no `PASSES`; `check`: "SUB uses its parameter Q, which is not given", status 1 | `check` says nothing, status 0; no `PASSES`, `parameter` | RIF-093, 094 |
| header `GIVING Q` alone, `CALL "SUB"` | RM, IBM, GC, Fujitsu, Hitachi, ISO:1985; ISO:2002, ISO:2014, ISO:2023 with the rules of IBM | `check`: "SUB uses its parameter Q, which is not given", status 1 | `check` says nothing, status 0; nothing told in the graph | RIF-093, 094 |
| header with RETURNING alone, an item of WORKING-STORAGE kept from call to call | RM, IBM, GC, Fujitsu, Hitachi, ISO:1985; ISO:2002, ISO:2014, ISO:2023 with the rules of IBM | `next-call` | the edges from one call to the next | RIF-075, 092 |
| header with GIVING alone, the same | all dialects and rules | the edges | the edges | RIF-092 |
| a header with RETURNING, or with USING and GIVING; GOBACK, EXIT PROGRAM | RM, GC, ISO:1985 | no read of RETURN-CODE | a read, and `REACHES` to it | RIF-086, 089 |
| the same | RM, GC, ISO:1985, with the rules of Micro Focus or of IBM | no read | a read | RIF-086, 089 |
| the same | ACU, TANDEM, with the rules of Micro Focus or of IBM | no read | a read | RIF-089 |
| header `GIVING Q` alone; the same | IBM, Fujitsu, Hitachi; ILE and ISO:2002, ISO:2014, ISO:2023 with the rules of IBM | a read, and `REACHES` to it | none | RIF-087 |
| header `GIVING Q` alone; the same | RM, GC | a read | a read | RIF-086 |
| header `GIVING Q` alone; the same | ISO:1985, and RM, GC, ACU, TANDEM with the rules of Micro Focus | no read | a read | RIF-086, 089 |
| STOP RUN | all dialects and rules | a read of RETURN-CODE | the same | RIF-088 |
| a program which names no RETURN-CODE, a CALL which may set it, GOBACK or the end | RM, GC, ISO:1985, and ACU, TANDEM with rules IBM, with a header with RETURNING Q | `hands_on_return_code` false | true | RIF-090 |
| the same | IBM, Fujitsu, Hitachi, ISO:2002+ and ILE with rules IBM, with a header with GIVING Q | `hands_on_return_code` true | false | RIF-090 |
| the same | RM, GC, ISO:1985 with a header with GIVING Q; ACU, TANDEM with rules IBM with a header with GIVING Q | `hands_on_return_code` true | true | RIF-090 |

Rules standing in change the older lines, because main read the values of the rules that stand in. This table gives the source dialect and the rules, and the two versions. "Older as MF" means the older values of the MF row above; "older as IBM" those of the IBM row.

| Source dialect | Rules | Older | Now | Rows |
| --- | --- | --- | --- | --- |
| any | MF, with no syntax | as MF | as MF | RIF-055, 066, 092, 093 |
| any | IBM, with no syntax | as IBM | as IBM | RIF-053, 059, 066, 087, 092, 093 |
| IBM | MF | as MF | Back: one `PASSES` from the program to the CALL; a CALL with the phrase and a header without it tells `parameter`; GIVING alone: CAL002 status 0; CALL GIVING R: Q to R; header RETURNING: no `next-call`; GOBACK: no read | RIF-053, 055, 059, 066, 092, 093 |
| ILE, Fujitsu, Hitachi, ISO:2002, ISO:2014, ISO:2023 | MF | as MF | Back: as the IBM row above, and a result at GOBACK is not read | RIF-055, 059, 066, 091, 092, 093 |
| ACU, TANDEM | MF | as MF | Unknown: no `PASSES`, `parameter`; GIVING alone: CAL002 status 0; CALL GIVING R: check says nothing, status 0, and `parameter`; GOBACK reads RETURN-CODE with every header | RIF-062, 089, 091, 093, 126 |
| ACU, TANDEM | IBM | as IBM | Unknown: no `PASSES`, `parameter`; GIVING alone: CAL002 status 0; CALL GIVING R: check says nothing, status 0, and `parameter`; header RETURNING: no `next-call`; GOBACK reads RETURN-CODE with every header | RIF-062, 087, 089, 091, 093, 126 |
| ILE | IBM | as IBM (CALL GIVING R: no `PASSES`, check "uses its parameter Q" status 1) | Back: one `PASSES`; CALL with the phrase and header without it: `parameter`; GIVING alone: CAL002 status 0; CALL GIVING R: Q to R, check says nothing status 0; header RETURNING: no `next-call`; header GIVING alone at GOBACK: no read | RIF-053, 055, 059, 066, 087, 092, 093, 094 |
| ISO:2002, ISO:2014, ISO:2023 | IBM | as IBM | Back: as the ILE row above | RIF-053, 055, 059, 066, 079 to 095, 087, 092, 093, 094 |
| ISO:2002, ISO:2014, ISO:2023 | MF | as MF | Back: one `PASSES`; CALL GIVING R: Q to R; GIVING alone: CAL002 status 0; header RETURNING: no `next-call`; GOBACK: no read | RIF-055, 066, 091, 093 |
| MF | not MF (e.g. IBM), with syntax MF | as the rules (IBM: no `PASSES`, nothing told; GIVING alone false check status 1; CALL GIVING R check not given status 1; header RETURNING `next-call`; GOBACK `GIVING Q` alone read) | Storage but `returning` absent (the rules are not MF): the result items give `parameter`, no `PASSES`; arguments A and P as usual; GIVING alone `CALL "SUB" USING A`: CAL002 status 0; CALL GIVING R: `parameter`, check says nothing status 0; CALL with the phrase, header without it: `parameter`; header RETURNING: no `next-call`; GOBACK reads no RETURN-CODE | RIF-107 |
| RM | MF, IBM | as the rules | Argument: both ways for both sides and CALL GIVING R; GIVING alone: CAL002 status 0; CALL with the phrase and header without it: nothing told; GOBACK reads RETURN-CODE with every header | RIF-056, 066, 086, 093 |
| GC, ISO:1985 | MF, IBM | as the rules | Unknown: no `PASSES`, `parameter`; GIVING alone: CAL002 status 0; CALL GIVING R: check says nothing, status 0, and `parameter`; header RETURNING: no `next-call`; GOBACK reads RETURN-CODE with every header | RIF-061, 066, 089, 092, 093, 094 |

NonStop COBOL and the standard of 1985 have no GOBACK: for TANDEM and ISO:1985 the lines on it hold for EXIT PROGRAM. GnuCOBOL takes RETURNING in a header, but no GIVING ("syntax error, unexpected GIVING", cobc 3.2): Cobaltite reads it, and the lines for GC with a header with GIVING are of a source which cobc refuses.

## Uses of the item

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
- A missing header is taken as one without RETURNING for RETURN-CODE: GOBACK reads the register, which can be an edge too much (RIF-098).
- `ENTRY "E"` with a COPY of a missing copybook behind the literal: the parser takes the COPY as a statement of its own, so E has no parameters, and `check` tells CAL002 for a CALL with an argument. With `USING P` before the COPY, P is joined and the rest is not known. Nothing marks either: not yet (RIF-096).
- A CALL whose own USING is a COPY of a missing copybook has no arguments in the graph, and only the missing copybook is told: not yet (RIF-097).
- A header with ANY or REPEATED (Micro Focus) names no fixed parameters, so a CALL of it has no `PASSES` for its arguments, and nothing tells that: not yet (RIF-099).
- GOBACK has no `USES` of the item of the header: `PASSES` starts at that item (RIF-074).
- One item at several places of a CALL, of which the program gives any a value: no remark, also where the item is read first (RIF-039). Places which share only a record (`T(1)` and `T(2)`, a group and one of its fields) count as one storage too, so a remark on the other bytes is not given.
- Two programs of one name: it is not known which is called, so no remark is given.
