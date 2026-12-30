# Options of Pro*COBOL

English · [简体中文](../../zh/using/input/procobol-options.md) · [日本語](../../ja/using/input/procobol-options.md)

Part of [Describing the input of a program](README.md). Related: [all docs](../../README.md)

The options of Pro*COBOL which change what a program does are given as on its command line:
`--precompiler-option MODE=ANSI`, which can be repeated, or `precompiler-options = ["MODE=ANSI"]` in
`[source]` or in an `[[override]]` of a `cobaltite.toml`. They are only for `sql = "oracle"`, as is
`pro-cobol = "8.0.5"` there, the version whose SQL `--strict` checks (`--sql oracle:8.0.5`, see
[compatibility.md](../../dialects/compatibility/README.md#precompilers)). Those
of the command line come after those of the project, and those of the configuration files of Pro\*COBOL
are below both ([Configuration files](#procobol-configuration-files)). MODE sets the options of its Table 14-1, unless
they are given at the same level or a later one (Pro\*COBOL Programmer's Guide 10.2, 14-3). Without
any, they are those of MODE=ORACLE.

A `cobaltite.toml` can also give the version in `sql`, as the command line does: `sql = "oracle:19"` is `sql = "oracle"` with `pro-cobol = "19"`, in `[source]` and in an `[[override]]`.

- The versions are those of `--sql oracle:V`; another one is refused with the list of them.
- A `pro-cobol` beside it with another version is refused, as the two disagree.
- `kind = "oracle:23"` in the `[database]` of a description is something else: the major version of the server, which CONNECT checks (see [A database for Pro\*COBOL](databases.md#a-database-for-procobol)).

| Option | What it changes |
|---|---|
| `MODE` | ORACLE, ANSI, ANSI14 or ANSI13 (also ISO, ISO14, ISO13) sets the others (Table 14-1). With ANSI and ANSI14 the status variables are `SQLCODE`, `SQLSTATE` or the SQLCA, by which of them are declared, and where, as Table 8-5 says (8-28); what it does not support is refused. With ANSI an open cursor is not opened again (5-11), and a text cut without an indicator is no error (5-5). With ANSI and ISO a prepared statement which is no query has to be prepared again after each COMMIT or ROLLBACK, or the program stops at its EXECUTE ([PREPARE](databases.md#prepare), `USQ127`). |
| `CLOSE_ON_COMMIT` | YES: COMMIT and ROLLBACK close all cursors without WITH HOLD (5-11, 14-11). |
| `CWH_SQL99` | From 11.2 on. YES, the default: ROLLBACK closes cursors WITH HOLD too; NO keeps them open, as all releases before 11.2 do (Programmer's Guide 11.2, What's New xxvii, E-18; 26, Table 14-2, E.14). COMMIT is not changed. Refused for an older release, and in `EXEC ORACLE OPTION`, as it is a "command-line option" (11.2, E-18). Tests `cwh_sql99_values`, `cwh_sql99_rollback_closes_held_cursor`. |
| `DECLARE_SECTION` | YES: only items in a Declare Section are host variables (2-15, 14-13). So a name in an SQL statement is looked for only among those: an item of the same name outside one neither makes it ambiguous nor, in a nested program, hides a GLOBAL one of the program around it (2-17, 2-18). A name which several host variables have is refused, as Pro\*COBOL refuses it with PCB-00224 "Ambiguously referenced variable": it has to be qualified as `GROUP.ITEM` (4-17, 4-18; the same in every Guide from 8.0.5 to 26). With NO, the default, all items count. The parameters of `WHENEVER ... DO CALL` are no host variables: they are looked for as in COBOL, with YES too. |
| `END_OF_FETCH` | 100 or 1403: the `SQLCODE` when there is no row (14-14). `not-found` of the description wins. |
| `DYNAMIC`, `TYPE_CODE` | ANSI: for the descriptors of ANSI dynamic SQL (10-9). |
| `UNSAFE_NULL` | YES: a NULL without an indicator leaves the host variable as it was, which is then not known (5-4, 14-30): the program goes on, and stops where it looks at it, also with PICX=VARCHAR2. Use `NVL` for the column in the query, or give an indicator. Only with MODE=ORACLE. |
| `VARCHAR` | YES: a group of two items at level 49 is a VARCHAR; NO is the default, and it is then two host variables (4-21, 14-31). |
| `ASSUME_SQLCODE` | YES: with MODE=ANSI or ANSI14, `SQLCODE` is a status variable also outside the Declare Section, and has to be declared (Table 8-6 on 8-29). Not with DECLARE_SECTION=NO (8-28). |
| `DBMS` | V7 or V8: a text cut without an indicator is no error (7-4). So too in a host table without an indicator table: each row is cut, with SQLWARN1. With the release 8.0 that stops with ORA-01406 (8.0.5, 10-6), which is refused, not yet done. |
| `PICX` | CHARF, the default, sends a `PIC X` host variable with its trailing blanks, also one of only blanks, and through a database as a CHAR of the size of the item, which Oracle compares blank-padded with a CHAR and nonpadded with a VARCHAR2; the elements of a host table go so too, each a CHAR of its size, which a block gets in a table of CHAR of the bytes of the element (6-11, Table 6-1; 19c, 6.6 GUID-F737A34F); the user and the password of CONNECT go without them; a block of PL/SQL gets a scalar as a CHAR of the bytes of the item too (19c, 4.1.2.2 GUID-C6E97CC3), and a value which it gives longer than them is `USQ051` ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)); Java has it in a CHAR of the block too, but refuses one to which a CALL may give a value (not yet). VARCHAR2 sends it without them, as a VARCHAR2, so one of only blanks is empty, which Oracle takes as NULL. With VARCHAR2 `EXEC SQL VAR ... IS CHAR` is VARCHAR2 (1), which strips trailing blanks, and the type code of a PIC X in ANSI dynamic SQL is 1 (4-23, 4-37, 14-25). TYPE of an ANSI descriptor and BNDDVTYP of the SQLDA decide it for their values whatever PICX says: VARCHAR2 (1) strips the blanks, LONG (8) and CHARF (96) keep them, and CHARF goes as a CHAR (10-3, Table 11-2 on 11-12; `descriptor_texts_1_8_96_and_their_blanks_4_23`, tests/oracle `ansicharf`). Java binds the CHAR by setFixedCHAR; where the bytes go as they are (setCHAR for bytes which are no valid UTF-8 at a database in AL32UTF8, or a RAW at one in JA16SJIS) it casts them to `CHAR(n BYTE)` in the text of the statement, so that they compare blank-padded too, and refuses there more than the 2000 bytes of a CHAR, and bytes which end with the first byte of a JA16SJIS character alone, which Oracle Free 23.26.4 drops in that cast (tests/oracle `samecharset-charf`, tests/oracle-sjis `charf-82a0`, `invalid-82`, `invalid-4182`). The answers are matched without trailing blanks either way. |
| `SELECT_ERROR` | NO: a `SELECT ... INTO` which finds more rows than it can hold gives no error; with ORDER BY it takes the first ones, without it the rows are not known, so the answer has to give those which it gets (14-27). |
| `COMMON_PARSER` | YES: a host variable without its colon is refused (Programmer's Guide 11.2, 14-33). Its other restrictions there are of the precompiler with a database, which is not here. |
| `DEFINE` | A symbol of `EXEC ORACLE IFDEF` (2-18, 14-14), as `--define` is. |
| `NESTED` | NO: the SQLCA, ORACA and SQLDA of `EXEC SQL INCLUDE` are not GLOBAL (2-17, 14-23); see above. |
| `ORACA` | YES: the ORACA is filled (8-17); see above. Also in `EXEC ORACLE OPTION`. |
| `THREADS` | YES: `ENABLE THREADS` is allowed, and each executable statement must be after a `CONTEXT USE` of a runtime context (12-5, 14-29). Not a micro option of MODE; the default is NO. |
| `MEMFORPREFETCH` | The memory for the rows which OPEN fetches ahead, for the speed of single row fetches, no default (Programmer's Guide 12.2, 14-35, 14-36). It changes which statement gets the error of a row; with a value other than 0 that is the point `USQ121` ([rows fetched ahead](databases.md#rows-fetched-ahead)). Also in `EXEC ORACLE OPTION`. From 12.1 on, so refused for an older release (`--sql oracle:11.2`); 0 to 4294967294 (the tables of options of 12.1 to 26). Only the last one counts (26, 14.3.1). |
| `PREFETCH` | How many rows OPEN fetches ahead for single row fetches, to save round trips to the server; the default is 1 (10.2, 5-13, 14-26; 26, 14.8.50). The rows are the same, but the error of a row comes with the statement which fetches its batch; nothing is fetched ahead for a cursor `FOR UPDATE` ([rows fetched ahead](databases.md#rows-fetched-ahead)). Also in `EXEC ORACLE OPTION`, where it holds from there on. It came with 8.1.3 (Programmer's Guide 9.2, xli; 8.1.5, A-2), so it is refused for 8.0.5 and 1.8. 0 to 9999 (8.1.5, 5-20; 10.2, 5-13). From 11.1 on a second section, under Scrollable Cursors, gives 0 to 65535 (11.1, 5-16; 26, 5.6.3) against the 9999 of the first (11.1, 5-13; 26, 5.5.9), and the page of the option gives no range in any guide, so 10000 to 65535 are refused (test `prefetch_ranges_by_release`), also in `PREPROCESS(cobsql)`, where the release is not known yet, as every release refuses them. Only the last one counts (26, 14.3.1). |
| `FORMAT`, `IRECLEN`, `ORECLEN` | How Pro\*COBOL reads the lines of the source, which has to agree with the format in which Cobaltite reads them: see [COMP5 and FORMAT](#comp5-and-format). Not in `EXEC ORACLE OPTION`. FORMAT=TERMINAL is refused. |
| `COMP5` | YES makes the COMP, COMP-4 and BINARY items which can be host variables COMP-5; NO is refused: see [COMP5](#procobol-comp5). Not in `EXEC ORACLE OPTION`. |

With UNSAFE_NULL=NO, the default, a NULL without an indicator ends the statement with SQLCODE -1405 and
SQLSTATE 22002 (14-30, 7-4, 7-7). SQLERRMC then has the text of ORA-01405 in the Oracle Database Error Messages
of the release of `pro-cobol`: `ORA-01405: fetched column value is NULL` for 8.0.5 to 19 (8.0.5, 15-112; 19,
72-58; the manuals of 10.1 to 11.2 do not have it, and those before and after them agree), `ORA-01405: The
fetched column returned a NULL value.` for 26 (its page of error help). With 1.8, 20, 21 and 23 the
text is not known then, and a program ends where it looks at SQLERRM: there is no such manual of 1.8, 20 and 23
here, and that of 21 (72-59) does not agree with its page of error help for 21c. SQLERRD(3) is not known either:
it is undefined after a statement which failed, and for host tables the manual does not tell whether the row with
the NULL counts (8-9).

Options which only change the listing, the messages, the generated code or how fast the program runs do nothing. The other options of chapter 14 are decided one by one in the table below, each refusal with its reason and page, as are values which the manual does not allow together.

- A name in none of the tables of options of the guides 8.0.5 to 26 is refused (26, 14.7, Table 14-2).
- An abbreviation of a name is the option it stands for; an ambiguous one is refused with the names it could stand for: "You can abbreviate the names of options unless the abbreviation is ambiguous" (26, 14.3; 10.2, 14-3).
  - This holds on the command line, in a configuration, in `PREPROCESS(cobsql)` and in `EXEC ORACLE OPTION`.
  - Abbreviations are resolved among the names of all the guides 8.0.5 to 26, so one which only an older release makes unique (PIC for PICX before 11.1) is refused as ambiguous.
  - Tests `option_abbreviations_by_14_3`, `cobsql_prefetch_range_and_abbreviations`, `inline_options_by_table_14_2`.
- An option of YES or NO also takes TRUE and 1 for YES, FALSE and 0 for NO: "Some options take Boolean values, which you can represent with the strings YES or NO, TRUE or FALSE, or with the integer literals 1 or 0, respectively" (26, 14.3; 10.2, 14-2).
  - Every guide says so, from Precompilers 1.8 (chapter 6, "Precompiler Options") and 8.0.5 to 26, so it holds for every release.
  - It holds on the command line, in a configuration, in `PREPROCESS(cobsql)` and in `EXEC ORACLE OPTION`; messages show YES or NO.
  - The options are those of `{YES | NO}` (Table 14-2). OUTLINE and PLAN_BASELINE, which also take a name, and the options of numbers keep the value as given. Test `boolean_values_by_14_3`.
- Of an option given more than once only the last one counts, and only its value is checked (26, 14.3.1), PREFETCH and MEMFORPREFETCH included (test `prefetch_checked_at_the_last_one_by_14_3_1`). DEFINE and INCLUDE are the exceptions: each occurrence adds a symbol or a folder ([INCLUDE](#procobol-include-option)).
- An option of a later release than `pro-cobol` is refused for it.
- `EXEC ORACLE OPTION` in the source can have the options whose page does not say "Cannot be entered inline" (26, 14.8), when they do nothing. ORACA and SELECT_ERROR are followed where they stand: they hold for the statements after them in the source, also in the programs after it, until the next one (26, 14.6; 10.2, 14-6, 14-7, 14-27; tests `select_error_inline_14_27`, `PST046`). DEFINE and INCLUDE other than empty are refused there.
- Messages show USERID without its password.

| Option | Taken | Refused, and why | 26, 14.8 |
|---|---|---|---|
| `ERRORS`, `HOLD_CURSOR`, `LTYPE`, `MAXLITERAL`, `MAXOPENCURSORS`, `SQLCHECK`, `XREF` | the values of their pages: YES or NO; LTYPE LONG, SHORT or NONE; MAXLITERAL and MAXOPENCURSORS a whole number, without a range, as none is given; SQLCHECK SEMANTICS, FULL, SYNTAX or LIMITED, NONE in 1.8 and 8.0.5 | other values (19c, 14.7; test `values_of_the_options_which_do_nothing`); MAXLITERAL inline after the first EXEC SQL statement or a second time is reported by strict mode ([SQLCHECK](sql.md#sqlcheck-of-procobol)) | .16, .20, .29, .31, .32, .54, .60 |
| `RELEASE_CURSOR` | YES or NO, also inline. With YES a prepared statement needs another `PREPARE` before each execution; one executed again without it is the point `USQ129`, refused by default ([PREPARE](databases.md#prepare)). Nothing else changes | other values | .51 |
| `ASACC`, `LNAME`, `ONAME`, `PAGELEN`, `USERID` | any value it allows | inline | .1, .27, .36, .41, .58 |
| `LRECLEN` | up to 132; below 80 counts as 80 | above 132, as "an error occurs"; inline | .28 |
| `FIPS`, `LITDELIM` | YES, NO; APOST, QUOTE: the flagger only warns, the delimiters are those of the generated code | | .18, .26 |
| `FILE_ID`, `STMT_CACHE` | 0 to 65535 | before 11.1 (11.1, 14-18, 14-34) | .17, .55 |
| `IMPLICIT_SVPT` | YES, NO: it only acts on a buffered insert | before 11.1 | .22 |
| `OUTLINE`, `OUTLNPREFIX` | NO, NONE; others with SQLCHECK=SEMANTICS or FULL, as they only write a file of SQL | others without it, as Pro\*COBOL gives an error; before 11.1; inline other than NO and NONE, as where an inline SQLCHECK holds is not followed | .39, .40 |
| `RUNOUTLINE` | NO | YES, as the precompiler executes CREATE OUTLINE in the database | .52 |
| `PLAN_BASELINE`, `PLAN_PREFIX`, `PLAN_FIXED`, `PLAN_ENABLED`, `PLAN_RUN` | any value; without SQLCHECK=FULL they "are ignored" | PLAN_RUN=YES with PLAN_BASELINE and SQLCHECK=FULL, which executes the plan in the database; before 12.1 (12.1, 14-31); inline PLAN_RUN=YES, as where an inline SQLCHECK holds is not followed | .44 to .48 |
| `AUTO_CONNECT` | NO | YES, which logs on as OPS$ and the user's name at the first statement; inline | .3 |
| `CHARSET_PICX` | DB_CHARSET | NCHAR_CHARSET, a conversion by the national character set; before 10.2; inline | .4 |
| `CHARSET_PICN` | NCHAR_CHARSET | DB_CHARSET, a conversion by the database character set; before 10.2; inline | .5 |
| `DATE_FORMAT` | LOCAL | ISO, USA, EUR, JIS and format models (Table 14-3); inline | .9 |
| `DB2_ARRAY` | NO | YES, the array syntax of DB2; before 11.1 | .10 |
| `HOST` | COBOL | COB74, as no page tells what it changes; values of a platform; inline | .21 |
| `MAX_ROW_INSERT` | 0 | 1 to 1000, a buffered insert, which moves where an error of a row is told; before 11.1 | .30 |
| `NLS_LOCAL` | NO | YES, with which SQLLIB pads and strips blanks itself; inline | .35 |
| `PICN_ENDIAN` | BIG | OS, UCS2 in the byte order of the machine, where PIC N is AL16UTF16 here; before 11.1 | .42 |
| `INAME` | | always: the source is the one given to Cobaltite | .23 |
| `INCLUDE` | any folder, each occurrence one, empty adds none: the folders of `EXEC SQL INCLUDE` ([below](#procobol-include-option)) | a list in parentheses, the syntax of Pro\*C/C++; inline other than empty | .24 |
| `CONFIG` | the name of a file, whose options are read ([below](#procobol-configuration-files)); the last one counts | inline and in a configuration file: "Can be entered only on the command line", "You cannot nest configuration files"; a file which cannot be read | .8 |

Tests: `listing_and_output_options_do_nothing`, `options_which_only_check_or_speed`, `default_values_accepted_others_refused`, `outline_and_plan_options`, `options_by_release`, `unknown_option_reason_names_its_page` (crates/cobaltite-rules/src/oracle.rs) and `inline_options_by_table_14_2` (sql/cases.rs, so Java runs it too).

<a id="procobol-mode-ansi14"></a>

With MODE=ANSI14 or ISO14 and no CLOSE_ON_COMMIT the pages disagree whether COMMIT and ROLLBACK close all cursors (3.6 and 3.7 of 26, 3-11 and 3-12 of 10.2) or only those of FOR UPDATE and CURRENT OF (Table 14-1). The next OPEN, FETCH or CLOSE of such a cursor is the point `USQ080`, refused by default ([unspecified behaviour](../../unspecified-behaviour.md#points-of-exec-sql)). Give CLOSE_ON_COMMIT=YES or NO, or accept `USQ080=unguaranteed`, which closes them. Tests: `cursor_after_commit_with_mode_ansi14_usq080` (sql/cases.rs and oracle.rs).

<a id="procobol-configuration-files"></a>

## Configuration files

The options of the system configuration file of Pro\*COBOL and of the file which CONFIG= names are read, in every command which takes options of Pro\*COBOL and in a project, for `run` and Java alike.

An option counts by its level, the lowest first (Programmer's Guide 26, 14.3.1; 10.2, 14-3):

1. the default of Pro\*COBOL;
2. the system configuration file;
3. the file of CONFIG=;
4. the options between END-C and ENDP of `PREPROCESS(cobsql)`, then `precompiler-options`, then `--precompiler-option`;
5. `EXEC ORACLE OPTION`.

MODE at a higher level wins over the options it sets at a lower one: END_OF_FETCH=1403 in the file and MODE=ANSI on the command line give 100 (26, 14.3.2).

| Release | System configuration file, below ORACLE_HOME | Page |
|---|---|---|
| 8.0 and later | `precomp/admin/pcbcfg.cfg` | 26, 14.4.3; Getting Started for Windows 10.2, 2-2 |
| 1.8 | `procob/pcccob.cfg`, on Windows `precomp\admin\pcccob.cfg` | Precompilers 1.8, Table 6-2; Getting Started for Windows 10.2, 2-2 |

- ORACLE_HOME is that of the environment. Without it, or without the file, nothing is added and nothing is reported. To run without the system file, unset ORACLE_HOME.
- A relative name in CONFIG= is of the current folder, in a project of its folder. Of several CONFIG= the last one counts, also one of the command line over one of the project.
- The file is read in the encoding of the source. FORMAT=VARIABLE, DEFINE= and INCLUDE= in it count as on the command line.
- Each line has one option, `NAME=VALUE`, with or without spaces around the equals sign; empty lines are skipped.
- An edited file counts at the next command: the index of `export`, `find` and `analyze` is made again. The language server and the desktop application do so when a `.cfg` file in the project changes, and for a file elsewhere or with another extension at the next change in the project.
- Refused, with the file and, where it is a line, its number:
  - a file of CONFIG= which cannot be read, and bytes which are no character of the encoding;
  - CONFIG in a configuration file (26, 14.4.3);
  - a line which is no `NAME=VALUE`, a comment too, as no guide has comments there;
  - a second option on a line, as "Each record (line) in the file contains one option" (26, 14.4.3);
  - an option which is refused on the command line, such as `COMP-5= no` ([COMP5](#procobol-comp5)): [what to do](#procobol-oracle-home).
- What was searched: [evidence.md](../../evidence/sql.md#procobol-configuration-files).
- Tests: `levels_by_14_3_1_and_14_3_2`, `system_file_by_release` and `lines_of_a_file` and `refused_option_of_one_of_two_files_14_3_1` (crates/cobaltite-rules/src/oracle_config.rs), `pro_cobol_configuration_file_14_8_8`, `an_edited_configuration_file_starts_the_index_again_14_8_8` and `system_configuration_file_of_pro_cobol_14_4_3` (crates/cobaltite-project), `pro_cobol_configuration_files_14_3_1_14_4_3_14_8_8` (apps/cobaltite-cli/tests/input.rs), `index_key_has_the_configuration_file_of_pro_cobol_14_8_8` (apps/cobaltite-cli/tests/project.rs).

<a id="procobol-oracle-home"></a>

### With ORACLE_HOME set

If ORACLE_HOME is set where Cobaltite runs and the system configuration file is there, its options count for each program with Pro\*COBOL: with `--sql oracle`, with `sql = "oracle"` in a project, and with `PREPROCESS(cobsql)`. MODE=ANSI there, for example, makes SQLCODE 100 instead of 1403 where there is no row. This is so for the language server and the desktop application with the ORACLE_HOME they were started with. `java` and `compile` take the options when they translate.

- **Which file is read:** the one of the table above, if it is there: `ls "$ORACLE_HOME/precomp/admin/pcbcfg.cfg"`, in PowerShell `dir "$env:ORACLE_HOME\precomp\admin\pcbcfg.cfg"`. `cobaltite rules` shows the options taken from it, each with its line: [Which options are in force](#procobol-in-force).
- **To override an option:** give it in `precompiler-options` or with `--precompiler-option`, such as `--precompiler-option MODE=ORACLE`. DEFINE= and INCLUDE= add to those of the file instead ([INCLUDE at two levels](#procobol-include-option)). COMP5=YES above `COMP-5= no` in the file counts too.
- **To leave the file out:** unset ORACLE_HOME, or set it to a client without the file if the client of Oracle needs it. An empty ORACLE_HOME counts as none.

Example: the `pcbcfg.cfg` of Oracle on Windows has the option `COMP-5= yes | no` (Getting Started for Windows 10.2, A96113-04, 2-2), here with `yes`:

```text
include=C:\oracle\dbhome\precomp\public
COMP-5= yes
```

With `yes`, the COMP, COMP-4 and BINARY items of each program with Pro\*COBOL are COMP-5: their bytes are in the order of the machine. REDEFINES, group moves and the records of files show it, so with the rules of Micro Focus such a program gives other bytes than on a machine without the file ([which items, with an example](#procobol-comp5)). A program which passes the SQLCA to another program, or uses its bytes in another way, is refused then ([what to set](#procobol-comp5-sqlca)). To get the same on a machine without ORACLE_HOME, give the option yourself:

```powershell
cobaltite run --sql oracle --preprocess --precompiler-option COMP5=YES PROG.cbl
```

With `no`, each command refuses a program with Pro\*COBOL with this message; with `--project` the name of the program comes before it:

```text
C:\oracle\dbhome\precomp\admin\pcbcfg.cfg:2: not supported: COMP5=NO of Pro*COBOL (COMP-5=no in pcbcfg.cfg), with which "The precompiler ignores COMP-5 host variables" and "Precompiled files generally do not run on Intel platforms" (Getting Started for Windows 10.2, A96113-04, 2-2), and no manual tells what becomes of such a variable: take the option out, or give COMP5=YES above it, which makes the COMP items COMP-5; without the option, the directive MAKESYN "COMP-5" = "COMP" of the compiler, the workaround of that page, does it too
```

COMP5=YES as above is then taken instead of the line. To keep COMP items as the source declares them, leave the line out. The precompiler of Oracle reads the same file, so leave it as it is if you use both. Copy it without that line, here to `cobaltite.cfg`, and name the copy:

```text
include=C:\oracle\dbhome\precomp\public
```

```powershell
$env:ORACLE_HOME = ""
cobaltite run --sql oracle --preprocess --precompiler-option CONFIG=cobaltite.cfg PROG.cbl
```

On UNIX:

```sh
env -u ORACLE_HOME cobaltite run --sql oracle --preprocess --precompiler-option CONFIG=cobaltite.cfg PROG.cbl
```

For `COMP-5= no` the page gives a workaround, the directive `MAKESYN "COMP-5" = "COMP"` of Micro Focus, which "directs the compiler to treat COMP items as if they are COMP-5 items". It replaces COMP5=YES: leave the line out as above, and put the directive before the program. It holds for every COMP item, also for those of copybooks of COPY:

```cobol
      $SET MAKESYN "COMP-5" = "COMP"
       IDENTIFICATION DIVISION.
```

In a project, write `precompiler-options = ["CONFIG=cobaltite.cfg"]` in `[source]` instead of the option. COMP5=YES goes into the same list: `precompiler-options = ["COMP5=YES"]`.

<a id="procobol-in-force"></a>

### Which options are in force

`cobaltite rules` with `--sql oracle` lists all options of Pro\*COBOL with the value in force and where it is from, after the [rules of the dialect](../../execution/semantic-rules.md). Give it the options of `run` which tell how the source is read, such as `--dialect`, `--format`, `--sql` and `--precompiler-option`; it refuses `--unspecified`. The precompiler shows the values, without where they are from, for `procob ?` (Programmer's Guide 26, 14.3.3; 10.2, 14-4).

```powershell
cobaltite rules --sql oracle --precompiler-option NESTED=NO PROG.cbl
```

```text
Options of Pro*COBOL 26:
ASACC            NO             default
...
COMP5            YES            C:\oracle\dbhome\precomp\admin\pcbcfg.cfg:2
...
END_OF_FETCH     100            MODE=ANSI, C:\oracle\dbhome\precomp\admin\pcbcfg.cfg:3
...
NESTED           NO             --precompiler-option

EXEC ORACLE OPTION in PROG.cbl, from its line on:
MAXOPENCURSORS  20  PROG.cbl:14
```

- **The last column:** `default`, the file and line of a configuration file, `cobaltite.toml`, `--precompiler-option`, or `PREPROCESS(cobsql)`. `MODE=ANSI, …` before it: MODE gives the value (26, Table 14-1), and MODE is from there.
- **`EXEC ORACLE OPTION`** of the sources given is listed apart, as it holds from its place in the source on (26, 14.6). `cobaltite check` tells which of them are refused.
- **For a project:** `cobaltite rules --project <folder> <source>...` lists the options for each source, without the rules.
- `USQ080` as the value of CLOSE_ON_COMMIT: with MODE=ANSI14 or ISO14 alone the pages disagree whether COMMIT closes all cursors, and `run` refuses the next statement of such a cursor ([MODE=ANSI14](#procobol-mode-ansi14)). Give CLOSE_ON_COMMIT=YES or NO.
- `-` is an option without a value and without a default. The value of USERID is shown as `...`. COMP5 is listed only where it is given, as no manual tells its default.
- An option which is refused stops the command with its message.
- **As JSON:** `--json` ([the document of rules](../json.md#the-document-of-rules)).
- Tests: `options_of_pro_cobol_in_force_with_their_sources_14_3_3` (apps/cobaltite-cli/tests/input.rs), `options_in_force_are_those_taken_14_3_3` and `defaults_by_14_8_and_version` (crates/cobaltite-rules/src/oracle.rs).

<a id="procobol-include-option"></a>

## INCLUDE: the folders of EXEC SQL INCLUDE

INCLUDE= gives the folders in which `EXEC SQL INCLUDE` looks for its members, after the current folder and before the standard files; `COPY` does not look there, as COPY is the compiler's (Programmer's Guide 19c, 14.7.24, GUID-FEDE115B; 2.3.3.2, GUID-29FE45D4; 26, 14.8.24).

- The order: the current folder (in a project its folder, otherwise the one Cobaltite runs in), the folders of INCLUDE= in the order given, the folders of copybooks (`-I`, those of the project), and last the built-in SQLCA, ORACA and SQLDA. "Pro\*COBOL searches first in the current directory, then in the directory named by path1, then in the directory named by path2, and finally in the directory for standard INCLUDE files" (GUID-FEDE115B).
- The folders of copybooks in this search are a rule of Cobaltite, not of Pro\*COBOL, whose pages name only the current directory, INCLUDE and the standard files: they were searched before INCLUDE= was taken and still are (test `pro_cobol_include_option_guid_fede115b_29fe45d4`).
- Taken on the command line (`--precompiler-option`), in `precompiler-options` of a `cobaltite.toml` and of its `[[override]]`, and between END-C and ENDP of `PREPROCESS(cobsql)`; also as an abbreviation (`INC=`). Each occurrence adds a folder, unlike other options, of which the last counts.
- An empty value (`include=`) adds no folder. A relative folder is of the current folder, as "the syntax for specifying a directory path is system-specific" (GUID-FEDE115B).
- With INCLUDE= at more than one level a member is also taken where the readings find different files with the same bytes, or a file of `precomp/public`, which the `pcbcfg.cfg` of Oracle names, and the built-in one which stands for it. Different files of two `precomp/public` folders are refused, naming both (test `pro_cobol_standard_files_of_the_system_configuration_guid_29fe45d4`).
- Refused, each with its reason:
  - with INCLUDE= at more than one level (a configuration and the command line), a member which the readings find as different files, or which one of them does not find: the folders added, the lower level first; added, the higher level first; and replaced by those of the highest level. The guides order the folders of the command line only, and 14.3.1 says that the command line overrides a configuration, but not whether INCLUDE= adds to it or replaces it. Where all three give the same file it is taken.
  - `INCLUDE=(path1,path2)`, the list of Pro\*C/C++ (its Programmer's Guide 9.2, INCLUDE), as Pro\*COBOL shows only `INCLUDE=path`.
  - `EXEC ORACLE OPTION (INCLUDE=...)` other than empty: Table 14-2 allows it inline, where it holds for the `EXEC SQL INCLUDE` after it, but the members are copied in before the options are read.
- What was searched about the levels: [evidence.md](../../evidence/sql.md#procobol-include-levels).
- Tests: `include_option_guid_fede115b_29fe45d4` (crates/cobaltite-rules/src/oracle.rs), `pro_cobol_include_option_guid_fede115b_29fe45d4` (apps/cobaltite-cli/tests/input.rs), `inline_options_by_table_14_2` (sql/cases.rs).

## COMP5 and FORMAT

<a id="procobol-comp5"></a>

### COMP5: COMP items in the order of the machine

COMP5=YES makes the COMP, COMP-4 and BINARY items which can be host variables COMP-5. It is taken from the command line, a project, a configuration file (`COMP-5= yes`) and between END-C and ENDP; COMP5=NO is refused. Without the option the items stay as they are declared. The search record is in [evidence.md](../../evidence/sql.md#procobol-comp5-format).

Example, with the rules of Micro Focus, whose COMP is big-endian:

```cobol
01 A PIC S9(4) COMP.
01 AX REDEFINES A PIC X(2).
...
MOVE 1 TO A.
```

AX is `X'0001'` without the option and `X'0100'` with COMP5=YES on Intel. A also holds the full range of its two bytes then, not only four digits.

- **Which items:** those of all sections with DECLARE_SECTION=NO, the default with MODE=ORACLE; with DECLARE_SECTION=YES, the default with MODE=ANSI, those in a Declare Section (26, 14.8.12; 10.2, 2-14; Visual COBOL 12.0, wsr1742952511382), if the precompiler reads the whole entry which it changes: in the program or in a member of `EXEC SQL INCLUDE`. That holds also below a group which is in a copybook, and the whole items of a copybook below `01 G COMP.` of the program are COMP-5 with their group.
- **The -LEN of `PIC X(n) VARYING`** is COMP-5 in every section, with DECLARE_SECTION=YES too: "All data items generated by the precompiler will be declared as COMP-5" (10.2, A96113-04, 2-2).
- **What Oracle writes**, the SQLCA, ORACA, SQLDA and SQLCODE, is not settled: a program which uses the bytes of their COMP items is refused ([who is affected and what to set](#procobol-comp5-sqlca)).
- **Which not:** items whose USAGE is written in a copybook of COPY, as Pro\*COBOL does not read it (26, 2.2.8, GUID-0499C071). The same holds for `USAGE COMP` in the `REPLACING` of a `COPY`. Those of an `EXEC SQL INCLUDE` member are converted. So declare an item COMP-5 in the source, or put it into a copybook of COPY, if it must not depend on the option.
- **Refused with YES:** a binary item with a decimal point, such as `PIC S9(3)V99 COMP`, as the pages do not agree on it (10.2, 4-13; wsr1742952511382), and one whose USAGE a directive, such as `COMP"DISPLAY"`, or a number of bytes, as in `COMP-4 (2)`, makes another one. Declare it COMP-5.
- **Not settled, and refused unless you accept it** ([`USQ141`](../../unspecified-behaviour.md)): an item with `COMP`, `COMP-4`, `BINARY` or `VARYING` of which the precompiler does not read all, also if no SQL statement uses it: a `COPY` stands in its entry, as `01 N COMP COPY P9.` or `01 N PIC S9(4) COMP COPY VAL.`, also where the `COMP` is that of its group (`05 N COPY P9.` below `01 G COMP.`), or its `PICTURE` needs a level 78 of a copybook, as `PIC S9(ML) COMP`. Oracle converts "All COMP data items (if they are potential host variables)" (A96113-04, 2-2), Micro Focus writes "all COMP, BINARY or COMP-4 data items" (wsr1742952511382), and no page tells whether the precompiler changes an entry of which it does not read all. Write the entry whole, with its level 78, or declare the item COMP-5; `--unspecified USQ141=unguaranteed` keeps COMP-5, which Cobaltite took before.
- **The same with `REPLACE`** ([`USR013`](../../unspecified-behaviour.md)): where `REPLACE` changes the entry with the `USAGE`, the entry of the item or that of a level 78 in its `PICTURE`, as `REPLACE ==UU== BY ==COMP==.` with `01 N PIC S9(4) UU.`, no page tells whether the precompiler reads it before or after that. It is the same where `REPLACE` takes the `USAGE` or the whole item away, as `==COMP== BY ==COMP-3==`. A change of the `VALUE` alone does not count, nor `==COMP== BY ==COMP-5==`. Write the entry as it is to be, or declare the item COMP-5; `--unspecified USR013=unguaranteed` keeps COMP-5 ([guide](../replace.md#replace-in-exec-sql)).
- **NO is refused:** "The precompiler ignores COMP-5 host variables" and "Precompiled files generally do not run on Intel platforms" do not say what such a program does. The page names `MAKESYN "COMP-5" = "COMP"` as the workaround ([how to set it](#procobol-oracle-home)).
- **An empty value** is an error with the file and line: `COMP5= is neither YES nor NO`.
- **`EXEC ORACLE OPTION (COMP5=...)` is refused:** the option is only told for `pcbcfg.cfg`.
- No Programmer's Guide from 1.8 to 26 has COMP5 in its table of options; each only says that "on byte-swapped platforms the option COMP5 governs the use of certain COMPUTATIONAL items" and points to the manuals of the platform (10.2, the note before Table 14-2 on 14-7, and A-2; 26, GUID-AFBB4EE2 and GUID-1DC74BAF).
- The Getting Started for Windows describes it, as `COMP-5= yes | no` (`comp5` in 8.1.6) in the file `pcbcfg.cfg` (8.1.6 A73024-01, 2-3; 9.0.1 A90168-01, 2-3; 9.2 A96113-01, 2-3; 10.2 A96113-04, 2-2; Japanese E05651-01, `build.htm#sthref64`): with YES "All COMP data items (if they are potential host variables) are converted to COMP-5".
- Tests: `comp5_of_pcbcfg_a96113_04_2_2` (crates/cobaltite-rules/src/oracle.rs), `comp5_converts_comp_items_a96113_04_2_2`, `comp5_outside_the_declare_section_guid_5ebbe48c`, `comp5_areas_of_sqllib_udt053_cpe1742952510998` and `comp5_refused_items_wsr1742952511382` (sql/cases.rs), `pro_cobol_configuration_file_of_windows_a96113_04_2_2` and `pro_cobol_comp5_and_the_sqlca_cpe1742952510998` (apps/cobaltite-cli/tests/input.rs), `cobsql_comp5_leaves_the_sqlca_cpe1742952510998` (crates/cobaltite-interp/tests/cobsql.rs).
- From 26 on, COMP5 "is not supported on SPARC Solaris 64 bit Computers" (GUID-AFBB4EE2), and "The COMP5 precompiler option is not available on SPARC Solaris 64 bit computers" (GUID-2A80FF01).
- Cobaltite reads the SQLDA without the option too: its fields are found by their names and read by their own USAGE, so `sqlda5.cob` (COMP-5) and `sqlda.cob` (COMP) give the same values here (test `oracle_method_4_length_fields`, sql/cases.rs). SQLLIB may misread a COMP one ([sql.md](sql.md)), so declare it COMP-5 for Oracle.

<a id="procobol-comp5-sqlca"></a>

#### COMP5=YES with the SQLCA, ORACA, SQLDA and SQLCODE

With COMP5=YES a program which uses the bytes of the COMP items that Oracle writes is refused before it runs, as no page settles whether they become COMP-5. A program which only uses their values, as in `IF SQLCODE = 1403` or `MOVE SQLERRD(3) TO N`, runs without a warning.

Which items: those of the SQLCA and the ORACA, and outside a Declare Section those of the descriptors of dynamic SQL Method 4 (a group with SQLDNUM and SQLDFND, such as SELDSC and BNDDSC) and SQLCODE where it is a status variable (10.2, Table 8-5 on 8-28). DECLARE_SECTION makes no difference.

These uses are refused:

- the area, or a group in it with a COMP item, as a whole: `MOVE SQLCA TO SAVED`, `DISPLAY SQLERRM`, `CALL "ERR" USING SQLCA`;
- a COMP item of it in `CALL ... USING SQLCODE`, with a reference modification, or moved to, moved from or compared with a group;
- a REDEFINES of it which the procedure division uses, an EXTERNAL area, and an area in the record of a file or in `PROCEDURE DIVISION USING`.

INITIALIZE, MOVE CORRESPONDING, LENGTH OF, `MOVE LOW-VALUES TO SQLCA`, EXEC SQL statements and the routines of Oracle such as `CALL "SQLADR"` are no such uses. `WHENEVER ... DO CALL "ERR" USING SQLCA` is one, as `CALL`.

Example: ERR has a COMP copy of the SQLCA in its Linkage Section. If the SQLCA of P were COMP-5, ERR would read 2063925248 for the SQLCODE 1403.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. P.
DATA DIVISION.
WORKING-STORAGE SECTION.
    EXEC SQL INCLUDE SQLCA END-EXEC.
PROCEDURE DIVISION.
    MOVE 1403 TO SQLCODE.
    CALL "ERR" USING SQLCA.
    STOP RUN.
```

The message, followed by the text of the point `UDT053`:

```
not supported: the bytes of SQLCA, as no page settles whether COMP5=YES of Pro*COBOL makes the COMP items which SQLLIB writes (SQLCA, ORACA, SQLDA, SQLCODE) COMP-5, in another order of the bytes (Visual COBOL 12.0, wsr1742952511382 and cpe1742952510998); their values can be used; include sqlca5.cob, oraca5.cob or sqlda5.cob, whose items are COMP-5, declare the items COMP-5, or set the directive MAKESYN "COMP-5" = "COMP"
```

What to do, one of:

- **COMP-5 items in the source:** `EXEC SQL INCLUDE SQLCA5 END-EXEC` in place of SQLCA, and `COPY SQLCA5` in the called program. An SQLCODE or a descriptor of your own: declare it COMP-5.
- **The directive MAKESYN**, in every program which gets the bytes. It makes all COMP items COMP-5, those of COPY too:

  ```cobol
        $SET MAKESYN "COMP-5" = "COMP"
  ```

- **Accept COMP-5 without a guarantee**, with a warning. A called program with a COMP copy then reads other values:

  ```toml
  [unspecified]
  rules = { UDT053 = "unguaranteed" }
  ```

  On the command line it is `--unspecified UDT053=unguaranteed`.

What the pages say:

- "All COMP data items (if they are potential host variables) are converted to COMP-5" (Getting Started for Windows 10.2, A96113-04, 2-2), and with DECLARE_SECTION=NO "all COMP, BINARY or COMP-4 data items" (Visual COBOL 12.0, wsr1742952511382).
- Against it: "If you are using the comp5=yes Oracle directive, you must set the COBSQL directive MAKESYN to convert the COMP items in the SQLCA to COMP-5" (Visual COBOL 12.0, cpe1742952510998).
- With `PREPROCESS(cobsql)` that page settles it: COMP5=YES leaves these items COMP. What COBSQL refuses itself is in [COBSQL](../../dialects/compatibility/README.md#cobsql-of-micro-focus).

### FORMAT and IRECLEN

FORMAT, the format in which Pro\*COBOL reads the source, has to agree with the format in which Cobaltite reads it, `--format` or `format` of `[source]`, as Cobaltite reads the source only once. A program whose lines Pro\*COBOL would read otherwise is not executed.

- `run`, `compile`, `java`, `sql` and `ir` refuse it, naming the first such line and how many more there are.
- `check`, `lint` and the other commands execute nothing and read the source as they are told.
- The lines of the source and of the members of `EXEC SQL INCLUDE` are checked, also of a member of a member: "each EXEC SQL INCLUDE statement is replaced by a copy of the file named in the statement" (26, 2.3.3, GUID-807D6563; 10.2, 2-15), and FORMAT and IRECLEN cannot be entered inline, so they hold for the whole input. A refusal names the member and its line (test `pro_cobol_line_rules_in_include_members`).
- The lines of copybooks of COPY, also in a member, are not checked for FORMAT and IRECLEN, as "Copy statements are not parsed by Pro\*COBOL" (26, 2.2.8, GUID-0499C071; 10.2, 2-10). What Pro\*COBOL would need from them, a block of EXEC SQL or a host variable, is refused instead (below).

<a id="procobol-exec-sql-in-copy"></a>

A block of `EXEC SQL` (or ORACLE, TOOLS, IAF) in a copybook of COPY is refused, also in a copybook of a member of `EXEC SQL INCLUDE`: Pro\*COBOL never reads it, so it is neither precompiled nor expanded and would reach the COBOL compiler as it is. `run`, `compile`, `java`, `sql` and `ir` name the copybook and the line where the block starts (test `pro_cobol_exec_sql_in_a_copybook_of_copy`).

- 9.0 to 26: "Copy statements are not parsed by Pro\*COBOL. Therefore, files included with the COPY command should not contain definitions of Host variables or contain embedded SQL statements. Instead, use the INCLUDE precompiler statement" (26, 2.2.8, GUID-0499C071; 9.0 and 9.2, 2-14; 10.2 and 11.1, 2-10; 12.2 to 23, 2-11).
- 8.1.5 and 8.1.6: "Copy statements are not supported by Pro\*COBOL. Instead, use the INCLUDE precompiler statement" (8.1.6, 2-14).
- 8.0.5: "If a file contains embedded SQL, you must INCLUDE it because only INCLUDEd files are precompiled" (8.0.5, INCLUDE Statements, 2-12).
- `EXEC SQL` in a member of `EXEC SQL INCLUDE` runs, and so does a copybook which names EXEC SQL only in a comment or a literal. Without `--sql oracle` nothing changes. A block in a branch of `$IF` which is not compiled is not refused in a copybook, as the compiler drops it there.
- Programs with `PREPROCESS(cobsql)` of Micro Focus run as programs of Pro\*COBOL, with what [COBSQL](../../dialects/compatibility/README.md#cobsql-of-micro-focus) refuses.
- A host variable whose entry is in a copybook of COPY is refused where an SQL statement uses it, as the same sentence forbids "definitions of Host variables" there. This holds also for an indicator, for a group with an item from a copybook, for a copybook of a member, and with DECLARE_SECTION=YES and NO alike, as the precompiler does not read the entry either way. The message names the copybook and the line of the entry. An item of a copybook which no SQL statement uses stays the compiler's (test `pro_cobol_host_variables_in_a_copybook_of_copy`). With `OLDCOPY` of Micro Focus that is so for the item of `01 P COPY ELEM.` too, as its description is in the copybook: `:P` is refused with `not supported: the host variable P, whose entry is partly in the COPY at PROG.cbl: line 7 (ELEM.cpy: line 1), which Pro*COBOL does not read`. So is every host variable whose entry is [partly in a copybook](#procobol-host-partly-in-copy).
- For the same reason, an item in a copybook of COPY does not make a host name ambiguous for Pro\*COBOL, within the program where the name is found (the innermost one with any). The entry it takes must then also be unique for the COBOL compiler in the code Pro\*COBOL generates, which passes a host variable as `CALL "SQLADR" USING item IN group ...`, qualified by the groups it parsed (README bugs 634854, 693570 and 631374; [evidence.md](../../evidence/sql.md#procobol-areas-tabs-host-whenever)). The compiler needs a set of qualifiers no other entry of the name has (Object COBOL 4.1, 2.6.5.1; Enterprise Developer 2.1, HRLHLHCLANU045F001). Tests `host_name_in_source_group_with_copy_twins_passes`, `host_name_level01_with_copy_twins_is_refused`, `host_name_group_outside_declare_section_is_not_a_qualifier`, `pro_cobol_host_variables_in_a_copybook_of_copy`:
  - one entry in the program or in a member of `EXEC SQL INCLUDE`, below groups Pro\*COBOL reads whose names make it unique against all entries, COPY ones included (`G-PROG.H` beside `G-COPY.H`): it runs;
  - an item of level 01 with twins in copybooks, an item whose groups Pro\*COBOL does not see (in a copybook, or outside a Declare Section with DECLARE_SECTION=YES or MODE=ANSI), or groups that do not make it unique: refused, naming the qualification rule;
  - two entries Pro\*COBOL reads: ambiguous, PCB-00224 (Error Messages 9.2, A96525-01, p. 43-9);
  - only entries in copybooks: refused as above. In a nested program a GLOBAL item of the program around it does not stand in for them, and DECLARE_SECTION=YES with only the copybook's entry in a Declare Section is refused too.
  - Two inferences, which no page states: an item of level 01 is generated without qualifiers (the examples show groups only), and groups in copybooks of COPY are left out of the chain (from GUID-0499C071, as bug 634854 shows for groups outside the Declare Section).

<a id="procobol-exec-sql-in-replacing"></a>

**A block of which only a part is of a `COPY` is refused too, also where its text is in `REPLACING`.** Pro\*COBOL reads neither the copybook nor `REPLACING`. A program with such a block ran with an earlier Cobaltite. `TOTAL.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOTAL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       01 AMOUNT PIC X(5).
       PROCEDURE DIVISION.
           COPY STEP REPLACING ==ACTION== BY
           ==EXEC SQL SELECT A INTO :AMOUNT FROM ORDERS END-EXEC==.
           DISPLAY AMOUNT.
           GOBACK.
```

`STEP.cpy`:

```cobol
           ACTION.
```

`run`, `compile` and `java` refuse it before anything runs or is written, and `check` and `lint` tell it, with these words (the file with its folder):

```text
not supported: EXEC SQL written by the COPY at TOTAL.cbl: line 8, which Pro*COBOL does not read
```

Write the whole block in the program in place of the `COPY`, or in a member, here `GETSUM.cpy`:

```cobol
           EXEC SQL SELECT A INTO :AMOUNT FROM ORDERS END-EXEC.
```

and name the member where `COPY` stood:

```cobol
           EXEC SQL INCLUDE GETSUM.cpy END-EXEC.
```

| In the program | Told as |
| --- | --- |
| `REPLACING` writes the whole block, or its first words, `EXEC` or `EXEC SQL` | `EXEC SQL written by the COPY at …` |
| `COPY` stands between `EXEC` and `END-EXEC`, or its text has the `END-EXEC`; also in a block of PL/SQL | `EXEC SQL at …, which is partly in the COPY at …` |
| `REPLACE` makes the block out of a word of a copybook | `EXEC SQL in the text of a copybook of COPY (its text is replaced by REPLACE at …)` |

- It holds for each kind of block: `EXEC SQL INCLUDE`, `WHENEVER`, `DECLARE CURSOR`, `BEGIN DECLARE SECTION` and `EXEC ORACLE OPTION` as well.
- `EXEC SQL INCLUDE` has no `REPLACING`: write one member for each variant of the block.
- Not affected: `REPLACING` which has `EXEC SQL` only in a literal, in a comment or in a phrase which matches nothing, and one which writes COBOL before or behind a block of the program.
- **`COPY` as a word of SQL is no `COPY` statement**: `EXEC SQL LOB COPY :AMT FROM :A TO :B END-EXEC` (26, 13.4.4; 10.2, 13-9), or a table or column named `COPY`. A `COPY` statement in a block is one which ends with a period and a space before `END-EXEC`. `COPY TAB` without the period is text of the block, and the message `COPY TAB before END-EXEC has no period` tells it. The same holds in `EXEC CICS` and `EXEC DLI`, and with OpenESQL, which carries a `COPY` statement in a block out.
- **With Db2 a `COPY` statement in a block is refused**: between `EXEC SQL` and `END-EXEC` "COBOL statements, such as COPY or REPLACE, are not allowed" (SC27-8845-02, p. 289). Write the text of the copybook in the block. A table or column named `COPY` is no such statement.
- **A `COPY` statement in a block whose copybook is missing** stops the run with each precompiler, and so does each `COPY` statement in a block without `--preprocess`, as do `-INC` and `++INCLUDE` in a block of Pro\*COBOL. With OpenESQL give `--preprocess` and the folder with `-I`. With Pro\*COBOL no option helps, as it reads no `COPY`: write the text in the block, or the whole block in a member of `EXEC SQL INCLUDE`.
- `REPLACE` over text of the program itself is another question, the point `USR013`: [REPLACE in EXEC SQL](../replace.md#replace-in-exec-sql).

<a id="procobol-host-partly-in-copy"></a>

**A host variable whose entry is only partly in a copybook is refused too**, as Pro\*COBOL reads neither the copybook nor the `COPY` statement. A program with such an entry ran with an earlier Cobaltite. `CUST.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       01 CUST-NAME COPY NAMEPIC.
       PROCEDURE DIVISION.
           EXEC SQL SELECT NAME INTO :CUST-NAME FROM CUSTOMER
           END-EXEC.
           DISPLAY CUST-NAME.
           GOBACK.
```

`NAMEPIC.cpy`:

```cobol
           PIC X(20).
```

`run`, `compile` and `java` refuse it before anything runs or is written, and `check` and `lint` tell it, with these words (the files with their folder):

```text
not supported: the host variable CUST-NAME, whose entry is partly in the COPY at CUST.cbl: line 6 (NAMEPIC.cpy: line 1), which Pro*COBOL does not read
```

Write the whole entry in the program, or in a member, here `CUSTNAME.cpy`:

```cobol
       01 CUST-NAME PIC X(20).
```

and name the member in place of the entry, where `COPY` stood, with its extension, as Pro\*COBOL else assumes that of a source file, usually `COB` (10.2, 2-15):

```cobol
           EXEC SQL INCLUDE CUSTNAME.cpy END-EXEC.
```

| In the program | Which part Pro\*COBOL does not read |
| --- | --- |
| `01 P COPY M.`, `01 P PIC COPY M.`, `01 P PIC X(5) COPY M.` with `OCCURS` or another word of the description in the copybook | What the copybook has |
| `COPY M REPLACING ==01 OLD== BY ==01 P==.` | All of it: the words of `REPLACING` are part of the `COPY` statement |
| `01 P COPY M REPLACING …`, where `REPLACING` replaces every word of the copybook | The words of `REPLACING`. The message names the line of the `COPY` |
| An entry of a copybook over which `REPLACE` writes the words of `01 P` | All of it, as if it stood in the copybook |
| `01 P PIC X(MAX-LEN)` or `OCCURS MAX-LEN` with `78 MAX-LEN` in a copybook, or with a level 78 whose value needs a constant or the length of an item there; `SAME AS`, `TYPE` or `USAGE` of an item or type there; a level 66 of an item there | The size of `P`. A level 78 which only `VALUE` uses does not matter |
| `05 F COPY M.` in the group `P`, or `01 G COPY M.` above `05 P` | The entry of `F`, or of `G`, of which mostly only the period is there (`USQ140`, below) |

- `EXEC SQL INCLUDE` has no `REPLACING`: for `COPY M REPLACING ==01 OLD== BY ==01 P==.` write a member with `01 P` itself.
- A member of `EXEC SQL INCLUDE` with such an entry is refused alike: a `COPY` in it is not read either.
- Where other programs need the copybook, keep the item as it is, declare a host variable of your own in the program, and `MOVE` between them. An item which no SQL statement uses stays the compiler's.
- `COPY` between two entries changes nothing for the host variables before and behind it, also with only level 66 or 88 or without any entry in the copybook.
- **With only `VALUE`, the period or a comment in the copybook**, as in `01 P PIC X(5) COPY VAL.`, no page tells whether Pro\*COBOL takes `:P`. This is the point [`USQ140`](../../unspecified-behaviour.md): refused, unless you accept it. If your programs are precompiled so today, set `--unspecified USQ140=unguaranteed`, or in `cobaltite.toml`

  ```toml
  [unspecified]
  rules = { USQ140 = "unguaranteed" }
  ```

  and `:P` is the item which the whole entry describes, with a warning.
- A parameter of `WHENEVER ... DO CALL "SUB" USING P` is no host variable, as Pro\*COBOL writes it into a `CALL` of COBOL. It can be in a copybook, and outside a Declare Section. For the same reason a second item of the name in a copybook counts: `USING P` is then ambiguous and refused, where an earlier Cobaltite took the one in the program. Give the item a name which no other one has, or move it to an item of its own and name that one.
- With a second entry of the name wholly in the program, `:P` is ambiguous and refused: Pro\*COBOL takes `01 P COPY M.` without an error (README of 11.1, bug 616243), and no page tells whether it then knows `P` by it. Qualify the other one, `:G.P`; if that one is not whole in the program either, write it so, in a group whose name no other definition has. An entry which begins with words of `REPLACING` is not one which it reads, and does not count.

| Value | Manual | What Cobaltite does |
|---|---|---|
| `ANSI`, the default | Columns 1 to 6 for a sequence number, 7 the indicator, area A 8 to 11, area B 12 to 72 (26, Coding Areas, GUID-776F3ADD; 10.2, 2-8). 8.0.5 adds: "You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)" (Programmer's Guide 8.0.5, 3-2); the later guides drop the parenthesis and do not speak of columns 73 to 80 | Only the format FIXED, whose program text ends at column 72 too. Columns 73 to 80 are ignored, as 8.0.5 says, the older guide counting where the later ones are silent; FIXED leaves them out as well, so `run` says nothing of them, but for a warning of the parser when END-EXEC itself goes on past column 72 and the statement has no end; the lint rule `SQL008` (`lint.sql.identification-area`, info, [lint.md](../lint.md#lint-sql-identification-area)) shows text there on the lines of a block of EXEC SQL or EXEC ORACLE. Also when FORMAT is not given (decided by the user). A line read in the format FREE, VARIABLE or TANDEM is refused, also after a `$SET SOURCEFORMAT` of Micro Focus |
| `TERMINAL` | 1.8 and 8.0.5: columns 1 to 6 "are dropped" ("are omitted" in 8.0.5), "making column 7 the leftmost column" (Pro\*COBOL Supplement 1.8, A42524-1, chapter 1, Coding Area; Programmer's Guide 8.0.5, 3-2). 8.1.5 to 26: "COBOL statements can begin in column 1 (the left-most column), or column 1 can be the indicator area" (8.1.5, 2-12; 26, GUID-776F3ADD) | Refused: the releases describe it in two ways, and Cobaltite does not read the format TERMINAL (see [compatibility.md](../../dialects/compatibility/README.md)) |
| `VARIABLE` | From 11.1 on (11.1, 14-17; 26, GUID-B054DAC4). "Pro\*Cobol now supports B area length up to 253 when a Pro\*Cobol application is precompiled with the FORMAT=VARIABLE IRECLEN=300 options" (26, 5.7 Flexible B Area Length, GUID-B871F7A4; 11.1, 5-16). The manual gives no length for VARIABLE alone, so the length of a line is that of IRECLEN | The format VARIABLE: set where no format is given; a line read in another format is refused. Refused before 11.1 (`--sql oracle:10.2`). A line has IRECLEN columns, 80 by default |

Without FORMAT, ANSI applies, as the manual gives it as the default (26, GUID-B054DAC4; 10.2, 14-16). The user decided so.

<a id="procobol-ireclen"></a>

IRECLEN, the length of the input lines, is taken as the guides give it. ORECLEN, the length of the output lines, is taken only for the check below, as it changes nothing else here.

| | Manual | What Cobaltite does |
|---|---|---|
| Syntax and default | `IRECLEN=integer`, default 80, "Specifies the record length of the input file" (8.0.5, 7-25; 9.2, 14-25; 10.2, 14-19; 11.1, 14-20; 26, 14.8.25, GUID-251BA944; Programmer's Guide to the Oracle Precompilers 1.8, A42525-1, chapter 6) | 80 when not given |
| Inline | "Cannot be entered inline" (the same pages; for ORECLEN 10.2, 14-24 and 26, GUID-0CB1B401) | IRECLEN, ORECLEN and FORMAT are refused in `EXEC ORACLE OPTION` |
| Values | "The maximum value allowed is system-dependent": no page gives a maximum | Any positive whole number |
| With ORECLEN | "The value you specify for IRECLEN should not exceed the value of ORECLEN" (the same pages); ORECLEN has a default of 80 (26, GUID-0CB1B401) | IRECLEN above ORECLEN is refused (decided by the user). The example of FORMAT=VARIABLE gives IRECLEN=300 without ORECLEN (26, GUID-B871F7A4), which contradicts this; here it needs ORECLEN=300 or more |

- Text after column IRECLEN is refused, as no page tells what Pro\*COBOL does with it. With FORMAT=ANSI and the default of 80 a line has its identification area in columns 73 to 80 and nothing after it.
- A tab goes to the next stop of 8 columns, in every dialect, as in Oracle's sample LOBDEMO1.PCO (GUID-F7E1C804). In IRECLEN it counts as one byte. Two cases with the dialect MF are refused ([below](#procobol-tab)).
- Columns, IRECLEN and ORECLEN count bytes of the encoding in which the source is read (`--encoding`), as the user decided. The evidence is indirect, as no page says it of input lines ([evidence.md](../../evidence/sql.md#procobol-multibyte-columns)):
  - bugs 265143 and 606918 (READMEs of 8.0.5 and of 10.1) cut the generated lines by bytes, "72 *bytes* not columns";
  - Pro\*C reads its source as bytes of the character set of NLS_LANG (COMP_CHARSET, Pro\*C/C++ 9.2);
  - the coding areas "can be overridden by your compiler's rules" (26, GUID-776F3ADD).
- So a line in Shift_JIS or EUC runs when its bytes fit: text up to column IRECLEN in bytes. Cobaltite reads such a source in bytes as well ([the encoding of the source](README.md#the-encoding-of-the-source)), so a katakana of half width in EUC takes two columns and the text after it can move into columns 73 to 80 of a block, which are ignored; the same line in Shift_JIS keeps it in area B (test `pro_cobol_columns_of_euc_and_shift_jis`; [evidence.md](../../evidence/micro-focus.md#euc-halfwidth-kana-columns)).
- A character across 6/7, 7/8 or 72/73 of a line of a block, such as one of full width or § of Shift_JIS in columns 72 and 73, is refused, as no guide tells in which area Pro\*COBOL takes it ([comment lines and area ends](#procobol-block-area-ends) tells what is not refused). A character whose bytes are not known (U+FFFD for bytes which were no character, or one which the encoding does not have, such as U+FFE8 to U+FFEE in Shift_JIS) is refused in any line, as the column of the text after it is not known.
- A source read as UTF-8 has only ASCII from 11.1 on, comments included: "Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code" (11.1, B28428-03, 4-30; 26, GUID-E8EED541). A kind without a version takes this rule too. Before 11.1 (`oracle:10.2` and lower) a line in UTF-8 counts its bytes, as in any other encoding. The text of an SQL statement which goes to the database is still refused there with a character other than ASCII and NLS_LANG UTF8 or AL32UTF8: the manuals of 10.2 and lower have no such page, so what Pro\*COBOL sends is not known, and Cobaltite refuses what is not known (design.md; [the same character set as the database](sqlca.md#the-same-character-set-as-the-database), test `static_text_not_converted_to_nls_lang_guid_e8eed541_guid_302cbdbc_guid_50be1bb8`). Cobaltite reads a source of Pro\*COBOL in bytes of UTF-8 as well, so only text after IRECLEN and a character across the end of an area of a block are refused.
- In a project without `format`, FORMAT=VARIABLE gives the format of each file by its own `sql` and options, those of `--precompiler-option` included; another precompiler, or options without FORMAT=VARIABLE, keep the format of `[source]`.
- The 253 columns of VARIABLE only hold "with the FORMAT=VARIABLE IRECLEN=300 options". Cobaltite's own VARIABLE format ends at column 250 (see [compatibility.md](../../dialects/compatibility/README.md)), a limit which rests on no Oracle page: with a larger IRECLEN, text after column 250 is refused by that limit.
- The FORMAT page leaves the rest to the platform: "The format of input lines is system-dependent. Check your system-specific Oracle manuals, or your COBOL compiler."
- Tests: `comp5_is_refused`, `format_values`, `ireclen_values` and `input_line_problems_by_format_and_ireclen`, `input_line_problems_by_counting` (crates/cobaltite-rules), `oracle_options` (crates/cobaltite-interp/tests/sql), `pro_cobol_format_and_ireclen` and `pro_cobol_line_rules_in_include_members` (apps/cobaltite-cli/tests/input.rs), `pro_cobol_format_variable` (crates/cobaltite-project).

<a id="procobol-tab"></a>

**A tab in a line of EXEC SQL.** It goes to the next stop of 8 columns, so a block behind tabs is read as one behind spaces. `--tab-length` gives other stops, but not with the dialect MF, which has SOURCETABSTOP for them.

Two cases stop before anything runs, as Micro Focus (HRCDRHCDIRCE) and `cobc` 3.2 (measured) pad a tab with spaces and no guide tells whether Pro\*COBOL does so too:

- in every dialect a tab in a literal of the block, which would reach the database as a tab or as spaces;
- with the dialect MF a tab for which SOURCETABSTOP or NOSOURCETABSTOP gives another stop than that of 8 columns.

```
line 7: not supported: a tab in a line of EXEC SQL of Pro*COBOL, in a literal or where SOURCETABSTOP gives another stop than that of 8 columns: … (USQ052 …)
```

- What to do for a literal: write what is meant, spaces or the character, as in `WHERE N = 'A' || CHR(9) || 'B'`.
- What to do for other stops: write spaces in the lines of the block.
- To take both as the compiler reads them, give `--unspecified USQ052=unguaranteed`. The program runs with a warning. MF and GnuCOBOL then have spaces in the literal; IBM and the default dialect keep the tab.
- A block in a copybook of COPY is refused as such, also behind a tab ([above](#procobol-exec-sql-in-copy)). With the default dialect, IBM and GnuCOBOL older versions of Cobaltite did not find a block behind a tab there and ran the program. Include the member with `EXEC SQL INCLUDE`.
- Text which tabs put behind column 72 is not read in the format FIXED, as text there behind spaces.

<a id="procobol-block-area-ends"></a>

In a block of EXEC SQL only three area ends change what Pro\*COBOL reads: 6/7, 7/8 and 72/73. Comment lines are not checked after column 7, and a character across 72/73 inside an SQL comment is read ([evidence.md](../../evidence/sql.md#procobol-areas-tabs-host-whenever)).

- **11/12, the end of area A.** Not checked. EXEC SQL belongs in area B, "columns 12 through 72" (26, Coding Areas, GUID-776F3ADD; 19c, 2.2.4, 2-10), but the only message about area A is where the keyword begins: "PCB-00403 EXEC statement cannot begin in Area A" (Error Messages 9.2, A96525-01, p. 43-19; 11.2, E17766-03, p. 108-15). A character of more than one byte is never the E of EXEC, so it reads the same in either area.
- **Comment lines.** A line of a block with `*` in column 7, counted in bytes, is not checked for area ends or for a tab after column 7: "COBOL comment lines start with an asterisk (*) in the indicator area" (26, Comments, GUID-EA15DD4C; 19c, 2.2.6, 2-10), so all its text is comment. A tab before column 7 moves the indicator to its stop. A line with `/` in column 7 is checked as SQL text, as the page names only the asterisk.
- **SQL comments.** A character across 72/73 inside an SQL comment is read: after `--` or `*>` which the line opens outside a literal, or inside `/* ... */`, also one opened on an earlier line of the block. The comment means nothing whichever bytes Pro\*COBOL keeps, as "columns 73 through 80 are ignored" (8.0.5, 3-2). Only columns 8 to 72 open or close a comment. A literal goes on to the next line only on a continuation line, from its quotation mark (26, Continuation Lines, GUID-11119814; 19c, 2.2.7, 2-10), and Cobaltite reads it so. After END-EXEC the text is COBOL ("END-EXEC.    -- illegal Comment", GUID-EA15DD4C), so no comment is taken there.
- **Still refused:** a character across 6/7 or 7/8 in any line; one across 72/73 in a literal, in a word, also one which goes on after `--` such as `:A--B`, or after END-EXEC.
- **The COBOL side.** Pro\*COBOL comments the lines of a block out before the compiler reads the source, so the check of the columns for the compiler ([the encoding of the source](README.md#the-encoding-of-the-source)) leaves a character across an area end on a block line in fixed format to the rule above. There is one rule for such lines, so the two checks cannot differ.
- Tests: `pro_cobol_comment_lines_of_a_block_have_no_area_check`, `pro_cobol_multibyte_across_72_in_an_sql_comment_is_read` and `pro_cobol_sql_comments_over_lines_of_a_block` (crates/cobaltite-rules), `pro_cobol_comment_lines_of_a_block_are_read` (apps/cobaltite-cli/tests/input.rs, through `run`).
