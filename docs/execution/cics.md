# Executing programs with EXEC CICS

How `cobaltite run` executes programs with `EXEC CICS` without a CICS.

Related: [input](../using/input/README.md) · [dli](dli.md) · [precompilers](precompilers.md) · [compatibility](../dialects/compatibility/README.md) · [all docs](../README.md)

A program with `EXEC CICS` is executed as a task, without a CICS, and so are the tasks which it starts with `START`, one
after the other. What CICS would give it is in a
[description of its input](../using/input/README.md), in the table `cics`, and what goes out of the task is written to the standard
output. What the description does not have is an error which names it, never a guess.

![Tasks of EXEC CICS, without a CICS](cics-tasks.svg)

The task model: the table `cics` gives what CICS would give, one task runs at a time, and what it writes, sends, starts or returns goes to the standard output. Tasks which `START` started run after it, in the order of [Time and tasks](#time-and-tasks).

```
cobaltite run --input inquiry.toml INQUIRY.cbl PRICES.cbl
```

```toml
format = 1
now = 2024-12-31T08:30:05+01:00       # for ASKTIME, EIBDATE and EIBTIME

[cics]
transaction = "CU01"                  # EIBTRNID
terminal = "T001"                     # EIBTRMID
task = 42                             # EIBTASKN
commarea = { value = "0042" }         # without it EIBCALEN is 0

[[cics.files]]
name = "CUST"
key = { start = 1, length = 4 }
record-length = 20
records = ["0042SMITH           "]

[[cics.input]]
aid = "PF3"
```

Each of these is only needed if the program uses it. What was not used is reported at the end, as for the
rest of a description. The evidence is the API reference and the programming guide of CICS Transaction Server for z/OS. Nothing
was compared with a CICS.

## The description

Characters are a text, `{ hex = "00FF" }`, or a list of these, one after the other.

| In `cics` | |
| --- | --- |
| `transaction`, `terminal`, `task` | for the EIB |
| `ccsid` | the CCSID of the region, LOCALCCSID, for `FROMCCSID`, `INTOCCSID`, `FROMCODEPAGE`, `INTOCODEPAGE` and `CCSID` of containers; a command which needs it while it is not set is refused ([conversion of containers](#conversion-of-containers)) |
| `aid`, `cursor` | the key which started the task, such as `"ENTER"`, `"CLEAR"`, `"PA1"` or `"PF3"`, and the place of the cursor. Without them those of the first `input` |
| `commarea` | `value` with its characters; or `values`, `rest` as for a [parameter](../using/input/README.md#parameters), and `length` if it is shorter than `DFHCOMMAREA` |
| `date-format` | `YYMMDD`, `DDMMYY` or `MMDDYY`: what `FORMATTIME DATE` gives |
| `files` | `name`, `key` with `start` (1 is the first byte) and `length`, `record-length`, `records`; `variable = true` for records of several lengths, of which `record-length` is the longest; `relative = true` and no `key` for relative records, whose `records` are numbered from 1, or are `{ rrn = 5, record = "..." }`; `entry-sequenced = true` and no `key` for an entry-sequenced file, and also `extended = true` for one with extended addressing, whose `records` are each `{ rba = 0, record = "..." }`, and `new-rbas`, the addresses which `WRITE` gives its new records, in order; `rls = true` for a file accessed in RLS mode, whose browses can read for update ([below](#five-options-of-enterprise-developer)) |
| `ts` | the temporary storage queues: `name` and `items`. These are all which there are; `ts = []` if there are none |
| `td` | the transient data queues: `name` and `records` |
| `input` | what each `RECEIVE` gets, in the order of the file: `aid`, `cursor`, and either `text` or `values` for the fields of a map, such as `values = { NAMEI = "BOB" }`, with `map` if it is only for this one |
| `retrieve` | what each `RETRIEVE` of the first task gets: `data`, `rtransid`, `rtermid`, `queue`. `[]` if there is nothing |
| `transactions` | the program of each transaction which `START` or the chain request of CSPG starts, such as `CU09 = "INQ2"`. Those of `[cics.transactions]` in `cobaltite.toml` and of `--transaction` are added, unless the description has the transaction |
| `assign` | what `ASSIGN` gives, by its options: `APPLID = "PROD"`. `CWALENG` and `TWALENG` are also the lengths of what `ADDRESS CWA` and `TWA` give |
| `tctua` | the characters of the TCTUA, for `ADDRESS TCTUA`; without it `TCTUALENG = 0` of `assign` if there is none |
| `load` | what `LOAD` gives, by the names of the programs: `TABLE1 = "..."` |
| `templates` | the document templates of `TEMPLATE` of `DOCUMENT CREATE` and `INSERT`, by their names: `GREET = "Hello, &WHO;!"` |
| `web` | the request to CICS as an HTTP server, which the first task gets: `method`, `path`, `version` such as `"HTTP/1.1"`, `scheme` (`"http"` or `"https"`), `host`, and maybe `port`, `query` (escaped), `headers` as `[{ name = "Accept", value = "text/html" }]` and `body`; or `user = true` and `body` for a message of the USER protocol |
| `mapsets` | the BMS mapsets, by their names: the path of the file of their macros, from the folder of the description, such as `S = "s.bms"`, or `{ path = "..." }` or `{ source = "..." }` with the macros, both with `encoding` for a file which is not UTF-8 (see [The encoding of a mapset](#the-encoding-of-a-mapset)). `SEND MAP` of one of them builds the screen, see [BMS mapsets](#bms-mapsets) |
| `screen` | the lines and columns of the terminal, DEFSCREEN of its `DEFINE TYPETERM`, `[24, 80]` if it is not there, as that page has it (HRMTRHCSDS08) |
| `page` | the page size of `ACCUM`, PAGESIZE of the same definition, also `[24, 80]` if it is not there |
| `paging` | for `PAGING`: `retrieve` and `purge`, the codes of the requests of CSPG, PGRET and PGPURGE of the SIT, which have no default (dfha2_sitparm_descriptions), such as `"P/"` and `"T/"`; `chain` and `copy`, those of PGCHAIN and PGCOPY if the region has them, which follow the rules of PGRET (dfha2_pgchain, dfha2_pgcopy); and `ati`, whether the terminal has ATI, by which CSPG starts by itself at the end of the task (dfhp320). The requests are inputs of `input` with `text` |
| `systems` | the remote systems which `SYSID` can name, as `[[cics.systems]]` with `name`, and their own `files`, `ts` and `td`, to which commands are shipped, and `out-of-service = true` for one whose link is out of service, see [function shipping](#function-shipping); a command for another name than these and the local one, `SYSID` of `assign`, ends with `SYSIDERR`, see [below](#five-options-of-enterprise-developer) |
| `conditions` | commands which end with a condition, see below |

Files and queues also need `recoverable = true` or `false` if the program changes them and then uses
`SYNCPOINT ROLLBACK`.

```toml
[[cics.conditions]]
command = "READ FILE('CUST') ..."     # `...` stands for anything, as for SQL
condition = "NOTOPEN"
resp2 = 60                            # only needed if the program looks at it
repeat = true                         # each time, not only once
```

Such a command does nothing else. A program which `LINK`, `XCTL` or `CALL` starts is executed if it is among the
given sources. Otherwise `[[calls]]` [tells](../using/input/README.md#calls) what it does; with `missing = true` there is `PGMIDERR`.

## What is written

Commands which write, send, start or return something are written in one line, with the values of their options.
Maps have the fields which are not `LOW-VALUES` below them:

```
EXEC CICS SEND MAP('M1') MAPSET('S') CURSOR ERASE
    NAMEL = -0001
    NAMEO = 'SMITH'
EXEC CICS RETURN TRANSID('CU01') COMMAREA('0042')
```

With the macros of its mapset, `SEND MAP` shows the screen instead, as the operator sees it: the lines which have
something on them, numbered from 1, with attribute bytes, nulls and fields with `DRK` as blanks, then where the cursor is:

```
EXEC CICS SEND MAP('M1') MAPSET('S') ERASE
    01| Name: Bob
    02|       here
    cursor 01,08
```

## Commands

| | State |
| --- | --- |
| The EIB, `DFHCOMMAREA`, `DFHRESP`, `DFHVALUE` | ✔ without the fields which are for APPC, such as `EIBSIG` |
| `RESP`, `RESP2`, `NOHANDLE`, `HANDLE CONDITION`, `IGNORE CONDITION`, `HANDLE AID`, `PUSH HANDLE`, `POP HANDLE` | ✔ |
| `ABEND`, `HANDLE ABEND` | ✔ |
| `LINK`, `XCTL`, `RETURN` | ✔ with `COMMAREA` or `CHANNEL`, not both, and not to other systems |
| `READ`, `WRITE`, `REWRITE`, `DELETE`, `UNLOCK`, `STARTBR`, `READNEXT`, `READPREV`, `RESETBR`, `ENDBR` | ✔ for key-sequenced files, with `RRN` for relative records, and with `RBA` or `XRBA` for entry-sequenced files, where `WRITE` takes the next address of `new-rbas`; `TOKEN` with `READ`, `REWRITE`, `DELETE` and `UNLOCK`, and with `READNEXT` and `READPREV` of a file with `rls = true` (`INVREQ` 54 without it). `DATASET` is `FILE`, "supported by the translator as a synonym for FILE" (SET FILE of the system programming reference) |
| `READQ`, `WRITEQ`, `DELETEQ` for `TS` and `TD` | ✔ also `SET` of `READQ` |
| `SEND` and `RECEIVE`, also `TEXT`, `MAP` and `CONTROL` | ✔ `SEND MAP` builds the screen from the macros of the mapset if the description has them ([BMS mapsets](#bms-mapsets)), else what a map looks like on the screen is not known; `ACCUM` and `PAGING` for maps only with them; `PURGE MESSAGE` |
| `START`, `RETRIEVE` | ✔ also `START CHANNEL`, not `RETRIEVE SET`; the task is executed after this one if `transactions` has its program and it is among the sources |
| `ASKTIME`, `FORMATTIME`, `DELAY` | ✔ not `DATESTRING` and `DAYCOUNT` |
| `CANCEL` | ✔ `REQID` of `START` |
| `LOAD`, `RELEASE` | ✔ of `load` of the description, not `ENTRY` |
| `SPOOLOPEN OUTPUT`, `SPOOLWRITE`, `SPOOLCLOSE` | ✔ not `OUTDESCR`; not `SPOOLOPEN INPUT` and `SPOOLREAD`, which Enterprise Developer does not support either (HRRHCAPIAS1Y, AS28) |
| `DOCUMENT CREATE`, `INSERT`, `SET`, `RETRIEVE`, `DELETE` | ✔ with templates and symbols; not `DOCSIZE`, the code pages, and `RETRIEVE` without `DATAONLY` (HRRHCAPIAD1C to AD1G) |
| `WEB EXTRACT`, `READ`, `STARTBROWSE`, `READNEXT`, `ENDBROWSE`, `RECEIVE`, `SEND`, `WRITE HTTPHEADER`, `RETRIEVE`, `PARSE URL` | ✔ of CICS as an HTTP server; not those of CICS as an HTTP client, the conversions of code pages, `DOCSTATUS` and forms of multipart/form-data (HRRHCAPIAW0A to AW0W, HRRHCAPISE0I) |
| `SYNCPOINT`, `ENQ`, `DEQ`, `ASSIGN` | ✔ |
| `GETMAIN`, `FREEMAIN` | ✔ |
| `ADDRESS` | ✔ not `ACEE` |
| `PUT`, `GET`, `MOVE` and `DELETE CONTAINER` of channels | ✔ without conversion, except between the UTF-16 CCSIDs 1200, 1201 and 1202: `FROMCCSID`, `INTOCCSID`, `FROMCODEPAGE`, `INTOCODEPAGE`, `CONVERTST(NOCONVERT)` and `CCSID`, but not `PREPEND` ([conversion of containers](#conversion-of-containers)) |
| `DELETE CHANNEL`, browsing containers, containers of BTS, and all others | ✘ |

Commands and options which are not supported are refused by name before anything is executed. Translating to Java
refuses `EXEC CICS`.

## Translator options

Options of the CICS translator are executed where they change what a program does: `LINKAGE` and `NOLINKAGE`, `NOLENGTH`, and `FUNCTION` of `CICSECM`. The others that would change it are refused, each with its page. Options that only affect the listing, the messages or EDF have no effect.

Where the options are written:

- IBM: `CBL XOPTS(...)` for the separate translator and `CBL CICS('...')` for the integrated one. The integrated translator does not accept `XOPTS` (CICS TS 5.3 Application Programming Guide SC34-7401-00, pp. 79-80, 95). Both forms take the same options; when an option is given more than once, the last one counts (p. 96).
- Micro Focus: the directive `CICSECM(...)` of Enterprise Developer, only from outside the source (`cobol.dir`, `--directives`, `directives` of a project). In `$SET` it is refused, as its page has "$SET: なし" (HRCDRHCDIR9K of Enterprise Developer 11.0). `NOCICSECM` is the default; given later from outside the source, it undoes an earlier `CICSECM(LINKAGE=NO)`, for example one from `cobol.dir`.
- `EXEC CICS` is executed with any of these, and also without them, just as it runs without the compiler option `CICS`.
- IBM `CICS('NOLINKAGE')` followed by `NOCICS` keeps `NOLINKAGE`. With `NOCICS` the compiler diagnoses and discards CICS statements and does not run the integrated translator (Enterprise COBOL 6.4 Programming Guide SC27-8714-03, pp. 352, 499), so the suboptions would go nowhere. Cobaltite executes `EXEC CICS` all the same, as if the separate translator had run with the options given. The guide does not say that `NOCICS` drops suboptions given before.

| Option | Here |
| --- | --- |
| `LINKAGE`, `LIN` (p. 89); `LINKAGE=YES`, `LINK=Y` (HRCORHCPRE04) | ✔ the default: the names of the EIB are there, and `DFHCOMMAREA` is the first parameter |
| `NOLINKAGE` (p. 91); `LINKAGE=NO`, `LINK=N` (HRCORHCPRE04) | ✔ the translator declares neither the EIB nor `DFHCOMMAREA`. The program declares its own records and reaches them with `ADDRESS EIB` and `ADDRESS COMMAREA` |
| `LENGTH` (p. 89) | ✔ the default: a command that leaves out `LENGTH` gets the length of its data area |
| `NOLENGTH` (p. 91) | ✔ a command that leaves out `LENGTH` but has a data area is refused, see [below](#nolength) |
| `FUNCTION=NOOP` (HRCORHCPRE02) | ✔ a command that Enterprise Developer does not support is a comment and does nothing, see [below](#function-and-option-of-cicsecm) |
| `FUNCTION=ABEND` (HRCORHCPRE02); abend code `FUNC` (HCOMCMDEVES009) | ✔ a command that Enterprise Developer does not support abends with `FUNC` when it is executed |
| `OPTION=NOOP`, `IGNORE`, `ABEND` (HRCORHCPRE05) | ✔ taken, without effect: no page names an option of a supported command that it governs, and the options the pages do not list are refused for Micro Focus, see [below](#function-and-option-of-cicsecm) |
| `DLI` (p. 87); `EXECDLI` (GUID-32A6B455) | ✔ `EXEC DLI` is executed with or without them |
| `SP`, `FEPI` (pp. 88, 94) | ✔ no effect: they only let the translator accept the system commands and the FEPI commands, which are refused here anyway |
| `HIDE=nnnn`, `SEVERITY=nnnnX` (HRCORHCPRE03, HRCORHCPRE06) | ✔ no effect: they only change messages, and whatever the preprocessor rejects is refused here anyway |
| `APOST`, `QUOTE`, `CBLCARD`, `COBOL2`, `COBOL3`, `DEBUG`, `EDF`, `FLAG`, `LINECOUNT`, `NATLANG`, `NUM`, `OPTIONS`, `SEQ`, `SOURCE`, `SPACE`, `SPIE`, `VBREF`, `XREF`, with their abbreviations and the `NO` forms the guide gives (pp. 86-94); `EXCI=NO` | ✔ no effect |
| `OPT`, `NOOPT`: not in the guide of 5.3, but in the CICS/MVS 2.1.2 Application Programmer's Reference (SC33-0512-1, 1991, p. 15) | ✔ no effect: `OPT` only makes the translator generate `SERVICE RELOAD` statements for the EIB and `DFHCOMMAREA`, for the optimizing compiler |
| `SYSEIB` (p. 94) | ✘ commands would not update the EIB of the program and would act as with `NOHANDLE` |
| `EXCI` (p. 88); `EXCI=YES` (HRCORHCPRE07) | ✘ the commands of the External CICS Interface, for batch programs |
| `CPSM` (p. 87) | ✘ `EXEC CPSM` |
| options for other languages (`GRAPHIC`, `MARGINS`, `LEASM`, `PROLOG`, `GDS`), `DBCS`, and names the pages do not have | ✘ |

What `NOLINKAGE` and `LINKAGE=NO` require:

- A name of the EIB, such as `EIBCALEN`, that the program does not declare is refused, because the translator does not declare it then.
- A program with parameters is refused when CICS enters it: as the program of the transaction, by `LINK` or by `XCTL`. CICS passes the EIB and the COMMAREA as its first two parameters then (pp. 89, 91), and Cobaltite does not do this. The program can reach them with `ADDRESS EIB` and `ADDRESS COMMAREA`.
- A program reached by `CALL` gets the arguments of its caller as they are, because the translator added nothing to its `USING` phrase.
- In the data flow (the call graph and its findings), `USING DFHEIBLK DFHCOMMAREA` in the header gets the COMMAREA of `LINK` in `DFHCOMMAREA`, the second parameter. A program without it in the header gets none.

What a program reads of the EIB through records of its own is found by where it is in the EIB, not by its name, with `LINKAGE` as with `NOLINKAGE`. The description of the input has to give those fields, as for the names of the EIB.

- A record of the LINKAGE SECTION gets the address of the EIB with `ADDRESS EIB(ADDRESS OF record)`, or with `ADDRESS EIB(pointer)` and then `SET ADDRESS OF record TO pointer` (CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 38-39).
- Each name in such a record uses the fields of the EIB that its bytes cover; in a table, those of the whole table.
- Refused, as which fields are read cannot be told: the pointer used in any other way (moved, passed, compared; in the LINKAGE SECTION, GLOBAL or EXTERNAL), also through an item that redefines it, `ADDRESS OF` such a record used in any other way, such a record GLOBAL or EXTERNAL, and `DFHEIBLK` of the translator as a whole other than as an argument that `CALL` passes BY REFERENCE.
- A program that gets the EIB, or a field of it, as an argument that `CALL` passes BY REFERENCE is checked at the call. What it reads through that parameter, by position in the EIB, has to be in the description. This holds for a program for CICS with `NOLINKAGE` and a `DFHEIBLK` of its own, and for a program that is not for CICS.
  - The whole EIB: `USING DFHEIBLK`, or a record over the EIB from its first byte.
  - One field, or a part that starts at a field: `USING EIBTRNID`, `DFHEIBLK(9:4)`. Its bytes are counted from that field on, so a parameter longer than the field also needs the fields after it (8 bytes from `EIBTRNID` need `EIBTASKN` too).
  - Refused at the call: a part that does not start at a field, such as `DFHEIBLK(10:3)` or `EIBTRNID(2:3)`, when the bytes that the program reads through the parameter are known. Where they cannot be told (next item), such a part is not refused but needs all the fields.
  - All the fields of the EIB, wherever the argument starts, where what is read cannot be told: a GLOBAL parameter, as programs that the program contains read it, and a parameter whose address the program takes, as from there it reaches the fields before it too (`SET ... DOWN BY 8` from `EIBTRNID` is `EIBTIME`). Subscripts and reference modification do not reach outside their item, as they are always checked.
- Refused when it runs: the EIB, a field or any part of it, passed BY REFERENCE to a routine that is not a program of the run, or to a method. What is read there cannot be told, so all the fields would be needed, and some are never known (those for APPC, such as `EIBATT`).
  - `CALL` of a routine of DL/ (`CBLTDLI`, `AIBTDLI`), of the SQLLIB of Pro*COBOL or of unit tests, with the name in a literal or in an item; also a parameter that has the EIB, passed on.
  - `INVOKE` with such an argument, before the method is looked for. `DFHEIBLK` as a whole in `INVOKE` is refused before the run (see above).
  - Not refused: BY CONTENT and BY VALUE, as the routine gets a copy and the caller's use of the field is checked as its own; a `CALL` of a name that is nothing (`missing = true`), which reads nothing and takes `ON EXCEPTION`; runs without CICS.
  - Not refused either: a routine that the description of the input tells of, by `CALL`, `LINK` or `XCTL`. It only sets items and reads none of its arguments, so it needs no field of the EIB: the stand-in of `CALL 'SUB' USING DFHEIBLK DFHCOMMAREA` runs.
  - Refused before the run: an address of the EIB passed as a value. `ADDRESS OF` a field of the EIB anywhere (`BY VALUE ADDRESS OF EIBTRNID`); a pointer from `ADDRESS EIB` passed BY REFERENCE or BY VALUE, and `ADDRESS OF` a record that has the address of the EIB, as in the item above on records.

Tests: `crates/cobaltite-rules/tests/cics_translator.rs` (each option), `crates/cobaltite-interp/tests/cics_options.rs` (what `LINKAGE`, `NOLINKAGE`, `DLI` and `EXECDLI` do to a program, `CALL`, `LINK` and `XCTL` with `NOLINKAGE`, and records of the program's own over the EIB, the EIB passed outside the run), `crates/cobaltite-semantics/tests/calls.rs` (`commareas_with_nolinkage_apg_page_91_hrcorhcpre04`) and, compiled as run, `apps/cobaltite-cli/tests/compile/cics-nolinkage-mf.cbl`, `cics-eib-argument-mf.cbl`, `cics-eib-field-mf.cbl`, `cics-eib-inside-mf.cbl`, `cics-eib-down-mf.cbl`, `cics-eib-before-mf.cbl`, `cics-eib-outside-mf.cbl`, `cics-eib-on-mf.cbl`, `cics-eib-unit-mf.cbl`, `cics-eib-sqllib-mf.cbl`, `cics-eib-invoke-mf.cbl` and `cics-eib-xctl-mf.cbl`.

### NOLENGTH

With `NOLENGTH` a command that leaves out `LENGTH` but has a data area is refused, as CICS would get no length. Commands with `LENGTH`, and commands without a data area, run as with `LENGTH`, the default.

- `NOLENGTH` "instructs the translator not to generate a default length if the LENGTH option is omitted" (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 91).
- The translator "defaults certain lengths, if the NOLENGTH translator option is not specified. This means they are optional in programs that specify data areas. In C, all LENGTH options must be specified" (Application Programming Reference SC34-7402-00, p. 10).
- The data areas are `FROM`, `INTO`, `COMMAREA`, `BINARY`, `VALUE`, `SYMBOLLIST`, `STATUSTEXT`, `HTTPHEADER`, `FORMFIELD` and `QUERYPARM`, each with the length options of its page: `LENGTH` or `FLENGTH` in general; in the `WEB` commands `FROMLENGTH` of `FROM`, `STATUSLEN` (or `LENGTH`) of `STATUSTEXT`, `VALUELENGTH` of `VALUE` and `NAMELENGTH` of `HTTPHEADER`, `FORMFIELD` and `QUERYPARM`; `LISTLENGTH` of `SYMBOLLIST` of `DOCUMENT CREATE`. `TEXT` of `SEND TEXT` is a word of the command, not a data area.
- `RESOURCE` of `ENQ` and `DEQ` without `LENGTH` is the address of the area (APR p. 200), so these commands are not refused.
- `FLENGTH` of the container commands, which have no `LENGTH`, is refused when left out as well: the pages speak only of "certain lengths" and do not say whether `NOLENGTH` stops the translator from generating `FLENGTH`.
- `SEND MAP` without `FROM`, `MAPONLY` and `LENGTH` is refused too: then the data area "defaults to the name of the map suffixed with an O" (APR, `SEND MAP`), and no page says whether the translator generates its length with `NOLENGTH`.
- Tests: `nolength_apg_page_91_apr_page_10`, `length_and_nolength_cics_ts_apg_pages_89_91_96`.

### FUNCTION and OPTION of CICSECM

`FUNCTION` and `OPTION` of `CICSECM` say what becomes of commands and options that the preprocessor of Enterprise Developer does not support. `FUNCTION=NOOP` and `FUNCTION=ABEND` are executed exactly. `OPTION` is taken but changes nothing here, as every option that it could govern is refused anyway.

- `FUNCTION=NOOP` treats an unsupported command as a comment, "コメントとして扱う" (HRCORHCPRE02): it does nothing here.
  - Unsupported commands are those marked "command not supported" in [cics-support.tsv](../../reference/README.md), 237 of them, such as `ROUTE` (HRRHCAPIAR0Q), `DELETE COUNTER` (HRRHCAPIAD0C) and the SPI commands of GUID-8E9BC9BF.
  - A command that Enterprise Developer supports but Cobaltite does not execute, such as `INQUIRE FILE` (HRRHCAPISI0R), stays refused.
- `FUNCTION=ABEND` makes an unsupported command abend at run time, "実行時に異常終了する" (HRCORHCPRE02), with the abend code `FUNC`: "サポートされていない CICS API 関数を要求すると、FUNC 異常終了コードが発行されます", from executing such a command with `/CICSECM(FUNCTION=ABEND)` (HCOMCMDEVES009 of Enterprise Developer 11.0). The command abends here as `ABEND ABCODE('FUNC')` does, when it is executed; `RESP` and `NOHANDLE` do not stop an abend.
- `OPTION=NOOP`, `IGNORE` and `ABEND` act on options that the preprocessor does not support: without `OPTION` such an option is an error of the compiler (HRCORHCPRE05). Its messages tell three kinds of options apart:
  - "option is ignored" (COBEC0019I, COBEC1214I): treated as comments, with or without `OPTION`. These are the options marked 構文チェック in cics-support.tsv; they do nothing here either.
  - "option not supported" (COBEC0020W, COBEC1213E): a comment, an abend or a no-op, as `OPTION` says. No option row of cics-support.tsv is marked so; 構文許容 is only on the options of unsupported commands.
  - "is not a valid option" (COBEC0021E, COBEC1210E): an error.
- So no page names an option of a supported command that `OPTION` governs. The options that Cobaltite executes but the page of the command does not list (see [below](#enterprise-developer-of-micro-focus)) are either not valid or not supported, and no page says which. They are refused for Micro Focus, with or without `OPTION`: `UOW` of `DEQ` (HRRHCAPIAD0K), `BYTEOFFSET` of `GET CONTAINER` (HRRHCAPIAG0F), `EXECUTABLE` of `GETMAIN` (HRRHCAPIAG0I), `NOSUSPEND` of `READNEXT`, `READPREV` and `REWRITE` (HRRHCAPIAR02, HRRHCAPIAR03, HRRHCAPIAR0P). IBM takes them as the API reference of CICS has them.
- A later `CICSECM` keeps what it does not set; `NOCICSECM` brings back the defaults.
- Tests: `cicsecm_function_hrcorhcpre02_hcomcmdeves009`, `unlisted_options_cobec1210_cobec1213_hrcorhcpre05`, `cicsecm_function_and_option_hrcorhcpre02_05`.

## How it works

#### Programs and conditions

- There is one EIB for the task. After `LINK` the program has its own `EIBCALEN` again.
- A number of a command which does not fit into 8 bytes, such as `LENGTH(18446744073709551616)`, is refused before the run if it
  is made of literals and constants with `+`, `-` and `*`. Any other ends the program at the command. A `/` in a number of a command is not supported and refused
  before the run.
- Each `LINK` and `XCTL` gets a program with new storage. A program which `CALL` starts keeps it, as without CICS. If it
  has `EXEC CICS` as well it has to be called with `DFHEIBLK` and `DFHCOMMAREA` first, as the translator needs it.
- What a program handles is not for one which it calls, as with `CBLPSHPOP(ON)`. It is refused if a contained program
  has a condition which only the one around it handles.
- A condition which is not handled ends the task with its abend, such as `AEIM` for `NOTFND`. This and `ABEND` go to
  `HANDLE ABEND LABEL` of the program, or of those which started it with `LINK`. Errors of COBOL itself, such as a
  number which is not one, end the program as without CICS and do not go there.
- Conditions whose default action is to go on: `EOC`, `RDATT`, `WRBRK`, `RETPAGE`, `EXPIRED`, and `OVERFLOW`, `SIGNAL`, `SESSBUSY`, `SYSBUSY`, `RTEFAIL`, `RTESOME` (API reference of CICS TS 5.3). `ENDINPT` ends the task with `AEIH` and `NOTALLOC` with `AEYY`, after CICS/MVS 2.1.2 Messages and Codes (SC33-0514-2, 1991), p. 232. A condition whose default no page gives is refused, as the point `UCI010` ([evidence](../evidence/cics-mq.md#cics-and-dli-points-no-manual-settles)).
- `HANDLE ABEND PROGRAM` runs the program, which has to be among the sources, at the level of the program which issued
  it, with its COMMAREA and channel, as "How it works: Abend exit code" (dfht2c00140) and "Creating a program-level
  abend program or routine" (dfhp3mh) of CICS have it.
  - The exit is deactivated before the program runs, so an abend in it goes to an exit of a level above.
  - Its `RETURN` goes to the level above, after the `LINK`; at the top level it ends the task normally.
- `HANDLE ABEND CANCEL`, and `HANDLE ABEND` alone, makes the exit of the program inactive; `HANDLE ABEND RESET` makes it active again, also after an abend went to it, and in the program which `HANDLE ABEND PROGRAM` named (SC34-7402-00, p. 315; SC34-7401-00, p. 372; examples in the [guide](../using/input/README.md#cics)). Both are for the exit of the program which says them, and not for one of another level.

#### Time and tasks

- `DELAY` does not wait: the described time goes on. With `TIME` or `UNTIL` it goes on to that time, as "Expiration
  times" of the programming guide (dfhp3mq) has it:
  - the time is one after the midnight before now;
  - but one within the six hours before now, even before that midnight, has expired, and `DELAY` raises `EXPIRED`, which
    is ignored unless the program handles it;
  - an earlier time is that of the next day;
  - a time just six hours before now is refused, as the page only says "within the previous six hours".
- A task which `START` starts is executed when the current one has ended, if `transactions` says which program the
  transaction has and that program is among the sources. Otherwise it is only written, as `RETURN TRANSID` always is.
  The chain request of CSPG also starts a transaction (see BMS below); it comes before them.
- There is one task at a time. The next one is the one which is due first by `INTERVAL`, `AFTER`, `TIME` or `AT`, and of
  those which are due at the same time, the one which was started first.
  - The API reference leaves it to CICS when and in which order such tasks are executed: this order is Cobaltite's own.
  - The described time goes on to when the task is due.
  - `TIME` and `AT` are taken as for `DELAY`: a time which has expired starts the task at once.
- Each task has its own EIB, with `EIBTRNID` and `EIBTRMID` of `START`; its `EIBTASKN`, `EIBAID` and `EIBCPOSN` are not
  known.
  - Its `RETRIEVE` gets what `START` gave once, and then `ENDDATA`; `ASSIGN STARTCODE` gives `S`, or `SD` after `FROM`.
  - It gets a copy of the channel as it was at `START`, and then `RETRIEVE` and `ASSIGN STARTCODE` are refused.
  - With `TERMID` its `RECEIVE` gets the next `input`; without it `SEND` and `RECEIVE` are refused.
  - `SYNCPOINT ROLLBACK` drops what `START PROTECT` started before it.
  - The end of a task is a sync point. An abend which is not handled ends the run, and with it the tasks which were
    still to come.
- `CANCEL REQID` drops a task which `START` started, as if there was no `START`; one which was only written is cancelled
  by writing `CANCEL` too. `NOTFND` if no `START` has the `REQID` any more. It is refused:
  - without `REQID`, which is for `POST`;
  - for a `START PROTECT` which is not committed yet, as the API reference only says that `CANCEL` cancels it once it
    is;
  - if more than one `START` has the `REQID`, which the API reference says should be unique.

#### Storage and channels

- `LOAD` gives a copy of what `load` of the description has for the program, and the next `LOAD` of it in the task the
  same copy.
  - Without `HOLD` it is released when the task ends, and with `HOLD` the next task gets it as it was then.
  - `RELEASE` of what is not loaded is `INVREQ` with `RESP2` 6, and of the program itself 5.
  - `LOAD` of a program among the sources is refused, as what its load module has is not known, and so is `ENTRY`, whose
    first bit depends on the `AMODE` of what is loaded.
- `SET` of `READQ TS` and `READQ TD` gives storage of CICS with the data. A program which uses it after it is gone
  fails:
  - that of `READQ TS` is gone at the next `READQ TS` ("valid until the next READQ TS command");
  - that of `READQ TD` at the next command for a transient data queue ("retained until another transient data command is
    executed").
  - `LENGTH` gets the length; it is needed with `READQ TS`, and refused with `READQ TD`, for which the API reference
    only tells what `LENGTH` is with `INTO`.
- `RETRIEVE SET` is refused, as nothing says until when what it addresses stays valid:
  - not the page "RETRIEVE" of the API reference of CICS TS 3.1, 3.2, 4.1, 4.2, 5.2, 5.5, 5.6 and 6.x, which only say
    when the data of `START` is released;
  - nor the programming guide of 3.2, 4.1, 4.2 and 5.2 (the PDFs SC34-6434, 6818, 6819, 7022, 7023, 7158, 7159, 7266 and
    7267 of publibfp.dhe.ibm.com);
  - nor the INTO and SET page of TXSeries 9.1, which a web search found ([search records](#search-retrieve-set)): it
    says that "the minimum life of a SET buffer varies from command to command and is documented with each command", and
    it is not for `RETRIEVE`.
- `SET` of `READ` is gone at the next `READ` of the file, and after `REWRITE`, `DELETE` or `UNLOCK` of it, or after
  `SYNCPOINT` with `UPDATE` ("valid until the next READ command for the same file or until completion of a corresponding
  REWRITE, DELETE, or UNLOCK command or a SYNCPOINT in the case of READ UPDATE SET").
- `SET` of `READNEXT` and `READPREV` is gone at the next of these with `SET` in the browse, and after `ENDBR` or
  `SYNCPOINT`. `LENGTH` gets the length, and is not needed.
- A program can use its current channel, which it was started with, the channels which its link level made, and
  `DFHTRANSACTION`. Those of a link level are gone after it.
  - `LINK` passes the channel itself, so that the program which called it sees what was changed in it; `RETURN TRANSID`
    and `START` write its containers below the command.
  - A container of characters has the CCSID of its first `PUT`, `FROMCCSID` or "the CCSID of the region", and `GET`
    gives it in `INTOCCSID` or that of the region (PUT CONTAINER dfhp4_putcontainerchannel, GET CONTAINER
    dfhp4_getcontainerchannel).
  - Code pages are IANA names or CCSIDs, and data whose CCSID would change is refused (except between 1200, 1201
    and 1202), as CICS converts with its own tables and "the z/OS conversion services" (dfhp3_dcprep), which no page
    gives; see
    [the conversion of containers](#conversion-of-containers).
  - `GET CONTAINER` with `BYTEOFFSET` which leaves more than there is room for is refused, as the API reference does not
    say whether that is `LENGERR`.
  - `check` compares a container with the programs which get it and with those to which they pass it on. The channel
    has to be named by a literal, an item whose value is known, or an item which only `ASSIGN CHANNEL` set before the
    command: that is the current channel, the one with which the program was started.
    - "A program's current channel is the channel - if there is one - with which it was invoked", and it "does not
      change" in that invocation ("The current channel", dfhp3_ch_curif).
    - `ASSIGN CHANNEL` "Returns the 16-character name of the current channel of the program, if one exists; otherwise
      blanks" (ASSIGN, dfhp4_assign; "Discovering which containers were passed to a program", dfhp3_ch_whichcon). An
      item shorter than 16 characters is not taken.
    - Not compared: an item which can still have another value at the command, and a container which a program puts
      into its own current channel, whose name only its callers know.
    - Test: `containers_passed_on_in_the_current_channel` of `cobaltite-semantics`.
- What `GETMAIN` gives stays until `FREEMAIN` or the end of the task, also after the program which got it.
  - Its length is rounded up to a multiple of 16, as by CICS. Without `INITIMG` it has zeros; CICS does not say what it
    has.
  - `GETMAIN` for which there might not be room is refused, as the limits of the storage of CICS are not known, and so
    is `FREEMAIN` of storage which was given back already.
- The work areas:
  - `ADDRESS CWA` gives `CWALENG` bytes of `assign`, which are zeros at first ("initially set to binary zeros",
    `WRKAREA` of the system initialization parameters) and are kept from one task to the next, as the CWA is there as
    long as CICS is.
  - `ADDRESS TWA` gives `TWALENG` bytes, which are zeros for each task ("initialized to binary zeroes", "Transaction
    work area (TWA)").
  - `ADDRESS TCTUA` gives `tctua` of the description, as no page of CICS says what the TCTUA has at first; a task which
    `START` started without `TERMID` has none, and with `TERMID` it is refused, as the description only has that of the
    first task.
  - A length of 0 gives "the null value, X'FF000000'" of the API reference.

#### Browses

The pages are those of the API reference 5.3 (SC34-7402-00), and "guide" is the Application Programming Guide 5.3 (SC34-7401-00).

- `READNEXT` goes on behind the last record. Another `RIDFLD` starts the browse anew from there; in a generic browse only a change in the bytes of the current key length counts (p. 460).
- `KEYLENGTH` of `READNEXT` in a generic browse: another length is the current one from then on and starts the browse anew, 0 starts it at the first record each time, and the full length changes nothing (pp. 459-460). Above the full length it is `INVREQ` 25, below 0 `INVREQ` 42 (p. 464). `READPREV` of a generic browse is `INVREQ` 24 (p. 474).
- After X'FF' in `STARTBR` or `RESETBR`, `READPREV` gives the last record, and `READNEXT` is `NOTFND` 80 (pp. 457, 466). X'FF' put into `RIDFLD` later is `NOTFND` 80 for `READNEXT` too, which no page tells. At the end of a browse `READNEXT` is `ENDFILE` 90.
- After `NOTFND` in a browse another key in `RIDFLD` goes on from there (pp. 457, 468). Where the result depends on what CICS holds after the `NOTFND`, which no page says, the run stops.
- `ILLOGIC` of `READNEXT` or `READPREV` ends the browse (pp. 463, 474): the next one is `INVREQ` 34 or 41, and `ENDBR` is `INVREQ` 35. After `ILLOGIC` of `RESETBR` no page says whether the browse goes on, so each further command for it stops the run, also the usual `ENDBR`; `SYNCPOINT` and the end of the task end the browse.

<a id="browses-which-changed"></a>

#### Browses and READ which stop or give something else than with an earlier Cobaltite

| Who is affected | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| Generic browse: changes `RIDFLD` behind the generic part between two `READNEXT`, such as `MOVE SPACES` to the rest of the key | Went on from the changed key: records were left out or given again | Goes on behind the last record | Change the generic part, or `RESETBR`, to start elsewhere |
| `READNEXT` with `KEYLENGTH(0)` in each turn of a loop | Went on, or stopped if the browse had another length | Starts at the first record each time: such a loop does not end | Leave it out after the first `READNEXT` |
| After `KEYLENGTH(0)`: another first byte in `RIDFLD`, or `KEYLENGTH(1)` | Went on behind that key; `KEYLENGTH(1)` stopped | Stops (`UCI053`) where the pages give two records | `RESETBR` with the key |
| `KEYLENGTH(0)` with `EQUAL` | The first record | Stops (`UCI054`) | `GTEQ` |
| `READNEXT` with another `KEYLENGTH` | Stopped | Works, or `INVREQ` 25, 42 | - |
| Entry-sequenced file: `STARTBR`, `RESETBR` or a changed `RIDFLD` with an address where no record begins, with `GTEQ` or not | The next record, or `NOTFND` 80 behind the last one | `ILLOGIC`, `RESP2` 110, abend `AEIU`; after `READNEXT` and `READPREV` the browse has ended, after `RESETBR` each further command for it stops (`UCI056`), also `ENDBR` | Give the address of a record, or 0 if the file has records; test or handle `ILLOGIC` |
| Entry-sequenced file: `READ` with such an address | `NOTFND` 80, abend `AEIM`; with `GTEQ` stopped | `ILLOGIC`, `RESP2` 110; with `GTEQ` the same as without | Test or handle `ILLOGIC` |
| Entry-sequenced file without records: `STARTBR` or `RESETBR` at 0 | `NOTFND` 80, abend `AEIM` | `ILLOGIC`, `RESP2` 110, abend `AEIU` | Test or handle `ILLOGIC`: no address is right there, 0 neither |
| Goes on after `NOTFND` in a browse with the same `RIDFLD`, or with the one of before; also `READPREV` after X'FF' and `READNEXT`. Not who gives the next key of a list | Went on as before the `NOTFND` | Stops (`UCI056`) where the pages leave the record open | `RESETBR` with the key; after X'FF' begin with `READPREV` |
| X'FF', then `READNEXT`: tests or handles `ENDFILE` | `ENDFILE` 90 | `NOTFND` 80 | Handle `NOTFND` too, or begin with `READPREV` |
| `READ` with `RRN` and `GTEQ` of a number without a record | The next record | `NOTFND` 80 | `STARTBR` and `READNEXT` |
| `READPREV` without a browse: tests `RESP2` | 34 | 41 | Test 41 |
| `READPREV` of a generic browse with `KEYLENGTH` | Stopped, or `INVREQ` 24 | `INVREQ` 24 | - |
| Names of temporary storage queues of 9 to 16 characters | Stopped | Work; `EIBRSRCE` has the first 8 | - |
| `EIBRSRCE` after `START` with `QUEUE` | The queue | The transaction | Test the transaction |
| `EIBRCODE` after `EOC` of `RECEIVE`, and after ENDINPT, SYSBUSY, SESSBUSY, NOTALLOC, WRBRK, RDATT, NOPASSBKRD, NOPASSBKWR, IGREQCD, CBIDERR, PARTNERIDERR, NETNAMEIDERR, INBFMH, NOSTART and NONVAL of `RECEIVE`, PARTNFAIL, INVPARTN, INVPARTNSET, UNEXPIN and IGREQCD of BMS | X'C2' in byte 0 for `EOC`, else `EIBRESP` in byte 3 | As in the table of `EIBRCODE` (pp. 895-897) | Test the new value, or `EIBRESP` |
| A program which uses `EIBRCODE`, after `ILLOGIC` of a command for files, or `SESSIONERR` of `cics.conditions` | X'02' and zeros; `EIBRESP` in byte 3 | Stops at the command | Test `RESP` or `EIBRESP` |

An example for each stop, with what to write instead; the comment at its end is the record which it gives. They have this description of the input:

```toml
format = 1

[cics]
transaction = "BR01"
terminal = "T001"

[[cics.files]]
name = "CUST"
key = { start = 1, length = 2 }
record-length = 5
records = ["A1aaa", "A2bbb", "C1eee"]

[[cics.files]]
name = "LOG"
entry-sequenced = true
record-length = 5
records = [{ rba = 0, record = "one  " }, { rba = 100, record = "two  " }]

[[cics.conditions]]
command = "RECEIVE ..."
condition = "SESSIONERR"
resp2 = 0
```

The program begins so, and ends with `GOBACK`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BROWSES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 REC PIC X(5).
       01 K PIC X(2) VALUE 'A1'.
       01 PLACE PIC S9(8) COMP VALUE 0.
       01 R PIC S9(8) COMP.
       PROCEDURE DIVISION.
```

**`UCI053`**: another first byte after `KEYLENGTH(0)`. The current key length is zero by p. 459 and one by the guide (pp. 595-597), so the next record would be `A2bbb` or `C1eee`:

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K)
                GENERIC KEYLENGTH(0) GTEQ END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
           MOVE 'C1' TO K
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
```

```
not supported: READNEXT after KEYLENGTH(0), with another first byte in RIDFLD or with KEYLENGTH(1), as the pages of CICS give the current key length then as 0 and as 1, and the next record differs
```

Instead:

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K)
                GENERIC KEYLENGTH(0) GTEQ END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
           MOVE 'C1' TO K
           EXEC CICS RESETBR FILE('CUST') RIDFLD(K)
                GENERIC KEYLENGTH(1) GTEQ END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
      *> C1eee
```

**`UCI054`**: `KEYLENGTH(0)` with `EQUAL`, "unpredictable" (pp. 459, 694):

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K)
                GENERIC KEYLENGTH(0) EQUAL END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
```

```
not supported: KEYLENGTH(0) with EQUAL in a browse, whose results are unpredictable
```

Instead:

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K)
                GENERIC KEYLENGTH(0) GTEQ END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
      *> A1aaa
```

**`UCI056`**: back to the key of before, after `NOTFND`. The next record would be `A1aaa` or `A2bbb`:

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K) END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
           MOVE 'D1' TO K
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                RESP(R) END-EXEC
           MOVE 'A1' TO K
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
```

```
not supported: READNEXT after NOTFND in the same browse, where the next record depends on what CICS holds then, which no page says
```

Instead:

```cobol
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K) END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
           MOVE 'D1' TO K
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                RESP(R) END-EXEC
           MOVE 'A1' TO K
           EXEC CICS RESETBR FILE('CUST') RIDFLD(K) END-EXEC
           EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                END-EXEC
      *> A1aaa
```

**`UCI056`**: any command for the browse after `ILLOGIC` of `RESETBR`:

```cobol
           EXEC CICS STARTBR FILE('LOG') RIDFLD(PLACE) RBA
                END-EXEC
           MOVE 50 TO PLACE
           EXEC CICS RESETBR FILE('LOG') RIDFLD(PLACE) RBA RESP(R)
                END-EXEC
           EXEC CICS ENDBR FILE('LOG') END-EXEC
```

```
not supported: ENDBR after ILLOGIC of RESETBR in the same browse, as no page says whether that ends the browse
```

Instead, with another `REQID`, and no `ENDBR` for the first browse:

```cobol
           EXEC CICS STARTBR FILE('LOG') RIDFLD(PLACE) RBA
                END-EXEC
           MOVE 50 TO PLACE
           EXEC CICS RESETBR FILE('LOG') RIDFLD(PLACE) RBA RESP(R)
                END-EXEC
           MOVE 100 TO PLACE
           EXEC CICS STARTBR FILE('LOG') RIDFLD(PLACE) RBA REQID(1)
                END-EXEC
           EXEC CICS READNEXT FILE('LOG') INTO(REC)
                RIDFLD(PLACE) RBA REQID(1) END-EXEC
           EXEC CICS ENDBR FILE('LOG') REQID(1) END-EXEC
      *> two
```

**`AEIU`**: an address without a record (CICS/MVS 2.1.2 Application Programmer's Reference, SC33-0512-1, p. 80):

```cobol
           MOVE 50 TO PLACE
           EXEC CICS STARTBR FILE('LOG') RIDFLD(PLACE) RBA
                END-EXEC
```

```
the task ends with the abend AEIU: ILLOGIC after STARTBR FILE('LOG') RIDFLD(PLACE) RBA
```

Instead, from the start of the file:

```cobol
           MOVE 0 TO PLACE
           EXEC CICS STARTBR FILE('LOG') RIDFLD(PLACE) RBA
                END-EXEC
           EXEC CICS READNEXT FILE('LOG') INTO(REC)
                RIDFLD(PLACE) RBA END-EXEC
      *> one
```

**`EIBRCODE` after `ILLOGIC`**:

```cobol
           MOVE 50 TO PLACE
           EXEC CICS READ FILE('LOG') INTO(REC) RIDFLD(PLACE) RBA
                RESP(R) END-EXEC
           IF EIBRCODE(1:1) = X'02' MOVE 'NONE' TO REC END-IF
```

```
not supported: ILLOGIC in a program which uses EIBRCODE, as its bytes 1 to 4 have the codes of VSAM (figure 10 of EIBRCODE in the API reference), which are not known here
```

Instead:

```cobol
           MOVE 50 TO PLACE
           EXEC CICS READ FILE('LOG') INTO(REC) RIDFLD(PLACE) RBA
                RESP(R) END-EXEC
           IF R = DFHRESP(ILLOGIC) MOVE 'NONE' TO REC END-IF
      *> NONE
```

**`EIBRCODE` after `SESSIONERR`**:

```cobol
           EXEC CICS RECEIVE INTO(REC) RESP(R) END-EXEC
           IF EIBRCODE(1:1) = X'D2' MOVE 'NONE' TO REC END-IF
```

```
not supported: SESSIONERR of the description of the input in a program which uses EIBRCODE, as its bytes 1 and 2 tell the cause (figure 6 of EIBRCODE in the API reference), which the description does not give
```

Instead:

```cobol
           EXEC CICS RECEIVE INTO(REC) RESP(R) END-EXEC
           IF R = DFHRESP(SESSIONERR) MOVE 'NONE' TO REC END-IF
      *> NONE
```

#### Values and characters

- `RESP2` is what the API reference has for the condition.
- Bytes are in ASCII or UTF-8 as for the rest of a program, not in EBCDIC. So files are in this order, and the keys of
  `DFHAID` are the same characters as on a 3270, but other bytes. `PF22` and `CLRPARTN` have none in ASCII.
- The built-in copybooks do not have the values of `DFHBMSCA`. A program which uses one needs the copybook of IBM.
- The names which a command gives at run time (`PROGRAM`, `FILE`, `QUEUE`, `MAP`, `MAPSET`, `TRANSID`, `CHANNEL`,
  `CONTAINER` and the others) are the bytes of their characters in the encoding of the source (`--encoding`), as the
  name which CALL gives (HRLHLHPDF902).
  - So `LINK PROGRAM('日本語')` of a program read in Shift_JIS or EUC-JP finds the program with that PROGRAM-ID, and
    a queue or a file of the description with a Japanese name is found by its characters.
  - Bytes which are no character of the encoding are refused before the command does anything, naming the option
    and the bytes (`not supported: PROGRAM of EXEC CICS LINK: bytes X'81FD' at offset 0 are no character of
    Shift_JIS`), not read as U+FFFD, which would give `PGMIDERR` or `NOTFND` for another name.
  - Tests `cics_names_*` (crates/cobaltite-interp/tests/cics_names_in_source_encoding.rs).
- What CICS puts into the data of a program is in the encoding of its source too, as its literals: a text of the
  description, and a name which CICS gives.
  - The texts of `cics` (`commarea`, `input`, `retrieve`, the records of `files`, `ts` and `td`, `tctua`, `load`,
    `templates`) are the bytes of their characters in it, so `records = ['日本ABCD']` has 8 bytes in Shift_JIS and
    EUC-JP, and the length of a record and the place of its key are counted in them. `{ hex = "..." }` stays as it is.
  - A text which is not ASCII is read again when the program is known, before the task starts; a description with
    only ASCII is the same in every encoding. Then a record which does not fit is reported, also in UTF-8.
  - The values of `cics.assign` and of `values` of an input go into their items in the same bytes.
  - `ASSIGN PROGRAM`, `INVOKINGPROG`, `RETURNPROG` and `CHANNEL` give the name in those bytes (dfhp4_assign, as CALL,
    HRLHLHPDF902), `RETRIEVE` the names of `RTRANSID`, `RTERMID` and `QUEUE` (dfhp4_retrieve), and `EIBTRNID`,
    `EIBTRMID` the transaction and the terminal. `EIBRSRCE`, `EIBDS` and `EIBREQID` get the bytes of the name which
    the command gave, of a temporary storage queue the first 8 in `EIBRSRCE` (API reference 5.3, p. 904), which can end
    with half a character.
  - A character which the encoding has no code for (한 in Shift_JIS), or more than one (∪ is X'81BE' and X'879B' of
    Shift_JIS), is refused, naming it, before the task starts or the command does anything: `not supported: text has
    '한', for which Shift_JIS, the encoding in which the source of the program is read, has no code, or more than one`.
  - A name longer in these bytes than CICS gives (8 for `ASSIGN PROGRAM`) is refused: `日本語` has 6 bytes in
    Shift_JIS, but 9 in UTF-8.
  - The names of the description are counted in these bytes too: `transaction`, `terminal`, `rtransid` and
    `rtermid` have 4 at most, so `'端末'` fits in Shift_JIS and EUC-JP but not in UTF-8 (`terminal has 4 bytes at
    most in the encoding of the source`). The same holds for the names of `transactions` (4), of `load` (8) and of
    `templates` (48). A text that does not fit a field of the EIB is refused, not cut.
  - What the operator types into a map (`values` of an input, dfhp4_receivemap) is in these bytes: `'日本'` in a
    field of `LENGTH=4` is X'93FA967B' in Shift_JIS, and NAMEL is 4. A chain request of CSPG (`C/取引`) names its
    transaction in them (4 bytes at most). Typed bytes that are no character of the encoding are refused after
    ENTER, which sends a request, and shown in hexadecimal after another key (`PF3 X'81FD'`).
  - Programs whose sources are read in different encodings are refused before the task starts, as the texts of
    `cics` are read once: `not supported: EXEC CICS with programs whose sources are read in different encodings`.
  - The request of `cics.web` is in these bytes too, as CICS gives it "in the EBCDIC code page specified by the
    LOCALCCSID": `WEB EXTRACT` gives `HOST`, `HTTPMETHOD`, `HTTPVERSION`, `PATH` and `QUERYSTRING` (dfhp4_webextract,
    HRRHCAPISE0I), `WEB READ` and `WEB READNEXT` the headers and the query string, with their lengths in those
    bytes: `path = '/日本'` has 5 in Shift_JIS. A character without one code is refused, naming it. Names are
    matched without regard to case only in single-byte characters: `QUERYPARM('ヂ')` (X'8361') does not find `ア` (X'8341').
  - `web.body` stays UTF-8: it is what a client sends.
  - What a program which is not there sets by `LINK` (`calls` of the description, dfhp4_link) goes into the COMMAREA
    in these bytes, as for CALL ([input.md](../using/input/README.md#texts-of-the-description)).
  - NAMEL counts bytes, also in a field of DBCS characters. This is inferred from LENGTH and GINIT: no page gives the unit of NAMEL there, and the field and its
    initial values are counted in bytes (`LENGTH`, "1-256 bytes", SC34-7402-00 p. 940; `GINIT`, "the number of
    bytes in the string (that is, not the number of DBCS characters)", p. 939; CASXB0012E of Enterprise Developer,
    "When PS=8, LENGTH= must be even"). Searched: [evidence.md](../evidence/cics-mq.md#bms-namel-dbcs).
  - Tests `cics_texts_*` (crates/cobaltite-interp/tests/cics_names_in_source_encoding.rs), compiled
    `cics-texts-shift-jis-mf` (apps/cobaltite-cli/tests/compile).
- `--dialect ibm` runs in ASCII too: only `CHARSET"EBCDIC"` of Micro Focus makes the data EBCDIC (see below).

#### `CHARSET"EBCDIC"`

With `CHARSET"EBCDIC"` (which `DIALECT"ENTCOBOL"` and the other mainframe dialects set) a part of EXEC CICS runs in
EBCDIC, as on CICS TS: the commands whose characters are names and the texts which CICS sets. The rest is refused before
the program runs, as what it reads from the description of the input or writes to the output is not converted.

- Sources:
  - CICS TS runs in EBCDIC; EIBDATE and EIBTIME are `PIC S9(7) COMP-3`, EIBCALEN `PIC S9(4) COMP` (EIB fields, CICS TS
    5.3 Application Programming Reference SC34-7402-00, Appendix A).
  - An Enterprise Server region runs in EBCDIC with `MF_CHARSET=E`, and its programs need the same `CHARSET`
    (HCOMCMJCLOS027 of Enterprise Developer 11.0). `CHARSET"EBCDIC"` makes data and literals EBCDIC (HRCDRHCDIR1T).
- Executed: `ABEND`, `ADDRESS` (without `TCTUA`), `ASKTIME`, `ASSIGN`, `DELAY`, `DEQ`, `ENQ`, `FORMATTIME`, `FREEMAIN`,
  `GETMAIN`, `HANDLE ABEND`, `HANDLE AID`, `HANDLE CONDITION`, `IGNORE CONDITION`, `LINK`, `POP HANDLE`,
  `PUSH HANDLE`, `RETURN`, `SYNCPOINT` and `XCTL`.
  - EIBTRNID, EIBTRMID, EIBRSRCE, EIBDS and EIBREQID are EBCDIC, so `EIBTRNID = 'CU01'` holds and its first byte is
    `X'C3'`.
  - EIBAID has the byte of `DFHAID` on the mainframe: `X'7D'` for ENTER, `X'F3'` for PF3.
  - What `ASSIGN` and `FORMATTIME` set is EBCDIC, also a text of `cics.assign` (only ASCII, into an alphanumeric item); a number of it is put as by a `MOVE`, so zoned digits are `X'F0'` to `X'F9'`.
  - Names (`PROGRAM`, `ABCODE`, …) are converted to ASCII to be found.
  - Packed and binary fields are as in ASCII, and `COMMAREA` is passed as it is.
  - `LINK` and `XCTL` to a program which only the description tells of: what it sets is EBCDIC as all data (texts
    converted, zoned digits `X'F0'` to `X'F9'`), and a missing one is `PGMIDERR`.
- Refused, each with its reason:
  - every other command (files, TS and TD queues, the terminal and BMS, `START` and `RETRIEVE`, `LOAD`, containers,
    spool, documents, web) and `ADDRESS TCTUA`, when the program is compiled;
  - `cics.commarea`, and `cics.transaction` or `cics.terminal` beyond ASCII, before the program starts;
  - the keys `PF22` and `CLRPARTN`,
    whose characters in `DFHAID` (`X'4A'` and `X'6A'`) are not ASCII;
  - `EXEC DLI`, and `ims` of the description (also for `CALL 'CBLTDLI'`), see [DL/I](dli.md).
- `run` and compiled programs do the same (`cics-ebcdic-mf` and `cics-link-described-ebcdic-mf` in `apps/cobaltite-cli/tests/compile`).

## BMS mapsets

The macros DFHMSD, DFHMDI and DFHMDF of a mapset in `mapsets` are read as BMS reads them. Enterprise Developer 11.0 has
no page with their operands, only the messages of its loader (CASXB) and of its compiler (BMSCH, BMSCM), so what the
operands mean is from the CICS TS pages of IBM: DFHMSD (dfhp47j), DFHMDI (dfhp47g), DFHMDF (dfhp473), "Writing BMS
macros" (dfhp3cf) and "Building the output screen" (dfhp3c3).

#### The source of a mapset

The source is as for the assembler:

- The label is in column 1, then the macro and its operands up to column 71, which end at a blank outside quotes.
- A mark in column 72 continues them in the next line, in column 16, and a text in quotes always there (dfhp3cf).
- Doubled quotes and ampersands are one.
- Comments have `*` in column 1.

As Micro Focus does:

- Lower case outside quotes is upper case (CASXB0032).
- A continuation may begin in columns 2 to 16 (CASXB0027).
- Blank lines are ignored (CASXB0033), so are `TITLE`, `EJECT`, `SPACE` and `PRINT` (CASXB0003).
- There is one mapset in a file, ending at `DFHMSD TYPE=FINAL` (CASXB0002), which may also be on a DFHMDI (CASXB0058),
  and whose label may be another one (BMSCH1040W, a warning).
- `INITIAL` longer than `LENGTH` is cut (BMSCH1083W).
- If DFHMSD and DFHMDI both have `CTRL`, that of DFHMDI is ignored (CASXB0049).

#### The encoding of a mapset

The file of macros is read in the encoding which `encoding` of the mapset gives, UTF-8 without it, and its texts in
quotes go onto the screen as their bytes are in the file.

- The columns 71 and 72 are bytes of the file, as for the assembler (dfhp3cf).
- Refused, each naming the line and the bytes:
  - bytes which are no character of the encoding;
  - a character whose bytes are in both columns 71 and 72, as it is not known whether column 72 then continues the
    line;
  - `LENGTH` which cuts a character of `INITIAL` in two (BMSCH1083W cuts `INITIAL` to `LENGTH`, and no page says
    what it does with half a character);
  - bytes which are not ASCII outside quotes, in `PICIN`, `PICOUT` and `XINIT`.
- `XINIT` is bytes, whatever the encoding.
- A program whose source is read in another encoding than the mapset cannot send a map with an `INITIAL` which is
  not ASCII: its bytes would not be those which the program has for these characters, so `SEND MAP` is refused and
  names the encodings. With `encoding` the same as `--encoding`, the screen shows the characters.
- `{ source = "..." }` is the bytes of its characters in `encoding`; a character which the encoding does not have,
  or which more than one sequence of its bytes stands for, is refused.
- The screen shows a character of more than one byte as itself, two columns wide; bytes which are no character are
  blanks, and so is a character which goes on from the end of a line to the next.
- Each field, from its attribute byte to the next, is read by itself, as the program has the text of its data.
- Tests `macros_in_shift_jis_and_euc_jp_dfhp3cf` and `what_the_bytes_of_macros_cannot_be_dfhp3cf_bmsch1083w`
  (crates/cobaltite-description), `cics_names_mapset_*` (crates/cobaltite-interp).

A mapset in ISO-2022-JP is read by its characters, not by its bytes alone, as each of its bytes is one of ASCII: 日 is ESC $ B, F| and ESC ( B (WHATWG Encoding Standard 12.2.1 "ISO-2022-JP decoder").

- A byte of a kanji or of an escape sequence is no quote, comma or letter: `INITIAL='挨穐'` (ESC $ B 0' 0, ESC ( B) is one text.
- A kanji outside quotes or in `XINIT` is refused as not ASCII, naming it and its bytes.
- Refused as for a character in columns 71 and 72 (`UCI001`): an escape sequence in column 72, and columns 1 to 71 which end after ESC $ B, not after ESC ( B.
- Refused as a cut character (`UCI002`): `LENGTH` which cuts an escape sequence, named as such, and `LENGTH=5` on `'日本'`, which keeps ESC $ B and 日 without the ESC ( B which ends them.
- A program whose source is read in another encoding cannot send an `INITIAL` with kanji, as for any other encoding.
- The screen of a program in ISO-2022-JP shows its kanji as kanji, not as the letters of their bytes (日本 is not `$BF|K\`), and each escape sequence as three blanks, the places it takes. Each field is read from ASCII on, so ESC $ B at the end of one line is read with the kanji on the next, and a field cut after ESC $ B does not make the next one kanji.
- The names of `WEB READ` and `WEB STARTBROWSE` in such a program are compared by their characters: `HTTPHEADER('メ')` (ESC $ B %a ESC ( B) does not find `チ` (ESC $ B %A ESC ( B), and only characters of ASCII separate the pairs of the query string and escape: `界` (ESC $ B 3& ESC ( B) and `ア` (ESC $ B %" ESC ( B) are names in `チ=1&界=4&ア=5`.
- Tests `initial_in_iso_2022_jp_cut_by_length_bmsch1083w_whatwg_12_2_1`, `column_72_in_iso_2022_jp_dfhp3cf_whatwg_12_2_1`, `kanji_bytes_of_ascii_in_iso_2022_jp_dfhp473_whatwg_12_2_1` and `initial_in_iso_2022_jp_for_a_program_in_shift_jis_dfhp3cf` (crates/cobaltite-description), `screen_shown_in_iso_2022_jp_whatwg_12_2_1` and `screen_shown_character_across_lines_dfhp3cf` (crates/cobaltite-description), `points_no_manual_settles_dfhp473`, `cics_names_mapset_in_iso_2022_jp_for_shift_jis_is_refused_dfhp3cf`, `cics_names_mapset_in_iso_2022_jp_shown_as_kanji_dfhp3cf_whatwg_12_2_1` and `description_texts_web_names_in_iso_2022_jp_fold_only_single_bytes_dfhp4_webread_whatwg_12_2_1` (crates/cobaltite-interp), and the compiled programs `cics-iso-2022-jp-mf` and `cics-web-names-iso-2022-jp-mf` (apps/cobaltite-cli/tests/compile).

Other macros, such as `COPY`, are errors, as are the errors of the messages:

- no label on DFHMSD or DFHMDI;
- two maps or fields with one name;
- macros in the wrong order;
- `POS` outside the map.

#### The symbolic map and the place of the map

- The symbolic map is the record of `FROM`: 12 bytes of TIOA prefix, which Micro Focus always has (CASXB0035), then for
  each field with a label, and each of its `OCCURS`, the length (2 bytes), the attribute or flag byte, the extended
  attributes of `DSATTS` (in the order C, P, H, V, U, M, T of Micro Focus, GUID-F62B3657), and the data of `LENGTH`, or
  of `PICIN` and `PICOUT`. A record of another length is an error.
- The map is placed at `LINE` and `COLUMN`, from the right edge with `JUSTIFY=RIGHT`, at the bottom with
  `JUSTIFY=BOTTOM` (dfhp47g).
  - Without them it is at line 1, column 1: the pages of IBM do not say so, but the BMS map editor of IBM's Rational
    Developer writes `COLUMN=1` as the default, and z390's zCICS takes `LINE=1` and `COLUMN=1`.
  - `JUSTIFY=LEFT` is the default (dfhp332).
  - `POS` is the place of the attribute byte in the map, the data after it; a field which goes past the end of a line
    goes on in the next one.

#### What goes onto the screen

What goes onto the screen is as dfhp3c3 has it.

- Without `ERASE` the screen keeps what was there; at the start of the task it is erased.
- `ERASEAUP` makes the unprotected fields null, `FRSET` (or `CTRL=FRSET` if the command has no option of the write
  control character) turns off the modified data tags.
- For each field the attribute byte of the program, unless it is X'00', X'80', X'02' or X'82'; else, unless `DATAONLY`,
  that of `ATTRB`, or `ASKIP,NORM` without one.
- The data of the program if its first byte is not null; else, unless `DATAONLY`, `INITIAL` or `XINIT`, with nulls up to
  `LENGTH`.
- Fields without a label are only sent without `DATAONLY`. `MAPONLY` sends only the map.
- An attribute byte of the program is a character, such as `0` for `ASKIP`, as the characters of `DFHAID`; one which is
  none of the 64 of a 3270 is an error.
- The cursor: `CURSOR(n)`, from 0; `CURSOR` without a value is the first field whose length is -1 (dfhp326); else the
  last field with `IC` in the map, else 0.
- `INVREQ` for `FROM` with a map without fields and without `DATAONLY`, `INVMPSZ` for a map wider than the screen
  (dfhp4_sendmap).

#### Logical messages

`SEND MAP ACCUM` builds a logical message, whose pages go to the terminal (the disposition `TERMINAL`). The first
command begins it, and all its commands have `ACCUM`, else `INVREQ` (APG 5.3, "BMS logical messages"). The page size is
`page` of the description, PAGESIZE, 24 by 80 without it (HRMTRHCSDS08); the map needs `SIZE` (dfhp47g).

Maps are placed as dfhp332 has it:

- `JUSTIFY=FIRST` goes to a new page unless the page has only headers of overflow processing.
- `JUSTIFY=LAST` and `BOTTOM` as low as the map fits.
- Else `LINE`: a number at or below the start of the last map (or a new page), `NEXT` the first line below all maps,
  `SAME` the start of the last map.
- Then `COLUMN` from the left, or with `JUSTIFY=RIGHT` from the right: a number, `NEXT` the first free column on the
  line, `SAME` that of the last map with the same `JUSTIFY` which is no header or trailer.
- A map which does not fit there goes down one line at a time.
- A map placed takes the lines above it, and the columns from the edge it is justified to through its far edge, down to
  the last line used.

A map which does not fit raises `OVERFLOW` if `HANDLE CONDITION OVERFLOW` has a label, or with `NOFLUSH` and `RESP` or
`NOHANDLE`, and is not sent; then room is kept for the largest trailer of the mapset (`TRAILER=YES`) unless the map is a
trailer, and overflow processing lasts until a map which is neither header nor trailer (dfhp331). Otherwise the page
goes to the terminal and the map onto a new one.

The pages:

- A page goes onto the screen where its maps wrote, erased first if a command of the message had `ERASE`; the cursor is
  that of `CURSOR` of the last command, else the last field with `IC`, as are `FRSET` and `CTRL` (APG 5.3, "BMS logical
  messages").
- It is shown as `page` and its number, below the command which sent it.
- `SEND PAGE` sends the last page and ends the message (dfhp37j); `SYNCPOINT` ends it, and its last page is lost
  (dfhp37j).
- `INVMPSZ` for a map wider than the page, or longer than the page while overflow is intercepted (dfhp4_sendmap).

#### Paging and CSPG

With `PAGING` on its commands the pages of the message go into temporary storage instead (dfhp4_sendmap), and
`SEND PAGE` completes it for CSPG (dfhp37j). The description needs `paging`.

- Without `RETAIN` and `RELEASE` control comes back, said as the number of pages for CSPG, and when the task has ended
  CSPG shows the first page if the terminal has ATI, else it waits for a request (dfhp320, dfha724).
- `RELEASE` sends the first page at once and ends the task as `RETURN` at link level 0 would, with `TRANSID` for the
  next input; then CSPG goes on (dfhp320).
- `RETAIN` sends the first page at once and does what CSPG does within the task (dfhp320).

CSPG takes the inputs which follow in `input`, with ENTER:

- the code of `retrieve` and `n`, `+n`, `-n`, `N`, `P`, `C` (the screen cleared, the page again) or `L` retrieves a page
  (dfha72e);
- the code of `purge` and `A`, `B` or `C` purges the message, `A` with DFHTP4122 (dfha72c); after that a request to
  retrieve gets DFHTP4104, no pages (dfha7p5), and one to purge or to copy DFHTP4103, "no pages are currently connected
  to this terminal".

Wrong requests get the messages DFHTP41xx of CICS TS 6.x:

- A page which is not there gives DFHTP4108, and "The last valid page displayed is still the current page".
- A retrieve function which is none of A, C, L, N, P, Q, `X` and a number gives DFHTP4110, one which begins as a number
  but is none DFHTP4127 ("must be a number").
- A purge function which is none of A, B, C, H and R gives DFHTP4111.
- With `copy`, a copy to a terminal other than `terminal` of the description gives DFHTP4112, "The terminal identifier
  termid is unknown or is not supported", as the description has one terminal.

Any other input deletes the message (dfhp322): after the task CSPG ends there, and with `RETAIN` the program gets it by
its next `RECEIVE`. With `OPERPURGE` only the request to purge deletes it (dfhp4_sendpage).

- What CSPG does is shown below `CSPG`, or below `SEND PAGE RETAIN`, each input as its key and text.
- `AUTOPAGE` and `NOAUTOPAGE` do nothing, as they are not for 3270 displays (dfhp4_sendpage).
- `SEND PAGE` raises `INVREQ` if the disposition changed in the message, or for `TRAILER`, which a message of `SEND MAP`
  only cannot have (dfhp4_sendpage).
- `PURGE MESSAGE` deletes the message which is being built, with its pages in temporary storage (dfhp4_purgemessage).
  `SYNCPOINT` ends it, as above.
- `REQID` is the same on all commands of the message, that of the first, `**` without it, else `IGREQID`
  (dfhp4_sendmap).

#### Chaining

Chaining is after the manuals of CICS/MVS 2.1.2 of 1991 where the pages of CICS TS are silent: CICS-Supplied
Transactions (SC33-0511-1, pp. 123–131) and Messages and Codes (SC33-0514-2, pp. 128–131).

- With ENTER, the code of `chain` and a transaction, such as `C/PREC 1043`, starts that transaction at `terminal` when
  the task has ended, if `transactions` has its program among the sources (p. 127).
- Output of `TERMINAL` is shown at once, and when the transaction ends CSPG goes on with the level which was viewed (p.
  127).
- A message of `PAGING` with `RELEASE` or `RETAIN` is a new level of the chain; one without them is queued, and comes
  when all levels are terminated, by ATI or at a request (pp. 127–128).
- A chain request at a lower level purges the levels above it (pp. 127, 129).
- `P/(a)b` retrieves `b` of level `a`, which is `n`, `+n`, `-n`, `P`, `C`, `N` or `L` (p. 124); a level which is not
  there gives DFHTP4107, one which begins as a number but is none DFHTP4127.
- Terminating levels (pp. 129–130):
  - `T/C` terminates the current level and those above it, and the last level left is shown;
  - `T/H` terminates the levels above the base and shows the page of the base shown last;
  - `T/B` terminates all levels, `T/A` also those queued.
- `T/R` terminates the routed messages, of which there are none, as `ROUTE` is refused and CMSG is not there, and shows
  the page again (p. 130).
- `P/Q`, and a message by its number, while a page is shown give DFHTP4116; other input while a message of `OPERPURGE`
  is there gives DFHTP4114 after the task, and DFHTP4115 within `SEND PAGE RETAIN` (the messages of CICS TS 6.x;
  SC33-0514-2 pp. 129–130).
- Within `RETAIN` of a chained transaction the levels below can be retrieved, and the task goes on when its level is
  terminated.

#### What BMS refuses

- `SET`, as no page says which orders BMS writes for a page of maps.
  - The page list and the page buffer are described (dfhp32q of 5.3; HCOMCMDEVEUSET, HCOMCMDEVES019 to ES024), with the
    page control area after the data (DFHPGAKS of the data areas of 5.4, dfhs3c0078, dfhp32h), and so are the orders and
    buffer addresses of the 3270 data stream (dfhp3az to dfhp3b4 of 5.5, GA23-0059-07).
  - But not where BMS sets buffer addresses, when it takes SF or SFE, what it does with nulls, nor where it puts the
    cursor.
  - Searched also dfhp3ao, dfhp3bz, dfhp3cb, dfhs3c0084, dfhs3c0088, dfhp4_sendtextmapped of 6.x, SEND MAP of TXSeries
    8.2 and of CICS TX 10.1, which have no `SET`, and the 3270 Data Stream Device Guide of CICS/DOS/VS (SC33-0096-2),
    which tells only that `ERASEAUP` gives EUA.
- `ASSIGN MAPLINE`, `MAPCOLUMN`, `MAPHEIGHT` and `MAPWIDTH`, as no page says whether the line and column count from 0 or
  1.
  - They are "the origin of the map (the position of the upper left corner)" (dfhp333 of 5.3 and 6.x), "the line on the
    display that contains the origin of the most recently positioned map" (ASSIGN of 6.x; of 3.2, SC34-6819-03;
    dfhp4_assign of 5.3).
  - Searched also dfhp332 of 5.4, ASSIGN of CICS TX 11.1 and HRRHCAPIAA08, which says only 完全サポート.
- `ACCUM` and `PAGING` without the macros of the mapset.
- `PAGING` without `ACCUM`, as the pages read describe its pages only with `ACCUM`.
- `RETAIN`, `RELEASE`, `OPERPURGE`, `AUTOPAGE` and `NOAUTOPAGE` for a message of `TERMINAL`, as dfhp320 describes them
  for `PAGING`.
- What no page says CSPG does:
  - `N`, `P`, `C`, `+n` and `-n` before a page is shown;
  - message identifiers, which CICS makes up and only the display of `P/Q` tells, and that display, in pages which no
    page shows (SC33-0511-1 p. 126, DFHTP4117), so also `P/Q` and `T/R` before a page is shown or after all are purged;
  - `A` and `X` of `retrieve` but `X` as input which is no request;
  - a level which is none of those above;
  - a chain request before a page is shown, below a level of `OPERPURGE`, where "you will be asked to purge them", or
    within `RETAIN`, where "further chaining requests are rejected", with messages which no page names (p. 127);
  - other input while the chain has levels, as p. 128 says only that "all pages on levels higher than the current level
    are deleted", or while a message is queued;
  - `RECEIVE`, `RETRIEVE`, `ASSIGN STARTCODE` and the TCTUA in the chained transaction, as p. 127 says only that it gets
    the "parameters required by transaction yyyy" (searched also the Application Programmer's Reference SC33-0512-1 and
    dfha72b of CICS TS, which could not be read);
  - routed messages, which need `ROUTE` or CMSG;
  - a copy to the terminal itself, of which no page tells.
- `ROUTE`, which Enterprise Developer does not support ("ROUTE コマンドはサポートされていません", HRRHCAPIAR0Q), and whose messages CICS
  TS delivers to other terminals, while one for the terminal alone raises `RTEFAIL` (dfhp4_route), after which no page
  says what becomes of the message.
- A second message of `PAGING` before CSPG showed the first.
- `PURGE MESSAGE` without a message, of which no page says what it does.
- `SEND TEXT ACCUM` in a message of maps, `PRINT`, `ALTERNATE` (the description has only DEFSCREEN).
- `SAME` without `ACCUM`, as no map is before it on its page (dfhp330).
- A map which goes below the screen, which no page says what BMS does with without `ACCUM`, or which is longer than the
  page without overflow intercepted.
- `GRPNAME`, as no page found shows its symbolic map (searched dfhp473, dfhp4b00178 "Field groups", dfhp3bn).
- `GINIT`; `DATA=BLOCK`, `FIELDS=NO`, `TERM` and `SUFFIX`; `CTRL` for printers.
- A map without `SIZE` whose fields have `POS`, which needs it (dfhp47g) and which Micro Focus gives a size of its
  configuration (CASXB0046).

#### `RECEIVE MAP`

`RECEIVE MAP` of such a mapset takes the `values` of the input by the names of the data of the fields, such as `NAMEI`,
or `CODEI(2)` for one of `OCCURS`. A field which is protected, by `ATTRB` or on the screen, and more characters than
`LENGTH` are errors of the description.

- What came goes onto the screen, with the modified data tag on, and the fields whose tag is on come as well, with what
  the screen has without its nulls, as a 3270 sends them (dfhp31g): those with `FSET` and those typed into before.
- The record is null first; then of each field which came, the length of what came, the flag byte, and the data, to the
  left with blanks or to the right with zeros as `JUSTIFY` has it, or without it with zeros to the right for a field
  with `NUM`, else with blanks to the left (dfhp473).
- An empty value is a field which was erased, whose flag byte is DFHBMEOF, X'80' (dfhp31j).
- With `CURSLOC=YES` the field with the `cursor` of the input comes, with DFHBMCUR, X'02', even if nothing is in it
  (dfhp47g).
- `MAPFAIL` for `CLEAR` and the PA keys, and if no field came; the record is not changed then (dfhp31o).
- Lower case is not changed into upper case, as the description has nothing of the terminal and transaction which decide
  it.

## Enterprise Developer of Micro Focus

The pages "CICS Support" of Enterprise Developer 11.0 (Japanese, `COBEC*.html` in [reference](../../reference/README.md))
give for each command whether it is supported, and for each of its options one of four labels. None of the pages says
what the labels mean, so this is what the pages themselves show:

| Label | Taken here as |
| --- | --- |
| 完全サポート (full support) | the option does what CICS does |
| 部分的サポート (partial support) | what follows the label says what it does, such as `ASSIGN ABDUMP`, which gives `x"00"` |
| 構文チェック (syntax checked) | checked and then ignored. It is only on the options of supported commands (371 times), and the messages COBEC0019I, COBEC1214I and COBEC6007I say that such an option "is ignored" and "treated as comments" |
| 構文許容 (syntax accepted) | accepted, but the command does nothing. It is only on the options of commands which are not supported (620 times), and the messages COBEC0016W, COBEC1201E, COBEC1202E and COBEC6003W say that such a command is an "Unsupported Function" abend call or does nothing |

The search for a page which explains the labels, which also tried the page ID HRRHCAPIAR01, is in the [search
records](#search-ed-labels). Nothing was compared with Enterprise Developer.

What this means for the commands of Cobaltite:

- Each command of the table [above](#commands) is supported by Enterprise Developer.
- The options which Enterprise Developer only checks, `BELOW`, `USERDATAKEY` and `CICSDATAKEY` of `GETMAIN`,
  `UNCOMMITTED`, `CONSISTENT` and `REPEATABLE` of `READ`, `READNEXT` and `READPREV`, and `NOSUSPEND` of `WRITE` and
  `WRITEQ TS`, do nothing here either: there is one task at a time and storage is not divided by keys or the 16 MB line.
- `ASSIGN ABDUMP` and `ABPROGRAM` give `x"00"`, and `USERNAME` spaces, in Enterprise Developer. Here they come from
  `assign` of the description, as for the other options of `ASSIGN`; a description for such a program should have these
  values.
- `SYSID` of the commands for files, queues, `LINK`, `START` and `CANCEL` has to name the local system, which `SYSID` in
  `cics.assign` gives, as `ASSIGN SYSID` does.
  - Then the command is for this system: "in which case the resource to be accessed is assumed to be on the local
    system" (ASSIGN, dfhp4_assign), "unless the SYSID option names the local system" (function shipping, dfht124), and
    of `LINK`, "CICS ignores the name" (dfhp4_link).
  - Another system is `SYSIDERR`, unless `cics.systems` describes it: then the commands for files and queues are
    shipped to it, see [function shipping](#function-shipping). `cics.conditions` can have another condition for such
    a command.
- The pages do not list `UOW` of `DEQ`, `BYTEOFFSET` of `GET CONTAINER`, `NOSUSPEND` of `READNEXT`, `READPREV` and
  `REWRITE`, and `EXECUTABLE` of `GETMAIN`. For IBM, Cobaltite takes them as the API reference of CICS has them; for Micro Focus they are refused (see [FUNCTION and OPTION of CICSECM](#function-and-option-of-cicsecm)).
- Enterprise Developer supports many options which are refused here, and commands. Of about 220 commands which the pages
  say are supported, 79 forms are executed here.
  - Options such as `SYSID` of `LINK` and `CANCEL` to a described remote system, `SET` of `SEND MAP`, the conversion of the data of
    containers, `ADDRESS ACEE`, and the options of `ASSIGN` for the screen. What CICS
    does with the first three is [below](#five-options-of-enterprise-developer).
  - Commands such as `INQUIRE` and `SET` of resources.
- The grammar takes `FEPI`, `GDS` and `TRACE` as commands, as the pages of Enterprise Developer have them; they are
  refused when running.

<a id="five-options-of-enterprise-developer"></a>
#### Five options of Enterprise Developer

Enterprise Developer 11.0 fully supports (完全サポート) five options which Cobaltite refused. Its pages give only the
label; what the options do comes from CICS TS. This is what the manuals say, and what a description needs.

- Executed: `SYSIDERR` for a system which is neither local nor described, `SYSID` of a described system for files,
  queues and `START` ([function shipping](#function-shipping)), `WRITE` with `RBA` or `XRBA`, `TOKEN` of
  `READNEXT` and `READPREV`, and the code pages and `CONVERTST(NOCONVERT)` of containers.
- Still refused: `SYSID` of a described system for `LINK` and `CANCEL`, `SET` of `SEND MAP`, and the conversion of
  containers to another CCSID.
- The search record is in [evidence.md](../evidence/cics-mq.md#cics-five-options-of-enterprise-developer).

| Option | Pages of Enterprise Developer 11.0 |
| --- | --- |
| `SYSID` | READ, READNEXT, READPREV, WRITE (HRRHCAPIAR01, AR02, AR03, AW0X), READQ TS, WRITEQ TS (AR06, AW13), LINK (AL01), START, START CHANNEL (AS2C, AS2F) |
| `RBA`, `XRBA` of `WRITE` | HRRHCAPIAW0X |
| `TOKEN` of `READNEXT`, `READPREV` | HRRHCAPIAR02, HRRHCAPIAR03 |
| `SET` of `SEND MAP` | HRRHCAPIAS03; with `MAPPINGDEV` only 構文許容 (HRRHCAPIAS04) |
| conversion of containers | PUT CONTAINER (HRRHCAPIAP0H: `DATATYPE`, `CHAR`, `BIT`, `FROMCCSID`, `FROMCODEPAGE`), GET CONTAINER (HRRHCAPIAG0F: `INTOCCSID`, `INTOCODEPAGE`, `CONVERTST`, `NOCONVERT`, `CCSID`) |

The API reference was read in the PDF of CICS TS 5.3 (SC34-7402-00), with the pages of 6.x where a quote says so. Page
IDs are those of IBM Documentation.

`SYSID` of another system. A name which is neither the local system nor a described remote system is `SYSIDERR`; a
described one gets the commands for its files and queues shipped to it, see [function shipping](#function-shipping).
Both are executed.

- "The SYSID option specifies a name that is neither the local system nor a remote system that is defined by a
  CONNECTION or IPCONN definition" is `SYSIDERR` (READ, dfhp4_read; WRITE, dfhp4_write, also in 6.x).
- `RESP2` of that `SYSIDERR`:
  - 130 for the commands for files;
  - 4 for `READQ TS` and `WRITEQ TS`;
  - 18 for `LINK`, "The SYSID specified cannot be found in the intersystem table" (dfhp4_link);
  - none for `DELETEQ TS`, the commands for transient data and `CANCEL`;
  - none for `START` either: its `RESP2` 1, "The dynamic routing program rejected the START request", and 2, for
    `CHANNEL` shipped to a system which does not support it, are not about the name (dfhp4_start).
- `EIBRCODE`: byte 0 is X'D0' for the commands of files, queues, `START` and `CANCEL`, and "When SYSIDERR occurs, further
  information is provided in bytes 1 and 2 of EIBRCODE" (EIB fields, EIBRCODE, note 1 and figure 5 of the API reference
  5.3, page 899).
  - For a name which no system has, they are X'0C00', "name not that of TCTSE"; X'0C04' is "name not that of remote
    TCTSE".
  - `LINK` has no row for `SYSIDERR` in that table, so its byte 3 is `EIBRESP`, X'35', as for every condition without a
    row: "byte 3 of EIBRCODE has the same value as EIBRESP" (the note of EIBRCODE).
  - For a described system whose link is out of service they are X'0800', [below](#function-shipping).
  - A `SYSIDERR` which `cics.conditions` gives for another cause, such as a busy link, would have other bytes 1 and 2,
    which the description does not tell: a program which uses `EIBRCODE` is refused then. So is one after `SESSIONERR`
    of `cics.conditions`, whose bytes 1 and 2 tell the cause too (note 2 and figure 6), and after `ILLOGIC` of a command
    for files, whose bytes 1 to 4 have the codes of VSAM (note 6 and figure 10, page 901).
- With `SYSID`, "If you specify SYSID and omit RBA, XRBA, and RRN, you must also specify LENGTH and KEYLENGTH; they
  cannot be found in the resource definition" (dfhp4_write). Without them, "an INVREQ with RESP2=23 might occur": as
  "might" is no rule, such a command is refused.
  - `READ`, `READNEXT`, `READPREV`, `WRITE` and `REWRITE` always need `LENGTH`, "This option must be specified if SYSID
    is specified" (dfhp4_read, dfhp4_readnext, dfhp4_readprev, dfhp4_write, dfhp4_rewrite); the first four also need
    `KEYLENGTH` without `RBA` and `RRN` (and `XRBA` for `WRITE`).
  - `DELETE`, `STARTBR` and `RESETBR` need `KEYLENGTH` without `RBA` and `RRN` (dfhp4_delete, dfhp4_startbr,
    dfhp4_resetbr).
  - `LENGTH` of `WRITE` "must either be specified explicitly or must be capable of being defaulted from the FROM option"
    in assembler language or PL/I; COBOL is not named, so it has to be there.
- `LINK` with `SYSID` runs the program in the other region, as a server of a distributed program link: "A remote system
  name specified on the SYSID option takes priority over any remote system name specified on the PROGRAM resource
  definition" (dfhp4_link). There commands such as those for the terminal are `INVREQ` 200, "A distributed program link
  server application ...", and "RESP2 values are not returned for conditions occurring on DPL requests". This is not
  executed yet.
- The description has `[[cics.systems]]` with the `name` of each remote system, 1 to 4 characters, not the local one,
  and what [function shipping](#function-shipping) needs.

`WRITE` with `RBA` or `XRBA`. CICS adds the record at the end and gives its address back in RIDFLD; VSAM works out that
address, and no page of CICS tells how, so the description gives it, and this is executed.

- "For a VSAM ESDS or VSAM extended format, extended addressing ESDS, the record is always added at the end of the data
  set. CICS does not use the identification field specified in RIDFLD when calculating the relative byte address" and
  "the new RBA or XRBA is returned to the application in the record identification field specified in the RIDFLD
  option" (dfhp4_write, 5.3 and 6.x).
- RIDFLD "is an output field that contains the relative byte address (greater than or equal to zero) of the record if
  the command is successful. This RBA value is calculated for you by CICS."
- Conditions: `INVREQ` 59, "XRBA was specified, but the data set is not an extended addressing ESDS"; `INVREQ` 51, `RBA`
  for a key-sequenced file in RLS mode; `LENGERR` 10, 12 and 14 as for other files; `NOSPACE`.
- `RBA` is for "VSAM ESDS base data sets only"; what `WRITE` with `RBA` to a key-sequenced file not in RLS mode does is
  not said, so it stays refused.
- The File Handler of Micro Focus says where it puts the address of a record (Server Express 4.0 SP2, `fhexfh.htm`,
  "Relative Byte Addressing"), not how it is counted.
- The description has `new-rbas`, the address of each new record of a file in the order of the `WRITE`s, each beyond
  the records and those before it; a `WRITE` beyond the list is refused.
- `SYNCPOINT ROLLBACK` after such a `WRITE` to a recoverable file is refused: "CICS cannot remove new records added by
  the unit of work"; the global user exit XFCLDEL of the site may flag the record as deleted, and without one "CICS
  handles the unit of work as backout-failed" (Recovery and Restart Guide 5.3, SC34-7424-00, "BDAM files and VSAM ESDS
  files"). Neither is known here.

`TOKEN` of `READNEXT` and `READPREV`. For a file which is not opened in RLS mode, the default, `UPDATE` or `TOKEN` is
`INVREQ` 54. A file with `rls = true` in the description reads for update and gets a token, which is valid until the
next command of the browse, or until `REWRITE`, `DELETE` or `UNLOCK` with it.

- "If you specify UPDATE for a file accessed in non-RLS mode, CICS returns INVREQ", "TOKEN without the UPDATE keyword
  implies UPDATE", and `INVREQ` 54 is "UPDATE is not allowed because the file is not a VSAM file that is accessed in RLS
  mode" (dfhp4_readnext, dfhp4_readprev; the same in 6.x).
- The default: "If you specify RLSACCESS(NO) or allow it to default, CICS opens the file in LSR or NSR access mode"
  (FILE attributes, dfha4_attributes, 5.5).
- In RLS mode "CICS supports only one active TOKEN at a time for a given REQID. Thus, a TOKEN value remains valid only
  until the following READNEXT, READPREV, RESETBR, or ENDBR command for this browse, or until a REWRITE, DELETE, or
  UNLOCK command (whichever is first)" (dfhp4_readnext; READPREV of 5.3 does not list RESETBR). `UPDATE` is not
  allowed on `STARTBR` and `RESETBR`.
  - `RESETBR` ends the token of `READPREV` too. This is inferred: the READPREV page of 5.3 does not list `RESETBR`,
    but "CICS supports only one active TOKEN at a time for a given REQID", and "CICS supports only one TOKEN in a
    browse sequence" (READNEXT, page 457).
  - A token which is no longer valid is `INVREQ` 47 for `REWRITE`, `DELETE` and `UNLOCK`. This is inferred too: the
    texts of 47 speak of a read for update, and `UNLOCK` "invalidates the TOKEN value so that it cannot be used to
    complete an update" (dfhp4_unlock, pages 721 and 722). The tokens count on from those of `READ`.
  - "If you specify UPDATE, you must also specify TOKEN", whether in RLS mode or not: `UPDATE` without `TOKEN` is
    refused before anything runs.
  - The lock of the record does not matter here, as one task runs at a time: "The UNLOCK command does not free an
    exclusive lock held by VSAM against a record acquired by READNEXT UPDATE".
- Refused, as the pages do not say what then:
  - `REWRITE`, `DELETE` or `UNLOCK` of the file while a token of a browse which it does not name is valid; the
    message names each such token. "An UNLOCK in a browse invalidates the TOKEN returned by the last request"
    (dfhp4_readnext), and `UNLOCK` and `DELETE` speak only of the token they name (dfhp4_unlock; `DELETE` with a token
    "returned on a previous READ UPDATE or BROWSE for UPDATE request", dfhp4_delete, page 150).
  - `READNEXT` or `READPREV` with `TOKEN` of a record which the task has read for update already.
- The search record of `TOKEN` is in [evidence.md](../evidence/cics-mq.md#cics-five-options-of-enterprise-developer).
- The same pages make `CONSISTENT`, `REPEATABLE` and `NOSUSPEND` for a file not in RLS mode `INVREQ` 52, 53 and 55.
  Cobaltite ignores them, as Enterprise Developer only checks them ([above](#enterprise-developer-of-micro-focus)); its
  pages do not say whether its files are in RLS mode.

`SET` of `SEND MAP`. `SET` gives a list of pages which hold the data stream that BMS built for the device; no manual
gives that stream byte for byte, and IBM says it can change, so `SET` stays refused.

- "BMS returns formatted output by setting the pointer variable named in the SET option to the address of a page list.
  This list consists of one or more 4-byte entries": byte 0 the terminal type, bytes 1 to 3 the address of a TIOA; "An
  entry containing -1 (X'FF') in the terminal type signals the end of the page list" (Application Programming Guide
  5.3, SC34-7401-00, "Using SET", tables 51 and 52).
- The TIOA has `TIOASAA` (8 bytes), `TIOATDL` (2), 2 reserved bytes and `TIOADBA`, the "Formatted output page". "When
  you use BMS, CICS builds the entire data stream for you" ("The output datastream"); which orders it uses, and in
  which order, is not said.
- "Modify the device dependent data stream returned by BMS. This is not recommended because the format of the data
  stream is not guaranteed to remain unchanged" (CICS/MVS 2.1.2 Application Programmer's Reference, SC33-0512-1, 1991,
  "Full function BMS", page 189).
- With `TIOAPFX=YES` "the pointer returned contains the address of the TIOA prefix. The user data starts at offset
  X'0C'" (SEND MAP, dfhp4_sendmap).
- The characters of a program are ASCII here, not EBCDIC, so a 3270 stream built from them would not be the one a 3270
  gets either.
- What could be done: `SET`, then `SEND TEXT MAPPED` of the page (supported by Enterprise Developer, HRRHCAPIAS09) as a
  round trip, if the interpreter refuses a program which reads the bytes of the page.

<a id="conversion-of-containers"></a>
The conversion of containers. Code pages, `CONVERTST(NOCONVERT)` and data whose CCSID stays the same are executed;
data whose CCSID would change is refused, as that needs conversion tables which no page gives, except between the
CCSIDs of UTF-16 1200, 1201 and 1202. The CCSID of the region
is `ccsid` in `cics` of the description; a command which needs it while it is not set is
refused with a message which names the setting.

- Code pages: `FROMCODEPAGE` and `INTOCODEPAGE` take "an IANA-registered alphanumeric charset name or a Coded
  Character Set Identifier (CCSID)", and "CICS converts the IANA name into a CCSID" (PUT CONTAINER
  dfhp4_putcontainerchannel, GET CONTAINER dfhp4_getcontainerchannel).
  - The names are those of the column "IANA character set name" of "CICS-supported conversions" (dfht8kn,
    Intercommunication Guide 5.3, SC34-7415-00, chapter 35, tables 33 to 69): for example 37 is `ibm037`, 819 is
    `iso-8859-1` and `iso_8859-1`, 1200 is `utf-16`, 1208 is `utf-8`, and 1047 has none.
  - Upper and lower case are the same, as "no distinction is made between use of upper and lower case letters" (the
    IANA registry "Character Sets").
  - Digits are the CCSID: "Also use this option if you prefer to specify the CCSID in alphanumeric characters".
  - A name which is not in the list is `CODEPAGEERR` 1; with `DATATYPE(BIT)` it is `INVREQ` 34, "A data-type of BIT
    is invalid with a CCSID".
- `CONVERTST(NOCONVERT)`: "The container data is retrieved without being converted", and `CCSID` gives "the CCSID of
  the data returned by the CONVERTST(NOCONVERT) option"; it needs no CCSID of the region. Another value is `INVREQ` 5.
  With `INTOCCSID` or `INTOCODEPAGE` it is refused, as the API reference does not say what it does then.
- A container of `BIT` with `INTOCCSID` is `CCSIDERR` 3, and with `INTOCODEPAGE` `CODEPAGEERR` 3, and "The data was
  returned without any code page conversion". If the area is also too short, the command is refused, as the page does
  not say which condition comes first.
- Without a channel, when the program has no current channel, `DATATYPE` of `PUT` is `INVREQ` 1, `FROMCCSID` of `PUT`
  and `INTOCCSID` of `GET` are `INVREQ` 2, and the rest, `FROMCODEPAGE`, `INTOCODEPAGE` and `CONVERTST` among them, is
  `INVREQ` 4, "outside the scope of a currently-active BTS activity". `DATATYPE` with `FROMCCSID` is refused, as the
  page does not say whether that is 1 or 2.
- A CCSID outside 1 to 65535 is `CCSIDERR` 1, "outside the range of valid CCSID values", and such a code page in
  digits `CODEPAGEERR` 1. The pages of the containers do not give the range; CICS "accepts any decimal number of up to
  8 digits ... in the range 1 to 65535 as a code page name" (HOSTCODEPAGE of DOCUMENT CREATE, API reference 5.3,
  page 174; WEB OPEN, page 780).
- UTF-16: CICS converts between 1200, 1201 and 1202 itself, "without calling the z/OS conversion services"
  (Application Programming Guide 5.3, "Handling CCSID 1200", dfhp3_dcprep, page 296).
  - 1201 is "Unicode UTF-16 big-endian" and 1202 "Unicode UTF-16 little-endian" (Internet Guide 5.3, SC34-7416-00,
    Appendix A, Table 27, page 396; 5.6 dfhtldy). IBM's CCSID documents say the same, and that 1200 is big-endian
    too and differs from 1201 only in the defaults of the private use area
    ([search record](../evidence/cics-mq.md#cics-container-conversion)).
  - So 1200 data without a byte order mark and 1201 have the same bytes, and to or from 1202 each 16-bit unit is
    swapped.
  - "CICS respects the byte order marker for inbound conversions, but is not able to retain that information when
    handling a related outbound conversion" (dfhp3_dcprep) gives the byte order of 1200 data which starts with a
    mark, but not whether the mark is given on; the Unicode Standard and IBM's CCSID 1200 document do not agree on
    it ([search record](../evidence/cics-mq.md#cics-container-conversion)). So data of 1200 which starts with FE FF or FF FE is
    refused.
  - Also refused: a byte order mark at the start of 1201 or 1202 data, as no page says what it does; and an odd
    number of bytes.
- Conversions which stay refused:
  - by CICS's own tables: "Earlier releases of CICS used a set of tables to carry out conversions, and conversions that
    use those tables continue to be supported. If CICS needs to carry out a conversion between a pair of CCSIDs that
    are not supported by these tables, the z/OS conversion services are used" (dfhp3_dcprep). No page found gives the
    bytes of those tables.
  - by the z/OS conversion services: "Those CCSIDs used as part of CICS applications must be made known to the system
    programmers responsible for maintaining the z/OS Conversion Image" (Application Programming Guide 5.3,
    "Preparing for code page conversion with channels", dfhp3_dcprep). So `CCSIDERR` 2, "an unsupported combination",
    depends on the site. The tables of IBM's CDRA ([reference](../../reference/README.md), one pair so far) give the
    bytes of each technique, but CICS does not say which technique its image uses.

<a id="function-shipping"></a>
#### Function shipping

A command for files or queues with `SYSID` of a system which `cics.systems` describes is shipped to it: it runs against
the files and queues of that system, with the conditions of local ones. `START` to such a system is only written. A
system whose link is out of service gives `SYSIDERR`.

```toml
[cics.assign]
SYSID = "CICA"                        # the local system

[[cics.systems]]
name = "CICB"
[[cics.systems.files]]
name = "CUST"
key = { start = 1, length = 2 }
record-length = 5
records = ["01REM"]
recoverable = true
[[cics.systems.ts]]
name = "Q"
items = ["one"]

[[cics.systems]]
name = "CICC"
out-of-service = true
```

- A system has `files`, `ts` and `td` as `cics` has them. Without `ts`, a command for its temporary storage queues is
  refused, as for the local ones.
- "The mirror transaction executes the request on your behalf", and "the resource definitions on the local system are
  not referenced, unless the SYSID option names the local system" (Intercommunication Guide 5.3, SC34-7415-00,
  "Introduction to programming for function shipping", p. 251).
  - A browse, a `READ UPDATE` and the `SET` of a `READ` of a remote file are not those of the local file of the same
    name.
  - A `TOKEN` is unique among all systems.
- "Requests that are shipped to a remote system can raise any of the exception conditions for the command that can occur
  if the resource is local" ("Function shipping exception conditions", p. 253): `NOTFND`, `INVREQ` 26 of `KEYLENGTH`,
  `LENGERR` and the others, with their `RESP2`.
- A sync point is that of the remote systems too, so `SYNCPOINT ROLLBACK` gives back what was changed in their files and
  queues with `recoverable = true`.
  - "the intercommunication component exchanges sync point messages with any mirror transactions that have not yet
    ended" ("CICS function shipping", p. 45).
  - Synchronization level 2 "is the equivalent of full CICS syncpointing, including rollback" ("Synchronization levels",
    p. 28).
- `START` with `SYSID` "is thus essentially a special case of CICS function shipping" ("Starting a transaction on a remote
  system", p. 259). The task runs on the other system, so the command is written and no task is started here.
- `WRITEQ TD` needs the length of a fixed-length record of a remote queue (p. 252). In COBOL the translator gives
  `LENGTH` from `FROM` ("LENGTH options in CICS commands", API reference 5.3, p. 11).
- Still refused:
  - `LINK` to such a system, which would run the program there as the server of a distributed program link;
  - `CANCEL`, as the description does not tell which `START` requests that system has;
  - `START NOCHECK` to a system whose link is out of service, see below.
- The conditions which only a real link has are not made up: a busy link with `QUEUELIMIT` reached, `ISCINVREQ`, and the
  abends `AIPM`, `ATNI` and `AZI6` of the mirror (p. 253). `cics.conditions` can give the first two.

`out-of-service = true`. "The link to the remote system is out of service" is `SYSIDERR` (p. 253), with the `RESP2` of
each command:

| Command | `RESP2` | Source |
| --- | --- | --- |
| files | 130 | "SYSIDERR also occurs when the link to the remote system is closed" (dfhp4_read, dfhp4_delete) |
| `READQ TS`, `WRITEQ TS` | 4 | "The link to the remote system is closed" is one of its cases (dfhp4_readqts, dfhp4_writeqts) |
| `DELETEQ TS`, transient data, `START`, `CANCEL` | none | dfhp4_deleteqts, dfhp4_writeqtd, dfhp4_start, dfhp4_cancel |
| `LINK` | 28 | "The remote system specified by SYSID is not in service" (dfhp4_link) |

- Bytes 1 and 2 of `EIBRCODE` are X'0800', "no session available, all sessions are out of service, or released, or
  being quiesced", under X'08..', "sysid is not available" (figure 5 of EIBRCODE, API reference 5.3, p. 899). `LINK`
  has byte 3 = `EIBRESP`, as above.
- `START NOCHECK` is refused: with `NOCHECK` the site can have it "queued locally, and forwarded when the required link
  is in service", by `LOCALQ(YES)` or the exits `XISLCLQ` and `XISQLCL` ("Local queuing of START commands", p. 59),
  which the description does not tell.

#### `READ` with `TOKEN`

`READ` with `TOKEN` reads for update, as "If you specify TOKEN it implies update" (READ, dfhp4_read), and a task can
hold several records of a file so.

- `REWRITE`, `DELETE` and `UNLOCK` with that `TOKEN` are for its record; one which is not in use is `INVREQ` 47, and
  without `TOKEN` they are for the `READ UPDATE` without one (REWRITE dfhp4_rewrite, DELETE dfhp4_delete, UNLOCK
  dfhp4_unlock).
- The pages only say that the value is unique; here it counts from 1.

Refused:

- of which the pages say nothing:
  - `READ UPDATE` of a record which the task has read for update already;
  - `TOKEN` of a record of another file;
  - `DELETE` with both `TOKEN` and `RIDFLD`, which Enterprise Developer only checks the syntax of (HRRHCAPIAD0F).

#### Entry-sequenced files

The records of an entry-sequenced file are by their addresses, which the description has, as no page of CICS tells how
they are counted: "each record is identified by its relative byte address (RBA)", "After a record has been stored in an
ESDS, its RBA remains constant" (dfhp3mk).

- So `WRITE` to one takes the next address of `new-rbas` of the description
  ([above](#five-options-of-enterprise-developer)); Enterprise Developer fully supports it (HRRHCAPIAW0X).
- RIDFLD needs `RBA`, or `XRBA` for an extended one (dfhp3a8); `XRBA` for another file is `INVREQ` 59 and `DELETE` is
  `INVREQ` 21 (READ dfhp4_read, DELETE dfhp4_delete).
- An address where no record begins is `ILLOGIC`, `RESP2` 110, for `READ` and for a browse, with `GTEQ` too: "If no
  record is found matching the RBA specified in the STARTBR command, the ILLOGIC condition is raised" (CICS/MVS 2.1.2
  Application Programmer's Reference, SC33-0512-1, p. 80). For a browse 0 is the start of the file, whatever the address
  of its first record, but `ILLOGIC` in a file without records, and X'FF' the end (Application Programming Guide 5.3, SC34-7401-00, pp. 595-596).

Refused:

- `RBA` of a key-sequenced file, whose addresses "can change during the transaction" (dfhp3a8) and are not in the
  description;
- `RBA` of an extended file, which "CICS treats ... as being the top half of 8-byte XRBAs" (dfhp3_esds_upgrade);
- `REWRITE` with another length, as "You cannot ... alter their lengths" (dfhp3mk) does not tell the condition.

#### Spool reports

What `SPOOLCLOSE` keeps goes to the standard output, after the command: "In all other cases, the default disposition is
KEEP" (SPOOLCLOSE, dfhp4_spoolclose). The pages say that the token is "CICS-allocated" and has 8 characters, not what it
holds; here it counts. The values of EIBFN are those of Appendix A of the Application Programming Reference of CICS TS
for OS/390 (SC33-1688-02).

Refused:

- a report which is open at `SYNCPOINT`, `RETURN` or the end of the task, as SPOOLOPEN OUTPUT (dfhp4_spoolopenoutput)
  says CICS deletes it then and SPOOLCLOSE that it keeps it;
- a second open report, as the pages do not say whether that is `SPOLBUSY`;
- a `CLASS` other than a letter or a digit, as they do not say which are valid.

#### Documents

Documents last as long as the task. `DOCTOKEN` counts, as the pages say only that it has 16 bytes. EIBFN is that of the
API reference of CICS TS 5.3.

- A template takes `#set`, `#echo`, `#include` (at most 32 levels, else `TEMPLATERR`) and `&NAME;`, though not inside an
  HTML comment; a `#set` gives the value only if the program has not set the symbol, and the last `#set` of the template
  counts ("Embedded template commands", "Using symbols in document templates", "Symbols in HTML comments", Application
  Programming Guide of CICS TS 5.3, SC34-7403).
- Values from `SET` are unescaped, `+` as a space and `%XX` as that byte, and `DELIMITER` cannot be null, shift-out,
  shift-in, a space, `+`, `:`, `=`, `%` or `\` ("Rules for specifying symbols and symbol lists").

Refused:

- other template commands such as `#exec`;
- what `RETRIEVE` gives without `DATAONLY`, whose format neither the API reference of 5.3 (SC34-7402-00) and of TS for
  OS/390 (SC33-1688-02), nor the Application Programming Guide, nor the pages of Enterprise Developer, nor a web search
  ("DOCUMENT RETRIEVE" DATAONLY format bookmarks) describes;
- `DOCSIZE`, `HOSTCODEPAGE`, `CLNTCODEPAGE` and `CHARACTERSET`, which need conversions;
- a symbol list with an invalid name or a symbol without a value, as the pages do not say where the offset in RESP2 of
  `SYMBOLERR` and `TEMPLATERR` counts from;
- the bookmark `TOP`;
- bookmarks which `FROMDOC` would repeat;
- `INSERT` over data holding bookmarks.

#### CICS web support

CICS web support is that of CICS as an HTTP server, for the request in `cics.web`, which the first task gets; a task
which `START` started has none, so that its commands are `INVREQ` 1. EIBFN is that of the API reference of CICS TS 5.3
(SC34-7402-00).

The request:

- `WEB PARSE URL` with a URL and `WEB SEND` with a `MEDIATYPE` which are not ASCII are refused, naming the bytes: a
  URL (RFC 3986, 2) and a media type (RFC 6838, 4.2) are ASCII, and the API reference does not say what CICS does
  with other bytes (test `cics_names_url_and_media_type_which_are_not_ascii_dfhp4_webparseurl`).

- Its texts are in the characters of the program, as CICS gives them in the code page of LOCALCCSID, and with no
  conversion option "no code page conversion takes place" of the body (WEB RECEIVE).
- Names of form fields and query parameters are compared without case, as the pages say, and names of headers too, as
  RFC 7230 says.
- Form fields are in the query string with GET and in the body with POST, of `application/x-www-form-urlencoded`; a body
  of another type is "The form type is unknown", `LENGERR` 153 for READ and `INVREQ` 153 for STARTBROWSE, as the pages
  have it.
- The container of `WEB RECEIVE TOCONTAINER` is CHAR for "a type that begins with text/ or a type that contains +xml"
  ("IANA media types and character sets", CICS TS 5.4) or none, of CCSID 819, ISO-8859-1, and else BIT.
- A length which the syntax has as optional, such as `NAMELENGTH` of WRITE HTTPHEADER, is that of its area, as "the
  translator defaults certain lengths" ("LENGTH options in CICS commands").

What is sent goes to the standard output, with `ACTION(EVENTUAL)`, the default, at the end of the task, and only the
last such response:

- `WEB response`, the status and the reason phrase;
- the headers which the program wrote;
- `Content-Type` of `MEDIATYPE` and `Connection: close` of `CLOSE` unless it wrote them;
- and the body.

CICS adds other headers, such as Date and Content-Length, which are not shown; the pages do not say which reason phrase
it gives without `STATUSTEXT`, so none is shown. A chunked response without `CHUNKEND` ends the task with the abend
AWBP.

Refused:

- WEB OPEN, CONVERSE and CLOSE, and `SESSTOKEN`, `URIMAP` and `REALM`, which are of CICS as an HTTP client, as there is
  no server;
- the conversions of code pages (`SRVCONVERT`, `CHARACTERSET`, `CLNTCODEPAGE`, `HOSTCODEPAGE`, and a charset other than
  ISO-8859-1 for a CHAR container);
- `DOCSTATUS`, as DOCDELETE and NODOCDELETE are not in the lists of CVDAs, though `DOCDELETE` and `NODOCDELETE` can be
  written;
- forms of multipart/form-data, and form fields of methods other than GET and POST;
- `INTO` without `MAXLENGTH`, which WEB RECEIVE says is `INVREQ` 16, which its conditions do not have;
- a second response after `IMMEDIATE`, of which the pages say only "an error is returned";
- trailing headers, as the pages do not say which are "not allowed as a trailing header", and WEB WRITE HTTPHEADER after
  a response of `ACTION(EVENTUAL)`;
- WEB READ HTTPHEADER of a header which the request has more than once;
- `MEDIATYPE` of WEB RECEIVE without a Content-Type;
- lengths which are not more than zero where the pages give no condition (`NAMELENGTH` of READ HTTPHEADER,
  `METHODLENGTH`, `QUERYSTRLEN`, those of PARSE URL);
- in PARSE URL a fragment, a URL without a path, and a scheme other than HTTP and HTTPS without a port.

Checked:

- the API reference of 5.3 and of TS for OS/390;
- the Application Programming Guide of 5.3;
- the pages of Enterprise Developer (tables of support only);
- IBM's pages "CVDAs and numeric values in numeric sequence" (dfha813, 5.5), "IANA media types and character sets"
  (dfhtl_iana, 5.4) and "Code page conversion for CICS as an HTTP server" (dfhtl_cpcserver, 5.5);
- web searches ("DOCDELETE" CVDA numeric value; "text media type" WEB RECEIVE TOCONTAINER).

## Search records

<a id="search-retrieve-set"></a>
#### Until when `RETRIEVE SET` is valid

For [`RETRIEVE SET`](#storage-and-channels), searched the web with `"RETRIEVE" "SET" CICS pointer "valid until"`,
`"The minimum life of a SET buffer" CICS Transaction Server` and
`"EXEC CICS RETRIEVE" SET pointer storage freed released "end of task" OR "syncpoint"`, among others. They found the
INTO and SET page of TXSeries 9.1, which is not for `RETRIEVE`.

<a id="search-ed-labels"></a>
#### The labels of Enterprise Developer

Searched for a page which explains the labels:

- the help of Enterprise Developer at docs.rocketsoftware.com and microfocus.com (the English pages of microfocus.com
  now end at a page which is not found);
- the pages of Enterprise Developer 3.0, 5.0, 8.0, 10.0 and 11.0 at amc.rocketsoftware.co.jp (3.0 has no labels; 8.0 in
  English has "Full" and "Recognized");
- the web with `Enterprise Developer "CICS Support" operand "Syntax checked" "Syntax accepted"`,
  `Micro Focus Enterprise Server CICS commands "syntax checked" meaning ignored`,
  `"The READ function is supported" CICS Micro Focus` and
  `docs.rocketsoftware.com enterprise developer HRRHCAPIAR01 READ CICS`. The second of these found the COBEC messages.
