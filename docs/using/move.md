# When a MOVE to several items gives another value (GnuCOBOL)

What to know when a program for a dialect of GnuCOBOL gives another result with `run` or as a compiled program than with an older version of Cobaltite.

Related: [semantic rules](../execution/semantic-rules.md) · [the translation to Java](../translation/java.md) · [all docs](../README.md)

**A MOVE to several items reads the sending item again for each of them, as cobc 3.2 does.** An item gets another value than before when all of this holds:

- the `MOVE` has two receiving items or more;
- the sending item has no subscript and no reference modification;
- an earlier receiving item has some of the storage of the sending item, by `REDEFINES`, in one group, or by a pointer; or the sending item is a group whose length an `OCCURS DEPENDING ON` tells, and an earlier receiving item is the item after `DEPENDING ON`.

| Way | Older versions | Now |
| --- | --- | --- |
| `run`, a compiled program | the value before the statement, for all items | what is there when the item gets its value |
| the Java program | as now, but the value before the statement where an `OCCURS DEPENDING ON` tells the length of the sending item | what is there when the item gets its value |

Other dialects take the sending item once, as before. So does GnuCOBOL for an item with a subscript or reference modification.

## Example

This shows `ababcdef/ababcdef`: the move to `b` changes `x`, and `y` gets the new value. Older versions showed `abcdefgh/ababcdef`.

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 x pic x(8) value 'abcdefgh'.
01 r redefines x.
 05 filler pic xx.
 05 b pic x(6).
01 y pic x(8).
procedure division.
move x to b y. display y '/' x. stop run.
```

The length of a group with an `OCCURS DEPENDING ON` is found again too. This shows `3bc   /3bc   /3` and `5bcde /5bcde /5`, where older versions showed `3bcdef/3bcdef/3` and `5b    /5b    /5`. In the second line `x` gets longer, and has again what was in its storage:

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 n pic 9 value 6.
01 x.
 05 e pic x occurs 1 to 6 depending on n.
01 y pic x(6).
01 w pic x(6).
procedure division.
move '3bcdef' to x. move x to n y w. display y '/' w '/' n.
move 2 to n. move '5b' to x. move x to n y w. display y '/' w '/' n. stop run.
```

If an earlier item sets the count above the maximum of the table, the run stops there, as with every use of the group with such a count. Older versions went on with the length from before the statement.

**What to do:** if the first value is meant for all items, move it to an item of its own before. This shows `abcdefgh/ababcdef`:

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 x pic x(8) value 'abcdefgh'.
01 r redefines x.
 05 filler pic xx.
 05 b pic x(6).
01 y pic x(8).
01 keep pic x(8).
procedure division.
move x to keep. move keep to b y. display y '/' x. stop run.
```
