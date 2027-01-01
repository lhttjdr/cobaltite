# Which options change what programs do

English · [简体中文](../../zh/dialects/compatibility/option-effects.md) · [日本語](../../ja/dialects/compatibility/option-effects.md)

Part of [Versions and what is supported](README.md). Related: [all docs](../../README.md)

| | Change what programs do |
| --- | --- |
| IBM | `ADV`, `APOST`, `ARITH`, `CURRENCY`, `DEFINE`, `DISPSIGN`, `DYNAM`, `INITIAL`, `INTDATE`, `LP`, `NSYMBOL`, `PGMNAME`, `QUALIFY`, `QUOTE`, `SSRANGE`, `TRUNC`, `VLR`, `ZWB` |
| Micro Focus | the directives listed below the table ²⁷, and their forms with `NO` |
| GnuCOBOL | `ASSIGN` with `DYNAMIC` or `EXTERNAL`, `ODOSLIDE` |

²⁷ The directives of Micro Focus which change what programs do:
`ACU-UNDERSCORE`, `ACUCOMMENT`, `ADV`, `ALPHA-LIT-CONT`, `ALPHASTART`, `ALTCOMMENT`, `APOST`, `AREACHECK`,
`ARITHMETIC`, `ASSIGN`, `BOUND`, `BOUNDOPT`, `BYTE-MODE-MOVE`, `CASE`, `CHARSET`, `CHECK`, `CHECKDIV`, `CHECKREFMOD`, `COBOL370`,
`COMMAND-LINE-LINKAGE`, `COMP`, `COMP-1`, `COMP-2`, `COMP-5`, `COPYEXT`, `CURRENCY-SIGN`, `DBCS`, `DBCSSOSI`,
`DECLARE`, `DEFAULTBYTE`, `DIALECT`, `DISPLAY`, `DISPLAY-AT`, `DISPLAY-PICU`, `DOSVS`, `DPC-IN-DATA`,
`DPC-IN-SUBSCRIPT`, `DYNAM`, `EBC-COL-SEQ`, `ENTCOBOL`, `EOF-1A`, `EXITPROGRAM`, `EXTINDEX` (up to level 12),
`FASTINIT`, `FCDCAT`, `FDCLEAR`, `FCDALIGN`, `FILESHARE`, `FOLD-CALL-NAME`, `FP-ROUNDING`, `GNTLITLINKSTD`,
`HOST-NUMCOMPARE`, `HOST-NUMMOVE`, `HOSTCONTZERO`, `IBMCOMP`, `IDENTIFIERLEN`, `IGNOREEXEC`, `INIT-BY-TYPE`,
`INITPTR`, `INTDATE`, `LANGLEVEL`, `LITVAL-SIZE`, `LOCALSOURCEFORMAT`, `MAINFRAME-FLOATING-POINT`, `MAPNAME`, `METHODDEFAULT`,
`MF`, `MFCOMMENT`, `MFSYNC`, `MS`, `MVS`, `NATIVE`, `NORM`, `NSYMBOL`, `NULL-ESCAPE`, `ODOSLIDE`,
`OLDBLANKLINE`, `OLDCOPY`, `OLDINDEX`, `OLDNEXTSENTENCE`, `OOCTRL`, `OPTIONAL-FILE`, `OS390`, `OSVS`, `P64`,
`PERFORM-TYPE`, `PROTOTYPE`, `QUOTE`, `RDW`, `RECMODE`, `REMAINDER`, `REPORT-LINE`, `RESTRICT-GOTO`,
`RETRYLOCK`, `RM`, `RM-FILE-ERRORS`, `RTNCODE-SIZE`, `RTNCODE-TYPE`, `RUNTIME-ENCODING`, `SAA`, `SEG`,
`SEQUENTIAL`, `SIGN`, `SIGNDISCARD`, `SORTTYPE`, `SOURCE-ENCODING`, `SOURCETABSTOP`, `SSRANGE`, `STICKY-LINKAGE`,
`STICKY-PERFORM`, `SYNC`, `SYSPUNCH`, `TRACE`, `TRUNC`, `TRUNCALLNAME` (up to level 12), `TRUNCCALLNAME`,
`TRUNCCOPY`, `VSC2`, `WRITELOCK`, `WRITETHROUGH`, `XOPEN`, `ZEROLENGTHFALSE`, `ZWB`, and their forms with `NO`.

- **No effect** have those which are for the listing, the messages, the speed or the way programs are linked, such as
  `LIST`, `MAP` and `OPT`. They are forms with `nothing = true` in [directives/MF.toml](../../../crates/cobaltite-rules/directives/MF.toml). So are those of which
  only the default does what we do, as `EBC-COL-SEQ"1"` for Micro Focus. For Micro Focus these are the settings of
  `DIALECT"MF"` (HRCDRHCDIRB7), and the default on the page of each other directive in the manual of Visual COBOL
  11.0, as `TERMPAGE` or `CANCEL`, where it does not depend on another setting.
- **All others are refused** by `run` and `java`, with their place, whether they are not supported or not known. `check` has an
  uncertain message for them, except where the refusal is that of a registered point of [behaviour no manual settles](../../unspecified-behaviour.md), as CHECKREFMOD of 2.3 (`UDI008`, GUID-874F9C72): that is an error of kind `unspecified` with its code, and `check` exits with 1.
