# A program of Micro Focus 2.3 Update 2 at 9.0: what is different

What to change when a program which runs at `MF:VC-2.3-U2` gives another result, is refused or stops at `MF:VC-9.0`.

Related: [names of the versions](versions.md) · [`INITIALIZE` with `OCCURS DEPENDING ON`](initialize-depending.md) · [what `DISPLAY` shows of numbers](numbers.md#display-signs) · [strict mode](strict.md) · [directives](directives.md) · [the status of a run](status.md) · [`RECORD DELIMITER`](record-delimiter.md) · [files of Micro Focus](files.md) · [versions of the dialects](../dialects/dialect-versions.md) · [compatibility](../dialects/compatibility/README.md) · [all docs](../README.md)

**Set the version with `--dialect MF:VC-9.0`, or with `dialect = "MF:VC-9.0"` in `cobaltite.toml`; 9.0 needs no `--rules`.** Three changes give another result without a message, three other changes are not shown by Cobaltite at all, and the rest are new refusals, reserved words or names. Where a section links to another page, that page tells more.

## Results which change without a message

| What the program does | `MF:VC-2.3-U2` | `MF:VC-9.0` | Page |
| --- | --- | --- | --- |
| `INITIALIZE` of a table whose elements have `FILLER` items | the `FILLER` items keep their values | the first element gives its `FILLER` items and pointers to the other elements | GUID-4ADDAE29, HRLHLHPDF90B |
| `INITIALIZE` of a group with `OCCURS DEPENDING ON` | sets the occurrences up to the count | sets all occurrences there can be | HRLHLHPDF90B |
| `DISPLAY` of a signed number with a dialect of the mainframe | shows the sign separate: `012-` | shows it as `DISPSIGN"COMPAT"`: `01K` | GUID-D16C5A95, HRLHLHPDF80D |

### FILLER items of a table after INITIALIZE: FASTINIT

**`FASTINIT` is the default from 3.0 on (GUID-4ADDAE29): `INITIALIZE` gives the other elements of a table the `FILLER` items and pointers of the first element (HRLHLHPDF90B).** At 2.3 Update 2 the default is `NOFASTINIT`, and the `FILLER` items keep what they had.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FAST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 TE OCCURS 3.
             10 FILLER PIC X.
             10 TX PIC X.
       01 TV REDEFINES T PIC X(6).
       PROCEDURE DIVISION.
           MOVE "abcdef" TO TV
           INITIALIZE T
           DISPLAY "[" TV "]"
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 FAST.cbl
```

```text
[a c e ]
```

```sh
cobaltite run --dialect MF:VC-9.0 FAST.cbl
```

```text
[a a a ]
```

- For the result of 2.3 Update 2 write `$SET NOFASTINIT` before the program.
- [What `INITIALIZE` sets](../dialects/compatibility/execution.md) has the other items and the tables which `FASTINIT` leaves out.

### INITIALIZE of a group with OCCURS DEPENDING ON

**At 9.0 `INITIALIZE` of a group with `OCCURS DEPENDING ON` sets all occurrences there can be; at 2.3 Update 2 it sets the occurrences up to the count** (HRLHLHPDF90B). [Which dialects refuse it, and what to write](initialize-depending.md).

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEP.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 USED PIC 9 VALUE 5.
       01 AMOUNTS.
          03 AMOUNT PIC 9 OCCURS 1 TO 5 DEPENDING ON USED.
       PROCEDURE DIVISION.
           MOVE "12345" TO AMOUNTS
           MOVE 2 TO USED
           INITIALIZE AMOUNTS
           MOVE 5 TO USED
           DISPLAY AMOUNTS
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 DEP.cbl
```

```text
00345
```

```sh
cobaltite run --dialect MF:VC-9.0 DEP.cbl
```

```text
00000
```

- `345` is what Cobaltite leaves in the occurrences above the count; the manual does not promise it (HRLHLHPDF40F).
- To keep the result of 2.3 Update 2, clear the occurrences one by one, or name the version, or set the rule `run.initialize-depending` to `"as-receiver"` (`initialize-depending = "as-receiver"` under `[run]` in a rule file): [what to do](initialize-depending.md#what-to-do).

### DISPLAY of a signed number with a dialect of the mainframe

**From 4.0 on `DISPSIGN` tells where `DISPLAY` shows the sign with a dialect of the mainframe (GUID-D16C5A95).** Its default `"COMPAT"` shows the sign in the last digit, as the mainframe does: `-12` in `PIC S9(3)` as `01K`. At 2.3 Update 2 the sign is separate (HRLHLHPDF80D): `012-`. With 2.3 Update 2 Cobaltite adds the note that `run.display-numbers` is among the rules which are only assumed.

```cobol
      $SET DIALECT"ENTCOBOL"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIGNS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 Z PIC S9(3) VALUE -12.
       PROCEDURE DIVISION.
           DISPLAY Z UPON CONSOLE
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 SIGNS.cbl
```

```text
012-
```

```sh
cobaltite run --dialect MF:VC-9.0 SIGNS.cbl
```

```text
01K
```

- The example shows the number with `UPON CONSOLE`, as `DIALECT"ENTCOBOL"` also sets `OUTDD`.
- For another sign at 9.0: `$SET DISPSIGN"SEP"` shows `-012`; `SIGN TRAILING SEPARATE` shows `012-` and makes the item one byte longer; an edited item such as `PIC -(2)9` shows `-12`. [What `DISPLAY` shows of numbers](numbers.md#display-signs) has the items and the settings.

## New and dropped reserved words

**With `--strict`, `check` reports a name which its version reserves, and `run`, `compile` and `java` stop; without `--strict` the program runs for the other new words and all dropped words.** At 9.0 `ALLOCATE` and `FREE` are also statements: they cannot be used as names in a statement, so give them another name. [Strict mode](strict.md).

| Reserved from | Words |
| --- | --- |
| 3.0 | `ALLOCATE`, `FREE`, `JSON`, `END-JSON` |
| 6.0 | `DECLARE`, `JSON-CODE`, `JSON-STATUS` |
| 8.0 | `POINTER-32` |

The table names the words the releases add, and the bullet below names some of the words they drop; each release's reserved-word table is in its Language Reference (HRLHLHARES01U005).

- No longer reserved: from 6.0 `PARSE`, `ENCODING` and the names of SQL types (`SQL`, `TIMESTAMP`, `CHAR`, `BLOB`, and others); from 9.0 `FIXED`.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWME.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 JSON PIC X VALUE "j".
       01 FIXED PIC X VALUE "f".
       PROCEDURE DIVISION.
           DISPLAY JSON " " FIXED
           GOBACK.
```

```sh
cobaltite check --strict --dialect MF:VC-2.3-U2 NAMES.cbl
```

```text
NAMES.cbl: warning: 6:11: FIXED is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 2.3 Update 2 (MFLEVEL 18).
```

```sh
cobaltite check --strict --dialect MF:VC-9.0 NAMES.cbl
```

```text
NAMES.cbl: warning: 5:11: JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22).
```

Without `--strict` the same program runs at 9.0:

```sh
cobaltite run --dialect MF:VC-9.0 NAMES.cbl
```

```text
j f
```

## Directives and dialect names which 9.0 no longer has

**At 9.0 these directives are refused as no directive of level 22: `HOSTSIGNS`, `DLL`, `KEEPINT`, `COMS85`, `CALLMCS`, `EDITOR` and `ENSUITE`.** At 2.3 Update 2 `DLL`, `KEEPINT` and `COMS85` run; the other four are refused there too, each for its own reason.

```cobol
      $SET DLL
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GONE.
       PROCEDURE DIVISION.
           DISPLAY "ok"
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 GONE.cbl
```

```text
ok
```

```sh
cobaltite run --dialect MF:VC-9.0 GONE.cbl
```

```text
GONE.cbl:1:8: not supported: the option DLL, which is no directive of level 22: the contents of Visual COBOL and Enterprise Developer 8.0 and 9.0 do not have it
```

| At 2.3 Update 2 | At 9.0 | What to write at 9.0 |
| --- | --- | --- |
| `$SET DIALECT"COB370"` runs | refused: `not supported: the option DIALECT"COB370", which is the name of the dialect on its page in Enterprise Developer 2.1 to 2.3 Update 2 only (HRCDRHCDIRB3): from 3.0 on that page names it COBOL370, COBOL371 or COBOL372` | `$SET DIALECT"COBOL370"` |
| `$SET PERFORM-TYPE"COB370"` runs | refused: `not supported: the option PERFORM-TYPE"COB370", which is the name on the page of PERFORM-TYPE of Visual COBOL and Enterprise Developer 2.1 to 4.0 only (HRCDRHCDIR53): from 5.0 on it is COBOL370 alone` | `$SET PERFORM-TYPE"COBOL370"` |
| `$SET RECMODE"COB370"` is refused already: the page of 2.3 Update 1 to 11.0 names it `COBOL370` (HRCDRHCDIR5H) | refused | `$SET RECMODE"COBOL370"` |

## ASSIGN TO a word declared nowhere

**At 2.3 Update 2 `SELECT F ASSIGN TO DATFIL` opens the file `DATFIL` when the program declares no item `DATFIL`; at 9.0 it is refused (`UFI027`).** Write the literal `"DATFIL"`, declare `DATFIL` and move the name to it before `OPEN`, or write `ASSIGN TO EXTERNAL DATFIL`, which names the file in the external environment (HRCDRHCDIR1D, HRLHLHPDF209). With `EXTERNAL` only what follows the last hyphen of the name counts (HRLHLHPDF209); Cobaltite takes that name in capitals (`EXTERNAL datfil` opens `DATFIL`), which is its own choice, as no page tells the case.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ASGN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO DATFIL.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 FR PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE "abcd" TO FR
           WRITE FR
           CLOSE F
           DISPLAY "written"
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 ASSIGN.cbl
```

```text
written
```

```sh
cobaltite run --dialect MF:VC-9.0 ASSIGN.cbl
```

```text
ASSIGN.cbl:6:31: not supported: a file assigned to DATFIL, which the program neither declares nor has anywhere else: … (UFI027 …)
```

## SSRANGE without a value

**Without a value `SSRANGE` is `"2"` from 3.0 on and `"1"` before (HRCDRHCDIR6Q).** With `"2"` a part of an item of the `LINKAGE SECTION` has to end within its item; with `"1"` it can go up to the end of the level 01 of the argument. [Other values and details](directives.md#ssrange).

```cobol
      $SET SSRANGE
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CUSTOMER.
          05 CODE-1 PIC X VALUE "A".
          05 NAME-1 PIC X(6) VALUE "TANAKA".
       01 N PIC 9(4) COMP-5 VALUE 7.
       PROCEDURE DIVISION.
           CALL "SHOW" USING CUSTOMER N
           STOP RUN.
       END PROGRAM PARTS.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOW.
       DATA DIVISION.
       LINKAGE SECTION.
       01 FIRST-BYTE PIC X.
       01 N PIC 9(4) COMP-5.
       PROCEDURE DIVISION USING FIRST-BYTE N.
           DISPLAY FIRST-BYTE(1:N)
           EXIT PROGRAM.
       END PROGRAM SHOW.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 PARTS.cbl
```

```text
ATANAKA
```

```sh
cobaltite run --dialect MF:VC-9.0 PARTS.cbl
```

```text
PARTS.cbl:22:12: FIRST-BYTE(1:7) is not within its 1 characters
```

- For the result of 2.3 Update 2 write `$SET SSRANGE"1"`.
- Cobaltite notes in both runs that `run.byte-order` and `run.program-names` are among the rules which are only assumed.

## __unix, __windows and __native

**From 9.0 on Micro Focus defines `__unix` or `__windows` by the platform which compiles and `__native` for native COBOL (HRLHLHCOMP0N); at 2.3 Update 2 none of them is defined.** Cobaltite works the condition out for both platforms: where the branches differ, a program without a platform is refused before it runs. Give `platform` in a rule file, or `--define __unix` or `--define __windows`. `cobaltite java` compiles for the JVM and defines `__jvm` instead, so the translated program prints `managed`. [Conditions of `$IF` and `>>IF`](directives.md#conditions-of-if-and-if).

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PLACE.
       PROCEDURE DIVISION.
       >>IF __unix DEFINED
           DISPLAY "unix"
       >>ELSE
           DISPLAY "windows"
       >>END-IF
           STOP RUN.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 PLACE.cbl
```

```text
windows
```

```sh
cobaltite run --dialect MF:VC-9.0 --define __unix PLACE.cbl
```

```text
unix
```

- Without `--define __unix`, `--define __windows` or a platform rule the run at 9.0 stops with `not supported: >>IF __unix DEFINED, as Micro Focus defines __windows or __unix by the platform which compiles …`; with `--define __windows` it prints `windows`, and with `--rules unix.toml` or `--rules windows.toml` it prints `unix` or `windows` and exits 0.

## Other changes of result and refusals

| What the program has | `MF:VC-2.3-U2` | `MF:VC-9.0` | Page |
| --- | --- | --- | --- |
| `MOVE` of `PIC X(8) COMP-5` to characters (4.0) | runs with 18 digits | refused (`UAR021`): 18 or 19 digits | HRLHLHPDF40Q, [numbers](numbers.md) |
| `RECORD DELIMITER IS LINE-SEQUENTIAL` (4.0) | the clause does nothing | refused (`UFI053`) | HRLHLHPDF209, [`RECORD DELIMITER`](record-delimiter.md) |
| a boolean data item before a variable-length table with `ODOSLIDE` (5.0) | allowed | refused | HRCDRHCDIR4N, [directives](directives.md#odoslide-with-boolean-data-items) |
| `$SET P64` and `RETURN-CODE` (5.0) | 8 bytes | refused unless `RTNCODE-SIZE` or `NOP64` follows `$SET P64` (`RTNCODE-SIZE` gives 4 or 8 bytes, `NOP64` gives 4), or `platform = "unix"` in a rule file (then 8 bytes unless `NOP64` or `RTNCODE-SIZE` says otherwise); with `platform = "windows"` `$SET P64` alone is refused with the message that names the disagreeing pages and says give `RTNCODE-SIZE` after `P64` | HRCDRHCDIR5S, [pointers and `RETURN-CODE`](directives.md#the-size-of-pointers-and-return-code) |
| the item after `STOP RUN GIVING` (3.0) | 4 bytes | the size of `RETURN-CODE`, which `RTNCODE-SIZE` gives: 8 bytes with `platform = "unix"` (the default there, also without `$SET P64`) unless `NOP64` or `RTNCODE-SIZE` says otherwise and 4 bytes with `platform = "windows"` unless `NOP64` or `RTNCODE-SIZE` says otherwise; `RTNCODE-SIZE"4"` gives 4 bytes and `RTNCODE-SIZE"8"` gives 8 bytes with platform unix, windows or none; `$SET P64` with `RTNCODE-SIZE"4"` or `"8"` after it gives that size on any platform, and `$SET P64` with `NOP64` after it gives 4 bytes on any platform; a `$SET P64` alone is refused without a platform rule and on Windows as the `$SET P64` row says | HRLHLHPDFC06, HRCDRHCDIR5S, [the status of a run](status.md) |
| `OPEN EXTEND` of a file which is not there | makes the file, status 05 | the same | HRLHLHPDF209, [files](files.md) |

**At 9.0 without a platform rule Cobaltite takes the size of the item after `STOP RUN GIVING` from `RTNCODE-SIZE`, but does not yet apply the platform default of `P64` (8 bytes on UNIX, 4 on Windows) or refuse when the platform is not known: it takes `RTNCODE-SIZE` to be its 4-byte default, while `LENGTH OF RETURN-CODE` refuses as unknown unless `NOP64` or `RTNCODE-SIZE` is given.** Without `$SET P64` or `RTNCODE-SIZE`, a 4-byte item runs (its value is the exit status) and an 8-byte item is refused with `RC after GIVING has to have the 4 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)`; `$SET RTNCODE-SIZE"2"` refuses a 4-byte item with `RC after GIVING has to have the 2 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)` and runs a 2-byte item; `$SET RTNCODE-SIZE"4"` gives a 4-byte item and refuses an 8-byte item with the 4-byte message, also with `platform = "unix"`; `$SET RTNCODE-SIZE"8"` runs an 8-byte item; and `$SET NOP64` gives 4 bytes, also with `platform = "unix"`, alone or after `$SET P64`. A program with `$SET P64` alone is refused as the `$SET P64` row says; with `$SET RTNCODE-SIZE"4"` or `"8"` after `P64` (on the same `$SET` line or a later one) it runs with 4 or 8 bytes, and with `$SET NOP64` after `P64` it runs with 4 bytes, with platform unix, windows or none. `$SET NOP64` (alone or after `$SET P64`) prints `0004` and `$SET RTNCODE-SIZE"2"`, `"4"` and `"8"` print `0002`, `0004` and `0008` for `LENGTH OF RETURN-CODE` (exit 0), each with no platform rule, `platform = "unix"` or `platform = "windows"`. At 2.3 Update 2 a 4-byte item runs without rules, and with `platform = "unix"` an 8-byte item also runs (exit 4), while without a platform rule or with `platform = "windows"` an 8-byte item is refused with the 4-byte message (Cobaltite's `status_sizes` before 3.0 is `[4, area]`, area 8 with unix); a 2-byte item without `RTNCODE-SIZE` is refused (4 bytes, or `4 or 8 bytes` with unix at 2.3 Update 2). Give `platform = "unix"` or `platform = "windows"` in a rule file.

## What Cobaltite does not show

- **The default of `OPTIMIZECURSORS` is `YES` from 3.0 on (GUID-9800783A), and it changes the locks of a `WITH HOLD` cursor with `FOR UPDATE`.** Cobaltite gives no message for it: `$SET SQL(OPTIMIZECURSORS=YES)` is accepted at both releases, and `SQL(OPTIMIZECURSORS=NO)` is refused with `not supported: the option SQL(OPTIMIZECURSORS=NO), with OPTIMIZECURSORS=NO, as its page (GUID-9800783A) tells only that it does what Visual COBOL did before 3.0`.
- **A record above 62 KB gives `COBCH0649` at level E from 7.0 on and still runs** (Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0, "Significant Changes in Release 7.0", p. 123). Cobaltite gives no message and runs the record at both releases.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BIG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 BIG PIC X(64000) VALUE SPACES.
       PROCEDURE DIVISION.
           DISPLAY "ok " LENGTH OF BIG
           GOBACK.
```

```sh
cobaltite run --dialect MF:VC-2.3-U2 BIG.cbl
```

```text
ok 000064000
```

```sh
cobaltite run --dialect MF:VC-9.0 BIG.cbl
```

```text
ok 000064000
```

- **Two external programs which define a typedef of one name differently give `COBCH1888` from 4.0 on** (Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0, "Significant Changes in Release 4.0", p. 133; the sentence is on p. 135). Cobaltite gives no message for it.

## Releases 8.0, 9.0 and 10.0

**At 8.0, 9.0 and 10.0 `run`, `compile`, `java` and `layout` use the storage rules without `--rules MF`; from 3.0 to 7.0 they still ask for them.** The storage pages of 8.0 and 9.0 are those of 11.0 (HRCDRHCDIR61, HRCDRHCDIR1T, HRCDRHCDIR83, HRLHLHPDF40N, HRLHLHPDF40Q, HRLHLHCLANU935); those of 10.0 in English say what those of 12.0 say ([note 6](../dialects/compatibility-notes/README.md#note-6)).

- `--dialect MF:VC-9.0` runs, compiles and translates to Java; `check` has no warning about storage rules; `layout` and the graph have offsets and lengths.
- Every release of Micro Focus is parsed by the same grammar. The version sets the storage rules, what `--strict` reports, the defaults of directives, the rules of a run, and what is accepted and what refused: the results above for `FASTINIT`, `INITIALIZE` with `OCCURS DEPENDING ON`, `DISPSIGN`, `SSRANGE`, `P64` and `RETURN-CODE`, `COMP-5` to characters, `RECORD DELIMITER` and `ODOSLIDE` change with the version, and from 9.0 the names `__unix`, `__windows` and `__native` exist.
- What each release reserves is in [strict mode](strict.md); the syntax of the releases and their evidence are in [compatibility](../dialects/compatibility/README.md).
