# When a `MOVE` changes its own subscripts

What to know when a program gives another result after `MOVE` to several items, or after `MOVE`, `ADD` or `SUBTRACT` with `CORRESPONDING`, than with an older version of Cobaltite, or stops there.

Related: [`STRING`, `UNSTRING` and `INSPECT`](string-subscripts.md) · [operands which share storage](overlapping-operands.md) · [other results which differ](other-results.md) · [all docs](../README.md)

**What a `MOVE` sends is found once, before the first receiver gets it. Each receiver is found at its own turn, from left to right.** Older versions of Cobaltite found the sender again where the receivers are of several kinds, such as a number and a group.

## Who is affected

Only a `MOVE` which changes, by itself, what tells where its sender is, or the sender itself, and has a receiver of another kind behind that:

- `MOVE N(I) TO I SHOWN`, where `I` is a number and `SHOWN` a group, an edited or a national item.
- With `TRUNC"ACU"` of Micro Focus also `MOVE A TO B N(B)`, where `B` is `COMP-5`: `N(B)` is found with the new `B`.
- `MOVE`, `ADD` or `SUBTRACT` with `CORRESPONDING` whose first pair changes the subscript of a group: [below](#corresponding).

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
- GnuCOBOL: `MOVE P(I) TO LG V`, where `P` is a table of numbers of `USAGE DISPLAY`, `LG` an item of `LINKAGE` and `V` shares bytes with `P(I)`: `V` gets the number of before, as with cobc 3.2. In such a `MOVE` a sign of `P(I)` which is not valid stays as it is, which older versions corrected.
- `STRING` and `UNSTRING` with a function which can have decimals, such as `NUMVAL`, in a subscript, where the statement changes its argument.

With `MF` a `MOVE` stays refused which changes its sender and then moves its characters to a group which starts behind the first byte of the sender and within it: `moving A to itself or to what is in the same record, and then its characters to R, which can start within it`. Move `A` to an item of its own, and send that.
