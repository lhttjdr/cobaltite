# When a program stops at a table with `OCCURS DEPENDING ON`

What to know when a run ends with `the number of occurrences in … is …, and has to be from … to …`, and did not with an older version of Cobaltite.

Related: [behaviour no manual settles](../unspecified-behaviour.md) · [`INITIALIZE` of such a group](initialize-depending.md) · [rule files](rule-files.md) · [all docs](../README.md)

**The item after `DEPENDING ON` must have a value from the first number of `OCCURS` to the second. With another value the run ends where the group or the table is used. One setting lets programs with a smaller number run as before: `--unspecified URR060=unguaranteed`.** Older versions of Cobaltite only stopped above the second number, and called 0 the least one.

## Who is affected

| Dialect | `OCCURS 2 TO 5`, value 0 or 1 | `OCCURS 1 TO 5`, value 0 | Source |
| --- | --- | --- | --- |
| `MF`, every version | the run ends | allowed: no occurrences | HRLHLHPDF40F, general rule 4b; the example of `JSON PARSE` sets 0 for `1 to 5` (abk1742952287635) |
| `IBM` | the run ends | the run ends | Enterprise COBOL 6.4 Language Reference, p. 205 |
| `ISO:1985` | the run ends | the run ends | X3.23-1985, VI-27 |
| `RM` | the run ends | the run ends | RM/COBOL 12 Language Reference, p. 121 |
| `GC` and the other standards of GnuCOBOL | allowed | allowed | cobc 3.2, measured without `-debug` |

- The value counts where a statement needs the length of the group, or uses the table as a whole: `MOVE`, `DISPLAY`, a comparison, `STRING`, `UNSTRING` and `INSPECT` of it, `FUNCTION LENGTH`, `INITIALIZE`, `CALL BY CONTENT`, `WRITE`, `REWRITE` and `RELEASE` without `FROM`, `SEARCH`, `SORT` of the table, and the subscript `ALL`.
- `JSON GENERATE`, `JSON PARSE`, `XML GENERATE` and `XML PARSE` check the length of their group in the same way. For `MF` the first three check each table which they use, also one which is not at the end of the group ([JSON and XML](json-tables.md)).
- These need no valid number before them:
  - `CALL BY REFERENCE` with the group: the program which is called gets the whole storage, and can set the number (HRLHLHPDF804; Enterprise COBOL 6.4 Language Reference, p. 206). For `IBM` only if nothing follows the group in its record. For `MF` this also holds with `ODOSLIDE` and items behind the group; but an argument which itself is behind the table, with `ODOSLIDE`, needs a valid number, as its place follows from it.
  - `ADDRESS OF` the group.
  - A statement which changes a group with the item after `DEPENDING ON` in it, as it uses the greatest length: `MOVE`, `ACCEPT`, `READ INTO`, `RETURN INTO`, `STRING INTO`, `UNSTRING INTO`, `MOVE CORRESPONDING`, `SET` of its condition-name, and `WRITE`, `REWRITE` and `RELEASE` with `FROM`, which move to the record first.
- `WRITE`, `REWRITE` and `RELEASE` with `FROM` now write all of what follows `FROM`. Older versions cut it, without a word, at the number which the record had before the statement. The exceptions are `GC` with the standards `ibm`, `mvs` and `bs2000` (`--rules GC,GC+IBM`, `GC,GC+MVS` and `GC,GC+BS2000`), and `GC` with `ODOSLIDE`: they still move only as much as that number says, as cobc 3.2 does (measured), and the rest of the record keeps what it had.
- One occurrence, as `amount(1)`, is not checked against the number, so that a program can fill it before it raises the number. A known limit: IBM wants the number within the range there too (Enterprise COBOL 6.4 Language Reference, p. 206).
- `SEARCH` with a value above the second number now ends the run at once. Before, it could find an occurrence first.
- No directive of Micro Focus changes this: `NOBOUND`, `BOUNDOPT`, `NOSSRANGE` and `ODOSLIDE` are for subscripts, reference modification and what is behind the table.

