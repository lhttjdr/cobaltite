# The programs which an item can name

Cases: [cases/calls.tsv](cases/calls.tsv), CALLS-1600 to CALLS-1655, and [cases/graph-and-dataflow.tsv](cases/graph-and-dataflow.tsv), GRF-137 to GRF-141. Which program a name finds: [mf-names-of-programs.md](mf-names-of-programs.md), [calls.md](calls.md).

## Purpose and limits

`check`, lint, the data flow, the graph and the index ask which programs `CALL I`, `CANCEL I`, `SET … TO ENTRY I`, `ADDRESS OF PROGRAM I` and the commands of CICS can name, in every dialect. The run does not ask: it reads the item.

- An item has names which are **known** (all of them), or **not all known**: then some it can have are told with the reason, or only the reason. Known names decide findings with status 1 and edges `CALLS`, so a name which the item never has must not be among them.
- The order of the statements is not looked at: a value which is given anywhere counts everywhere. `texts.rs` follows the order for the text of an SQL statement; it is not used here, as every result of `CALL` would change with it.

## Parts

| Part | Where |
| --- | --- |
| What an item can hold | `held` in `crates/cobaltite-semantics/src/calls.rs` |
| The names from them | `names_in_items` and `in_item` for `CALL`, `addressed` for the two others, there |
| The place of a part | `part` in `crates/cobaltite-semantics/src/texts.rs`: start and length as numbers, `None` for others and for a part which leaves the item |
| Who takes them | `uses.rs` puts them into `Call::to`, `candidates`, `unknown` and `wanted`; `Linker` in `calls.rs`; `crates/cobaltite-graph/src/calls.rs`; `crates/cobaltite-lint/src/rules/scope.rs`; `crates/cobaltite-backend/src/index.rs` |

## What an item can hold

One function answers it, `held(item, bytes)` in `calls.rs`, for an item, a group, a part of a storage and an entry of a table: names, each as wide as the bytes, and a reason if they are not all known. It takes the place of `item_values`, `leaf_values`, `leaves_of` and the inner part of `table_values`, which built a name from the values of each elementary item on its own: so `MOVE "XYZB" TO G` gave `SUBB` too.

**The start.** The bytes by the VALUE clauses: of the item, of the items in it, or of a group around it. A byte without one is *unset*. Space is not assumed.

**The gifts.** Each MOVE to the item, to one in it or to a group around it is a text for a range of the bytes:

- The receiver of a use is the `identifier` of the MOVE in which its name stands (`is_within`, as in `texts.rs`). Its own part (`own_part`, not one in a subscript) gives the range with `part` of `texts.rs`; without one the range is the whole receiver. `(1:)` and `(1:8)` of 8 bytes are the whole receiver.
- The text is the sender, cut or filled with spaces to the length of the receiver or its part; then only what lies in the bytes asked for. A gift with no byte there is none.
- The sender is a literal, a constant, `SPACES`, or each name which `held` gives for an item or an entry of a table.
- A whole unsigned integer gets its digits as today.

**Not all names are known** for the reasons of today: another statement, a CALL which gets the item, `LINKAGE`, `EXTERNAL` and `GLOBAL`, an item in it which is neither characters nor an unsigned integer, a table or an `OCCURS DEPENDING ON` in it, a REDEFINES through which it is set, a sender without a known text. And if one of these holds:

| Reason, behind the name of the receiver | When |
| --- | --- |
| `is given a value in a part whose place is not known here` | `part` gives nothing: a variable, an expression, a part over the end |
| `is given a value in a part` | the part is of an unsigned integer |
| `is given the value of J, and J has bytes without a value` | the start of the sender is unset in some bytes and not in all |
| `is given its own value through J` | the item is in a circle of MOVEs in which one has a part or goes to an item of another length. Through itself: `through itself` |
| `is given values in parts` | the table below says so |
| `is given a value only in a part` | the same, and there is no whole name |

**From the start and the gifts.** `W` are the texts which fill all bytes. `B` is `W`, and the start if no byte of it is unset. `P` are the others. The first line which fits counts:

| # | | Known | Names |
| --- | --- | --- | --- |
| 1 | `B` is not empty; each of `P` put into each of `B` gives one of `B`; and either no byte of the start is unset, or `P` is empty, or `P` leaves an unset byte unset | yes | `B` |
| 2 | `W` is not empty | no | `B` |
| 3 | all of `P` have the same range, and put into the start they leave no byte unset | yes | `B`, and the start with each of `P` |
| 4 | each of `P` has another range, no two have a byte in common, all their bytes are unset in the start, and together they leave none unset | yes | the start with all of `P` |
| 5 | else | no | `B` |

