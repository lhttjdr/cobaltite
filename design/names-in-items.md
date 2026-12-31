# The programs which an item can name

Cases: [cases/calls.tsv](cases/calls.tsv), CALLS-1600 to CALLS-1655, CALLS-1764 and CALLS-1765, and [cases/graph-and-dataflow.tsv](cases/graph-and-dataflow.tsv), GRF-137 to GRF-141. Which program a name finds: [mf-names-of-programs.md](mf-names-of-programs.md), [calls.md](calls.md).

## Purpose and limits

`check`, lint, the data flow, the graph and the index ask which programs `CALL I`, `CANCEL I`, `SET … TO ENTRY I`, `ADDRESS OF PROGRAM I` and the commands of CICS can name, in every dialect. The run does not ask: it reads the item.

- An item has names which are **known** (all of them), or **not all known**: then some it can have are told with the reason, or only the reason. Known names decide findings with status 1 and edges `CALLS`, so a name which the item never has must not be among them.
- The order of the statements is not looked at: a value which is given anywhere counts everywhere. `texts.rs` follows the order for the text of an SQL statement; it is not used here, as every result of `CALL` would change with it.

## Parts

| Part | Where |
| --- | --- |
| What an item can hold | `Held` in `crates/cobaltite-semantics/src/calls.rs`: `item` for an item, `entry` for an entry of a table; the table below is `names_from`, there |
| The names from them | `names_in_items` and `in_item` for `CALL`, `addressed` for the two others, there |
| The place of a part | `part` in `crates/cobaltite-semantics/src/texts.rs`: start and length as numbers, `None` for others and for a part which leaves the item |
| Who takes them | `uses.rs` puts them into `Call::to`, `candidates`, `unknown` and `wanted`; `Linker` in `calls.rs`; `crates/cobaltite-graph/src/calls.rs`; `crates/cobaltite-lint/src/rules/scope.rs`; `crates/cobaltite-backend/src/index.rs` |

## What an item can hold

`Held` answers it for the bytes of an item: an item, a group, or the part of a storage which an entry of a table has. An answer is names, each as wide as the bytes, and a reason if they are not all known. A name is never built from the values of each elementary item on its own: `MOVE "XYZB" TO G` gives `XYZB` and not `SUBB`.

**The start.** The bytes by the VALUE clauses: of the item, of the items in it, of a group around it, and of what it redefines, if that is one place with characters or digits. They are put there in the order of the data description, so that a VALUE of the item itself goes before that of what it redefines (CALLS-1646). A byte without one is *unset*. Space is not assumed.

**The gifts.** Each MOVE to the item, to one in it or to a group around it is a text for a range of the bytes:

- The receiver of a use is the `identifier` of the MOVE in which its name stands (`is_within`, as in `texts.rs`). Its own part (`own_part`, not one in a subscript) gives the range with `part` of `texts.rs`; without one the range is the whole receiver. `(1:)` and `(1:8)` of 8 bytes are the whole receiver.
- The text is the sender, cut or filled with spaces to the length of the receiver or its part; then only what lies in the bytes asked for. A gift with no byte there is none.
- The sender is a literal, a constant, `SPACES`, or each name which `held` gives for an item or an entry of a table.
- A whole unsigned integer gets the digits of the text from the right, with zeros before them.

**What is no gift.** Only a MOVE which names its receiver is one, and only where the bytes belong to the receiver itself. Each other write to the storage of the bytes is a reason, with the words of a whole item: MOVE CORRESPONDING, an item with REDEFINES or RENAMES over the bytes, also one inside the group which is asked for, a receiver with a subscript, a CALL or an address, any other statement (CALLS-1653).

**Not all names are known** for these reasons: another statement, a CALL which gets the item, `LINKAGE`, `EXTERNAL` and `GLOBAL`, an item in it which is neither characters nor an unsigned integer, a table or an `OCCURS DEPENDING ON` in it, a REDEFINES through which it is set, a sender without a known text. And if one of these holds:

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
- **Items moved to each other** are solved together, after all that they get from others. Those with the reason of a circle have, from the beginning and for good, their start and the literals which fill all of them. All others begin without a name and without a reason of the tables, and both are worked out again from the round before until nothing changes. An item is never left out because it was looked at before. If something still changes after 64 rounds, those items have the reason of a circle. More than 64 names for one item: none is told, with that as the reason, which stays while the others are worked out.
- An item to which nothing gives a name, and without a reason, has none: no remark.
- With a reason the names are those which the item can have besides; they go into `candidates`.
- An entry of a table is asked by its own bytes; with a subscript which is not a number each entry by itself, with the reason that the subscript is not a literal. Bytes of an entry behind the end of the item which the table redefines have no value.

