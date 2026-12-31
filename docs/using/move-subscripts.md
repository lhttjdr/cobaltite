# When a `MOVE`, `INITIALIZE` or `SET` changes its own subscripts

What to know when a program gives another result after `MOVE` to several items, or after `MOVE`, `ADD` or `SUBTRACT` with `CORRESPONDING`, or after `INITIALIZE` or `SET`, than with an older version of Cobaltite, or stops there.

Related: [`STRING`, `UNSTRING` and `INSPECT`](string-subscripts.md) · [operands which share storage](overlapping-operands.md) · [other results which differ](other-results.md) · [all docs](../README.md)

**What a `MOVE` sends is found once, before the first receiver gets it. Each receiver is found at its own turn, from left to right.** Older versions of Cobaltite found the sender again where the receivers are of several kinds, such as a number and a group.

## Who is affected

A `MOVE` which changes, by itself, what tells where its sender is, or the sender itself, and has a receiver of another kind behind that:

- `MOVE N(I) TO I SHOWN`, where `I` is a number and `SHOWN` a group, an edited or a national item.
- With `TRUNC"ACU"` of Micro Focus also `MOVE A TO B N(B)`, where `B` is `COMP-5`: `N(B)` is found with the new `B`.
- `MOVE`, `ADD` or `SUBTRACT` with `CORRESPONDING` whose first pair changes the subscript of a group: [below](#corresponding).
- `INITIALIZE` which changes the subscript of one of its own operands: [below](#initialize).
- `SET` of several items, one of which changes what is sent, or a subscript of a later one: [below](#set).

| Dialect | What is sent | Source |
| --- | --- | --- |
| `IBM` | once, before the first receiver | Enterprise COBOL 6.4 Language Reference, p. 401 |
| `ISO:1985`, `RM` | once, before the first receiver | X3.23-1985, VI-103 |
| `MF` | once, before the first receiver | HRLHLHPDFA02 |
| `GC` | an item without a subscript and without reference modification again for each receiver, any other once | measured with GnuCOBOL 3.2 |

## Example

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COLUMN-OF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  NUMBERS VALUE "13542".
           05  N PIC 9 OCCURS 5 TIMES.
       01  I PIC 9 VALUE 2.
       01  SHOWN.
           05  FILLER PIC X.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE N(I) TO I SHOWN
           DISPLAY I " " SHOWN
           STOP RUN.
```

It shows `3 3` with every dialect: `N(2)` goes to both. An older version showed `3 5`, as it took `N(3)` for `SHOWN`.

To get the second result, write two statements. In place of the `MOVE` above, this shows `3 5`:

```cobol
           MOVE N(I) TO I
           MOVE N(I) TO SHOWN
```

<a id="corresponding"></a>
## `MOVE`, `ADD` and `SUBTRACT` with `CORRESPONDING`

**The subscripts of a group are found once, before its first pair.** Older versions found them again for each pair, and gave another result without a message. Only the subscripts are found once: what a pair sends is what is there at its turn.

- Source: Enterprise COBOL 6.4 Language Reference, pp. 67 and 787; X3.23-1985, IV-18; for Micro Focus the same, as its pages say nothing else.
- With several groups after `TO`, each is found at its turn. What is sent is found once for all of them, with `RM` once for each.
- With `GC` each pair finds them again, as before: measured with GnuCOBOL 3.2.

Here the first pair changes `I`, which is the first digit of the table:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PAIRS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  PLACES VALUE "123456".
           05  PLACE-OF OCCURS 3 TIMES.
               10  FIRST-N PIC 9.
               10  SECOND-N PIC 9.
       01  I REDEFINES PLACES PIC 9.
       01  NEW-ONES.
           05  FIRST-N PIC 9 VALUE 2.
           05  SECOND-N PIC 9 VALUE 7.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE CORRESPONDING NEW-ONES TO PLACE-OF(I)
           DISPLAY PLACES
           STOP RUN.
```

With `IBM`, `ISO:1985`, `MF` and `RM` it shows `273456`: both numbers go to `PLACE-OF(1)`. An older version showed `223756`, as `GC` does.

To get the result of before, write one statement for each pair. In place of the `MOVE CORRESPONDING`, this shows `223756` with every dialect:

```cobol
           MOVE FIRST-N OF NEW-ONES TO FIRST-N OF PLACE-OF(I)
           MOVE SECOND-N OF NEW-ONES TO SECOND-N OF PLACE-OF(I)
```

<a id="initialize"></a>
## `INITIALIZE`

**`INITIALIZE` finds the subscripts and the reference modification of all its operands once, before it sets the first item (`MF`, `IBM`, `ISO:1985`, `RM`).** Older versions of Cobaltite found them again for later items. `GC` is unchanged.

- Source: X3.23-1985, IV-18 and VI-93; Enterprise COBOL 6.4 Language Reference, pp. 67 and 352; RM/COBOL 12 Language Reference, PDF pp. 195 and 350; for Micro Focus HRLHLHPDF90B. For the item after `BY` that page says nothing, so the standard counts.
- What is in the item after `BY` is still that of the turn of each item. Only where it is, is found once.

Affected is a statement which changes, by itself, the subscript, the position or the length of one of its items or of the item after `BY`:

| Statement | Before | Now |
| --- | --- | --- |
| `INITIALIZE K N(K)`: several items, one of which is the subscript of a later one | `N` of the new `K` | `N` of the `K` of before |
| `INITIALIZE G(I) REPLACING NUMERIC BY V`, with `I` in the storage of `G(I)`; `BY V(I)` too | The items after the first change were those of another occurrence | All are of one occurrence |
| `MF`: such a group with bit items, pointers or object references, or with `FASTINIT`; `VALUE` with an item after `BY`; `NCHAR BY` an alphanumeric literal; `NUMERIC BY` a number with the directive `COMP` | The same, or the run stopped | All are of one occurrence |
| Any of these, where only the new subscript was not valid | The run stopped | It runs |
| Any of these, where the subscript of before is used and not valid: 0, beyond the table, behind the end of a parameter which is too short, an item which has no number yet (0 with `ISO:1985`), or one whose contents are not known | It ran with the new one | **The run stops** at the `INITIALIZE` |

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RESETS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  K PIC 9 VALUE 3.
       01  ALL-N VALUE "13542".
           05  N PIC 9 OCCURS 5 TIMES.
       PROCEDURE DIVISION.
           INITIALIZE K N(K) REPLACING NUMERIC BY 2
           DISPLAY K " " ALL-N
           GOBACK.
```

With `IBM`, `ISO:1985`, `MF` and `RM` it shows `2 13242`: `N(3)` is set. An older version showed `2 12542`, as `GC` does.

For the result of before, write one `INITIALIZE` for each item. In place of the `INITIALIZE` above, this shows `2 12542` with every dialect, also where `K` is 0 or has no value before:

```cobol
           INITIALIZE K REPLACING NUMERIC BY 2
           INITIALIZE N(K) REPLACING NUMERIC BY 2
```

- Within one group it is the same: `INITIALIZE A(I) REPLACING NUMERIC BY V`, then `INITIALIZE B(I) REPLACING NUMERIC BY V`.
- `MF`: with `K` in new memory of [`CBL_ALLOC_MEM`](library-routines.md) which nothing was put into, `INITIALIZE K N(K)` now stops with [`UCA072`](../unspecified-behaviour.md#registered-points), as `K` is read before it is set. The two statements above run there too. The same holds for a parameter of which the [description of the input](input/README.md) has `rest = "unknown"`: `K is used, but what is in it is not known`.
- `MF` and `ISO:1985` with `--debugging`: the section of `USE FOR DEBUGGING` for such an item, also in `INITIALIZE N(K) K` and for `G(I)` with `I` in it, got `DEBUG-SUB-1` and `DEBUG-CONTENTS` of the new subscript. It now gets those of the occurrence which was set.
- With `FASTINIT` of Micro Focus only the occurrence of before the statement is changed now. There is no other way to write the old result, which changed parts of two.
- A statement with two faults can name the other one now: a subscript without a valid number is told before a number of occurrences which is out of range.

<a id="set"></a>
## `SET`

**`SET` takes what it sends once, before the first receiver is changed (`MF`, `IBM`, `ISO:1985`, `RM`, `HITACHI`).** Older versions of Cobaltite found it again for each index-name and index data item. `GC` is unchanged: GnuCOBOL 3.2 finds it again for each, measured.

| Receivers | What is sent | A subscript of a later receiver | Source |
| --- | --- | --- | --- |
| Index-names and index data items, `TO`, `UP BY` and `DOWN BY` | once, before the first one | with what the earlier receivers have changed | HRLHLHPDFC03; Enterprise COBOL 6.4 Language Reference, PDF p. 470; ANSI X3.23-1985, VI-128; RM/COBOL 12 Language Reference, PDF pp. 195 and 423; for `HITACHI` and `HITACHI64` ISO/IEC FCD 1989:2001, PDF p. 549, as its own books refer to the standard |
| Pointers | once | `MF`: with what they have changed. `IBM`: that of before the statement | ISO/IEC FCD 1989:2001, PDF p. 550, as HRLHLHPDFC03 is silent; Enterprise COBOL 6.4, PDF p. 95 |
| Object references | once | that of before the statement | Enterprise COBOL 6.4, PDF p. 95; for `MF` ANSI X3.23-1985, IV-18, as its page is silent |

Affected is a `SET` with several receivers, of which an earlier one changes the item which is sent or its subscript; with `IBM` also a pointer, and with `IBM` and `MF` an object reference, which is in the storage of a subscript of a later one.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T. 05 E PIC X OCCURS 9 INDEXED BY IX.
       01 TT. 05 TI USAGE INDEX OCCURS 3 INDEXED BY JX.
       01 N PIC 9.
       PROCEDURE DIVISION.
           SET JX TO 3
           SET TI(1) TO JX
           SET JX TO 2
           SET TI(3) TO JX
           SET JX TO 1
           SET JX IX TO TI(JX)
           SET N TO IX
           DISPLAY N
           GOBACK.
```

With `MF`, `IBM`, `ISO:1985`, `RM` and `HITACHI` it shows `3`: both get `TI(1)`. An older version showed `2`, as `GC` does. `HITACHI` needs `--unspecified URR070=unguaranteed` here, for the `DISPLAY` of a number.

For the result of before, write a `SET` for each receiver. In place of the `SET` with two receivers, this shows `2` with every dialect:

```cobol
           SET JX TO TI(JX)
           SET IX TO TI(JX)
```

<a id="what-stops-now"></a>
## What stops now

**With `IBM` and `MF` a receiver which is found at its turn, and is then in the storage of the sender, stops the run.** This program ran with older versions:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FIRST-OF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  NUMBERS VALUE "13542".
           05  N PIC 9 OCCURS 5 TIMES.
       01  FIRST-N REDEFINES NUMBERS PIC 9.
       01  I PIC 9 VALUE 2.
       01  SHOWN.
           05  FILLER PIC X.
       01  KEPT PIC 9.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE FIRST-N TO I SHOWN N(I)
           DISPLAY I " " SHOWN " " NUMBERS
           STOP RUN.
```

When the turn of `N(I)` comes, `I` is 1, and `N(1)` is `FIRST-N`. The run stops there, with `I` and `SHOWN` already changed, and tells the point [`URR061`](overlapping-operands.md). Move the number to an item of its own first. In place of the `MOVE`, this shows `1 1 13542`:

```cobol
           MOVE FIRST-N TO KEPT
           MOVE KEPT TO I SHOWN N(I)
```

These stop too:

| Dialect | What | Message | What to do |
| --- | --- | --- | --- |
| `MF` with `BYTE-MODE-MOVE` | `MOVE P TO G1 N G2`, where a `CALL` or an address puts the groups `G1` and `G2` within `P`, behind its first byte. It ran before, and `N` and `G2` got what `G1` had left in `P` | `not supported: a MOVE from P, of which a copy is sent, to an item which starts within it` | For the result of before: `MOVE P TO G1`, then `MOVE P TO N G2`. For the old `P` in all: `MOVE P TO W`, then `MOVE W TO G1 N G2` |
| `MF`, in Java only | `MOVE` of a function to `RETURN-CODE` and to an edited item whose subscript is `RETURN-CODE`, as in `MOVE FUNCTION INTEGER(X) TO RETURN-CODE E(RETURN-CODE)`. Not yet, as Java has no variable for such a result. It ran before and changed the wrong element | `not supported in Java: MOVE of a function to E, which is edited or in floating point, and to RETURN-CODE, which numbers it` | Move the function to a number `V` first, then `MOVE V TO RETURN-CODE E(RETURN-CODE)` |
| `MF` | The argument of a function in a subscript is a part of a `LINKAGE` item which goes on behind that item, with a length which only the run knows, and the statement could change it | `not supported yet: Q(1:2) is longer than the copy of 1 characters which this statement needs of it` | [Below](#a-part-behind-the-end-of-its-item) |

<a id="a-part-behind-the-end-of-its-item"></a>
### A part behind the end of its item

`MOVE C(FUNCTION NUMVAL(Q(1:N))) TO M G` stops before `M` is changed, if `Q` is an item of `LINKAGE` which is shorter than `N`, and `M` could be `Q`. The same holds for such a function in `STRING`, `UNSTRING` and `INSPECT`. Compute the function first: `COMPUTE V = FUNCTION NUMVAL(Q(1:N))`, then `MOVE C(V) TO M G`.

A `MOVE` which sends such a part itself to numbers, groups and edited items, as `MOVE L(1:N) TO M G`, needs no copy and goes on.

## What runs now

Older versions refused these before the run, or stopped:

- `MOVE C(I) TO I G`, where `I` and the table `C` are in one record.
- `MOVE A TO A G`, where `A` is a number and `G` a group: `G` gets the characters of `A` as they stand, with the sign.
- `MOVE CORRESPONDING` whose first pair makes the subscript of the group too large: that does not count any more.
- GnuCOBOL: `MOVE P(I) TO N V`, where `P` is a table of numbers of `USAGE DISPLAY` and `V` shares bytes with `P(I)`: `V` gets the number of before, as with cobc 3.2.
- `STRING` and `UNSTRING` with a function which can have decimals, such as `NUMVAL`, in a subscript, where the statement changes its argument.

With `MF` a `MOVE` stays refused which changes its sender and then moves its characters to a group which starts behind the first byte of the sender and within it: `moving A to itself or to what is in the same record, and then its characters to R, which can start within it`. Move `A` to an item of its own, and send that.
