# DL/I

Calls of DL/I by `CALL 'CBLTDLI'` and `CALL 'AIBTDLI'`, and `EXEC DLI`, executed without an IMS. For users: [docs/execution/dli.md](../docs/execution/dli.md). Cases: [cases/dli.tsv](cases/dli.tsv).

Sources: IMS13 is IMS 13 Application Programming APIs, SC19-3647-01; IMS10 is IMS 10 Application Programming Guide, SC18-9698-01; MC6 is IMS/ESA 6 Messages and Codes, GC26-8739-05; HLPI is the EXEC DLI Commands of IMS 9, SC18-7811-02. The numbers are printed pages.

## Purpose and limits

- What IMS gives a program comes from the table `ims` of the description of the input. The functions of IMS which are not executed are refused by name (`OTHERS`).
- Both ways, `run` and compiled programs, share `crates/cobaltite-description/src/dli/exec.rs` and its folder `exec`. Java refuses `EXEC DLI` and both CALLs when it translates (`not supported in Java: CALL of CBLTDLI, which is not among the given programs`), not yet: so each row of the table has `no` for Java.
- `check`, `lint` and the graph do not know the bytes of a call: for them each argument is given to a program which is not there. The rules of this page change nothing in them.
- This page has the bytes which a CALL uses, how long a segment is held, where `ISRT` puts one, and what ends parentage. The other rules of the position in the database have no section yet.

## Parts

| Part | What it has |
| --- | --- |
| `crates/cobaltite-description/src/dli/exec/call.rs` | `Calls::call_dli`: count, function, PCB or AIB; `Called::dli_call`: the functions; `ssas`: the segment search arguments; `message_text` |
| `crates/cobaltite-description/src/dli/exec/command.rs` | `EXEC DLI`. It asks by `sent` for exactly the bytes it sends |
| `crates/cobaltite-description/src/dli/exec.rs` | `Executes`: how both reach the storage; `Session`: databases, positions, messages; `Pcbs`: the masks of the PCBs |
| `crates/cobaltite-description/src/dli/exec/store.rs` | `Position`: what a PCB has established; `Tree::place`: the place of a new segment |
| `crates/cobaltite-description/src/dli/exec/command.rs` | `dli_database`: the commands of `EXEC DLI` |
| `crates/cobaltite-interp/src/dli.rs`, `crates/cobaltite-native/src/dli.rs` | the two `Executes`; where the arguments are |
| `crates/cobaltite-llvm/src/emit/dli.rs` | the CALL in a compiled program |
| `crates/cobaltite-interp/src/library.rs`, `crates/cobaltite-native/src/library.rs`, `crates/cobaltite-llvm/src/emit/library.rs` | whether a CALL is one of a routine which asks itself for its bytes |

## The bytes which a CALL uses

