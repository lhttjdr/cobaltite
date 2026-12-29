---
id: T0913
title: Pro*COBOL - groups, indicators and FOR in statements; forms accepted or refused wrongly
short: Pro*COBOL 变量写法
batch: 297
state: planned
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0913
branch: t0913-procobol-forms
depends: [T0870, T0912]
claims: [crates/cobaltite-ir/src/sql.rs, crates/cobaltite-description, crates/cobaltite-java/src/CobolSql.java, crates/cobaltite-java/src/CobolDatabase.java, apps/cobaltite-cli/tests, design/cases/procobol-host-variables.tsv, design/procobol-host-variables.md, docs]
size: M
estimate_h: 5
actual_min: 17
progress: 10
---

## Brief
Defects of the audit T0870, by number in its task file ("## Defects", with pages and programs); rows in design/cases/procobol-host-variables.tsv (branch t0870-audit-hostvars). R1, R2, R3, L2 to L6. Also groups and FOR in UPDATE, DELETE, MERGE, RETURNING and OPEN USING.
Every corrected row changes from `defect` to `ok` with its test at the database (run, compiled, Java). Neighbours named in the Result of T0870 ("Where else") get rows too.

## Cases
Pages: Programmer's Guide 10.2. Database: run, compiled, Java; the refusals also without one. Rows of design/cases in brackets. "Now" is by reading and T0870's runs.

Groups in VALUES (R1). `:G` is replaced by `:G.K, :G.V` in the text before it is bound, "the semantics of substituting the group item with elementary items" (4-17).
- G01 INSERT INTO T VALUES (:G), columns left out and named: one row | 4-17 [042, 116]
- G02 a group beside others: VALUES (1, :G, 'x', :N), two groups, the same group twice: values in their places | 4-17
- G03 VALUES (:G.K + 2, :G.V), items of the same name in two groups | 4-17, 4-18 [042, 116]; runs now
- G04 a group of one item | 4-17 [116]
- G05 a group with a group of indicators, as many and fewer than its items: the first items have them | 4-20 [052]
- G06 a group with a table of half-word indicators, as long and shorter | 4-20
- G07 a group of indicators with more items than the group: refused, as now | 4-20 tells only fewer
- G08 a table of groups, alone, with a table of groups of indicators, with one elementary table of indicators: a row for each element. One elementary table of indicators: INSERT stores NULL in every column of row i where element i is -1 (each item has the same indicator after substitution; inferred, 7-16 only allows the form). INTO: each column of row i writes element i; where they agree it has that value, where they differ no page tells which one stays, so the statement is refused at that row and not left to the last column as now | 7-15, 7-16 [074]
- G09 a group of tables, with a group of indicator tables; tables of different length: the smallest | 4-17, 7-4, 7-3 [075]
- G10 a group of tables with one table of indicators: refused, naming 7-4 | 7-4 "cannot be used"
- G11 FOR :N INSERT with G08 and G09: n rows | 7-12
- G12 a table of groups with a table in it, of nested groups: refused, naming 7-16; a group with a group in it: refused, naming 4-17 ("only one level") | 7-16, 4-17
- G13 VARCHAR=YES, two items of level 49: one value; of level 48: two; VARCHAR=NO, level 49: two; the group beside an item, NULL by an indicator | 4-21, 4-22, 14-31 [032]
- G14 a group with a VARYING item, a FILLER, a REDEFINES in it: VARYING is one value, REDEFINES is left out as for INTO; FILLER as for INTO now (a value) | FILLER 2-12, REDEFINES 2-13, sample 14 on 7-17
- G15 SELECT INTO and FETCH into the same groups: run now and stay | 4-17, 7-15
- G16 INSERT ... VALUES (:G) RETURNING K INTO :N; `:G` in a text literal, a comment or a quoted name stays | 5-7, 4-17
- G20 a scalar and a table in one group: one row, with the warning | 7-10
- G21 a group in the group with two items of level 49: one value with VARCHAR=YES, refused with NO | 4-17, 4-21
- G22 `:BOND`, a group which itself REDEFINES another | 2-13
- G23 more and fewer items than columns: the error of the database | 5-7
- G24 INSERT ALL, and several rows in VALUES: each `:G` in its place | 4-17
- G25 SQLERRD(5) after a parse error behind `:G`, `:V :I` and FOR: the offset in the text of the program, not in the text sent; where it cannot be told, the points which are there (USQ076, PCR-051)
- G26 `:V(1:2)` is no subscript, so 7-3 does not cover it: as now, and a row says what that is | 7-3
- G17 INSERT ... SELECT :G FROM DUAL, WHERE, SET, MERGE, RETURNING INTO :G, a block, CALL: refused before anything runs, naming 4-17, where now the message is of host variables "not those of the statement". Only what does not run today: with answers (which may not bind by name) and RETURNING INTO :G each form is run first; one that runs stays, and one that stops gets its guide entry (old, new, remedy) in en, zh, ja | 4-17 names INTO of SELECT and FETCH and VALUES of INSERT only
- G18 EXECUTE S USING :G, OPEN C USING :G stay accepted; also FOR :N EXECUTE S USING :G with a group of tables and with a table of groups. The row says "inferred": "the semantics of substituting" (4-17) and a list of host variables (E-30); no page names USING
- G19 the same through answers without a database: as with one

