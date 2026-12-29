# Tables without a greatest number: `OCCURS UNBOUNDED`

How a program uses a table whose size is known only when it runs, and what to change when Cobaltite refuses one.

Related: [the number of occurrences](occurs-count.md) · [what each dialect executes](../dialects/compatibility/execution.md) · [all docs](../README.md)

**A table with `OCCURS UNBOUNDED` has no storage of its own. It is in the `LINKAGE SECTION`, and its storage is that of the argument, or that which `SET ADDRESS OF` gives it. What goes beyond this storage ends the run.** `run`, `compile` and `java` do the same.

## Who can use it

| Dialect | From | Source |
| --- | --- | --- |
| `MF` | Visual COBOL and Enterprise Developer 3.0 | HRLHLHPDF40F |
| `IBM` | Enterprise COBOL 5.1 | Enterprise COBOL 6.5 Language Reference, pp. 208–210 |
| `GC` and its standards | every version here | cobc 3.2, measured |

- With `MF` up to 2.3 Update 2, `ISO:1985` and the other dialects it is refused: `which this dialect or release does not have`.

## Example

It shows `amounts 123` and `total 06` with `MF`, `IBM` and `GC`:

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9(4) value 3.
       01 needed        pic 9(4).
       01 at-table      pointer.
       linkage section.
       01 amounts.
          03 amount     pic 9 occurs 1 to unbounded depending on used.
       procedure division.
           compute needed = used * length of amount(1).
           allocate needed characters returning at-table.
           set address of amounts to at-table.
           move 1 to amount(1).
           move 2 to amount(2).
           move 3 to amount(3).
           display "amounts " amounts.
           call "adds" using used amounts.
           goback.
       end program shows.
       identification division.
       program-id. adds.
       data division.
       working-storage section.
       01 i             pic 9(4).
       01 total         pic 99 value 0.
       linkage section.
       01 how-many      pic 9(4).
       01 numbers.
          03 one-number pic 9 occurs 1 to unbounded
                        depending on how-many.
       procedure division using how-many numbers.
           perform varying i from 1 by 1 until i > how-many
             add one-number(i) to total
           end-perform.
           display "total " total.
           goback.
       end program adds.
```

- `ALLOCATE` needs the number of bytes: that of the occurrences, and of what is before the table in its record.
- With a larger number than the storage has room for, the run ends. After `move 9 to used` before the `DISPLAY`: `AMOUNTS goes up to byte 9, but there are only 3 bytes from the address of its record on`.
- In Java a statement which need not get to all its operands, as `STRING`, ends the run too, with another text. After `move 9 to used`, and with `01 shown pic x` in the `WORKING-STORAGE SECTION`, `string amount(9) delimited by size into shown` gives `a record is used up to byte 9 of its storage, which has only 3 bytes`. What to do is the same: give the storage the room, or correct the number.

## What is refused, and what to write

Nothing is executed then.

| Message | What to write |
| --- | --- |
| `has OCCURS UNBOUNDED, which only an item of the LINKAGE SECTION can have` | Move the record to the `LINKAGE SECTION` and give it storage as above, or write a greatest number: `occurs 1 to 1000 depending on used` |
| `cannot be passed BY CONTENT, as it has OCCURS UNBOUNDED` | Pass it `BY REFERENCE` |
| `cannot be in ALLOCATE, as it has OCCURS UNBOUNDED` | `ALLOCATE … CHARACTERS` and `SET ADDRESS OF`, as above |
| `has OCCURS UNBOUNDED and the number of its occurrences in it` (`MF`, `GC`) | A statement, also `INTO` of `EXEC CICS` or `EXEC DLI`, changes the whole group with the item after `DEPENDING ON` in it. Set the number first, and then the occurrences one by one; or declare that item outside the record |
| `the index … of a table of more than 65535, with OLDINDEX` | Remove `OLDINDEX`, or write a greatest number |

- For `IBM` a group with the number in it can be changed as a whole: its length is that of the number before the statement (p. 210).
- For `MF` no page tells its length, so it is the point `URR069` ([points no manual settles](../unspecified-behaviour.md)). `--unspecified URR069=unguaranteed` gives it the length by the number before the statement, with a warning.
- Not yet: such a table in another table, `INITIALIZE` and `XML PARSE` of the group. In Java, not yet two such tables in one record, `SORT` of the table, the subscript `ALL` in a function of characters (`function max(e(all))`), with `SSRANGE"3"` a part of the group or of an occurrence whose length can be 0 when the program runs (`l(1:cnt)`), nor such a group in a method or in `INVOKE`.

## What differs from older versions of Cobaltite

- Programs with `OCCURS UNBOUNDED` were refused, and run now.
- Tables with a greatest number, and other parameters, end where they did: no such program stops now.
- In Java, the address of the third or a later occurrence of an `EXTERNAL` record with `OCCURS`, and an address which a program with a shorter view of an `EXTERNAL` record gave, reach the whole record, as with `run`. The first ended the run with `a record is used, but its address is not that of any storage`. Nothing is to be changed.
- `cobaltite check` reports the clause outside the `LINKAGE SECTION` as an error.
- `cobaltite layout` shows `*` for a number, a length or a place without a greatest value, and the graph has `unbounded` ([graph](../ai/graph-export/README.md)).
- For `IBM`, `LENGTH OF` an element of a table needs no subscript, as in `length of amount * used`, and is the length of one occurrence (Enterprise COBOL 6.5 Language Reference, p. 23). It was refused.
