# When a directive is refused (Micro Focus)

What to change or set when Cobaltite refuses a program because of a directive, because of a value which the directive does not have in the version which is set, because a directive is missing whose default the manuals do not settle, or because of a file of directives which may count.

Also here:

- a record which gets another length by a directive: [`COMP-1` groups with `DIALECT"ACU"`](#comp-1-groups-with-dialectacu);
- [the record after a `WRITE` with `FDCLEAR`](#the-record-after-a-write-with-fdclear);
- an `IF` which ends at [`READY TRACE.` on a line of its own](#ready-trace-reset-trace-and-enter-on-a-line-of-their-own).

Related: [effects of the directives](../dialects/compatibility/option-effects.md) · [differences between the versions](../dialects/dialect-versions.md) · [directives of Micro Focus](input/README.md#directives-of-micro-focus) · [all docs](../README.md)

**The program is refused before it runs, and nothing of it is executed.** A message with a code, [`UDI007`](#pic-n-and-pic-g-without-dbcs), [`UDI073` or `UDI074`](#values-which-came-with-a-later-version), can be accepted, and the program then runs with a warning; so can `UDI030`, `UDI078` and `UDI079` of the files of [`INDD` and `OUTDD`](#dialects-of-the-mainframe), the last two of which come up only while the program runs. No level of `--unspecified` accepts the others: the manuals settle them, no page tells what happens ([dialects of the mainframe](#dialects-of-the-mainframe)), or you choose the file ([several folders](#cobdir-with-several-folders), [the version](#cobol-dir-and-cobopt-by-version), [`directives.mf`](#directives-mf)).

## From the message to the remedy

| The message has | Why | What to do |
| --- | --- | --- |
| `…, a boolean data item after the variable-length table … in the same record, which ODOSLIDE does not allow` | With `ODOSLIDE` the items after the table move, and a boolean data item cannot | [Give the boolean data item a record of its own](#odoslide-with-boolean-data-items) |
| `…, which is after the variable-length table … in the same record, as that holds the boolean data item …, which ODOSLIDE does not allow` | The table itself holds boolean data items | [Give what comes after the table a record of its own](#odoslide-with-boolean-data-items) |
| `…, a variable-length table after the boolean data item … in the same record, which ODOSLIDE does not allow` | From 5.0 on the table cannot come after a boolean data item either | [Give the boolean data item a record of its own](#odoslide-with-boolean-data-items) |
| `not supported: the option SSRANGE"3", which came with Visual COBOL and Enterprise Developer 3.0 …` | The version which is set is before 3.0 | [Set the version, or leave out the value](#values-which-came-with-a-later-version) |
| `not supported: the option SSRANGE"2", as the list of values of SSRANGE up to 2.3 Update 2 has only 1 … (UDI073 …` | No page tells whether the version which is set has the value | [Set the version, leave out the value, or accept `UDI073`](#values-which-came-with-a-later-version) |
| `not supported: the option COMP-6"3", as the page of COMP-6 up to 4.0 has only 1 and 2 … (UDI074 …` | No page tells whether the version which is set has the value | [Set the version, take the directive away, or accept `UDI074`](#values-which-came-with-a-later-version) |
| `… on UNIX the page of DBCS gives NODBCS as the default … give DBCS or NODBCS in the program … (UDI007 …` | A program for UNIX has `PIC N`, `PIC G` or a DBCS literal, and neither `DBCS` nor `NODBCS` | [Write `DBCS"3"`](#pic-n-and-pic-g-without-dbcs) |
| `… the page of DBCS of … gives NODBCS as the default on every platform … give DBCS or NODBCS in the program … (UDI007 …` | The same with 2.1 to 4.0 or levels 8 to 10, on Windows too, and with level 11 on Windows | [Write `DBCS"3"`](#pic-n-and-pic-g-without-dbcs) |
| `… the default of DBCS is DBCS"3" on Windows and NODBCS on UNIX …, and the rules do not tell the platform …` | The same, and nothing tells Cobaltite for which system the program is | [Write `DBCS"3"`](#pic-n-and-pic-g-without-dbcs), or [set the platform](copybooks.md#set-the-platform) |
| `… DBCS"3" is not the default up to level 7 … give DBCS or NODBCS in the program, DBCS"3" if it is to have PIC N, PIC G and DBCS literals` | The same with a version up to level 7, on Windows too | [Write `DBCS"3"`](#pic-n-and-pic-g-without-dbcs) |
| `… NODBCS is in effect, the default on UNIX at level 11 … give DBCS"3" in the program` | The same for UNIX with Server Express 2.0 or 2.2, where `NODBCS` is the default | [Write `DBCS"3"`](#pic-n-and-pic-g-without-dbcs) |
| `… at level 11 NODBCS is the default on UNIX …, and the rules do not tell the platform: give DBCS"3" in the program …` | The same at level 11, and nothing tells Cobaltite for which system the program is. `DBCS"3"` is the default on neither | [Write `DBCS"3"`](#pic-n-and-pic-g-without-dbcs) |
| `not supported: COBDIR has several paths, …, and there is …, but no page tells whether cobol.dir is looked for in each of them …` | `COBDIR` is a list, and a folder of it has `etc/cobol.dir` | [Put the file in the current folder, or set `COBDIR` to one folder](#cobdir-with-several-folders) |
| `not supported: COBDIR has several paths, …, and there is …, but no page tells whether cobopt is looked for in each of them …` | The same with `etc/cobopt`, for UNIX | [Set `COBDIR` to one folder](#cobdir-with-several-folders) |
| `not supported: COBDIR has several paths, …, and there is …, but no page tells whether the file of directives … is looked for in each of them …` | `USE` or `DIRECTIVES` names a file which is only in a folder of the list | [Put the file in the current folder, or give its whole path](#cobdir-with-several-folders) |
| `not supported: … is there, but no version of Micro Focus is set, and up to 2.2 Update 1 the compiler looks for cobol.dir in the folder of COBDIR itself, later in its folder etc …` | `cobol.dir` is in the folder of `COBDIR` itself, where older compilers look, and no version is set | [Set the version](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no page was found which tells whether this version looks for cobol.dir in the folder of COBDIR itself or in its folder etc: …` | The version is one whose manual was not found | [Put the file in the current folder](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but the page of 2.3 tells that cobol.dir is looked for in the folder of COBDIR itself, but those of 2.2 Update 2 and 2.3 Update 1 in its folder etc …` | `MF:VC-2.3` is set, and a `cobol.dir` is in `etc` | [Put the file which counts in the current folder](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no version of Micro Focus is set, and COBOL 3.2 reads cobopt in the folder of COBDIR itself, Server Express 4.0 SP2 and later ones in its folder etc …` | `cobopt` is in the folder of `COBDIR` itself, for UNIX, and no version is set | [Set the version](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no page was found which tells whether this version reads cobopt in the folder of COBDIR itself or in its folder etc: …` | The version is one whose manual was not found, for UNIX | [Give the file with `COBOPT`](#cobol-dir-and-cobopt-by-version) |
| `not supported: … gives directives for …, but neither it nor one in a folder above is marked @root …` | `directives.mf` has directives for the source, and no file on the way up has `@root` | [Write `@root` in the uppermost one](#directives-mf) |
| `not supported: …directives.mf, line …: …, or give the directives with --directives, …` | A line of `directives.mf` counts for the source, and the pages do not tell what it means | [Write what the message names](#directives-mf) |
| `directives.mf gives … other directives than …: they are taken once for all the sources given …` | Sources given together match other patterns | [Give them separately, or in a project](#directives-mf) |
| `not supported: … has the line …, but …, and no page tells what cob makes of that …` | A copybook is looked for in COBCPY, and the last line `set COBCPY=…` of `cobopt` or `COBOPT` has a `$`, quotes, a space or a second variable | [Write the folders themselves, one variable a line](#cobol-dir-and-cobopt-by-version) |
| `not supported: … has the line …, and no page tells whether cob, which has read its files by then, reads others by the new value …` | A line of `cobopt` sets `COBDIR` or `COBOPT` | [Take it out, and set it in the environment](#cobol-dir-and-cobopt-by-version) |
| `The environment variable COBOPT names a file with options of cob, …, which is not there …` | `COBOPT` has a path, and there is no such file | [Correct `COBOPT`](#cobol-dir-and-cobopt-by-version) |
| `warning: … has the line …, so the folders of COBCPY are …, not those of …` | `cobopt` or `COBOPT` sets other folders for COBCPY than `--cobcpy` or `cobaltite.toml`, and its line counts | [Take one of the two out](#cobol-dir-and-cobopt-by-version) |
| `not supported: the option COPYPATH…, with a : in its list, which parts the folders on UNIX alone …` | Colons part the folders of `COPYPATH` only for UNIX, from 10.0 on | [Write `;` between the folders](../dialects/compatibility/sources.md#cobcpy-and-copypath), or [set the platform](copybooks.md#set-the-platform) |
| `not supported: DISPLAY without UPON with OUTDD"SYSOUT 121 R", with which it writes to a file … (UDI030 …` | `DIALECT"ENTCOBOL"` and the other dialects of the mainframe set `OUTDD`: a `DISPLAY` then writes to a file, not to the terminal, and no manual lays out the records which they set | [Write `NOOUTDD`, or `OUTDD` with lines of text, after `DIALECT`](#dialects-of-the-mainframe) |
| `not supported: ACCEPT AMOUNT at the end of the file SYSIN, which it reads by INDD … (UDI078 …`, or `opening SYSIN …` | `DIALECT"ENTCOBOL"` and the other dialects of the mainframe set `INDD`: `ACCEPT` reads the file `SYSIN`, not the terminal. The file is not there, or it has no more records | [Give the file, or write `NOINDD` after `DIALECT`](#dialects-of-the-mainframe) |
| `not supported: a program with parameters with STICKY-LINKAGE without a value, which DIALECT"COBOL370" of this release sets … (UDI075 …` | From 2.1 to 2.2 Update 1 some of these dialects set `STICKY-LINKAGE` without its value | [Write `STICKY-LINKAGE"1"` or `"2"` after `DIALECT`](#dialects-of-the-mainframe) |
| `not supported: …, a level 78 constant with AND, OR, EXCLUSIVE OR or NOT beside another operator under LEVEL78-PREC …` | With `LEVEL78-PREC` no page tells whether `AND` or `+` comes first | [Put parentheses around the part which comes first](#operators-of-level-78-with-level78-prec) |
| `a subscript of … is …: with NOBOUND, what is behind a table is read only with NOBOUNDOPT too …` | The program has `NOBOUND`, or a directive which sets it, and the subscript leads outside the table | [Correct the subscript, or see what the directives do](table-bounds.md) |
| `not supported: opening …, an indexed file, whose SELECT has IDXFORMAT"0" and this statement IDXFORMAT"3" …` | `IDXFORMAT` or `FILETYPE` comes between the `SELECT` and the `OPEN` | [Set it before the `SELECT`](#directives-in-the-middle-of-a-program) |
| `not supported: opening …, an indexed file, whose SELECT has KEYCHECK and this statement NOKEYCHECK …` | `KEYCHECK` or `NOKEYCHECK` comes between the `SELECT` and the statement which opens the file | [Set it before the `SELECT`](#directives-in-the-middle-of-a-program) |
| `not supported: the option … behind the first statement of a program: its page lets it be in any $SET …` | `SWITCH-TYPE` and `REMAINDER` are one for the whole program here | [Set it before the first statement](#directives-in-the-middle-of-a-program), if it is for the whole program |
| `not supported: the option …, which is not before a program: its page lets it be in any $SET …` | `CASE`, `FLAG`, `FLAGAS`, `SAA`, `OOCTRL` and `P64` are one for the whole program here | [Set it before the program](#directives-in-the-middle-of-a-program), if it is for the whole program |
| `not supported: …, a COMP-6 item of 11 digits or more with COMP-6"1" …` | A null byte is before such an item, and no page tells whether it counts in a table, in the record of a file, or where the item redefines one of another kind | Take `COMP-6"1"` away if the data is packed decimal; else put the item into a group: `05 T OCCURS 2.` with `10 A PIC 9(11) COMP-6.` in it |
| `not supported: …, with SYNCHRONIZED and MFSYNC"4", as its page has only the boundaries of items of 2, 4 and 8 bytes …` | An item with `SYNC` has another size, such as 3 bytes | Give the item a size of 2, 4 or 8 bytes, or take `SYNC` away: `NOMFSYNC` does the same for all |

## ODOSLIDE with boolean data items

**A program is affected if it has `ODOSLIDE` and a record with both a variable-length table (`OCCURS … DEPENDING ON`) and a boolean data item (`PIC 1`).** Without `ODOSLIDE`, the default, such a record is taken. This program is refused:

```cobol
      $SET ODOSLIDE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FLAGS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 2.
       01 ORDER-REC.
          05 ITEM-CODE OCCURS 1 TO 3 DEPENDING ON N PIC X.
          05 IS-PAID PIC 1.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```
cobaltite run --dialect MF FLAGS.cbl
```

```
not supported: IS-PAID, a boolean data item after the variable-length table ITEM-CODE in the same record, which ODOSLIDE does not allow (GUID-653C3E8B; HRCDRHCDIR4N from 5.0 on)
```

- **Remedy at every version:** take the boolean data item out of the record and give it one of its own:

```cobol
       01 PAID-REC.
          05 IS-PAID PIC 1.
```

- **Up to 4.0** the boolean data item can also stand before the table in the same record. From 5.0 on, and with `MF` without a version, that is refused too.
- **Without `ODOSLIDE`:** if the program does not need the items after the table to move, take the directive away or write

```
      $SET NOODOSLIDE
```

  Each item then stays where it is with the greatest number of elements. That changes the layout of the record: do not do it if the record is written to a file or passed to a program which expects the shorter one.

## Values which came with a later version

**A program is affected if a version is set which is older than the value.** `dialect = "mf"` or `--dialect MF`, without a version, takes all values of this table.

| Value | Taken from | In an earlier version |
| --- | --- | --- |
| `SSRANGE"3"` | 3.0 (level 19), which brought it | refused |
| `SSRANGE"2"` | 3.0 (level 19) | refused, or accepted as `UDI073` |
| `COMP-6"3"` | 2.2 Update 2, and level 18 | refused, or accepted as `UDI074` |
| `FP-ROUNDING"COBOL370"` | 5.0 (level 20) | refused: up to 4.0 its name is `"COB370"` |
| `FP-ROUNDING"ISO2002"` | 2.2 Update 2 (level 18) | refused: leave the directive out, which has the same effect |
| `FP-ROUNDING"ENTCOBOL"`, `"MVS"`, `"OS390"` | level 12 | refused: write `"VSC2"`, which rounds the same |

This program is refused, as `SSRANGE"3"` came after 2.3 Update 2:

```cobol
      $SET SSRANGE"3"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PART.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(5) VALUE "abcde".
       01 L PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           DISPLAY X(1:L)
           STOP RUN.
```

```
cobaltite run --dialect MF:VC-2.3-U2 PART.cbl
```

- **If your compiler takes the value,** the version is set too low. Set the one which you use, in `cobaltite.toml` or on the command line:

```toml
[project]
sources = ["."]

[source]
dialect = "MF:VC-3.0"
rules = ["MF"]
```

```
cobaltite run --project . PART.cbl
cobaltite run --dialect MF:VC-3.0 --rules MF PART.cbl
```

  `rules = ["MF"]` and `--rules MF` name the storage rules, for which `run` asks at every version whose storage pages were not read, such as 3.0, 4.0 and 5.0. They are those of the dialect.

- **If the version is right, and the value is `"3"`,** your compiler does not have it. Leave the value out:

```
      $SET SSRANGE
```

  Cobaltite checks the parts of items at every value. Only `SSRANGE"3"` lets a part have the length 0 when the program runs; with the others the program stops there.
- **For `SSRANGE"2"` and `COMP-6"3"` in an earlier version** no page tells whether the compiler has the value. Cobaltite does the same with `SSRANGE"2"` as with `SSRANGE`, and takes `COMP-6"3"` as 2.2 Update 2 does: packed decimal without a sign. So leave the value or the directive out, or accept the point for one command or for the project:

```
cobaltite run --dialect MF:VC-2.3-U2 --unspecified UDI073=unguaranteed PART.cbl
```

```toml
[unspecified]
rules = { UDI073 = "unguaranteed", UDI074 = "unguaranteed" }
```

  If the point is accepted, nothing promises that a Micro Focus compiler of that version takes the value.

**`FP-ROUNDING"COB370"` is taken from level 11 to 4.0 only.** From 5.0 on, and without a version, it is refused, as the page of the directive has `"COBOL370"` instead (HRCDRHCDIR8R). This program is refused:

```cobol
      $SET FP-ROUNDING"COB370"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ROUND.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(3).
       PROCEDURE DIVISION.
           COMPUTE N = +7.6E0
           DISPLAY N
           STOP RUN.
```

```
cobaltite run --dialect MF ROUND.cbl
```

- **With 5.0 or later,** write `FP-ROUNDING"COBOL370"`. The program then shows `008`.
- **With 2.1 to 4.0,** keep the name and set the version, as `--dialect MF:VC-4.0 --rules MF`. The result is the same.

## COBDIR with several folders

**A command is refused if `COBDIR` is a list of folders, one of them has a file of directives, and that file would count.** The folders are apart by `:` or `;`. The files are `etc/cobol.dir`, on UNIX `etc/cobopt`, and what `USE` and `DIRECTIVES` name. The pages of Micro Focus speak of one folder for them, so Cobaltite cannot tell whether your compiler reads the file. A file which gives no directive does not count: an empty one, one of comments, or a `cobopt` with only lines such as `set COBPATH=…` or `cobextn: …`. If no folder of the list has a file which counts, nothing changes.

With a file `/opt/app/etc/cobol.dir`, this program is refused:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HELLO.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```
export COBDIR=/opt/cobol:/opt/app
cobaltite run --dialect MF HELLO.cbl
```

```
not supported: COBDIR has several paths, /opt/cobol:/opt/app, and there is /opt/app/etc/cobol.dir, but no page tells whether cobol.dir is looked for in each of them
```

- **`cobol.dir`, if your compiler reads it:** copy it to the current folder, with `--project` to the folder of the project. It is looked for there first, and `COBDIR` can stay as it is:

```
cp /opt/app/etc/cobol.dir .
```

- **`cobol.dir`, if your compiler does not read it:** give `NOCOBOLDIR`, on the command line or as `directives = ["NOCOBOLDIR"]` under `[source]` in `cobaltite.toml`:

```
cobaltite run --dialect MF --directives NOCOBOLDIR HELLO.cbl
```

- **`cobopt`:** set `COBDIR`, for Cobaltite, to the one folder whose `etc/cobopt` your compiler reads. The other folders are then not looked in: if your compiler reads the `cobol.dir` or the `cobsql.dir` of one of them, copy it to the current folder first, as above:

```
export COBDIR=/opt/app
```

- **A file which `USE` or `DIRECTIVES` names:** put it in the current folder, or give its whole path.

<a id="cobol-dir-and-cobopt-by-version"></a>
## cobol.dir and cobopt by version

**In which folder of `COBDIR` a `cobol.dir` counts depends on the version, so set the version which you compile with.** The current folder always comes first.

| Version | `cobol.dir` | `cobopt` (UNIX) |
| --- | --- | --- |
| COBOL 3.2 | `$COBDIR` | `$COBDIR` |
| Server Express 4.0 SP2 to 5.1; 2.1, 2.2, 2.2 Update 1, 2.3 | `$COBDIR` | `$COBDIR/etc` |
| 2.2 Update 2, 2.3 Update 1 and later | `$COBDIR/etc` | `$COBDIR/etc` |
| Other versions before 2.1 | no page found: a file in either place is refused | the same up to Server Express 4.0 SP1 |

Without a version, that of the latest counts, and a file in the other place is refused. So is a `cobol.dir` in `$COBDIR/etc` with `MF:VC-2.3`, as the versions before and after 2.3 look there. With a file `/opt/microfocus/cobol.dir`, this is refused:

```
export COBDIR=/opt/microfocus
cobaltite run --dialect MF HELLO.cbl
```

- **Set the version**, here Server Express 5.0. In `cobaltite.toml` it is `dialect = "MF:SX-5.0"` with `rules = ["MF"]` under `[source]`:

```
cobaltite run --dialect MF:SX-5.0 --rules MF HELLO.cbl
```

- **For `MF:VC-2.3`, and for a version whose page was not found,** put the `cobol.dir` which your compiler reads in the current folder, with `--project` in the folder of the project. Give `NOCOBOLDIR` only if it reads none: neither file is then read.
- **For a `cobopt` with a version whose page was not found,** first put the `cobol.dir` and the `cobsql.dir` which your compiler reads in the current folder, as they are no longer looked for in the old `COBDIR`. Then set `COBOPT` to the path of the `cobopt` which it reads, if it reads one, and `COBDIR` to a folder without these files. If `COBOPT` has options already, write them at the end of a copy of that file, and name the copy. Here `unix.toml` is [the rule file for UNIX](#pic-n-and-pic-g-without-dbcs):

```
export COBOPT=/opt/microfocus/cobopt
export COBDIR=/opt/empty
cobaltite run --dialect MF:SX-2.2 --rules unix.toml HELLO.cbl
```

`COBOPT` has either options, as `-C TRUNC`, or the path of a file with such options, seen from the current folder, as `COBOPT=temp/options`. If there is no such file, Cobaltite says so and runs nothing.

**A line `set COBCPY=…` in `cobopt` or `COBOPT` gives the folders of COBCPY on UNIX**, in place of `--cobcpy` and of `cobcpy` in `cobaltite.toml`, as `cob` sets the variable for the compiler. A warning tells it where the folders differ. The last such line counts:

```
set COBCPY=/u/app/copy:/u/shared/copy
```

- Write the folders themselves, and one variable a line: a line with `$HOME`, quotes, a space or a second variable is refused, as no page tells what `cob` makes of it. It stops a `COPY` only where no folder before those of COBCPY has the copybook, and not with `COPYPATH` or `COPYSEARCH"RM"`, nor where a later line sets COBCPY.
  - With a version before 2.1, and with `COPYSEARCH"RM-EXPANDED"`, only the first folder settles it: that of the program, or the current one with `COPYSEARCH"RM-EXPANDED"`. A copybook of `-I` or of `paths` is then refused too, as no page tells whether these come before COBCPY.
  - Cobaltite does not see what the folders of such a line have. If a folder before them has `CUSTREC.cpy` and one of them `CUSTREC.cbl`, it takes the first without a message, where it refuses the two if it knows the folders. Write the folders themselves to have this checked.
- Where you set `COBOPT` in a shell, use double quotes, as in `export COBOPT="set COBCPY=$HOME/copy"`: the shell then puts in the value of `$HOME`. In single quotes the `$` stays, and the line is refused.
- A line which sets `COBDIR` or `COBOPT` is refused, unless the environment has the same value. Take the line out, and set the variable in the environment. A value with `$`, quotes or a space is refused in any case.
- A variable set there also counts where `USE"$name"` or `directives.mf` names it. Others, such as `COBPATH` and `LANG`, change nothing in Cobaltite.

<a id="directives-mf"></a>
## directives.mf

**Cobaltite reads `directives.mf` as Visual COBOL and Enterprise Developer do from 9.0 on.** Its directives count after those of `cobol.dir` and before those of `cobopt` and `--directives`. Versions before 9.0 do not read it; `MF` without a version does. This one gives `TRUNC` to all sources with the extension `.cbl`:

```
@root
[*.cbl]
trunc
```

- **Folders:** the current folder, with `--project` that of the project, and those above it up to the file marked `@root`. The folder of the source does not count. The directives of the uppermost file come first, so those nearest to the current folder win.
- **Patterns:** as in `.editorconfig`, with an extension, and in the case of the file name. `[*.cbl]` matches in every folder below, `[sql/*.cbl]` only in `sql` beside the file. Each directive is on a line of its own.
- **Variables:** `${root.dir}`, `${directives.dir}`, `${source.path}`, `${source.dir}`, `${source.basename}`, `${source.name}`, `${source.ext}`, `${env.NAME}`, `${os.ds}` and `${os.ps}`. The folders end with a separator, as in `copypath(${root.dir}cpy)`. The last two need the platform ([set the platform](copybooks.md#set-the-platform)).
- **Several sources in one command** need the same directives. Give the others separately or in a project, where each source has its own.

**Configurations** (from 11.0 on, and with `MF` without a version) are files `directives.NAME.mf` in the folder of the last `directives.mf`. They count after it if `MFCROW_CONFIG` names them, as `debug` or `debug,64`; of several, the first name wins. Write them with a comma and no space. With a file `directives.debug.mf`:

```
[*.cbl]
constant DEBUG (1)
```

```
export MFCROW_CONFIG=debug
cobaltite run --dialect MF HELLO.cbl
```

**Where the pages do not tell what the compiler does, the command is refused, but only if it matters for your source.** The message names the file and the line, and what to write instead:

| In the file | Write |
| --- | --- |
| no `@root` in any file on the way up | `@root` as the first line of the uppermost one |
| `@root` after a pattern | `@root` as the first line |
| another word with `@`, as `@other` or `@ROOT` | take it out, or write `@root` |
| a directive before the first pattern | a pattern above it, as `[*.cbl]` |
| two directives on one line | each on its own line |
| a pattern without an extension, with `\`, a range of numbers such as `{1..3}`, or one name in braces | the names themselves, `/` between folders |
| `[a-c]`, where the source has a `b` or a `-` there: `.editorconfig` takes these three characters, a shell a range | each character, as `[abc]` |
| a comment after a directive with 9.0 | the comment on its own line |
| a source which is not below the folder of the file | start Cobaltite in the folder of the source or above it |
| a configuration in a folder above the last `directives.mf`, or with 9.0 or 10.0 | the file beside the last `directives.mf`; the version |
| `${env.NAME}` which is not set | set the variable |

- **If the file is not yours to change,** give its directives which are for your sources with `--directives` or as `directives` in `cobaltite.toml`, and turn the file off with `MFCROW_DISABLE`:

```
export MFCROW_DISABLE=Y
cobaltite run --dialect MF --directives TRUNC HELLO.cbl
```

## PIC N and PIC G without DBCS

**A program is affected if it uses `PIC N`, `PIC G` or a DBCS literal (`N"…"`, `G"…"`) and gives neither `DBCS` nor `NODBCS`. Write `DBCS"3"`: the question then does not come up.** The pages of Micro Focus contradict each other: that of `DBCS` gives `NODBCS` as the default, and `DIALECT"MF"`, the default dialect, sets `DBCS"3"`. At levels 8 to 10, and at level 11 on Windows, the default of `MF` does so. At level 11 on UNIX the pages agree on `NODBCS`. So on Windows too a program with one of these items needs the directive with 2.1 to 4.0 and with every version up to level 11. `DBCS"3"` in the program works at every version.

| Version | For UNIX | For Windows |
| --- | --- | --- |
| up to level 7 | refused, and not to be accepted | refused, and not to be accepted |
| levels 8 to 10 (COBOL 3.2, Object COBOL 4.1) | refused, or accepted as `UDI007` | refused, or accepted as `UDI007` |
| level 11 (Server Express 2.0 and 2.2, Net Express 3.0 and 3.1) | `NODBCS`: refused, and not to be accepted | refused, or accepted as `UDI007` |
| levels 12 to 15 | refused, or accepted as `UDI007` | `DBCS"3"` |
| 2.1 to 4.0 (levels 16 to 19) | refused, or accepted as `UDI007` | refused, or accepted as `UDI007` |
| from 5.0 on, and `MF` without a version | refused, or accepted as `UDI007` | `DBCS"3"` |

This program is refused with `unix.toml`, the [rule file for UNIX](copybooks.md#set-the-platform):

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUST-NAME PIC N(4) VALUE SPACES.
       PROCEDURE DIVISION.
           DISPLAY "done"
           STOP RUN.
```

```toml
format = 1
name = "unix-mf"
extends = ["MF"]
platform = "unix"
```

```
cobaltite run --dialect MF --encoding Shift_JIS --rules unix.toml NAMES.cbl
```

- **Remedy:** write the directive before the program:

```
      $SET DBCS"3"
```

  or for the whole project, in `cobaltite.toml`:

```toml
[source]
dialect = "mf"
encoding = "Shift_JIS"
rules = ["unix.toml"]
directives = ['DBCS"3"']
```

- **`NODBCS` settles the question too,** but it is not for a program which has these items: Cobaltite then refuses them with `NODBCS is in effect`, as no page tells what they are without `DBCS`.
- **`DBCS` in your build:** if the compiler gets it from a file of directives or from the command line, give Cobaltite the same.
- **The encoding is needed as well:** `Shift_JIS` or `EUC-JP`, as the DBCS space and the bytes of the literals come from it.
- **To leave the program as it is,** accept the point. The program then runs with `DBCS"3"` and a warning, and nothing promises that your compiler does the same:

```
cobaltite run --dialect MF --encoding Shift_JIS --rules unix.toml --unspecified UDI007=unguaranteed NAMES.cbl
```

## Dialects of the mainframe

**With `DIALECT"ENTCOBOL"`, `"OS390"`, `"COBOL370"` to `"COBOL372"`, `"VSC23"` and `"VSC24"`, write `NOINDD NOOUTDD` after `DIALECT` if `DISPLAY` and `ACCEPT` are to use the terminal.** These dialects set `INDD` and `OUTDD`, with which the two statements use files. Cobaltite reads the file of `ACCEPT` and writes lines of text for `DISPLAY`, but the records of 121 bytes which these dialects set for it from 2.2 Update 2 on are refused, as no manual lays them out. This program is refused:

```cobol
      $SET DIALECT"ENTCOBOL"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BALANCE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AMOUNT PIC S9(5) VALUE -120.
       PROCEDURE DIVISION.
           DISPLAY "AMOUNT " AMOUNT
           STOP RUN.
```

```
cobaltite run --dialect MF BALANCE.cbl
```

- **Remedy:** the directives in this order, as `DIALECT` sets both again when it comes later:

```
      $SET DIALECT"ENTCOBOL" NOINDD NOOUTDD
```

```
AMOUNT 0012}
```

- **`DISPLAY` to a file:** for lines of text write `OUTDD"list.txt 132 L"` after `DIALECT`. Each `DISPLAY` without `UPON`, or `UPON SYSOUT`, then writes a line behind what the file has, and a text of more than 132 characters goes on in the next line. Lines of text need the [platform](copybooks.md#set-the-platform) of the program. From 2.1 to 2.2 Update 1 the dialects set such lines themselves, in the file `SYSOUT`. For records of 121 bytes in EBCDIC take `--unspecified UDI030=unguaranteed`: each has up to 120 characters of the text and spaces after it.
- **A last `DISPLAY … WITH NO ADVANCING`** to the file, which no other one follows, stops the run at its end (`UDI079`). End the line with one more `DISPLAY`, or take `--unspecified UDI079=unguaranteed`, with which the text is a last line. The message has the text which is not in the file, also when the run stops for another reason.
- **With Object COBOL 4.1** (`MF:OC-4.1`) a text or a line of input which is longer than the record of `OUTDD` or `INDD` loses the rest. From Net Express 3.0 and Server Express 2.0 on `DISPLAY` goes on in the next line, and `ACCEPT` stops the run: give the directive the length of the longest line, as in `INDD"cards.txt 200 L"`. COBOL 3.2 and the levels before it have neither directive, and refuse them: leave them out there.
- **`EXIT PROGRAM` with `RM`** is refused in a program which uses these files, as no manual tells whether it closes them. In a called program write `GOBACK`, which closes none, or `NOINDD NOOUTDD`.
- **`ACCEPT` from a file:** without `NOINDD` an `ACCEPT` without `FROM`, or `FROM SYSIN`, reads the next record of the file `SYSIN`, as on the mainframe. With these dialects a record has 80 bytes in EBCDIC, with nothing between two of them; from 2.1 to 2.2 Update 1 it is a line of text of up to 80 characters. The file is found as other external files, for example by the environment variable `dd_SYSIN`. For another file or for lines of text, write `INDD"cards.txt 80 L"` after `DIALECT`, from 2.1 to 2.2 Update 1 `INDD"cards.txt"`. Lines of text need the platform here too. An `ACCEPT` at the end of the file stops the run (`UDI078`): end the input with a record which the program knows, or take `--unspecified UDI078=unguaranteed`, with which the item keeps its value.
- **No change is needed** if the program has only `DISPLAY … UPON CONSOLE` and `ACCEPT … FROM CONSOLE`, `DATE` and the like: these do not use the files.
- **The sign in the last digit** is how `DISPLAY` shows a negative number with these dialects from 4.0 on: `}` is 0 with a minus, `J` to `R` are 1 to 9. For a sign in front, add `DISPSIGN"SEP"`:

```
      $SET DIALECT"ENTCOBOL" NOINDD NOOUTDD DISPSIGN"SEP"
```

```
AMOUNT -00120
```

- **`DISPSIGN` itself is refused** in two cases. Before 4.0 the directive does not exist: remove it, `DISPLAY` then shows the sign separately. From 4.0 on it needs the value `"COMPAT"` or `"SEP"`: write one of the two.
- **The data is EBCDIC,** also in the files which the program writes. For ASCII data write `CHARSET"ASCII"` after `DIALECT`. `DISPLAY` of a signed number, also of `COMP`, `COMP-3` and `COMP-5`, then needs `SIGN"EBCDIC"` or `DISPSIGN"SEP"` too, or it is refused (`UDI076`).
- **With 2.1 to 2.2 Update 1** `COBOL370` to `COBOL372`, `VSC23` and `VSC24` set `STICKY-LINKAGE` without the value which it needs. A program with parameters is refused until `STICKY-LINKAGE"1"` or `"2"` comes after `DIALECT`. The two differ in a parameter which the caller leaves out.
- **`cobaltite java`** has not all that these dialects set. It translates such a program with `CHARSET"ASCII" NOMAPNAME TRUNC` after `DIALECT`, which changes what the program does: ASCII data, and `COMP` cut to its picture. A program with `DECLARATIVES`, `ENTRY` or parameterized sections needs `PERFORM-TYPE"MF"` too: the end of `PERFORM` is then as with `DIALECT"MF"`. With `"ENTCOBOL"` and `"OS390"` write `ARITHMETIC"VSC2"` too: numbers and intermediate results then have the limits of 18 digits, not 31. `DISPLAY` of a number with a sign is refused there, unless the sign is `SEPARATE`, as neither `SIGN"EBCDIC"` nor `DISPSIGN"SEP"` is translated: move it to an item such as `PIC -(5)9` and display that. A line of `$SET` ends at column 72 in fixed format, so use two:

```
      $SET DIALECT"ENTCOBOL" CHARSET"ASCII" NOMAPNAME
      $SET TRUNC ARITHMETIC"VSC2" NOINDD NOOUTDD
```

- **Not run yet:** `OSVS`, `DOSVS`, `VSC21`, `VSC22` and `MVS`, and all of these dialects before 2.1. See [differences between the versions](../dialects/dialect-versions.md).

## COMP-1 groups with DIALECT"ACU"

**A program is affected if it has `DIALECT"ACU"` or `COMP1"BINARY"`, and a group with `COMP-1` whose items have a `PICTURE`. It is not refused: each of these items has two bytes and a sign, whatever its picture.** An item with a `USAGE` of its own keeps that. `DIALECT"ACU"` sets `COMP1"BINARY"`. `DIALECT"RM"` does so too, but a program with it is not run yet, only analysed. This program shows the length of its record, 4. Without the directive it is 8, as each item is then a floating-point number of four bytes:

```cobol
      $SET DIALECT"ACU" DISPLAY"CONSOLE"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TOTALS COMP-1.
          05 SOLD PIC 9(8) VALUE 1234.
          05 RETURNED PIC 9(8) VALUE 7.
       PROCEDURE DIVISION.
           DISPLAY LENGTH OF TOTALS
           STOP RUN.
```

```
cobaltite run --dialect MF COUNTS.cbl
```

```
000000004
```

- **What to check:** the length of the record, if it is written to a file or passed to another program. An item holds numbers from -9999 to 9999 as `S9(4) COMP` does, so the eight digits of the picture do not fit.
- **If the pictures are to count,** take `COMP-1` away from the group, and give it to the items which need it. The record then has 10 bytes:

```cobol
       01 TOTALS.
          05 SOLD PIC 9(8) VALUE 1234.
          05 RETURNED PIC 9(8) COMP-1 VALUE 7.
```

## Operators of level 78 with LEVEL78-PREC

**A program is affected if it has `LEVEL78-PREC` (from 11.0 on) and a level 78 whose value has `AND`, `OR`, `EXCLUSIVE OR` or `NOT` beside another operator, such as `+`.** The directive gives arithmetic its usual order: `**`, then `*` and `/`, then `+` and `-`, then `B-AND`, `B-XOR` and `B-OR`. So `6 + 5 * 12` is 66, not 132. No page tells where the four others belong. This program is refused:

```cobol
      $SET LEVEL78-PREC
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MASKS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       78 PAGE-LINES VALUE 6 + 5 * 12.
       78 FLAG-MASK  VALUE 6 AND 3 + 1.
       PROCEDURE DIVISION.
           DISPLAY PAGE-LINES ' ' FLAG-MASK
           STOP RUN.
```

```
cobaltite run --dialect MF:VC-11.0 MASKS.cbl
```

```
not supported: FLAG-MASK, a level 78 constant with AND, OR, EXCLUSIVE OR or NOT beside another operator under LEVEL78-PREC, and no page tells which of them comes first (chq1747658133654): put parentheses around the part which comes first, and around NOT with the operator before it, as in (a AND NOT b) AND c
```

- **Remedy:** put parentheses around the part which is to come first. The program then shows:

```cobol
       78 FLAG-MASK  VALUE (6 AND 3) + 1.
```

```
66 3
```

- **`NOT` with an operator after its operand** is refused too, as in `6 AND NOT 3 AND 5`: `NOT` can be that of `3` or of `3 AND 5`. Write `(6 AND NOT 3) AND 5`.
- **Without the directive,** the default, all operators go from left to right, and the program is taken: `PAGE-LINES` is then 132. To set that for the constants after a line, write

```
      $SET NOLEVEL78-PREC
```

## Subscripts outside a table with NOBOUND

**Which subscripts end the run is told in [a subscript outside its table](table-bounds.md), with who is affected and what to do.** `NOBOUND` is also set by `NOCHECK` and by the dialects of the mainframe, such as `DIALECT"ENTCOBOL"`; to have the check again, write `BOUND` after `DIALECT`.

## Directives in the middle of a program

**A directive which its page allows anywhere counts from its `$SET` on, also within a program:** `RESTRICT-GOTO` for the statements after it, `IDXFORMAT` for the `SELECT` clauses after it, `RDW` for the `FD` entries after it ([list](../dialects/compatibility/option-effects.md)). Two cases are refused as no page settles them: an indexed file whose `SELECT` and `OPEN` have different formats, or one with `KEYCHECK` and the other with `NOKEYCHECK`.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT ORDERS ASSIGN "orders.dat"
               ORGANIZATION INDEXED RECORD KEY ORDER-NO.
      $SET IDXFORMAT"3"
       DATA DIVISION.
       FILE SECTION.
       FD ORDERS.
       01 ORDER-REC.
          05 ORDER-NO PIC 9(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT ORDERS
           CLOSE ORDERS
           DISPLAY "done"
           STOP RUN.
```

```
cobaltite run --dialect MF ORDERS.cbl
```

```
not supported: opening ORDERS, an indexed file, whose SELECT has IDXFORMAT"0" and this statement IDXFORMAT"3", as no page tells which of them counts (HRCDRHCDIR3N, HRCDRHCDIR37): set it before the SELECT
```

- **Remedy:** move the directive before the `SELECT` if it is for that file. Cobaltite has only the formats `"0"` and `"8"`, so the `OPEN` is refused with another one there too. If it is for other files, set `IDXFORMAT"0"` again after their `SELECT`s:

```
      $SET IDXFORMAT"0"
```

- **Who is affected by `KEYCHECK`:** a program with `$SET NOKEYCHECK` or `KEYCHECK` between the `SELECT` of an indexed file and its `OPEN`. It stops at the `OPEN`; move the directive before the `SELECT`.
- **Not yet within a program:** `CASE`, `FLAG`, `FLAGAS`, `SAA`, `OOCTRL` and `P64`; and `SWITCH-TYPE` and `REMAINDER` behind the first statement.

## Constants of CONSTANT in $IF

**`$IF` asks for a constant of `$SET CONSTANT` as for one of level 78, so `$IF RELEASE = 2` and `$IF RELEASE DEFINED` hold after `$SET CONSTANT RELEASE (2)`** (HRLHLHCOMP0N, HRCDRHCDIR24). This decides which lines are in the program:

```cobol
      $SET CONSTANT RELEASE (2)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BUILD.
       PROCEDURE DIVISION.
      $IF RELEASE = 2
           DISPLAY "release 2"
      $ELSE
           DISPLAY "another release"
      $END
           STOP RUN.
```

```
cobaltite run --dialect MF BUILD.cbl
```

```
release 2
```

- **What to check:** a source which has both, `$SET CONSTANT` and a `$IF` with the same name: the lines after `$IF` are in the program if the value is the same, those after `$ELSE` if not.

## The record after a WRITE with FDCLEAR

**A program is affected if it has `FDCLEAR` or `DIALECT"ENTCOBOL"`, and uses the record after a `WRITE` which failed. After an invalid key, or beyond the boundaries of a sequential file (status 34), the record is still there. Older versions of Cobaltite cleared it.** After any other `WRITE` the record area holds the byte of `DEFAULTBYTE`: a space by default, x"00" with `DIALECT"ENTCOBOL"`. The page of `WRITE` says that a `WRITE` which fails so leaves the record area unaffected (HRLHLHPDFC0E). This program is not refused:

```cobol
      $SET FDCLEAR
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ADDS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT STOCK ASSIGN TO "stock.dat" ORGANIZATION INDEXED
               ACCESS DYNAMIC RECORD KEY PART.
       DATA DIVISION.
       FILE SECTION.
       FD STOCK.
       01 STOCK-RECORD.
          05 PART PIC X(3).
          05 ITEM PIC X(5).
       PROCEDURE DIVISION.
           OPEN OUTPUT STOCK
           MOVE "A01BOLTS" TO STOCK-RECORD
           PERFORM ADD-RECORD
           MOVE "A01SCREW" TO STOCK-RECORD
           PERFORM ADD-RECORD
           CLOSE STOCK
           STOP RUN.
       ADD-RECORD.
           WRITE STOCK-RECORD
               INVALID KEY DISPLAY "not added: [" STOCK-RECORD "]"
               NOT INVALID KEY DISPLAY "added: [" STOCK-RECORD "]"
           END-WRITE.
```

```
cobaltite run --dialect MF ADDS.cbl
```

```
added: [        ]
not added: [A01SCREW]
```

- **Who sees it:** the statements of `INVALID KEY`, a `USE` procedure for errors, and what follows the `WRITE` in a program with `FILE STATUS`. Older versions showed `not added: [        ]` here.
- **What to check:** a program which takes the record for empty after such a failure. Move spaces to it in `INVALID KEY`.
- **Other failures,** such as a `WRITE` to a file which is not open (status 48) or on a full disk (9/007), clear the record as before. This is our reading, as no page names them.

## READY TRACE, RESET TRACE and ENTER on a line of their own

**A program is affected if `READY TRACE.` or `RESET TRACE.` stands alone on a line with its full stop, and there is an `IF` or another statement before it which nothing has ended yet.** The full stop ends that statement, as any full stop does. This holds for the dialects `MF`, `IBM` and `GC`. Older versions of Cobaltite dropped the line with its full stop, and what follows still belonged to the `IF`. This program shows `DONE`; those versions showed nothing:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORDERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 QUANTITY PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           IF QUANTITY = 1
               DISPLAY "ONE"
           READY TRACE.
           DISPLAY "DONE"
           STOP RUN.
```

```
cobaltite run --dialect MF ORDERS.cbl
```

```
DONE
```

- **If the statements after the line are to belong to the `IF`,** take the line out, and write `END-IF` where the `IF` is to end.
- **With the directive `TRACE`** of Micro Focus `READY TRACE` and `RESET TRACE` are refused, also alone on a line, as no page tells how the names of the paragraphs are shown. Older versions of Cobaltite ran a program with such a line without the trace. Without `TRACE`, or with `NOTRACE`, the default, the two do nothing.
- **`ENTER COBOL.`** is a comment with `MF` and `IBM`, and its full stop ends an `IF` in the same way. Older versions of Cobaltite refused such a line, so no program which ran changes. With `GC` it is refused, as before: GnuCOBOL does not have the statement. Take the line out.
- **Other dialects** read such a line as a directive, and its full stop ends nothing.