FOR (R2, L3, L6)
- F01 FOR :N EXECUTE S USING :TK, :TV; n below and equal to the tables; the host variable of FOR is no bind of the statement | 7-12, 9-23 [111, 118]
- F02 the same: UPDATE, DELETE prepared; AT before FOR; an indicator table; a group of tables is G18 | 7-12
- F03 FOR :N OPEN C USING :TK, FOR :N FETCH: run now and stay | 7-12
- F04 FOR with the same host variable which is a value too: FOR :N INSERT ... VALUES (:N, :TV): the scalar is a table of one, so N = 1 gives one row and N = 2 is refused as F09 | 7-10
- F11 FOR :N EXECUTE S USING :N, :TV: refused, as now: "must be either all scalars or all arrays" | E-30
- F05 FOR 2 INSERT, UPDATE, DELETE, EXECUTE, FETCH, OPEN: accepted **with a warning which names 7-13** (decided); PHV-130 and phv130.cbl change in the same commit. 7-13 has FOR 25 INSERT as illegal, but the syntax of each statement has `FOR { :host_integer | integer }`: DELETE E-23, EXECUTE E-30, FETCH E-34, INSERT E-40, OPEN E-53, UPDATE E-64; the same in 19 and 26. L3 of T0870 is no defect [130 to ok]
- F06 FOR :N SELECT: refused, naming 7-13 and the remedy, FETCH with FOR | 7-13 [131]
- F07 FOR before CALL, EXECUTE IMMEDIATE, a static MERGE, a static `EXECUTE BEGIN ...`: refused, with a message of Pro*COBOL and not of OpenESQL | 7-12 has none of them
- F12 must still run: FOR :N EXECUTE S USING tables with S a block or a MERGE (executed once for each element), FOR with ALLOCATE, FREE and descriptors | E-30, 6-13; 10-7, 10-8 (PST-116)
- F13 FOR with CURRENT OF: refused, as now | 7-13
- F14 FOR 0 as a literal: as F08; a literal above the smallest table: refused as F09 | 7-13
- F15 FOR with scalars only: a table of one, N = 1 runs, more is refused as F09 | 7-10, 7-13
- F16 FOR :N with RETURNING into a descriptor (from T0934) | to be read before the code
- F08 FOR :N of 0 (decided): no row is processed; a new registered point as USQ118, tested at the default and at a non-default level in run, compiled and Java. The program stops where it looks at SQLCODE, SQLSTATE, SQLERRMC, SQLWARN or SQLERRD(3); at the statement where a WHENEVER other than CONTINUE is active, and always for OPEN. FETCH leaves tables, indicators and position. OpenESQL's USQ103 still refuses at the statement, and the guide says so | 8.0.5 10-12; Precompilers 21, 9.7; the later Pro*COBOL guides do not name 0 [060, 161]
- F09 FOR :N below 0, above the smallest table: refused, as now | 7-13
- F10 FOR :F of COMP-2, of a scaled item, a table, with an indicator: refused, as now; of COMP, COMP-3, DISPLAY without decimals: runs | 7-13 "an integer host variable"

