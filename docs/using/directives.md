# When a directive is refused (Micro Focus)

What to change or set when Cobaltite refuses a program because of a directive, because of a value which the directive does not have in the version which is set, because a directive is missing whose default the manuals do not settle, or because of a file of directives which may count or which Cobaltite does not read.

Related: [effects of the directives](../dialects/compatibility/option-effects.md) · [differences between the versions](../dialects/dialect-versions.md) · [directives of Micro Focus](input/README.md#directives-of-micro-focus) · [all docs](../README.md)

**The program is refused before it runs, and nothing of it is executed.** A message with a code, [`UDI007`](#pic-n-and-pic-g-without-dbcs), [`UDI073` or `UDI074`](#values-which-came-with-a-later-version), can be accepted, and the program then runs with a warning. No level of `--unspecified` accepts the others: the manuals settle them, or you choose the file ([several folders](#cobdir-with-several-folders), [the version](#cobol-dir-and-cobopt-by-version), [`directives.mf`](#directives-mf)).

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
| `not supported: … is there, but the page of 2.3 tells that cobol.dir is looked for in the folder of COBDIR itself, but those of 2.2 Update 2 and 2.3 Update 1 in its folder etc …` | `MF:2.3` is set, and a `cobol.dir` is in `etc` | [Put the file which counts in the current folder](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no version of Micro Focus is set, and COBOL 3.2 reads cobopt in the folder of COBDIR itself, Server Express 4.0 SP2 and later ones in its folder etc …` | `cobopt` is in the folder of `COBDIR` itself, for UNIX, and no version is set | [Set the version](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, but no page was found which tells whether this version reads cobopt in the folder of COBDIR itself or in its folder etc: …` | The version is one whose manual was not found, for UNIX | [Give the file with `COBOPT`](#cobol-dir-and-cobopt-by-version) |
| `not supported: … is there, whose directives count from 9.0 on, after those of cobol.dir, for each source which its patterns match, and Cobaltite does not read it …` | A file `directives.mf` is in the current folder or one above it | [Give its directives yourself](#directives-mf) |
| `The environment variable COBOPT names a file with options of cob, …, which is not there …` | `COBOPT` has a path, and there is no such file | [Correct `COBOPT`](#cobol-dir-and-cobopt-by-version) |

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

**A program is affected if a version is set which is older than the value.** `dialect = "mf"` or `--dialect MF`, without a version, takes all of these values.

| Value | Taken from | In an earlier version |
| --- | --- | --- |
| `SSRANGE"3"` | 3.0 (level 19), which brought it | refused |
| `SSRANGE"2"` | 3.0 (level 19) | refused, or accepted as `UDI073` |
| `COMP-6"3"` | 2.2 Update 2, and level 18 | refused, or accepted as `UDI074` |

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
cobaltite run --dialect MF:2.3U2 PART.cbl
```

- **If your compiler takes the value,** the version is set too low. Set the one which you use, in `cobaltite.toml` or on the command line:

```toml
[project]
sources = ["."]

[source]
dialect = "MF:3.0"
rules = ["MF"]
```

```
cobaltite run --project . PART.cbl
cobaltite run --dialect MF:3.0 --rules MF PART.cbl
```

  `rules = ["MF"]` and `--rules MF` name the storage rules, for which `run` asks at every version whose storage pages were not read, such as 3.0, 4.0 and 5.0. They are those of the dialect.

- **If the version is right, and the value is `"3"`,** your compiler does not have it. Leave the value out:

```
      $SET SSRANGE
```

  Cobaltite checks the parts of items at every value. Only `SSRANGE"3"` lets a part have the length 0 when the program runs; with the others the program stops there.
- **For `SSRANGE"2"` and `COMP-6"3"` in an earlier version** no page tells whether the compiler has the value. Cobaltite does the same with `SSRANGE"2"` as with `SSRANGE`, and nothing with `COMP-6"3"`. So leave the value or the directive out, or accept the point for one command or for the project:

```
cobaltite run --dialect MF:2.3U2 --unspecified UDI073=unguaranteed PART.cbl
```

```toml
[unspecified]
rules = { UDI073 = "unguaranteed", UDI074 = "unguaranteed" }
```

  If the point is accepted, nothing promises that a Micro Focus compiler of that version takes the value.

## COBDIR with several folders

**A command is refused if `COBDIR` is a list of folders, one of them has a file of directives, and that file would count.** The folders are apart by `:` or `;`. The files are `etc/cobol.dir`, on UNIX `etc/cobopt`, and what `USE` and `DIRECTIVES` name. The pages of Micro Focus speak of one folder for them, so Cobaltite cannot tell whether your compiler reads the file. A file which gives no directive does not count: an empty one, one of comments, or a `cobopt` with only lines such as `set COBCPY=…`. If no folder of the list has a file which counts, nothing changes.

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

Without a version, that of the latest counts, and a file in the other place is refused. So is a `cobol.dir` in `$COBDIR/etc` with `MF:2.3`, as the versions before and after 2.3 look there. With a file `/opt/microfocus/cobol.dir`, this is refused:

```
export COBDIR=/opt/microfocus
cobaltite run --dialect MF HELLO.cbl
```

- **Set the version**, here Server Express 5.0. In `cobaltite.toml` it is `dialect = "MF:SX5.0"` with `rules = ["MF"]` under `[source]`:

```
cobaltite run --dialect MF:SX5.0 --rules MF HELLO.cbl
```

- **For `MF:2.3`, and for a version whose page was not found,** put the `cobol.dir` which your compiler reads in the current folder, with `--project` in the folder of the project. Give `NOCOBOLDIR` only if it reads none: neither file is then read.
- **For a `cobopt` with a version whose page was not found,** first put the `cobol.dir` and the `cobsql.dir` which your compiler reads in the current folder, as they are no longer looked for in the old `COBDIR`. Then set `COBOPT` to the path of the `cobopt` which it reads, if it reads one, and `COBDIR` to a folder without these files. If `COBOPT` has options already, write them at the end of a copy of that file, and name the copy. Here `unix.toml` is [the rule file for UNIX](#pic-n-and-pic-g-without-dbcs):

```
export COBOPT=/opt/microfocus/cobopt
export COBDIR=/opt/empty
cobaltite run --dialect MF:SX2.2 --rules unix.toml HELLO.cbl
```

`COBOPT` has either options, as `-C TRUNC`, or the path of a file with such options, seen from the current folder, as `COBOPT=temp/options`. If there is no such file, Cobaltite says so and runs nothing.

<a id="directives-mf"></a>
## directives.mf

**Cobaltite does not read `directives.mf`, and refuses to go on where one would count.** Visual COBOL and Enterprise Developer read it from 9.0 on, in the current folder and the folders above it, up to the one marked `@root`. Affected are these versions and `MF` without a version. A file without a directive does not count, nor do directives under a pattern for `.psb`, `.dbd` or `.mfs` files alone, as `[*.{psb,PSB}]`. This one is refused:

```
@root
[*.cbl]
trunc
```

- **Give its directives** which are for your sources with `--directives` or as `directives` in `cobaltite.toml`, and tell Cobaltite with `MFCROW_DISABLE` that the file does not count:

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
