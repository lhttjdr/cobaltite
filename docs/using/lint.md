# The linter

The design and the rules of `cobaltite lint`.

Related: [unused values](unused-values.md), why `DAT001` and `DAT003` differ from older versions · [formatter](formatter.md) · [json](json.md) · [semantic-rules](../execution/semantic-rules.md) · [all docs](../README.md)

`cobaltite lint` reports what is legal COBOL but suspicious, risky or against a style, each finding under a
stable rule code, such as `SQL003`. It runs the analysis of `cobaltite check` first, so the errors of `check` come with it; what
`check` finds stays as it is. This page is the design: what is a lint and what is not, the rules and their
settings, suppression in the source, and the output.

Status: steps 1 to 5 of [Steps](#steps) are done, all 7 first rules, and 17 of the later rules. The rules are added a few at a time, each fixed by its own tests; the table in
[Rules](#rules) says which are there.

## Errors and lints

What `check` reports keeps its kind and severity. Only what is legal but doubtful is a lint:

| What `check` finds now | Kind | Is it a lint? |
|---|---|---|
| A source which does not parse | syntax error | no: always an error |
| Syntax outside the chosen dialect (`--strict`) | dialect | no: the dialect checker decides |
| COPY, REPLACE and directives which fail | preprocessing | no |
| A program which is wrong (`Certainty::Sure`): undefined names, wrong types and lengths, argument mismatches | problem | no: always an error, never suppressed |
| What Cobaltite cannot decide (`Certainty::Unsure`): a missing copybook or one which was not read ([copybooks](copybooks.md#a-copy-which-is-not-done-stops-the-program)), syntax not supported yet | uncertain | no: it is about Cobaltite, not the program |
| What compiles but does nothing (`Certainty::Remark`) | remark | yes: each gets a rule code below |

So:

- Errors and uncertain findings cannot be turned off or suppressed. A lint setting never hides a defect.
- The remarks of `check` become lint rules, with the codes in the [table](#rules). `check` still prints them
  as now, with their code; `lint` lets them be configured like any other rule.

## Rules

Each rule has:

- **Code:** the three letters of its group and three digits, as `SQL003`, as the codes of ruff. Each group counts
  from `001`, in the order of the tables here. A code is never changed or reused: a retired rule keeps its code
  in the table, marked retired. The groups: `FLW` flow, `DAT` data, `SQL` sql, `SCP` scope, `STY` style, `SIZ`
  size, `CPY` copy, `CIC` cics, `FIL` file, `NAM` names, `CAL` call, `PRT` portability, `MET` meta.
- **Name:** `lint.<group>.<name>`, lowercase, which says what it is about; never changed or reused either.
- **Source:** where the rule comes from: `ISO` (the standard), `MF`, `IBM`, `CICS`, `Oracle` (the manuals of a
  compiler or product), `check` (the analysis of `check`), `style`, or `lint` (the linter's own comments).
- **Default severity:** `error`, `warning`, `info` or `off`.
- **Basis:** a manual page, the standard, or "style". A rule of style says so. A rule which says something
  is undefined or obsolete names the page which says so, and its test names that page too.
- **Tests:** at least one program which the rule reports and one like it which it does not, in
  `crates/cobaltite-lint/tests`.

`cobaltite lint --list-rules` lists the rules, one on a line with tabs between: code, name, default, source, what
and basis. The table here and the tool cannot drift: a test compares them.

Wherever a rule is named, in `--rule`, `[lint] rules` and the suppression comments, it can be written as its code
(in any case), its name, or the start of codes as the `select` of ruff: a group (`SQL`) or a group and some
digits (`SQL0`) names all rules whose code starts so.

### The rules of `check`'s remarks

These exist; they get codes and settings. `check` prints each remark with its code: `remark: text [FLW001]`.

| Code | Name | Default | Source | What | Basis |
|---|---|---|---|---|---|
| `FLW001` | `lint.flow.never-executed` | warning | check | A paragraph, section or statement which no path reaches (not one with nothing but `EXIT`, `CONTINUE`, `GO TO`, `NEXT SENTENCE`, `GOBACK`, `STOP RUN`, or `EXEC CICS` `RETURN`, `XCTL` or `ABEND` without `RESP` and `NOHANDLE`: these are often there for the form) | flow analysis of `check` |
| `DAT001` | `lint.data.never-used` | warning | check | A value given to an item and never used after. Micro Focus: with `, unless it is reached through A, which T gets` behind it if a program can reach the item [beside an item which it gets](unused-values.md#words-in-a-remark-storage-which-is-passed-to-a-program); so for `DAT002` and `DAT003` | data flow of `check` |
| `DAT002` | `lint.data.used-before-set` | warning | check | An item used before any statement gives it a value, and without `VALUE`. Not told if one CALL passes the item at several places and the program gives any of them a value: the order in the program is not looked at. The value that a program without `RETURNING` in its header gives the item after `RETURNING` comes when the program is done, so it does not count (`CALL 'SUB' USING A RETURNING A`). In a procedure of `XML PARSE`, a value which one event leaves counts for the next one: `DISPLAY A. MOVE 1 TO A.` there is not reported (Enterprise COBOL 6.4 Language Reference SC27-8713-03, pp. 491, 493) | data flow of `check` |
| `DAT003` | `lint.data.never-set` | warning | check | An item used, which nothing gives a value | data flow of `check` |
| `DAT004` | `lint.data.impossible-value` | warning | check | A value of a condition name which its item cannot have | `check` |
| `DAT005` | `lint.data.never-equal` | warning | check | A comparison for equality with a literal which the item can never hold | `check` |
| `DAT006` | `lint.data.truncated` | warning | check | A value which loses its sign, decimals, leading digits or characters where it goes | `check` |
| `DAT007` | `lint.data.not-a-number` | warning | check | A value which is not a number, for a numeric item | `check` |
| `DAT008` | `lint.data.subscripts` | warning | check | An item of a table with fewer subscripts than it needs, which some compilers take as the first occurrence. Not where all occurrences are meant, as in `LENGTH OF`, `SEARCH`, the phrases `NAME`, `TYPE`, `SUPPRESS` and `CONVERTING` of JSON and XML, and `COUNT OF` of RM/COBOL | `check` |
| `DAT009` | `lint.data.undefined-after-constant` | warning | check | A name which is not defined, after a condition on constants, which cobc only warns about | `check` |
| `CAL001` | `lint.call.unknown-program` | info | check | A `CALL` whose programs are not all known | `check` |
| `CAL002` | `lint.call.arguments` | warning | check | Arguments which may not fit the parameters of the program called, as far as is known. Not for a program with `EXEC CICS` and no `USING`: the translator of CICS gives it the parameters `DFHEIBLK` and `DFHCOMMAREA`, which its source does not show, so its arguments count as read and written | `check` |
| `CAL003` | `lint.call.library-routine` | warning | check | A `CALL` or `SET ... TO ENTRY` of a routine of the compiler's library which Cobaltite does not have: the run ends there, a `CALL` also with `ON EXCEPTION` | the page of each routine, in its text; [library routines](library-routines.md) |
| `PRT001` | `lint.portability.not-all-compilers` | warning | check | What not all compilers can do: move, compare, calculate with or pass some kinds of data | `check`, by the rules of each compiler |
| `CIC001` | `lint.cics.commarea` | warning | check | A COMMAREA, a container or the data of `START` which may not fit | `check` |
| `SQL001` | `lint.sql.oracle-ifdef` | info | check | Symbols of `EXEC ORACLE IFDEF` and `IFNDEF` which nothing defines | `check` |
| `SQL002` | `lint.sql.values-first-element` | warning | Oracle | Host tables and scalars together in `VALUES`, of which only the first element is used | Pro\*COBOL Programmer's Guide 10.2, 7-10 |
| `SQL009` | `lint.sql.for-literal` | warning | Oracle | A literal in `FOR` of a statement with host tables (`FOR 25 INSERT`): one page calls it illegal, the syntax of the statements has it; it is executed. Not for release 8.0, where `run` refuses it, nor for `FOR` with a descriptor | Pro\*COBOL Programmer's Guide 10.2, 7-13, E-40 |
| `SQL007` | `lint.sql.cobsql-type` | info | MF | A wrong value of the last `COBSQLTYPE` of `PREPROCESS(cobsql)`, for which COBSQL uses Oracle: the remark CSQL-I-003 | Visual COBOL 12.0, CSQL-I-003 (xqe1742952536056); COBSQLTYPE (pbg1742952534367) |
| `PRT002` | `lint.portability.cobol-dir-rejected` | warning | MF | A directive of `cobol.dir` which the compiler of the chosen level does not have; at Enterprise Developer 2.1 to 2.3 before 2.3 Update 1 and Server Express 4.0 SP2 it goes on without it, and so does Cobaltite. At other levels such a directive is refused | HHBUCHCOMP09 of Enterprise Developer 2.1 to 2.3; 10.2.6.2.1 of cycobc, Server Express 4.0 SP2 |
| `PRT003` | `lint.portability.not-in-set` | warning | MF | A directive in `$SET` whose page does not let it be there: `INTLEVEL` below 4 and `NOINTLEVEL` up to 2.2 Update 1, every `INTLEVEL` from 2.2 Update 2 to 2.3 Update 2, where the value is ignored, an `ARITHMETIC` which changes nothing, such as `"MF"`, up to 2.2 Update 1, and any other directive which its page does not let be in `$SET` where it is used ([list](directives.md#directives-in-the-middle-of-a-program)), such as `INT`, `REFNO`, `NOWB`, `NODOTNET`, `NOILGEN`, `NOJVMGEN` and `NOILINCREMENTALBUILD`, `NOJVMCLASSPATH` before 11.0, and the forms `LIST"filename"`, `LIST()`, `PRINT"filename"` and `PRINT()`. It is taken; up to 2.2 Update 1 `INTLEVEL` from 4 on and an `ARITHMETIC` which changes something are refused. After `P64`, or a higher `INTLEVEL` from outside, a lower one takes the binary items of more than 18 digits away: they are refused where they are | HRCDRHCDIR0X (`不可`, `なし`), HRCDRHCDIRCR, HRCDRHCDIRBL, GUID-A042F670, GUID-1DEEB8CC, HRCDRHCDIR43, HRCDRHCDIR57, GUID-26225580, GUID-6508FD4C; HRCDRHCDIR3T of Enterprise Developer 2.1 to 2.3 Update 2, HRCDRHCDIR1A of 2.2, 2.2 Update 1 and Studio Enterprise Edition 6.0 SP1; rhcdir1a of REUZE Developer 6.0d; cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.1 |
| `PRT004` | `lint.portability.assigned-word` | warning | MF | A word after `ASSIGN TO` which the program has nowhere else, taken as the name of the file in 2.3 Update 1, 2.3 Update 2 and 6.0; in other versions it is a data item. Write the name as a literal, or declare the item and set it, see [ASSIGN](input/README.md#assign) | HRCDRHCDIR1D of 2.3 Update 1, 2.3 Update 2 and 6.0; that of 2.3, 3.0 to 5.0 and 7.0 to 11.0; HRLHLHPDF209 |
| `DAT011` | `lint.data.empty-group` | warning | MF | A group without subordinate items, which has length zero, with `DIALECT"RM"` | COBCH0217 and COBCH0256 with `DIALECT"RM"` (sjz1742952238557) |
| `DAT012` | `lint.data.odd-hexadecimal` | warning | MF | A hexadecimal literal `X"…"` with an odd number of digits, before which one zero is taken: `X"0"` is `X"00"` | message 1080 (emsynt of Server Express 4.0 SP2); HRLHLHCLANU014F001 |
| `DAT013` | `lint.data.empty-literal` | warning | MF | An alphanumeric literal without a character, `""` or `c""`, which is one space | message 1010 (emsynt of Server Express 4.0 SP2; COBCH1010, qbf1742953214218) and COBCH1178 (son1742953227627) |
| `DAT014` | `lint.data.part-beyond-item` | warning | MF | A part with a literal start and length which goes beyond its item of the `LINKAGE SECTION`, such as `L(1:10)` of `PIC X`: it takes what stands behind the item. With `SSRANGE"2"` or `"3"` it is an error, see [SSRANGE](directives.md#ssrange) | COBCH1111 of Rocket Messages 12.0 (jvq1742953222662); HRLHLHCLANU045F005; HRCDRHCDIR6Q |
| `FIL002` | `lint.file.close-no-rewind` | warning | MF | `CLOSE ... WITH NO REWIND` of a line sequential file, which the compiler takes only with `DIALECT"RM"`. The phrase does nothing: leave it out | HRLHLHPDF807 of Enterprise Developer 11.0 (record sequential files only); sjz1742952238557 (not for line sequential files without `DIALECT"RM"`) |
| `FIL003` | `lint.file.plain-write` | warning | MF | A `WRITE` without `ADVANCING` in a record sequential file on disk which other `WRITE`s of the program write with it: the record area alone, without a new line. Not for a printer, `LINAGE`, variable format or EBCDIC data; see [files](files.md#which-write-it-is) | HRLHLHPDFC0E of Enterprise Developer 2.1; system-reference-2-54 of COBOL for UNIX 5.0 |
| `NAM002` | `lint.names.implicit-data-name` | warning | MF | A data-name which is not defined in the Data Division, for which `DIALECT"RM"` assumes an item in the Working-Storage Section | sjz1742952238557; RM/COBOL Language Reference Manual, second edition, pp. 69, 70, 78, 79, 81, 83, 88, 105, 107, 120 |

The suppression comments are findings of rules too:

| Code | Name | Default | Source | What | Basis |
|---|---|---|---|---|---|
| `MET001` | `lint.meta.unused-allow` | warning | lint | A suppression comment which turns off nothing | this page |
| `MET002` | `lint.meta.bad-allow` | error | lint | A suppression comment which names no rule, or is not one of the forms | this page |

### First rules

The first group, in this order. Each is done when its tests are in: all seven are done.

| Code | Name | Default | Source | What | Basis |
|---|---|---|---|---|---|
| `FLW002` | `lint.flow.alter` | warning | ISO | `ALTER` | obsolete in ANSI X3.23-1985 (Appendix C), not in ISO/IEC 1989:2002; GnuCOBOL 3.2 `config/cobol85.conf` (`alter-statement: obsolete`) and `cobol2002.conf` (`unconformable`) |
| `FLW003` | `lint.flow.go-to` | off | style | `GO TO` | style |
| `FLW004` | `lint.flow.fall-through` | info | style | A paragraph which a `PERFORM` runs and which also falls through into the next one or to the end of the program, other than where one `PERFORM` executes both, by `THRU` or as paragraphs of the section which it names | style; `check`'s flow analysis finds it |
| `DAT010` | `lint.data.unreferenced` | info | style | A data item which no statement and no other item refers to | style |
| `SCP001` | `lint.scope.implicit-end` | info | style | `IF`, `EVALUATE`, `READ` and the other statements with a scope terminator, ended by a period instead of their `END-` | style; the explicit scope terminators are those of ISO 1989:1985 |
| `SQL003` | `lint.sql.no-where` | warning | style | `UPDATE` or `DELETE` of embedded SQL without `WHERE` of its own (`WHERE CURRENT OF` is one) nor in the target inline view, which selects the rows it changes | style: it changes every row |
| `SQL004` | `lint.sql.select-star` | warning | style | `SELECT *` or `SELECT t.*` whose columns go into host variables, by `INTO` or by a cursor; not in a subquery nor in `INSERT ... SELECT` | style: the host variables no longer match when columns change |

### Later rules

These later rules are done:

| Code | Name | Default | Source | What | Basis |
|---|---|---|---|---|---|
| `STY001` | `lint.style.magic-number` | off | style | A numeric literal in the procedure division other than 0 and 1, or the numbers of `allowed` | style |
| `SIZ001` | `lint.size.nesting` | warning | style | A statement nested deeper than `max-depth` statements one in another (`IF`, `EVALUATE`, inline `PERFORM`, `SEARCH`) | style |
| `SIZ002` | `lint.size.paragraph` | warning | style | A paragraph with more lines than `max-lines` | style |
| `SQL005` | `lint.sql.unchecked` | warning | style | Embedded SQL with no `WHENEVER SQLERROR` in effect which goes to a paragraph, performs one or stops, and with no test of `SQLCODE` or `SQLSTATE` after it which control can reach before the next SQL statement, also in a paragraph which a `PERFORM` executes, after that `PERFORM`, or in its `UNTIL`, which `WITH TEST AFTER` tests only after the statements it executes. Another item, such as `WS-SQLCODE`, does not count. A `MOVE` of one of them to an item which a condition of the program tests counts as a test, and so does a condition-name (level 88) of one of them. A `WHENEVER` holds for all statements after it in the source file, in the next program too; declarations (`DECLARE`, `VAR`, `INCLUDE`) are left out | style: the error is not handled; WHENEVER in the Pro*COBOL Programmer's Guide 10.2, 8-15 |
| `FLW005` | `lint.flow.go-to-out-of-range` | warning | MF | A `GO TO` from inside the range of an active `PERFORM` to outside it | style: which `PERFORM` returns then differs by compiler and setting (HRCDRHCDIR6T, PERFORM-TYPE; docs/dialects/compatibility/README.md) |
| `CPY001` | `lint.copy.replacing-clash` | warning | style | A name which `COPY ... REPLACING` makes the same as another name of the program | style: two names are the same |
| `SQL006` | `lint.sql.host-length` | warning | Oracle | A character host variable of fewer characters than the `CHAR_LENGTH` of the VARCHAR2 or CHAR column which it gets in `SELECT ... INTO` or `FETCH INTO` | Pro*COBOL Programmer's Guide 10.2, 4-19 (text cut to its host variable); needs the database |
| `CIC002` | `lint.cics.resp-unchecked` | warning | CICS | An `EXEC CICS` command which can return an exceptional condition, with no `RESP`, `RESP2` or `NOHANDLE`, in a program with no `HANDLE CONDITION` or `IGNORE CONDITION`. `XCTL` is one, and `RETURN` with `TRANSID`, `COMMAREA`, `CHANNEL`, `INPUTMSG` or `IMMEDIATE`; `RETURN` without them is not | CICS TS 5.3 Application Programming Reference (SC34-7402-00), pp. 547-549, 882; CICS/MVS 2.1.2 Application Programmer's Reference (SC33-0512-1, 1991), 1.5, pp. 42-44: without `RESP`, `NOHANDLE` or `HANDLE CONDITION` the standard action of most conditions ends the task; style: the condition is not handled |
| `CIC003` | `lint.cics.resp2-without-resp` | warning | CICS | An `EXEC CICS` command with `RESP2` and no `RESP` | CICS TS for z/OS, RESP and RESP2 options: `RESP2` can be given only with `RESP`; style: the command is wrong |
| `FIL001` | `lint.file.status-unchecked` | warning | ISO | An input-output statement of a file with `FILE STATUS`, after which no reachable statement tests the status, or a part of it, before the next input-output statement on the file. A test in a paragraph which a `PERFORM` executes, after that `PERFORM` or in its `UNTIL` counts (with `WITH TEST AFTER` only after the statements it executes), and so does a `MOVE` of the status to an item which a condition of the program tests | ISO/IEC FCD 1989:2001 (COBOL 2002), 9.1.13 and 12.3.4.7: the I-O status of `CLOSE`, `DELETE`, `OPEN`, `READ`, `REWRITE`, `START`, `UNLOCK` and `WRITE` is in the `FILE STATUS` item; style: the status is not tested |
| `SCP002` | `lint.scope.missing-end-program` | warning | MF | A program which contains or is contained in another source unit, or precedes another, without `END PROGRAM` | Micro Focus Language Reference (HRLHLHPDF102 of Enterprise Developer 10.0), End markers, syntax rules: a source unit which contains other source units, is contained in them, or precedes them, must have an end marker; style: the compiler needs it |
| `NAM001` | `lint.names.duplicate-procedure` | warning | ISO | A paragraph which has the name of another paragraph of its section (or of the program when it is in no section), or a section which has the name of another section of the program | ISO/IEC FCD 1989:2001 (COBOL 2002), 8.4.1.1.2 rule 5: if explicitly referenced, a paragraph-name shall not be duplicated within a section; style: two procedures have the same name |
| `FLW006` | `lint.flow.repeated-when` | warning | style | A `WHEN` of `EVALUATE` which repeats the values of an earlier `WHEN` of the same statement, which is chosen first | style: the `WHEN`s are tested in order, and the first match is taken |
| `STY002` | `lint.style.evaluate-no-other` | info | style | An `EVALUATE` with no `WHEN OTHER` | style: when no `WHEN` matches, no statement of the `EVALUATE` runs |
| `SCP003` | `lint.scope.exit-program-main` | warning | ISO | `EXIT PROGRAM` in a main program (one with `STOP RUN`) | ISO/IEC FCD 1989:2001 (COBOL 2002), EXIT PROGRAM: in a program which was not called, no action is taken; style: it looks like the end of the program, but is not |
| `SCP004` | `lint.scope.main-no-stop-run` | info | style | A main program with no `STOP RUN` and no `GOBACK` | style: the program ends by reaching the end of its procedure division; make the end explicit |
| `CIC004` | `lint.cics.handle-after-command` | warning | CICS | An `EXEC CICS` command without `RESP`, `RESP2` or `NOHANDLE` which can run before any `HANDLE CONDITION` or `IGNORE CONDITION` is in effect | CICS TS for z/OS, HANDLE CONDITION: it applies to the commands which follow it; CICS/MVS 2.1.2 Application Programmer's Reference (SC33-0512-1, 1991), 1.5, pp. 42-44: without `RESP`, `NOHANDLE` or `HANDLE CONDITION` the standard action of most conditions ends the task; style: the condition is not handled |
| `SQL008` | `lint.sql.identification-area` | info | Oracle | Text in the identification area (columns 73 to 80) of a line of a block of `EXEC SQL` or `EXEC ORACLE` in fixed format (FORMAT=ANSI of Pro\*COBOL), which is ignored | Pro\*COBOL Programmer's Guide 8.0.5, 3-2: "columns 73 through 80 are ignored" |

No candidate is open now.

**The database of `lint.sql.host-length`:** it compares each character host variable (`PIC X`, `A` or
alphanumeric-edited: its `PICTURE` positions) of `SELECT ... INTO`, and of `FETCH INTO` of a cursor,
with the columns of the select list in order, when all are plain column references. A column is
checked when it is `VARCHAR2` or `CHAR` and its `CHAR_LENGTH` is more than the characters of the host
variable; `NUMBER` columns and numeric host variables are not checked yet. The lengths come from
`ALL_TAB_COLUMNS` (`CHAR_LENGTH` and `DATA_LENGTH`, of the table in the schema which the program names,
as `SCOTT.EMP`, or else in that of the user of the connection), so the rule needs the database. Not
checked are the columns of a query in `FROM` or `WITH`, of a table of a database link (`@`), and of a
table with `PIVOT`, `UNPIVOT`, `MATCH_RECOGNIZE`, `HIERARCHIES` or a list of names for its columns:

- `cobaltite lint --sql oracle --input <desc.toml>`: `[database]` in the description has `connect`.
  Without `--input`, without `connect`, or with the rule `off`, it does nothing and connects to
  nothing. A file of a `--project` in which the settings say `sql = "oracle"` is not checked yet.
- The credentials are not in a file: `COBALTITE_DATABASE_USER` and `COBALTITE_DATABASE_PASSWORD` in
  the environment. Without both, lint says so and stops with exit code 2; a database which cannot be
  reached, or refuses them, stops it with exit code 3.
- It needs the cargo feature `oracle`. Tests with Oracle Database are `ignored` without
  `COBALTITE_ORACLE`, as the other Oracle tests (`tools/oracle-test.sh`), and say so.

<a id="lint-sql-identification-area"></a>

**`lint.sql.identification-area` (`SQL008`):** it shows text in the identification area (columns 73 to 80) of a line of a block of `EXEC SQL` or `EXEC ORACLE` in fixed format, as a statement cut at column 72 is read without the rest. Pro\*COBOL ignores those columns with FORMAT=ANSI, and so does Cobaltite ([FORMAT](input/procobol-options.md#comp5-and-format)); the parser only warns when `END-EXEC` itself goes on past column 72, as the statement then has no end.

- Basis: "You must code EXEC SQL and EXEC ORACLE statements in columns 12 through 72 (columns 73 through 80 are ignored)" (Pro\*COBOL Programmer's Guide 8.0.5, 3-2). The later guides drop the parenthesis and say nothing of these columns.
- One finding a line, with the text, where the identification area starts. When the text before it goes up to the area without a space, the finding adds that a word may be cut there.
- The area is counted in the columns in which the line is read (bytes, tabs), and holds what follows column 80 too.
- `EXEC ORACLE` as a statement (`OPTION`) is checked like `EXEC SQL`. A directive on one line (`EXEC ORACLE IFDEF ... END-EXEC.`) takes the rest of its line as a comment, so its finding stands at the directive and shows the text from column 73.
- Not on comment lines of the block, whose text is all comment, nor on lines outside a block: there columns 73 to 80 are the identification area of the compiler.
- Default info, as these columns often hold sequence numbers or change marks; `--rule SQL008=warning` makes it fail the command.
- A line in fixed format has no room for `*>` after column 72, so it is turned off with `allow-next`, `allow-paragraph` or `allow-file`.
- Tests `sql_identification_area_by_programmers_guide_805_page_3_2` and `sql_identification_area_of_exec_oracle_by_programmers_guide_805_page_3_2` (crates/cobaltite-lint/tests/sql.rs).

## Settings

The settings are in `cobaltite.toml`, read with `--project` as for the other commands, in a `[lint]`
section:

```toml
[lint]
# The severity of all rules of a source: "error", "warning", "info" or "off".
sources = { style = "info" }
# The severity of rules, by code, start of codes or name. Rules not named keep their default.
rules = { FLW003 = "warning", SQL004 = "off", SIZ = "info" }

# For some files only: after [lint], so that it wins for them.
[[override]]
files = "old/**"
lint = { rules = { FLW003 = "off" } }
```

- The order for each file: the defaults, then the `sources` of `[lint]` and of each `[[override]]` whose
  `files` match it, then their `rules` in the same order, then `--rule CODE=severity` of the command line,
  which can be given more than once. So a rule named on its own wins over its source.
- A code, start of codes or name which is no rule, a source which is not one of those of [Rules](#rules), or a
  severity which is not one of the four, is a mistake of `cobaltite.toml`. `check` and `lint` stop with exit code 2, whichever files they read.
- A setting for an error or an uncertain finding of `check` is such a mistake too: they have no code here.
- With `--project`, `check` and `lint` read each file with the settings of the project for it (format,
  dialect, copybooks, SQL and the rest), as `run` does. The options of the command line which say the
  same are refused, as for the other commands.
- `--grammars` and `--word-length` are among them, in every command which takes `--project`, also when the folder does not exist: the project gives them as `grammars` and `word-length` of its `[parser]`, and the message says so (test `grammars_with_a_project_are_refused`).
- `[lint]` does not change what `check` prints.
- A rule with options takes them in `[lint.options."CODE"]`, by its code or name: `max-lines` of `SIZ002`
  (default 100), `max-depth` of `SIZ001` (default 5), and `allowed` of `STY001` (a list of numbers,
  default none; 0 and 1 are always allowed). An option of a rule which has none, a name which is not an
  option, a value of another kind, or a number below its least (1) is a mistake of the file, as a rule
  which is not one. `[[override]]` takes options for its files too.
- Not yet: other line endings than the usual ones (`[parser]` `line-endings`, `sticky-line-endings`).
  `check` and `lint` refuse them with `--project`, as their parser does not take them for one file.

## Suppression in the source

A comment turns off rules for a part of the source. It is an ordinary comment, so every compiler ignores
it:

- In fixed form, a comment line: `*` in the indicator area, which every dialect takes (Micro Focus also
  with `MFCOMMENT`, HRCDRHCDIR4F).
- The inline `*>` only where the dialect has it; the parser already takes it only there.

The text after the comment marker:

| Text | Turns off |
|---|---|
| `cobaltite-lint: allow CODE[, CODE...]` at the end of a line, after `*>` | that line |
| `cobaltite-lint: allow-next CODE[, CODE...]` on a line of its own | the next line which is not a comment |
| `cobaltite-lint: allow-paragraph CODE[, CODE...]` in a paragraph or section | that paragraph or section |
| `cobaltite-lint: allow-file CODE[, CODE...]` anywhere | the file, or the copybook it is in |

```cobol
      * cobaltite-lint: allow-next FLW003
           GO TO 9000-ABEND.
```

- The rules are written out, each as a code, a start of codes (`SQL`) or a name; there is no "all". One which
  is not a rule is reported as an error (`MET002`).
- A suppression which turns off nothing is reported itself, as `MET001` (warning), so that
  stale ones are found. One whose rules are all off by the settings is not reported.
- Errors and uncertain findings of `check` cannot be suppressed.

## Output

- **Text:** like `check`: `file:line:column: severity: text [CODE]`.
- **JSON:** `cobaltite lint --json`, the document of `check --json` with `"command":"lint"`. Each finding has
  its code as `id`, its `name`, `group` and `source`, its `severity` and `position`, written as `check --json` writes them, with the same positions as the
  export of control flow and data flow: 1-based lines, columns counted in characters, and `copy` for the
  chain of `COPY` statements. A rule may add `related` (for example the `PERFORM` of a fall-through) and,
  where the change is certain, `fixes`.
- **Exit code:**
  - 0 nothing found;
  - 1 an error, or a lint finding of severity error or warning;
  - 2 the settings or the command line are wrong;
  - 3 a file could not be read.

  A finding of severity info does not change it, nor does what `check` is not certain of, such as a source without a program, nor a copybook which [cannot be read alone](source-units.md#a-copybook-which-is-a-part-of-an-entry).

## Where it is

- **Crate:** `crates/cobaltite-lint`. Each group of rules has a file of its own under `src/rules/` (see
  [Writing a rule](#writing-a-rule)), with its IDs, defaults, bases and the functions which find them. They
  walk the model of `cobaltite-semantics`: the `Program`, its flow and data flow, and the tree.
- **Settings:** a `[lint]` field in the `Config` of `cobaltite-project`.
- **Command:** `lint` in `apps/cobaltite-cli`, beside `check`.
- **Later:** the language server shows the findings with the rule code as the code of the diagnostic.

## Writing a rule

Each rule lives in the file of its group under `crates/cobaltite-lint/src/rules/`, one author per file:

- `flow.rs`, `scope.rs`, `sql.rs`, `data.rs`, `size.rs`, `style.rs`, `copy.rs`, `cics.rs`, `file.rs`,
  `names.rs`: the rules of their group; `meta.rs` has the names of the rules about the linter itself;
  `mod.rs` calls the group
  functions, in order. A new group is a new file, with `pub mod <group>;` in `rules/mod.rs`.
- The table `RULES` and the `RuleOption`s in `crates/cobaltite-lint/src/lib.rs` are the registry. Only the
  owner of the linter edits it and `rules/mod.rs`: a new rule is registered there with its name, code,
  source, default severity, `what`, `basis` and options.
- A rule returns `(name, node, text)`: the node is where the finding is, its first token the line and the
  column shown. Severity, `off`, suppression comments and `--rule` are applied by `finding()` in `lib.rs`;
  a rule does not look at them. Rules on the model skip programs with gaps (`flow.complete`, `gaps`), as
  the remarks of `check` do.

What to write, in the same change:

- **Name and code:** `pub const X: &str = "lint.<group>.<name>";` in the group file (lower case, `-` in names;
  the group is its file), re-exported in `rules/mod.rs`; in `RULES` the next free code of its group (a new group
  gets three letters of its own in `GROUPS`), and its source. Neither is ever changed nor used again.
- **Basis:** a manual page (its ID, such as `HRLHLHPDF…`, `HRCDRHCDIR…` or `GUID-…`) and what it says; a
  standard (for example ANSI X3.23-1985 Appendix C); "measured" with how; or "style" with the reason in a
  few words. Vendor compilers are never compared (GnuCOBOL with any `-std` is fine). A manual page cited in
  the docs or in the rule is checked by `cargo test -p cobaltite-rules --test manual_pages`, which needs a
  test naming it.
- **Options:** a rule which takes them lists them in `RULES` as `RuleOption` (name, what, default, least
  value), reads them with `settings.int`/`settings.ints`, and its test covers the defaults and what is
  refused.
- **Docs, in the same commit:** a row in the table of [Rules](#rules) in `docs/using/lint.md`, `docs/zh/using/lint.md`
  and `docs/ja/using/lint.md`: `| `CODE` | `name` | default | source | what | basis |`. `the_docs_have_the_rules`
  compares the name, default and source with `RULES`; `every_remark_has_a_rule` and `codes_and_sources` check the
  form and uniqueness of names and codes. Mention the
  options in [Settings](#settings).
- **Tests:** `crates/cobaltite-lint/tests/<group>.rs` with `mod common; use common::*;` (`lint`,
  `lint_with`, `lint_options`, `lint_in` give line, name and severity). Test what is found, what is not,
  and that a comment turns it off; name the basis in the test's comment. End-to-end tests of the CLI
  (`--project`, `--rule`, `--json`) go in a new file `apps/cobaltite-cli/tests/lint_<group>.rs`: with
  `--json` a finding has the code of the rule as `id`, `kind` `"lint"`, and a position as `check --json` gives it.
- **Before committing:** merge `main` first, small batches often; `cargo check --tests` has no warnings;
  run the tests of `cobaltite-lint` and `cobaltite-cli`; report the sha.

## Findings on names with their groups, and on sections used as functions

**`FIL001` finds the `FILE STATUS` item also where it is named by `::`, as `G::ST`, so a `lint` which reports it as an error can fail for such a program.** This concerns Micro Focus from level 9.0 on. Example, `SHOW.cbl`:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT F ASSIGN "show.dat" FILE STATUS IS G::ST.
DATA DIVISION.
FILE SECTION.
FD F.
01 R PIC X(10).
WORKING-STORAGE SECTION.
01 G.
    05 ST PIC XX.
PROCEDURE DIVISION.
    OPEN OUTPUT F
    MOVE "A" TO R
    STOP RUN.
```

```
cobaltite lint --dialect MF --format free --rule FIL001=error SHOW.cbl
```

```
SHOW.cbl:15:5: error: OPEN of file F has no test of FILE STATUS ST which control reaches after it [FIL001]
```

Test the status after the `OPEN`, or turn the rule off with `--rule FIL001=off`:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT F ASSIGN "show.dat" FILE STATUS IS G::ST.
DATA DIVISION.
FILE SECTION.
FD F.
01 R PIC X(10).
WORKING-STORAGE SECTION.
01 G.
    05 ST PIC XX.
PROCEDURE DIVISION.
    OPEN OUTPUT F
    IF ST NOT = "00" DISPLAY "no file" END-IF
    MOVE "A" TO R
    STOP RUN.
```

Other points:

| Program | What Cobaltite does |
| --- | --- |
| `DEPENDING ON N OF G` or `G::N`, N before its table in G | no message; it runs with `ODOSLIDE` too |
| `MOVE RETURN-CODE TO N OF G` without a platform | runs; only a group itself is refused as the receiver |
| `SET G::C TO TRUE` in a user function | runs |
| the same names in `cobaltite analyze` | the statement reads N, and not G; `SEARCH G::T` uses the index of T |
| `STOP "WAIT FOR TAPE"` which no path reaches | `FLW001`: it shows the text and goes on |
| `DECLARE D AS BINARY-LONG = PLUS(3)`, with a section PLUS | PLUS counts as executed: no `FLW001` for it, and its statements get the other remarks, such as `DAT003` |

## Names of programs in items

`CALL PGM` calls the program whose name is in the item. `check`, `lint`, the graph and the index take the names which the `VALUE` clauses and the `MOVE` statements give it, wherever these stand. A `MOVE` to a part of the item, `MOVE "B" TO PGM (4:1)`, changes these bytes of the name.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. MAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 PGM PIC X(8) VALUE "SUBA".
01 OTHER PIC X(8) VALUE "SUBA".
01 A PIC X(2) VALUE "ab".
PROCEDURE DIVISION.
    MOVE "B" TO PGM (4:1).
    CALL PGM USING A.
    MOVE "X" TO OTHER (1:1).
    MOVE "SUBB" TO OTHER (1:4).
    CALL OTHER USING A.
    STOP RUN.
END PROGRAM MAIN.
IDENTIFICATION DIVISION.
PROGRAM-ID. SUBA.
DATA DIVISION.
LINKAGE SECTION.
01 L PIC X(2).
PROCEDURE DIVISION USING L.
    DISPLAY "SUBA " L.
    GOBACK.
END PROGRAM SUBA.
IDENTIFICATION DIVISION.
PROGRAM-ID. SUBB.
DATA DIVISION.
LINKAGE SECTION.
01 L PIC X(2).
PROCEDURE DIVISION USING L.
    DISPLAY "SUBB " L.
    GOBACK.
END PROGRAM SUBB.
```

`PGM` has a `VALUE` and parts of one place: it can name SUBA and SUBB, and the arguments of its `CALL` are compared with both. `OTHER` gets two parts that overlap, and which bytes remain depends on the order of the statements, so its names are not all known. `check` tells that and compares nothing:

```text
SHOW.cbl:13:10: remark: the programs which OTHER names are not all known: OTHER is given values in parts; it can name SUBA [CAL001]
```

| The item gets | What `check` and `lint` tell |
|---|---|
| parts of one place, and has a `VALUE` | nothing, or `CAL002` if the arguments do not fit one of the programs: correct the arguments. `MOVE SPACE TO PGM (4:1)` gives the name SUB |
| parts of two places, a whole `MOVE` beside a part, or a prefix and a suffix in two items of a group which both change | `CAL001`. The graph has no `CALLS` for this statement |
| a part with a variable, `PGM (N:1)` | `CAL001` |

What changes for you against an older version of Cobaltite, in every dialect:

| Your source has | Earlier result | Result | What to do |
|---|---|---|---|
| a `MOVE` to a part of one place, as `MOVE "B" TO PGM (4:1)` | the arguments were compared with a program B, which can have ended `check` with status 1 | they are compared with SUBA and SUBB | nothing, or correct the arguments of SUBB |
| `MOVE SPACE TO PGM (4:1)` | nothing was told | they are compared with SUB, which can end `check` with status 1 | correct the arguments |
| a prefix and a suffix which both change, also with `VALUE SPACES`, or parts of two places | the arguments were compared with every name which can be put together | `CAL001`, and nothing is compared; the graph has no `CALLS` there | to have them compared, give the item the whole name |
| an item which redefines one with a `VALUE` | that name was not known | it is one of the names | nothing, or correct the arguments |

The run is the same in each case. To have the programs known, give the item the whole name:

```cobol
    MOVE "SUBB" TO OTHER.
```

## A reference modification within a subscript

**`check` and `lint` tell of `T(FUNCTION NUMVAL(P(1:1)))` what they tell of `T(2)`, as the reference modification is one of P (HRLHLHCLANU045F005).** `check` ends with status 1 for some programs for which it ended with 0. What a run does otherwise is in [other results](other-results.md#a-reference-modification-within-a-subscript).

| Dialects | What is told as a problem | What to do |
| --- | --- | --- |
| Micro Focus | text which is moved to such a number, or put there by `INITIALIZE`: `"ab" does not represent an integer, so zero is moved to T (HRLHLHPDFA02)` | Move `ZERO`, or a number |
| Micro Focus, IBM, GnuCOBOL | `MOVE` of such a pointer or index; `SET` of an index and a pointer to each other; comparison of one with text, for IBM and GnuCOBOL of a pointer with a number too | `SET`, and a comparison with another pointer or index |
| IBM, GnuCOBOL; Micro Focus to and from `PIC A` | `MOVE` of such a number with decimals or in floating point to characters | An integer of `USAGE DISPLAY`, or an edited item |
| IBM | comparison of such a number which is binary, packed decimal or has decimals with an item `PIC X` | The same |
| IBM, GnuCOBOL; Micro Focus for pointers and indexes | `STRING` of such an item which is not of `USAGE DISPLAY` | Move it to an item of `USAGE DISPLAY` |
| Micro Focus, IBM, GnuCOBOL | `INSPECT … REPLACING ALL "a" BY X(…)` with an element of another length | Texts of the same length |
| Micro Focus, IBM | `UPPER-CASE`, `REVERSE` and `TRIM` of such a number of any usage | An item `PIC X` |
| IBM, GnuCOBOL | `MOVE SPACES` to such a numeric-edited item | `MOVE ZERO`, or an item `PIC X` |
| Micro Focus, IBM, GnuCOBOL | such an argument of a `CALL` which is binary, for a parameter which is not | Describe the parameter as the argument is |
| Micro Focus, IBM, GnuCOBOL | such an argument of a `CALL` with another number of decimals than the parameter, or with fewer bytes, with what comes behind it, than the program uses | Describe the argument as the parameter is |
| Micro Focus | such an argument of a routine of the library which is shorter than its page has it: `CALL "CBL_CHECK_FILE_EXIST" with an item for file-details which is shorter than its 16 bytes` | An item of that length; the run refuses the shorter one too |
| Micro Focus, IBM, GnuCOBOL | a program which uses such an element of its parameter, where the argument ends before it; also a parameter which is itself a subscript, the start of a part or an argument of a function there | Make the argument as long as the parameter |

With this program `cobaltite check` ends with status 1:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOW.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 P PIC X(3) VALUE "231".
01 A PIC X(5) VALUE "abcde".
01 G.
   05 LN PIC S9(9) COMP-5 OCCURS 3 VALUE 3.
PROCEDURE DIVISION.
    CALL "SHOWN" USING LN(FUNCTION NUMVAL(P(1:1)))
    CALL "SHOWT" USING A
    STOP RUN.
END PROGRAM SHOW.
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOWN.
DATA DIVISION.
LINKAGE SECTION.
01 L PIC 9(4).
PROCEDURE DIVISION USING L.
    DISPLAY L
    GOBACK.
END PROGRAM SHOWN.
IDENTIFICATION DIVISION.
PROGRAM-ID. SHOWT.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 P PIC X(3) VALUE "131".
LINKAGE SECTION.
01 L.
   05 F PIC X(4).
   05 T PIC X(3) OCCURS 3.
PROCEDURE DIVISION USING L.
    DISPLAY T(FUNCTION NUMVAL(P(1:1)))
    GOBACK.
END PROGRAM SHOWT.
```

```text
SHOW.cbl:10:24: problem: LN(FUNCTION NUMVAL(P(1:1))) is binary, but L of SHOWN is DISPLAY
SHOW.cbl:11:24: problem: SHOWT uses 7 bytes of L, but A has only 5 bytes
```

With `L` of SHOWN as `PIC S9(9) COMP-5` and `A` as `PIC X(13)` it tells nothing and ends with status 0.

## Validation on MF, Pro*COBOL and CICS code

The linter was run with the defaults of every rule on code written for Micro Focus
and Pro*COBOL which is not NIST. The corpus has 355 programs which parsed, and 8 which did not
parse and were left out. The rules reported 35,272 findings. False positives were fixed in six
rules; the rest are findings which hold for the code found. The generated corpus is
`parse_speed write-corpus DIR 200 120` (25,252 lines with the 24 copybooks counted once).

| Corpus | Files | Parsed | Lint findings | Rules with findings |
|---|---:|---:|---:|---:|
| Generated Pro*COBOL programs, about 120 lines each, MF, shared copybooks, EXEC SQL | 200 | 200 | 34,167 | 7 |
| Pro*COBOL samples of `apps/cobaltite-cli/tests/oracle`, each with its options | 38 | 38 | 755 | 6 |
| Complete programs in string literals of `crates/cobaltite-interp/tests` and `crates/cobaltite-java/tests`, unique; MF, GC or RM dialect as their tests read them; free format | 125 | 117 | 350 | 11 |

| Rule | Default | Generated | Oracle | Test sources | Total | What it is |
|---|---:|---:|---:|---:|---:|---|
| `DAT010` | info | 28,322 | 4 | 36 | 28,362 | items never referenced; the records of shared copybooks bring many fields which a program does not use |
| `SCP001` | info | 1,600 | 38 | 191 | 1,829 | statements without their `END-`; the test programs are short and write sentences with periods |
| `DAT003` | warning | 1,725 | 0 | 1 | 1,726 | items used and never given a value; in the generated programs the record fields the SQL sends are not set, and one test adds to an unset `COMP-2` |
| `SQL005` | warning | 800 | 695 | 5 | 1,500 | SQL with no error handling; the generated error paragraphs run `ROLLBACK` after `WHENEVER SQLERROR CONTINUE`, and the Pro*COBOL samples are tests which do not check errors |
| `DAT001` | warning | 1,113 | 3 | 5 | 1,121 | values never used: a value set and overwritten before it is read, or never read; the generated programs and three samples |
| `FLW001` | warning | 600 | 0 | 3 | 603 | paragraphs and sections never executed; three error paragraphs of each generated program are copied but never performed |
| `FIL001` | warning | 0 | 0 | 87 | 87 | input-output without a test of `FILE STATUS`; the test programs display the status without testing it |
| `SCP004` | info | 0 | 0 | 19 | 19 | a program without `STOP RUN` or `GOBACK` which no other code calls, with no `LINKAGE SECTION` and no parameters: it ends by falling off the end |
| `SQL003` | warning | 0 | 11 | 1 | 12 | `UPDATE` or `DELETE` without `WHERE`: the samples change every row of a one-row table or all rows, on purpose |
| `CAL002` | warning | 7 | 0 | 0 | 7 | a record passed to a program of another size: the generated records differ in size |
| `FLW002` | warning | 0 | 4 | 1 | 5 | `ALTER`, which is obsolete |
| `STY002` | info | 0 | 0 | 1 | 1 | an `EVALUATE` with no `WHEN OTHER` |

All other rules which are on by default found nothing. The CICS rules were not tried: the corpus
has no CICS program.

The false positives fixed:

- `SCP003` and `SCP004` took every program which is not nested for the main program. Now a program
  which another program calls, or which has a `LINKAGE SECTION` or parameters, is a subprogram and
  is left out; `SCP003` reports `EXIT PROGRAM` only in a program which has `STOP RUN`, and `SCP004`
  leaves out a program with `EXIT PROGRAM` too. `SCP003` found 6 programs before and none now;
  `SCP004` found 31 and now 19.
- `CAL001` did not know a national or DBCS literal as the name of a program (`CALL G"日本"`,
  `CALL N'SUB'`): both named no item. They name a program now; it found 2 and now none.
- `DAT001` and `DAT003` reported the fields of a Pro*COBOL descriptor which `DESCRIBE`,
  `OPEN ... USING DESCRIPTOR` and the like use, whose name is given without a colon (`INTO BNDDSC`),
  and the indicator of a `SET DESCRIPTOR ... REF` whose address the descriptor keeps: the SQL now
  uses the items of the descriptor, as it does any host variable, and a `REF` host variable is read
  or written by later statements.
- `SQL003` reported `DELETE FROM (SELECT ... WHERE ...)`, whose inline view has a `WHERE` and does
  not change every row. A `WHERE` in the inline view of the target now counts.

### CICS rules

`CIC001` to `CIC004` were run with their defaults on EXEC CICS programs: 409
parsed, and 69 were left out. They reported 482 findings, and none was a false positive.

| Corpus | Files | Parsed | CIC findings | `CIC001` | `CIC002` | `CIC003` | `CIC004` |
|---|---:|---:|---:|---:|---:|---:|---:|
| EXEC CICS programs in the repository: the samples of `apps/cobaltite-cli/tests/compile` (also those under `refused`) and `apps/cobaltite-cli/tests/graph`, fixed or free format as their tests read them | 20 | 20 | 68 | 0 | 67 | 0 | 1 |
| Generated EXEC CICS programs of `parse_speed write-cics DIR 140` (`tests/common/cics_corpus.rs`): 140 programs and the `CICSUB` program they link to, free format, `--dialect ibm` | 141 | 141 | 70 | 10 | 20 | 10 | 30 |
| EXEC CICS programs in string literals of `crates/cobaltite-interp/tests` and the other test suites: `CICS{...}` expanded, each procedure wrapped in the DATA and LINKAGE of its test, unique; free format, `--dialect ibm` | 317 | 248 | 344 | 0 | 343 | 1 | 0 |

The findings hold:

- `CIC001` (10): the generated programs of pattern 13 pass 4 bytes to `CICSUB`, which declares 100
  bytes of DFHCOMMAREA and uses 10.
- `CIC002` (430): commands without RESP, RESP2 or NOHANDLE in programs with no HANDLE CONDITION or
  IGNORE CONDITION. The samples and test programs are small and leave the handling out; the
  generated programs of pattern 10 have HANDLE AID only.
- `CIC003` (11): the generated programs of pattern 4 give RESP2 without RESP, and one test does
  the same.
- `CIC004` (31): the generated programs of patterns 5, 7 and 11 run a command before the handling,
  after it is cancelled, or on a path where it is not set; in `cics-handle-ibm.cbl`, program HNDB
  runs ASSIGN before its HANDLE CONDITION.

No change to the rules was needed.

## Steps

1. This design (en/zh/ja).
2. Done: the crate, `cobaltite lint` with text output, `--rule` and `--list-rules`, the suppression
   comments, and codes for the remarks of `check`.
3. Done: `[lint]` in `cobaltite.toml`, also in `[[override]]`, and `--project` for `check` and `lint`,
   which read each file with the settings of the project for it.
4. Done: the first rules, each with its tests.
5. Done: JSON output for `lint`, with the document of `check --json` and `"command": "lint"` (docs/using/json.md).
6. The later rules. Done: `lint.style.magic-number`, `lint.size.nesting`, `lint.size.paragraph`, `lint.sql.unchecked`, `lint.flow.go-to-out-of-range`, `lint.copy.replacing-clash`, `lint.sql.host-length`, `lint.cics.resp-unchecked`, `lint.cics.resp2-without-resp`, `lint.file.status-unchecked`, `lint.scope.missing-end-program`, `lint.names.duplicate-procedure`.
