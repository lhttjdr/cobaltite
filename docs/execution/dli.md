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
as RULES of the DBD. Segments come in hierarchic order: the children of a segment after it, before the next one of its level.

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
  looked at. `GB` starts again at the beginning. Parentage is set by `GU` and `GN`, or by `P` and `SETPARENT`, and a `GU`
  or `GN` which finds nothing ends it. `CHKP`, `SYNC` and `ROLB` lose all positions.
- A `GU` without a segment search argument for a higher level stays under the segment where the PCB is at that level, if
  there is one. A qualification of a unique key with `=` looks at only one segment under its parent.
- The roots of `HDAM`, `PHDAM` and `DEDB` are in the order of `records`, as that of the randomizing routine is not known. Going
  on to another root after one was inserted there is refused.
- `REPL` and `DLET` need a Get Hold before them on the same PCB, else `DJ`. `REPL` which changes a key gives `DA`.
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