## Example

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9 value 5.
       01 amounts.
          03 amount     pic 9 occurs 2 to 5 depending on used.
       procedure division.
           move "12345" to amounts.
           move 1 to used.
           display "amounts " amounts.
           goback.
```

| Dialect | Older versions of Cobaltite | Now |
| --- | --- | --- |
| `MF`, `IBM`, `ISO:1985` | `amounts 1` | the run ends: `the number of occurrences in AMOUNTS is 1, and has to be from 2 to 5` |
| `GC` | `amounts 1` | `amounts 1` |

With `occurs 1 to 5` and `move 0 to used`:

| Dialect | Older versions of Cobaltite | Now |
| --- | --- | --- |
| `MF` | `amounts` and a space | the same |
| `IBM`, `ISO:1985` | `amounts` and a space | the run ends: `the number of occurrences in AMOUNTS is 0, and has to be from 1 to 5` |

A program which is called can set the number, so this runs in every dialect and shows `amounts 123`:

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9 value 0.
       01 amounts.
          03 amount     pic 9 occurs 2 to 5 depending on used.
       procedure division.
           call "fills" using used amounts.
           display "amounts " amounts.
           goback.
       end program shows.
       identification division.
       program-id. fills.
       data division.
       linkage section.
       01 how-many      pic 9.
       01 all-amounts   pic x(5).
       procedure division using how-many all-amounts.
           move 3 to how-many.
           move "12345" to all-amounts.
           goback.
       end program fills.
```

The same holds for a record which gets its number by `FROM`. With `01 line-out.`, `03 used pic 9.` and `03 amount pic 9 occurs 2 to 5 depending on used.` as the record of a file, `write line-out from "3123"` writes `3123`, whatever `used` was before.

## A group with something behind it, for Micro Focus

**With `NOODOSLIDE`, the default, every group with the table has all of its occurrences as soon as an item follows the table in the record, also a group which itself ends with the table.** HRLHLHPDF40F says it of "all group items containing the table". Older versions of Cobaltite gave the group in this example the length of the number:

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9 value 5.
       01 all-items.
          03 amounts.
             05 amount  pic 9 occurs 1 to 5 depending on used.
          03 last-one   pic x value "Z".
       procedure division.
           move "12345" to amounts.
           move 2 to used.
           display "amounts " amounts.
           goback.
```

| Dialect | Older versions of Cobaltite | Now |
| --- | --- | --- |
| `MF` | `amounts 12` | `amounts 12345` |
| `MF` with `$SET ODOSLIDE`, and `IBM` | `amounts 12` | the same |

- Who is affected: `MF` programs which use such a group as a whole, as in `MOVE`, `DISPLAY`, a comparison or `LENGTH OF`. A `MOVE` to it now fills all occurrences.
- Not affected: a record which ends with the table, one occurrence as `amount(1)`, and a group which another item only redefines.
- `WRITE` of a record with something behind the table writes all of it, for `RECORD VARYING` without `DEPENDING ON` too (HRLHLHPDF40I). With `$SET ODOSLIDE`, or with the table at the end of the record, the length follows the number. Older versions of Cobaltite refused to use such a record as a whole without `ODOSLIDE`: `there is something after an OCCURS DEPENDING ON`. Java does not translate it with `ODOSLIDE` yet.
- To use only the occurrences up to the number, write their characters: `display amounts(1:used)`.
- A table with `DEPENDING ON` in another one needs `ODOSLIDE` (GUID-C0AA0079-7BA3-4751-8DDB-5B2578DA5EB6). Without it an occurrence of the outer table is refused now: `an OCCURS DEPENDING ON is in another one, which needs ODOSLIDE`. Set the directive.

## A group with the number in it, which a statement fills

**`MOVE CORRESPONDING` to such a group, and `SET` of its condition-name to `TRUE` or `FALSE`, fill all of its occurrences, as the written `MOVE` does.** Older versions of Cobaltite cut the value, without a word, at the number which the group had before the statement (HRLHLHPDF40F; Enterprise COBOL 6.4 Language Reference, pp. 205 and 206).

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 incoming.
          03 amounts   pic x(6) value "4ABCDE".
       01 all-items.
          03 amounts.
             88 four-of-them value "4ABCDE".
             05 used   pic 9 value 5.
             05 amount pic x occurs 1 to 5 depending on used.
       procedure division.
           move "5....." to amounts of all-items.
           move 2 to used.
           move corresponding incoming to all-items.
           display "amounts " amounts of all-items.
           goback.
```

