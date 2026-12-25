---
id: T0384
title: "run: refuse a CHARF host table in a PL/SQL block before the block runs (now after, sql.rs:4226)"
owner: manual-researcher
priority: high
size: S
estimate_h: 1.0
actual_min: 21
progress: 100
state: merged
started: 2026-12-24 22:48
updated: 2026-12-24 23:10
worktree: ../koopa-rs-t0384-run-charf-block
branch: t0384-run-charf-block
depends: T0358 (merged in batch 238; adds blocktable-charf)
claims: crates/cobaltite-interp/src/sql.rs (block host-table binding), apps/cobaltite-cli/tests/oracle_sjis programs blocktable-charf
commits: [a9ab80704 (branch t0384-charf-research, worktree ../koopa-rs-t0384-charf-research)]
---

## Brief

The Rust interpreter refuses a PIC X host table under the default PICX=CHARF, in a PL/SQL block at JA16SJIS, only after the block has run (sql.rs:4226). The block's effects on the database therefore happen before the refusal. That breaks the rule "refuse, execute nothing". Java already refuses before `statement.execute` (CobolDatabase.java:1359). The finding is from T0358's review: tasks/T0358-java-sjis-block-tables.md, log 2026-12-24 13:46.
Goal:
- Refuse in run before the block executes, with the same message as now.
- Extend `blocktable-charf` (or add a program) so that it shows the block had no effect. For example, the block inserts a row, and the program checks afterwards that the row is absent.
- Run and Java stay equal in all 4 oracle_sjis runs.
Done:
- oracle_sjis green in all 4 runs on EC2;
- no new warnings;
- docs touched in en, zh and ja if they describe the order;
- committed.

## Time
- 2026-12-24 22:48 → 22:52 procobol-engineer (4 min)
- 2026-12-24 22:53 → 23:10 manual-researcher (17 min)

## Log

