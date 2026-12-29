# When a table in JSON or XML has too few occurrences

What to know when a Micro Focus program stops at `JSON GENERATE`, `JSON PARSE` or `XML GENERATE` with a message on the number of occurrences.

Related: [JSON of Micro Focus](../dialects/compatibility/execution.md#json-of-micro-focus) · [all docs](../README.md)

**The item after `DEPENDING ON` has to be from the lower to the upper number of `OCCURS` when one of these statements uses the table, and for `JSON GENERATE` also when `SUPPRESS` leaves the table out.** Older versions of Cobaltite took any number from 0 to the upper one there. The manual asks for the range (HRLHLHPDF40F, general rule 4b).

## Who is affected

- Only the dialect `MF`, and only tables with a lower number of 2 or more, such as `OCCURS 2 TO 5`.
- Programs which ran before: the table is the last item of the group, or the directive `ODOSLIDE` is on and other items follow it. Without `ODOSLIDE`, a group with items after the table was refused at any number.
- A number above the upper one ends the run as before. For a table at the end of the group the message then names the group: `the number of occurrences in G is 6, and has to be from 2 to 5`.
- `1 TO` and `0 TO` take 0 occurrences too: `JSON GENERATE` writes `[]`, as in the tutorial of Micro Focus.

## Example

```cobol
       identification division.
       program-id. counts.
       data division.
       working-storage section.
       01 n       pic 9 value 1.
       01 g.
          05 t    pic x occurs 2 to 5 depending on n value "v".
       01 d       pic x(40).
       procedure division.
           json generate d from g
           display function trim(d)
           stop run.
```

| Version | Result |
| --- | --- |
| now | the run ends with `the number of occurrences in G is 1, and has to be from 2 to 5` (`URR060`) |
| older versions | `{"g":{"t":["v"]}}` |

## What to do

Write the lowest number which the item really has: `occurs 1 to 5`. The program then shows `{"g":{"t":["v"]}}`. The storage stays the same, as it always has the upper number.

`--unspecified URR060=unguaranteed`, which lets [other statements](occurs-count.md) use the smaller number, does not help here: the run then ends with `the number of occurrences of t is 1, and has to be from 2 to 5`.

## A receiver in the unused room of the table

A program also stops when the receiver, the item of `COUNT` or the text of `JSON PARSE` lies, by a `REDEFINES`, in the storage of occurrences which the table does not have now. This concerns `MF` alone, and tables with any lower number. No page tells whether that storage is a part of the group, so no level of `--unspecified` accepts it (`UXJ031`).

```cobol
       identification division.
       program-id. unused.
       data division.
       working-storage section.
       01 n       pic 9 value 1.
       01 g.
          05 t    pic x(40) occurs 1 to 3 depending on n.
          05 k    pic x value "k".
       01 r redefines g.
          05      pic x(80).
          05 d    pic x(40).
       procedure division.
           move "v" to t(1)
           json generate d from g
           display function trim(d)
           stop run.
```

| Version | Result |
| --- | --- |
| now | the run ends with `not supported: D in the room of G for occurrences which its table does not have now` and the code `UXJ031` |
| older versions | refused before the run, as every group with items after such a table without `ODOSLIDE` |

What to do: use an item outside the group, such as `01 d pic x(40).`, as the receiver. The program then shows `{"g":{"t":["v"],"k":"k"}}`.
