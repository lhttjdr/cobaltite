# Options in the source

English · [简体中文](../../zh/dialects/compatibility/options.md) · [日本語](../../ja/dialects/compatibility/options.md)

Part of [Versions and what is supported](README.md). Related: [all docs](../../README.md)

Options of the compiler which are in the source count for the programs they are for, also in `check`, `layout`
and `java`: `CBL` and `PROCESS` for IBM, `$SET` for Micro Focus, and what cobc 3.2 does with these and `>>SET`
for GnuCOBOL. They come after `--dialect`, `--rules` and the options of a project, so what the source says wins.
A `CBL` or `PROCESS` card is taken only where IBM puts it: "before the IDENTIFICATION DIVISION header of an
outermost program", "before any comment lines or other compiler-directing statements", one card after the other
(PROCESS(CBL) statement, chapter 113 of the Enterprise COBOL 6.4 Language Reference, p. 686), so at the start of the
source or after `END PROGRAM`, with blank lines between them at most. Elsewhere the words are names, as
`PROCESS SECTION.` of a program, also of Micro Focus, which has no such card (test `where_cards_are`).

The options of the CICS translator are in [cics.md](../../execution/cics.md#translator-options): `CBL XOPTS(...)` and `CBL CICS('...')` of IBM, and `CICSECM(...)` of Enterprise Developer, which is taken only from outside the source (HRCDRHCDIR9K).

- `LINKAGE` and `NOLINKAGE`, and `LINKAGE=YES` and `LINKAGE=NO` (HRCORHCPRE04), are executed.
- `DLI` and `EXECDLI` (GUID-32A6B455) are taken.
- `OPT` and `NOOPT` are taken without effect (CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1, 1991, p. 15).
- With `NOLINKAGE`, a program with parameters is refused when CICS enters it; `CALL` passes the arguments as they are. What a program reads of the EIB through records of its own is told by position in the EIB (CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 38-39).
- `NOLENGTH` is executed: a command that leaves out `LENGTH` but has a data area is refused (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 91; Application Programming Reference SC34-7402-00, p. 10).
- `FUNCTION=NOOP` makes a command that Enterprise Developer does not support do nothing, and `FUNCTION=ABEND` makes it abend with `FUNC` (HRCORHCPRE02, HCOMCMDEVES009). `OPTION` is taken without effect (HRCORHCPRE05): no page names an option of a supported command that it governs. For Micro Focus, the options of the API reference that the pages of Enterprise Developer do not list (`UOW` of `DEQ`, `BYTEOFFSET`, `EXECUTABLE`, `NOSUSPEND` of `READNEXT`, `READPREV`, `REWRITE`) are refused, as no page says whether they are not valid (COBEC1210E) or not supported (COBEC1213E).
- `SYSEIB`, `EXCI` and `CPSM` are refused, each with its page (HRCORHCPRE07 for `EXCI=YES`).
- Tests: `crates/cobaltite-rules/tests/cics_translator.rs`, `crates/cobaltite-interp/tests/cics_options.rs`, `crates/cobaltite-semantics/tests/calls.rs`.

For Micro Focus, directives also come from outside the source, in the order of its manual (GUID-BC811861 of Visual COBOL 8.0). These are only for the dialect of Micro Focus; with another one they are refused. How they set the format is told below. In a project, the current folder is that of the project.

1. `cobol.dir`, in the current folder or else in `etc` of `COBDIR` or in `COBDIR` itself, by version (not with `NOCOBOLDIR`).
2. From 9.0 on, `directives.mf` in the current folder and those above it, for the sources which its patterns match.
3. On UNIX alone, by `platform` of the rules, the options `-C` of `$COBDIR/etc/cobopt` and of `COBOPT`, which come between these files and the
   next ones. Without `platform`, either of them is an error.
4. What `--directives` gives, as in `--directives "IBMCOMP USE(proj)"` ([quotation marks by shell](../../using/input/README.md#quotation-marks-on-the-command-line)), or `directives` in `[source]` of a
   `cobaltite.toml`, as in `directives = ["IBMCOMP", 'USE"proj"']`.
5. `$SET`.

Where these files are, and what is refused ([search record](../../evidence/README.md#mf-cobdir-place), [what to set](../../using/directives.md#cobol-dir-and-cobopt-by-version)):

- `cobol.dir` in `COBDIR` itself: 3.2 (system-reference-1-39 of COBOL for UNIX), Server Express 4.0 SP2 to 5.1 (cycobc), and 2.1 to 2.2 Update 1 and 2.3 (HHBUCHCOMP09). In its `etc`: 2.2 Update 2, 2.3 Update 1 and later (HHBUCHCOMP09).
- `cobopt` in `COBDIR` itself: 3.2. In its `etc`: from Server Express 4.0 SP2 on (10.2.2.1.1 of cycobc; GUID-BC811861).
- Where no page tells the place, a file in either is refused; without a version, one in `COBDIR` itself; at 2.3, a `cobol.dir` in `etc`, where 2.2 Update 2 and 2.3 Update 1 look.
- `COBOPT` has options or the path of a file with options (cyaenv and 10.2.2.1.2 of cycobc, Server Express 4.0 SP2). A path of a file which is not there is an error.
- `directives.mf` (GUID-F4E050FE of 9.0; ocv1760453527613 of 10.0; abv1742951388503 of 11.0; yqb1776857029111 of 12.0) comes after `cobol.dir` and before `cobopt` (yrq1743705125260 of 9.0, kdj1743377586382 of 10.0, iqb1742952353169 of 11.0 and 12.0). `NOCOBOLDIR` in it, in `cobopt` or on the command line leaves out `cobol.dir`; the last one counts.
  - Folders: from the current one up to that marked `@root`, whose directives come first (syf1742953090009 of 12.0, GUID-10EA0775 of 9.0).
  - Patterns, comments and variables: chw1776857187575 of 12.0, cdq1761133693009 of 10.0, tqm1743705955857 of 9.0; the patterns are those of `.editorconfig` (GUID-73AE92B6 of the extension for Visual Studio Code). Comments after a directive: from 10.0 on.
  - `directives.CONFIG.mf` with `MFCROW_CONFIG`: from 11.0 on (pby1745568686328).
  - `MFCROW_DISABLE` as `Y` (GUID-18794181 of 9.0, omy1763463770907 of 12.0) or `true` (yqb1776857029111) turns it off.
  - What the pages leave open is refused where it counts for the source ([list](../../using/directives.md#directives-mf)).
- `set NAME=value` in `cobopt` and `COBOPT` sets the variable for the compiler (10.2.2.1.1 and 10.2.2.1.2 of cycobc, Server Express 4.0 SP2; system-reference-1-39 and system-reference-2-78 of COBOL for UNIX). It counts for COBCPY, for `MFCROW_DISABLE` and `MFCROW_CONFIG`, and for variables which `USE`, `DIRECTIVES` and `directives.mf` name. For `COBDIR` and `COBOPT` it is refused, unless the environment has the same.
  - One variable a line. A value with `$`, quotes or a space, and a second variable on the line, are refused where they are read, as only the shell is told to put in values (10.2.2.1.2 of cycobc). For COBCPY that is where no folder before its own has the copybook, by its last line alone; where the order of the copybook paths and COBCPY is not known ([sources.md](sources.md#cobcpy-and-copypath)), a copybook of these paths is refused too.
  - Where it gives other folders for COBCPY than `--cobcpy` or `cobcpy` of the project, a warning tells which count.
- Tests (`directives.rs`): `place_of_cobol_dir_by_version_hhbuchcomp09`, `place_of_cobopt_by_version_guid_bc811861`, `cobopt_names_a_file_cyaenv`, `order_of_directives_mf_yrq1743705125260_kdj1743377586382_iqb1742952353169` and the other `…_of_directives_mf_…`, `configurations_pby1745568686328`, `configuration_by_cobopt_cycobc_pby1745568686328`, `mfcrow_disable_guid_18794181_omy1763463770907_yqb1776857029111`, `set_lines_of_cobopt_cycobc_system_reference_1_39_system_reference_2_78`, `cobcpy_of_cobopt_instead_of_the_one_given_cycobc_system_reference_1_39`; `copybooks_by_directives_mf_and_cobopt_chw1776857187575_avm1743378378012_1_mtq1742953117195_1_system_reference_1_39` (`copybooks.rs`); `files_of_directives_by_version_hhbuchcomp09_cycobc` and `directives_mf_of_the_guide_guid_f4e050fe_chw1776857187575_pby1745568686328` (`guide_directives.rs`).

A `COBDIR` with several paths is refused where one of them has a file of these which would count ([search record](../../evidence/README.md#mf-cobdir-list)):

- The paths are apart by `;` (1.12 of prwrit, Object COBOL 4.1) or `:` (2.2.1.2 of prcall, Server Express 2.0). An empty one is the current folder.
- A file without a directive does not count: empty, of comments, or a `cobopt` with only `cobextn:` or `set` of variables which are not read here (10.2.2.1.1 of cycobc, Server Express 4.0 SP2).
- `cobol.dir`: not refused with `NOCOBOLDIR` or with one in the current folder, which comes first (HHBUCHCOMP09).
- `cobopt`: refused on UNIX alone (GUID-BC811861).
- A file of `DIRECTIVES` or `USE`: not refused if it is in the current folder or named with its whole path (HHBUCHCOMP0A, HRCDRHCDIR2R).
- `cobsql.dir` is looked for along the paths, as its page has it (vpw1742952351254).
- Tests: `cobdir_with_several_paths_hhbuchcomp09_guid_bc811861_hhbuchcomp0a` (`directives.rs`), `cobdir_with_several_folders_hhbuchcomp09_guid_bc811861` (`guide_directives.rs`), `cobsql_dir` (`cobsql.rs`).

`SOURCEFORMAT` and `DIALECT` set the format the source is read in, from outside the source and in `$SET`.

- Order: `--format` or `format` of a `cobaltite.toml` first, then the directives in the order above, `$SET` last.
- `SOURCEFORMAT` can be given anywhere (HRCDRHCDIR63).
- `DIALECT` sets FIXED for all dialects but ACU, RM, SAA1 and SAA2 (HRCDRHCDIR2P; RM: GUID-FFB75D4D; HRCDRHCDIR63 names ENTCOBOL). At level 11 only ANS85, BS2000, BS2000-OFFLOAD and ISO2000 do (cyadir of Server Express 2.2 SP1). On one line it counts in its order with `SOURCEFORMAT`.
- `$SET DIALECT` is allowed only before the first line of COBOL code, and refused later, even where it would change no setting:
  - its page has "$SET: Initial" (HRCDRHCDIR2P);
  - "Initial" means "only allowed on a $SET statement before the first line of COBOL code" (cyadir of Object COBOL 4.1 and Server Express 2.0).
- On the command line, `--format` may not name another format than these directives.
- TERMINAL is not read here. It is refused, also in `$SET`, rather than reading the source in another format.

Tests: `source_format_from_outside_the_source`, `source_formats_which_are_not_read`, `micro_focus_dialects`.

Files of directives and the options of `cob`:

- `DIRECTIVES`, `DIR` and `USE` read a file
  of directives where they are: one or more on a line, `&` at the start of a line for a comment, found in the current
  folder or else in `COBDIR`, with `.dir` tried first if the name has no extension (HHBUCHCOMP09, 0A).
- The `DIALECT` of a project of the IDE is not read.
- Of the options of `cob` only `-C` is taken, as these files have it, with its text as after `$SET` (HRCDRHCDIR13 of Visual COBOL 11.0): in single quotes, in double quotes or without (HRCDRHCDIR13, 4C, 50 and BT of Visual COBOL 11.0, GUID-5A026D58 of 8.0, cyadir and prprep of Server Express 2.0).
- `-C` joined to its text, as `-CNOMF`, is in no manual and not taken; what other options of `cob` there set is not told (also not in BKCYCYAENV of Visual COBOL and Enterprise Developer 3.0, nor in fhname of Net Express 3.0).
- These files are read in the encoding of the sources (`--encoding`, such as Shift_JIS or EUC-JP); bytes which are no characters of it are an error. A file name in single quotes (`USE'name'`) is refused, as the pages searched take double quotes or parentheses (HRCDRHCDIR0X). So is any parameter in apostrophes, as `OOCTRL'-W'`, also inside the text of `-C` of `cob`; `-C name=value` of `cob` is read as `name(value)` (cycomp 6.5.1; [evidence.md](../../evidence/micro-focus.md#mf-directive-quotes)). A directive of `cobol.dir` which the books of the chosen level do not have is passed over with the remark `PRT002` at Enterprise Developer 2.1 to 2.3 and Server Express 4.0 SP2, whose compilers go on without it, and refused at the other levels (HHBUCHCOMP09; [evidence.md](../../evidence/micro-focus.md#mf-directive-files)).

How a directive of Micro Focus is written (HRCDRHCDIR0X and HHBUCHCOMP08 of Visual COBOL 11.0):

- A parameter is in quotes or in parentheses, which are the same, and in parentheses it cannot have spaces.
- A `/` may come before the name of a directive, as in `/NOTRUNC`, which for other dialects is not understood.
- The `$` of `$SET` is in column 7 in fixed and variable format, and in column 1 in free format (elsewhere refused, see [input.md](../../using/input/README.md#directives-of-micro-focus)); and a line of `$SET` cannot end with a period.
- `CONSTANT name` takes 0 or a positive integer in parentheses, or characters in quotes.
- `DEFINE name` takes an integer with an optional sign, `TRUE` or `FALSE` in parentheses, or characters in quotes (GUID-57C303C9), and gives `>>DEFINE name AS PARAMETER` its value, from `$SET` or from the directives outside the source; `TRUE` and `FALSE` are then `B'1'` and `B'0'`.
- `CONSTANT(name(3))` and `CONSTANT(name "x")`, with the name and its value in parentheses together, are the same as without them (HRCDRHCDIR24). For `DEFINE` no page has this, and it is refused; so are no name, and a value without parentheses or quotes.
- Values which their pages list but which no rule here does are refused with the reason: `SEQUENTIAL"ADVANCING"` and `"ANSI"` (HRCDRHCDIR5X tells no more of such files than their names).

Each of the 369 directives which have a syntax diagram in Visual COBOL 11.0, 376 names with their synonyms (371 of its 430 pages, HRCDRHCDIR01) was compared with the options here, by its name, its `NO` form and the values of its parameter. 62 are for .NET and JVM code (`IL…`, `JVM…`, `JAVA-…`, `DOTNET`, `MANAGED-FNC-PARAM-BY`), which Cobaltite does not produce. A directive without a rule here is refused as unknown.

**Every directive, tested one by one.** Of the 277 directives with a page in the Japanese manual of Visual COBOL 11.0, 185 are accepted, 34 are refused in part and 58 are refused whole. `NCHAR` and `JAPANESE` are refused at level 1 only, and `DBSPACE"MIXED"` is accepted from 2.3 Update 1 on. Every refused form gives a reason; only forms which the pages do not allow are refused without one (see below).

How it was tested:

- Each directive was given to `cobaltite check --dialect MF --directives "…"`, and also in `$SET`, on a small program. Both ways gave the same result.
- The forms tested were the bare form, the `NO` form, a typical value, and every value listed among the parameters on its page: 800 forms in all.
- `crates/cobaltite-rules/tests/mf_directives.rs` has one line per directive. Each line gives the page ID, the verdict, the refused forms and the accepted forms.

Refused whole (all forms but `NO`):

- 33 for .NET and JVM code, which Cobaltite does not produce: `DOTNET`, `ILSTATIC` and 31 other `IL…` directives.
- 25 others, each with the reason given in this section or in the tests of `options.rs`:

| Directive | Page | Directive | Page |
|---|---|---|---|
| `ACTUAL-PARAMS` | HRCDRHCDIR11 | `IXNUMKEY` | HRCDRHCDIR3X |
| `AMODE` | HRCDRHCDIR9E | `LNKALIGN` | HRCDRHCDIR48 |
| `BS2000` | HRCDRHCDIR1K | `NLS` | HRCDRHCDIR4L |
| `CALL-RECOVERY` | HRCDRHCDIR1M | `ODOOSVS` | HRCDRHCDIR8Z |
| `CMPR2` | HRCDRHCDIR8K | `OLDREADINTO` | HRCDRHCDIR4R |
| `DATA-CONTEXT` | HRCDRHCDIR2D | `PCOMP` | HRCDRHCDIRC1 |
| `DB2` | HRCDRHCDIR7Z | `PROTECT-LINKAGE` | HRCDRHCDIR5A |
| `DG` | HRCDRHCDIR2O | `SIGN-FIXUP` | HRCDRHCDIR98 |
| `FASTCALL` | HRCDRHCDIR30 | `USE` | HRCDRHCDIR74 |
| `FCDREG` | HRCDRHCDIR34 | `WB2` | HRCDRHCDIR79 |
| `INITCALL` | HRCDRHCDIR3Q | `WB3` | HRCDRHCDIR7A |
| `ISO2002` | HRCDRHCDIR3V | `WB` | HRCDRHCDIR78 |
| `IXNLSKEY` | HRCDRHCDIR3W | | |

Refused in part (some values, or the `NO` form of a directive which is on by default):

| Directive | Page | Refused |
|---|---|---|
| `ALPHASTART` | HRCDRHCDIR15 | without a value or a number; numbers above 255 (a limit of Cobaltite) |
| `ANS85` | HRCDRHCDIR18 | `NOANS85`, `ANS85"SYNTAX"` |
| `ASSIGN-PRINTER` | HRCDRHCDIR1E | without a value ([option-effects.md](option-effects.md)) |
| `CALLFH` | HRCDRHCDIR1N | `"ACUFH"`, `"FHREDIR"`, a handler of the user |
| `CALLSORT` | HRCDRHCDIR1P | without a value |
| `CHECKDIV` | HRCDRHCDIR1U | `"ILZERO"` |
| `DATACOMPRESS` | HRCDRHCDIR2E | `"1"`, `"3"` |
| `DBCS` | HRCDRHCDIR2I | without a value |
| `DE-EDIT` | HRCDRHCDIR2K | without a value, and all but `"1"` and `"2"`; `"1"` for contents which are not all digits ([option-effects.md](option-effects.md)) |
| `DEFAULTCALLS` | HRCDRHCDIR2M | every number but `"0"` and `"1024"`; `"1024"` before 2.1 |
| `FDCLEAR` | HRCDRHCDIR35 | `"2"`, `"3"` |
| `FILETYPE` | HRCDRHCDIR37 | `"1"`, `"3"` to `"6"`, `"8"` to `"20"`, `"22"` and up; `"21"` before 2.2 Update 2, and in 2.2 Update 2 where a file has `FILE STATUS` ([rm-files.md](../../using/rm-files.md)) |
| `IDXFORMAT` | HRCDRHCDIR3N | without a value, `"2"`; the others but `"0"`, `"8"` and, from 2.2 Update 2 on, `"21"` where an indexed file is opened ([execution.md](execution.md#the-file-handler-configuration-of-micro-focus)) |
| `JAPANESE` | HRCDRHCDIR8V | `"1"` |
| `KEYCOMPRESS` | HRCDRHCDIR40 | `"1"`, `"2"`, `"4"` |
| `LINKALIAS` | HRCDRHCDIR0Z | without a value, `"PARAMDISJOINT"`, `"NONE"` |
| `LITVAL-SIZE` | HRCDRHCDIR47 | values above `"4"`; any with addresses of 8 bytes |
| `LOCKTYPE` | HRCDRHCDIR4A | without a value, `"1"` |
| `NCHAR` | HRCDRHCDIR4J | `"1"` |
| `OOCTRL` | HRCDRHCDIR4U | `-F` |
| `PERFORM-TYPE` | HRCDRHCDIR53 | `"MVS"` |
| `RM` | HRCDRHCDIR5R | `"BEEP"` |
| `SEQUENTIAL` | HRCDRHCDIR5X | `"ANSI"` |
| `SWITCH-TYPE` | HRCDRHCDIR6V | `"3"` |
| `SYMBSTART` | HRCDRHCDIR6W | without a value or a number; numbers above 255 (a limit of Cobaltite) |
| `SOURCEFORMAT` | HRCDRHCDIR63 | without a value, `"TERMINAL"` |
| `XOPEN` | HRCDRHCDIR7E | `"1"`, which is no level of its page |
| 4 more | | their `NO` form only, see the next list |

The `NO` forms of directives on by default, and `COMP` without a value, each decided by its page:

- Accepted and done:
  - `NOALTER` (HRCDRHCDIR16): `ALTER` is refused, as the page tells only that the program has none.
  - `NOBWZSTAR` (1L): `BLANK WHEN ZERO` of a picture with `*` is an error, `check.data.bwz-star`, at the clause, in every section of the data division, and nothing runs ("rejected" in cyadir of Server Express 1.0 to 2.2 SP1; "使用できない" in HRCDRHCDIR1L of Enterprise Developer 2.1 to 11.0). With `BWZSTAR` the item is blank when it is zero. The default is `BWZSTAR` from level 12 on (rhcdir1l of Server Express 4.0 to 5.1, HRCDRHCDIR1L) and `NOBWZSTAR` up to level 11 (cyadir), where Object COBOL 4.1 and older need `EARLY-RELEASE` for `BWZSTAR`, so it is refused there.
  - `NOIOCONV` (3U): `READ INTO` and `WRITE FROM` move as a group is moved. `RETURN INTO`, which the page does not name, follows the rules of `MOVE`.
  - With either form, `READ INTO` and `RETURN INTO` move as a group is moved if the `FD` or `SD` has `RECORD VARYING` (HRLHLHPDFB04; X3.23-1985 VII-45 for `READ`). Not for line sequential files, where the clause has no effect (HRLHLHPDF40I). Without the clause, and with one record description, `INTO` is a `MOVE` of the record, also with `HOSTFD`: see [the guide](../../using/read-into.md).
  - `NOQUAL` and `NOQUALPROC` (5B, 5C): a qualified name, or a qualified procedure name, is refused, as the pages tell only that the source has none.
  - `NOTERMPAGE` (6Y): the last page of a report is not filled (see TERMPAGE below).
  - `NOREWRITE-LS` (5Q): `OPEN I-O` of a line sequential file is refused. It is taken only from outside the source, as its page does not let it be in `$SET`.
  - `NOCOBOLDIR` (1Y): `cobol.dir` is not read. It is taken only from outside the source, for the same reason.
  - `NOCHECKDIV` (1U), `NOPARAMCOUNTCHECK` (51) and `NOPRESERVECASE` (C9): see "Undefined cases refused when they happen" below.
  - `NOKEYCHECK` (3Z) and `COMP` without a value (1Z): see "Run-time directives, second batch" below.
- Accepted with no effect, as what they ask for is what is done here:
  - `NOCANCELLBR` (1Q): it counts only with `COPYLBR`, and `.lbr` libraries are not read.
  - `NODETECT-LOCK` (2N): the record locks of other programs are not seen here.
- Done as the pages tell, when the source is read:
  - `CONVSPACE` (26), the default from level 9 on, which brought it (up to level 8 it is refused, and the source stays as it is), with `NODBSPACE`: each double-byte space of the source becomes two single-byte spaces, in literals as elsewhere; in a source in UTF-8 it is refused where the number of spaces matters.
    - Two, as with `NODBSPACE` the double-byte space "was two ASCII space characters (x"2020")" (2J). This keeps the bytes and the columns of the line.
    - Refused in UTF-8: U+3000 has three bytes there, and so three columns, and no page tells how many single-byte spaces it becomes ([evidence.md](../../evidence/README.md#convspace-utf8)). It is kept as it is, and a program is not executed where the number matters: in the sequence number or indicator area, in a literal, or before other text of the line (also text in columns 73 and 74, which would move into the program text). A comment line, the text after `*>`, the identification area, or only blanks after it are not refused. `NOCONVSPACE` or `DBSPACE` keep it in any case.
    - With `DBSPACE`, the default above `MF"7"` ([products of levels 8 and 9](option-effects.md#dbspace-by-product)), it does nothing, as its page says ("only has an effect when the DBSPACE Compiler directive is off").
    - `$SET DBSPACE` and `NODBSPACE` count from their line on; `DBCS"2"`, `SAA`, `VSC2` without a value or above 1, `COBOL370`, `MF` above 7, and from level 12 on `ENTCOBOL`, `OS390` and `MVS` set `DBSPACE` (2I, 2J, 76, 8L, 9D, 91, 8Y), but `MF` not with a product of level 8 or 9.
    - The same page in all versions: HRCDRHCDIR26 of Visual COBOL 8.0 and 11.0, cyadir of Object COBOL 4.1, Server Express 2.0 and 4.0 SP2 (test `double_byte_spaces_of_the_source`).
  - `NOCONVSPACE` (26): double-byte spaces stay as they are.
- Refused, with the reason from the page:
  - `NOCANCEL` (CF): the page tells what it does, but also that it is reserved for the internal use of Micro Focus, in source code which Micro Focus provides.
  - `NOCSI`, `NOFASTSORT` and `NOFCD3` (2A, 32, 8P): reserved for the COBOL system.

**Last page of a report (TERMPAGE, HRCDRHCDIR6Y).** `TERMINATE` now fills the last page with empty lines up to `PAGE LIMIT`, as `TERMPAGE`, the default, has it.

- Before, the last page was not filled, which was wrong for the default.
- `NOTERMPAGE` leaves it as it is.
- `crates/cobaltite-interp/tests/reports.rs` (`last_page_of_micro_focus`) has both.

Also refused without a reason, correctly, are 50 forms which the pages do not allow. Examples: a directive without the value it needs, as `ARITHMETIC` or `DIALECT`; and values which are not on the page, as `MFSYNC"1"` or `FDCLEAR"0"`. `ADDRSV`, `ADDSYN`, `MAKESYN`, `OVERRIDE` and `REMOVE` without their words stop the command with an error.

Defaults and reasons:

- `CALLFH"EXTFH"`, the default, is accepted, as `CALLFH` without a value is.
- `NOILSTATIC` and `NODOTNET`, the defaults, are accepted, and `ILSTATIC` and `DOTNET` are refused for .NET and JVM code, as the other `IL…` directives are.
- Refused with a reason: other values of `CALLFH`, and `AMODE"24"`, `"31"` and `"64"`.

**Refusals by their pages.** What each page allows is accepted, and the reason of a refusal names its page.

- Accepted:
  - `INITIAL"1"` (GUID-757FB533), the default: an `IS INITIAL` program gets `DEFAULTBYTE` and then its `VALUE`s at each entry, which is done here. With `INIT-BY-TYPE` it is refused, in either order, as the page makes the pair an error. `INITIAL"2"` stays refused.
  - `SSRANGE"3"` (HRCDRHCDIR6Q): a reference modification can have the length 0 when the program runs, as with `SSRANGE(ZLEN)` of IBM; a literal length of 0 is still an error. Java executes them as for IBM, see `SSRANGE(ZLEN)` below.
  - `SSRANGE"1"`, `"2"` and `SSRANGE` without a value (HRCDRHCDIR6Q): `"2"`, and `"3"`, check that a part of an item of the LINKAGE SECTION ends within the item. With `"1"` and `NOSSRANGE`, the default, it can go up to the end of the level 01 of the argument. Without a value it is `"2"` from 3.0 on and `"1"` before ([who is affected](../../using/directives.md#ssrange)).
  - `COMP"DISPLAY"` (HRCDRHCDIR1Z): a `COMP` item is `DISPLAY`; `COMP"BINARY"` gives the binary item back.
  - `LITVAL-SIZE"1"` to `"4"` (HRCDRHCDIR47): a numeric literal `BY VALUE` without `SIZE` is passed in so many bytes. With addresses of 8 bytes it is refused, as the literal then fills the system area of 8 bytes (HRLHLHPDF804) and neither page tells which counts.
  - `ANALYZE`, `EANIM`, `EDITOR`, `GANIM`, `LOGICOPT`, `RNIM`, `STRUCT` and `XNIM`, up to level 12 (cyadir of Object COBOL 4.1): from the command line and files of directives, as `COBOLDIR`, as they are for tools and their entries forbid only `$SET`. `CICS-CPY`, `CICSOPT` and `CICSOPTIMIZE` stay refused, as they change how the BLL cells of CICS are handled.
- Refused, with a narrower reason:
  - `COMP (n)` or `COMPUTATIONAL (n)` where `COMP` is not binary: with `COMP"DISPLAY"`, `COMP"PACKED"`, `COMP"UNPACKED"` or `MS` it is refused before the run with COBCH1804 (afs1742953264826, "A non-BINARY usage should not have a length specifier"); `COMP"BINARY"` or a dialect which sets it (`DIALECT"MF"`, `DIALECT"ACU"`) allows it. `BINARY (n)` and `COMP-4 (n)` are not changed by these directives.
  - `CURRENCY-SIGN` (HRCDRHCDIR2B) of a symbol of `PICTURE`, which its page does not allow: the digits, `A B C D E G L N P R S V X Z` in either case, and `+ - , . * / ; ( ) " =`, by the rule of the `CURRENCY SIGN` clause (UzGKIpm87v9hkZzljl_NVA of Visual COBOL 11.0; `C`, `L` and `R`, which some dialects allow there, are refused too). Lower-case letters which are no symbol (`"97"` to `"122"`) are refused too, as the same page has a dialect with "no lower-case alphabetic characters" and takes a lower-case symbol as upper case. Codes from 128 on are refused, as the ANSI code page is not known; `"92"`, the backslash (the yen sign of Shift-JIS), is accepted.
  - Without `CURRENCY-SIGN` the currency symbol of a picture is `$` alone, the default `CURRENCY-SIGN"36"` of HRCDRHCDIR2B (Enterprise Developer 2.3); `\` and `¥` make the picture wrong then. With `CURRENCY-SIGN"92"` it is `\` alone; in a source in Shift_JIS that is the byte X'5C', which is shown as a yen sign, and editing puts in that byte.
  - `DBCHECK` and `NODBCHECK` after the first line of COBOL code (HRCDRHCDIR2H, "Initial").
- Reasons which name their pages: `BS2000` (lhdsni01 of Server Express 4.0 SP2 and Net Express 5.0 lists the syntax which behaves differently with it, and leaves the rest to the manual of Siemens), `SWITCH-TYPE"3"` (6V), `CHECKDIV"ILZERO"` (Z6vC1BSsRIsd7rmAXRBZ4A of Visual COBOL 12.0: for JVM COBOL only), `DEFAULTBYTE"255"` (2L), `FDCLEAR"2"` and `"3"` (35), `NOCANCEL` (CF), and values out of range of `TRUNCCALLNAME` (99), `TRUNCCOPY` (9A) and `COPYEXT` (27).
- The division by zero of `CHECKDIV"ANSI"` is refused when it happens: see the next paragraph.
- Tests: `micro_focus_directives_of_the_audits_t0204` in options.rs, the rows of mf_directives.rs, `micro_focus_parts_of_length_0_hrcdrhcdir6q` (interp options.rs), `literal_value_size_hrcdrhcdir47` and `comp_display_hrcdrhcdir1z` (interp micro_focus.rs). What was searched: [evidence.md](../../evidence/micro-focus.md#mf-directive-audit-2026-12-22).

**Undefined cases refused when they happen.** These directives are accepted; where their pages leave a case undefined, that case is refused when the program reaches it, or before the run, not the directive up front.

- `CHECKDIV`, `CHECKDIV"ANSI"` (the default), `"ISO2002"` and `NOCHECKDIV` (Z6vC1BSsRIsd7rmAXRBZ4A of Visual COBOL 12.0, HRCDRHCDIR1U):
  - a division by zero without `ON SIZE ERROR` "continues with an undefined result", with `NOCHECKDIV` "the behavior is undefined";
  - so it is refused when it happens, after what came before, by `run`, by compiled programs and by Java, with the same text (the rule `run.division-by-zero = "undefined"`, now the default of `MF-run.toml`);
  - other size errors without `ON SIZE ERROR` still leave the targets as they are; with `ON SIZE ERROR` nothing changes, as the directive "has no effect" there;
  - `CHECKDIV"COBOL370"`, `"ENTCOBOL"`, `"MVS"`, `"OS390"`, `"OSVS"` and `"VSC2"` end the run with the error, `"ACOS"` gives the dividend, as before.
- `COMP"PACKED"` (HRCDRHCDIR1Z): a signed `COMP` item is packed decimal with its sign nibble, as `COMP-3`; `COMP"BINARY"` gives the binary item back. An unsigned `COMP` item, or `USAGE COMP` of a group, is refused, as an unsigned packed item has no sign nibble, the form of `COMP-6`, and `COMP` is not done in it yet.
- `COMP"UNPACKED"` (from Enterprise Developer and Visual COBOL 2.3 Update 2): a `COMP` item has the bytes of `COMP` of RM/COBOL 12, one digit a byte (00h to 09h), and for a signed item a trailing sign byte, 0Dh for minus and 0Ch for plus. An unsigned item has no sign byte.
  - Evidence: zms1742952256573 and HRCDRHCDIR1Z (the page of `COMP`), ldo1742952238637 and BKCGCGRMDF (the data types of `DIALECT"RM"`), and the RM/COBOL User's Guide 12, Appendix C, pp. 461-462 (`-731.24` in `S9(3)V99` is `07 03 01 02 04 0D`); the search: [evidence](../../evidence/micro-focus.md#mf-comp-unpacked-assign-printer).
  - Reading such an item with a digit byte above 09h, or a sign byte other than 0Ch and 0Dh, is refused where it happens (point UDI016, at every level), by `run` and by compiled programs with the same text; what came before runs. The class condition `NUMERIC` is false for such an item (HRLHLHPDF60H; RM/COBOL 12 Language Reference, p. 219).
  - Before 2.3 Update 2 the page of `COMP` has no parameter, so it is refused there, as the other values are. `COMP"BINARY"` gives the binary item back.
  - `DISPLAY` on the console shows an unsigned item; a signed one is refused (point UDT049, at every level), as no page tells where its separate sign goes. `DISPLAY` on the screen (`AT`, `UPON CRT`) refuses both, by themselves or in a group, as the elementary items there must be of `USAGE DISPLAY` (HRLHLHPDF80D). A part of such an item, `U(1:3)`, is refused in both.
  - Java refuses a program with it when it is translated, as it does not check those bytes.
- `SYMBSTART"n"` (HRCDRHCDIR6W): the numbers of `SYMBOLIC CHARACTERS` count from n, "the number to use" (cyadir of Object COBOL 4.1 the same).
  - `"0"`, for older products: `bee is 67` is `C`, as the example of the page has it; `"1"`, the default, for ANSI: `B`.
  - Another number counts the same way: with `"2"` `bee is 67` is `A`, and a number below n is no character, an error.
  - Above 255 it is refused, a limit of Cobaltite.
- `ALPHASTART"n"` (HRCDRHCDIR15): the numbers of an `ALPHABET` clause count from n, "the number to be used" (cyadir of Object COBOL 4.1 and Server Express 4.0 SP2 the same).
  - `"1"`, the default, for ANSI: `ALPHABET A1 IS 66` puts `A` first; `"0"`, as the example of the page has it: `B`.
  - Another number counts the same way: with `"2"` 66 is `@`, and a number below n is no character, an error.
  - Above 255 it is refused, a limit of Cobaltite.
  - The numbers of a `CLASS` clause count from 1 whatever it is: HRLHLHPDF205 ties only those of `ALPHABET` to the directive.
  - The summary in HRLHLHPDF205, "can begin with 0 or with 1", names the two values the directive page names; it refuses no other.
  - Tests: `directives_of_older_compilers` (interp micro_focus.rs), `alphabet_numbers_from_alphastart_hrcdrhcdir15` (Java), `micro_focus_rest_of_the_list` (options.rs).
- `NOPARAMCOUNTCHECK` (HRCDRHCDIR51): a program then has to get all the parameters of its `USING`. `PARAMCOUNTCHECK` is the default; no `DIALECT` sets `NOPARAMCOUNTCHECK` (`DIALECT"RM"` sets `PARAMCOUNTCHECK`).
  - `run` refuses a `CALL` with fewer arguments when it happens, as the page asks for `PARAMCOUNTCHECK` then.
  - A main program with a `LINKAGE SECTION` needs `PARAMCOUNTCHECK` too; `run` refuses it before it starts only where parameters of its `USING` get no storage. Parameters which `COMMAND-LINE-LINKAGE` or `parm` and `parameters` of the description give, a `LINKAGE SECTION` without `USING`, and a program for CICS, whose EIB and COMMAREA the run gives, are run.
  - Java and compiled programs do not check the number of arguments, so a program with `NOPARAMCOUNTCHECK` and parameters is refused when it is translated (for compiled programs also one for CICS).
- `NOPRESERVECASE` (HRCDRHCDIRC9; ED 2.1 HRLHLHPDFC0G): the data names in what `XML GENERATE` writes are upper case, "as COBOL normally does"; a name which `NAME OF` gives stays as written. `$SET` can have it anywhere, but here between programs only. It is the default up to 2.3 (HRCDRHCDIRC9 of 2.1 to 2.3; `MF:LEVEL-16`, `MF:LEVEL-17`), so there `PROPERTY` without `AS` is refused unless `PRESERVECASE` is given; `PRESERVECASE` from 2.3 Update 1 on (test `preservecase_default_until_2_3_hrcdrhcdirc9`).
  - `JSON GENERATE` is refused with it, as the page names only `XML GENERATE`.
  - `PROPERTY` without `AS` is refused with it, as the external name of a property, which the page then makes upper case, is not made so here. With `AS` the literal gives the external name (GUID-AD6B1202), so it is taken.
- `LITVAL-SIZE` ("$SET: 任意", HRCDRHCDIR47) counts for the `CALL`s after it, also within a program, as [other directives which can be anywhere](option-effects.md).
- `DBSPACE"MIXED"` (2J) is accepted from 2.3 Update 1 on, see "National and DBCS items of Micro Focus". `RWHARDPAGE` is accepted, see "Report pages and Initial directives", `DIRECTIVES-IN-COMMENTS`, see "Directives in comment lines", and `SPZERO` (64), see "SPZERO".
- Tests: `micro_focus_run_time_refusals_t0205` in options.rs and the rows of mf_directives.rs; in interp micro_focus.rs `division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a`, `comp_packed_hrcdrhcdir1z`, `symbolic_characters_from_zero_hrcdrhcdir6w`, `parameter_count_check_hrcdrhcdir51` and `names_upper_case_without_preservecase_hrcdrhcdirc9`, and PROBE14 of micro_focus_probes.rs; in cobaltite-java micro_focus.rs `division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a` and `parameter_count_check_off_hrcdrhcdir51`; in cobaltite-cli compile.rs `parameter_count_check_off_is_not_supported` and the program `division-undefined-mf.cbl`.

**Run-time directives, second batch.** Four more directives of the audits are accepted; what their pages leave open is refused when the program reaches it.

- `COMP` without a value (HRCDRHCDIR1Z): the code for binary `COMP` items works "in a way which is not that of ANSI in the case of numeric overflow", and the page does not tell how.
  - A number which does not fit a binary item (`COMP`, `COMP-4`, `BINARY`) is refused when `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `COMPUTE` (with `ON SIZE ERROR` or without) or `MOVE` stores it, and also by `ACCEPT` (`FROM DATE` and the like, the environment) and `INITIALIZE ... REPLACING`; what fits is stored as without it. `UNSTRING` into a binary item, and `ACCEPT` of a line into one, are refused for Micro Focus anyway (the item "has to have USAGE DISPLAY").
  - Why stores other than arithmetic, and `COMP-4` and `BINARY`, are covered, and why "treating COMP items as COMP-X" does not define the result: [evidence.md](../../evidence/README.md).
  - With `COMP"DISPLAY"` or `"PACKED"` it does not count ("COMP は無効"); `NOCOMP` is the default; `$SET` only before the first program ("Initial").
  - Java and compiled programs do not check it, so they refuse a program with it.
- `NOKEYCHECK` (HRCDRHCDIR3Z): the file handler does not check the keys of an indexed file at `OPEN`, and only I/O which names a key that does not match gets 3/9.
  - A file which a Micro Focus program makes begins with a record of its keys, and `OPEN` compares them. With `KEYCHECK`, the default, other keys give 39; the order of the alternate keys does not count. Who is affected, and how to make an existing file anew: [indexed files and their keys](../../using/indexed-files.md).
  - With `NOKEYCHECK` that `OPEN` gives 00, and `READ` or `START` with `KEY` gives 39 for a key which is none of the file. Object COBOL 4.1, Net Express 3 and Server Express 2.0 give 39 at `OPEN` already; Net Express 4.0 and 5.0, which have no page of the directive, are as Net Express 5.1. Another record key is refused where a statement uses it without naming it, as the page does not tell what comes then: the point `URR055` of [behaviour no manual settles](../../unspecified-behaviour.md), which no level accepts.
  - `NOKEYCHECK` lets a program name only some of the alternate keys of a file (mgfile of Server Express 4.0 SP2). The file keeps the others, with their order and uniqueness.
  - A file without the record (made by an older version, another dialect or another tool) does not tell its keys: only keys which its records contradict are found, such as one value twice in a key without `DUPLICATES`. That is 39, and with `NOKEYCHECK` refused (`URR055`), also for `USING` of `SORT` and `MERGE`.
  - `run`, compiled programs and Java do the same. `$SET` can have it anywhere, here between programs.
- `SWITCH-TYPE"2"` (HRCDRHCDIR6V): the switches of ISO 2002, which all programs of the run unit share.
  - What A sets, B sees when A calls it; what B sets, A sees when B comes back; programs which were active when A ended see what A set.
  - "If A ends before B is called, what A changed is lost", and the page does not tell what is left: `run` refuses a program called after A ended when it reads a switch which A set last.
  - Java and compiled programs refuse `SET` of a switch with it where the run has more than one program. `"3"` stays refused; `DIALECT"BS2000-OFFLOAD"`, which sets `"2"`, stays refused for its other directives.
- `STICKY-LINKAGE"2"` (HRCDRHCDIR6S): a call keeps the links of all records of the `LINKAGE SECTION`, also of parameters which it does not pass, unless the program is in its initial state (its first call, or after `CANCEL`), when they have none.
  - The example of the page "runs to its end": `run` and compiled programs do so. Java keeps the links in the fields of its classes, tested with a call without the parameter.
  - A link kept from a call which passed the parameter `BY CONTENT` is to the copy made for that call, which the page does not describe after it: `run` refuses the call which would keep it, and Java and compiled programs refuse such a program before the run where a copy can reach it.
  - `$SET` only before the first program ("Initial").
- Tests:
  - `micro_focus_run_time_directives_t0216` in options.rs and the rows of mf_directives.rs;
  - `unchecked_keys_hrcdrhcdir3z` in cobaltite-runtime keyed.rs;
  - interp mf_run_time_directives.rs: `comp_without_value_overflow_hrcdrhcdir1z`, `iso_switches_hrcdrhcdir6v`, `sticky_linkage_2_hrcdrhcdir6s`, `key_check_hrcdrhcdir3z`;
  - `run_time_directives_t0216` in cobaltite-java micro_focus.rs;
  - cobaltite-cli compile.rs: `comp_and_iso_switches_are_not_supported` and the programs `sticky-linkage-2-mf.cbl` and `nokeycheck-mf.cbl`.

**Report pages and Initial directives.** `RWHARDPAGE` is accepted, and a directive whose page allows it only before the first line of COBOL code is refused after it, also where it changes nothing.

- `RWHARDPAGE` (HRCDRHCDIR5T): after the last line of a page the report writer writes a form feed in place of the empty lines up to the end of the page, so the next page goes on as for COBOL 85. `NORWHARDPAGE` is the default.
  - After a full page too: the page sets no condition on its first sentence.
  - `TERMPAGE`, the default, still fills the last page with empty lines up to its end (HRCDRHCDIR6Y). The form feed of `RWHARDPAGE` readies the paper for the next page, and the last page of a report has none; `TERMPAGE` is the page about the last page.
  - The note on `CODE IS` does not apply: the `CODE` clause is refused here.
- Initial directives: in the pages of Visual COBOL 11.0 whose directive is in `directives/MF.toml`, 135 give "$SET: 最初の行" (125) or "初期" (10), the same in the Japanese books of Visual COBOL 11.0 and Enterprise Developer 11.0. Both stand for Initial, which means only in a `$SET` before the first line of COBOL code (HRCDRHCDIR0X, the key to the directives).
  - All pages of the 11.0 books with an Initial word number 183 in the Japanese book of Visual COBOL 11.0 (161 `最初の行`, 21 `初期`, 1 `INITIAL`) and 180 in that of Enterprise Developer 11.0 (158, 21, 1 `INITIAL`). `tools/mf-manuals/set-words.py` yields 182 unique VC-11.0 names (161/20/1), 181 in Visual COBOL 11.0 Japanese and 178 in Enterprise Developer 11.0 Japanese.
  - Such a directive between programs or in a program is refused with its page and the words of that page, also its default, its `NO` form and a hyphenated name (`$SET TERMPAGE`, `NOALTER`, `NO-SOURCETABSTOP`).
  - Directives with "$SET: 任意" stay allowed anywhere (`KEYCHECK`, HRCDRHCDIR3Z).
  - `DBSPACE` and `NODBSPACE` by version: their page has "$SET: 任意" in 2.1 to 2.3, "初期" in 2.3 Update 1 to 4.0 and "最初の行" from 5.0 (HRCDRHCDIR2J of each).
    - The older books also allow them anywhere: "$SET: Any" in cyadir of Object COBOL 4.1 (level 10) and Server Express 2.2 SP1 (level 11), "$SET 任意の行" in that of Server Express 4.0 SP2 (level 12). Levels 13 to 15 take what 12 and 16 both have.
    - With `MF:VC-2.1` to `MF:VC-2.3` and the levels up to 17 they are taken between programs and in a program.
    - In a program they count for what is compiled after their `$SET` (HHBUCHCOMP08 of Enterprise Developer 2.3). The `VALUE` of each later data description and each later statement take the DBCS space of that setting, for `SPACE` and for padding; what is before the `$SET` keeps the setting before it.
      - A GLOBAL item of a program around, used in a nested program, takes the setting of the statement which uses it.
      - A level 88 of a DBCS item is refused where DBSPACE differs between its entry and the statement which uses it, in a condition and in `SET ... TO TRUE`. No page tells whether the DBCS space of its values is that of the entry or of the statement. It is the point `UNC019` ([unspecified-behaviour.md](../../unspecified-behaviour.md)): `unguaranteed` takes the statement's DBCS space, with a warning.
      - `NCHAR`-edited items with `B` stay refused at each statement with `NODBSPACE`, also after a later `$SET`.
      - Tests: `dbspace_later_set_hhbuchcomp08`, `dbspace_later_set_move_to_alphanumeric_hhbuchcomp08`, `dbspace_later_set_convspace_hhbuchcomp08`, `dbspace_later_set_nchar_edited_b_refused_hhbuchcomp08`, `dbspace_later_set_nested_global_hhbuchcomp08` and `dbspace_later_set_level_88_hhbuchcomp08` in micro_focus_dbcs.rs of cobaltite-interp; compiled: `dbspace-later-set-mf.cbl` and `dbspace-later-set-nested-mf.cbl`.
      - Java has no DBCS items and refuses them in any case.
    - With `MF:VC-2.3-U1` and later, and `MF:LEVEL-18`, which stands for 2.3 Update 2, they are refused after the first line of COBOL code, with the word of the page.
    - Test: `micro_focus_dbspace_set_anywhere_until_2_3_hrcdrhcdir2j` in options.rs.
  - `ARITHMETIC` in `$SET` depends on the version. Where its page does not let it be there, a value which changes how expressions are evaluated is refused in any `$SET`: give it with `--directives`. One which changes nothing, such as the default `"MF"`, is taken with the warning `PRT003`.

    | Version | `$SET` | Page |
    | --- | --- | --- |
    | Object COBOL 4.1 and before | No | cyadir; System Reference of 1994 |
    | Server Express 1.0 to 5.1, Net Express 3.0 to 5.1 | No | cyadir of Server Express |
    | Level 13 | No, as levels 12 and 14 | none here |
    | Level 14, REUZE Developer 6.0d | No | rhcdir1a |
    | Level 15, Studio Enterprise Edition 6.0 SP1 | No | HRCDRHCDIR1A |
    | 2.1 | Initial | HRCDRHCDIR1A |
    | 2.2, 2.2 Update 1; levels 16 and 17 alone | No | HRCDRHCDIR1A |
    | 2.2 Update 2 and later | Initial | HRCDRHCDIR1A |

    Tests: `micro_focus_arithmetic_not_in_set_cyadir_hrcdrhcdir1a` in options.rs, `arithmetic_in_set_cyadir_hrcdrhcdir1a` in cobaltite-semantics.
- Tests: `micro_focus_late_initial_directives_t0217` in options.rs and the row of `RWHARDPAGE` in mf_directives.rs; `hard_pages_of_micro_focus` in interp reports.rs; the same pages in Java (`hard_pages_of_micro_focus_hrcdrhcdir5t` in cobaltite-java reports.rs) and compiled (`rwhardpage-hardpg1-mf.cbl`, `rwhardpage-hardpg2-mf.cbl`).
- `DBSPACE"MIXED"` (HRCDRHCDIR2J) is accepted from 2.3 Update 1 on, see "National and DBCS items of Micro Focus". `DIRECTIVES-IN-COMMENTS` is accepted, see "Directives in comment lines", and `SPZERO`, see "SPZERO".

**Directives in comment lines.** `DIRECTIVES-IN-COMMENTS` is accepted: while it holds, a comment line with an asterisk in column 7 whose first thing after the asterisk is `$SET` is read as that `$SET`.

- The page: "$SET can appear anywhere on a line, provided it is the first thing on the line. However, if this directive is set, the $SET statement is processed even if the line is a comment line (asterisk in column 7)" (cyadir of Object COBOL 4.1; the same in HRCDRHCDIR2S of Visual COBOL 8.0 and 11.0 and in Server Express 4.0 SP2).
- `NODIRECTIVES-IN-COMMENTS` is the default, and no `DIALECT` sets it. "$SET: 任意": it counts from outside the source, from a `$SET` before the line (one after the line does not count for it), also from a `$SET` in a comment line, and in copybooks.
- Taken: spaces between the asterisk and `$SET`, a sequence number in columns 1 to 6, lower case, an inline comment after it, fixed and variable format. Between a continued line and its continuation the line is what a `$SET` line there is.
- Left as comment lines: `*>` and any other text before `$SET`, which then is not the first thing on the line; `$IF`, `$DISPLAY` and other directives, which are no `$SET`.
- Refused while it holds, as the page names no other comment line: a `$SET` first in a comment line with `/` in column 7, or with `*` or `/` in column 1 of free format. A program with one is not executed; an analysis warns of it.
- Tests: `directives_in_comments_hrcdrhcdir2s` in cobaltite-parser micro_focus.rs and in options.rs, `set_in_a_comment_line_hrcdrhcdir2s` in cobaltite-grammars directives.rs, the row of mf_directives.rs.

<a id="level78-prec"></a>
**`LEVEL78-PREC` (chq1747658133654, 11.0 and 12.0).** The operators in the `VALUE` of a level 78 have the order of arithmetic expressions; the default `NOLEVEL78-PREC` takes them strictly from left to right. `run`, compiled programs and Java do both.

- The order (3vJulV6IiNNG6rwOOvyK~w): `**`, then `*` and `/`, `+` and `-`, `B-AND`, `B-XOR`, `B-OR`; those alike from left to right, parentheses first. The numbers stay integers, so `7 / 2 * 2` is 6.
- "$SET: Any": each level 78 has the setting of the `$SET` lines before it.
- `AND`, `OR`, `EXCLUSIVE OR` or `NOT` beside another operator, or an operator after the operand of `NOT` (`6 AND NOT 3 AND 5`), is refused where the constant is used, as no page ranks them: the point `UDT059` ([what to do](../../using/directives.md#operators-of-level-78-with-level78-prec)).
- Before 11.0 both forms are refused, as those versions have no such directive.
- Tests: `level_78_*` in interp micro_focus.rs, `level_78_in_normal_order_chq1747658133654` in cobaltite-java micro_focus.rs, `level-78-order-mf.cbl` in cobaltite-cli compile.

**SPZERO (HRCDRHCDIR64).** `cobaltite run` takes a space in a numeric item of `USAGE DISPLAY` as the digit 0 where a statement compiled with `SPZERO` uses the item's value; the bytes stay spaces. What no manual tells ends the program when it meets spaces. The search is in [evidence.md](../../evidence/micro-focus.md#micro-focus-spzero-t0227-2026-12-22).

- Taken as zeros: arithmetic operands (User Guide chapter 15 of Micro Focus COBOL for UNIX; old KB 3871 "calculations"), numeric comparisons, also with `ZERO` (DG/UX `changes.html`; KB 3871 "IF statements"), and a `MOVE` to a numeric or numeric-edited item (KB 3871 "MOVEs").
- Each space is a 0, also among digits (`"1 2"` is 102), as Visual COBOL 3.0 to 11.0 and Server Express 5.0 have it; Server Express 2.0.11 SP1 to 5.1 speak only of an item of all spaces, and the later pages win.
- Unchanged: `DISPLAY` and `STRING` show the spaces (KB 3871), `ACCEPT` stores what it gets, a group `MOVE` copies the bytes.
- Other usages, such as `COMP-3`, still end with error 163: their results are "unpredictable" (User Guide chapter 15).
- Refused when an item with spaces meets them, as no page tells: a `MOVE` to an item which is not numeric, a comparison with characters or a figurative constant other than `ZERO` (`IF N = SPACES`), the class `NUMERIC`, a space where the sign is a character of its own, and `XML GENERATE` or `JSON GENERATE`.
- Per statement: the page has "$SET: Any" and Phase Both, so each statement has the setting of the `$SET` lines before it in the source, up to `NOSPZERO`, not that of the statement which performed it. A statement compiled without it keeps run.invalid-zoned, also for data passed from a program with it. No page speaks of such mixed run units; this follows from Phase and $SET.
- `RM` does not set it (cgrmsc of Server Express 4.0 SP2); every `DIALECT` sets `NOSPZERO` (HRCDRHCDIRB0 to BC). `NORM` keeps it as the Visual COBOL 11.0 list of `NORM` has it (HRCDRHCDIR5R); cgrmsc of Server Express 4.0 SP2 also resets `NOSPZERO`, which matters only after `SPZERO` and `RM`.
- Java and compiled programs refuse a program with `SPZERO`. JVM COBOL of Micro Focus rejects `SPZERO` with `HOST-NUMMOVE` or `HOST-NUMCOMPARE`, native COBOL allows it (HRCDRHCDIR64); `run` does as native COBOL, and refuses a `MOVE` or comparison of an item with spaces under both.
- Tests: `spzero_*` and `directive_pages` in interp micro_focus.rs; the SPZERO lines of `micro_focus_directive_pages` in options.rs; `spzero_refused_hrcdrhcdir64` in cobaltite-java micro_focus.rs; `spzero_is_not_supported` in cobaltite-cli compile.rs.

**Switches of each program (SWITCH-TYPE, HRCDRHCDIR6V).** With Micro Focus each program has switches of its own, as SWITCH-TYPE"1", the default, has it:

- A program starts with the switches as the run started, at its first call and after a `CANCEL`.
- What it sets it keeps for its next call; other programs do not see it.
- `SWITCH-TYPE"2"` (ISO 2002) shares them, see "Run-time directives, second batch" above. `"3"` (BS2000) is refused.
- `run` does this. `java` and `compile` keep one set for the run, so they refuse `SET` of a switch where a run has more than one program.
- Other dialects keep one set of switches for the run, as before.

## FLAG of Micro Focus and the icons of the boxes

In strict mode, `FLAG"OSVS"`, `FLAG"DOSVS"` or `FLAG"VSC2"` with `FLAGAS"S"` or `"E"`, which `DIALECT"OSVS"`, `"DOSVS"` and `"VSC21"` to `"VSC24"` set too, report syntax which the manual boxes for other dialects, as `EVALUATE` or `BY VALUE` of `CALL` for OS/VS COBOL (HRLHLHNOTN), in all four divisions, the report writer, intrinsic functions, and `LEADING` and `TRAILING` of `COPY` and `REPLACE`, also what is left out, as the environment division. A later `DIALECT"MF"` or `DIALECT"ANS85"` ends an earlier `FLAG` and `FLAGAS`, as their pages have `NOFLAG` and `NOFLAGAS` (HRCDRHCDIRB7, HRCDRHCDIRB0).

- What is left out is reported at the word before it, as a missing period, or at the first word of the source.
- What is checked is the source with its copybooks in it, so a header left out before a `COPY` is reported unless the copybook has it; only when the copybook is not found is that not known, and then the missing copybook is reported instead.

`FLAG"ANS85"`, `"COBOL370"`, `"OS390"`, `"ENTCOBOL"`, `"ISO2002"` and `"MF"` with `FLAGAS"S"` or `"E"` report by the icons on the boxes (HRLHLHNOTN):

- ANS85 has what has the icon `ANS85`.
- COBOL370 has that, `VSC2` and `COB370`, OS390 also `OS390`, ENTCOBOL also `ENT`.
- ISO2002 has `ANS85` and `ISO2002`.
- MF has all, as "developing solely for your COBOL environment you can use any feature" (lrfrnt of Net Express 4.0), so it reports nothing of the boxes.
- `FLAG"ANS74"` reports all that is boxed, as what has no box is of the standard of 1974.
- `FLAG"BS2000"`, `"MVS"` and `"SAA"`, which the page of FLAG names too (HRCDRHCDIR39 of Visual COBOL 8.0 and 11.0, the same in both), report nothing: no icon stands for them, and the manual does not say what they flag.

So `UNEQUAL` is reported for all but MF, `BY VALUE` of `CALL` for ANS85 and ISO2002, and `SET ... TO FALSE` for ANS85, COBOL370 and OS390.

Each mark of the grammar has the icons of its box, or of the line of icons over its page; some were found in other versions (inline `PERFORM` boxed in Object COBOL 4.1, `END-UNSTRING` in the diagram of HRLHLHPDFC0B). Four marks have none, so what they mark is not reported for these: `VOLATILE` of a data description entry and `INITIALIZE ONLY`, which no version boxes, and `END-DELETE` (two marks), of which only a rule has the icon `ANS85`; Enterprise Developer and Visual COBOL 3.0 to 11.0, Net Express 3.0 to 4.0, Server Express 1.0 to 5.0 and Object COBOL 4.1 were searched.

Boxes which had no part of the grammar of their own have one now, with their icons:

- The literal which names a copybook or a library in `COPY` (`OSVS`, `VSC2`, `XOPEN`, `MF`) and `SUPPRESS` (`OSVS`, `VSC2`, `MF`).
- `ZEROS` and `ZEROES` of `BLANK WHEN` (GUID-BAE7479C, HRLHLHPDF404).
- `OCCURS` with `DEPENDING` and without a lower bound, and `INDEXED BY` more than once.
- `COMP-5` and `COMPUTATIONAL-5` (GUID-2A637728).
- `GOBACK` (HRLHLHPDF912IMG, the same image in 14 versions; `GIVING` has `MF` alone).
- Sentences before the first paragraph of the procedure division or of a section (`ISO2002` too).
- The header `ID` of every unit (HRLHLHPDFX01).
- A function name in place of a mnemonic name after `ACCEPT ... FROM` or `DISPLAY ... UPON`, that is a name which `SPECIAL-NAMES` does not define, told from the rest of the program as the grammar takes both as one name (`OSVS`, `VSC2`, `MF`).

All of these have `OSVS`, `VSC2` and `MF`, so they are reported for ANS85 and ISO2002, and the sentences before the first paragraph for ANS85 alone.

Boxes whose icons are not followed, or which only `FLAG"ANS74"` reports:

- `COMP` and `COMPUTATIONAL` have the same box as `COMP-5`, but the standards of 1974 and 1985 have them, so the box is taken as a mistake and they have no mark.
- `RETURNING` in the header of the procedure division has no mark either: the icons of its box (GUID-429DB6B2, the same image in all 18 versions with it) read `RM`, `ENTCOBOL`, `VSC2`, `OSVS`, `OS390` and `MVS`, which are not the icons of the legend.
- Leaving out the configuration section, `SOURCE-COMPUTER` or `OBJECT-COMPUTER`, or the entry of either, is boxed `ANS85` and `OSVS` (GUID-D063F048, HRLHLHPDF203IMG, HRLHLHDEBU01IMG), and `THEN` after the condition of `IF` `OSVS` and `ANS85` (GUID-49AC93D0); all of these dialects have `ANS85`, so only `FLAG"ANS74"` reports them.
- It reports `GO TO` without a procedure name, which waits for an `ALTER`, too: its box has `ANS85`, `OSVS`, `VSC2`, `COB370` and `ENT` (HRLHLHPDF913IMG). The standard of 1974 has that form too, but FLAG follows the boxes, and the notation puts in a box all that is not of that standard.

Of the 953 rows of `reference/micro-focus/boxes/boxes.all.tsv`, the 586 of `marked.tsv` are all the boxes; the other 367 are 13 images which are not syntax and 354 rows of 353 images without a box, all looked at again. Of the 48 boxes there without a mark, these three have one now; the rest got theirs before or are those named in this section as needing none.

Declaratives:

- After `DECLARATIVES`, sentences and paragraphs outside a section have `ISO2002`, `OSVS`, `VSC2` and `MF` (HRLHLHPDF601), so they are reported for ANS85, at the period of `END DECLARATIVES`.
- A declarative section without its header has `OSVS` and `VSC2` (HRLHLHRWRI23); Micro Focus takes it, as it can use any feature, and it is reported for ANS85 and ISO2002 at the period before `USE`.

What the rest of the program tells, below, is reported for these too, by the icons of each box. What syntax reported already holds is not reported again.

- An arithmetic expression as a subscript (`ISO2002`, `MF`; without the `REPOSITORY` paragraph, which has `ISO2002` alone, a name with parentheses is a table).
- A data name after an index name (`MF`).
- A split key in `READ` (`ISO2002`, `MF`) and in `START` (`MF`).
- A procedure pointer in `CALL` (`MF`, `COB370`).
- `NOT INVALID KEY` and `END-WRITE` of a sequential file (`MF`).
- A line sequential file (`MF`, `XOPEN`).
- `RECORDING MODE` of a relative or indexed file (`MF`).
- `EXTERNAL`, `DYNAMIC` and `FILE STATUS` of a sort file (`MF`).
- `RECORDING MODE`, `DATA RECORDS` and data names in `LABEL` of a report file (`OSVS`; `OSVS` and `MF`; `OSVS`).

Other single cases:

- A relative subscript of a data name has `ANS85` (GUID-651DDF89), which all of them have.
- `ID` for `IDENTIFICATION`, in a program or in another unit, is reported for ANS85 and ISO2002 alone: its box has `OSVS`, `VSC2` and `MF` (HRLHLHPDZ113IMG, GUID-B2F1DD02, HRLHLHPDFX01).
- `COMMAND-LINE`, `ARGUMENT-NUMBER` and `ARGUMENT-VALUE` after `ACCEPT ... FROM` are reported for OSVS, DOSVS and VSC2 and have `MF` and `XOPEN`: the box of a function name there has `OSVS`, `VSC2` and `MF`, but these names are not in the table of the function names of OS/VS COBOL and VS COBOL II (HRLHLHPDF205), and their rules have `MF` and `XOPEN` (HRLHLHPDF801).
- So are `ARGUMENT-NUMBER`, `COMMAND-LINE`, `ENVIRONMENT-NAME` and `ENVIRONMENT-VALUE` after `DISPLAY ... UPON`, whose rules have `MF`, or `MF` and `XOPEN` (HRLHLHPDF80D).
- `THREAD-LOCAL` of a file description has `MF`, as its own page (HRLHLHPDF40O), format 3 and its rules have, though the diagram of format 1 shows `ANS85` (the same image in all versions).
- `PASSWORD` is taken by Micro Focus with `OSVS`, `DOSVS` or `VSC2` also where its box, after a record key, does not put it, as it is a comment there (HRLHLHPDF209).

As `FLAG"SAA"`, `"MVS"` and `"BS2000"` have no icon and no manual has `FLAG"XOPEN"`, these with `FLAGAS"S"` or `"E"` are refused.

## FLAGSTD, FLAGMIG and FLAGCD of Micro Focus

`FLAGSTD`, which flags what is not of the given levels and optional modules of the standard of 1985 and, with `O`, its obsolete elements (HRCDRHCDIR3E), changes nothing as long as its flags are not errors, as with `DIALECT"ANS85"`, which sets it with `NOFLAGAS`.

A `DIALECT` after `FLAGSTD` ends it where its list has `NOFLAGSTD`:

- From level 12 on all lists have it but those of ANS85, which sets its own, ACU, RM, SAA1 and SAA2 (HRCDRHCDIRB1 to BC, GUID-890698BF; GUID-04C1CFF2, GUID-FFB75D4D).
- At level 11 only MF, BS2000, BS2000-OFFLOAD and ISO2000 have it (cyadir of Server Express 2.2 SP1).
- The same holds for `PROGID-COMMENT`, `COMS85` and the directives which reserve words: a `DIALECT` changes those which its list names in the version, and leaves the others.

`FLAG` and `FLAGSTD` together are refused with `FLAGAS"S"` or `"E"`, where both hold once all the directives before the program are read, so a later `NOFLAG` or `NOFLAGSTD` ends the pair; the reason is that "only one can be used" (HRCDRHCDIR3E). So `DIALECT"ANS85" FLAG"ANS85" FLAGAS"S"` needs `NOFLAGSTD`. Without `FLAGAS"S"` or `"E"` the pair changes nothing.

With `FLAGAS"S"` or `"E"` and the high subset, `FLAGSTD"H"`, it reports by marks taken from the standard itself (ANSI X3.23-1985: the tables of the elements of each module and the list of obsolete elements in Appendix C):

- The Report Writer without `R`.
- The Debug module without `D1`, and `USE FOR DEBUGGING ON ALL REFERENCES OF`, its level 2, without `D2`.
- Segment numbers without `S1`, and `SEGMENT-LIMIT` without `S2`.
- With `O` the obsolete elements (the paragraphs `AUTHOR` to `SECURITY`, `MEMORY SIZE`, `RERUN`, `MULTIPLE FILE TAPE`, `LABEL RECORDS`, `VALUE OF`, `DATA RECORDS`, `ALTER`, `ENTER`, `GO TO` without a procedure name, `REVERSED`, `STOP` with a literal, and the Segmentation and Debug modules).
- What is no part of the standard, which the manual boxes without the icon of ANS85, as statements before the first paragraph or a second program in the source.
- Micro Focus has the Communication module up to level 12 (see [communication.md](../../execution/communication.md)); its elements are reported without `C1`, and those of level 2, as `ENABLE`, `DISABLE`, `PURGE` and `RECEIVE SEGMENT`, without `C2`, and the `KEY` phrase of `ENABLE` and `DISABLE` with `O`.
- Obsolete elements which are no syntax of the grammars are not reported: the substitution of double characters, `ALL` literals with numeric items, debugging lines and `DEBUG-ITEM`.

With the intermediate subset, `FLAGSTD"I"`, it reports the level 2 elements of the required modules too:

- Arithmetic expressions, `AND`, `OR` and `NOT` between conditions, sign conditions, qualification, reference modification, `ALL` before figurative constants and literals, entries of level 66 and 88, `OCCURS` with `DEPENDING` or `KEY`, `ACCEPT FROM`, `COMPUTE`, `CORRESPONDING`, `DISPLAY UPON` and `WITH NO ADVANCING`, `DIVIDE REMAINDER`, `EVALUATE`, `INITIALIZE`, `INSPECT CONVERTING`, `PERFORM VARYING` and `WITH TEST`, `SEARCH`, `SET` to `TRUE`, `STRING`, `UNSTRING`.
- Nested programs, `END PROGRAM`, `COMMON`, `INITIAL`, `EXTERNAL`, `GLOBAL`, `CALL` of an identifier, `BY REFERENCE`, `BY CONTENT`, `ON OVERFLOW`, `ON EXCEPTION`, `CANCEL`.
- `OPTIONAL`, `RESERVE`, `PADDING`, `RECORD DELIMITER`, dynamic access, alternate keys, `SAME RECORD AREA`, `LINAGE` and `LINAGE-COUNTER`, `BLOCK` and `RECORD VARYING` with a range, `CLOSE` and `OPEN` with `NO REWIND`, `LOCK` or `REMOVAL`, `OPEN EXTEND`, `READ NEXT`, `READ KEY`, `START`, `USE` on more than one file or on `EXTEND`, `WRITE` with a mnemonic name or `END-OF-PAGE`.
- `COPY` with a library or `REPLACING`, and `REPLACE`.
- An element of more than one module, as `RECORD VARYING`, which is of level 2 in Sequential, Relative and Indexed I-O and of level 1 in Sort-Merge, is reported only if the string has none of them, as the grammars do not know the organization of the file.
- Rules of level 1 which only limit counts or meanings are not reported: three levels of subscripts, one operand in the phrases of `INSPECT`, one transfer of `ACCEPT` and `DISPLAY`, the de-editing of `MOVE`, nested `REDEFINES`, only imperative statements in `IF`, and the continuation of words.

With the minimum subset, `FLAGSTD"M"`, it reports what is only in the modules which that subset lacks, besides the level 2 elements:

- `ORGANIZATION RELATIVE` and `INDEXED`, `RELATIVE KEY`, `RECORD KEY`, random access, `DELETE` and `INVALID KEY` of Relative and Indexed I-O.
- Sort-merge file descriptions, `SAME SORT AREA`, `SORT`, `MERGE`, `RELEASE` and `RETURN` of Sort-Merge.
- `COPY` of Source Text Manipulation.

A string which is not one of `M`, `I` and `H`, with at most one level of each optional module and `O`, is refused.

The other directives of flagging:

- `FLAGMIG` gives warnings only (HRCDRHCDIR8Q).
- `FLAGCD`, which flags settings of directives that conflict with the dialect of `FLAG`, is in the books of directives of Object COBOL 4.1 and Server Express 1.0 to 4.0 SP2, of levels up to 12, but not in those of Reuze 6.0d or in the contents of Enterprise Developer and Visual COBOL 5.0 to 11.0; how it is taken at each level is told below.

Formats 2 to 4 of `COPY`, the syntax of Hitachi and of Fujitsu, which Enterprise Developer and Visual COBOL have from 5.0 on (HRLHLHCOMP02), have no box and no icon in any version, so no dialect of `FLAG` reports them; 3.0 and 4.0, Net Express 3.0 to 4.0, Server Express 2.0 to 4.0 and Object COBOL 4.1 have format 1 alone. Search record in [evidence.md](../../evidence/micro-focus.md#mf-copy-formats-icons).

## Directives of each level of Micro Focus

Which directives a level of Micro Focus has is taken from its books. A level has what one of its products has. With `--dialect MF:LEVEL-n` below 24, a directive which is given, in `$SET` or from outside the source, and which the books of that level do not have is refused, and the reason names the books. 213 directives are not in all of them (`crates/cobaltite-rules/directives/MF.toml`), as `DPC-IN-DATA`, from 6.0 (level 21) on, or `INITPTR`, `ACU` and `RTNCODE-TYPE`, which are in no book up to level 12. `MF` and `MFLEVEL` are older names of `LANGLEVEL`, which it still allows.

`LANGLEVEL` (HRCDRHCDIR4E of Visual COBOL 11.0) names the products of each level:

| Level | Products |
| --- | --- |
| 12 | Net Express 4.0 to 5.1 and Server Express 4.0 to 5.1 |
| 13 to 18 | Net Express 5.1 WS2 to Visual COBOL and Enterprise Developer 2.2 Update 2 |
| 19 | their 3.0 and 4.0 |
| 20 | 5.0 |
| 21 | 6.0 and 7.0 |
| 22 | 8.0 and 9.0 |
| 23 | 10.0 |
| 24 | 11.0 |

The books of each level:

- Up to level 12 the books are those of the directives of Object COBOL 4.1 and Server Express 1.0, 2.0, 2.2 SP1 and 4.0 SP2 (cyadir, by the heading of each directive, 317 names).
- For levels 16 to 19 the lists of the directives (HRCDRHCDIR0W) on amc.rocketsoftware.co.jp are used: of Enterprise Developer 2.1 and 2.2 for 16, of 2.2 Update 1 for 17, of 2.2 Update 2 and 2.3 for 18, and of Visual COBOL and Enterprise Developer 3.0 and 4.0 for 19.
  - These lists leave some directives out, as all the IL directives up to 2.2 Update 1 and `DISPSIGN` in 4.0 (new there by the Cumulative Changes of 12.0, p. 63, so not in 3.0), so a directive whose own page (its ID in Visual COBOL 11.0) is on the site of one of these products counts for its level as well; 101 directives with such an ID were looked up so.
  - A directive which the lists of changes (Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0) name as new in a product later than the one whose list is there counts from that product: `NATIONAL`, `COMMAND-LINE-LINKAGE` and `EBC-COL-SEQ` from 2.3 Update 2 (p. 72), of level 18.
  - So `ILPARAMS` is refused at 16 and not at 17, `EOF-1A` at 17 and not at 18, `DISPSIGN` at 18 and not at 19, and `TRUNCALLNAME`, of the books up to level 12, is in the lists of 2.1 to 2.3 but not in those of 3.0 and 4.0.
- For levels 20 to 24 the contents (`mf-toc.html`) of Visual COBOL and Enterprise Developer of these versions, and for 24 also the pages of its directives. At level 24 and without a level the directives are those of these pages, which tell themselves what is not supported.
- Of levels 13 to 15 (Net Express 5.1 WS2 to 6.0 SP1, Visual COBOL R1) no list of the directives is here: the books of Net Express 3.0 to 6.0 and Server Express 4.0 to 6.0 here have none, but for Server Express 4.0 SP2 of level 12 (search record in [evidence.md](../../evidence/micro-focus.md#mf-directives-13-15)). So for these three levels the directives are inferred from the two ends: a directive is taken to be there if the books up to level 12 and the lists of level 16 both have it, and is refused otherwise, with a reason which says that it is so inferred.
- What `DIALECT` and the like set is not checked so, as their lists are those of the pages of 11.0.

`FLAGCD`, which with `FLAG` flags the directives in conflict with that dialect, is such a directive of levels up to 12:

- The books of the directives of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1 (cyadir) have it, and so does that of Server Express 4.0 SP2 (cyadir of its Japanese manual on the mirror of Rocket). There it changes nothing, unless it makes errors of these flags with `FLAG`: the severity `S` or `E`, or none with `FLAGAS"S"` or `"E"`. That is refused, as the page does not list which settings conflict.
- The contents of Visual COBOL and Enterprise Developer 5.0 to 11.0 and the 430 pages of the directives of 11.0 (HRCDRHCDIR01) do not have it, so it is refused from level 20 on and without a level.
- The list of the directives of Enterprise Developer 2.1 and 2.2 (HRCDRHCDIR0W) has it, those of 2.2 Update 1 to 4.0 do not: so at level 16, and at 13 to 15, which are taken to have what 12 and 16 both have, it is taken as at level 12, and at 17 to 19 it is refused.

## Other directives of Micro Focus

Directives which find sources and copybooks, which give warnings, or which are for precompilers and files not done here (the pages of Visual COBOL 11.0):

- `COPYSEARCH` with `"MF"`, `"RM"` or `"RM-EXPANDED"` tells in which folder copybooks are looked for first (see "Where copybooks are looked for").
- `OSEXT` has no effect, as sources are named whole; nor has `SHOWPERFORMOVERLAP`, which only gives the warnings COBCH1663 and COBCH1664.
- `LIBRARIAN` and `PANVALET` are taken at both levels; `-INC` and `++INCLUDE` include their file where they stand, as `COPY` without `REPLACING` does (HRLHLHCOMP0G to 0I; HRCDRHCDIR8W, HRCDRHCDIR93):
  - with `"2"`, the default level, the file is included; with `"1"` the statement is ignored, without a message, in any case;
  - one whose file is not included makes `check` and `run` refuse the program, as a `COPY` without its copybook: without its directive (Micro Focus does not recognise it and gives an error, HRCDRHCDIR8W, 93), a file not found, a keyword not in upper case, no name, an inclusion of itself, and the cases below;
  - the name is the word after the keyword; the rest of the line is a comment;
  - `TRUNCINC` cuts the names of `++INCLUDE`, by default to 10 characters; a value outside 8 to 255 is refused (HRCDRHCDIRCC); it may only be set before the first line of COBOL code ("$SET: Initial", BRiMJM_KwBhc0QKOTiep9A of Visual COBOL 12.0, lEF4ca4sYyeWktZC6C4gow), so a later `$SET TRUNCINC` or `NOTRUNCINC` is refused; a longer name with an extension is not included, as the page does not tell whether the extension is cut;
  - with `INC-FORMAT"PC"`, the default, a period in the name gives the extension and `COPYEXT` is not tried; with `INC-FORMAT"MAINFRAME"` no file is included, as its page does not tell which file a superset.subset name is (GUID-EDF17D22);
  - `++INCLUDE` is taken in column 8, as the Language References have it (HRLHLHCOMP0I; HETE0En8QamYlmViTKEfDA of Visual COBOL 12.0); the pages of `PANVALET` say area A or B (HRCDRHCDIR93; J4cMXaAKOg3eOwXUuYa1dg of 12.0), so `++INCLUDE` in another column, of a comment line or first on a line of program text, is not included and the message names both pages; with `PANVALET"1"` a comment line stays silent; in free format, of which the pages say nothing, it is refused in any column (see [evidence.md](../../evidence/micro-focus.md#micro-focus-include-column)); elsewhere it is no directive;
  - with `PANVALET-INCLUDES-IN-COMMENTS`, the default, `++INCLUDE` from column 8 of a comment line is done too (GUID-5E14B067);
  - `PANVALET` with `LIBRARIAN` gives the warning that the program is not compatible with the mainframe (HRCDRHCDIR93).
- `PREPROCESS(BASIS)` from outside the source turns on the BASIS mechanism, which the preprocessing does: the file is the edit control file, whose `INSERT` and `DELETE` edit the subject program which its first line names (HRLHLHCOMP0C to 0F; VXx5lDb2L5_aJr7hhpO9UQ of Visual COBOL 12.0). In a `$SET` it is refused, as the BASIS statement must be the first line (HRLHLHCOMP0D); without it `BASIS`, `INSERT` and `DELETE` are not taken; before 5.0 it is the point `UDI069`. The rules and the other points: [input](../../using/input/README.md#the-basis-mechanism).
- `DB2` (EXEC SQL as calls of DB2 LUW), `PCOMP` (a program of the user as precompiler), `XMLGEN` (an XML model file for the XML Extensions), `HOSTRW` (files of the report writer with ASA characters), `EXECSQL-FLAG` (EXEC statements checked as the DB2 preprocessor or coprocessor has them) and `ACUOPT` (options of the compiler of ACUCOBOL-GT) are refused with that reason; their defaults `NODB2`, `NOXMLGEN`, `NOHOSTRW` and `NOEXECSQL-FLAG` are accepted.

With `IGNOREEXEC` the EXEC statements of the procedure division are comments (GUID-BD48A3B0 of Visual COBOL 11.0): the parser takes them out of the tree, whether the directive comes from outside the source or from `$SET`, until `NOIGNOREEXEC`. Those of the data division stay. As with the other directives which count for the whole source, it is refused after the start of the first program.

`SOURCETABSTOP"n"` (HRCDRHCDIRCE), from 1 to 255, from outside the source or in `$SET` before the first program, pads each tab with spaces to the next stop, every n columns from the first; the default is `"8"`, that of the command line (the IDE has `"4"`).

- This is done as the lines are read, before the directives and the areas, in place of the tab length and tab stops of the project: the stops decide the areas of fixed and variable format, and a tab in a literal becomes spaces too.
- The stops are counted in bytes of `--encoding`, as the columns are, so a character of two bytes before a tab takes two of the columns up to its stop ([input.md](../../using/input/README.md#the-encoding-of-the-source), [evidence.md](../../evidence/micro-focus.md#mf-tab-stops-in-bytes)).
  - The evidence is indirect (◐): the page gives only "the next specified tab position", the tabs are expanded before the areas are told (GUID-66D06BD6), and the columns are bytes (HRCDRHCDIRCH, HRLHLHINTR01U999).
  - Tests: `tab_stops_count_bytes_of_the_encoding` (apps/cobaltite-cli/tests/input.rs), `tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce` (crates/cobaltite-core).
- The spaces which `ALPHA-LIT-CONT"margin"` adds to a continued literal are counted in the same columns, from the column after the last character of the line through 72.
  - Tests: `literals_continued_after_tabs_hrcdrhcdirce` (crates/cobaltite-interp/tests/micro_focus.rs), `columns_past_the_end_of_the_line_hrcdrhcdirce` (crates/cobaltite-core).
- With `NO-SOURCETABSTOP` a tab is not padded: it is one column, and stays x"09" in a literal, which is what the page has it for.
- A `--tab-length` which differs from the stops of `SOURCETABSTOP` (an explicit 8 too, where `SOURCETABSTOP"4"` is given) and any `--tab-stops` are refused with `--dialect MF` for every command, rather than left without effect.
- The same holds for a project and for the settings of the desktop application and the language server: where the syntax is that of Micro Focus (`dialect = "mf"`, unless `syntax` or the rules name another), a `tab-length` which is not set in `cobaltite.toml` is that of `SOURCETABSTOP` (1 with `NO-SOURCETABSTOP`), so the columns are shown as they are read; one which is set to another value, also in an override, and any `tab-stops` are refused, as is a tab length or tab stops in the settings which differ from them.
- `cobaltite detect` reads with the same tab stops ([dialect-versions.md](../dialect-versions.md#how-detect-decides)). It no longer also tries stops every 4 columns, the default of the IDE only, so that a reading which a build on the command line does not give cannot decide the dialect.
- The Japanese text of the page says that `NO-SOURCETABSTOP` inserts the spaces, which goes against that purpose; the page of Visual COBOL 8.0 says the same, and the older manuals (Net Express 3.0 to 4.0, Server Express 2.0 and 4.0 SP2, Object COBOL 4.1) do not have the directive.

`ALPHA-LIT-CONT"margin"`, the default, keeps the spaces through column 72 in a literal which goes on on the next line, as the standard has it; with `ALPHA-LIT-CONT"CR"` the literal ends at the end of the line, with the spaces which are on it and no others (GUID-134D0D5E of Visual COBOL 11.0, "an emulation of other compilers, such as Fujitsu's").

- Both can be in `$SET` anywhere, and come from outside the source too.
- In fixed format a continued line with text after column 72 is refused with `"CR"`, as the page does not tell whether the literal then goes on to the end of the line; the English pages of Visual COBOL 8.0 and 9.0 and the Language Reference of NetCOBOL 12.2 (1.5.8) tell no more.

`BINLIT"NUMERIC"`, the default, and `BINLIT"BOOLEAN"` (GUID-9B910ADC) tell whether `b""` literals are numbers or booleans, from the directive on. An item of `PICTURE 1` sets `BOOLEAN` from its description on, also for a `VALUE` before its `PICTURE`. As numbers they have their value in base 2 (`b"101"` is 5) wherever a numeric literal may be, with up to 64 digits; where the number of its digits counts, as in `DISPLAY` or a `MOVE` to `PIC X`, and with more digits, they are refused by `UDI083` ([guide](../../using/directives.md#binary-literals-and-binlit)). As booleans they are taken with bit items ([note ²³](README.md)) and in a `MOVE` to alphanumeric items. Whether what an item has set still counts in the next program of the source is not told, so the literals are numbers there again. Tests: `binlit_guid_9b910adc`, `a_number_where_one_is_taken_guid_9b910adc`, `a_number_whose_size_counts_guid_9b910adc`, and the cases MDR-533 to MDR-538.

`CURRENT-DATE"MMDDYY"`, the default, and `CURRENT-DATE"DDMMYY"` (HRCDRHCDIR2C) give the special register `CURRENT-DATE` the form `MM/DD/YY` or `DD/MM/YY`, from the directive on. The register can only be the sending area of a `MOVE` (HRLHLHCLANU020). `"MMDDYYYY"`, the default of Server Express 2.0 and 2.2, and `"DDMMYYYY"` are taken there, also from 4.0 to 5.1, but the `MOVE` is refused by `UDI082` ([guide](../../using/directives.md#the-special-register-current-date)). Tests: the cases MDR-549 to MDR-555, `current_date_elsewhere_hrlhlhclanu020`, `current_date_with_long_years_hrcdrhcdir2c`.

`SOURCE-ENCODING` (GUID-8D8BB85B) and `RUNTIME-ENCODING` (GUID-12D27CD2): the source is read as the project or `--encoding` tells, a file with the byte order mark of UTF-8 in UTF-8 ([input.md](../../using/input/README.md#byte-order-mark)), but alphanumeric data is encoded as the source is by these directives:

- `ANSI` by default (`OEM` with 2.1 to 2.3 Update 1, `MF:LEVEL-16` and `MF:LEVEL-17`: GUID-8D8BB85B of those versions; test `source_encoding_default_until_2_3_update_1_guid_8d8bb85b`), UTF with a byte order mark (which the reader takes away; `run` and the other commands look for it in the file, the language server does not know it), and as `RUNTIME-ENCODING` says if it is given, UTF-8 for any UTF.
- When the two are the same, the bytes of a literal are those of the file.
- When they differ, or the encoding of the source is not known, characters other than ASCII in alphanumeric literals are refused, as the code pages `ANSI` and `OEM` of the system, from which or into which they are converted, are not known here; ASCII is the same in all of them.
- `SOURCE-ENCODING` takes `ANSI`, `OEM`, `UTF8` and `UTF16`, and is refused in `$SET`, which its page does not allow; `RUNTIME-ENCODING` takes `ANSI`, `OEM` and `UTF8`, before the first program.

## More on FLAG of Micro Focus

The rules in the text of the manual which have icons are marked too, where they allow syntax the grammar sees (`tools/mf-manuals/texticon-candidates.sh` sorts them out of `reference/micro-focus/boxes/texticons.txt`, and `tools/mf-manuals/texticon-review.tsv` has the decisions): of 439 sentences which allow or forbid something and lack a dialect of FLAG, 34 are kept. A sentence which forbids something for ANS85 alone makes that a limit of ANS85, of VS COBOL II, for which ANS85 stands, and of all dialects of FLAG which have ANS85, so only MF has it, or the dialects of a sentence which allows it. Reported now are:

- `THEN` for `THAN` (`OSVS`, `MF`; in `START` `MF` alone, HRLHLHPDF60A, HRLHLHPDFC05).
- `= TO`, `> THAN` and `< THAN` (`OSVS`).
- `NEXT SENTENCE` with `END-IF` or `END-SEARCH` (`VSC2`, `MF`; HRLHLHPDF90A, HRLHLHPDFC01).
- The receiving item of `STRING` reference-modified (`MF`, `OS390`; HRLHLHPDFC07).
- Reference modification in `CORRESPONDING` (not ANS85, HRLHLHPDF60U).
- `THEN` or `AND` between two imperative statements (`OSVS`, HRLHLHCPRO01U), which the grammar now takes as such instead of skipping it.
- Statements after `STOP RUN` in the same sequence (`OSVS`, `VSC2`, `MF`; HRLHLHPDFC06).
- `VALUES` in format 1 (`OSVS`, HRLHLHPDF40R).
- `REDEFINES` after other clauses (`MF`) and with a qualified object (`OSVS`; HRLHLHPDF40K).
- `X` literals (`VSC2`, `MF`), `Z` and `H` literals (`MF`) and concatenated literals (`ISO2002`, `MF`, `XOPEN`; HRLHLHCLANU01).
- The period left out after the paragraph names of the identification division and the program name, and a period after each clause of `I-O-CONTROL` (`OSVS`, `VSC2`; HRLHLHPDFX01, HRLHLHPDF20A).
- A literal as the program name (`OSVS`, `VSC2`, `MF`; HRLHLHPDFX02).
- `ADVANCING PAGE` with `END-OF-PAGE` (not ANS85, HRLHLHPDFC0E).
- The header of the environment division left out (`MF`, HRLHLHPDF201).

The other sentences are not marked:

- They name no syntax which the grammar sees (the categories of operands, a context such as the section or the level, what is done when the program runs, explanations).
- Or they are counts (subscripts, qualifiers, `AFTER` phrases, the characters of a `PICTURE`).
- Or they are in the characters of a literal or a `PICTURE` string (the sign of an integer, an odd number of hexadecimal digits, the currency sign) or in listing directives (`SKIP1` without a period, which are taken out before parsing).
- Or they were marked already from their boxes (the divisions and headers left out, `ZEROS` in a sign condition, `GIVING` and `OMITTED` of `CALL`).

By the icons, `FLAG"ISO2002"` reports `X` literals, although the standard of 2002 has them: the only sentence on them has `VSC2` and `MF`.

What the grammar cannot tell is found from the rest of the program:

- A split key (`K` of `RECORD KEY IS K = A B`) in `READ` and `START` (READ format 5, START format 2).
- A procedure pointer as the program of `CALL` (GUID-53ED6D97).
- A data name after `+` or `-` of an index name in a subscript, which a constant of level 78 is not (HRLHLHCLANU045F002).
- For `FLAG"VSC2"` with `VSC2"3"` or `"4"`, the default, `NOT INVALID KEY` and `END-WRITE` of a `WRITE` to a file which is not relative, indexed or line sequential, which only format 3 has (HRLHLHPDFC33IMG; format 4 has them for all).
- A procedure division without its header (HRLHLHPDF602IMG) is reported at the word before it; it is taken only after another part of the program, up to the end of the program, and in fixed and variable format only from a word in area A, the name of a paragraph or section or `DECLARATIVES`; so statements alone, as in a copybook, are no program, and what a division before it could not take is not tried as one.
- A comment entry after the program name, `PROGRAM-ID. P. THIS IS A COMMENT.` (HRLHLHPDFX05IMG; directive `PROGID-COMMENT`, HRCDRHCDIR94), is reported at its first word; it begins in area B with a word which is not `IS`, `AS` or one of the words of the attributes, and ends at the end of the line in free format, or before a word which starts another paragraph or division there, as free format has no area A, and before the next word in area A otherwise (Net Express 3.1, lrpdfx), so `REPLACE OFF.` in area A after it stays a statement. Without `PROGID-COMMENT` a header there is no comment ([sources which execute nothing](../../using/source-units.md#a-header-behind-the-program-name-or-in-a-comment)), and is reported itself in area B, as "It may start in area B" has the icons `ISO2002` and `MF` (HRLHLHCPRO01U984).
- Function names are `C01` to `C12` (HRLHLHPDF205).
- An arithmetic expression as a subscript, as `T(I * 2)`, is reported: with these `FLAG`s no function can be defined (the `REPOSITORY` paragraph, prototypes and definitions are reported), so a name with parentheses after it and without `FUNCTION` is a table (HRLHLHCLANU045F004).
- `NUMVAL-F`, `TEST-NUMVAL`, `TEST-NUMVAL-C` and `TEST-NUMVAL-F` are reported as `ABS` is: their diagrams have no box, but their pages begin with the icons `ISO2002`, `ENT` and `MF` (GUID-5166B535, BDDC067E, 3BEA678D, 65449310 of Visual COBOL and Enterprise Developer 6.0 to 11.0).
- Data names in the `LABEL` clause of the file description of a report are reported for `VSC2`, as their box has the icon `OSVS` alone (HRLHLHRWRI01IMG, the same in all 18 versions here).

With `FLAG"VSC2"`, the level of `VSC2` counts (HRCDRHCDIR76; cyadir of Object COBOL 4.1):

- At level 1 a scope terminator is reported in a statement which has no conditional phrase, as `END-ADD` without `ON SIZE ERROR`; at levels 1 and 2 also `NOT` phrases, `CLASS` and `SYMBOLIC CHARACTERS`, and `ALSO` of `EVALUATE` at level 1.
- `END-IF`, `END-EVALUATE`, `END-PERFORM` and `END-SEARCH` stay at every level: what these statements have are conditional expressions (lrglos of Net Express 3.1), not conditional phrases, whose examples are `AT END` and `ON SIZE ERROR`, and the diagram of `IF` has `END-IF` with the icon `VSC2`.
- Level 4 is the same as level 3: the page of Object COBOL 4.1 and Server Express 1.0 says so, and the table of reserved words has the same words for both. The page in English (Reuze 6.0d, and the help of a COBOL for DOS, found by a web search for the levels of `VSC2`) says the same of the levels.

- [Which options change what programs do](option-effects.md)