| Dialect | Older versions of Cobaltite | Now |
| --- | --- | --- |
| `MF`, `IBM`, `ISO:1985`, `RM`, `GC` | `amounts 4AB..` | `amounts 4ABCD` |
| `GC` with the standards `ibm` and `mvs`, or with `ODOSLIDE` | `amounts 4AB..` | the same, as cobc 3.2 (measured) |

- `set four-of-them to true` in place of the `MOVE` has the same results.
- For `IBM` a group which another item follows in its record gets only as much as the number of before says, and the item behind it stays (p. 206).
- A group with two such tables, the number of one in the group and that of the other elsewhere, gets all occurrences of the first and those of the second by its number. Before, `MOVE CORRESPONDING` and `SET` went by both numbers.
- To do: nothing, if the program was written for the compiler of its dialect. A program which counted on the cut value moves only that part: `move amounts of incoming(1:3) to amounts of all-items(1:3)`.

**For `MF` with `ODOSLIDE` the same now holds for a group which another item follows in its record, with every statement which fills it: `MOVE`, `READ INTO`, `RETURN INTO`, `UNSTRING INTO`, `ACCEPT`.** The pages have no exception for it (HRLHLHPDF40F, HRCDRHCDIR18). What was behind the group is overwritten:

```cobol
      $SET ODOSLIDE
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 all-items.
          03 amounts.
             05 used   pic 9.
             05 amount pic x occurs 1 to 5 depending on used.
          03 last-one  pic x.
       01 all-bytes redefines all-items pic x(7).
       procedure division.
           move "2abYdeZ" to all-bytes.
           move "3ABC" to amounts.
           display "bytes " all-bytes.
           goback.
```

| Moved to `amounts`, which had 2 occurrences | Older versions of Cobaltite | Now | `last-one` is now |
| --- | --- | --- | --- |
| `"1A"` | `bytes 1A YdeZ` | `bytes 1A    Z` | a space |
| `"2AB"` | `bytes 2ABYdeZ` | `bytes 2AB   Z` | a space |
| `"3ABC"` | `bytes 3ABYdeZ` | `bytes 3ABC  Z` | a space |
| `"5ABCDE"` | `bytes 5ABYdeZ` | `bytes 5ABCDEZ` | `Z`, which was there before |

- To do: give the items behind the group their values after the group is filled, not before. To fill only a part and leave the rest, name it: `move "3ABC" to amounts(1:4)`.
- `CALL` with `GIVING` or `RETURNING` a group with something behind its table was refused with `ODOSLIDE`. It now gets the greatest length (HRLHLHPDF620S007).

## A group in `EXEC DLI` without its length

**`LOG`, `KEYS` and `KEYFEEDBACK` take the length by the number of occurrences, where the command does not give one with `LENGTH`, `KEYLENGTH` or `FEEDBACKLEN`.** Older versions of Cobaltite took the greatest length of the group. No page of DL/I names the default; it follows from the rule of COBOL for the group (Enterprise COBOL 6.4 Language Reference, p. 205).

```cobol
       identification division.
       program-id. logs.
       data division.
       working-storage section.
       01 used       pic 9 value 5.
       01 line-out.
          03 letter  pic x occurs 1 to 5 depending on used.
       procedure division.
           move "ABCDE" to line-out.
           move 2 to used.
           exec dli log from(line-out) end-exec.
           goback.
```

The program needs a [description of the input](input/README.md) with a PCB of the type `io`.

