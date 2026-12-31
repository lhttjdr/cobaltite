# Executing programs with DL/I of IMS

How `cobaltite run` executes programs with DL/I of IMS without an IMS.

Related: [input](../using/input/README.md) · [cics](cics.md) · [all docs](../README.md)

A program with `EXEC DLI`, or with `CALL 'CBLTDLI'` or `CALL 'AIBTDLI'`, is executed without an IMS. What IMS would
give it is in a [description of its input](../using/input/README.md), in the table `ims`: the PSB with its PCBs, the databases with their
segments, and the input messages. Calls and commands search and change these databases. What goes out, such as output
messages and checkpoints, is written to the standard output. What the description does not have is an error which names
it, never a guess.

```
cobaltite run --input orders.toml ORDERS.cbl
```

```toml
format = 1

[ims]
psb = "ORDPSB"                         # only for SCHD in CICS

[[ims.pcbs]]                           # in the order of the PSB
type = "io"
[[ims.pcbs]]
type = "db"
name = "SHOP"                          # PCBNAME, for the AIB
database = "SHOPDB"
procopt = "AP"                         # "A" if it is not there

[[ims.databases]]
name = "SHOPDB"
organization = "HIDAM"
segments = [
  { name = "CUST", length = 10, key = { name = "CUSTNO", start = 1, length = 3 },
    fields = [{ name = "CNAME", start = 4, length = 7 }] },
  { name = "ORDER", parent = "CUST", length = 8, key = { name = "ORDNO", start = 1, length = 4 } },
  { name = "NOTE", parent = "CUST", length = [6, 40] },     # variable: LL first
]
records = [
  ["CUST", "001ALICE  "], ["ORDER", "0001AAAA"],
  ["CUST", "002BOB    "], ["NOTE", { hex = "000A" }, "HELLO!"],
]
```

The evidence is IMS Application Programming APIs and IMS Application Programming of IBM. Nothing was compared with an IMS.

## The description

Characters are a text, `{ hex = "00FF" }`, or a list of these, one after the other.

| In `ims` | |
| --- | --- |
| `psb` | the name of the PSB, which `EXEC DLI SCHD` has to name in CICS |
| `pcbs` | the PCBs in the order of the PSB: first the I/O PCB, if there is one, then the alternate PCBs, then the DB PCBs |
| `databases` | `name`, `organization` (`HSAM`, `SHSAM`, `HISAM`, `SHISAM`, `HIDAM`, `PHIDAM`, `HDAM`, `PHDAM` or `DEDB`), `segments` and `records` |
| `messages` | the input messages, in the order in which the program gets them: `terminal`, and `text` or `segments`; `user`, `group` and `mod` if the program looks at them |
| `mode` | `"single"` if each message is a unit of work, as with MODE=SNGL; `"multiple"` if only checkpoints end one. Needed with more than one message |
| `status` | calls and commands which end with a status code, see below |

| In a PCB | |
| --- | --- |
| `type` | `"io"`, `"alternate"` or `"db"` |
| `name` | PCBNAME, which an AIB names. The I/O PCB is `IOPCB` |
| `database`, `procopt`, `segments` | for a DB PCB: the database, PROCOPT, and the names of the sensitive segments, all if it is not there |
| `destination`, `modifiable`, `express` | for an alternate PCB: the LTERM, and whether `CHNG` can change it, and whether `PURG` sends at once |

A segment has a `name`, the `parent` (not for the root), its `length`, `key` with `name`, `start` (1 is the first byte),
`length` and `unique = false` if several can have the same key, and `fields` which segment search arguments and `WHERE`
can name. A segment of variable length has `length = [shortest, longest]`, and starts with its length in two bytes.
`insert` is `"first"`, `"last"` or `"here"`: where `ISRT` puts a segment whose key others have too, or one without a key,
as RULES of the DBD; without it the last place. The command code `F` or `FIRST` is for `"here"`, `L` or `LAST` for `"here"` and `"first"`; for a
root they count only in `HDAM` and `PHDAM`. Segments come in hierarchic order: the children of a segment after it, before the next one of its level.

`records` are the segments of the database in hierarchic order: each one after its parent.

