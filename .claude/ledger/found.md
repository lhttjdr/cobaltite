# Findings that are not tasks

One line each: class (A now, B next batch, C later; README "Convergence"), date, place, what is wrong, page, found by. Rules: README, "Convergence". A line goes when it is corrected (with the commit in the message) or becomes a task.

| Class | Date | Place | What | Page | Found by | Met | Why it may wait |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A (root: length of a group with OCCURS DEPENDING ON) | 2026-12-29 | crates/cobaltite-interp/src/dli.rs:118, crates/cobaltite-native/src/dli.rs:152 (`area_size`) | EXEC DLI LOG FROM a group with OCCURS DEPENDING ON, without LENGTH, writes the maximum of the group, not today's length (by reading; plan in T1114) | SC33-0512-1 (CICS/MVS 2.1.2) p. 26: the default is the LENGTH special register | T1114 | 1 | now |
| C | 2026-12-29 | `tokenize_line`, program_area.rs | `D ` in column 1 of free format is a debugging line for every dialect; cobc takes it as text with `-std=default` and `ibm` | measured with cobc 3.2 | T1101 | 1 | told or another dialect; nobody works at the place now |
| C | 2026-12-29 | run, GnuCOBOL | PERFORM of a whole declarative section which is needed again inside it is refused; cobc goes on | measured with cobc 3.2 | T1101 | 1 | told or another dialect; nobody works at the place now |
| C | 2026-12-29 | rules GC+MVS | also stands for `-std=bs2000` and `realia`, which do as `-std=default` with PERFORM | measured with cobc 3.2 | T1101 | 1 | told or another dialect; nobody works at the place now |
| A | 2026-12-29 | run, two hard links to one file | a run loses changes (FBR-051, wrong result) | - | T0909 | 1 | now |
| A | 2026-12-29 | MF numbers | NUM-139 (CHECKDIV"COBOL370") and NUM-223 (power with an expression as exponent): wrong result | see the rows | T0916 | 1 | now |
| B | 2026-12-29 | compiled, Pro*COBOL | stops at the statement for unknown host variables (C16): valid code refused | - | T0939 | 1 | next batch; nobody works at the place now |
| B | 2026-12-29 | MF directives | CASE, FLAG, FLAGAS, SAA, OOCTRL within a program, SWITCH-TYPE, REMAINDER, mixed RETRYLOCK refused (MDR-487, 490 to 494, 496, 502): valid code refused | see the rows | T0968 | 1 | next batch; nobody works at the place now |
| B | 2026-12-29 | formatter and lint | FML-036, 037, 053, 054; two are false findings of lint | see the rows | T0976 | 1 | next batch; nobody works at the place now |
| C | 2026-12-29 | Java | CALLS-433 to 474 refused and told | see the rows | T0883 | 1 | told or another dialect; nobody works at the place now |
| C | 2026-12-29 | CICS | CHA-014 refused and told (IBM CICS) | see the row | T0983 | 1 | told or another dialect; nobody works at the place now |
| B | 2026-12-29 | SQL of SQL Server and Db2 | the passwords of their own statements are shown (`CREATE LOGIN ... WITH PASSWORD`, `SET ENCRYPTION PASSWORD`): crates/cobaltite-core/src/password.rs, CobolSql.java | - | T0665 | 1 | next batch; nobody works at the place now |
| B | 2026-12-29 | Pro*COBOL | `ADMINISTER KEY MANAGEMENT` is refused as not understood: SQL.kg and the lists of data definition statements in Rust and Java; valid code refused | SQL Language Reference 26, chapter 10 | T0665 | 1 | next batch; nobody works at the place now |
| C (none silent: each stops with status 3 and its reason) | 2026-12-29 | Java, `library_text_cases.txt` mlt-048, mlt-069-item, mlt-073 | a CALL of a library routine by an item or by its number, and CBL_OR beyond a LINKAGE item, run in run and compiled and are refused in Java at the CALL | see the rows | T1115 (three_ways over the case files) | 1 | told or another dialect; nobody works at the place now |
| C (T1116) | 2026-12-29 | Java, `directive_cases.txt` mdr-450 | a subscript beyond the inner OCCURS without BOUND stops with "Index 2 out of bounds for length 2", where run reads on | see the row | T1115 (three_ways over the case files) | 1 | in T1116 |
| C | 2026-12-29 | crates/cobaltite-ir/src/national.rs:91 | `needs_national` asks the name of the dialect, though design/rules-as-data.md says that name is for texts only; same result | - | T0691 | 1 | 5 points; no program changes |
| C | 2026-12-29 | rules, GnuCOBOL and IBM | a program of sentences alone (no paragraph, no PROCEDURE DIVISION header) runs with cobc -std=mf and ibm (warning) and is refused by default; ours refuses it for GC | measured with cobc 3.2 | T1062 | 1 | told; another dialect |
| C | 2026-12-29 | IBM and GnuCOBOL | OCCURS DEPENDING ON N(1): a subscripted object runs, though the page forbids it (cobc 3.2: syntax error) | Enterprise COBOL 6.4 LR, OCCURS DEPENDING ON | T1012 | 1 | an invalid program is accepted; nobody works there |
