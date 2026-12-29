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

Or run the program as it is with `--unspecified URR060=unguaranteed`, as for [other statements](occurs-count.md). The smaller number then counts, with a warning, and the program shows the same text. No manual guarantees that the compiler does the same. A number below 0 or above the upper one still ends the run, and so does 0 for `XML GENERATE` (`UXJ002`), as no manual tells what it writes for an empty table.

## A receiver in the unused room of the table

A program also stops when the receiver, the item of `COUNT` or the text of `JSON PARSE` lies, by a `REDEFINES`, in the storage of occurrences which the table does not have now. This concerns `MF` without `ODOSLIDE`, and tables with any lower number, where an item follows the table in the record: the group then always has all of its occurrences (HRLHLHPDF40F), so the receiver overlaps it, which the statement forbids (c5hUvFM3~REdTprn24lLIg). It does not matter whether that item is in the group or behind it. Only where the record ends with the table does the group end with its last occurrence, and the storage behind can be used.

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
| now | the run ends with `D overlaps another item of the same statement` |
| older versions | refused before the run, as every group with items after such a table without `ODOSLIDE` |

What to do: use an item outside the group, such as `01 d pic x(40).`, as the receiver. The program then shows `{"g":{"t":["v"],"k":"k"}}`.

In the next program the item is behind the group, and older versions ran it:

```cobol
       identification division.
       program-id. behind.
       data division.
       working-storage section.
       01 n          pic 9 value 1.
       01 rec.
          03 g.
             05 t    pic x(40) occurs 1 to 3 depending on n.
          03 k       pic x value "k".
       01 r redefines rec.
          05         pic x(80).
          05 d       pic x(40).
       procedure division.
           move "v" to t(1)
           json generate d from g
           display function trim(d)
           stop run.
```

| Version | Result |
| --- | --- |
| now | the run ends with the same message |
| older versions | `{"g":{"t":["v"]}}` |

The remedy is the same, and the program then shows `{"g":{"t":["v"]}}` again.