```toml
[[ims.status]]
call = "GU SHOP CUST ..."             # the function, the PCB, the segments; `...` stands for anything
status = "AO"
repeat = true                         # each time, not only once
```

The PCB of such a status is the name of the PCB, else the name of the database for a DB PCB, `IOPCB`, or the destination.
Such a call does nothing else. What was not used of the description is reported at the end.

## What is written

```
DL/I message to LTERM1: 'OK, SHIPPED'
DL/I message to PRINTER1 MOD(MOD1): 'line 1' 'line 2'
DL/I CHKP 'CHKP0001'
DL/I SYNC
DL/I ROLB
DL/I LOG X'A1' 'text'
```

Output messages are written when the unit of work ends: at a checkpoint, at `SYNC`, at the next message with `mode = "single"`,
at a sync point of CICS, and when the program ends normally. `ROLB` forgets them, and the changes of the databases. A
message of an express PCB is written at `PURG`.

## Calls and commands

| | State |
| --- | --- |
| PCBs as parameters: `ENTRY 'DLITCBL' USING`, `PROCEDURE DIVISION USING` | ✔ they are the PCBs of the description in their order |
| `CALL 'CBLTDLI'` with or without the count of the arguments | ✔ an item after `RETURNING` is refused, as the format has none ([UCA040](../unspecified-behaviour.md#registered-points)) |
| `CALL 'AIBTDLI'` | ✔ the PCB by its name; `AIBRETRN`, `AIBREASN`, `AIBOAUSE` and the address of the PCB in `AIBRSA1` are set |
| `GU`, `GHU`, `GN`, `GHN`, `GNP`, `GHNP`, `ISRT`, `REPL`, `DLET` | ✔ with segment search arguments, qualified by `=`, `>=`, `<=`, `>`, `<`, `NE` and their other spellings, `*` `&` `+` `\|` |
| Command codes `D`, `F`, `L`, `N`, `P`, `U`, `V`, `C`, `Q`, `-` | ✔ the lock class of `Q` is checked; nothing else is locked by another program |
| Messages: `GU`, `GN`, `ISRT`, `PURG`, `CHNG` with the I/O PCB and alternate PCBs | ✔ |
| `CHKP`, `SYNC`, `ROLB`, `ROLL`, `LOG`, `XRST`, `DEQ` | ✔ `XRST` only for a normal start; symbolic `CHKP` only after `XRST`; `ROLL` ends the program with U0778 |
| `EXEC DLI GU`, `GN`, `GNP`, `ISRT`, `REPL`, `DLET` | ✔ with `SEGMENT`, `WHERE`, `FIELDLENGTH`, `KEYS`, `KEYLENGTH`, `INTO`, `FROM`, `SEGLENGTH`, `FIRST`, `LAST`, `CURRENT`, `SETPARENT`, `LOCKED`, `LOCKCLASS`, `KEYFEEDBACK`, `FEEDBACKLEN`, and paths; `KEYS` shorter than the concatenated key is refused ([UDL004](../unspecified-behaviour.md#registered-points)) |
| `EXEC DLI SCHD`, `TERM` | ✔ only in CICS, with `SYSSERVE` and `NODHABEND` |
| `EXEC DLI CHKP`, `SYMCHKP`, `XRST`, `ROLB`, `ROLL`, `LOG`, `DEQ`, `ACCEPT`, `QUERY`, `REFRESH`, `RETRIEVE` | ✔ |
| The DIB: `DIBSTAT`, `DIBSEGM`, `DIBSEGLV`, `DIBKFBL`, `DIBDBDNM`, `DIBDBORG` | ✔ `DIBVER` is not set |
| `LOAD`, PROCOPT `L`, `POS`, `STAT`, `SETS`, `SETU`, `ROLS`, `INIT`, `INQY`, `GSCD`, `ICAL`, `APSB`, and other calls | ✘ |
| Subset pointers (`MOVENEXT`, `GETFIRST`, `SET`, `SETCOND`, `SETZERO`, command codes `M`, `R`, `S`, `W`, `Z`), `OFFSET`, logical relationships, secondary indexes, GSAM | ✘ |
| `CALL 'CBLTDLI'` and `'AIBTDLI'` in CICS, with the call `PCB` and the UIB | ✘ |
| The independent AND `#` | ✘ |

A `CALL` asks only for the bytes which it uses, before it does anything: [an I/O area which is filled in part](../using/input/README.md#an-io-area-which-is-filled-in-part).

Calls, commands and options which are not supported are refused by name. Translating to Java refuses `EXEC DLI`.

## How it works

- The position of each PCB in its database is kept as IMS describes it: after a Get right after the segment, after `DLET`
  where the deleted segment was, after `ISRT` after the new one, and after a status `GE` after the last segment which was
  looked at. `GB` starts again at the beginning. Parentage is set by `GU` and `GN`, or by `P` and `SETPARENT`. A `GU` or
  `GN` which finds nothing ends parentage, that of `P` too; but after `GE`, where the level with `P` or `SETPARENT` was found,
  the segment of that level is the parent. A rejected `GU` or `GN` ends parentage, and sets none with `P`. An `ISRT` of a segment
  which is not under the parent ends the parentage of `GU` and `GN`, not that of `P` and `SETPARENT`. `CHKP`, `SYNC` and `ROLB` lose all positions.
- A `GU` without a segment search argument for a higher level stays under the segment where the PCB is at that level, if
  there is one. A qualification of a unique key with `=` looks at only one segment under its parent.
- The roots of `HDAM`, `PHDAM` and `DEDB` are in the order of `records`, as that of the randomizing routine is not known. Going
  on to another root after one was inserted there is refused.
- `REPL` and `DLET` need a Get Hold before them on the same PCB, else `DJ`. Any other call for that PCB ends the hold, also a rejected one.
  After a `REPL`, whatever its status, more `REPL` calls and one `DLET` can follow; with `EXEC DLI` there is one `REPL` or
  `DLET` for each Get. `REPL` which changes a key gives `DA`.
- `EXEC DLI` sets the DIB. A status which IMS does not give back to the program ends it: with U1041 in batch, with a DHxx
  abend in CICS. That abend is not one which `HANDLE ABEND` gets here, as its code is not known.
- In CICS, `SCHD` comes before the other commands, and `SYNCPOINT` or `TERM` commit and end the PSB. Without `SYSSERVE`
  the I/O PCB is not among those of `USING PCB(n)`.
- `EXEC DLI` without `USING PCB` is for the only DB PCB of the PSB; with several it is refused.
- The status `AM` comes from PROCOPT: `G`, `I`, `R`, `D` or `A` for the function, and `P` for a path call.
- `GU` of the I/O PCB sets the date and time from `now`, the sequence number, `mod`, `user` and `group`. The offset of the
  time zone in the extended time stamp is not set.
- Bytes are in ASCII or UTF-8 as for the rest of a program, not in EBCDIC, so keys are in this order.
- Names of IMS are ASCII: the names of the description (`must have from 1 to 8 characters of ASCII`), and the names
  which a program gives as bytes are compared with them as bytes.
  - A name with other bytes, Japanese characters of a source in Shift_JIS or EUC-JP or no characters at all, names
    nothing, so the call ends as IMS ends it for a name which it does not know: `AC` for the segment of an SSA, `AK`
    for its field, `AD` for the function. It is never read as other characters, as U+FFFD would be.
  - `CHNG` to a destination which is not ASCII is refused.
  - Tests `names_which_are_not_ascii_name_nothing`, `names_of_the_description_are_ascii` and
    `chng_to_a_destination_which_is_not_ascii` (crates/cobaltite-interp/tests/dli.rs).
- With `CHARSET"EBCDIC"`, `EXEC DLI` is refused when the program is compiled, and `ims` of the description before the
  program starts, so also `CALL 'CBLTDLI'`: the segments and keys of the description, the function codes, segment names
  and search arguments of the program, and the status codes and names in the DIB and the PCBs are not converted.

<a id="calls-which-changed"></a>

## Calls which give something else than with an earlier Cobaltite

| Who is affected | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| `REPL` or `DLET` after a `REPL`: expects `DJ` | `DJ`, and the database unchanged | Blanks, and the change is made. `EXEC DLI` has one `REPL` for each Get as before | Test the first status; leave out the second call |
| `REPL` or `DLET` after a call for the same PCB which was rejected, such as one with a wrong search argument | Blanks | `DJ` | Get Hold again before `REPL` |
| `F`, `L`, `FIRST`, `LAST` of `ISRT` for segments with `insert = "here"`, or `L` and `LAST` with `"first"` | The code was not used, without a word | The first or last place | Leave the code out for the old order |
| Roots of `HDAM`, `PHDAM`, `DEDB` with equal keys: `ISRT` with `insert = "first"` or `"here"`; for `HDAM` and `PHDAM` also with `F` | Behind them | Before them | `insert = "last"` |
| `F` and `L` together in `ISRT` of a segment with `insert = "here"`, where others of its type are | Not used | Stops (`UDL005`) | One of them |
| `P`, `SETPARENT`: `GU`, `GN` or `GNP` which ends with `GE` below the level of the code, then `GNP` | `GP`, or for `GNP` the next one under the old parent; `EXEC DLI` ended the program | The dependents of the segment with the code | Test the status of the first call |
| `GNP` after a `GU`, `GN`, `GHU` or `GHN` which was rejected, such as one with a wrong search argument | The next one under the old parent | `GP` | Test the status of the first call; `GU` or `GN` again |
| `GNP` after an `ISRT` of a segment which is not under the parent | The next one under the old parent, or `GE` | `GP`; with `EXEC DLI` the program ends, as it does not get `GP` | `GU` or `GN` again, or `P` or `SETPARENT` at the parent |
| `GNP` with search arguments after `P` and an `ISRT` elsewhere | A wrong key and level in the PCB, or a crash | Those of the segment; `GE` where a qualified argument finds no position at its level | Leave out the arguments of the parent and those above it |
| `ISRT` without a search argument: tests `AJ` | `AJ` | `AH` | Test `AH` |

The examples have this description of the input and this program, with their calls in front of `GOBACK`:

```toml
format = 1

[ims]
[[ims.pcbs]]
type = "db"
name = "SHOP"
database = "SHOPDB"
procopt = "AP"

[[ims.databases]]
name = "SHOPDB"
organization = "HIDAM"
segments = [
  { name = "CUST", length = 6, key = { name = "CUSTNO", start = 1, length = 3 } },
  { name = "ORDER", parent = "CUST", length = 6, key = { name = "ORDNO", start = 1, length = 4 } },
  { name = "ITEM", parent = "ORDER", length = 5 },
  { name = "NOTE", parent = "CUST", length = 5, insert = "here" },
]
records = [
  ["CUST", "001AAA"], ["ORDER", "0001AA"], ["ITEM", "item1"], ["NOTE", "note1"], ["NOTE", "note2"],
  ["CUST", "002BBB"], ["NOTE", "note3"],
]
```

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HOLDS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 GU PIC X(4) VALUE 'GU'.
       01 GHU PIC X(4) VALUE 'GHU'.
       01 GN PIC X(4) VALUE 'GN'.
       01 GNP PIC X(4) VALUE 'GNP'.
       01 ISRT PIC X(4) VALUE 'ISRT'.
       01 REPL PIC X(4) VALUE 'REPL'.
       01 SEGM PIC X(12).
       LINKAGE SECTION.
       01 SHOP-PCB.
          05 FILLER PIC X(10).
          05 STAT PIC XX.
          05 FILLER PIC X(24).
       PROCEDURE DIVISION USING SHOP-PCB.
           GOBACK.
       SHOW-IT.
           IF STAT = SPACES
               DISPLAY '[' STAT '] ' SEGM(1:6) '|'
           ELSE
               DISPLAY '[' STAT ']'
           END-IF.
```

**Several calls after one Get Hold.** "After one Get Hold call, multiple REPL calls or a DLET call following a REPL call are valid, but multiple DLET calls are not" (IMS/ESA 6 Messages and Codes, GC26-8739-05, p. 1028):

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GHU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
           PERFORM SHOW-IT
           MOVE '001XXX' TO SEGM
           CALL 'CBLTDLI' USING REPL SHOP-PCB SEGM
           PERFORM SHOW-IT
           MOVE '001YYY' TO SEGM
           CALL 'CBLTDLI' USING REPL SHOP-PCB SEGM
           PERFORM SHOW-IT
```

It gives:

```
[  ] 001AAA|
[  ] 001XXX|
[  ] 001YYY|
```

**A rejected call ends the hold**, as every other call for the PCB (IMS 13 Application Programming APIs, SC19-3647-01, pp. 8-9, 15):

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GHU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GN SHOP-PCB SEGM
               'NONE    '
           PERFORM SHOW-IT
           MOVE '001XXX' TO SEGM
           CALL 'CBLTDLI' USING REPL SHOP-PCB SEGM
           PERFORM SHOW-IT
```

It gives:

```
[  ] 001AAA|
[AC]
[DJ]
```

**`L` with `insert = "here"`**: the new note is the last one (SC19-3647-01, pp. 28, 220):

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'NOTE    '
           PERFORM SHOW-IT
           MOVE 'note9' TO SEGM
           CALL 'CBLTDLI' USING ISRT SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'NOTE    *L'
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'NOTE    *L'
           PERFORM SHOW-IT
```

It gives:

```
[  ] note1 |
[  ] note9 |
[  ] note9 |
```

**`F` and `L` together** (`UDL005`). Write one of them:

```cobol
           MOVE 'note9' TO SEGM
           CALL 'CBLTDLI' USING ISRT SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'NOTE    *FL'
           PERFORM SHOW-IT
```

It gives:

```
not supported: ISRT of NOTE, which has insert = "here", with the command codes F and L together, as no manual tells which of them counts
```

**`P` at a level which is satisfied stays after `GE`** (SC19-3647-01, p. 222):

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    *P(CUSTNO  = 002)'
               'ORDER   '
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GNP SHOP-PCB SEGM
           PERFORM SHOW-IT
```

It gives:

```
[GE]
[  ] note3 |
```

**A rejected `GU` or `GN` ends parentage**: "An unsuccessful GU or GN call cancels parentage" (SC19-3647-01, p. 18), that of `P` too (p. 222):

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GN SHOP-PCB SEGM
               'NONE    '
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GNP SHOP-PCB SEGM
           PERFORM SHOW-IT
```

It gives:

```
[  ] 001AAA|
[AC]
[GP]
```

**`ISRT` elsewhere ends parentage** (SC19-3647-01, p. 18). With `CUST    *P(CUSTNO  = 002)` in the first call it stays, and `GNP` gives `note3`:

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 002)'
           PERFORM SHOW-IT
           MOVE '0009XX' TO SEGM
           CALL 'CBLTDLI' USING ISRT SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'ORDER   '
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GNP SHOP-PCB SEGM
           PERFORM SHOW-IT
```

It gives:

```
[  ] 002BBB|
[  ] 0009XX|
[GP]
```

**`GNP` with an argument for the parent after such an `ISRT`**: the position is at the new root, so there is none at the level of ORDER. Without that argument the search is under the parent:

```cobol
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GU SHOP-PCB SEGM
               'CUST    (CUSTNO  = 001)'
               'ORDER   *P(ORDNO   = 0001)'
               'ITEM    '
           PERFORM SHOW-IT
           MOVE '000NEW' TO SEGM
           CALL 'CBLTDLI' USING ISRT SHOP-PCB SEGM
               'CUST    '
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GNP SHOP-PCB SEGM
               'ORDER   (ORDNO   = 0001)'
               'ITEM    '
           PERFORM SHOW-IT
           MOVE SPACES TO SEGM
           CALL 'CBLTDLI' USING GNP SHOP-PCB SEGM
               'ITEM    '
           PERFORM SHOW-IT
```

It gives:

```
[  ] item1 |
[  ] 000NEW|
[GE]
[  ] item1 |
```

**`ISRT` without a search argument** (GC26-8739-05, p. 1020). Name the segment, `CUST` and four blanks:

```cobol
           MOVE '003CCC' TO SEGM
           CALL 'CBLTDLI' USING ISRT SHOP-PCB SEGM
           PERFORM SHOW-IT
```

It gives:

```
[AH]
```
