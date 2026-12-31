# When a subscript is outside its table, for Micro Focus

What to know when a run ends with `a subscript of … is …, and has to be from 1 to …`, or when a program which ended so with an older version of Cobaltite goes on now.

Related: [a table with `OCCURS DEPENDING ON`](occurs-count.md) · [directives](directives.md) · [all docs](../README.md)

**For Micro Focus, only a subscript which leaves the whole table ends the run, and with `NOBOUND` not even that one.** Older versions of Cobaltite checked each subscript by itself, whatever the directives said. The other dialects still do.

## Who is affected

Dialect: `MF` only, with `run` and `compile`. `java` does the same with `NOBOUND` and `NOBOUNDOPT`, and leaves out the digits which `BOUNDOPT` ignores with `NOBOUND`. With `BOUND` it does the same where the record is kept as characters (below); where the table is a Java array, it still ends the run at each subscript outside its own range, with the same message: not yet.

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
- At the item after `RETURNING` of a `CALL` or `INVOKE` the same holds as elsewhere. Where the run ends at its subscript, it ends before the `CALL`: the program is not executed.
- Java ends the run at a subscript outside its own range which stands beside `ALL` in a function, as in `FUNCTION SUM(B(I ALL))`: not yet.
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

A record which is a table itself, and an elementary item with `OCCURS 1` in the `LINKAGE SECTION`, with `NOBOUND` and `NOBOUNDOPT`:

```cobol
      $SET NOBOUND NOBOUNDOPT
       identification division.
       program-id. storage.
       data division.
       working-storage section.
       01 r             occurs 2.
          03 c          pic x occurs 3.
       01 g             pic x(4) value "WXYZ".
       01 i             pic 9 value 5.
       procedure division.
           move "ABC" to r(1).
           move "DEF" to r(2).
           display c(1 i).
           call "given" using g i.
           goback.
       end program storage.
       identification division.
       program-id. given.
       data division.
       linkage section.
       01 e             pic x occurs 1.
       01 i             pic 9.
       procedure division using e i.
           subtract 2 from i.
           display e(i).
           goback.
       end program given.
```

- It displays `E`, the second character of `r(2)`, and then `Y`, the third of the 4 bytes which `g` passes.
- Without the line `subtract 2 from i.` the run ends after `E`: `E goes up to byte 5, but the program was called with something of 4 bytes`.

## NOBOUND before SSRANGE

**`SSRANGE` after `NOBOUND` turns the check of subscripts on again, in every version.** To leave it off, write `NOBOUND` after `SSRANGE`.

```cobol
      $SET NOBOUND NOBOUNDOPT SSRANGE"1"
       identification division.
       program-id. ordered.
       data division.
       working-storage section.
       01 g.
          03 e        pic x occurs 3.
          03 behind   pic x(3) value "XYZ".
       01 i           pic 9 value 5.
       procedure division.
           display e(i)
           goback.
```

- The run ends: `a subscript of E is 5, and has to be from 1 to 3`.
- With `$SET SSRANGE"1" NOBOUND NOBOUNDOPT` as the first line it displays `Y`.
- The page of `SSRANGE` says that it sets `BOUND` immediately, in 6.0 as in the other versions (HRCDRHCDIR6Q).
- What is set immediately can be reset by a later directive (HRCDRHCDIR0X), so Cobaltite takes `NOBOUND` after `SSRANGE` in every version. A release note of 7.0 (00491644) implies that the product did not always do so before 7.0.
- A user [reports](https://community.rocketsoftware.com/rocket-visual-cobol-28/nobound-and-ssrange-setting-in-cobol-version-7-0-21240) that a program with `NOBOUND` before `SSRANGE` goes on in Visual COBOL 6.0 and ends with error 153 in 7.0. Cobaltite follows the page, so such a program ends with `MF:VC-6.0` too: write `NOBOUND` after `SSRANGE`. [What was searched](../evidence/README.md#mf-nobound-before-ssrange).

## In translated Java

**Java from an earlier version can go on with a wrong element, without a message, in every dialect. Java now ends the run there, as `cobaltite run` does.** Translate again, and replace the classes of the runtime (`Cobol.java` and the others) together with those of the programs.

| The program has | Java from an earlier version | Java now |
| --- | --- | --- |
| a subscript, a position or a length of more than 9 digits, with a number above 2147483647 | only its last 32 bits count: 4294967297 is 1 | the run ends |
| an item with `OCCURS DEPENDING ON` of more than 9 digits, for `JSON`, `XML` or a function with `ALL` | the same: 4294967299 is 3 occurrences | the run ends |
| an argument of `CALL` or `INVOKE` whose subscript is behind its table | the item behind the table is passed | the run ends. For Micro Focus, what is still in the outermost table is passed (below) |

```cobol
       identification division.
       program-id. translated.
       data division.
       working-storage section.
       01 t.
          03 e        pic x occurs 3.
          03 behind   pic x.
       01 i           pic 9(10) value 4294967297.
       procedure division.
           move "ABCD" to t.
           display e(i).
           goback.
```

- Java from an earlier version displays `A`, which is `e(1)`.
- Now the run ends: `a subscript of E is 4294967297, and has to be from 1 to 3`.
- Correct the number in the program. No setting brings the earlier result back.

For Micro Focus with `NOBOUND` and `NOBOUNDOPT`, Java from an earlier version ends the run at a subscript outside its table. Java now does what `cobaltite run` does: the first example above displays `Y`. A receiving item behind its table changes what is there. To have the check, set `BOUND`.

For Micro Focus with `BOUND`, a subscript which leaves its own range, but not the outermost table, as `b(1 i)` in the second example:

- Java from an earlier version ends the run there. Java now displays `4`, as `run` and `compile` do, and passes such an element to a `CALL`. A receiving item there changes what is there.
- That is so where Java keeps the record as characters, as in that example: the class has a field of the type `Cobol.Area` for it.
- Otherwise the table is a Java array, as often one of `PIC X` items, and the run still ends there: not yet. Write `b(2 1)`, or compute both subscripts.

## What to do

- If a subscript has to stay in its own range, check it in the program: `if i > 3 …`. No directive does so for a table in another one.
- If the program relies on what is behind a table, set both `NOBOUND` and `NOBOUNDOPT`, after any `SSRANGE`.