Indicators (R3)
- I01 :V :I, :V INDICATOR :I, :V:I, with a new line between, in VALUES, SET, a host table, CALL | 4-19 [043]
- I02 WHERE V = :V :I: as :V:I, with the measured value of PHV-051: a NULL finds no row and is no error (4-19 says "triggers an error at run time") | 4-19, PHV-051
- I03 a block: `:V :I` is an indicator too; `:A := :B` and `:A:=:B` are none; a label or range `:A..:B` stays | 6-9; must still run
- I04 dynamic SQL: two placeholders side by side stay the matter of the database | 9-7
- I05 `SELECT :A :I FROM DUAL`: an indicator, no alias | 4-19

Forms accepted wrongly (L2, L4, L5): refused when the program is read, for Pro*COBOL only, also without a database
- A01 (outside a PL/SQL block only) :TK(1), :TK(J), :TK (1), an element of a table of groups, in VALUES, INTO, WHERE, SET, USING, an indicator :V:TI(1): refused, naming 7-3 and the remedy, MOVE to an item without OCCURS | 7-3, 7-10, 7-16 [129]
- A02 must still run: `:N (+)`, `IN (:A, :B)`, `F(:A) (…)`, SUBSTR(:V, 1), `:N-(K)`: no subscript of a host variable; and in a block, static and prepared, `:T(1)`, an element of a PL/SQL table: hosttab.cbl, samecharset-table.cbl
- A03 a PIC A item, in each place, in a group, in CONNECT, PREPARE FROM: refused, naming 4-16 and the remedy PIC X | 4-16 [039]
- A04 an edited item, numeric and alphanumeric: refused, naming 4-16, not "the description of the input" | 4-16 [040]
- A05 COMP, COMP-4, COMP-5, BINARY with digits after V: refused, naming 4-13; COMP-3 and DISPLAY with V run | 4-13, note 6; PCB-00209 [019]
- A06 the same items with EXEC SQL VAR: A03 to A05 stay, as the declaration cannot be made | 4-16
- A07 the same forms in OpenESQL, Db2 and HiRDB: unchanged

Does not apply: LOBs and cursor variables (no item of a group here). Through ODBC (`bound_odbc`) the group in VALUES has the same gap, OpenESQL: a task of its own, see Notes.

A01, A03, A04, A05 and what stops of G17 run today: each has a guide entry (old, new, remedy) in en, zh and ja in the same commit.

The three questions are decided (Notes, 2026-12-29 12:20): F05, G18, F08.

To run at Oracle, in the one run of T0912 ("To run"): the suite `oracle` with the rows above. An OCI probe cannot settle F08: ORA-24333 is of OCI, and no page ties it to FOR.

## Time
- 2026-12-29 → 2026-12-29 12:15 procobol-engineer: case table (12 min, within the line of T0912)

## Log
- 2026-12-29 12:15 procobol-engineer: case table written; base of the worktree renewed (joined SQL tree and step 3 of T0912, tree a95cc0b06, staged). No code yet. phv039.cbl and phv042.cbl in tests/oracle-defects have `PIC C17-A(5)` and `PIC C20-X(2)` by an error of their generator: correct them when they move

- 2026-12-29 12:40 procobol-engineer: table corrected after its review (points 1 to 8) and the decisions. No code: the order is that written work gets to main first

## Result

## Notes for others
- A group in VALUES for OpenESQL through ODBC (`bound_odbc`) has the same gap as R1: a task of its own.

- 2026-12-29 12:20 pm: case table reviewed, usable after points 1 to 4: `~/.cobaltite/patches/batch295/t0913/table-review.md`. Decided: FOR with a literal accepted with a warning naming 7-13; EXECUTE/OPEN USING :G kept (row says inferred); FOR of 0 = no row, stop at the look, registered point as proposed there.

- 2026-12-29 12:29 pm: from T0934: FOR n with RETURNING into a descriptor belongs here.
- 2026-12-29 16:55 pm: only the case table is written; code after 296.