Before line 3 a `p` which changes nothing in the start goes, unless it has a byte in common with one which does.

- Why not more: with a whole text beside a part, two values without a VALUE to begin with, or parts of two places, the order of the statements decides which names there are. A name which the item holds at no time would fail a valid program (CALLS-1612, 1614, 1622, 1629, 1648).
- **Items moved to each other** are solved together. Those with the reason of a circle have, from the beginning and for good, their start and the literals which fill all of them. All others begin without a name and without a reason of the tables, and both are worked out again from the round before until nothing changes. An item is never left out because it was looked at before. If something still changes after 64 rounds, those items have the reason of a circle. More than 64 names for one item: the reason of today.
- An item to which nothing gives a name, and without a reason, has none, as today: no remark.
- With a reason the names are those which the item can have besides; they go into `candidates`.
- An entry of a table is asked by its own bytes; with a subscript which is not a number each entry by itself, with the reason of today.

What is told is the remark `CAL001` in its two forms of today, with these reasons.

## The letters of a name in an item

For Micro Focus with `CASE` the letters of the content count as those of a literal (HRLHLHPDF804, HRCDRHCDIR1R).

- `in_item` and `names_in_items` give each name with its letters; the capitals are made where `Call::to`, `Call::candidates` and `Addressed::names` are filled. These stay in capitals, each once: they are the keys of the linker, the graph and the index.
- **A name in a table goes through the same step, in every dialect.** It is left in its letters today, so that `"sub"` in a table finds nothing for Micro Focus, IBM and GnuCOBOL (CALLS-1632, 1654).
- `letters_in` gives a constant `X"737562"` with its letters, in place of `name_in`.
- `Call::wanted` and `Addressed::wanted` have **a pair for each spelling**: `"sub"` and `"SUB"` in one item are two pairs with the key `SUB`, unless `ProgramNames::referenced` (or `pointed`) makes them the same. `written` is the spelling, `readings` that of a literal in the same statement (`readings_of`). `wanted_by_items` and its test for names whose letters do not count go.
- For a command of CICS there is no pair: any letters.

**Every reader asks all pairs of a key.** `Asked` holds one `Option<&Wanted>`. `Asked::of(call, name)` gives one for each pair with that key, and one without letters if there is none. `Linker::named` no longer searches the pairs. The readers:

| Reader | With several pairs |
| --- | --- |
| `within`, `targets`, `follow`, the loop of `findings` | the targets of all pairs, each once; in `within` and `targets` one pair without a target makes them not all known |
| `of_routine` | only for one key with one pair |
| `is_there` in `can_leave`, `is_reached` | in `can_leave` each pair has to be there; in `is_reached` one is enough |
| `lacking`, `is_given` in `of_library` | a routine is told for a pair which no program has |
| the graph, `Scopes::reached` | the targets of all pairs; `ambiguous` only where one pair finds several |

- A contained program is found in any letters, before the pairs: once, not once for each (HRLHLHPDFX02).
- The words "it can name …" have the letters of the item only in a file of Micro Focus where they count (`referenced` of the name differs from that of its small letters). Else they are capitals as today, also for GnuCOBOL and for IBM with `PGMNAME(LONGMIXED)`, whose letters nothing else here knows (CALLS-1655). The same text is in check, lint, JSON and the graph.
- Between two files which are both not of Micro Focus the letters are not looked at (CALLS-1426, GRF-119).

**Summaries of the graph:** `wanted` of a `CALL` has under a key an object as today, or a list of them for several pairs. `FORMAT` goes up by one: an older base has `null` there, which would join in any letters, so `--base` refuses it as in GRF-124.

## Known limits

- **The order of the statements is not looked at.** `MOVE "SUBA" TO J. MOVE J TO I. MOVE "SUBB" TO J`: `I` is taken to have SUBB too, which it never has (CALLS-1623). Not yet, as it needs the way of `texts.rs` for every item.
- A name built from two items which both get values by MOVE, a prefix and a suffix, is not known: the graph has no `CALLS` for it (CALLS-1648).

- The index, `find`, `export` and the language server know a name in capitals: not yet, as `ProgramEntry` and `CallEntry` have no letters. `find` takes any letters in its argument.
- `SCP003` and `SCP004` compare in capitals: not yet, as they ask `Call::to` and not the linker.
- A statement other than MOVE makes the names not all known, as today.