| Command | Older versions of Cobaltite | Now |
| --- | --- | --- |
| `LOG FROM` in the example | `DL/I LOG 'ABCDE'` | `DL/I LOG 'AB'` |
| `KEYS` | the key had what is behind the number too | the key ends at the number |
| `KEYFEEDBACK` with the number outside the group | a key was taken up to the greatest length | a longer key is cut to the number |
| `KEYFEEDBACK` with the number in the group | the greatest length | the same; with the rules of IBM and an item of the record behind the group, a longer key is cut to the number of before the command |

- A part of an item, as `log from(line-out(1:2))`, now has its own length too. Before, it was that of the whole item.
- Programs which ran and now stop: `KEYS` with a number, or a part, which is less than the key: `with KEYS of 2 bytes`. Before, the rest of the key came from behind the number. No manual tells what DL/I does with a key which is too short, also with `KEYLENGTH`: this is the point [`UDL004`](../unspecified-behaviour.md#registered-points), which no level accepts.
- Programs which ran and now get another key: `KEYFEEDBACK` with a number, or a part, which is less than the key. The key is cut, and `DIBKFBL` has the length of the whole key (EXEC DLI Commands for CICS and IMS, SC18-7811-02, pp. 8 and 38). To see whether it was cut, compare `DIBKFBL` with the length of the area.
- `KEYFEEDBACK` with an area or a `FEEDBACKLEN` which is too short ended the run in older versions. It now gets the cut key too.
- To do: set the number before the command, or give the length: `log from(line-out) length(5)`.

## A number which is an element of a table

**For `IBM`, `RM` and `GC` the name after `DEPENDING ON` cannot have a subscript. Such a program is refused before it runs.** Older versions of Cobaltite ran it.

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9.
       01 counts.
          03 how-many   pic 9 occurs 2.
       01 amounts.
          03 amount     pic 9 occurs 1 to 5 depending on how-many(2).
       procedure division.
           move 3 to how-many(2).
           move how-many(2) to used.
           move "12345" to amounts.
           display "amounts " amounts.
           goback.
```

| Dialect | Older versions of Cobaltite | Now | Source |
| --- | --- | --- | --- |
| `IBM`, `RM`, `GC` | `amounts 123` | refused: `HOW-MANY(2) cannot have a number of occurrences, as it is an element of a table` | Enterprise COBOL 6.4 Language Reference, PDF p. 233; RM/COBOL 12 Language Reference, message 0438; cobc 3.2: a syntax error |
| `MF` | `amounts 123` | the same | HRLHLHPDF40F |

- `MF` with `$SET ODOSLIDE` refuses it only if the elements of the table with `how-many` differ in length, as that table has a table with `DEPENDING ON` in it: `HOW-MANY(2) cannot have a number of occurrences, as it is in a table whose occurrences differ in length by an OCCURS DEPENDING ON`. The number "must have a fixed location" (HRLHLHPDF40F).
- What to do: write an item outside of the tables, `depending on used`, and move the number to it before the table is used, as the example does. `cobaltite run` then runs it in each of these dialects.

## What to do

- To run the programs as they are, accept the point `URR060`. The number is then used as it is, a warning tells it, and no manual guarantees that the compiler does the same. One setting is enough for all programs, of Micro Focus, IBM and COBOL 85:

```sh
cobaltite run --dialect IBM --unspecified URR060=unguaranteed shows.cbl
```

In a project, `cobaltite.toml` has it:

```toml
[unspecified]
rules = { URR060 = "unguaranteed" }
```

- Write in `OCCURS` the least number which the program really uses, as `occurs 0 to 5 depending on used`. The table keeps its size, and every dialect here accepts 0 then.
- Or do not use the group while the number is too small: `if used >= 2`.
- A number below 0 or above the second number of `OCCURS` ends the run with this setting too, and so does `ALL` with no occurrence.
- For `RM` the setting changes nothing, as its manual names an error (102). A rule file has the older result there, named with `--rules` or with `rules` in `cobaltite.toml`. It also serves the other dialects, without a warning: write `MF`, `IBM` or `ISO1985` after `extends`.

`occurs.toml`:

```toml
format = 1
name = "OCCURS DEPENDING ON as before"
extends = ["RM"]

[run]
occurs-count = "up-to-maximum"
```