**A CALL of DL/I asks for the bytes which its page tells the program to fill, and for no others. Only what it writes becomes known; every other byte stays as it was. Every byte is asked for before the first effect.** It is the rule of the library routines ([mf-library-memory.md](mf-library-memory.md#the-bytes-which-a-routine-uses)).

"Asked for" means: known (`Unknown`, as new memory of `CBL_ALLOC_MEM`) and not undefined (`Marks`, as the rest of a record after a shorter READ). A byte which is not ends the run at the CALL with the words which a use of the item always has: `<item> is used, but …`. No status is given in its place: an unknown byte in an SSA is not `AJ`.

"Effect" means: a line on the output, a change of the databases, of a position, of the messages, or of the program's storage.

### Which call it holds for

One function answers it, `asks_itself(name, description, session)` in `call.rs`, beside `is_dli_call`. It is true if all of these hold:

1. `is_dli_call(name)` is `Some`: capital and small letters are the same;
2. the description has `ims`, and no entry of `[[calls]]` has the name (`eq_ignore_ascii_case`);
3. the session is not one of CICS, where both CALLs are refused.

1 and 2 are a function of their own, `is_executed(name, description)`. `Machine::call_dli` and `cbl_is_dli` ask it in place of conditions of their own, so that the look before the CALL and the CALL cannot differ.

| Who asks `asks_itself` | How |
| --- | --- |
| `Machine::is_routine` (`interp/src/library.rs`) | in the branch where `executed(program.library, name)` is `None`, joined by "or" to what is there. `finds_routine` and `call` ask `is_routine`, and so leave out the look at whole arguments, both kinds |
| `cbl_calls_routine` (`native/src/library.rs`) | the same branch, the same "or" |
| `can_call_routine` (`llvm/src/emit/library.rs`) | cannot know the description: for a literal it asks `is_dli_call(name).is_some()`, joined by "or". Without it the compiled program never asks for a literal |

- A program, an entry point or a class extension of that name is called in place of DL/I. `finds_routine` and `is_no_program` ask that before, and its arguments are looked at whole, as for every program.
- Where the rule does not hold, the arguments are looked at whole, as for any program which is not there.
- What is left out is only the look at the bytes of arguments BY REFERENCE and BY CONTENT. Subscripts, `OCCURS DEPENDING ON` and arguments BY VALUE are looked at as before every CALL. A copy for BY CONTENT is a MOVE before the CALL: undefined bytes stop it there, unknown ones go with it into the copy ([mf-library-memory.md](mf-library-memory.md#the-order-before-a-routine)).
- With the rule nothing is forgotten in advance: `forget_called` is not done for a routine. `bytes_mut` of both `Executes` calls `defines` for exactly the bytes put.

### The accessor

| Where | What |
| --- | --- |
| `Executes` (`exec.rs`) | `argument_bytes(range, name)`, which gives a copy of these bytes or the problem. No default: both must have it |
| `interp/src/dli.rs` | `Machine::argument_bytes(range, name)`, its text as `Problem::Text` |
| `native/src/dli.rs` | `ctx.undefined.argument_bytes(range.start as *const u8, range.len(), name, ctx.policy())`. An item, an AIB and a mask of a PCB are all at their address there, and the marks are kept by address, so one accessor serves the three |

- `sent` stays for `EXEC DLI` only: it takes the place of a command, and a CALL has none (`command: None`).
- `call_dli` gets each argument as its range and its name: a small structure `Given { range, name }`, where the name is that of the item in the CALL (`A(1:9)`). In `call.rs` nobody calls `bytes`: all reads go through `argument_bytes`. `segment_data` stays for `command.rs`.
- Each byte is asked for once in a call: after the two bytes LL the next read begins behind them. An accepted point (`unguaranteed`) counts its uses, and its warning tells the number.
- **The count** before the function is an argument as well: `call_dli` gets it as `Option<(Given, &Kind)>` with the range of the item alone, not up to the end of its record. It asks for these bytes, then `statements::integer_of` reads the number. Neither way evaluates the item before.
- **Interface of compiled programs**: `cbl_dli_call(ctx, name, len, ptrs, lens, names, count, kind)`. `names` has for each argument the number of its text (`self.text(&a.place.name)`), as `cbl_mq_call` gets them. `kind` is the number of the kind of the first argument if that is the count, which then is the first of the `count` arguments with the length of its item; else `u32::MAX`. The emitter does not evaluate the count (no `self.evaluate`, no handle of a number). What tells a count is its kind, in both ways: a number which is not zoned, packed or decimal.

### What each parameter gives and gets

`n of` means: the first n bytes, or as many as the argument has if it is shorter. An argument goes up to the end of its record.

| Parameter | Asked for | Written | Page |
| --- | --- | --- | --- |
| count | its item | - | IMS10 47 |
| function | 4 | - | IMS10 47 |
| PCB | nothing: it is found by its address | see [below](#what-a-pcb-gets) | IMS13 12, 113 |
| AIB | AIBID 0-7, AIBLEN 8-11, AIBRSNM1 20-27; AIBOALEN 44-47 if the CALL has a third argument and the function is not `XRST`, `SYNC` or `ROLL`. Not AIBSFUNC 12-19 nor the reserved fields | AIBRETRN 64-67 always; AIBREASN 68-71 with the statuses blank, `GA`, `GK` and where no PCB has the name; AIBRSA1 76-79 if a PCB has the name; AIBOAUSE 48-51 if data was given | IMS13 6-8, 12, 78; IMS10 59, 60 |
| segment search argument | see [below](#a-segment-search-argument) | - | IMS10 67 |

- AIBLEN is asked for because it "must contain the actual length"; its value is not judged. AIBOALEN "is not used during the XRST call" (IMS13 78). `SYNC` and `ROLL` have no I/O area (IMS13 76, 68).
- Where no PCB has the name in AIBRSNM1, AIBOALEN is not asked for: the call ends with X'104' and X'208'.
- After another status AIBRETRN has X'900' and AIBREASN stays as it was, so also not known.

| Function | Asked for | Written | First effect | Page |
| --- | --- | --- | --- | --- |
| DB PCB: `GU` `GHU` `GN` `GHN` `GNP` `GHNP` | the SSAs. The I/O area is output only | the segments given, if one is found; nothing with `GE`, `GB`, `GP` | `get` | IMS13 12 |
| DB PCB: `ISRT` | the SSAs; then from the start of the area each segment inserted, one behind the other: as many bytes as the DBD has, or for a variable length the first 2 and then as many as they tell | - | `insert` | IMS10 66 |
| DB PCB: `REPL` | the SSAs; then for each segment held the same, but of one with the command code N only the 2 bytes of a variable length, which tell where the next begins | - | `replace` | IMS13 33 |
| DB PCB: `DLET` | the SSA; then the segment which is deleted, at its place in the area | - | `delete` | IMS13 8, 9; MC6 1027 |
| I/O PCB: `GU`, `GN` | nothing. The I/O area is output only | LL bytes of the message segment | `get_message` | IMS10 215 |
| I/O or alternate PCB: `ISRT` | LL (2), then the bytes up to LL, with ZZ; MODNAME, 8 of | - | `insert_message` | IMS13 113 |
| the same: `PURG` | without an area nothing; else as `ISRT` | - | `purge_message` | IMS13 116 |
| alternate PCB: `CHNG` | the destination, 8 of | - | `change` | IMS13 88 |
| `CHKP`, basic | the ID, 8 of, also where the description has `messages` | with `messages` the next message | `dli_commit` | IMS13 39 |
| `CHKP`, symbolic | the ID, 8 of; each area length behind it, 4 of. Not the first length ("no longer used"), not the areas | - | `dli_commit` | IMS13 40 |
| `XRST` | the area, 14 of; each area length behind it, 4 of. Not the first length, not the areas | nothing ("IMS does not change the area") | `restarted` | IMS13 78, 79 |
| `LOG` | LL (2), then the bytes up to LL, with ZZ and the code | - | the line | IMS13 63, 64 |
| `DEQ` | 1 | - | - | IMS13 7 |
| `ROLB` | nothing. The I/O area is output only | the first segment of the message | `roll_back` | IMS13 67, 68 |
| `SYNC`, `ROLL`; a function which this PCB does not have (`AD`); a function which is refused by name | nothing of the arguments behind the PCB | - | `dli_commit` | IMS13 68, 76 |
| any, if `[[ims.status]]` has entries | for a DB PCB also 8 of each SSA, before all else | the status | the count of the entry | ours |

- **An area which is only saved is not asked for.** The pages call the areas of `CHKP` and `XRST` input, but nothing of them is used: a checkpoint does not outlive the run here, and a restart is refused.
- **`DLET` asks for the segment** because its page calls the area input with the held segment in it, and MC6 has the status `DA` for a `DLET` which "tried to modify the key field". That we do not compare the key is a known limit; the unknown bytes would decide it.
  - The segment is the first one held, or that of the type which the SSA names, as `delete` finds it. Its place is behind the segments held before it, and the lengths are those of the data held, so no length is read from the area.
  - What of it lies behind the end of the argument is not asked for.
  - With nothing held, or a type which was not retrieved, nothing is asked for: `delete` answers.
- **`DLET` without an I/O area** is refused as the others are: `DLET needs an I/O area`. The format has it as a required argument (IMS13 8).

### A segment search argument

`ssas` goes through an argument from the left and asks for each part when it comes to it. Behind the part which ends the argument nothing is asked for.

| Part | Asked for | Ends with a status |
| --- | --- | --- |
| segment name | 8, if the argument has them | `AC`, not in the DBD or shorter |
| byte 9 | 1, if the argument goes on. A blank ends it, `*` begins command codes, `(` a qualification | `AJ`, another one |
| each command code | 1, up to a blank, a `(` or the end of the argument; behind `Q` the letter, 1 more | `AJ`; `GL` for the letter |
| behind `(` with the command code C (IMS13 215) | the keys from the root down to this segment, as long as the DBD has them; then 1 for `)` | `AJ` |
| behind `(` without C: field name | 8 | `AK` |
| operator | 2 | `AJ` |
| value | as long as the field in the DBD | `AJ`, shorter |
| behind it | 1: `)` ends the argument; `*` `&` `+` `\|` begin another test; `#` is refused | `AJ` |

- Where a part does not fit into the argument, its status comes without asking for the rest.
- A status which is settled ends the call at once, so later parts, later SSAs and the area are not asked for: `AC`, `AK`, `AJ`, `GL` of `ssas`; `AH` of `ISRT` without SSA; `AJ` of `DLET` and `REPL` with a qualified one; `DJ` of `REPL` and `DLET`, as no segment is held and so no byte belongs to one.
- `AM`, `V1` and the statuses which `insert`, `replace` and `delete` find come after the area was asked for, also the `AJ` of `ISRT` with a qualified last SSA: no page tells that IMS looks at PROCOPT before the area, which the program has to fill in any case. `V1` for an area which is shorter than the segment comes when the length is known, without the rest.

### What a PCB gets

`field(p, range)` of `Pcbs` gives a part of a mask, and each place which writes names its part; none gives the whole mask (`mask`), as `bytes_mut` makes known all it gives. `EXEC DLI` uses the same places.

| Place | Bytes, from 0 |
| --- | --- |
| `set_status` | 10-11 |
| `set_feedback`, DB PCB: level, segment, length of the key, key | 8-9, 20-27, 28-31, 36 on as long as the key |
| `get_message`, I/O PCB: terminal; date; time; number; MOD name; user; group; extended date; extended time | 0-7; 12-15; 16-19; 20-23; 24-31; 32-39; 40-47; 48-51; 52-57 |
| `change` | 0-7 |

A mask is known when the program starts (`first_mask`). Only a program which moves unknown bytes into it itself sees a difference: a field which DL/I does not write stays unknown.

### The order of a call

1. RETURNING (`UCA040`), the fields of the EIB, the places of the arguments, in `Machine::call_dli` and in the code of `dli_call` of the emitter.
2. The count and its value; at least two arguments.
3. The function.
4. The PCB by its address; or the AIB: 128 bytes at least, AIBID, AIBLEN, AIBRSNM1, the PCB with this name, AIBOALEN. The address for AIBRSA1 is found here, so that no refusal is left behind the call.
5. `[[ims.status]]`: the names of the SSAs, then a status from there.
6. A function which is refused by name; an I/O area which is missing.
7. The SSAs, from the left.
8. The I/O area, then MODNAME; the ID, then the area lengths.
9. The effect, then what is written.

`PURG` with an I/O area does two things, so its order is written out: text and MODNAME are read, then `purge_message`, then `insert_message`. So an LL which is wrong, or a byte which is not known, ends the run before the finished message of an express PCB goes out. `CHKP` with `messages` reads its ID before `dli_commit`.

### What is refused

| Words | Where |
| --- | --- |
| `<item> is used, but …`, with the reason of the first such byte | `argument_bytes`, in 2 to 8 |
| `DLET needs an I/O area` | `dli_call`, in 6 |
| `the I/O area of PURG does not start with its length LL, from 4 to <n>` | `message_text`, before the message goes out |

The way out of the first is to give the bytes a value: `MOVE SPACES TO` the area before it is filled. All other refusals of `call.rs` keep their words.

### What the guide tells

A section "An I/O area which is filled in part" below "IMS" in `docs/using/input/README.md` (en, zh, ja), and one sentence with its link in `docs/execution/dli.md` below "Calls and commands". It has the rule in one paragraph, this program with its description, and the table of results:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLIES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT TEXTS ASSIGN TO TEXTS.
       DATA DIVISION.
       FILE SECTION.
       FD TEXTS RECORDING MODE V
           RECORD VARYING FROM 5 TO 40 DEPENDING ON REC-LEN.
       01 OUT-SEG.
          05 OUT-LL PIC S9(4) COMP.
          05 OUT-ZZ PIC XX.
          05 OUT-TEXT PIC X(36).
       WORKING-STORAGE SECTION.
       01 REC-LEN PIC 9(4) COMP.
       01 GET-UNIQUE PIC X(4) VALUE 'GU'.
       01 INSERT-SEG PIC X(4) VALUE 'ISRT'.
       LINKAGE SECTION.
       01 IO-PCB PIC X(64).
       01 PRINTER-PCB PIC X(12).
       PROCEDURE DIVISION USING IO-PCB PRINTER-PCB.
           OPEN OUTPUT TEXTS
           MOVE 9 TO REC-LEN OUT-LL
           MOVE LOW-VALUES TO OUT-ZZ
           MOVE 'HELLO' TO OUT-TEXT
           WRITE OUT-SEG
           CLOSE TEXTS
           OPEN INPUT TEXTS
           READ TEXTS
           CALL 'CBLTDLI' USING INSERT-SEG PRINTER-PCB OUT-SEG
           CALL 'CBLTDLI' USING GET-UNIQUE IO-PCB OUT-SEG
           DISPLAY OUT-TEXT(1:3)
           GOBACK.
```

```toml
format = 1
now = 2024-12-31T08:30:05.25+01:00
files = { TEXTS = "texts.dat" }

[ims]
[[ims.pcbs]]
type = "io"
[[ims.pcbs]]
type = "alternate"
name = "PRINTER"
destination = "PRINTER1"
[[ims.messages]]
terminal = "LTERM1"
text = "YES"
```

| In the program | Older versions | Now |
| --- | --- | --- |
| the example | ends at `ISRT`: `OUT-SEG is used, but READ left it undefined` | `YES`, `DL/I message to PRINTER1: 'HELLO'` |
| the example with `DISPLAY OUT-TEXT` before `GOBACK` | ends at `ISRT` | `YES`, then the run ends there: the message has 3 characters, and the last 31 of `OUT-TEXT` have no value. `MOVE SPACES TO OUT-SEG` before `GU` gives them one |
| `PURG` with an I/O area whose LL is wrong, and an express PCB | the finished message goes out, then the run ends | the run ends, nothing goes out |
| `DLET` without an I/O area | the program crashes | `DLET needs an I/O area` |
| unknown bytes which the program moved into a field of a PCB that DL/I does not set, looked at after `EXEC DLI` | shown as `x"00"` | the run ends at the look |

A test takes the program and the description from each of the three pages, and runs it as it is, with the `DISPLAY` and with the way out, in `run` and compiled.

These tell of the same and change with it: `docs/translation/native.md` (en, zh, ja), the paragraph on `CALL 'CBLTDLI'` and the row of `cbl_dli_call`; [mf-library-memory.md](mf-library-memory.md), the table of the accessor, "it is left out only where", and the known limit which names DL/I; the comments of `is_routine`, `calls_routine`, `can_call_routine`, `check_known_given` and `cbl_calls_routine`.

### Tests

`apps/cobaltite-cli/tests/dli_cases.txt` has the programs, in the form of `library/mod.rs` (free format, `--- input` for the description, `--- out`, `--- told`; `java refused`), and `dli_cases` in `dli_cases.rs` runs each with `run` and compiled, and has Java refuse it. `cases()` of `library/mod.rs` takes the names of its files, and the body of `library_cases` which runs a case in both ways moves there. `rows_and_programs` compares table and programs in both directions; `COBALTITE_CASES` selects, and [README.md](README.md#running-single-cases) lists the test.

- A case `dli-041-read` is one of the row DLI-041. "Both kinds" in a row means two cases: `-read`, for IBM, where the bytes behind are the undefined rest of a record after a shorter READ; and `-memory`, for Micro Focus, where they are new memory of `CBL_ALLOC_MEM` (`UCA072`).
- In the rows before DLI-120 A is an item of 40 bytes (an AIB: 128) with only the bytes named known. The PSB has the I/O PCB, an express alternate PCB to PRINTER1, a modifiable one and a DB PCB with PROCOPT=AP. The database has CUST (6 bytes, key CUSTNO 1-3), under it ORDER (5, key ORDNO 1-2) and NOTE (4 to 12, variable), with the records 001AAA, 01xxx, NOTE-1 and 002BBB.
- A refused row checks that nothing is on the standard output but what stood there before the CALL.
- The rows from DLI-120 on are about [hold, place and parentage](#hold-the-place-of-a-new-segment-and-parentage). Their programs are in the same file and run by the same test, each with a description of its own: the rules of insertion, equal keys, `HDAM` or two PCBs. All bytes are known in them but in DLI-133.

## Hold, the place of a new segment, and parentage

For both CALLs and for `EXEC DLI`, in every dialect which executes them: no rule asks for the dialect. `Session` in `exec.rs` is the only place which answers these questions; `call_dli`, `ssas` and the signatures of `Executes` have no part in them.

### What a PCB has established

`Position`, one for each PCB:

| Field | Changed by |
| --- | --- |
| `path`, `cursor` | as now; `ISRT` puts the position right behind the new segment (IMS10 p. 87) |
| `held` | set by a Get Hold (each `GU`, `GN`, `GNP` of `EXEC DLI` is one); emptied by `release` and by `delete`; a segment which another PCB deletes leaves it |
| `parentage` | set by `GU`, `GN`, and by `P` or `SETPARENT`; ended by an unsuccessful `GU` or `GN`, by the delete of the parent, and by `insert`, below |
| `parent_by_code: bool`, new | `P` or `SETPARENT` set `parentage`. Set wherever `get` sets `parentage`; false in `default()` |

### Hold for REPL and DLET

1. A call with a DB PCB other than `REPL` and `DLET` calls `release(p)`, which empties `held`: in `dli_call` once, before the `match`, behind the statuses of the description and the functions which are not there. So also a call which is then rejected (AC, AH, AJ, AK, AM) ends the hold.
2. `dli_database` does the same for each command but `Replace` and `Delete`. The two `held.clear()` in `get` and `insert` go.
3. `replace` no longer takes `held`, it reads it. Whatever its status, a call leaves the segments held.
4. After `replace` a **command** calls `release(p)`: one `REPL` for each Get.
5. `delete` takes `held` as now: after a `DLET` nothing is held.

So the second `REPL` asks for the bytes of the segments still held, as the table of [the functions](#what-each-parameter-gives-and-gets) has it. `release` comes before the arguments are asked for; a byte which is not known ends the run, so nobody sees that the hold is gone.

### The place of a new segment (`insert`, `place`)

The rule for each inserted segment is that of `insert` of the description (RULES of the DBD, `LAST` if it is not there), after its own command code or option:

| `insert` | none | `F`, `FIRST` | `L`, `LAST` |
| --- | --- | --- | --- |
| first | first | first | **last** |
| last | last | last | last |
| here | here, as now | **first** | **last** |

- First and last are among all twins if the segment has no key, else among those with an equal key. With a unique key the key alone decides, and the code changes nothing (IMS13 p. 27).
- `F` and `L` in one search argument of an inserted segment whose key is not unique, or which has none: refused, `UDL005`. It is asked for all inserted segments before the first one is inserted.
- `F` and `L` of a segment above the inserted ones belong to the search for the parent and stay as they are (`ILLNESS*L`, IMS13 p. 219).
- **A root of `HDAM`, `PHDAM` or `DEDB`** (`random`): if roots with an equal key are there, or it has no key, the table holds among them: first is before the first of these, last is behind the last. `here` is the place of the position if that is at one of them, else before the first (IMS13 p. 28). A key which nobody has goes to the end, as now. `has_new_roots` is set in each case, so going on to another root is refused as now.

### Parentage

1. `insert`, when it has inserted: if there is a parentage, `parent_by_code` is false and the first new segment is not under the parent (`Tree::is_under`), `parentage` becomes none. `II`, `GE`, `V1` and every other status insert nothing and change no parentage.
2. `get` with `GNP` and search arguments takes the segments above the search from the tree, from the root down to the parent, and not from `path`: after an `ISRT` elsewhere `path` is that of the new segment, which is another one or too short.

### ISRT without a search argument

`AH`, not `AJ`, in `dli_call`: before the I/O area is asked for, and the position stays.

### Why so

- **Any other call ends the hold, also a rejected one.** "IMS rejects the DLET call if the preceding call for the PCB was not a Get Hold, REPL, or DLET call" (IMS13 pp. 8-9); "if you do not issue intervening calls to the same PCB" (p. 15).
- **A `REPL` which ended with `DA`, `V1`, `AC` or `AJ` does not end it.** The preceding call is then a `REPL`, which the sentence of p. 9 allows, and `REPL` never changes the position (IMS10 pp. 87, 89). So the corrected `REPL` works.
- **A second `DLET` is `DJ`**: "multiple REPL calls or a DLET call following a REPL call are valid, but multiple DLET calls are not" (MC6 p. 1028). That sentence wins over "more than one REPL or DLET call" of IMS13 p. 15.
- **`EXEC DLI` keeps one `REPL` and one `DLET` for each Get** (HLPI pp. 36, 61, 62), though both use `replace`.
- **`F` does not override `LAST`, and does not stop either.** IMS13 p. 28 names what each code overrides: `F` only HERE. Page 232 says of `R` that it "overrides all insert rules, including LAST", and IMS10 p. 343 the same of `GETFIRST`, which `F` is not said to do. `LAST` is the default of the description, so `F` with it is common: it goes on as before. HLPI p. 57 allows `FIRST` only with HERE and gives no status; p. 54 lets RULES decide.
- **HERE is not decided here.** IMS13 p. 27 can be read as before or behind the segment of the position. The place is as before, and no row calls it right.
- **Parentage of `P` stays after `ISRT`.** IMS13 p. 222, the page of `P`: it "is not affected by ISRT, DLET, or REPL calls". Page 18 speaks of parentage in general.
- **After such an `ISRT`, `GNP` goes on from the new segment**, as that is the position (IMS10 p. 87). Page 17 of IMS13 names only `GU`, `GN` and `GNP` as calls which establish it; the page about the position after `ISRT` wins.

### The point UDL005

| Point | Name, class | Where | Words of the place | What to write instead |
| --- | --- | --- | --- | --- |
| `UDL005` | `unspecified.dli.first-and-last-of-insert`, unknown | `insert`, before anything is inserted | `not supported: ISRT of {segment} with the command codes F and L together, as no manual tells which of them counts` | Only one of them |

No level accepts it. `EXEC DLI` cannot reach it.

### What changes for programs

| Rule | Who is affected | Before | Now | What to do |
| --- | --- | --- | --- | --- |
| `REPL` or `DLET` after a `REPL` | Expects `DJ` there | `DJ`, and the database unchanged | Blanks, and the change is made | Test the first status; leave out the second call |
| `REPL` or `DLET` after a call which was rejected | Get Hold, then a call with a wrong search argument, `AM` or `AH`, then `REPL` | Blanks | `DJ` | Get Hold again before `REPL` |
| `F`, `L`, `FIRST`, `LAST` of `ISRT` | Segments with `insert = "here"`, or `L` with `"first"` | The code was not used, without a word | First or last | Leave the code out for the old order |
| Roots of `HDAM`, `PHDAM`, `DEDB` with equal keys | `insert = "first"` or `"here"`, or `F` | The last one | The first one | `insert = "last"` |
| `F` and `L` together | `ISRT` | Not used | Stops, `UDL005` | One of them |
| Parentage | `GNP` after an `ISRT` of a segment which is not under the parent | The next one under the old parent, or `GE` | `GP`; with `EXEC DLI` the program ends, as it does not get `GP` | `GU` or `GN` again, or `P` or `SETPARENT` at the parent |
| `GNP` with search arguments after `P` and an `ISRT` elsewhere | - | A wrong key and level in the PCB, or a crash | Those of the segment | - |
| `ISRT` without a search argument | Tests `AJ` | `AJ` | `AH` | Test `AH` |

### What the guide tells of it

- `docs/execution/dli.md` (en, zh, ja): the table above as a section of its own with an example for each row that stops or gives another status; under "How it works" the lines on `REPL` and `DLET`, on parentage and on roots; in "The description" what `insert` does with the command codes.
- `docs/using/other-results.md`: one line, with a link there. `docs/unspecified-behaviour.md` and its inventory: a row; `docs/evidence/cics-mq.md`: the search. `Unspecified.java` is generated anew.

## Known limits

- An area which is too short for what `GU`, `CHKP` or `ROLB` gives is refused after their effect: the commit or `DL/I ROLB` is on the output already. So is an area which is missing for `GU` and `GN` of the I/O PCB. No unknown bytes take part in it.
- `DLET` with a changed key does not give `DA` (MC6 1027).
- `CHNG` with an options list (IMS13 89) is executed as if it were not there. `CALL 'CBLTDLI' USING` with `ROLL` alone, which is its format (IMS13 68), is refused for the missing PCB. `OMITTED` for MODNAME gives an empty name.
- An item of a file record passed to DL/I is refused before the run where a program of the run takes the address of an item of LINKAGE (`undefined::refused_calls`), though DL/I keeps no address. An item of WORKING-STORAGE is the way out.
- The place with `insert = "here"` rests on one sentence which can be read in two ways.
- After a path call, `DLET` of one segment ends the hold of the others too; no page speaks of a `REPL` then.
- `QUERY` and `RETRIEVE` of `EXEC DLI` between a Get and `REPL` do not end the hold, though HLPI p. 61 speaks of any command. Not yet.
- `ISRT` without a search argument and without the I in PROCOPT is `AH`; which of `AH` and `AM` comes first no page tells.
- A status which the description forces for a call changes neither hold nor position.
