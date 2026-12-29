# When a subscript is outside its table, for Micro Focus

What to know when a run ends with `a subscript of … is …, and has to be from 1 to …`, or when a program which ended so with an older version of Cobaltite goes on now.

Related: [a table with `OCCURS DEPENDING ON`](occurs-count.md) · [directives](directives.md) · [all docs](../README.md)

**For Micro Focus, only a subscript which leaves the whole table ends the run, and with `NOBOUND` not even that one.** Older versions of Cobaltite checked each subscript by itself, whatever the directives said. The other dialects still do.

## Who is affected

Dialect: `MF` only, with `run` and `compile`. `java` still ends the run at each such subscript, with a message of Java (`Index … out of bounds …`): not yet. It does leave out the digits which `BOUNDOPT` ignores with `NOBOUND`.

| In the program | Older versions | Now |
| --- | --- | --- |
| `B(1 I)` with 4 in `I`, and 3 occurrences in each of 2 | the run ended | it is `B(2 1)`: the place is within the table |
| a place outside the table, with `BOUND`, the default | the run ended | as before |
| the same with `NOBOUND` and `NOBOUNDOPT` | the run ended | what is there in the same record, or in the storage which is passed as a parameter; the run ends beyond that |
| the same with `NOBOUND` alone | the run ended | only the last digits of a `USAGE DISPLAY` subscript count, as many as the number of occurrences has: 102 is 2 in a table of 50. The run ends if it is still outside |

- `CHECK` and `SSRANGE` set `BOUND`. `NOCHECK` sets `NOBOUND`, and so does a `DIALECT` of the mainframe, as `DIALECT"ENTCOBOL"`. Write `BOUND` after it to have the check.
- A subscript which is a literal, as in `B(1 4)` or `E(5)`, is refused before the run if it is outside its own range, with every setting.
- With `NOBOUND` and `NOBOUNDOPT` the graph marks such a statement with `unknown: ["subscript"]`, and `check` and `lint` do not tell which items of that record are never used.
- A table with `ODOSLIDE` whose occurrences change their length is checked by each subscript, as before.
- A receiving item changes what is there. With `NOBOUND` that can be another item of the record.

The manual: `BOUND` (HRCDRHCDIR1H), `BOUNDOPT` (HRCDRHCDIR1I), `CHECK` (HRCDRHCDIR8E) and `SSRANGE` (HRCDRHCDIR6Q). It does not say what is behind a record, so the run ends there.

## Example

```cobol
      $SET NOBOUND NOBOUNDOPT
       identification division.
       program-id. bounds.
       data division.
       working-storage section.
       01 g.
          03 e        pic x occurs 3.
          03 behind   pic x(3) value "XYZ".
       01 i           pic 99 value 5.
       procedure division.
           display e(i)
           goback.
```

- It displays `Y`, the second character of `behind`.
- Without the line of `$SET` the run ends: `a subscript of E is 5, and has to be from 1 to 3`.
- With `NOBOUND` alone it ends too: `a subscript of E is 5, and has to be from 1 to 3: with NOBOUND, what is behind a table is read only with NOBOUNDOPT too (HRCDRHCDIR1I)`.

A table in a table, with `BOUND`:

```cobol
       identification division.
       program-id. nested.
       data division.
       working-storage section.
       01 t.
          03 a          occurs 2.
             05 b       pic 9 occurs 3.
       01 i             pic 9 value 4.
       procedure division.
           move "123456" to t.
           display b(1 i).
           goback.
```

- It displays `4`, which is `b(2 1)`.
- With `b(2 i)` the run ends: `a subscript of B is 4, and has to be from 1 to 3`.

## What to do

- If a subscript has to stay in its own range, check it in the program: `if i > 3 …`. No directive does so for a table in another one.
- If the program relies on what is behind a table, set both `NOBOUND` and `NOBOUNDOPT`.
