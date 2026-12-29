# JSON and XML of items after an OCCURS DEPENDING ON

`JSON GENERATE`, `JSON PARSE` and `XML GENERATE` of a group for Micro Focus which has items behind a table with `OCCURS DEPENDING ON`. Cases: [cases/json-after-odo.tsv](cases/json-after-odo.tsv).

## Purpose and limits

- Where such items are is a rule of the dialect: with `NOODOSLIDE`, the default of Micro Focus, always behind the room for all occurrences; with `ODOSLIDE`, and for IBM, directly behind the occurrences which there are.
- Left to others: the whole group in `DISPLAY`, `MOVE` and the other statements, which has all occurrences with `NOODOSLIDE` where something follows the table in the record ([tables-sort.tsv](cases/tables-sort.tsv), TABLE-047 and TABLE-339).

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `crates/cobaltite-ir/src/lower.rs`: `place_by_items`, `placed`, `slides`, `after_table` | Place and length of an item. `place_by_items` is for the statements which use the items of a group one by one; `slides` gives the length of the group for all other statements | run, compiled, Java |
| `crates/cobaltite-ir/src/markup.rs`: `shape`, `element`, `place_of_element`, `encoding_of_json` | The tree of items with a `Place` for each, groups included; the range of each table; the encoding which the policy accepts for `JSON PARSE` | run, compiled, Java |
| `crates/cobaltite-description/src/markup.rs`: `found`, `encoded` | Writes and reads the text; takes the range of the outermost item only to find overlaps | run, compiled |
| `crates/cobaltite-java/src/markup.rs`, `CobolMarkup.java` | The same for Java | Java |
| `crates/cobaltite-runtime/src/statements.rs`: `occurrences_of_table` | The range of a count, and URR060 below it | run, compiled |

## Data and states

- The statements read the count of each table when they come to it. Nothing is kept between two statements.
- A `Table` has `min` and `max`: for Micro Focus integer-1 and integer-2 of `OCCURS`, where integer-1 of 1 counts as 0; for IBM `min` is 0. `is_point`: whether a count below `min` is the point URR060.

## Steps

1. Before the run each item gets its place. With `NOODOSLIDE` a group with something after such a table gets all of its room, the most occurrences of each table.
2. At the statement that room is compared with the receiver and the item of `COUNT`, or with the text, to find overlaps.
3. `GENERATE` checks each count when it comes to the table, and makes the whole text before it writes the first byte. `PARSE` checks the count when the text has the table, and items which came before it in the text have their values then.

## Decisions

- **The group has all occurrences with `NOODOSLIDE` where something follows the table in the record, in every statement** (DAT-362, TABLE-398 to 400). HRLHLHPDF40F says of `NOODOSLIDE` that all group items with the table are "considered as always having the maximum number of occurrences, irrespective of the value of data-name-1", and that "the position of the data items following the table is not changed". This rule is for the directive and goes before the general one, that a sending group has only the occurrences which there are. JSON and XML use the items one by one, so they write only the occurrences which there are.
- **`XML GENERATE` too**: it takes the same tree.
- **`[]` in JSON for a table without occurrences**: general rule 8 of c5hUvFM3~REdTprn24lLIg, and the output of the tutorial (cpb1742952288102). XML stays the point UXJ002, as no page tells it. Appendix B of JSON GENERATE (GUID-6466D4E3, VC 11.0 ja) speaks against it: items of a table without occurrences are not converted, and a group with nothing but such tables is `null`. It does not decide: the tutorial shows exactly such a group as `"children":{"child":[]}`, and the rule of the statement itself names the table.
- **The count has to be in the range of `OCCURS`** (general rule 4b of HRLHLHPDF40F), and can be 0 for `1 TO`, as the tutorial has it. Below the range it is the point URR060, as in every other statement: a setting which lets `MOVE` of the group run lets `JSON GENERATE` run too. The least number is that of the rule `run.occurs-count`. For IBM these statements look only at the length of the group.
- **The room for occurrences which a table does not have** is a part of the group with `NOODOSLIDE` where something follows the table: the group always has the maximum number of occurrences then (HRLHLHPDF40F). An item in it overlaps the group, with the same message as one which overlaps an item. In a record which ends with the table, and with `ODOSLIDE`, the group ends with its last occurrence ([search](../docs/evidence/micro-focus.md#mf-json-unused-occurrences)).
- **Characters other than ASCII in `JSON PARSE`** are the point UXJ029. `unguaranteed` takes the encoding of the source, as literals have it, so that a comparison with a literal is true.

## Refusals

| What | Where | Code |
| --- | --- | --- |
| The item with the count in what `JSON PARSE` changes (rO5PKRtYxXpyRfrc_2cbqw) | before the run | none |
| A table with `DEPENDING ON` in another table without `ODOSLIDE` (GUID-C0AA0079) | before the run | none |
| An item with the count which is itself behind such a table, both in the group (HRLHLHPDF40F, general rule 3) | before the run | none |
| A count from 0 to below integer-1, for the length of the group or a table which these statements use | at the statement | URR060 |
| Another count out of its range | at the statement | none |
| A receiver, an item of `COUNT` or a text in the room of the group, that for occurrences which the table does not have included | at the statement | none |
| A character without a code in the encoding of the source, with UXJ029 at `unguaranteed`; in Java every character other than ASCII if the source is not in UTF-8 | at the statement | none |
| A table without occurrences in `XML GENERATE` | at the statement | UXJ002 |
| Characters other than ASCII for an alphanumeric item in `JSON PARSE` | at the statement | UXJ029 |

## Known limits

- `JSON PARSE` looks at the count of a table only when the text has the table. A count out of its range is not found otherwise. `GENERATE` always looks at it, also of a table with `SUPPRESS`, as the receiver needs room for what there would be without the phrase.
- The warning of UXJ029 at `unguaranteed` comes for each `JSON PARSE`, also for a text of ASCII, as it is given before the run.
- An item with the count behind such a table in another record is taken, by these statements as by all others, though HRLHLHPDF40F forbids it.
- Java does not have items after such a table where they move, with `ODOSLIDE` and for IBM, and has the characters of UXJ029 only in UTF-8.
- A count out of its range for a table at the end of the group is found with the length of the group, whose message names the group and not the table.
- `OCCURS … UNBOUNDED` cannot be in `JSON PARSE`; `GENERATE` takes it (`cases/tables-sort.tsv`, TABLE-517 to 519). Not executed: a statement for XML and JSON with `CHARSET"EBCDIC"`, whatever the level of UXJ029.
- The graph has the item with the count as read by the `OCCURS` entry, not by the statements.
