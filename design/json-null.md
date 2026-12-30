# JSON null and tables without a name

`INDICATING`, `IGNORING` and `CONVERTING ... NULL` of `JSON GENERATE` and `JSON PARSE` for Micro Focus, and `(ALL)` as the last subscript of their group. Cases: [cases/json-null.tsv](cases/json-null.tsv).

## Purpose and limits

- The phrases came with level 24 (Visual COBOL 11.0, cr3SCeRhPDPy3KgIJ8~e8Q), as emulation of IBM Enterprise COBOL 6.4. Where the pages of Micro Focus have no example, those of IBM are named in the case.
- `SUPPRESS` of everything in the group of `JSON GENERATE` is here too, as its text is `null` at one release.
- Left to others: the messages of `WITH DETAIL` (the point UXJ030), a table without occurrences ([json-after-odo.md](json-after-odo.md)), items of other classes than the statements take.
- IBM has the same phrases from 6.4 on, and the same code executes them. What differs is in the rows JNU-069 to JNU-075.

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `crates/cobaltite-ir/src/markup.rs`: `phrases_for`, `indicating`, `converting`, `root`, `element`, `check_indicators`, `indicating_by_policy` | The rules of the phrases, checked before the run; the indicators and constants of each item; `(ALL)` as a whole table | run, compiled, Java |
| `crates/cobaltite-description/src/markup.rs`: `one`, `object`, `all`, `not_found`, `indicate` | Writes `null`; sets indicators and items | run, compiled |
| `crates/cobaltite-java/src/CobolMarkup.java` | The same for Java | Java |
| `crates/cobaltite-ir/src/undefined.rs`: `untold`; `crates/cobaltite-runtime/src/undefined.rs`: `mark_untold` | JSON-STATUS whose value no page tells: a mark on its bytes, which each use finds. Java has `CobolMarkup.told` for it | run, compiled |
| `crates/cobaltite-semantics/src/uses.rs` | What the phrases read and set | check, graph |

## Decisions

- **Each phrase holds for itself.** Two phrases for one item which do not contradict each other are both carried out: `null` if one of them says so, and both indicators are set. An element has a list of each.
- **The order at a null of `JSON PARSE`** is: the constant of `CONVERTING`, the indicators of the items in it (no null), and last its own indicator, which can be in it.
- **A name which is missing is "not found".** Both vendors know two cases, a null which was found and one which was not, so the indicator says "no null" without a point. For the occurrences which a short array does not have it is a point, as IBM says that their items "are not assigned".
- **The indicator of `JSON PARSE` can be outside the group.** Its rule asks only identifier-9 to be below identifier-2, and that of `JSON GENERATE` asks both (rO5PKRtYxXpyRfrc_2cbqw, c5hUvFM3~REdTprn24lLIg, VC 11.0 en).
- **A `REDEFINES` can be the indicator**: it is below the group, and the indicator is not written in any case.
- **A point is raised only where its answer shows.** `JSON-STATUS` after a null which was indicated is not told: the program ends where it reads the register. A program which does not read it runs, as the example of the page does. Where a contained program reads it, or `WITH DETAIL` has to tell of it, the statement itself ends the run.

- **What `SUPPRESS` leaves of the outermost group is a rule by release, `run.json-all-suppressed`**: `null` at 3.0, an empty object from 4.0 on (GUID-EA039140 of 3.0 and 4.0; JNU-088 to JNU-107). The lowering puts it into the statement as `all_suppressed_is_null`, so run, compiled programs and Java take it from the same place; `json_text` and `jsonText` are the only ones to read it. The releases before 3.0 have no such statement and get the value of 3.0. Only the outermost group is asked: a group below it is left out by `shown` before. Rules which do not have it, as a rule file of a user from before, refuse `JSON GENERATE` with `SUPPRESS` before the run, and nothing else. An elementary identifier-2 cannot come there, as the lowering refuses its `SUPPRESS`.

## Refusals

| What | Where | Code (MF, IBM) |
| --- | --- | --- |
| `JSON-STATUS` after a null with `INDICATING` | where the program reads it; at the null for `WITH DETAIL` or another program | UXJ032, UXJ033; `unguaranteed`: 32, in a table 64 |
| An array shorter than its table, with `INDICATING` | at the statement, when the program runs | UXJ034, UXJ035; `unguaranteed`: the value for "no null" |
| `JSON PARSE`: one indicator for two items, `SUPPRESS` with `INDICATING`, two constants for one item | before the run | UXJ036, UXJ037, at every level |
| `(ALL)` without `NAME ... OMITTED` | before the run | UXJ038, at every level |
| `NAME` or `SUPPRESS` of the indicator | before the run | UXJ039, UXJ040; `unguaranteed`: no effect |
| The name of the indicator in the text | at the statement, when the program runs | UXJ041, UXJ042; `unguaranteed`: a name without an item |
| What the syntax rules forbid | before the run | none |