- `DIALECT"x"` of Micro Focus sets the directives which the page of the dialect lists (HRCDRHCDIR2P), each as if it
  were given by itself. `DIALECT"MF"` and `DIALECT"ANS85"` are taken; another dialect is refused, with the first
  directive of its page which is not supported. `DIALECT"MF"` sets the directives to their defaults, but its page
  has neither `NOTRUNCCALLNAME` nor `NODPC-IN-SUBSCRIPT`, which then stay as they are. So do earlier settings of
  `COPYSEARCH`, `TRUNCINC`, `INC-FORMAT`, `PANVALET-INCLUDES-IN-COMMENTS`, `PREPROCESS` and `MF-OO`, which its page
  does not have either ([evidence](../../evidence/micro-focus.md#mf-dialect-mf-leaves)). `DIALECT"SAA1"` and `"SAA2"`
  have no page in Visual COBOL and Enterprise Developer; they set the directives of their lists in cyadir of Server
  Express 1.0, 2.0 and 2.2 SP1, the same in all three, among them `ODOOSVS`, and so are refused.
- `SIGN` of Micro Focus (HRCDRHCDIR61):
  - With `SIGN"EBCDIC"` or `SIGN"IBM"` the sign of a zoned item which is not
    separate is in its digit as in the table of the DISPLAY format (HRLHLHCLANU933): `{` and `A` to `I` for positive
    numbers, `}` and `J` to `R` for negative ones (the rule `storage.embedded-sign`). The test `NUMERIC` takes only
    these there, as it needs a valid sign (HRLHLHPDF60H), so a digit without a sign is not numeric then. A digit with
    the sign of `SIGN"ASCII"` is read as well, as the page says the runtime does.
  - `SIGN"LEADING"`, `"TRAILING"` or
    `"INCLUDED"`, `"LEADING-SEPARATE"`, and `"TRAILING-SEPARATE"` or `"SEPARATE"` place the sign of items without a
    `SIGN` clause, unless there is `NUMERIC SIGN` (the rule `storage.default-sign`).
  - `CHARSET"ASCII"` sets `SIGN"ASCII"` and `DEFAULTBYTE"32"` (HRCDRHCDIR1T).
  - The page tells `ncr` and `vax` in full: the signs of
    `EBCDIC`, but positive `COMP-3` items have `x"B"` (`ncr`), and those without a sign `x"C"` (`vax`).
  - For `acu`,
    `mbp` and `realia` it gives no characters, but its words are those of the options `-Dca`, `-Dcb` and `-Dcr` of
    ACUCOBOL-GT, whose Reference Manual (8.1.3, 5-69 and 5-70) has them: positive numbers have the digit itself,
    negative ones `}` and `J` to `R` (`acu`), the digit in `x"40"`, `@` and `A` to `I` (`mbp`), or the digit in `x"20"`,
    space and `!` to `)` (`realia`); positive `COMP-3` items have `x"F"` with `acu`. These are taken.
  - The page also says
    that the runtime reads the signs of other conventions, but those of `mbp`: with all but `ASCII` and `mbp` the signs of
    `ASCII` are read as well, and `x"B"` is a negative `COMP-3` sign but with `ncr`, as the page says of `ASCII`.
  - Java refuses all signs but those of `ASCII`.
- `CHARSET"EBCDIC"` of Micro Focus (HRCDRHCDIR1T; 8.11 of the Programmer's Guide to Writing Programs of Server
  Express 2.0, prnals): data and literals are EBCDIC, "exactly the same as it would when compiling with a mainframe
  compiler", and are converted to ASCII only where they leave the program.
  - It sets `DEFAULTBYTE"0"` at once, so data
    without `VALUE` is low values, and `SIGN"EBCDIC"` and `NATIVE"EBCDIC"` at the end, so that nothing after it changes
    them.
  - The code pages are those of the default `MFCODESET"0437"`: EBCDIC CCSID 37 and the PC code page 437
    (HHDATHCONF03 of Visual COBOL 8.0). The table is that of IBM CDRA for them, package `002501B5`, the files
    `01B50025.S-RC-D` and `002501B5.S-RC-D`, variant `S-RC-D` (round trip, the default of CDRA), from `cdctables.zip`
    of IBM (the SHA-256 are in [reference](../../../reference/README.md) and in
    [charset.rs](../../../crates/cobaltite-runtime/src/charset.rs)).
  - The two tables are inverse to each other, so all 256 bytes are
    converted and come back as they were; "ASCII" beyond 0x7F is the code page 437, which the manual names (8.11).
  - A literal with characters beyond ASCII is refused, as the manual takes the source in that code page, and which of its
    characters those of the source in UTF-8 are is not known here.
  - Literals, figurative constants, `VALUE`s and what the runtime makes, as spaces for padding and the digits of
    numbers, are EBCDIC: `"A"` is `X"C1"`, `SPACE` `X"40"`, `ZERO` `X"F0"`. A hexadecimal literal is the bytes it gives.
  - Zoned numbers have the digits `X"F0"` to `X"F9"` and the sign in a digit as on the mainframe: `X"C0"` to `X"C9"`
    for positive numbers, `X"D0"` to `X"D9"` for negative ones (HRLHLHCLANU933); a separate sign is `X"4E"` or `X"60"`.
    A digit with the sign of `SIGN"ASCII"` is not read then, as `SIGN` tells that only of ASCII data.
  - Characters compare by their bytes, the order of EBCDIC: lower case letters, upper case letters, then digits
    (8.11.3). `ALPHABET … IS NATIVE` is that order; `STANDARD-1`, `STANDARD-2` and `ASCII` are refused with it.
  - `DISPLAY` and `STOP` with a literal convert what they show to ASCII, `ACCEPT` converts what it gets to EBCDIC,
    also for a number. The name of a program in an item is converted for `CALL`, `CANCEL` and `SET … TO ENTRY`; a
    literal is the name itself.
  - What the description of the input gives programs is EBCDIC, as all data, in `run` and in compiled programs alike:
    - `parm`, `parameters` and what a program which is not there sets by `calls`: texts are converted, also into
      groups and edited items, and `rest = "spaces"` is `X"40"`;
    - numbers are put as by a `MOVE`: zoned digits `X"F0"` to `X"F9"` with the sign of IBM, packed and binary numbers
      as they are; `{ hex = … }` gives the bytes themselves;
    - a text with characters beyond ASCII is refused before the first program starts, as for literals.
  - Records of line sequential files, of files written with `ADVANCING` and of printers are ASCII on disk: they are
    converted after `READ` and before `WRITE`, `REWRITE` and the lines of reports (8.11.1). So spaces at the end are
    left out, tabs become spaces and a NUL comes before a control character as for ASCII records: `X"05"` is written
    as a NUL and a tab. `FILE STATUS` is EBCDIC, as all data, and the name of a file, as a literal or in an item, is
    converted to ASCII.
  - "Both the called and the calling programs must be compiled with the same setting for the CHARSET directive"
    (8.11.1). So a run has one set of characters, and `run` and compiled programs refuse programs with both.
  - The table of the DISPLAY format (HRLHLHACHA01) has `(` and `)` for `X"C0"` and `X"D0"` in the manuals of Net
    Express 3.1, Visual COBOL 8.0 and 11.0 and Enterprise Developer 11.0, but `{` and `}` in those of Object COBOL 4.1
    and Server Express 2.0 (lracha). `{` and `}` are taken: the table of signs gives them for these bytes
    (HRLHLHCLANU933), and so does CDRA, while `(` and `)` are `X"4D"` and `X"5D"` in CCSID 37.
  - Indexed files: 8.11.3 counts "writing data to indexed files" among what the order of EBCDIC changes, while the page
    `NATIVE` (HRCDRHCDIR4I of Visual COBOL 11.0) says "索引ファイルの場合は、キーが常に ASCII 照合順序で並べられています"
    (keys of indexed files are always in the order of ASCII). We read the page `NATIVE` as about `NATIVE"EBCDIC"`
    with ASCII data, and 8.11.3 as about EBCDIC data: in both the keys are in the order of their stored bytes, which
    are EBCDIC with `CHARSET"EBCDIC"`. Records of other files are kept as they are, in EBCDIC: "data accessible
    to the user (such as file records and Working-Storage) should always appear exactly as on the mainframe" (8.11.1).
  - `SORT` and `MERGE` order characters by their bytes, the order of EBCDIC, and numbers by their values; what
    they fill records with is the EBCDIC space.
  - Edited items are made as for ASCII and converted: signs, points, spaces, currency signs, asterisks and inserted
    characters are EBCDIC, and a `MOVE` from one reads them so.
  - Intrinsic functions work on the same ASCII characters and give EBCDIC ones, as `UPPER-CASE`, `NUMVAL` or
    `CURRENT-DATE`; `ORD`, `CHAR`, `MAX`, `MIN`, `ORD-MAX` and `ORD-MIN` take the bytes themselves, in the order of
    EBCDIC (`ORD("A")` is 194), and so do `HEX-OF` and `BIT-OF`, and what `HEX-TO-CHAR` and `BIT-TO-CHAR` give. The
    currency sign of `NUMVAL-C` is that of the program, in EBCDIC as a literal.
  - Refused for now, with the reason: national and DBCS items (also `NATIONAL-OF` and `DISPLAY-OF`), `COMMAND-LINE-LINKAGE` where the program gets the command line (no manual tells whether it is converted; see [evidence](../../evidence/micro-focus.md#micro-focus-command-line-linkage-with-charsetebcdic)),
    the extensions of Micro Focus to `ACCEPT` and `DISPLAY` (8.11.2 says that they are not supported with EBCDIC
    data), the screen, the communication module, `EXEC SQL`, the commands of `EXEC CICS` which read the description
    of the input or write to the output, `EXEC DLI`, XML and JSON, objects and debugging. The other commands of
    `EXEC CICS` run in EBCDIC, with the EIB ([CICS](../../execution/cics.md#charsetebcdic)). Java refuses `CHARSET"EBCDIC"`.
  - `NATIVE"EBCDIC"` without `CHARSET"EBCDIC"` compares and sorts ASCII data in the order of EBCDIC (HRCDRHCDIR4I, HRLHLHACHA01), in `run`, compiled programs and Java. The data and the keys of indexed files stay in ASCII. `CHARSET"ASCII"` behind it sets `NATIVE"ASCII"` at once.
    - Where a byte without a place in that order decides, the run stops (`UDI084`): [guide](../../using/directives.md#the-order-of-characters-with-nativeebcdic).
    - Not yet, and refused before the run: an `ALPHABET` other than `STANDARD-1`, `STANDARD-2` and `ASCII`, `CLASS` with `THRU` or a number, and `SYMBOLIC CHARACTERS` without `IN`. Java does not sort tables.
  - The dialects which set `CHARSET"EBCDIC"` (`DIALECT"OSVS"`, `"DOSVS"`, `"VSC21"` to `"VSC24"`, `"COBOL370"` to `"COBOL372"`,
    `"ENTCOBOL"`, `"MVS"`, `"OS390"` and `"BS2000"`) set the directives of their pages. A dialect is taken only when every
    directive of its page is (HRCDRHCDIR2P); else it is refused with the first of them which is not supported: `NOANS85` for
    `DIALECT"OSVS"`, `FLAGAS"S"` for `DIALECT"MVS"`. The test `micro_focus_dialects_and_what_keeps_them_refused` in options.rs
    pins the lists. `ACU`, `ANS85` and `MF` are taken, and from 2.1 on
    [`"VSC23"`, `"VSC24"`, `"COBOL370"` to `"COBOL372"`, `"ENTCOBOL"` and `"OS390"`](#dialects-of-the-mainframe-which-run). The others
    are kept refused by these directives (see below for why each is refused and what was searched):

    - `FCDCAT`, which the pages of the mainframe dialects have (that of `"ENTCOBOL"` from 2.3 Update 1 on, the others from 3.0
      on), is left out of the lists here: it acts only through the catalog of Enterprise Server (GUID-9803B53C), which is not
      there. Given by itself it is refused.
    - Two slips of the pages are read as the directives which the neighbouring versions have in their place:
      `NONSYMBOL"NATIONAL"` of `"ENTCOBOL"` (2.2 Update 2 and 2.3) as `NSYMBOL"NATIONAL"`, and `COPYCOMMENT"7"` of `"VSC23"` and
      `"VSC24"` (2.2 Update 2 to 2.3 Update 2) as `COPYLISTCOMMENT"7"`.
    - `"VSC21"` and `"VSC22"`: also by `NOANS85`.
    - `"OSVS"` and `"DOSVS"`: also by `NOANS85` and `ODOOSVS`.
    - `"MVS"`: also by `PERFORM-TYPE"MVS"` and by `FLAGAS"S"` with `FLAG"MVS"`.
    - `"ISO2002"`: by `NOANS85` and `ISO2002`.
    - `"BS2000"` and `"BS2000-OFFLOAD"`: by `NOANS85`, `BS2000`, `ISO2002`,
      `FLAGAS"S"` with `FLAG"BS2000"` and `SWITCH-TYPE"3"` or `"2"`.
    - `"SAA1"` and `"SAA2"`: by `COMS85`, `FLAGCD"W"`, `NESTCALL`, `NOCOBOLDIR` and `ODOOSVS` (and `"SAA1"` by `NOANS85`).
    - `NESTCALL`, `NOCOBOLDIR` and
      `SWITCH-TYPE"2"` are refused without a reason, and were not looked into, as each comes only with directives
      which are refused for one (`ODOOSVS`, `BS2000`).
- `FDCLEAR` of Micro Focus (HRCDRHCDIR35): `FDCLEAR` or `FDCLEAR"1"` fills the record area
  of a file with the byte of `DEFAULTBYTE` after each `WRITE`. It counts for the `SELECT` clauses after it, so with
  `$SET FDCLEAR` before and `$SET NOFDCLEAR` after a `SELECT` it is for that file only. Not for files in `SAME RECORD AREA`, which the page
  leaves out. A `WRITE` with an invalid key, or beyond the boundaries of a sequential file (status 34), leaves the area as it
  is (HRLHLHPDFC0E). That other failures, such as 48 and 9/007, clear it is our reading: no page names them. `FDCLEAR"2"`, which clears the area after
  the first `OPEN` as well, is refused, as the page does not tell whether that is the first `OPEN` of the file or of
  the run, and so is `FDCLEAR"3"`, as it does not tell which files are print files. Of the copies here only Visual COBOL
  11.0 has the page with the numbers; Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1 (cyadir) have `FDCLEAR` without
  them, and no other page tells what a print file is: `ASSIGN-PRINTER` (HRCDRHCDIR1E) and the mainframe print files of
  `FILETYPE"11"` (HRCDRHCDIR37, fhexfh of Object COBOL 4.1) are not said to be what it means.
- In strict mode, the directives `COBOL370`, `ENTCOBOL`, `MVS`, `OS390`, `SAA`, `ISO2002`, `BS2000` and `XOPEN` of Micro Focus
  reserve the words of the columns `C370`, `ENT`, `MVS`, `OS390`, `SAA`, `I2`, `BS` and `XO` of the table of reserved words
  (HRLHLHARES01U005), as `OSVS`, `DOSVS` and `VSC2` do theirs; `COBOL370` and `SAA` without a level are level 2
  (HRCDRHCDIR8L, 97).
  - Whether or not their `DIALECT` is refused, the words follow its page (HRCDRHCDIRB0 to BC):
    `DIALECT"MF"` leaves `MVS`, `ISO2002` and `BS2000` as they are, as its page does not have them.
  - `XOPEN` has the
    levels 3 and 4 (HRCDRHCDIR7E) and the column `XO` the levels 1 and 2, but each word of the column has both, and the
    column of Net Express 4.0 (lrares) has no levels, so the level does not change the words.
    `XOPEN`, in strict mode or not, also sets `RTNCODE-SIZE"4"` at once (HRCDRHCDIR7E); other levels than 3 and 4 are
    refused.
  - `MS` reserves
    the column `MS`. `MS` has the levels 1 and 2, as has its column, where 33 words are of level 2 alone;
    `MS` without a level is `MS"2"`, and `IBM-MS` and `PC1` are `MS"1"` (HRCDRHCDIR4H of Visual COBOL 8.0, the only
    manual here with the page; 3L and 52 of 11.0).
  - `DG` has no levels (HRCDRHCDIR2O).
  - These columns are the same in Visual
    COBOL and Enterprise Developer 6.0 to 11.0; 3.0 to 5.0 have the names of SQL types and some words of the screen
    more, and Net Express 3.0 to 4.0, Server Express 2.0 and Object COBOL 4.1 give all words of `MS` as `MS2`,
    without `DG`. The pages of `DIALECT` all have `NOMS`, `NOIBM-MS`, `NOPC1` and `NODG`.
  - `DG` is refused when a program is executed, as what it changes for Data General Interactive COBOL 1.3,
    such as the switches A to Z and the locks of files, is not done here (HRLHLHDDGI01).
  - Nor does `DG` reserve words, in strict mode
    or not: that chapter tells so in all versions here (HRLHLHDDGI01 of Visual COBOL and Enterprise Developer 3.0 to
    11.0, lhddgi01 of Server Express 4.0 SP2). The table of reserved words has a column `DG` from Visual COBOL 3.0 on,
    but its key, which names the directive of each other code, has no `DG` in any version here (HRLHLHARES01U005 of
    Visual COBOL and Enterprise Developer 3.0 to 11.0), and the tables of Enterprise Developer 2.1 to 2.3, Net Express
    3.0 to 5.0, Server Express 2.0 to 4.0 SP2 and Object COBOL 4.1 have no such column; so the column tells the words of Data General
    Interactive COBOL, not what the directive does, and the two pages do not disagree.
- `MS`, `MS"2"`, `IBM-MS` and `PC1` set `DEFAULTBYTE"0"` and `ACCEPTREFRESH` (HRCDRHCDIR4H of Visual COBOL 8.0, cyadir of
  Object COBOL 4.1). What else they change is in the chapter of Microsoft COBOL of the language reference
  (HRLHLHDMSO01, the same in Visual COBOL and Enterprise Developer 5.0 to 11.0, and lhdmso01 of Net Express 5.0), and
  `run` and `java` do it as follows:
  - `COMP` is `DISPLAY`. `COMP-0` with at most four digits and no decimals is `PIC S9(4) COMP`, otherwise `DISPLAY`. Five digits
    are `DISPLAY` from level 19 on and without a level (`--dialect MF:LEVEL-n`), and refused below it, as the books of
    level 12 do not agree (below).
  - The registers `LIN` and `COL` are `PIC S9(4) COMP`. A position `(LIN + 2, COL - 1)` takes a register, a name or an
    integer, each with an integer added or taken away.
  - `ACCEPT` and `DISPLAY` with screen phrases take a group as one elementary item, and start at the cursor when they
    have no position; an item of the screen section still starts at line 1, column 1. `ERASE` clears from the cursor on.
  - `ACCEPT` without `UPDATE` starts with spaces in the field, not with the value of the item, and the item gets
    what the field holds at the end. For a numeric or edited field the chapter does not tell what it gets then, so `run` refuses that `ACCEPT` without
    `UPDATE`. `LENGTH-CHECK` implies `EMPTY-CHECK`.
  - With `ACCEPTREFRESH` (HRCDRHCDIR10), before the `ACCEPT` of a screen of the screen section each item of a `USING`
    is moved into its field, and each field with `TO` alone is set to spaces or zero. `run` refuses a field with both
    `FROM` and `TO`, as the page does not tell which wins.
  - The colours 0 to 15 of `MS` (8 to 15 with highlight in the foreground and blink in the background), `PRINTER IS`
    and `SWITCH-n` in `SPECIAL-NAMES` were already supported. `PROMPT` without a character shows a space, as before.
    `EXHIBIT` without `NAMED` and `CHANGED` is `EXHIBIT NAMED` under `MS` (HRLHLHDMSO01U911). Its position, `ERASE` and `UPON` there are refused, not yet.
  - `UNLOCK` frees the locks of `LOCKING IS MANUAL` (atamso of Server Express 4.0 SP2), all that the run unit holds
    on the file (HRLHLHPDFC0A of Visual COBOL 11.0); if no other file has its path open it only sets the status `00`. The file has to
    be open, and otherwise the run ends, as the page tells no more. The page of
    `UNLOCK` is that of Micro Focus, so this holds without `MS` too.
  - `MS"2"` (Microsoft COBOL V2) adds `LOCKING IS EXCLUSIVE`, `MANUAL` or `AUTOMATIC` to `SELECT` and `OPEN`
    (`NO LOCKING` is `EXCLUSIVE`); a sequential file can only have `EXCLUSIVE`, and other values are reported for it.
    `LOCK` and `WAIT` of `START` change nothing in a run, nor does `WAIT` of `READ`. The kind of locking and `LOCK` of `READ`
    count only where two files, of one run or of two, have one path: see
    [Locks for records of Micro Focus](execution.md#locks-for-records-of-micro-focus). With `EXCLUSIVE` the second `OPEN` has 9/065,
    also for `INPUT`, but for line sequential files (HRLHLHPDF61F, HRLHLHPDF61FU904).
  - `DISPLAY` and `ACCEPT` without a position or screen phrase stay those of the console. On a terminal the output is
    the same.
  - Chapter 11 of the "Language Reference – Additional Topics" of Server Express 4.0 SP2 (`atamso.htm`, in Japanese)
    has the rules of HRLHLHDMSO01, with two differences:
    - It makes `COMP-0` `PIC S9(4) COMP` up to `S9(5)`, as does
      its message 1213 (`emsynt.htm`), while the English pages of the same level, lhdmso01 of Net Express 5.0 and Server
      Express 4.0 SP2, and HRLHLHDMSO01U906 of Visual COBOL 3.0 to 11.0 say `S9(4)`. So five digits are `DISPLAY` from
      level 19 (Visual COBOL 3.0) on and without a level, and refused below it: level 12 has both, and of levels 13 to
      18 and below 12 no such page is here.
    - With `LOCKING IS MANUAL` it has `UNLOCK` free all locks, which is done (above).
    - It tells nothing of a numeric field without `UPDATE`, of `FROM`
      and `TO` together, or of `BACK` and `FORE`. The web was searched for these too, finding
      HRLHLHDMSO01U909 of Visual COBOL 2.3 to 6.0, HRCDRHCDIR10 of 2.3 to 4.0 and HRLHLHDMSO01U906 of 3.0 to 9.0
      among others; nothing changed (search record in [evidence.md](../../evidence/micro-focus.md#mf-ms-web-search)).
- Micro Focus does not reserve `COLUMNS` (HRLHLHARES01U005), and its report writer has only `COLUMN NUMBER`
  (HRLHLHRWRI0S). A word after a level number which an integer follows is not taken as a name, so
  `05 COLUMNS 1 PIC X` in a report is the column clause of ISO 2002, which strict mode reports, and not a parse error;
  `05 COLUMNS COLUMN 1 PIC X` and `05 COLS COLUMN 1 PIC X` declare `COLUMNS` and `COLS`.
- Visual COBOL 11.0 renamed `MFLEVEL` and `MF` to `LANGLEVEL`, `MFCOMMENT` to `ALTCOMMENT` and `MFSYNC` to `SYNC`,
  and the value `"MF"` to `"ROCKET"` in `ARITHMETIC`, `COPYSEARCH`, `DIALECT`, `FLAG`, `FP-ROUNDING`, `PERFORM-TYPE`
  and `SIGN`; the old names still work and do the same ("What was new in 11.0", page 28 of the Cumulative Changes of
  12.0). The new names are taken as the old ones. `SIGN"MF"` is `SIGN"ASCII"` (HRCDRHCDIR61). `FP-ROUNDING` has no
  value `"MF"` on its page (HRCDRHCDIR8R) and `COPYSEARCH` is not supported, so these stay refused with either name.
- `CHECKDIV"ACOS"` of Micro Focus (HRCDRHCDIR1U; the page of Visual COBOL 11.0 alone names it, those of Server Express
  2.0 and ReUZE 6.0 do not, and nothing more was found on the web): in `DIVIDE` without `ON SIZE ERROR`, a divisor of
  zero gives the quotient and the remainder the value of the dividend; `DIVIDE ... INTO` without `GIVING` leaves its
  targets, the dividends, as they are (the rule `run.division-by-zero = "dividend"`). With `ON SIZE ERROR` it is a size
  error as always. A division in another statement without `ON SIZE ERROR`, such as `COMPUTE` or a condition, by
  something other than a literal which is not zero, is refused, as the page tells only of the quotient and the
  remainder.
- `CHECKDIV"ILZERO"`, which 12.0 added, is refused: the page of `CHECKDIV` of 12.0 (Z6vC1BSsRIsd7rmAXRBZ4A)
  and its release notes tell it "when compiling for JVM COBOL code" only (a division by zero without
  `ON SIZE ERROR` gives 0). The pages of `CHECKDIV` (HRCDRHCDIR1U) and `TRUNC` (HRCDRHCDIR73) of 8.0 and 11.0 have
  neither it nor `TRUNC"ACU"`.
- `TRUNC"ACU"` is only in what `DIALECT"ACU"` and `ACU` set (GUID-338E190E of 8.0, GUID-04C1CFF2 of 11.0) and in
  the notes of 12.0, which tell that from then on a `MOVE` to a `COMP-5` item cuts the number in decimal (page 23 of
  the Cumulative Changes).
  - It sets `run.comp-5-moves = "picture"`: a `MOVE`, also `MOVE CORRESPONDING` and the `MOVE`
    of a function, `INTO` of `READ` and `RETURN`, `FROM` of `WRITE`, `REWRITE` and `RELEASE`, and `CHAIN USING`, cuts the number to the
    digits of the picture of a `COMP-5` item, also in Java; arithmetic does not. A group is moved with its bytes.
  - For `COMP`,
    `BINARY` and `COMP-4` no page of Micro Focus tells what it does. ACUCOBOL-GT without truncation options has "full
    ANSI COBOL rules", each item holding numbers up to its picture (Truncation Options, BKUSUSCOMPUS2.2.10.1 of extend
    9.2.5, 10.0.1 and 10.5.1; Visual COBOL 3.0 and 6.0 give the options there, GUID-FEFEB219, but not the default), so it sets `run.binary = "picture"`, as `TRUNC"ANSI"`.
  - Both rules are open: the
    first is not so before 12.0, which has the level of 11.0, and the second is only taken from ACUCOBOL-GT.
  - A `MOVE`
    to such an item and to another in its record is refused, as the item gets its number after the others.
- Of what `DIALECT"ACU"` sets (GUID-04C1CFF2), `COMP1"BINARY"` makes a `COMP-1` item `S9(4) COMP`, whatever its
  picture, "the behaviour of ACUCOBOL-GT and RM/COBOL" (GUID-45C29E5B; the rule `storage.comp-1 = "s9(4)-comp"`);
  an item with a `PICTURE` in a `COMP-1` group is so too, two bytes and signed, which sets the layout of its record
  ([what to check](../../using/directives.md#comp-1-groups-with-dialectacu); test `comp_1_group_with_dialect_acu_guid_45c29e5b`);
  `COMP6"1"`, `"2"` and `"3"` change only `COMP-6` items (HRCDRHCDIR21), whose format they give; and with
  `DISPLAY"CRT"` a `DISPLAY` without `UPON` is as with `UPON CRT` (GUID-4A9B6F3D), until `DISPLAY"CONSOLE"`. Its page
  lets `$SET DISPLAY` be anywhere: within a program it counts for the statements after it.
  With `IDENTIFIERLEN"n"` only the first 30 or 31 characters, which are bytes in a source in UTF-8, or 62 or 128 bytes
  of a name count (GUID-E0DE015B; 128 is the default): a longer word is cut, also in `PROGRAM-ID`, `EXTERNAL`, `ASSIGN`
  and the tags of XML and JSON, with a warning ([what to check](../../using/directives.md#names-longer-than-identifierlen)).
  The text of literals is not cut. `CALL` or `CANCEL` with the whole name of a program whose word is cut is refused
  (`UDI080`), and so is a word whose last byte that counts is within a character. Versions before 2.1 do not have the
  directive: a name longer than 128 bytes is refused there.
- How long a name can be is the rule `names.length`, in characters, checked after parsing, as the parser takes words of any
  length: 30 for IBM ("The maximum size of a COBOL user-defined word is 30 bytes", 6.4), Fujitsu (B1WD-3304-05ENZ0) and
  the standard of 1985 (IV-5); 31 for Hitachi (24 of the 拡張仕様編, 3021-3-605-60); 63 for GnuCOBOL, measured with cobc
  3.2, also with `-std=ibm`, `mf`, `acu`, `rm`, `gcos`, `mvs`, `bs2000` and `realia`, and 30 with `-std=cobol85`. A
  longer name is an error of the program. For Micro Focus `IDENTIFIERLEN` counts instead.
- With `ACU-UNDERSCORE` of Micro Focus, which `DIALECT"ACU"` and `ACU` set, underscores in COBOL words are hyphens
  (GUID-EBF6F038), so `WS_A` is `WS-A`, also in reserved words such as `WORKING_STORAGE`. Its page says COBOL words, so
  literals and what is between `EXEC` and `END-EXEC` are left as they are, and so are the names in `COPY`, which come
  before. It holds from where it is set, up to `NOACU-UNDERSCORE`.
- With `ACUCOMMENT` of Micro Focus, which `DIALECT"ACU"` and `ACU` set too, a line with `|` in its indicator area is a
  comment line, in free format one with `|` in the first column; `$SET` can turn it on and off anywhere. Its page
  (GUID-200F1867, online for Visual COBOL 2.3 to 7.0; only in the tables of contents of Enterprise Developer 5.0 to 11.0 and
  Visual COBOL 5.0 to 11.0 here) says "lines of code starting with a pipe", without a column. ACUCOBOL-GT has `|` only in
  its terminal format, where it starts the identification area, a comment to the end of the line, anywhere outside a
  literal (2.2.2 of the Reference Manual of 8.1.3), and the terminal format of Micro Focus does not have it
  (GUID-E09B1605). The indicator area is taken, as where the other comment lines are marked; a `|` elsewhere is
  not taken, and fails to compile.
- `REMAINDER"1"`, the default, computes the remainder "by the algorithm of ANSI 85", and `REMAINDER"2"` with an
  auxiliary quotient which has a sign and digits enough, as IBM's compilers (HRCDRHCDIR96). By the rules of `DIVIDE`
  that quotient is identifier-3 (HRLHLHPDF80E), and ANSI X3.23-1985 tells that where it is edited or `ROUNDED` it is a
  field with the digits, the point and the sign or none of identifier-3, truncated (VI-81).
  - So with `"1"`,
    `DIVIDE -7 BY 2 GIVING Q REMAINDER R` with `Q PIC 9` gives `Q` 3 and `R` -13, and `DIVIDE 100 BY 3` with it 3 and 91;
    with `"2"`, -1 and 1.
  - With `P` in the picture of the quotient, `"1"` takes what the item can have: `DIVIDE 1234 BY 7` with `Q PIC 9(3)PP`
    gives 534, that of 100 (HRLHLHPDF80E), whatever `ARITHMETIC` is, which tells only of the results on the way in
    expressions (HRLHLPDF603S005). With `"2"` no page tells it: refused before the run (`UAR025`), and at `unguaranteed`
    534 with a warning ([the user guide](../../using/other-results.md#a-remainder-after-a-quotient-with-p)).
  - This is the rule `run.remainder` (`"stored-quotient"`; `"whole-quotient"`; `"signed-quotient"` of `REMAINDER"2"`, the whole quotient
    and with `P` the point `UAR025`; `"intermediate-field"` of IBM, the whole quotient and with `P` and `ROUNDED` or editing the point
    `UAR026`), which
    `ISO1985` has as `"stored-quotient"`.
  - A quotient in `COMP-5`, `COMP-X`, or `COMP` without `TRUNC`, can have more
    digits than its picture, and with `"1"` and without `ROUNDED` such a `DIVIDE` is refused.
  - cobc 3.2 takes the whole
    quotient with `-std=default`, `ibm`, `mf` and `cobol85` (-7 / 2 into `PIC 9` gives `R` -1), as before; for IBM
    its manual says "identifier-3, the quotient" (DIVIDE, page 338 of the Language Reference of Enterprise COBOL 6.4),
    which gives the place of the last digit: 534 with `Q PIC 9(3)PP`. Whether a sign or first digits which `Q` has not
    count is open there; they do, as HRCDRHCDIR96 tells of the IBM compilers: -7 / 2 into `PIC 9(3)` gives 3 and the remainder -1. With `P` and `ROUNDED`, or a numeric-edited
    `Q`, the quotient is in an intermediate field whose places the page does not tell: refused before the run (`UAR026`),
    and at `unguaranteed` 534 with a warning.
- `SYNCHRONIZED` of Micro Focus is documentary only with `NOIBMCOMP`, the default: "When NOIBMCOMP is specified,
  the SYNCHRONIZED clause is treated as documentary only" (HRLHLHPDF40N; lrpdf4 of Object COBOL 4.1, Net Express 3.0
  and Server Express 2.0, and lhpdf40n of Server Express 4.0 SP2 and Net Express 5.0 say the same), and in byte-storage
  mode it has no effect (lhclan of Server Express 4.0 SP2). So no item gets slack bytes.
  - The Japanese HRLHLHPDF40N of Visual COBOL and Enterprise
    Developer 3.0 and 4.0 says the reverse, and the Japanese HRLHLHCLANU936 that the clause "enables" word-storage mode
    where the English one aligns "if word-storage mode is enabled": both are mistranslations.
  - `IBMCOMP` turns word-storage mode on: `COMP` and `COMP-5` items take 2, 4, 8 or 16 bytes by their digits (table 5
    of lhclan, HRLHLHCLANU935), `COMP-X` ones are not changed (HRLHLHCLANU943), and those with `SYNC` go on a boundary
    of their size, counted from the start of the record ("S9(5) ... would be aligned to the next nearest 4-byte
    boundary", HRLHLHCLANU936); a table with such items has its occurrences padded, as in the figure of HRLHLHCLANU938,
    where occurrences of 16 bytes begin at 2 and 18 and the record has 50.
  - The bytes of `BINARY (n)`, `COMP (n)`, `COMP-4 (n)` and `COMP-5 (n)` are raised by `IBMCOMP` to the next word, 2, 4,
    8 or 16 (HRLHLHPDF40Q, sjz1742952238557), and `SYNC` goes by a word of 2, 4 or 8. The boundary
    for more than 8 bytes, also of `COMP` and `COMP-5` with 19 digits or more, no page tells, so it is refused ([UDT051](../../unspecified-behaviour.md#registered-points), test
    `ibmcomp_sync_of_16_bytes_is_the_point_udt051_hrlhlhclanu935`). With `NOIBMCOMP` they are n (tests
    `micro_focus_ibmcomp_raises_given_bytes_hrlhlhpdf40q` and `ibmcomp_raises_given_bytes_hrlhlhpdf40q`).
  - `POINTER`, `PROCEDURE-POINTER`,
    `PROGRAM-POINTER`, `INDEX`, `COMP-1`, `COMP-2` and `OBJECT REFERENCE` items with `SYNC` are uncertain under
    `IBMCOMP` and have no offset: "padding bytes can be generated" before pointers (HRLHLHCLANU944, 945, GUID-1DBCBAE5),
    and no page tells how many, nor anything for the others.
  - `ALIGN"n"` only puts level-01 and level-77 items on
    boundaries in memory (HRCDRHCDIR14), and so changes no offset in a record.
  - `MFSYNC`, `SYNC` since Visual COBOL 11.0,
    puts `COMP`, `COMP-X` and `COMP-5` items with `SYNC` of 2, 4 and 8 bytes on a boundary of their size, up to its
    value: 2, 4 (also without one) or 8 (HRCDRHCDIR83, which only Visual COBOL 11.0 has; `NOMFSYNC` is the default). It
    names no other size, so an item with `SYNC` of another one, such as `PIC 9(6) COMP` with its 3 bytes, is refused; one of 1 byte is where
    it is. With `IBMCOMP`, which aligns `COMP` and `COMP-5` by their size too, only `MFSYNC"8"` says the same; `"2"` and `"4"` are
    refused with it.
  - `ACUSYNC`, which `DIALECT"ACU"` sets, "changes
    SYNC to match ACU programs": a group is aligned on its most restrictive item with `SYNC` and padded to a multiple of
    it, so that one with a `DOUBLE SYNC` item is always on 8 bytes (GUID-363C40C7 of Visual COBOL 11.0, its only page).
    The boundaries are those of ACUCOBOL-GT: binary items of 1 and 2 bytes stand on a multiple of 2, of 3 and 4 bytes on 4, of 5 to
    8 bytes on 8; other items are not moved (BKRFRFDATAS046). It works with `NOIBMCOMP` too, as the directive `ACU` sets
    `ACUSYNC` and leaves `NOIBMCOMP` (GUID-338E190E). The point `UDI081` refuses an item of more than 8 bytes, one whose boundary is
    above the value of `MFSYNC`, a group with `OCCURS DEPENDING ON` and such an item, and one which redefines an item that is not on its
    boundary ([guide](../../using/directives.md#sync-with-acusync)).
  - The tests
    `micro_focus_sync_is_documentary_by_default`, `micro_focus_sync_with_ibmcomp`, `micro_focus_mfsync_hrcdrhcdir83`
    `micro_focus_acusync_guid_363c40c7` and `micro_focus_acusync_untold_guid_363c40c7_hrcdrhcdir83` in `crates/cobaltite-semantics/tests/model.rs` give the offset and length of
    each usage with `SYNC`, and `synchronized_items` in `crates/cobaltite-interp/tests/micro_focus.rs` runs them.
- Addresses of Micro Focus have 4 bytes with `NOP64`, as in its 32-bit environment, and 8 with `P64`, the default with `platform = "unix"`: `POINTER`, `PROCEDURE-POINTER` ("at least 4
  bytes", HRLHLHCLANU945) and `PROGRAM-POINTER`, which is a procedure-pointer (HRLHLHPDF40Q).
  - `OBJECT REFERENCE` has 4
    in any case (HRLHLHPDF40Q of Visual COBOL and Enterprise Developer 4.0 to 11.0, lhpdf40q of Server Express 4.0 SP2
    and Net Express 5.0), and `INDEX` 4, 8 only with `AMODE"64"` (HRLHLHPDF40Q), which is refused.
  - `P64`, reserved for
    the COBOL system and set for the 64-bit environment (HRCDRHCDIR92), gives `POINTER` 8 bytes, and `PROCEDURE-POINTER`
    and `PROGRAM-POINTER` too ("with a mainframe dialect or the P64 directive, 8 bytes", HRLHLHCLANU945 of Visual COBOL
    and Enterprise Developer 8.0 to 11.0). `NOP64` gives back 4 bytes and `RTNCODE-SIZE"4"`.
  - On 64-bit UNIX `P64` is the default, and 64-bit is the mode of Visual COBOL and Enterprise Developer where nothing
    sets another; `NOP64` is the default in 32-bit mode ([evidence](../../evidence/micro-focus.md#mf-p64-default)).
    - With `platform = "unix"` in a [rule file](../../using/copybooks.md#set-the-platform) `P64` stands before all given
      directives, from level 16 on and without a level; `NOP64`, `RTNCODE-SIZE` and `XOPEN` win over it.
    - With `platform = "windows"`, and up to level 15, `NOP64` is the default.
    - Without `platform` a program is refused where the size of an address shows, and only there
      ([guide](../../using/directives.md#the-size-of-pointers-and-return-code)).
  - `P64` also sets `RTNCODE-SIZE"8"` at once (HRCDRHCDIR92), a `RETURN-CODE` of 8 bytes. Whether it does so on
    Windows depends on the version, so programs with `P64` run as follows:
    - Levels 16 to 19 (`MF:LEVEL-16` to `MF:LEVEL-19`): on any platform. The pages of Enterprise Developer 2.1 to 4.0 and
      Visual COBOL 3.0 and 4.0 (HRCDRHCDIR92, HRCDRHCDIR5S) name no platform.
    - From level 20 (`MF:LEVEL-20`) on, and with `MF` alone: where the rules say `platform = "unix"`, as HRCDRHCDIR5S of
      Visual COBOL and Enterprise Developer 5.0 to 11.0 has it "on UNIX alone". On Windows that page and
      HRCDRHCDIR92 disagree, and without `platform` it is not known which holds: such programs get layouts but are not
      run, and the message names `P64`, the two pages and how to set `platform`.
    - Up to level 15: not run, see `RTNCODE-SIZE"8"` below.
    - A `RTNCODE-SIZE` after `P64` sets the size and lets the programs run.
    - Of the other directives which `P64` sets, `FCD3` is the default already. `INTLEVEL"5"`, which it sets in Server
      Express 2.0 to 5.1 and Enterprise Developer 2.1 to 4.0, counts at levels 11 to 17 as below.
    - `INTLEVEL"4"` or above gives `COMP`, `COMP-5` and `COMP-X` up to 38 digits or 16 characters at levels 11 to 17, where
      `"2"`, the default, gives 18 or 8 (HRCDRHCDIR3T, HRLHLHCLANU943; test
      `micro_focus_intlevel_hrcdrhcdir3t_hrlhlhclanu943`).
      - `"5"` counts as `"4"`: cyadir of Server Express 4.0 SP2 to 5.1 asks for `INTLEVEL"4"` "or above" for the new syntax,
        and its `ARITHMETIC"TRUNC20"` needs `"2"`, so that items of more than 18 digits cannot be used.
      - In `$SET` its page does not let it be ("$SET: No"), and does not tell what the compiler then does. A value of 4 or
        above, which changes how many digits numbers can have, is refused: give it with `--directives`. A lower one and
        `NOINTLEVEL` are taken with the warning `PRT003`; after `P64`, or a higher one from outside, they lower 38 digits to 18
        again, and longer binary items are refused where they are (tests `micro_focus_intlevel_not_in_set_hrcdrhcdir3t` and
        `intlevel_in_set_hrcdrhcdir3t`).
      - From level 18 on every value is ignored, and there are 38 digits. Up to 2.3 Update 2 the page still does not let it be
        in `$SET`, so each value there is taken with `PRT003` (tests `micro_focus_intlevel_not_in_set_hrcdrhcdir3t` and `intlevel_in_set_hrcdrhcdir3t`).
    - Tests: `micro_focus_run_time_directives` in `crates/cobaltite-rules/src/options.rs`, and the tests of
      `RTNCODE-SIZE"8"` below.
  - `COBOL370`
    gives `PROCEDURE-POINTER` and `PROGRAM-POINTER` 8 bytes ("controls whether 4 or 8 bytes are allocated",
    HRLHLHPDF40Q; lhclan of Server Express 4.0 SP2 and Net Express 5.0, HRLHLHCLANU945 of Enterprise Developer 2.1), and
    `NOCOBOL370` takes them back.
  - HRLHLHCLANU945 of 8.0 to 11.0 does not name its "mainframe dialect", where 2.1 to
    7.0 have "the COBOL370 directive"; it is taken as the dialects of IBM from COBOL/370 on, as "the only distinction
    Micro Focus COBOL makes between COBOL/370 and IBM VS COBOL II is that for the procedure-pointer format, the default
    length is eight bytes rather than four bytes" (HRLHLHNOTN of 2.1 to 11.0; lrfrnt of Object COBOL 4.1, Net Express
    3.0 to 4.0 and Server Express 2.0 to 4.0). So `DIALECT"ENTCOBOL"`, `"MVS"` and `"OS390"`, which set `NOCOBOL370`,
    give 8 bytes from 8.0 (level 22) on and 4 before; `"COBOL370"` to `"COBOL372"` give 8 by the `COBOL370` which they
    set; `"OSVS"`, `"DOSVS"` and `"VSC21"` to `"VSC24"` keep 4. `"BS2000"`, for a mainframe of Siemens, is not
    decided. `"OSVS"`, `"DOSVS"`, `"VSC21"`, `"VSC22"`, `"MVS"` and `"BS2000"` are refused for other directives which they set
    (see `DIALECT` below).
  - `THREAD-POINTER` is as long as an address (note ⁶).
  - No manual here tells the sizes of
    `FUNCTION-POINTER`, `EVENT-POINTER`, `MONITOR-POINTER`, `MUTEX-POINTER` and `SEMAPHORE-POINTER`, so a program
    which has an item with one of them is not executed, and `check` says `uncertain`. Searched: the Language Reference of
    Object COBOL 4.1, Server Express 2.0 and 4.0 SP2, Net Express 3.0 and 5.0, Visual COBOL and Enterprise Developer 3.0
    to 11.0; on the web for those names with "Micro Focus" and "bytes", and for "P64" with "pointer"; a
    newer HRLHLHCLANU945 there gives 4 bytes in 32-bit and 8 in 64-bit for pointers and procedure-pointers, and nothing
    on those.
  - The tests `micro_focus_64_bits` and
    `micro_focus_cobol370_procedure_pointers` in `crates/cobaltite-semantics/tests/model.rs` and
    `micro_focus_run_time_directives` in `crates/cobaltite-rules/src/options.rs` pin these.
- With `COMP2"DECIMAL"` of Micro Focus, which `DIALECT"ACU"` and `DIALECT"RM"` set, a `COMP-2` item has a digit in each
  byte, the behaviour of ACUCOBOL-GT, and signed ones a byte for the sign after them (GUID-01D331BD, Visual COBOL 8.0;
  the rule `storage.comp-2 = "decimal"`); with `COMP2"FLOAT"`, the default, it is a floating-point item of eight bytes.
  - The page does not tell which byte the sign is. In ACUCOBOL-GT it is x'0D' if negative, and if positive x'0B' with
    `-Dca`, its default, and x'0C' with `-Dcb`, `-Dci`, `-Dcm`, `-Dcn` and `-Dcr` (5-70 of the Reference Manual of 8.1.3;
    GUID-B64330E4, Visual COBOL 8.0, for the default).
  - These options are the values of `SIGN` of Micro Focus: its page
    (HRCDRHCDIR61) has the same words for `acu`, `mbp`, `ncr`, `realia` and `vax` as GUID-B64330E4 has for the options,
    and with `mbp` it says that MBP COBOL has no COMP-2, so `SIGN` counts for these items. So it is x'0B' with
    `SIGN"ACU"`, which `DIALECT"ACU"` sets, and x'0C' with the others; with `SIGN"VAX"` the items are refused, as the
    table leaves out `-Dcv`. Only x'0D' is negative when it is read.
  - As ACUCOBOL-GT aligns only binary items with
    `SYNC` (5.7.1.11), these are aligned on single bytes.
- With `LOCALSOURCEFORMAT` of Micro Focus, which `ACU` and `DIALECT"ACU"` set (GUID-338E190E), a `SOURCEFORMAT` set in a
  copybook ends with it, and the format of the source which copies it is in effect again (GUID-7E443122, Visual COBOL
  8.0, in Japanese, which the first download of the books here left out). Its default is `NOLOCALSOURCEFORMAT`, so
  without it the format set in a copybook stays after it. `$SET` can turn it on and off anywhere. Other dialects keep
  the rule of the standard, where the format ends with the copybook.
- `ACU` of Micro Focus, which `DIALECT"ACU"` and `ACUOPT` set, sets `ACUSYNC`, `ACUCOMMENT`, `ACU-UNDERSCORE`,
  `LOCALSOURCEFORMAT`, `MFSYNC"8"`, `ALIGN"8 OPT"`, `COMP-5"1"`, `COMP-6"3"`, `DISPLAY"CRT"`, `IDENTIFIERLEN"62"`,
  `NOMFCOMMENT`, `NORESEQ`, `SIGN"ACU"` and `TRUNC"ACU"` (GUID-338E190E, Visual COBOL 8.0), and allows the extensions of
  ACUCOBOL-GT in its chapter (GUID-E09B1605). Of those:
  - `LENGTH OF` an item of a table needs no subscripts, and that
    of a table without its own subscript is the whole table, 240 for 20 occurrences of 12 bytes, in the procedure
    division and in level 78 constants.
  - `H"..."` is the same as `X"..."`.
  - `B#`, `O#`, `X#` and `H#` write a number in
    binary, octal or hexadecimal, up to 4294967295, as it becomes "an unsigned long", which has 32 bits "in most cases"
    (larger ones are refused), and `DISPLAY` shows it in decimal digits.
  - Floating-point literals of the procedure
    division are refused with it, as it keeps them as `USAGE DOUBLE` (also 2.1.2.1, page 2-5, of the ACUCOBOL-GT 8.1.3 manual),
    whose value can differ from the decimal one, such as that of `0.3E0`.
  - `ACCEPT FROM CENTURY-DATE`, `ACCEPT FROM
    ENVIRONMENT`, `SET ENVIRONMENT` and the other extensions there are refused.
  - `NOACU` after `ACU` is refused, as its page does not tell which directives it sets back.
- With `FP-ROUNDING"COBOL370"`, `"ENTCOBOL"`, `"MVS"`, `"OS390"`, `"OSVS"` or `"VSC2"` all receivers of an arithmetic
  statement are rounded if a sending item is in floating point, and, but with `"OSVS"`, also if a receiver is
  (HRCDRHCDIR8R); `NOFP-ROUNDING`, the default, and `FP-ROUNDING"ISO2002"` round only with `ROUNDED`. Such a
  receiver also rounds the fixed-point ones, but with `"OSVS"`: `COMPUTE N F = 7.7 + 1` with `F COMP-1` gives `N` 9 with
  `"VSC2"` and 8 with `"OSVS"` or without the option, the other example of the page. Computing with
  `COMP-1` and `COMP-2` items is refused for Micro Focus by default (point `UAR001`), but for a `COMPUTE` of one
  such item alone and for a receiver where [every reading of the pages stores the same](../../unspecified-behaviour.md). Such a
  sending item rounds the receivers too, and a floating-point receiver is rounded in any case (HRLHLHDPF60R). With a
  floating-point literal and these values
  `COMPUTE N = +7.6E0` gives `N PIC 999` 8, as the example of the page, and 7 without them. A literal in the
  statements of `ON SIZE ERROR` does not count. Whether the remainder of `DIVIDE` is rounded then the page does not
  tell, so `REMAINDER` with such a literal is refused.
  - `"COBOL370"` is taken from 5.0 on, and `"COB370"`, its name before, from level 11 to 4.0; `"ISO2002"` from 2.2 Update 2 on; `"ENTCOBOL"`, `"MVS"` and `"OS390"` from level 12 on. Elsewhere they are refused ([what to do](../../using/directives.md#values-which-came-with-a-later-version); test `fp_rounding_by_release_hrcdrhcdir8r`).
- `DE-EDIT"1"` takes the digits of a numeric-edited item as they stand when it is moved to a number or to another such item, as an unsigned integer: `30456` in `PIC 909V99` is 30456, and 34.56 with `"2"`, the default (HRCDRHCDIR2K). The page tells it for contents which are all digits. `FROM` and `USING` of the `SCREEN SECTION` do the same (HRLHLHPDF50C), and `ACCEPT` of an edited item of the screen into a number is refused (HRLHLHPDF501, `UDI033`), as what will be typed is not known.
  - Other contents, as a leading space, stop the run at the `MOVE`; a picture which always has another character, as `ZZ9.99`, is refused before the run (point `UDI033`, which no level accepts). So are an item of more than 38 characters, and an edited item after `GIVING` or `RETURNING` of `GOBACK`, `EXIT PROGRAM` or `STOP RUN`.
  - An item which is not numeric gets the characters, whatever they are.
  - Tests: `directive_cases` (`apps/cobaltite-cli/tests/directive_cases.rs`), `de_edit_1_with_other_characters_udi033_hrcdrhcdir2k` (`crates/cobaltite-interp/tests/micro_focus_defaults.rs`).
- `ODOOSVS` is refused, and so are the dialects which set it (`OSVS`, `DOSVS`). It makes the length of a group with a
  table of variable length, and the place of what follows such a table, be found when the object of `OCCURS DEPENDING
  ON` is changed, not when they are used (HRCDRHCDIR8Z of Visual COBOL 11.0; cyadir of Object COBOL 4.1 and Server
  Express 2.0). None of these, nor lrpdf4 of Net Express 3.0 to 4.0, Server Express 2.0 and Object COBOL 4.1, nor the
  Migration Guide of Enterprise COBOL 6.4, which tells that OS/VS COBOL always took the current value of the object
  (page 76), says which changes count (one by a `MOVE` to a group, through `REDEFINES`, by `READ` or by a program
  which was called) or what the lengths are before the first change. Enterprise Developer 3.0 to 11.0 and Visual
  COBOL 3.0 to 10.0 here have only a line in the page of `OCCURS` (HRLHLHPDF40F) and the lists of `DIALECT`.
- `RTNCODE-SIZE"2"`, which the dialects of IBM set, makes `RETURN-CODE` `PIC S9(4) COMP`, and `"4"`, the default
  with `NOP64`, `PIC S9(9) COMP` (HRCDRHCDIR5S); `"8"` makes it `PIC S9(18) COMP` in 8 bytes (the same page of Enterprise
  Developer 2.1 to 11.0 and Visual COBOL 3.0 to 11.0), in the interpreter, compiled programs and Java, where it is a
  `long`. With `RTNCODE-SIZE"2"` and `TRUNC` it holds 4 digits, without `TRUNC` what 2 bytes do. A program without
  `RETURNING` gives the one which called it what it leaves in the system area, so a `CALL` between two programs whose
  `RETURN-CODE` differ in size is refused, as some of the bytes are then undefined or lost.
  - Without `P64` the system area has 4 bytes, as addresses (HRLHLHPDF804): a `RETURN-CODE` of 8 bytes comes back
    through it as a `MOVE` to `COMP-5` of 4 bytes, so its high bytes are cut.
  - Up to level 15 `RTNCODE-SIZE"8"` is refused: the books of the directives here give it as `PIC S9(16) COMP`
    (cyadir of Server Express 2.0, 2.2 SP1 and 4.0 SP2) or do not have it (Object COBOL 4.1, Server Express 1.0),
    and none of levels 13 to 15 is here.
  - Java, as the interpreter, refuses a `CALL` or `INVOKE` between programs whose `RETURN-CODE` differ in size when
    it is made, so one which is never made does not stop the run.
  - What the system gets from 8 bytes: see the run status in [semantic-rules.md](../../execution/semantic-rules.md).
  - Tests: `return_code_of_eight_bytes_hrcdrhcdir5s` in `crates/cobaltite-interp/tests/micro_focus.rs` and
    `crates/cobaltite-java/tests/micro_focus.rs`, `return_codes_of_other_sizes_hrcdrhcdir5s` in the latter, and
    `return-code-8-mf` and `return-code-8-area-4-mf` in `apps/cobaltite-cli/tests/compile`.
- `RTNCODE-TYPE"COMP5"` of Micro Focus (GUID-A34A0AD2 of Visual COBOL 11.0) makes `RETURN-CODE` `COMP-5` in the size
  which `RTNCODE-SIZE` gives, so that with `RTNCODE-SIZE"2"` it holds what 2 bytes do with `TRUNC` too; `"COMP"` is
  the default. A program which gets `RETURN-CODE` `BY REFERENCE` sees the bytes: the highest one first with `"COMP"`,
  the order of the machine with `"COMP5"` ([what to do](../../using/directive-results.md#return-code-as-a-parameter)).
  The page says it is for native COBOL only, so Java refuses `"COMP5"`.
- `SORT-RETURN` of Micro Focus is `PIC S9(4) COMP` whatever size `RETURN-CODE` has: with `TRUNC` it holds 4 digits, without `TRUNC` what its 2 bytes do. This holds in the interpreter and in compiled programs; Java refuses `SORT-RETURN`.
  - Sources: HRLHLHCLANU020 of Visual COBOL 3.0 to 11.0 and Enterprise Developer 2.1 to 11.0, and lrclan of Net Express 3.0 to 4.0, Mainframe Express 2.5 SP1 and 3.0 and Object COBOL 4.1.
  - Note 5 of that page, on `XOPEN`, `RTNCODE-SIZE` and `RTNCODE-TYPE`, is on `RETURN-CODE` alone.
  - Tests: `sort_return_is_s9_4_comp_hrlhlhclanu020` in `crates/cobaltite-interp/tests/micro_focus.rs` and `sort-return-mf` in `apps/cobaltite-cli/tests/compile`.
- `TRUNCCOPY` cuts the names of copybooks in `COPY` to its length, from 8 to 255 (HRCDRHCDIR9A of Visual COBOL 11.0,
  cyadir of Object COBOL 4.1); the dialects of IBM set `TRUNCCOPY"8"`, the others `NOTRUNCCOPY`, the default. The
  pages do not tell whether a literal, which can have a folder and an extension, is cut, so `COPY` with a longer
  literal is refused. Object COBOL 4.1 also cuts the names of `++INCLUDE`, which `TRUNCINC` does (see `LIBRARIAN` and `PANVALET`).
- `OLDCOPY` puts the first entry of a copybook in the place of `01 name COPY member` or `77 name COPY member`, under the name
  before `COPY` (HRCDRHCDIR90, cmh1742952254017 with its example zzo1742953059363 of Visual COBOL 12.0; IBM GC26-3857-3,
  pp. 408-409, and GC28-6394-6, pp. 314-315). It can be in any `$SET` and counts for the `COPY` statements after it;
  `NOOLDCOPY` is the default, also of each `DIALECT` from level 12 on.
  - Elsewhere `COPY` is as without it: behind a period, in `SELECT`, `FD`, `SD`, `RD` and in paragraphs.
  - Refused, as the pages do not tell the result (`UDI031`): an entry of another level, with `REDEFINES`, without a name or
    with more than its name, one of the Screen Section, and a copybook which does not begin with such an entry. A report
    group is not done yet.
  - Each message and what to write: [COPY of the standard of 1968](../../using/copybooks.md#copy-of-the-standard-of-1968-oldcopy).
- `COPYEXT` gives the extensions which `COPY` tries in turn for a name without one, and only these, `""` for none (HRCDRHCDIR27 of Visual COBOL 11.0); a name with an extension is that of its file.
  - Its default is `"cbl,CPY"` on Windows and `",cbl,cpy"` on UNIX, so it is taken from `platform` of the rules (see semantic-rules.md); without that, a copybook is refused where the two would take other files, as with `BARE` and `BARE.cpy` in one folder.
  - Each dialect of `DIALECT` sets it: `"cbl,CPY,"` for `MF` (HRCDRHCDIRB7), `"CPY,CBL"` for those of IBM.
  - The folders are those of before: that of the main program, also for a copybook which a copybook copies, not that of the copybook which copies it, then those of copybooks (HHBUCHCOMP0D; 6.6.1 "Search order" of the Compiler chapter of Server Express 4.0 SP2, cycomp). Whether the next extension or the next folder comes first, neither page tells, so a copybook is refused where the two orders take other files.
  - `EXEC SQL INCLUDE` of OpenESQL looks as `COPY` does, as it "is the same as the COBOL COPY" (HRDBRHESQL0J).
  - Other dialects take the very name first, then any extension of copybooks.
- `SAA` of Micro Focus (HRCDRHCDIR97) reserves the words which the table of reserved words gives to its level
  (HRLHLHARES01U005), such as `FORMAT` and `TRANSACTION`; without a level it is `SAA"2"`. What else it sets,
  `DBSPACE` and `DBCS"2"`, only counts for DBCS items, which are refused.
- `NORM` sets `COMP-6"2"`,
  `SEQUENTIAL"RECORD"`, `TRUNC"ANSI"`, `NOOLDINDEX`, `OPTIONAL-FILE`, `NORETRYLOCK` and `ALIGN"8 OPT"` (HRCDRHCDIR5R),
  but not within the page of a dialect, which gives what is set in the end: that of `ANS85` has `NOOPTIONAL-FILE`
  before `NORM`.
- `NOANS85` and `ANS85"SYNTAX"`
  are refused, as they give the file statuses of ANSI'74 (HRCDRHCDIR18; fhmisc of Server Express 2.0), which the
  manuals give for few of the conditions with other statuses in ANSI'85: 9/013 for a missing file (fhmisc), and 00
  for 04, 05 and 07 (emfsta of Server Express 2.0), but not those for 14 and 35 to 49. So is `DIALECT"ISO2002"`,
  which sets `NOANS85`.
  - `NOANS85` changes three things more which no page describes: the
    `ALPHABETIC` test does not take lower case, `PERFORM` sets its control variables in the order of ANSI'74, and a
    move to a group of variable length does not take its largest length (HRCDRHCDIR18; cyadir of Object COBOL 4.1 and
    Server Express 1.0 to 4.0 SP2 the same).
  - The directive `ISO2002`, which `DIALECT"BS2000"` sets, is refused as well:
    its page (HRCDRHCDIR3V of Visual COBOL 8.0 and 11.0; cyadir of Server Express 4.0 SP2 has only its name) names the
    values which ISO2002 adds to the file statuses and the behaviour of `RETURNING` of `PROCEDURE DIVISION` and `CALL`
    without describing them, and the Language Reference only marks the syntax of ISO2002.
  - Checked again, with nothing more found: search record in
    [evidence.md](../../evidence/micro-focus.md#mf-noans85-iso2002).
- `RM` of Micro Focus (HRCDRHCDIR5R) sets `COMP-6"1"`, `DISPLAY"CRT"`, `SEQUENTIAL"LINE"`, `NOTRUNC`, `OLDINDEX`,
  `NOOPTIONAL-FILE`, `RETRYLOCK` and `ALIGN"2 FIXED"`, and signed numeric items have their sign trailing and
  separate.
  - `RM"ANSI"` sets the same, but `SEQUENTIAL"RECORD"` and not `DISPLAY"CRT"`, and the sign is trailing and
    not separate. `NORM` gives back the sign there was before.
  - `SEQUENTIAL"LINE"` makes files whose organization is
    sequential, told or not, line sequential (HRCDRHCDIR5X). `ORGANIZATION RECORD SEQUENTIAL` stays record sequential, as the
    directive counts "without the qualifier LINE or RECORD" (fhdfed of Net Express 3.0); so it does with `SEQUENTIAL"ADVANCING"`.
  - `ORGANIZATION BINARY SEQUENTIAL` is line sequential with `RM"ANSI"` (HRLHLHDRMF01U904) and record sequential with `RM`
    and `SEQUENTIAL"LINE"` (compatibility-guide-102 of COBOL for UNIX 5.0). With `SEQUENTIAL"ADVANCING"` it is the point `UFI054`.
  - With `OLDINDEX` an index and a `USAGE INDEX` item have
    2 bytes, a binary subscript without a sign up to 65535, and an index of a longer table is refused (HRCDRHCDIR4P).
  - `RETRYLOCK` has a `READ` wait for a locked record, see
    [Locks for records of Micro Focus](execution.md#locks-for-records-of-micro-focus).
  - `RM` takes `LOCK MODE IS AUTOMATIC` for each file without a syntax for locks. It counts where two files have one path open, see
    [LOCK MODE and SHARING of Micro Focus](execution.md#lock-mode-and-sharing-of-micro-focus).
  - The chapter on RM/COBOL (lhdrmf01 of Net
    Express 5.0, HRLHLHDRMF01 of Visual COBOL 11.0) tells more of `RM`: `MOVE` of characters to a numeric item of
    `USAGE DISPLAY` puts them there justified right, with spaces on the left (HRLHLHDRMF01U917, BKCGCGRMCIS002F002 of
    Visual COBOL 8.0); to other numeric items it is refused, as the pages show only `DISPLAY`.
  - With `RM`, not
    `RM"ANSI"`, `EXIT PROGRAM` closes the files which the program has open when it goes back to the one which called
    it (HRLHLHDRMF01U912); in a program with `EXTERNAL` files it is refused, as the page does not tell whether it
    closes them.
  - Subscripts are not checked (HRLHLHDRMF01U913), which changes nothing, as here subscripts out of range
    end the program in any case, and nonnumeric literals in the data division can have 2047 characters, which are
    taken without `RM` too.
  - `FILE STATUS` with both keeps the statuses there are from 2.3 on, and is refused
    up to 2.2 Update 2: Net Express 5.0 and Enterprise Developer 2.1 to 2.2 Update 2 map the statuses onto those of RM/COBOL with `RM`
    (lhdrmf01, HRLHLHDRMF01U923 of 2.1 and 2.2 Update 2), but the table of them (fhscod of Server Express 1.0 and 2.0) is for
    `CONVERTSTATUS` with `rmstat`, which needs `NOANS85` (fhcnfg). From 2.3 to 11.0 the same page gives them with
    `FILETYPE"21"`, which `DIALECT"RM"` sets, and with another dialect only through `COBFSTATCONV` or `CONVERTSTATUS`
    (HRLHLHDRMF01U923, BKCGCGRMSCS003), so `RM` alone does not change them; a missing file gives 35. With `FILETYPE"21"`
    the statuses of every file are those of RM/COBOL ([rm-files.md](../../using/rm-files.md)).
  - `RM"BEEP"` is refused, as its page does not tell whether it sets
    `RM"ANSI"` as well.
  - A program with `DIALECT"RM"` is not run. Before Enterprise Developer and Visual COBOL 2.3 Update 1, and so in
    Server Express and Net Express, it is no value of `DIALECT`: the list of 2.1 to 2.3 has no RM (HRCDRHCDIR2P), and
    its page came with 2.3 Update 1 (GUID-FFB75D4D).
    - In 2.3 Update 1 `COMP"UNPACKED"` of its list is refused: its page of `COMP` has no parameter (HRCDRHCDIR1Z).
    - From 2.3 Update 2 on its list is taken, `FILETYPE"21"` included (HRCDRHCDIR37). The program is then refused
      before it runs, as what else the dialect changes is not all done here (sjz1742952238557): about 45 behaviours,
      such as the comparison of a literal of digits with an unsigned number of `USAGE DISPLAY`, `ACCEPT` and `DISPLAY`
      of RM/COBOL and its screen statements.
  - Its list has 26 directives with `ALIGN"4"` and without `NOFASTINIT` in 2.3 Update 1 and 2 (GUID-FFB75D4D), and 27
    with `ALIGN"4 FIXED"` and `NOFASTINIT` from 3.0 to 12.0 (GUID-FFB75D4D, byc1742952256386). The `RM"ANSI"` of the
    list sets only itself, without the directives which `RM"ANSI"` given directly sets (HRCDRHCDIR5R).
  - Of what its page names beyond the list, the storage is done (next item), and items of any type after
    `GIVING` and `RETURNING` of `CALL`, by the call convention 1024 of the list
    ([execution.md](execution.md#the-call-convention-1024)). `LOCK MODE IS AUTOMATIC` for all files, which it sets
    too, is done as for `RM`, where two files have one path open.
  - More of what needs `DIALECT"RM"` (sjz1742952238557) is done; the dialect still does not run, as the rest is not:
    - the device types `SORT-WORK`, `CARD-PUNCH`, `CARD-READER`, `CASSETTE` and `DISC` of RM/COBOL, and a device type of
      `PRINTER` with one character more (`PRINTER1`, `PRINTERA`, `PRINTER?`), taken as `PRINTER`. Before the name of a file
      the word is ignored, as `PRINTER` is; without a name the file has the name of its `SELECT` (RM/COBOL Language
      Reference 12, p. 79; `PRINTER?` is of the default `DEFINE-DEVICE` table of its User's Guide, p. 342);
    - key names of `RECORD KEY`, `ALTERNATE RECORD KEY`, `READ ... KEY` and `START ... KEY` of indexed files are implicitly
      qualified by the file-name when it is not their last qualifier; a name in the subscript of a key and the `RELATIVE KEY`
      of `START` are not (rdi1742952335634, sxw1742952255288, xha1742952401834; RM/COBOL Language Reference 12, pp. 86,
      380, 416); the same holds for `DIALECT"ACU"` and for RM/COBOL itself;
    - a data-name of `CRT STATUS`, `CURSOR`, `RELATIVE KEY`, `FILE STATUS`, `PADDING CHARACTER`, `LINAGE`,
      `RECORD ... DEPENDING ON`, `OCCURS ... DEPENDING ON` and `VALUE OF LABEL`, which is not qualified and not defined in
      the Data Division, is assumed in the Working-Storage Section as the RM/COBOL Language Reference (12, pp. 69, 70, 78,
      79, 81, 83, 88, 105, 107, 120) gives it, with the warning `NAM002`; `ASSIGN` keeps the item of Micro Focus
      (`PIC X(255)`), and RM/COBOL assumes `PIC X(256)` for its `ASSIGN` data-name too (pp. 79, 88);
    - a procedure-name may be the same as a data-name (HRLHLHDRMF01U920); a group without subordinate items has length zero
      and gives the warning `DAT011` (COBCH0217, COBCH0256; sjz1742952238557), and is an error without the dialect and in
      RM/COBOL, which has no page for it (p. 105 speaks only of records);
    - `STOP RUN` with an integer data item or integer literal sets `RETURN-CODE` from it (HRLHLHDRMF01U922; RM/COBOL
      Language Reference 12, p. 424); `MOVE` of characters to a numeric item of `USAGE DISPLAY` puts them there justified
      right (HRLHLHDRMF01U917); an index data item has 4 bytes (HRLHLHDRMF01U914), against 2 with `RM`; subscripts out of
      range end the program in any case (HRLHLHDRMF01U913).
    - The implicit qualification of keys, the assumed data-names (also `PIC X(256)` for `ASSIGN`), the device types
      `SORT-WORK`, `CARD-PUNCH`, `CARD-READER`, `CASSETTE`, `DISC`, `PRINTER` and `PRINTER-1` (no `PRINTER` with another
      character; the file access name `"PRINTER?"` is mapped by the default `DEFINE-DEVICE` table, User's Guide p. 342), a
      qualified data-name of `ASSIGN` (p. 80) and `STOP RUN` with an integer of `USAGE DISPLAY` (p. 424) are also done for
      RM/COBOL itself (`--dialect RM`), without the warnings.
    - Each of these is a rule, which a rule file can set: `names.assign-devices`, `names.implicit-items`,
      `names.keys-qualified-by-file`, `storage.empty-groups`, `storage.binary.group-bytes` and `types.stop-run-number`.
      `DIALECT"RM"` sets the first five and `DIALECT"ACU"` the third; another `DIALECT` after it sets them back.
      Tests: `what_rm_has_of_its_own_sjz1742952238557_rdi1742952335634` and `micro_focus_dialect_rm_by_version`
      (options.rs), both of cobaltite-rules.
    - An item without a clause of its own in a group with `USAGE INDEX`, `POINTER` or `COMP-1` (two bytes with
      `COMP1"BINARY"`) has the usage of the group (RM/COBOL Language Reference 12, pp. 141, 145) and is no empty group; nor is an item of level 77, which
      stays an error without a `PICTURE`. Tests:
      `dialect_rm_items_with_the_usage_of_their_group_are_no_empty_groups_sjz1742952238557_lrm_p141_p145`,
      `dialect_rm_level_77_is_no_empty_group_sjz1742952238557`,
      `comp_1_of_a_group_is_that_of_its_items_lrm_p141_p142` (cobaltite-semantics).
    - Tests: `dialect_rm_device_types_sjz1742952238557`,
      `dialect_rm_assign_device_words_are_no_data_names_sjz1742952238557`,
      `dialect_rm_keys_qualified_by_file_rdi1742952335634_sxw1742952255288_xha1742952401834`,
      `key_qualification_indexed_only_and_no_subscripts_rdi1742952335634_sxw1742952255288_xha1742952401834`,
      `dialect_rm_implicit_data_names_sjz1742952238557`, `rm_language_implicit_data_names_lrm_p120`,
      `dialect_rm_empty_group_sjz1742952238557`, `procedure_name_same_as_data_name_hrlhlhdrmf01u920` (cobaltite-semantics),
      `stop_run_with_an_integer_hrlhlhdrmf01u922` (micro_focus and rm_cobol),
      `assigned_devices_and_implicit_assign_name_lrm_p79_p80`, `subscripts_out_of_range_hrlhlhdrmf01u913`,
      `implicit_data_name_occurs_depending_on_lrm_p120`, `stop_run_integer_and_printer_device_hrlhlhdrmf01u922_lrm_p79`
      (cobaltite-java).
  - Its `IBMCOMP` sets "only the subset of flags that cause word-storage mode for binary items in the same manner as
    RM/COBOL" (GUID-FFB75D4D, byc1742952256386), done as the storage of RM/COBOL. As a program with the dialect does
    not run, the tests take this storage from a rule file, which a test compares with what the list sets.
    - Binary items take 2 bytes for 1 to 4 digits, 4 for 5 to 9, 8 for 10 to 18 and 16 for 19 to 30 (Language Reference
      12, p. 143). `BINARY (n)` keeps its n bytes, 1 to 16, which `IBMCOMP` by itself raises (sjz1742952238557).
    - The n of a group is for the items in it without a `USAGE` clause (HRLHLHDRMF01U909), also with `IBMCOMP` behind the
      dialect, and not for each binary item, as without the dialect (HRLHLHPDF40Q). Test
      `dialect_rm_and_the_number_of_a_group_hrlhlhdrmf01u909`.
    - An item of any usage with `SYNCHRONIZED` begins on an even byte. One of an odd length has a FILLER byte after it, or
      before it with `RIGHT`; `INDEX` is so without the clause (sjz1742952238557; pp. 139-140, 145). A redefinition of
      an item with `RIGHT` begins at that byte (p. 139); Java refuses such a redefinition.
    - Refused: the clause on a group (p. 139); where the byte goes in four layouts which no page tells
      ([UDT050](../../unspecified-behaviour.md#registered-points)); an item of an odd length with both `SYNCHRONIZED` and
      `OCCURS`, and a redefinition of a record of an odd length with `RIGHT`, which the pages tell and Cobaltite does not
      do (`check` calls these two uncertain, not a problem).
    - `IBMCOMP` or `NOIBMCOMP` given after the dialect sets its own storage; `MFSYNC` after it leaves items with `SYNC`
      uncertain, as no page tells how the two go together.
    - Tests: `micro_focus_dialect_rm_binary_sizes_sjz1742952238557`, `micro_focus_dialect_rm_sync_on_even_bytes_sjz1742952238557`,
      `dialect_rm_storage_sjz1742952238557` (run and Java), `dialect_rm_sync_filler_is_the_point_udt050_sjz1742952238557`,
      `dialect_rm_sync_refused_sjz1742952238557`, `layout_of_dialect_rm_sjz1742952238557` (graph), and
      `dialect-rm-storage-mf` in `tests/compile` (native).
  - Tests: `micro_focus_dialect_rm_by_version` (options.rs), `dialect_rm_by_version_guid_ffb75d4d_sjz1742952238557`
    (cobaltite-interp) and `dialect_rm_refused_guid_ffb75d4d_sjz1742952238557` (cobaltite-java, which refuses it before
    translating).
  - `FILETYPE"21"` (HRCDRHCDIR37) is taken from 2.2 Update 2 on ([execution.md](execution.md#the-file-handler-configuration-of-micro-focus)).
    Tests: `filetype_sets_idxformat_hrcdrhcdir37_nip1742952235334` (options.rs),
    `filetype_21_leaves_other_than_indexed_files_guid_8f9acee9_guid_d5474b13`,
    `filetype_21_for_the_open_of_an_indexed_file_nip1742952235334_hrcdrhcdir37`,
    `file_status_with_filetype_21_bkcgcgrmscs003_uxs1742952241456` and `filetype_in_a_program_hrcdrhcdir37`
    (cobaltite-interp), `filetype_21_guid_8f9acee9_nip1742952235334_bkcgcgrmscs003` (cobaltite-java), and
    `filetype_21_when_compiling_as_run_does_nip1742952235334_bkcgcgrmscs003`, `filetype-21-mf` and
    `filetype-0-extfh-mf` (compile tests of cobaltite-cli).
- The rest of the alphabetical list of the directives of Visual COBOL 11.0 (HRCDRHCDIR0W), 111 which were refused
  without a reason, each from its page (the test `micro_focus_rest_of_the_list` in options.rs pins each,
  and their defaults are taken):
  - Done: with `OLDNEXTSENTENCE` (HRCDRHCDIR4Q) `NEXT SENTENCE` does what `CONTINUE` does, from
    the `$SET` on which sets it; with `ALPHASTART"0"`
    (HRCDRHCDIR15) the numbers in an `ALPHABET` clause count the characters from 0, so that 66 is `B` (any number
    up to 255, see [options.md](options.md)); with
    `OLDBLANKLINE` (HRCDRHCDIR4O) `BLANK LINE` of the screen section clears what is right of the item, as `ERASE EOL`.
  - Taken without effect: the directives which their pages give for .NET or JVM COBOL only (`ILGEN` and the other
    `IL` ones, `JVMGEN`, `JVMCLASSPATH`, `JVMDECIMAL`, `JVMTARGET`, `MANAGED-FNC-PARAM-BY`) with `NO`; without it they
    are refused, as programs here are not compiled to such code. `FASTLINK`, `FIXOPT`, `INTLEVEL` (but for the number of digits, above), `LOCALCOUNT`,
    and `JAVA-CALLABLE`, which are for the object code, the intermediate code or a class for Java to
    call the program. `SHARE-OUTDD`, with which several threads can write to the file
    of `OUTDD` (HRCDRHCDIR82): a program has one thread here, and another run which writes to the file at the same time gets the status 9/065 with it
    as without it. Those which only count for what is refused in any case:
    `NLS-CURRENCY-LENGTH` (`NLS`), `OLDSTRMIX` (national items) and `DATA` (`AMODE`). With `PROGID-INT-NAME`
    (HRCDRHCDIR9H) the program has no file name of its own, so a `CALL` or `CANCEL` by the name of its source file finds nothing
    ([program names](../../using/program-names.md#a-program-called-by-the-name-of-its-file)).
  - Refused, each with why: `WB`, `WB2`, `WB3` and `LNKALIGN`, which their pages do not allow in the source; `USE`,
    which reads directives from a file; `CALLSORT` other than `"EXTSM"`; `DATACOMPRESS` and `KEYCOMPRESS` other than `"0"`,
    `IDXFORMAT` without a value and `"2"` (the others but `"0"`, `"8"` and `"21"` where an indexed file is opened, see
    [execution.md](execution.md#the-file-handler-configuration-of-micro-focus)), `IXNLSKEY`, `IXNUMKEY`, `LOCKTYPE"1"` and `"2"`, and `FCDREG`, as files are not kept in
    those forms or with those blocks here; `ACTUAL-PARAMS`, `NCHAR"1"` and `JAPANESE"1"`,
    for source which is not read so here (`LIBRARIAN`, `PANVALET` and `DIRECTIVES-IN-COMMENTS` are taken, see above); `SYMBSTART` without a number or above 255
    (the other numbers are accepted); `CURRENT-DATE` with years of four digits, which only Server Express 2.0 to 5.1 has;
    `CALL-RECOVERY` and `DATA-CONTEXT`, for CICS; and those whose pages do not tell enough or whose behaviour is not
    done here: `CMPR2`, `DEFAULTCALLS` other than `"0"` and `"1024"`, `FASTCALL`, `INITCALL`, `INITIAL"2"`,
    `LINKALIAS` other than `"ALL"`, `LITVAL-SIZE` above `"4"` or with addresses of 8 bytes, `NLS`, `NUMPROC`,
    `OLDREADINTO`, `PROTECT-LINKAGE` and `SIGN-FIXUP` (`RWHARDPAGE` is accepted).
- `HOSTARITHMETIC` is accepted anywhere, `NATIVE-FLOATING-POINT` before the first program.
  - `HOSTARITHMETIC` (HRCDRHCDIR8C of Visual COBOL 8.0 and 11.0; cyadir of Server Express 4.0 SP2, the same text) sets the rule `run.size-error-decimal = "host-arithmetic"`. Without `ON SIZE ERROR` a result too large for a `DISPLAY` or `COMP-3` target loses its high-order digits; with it the target is unchanged.
  - The cases which its page leaves out (a source in floating point, `**` or a function, more than 31 digits) and numeric-edited targets stay undefined, as without it: the program ends at such a size error ([semantic-rules.md](../../execution/semantic-rules.md#micro-focus)). `COMP-6` items, with `ADDRSV"COMP-6"`, are as `COMP-3`.
  - Its page lets a `$SET` anywhere count for the whole program: here it counts for the whole source, the last one counting.
  - `NATIVE-FLOATING-POINT` (HRCDRHCDIRBD) makes `COMP-1` and `COMP-2` IEEE whatever `MAINFRAME_FLOATING_POINT` or the tuner `mainframe_floating_point` says (HCOMCMFLTPS002, HCOMCMFLTPS007). IEEE is the only format here, so what it changes is that a run whose programs all have it starts when those ask for the hexadecimal format (see the run-time configuration below).
  - Its "$SET: Initial" keeps it before the first program; a later `$SET` is refused.
  - Its default is `NONATIVE-FLOATING-POINT`, although the Japanese cyadir of Server Express 4.0 SP2, 5.0 and 5.1 says `NATIVE-FLOATING-POINT`: the English original of 5.1 WrapPack 2 and every other page say `NONATIVE` ([evidence.md](../../evidence/micro-focus.md#native-floating-point-default)).
- The 72 directives which only the books up to level 12 have (cyadir of Object COBOL 4.1 and Server Express 1.0 to
  4.0 SP2; see `directives/MF.toml` of cobaltite-rules), each from its entry there (the test
  `micro_focus_directives_up_to_level_12` in options.rs pins each). From level 13 on they are refused where the
  lists of that level do not have them: at 16 to 19 by the lists of the directives of their products, which have
  `EDITOR`, `ENSUITE`, `HOSTSIGNS`, `KEEPINT` and `TRUNCALLNAME` up to 18 and `FAULTFIND`, `FLAGCD` and `GNTANLZ`
  at 16 (taken there as up to 12), at 13 to 15 where 16 does not have them, at 20 to 23 by the contents of
  their products, and at the last level as none of the 430 pages of the directives of Visual COBOL 11.0
  (HRCDRHCDIR01) has them; `COMS85` is taken up to 4.0 (see [communication.md](../../execution/communication.md)). Up to level 12:
  - Done: with `EXTINDEX` (0107 of Object COBOL 4.1) the index names of the tables of an `EXTERNAL` record are
    `EXTERNAL` as well, the same in all programs which have them (Java refuses them, as an index there is a field of
    its program); `TRUNCALLNAME` (0172a of Server Express 4.0 SP2) cuts the names which `CALL` calls, as
    `TRUNCCALLNAME` does later. `FLAGCD` is described above.
  - Taken without effect: those for the listing, for files to build and debug with, and for the code generated for
    16-bit machines (`64KPARA`, `64KSECT`, `ASMLIST`, `ASSUME`, `BROWSE`, `CHECKSTACK`, `CHIP`, `DATALIT`, `DEFFILE`,
    `DEFFILETYPE`, `DLL`, `FAULTFIND`, `FIXING`, `FLAG-CHIP`, `GNTANLZ`, `GNTLEVEL`, `INCLUDE-FILLER`, `KEEP-INT`,
    `LINKLIB`, `MASM`, `MFSCCS`, `MODEL`, `OPTSIZE`, `OPTSPEED`, `PARAS`, `PROTMODE`, `PUBLICENTRY`,
    `REALOVL`, `REGPARM`, `SEGCROSS`, `SEGSIZE`, `SHOWSHUFFLE`, `SMALLDD`, `SOURCE-EXT`, `TABLESEGCROSS`, `TARGET`,
    `TRICKLECHECK`, and `SIGNCOMPARE`, as intermediate code compares as with it); `NESTCALL`, `NESTLOCALSTORAGE`,
    `MF-OO` (whose reserved words the grammar of the level has) and `LINKCOUNT` (0154 of Object COBOL 4.1, the most
    items of the Linkage Section and `EXTERNAL` ones), which allow what is allowed here anyway; and the defaults of
    those which follow. The 18 `$SET` lines of the class-library sources of Personal COBOL for Windows 1.1 (`MFOO`,
    `LINKCOUNT(n)`, `NOSMALLDD`, `LOCALCOUNT(n)`) are so taken with `--dialect MF:OC-4.1` or any level up to 12, while
    the last level refuses all but `LOCALCOUNT` (test `personal_cobol_class_library_directives`).
  - Taken only from outside the source: `ANALYZE`, `EANIM`, `EDITOR`, `GANIM`, `LOGICOPT`, `RNIM`, `STRUCT` and
    `XNIM`, which are for tools and which their entries do not allow in `$SET` (refused there).
  - Refused, each with why: `CICS-CPY`, `CICSOPT` and `CICSOPTIMIZE`, which change how the BLL cells of CICS are
    handled; `BADSIGNS` and `HOSTSIGNS`, as they do not tell
    what a sign which is not valid gives; `CALLADIS`, `CALLMAP` and `CALLMCS`, as they do not tell how the program
    which they name is called; `CONVERTPTR` and `RDEFPTR`, which tie an item which redefines a `POINTER` to the bytes
    of the address in the machine; `ENSUITE` and `OLDFILEIO`, for internal use only; `EXPANDDATA`, with which
    `IS INITIAL` and `CANCEL` do not set the first values again, and `OBJLITE`, which does not tell when `CANCEL` does
    not; `ISO2000`, which does not tell which behaviours it changes (Server Express 2.2 SP1); `OLDSTRSUB`, which does
    not tell after which of the moves of the statement each subscript is evaluated; `SYSIN`, which does not tell what `ACCEPT` does at
    the end of the file nor what becomes of a line which no `DISPLAY` ended (`UDI026`; [`INDD`](#accept-from-the-file-of-indd) and
    [`OUTDD`](#display-to-the-file-of-outdd) run up to these two); and
    `EARLY-RELEASE`, which does not tell which syntax it adds.
- `ZEROLENGTHFALSE` of Micro Focus (HRCDRHCDIR7G): all comparisons between two groups of length 0, and between an
  item of length 0 and a figurative constant, are false, whatever the relation. A class condition of a
  group which has the length 0 is refused with it and without it
  ([UDT060](../../unspecified-behaviour.md#registered-points)).
- `ADV` of Micro Focus "has no effect unless FILETYPE"11" is set" (HRCDRHCDIR7J of Visual COBOL 8.0 and 11.0; cyadir of
  Object COBOL 4.1 and Server Express 1.0 and 2.0), and `FILETYPE"11"` is refused, so it is taken without effect.
- `AREACHECK` of Micro Focus (HRCDRHCDIR8F; cyadir of Server Express 2.0): a word of the procedure division which starts a
  line in area A is taken for the name of a paragraph or section, whatever is before it. Any other word there is refused,
  and so is such a name after a sentence without its period, for which the page only tells that the message is less
  severe. Without it sentences can start in area A as well.
- `HOST-NUMMOVE` and `HOST-NUMCOMPARE` of Micro Focus (HRCDRHCDIR8U, 8T): a `MOVE` from a numeric item of
  `USAGE DISPLAY`, also by `INTO` of `READ` and `RETURN`, by `FROM` of `WRITE`, `REWRITE` and `RELEASE` and by `CHAIN USING`, and a
  comparison with one, stop the program when its characters are not a valid number. The pages
  only tell that they are like the mainframe for "a subset" of such moves and comparisons, not "100%", and in the same
  words both that they avoid run-time error 163 and that they give it where the mainframe has S0C7. Valid numbers are
  moved and compared as without them. An item in an arithmetic expression of the comparison counts too, one in the
  arguments of a function does not. Java does as `run`: valid numbers are moved and compared as without them, and other
  characters stop the program with the same message. Their values (cyadir of Object COBOL 4.1 and Server Express 1.0 to
  2.2 SP1; from Server Express 4.0 SP2 on the pages have none):
  - `"2"` is taken as the form without a value: cyadir tells of it what the later pages tell of that form.
  - `"1"` is taken in the same way. It differs from `"2"` only where the characters are not a valid number, and there the program stops with either.
  - `HOST-NUMMOVE"1"`: there is no error 163 for such characters, and the result is not that of the mainframe; no book tells what it is. Without a value `HOST-NUMMOVE` is `"1"` in Server Express 2.0, 2.0.11 SP1 and 2.2 SP1.
  - `HOST-NUMCOMPARE"1"`: the item is compared as if it was redefined as alphanumeric. Both values are for integer items of `USAGE DISPLAY` compared with alphanumeric literals or figurative constants (with `ZWB` only unsigned items), and "only affects comparisons where the numeric data item contains nonnumeric data at the time of the comparison".
- `PERFORM-TYPE` of Micro Focus (HRCDRHCDIR53; cyadir of Object COBOL 4.1 and Server Express 1.0 and 2.0): with `"OSVS"`,
  `"VSC2"`, `"COBOL370"`, `"ENTCOBOL"` and `"OS390"`, and with `"RM"`, the end of a procedure comes back from any
  `PERFORM` which ends there and has not come back, the last one first: each such end has a bucket which a `PERFORM`
  fills and the end takes and clears (HRCDRHCDIR6T). So a `GO TO` out of an inner `PERFORM` to the end of an outer one
  comes back from the outer one, where `"MF"`, the default, goes on. The program stops where the manuals do not tell
  what happens: with more `PERFORM`s which end at the same place than two, one for `"RM"`; and when a `PERFORM` is executed
  again before it came back, as after a `GO TO` out of its range and back. The ends of a section and of its last paragraph
  are separate places from Server Express 4.0 SP2 on, so that each has its own bucket. Before (up to level 11, Net Express 4.0
  and Server Express 4.0 SP1) they are the same place but for `"RM"`: the last `PERFORM` of either comes back at the end of the
  paragraph ([evidence](../../evidence/micro-focus.md#mf-perform-type-section-ends)). `PERFORM-TYPE"MVS"`, which only the page of `DIALECT"MVS"` names (HRCDRHCDIRB8; the pages of `PERFORM-TYPE` of Visual COBOL 11.0, Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1 do not have it), is refused. Java
  has them too, but not in a program with `DECLARATIVES`, `ENTRY` or parameterized sections, and it stops where a `PERFORM` comes back after the one it was executed in.
- `ODOSLIDE` of Micro Focus with boolean data items in the same record as a variable-length table is refused before the run:
  - a boolean data item after such a table (GUID-653C3E8B of 2.1 to 11.0; HRCDRHCDIR4N from 5.0 on);
  - any data item after such a table which holds boolean data items (GUID-653C3E8B);
  - such a table after a boolean data item, from 5.0 on (HRCDRHCDIR4N, whose page up to 4.0 has no such note).
  - No page of a version before 2.1 speaks of boolean data items with `ODOSLIDE`. The first two rules are taken to hold there too.
- `STICKY-PERFORM` of Micro Focus (HRCDRHCDIR6T): with `PERFORM-TYPE"OSVS"` or one like it, or `"RM"`, `EXIT PROGRAM`
  and `GOBACK` do not clear the buckets, so that what a program had not come back to is there in its next call; `CANCEL`
  clears them. With `PERFORM-TYPE"MF"` it has no effect.
- `STICKY-LINKAGE` of Micro Focus (HRCDRHCDIR6S): without it each call unlinks the records of the linkage section which
  are not parameters, so that what `SET ADDRESS` gave them is gone in the next call. `STICKY-LINKAGE"1"` unlinks only the
  parameters of the entry point which is called, and the others keep their address: a call of an `ENTRY` without `USING`
  leaves the parameters of the header linked, unless the call before passed them `BY CONTENT`, which `run` refuses at the
  `CALL`, and compiled programs and Java before the run, where a copy can reach that program. `ENTRY` with `USING` links the parameters which it names ([ENTRY](../../execution/mfunit.md#entry)). `STICKY-LINKAGE"2"`, with which a call does not unlink the parameters which it does
  not pass either, keeps all links but in the initial state (see "Run-time directives, second batch").
- `BYTE-MODE-MOVE` of Micro Focus (HRCDRHCDIR8G): a `MOVE` from an alphanumeric item or group to one which starts
  within it, after its start, moves one byte after the other, so that what was moved is moved again:
  `MOVE X(1:5) TO X(2:5)` makes all of `X` its first character. Without it, the default, several bytes are moved at
  once, how many depends on the system, so such a `MOVE` stops the program; so does one to a justified item, and one to
  more items after such a one, as it is not known whether they get what the source was or what it is then. IBM
  fills an item so where the characters before it are all the same, and other dialects take the source before they move
  it. Java does the same. Other statements whose operands share storage: [overlapping operands](../../using/overlapping-operands.md).
- `NODYNAM` of Micro Focus (HRCDRHCDIR8O): `CANCEL` does nothing, for programs called with a literal or with an item.
- `MAPNAME` of Micro Focus (HRCDRHCDIR8X): the names of the outermost programs and those of `CALL` with a literal are
  cut to 8 characters, a digit at their start is made a letter, `0` `J` and `1` to `9` `A` to `I`, and each hyphen `0`.
  The names of the programs in others are not changed, so a `CALL` whose name it changes and which is the name of such
  a program is refused; so are `CANCEL` and `SET ... TO ENTRY` with a name which it changes, of which the page tells
  nothing, and two outermost programs to which it gives the same name. It changes the names of `ENTRY`, which
  are only in outermost programs, as well. `cobaltite java` refuses it, as the page says that it is supported for
  native COBOL only.
- `HOSTCONTZERO` of Micro Focus (HRCDRHCDIRCT): with `RECORD CONTAINS 0` the length of the records comes from the
  catalog of Enterprise Server, so such a file is refused with it.
- `RDW` of Micro Focus (HRCDRHCDIR95): the 4 bytes before the record area of a file have the length of the record which
  `READ` gave, as a number in the first two of them. Subscript 0 of a table at the start of the record reaches them, as in
  the example of the page. They are there for a sequential file with records of varying length which is not `EXTERNAL`; for
  another file such a subscript is refused. Pointers cannot go up or down with it, as they do not reach these bytes. Not yet in Java.
- `COMP-6` of Micro Focus (HRCDRHCDIR21), a word which `ADDRSV"COMP-6"` or a dialect reserves:

  | Value | An item without `S` | An item with `S` |
  | --- | --- | --- |
  | `"2"`, the default | two digits in each byte, no sign: `PIC 99 VALUE 87` is `x"87"` | as `COMP-3`: `PIC S99 VALUE 87` is `x"087C"` |
  | `"3"`, also by `DIALECT"ACU"` and `"RM"` | the same as with `"2"` | refused, as this form has no sign |
  | `"1"`, binary | as `COMP` (HRLHLHDRMF01U909 of Enterprise Developer 2.1) | as `COMP` |

  With `"1"` an item of up to 10 digits has a byte for two digits, as in RM/COBOL: 1 in `PIC 9(7)` is `x"00000001"`. From 11 digits on `COMP` has a
  byte less, and a null byte is before the item, which its groups have and a redefinition of the item alone has not
  (compatibility-guide-32 of COBOL for UNIX, HP MPE/iX 5.0). So `C REDEFINES B PIC 9(11) COMP-6` has the bytes of `B`, and a group which redefines the
  group of `B` has the null byte too. The byte is zero from the start, also in the records of files and in `EXTERNAL` items. The records of a file are
  over each other (HRLHLHPDF40K), so all of them have it if one does. Refused, as the page does not have them:

  - such an item with `OCCURS` or as the record of a file;
  - such an item which redefines another kind of item, and a group which starts with one and redefines such an item alone;
  - more than 18 digits.

- `NOBOUND` of Micro Focus (HRCDRHCDIR1H), which `NOCHECK` and the dialects of the mainframe set, and `BOUNDOPT` (HRCDRHCDIR1I):
  [what a subscript outside its table does](../../using/table-bounds.md). `BOUND`, `CHECK` and `SSRANGE` set `BOUND`.
- Directives of Micro Focus which their pages allow anywhere count from their `$SET` on, also within a program:

  | Directive | For |
  | --- | --- |
  | `APOST`, `QUOTE` (HRCDRHCDIR19, HRCDRHCDIR5E) | `QUOTE` in the statements and data descriptions after it; a constant of level 78 keeps that of its definition |
  | `FP-ROUNDING` (HRCDRHCDIR8R), `ZEROLENGTHFALSE` (HRCDRHCDIR7G) | the statements after it |
  | `IGNOREEXEC` (GUID-BD48A3B0) | the `EXEC` statements after it |
  | `ASSIGN` (HRCDRHCDIR1D), `FDCLEAR` (HRCDRHCDIR35) | the `SELECT` clauses after it |
  | `FILETYPE` (HRCDRHCDIR37), `IDXFORMAT` (HRCDRHCDIR3N) | the `SELECT` clauses after it. An `OPEN` of an indexed file with another format than its `SELECT` has is refused, and so is `FILE STATUS` where `FILETYPE` changes to or from `"21"` after the `SELECT`: no page tells which of the two counts |
  | `RESTRICT-GOTO` (GUID-52D8FC04), `EXITPROGRAM` (GUID-4C982429), `OLDNEXTSENTENCE` (HRCDRHCDIR4Q), `IOCONV` (HRCDRHCDIR3U), `INTDATE` (HRCDRHCDIR3S), `DECLARE` (GUID-7A717371), `DISPLAY` (GUID-4A9B6F3D) | the statements after it |
  | `BWZSTAR` (HRCDRHCDIR1L) | the `PICTURE`s after it |
  | `QUAL` (HRCDRHCDIR5B), `QUALPROC` (HRCDRHCDIR5C) | the names in the statements and data descriptions after it |
  | `HOST-NUMMOVE` (HRCDRHCDIR8U), `HOST-NUMCOMPARE` (HRCDRHCDIR8T) | the statements after it which move or compare numbers |
  | `DBCSSOSI` (HRCDRHCDIR8M) | the literals after it |
  | `AREACHECK` (HRCDRHCDIR8F) | the paragraph names and sections after it |
  | `OLDBLANKLINE` (HRCDRHCDIR4O) | the statements and screen items after it |
  | `PRESERVECASE` (HRCDRHCDIRC9) | the data names after it, in `XML GENERATE` and `PROPERTY` |
  | `LITVAL-SIZE` (HRCDRHCDIR47), `PROTOTYPE` (HRCDRHCDIR7K), `DEFAULTCALLS` (HRCDRHCDIR2M) | the `CALL`s after it; `DEFAULTCALLS` also for a `PROCEDURE DIVISION` header |
  | `RDW` (HRCDRHCDIR95) | the `FD` entries after it |
  | `KEYCHECK` (HRCDRHCDIR3Z) | the `SELECT` clauses after it. A statement which opens the file with another setting than its `SELECT` has is refused, as no page tells which of the two counts |
  | `RETRYLOCK` (HRCDRHCDIR5P) | the `READ` statements after it. That holds too for a file which an outer program, or another program with the `EXTERNAL` file, describes |
  | `REMAINDER` (HRCDRHCDIR96) | the `DIVIDE` statements after it. In Server Express only before the first line of code (cyadir) |
  | `SWITCH-TYPE` (HRCDRHCDIR6V) | the statements after it. A program whose statements use switches before and after one with another value is refused: not yet |

  `CASE` (HRCDRHCDIR1R), `FLAG` (HRCDRHCDIR39), `FLAGAS` (HRCDRHCDIR3A), `SAA` (HRCDRHCDIR97), `OOCTRL` (HRCDRHCDIR4U) and `P64` (HRCDRHCDIR92) can be anywhere too, but
  within a program they are refused: not yet, as each of them is one for the whole program or the whole source here.

- `EXITPROGRAM"GOBACK"` of Micro Focus (GUID-4C982429): `EXIT PROGRAM` is as `GOBACK`, which in a called program
  is as `EXIT PROGRAM` (HRLHLHPDF908), so that only the main program differs: there it ends the run, with
  `RETURNING` too, instead of going on to the next statement, in `run`, compiled programs and Java. With `RM` a called program closes its files as before.
- `RESTRICT-GOTO` of Micro Focus (GUID-52D8FC04): a `GO TO` to a paragraph or section out of the section it is in is
  an error.
- `INIT-BY-TYPE` of Micro Focus (GUID-FC6FFD2F): the items of the working-storage section without a `VALUE`, not
  `EXTERNAL` and not in a `REDEFINES`, get a value by their type: alphabetic, alphanumeric and edited items spaces,
  numeric edited ones zero with `OSVS` (which `DIALECT"OSVS"` sets), numeric items zero, pointers and object
  references null, and the index names of its tables 1, whatever `DEFAULTBYTE` is. `USAGE INDEX` items without a `VALUE` are refused with it, as
  the page ("index items are initialized to the value 1", the same in Visual COBOL 2.3 and 4.0) does not tell whether
  they are meant.
- `RM-FILE-ERRORS"1"` of Micro Focus (GUID-E8684D0C): a file status whose first digit is greater than 2 ends the
  run even when the file has a `FILE STATUS`, unless a declarative is performed for it; `"2"` does so for an invalid
  key too (status `2x`), unless the statement has an `INVALID KEY` phrase. The end of a file is no error with either.
  Files which are `EXTERNAL` have to agree on it. `NORM-FILE-ERRORS`, the default, takes it back; plain
  `RM-FILE-ERRORS` without a number is refused, as the page does not tell what it does then.
- `SIGNDISCARD` of Micro Focus (GUID-FC4EC52A, the same in Visual COBOL 8.0; nothing more on the web): `MOVE` of a
  signed numeric item of `USAGE DISPLAY` to a group takes the group as an alphanumeric item, so the digits go there
  without the sign, justified left and filled with spaces, and a number with decimals is refused as it is for an
  alphanumeric item. Without it the bytes are moved as they are, with the sign.
- `COMMAND-LINE-LINKAGE` of Micro Focus (GUID-5C6BEF2F; the run-time tunable `command_line_linkage`, HRRTRHRTCF05,
  which the directive overrides): the first program of the run gets the command line as its one parameter, as in
  the example there.
  - The length in two bytes, as `PIC 9(4) COMP`, and then the text, which is the arguments after
    the name of the program with a space between them, as `ACCEPT ... FROM COMMAND-LINE` has it. There are no more
    bytes: the `PIC X(256)` of the example is not said to be filled, so an item past the text is refused, as with
    `parm` of a description of the input.
  - A first program without parameters gets nothing; one with more, or with
    it `BY VALUE`, ends the run with a message, and so do `parm` or `parameters` in the description, and CICS or
    IMS.
  - A program which another calls is as without it, as the directive page says it is only for the top program
    of the run unit.
  - In Java a program with parameters is not run first, so the translation refuses it there.
  - The page shows the parameter only by its example: it does not say whether the name of the program is in the text, nor how the arguments are separated, which are taken from `ACCEPT ... FROM COMMAND-LINE`. The page of `command_line_linkage` (HRRTRHRTCF05, in Japanese for Visual COBOL 3.0 to 11.0 and Enterprise Developer 5.0 to 11.0 in `reference/micro-focus/`) shows the same structure and says only that the text is the arguments which are passed; it answers neither question either.
- The directives of Micro Focus for .NET and JVM code (HRCDRHCDIR01 of Visual COBOL 11.0) are left out, as Cobaltite does not produce such code. All the others have a rule here, or are accepted, refused or without effect by the forms of [directives/MF.toml](../../../crates/cobaltite-rules/directives/MF.toml).
- `DECLARE"1"` of Micro Focus (GUID-7A717371; GUID-E7356F19 for the `DECLARE` statement): the items of `DECLARE`
  are in the LOCAL-STORAGE SECTION and keep what they have from one entry into their section or paragraph to the
  next, so a `PERFORM` does not give them back what they had before it. With `DECLARE"2"`, the default, they are
  allocated anew at each entry, and an item without a value is undefined then. The page says `DECLARE"1"` is not
  supported in a program with parameterized sections, so it is refused there; another value than 1 or 2 is
  refused too.
- `EOF-1A` of Micro Focus (GUID-F58A04C3): a character x"1A" ends the source file, and the rest of it, but for the
  end of that line, is left out; in a copybook the source goes on after the `COPY`. `NOEOF-1A` takes it as a
  character as others. Which is the default goes by the platform, as the page tells: `EOF-1A` on Windows,
  `NOEOF-1A` on UNIX. The platform is that of the rules (`platform = "windows"` or `"unix"`), not the computer the
  source is read on; when it is not known, a program with an x"1A" which would end the source is not executed, as
  then it is not known where the source ends. x"00" x"1A" is a character x"1A" (`NULL-ESCAPE`), also at the end of
  a file ("except when preceded by a null character", 30.2.1.1 of fhfile, Object COBOL 4.1), so the sources of
  Micro Focus are read with their x"1A" at the end; those of the other dialects are read without it, also when it
  is on lines of its own.
- `NULL-ESCAPE` of Micro Focus (GUID-4B78F3D5), the default: a character x"00" stands for the control character
  after it, which is taken as it is, so x"00" x"1A" is a character x"1A" also with `EOF-1A`. The page only tells
  that it escapes characters which cannot be printed, so x"00" before a character which can be printed, before a
  tab or at the end of a line is not supported: a program with it is not executed.
  With `NONULL-ESCAPE` x"00" is a character as others, as for the other dialects. Both directives, and `EOF-1A`,
  can be anywhere, also from outside the source.
- `SEQUENTIAL"ADVANCING"` of Micro Focus (HRCDRHCDIR5X) makes files whose organization is sequential, told or not,
  line advancing files, as `LINE ADVANCING FILE` does (HRLHLHPDF209), which are for a printer. Their format is that
  of printer sequential files in fhorgs of Net Express 3.1: `OPEN` writes a carriage return, and `WRITE` the record
  without its spaces at the end and a carriage return after it, with line feeds, or a form feed for `PAGE`, before
  it for `AFTER` and after it for `BEFORE`; without `ADVANCING` it is `AFTER ADVANCING 1 LINE` (HRLHLHPDF209).
  `OPEN INPUT` and `I-O` are refused, as such files "should not be opened for INPUT or I/O", and so are `GIVING`,
  `LINAGE` and `REPORT` for them, as no page tells what they do together. `ADV` and `NOADV` do nothing (HRCDRHCDIR7J). `SEQUENTIAL"ANSI"` is refused:
  the books of the directives of Object COBOL 4.1, Server Express 1.0 to 4.0 SP2 and Visual COBOL 11.0 call it no
  more than "ANSI-conforming RECORD SEQUENTIAL", and neither the books of file handling here nor the web (searched
  for that phrase and for `SEQUENTIAL"ANSI"`) tell more.
- `PROGID-COMMENT` of Micro Focus (HRCDRHCDIR94) makes `PROGRAM-ID` of its format 1, with a comment entry after the
  program name, in place of format 2, with `AS` and the attributes (HRLHLHPDFX02 of Enterprise Developer 11.0). So
  in strict mode a comment entry is reported without it, the default, and `AS` and the attributes with it; `FLAG`
  reports a comment entry in any case. A header there, as `PROGRAM-ID. P. PROCEDURE DIVISION.`, is a header without it
  and a comment with it. `FILETYPE` other than `"0"` and `"21"` (HRCDRHCDIR37) is refused, as files in
  other formats are not done here; `"21"` is in [execution.md](execution.md#the-file-handler-configuration-of-micro-focus).
- `ASSIGN-PRINTER` of Micro Focus with its empty value (HRCDRHCDIR1E; sej1742953123279 of 12.0) names the file of an
  `ASSIGN TO PRINTER` without a file name after its `SELECT`. `SELECT PRTOUT ASSIGN TO PRINTER` writes to
  `PRTOUT`.
  - Spelling: `ASSIGN-PRINTER()` in every version, `ASSIGN-PRINTER""` from 2.3 Update 1 on; before it `""` is refused.
  - `ASSIGN-PRINTER"filename"` writes to the file it names, which can have a path and an extension, in every version and on every
    platform. The name is taken as it is written, as a literal after `PRINTER` would be, and the filename mapping applies to it. Two
    files without a name are then the same file, as with `LPT1` below.
  - `PRINT-EXT"ext"` (HRCDRHCDIR58) adds `.ext`, as it is written, to the name from the `SELECT` only. `NOPRINT-EXT` is the default.
  - A name in the clause wins (HRLHLHPDF209): a literal, or an item, which the compiler makes where the program does not
    declare it ([execution.md](execution.md)). The directives then do nothing. Of several names the first counts, and the others are only documentation (General Rules of HRLHLHPDF209).
    That holds for a clause without `PRINTER` too, also after `EXTERNAL` and `DYNAMIC`; the other names need not be declared.
  - An item can be qualified, as `N OF G` ("All data-names can be qualified", HRLHLHPDF209), after `PRINTER`, after another device and without one.
  - `DISK`, `DISK FILE`, `KEYBOARD` and `DISPLAY` before a name are ignored (HRLHLHPDF209; lrpdf2 of Object COBOL 4.1), also after
    `EXTERNAL` and `DYNAMIC`, as is `PRINTER` there. The organization is that of the other clauses and of `SEQUENTIAL`.
    - `KEYBOARD` and `DISPLAY` in Object COBOL 4.1 and Server Express 2.0 to 5.1, also as levels 10 and 11: the chapter on devices makes
      the file line sequential (prdevc), against the language reference. This is the point `UFI029`: refused by default, line
      sequential with `unguaranteed`. With `ORGANIZATION LINE SEQUENTIAL` or `SEQUENTIAL"LINE"` both agree, and it runs.
    - Versions with neither page follow the nearest version which has one: those before 3.2 follow 3.2, whose page is that of COBOL for
      UNIX of 1994, and level 15 follows 14. The word is ignored there. Levels 13 and 14 have the page of REUZE Developer 6.0d
      (lhpdf209), which ignores it too. Level 12 alone stands for Net Express 5.1.
    - Refused: `KEYBOARD`, `DISPLAY` and `FILE` for a relative or indexed file and any of them for a sort file, as their formats do not
      have the word (the drawings of HRLHLHPDF209; format 5, of sort files, has no device); a qualified name after `EXTERNAL`, which has a COBOL word (BKFHFHNAMES006).
    - `DISK FROM` an item: the file has the name which is in the item at each `OPEN`, whatever `ASSIGN` says; while the item is all spaces, the name after `SELECT`
      (HRLHLHPDF209). The item has to be declared. Refused before the run: `VALUE OF FILE-ID` besides it (HRLHLHPDF40S), and a sort file.
    - `DISK` without a name takes the name in [`VALUE OF FILE-ID`](../../using/file-id.md) (HRLHLHPDF209); without that clause the file has the name of its `SELECT` in upper case
      (fhname of Object COBOL 4.1). `EXTERNAL DISK` and `DYNAMIC DISK` without a name are the same.
    - `LINE ADVANCING FILE` makes the file a line advancing file, as `SEQUENTIAL"ADVANCING"` does (HRLHLHPDF209).
    - Not yet: `DISK FILE`, `FILE`, `KEYBOARD` and `DISPLAY` without a name, and `MULTIPLE REEL`.
  - The filename mapping (`dd_`, `COBDATA`) applies to the name (BKCGCGRMCIS002F004), with its extension: `PRTOUT` with
    `PRINT-EXT"PRN"` is mapped by `dd_PRTOUT.PRN`, not by `dd_PRTOUT` (HRCDRHCDIR58, BKFHFHNAMEU002).
  - Both directives count from their `$SET` on, also between two `SELECT`s.
  - `ASSIGN TO PRINTER`, with or without a name, makes the file printer sequential (BKFHFHORGSS006, HHFLCHFILE0F), with the
    bytes of `SEQUENTIAL"ADVANCING"` above. Sort, indexed, relative and line sequential files, `LINAGE` and
    `REPORT` are refused with it. `ADV` and `NOADV` do nothing (HRCDRHCDIR7J).
  - The cut of a long name to the limit of the operating system is not done. A name has at most 128 bytes in UTF-8
    (`IDENTIFIERLEN`, GUID-E0DE015B), below the 255 of Linux and Windows. Only in a source in ISO-2022-JP and a version
    without `IDENTIFIERLEN` can it have more, because of the escape sequences: it is then refused.
  - With `NOASSIGN-PRINTER`, the default, a clause without a name depends on the platform of the rules:
    - UNIX: the file `LPT1` in the current directory (15.2.3 of prdevc, Server Express 2.0), mapped by `dd_LPT1` and the
      other steps of the filename mapping (BKCGCGRMCIS002F004). Pages of COBOL 3.2, Object COBOL 4.1, Server Express 2.0
      and 4.0 SP2, Visual COBOL 8.0 and Enterprise Developer 11.0 say so; for the other versions, 12.0 included, it is
      inferred from them. Two files without a name are the same `LPT1`: opened one after the other, `OPEN OUTPUT` of the
      second replaces what the first wrote, and `OPEN EXTEND` adds to it. `dd_LPT1=">lp"` is a pipe to the
      spooler (BKFHFHNAMES012), see [Pipes of Micro Focus](execution.md#pipes-of-micro-focus). `PRINT-EXT` and `COBPRINTER`, which is for `DISPLAY UPON PRINTER`, do nothing.
    - Windows: refused, as the output goes to the device `LST:` (HRCDRHCDIR1E).
    - Not told: refused, with how to tell it.
  - `PRINTER-1` is the second printer (HRLHLHPDF209): without a name the file `LPT2` on UNIX, mapped by `dd_LPT2`
    (15.2.3 of prdevc), and refused on Windows and without a platform; with a name as `PRINTER`. No page tells whether
    `ASSIGN-PRINTER` names its file too, the point `UFI023`, which `unguaranteed` takes as for `PRINTER`. There is no
    `PRINTER-2`: that is an item as any other.
  - Refused: `ASSIGN-PRINTER` without a value or with only blanks between the quotes, `PRINT-EXT` with an empty value, as `PRINT-EXT("")`,
    and with `ASSIGN"EXTERNAL"` a first name after `PRINTER` with `OF` or `IN`, as no page tells what the qualifier does there: the point `UFI026`, which no level accepts.
  - No page tells three things, which are points of the registry: the case of the letters where the `SELECT` has lower-case
    ones (`UFI016`; `unguaranteed` takes them as written), a hyphen with `ASSIGN"EXTERNAL"` (`UFI017`), and a `PRINT-EXT` with
    a period, a separator, a colon or a space, or beyond 255 bytes (`UFI018`). No level accepts the last two.
  - Java and compiled programs do the same. Tests: `crates/cobaltite-interp/tests/mf_assign_printer.rs`, `assign_printer_*` of
    `crates/cobaltite-java/tests/micro_focus.rs`, `tests/compile/assign-printer-mf.cbl`, `assign-printer-case-mf.cbl`, `assign-printer-lpt1-mf.cbl` and
    `assign-printer-file-mf.cbl` of
    `apps/cobaltite-cli`, and for several names without `PRINTER` `assign-several-mf.cbl` there; for the other devices `assign-device-mf.cbl` and
    `assign-console-ufi029-mf.cbl`.
- `DEFAULTBYTE"n"` of Micro Focus (HRCDRHCDIR2L): each byte of the working-storage section without a `VALUE`, also
  in numbers of any `USAGE`, in indexes and in `EXTERNAL` records, each byte of the record area of a file at the start (HRLHLHCPRO01U052), and with `FDCLEAR` each byte of the record area after a `WRITE`, is the
  byte `n`, 0 to 254, as it is, whatever the character set of the data: the page names `DEFAULTBYTE"64"` for a space
  of EBCDIC. `DEFAULTBYTE"32"` is the default, and with `"0"` the data have `LOW-VALUES`. The rule
  `run.data-without-value` takes such a byte as a number.
- `DISPLAY-AT"fore back"` of Micro Focus (GUID-3EEF8A6D): `DISPLAY` and `ACCEPT` with `AT` (or another phrase for
  the place), and neither `FOREGROUND-COLOR` nor `BACKGROUND-COLOR`, take these two colours, 0 to 15. Those which
  tell both keep theirs; those without a place and items of the screen section are not changed. With only one of the
  two it is refused, as the page does not tell whether the other one is taken from the directive then.
  `NODISPLAY-AT`, the default, takes it back.
- `AUTOLOCK`, `WRITELOCK` and `FILESHARE`, which is the two together, `DETECTLOCK` and `RETRYLOCK` of Micro Focus (HRCDRHCDIR1F,
  HRCDRHCDIR7C, HRCDRHCDIR36, HRCDRHCDIR2N, HRCDRHCDIR5P) count where two files of the run unit have one path open: see
  [Two files of Micro Focus open on one path](execution.md#two-files-of-micro-focus-open-on-one-path) and
  [Locks for records of Micro Focus](execution.md#locks-for-records-of-micro-focus). For a file which is open once they change nothing.
- `WRITETHROUGH` or `WRITETHRU` of Micro Focus (HRCDRHCDIR7D; deo1742953124871 of 12.0): each `WRITE`, `REWRITE` and `DELETE` puts its change
  on the disk before it has ended, and has the status itself if it cannot. It counts for the files whose `SELECT` is after it,
  also in a `$SET` between two `SELECT`s. See [writing through](execution.md#writing-through).
- Taken without effect for Micro Focus:
  - `GNTLITLINKSTD` (calling convention 8 in `.gnt` files on 32-bit x86, GUID-941DC9BB, HRCDRHCDIR0H).
  - `FCDALIGN` (how the FCDs of `SYSIN`, `SYSOUT` and `SYSPUNCH` are aligned, GUID-333747C2).
  - `EBC-COL-SEQ"1"` and `SORTTYPE"DFSORT"`, the defaults (GUID-AFB39961, GUID-F509BF2B).
  - `DISPLAY-PICU` (GUID-D7ABC936, 8.0 on), as `PIC U` items, which Micro Focus has from 6.0 on, are refused (see [there](national-dbcs.md#utf-8-items-of-micro-focus)).
  - The defaults `METHODDEFAULT"reference"`, `NOCHECKREFMOD`, `NOMAINFRAME-FLOATING-POINT` and `NOFCDCAT`.

  - `P64` and `NOP64` are taken (see the addresses of Micro Focus above).
- Refused:
  - `EBC-COL-SEQ"2"`, the order of the code set table which `MFCODESET` sets.
  - `SORTTYPE"SYNCSORT"`, as the page tells no more than its name.
  - `METHODDEFAULT"value"` and `MAINFRAME-FLOATING-POINT`, which their pages tell are for JVM COBOL only.
  - `CHECKREFMOD`, with the reason of the page of its product (GUID-874F9C72; test `micro_focus_checkrefmod_reason_by_product_guid_874f9c72` in options.rs):
    - Before 2.2: not there, as the list of the directives of Enterprise Developer 2.1 (HRCDRHCDIR0W) does not have it; `NOCHECKREFMOD` is refused too.
    - 2.2 to 2.3, `MF:LEVEL-16` and `MF:LEVEL-17`: the page of 2.3 has no restriction, but does not tell what a failed check does: the point `UDI008` ([unspecified-behaviour.md](../../unspecified-behaviour.md)), refused at every level of the policy.
    - 2.3 Update 1 to 5.0, `MF:LEVEL-18` to `MF:LEVEL-20`: for managed COBOL only (GUID-874F9C72 of 2.3 Update 1 and 2, HRCDRHCDIR0D of 3.0, 4.0 and 5.0).
    - 6.0 and later, and `MF`: for JVM COBOL only (HRCDRHCDIR0D of 6.0 to 10.0, the page of 11.0).
  - `FCDCAT` (GUID-9803B53C), which uses the catalog of Enterprise Server.
- `PROTOTYPE` (HRCDRHCDIR7K) sets how a `CALL` is checked against its [call prototype](execution.md#call-prototypes-of-micro-focus). A value takes one level, one of `OPTIONAL` and `REQUIRED`, and one severity; what is left out has its default.
- `ZWB` of Micro Focus only narrows the comparisons which `HOST-NUMCOMPARE` applies to, to those of unsigned items
  (cyadir of Server Express 2.0; Visual COBOL 11.0 tells only that it is not for users, HRCDRHCDIR9B), and
  `HOST-NUMCOMPARE` stops the program at any comparison which it can apply to, so `ZWB` is taken without effect.
  `SYSPUNCH"n"` (HRCDRHCDIR7I) is only the length of the records of `SYSPUNCH`, and `DISPLAY UPON SYSPUNCH` is refused,
  so it is taken without effect too.
- <a id="cobfstatconv"></a>`COBFSTATCONV` of Micro Focus (HRCDRHCDIR1W; cyadir of Server Express 2.0 and Object COBOL 4.1) is taken. It
  changes the file statuses only through a module which something names, and that module is not called here. So a run with a
  program compiled with it keeps the statuses there are, or is refused, in run, compiled programs and Java
  ([what to do](../../using/input/README.md#converted-file-statuses)):

  | What names the module | What is done |
  | --- | --- |
  | Nothing | The statuses are as without the directive |
  | The environment variable `COBFSTATCONV` when the run starts, also by `setenv` of the run-time configuration file | Refused before the first statement; an empty value counts as none |
  | The variable in `environment` of the description of the input | Refused before the first statement; `false` and an empty value count as none |
  | The variable, set by a program (fhstat 4.6.1 of Object COBOL 4.1) | Refused at that statement |
  | `CONVERTSTATUS` of the file handler configuration file (HRFLRHEXFH0V, BKFHFHFSTAS007) | Refused before the first statement, also without the directive |

  - `setenv` does not count in Java: the run-time configuration file, which `COBCONFIG` names, is for native COBOL. JVM COBOL has `COBCONFIGJVM` instead (HRRTRHRTCF01), and Java refuses a run where that is set.
  - Java knows only the programs which were translated together. One with the directive which was translated separately is refused when it is called, before its own first statement; what the programs before it did stays.
  - A program compiled with `NOCOBFSTATCONV`, the default, runs whatever the variable is, unless another program of the run has the directive.
  - Tests: `file_status_conversion_hrcdrhcdir1w` in options.rs, `file_status_conversion_hrcdrhcdir1w_bkfhfhfstas007` in cobaltite-interp and
    cobaltite-java, `file_status_conversion_without_main_hrcdrhcdir1w` in cobaltite-java, `converted_statuses_of_the_guide_hrcdrhcdir1w_hrflrhexfh0v` in two_runs.rs,
    and the compile tests `cobfstatconv-mf`, `cobfstatconv-variable-mf`, `cobfstatconv-described-mf`, `cobfstatconv-set-mf` and `extfh-convertstatus-mf`.
- <a id="hostfd"></a>`HOSTFD` of Micro Focus (HRCDRHCDIR8S) is taken. The record area of a file is then there only while the file is
  open, not for EXTERNAL and SORT files nor for files of SAME RECORD AREA. What no page settles, or calls undefined, is a point each, refused by default;
  `unguaranteed` uses the area as without `HOSTFD` ([what to do](../../using/input/README.md#record-areas-of-files-while-open-micro-focus)):

  | Point | What no page settles | What is done |
  | --- | --- | --- |
  | `UFI039` | an item of the record area used while the file is not open: access before `OPEN` or after `CLOSE` "may" give COBRT203 or COBRT114 (HRERRHRERR2B, 4D), which name a record area which is not there only among their possible causes | refused at the statement; `unguaranteed` uses the area. `READ`, `WRITE` and the like of a closed file keep their status 47, 48 or 49 |
  | `UFI040` | bytes of the record area used which nothing has filled since a successful `OPEN`: no page tells what the area holds after `OPEN` | refused at the statement; `unguaranteed` uses the bytes as they are. `INITIALIZE` leaves `FILLER` undefined |
  | `UFI041` | bytes of the record area used which are after the record that `READ` gave, where that is shorter: `READ` calls them undefined (HRLHLHPDFB02 of Enterprise Developer 2.1) | refused at the statement; `unguaranteed` has spaces there |

  - Statements which reach the area in ways which are not followed are refused before anything runs, unless the three points are `unguaranteed`: `ADDRESS OF` an item there, `UNSTRING` into one, `CALL` of one BY REFERENCE, statements for the screen, EXEC CICS, EXEC DLI, INVOKE and XML or JSON with one, a GLOBAL file of a program around this one used in a program inside it, items which the SELECT and FD clauses name in it (FILE STATUS, the RELATIVE KEY, RECORD DEPENDING ON, LINAGE, the item which ASSIGN names), and host variables of DECLARE CURSOR.
  - `measured` refuses these points, as no source may be measured for Micro Focus.
  - Tests: `record_areas_while_open_hrcdrhcdir8s` in options.rs, `area_outside_open_is_ufi039_hrcdrhcdir8s`, `area_after_open_is_ufi040_hrcdrhcdir8s`, `external_and_same_record_area_are_not_affected_hrcdrhcdir8s`, `statements_of_a_closed_file_keep_their_status_hrcdrhcdir8s`, `initialize_leaves_filler_undefined_hrcdrhcdir8s`, `rest_after_a_shorter_record_is_ufi041_hrlhlhpdfb02_hrlhlhpdfb03` and `hostfd_refuses_what_is_not_followed_hrcdrhcdir8s` in cobaltite-interp and cobaltite-java, and the compile tests `hostfd-ufi039-mf`, `hostfd-ufi040-mf`, `hostfd-ufi041-mf`, `hostfd-ufi041-unguaranteed-mf`, `hostfd-unguaranteed-mf` and `hostfd-status-mf`.
- `INDD` and `OUTDD` of Micro Focus (HRCDRHCDIR3O, 4Z; cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1)
  make `ACCEPT` and `DISPLAY` read and write a file. [`ACCEPT` reads it](#accept-from-the-file-of-indd). [`DISPLAY` writes it](#display-to-the-file-of-outdd), as lines of text; records of `R`
  are refused (`UDI030`), as no version lays them out.
- `ARITHMETIC"VSC2"`, `"ENTCOBOL"` and `"OS390"` of Micro Focus (HRCDRHCDIR1A of Visual COBOL 8.0, in Japanese; HRLHLPDF603S005 of Enterprise Developer 2.1, in English, quoted below, and of Visual COBOL 8.0, in Japanese):
  the intermediate results of the mainframe, with `"VSC2"` those of `ARITH(COMPAT)` of Enterprise COBOL, "the same
  results as COBOL/370 1.1, thru COBOL for OS/390 & VM 2.1" (table 24 of its Migration Guide of 6.4), with the other
  two those of 31 digits, as `ARITH(EXTEND)`. Micro Focus stops cutting them as the mainframe does where they have
  more than 18 digits before or after the point, and in floating point, so such expressions are refused with these.
- `ARITHMETIC"OSVS"` of Micro Focus: the intermediate results of OS/VS COBOL (`run.arithmetic = "os-vs"`). HRLHLPDF603S005 of Enterprise Developer 2.1 says that the rules "are documented in appendices of the IBM VS COBOL for OS/VS manual": Appendix D "Intermediate Results" of IBM VS COBOL for OS/VS, Release 2.4, GC26-3857-3 (1983), pp. 419 to 421. What the appendix leaves open is refused. The test `os_vs_arithmetic` in `micro_focus.rs` of cobaltite-interp pins each point.
  - Places before the point: those of the largest value of the intermediate result. An item counts with the value of its picture (9V99 is 9.99), a literal with its own value, a divisor with its least value other than zero (p. 420). So `L * 1` with `L PIC 9(18)` has 18 places, where VS COBOL II counts 19.
  - Places after it: the larger of d1 and d2 for `+` and `-`, d1 + d2 for `*`, dmax for `/`, and d1 × n for `**` by an integral literal n (p. 420). VS COBOL II keeps d1 − d2 decimals in a quotient if they are more than dmax.
  - Figure 105 (p. 421) cuts them to 30 digits as for VS COBOL II. The text layer of the scan garbles the figure; it was read from the page image.
  - The last operation stores into the receiver itself, as "ADD ir5 TO ir1 yielding Y" in the example on p. 420. With more than one receiver, or none (a condition), it gives an intermediate result too. A store into the receiver is no intermediate result, so neither Figure 105 nor its 30 digits count for it.
  - A statement with a single pair of operands gives an intermediate result "when the TRUNC option is specified for COMPUTATIONAL items" (p. 419). The test `os_vs_single_pair` pins it.
    - TRUNC cuts what is stored into a COMPUTATIONAL (binary) receiving field to its picture (p. 67), as `TRUNC"ANSI"`, the default of Micro Focus, does for `COMP` items. So a single pair into such an item is computed as an intermediate result by the rules above.
    - Whether a `COMP` operand into another receiver counts too, p. 419 does not tell: it is executed only where both readings store the same, and refused otherwise.
    - `DIVIDE` with `REMAINDER` into such a quotient is refused where the intermediate result would store something else, as the quotient is computed for the receiver, with the remainder. The remainder is computed from the quotient truncated to its receiver (HRLHLHPDF80E; p. 170), also where the intermediate result has more places.
    - The pairs are those of the statement: `B ** 3` is one pair, although it is computed as products.
  - As with `"VSC2"`, more than 18 places before or after the point, and floating point, are refused (HRLHLPDF603S005). For a store into the receiver, which is no intermediate result, the page does not tell how Micro Focus computes more than 18 places either.
  - Refused, as the appendix does not tell what happens: Figure 105 cutting places before the point; Figure 105 cutting decimals where the places before the point are not certain, that is after a subtraction or an addition of signed numbers (the sum of the largest values, or the largest value which the result can take) or with the integer place which `ROUNDED` "may" add (p. 419); `ROUNDED` where counting its decimal in dmax changes an intermediate result; `**` with any other exponent than an integral literal from 1 to 30, as p. 420 gives such a power dmax decimals but not how its value is computed; intrinsic functions and their computed arguments, as OS/VS COBOL has none; items which can hold more digits than their pictures, such as `COMP-5`; an expression for a floating-point receiver.
  - The Migration Guide of Enterprise COBOL 6.4 adds that `ON SIZE ERROR` of `MULTIPLY` and `DIVIDE` counted for intermediate results too. Here no intermediate result can be too large, as the cases where Figure 105 cuts places before the point are refused.
  - cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1 only says "Truncate according to the rules of OS/VS COBOL".
  - The other book which HRLHLPDF603S005 names, the COBOL for OS/390 & VM 2.2 Programming Guide (SC26-9049-05, Appendix A, pp. 559 to 567), gives the rules of COBOL/370 and later, those of `"VSC2"`, `"ENTCOBOL"` and `"OS390"`, and nothing of OS/VS COBOL.
- `NOSEG` of Micro Focus (HRCDRHCDIR5V): all segment numbers count as 0, so no segment is independent, and an
  `ALTER` in one stays as it left it (`run.independent-segments = "as-left"`).
- `TRACE` of Micro Focus (HRCDRHCDIR71): with `NOTRACE`, the default, `READY TRACE` and `RESET TRACE` do nothing.
  With `TRACE` they are refused, as the page does not tell how the names of the paragraphs and sections are shown.
  Alone on a line with a full stop they are statements too, and the full stop ends an `IF` before them (HRLHLHDEBU08, HRLHLHDEBU09), as that of `ENTER` does, a comment (HRLHLHPDF901), see [the guide](../../using/directives.md#ready-trace-reset-trace-and-enter-on-a-line-of-their-own).
- `REPORT-LINE"n"` of Micro Focus (HRCDRHCDIR5M): a line of a report can be `n` characters long, 256 by default.
  Longer lines are refused, as no manual tells what happens to them. `NEXT PAGE` in the report heading of a report
  without `PAGE LIMIT` is refused for Micro Focus, which fills a page with empty lines up to that limit.
- `RECMODE"OSVS"`, `"VSC21"` and `"VSC22"` of Micro Focus (HRCDRHCDIR5H of Visual COBOL 8.0): the records of a file
  have one length only if all are described with it; `RECORD CONTAINS n` does not make them so, as it does with
  `RECMODE"COBOL370"` and the like (`run.files.record-contains = "by-records"`). `RECMODE"RMCOBOL"` does the same,
  and a range in `RECORD CONTAINS` makes the records variable even if all are described with one length
  (`"by-records-or-range"`). With `RECMODE"V"` the records of all sequential files are variable, with their lengths
  in the file, unless `RECORDING MODE F` makes them fixed (`"variable"`).
- Taken without effect, as the grammar has what they change: `OSVS`, `DOSVS`, `MVS`, `OS390`, `ENTCOBOL` and
  `COBOL370"n"` reserve the words of those compilers, and their pages name nothing else but `DBSPACE` and `DBCS"3"`,
  the defaults (HRCDRHCDIR4Y, 8N, 8Y, 91, 9D, 8L), but `COBOL370` also gives `PROCEDURE-POINTER` items 8 bytes
  (see the addresses of Micro Focus above); `VSC2"n"` reserves the words of VS COBOL II and, with `"1"` and
  `"2"`, takes away the syntax which its releases 1.0 and 2.0 lack (HRCDRHCDIR76). `DBCS"n"` and `DBCSSOSI`
  (HRCDRHCDIR2I, 8M) only tell how DBCS literals and items are written, which are refused for Micro Focus.
- Refused for Micro Focus: `BS2000` (HRCDRHCDIR1K; cyadir of Server Express 2.0 and 2.2 SP1 the same), whose page tells only that it changes certain features of the
  compiler, not which; "Siemens BS2000 COBOL Syntax Support" (lhdsni01 of Server Express 4.0 SP2 and Net Express 5.0) lists the
  syntax which behaves differently with it, which is not supported here, and leaves the rest to the manual of Siemens; `SWITCH-TYPE"3"` (HRCDRHCDIR6V), for the switches `TSW-n` and `USW-n` of BS2000 COBOL, which
  need an add-on of BS2000 for the run-time system, which no manual describes.
- Searched on the web for the directives of Micro Focus which are refused here because the books here do
  not tell enough (`COBFSTATCONV`, `HOSTFD`, `INDD`, `OUTDD`, `BS2000`, `SWITCH-TYPE"3"`, `ARITHMETIC"OSVS"`,
  `PERFORM-TYPE"MVS"`, `RTNCODE-TYPE`, `DPC-IN-DATA`); where and with which words: search record in
  [evidence.md](../../evidence/micro-focus.md#mf-refused-directives-web). What was found:
  - The pages of `RTNCODE-TYPE` and `DPC-IN-DATA` (GUID-A34A0AD2,
    GUID-CBAA6E54 of Visual COBOL 11.0), which are now supported.
  - For `COBFSTATCONV`, that the statuses are converted
    only by a program which the environment variable `COBFSTATCONV` names (on 16 bits, Object COBOL 4.1 §4.6.1) or the
    option `CONVERTSTATUS` of the file handler (BKFHFHFSTAS007, HRFLRHEXFH0V of Enterprise Developer 11.0;
    REUZE Developer 6.0d), which give the statuses of IBM with `hoststat` without listing them anywhere, so a run with either
    is [refused](#cobfstatconv).
  - For `HOSTFD`, that COBRT114 and COBRT203 (HRERRHRERR2B, 4D) name a record
    area which is not there as only one of their possible causes, which makes the access outside `OPEN` the point `UFI039`.
  - Two articles of the old
    knowledge base (KB 3780 among them) on `INDD` tell only what its page does.
  - Nothing else was found on the others.
- `TRUNCCALLNAME"n"` of Micro Focus (HRCDRHCDIR99): the name of the program which `CALL` calls, a literal or in an
  item, is cut to `n` characters. The manual does not tell whether the names of the programs in the same source are
  cut as well: a call is refused when such a program has the name which another is cut to, or when the name is in an
  item which can hold it. `CANCEL` and `ENTRY` with a name of more than `n` characters are refused, as the page
  tells only of the names which `CALL` calls.
- `DPC-IN-SUBSCRIPT` of Micro Focus (HRCDRHCDIRCG): with `DECIMAL-POINT IS COMMA`, a comma between digits in a
  subscript, as in `A(1,2)`, is a decimal point; such a subscript is refused. With a space next to the comma it is
  a separator, as `A(1, 2)`.
- `DPC-IN-DATA` of Micro Focus (GUID-CBAA6E54 of Visual COBOL 11.0): with `DECIMAL-POINT IS COMMA`, `XML GENERATE`
  writes numbers with a comma for the point with `"XML"`, the default, `JSON GENERATE` with `"JSON"`, both with
  `"ALL"`, and neither with `NODPC-IN-DATA`. For IBM `JSON GENERATE` writes a period "regardless of" the clause
  (Language Reference of Enterprise COBOL 6.4), and numbers with decimals in `XML GENERATE` stay refused there.
- `NOMF` of Micro Focus (HRCDRHCDIR4E): names of more than 30 characters are refused, as the page says that
  `LANGLEVEL"10"` and below cut data names to 30 characters, but not which level `NOLANGLEVEL` is.
- `LANGLEVEL"n"`, `MFLEVEL"n"` and `MF"n"` of Micro Focus (HRCDRHCDIR4E): every level from 1 to that of the release is taken.
  - It chooses the reserved words; `"7"` sets `DBCS"2"`, and higher levels `DBCS"3"` and `DBSPACE`. Up to `"7"` `NODBSPACE` is the default (HRCDRHCDIR2J), which a directive that tells `DBSPACE` overrides, before or after it. The products of level 8 and 9 have [their own rule](#dbspace-by-product).
  - Up to `"10"` a data name of more than 30 characters is refused, as the page cuts it. Not with the products of level 11, whose page does not say so (cyadir) and whose words may have 31 characters (lrclan).
  - With the products up to level 10 a name of more than 30 characters is refused with any directives, also that of a file or a procedure: a word has "not more than 30 characters" (lrclan of Object COBOL 4.1).
  - `INITIALIZE` sets pointers and object references to `NULL` only from `"15"` on, or with `INITPTR` ([execution](execution.md)).
  - It does not change the class test `ALPHABETIC`: lower-case letters are alphabetic with `ANS85`, the default (HRCDRHCDIR18, cyadir). Only `--dialect MF:LEVEL-1` and `MF:LEVEL-2` do not take them, as `MF"3"` added them (compatibility-guide-90 of COBOL for UNIX for HP MPE/iX).
  - Without a level: `MF"10"` with the products of the levels 10 and 11 (cyadir), with its reserved words and `DBSPACE`. With others it is refused after a level, `DBCS` or `DBSPACE` which it could change ([UDI070](../../unspecified-behaviour.md#registered-points)).
  - `DIALECT` with `MF` or `NOMF` in its list takes the place of a level before it.
  - Refused: a number which is no level of the release; `"11"` at the levels 10 and 11, as it needs `EARLY-RELEASE` (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1), and with Net Express 3.0 and 3.1, whose book of directives was not found; the directive after the first line of code.
  - Tests: `micro_focus_levels_hrcdrhcdir4e_hrcdrhcdir2j`, `micro_focus_without_a_level_cyadir_hrcdrhcdir4e` and `micro_focus_pointers_by_level_hrlhlhpdf90b_guid_71314ec2` (cobaltite-rules), `levels_of_micro_focus_hrcdrhcdir4e` (cobaltite-interp, cobaltite-java). What to set: [input](../../using/input/README.md#the-level-langlevel-mflevel-and-mf).
- `FOLD-CALL-NAME"UPPER"` of Micro Focus (HRCDRHCDIR3F): the names which `CALL` and `CANCEL` use are in upper
  case, as they are without `CASE` anyway. `FOLD-CALL-NAME"LOWER"` puts those of `CALL`, `CANCEL`, `ENTRY` and
  `PROGRAM-ID` in lower case (the rule `run.program-names = "lower-case"`), so a program with it and one without
  do not find each other by name, as on a system whose file names have case.
- `CASE` of Micro Focus (HRCDRHCDIR1R): the letters count in the names of programs that are not in others, and of
  `ENTRY` (`run.program-names = "same-case-outside"`). They never count in the names of contained programs (HRLHLHPDFX02 of Enterprise Developer 2.1).
  - It is the default with `platform = "unix"` from level 16 and with `MF` alone; else `NOCASE` is ([what changes](../../using/program-names.md#the-default-on-unix)).
  - With `FOLD-CALL-NAME` the names of `CALL`, `CANCEL`, `ENTRY` and `PROGRAM-ID` are folded as without `CASE`. The name in
    `SET … TO ENTRY` stays as it is written (HRCDRHCDIR3F), and is compared with the folded names (`"upper-case-but-set"`, `"lower-case-but-set"`).
  - The names go by the directives of the file with the statement, those of `ENTRY` too.
- `MFCOMMENT` and `NOMFCOMMENT` of Micro Focus (HRCDRHCDIR4F) can be given anywhere: a line with `*` in its first column is a comment line, or not, from there on. `SOURCEFORMAT"FREE"` sets `NOMFCOMMENT`. So is a line with a control character below the space in its first column (the sequence number in HRLHLHINTR01U905 and HRLHLHCPRO01U979 of Visual COBOL 8.0, and in `lrintr` and `lrcpro` of Net Express 3.0 to 4.0 and Server Express 2.0). Other dialects are not changed by this (test `control_characters_by_sequence_numbers`).
  - A tab there is put to its stop first by `SOURCETABSTOP` (HRCDRHCDIRCE), the default, so the line is program text, which starts at that stop; with `NO-SOURCETABSTOP` it stays one character below the space, and the line is a comment line.
  - No page states this order outright. The evidence is indirect: "Building the project" of Upgrading to Visual COBOL for Visual Studio 10.0 (Upgrading_to_VC_for_VS_100.pdf, p. 15; the same text in Cumulative Changes from Net Express to Visual COBOL for Visual Studio 10.0, pp. 148-149; GUID-66D06BD6 is its HTML page) says that as a COBOL tab is eight characters and the IDE's four, "lines of code might be starting in the sequence number and indicator areas section (columns one to seven) of the program instead of from column eight", and that `SOURCETABSTOP(n)` fixes this, n being "the number of space characters by which to expand tab characters during compilation". So the areas are told after the tabs are expanded.
  - GUID-52F3D647 of Visual COBOL 3.0 for Eclipse, in Japanese, says the same; `rhcdirce` of Net Express 5.1 WP1, "when it is parsed by the checker", is reported and not in reference/.
  - Checked and silent on the order: HRLHLHINTR01U903, U904, U906, U907, U008 and U999, HRLHLHCPRO01U065, U066, U070, U981 and U989, `MFCOMMENT`, `SEQCHK` (HRCDRHCDIR5W), `RESEQ` (HRCDRHCDIR5O), `SOURCEFORMAT` (HRCDRHCDIR63) and the compatibility guides of Server Express 4.0 SP2.
- `ADDRSV`, `ADDSYN`, `MAKESYN`, `OVERRIDE` and `REMOVE` of Micro Focus change the reserved words from where they
  stand, in `$SET` or from outside the source (HRCDRHCDIR12, 13, 4C, 50 and 5L of Visual COBOL 11.0, and
  `cyadir.htm` of Server Express 2.0). `ADDRSV "w" ...` reserves one or more words; `REMOVE "w" ...` takes them out
  of the list, so that they can be names. `ADDSYN "r" = "w"` makes a word which is not reserved stand for the
  reserved word `r`; `OVERRIDE` does so for one or more pairs, and `r` is then no reserved word; `MAKESYN "r1" = "r2"`
  makes the reserved word `r2` stand for `r1`. The `=` must have spaces around it; `==`, which `cob` takes in its options, is refused in `$SET`. What is not a reserved word cannot
  be aliased, nor can a reserved word be the new word of `ADDSYN` or `OVERRIDE`; such a directive is an error. These
  were not compared with the compiler. The words of `[names.words]` of the rules are for Micro Focus as well.
- For IBM, options are for the next program in the file, and the one after it starts anew. For Micro Focus and
  GnuCOBOL they stay for all which follow. An option which is too late in the file to count for what it should, such as
  `$SET NOTRUNC` between two programs, is refused.
- Programs of one run can have different options. Each does what its own say.
- IBM options checked by their pages in the Programming Guide of 6.4 (SC27-8714-03; test
  `ibm_mdeck_javaiop_currency_sc27_8714_03_pages_358_379_386`):
  - `MDECK` is refused in `CBL` and `PROCESS`: "You cannot specify the MDECK option in a PROCESS (or CBL) statement"
    (p. 386). `NOMDECK`, the default, is taken, as `NOADATA` and `NOEXIT` are.
  - `NOJAVAIOP` (`NOJIOP`), the default, is taken without effect (p. 379). `JAVAIOP` (`JIOP`) stays refused.
  - `CURRENCY` with a digit, one of `A B C D E G N P R S U V X Z` or their lower case, the space or one of
    `* + - / , . ; ( ) " =` is refused, as the literal must not be one of these (p. 358).
  - The literal of `CURRENCY` keeps its case: `CURRENCY('f')` makes `f` the sign, not `F` (p. 358; test
    `ibm_currency_literal_case_quotes_hex_sc27_8714_03_p358`). It has to be in quotation marks or apostrophes, so
    `CURRENCY(F)` and a figurative constant are refused, as are null-terminated, DBCS and national literals.
  - A hexadecimal literal is taken, as the page allows one: `CURRENCY(X'24')` is `$`. Its bytes are a character in the
    encoding of the source, as for the `CURRENCY SIGN` clause. Bytes which are not one character there are refused.
- `TRUNC(OPT)` is as `TRUNC(STD)`, but marked as `open`: the result is only certain if numbers fit their pictures.
- `ARITH(EXTEND)` computes with 31 digits. Floating point is refused with it, but where it is computed as with `ARITH(COMPAT)` (see below), and so are powers which are not exact. So is
  `COMBINED-DATETIME` with `INTDATE(LILIAN)`.
- `cobaltite java` refuses `ARITH(EXTEND)`. `DISPSIGN(SEP)` is translated.
- `cobaltite java` executes reference modification with `SSRANGE(ZLEN)` as the interpreter does where the part is read or moved to (test `ibm_parts_of_length_0` of cobaltite-java, which compares both). It refuses such a part in a group whose size varies with `OCCURS DEPENDING ON` and as an argument of `CALL`, by reference or by content. The same holds for `SSRANGE"3"` of Micro Focus, which the test checks too.
- With `SSRANGE(ZLEN)` reference modification can have the length 0 when the program is executed ("SSRANGE" in
  the Programming Guide of 6.4). Its start still has to be within the item. Such a part is an item of no characters,
  which statements treat by their rules for items of any size: `MOVE` from it fills the target with spaces, or with
  zeros if that is a number, `MOVE` to it changes nothing, a comparison takes it as spaces, and `DISPLAY`, `STRING`
  and `INSPECT` find nothing in it. A literal 0 as the length is wrong anyway, as the Language Reference wants a
  positive length. Otherwise the length has to be at least 1, and the program ends with an error if it is not.
  `ABD` and `MSG` only tell what happens when a check fails, which is an error here either way.
- With `NODYNAM`, the default of IBM, `CALL` with a literal makes the program a part of the one which calls it, and
  `CANCEL` does nothing to it. A program which is called so and also dynamically, by `CALL` with an item or with
  `DYNAM`, would be there twice, and is refused when that happens. `SET` to the address of a program finds it in the
  same way.
- With `PGMNAME(COMPAT)`, the default of IBM, the name of a program which is not in another one is that of its module: in
  upper case, cut after 8 characters, with `0` for each hyphen, and a letter for a first character which is no letter.
  `PGMNAME(LONGUPPER)` does not cut it, and `PGMNAME(LONGMIXED)` takes it as it is written, from a literal: a `PROGRAM-ID`
  which is a word is refused there. A dynamic call and `CANCEL`
  find such a program by the name of its module, whatever the option. Names of programs in others are only in upper case.
- With `QUALIFY(COMPAT)`, the default of IBM, a name must be unique by the rules of the standard of 1985, and so it
  must for the other compilers; cobc 3.2 does so with any `-std`. With `QUALIFY(EXTEND)` a name with the names of all
  the groups which it is in is the one meant, even if another one has these names among more. For an item of level 01
  that is the name alone.
- With `NOZWB` a signed integer with `USAGE DISPLAY` is compared with characters as `DISPLAY` shows it, with its sign
  in a digit, so that it can be compared with `SPACES`. With `ZWB`, the default of IBM, it is compared without its sign. An
  item with `P` in its picture loses its sign either way, and one whose sign is a character of its own is refused with
  `NOZWB`, as the manual does not tell what is compared then. `cobaltite java` refuses such a comparison with `NOZWB`.
- With `NOADV` the first byte of each record of a file which is written with `ADVANCING` is for the control character of
  the printer, and not written. A file with `LINAGE` or `REPORT` is refused then, as the manual does not tell whether its
  records have that byte.
- `VLR` is for the records of a sequential, relative or indexed file which have different lengths. With `VLR(STANDARD)`,
  the default, `READ` sets the `FILE STATUS` to 04 for a record which is shorter or longer than the records of the program.
  With `VLR(COMPAT)` it does so if the record does not fit `RECORD VARYING FROM … TO …`, or the records of the program
  where the clause does not tell. That is the table in "VLR" in the Programming Guide of 6.4. It is for relative and indexed
  files as well, as the Language Reference of 6.4 has it for each `READ` ("READ statement notes", and 04 in "File status
  key"), and table 11 of the Migration Guide of 6.4 has 04 for VSAM files. A relative or indexed file with records longer
  than the area cannot be opened here (39), so that they are never cut; the manuals do not tell more about that. Sequential
  files of records of one length, without the length in front of each, still give 04 only for a last record which is
  not complete.
- Refused is `NUMCHECK` with `ABD` where it is for binary items: with `BIN`, without any type of data, or with more
  than one type and neither `BIN` nor `NOBIN`, for which "NUMCHECK" in the Programming Guide of 6.4 does not tell. A binary
  item, but no `COMP-5`, whose number has more digits than its picture would end the program where it is used as a
  sending item. The manuals do not tell which uses those are: the Language Reference of 6.4 only says that the standard
  of 2002 defined the terms. Not told is whether a binary item is checked as a subscript, in reference modification, as
  the object of `OCCURS DEPENDING ON`, as an argument of `CALL` ("Restriction" there names only `ZON` and `PAC` for
  `BY REFERENCE`), or in `PERFORM … TIMES` and `VARYING`, `SET`, `SEARCH` and `GO TO … DEPENDING ON`. Checking in
  some of these where the mainframe does not, or the other way round, would end a program where it goes on, or the
  other way round. Refused as well is `NUMCHECK` with `ABD` for zoned or packed numbers, by the same
  rules for the types of data. Such a number which is not valid ends the program here too (the rule `run.invalid-zoned`
  above), but where its value is read, which is not where `NUMCHECK` checks it: before each statement for each sending
  item, alphanumeric senders moved to numbers with `ALPHNUM`, and with `LAX` some values count as valid ("NUMCHECK" in the
  Programming Guide of 6.4, SC27-8714-03, pp. 388-390). `NUMCHECK` with `MSG` has no effect, as it only adds a message.
- Nor do the manuals tell which checks of `NUMCHECK` the compiler removes. So whether a program with such data ends at run time depends on an analysis which no page describes, for binary items and for zoned or packed ones alike.
  - From 6.3 on, invalid data found at compile time gives an error-level message "and the check is removed", with `MSG` or `ABD` (Migration Guide of 6.4, GC27-8715-03, pp. xl, 172).
  - "There may be fewer messages at higher OPT levels" (Programming Guide of 6.4, p. 389).
  - The search is recorded in [evidence.md](../../evidence/README.md#ibm-numcheck-arith-extend-gnucobol-callfh-remove).
- With `ARITH(EXTEND)` an arithmetic statement is executed whose receivers and operands are all `COMP-1` or `COMP-2` items, without multiplication or exponentiation. It is computed in single or long precision, as with `ARITH(COMPAT)` ("Floating-point data and intermediate results" in the Programming Guide of 6.4, SC27-8714-03, p. 800).
  - A floating-point literal or an external floating-point item among them makes it extended precision, which is refused.
  - The test `ibm_extended_floats_sc27_8714_03_p800` of cobaltite-interp compares such statements with both options. Compiled programs use the same lowering; Java refuses `ARITH(EXTEND)` as a whole.
- Refused is any other floating point with `ARITH(EXTEND)`, also a comparison with a floating-point literal, which is computed in hexadecimal floating point of 128 bits
  ("Intermediate results and arithmetic precision" and "Floating-point data and intermediate results" in the
  Programming Guide of 6.4). For that the manuals do not tell: how many hexadecimal digits the result of each operation has,
  and how it is rounded to them; how many digits a fixed-point item gets from such a number ("Conversions and precision" has 9
  for `COMP-1` and 18 for `COMP-2`, nothing for extended precision); and the results of the functions in floating
  point, such as `SQRT` and `LOG`, in extended precision. With `ARITH(COMPAT)` the results of operations are taken
  as the nearest number there is, as above; the functions in extended precision would need more than that.

Found out with cobc 3.2: it takes any name after `$SET` and `>>SET`, and those which it does not know, such as
`TRUNC`, `APOST` and `IBMCOMP`, have no effect. It ignores `CBL`, `PROCESS` and `>>PROPAGATE`, with a warning. We do the same.
So `DEFINE` in a `CBL` or `PROCESS` line gives no value to `>>DEFINE … AS PARAMETER` (measured with `-std=default`, `ibm`
and `mf`; test `gnucobol_ignores_define_in_cbl_cobc_3_2_measured`).
The reader skips that `DEFINE`, and `NODEFINE`, by the dialect it is given. A library caller which parses with no
dialect, or with another one than its rules are for, gets the program refused, not run with them read otherwise: with
the rules of GnuCOBOL when they counted, with those of IBM when they were ignored (Programming Guide of 6.4,
SC27-8714-03, pp. 360-361; test `define_in_cbl_read_otherwise_refused_cobc_3_2_measured_sc27_8714_03_pp_360_361`).
What we do not support and it does is refused: other values of `ASSIGN`, and `CALLFH` with a handler other than `EXTFH`, which each
file statement then calls with an FCD3 (the GnuCOBOL 3.2 manual has only "-fcallfh=name specifies name to be used for I/O as external
provided EXTFH interface module"). `CALLFH` alone and `CALLFH"EXTFH"` are accepted, as cobc 3.2 generates the same code as without
them (measured with `-C`). `REMOVE` is refused, as cobc 3.2 aborts with any `REMOVE` (status 127 on Windows, a floating point
exception on Linux); see [evidence.md](../../evidence/README.md#ibm-numcheck-arith-extend-gnucobol-callfh-remove). `ADDRSV`, `ADDSYN`, `MAKESYN` and `OVERRIDE` change the reserved words from where they
stand, also in copybooks and for the programs which follow. `COMP1"BINARY"` makes `COMP-1` an item as
`BINARY-SHORT SIGNED`, whose picture does not count; an item with a `PICTURE` in a `COMP-1` group is an error then, as with
cobc 3.2 (measured; also with `GC+ACU` and `GC+RM`; test `comp_1_of_a_group_is_that_of_its_items_lrm_p141_p142`); the last `COMP1` in a file counts for all of it, wherever it is
(the rule `storage.comp-1`, `"float"` or `"binary-short"`). `ASSIGN"EXTERNAL"` and `ASSIGN"DYNAMIC"` count for the
names in the `ASSIGN` clauses after them, also in the same program, even between `ASSIGN` and the name, and for the
programs which follow. After `ASSIGN"EXTERNAL"` such a name is not made an item where it is not declared.

## Dialects of the mainframe which run

`DIALECT"VSC23"`, `"VSC24"`, `"COBOL370"` to `"COBOL372"`, `"ENTCOBOL"` and `"OS390"` run from 2.1 on, with the list of their page in each version (HRCDRHCDIRB3, B5, B9, BC). What the user has to change is in the [guide](../../using/directives.md#dialects-of-the-mainframe).

| What they set | What is done |
| --- | --- |
| `INDD`, `OUTDD`, `NOINDD` and `NOOUTDD` in COBOL 3.2 and at the levels before it | Refused as no directive: they came with Object COBOL 4.1 (cyadir). The list of the directives of COBOL 3.2 has only `SYSIN` (system-reference-2-44 of COBOL for UNIX, MPE/iX 5.0). |
| `INDD` with a size or a kind, from level 14 to 2.2 Update 1 | Refused: there its value is only the name of the file (HRCDRHCDIR3O). `INDD"SYSIN"` is taken. |
| `INDD` (HRCDRHCDIR3O) | `ACCEPT` without `FROM` or from `SYSIN` [reads the file](#accept-from-the-file-of-indd): `SYSIN` with records of 80 bytes in EBCDIC, or from 2.1 to 2.2 Update 1 lines of text. |
| `OUTDD` (HRCDRHCDIR4Z) | `DISPLAY` without `UPON` or upon `SYSOUT` [writes to the file](#display-to-the-file-of-outdd) `SYSOUT`: from 2.1 to 2.2 Update 1 lines of text; later records of 121 bytes, which are refused before anything runs (`UDI030`) unless the point is `unguaranteed`. Other devices do not use the file. `NOINDD` and `NOOUTDD` after `DIALECT` take them back; before it they do not count. |
| `STICKY-LINKAGE` without a value (HRCDRHCDIR6S): 2.1 to 2.2 Update 1, not `"ENTCOBOL"` and `"OS390"` | A program with parameters is refused (`UDI075`), as its page has only `"1"` and `"2"`, until one of them comes after `DIALECT`. |
| `PRESERVECASE` with `"ENTCOBOL"`: the default up to 2.3 (HRCDRHCDIRC9) | The names of `XML GENERATE` keep their case, unless `NOPRESERVECASE` is given, before or after `DIALECT`. |
| `CHARSET"EBCDIC"` (HRCDRHCDIR1Q) | As by itself. |
| For `cobaltite java` | `CHARSET"EBCDIC"`, `MAPNAME` and `NOTRUNC` are refused there, and `ARITHMETIC"ENTCOBOL"` and `"OS390"` of the dialects of these names. With `CHARSET"ASCII" NOMAPNAME TRUNC` after `DIALECT`, and `ARITHMETIC"VSC2"` for these two, a program is translated. |
| `FDCLEAR` (HRCDRHCDIR35) with `DEFAULTBYTE"0"` | The record area holds `LOW-VALUES` after each `WRITE`, but not after one with an invalid key. |
| `HOSTFD` (HRCDRHCDIR8S), in the versions whose page has it | As by itself: the record area is there only while the file is open. |
| `FCDCAT` | Left out, see above. |

`DISPSIGN` (GUID-D16C5A95), from 4.0 on (Cumulative Changes from Server Express to Visual COBOL 12.0, p. 63), counts only with a dialect of the IBM mainframe:

| Value | What `DISPLAY` shows |
| --- | --- |
| `"COMPAT"`, the default | The sign as on the mainframe, as `DISPSIGN(COMPAT)` of IBM: in the last digit, -12 in `PIC S9(3)` as `01K`. `cobaltite java` refuses it, as it translates neither `CHARSET"EBCDIC"` nor `SIGN"EBCDIC"`; a `SEPARATE` sign is shown. |
| `"SEP"` | The sign in front: `-012`, `+012`. |
| `"ROCKET"`, from 11.0 on (gwe1742953112886) | The sign by the data definition, as without such a dialect: `012-`, and `-012` with `SIGN LEADING`, `COMP-3` and binary items. |

- `COMP` has one digit more than its picture, as these dialects set `NOTRUNC`.
- Refused at every level of the policy: `"COMPAT"` of a signed number with `SIGN"ASCII"` (`UDI076`), whose byte is not the letter of the mainframe, also of `COMP`, `COMP-3` and `COMP-5`, which are converted to `USAGE DISPLAY` first (HRLHLHPDF80D), but not of a separate sign; `"SEP"` of `SIGN TRAILING SEPARATE` (`UDI077`), as the page has the sign always in front and the Cumulative Changes (p. 28) have it where the data definition has it.
- Before 3.0 and without such a dialect the sign is separate (HRLHLHPDF80D). At 3.0 such a dialect has an included sign of `USAGE DISPLAY` as it is stored (release notes of Visual COBOL 3.0, 2879364), and a separate one for binary items.
- `COMP-3` with a sign, with such a dialect before 4.0, or with `VSC2`, `OSVS`, `DOSVS`, `COBOL370`, `ENTCOBOL`, `MVS` or `OS390` and no `DIALECT`: refused before the run ([`UDT078`](../../unspecified-behaviour.md#registered-points)), as KB 2315 of the vendor has no sign there, and the book a separate one. [What to do](../../using/numbers.md#comp-3-with-directives-of-the-mainframe).
- `DISPSIGN` with any other value is refused, and `"ROCKET"` before 11.0.

At levels 11 to 15 all dialects of the mainframe are refused, as only the lists of 2.1 and later are carried out.

Tests: `mainframe_dialects_run_hrcdrhcdirb3_b5_b9_bc`, `display_with_outdd_hrcdrhcdir4z`, `accept_with_indd_hrcdrhcdir3o`, `sticky_linkage_without_a_value_hrcdrhcdir6s`, `signs_with_dispsign_guid_d16c5a95` and `dispsign_of_ascii_and_trailing_signs_guid_d16c5a95` in `micro_focus_dialects.rs` of cobaltite-interp, `mainframe_dialects_hrcdrhcdirb3_b5_b9_bc_guid_d16c5a95` in cobaltite-java, and the compiled programs `entcobol-mf` and `entcobol-sep-mf` with `mainframe_dialects_refused_when_compiling_as_run_does_hrcdrhcdir4z_hrcdrhcdir3o_hrcdrhcdir6s` in `compile.rs`; the programs `mdn-040` to `mdn-069` of `directive_cases.txt`.

## ACCEPT from the file of INDD

With `INDD` of Micro Focus an `ACCEPT` without `FROM`, or from `SYSIN` or its mnemonic-name, is a `READ` of an external file (HRCDRHCDIR3O). It runs the same with `cobaltite run`, compiled and in Java.

| Point | What is done |
| --- | --- |
| The file | The name which `INDD` gives, `SYSIN` by default, mapped as other external file names (`dd_SYSIN`, `DD_SYSIN` and `SYSIN` in the environment). The first `ACCEPT` opens it; all programs of the run unit read on in the same file |
| Its records | 80 characters by default; `L`, the default, are lines of text, which need the [platform](../../using/copybooks.md#set-the-platform) (BKFHFHORGSS005), `R` records of that length with nothing between them. With `CHARSET"EBCDIC"`, `L` is converted from ASCII and `R` has EBCDIC |
| A line longer than the record | In Object COBOL 4.1 the rest of it is dropped: "larger records are truncated to these maximums" (cyadir, `SYSIN`, whose settings are the defaults of `INDD`). From Net Express 3.0 and Server Express 2.0 on no page says so: the run stops there, as at `READ`. The rule is `run.files.longer-in-indd-outdd` |
| A shorter item | Gets the first characters; the rest of the record is dropped (HRLHLHPDF801) |
| A longer item | Goes on with the next records until it is full (HRLHLHPDF801) |
| No file | The run stops at the `ACCEPT` with the status of `OPEN`, 35. No `FILE STATUS` and no declarative can be given for this file |
| The end of the file | Not told by any page: the run stops (`UDI078`); with `unguaranteed` what was not read keeps its value |
| Items of `COMP`, floating-point, DBCS and national items | Refused before anything runs, as without `INDD` |
| Pointers, references to objects and bit items | Refused before anything runs, as characters are no address, object or bits |
| `EXIT PROGRAM` with `RM` in such a program | Refused before anything runs: it closes the files of the program, and no page tells whether external ones too |
| Programs with another length or kind for the same name | Refused at the `CALL`, as other `EXTERNAL` files with two descriptions; `cobaltite java` refuses to translate them together |
| Up to level 12, `A` or `E` after the kind (cyadir) | Taken. With `CHARSET"EBCDIC"`, `R` in ASCII and `L` in EBCDIC are refused |

Other devices, `NOINDD`, `DATE` and the like are as without the directive. Tests: `apps/cobaltite-cli/tests/mf_indd.rs`, `accept_with_indd_hrcdrhcdir3o` and `accept_with_indd_hrcdrhcdir3o_udi078`.

## DISPLAY to the file of OUTDD

With `OUTDD` of Micro Focus a `DISPLAY` without `UPON`, or upon `SYSOUT` or its mnemonic-name, is a `WRITE` to an external file (HRCDRHCDIR4Z). It runs the same with `cobaltite run`, compiled and in Java.

| Point | What is done |
| --- | --- |
| The file | The name which `OUTDD` gives, `SYSOUT` by default, mapped as other external file names (`dd_SYSOUT`, `DD_SYSOUT` and `SYSOUT` in the environment). The first `DISPLAY` opens it, and makes it where it is not there; what it has stays, and the text comes behind it. All programs of the run unit write to the same file |
| Its lines | `L`, the default: lines of text, which need the [platform](../../using/copybooks.md#set-the-platform) (BKFHFHORGSS005), by default of up to 132 characters, without the spaces at their end as in other line sequential files. With `CHARSET"EBCDIC"` they are converted to ASCII |
| A longer text | From Net Express 3.0 and Server Express 2.0 on it goes on in the next lines (HRLHLHPDF80D). In Object COBOL 4.1 the rest of the line is dropped: "larger records are truncated to these maximums" (cyadir, `SYSIN`, whose settings are the defaults of `OUTDD`). The rule is `run.files.longer-in-indd-outdd` |
| `WITH NO ADVANCING` | The text of the next `DISPLAY` follows in the same line, also that of a called program |
| The run ends after it | Not told by any page: the run ends with an error which tells the text (`UDI079`); with `unguaranteed` the text is a last line. After a run-time error it is the same, and the text is told before that error |
| `R` | Not laid out by any page: refused before anything runs (`UDI030`). With `unguaranteed` a record of 121 has 120 characters of the text, one of another length all it can, and spaces after them |
| The file cannot be opened or written | The run stops at the `DISPLAY` with the status. No `FILE STATUS` and no declarative can be given for this file |
| Programs with another length or kind for the same name | Refused at the `CALL`, as other `EXTERNAL` files with two descriptions; `cobaltite java` refuses to translate them together |
| Up to level 12, `A` or `E` after the kind (cyadir) | Taken. With `CHARSET"EBCDIC"`, `R` in ASCII and `L` in EBCDIC are refused |
| `EXIT PROGRAM` with `RM` in such a program | Refused before anything runs, as with `INDD` |
| `EXHIBIT`, also `NAMED` and `CHANGED` | Writes its line to the file as `DISPLAY` does. With records of 121 bytes it is refused before anything runs (`UDI030`) |
| `READY TRACE` with `TRACE` | Not executed, with or without `OUTDD` |

Other devices and `NOOUTDD` are as without the directive. Tests: `apps/cobaltite-cli/tests/mf_outdd.rs`, `display_with_outdd_hrcdrhcdir4z`, `display_with_outdd_hrcdrhcdir4z_hrlhlhpdf80d` and `display_with_outdd_hrcdrhcdir4z_udi079_udi030`.

## DBSPACE by product

The product (`--dialect MF:LEVEL-8`) decides what `DBSPACE` is before any directive, and whether `MF"n"` changes it. The search is in [evidence](../../evidence/micro-focus.md#dbspace-default-by-level).

| Product | Default | `MF"n"`, `MFLEVEL"n"` |
| --- | --- | --- |
| up to level 7 | `NODBSPACE` | leaves it |
| level 8 (release 3.0) | `NODBSPACE` | leaves it |
| level 9 (release 3.1) | `DBSPACE` | leaves it |
| level 10 and later | `DBSPACE` | above 7 sets `DBSPACE`; up to 7 the default is `NODBSPACE` |

- With every product `DBCS"2"`, `SAA`, `VSC2` without a value or above 1, and `COBOL370` set `DBSPACE` (HRCDRHCDIR76, HRCDRHCDIR8L), and from level 12 on, which brought them, `ENTCOBOL`, `OS390` and `MVS` (HRCDRHCDIR9D, HRCDRHCDIR91, HRCDRHCDIR8Y); `VSC2"1"`, `DBCS"3"` and `XOPEN` do not. `NODBSPACE` behind them takes it back. Most of them set `DBCS` too ([which level](national-dbcs.md)).
- With `NODBSPACE` a double-byte space in the source becomes two single-byte spaces too, unless `NOCONVSPACE` is set ([options.md](options.md)). Not up to level 8: `CONVSPACE` came with level 9, so the source stays as it is, and `$SET CONVSPACE` and `NOCONVSPACE` are refused.
- What changes for programs: [the guide](../../using/directive-results.md#dbspace-with-products-of-level-8-and-9).