What is told is the remark `CAL001` in its two forms, with these reasons.

## The letters of a name in an item

For Micro Focus with `CASE` the letters of the content count as those of a literal (HRLHLHPDF804, HRCDRHCDIR1R).

- `in_item` and `names_in_items` give each name with its letters; the capitals are made where `Call::to`, `Call::candidates` and `Addressed::names` are filled. These stay in capitals, each once: they are the keys of the linker, the graph and the index.
- **A name in a table goes through the same step, in every dialect.** So `"sub"` in a table finds SUB with NOCASE, for IBM and for GnuCOBOL (CALLS-1632, 1654).
- `letters_in` gives a constant `X"737562"` with its letters.
- `Call::wanted` and `Addressed::wanted` have **a pair for each spelling**: `"sub"` and `"SUB"` in one item are two pairs with the key `SUB`, unless `ProgramNames::referenced` (or `pointed`) makes them the same. `written` is the spelling, `readings` that of a literal in the same statement (`readings_of`). For a file of another dialect than Micro Focus two spellings stay two pairs, as an ENTRY of Micro Focus is found by what is written.
- For a command of CICS there is no pair: any letters.

**Every reader asks all pairs of a key.** `Asked` holds one `Option<&Wanted>`. `Asked::of(call, name)` gives one for each pair with that key, and one without letters if there is none. The readers:

| Reader | With several pairs |
| --- | --- |
| `within`, `targets`, `follow`, the loop of `findings` | the targets of all pairs, each once; in `within` and `targets` one pair without a target makes them not all known |
| `of_routine` | only for one key with one pair |
| `is_there` in `can_leave`, `is_reached` | in `can_leave` each pair has to be there; in `is_reached` one is enough |
| `lacking`, `is_given` in `of_library` | a routine is told for a pair which no program has |
| the graph, `Scopes::reached` | the targets of all pairs; `ambiguous` only where one pair finds several |

- A contained program is found in any letters, before the pairs: once, not once for each (HRLHLHPDFX02).
- The words "it can name …" have the letters of the item only in a file of Micro Focus where they count (`referenced` of its capitals differs from that of its small letters). Else they are capitals, also for GnuCOBOL and for IBM with `PGMNAME(LONGMIXED)`, whose letters nothing else here knows (CALLS-1655). The same text is in check, lint, JSON and the graph.
- Between two files which are both not of Micro Focus the letters are not looked at (CALLS-1426, GRF-119).

**Summaries of the graph:** `wanted` of a `CALL` has under a key an object, or a list of them for several pairs. `FORMAT` is 29: an older base has `null` there, which would join in any letters, so `--base` refuses it as in GRF-124.

## Known limits

- **An item which redefines a table with VALUEs, or an item of another kind, as COMP:** its bytes count as unset, so the name which it has at the start is not told: not yet, as only one place with characters is read (CALLS-1765).
- **GnuCOBOL: a name in a table, "subb", beside PROGRAM-ID "SUBB"** is compared, though the run calls no program: not yet (CALLS-1764), as for an item (CALLS-1643) and a literal (CALLS-1426), whose letters are not looked at between two files which are not of Micro Focus.
- **The order of the statements is not looked at.** `MOVE "SUBA" TO J. MOVE J TO I. MOVE "SUBB" TO J`: `I` is taken to have SUBB too, which it never has (CALLS-1623). Not yet, as it needs the way of `texts.rs` for every item.
- A name built from two items which both get values by MOVE, a prefix and a suffix, is not known: the graph has no `CALLS` for it (CALLS-1648).

- The index, `find`, `export` and the language server know a name in capitals: not yet, as `ProgramEntry` and `CallEntry` have no letters. `find` takes any letters in its argument.
- `SCP003` and `SCP004` compare in capitals: not yet, as they ask `Call::to` and not the linker.
- A statement other than MOVE makes the names not all known.
