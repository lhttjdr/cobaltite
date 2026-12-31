# Source formats and embedded languages

English · [简体中文](../../zh/dialects/compatibility/sources.md) · [日本語](../../ja/dialects/compatibility/sources.md)

Part of [Versions and what is supported](README.md). Related: [all docs](../../README.md)

| | State |
| --- | --- |
| Fixed, free, variable, TANDEM format | ✔ |
| A tab in a literal | GC ✔ spaces up to the next stop of `--tab-length` or `--tab-stops`, 8 columns by default (cobc 3.2, measured), [who is affected](../../using/other-results.md#a-tab-in-a-literal-of-gnucobol); MF ✔ by `SOURCETABSTOP` (HRCDRHCDIRCE); NetCOBOL ✔ the tab stays (J2UL-2305-03Z0, p. 583); RM/COBOL (User's Guide 12, p. 150), ACUCOBOL-GT (Reference Manual 8.1.3, pp. 2-10, 2-11) and Hitachi (3021-3-602-50, p. 741) ✘ the tab stays, where they have spaces: not yet; elsewhere ◐ the tab stays, as [no page was found](../../evidence/README.md#tabs-in-a-source). In a literal of `EXEC SQL` of Pro\*COBOL refused by default (`USQ052`) |
| Columns of fixed and variable format in an encoding of more than one byte a character | ◐ bytes of `--encoding`, UTF-8 included, for MF, IBM, GC and Pro\*COBOL, also in copybooks; the columns of Koopa elsewhere. UTF-8: IBM ◐, as Enterprise COBOL for z/OS reads only EBCDIC sources (SC27-8714-03, p. 353) and the direct evidence, a column as a byte position (SC28-3117-01, p. 648), is from COBOL for Linux on x86 1.2, which is not a version of the dialect; GC ✔ (cobc 3.2, measured), MF ◐, as its pages say it only of free format (256 bytes of UTF8, `qEqyn_rdUHZxTI1S~ofKyA`) and of a column in general (glossary); Pro\*COBOL from 11.1 refuses UTF-8 which is not ASCII. Tab stops count these bytes too (MF ◐: no page says it of tabs outright). Not executed: a character across the end of an area, one whose bytes are not known, and UTF-16 where the columns are bytes ([input.md](../../using/input/README.md#the-encoding-of-the-source)) |
| End of the program text of variable format | ◐ column 250, in bytes. GC ✔: text after it ignored (cobc 3.2, measured); MF ◐: text after it refused, as its pages give only the limit, "250 single-byte or 125 double-byte characters" (HRLHLHINTR01U999, `OBGYGeKWSP4ZyaeXvNcpBQ`); IBM: refused, as its extended source format (area B to column 252, SC28-3117-01, p. 45) is not supported, and so is `SRCFORMAT` in a `PROCESS` or `CBL` statement (SC28-3118-01, p. 284); other dialects refused. A character across column 250 is not executed ([input.md](../../using/input/README.md#the-encoding-of-the-source)) |
| Continuation of a literal with multibyte characters | IBM ✔ refused, also a DBCS literal (SC28-3117-01, p. 48; of DBCS characters, SC27-8713-03, p. 58); MF ✔ continues a mixed literal (HRLHLHDBCS01S015, "This restriction has been removed") and refuses an N or G literal (HRLHLHDBCS01S012, HRLHLHDBCS01S013); GC continues all ([input.md](../../using/input/README.md#the-encoding-of-the-source)) |
| Names which literals give, in an encoding of more than one byte a character | ◐ lowered as the characters of the literal in `--encoding`, as the program names: ENTRY (HRLHLHPDF902), EXTERNAL, METHOD-ID (HRLHLHOOXT07), the file of a class, MAP, a national CALL name, MAPNAME (HRCDRHCDIR8X; refused for a name beyond ASCII of more than 8 bytes, as no page tells whether it counts characters or bytes); the 127 bytes of an entry point name counted in that encoding (HRPGRHPROG03); bytes which are no character refused. `cobaltite run` reads the names of CALL, CANCEL, INVOKE, ASSIGN and environment variables at run time in it and refuses bytes of no character (BKFHFHNAMEU002); on UNIX file names and the names and values of environment variables go to the system as the bytes of the program, on Windows as characters. So are the names of EXEC CICS commands, such as `LINK PROGRAM`, `FILE`, `QUEUE` and `MAPSET` ([cics.md](../../execution/cics.md#values-and-characters)), and what CICS puts into the data: the texts of `cics` of the description and the names which `ASSIGN PROGRAM`, `RETRIEVE` and the EIB give, in the bytes of that encoding, a character without one code in it refused. So are these texts of the description ([input.md](../../using/input/README.md#texts-of-the-description)): the values for `ACCEPT` (HRLHLHPDF801), `parm`, `parameters`, what `calls` set by CALL (HRLHLHPDF902) and `LINK`, `environment` (HRLHLHPDF80D), `arguments`, the messages of `communication`, the request of `cics.web` which `WEB EXTRACT` gives (HRRHCAPISE0I), the texts of `ims` (segments and messages) and the `keys` typed for `ACCEPT` on the screen; Java puts `parm` and `parameters` in that encoding too, refusing the same characters with the same messages; the names of DL/I are compared as bytes of ASCII, and others name nothing ([dli.md](../../execution/dli.md#how-it-works)). Compiled programs do the same, and so do both with the names in the area of a CD (atcomm), refusing one which does not fit in 12 bytes of the encoding. So does Java, with the names which the class library takes in data and the variables which the program sets, but refuses on UNIX a part of a file name beyond ASCII which goes to the file system after the filename mapping where the JVM would give other bytes, and a name with a character of more than one code where it would need the bytes (see [Translating to Java](README.md#translating-to-java)). Java refuses every program with a CD, naming the CD, so it reads no name of one in any encoding (atcomm; `tests/communication.rs` of cobaltite-java). `--started-by` and `COBALTITE_STARTED_BY` count 12 characters, and the bytes of the encoding when the area is filled ([communication.md](../../execution/communication.md#running-a-program)). ◐, as Java only refuses the names in a CD and does not do them ([input.md](../../using/input/README.md#the-encoding-of-the-source)) |
| Characters with two codes of the encoding in literals (Shift_JIS ≒ X'8790'/X'81E0', 纊 X'ED40'/X'FA5C') | ✔ the interpreter, compiled programs and Java keep the code of the source in alphanumeric literals (VALUE, 88, MOVE, comparisons, DISPLAY, WRITE, `ALL`, 78 constants), through continuation, COPY and REPLACING; the two codes are two characters (GUID-8D8BB85B, HRLHLHDBCS0ZU902). The graph of `analyze` has `bytes` for such a statement ([graph-export.md](../../ai/graph-export/README.md#characters-with-two-codes)). Refused: text not read from a file, a code which is not known, national literals with such a character (HRLHLHCLANU014F003). ◐ only for the text of EXEC SQL: the interpreter and compiled programs send the code of the source to Oracle, while Java sends the character, which a database of another character set converts the code to as well, and refuses such a statement at a database of the set of NLS_LANG, tested at one in JA16SJIS by tests/oracle-sjis (static-8790, dynamic-8790; [input.md](../../using/input/sqlca.md#the-same-character-set-as-the-database)); `CALL "SQLGLS"` gives the code of the source in the interpreter, compiled programs and Java (Pro\*COBOL Programmer's Guide 10.2, 8-16), and so does ORASTXTC of the ORACA (19, 8.4.5.8); ORASFNMC has the name of the file in the bytes of the encoding of the source, and is not known when the name has such a character (19, 8.4.5.9) |
| Other formats, such as COBOLX of GnuCOBOL | ✘ |
| Conditional compilation: `>>IF`, `>>EVALUATE`, `$IF` | ✔ MF: constants of `CONSTANT` and level 78, directives in effect, `>>DEFINE` with calculations; a condition which cannot be worked out is refused ([guide](../../using/directives.md#conditions-of-if-and-if)); a boolean value alone needs `BINLIT"BOOLEAN"` from 11.0 on; one on `__unix` or `__windows` is refused where no platform is given and the result differs by it |
| `COPY` and `REPLACE` with a form which the pages forbid, text in area A of a continuation line, a line of free format over 256 bytes | MF ✔ refused, also by `check` ([guide](../../using/replace.md#forms-which-are-refused)) |
| The `$` of a line of `$SET`, `$IF`, `$ELSE`, `$END`, `$DISPLAY` | MF ✔ column 7 in fixed and variable format, column 1 in free format; elsewhere refused, also after a tab or in a copybook (HHBUCHCOMP08 of Visual COBOL 11.0; HRLHLHCOMP0J of Enterprise Developer 2.1; qEqyn_rdUHZxTI1S~ofKyA of Visual COBOL 12.0). GC ◐: ✔ also further right in fixed and variable format (cobc 3.2, measured); an indented line of free format is refused, outside blocks of `EXEC SQL`, though cobc 3.2 runs it as a directive: reading it needs directive parsing which knows those blocks. For MF and without a dialect such a line is refused too. See [input.md](../../using/input/README.md#directives-of-micro-focus) |
| `COPY` with `PREFIXING`, `SUFFIXING` and `JOINING` | ◐ by the manual of Micro Focus (HRLHLHCOMP02 of Visual COBOL 11.0), not compared with the compiler ²³ |
| Conditional precompilation of Pro\*COBOL: `EXEC ORACLE DEFINE`, `IFDEF`, `IFNDEF`, `ELSE`, `ENDIF` | ◐ each on a line of its own, as a directive ²⁴ |
| Lines with `$` in column 1 inside `EXEC SQL` ... `END-EXEC`, as `$IF` of PL/SQL, with Pro\*COBOL | ✔ part of the block, not directives of Micro Focus, as Pro\*COBOL takes the block before the compiler reads the program (Pro\*COBOL Programmer's Guide 10.2, p. 1-1). Outside the blocks, and with OpenESQL or no precompiler, they are directives as before; the pages of OpenESQL are silent on them inside a block (test `dollar_lines_in_blocks_of_pro_cobol`) |
| `EXEC SQL` | ◐ common statements; the rest is skipped ²⁵ |
| `EXEC CICS` | ✔ commands and their options; EIB fields |
| `EXEC DLI` | ✔ |
| `CALL 'CBLTDLI'` | ◐ for the flow of data a call like any other; executed with `--input`, see [dli.md](../../execution/dli.md) |
| `EXEC HTML` and others | ◐ the text is kept, and not looked into |

²³ `COPY` with `PREFIXING`, `SUFFIXING` and `JOINING`, by HRLHLHCOMP02 of Visual COBOL 11.0:

- `PREFIXING` and `SUFFIXING` put their words before and after the names after a level number but `FILLER`,
  after `REDEFINES` but in an entry of level 01, the names and qualifiers after `RENAMES`, and in `OCCURS` the
  index names and the names and qualifiers after `KEY IS`; other references to these names are not changed.
- The page also names address names ("アドレス名"; "address name" on the English page of Visual COBOL 7.0, Wayback Machine 2024-11-11). They are names that only the `ADDRESSED` clause of Hitachi defines (COBOL2002 言語 拡張仕様編, 3021-3-605-60, 15.2.1 and 15.3.1, pp. 308-309), which Micro Focus does not have, so a copybook of Micro Focus has none: one with `ADDRESS OF` is copied as any other (test `copy_prefixing`).
- The formats have no dialect icon there either, so they are taken where `PREFIXING`, `SUFFIXING`, `JOINING`
  and `DISJOINING` are reserved: from `MF"13"` with the products whose table has them (3.0 to 11.0,
  HRLHLHARES01U005), not with 2.3 or earlier, `NOMF` or `DIALECT"OSVS"`; elsewhere the copybook is left out,
  with a problem (tests `copy_prefixing`, `copy_joining_names` and `copy_formats_need_their_words` in
  `crates/cobaltite-parser/tests/micro_focus.rs`).
- `JOINING w AS PREFIX` without `DISJOINING` puts `w-` before the names after a level number and after
  `REDEFINES` but in an entry of level 01, and `AS SUFFIX` `-w` after them; for Fujitsu only for its
  descriptors of `XMDLIB` and `XFDLIB`, also in level 01 (NetCOBOL V11.1 Language Reference).
- With `DISJOINING` it replaces the parts of words up to or from a hyphen.
- Elsewhere the copybook is left out, with a problem.

²⁴ Conditional precompilation of Pro\*COBOL:

- Each directive is on a line of its own; one over more lines refuses the program, as does any of them where
  the precompiler is not that of Oracle (`--sql oracle`).
- A symbol is defined by `EXEC ORACLE DEFINE` or by `-D`, as by `DEFINE=` of the precompiler.
- Pro\*COBOL defines some symbols itself where it is installed, of which its manual names CMS, MVS, UNIX and
  VMS: unless defined, these refuse the program.
- Any other symbol counts as not defined, and a remark names those which did (G 2-18).

²⁵ `EXEC SQL`:

- Comments `/* ... */`, also the hints of Oracle, are comments, as in its SQL Language Reference: not in the
  text of a statement; so is `--` up to the end of the line, also a hint `--+`, as 2.2.6 "Comments" of the
  Pro\*COBOL guide (12.2, 23) has it, but after `END-EXEC`, where it is COBOL.
- `--` right after a word starts a comment too, `:N--(note)` and `COL--note`. Inside the name of a host variable with its
  colon, `:A--B`, it is a part of the name. So it is in a name of COBOL without a colon: the item of `VAR`, a
  descriptor, the `INTO` of `FETCH`, a paragraph in `WHENEVER`. In the `INTO` of `SELECT`, `INTO A--B` is refused, as
  the database would take the rest for a comment. Tests `two_hyphens_inside_a_name_without_a_colon_4_34`, `oracle_method_4`, `two_hyphens_after_a_word_start_a_comment_2_2_6` and
  `two_hyphens_inside_the_name_of_a_host_variable_2_2_6` (run and Java).
- `DELETE` takes a name for its table (`DELETE FROM T A WHERE A.C = :X`), the alias of E.18 "DELETE
  (Executable Embedded SQL)" of that guide.
- With `sql = "oracle"` (`--sql oracle`), a name without a colon in the `INTO` of `SELECT` and `FETCH` is a
  host variable if it is an item, also an item qualified by its group as `GROUP.ITEM` (4.3.2.1 "Group Items
  as Host Variables" of the guide), as Pro\*COBOL takes it: its FIPS flagger lists this as an extension of
  Oracle, in all its manuals from Precompilers 1.8 to 26ai (FIPS option). From 11.1 on, its unified parser
  (`COMMON_PARSER=YES`) does not take it, and with that option (`--precompiler-option COMMON_PARSER=YES`,
  see input.md) it is refused; the default is `NO`. Not for other precompilers.
- The Oracle SQL of the Pro\*COBOL samples is understood as well: `ROLLBACK [WORK] FORCE 'text'` (G 12.2, E.52
  "ROLLBACK", E-60 and E-61, 3.13, 3-19); `ALTER SESSION SET` with the parameters of the session (SQL
  Language Reference 23ai, page 106 of chapter 11); the literals of dates, timestamps and intervals
  (pages 66 to 71 of chapter 2), `TRUE` and `FALSE` and a BOOLEAN value alone as a condition (pages 34
  to 37 of chapter 2); the `MODEL` clause (pages 41, 51 and 52 of chapter 19), without the FOR loops of
  a cell assignment and the ORDER BY of a rule; `WITH READ ONLY` and `WITH CHECK OPTION` of a subquery
  (page 205 of chapter 15); `CREATE SEQUENCE` with its options (page 3 of chapter 15); and
  `ORGANIZATION HEAP` or `INDEX` of a table (page 53 of chapter 15). Tests
  `rollback_force_of_pro_cobol`, `alter_session_set_of_oracle`, `datetime_and_boolean_literals_of_oracle`,
  `sequences_and_organization_of_oracle` and `subquery_restriction_and_model_of_oracle` in
  crates/cobaltite-parser/tests/issues.rs.
- The copybook of `EXEC SQL INCLUDE` is looked for in the order of the INCLUDE option in the manual of
  Pro\*COBOL: in the current folder of the precompiler, then in the folders of INCLUDE= in their order
  (19c, 14.7.24, GUID-FEDE115B; 2.3.3.2, GUID-29FE45D4), then in the folders of copybooks in their order (a rule
  of Cobaltite, not of Pro\*COBOL),
  and last in the built-in copybooks, for its folder of standard files; in them `.cob` first, its default extension of source files, "usually COB" (2.3.3.1 "Filename
  Extensions" of its guide, 12.2 and 23), then any extension.

How long parsing takes, in µs a line, as `parse_speed time` and `parse_speed time sql`
measure it on the machine of the tests: made-up COBOL of 1,000 to 30,000 lines takes 37
to 44, as before. Embedded SQL takes longer, and longer the deeper subqueries are nested,
as each level of parentheses in `SQL.kg` has a `%upto` and a `%balancing` of its own:

| Subqueries nested | 1 | 2 | 3 | 4 | 5 | 6 | 2,000 lines of SQL |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Before | 176 | 318 | 481 | 663 | 873 | 1,106 | 581 |
| Now | 117 | 197 | 285 | 389 | 514 | 658 | 345 |

Why it was slow: every limiter is tried at every token, and every balancer at every token looks for what
opens or closes a pair; each try reads on, and so has the others try theirs.

What changed: now a try first looks at the token which comes next, once for each place, and a parser which can
not start with it is not tried. This is done only where trying would not tell the
balancers about the tokens it reads:

- In the tries of the balancers themselves.
- Where there is no balancer.

Elsewhere the balancers remember what they found while a limiter
was tried, and not trying changes the trees (`embedded_select_with_a_subquery`):

- A balancer notes a pair at the token before its parenthesis, and tries what closes it with
  the limits which apply.
- In `WHERE X NOT IN ( SELECT Y FROM T2 ) ORDER BY A` the
  `%notnested ')'` of the subquery stops the stream at its `)`, so the balancers of the
  `WHERE` around it do not find that `)` closes their pair when the parser reads `T2`.
- They find it only while the `whereBoundary` of the `WHERE` is tried at `T2`, as limits
  do not apply then, and keep it for when the parser reads `T2` again.
- Koopa does the same: keeping such matches is its fix for this program (37fc33c, which brought the test), but
  nothing there tells why the balancers can not find the `)` again by themselves.

The trees did not change: the tests, the golden files in full, and `parse_speed digest` of
the made-up SQL (`parse_speed write-sql`) and of the programs of the tests give the same
as before.

Remembering what came of rules where balancers listen, by all that the balancers
remember and the limiters in their order, and putting back what they were left with,
gave the same trees, but took longer: only 22% of the matches at six levels were found
again, as in the others what the balancers remember or the order of the limiters is not
the same (939 µs a line at six levels, 495 for 2,000 lines of SQL). So it is not done.

A statement of `EXEC SQL`, `EXEC CICS`, `EXEC DLI` or another `EXEC` without its
`END-EXEC` is now parsed in linear time.

- Before: such a statement, as when the `END-EXEC` is past column 72 in fixed format, was read up to the
  end of the source at each such statement, so the time grew with the square of their
  number: 500, 1,000 and 2,000 paragraphs each with an `UPDATE` without `END-EXEC` took
  10.6, 35.9 and 138.9 s (`parse_speed time unterminated`).
- Now: an `EXEC` statement first looks ahead for its `END-EXEC`, which it needs anyway, and the parser
  remembers where a look for a keyword or a literal, with no limits and without asking the balancers, did
  not find it before the end of the source, as long as nothing in the source was changed
  since: they take 0.21, 0.45 and 0.88 s.
- The test `statements_without_end_exec_take_linear_time` in
  `crates/cobaltite-parser/tests/speed.rs` counts what the parser reads, so it does not
  depend on how busy the machine is; it fails without this (it took 4.7 s for 100
  paragraphs, 79.4 s for 400).

The trees, tokens and messages did not change
(the tests, the golden files in full, and `parse_speed dump` of such programs before
and after), with two exceptions, both from the SQL rules no longer being tried on a
statement which cannot end:

- Where the program is understood, the rules of the furthest
  match (`final_rule_stack`) are those around the statement, not the SQL rules of the
  first `EXEC` without `END-EXEC`, which read up to the end of the source, and the place
  (`final_position`) is the last token which the program matched, not what those rules
  read after it, such as the end of the last line.
- Where such a statement leaves a program
  not understood, the error "Incomplete parse" is for the same reason at the last word the
  rules around the statement took, as `RUN` of a last `STOP RUN.`, with these rules, not
  at the period after it with the SQL rules (test `place_of_a_statement_without_end_exec`).

A scan of a whole repository with `check` (also `layout`, `flow` and `uses`) looks at the files on as many
threads as there are CPUs, or as `--jobs` says. What it shows is the same with any number, in the order of the
files.

Measured on the machine of the tests (128 CPUs), with a made-up repository of 1,000 Pro\*COBOL
programs for Micro Focus of 3,000 lines each (`parse_speed write-corpus DIR 1000 3000`):

- 104 shared copybooks (100 of records, 4 of paragraphs), copied with `REPLACING`;
- 3,004,090 lines and 103 MB in all;
- `check --dialect MF --sql oracle --preprocess -I copy`.

| | Time | CPU | Peak memory |
| --- | --- | --- | --- |
| Before, one file after the other | 9 min 21 s | 99% | 225 MB |
| `--jobs 8` | 58 s | 785% | 513 MB |
| `--jobs 32` | 16 s | 2,939% | 1.3 GB |
| `--jobs 128` (the default there) | 7.6 s | 9,475% | 4.1 GB |

The memory was measured again with the same corpus, after the memory steps in
[performance.md](../../execution/performance.md#memory-of-a-scan-of-a-whole-repository-2026-12-21): `--jobs 32` 924 MB, `--jobs 128` 2.9 GB (14.4 s and 8.1 s, the
machine busy with other tests); the output was the same. One file of 3,000 lines: 30.4 MB peak with
`scan_mem`, was 39.0 MB.

- A file takes 0.48 s on one thread, about 160 µs a line. Of that, 0.39 s is parsing with preprocessing
  and COPY (reading the file takes less than 1 ms), 0.074 s the semantic model, and the checks with the units
  of the calls 0.0004 s (100 files, `check --jobs 1`). Of the 0.39 s of parsing, 0.054 s is reading the
  tokens from the source (preprocessing, COPY and REPLACING, the tokens), and 0.33 s matching the grammar
  and building the trees.
- The semantic model is one pass of 0.074 s for Micro Focus: the rules which are only assumed or open are
  those of what programs do at run time, and none of them changes the analysis (`run.pointers` matters to
  the analysis only where it is that of GnuCOBOL). The second pass of the same analysis without those rules,
  which marks what depends on them, is done only where some of them can change it, as with the rules which
  the COBOL 85 standard leaves open, and takes another 0.074 s. In a pass: the model 0.020 s, resolving
  references 0.017 s, the uses of data items 0.015 s, the flow 0.008 s, the types 0.004 s, and each of the
  other steps under 0.003 s.
- The grammars are built once and shared by all threads. Each parse makes its own
  `Rc` of the names and marks it copies into its trees, so that the threads do not share their counts:
  with `Arc` there, 32 threads took 52 s instead of 16 s.
- With 128 threads the CPU time is 615 s against 460 s with 32: the 128 CPUs are 64 cores with two threads each.
- Each thread holds the trees of the file it parses, about 20 MB for 3,000 lines ([performance.md](../../execution/performance.md#memory-of-a-scan-of-a-whole-repository-2026-12-21)), so the peak memory grows with the number of threads.
- `analyze` (the graph export, docs/ai/graph-export/README.md) on 100 of these programs, 3,000 lines each:

  | | Time | CPU | Peak memory | Written |
  | --- | --- | --- | --- | --- |
  | Full, `--jobs 32` | 29 s | 490% | 12.7 GB | 4.9 GB |
  | Full, `--jobs 128` | 27 s | 1,532% | 16.8 GB | 4.9 GB |
  | `--base`, one program changed, `--jobs 32` | 24 s | 577% | 7.3 GB | 68 MB |
  | `--base`, one program changed, `--jobs 128` | 24 s | 1,685% | 11.5 GB | 68 MB |

  The output is mostly `graph.ndjson` (2.5 GB) and the units (2.5 GB, 25 MB a program). Little CPU is used:
  most of the time is writing the files (system time 299 s with 128 threads) and the memory. The incremental
  run reads all units again, not only the changed one.

- The test `check_of_a_repository_is_the_same_with_any_number_of_threads` (apps/cobaltite-cli/tests/scan.rs)
  checks a small such repository with 1, 4 and 32 threads against `tests/scan/check.txt`.

In fixed format, columns 73 to 80 are the identification area, not program text. Where
an `END-EXEC` goes on past column 72, or is all past it, its statement has no end; the
source may be meant for a compiler which reads longer lines. It is only a remark: the source is read as before.

- The remark comes once
  for the source, with the first such line, how many there are and how many lines have
  text past column 72.
- It names the ways to tell Cobaltite: `--format VARIABLE`,
  `format = "variable"` in `[source]` of a `cobaltite.toml`, or `SOURCEFORMAT"VARIABLE"`
  as a directive of Micro Focus, in `$SET` at the start of the source or from outside it
  (`--directives`, `directives` in `[source]` of a `cobaltite.toml`, `cobol.dir`), see
  "Options in the source" below (tests `remark_on_end_exec_cut_at_column_72` and
  `end_exec_past_column_72_and_the_format_of_a_project`).
- Other words are not looked at, as in many
  programs a word ends in column 72 and the sequence number begins at once
  (`TIME-RECEIVEDCM1034.2` in CM103M of the COBOL 85 test suite).

## Where copybooks are looked for

A copybook whose name has no folder is looked for in one folder first, then in the copybook
paths (`-I`, or `paths` of the project), then in the folders of COBCPY where the dialect reads it
([below](#cobcpy-and-copypath)), then among the built-in copybooks. Which folder comes
first depends on the dialect:

| | First folder |
| --- | --- |
| IBM, the default | The current folder of the compiler, not that of the program: in a project (`cobaltite.toml`) the folder of the project, as for `cobol.dir`, otherwise the folder Cobaltite runs in ("Copy member search order" of Enterprise COBOL 6.1 and 6.2, rlcdscopc; Programming Guide of 4.2, SC23-8529-01, pp. 283, 288 and 364: "1. In the current directory 2. In the paths you specify with the -I cob2 option 3. In the paths you specify in the SYSLIB environment variable") |
| Micro Focus | The folder of the main source program, also for a copybook which a copybook copies (HHBUCHCOMP0D; 6.6.1 "Search order" of the Compiler chapter of Server Express 4.0 SP2). Where the program is named without a folder (`cobaltite run MAIN.cbl`), that folder is the current one. With `COPYSEARCH"RM-EXPANDED"` the current folder, then the copybook paths. With `COPYSEARCH"RM"`, which `DIALECT"RM"` sets, only the current folder; a copybook which only a copybook path has is refused there, as the page does not tell whether `"RM"` looks in them (GUID-FBE3DF53). In 2.1 to 3.0 the copybook paths come before that folder ([below](#cobcpy-and-copypath)) |
| GnuCOBOL | The current folder of the compiler, then `-I`, not the folder of the program, as cobc 3.2 does (see "GnuCOBOL: the first folder" below) |
| The others | The folder of the program, as before |
| `EXEC SQL INCLUDE` of Pro\*COBOL | The current folder: Pro\*COBOL "searches first in the current directory, then in the directory specified by INCLUDE" (the INCLUDE option of its guide, 8.0.5 to 26), then in the folders of INCLUDE= in their order, before the folders of copybooks ([INCLUDE](../../using/input/procobol-options.md#procobol-include-option)). `COPY` is that of the compiler. `EXEC SQL INCLUDE` of OpenESQL looks as `COPY` does |

**With IBM, the default dialect, and with GnuCOBOL, a copybook next to the program is found only
when Cobaltite runs from that folder, or when the folder is one of the copybook paths.**

- Where a copybook is missing, or a built-in one is taken, but a file of its name is next to the
  program, the message names the folders which were looked in and tells why that file is not
  taken.
- It also tells how to get it: run Cobaltite from that folder, add the folder to the copybook
  paths (`-I`), or choose a dialect which looks in the folder of the program (`--dialect`).

**GnuCOBOL: the first folder.** Cobaltite follows what cobc 3.2 does, which differs from its
guides; for GnuCOBOL that is the baseline, as for executing programs.

- cobc 3.2.0, on Linux and on Windows: run as `cobc -E -I lib main/T.cbl` from the
  folder above `main`, it did not find a copybook next to `T.cbl`, but found one in the current
  folder.
- The guides say "the folder in which the program being compiled resides": 7.1.8 of the
  OpenCOBOL 1.1 Programmers Guide; 10.1.4 "Locating Copybooks" of the GnuCOBOL Programmer's
  Guide, 3.1.

### COBCPY and COPYPATH

**Micro Focus and GnuCOBOL look in the folders of COBCPY after the copybook paths; Cobaltite takes COBCPY only as it is given (`--cobcpy`, or `cobcpy` in `[copybooks]` of a `cobaltite.toml`), never from its own environment.** For Micro Focus on UNIX a line `set COBCPY=…` in `cobopt` or `COBOPT` comes before these, with a warning where the folders differ (10.2.2.1.2 of cycobc, Server Express 4.0 SP2; [options.md](options.md)). The other dialects do not look in it, as their compilers do not read it.

- `--cobcpy <folders>` takes the value as COBCPY has it, parted as `PATH` is on the computer Cobaltite runs on (`:` on UNIX, `;` on Windows), and can be given more than once; the folders keep their order. A relative folder, and an empty one, are of the current folder of the compiler.
- `cobcpy = ["copy", ""]` in `[copybooks]`: relative to the folder of the project; `""` is that folder, the current one of the compiler there. A folder which is not there is looked in all the same, as the compiler would.
- An empty folder in COBCPY is the current one: "COBCPY=/home/group/sharedcopy::mydir/mycpy" looks in the current folder second (cyaenv of Server Express 4.0 SP2).

**Micro Focus: the order of the folders depends on the version.** Each edition of "Copybook search order" (HHBUCHCOMP0D) lists the folders:

| Version | Order |
| --- | --- |
| 4.0 to 11.0 (and `MF`, the latest) | the folder of the library or of the main source program, the copybook paths, the folders of COBCPY in their order (指定順) (HHBUCHCOMP0D of Visual COBOL and Enterprise Developer 4.0 to 11.0) |
| 2.1 to 3.0 | the copybook paths first, then the folder of the library or of the main source program, then COBCPY (HHBUCHCOMP0D of Enterprise Developer 2.1, 2.2, 2.2 Update 1 and 2, 2.3, 2.3 Update 1 and 2, and 3.0; Visual COBOL 2.3 Update 2 and 3.0) |
| before 2.1 | the folder of the library, or of the main source program, then COBCPY (6.6.1 "Search order" of the Compiler chapter of Server Express 4.0 SP2). No page there tells where copybook paths come against COBCPY: a copybook which the two orders find in other files is refused, naming both |

- The copybook paths are those of `-I` and `paths` of the project, which stand for the copybook paths of the project of the IDE.
- The library of `COPY X OF LIB` is no folder under those of COBCPY: `COPY f1 IN dir1` with COBCPY `/dir2` looks for `dir1/f1`, then `/dir2/f1` (table 6-1 of the same chapter).
- A later `DIALECT"MF"` leaves `COPYSEARCH` as it is, that of `DIALECT"RM"` too, as its list does not have it (HRCDRHCDIRB7, HRCDRHCDIR0X; [evidence](../../evidence/micro-focus.md#mf-dialect-mf-leaves)).
- With `COPYSEARCH"RM"` COBCPY is not looked in: it looks only in the current folder, and `"RM-EXPANDED"` is "the same as RM" but adds COBCPY (GUID-FBE3DF53). With `"RM-EXPANDED"` the current folder comes first; where the copybook paths come against COBCPY that page does not tell, so a copybook which the two orders find in other files is refused.
- `EXEC SQL INCLUDE` of OpenESQL looks as `COPY` does, COBCPY too (HRDBRHESQL0J). That of Pro\*COBOL does not look in COBCPY.

**Micro Focus: a copybook whose name has a folder (`COPY "sub/book.cpy"`) is looked for only in that folder, from Object COBOL 4.1 on**, not in the copybook paths or COBCPY. Before it, with `MF:COBOL-3.2` and the levels 1 to 9, these come after that folder.

- 2.1 to 11.0, and `MF` without a version: every edition of "Copybook search order" (HHBUCHCOMP0D).
- Object COBOL 4.1 and Server Express 1.0 to 5.0: the compiler "only looks for the file in the directory specified in the COPY filename", and COBCPY has no effect ("Search Sequence" and "COBCPY Environment Variable" of the chapter Compiler, cycomp). Net Express, whose pages here do not tell it, follows its neighbours, which agree.
- COBOL for UNIX (HP MPE/iX 5.0), for the versions before: the folders of COBCPY are searched too if the file is not in "a path-name incorporated in the file-name" (system-reference-1-45). The copybook paths count as for a name without a folder: where they and COBCPY have different files, the `COPY` is refused.
- With an extension it is that file; without one those of `COPYEXT` are tried. The period of a folder (`"../copy/book"`) is no extension.
- The folder is relative to the current one of the compiler, or to that of the main source program, which stands for the library where a `COPY` has none (6.6 of the same chapter). Where the two have different files the `COPY` is refused, naming both. With `COPYSEARCH"RM"` and `"RM-EXPANDED"` only the current one counts. With a library the folder is under it.
- Where from Object COBOL 4.1 on only a copybook path or COBCPY has it, it is not taken, and the message names it.
- On Windows `/` and `\` part the folders, on UNIX only `/`.
- Tests `micro_focus_copybook_names_with_folders_hhbuchcomp0d` and `micro_focus_names_with_folders_and_cobcpy_hhbuchcomp0d`; [search record](../../evidence/micro-focus.md#mf-copy-names-with-folders).

**COPYPATH lists the folders in place of COBCPY, from 2.3 Update 2 on** (HRCDRHCDIRCQ of each version): with it the compiler does not look in COBCPY.

- Semicolons part its folders in every version and on every platform (HRCDRHCDIRCQ; mqm1743705986778_1 of 9.0). A folder with spaces is in quotes, `COPYPATH"cpy;'/u/my copy'"`. A relative one is of the current folder of the compiler.
- Colons part them too on UNIX, by `platform` of the rules, from 10.0 on and without a version (avm1743378378012_1 of 10.0, mtq1742953117195_1 of 11.0 and 12.0).
  - Elsewhere, and where the rules do not tell the platform, a colon in the list is refused. Write `;`, and put a folder whose name has a colon in quotes.
  - A drive stays whole: `C:\copy` and `C:/copy` on every platform, `C:copy` on Windows alone. On UNIX write a folder of one letter before `:/` as `./c:/u`.
- It is given outside the source only (`--directives`, `directives` in `[source]`, `cobol.dir`, `directives.mf`): its page says "$SET: なし", so `$SET COPYPATH` is refused.
- Up to 2.3 Update 1 its page says it is for .NET programs in Visual Studio and "無効" (of no effect) for UNIX and unmanaged Windows code: there it changes nothing, COBCPY counts, and neither an environment variable nor an empty folder in its list is refused.
- `COPYPATH($COBCPY)`, the default as every edition writes it, is taken as the folders of COBCPY, the same as no COPYPATH.
- Refused from 2.3 Update 2 on, with its page named: a folder with any other environment variable, as the page says that an environment variable cannot be its parameter; an empty folder in the list, which the page does not explain; and `COPYPATH` without a list, which its syntax does not allow.
- NOCOPYPATH: the page does not tell whether the compiler then looks in COBCPY again or in no folder. A copybook which the two readings find in other files is refused.

**COPYDIR gives folders which are looked in before those of COPYPATH, from 11.0 on, and without a version** (nge1742953117033): each `COPYDIR"folder"` adds one to the list, in the order given, and NOCOPYDIR empties it.

- The folders of COPYPATH, or of COBCPY without it, are still looked in, after the list ("in addition to those specified by the COPYPATH directive, with the list of COPYDIR directories being searched first"; mtq1742953117195).
- `$SET COPYDIR"folder"` may stand anywhere in the source and counts for the `COPY` statements after it ("$SET: Any"). It can be given outside the source too, as the other directives.
- A relative folder is of the current folder of the compiler, as for COPYPATH. A folder with spaces is in the quotes of the directive, `COPYDIR"/u/my copy"`. One which is not there is passed over.
- A name with a folder is not looked for in them, as in no other folder of a list (HHBUCHCOMP0D).
- OpenESQL's `EXEC SQL INCLUDE` looks in them as `COPY` does (HRDBRHESQL0J); that of Pro\*COBOL does not.

No page places COPYDIR against the other folders ([search record](../../evidence/micro-focus.md#mf-copydir)). A `COPY` for which the answer matters is refused, and the message names both files:

| Not told | Taken | Refused |
| --- | --- | --- |
| Whether the list comes before the folder of the program and the copybook paths, or only before COPYPATH and COBCPY | The copybook is in one of them alone, or both are the same file | They have different files |
| Whether the library of `COPY X OF LIB` is a folder under those of COPYDIR | No folder of COPYDIR has `X` or `LIB/X`, or it is the same file either way | One has it, and it would not be the same file either way |
| Whether `COPYSEARCH"RM"`, which looks in the current folder, looks in them | No folder of COPYDIR has it, or the same file | One has it, and the current folder none or another file |

Refused where the directive stands: a `$` in the folder, as its page does not tell whether an environment variable can be there; more than one folder (`COPYDIR"a;b"`), as it "Specifies a single directory"; none (`COPYDIR""`); and COPYDIR and NOCOPYDIR before 11.0, which do not have them.

**GnuCOBOL: the current folder, `-I` in its order, then COBCPY in its order**, each folder with all its extensions before the next. With a library, it is a folder under those of COBCPY too.

- cobc 3.2.0, on Windows (COBCPY parted by `;`) and on Linux (by `:`): `COBCPY=cpy cobc -E -I inc main/T.cbl` took `inc/X.cpy` over `cpy/X.cpy`; `COBCPY=cpy2;cpy` took `cpy2/X.cpy`; `COPY X OF L` with `COBCPY=cpy` took `cpy/L/X.cpy`.

**Extensions.** For a name without one, each dialect tries these, in this order:

- GnuCOBOL: the name as it is, then the extensions which `[copybooks] extensions` of the project
  sets (those of `-ext`), then `.CPY`, `.CBL`, `.COB`, `.cpy`, `.cbl`, `.cob`; all of them in one
  folder before the next, and no other extension.
- IBM: for a word, `.cpy`, `.CPY`, `.cbl`, `.CBL`, `.cob`, `.COB`, then the name as it is, all of
  them in one folder before the next, and no other extension; a literal is the name of the file,
  with no extension tried (see "IBM: the names of copybooks" below).
- Micro Focus: those of `COPYEXT` (HRCDRHCDIR27), by default `cbl,CPY` on Windows and `,cbl,cpy`
  on UNIX.
- The others: the name as written, then any extension of copybooks.

A project which does not set `extensions` has `cpy` and `copy` as those of copybooks, but not as
`-ext`: GnuCOBOL does not take `X.copy`.

The GnuCOBOL order is that of cobc 3.2, where it differs from the guides:

- cobc 3.2.0, on Linux and on Windows: run as `cobc -E [-ext inc] -I ../lib T.cbl`
  in the folder of `T.cbl`, with copybooks there and in `../lib`.
- The guides give the same extensions in the same order, but the name as it is last: 7.1.8
  "Locating Copybooks at Compilation Time" of the OpenCOBOL 1.1 Programmers Guide; 10.1.4
  "Locating Copybooks" of the GnuCOBOL Programmer's Guide, 3.1.
- Of `-ext` they say only "Add default file extension" (2.1.8 of the GnuCOBOL 3.2 manual).
- On Linux, cobc 3.2.0 also tries `.CPY` before `.cpy`, as the guides do.

**Case of names.** GnuCOBOL, Micro Focus and IBM compare the name of a copybook with those of files by
the platform of the rules (`platform`, see [semantic-rules.md](../../execution/semantic-rules.md)), not by the
computer Cobaltite runs on.

- `platform = "unix"`: the whole name in its case, the extension and the library of
  `COPY x OF lib` too. With GnuCOBOL `COPY x` does not find `X.cpy`; with Micro Focus `COPY X` does not find `X.CPY` unless `COPYEXT` lists it.
- Micro Focus and IBM convert a word to upper case before they compare it, a literal not (see "FOLD-COPY-NAME" and
  "IBM: the names of copybooks" below).
- `platform = "windows"`: without case, as the file system matches there, the library too.
- No platform: both have to give the same file, else the `COPY` is an error which names both. So
  `COPY x OF "sub"` is an error where the folder is `SUB`, on Windows too: set the platform.
- The folders in the name of a copybook (`COPY "sub/x"`), and the path which a variable of IBM gives, count as the library does.
- The other dialects compare names without case.

IBM in the z/OS UNIX shell says so itself: "Because UNIX is case sensitive, if your file-name is
lowercase or mixed case, you must specify it as a literal" (p. 440 of the Programming Guide of
Enterprise COBOL 6.4).

Evidence for GnuCOBOL:

- cobc 3.2.0 on Linux, `cobc -E T.cbl` with `X.cpy`, `y.cpy`, `Z.CPY` and `z.cpy` in
  its folder: `COPY x` and `COPY Y` were not found, `COPY z` took `z.cpy`.

Evidence for Micro Focus:

- COPYEXT tells to set "both upper and lower case extensions" for programs from the mainframe,
  "(UNIX only)" (HRCDRHCDIR27 of Visual COBOL 11.0), so names on UNIX match in their case.
- Its default on UNIX is `,cbl,cpy`, the lower case extensions (HRCDRHCDIR27; cyadir of Server
  Express 4.0 SP2).
- The library: FOLD-COPY-NAME converts the names of libraries too (HRCDRHCDIR3G of Visual COBOL 11.0). Without it a
  literal has to agree with the folder where the file system has case.

**FOLD-COPY-NAME.** With Micro Focus, `FOLD-COPY-NAME"UPPER"` or `"LOWER"` converts the names of
copybooks, and of their libraries, to that case before it looks for them, whether they are written
as words or as literals; the default is `NOFOLD-COPY-NAME` (HRCDRHCDIR3G of Visual COBOL 11.0;
cyadir of Server Express 4.0 SP2).

**With `NOFOLD-COPY-NAME` a name without quotation marks is converted to upper case, and a literal is taken as written.** So on UNIX `COPY book` and `COPY x OF lib` look for `BOOK` and for `X` in the folder `LIB`; for a file in lower case write `COPY "book"` or set `FOLDCOPYNAME"LOWER"`. The message for a missing copybook says so.

- "If NOFOLDCOPYNAME is set, text-names and unquoted external-file-name-literals are converted to upper case": the COPY statement of Visual COBOL 11.0 and 12.0, in English.
- "Always" in the editions before, from COBOL for UNIX (HP MPE/iX 5.0) to Visual COBOL 7.0, and in the Japanese ones of 2.1 to 11.0 (HRLHLHCOMP02).
- The page of FOLD-COPY-NAME says it too from Visual COBOL 9.0 on: with NOFOLDCOPYNAME "text-names and unquoted literal copy names are converted to upper case, and quoted literal copy names are left unchanged" (9.0 blf1743706002736, 10.0 zbf1743378393214, 11.0 and 12.0 kig1742953131879).
- The names of libraries which are not in quotation marks are "always converted to upper case", in every edition.
- Test `micro_focus_words_of_copy_in_upper_case_hrlhlhcomp02`; [search record](../../evidence/micro-focus.md#mf-copy-words-upper-case).

- `FOLDCOPYNAME` without the hyphens is accepted too.
- It needs its value: `FOLDCOPYNAME` alone, or with another one, is refused, as is `FOLDCALLNAME` (the syntax of HRCDRHCDIR3G and HRCDRHCDIR3F). Tests `foldcopyname_from_every_place_hrcdrhcdir3g` and `each_directive_of_the_list`.
- The `DIALECT` sets of the mainframe dialects set `FOLDCOPYNAME"UPPER"`; `DIALECT"MF"` sets
  `NOFOLDCOPYNAME` (HRCDRHCDIRB0 and on; HRCDRHCDIRB7).
- The lists of `DIALECT"ACU"` (GUID-04C1CFF2) and `DIALECT"RM"` (GUID-FFB75D4D) name neither, so an
  earlier `FOLDCOPYNAME` stays. Test `micro_focus_fold_copy_name`.

**IBM: the names of copybooks.** IBM looks for a copybook as in the z/OS UNIX shell: a word in upper
case, a literal as written.

- "User-defined words are folded to uppercase. Literals are not folded."
- A literal "is used directly: as a file-name, a relative path name, or an absolute path name",
  so `COPY "MyInc"` finds only the file `MyInc`.
- A word for which "an environment variable of that name is defined" names the file by its
  value, with no extension; with a library the two are put together, as `MYLIB/value`.
- Otherwise a word is "searched for under the following names, in this order": `.cpy`, `.CPY`,
  `.cbl`, `.CBL`, `.cob`, `.COB`, then the name itself. The extensions of copybooks of the project
  do not count: `COPY X` does not take `X.copy` or `X.inc`.
- Sources: the COPY statement under "Compiling in the z/OS UNIX shell", p. 440, and "text-name",
  p. 283, of the Programming Guide of Enterprise COBOL 6.4; "Copy member search order" of its
  Language Reference, which tries these names "in a z/OS UNIX directory", so in one folder before
  the next.

**Libraries.** With IBM, the library of `COPY X OF LIB` (or `IN LIB`) names folders as in the
z/OS UNIX shell, and only these are looked in. If it names none, the `COPY` is an error.

- A word is an environment variable, its name in upper case. Its value is the folder of the
  library, or several, separated as in `PATH` (`:`; `;` on Windows).
- A literal, `COPY X OF "lib"`, is the folder itself, relative to the current folder.
- The copybook paths are not looked in: they are for "COPY statements in which you have not
  coded an explicit library-name".
- An unset variable is an error: "If the environment variable is not set, an error occurs".
- Source: the COPY statement under "Compiling in the z/OS UNIX shell", p. 440, and
  "library-name", p. 283, of the Programming Guide of Enterprise COBOL 6.4.

For the other dialects the library is a folder of its name under each folder which is looked in.
