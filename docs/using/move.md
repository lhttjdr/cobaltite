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

## A level 66 of several items or of a group

**In every dialect but GnuCOBOL a level 66 which renames several items, or a group, is a group for `MOVE`, also by `INTO` of `READ` and `RETURN` and by `FROM` of `WRITE`, `REWRITE` and `RELEASE`: its bytes are moved, without conversion.** (Micro Focus: HRLHLHPDF40L; Enterprise COBOL 6.4 Language Reference, p. 257 of the PDF; X3.23-1985, p. 271 of the PDF of FIPS 21-2.) This holds for `run`, compiled programs and Java.

- Moved to a number or an edited item, it gave the number of its characters in an older version, or stopped with error 163.
- A number moved to it gave its digits; now it gives its bytes, such as those of `COMP-3`, or its digits with the sign in the last one. `READ F INTO K` from a record `PIC S9(5)` with -12345 gave `12345`, and gives `1234u` with IBM.
- `WRITE R FROM K` to a numeric record, where `K` has `"12  "`, stopped in an older version; now the four characters are written.
- A level 66 of a group has all attributes of the group, not only for `MOVE`. [What else changes](#where-else-a-level-66-of-a-group-counts-as-the-group) is below.
- A level 66 which renames one elementary item is as that item, as before. With GnuCOBOL nothing changes: cobc 3.2 takes a level 66 as an alphanumeric item (measured).

To have the number, move an item `PIC X` which redefines the same storage. This shows `[123  ]` and `[00123]`:

```cobol
identification division.
program-id. M.
data division.
working-storage section.
01 r.
   05 b pic x(2) value "12".
   05 c pic x value "3".
66 a renames b thru c.
01 x redefines r pic x(3).
01 n pic 9(5).
procedure division.
move a to n
display "[" n "]"
move x to n
display "[" n "]"
goback.
```

### Where else a level 66 of a group counts as the group

**A level 66 `K` which renames the group `G` alone does in these statements what `G` does; an older version took it for an elementary item.** One which renames several items did so before.

| Statement | An older version | Now | What to do |
| --- | --- | --- | --- |
| IBM: `IF K = N`, with a national item `N` | The characters of `K` were converted: `"ab  "` was equal to `N"ab"` | The bytes are compared: not equal | Compare an item `PIC X` which redefines `G` |
| Micro Focus: `IF K = D`, with an item of class DBCS | Refused | The bytes are compared | Nothing |
| Micro Focus with `DBSPACE"MIXED"`: `IF K = SPACES`, or `K` with an item of another length | Stopped where the DBCS spaces decide | Compared as the page tells of a data item | Nothing |
| Micro Focus: `MOVE` between `K` and a bit data item | The characters `0` and `1` | The bytes | Move an item `PIC X` which redefines `G` |
| Micro Focus: `INITIALIZE … REPLACING BOOLEAN BY K` | The characters `0` and `1` | Refused (`UDT056`) | Name an item `PIC X` which redefines `G` |
| Micro Focus: `EXIT PROGRAM GIVING K`, or `GOBACK GIVING K` in a called program, with fewer than 4 bytes | Ran up to the `CALL`, whose `RETURN-CODE` was then not known | Refused before the run: `K after GIVING has to have the 4 bytes of the system area` | Give an item `PIC S9(9) COMP-5` |
| Micro Focus: `STOP RUN GIVING K` with `UCA041=unguaranteed` | The number of the characters: `"0012"` gave 12 | The bytes, as `COMP-5`: 48 | Give an item `PIC S9(9) COMP-5` |

### A rule file without renames-moves

**A rule file which extends no dialect needs `renames-moves` for a program which moves such a level 66 to or from anything but characters and bit data items, or gives it to `CHAIN USING`, and for one with a level 66 of a group in [one of the statements above](#where-else-a-level-66-of-a-group-counts-as-the-group).** They are refused before the run, also where they ran before. All other programs run without the rule. The message has:

```
there is no rule for run.renames-moves
```

- **Remedy:** add the rule, or extend a dialect. `"alphanumeric"` is for GnuCOBOL, `"group"` for all others:

```toml
[run]
renames-moves = "group"
```