- 2026-12-24 pm: created from the T0358 review note.
- 2026-12-24 22:48 procobol-engineer: started; read the brief, the T0358 review note, oracle_sjis.rs, blocktable-charf (.cbl, .out, .java.out).
- 2026-12-24 22:51 procobol-engineer: the brief's premise does not hold, so I wrote no code. Run has no refusal of the kind "a CHARF host table in a block". blocktable-charf hits the general truncation refusal in `fitted(.., from_block=true)`, crates/cobaltite-description/src/sql.rs:4272 ("not supported: the block gives {t:?} to {name}, which has N bytes ... 6.1.3.2"). `give_back` (sql.rs:4692) reaches it after execute_block.
- 2026-12-24 22:51 procobol-engineer: cause. Run binds a CHARF host table as an array of CHAR(2000) (crates/cobaltite-description/src/sql/oracle.rs:596). An element keeps the length OCI bound, also through a copy from another element. Any other assignment pads it to 2000 (measured: docs/input.md "Host tables in a block", evidence.md#plsql-host-tables). So the element that comes back has 2000 bytes, more than PIC X(4). This does not depend on JA16SJIS.
- 2026-12-24 22:51 procobol-engineer: otherwise CHARF tables in blocks work in run, and a test pins that: tests/oracle/hosttab (`:T-NAME(2) := :T-NAME(1)`, LENGTH 10, AL32UTF8). The message contains the value that came back, so run cannot give the same message before execution. Progress 10% (analysis only). Remaining time depends on the decision: A 2-3 h, B about 1 h, C under 0.5 h.

- 2026-12-24 22:54 manual-researcher: started research on todo 45; worktree ../koopa-rs-t0384-charf-research, branch t0384-charf-research.
- 2026-12-24 22:58 manual-researcher: Pro*COBOL 8.0.5–26ai, Pro*C 19c, OCI 19c/26ai/7.3, PL/SQL 19c, Precompilers 1.8 read: type, bind length and dimension are stated; the size PL/SQL gives the bind is not (OCI "expands the buffer using its best estimates").
- 2026-12-24 23:02 manual-researcher: commit a9ab80704: README rows + SHA256SUMS for 10 downloaded pages (reference/oracle/oci-19-…, oci-26-…, oci-7.3-…, pro-c-19-…).
- 2026-12-24 23:06 manual-researcher: measured on the box (PM allowed): raw OCI C program tasks/T0384-afc.c (SQLT_AFC, value_sz 4, no MAXDATA), output tasks/T0384-afc.out; and SQL*Plus VARIABLE CHAR(4). Both DBs, 3 client charsets. Progress 100% (brief: search, download, conclude, measurement).

## Result

### Research result (manual-researcher, 2026-12-24)

Conclusion: (b) not stated anywhere. The manuals give the bind type (CHAR, 96), the bind length (the host item's bytes) and the table dimension (the OCCURS, or ARRAYLEN). They do not give the size PL/SQL gives the bind, so they do not say what a block-assigned value is padded to, nor what length comes back. A raw-OCI measurement (below) shows the size depends on the client and database character sets.

Binding Cobaltite should use, from what the manuals do state: a CHARF host table as a PL/SQL indexed table of external CHAR (SQLT_AFC). value_sz = the element's byte length n (not CHAR(2000)). maxarr_len = the OCCURS (or the ARRAYLEN). Do not set OCI_ATTR_MAXDATA_SIZE. A scalar is bound the same way with value_sz = n. What the block's value then becomes is not specified, so a block that assigns to a CHARF item stays under the unspecified-behaviour policy: `refuse` by default, or `measured` with the table below.

Evidence (manuals):
- Pro*COBOL Programmer's Guide 19c E96466-02, 4.1.2.2 CHARF (GUID-C6E97CC3-E5A8-4DF4-A1F7-136CB011F14E); the same in 21c, 23c and 26ai: "On Input. Oracle reads the number of bytes specified for the input host variable, does not strip trailing blanks". Also: "On Output. Oracle returns the number of bytes specified for the output host variable, blank-padding if necessary … If the output value is longer than the declared length of the host variable, Oracle truncates the value … If an indicator variable is available, Oracle sets it to the original length of the output value." So the bind length is the host item's bytes.
- Same guide, 6.6 Host Tables and PL/SQL (GUID-F737A34F-47BC-4E36-A264-C26165B3EE19): "The default external type for PIC X is CHARF (fixed length character string) and this can only be mapped to PL/SQL tables of type CHAR." Table 6-1 also says this; it is the same in 10.2, 21c, 23c and 26ai.
- Same guide, 6.6.1 ARRAYLEN (GUID-FD098D13-2067-40A8-99E6-F99DDC475CFE): "By default, when binding such a host table, Pro*COBOL use its declared dimension." Also in 8.0.5 and 10.2, and in Precompilers 1.8 A42525-1 ch05: "the Oracle Precompilers use its declared dimension".
- Same guide, 6.1.3.2 (GUID-EDB24807-508C-434D-83CF-0907751997AD) and 6.5.2 (GUID-DB2A26EF-30A1-4BBE-ACB0-BBC540657042): "PL/SQL does not raise an exception when a truncated string value is assigned to a host variable. However, if you use an indicator variable, PL/SQL sets it to the original length of the string." This needs the bind to be larger than the host item, and nothing says by how much.
- PL/SQL Language Reference 19c E96448-09, ch. 3, "How Blank-Padding Works": "If the data type of the receiver is CHAR, PL/SQL blank-pads the value to the maximum size." The maximum size of a bind variable is not given.
- OCI Developer's Guide 19c E96204-10, "CHAR" input (GUID-B57A3BE0-D6E9-4147-A4AA-BD389FCF917F): "The entire contents of the buffer (value_sz chars) is passed to the database, including any trailing blanks or NULLs." Output (GUID-B5AB06CB) covers only OCIDefineByPos. VARCHAR2 output (GUID-1BE18DF9) says "the value_sz parameter of OCIBindByName() or OCIBindByPos() for PL/SQL blocks". 26ai G43197-06 has the same text.
- OCI 19c, PL/SQL Indexed Table Binding Support (GUID-9603C427-3A19-4607-A62E-0AD06621CC17): value_sz is "The maximum size (in bytes) of each element of the array as represented on the client". maxarr_len "is also used to constrain the indexed table as seen by PL/SQL". The guide says nothing about the size of an element as PL/SQL sees it.
- OCI 19c, Buffer Expansion During OCI Binding (GUID-2A4C92CD-74EF-4990-9786-C50E7E1B1DEA): "Do not set OCI_ATTR_MAXDATA_SIZE for OUT binds or for PL/SQL binds … If neither of these two attributes is set, OCI expands the buffer using its best estimates." OCI_ATTR_MAXDATA_SIZE (GUID-AD86F080): "Scenario 3: CHAR (source data) converted to a PL/SQL variable … the size of the PL/SQL variable". This is the sentence that leaves the size unspecified.
- OCI 7.3 A32546-1 (1996), ch. 3 CHAR: "The length is determined by the PROGVL parameter … The entire contents of the buffer (PROGVL chars) is passed". ch. 4 obndra: arrays bound to PL/SQL tables, mal, cursiz. It is silent on the PL/SQL-side size too.
- Pro*C/C++ 19c E96467-01, 7.5 Host Arrays, Table 7-1: CHARF maps only to a PL/SQL table of CHAR. The CHAR_MAP sections (ch. 5) say nothing about blocks.
- Pro*COBOL 19c 14.7.43 PICX (GUID-A4D334AC-5770-4B92-BD35-81373AECE05B): "When PICX=CHARF, however, Oracle treats the CHAR variables like ANSI-compliant, fixed-length character values". That sentence is about local CHAR variables, not binds.

Measurement (Oracle Database Free 23.26.4, box 2026-12-24; hint for `measured`, OCI not SQLLIB). Raw OCI 23 Instant Client, OCIBindByName SQLT_AFC value_sz=4, table maxarr_len=3, no MAXDATA; program tasks/T0384-afc.c, output tasks/T0384-afc.out:

| DB charset (port) | client NLS_LANG | size PL/SQL sees (LENGTH after `:T(2) := 'ZZ'`) | `:= 'ABCDEF'` (table or scalar) | comes back |
|---|---|---|---|---|
| AL32UTF8 (1521) | AL32UTF8 | 4 | ORA-06502 buffer too small | — |
| AL32UTF8 | JA16SJIS or US7ASCII | 12 (4×3) | no error | 'ABCD', alen 4, ind 0, rc 0 |
| JA16SJIS (1522) | JA16SJIS | 4 | ORA-06502 (table: "host bind array too small") | — |
| JA16SJIS | AL32UTF8 or US7ASCII | 8 (4×2) | no error | 'ABCD', alen 4, ind 0, rc 0 |

- In every row, copying an element keeps 4 and compares blank-padded (`:T(1) = 'AB'` is true).
- A block that only assigns `:T(2)` gets the table as OUT. Element 1 then comes back NULL (ORA-01405), with curelep 2. This is the todo 40 effect.
- JA16SJIS/JA16SJIS, the combined block (read `:T(1)`, assign `:T(2)`, `:C`) gives ORA-06502 "host bind array too small"; each part alone passes. Not explained.
- Even when a value is cut, the indicator stays 0. 6.1.3.2 says the indicator gets the original length, so SQLLIB must do more than raw OCI, or bind differently.
- SQL*Plus `VARIABLE c CHAR(4)` gives the same sizes: 4 when the charsets are the same, 12 for US7ASCII→AL32UTF8 and 8 for →JA16SJIS. The production setup (client JA16SJIS, 19c, database charset unknown) is in the "same" or the "differs" rows depending on its database charset.

What this means for Cobaltite:
- CHAR(2000) is not what a client binding the host length gets. That is why blocktable-charf is refused.
- With value_sz = n, a short value comes back padded to n in every row. So the `blocktable-charf` case (block assigns a short value) would pass with no refusal.
- A value longer than n is still unspecified: ORA-06502, or a silent cut with indicator 0, depending on the charsets. Keep the refusal for that case; it can only be decided after execution. Or apply the policy (`measured`, citing the table).
- This changes crates/cobaltite-description/src/sql/oracle.rs:596 (`TableKind::Char => OracleType::Char(2000)`). ODPI-C always sets OCI_ATTR_MAXDATA_SIZE for character variables (odpi dpiStmt.c `var->type->sizeInBytes == 0` branch), which the OCI guide advises against for PL/SQL binds. The oracle crate's Char(n) counts characters, not bytes. An exact byte-sized bind may need sizeIsBytes in the vendored crate. That is a design question for the PM/procobol-engineer.

Tests to pin (each names its page):
- Rust/Java: a CHARF host table in a block is bound CHAR with value_sz = element bytes and maxarr_len = OCCURS; ARRAYLEN overrides it. Names GUID-F737A34F, GUID-FD098D13, GUID-C6E97CC3.
- oracle_sjis `blocktable-charf`: a block assigning a value shorter than the element gives it back padded to n with no refusal. Names GUID-C6E97CC3 and PL/SQL 19c "How Blank-Padding Works".
- A block assigning a value longer than the element: refusal at its place (default) and the `measured` level, with the message naming GUID-2A4C92CD (size unspecified) and GUID-EDB24807.
- An ignored Oracle test equal to tasks/T0384-afc.c (the 4 rows above). It goes in oracle.rs beside a_char_bind_in_a_block_and_in_sql_t0352, once the crate can bind by bytes.

Searched without result (for docs/evidence.md once T0343 frees docs/**; not written there, as the brief forbids docs/** edits):
- Local: reference/oracle Pro*COBOL 8.0.5, 10.2, 19c, 21c, 23c, 26ai PDFs (grep CHARF, PL/SQL, blank-pad, declared dimension); precompilers-1.8-programmers-guide ch05/ch06/ch10/ape; PL/SQL User's Guide 8.0.5/9.2/10.2; PL/SQL Language Reference 19c. Nothing on the PL/SQL-side size of a CHAR bind.
- docs.oracle.com 2026-12-24: OCI 19c lnoci binding-and-defining-in-oci, data-types, bind-define-describe-functions. OCI 23 URLs redirect (302) to 26: lnoci binding-and-defining-in-oci, data-types. OCI 7.3 A57673_01 OCI73 ch2 (empty), ch3, ch4a, ch5a, ch6a. Pro*C 19c lnpcc embedded-PL-SQL, datatypes-and-host-variables, precompiler-options, host-arrays, advanced-topics, embedded-SQL, precompiler-concepts. All checked for value_sz/PL/SQL size statements; none give the server-side size beyond "best estimates".
- Web search (2026-12-24): "OCI bind PL/SQL CHAR SQLT_AFC value_sz blank-padded" and "Pro*C PL/SQL block host variable char array blank padded CHAR_MAP=CHARF". Results: OCI/Pro*C guide pages above, a comp.databases.oracle.misc thread and orafaq usenet 1998 (not manuals, not used).

Blocked: needs a decision. The refusal cannot move before execution as the brief asks (log 22:51). Options:
- A. Static pre-check in run. Before execution, refuse a block that may assign an element of a CHARF host table with elements under 2000 bytes, other than by a copy of another element of the same table. Such assignments are `:T(i) :=`, SELECT/FETCH INTO `:T(i)`, `:T(i)` or `:T` as a call argument, and `:T` used whole. This needs a new message and a new test at its place. It keeps hosttab. It uses the block parse (SQL.kg plsqlHostParameter). 2-3 h.
- B. Refuse every CHARF host table in a block before execution, as Java does. This is simple, but it refuses behaviour that works and is pinned (tests/oracle/hosttab "CHAR ALPHA ..."; docs/input.md). hosttab.out and docs/** (en/zh/ja, held by T0343) would have to change. About 1 h.
- C. Keep run as it is. The refusal comes after the fact by its nature: it depends on what the block gives back. The real fix is todo.md item 45: find how SQLLIB binds a CHARF in a block, then bind that way. Record in todo 45 that blocktable-charf is refused in run only after the block has run.
Recommendation: C now, with the ordering added to todo 45. Choose A only if the guarantee is wanted before todo 45 is settled.

## Notes for others
- 2026-12-24 22:47 pm: dispatched (user approved). Write code first; the box is down and the PM starts it once the tasks wait on tests.
- 2026-12-24 22:47 pm: T0384 must not edit docs/** (T0343 holds docs); T0383 owns oracle_sjis.rs, T0384 extends the blocktable-charf program without changing PROGRAM_COUNT.
- 2026-12-24 22:51 procobol-engineer: needs a PM decision (A/B/C in Result). The code is in crates/cobaltite-description/src/sql.rs and sql/oracle.rs, not crates/cobaltite-interp/src/sql.rs, so the claims have to change for A or B. B also touches tests/oracle/hosttab.out and docs/input.md (+zh/ja), which T0343 holds. C means a line in docs/todo.md item 45 (also docs/**).
- 2026-12-24 22:53 pm: user chose "research first" (options A/B/C in Result). T0384 turns into research on todo 45: how SQLLIB binds a CHARF PIC X host table (and scalar) in a PL/SQL block — OCI Programmer's Guide (SQLT_AFC/SQLT_CHR in PL/SQL binds, PL/SQL index-by tables via OCIBindByName with maxarr_len), Pro*C/C++ and Pro*COBOL guides of 19c/21c/23ai. Current behaviour stays until then. Reassigned to manual-researcher; findings into Result, no docs/** edits (T0343).
- 2026-12-24 23:10 pm: verified a9ab80704 (reference rows only). Research result (b)+measurement. Implementation and over-long policy go to the user (they chose "research first, then decide").
- 2026-12-24 23:12 pm: user decided: implement (T0387), over-long = policy (refuse default, measured). Research branch a9ab80704 ready-to-merge (reference rows only).
- 2026-12-24 23:49 pm: batch 239 dispatched to merge-tester.
- 2026-12-25 00:07 pm: merged in batch 239 (main 6fed997bb, pushed).
