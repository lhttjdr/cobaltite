# The programs which an item can name

Cases: [cases/calls.tsv](cases/calls.tsv), CALLS-1600 to CALLS-1645, and [cases/graph-and-dataflow.tsv](cases/graph-and-dataflow.tsv), GRF-137 to GRF-141. Which program a name finds: [mf-names-of-programs.md](mf-names-of-programs.md), [calls.md](calls.md).

## Purpose and limits

`check`, lint, the data flow, the graph and the index ask which programs `CALL I`, `CANCEL I`, `SET … TO ENTRY I`, `ADDRESS OF PROGRAM I` and the commands of CICS can name, in every dialect. The run does not ask: it reads the item.

- An item has names which are **known** (all of them), or **not all known**: then some it can have are told with the reason, or only the reason. Known names decide findings with status 1 and edges `CALLS`, so a name which the item never has must not be among them.
- The order of the statements is not looked at: a value which is given anywhere counts everywhere. `texts.rs` follows the order for the text of an SQL statement; it is not used here, as every result of `CALL` would change with it.

## Parts

| Part | Where |
| --- | --- |
| The values of an item | `item_values`, `leaf_values`, `table_values`, `leaves_of` in `crates/cobaltite-semantics/src/calls.rs` |
| The names from them | `names_in_items` and `in_item` for `CALL`, `addressed` for the two others, there |
| The place of a part | `part` in `crates/cobaltite-semantics/src/texts.rs`: start and length as numbers, `None` for others and for a part which leaves the item |
| Who takes them | `uses.rs` puts them into `Call::to`, `candidates`, `unknown` and `wanted`; `Linker` in `calls.rs`; `crates/cobaltite-graph/src/calls.rs`; `crates/cobaltite-lint/src/rules/scope.rs`; `crates/cobaltite-backend/src/index.rs` |

## A MOVE to a part of the item

"The content of the data item" is the name (HRLHLHPDF804), so after `MOVE "B" TO I (4:1)` it is what `I` had with a `B` in byte 4, and never `B`.

`leaf_values` finds the receiver of a use as `texts.rs` does: the `identifier` of the MOVE in which the name of the use stands (`is_within`), and its own part (`own_part`, not one in a subscript). The first line which fits counts:

| # | The receiver `at` (the item, or a group around it) | What it does |
| --- | --- | --- |
| 1 | has no part, or its part has all bytes of `at`: `(1:)`, `(1:8)` of 8 | a **whole value**, as without a part |
| 2 | `part` gives nothing: a variable, an expression, a part over the end | reason: `{at} is given a value in a part whose place is not known here` |
| 3 | the part and the item have no byte in common | nothing |
| 4 | the item is an unsigned integer (`Kind::Digits`) | reason: `{at} is given a value in a part` |
| 5 | else | a **part value**: the text cut or filled with spaces to the length of the part, then the bytes of it which are in the item, with their place there |

The text is that of the sender as for a whole value: a literal, a constant, `SPACES` for the length of the part, each value of an item. A sender without a known text gives its reason of today, before line 2.

After all uses, with the whole values `W` and the part values `P`, each once:

| # | | Known | Names |
| --- | --- | --- | --- |
| 1 | each `p` of `P` put into each `w` of `W` gives a value of `W`, and `W` is not empty | yes | `W` |
| 2 | one `w` and one `p` | yes | `w`, and `w` with `p` |
| 3 | `W` is empty | no | none; reason: `{item} is given a value only in a part` |
| 4 | else | no | `W`; reason: `{item} is given values in parts` |

- Line 4: with two whole values or two parts the order tells which combinations there are, and it is not looked at. A combination which the program never makes would be a false certain name.
- A reason from another use stays: then the names are told as those which it can have.
- Items of a group are combined as today. A MOVE to a whole group of several items can give a certain name which the item never has: CALLS-1622, not yet.

What is told is the remark `CAL001` in its two forms of today, with these reasons.

## The letters of a name in an item

For Micro Focus with `CASE` the letters of the content count as those of a literal (HRLHLHPDF804, HRCDRHCDIR1R).

- `in_item` and `names_in_items` give each name with its letters; the capitals are made where `Call::to`, `Call::candidates` and `Addressed::names` are filled. These stay in capitals, each once: they are the keys of the linker, the graph and the index.
- **A name in a table goes through the same step.** It is left in its letters today, so that `"sub"` in a table finds nothing in any dialect (CALLS-1632).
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
- The words "it can name …" have the letters of the item where they count (`referenced` of the name differs from that of its small letters), else capitals as today. The same text is in check, lint, JSON and the graph.
- Between two files which are both not of Micro Focus the letters are not looked at (CALLS-1426, GRF-119).

**Summaries of the graph:** `wanted` of a `CALL` has under a key an object as today, or a list of them for several pairs. `FORMAT` goes up by one: an older base has `null` there, which would join in any letters, so `--base` refuses it as in GRF-124.

## Known limits

- The index, `find`, `export` and the language server know a name in capitals: not yet, as `ProgramEntry` and `CallEntry` have no letters. `find` takes any letters in its argument.
- `SCP003` and `SCP004` compare in capitals: not yet, as they ask `Call::to` and not the linker.
- A statement other than MOVE makes the names not all known, as today.
