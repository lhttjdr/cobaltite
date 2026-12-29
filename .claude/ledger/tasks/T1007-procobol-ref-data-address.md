---
id: T1007
title: Pro*COBOL - REF DATA of a parameter is not kept as an address
short: Pro*COBOL：REF DATA 参数地址
state: blocked
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree: ../koopa-rs-t1007-sql
branch: t1007-t0627-t0665
depends: [T0883, T0933]
claims: [crates/cobaltite-interp sql descriptors, CobolSql.java]
progress: 0
batch: 295
actual_min: 14
---

## Brief

SET DESCRIPTOR ... REF DATA = :P with P a parameter: a FETCH in a later CALL writes into that call's argument, and a FETCH by the caller after the CALL stops with "is used, but the program was called without it"; Java loses the value without a word. The address counts (guide, REF semantics of ANSI dynamic SQL: find the page). run, compiled and Java; REF INDICATOR and REF RETURNED_LENGTH too. Programs: ~/.cobaltite/patches/batch294/t1007/.

## Cases

Pages: Developer's Guide 26, 10.4.1, 10.4.2, 10.6.4; Programmer's Guide 10.2, 10-6. Each in run, compiled and Java. check, lint, graph: no change (the statement reads and writes the same names); looked at, not changed.

| place | cases |
|---|---|
| host variable of REF | parameter (PST-350, 351), record of LINKAGE with SET ADDRESS OF (354), WORKING-STORAGE (neighbour: as now), table (357), VARCHAR, item with a subscript whose index changes after SET, Local-Storage (356), BY CONTENT argument (356), EXTERNAL |
| item | DATA, INDICATOR, RETURNED_LENGTH (350, 352); DATA without REF is a copy (355); INDICATOR without REF is a value |
| statement which uses it | FETCH, EXECUTE with input (353), EXECUTE INTO, OPEN USING; DESCRIBE does not use the addresses |
| who | second CALL, caller after the CALL, after CANCEL, recursion |
| storage gone | refused before the statement does anything, message names the SET (356); a second SET puts it right (359) |
| not allowed | REF before TYPE, LENGTH (358): refused before the run |

## Log

- 2026-12-29 12:25 Committed c4003ac89. Patches: ~/.cobaltite/patches/batch295/t1007-t0627-t0665/. Not compiled in Rust, no test run: javac without errors, rustfmt as a parse check, `precheck.py text 569d9b11d` clean. Waits for a machine; commands in T1007.

## Time

- 2026-12-29 11:43 → 12:25 procobol-engineer (T1007, T0627 and T0665 together)

## Result

REF DATA, REF INDICATOR and REF RETURNED_LENGTH keep the address of the host variable at the SET, in run, compiled programs and Java; storage which is gone is refused before the statement does anything.

Affected: a program which SETs REF in one CALL and uses the descriptor in a later one, or in the caller; which moves a record by SET ADDRESS OF after the SET; or whose storage is gone (docs/using/input/sql.md, "Programs this changes", PST-350 to 359).

At the join: 1181c6cf5 has the rows PST-350 to 359 in design/cases/rules-to-code.tsv and the section "REF DATA keeps an address" in design/rules-to-code.md. They are in procobol-statements here: drop them there. The evidence hunk is the same in both.

## Commands

For T1007, T0627 and T0665 together; M is the machine, one run at a time in the worktree.

1. Compile, no warnings:
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-t1007-sql 'cargo check --locked --workspace --tests'
2. The tests of the three:
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-t1007-sql 'KOOPA_JAVA=$HOME/koopa cargo test --locked --no-fail-fast -p cobaltite-core -p cobaltite-grammars -p cobaltite-runtime -p cobaltite-parser -p cobaltite-semantics -p cobaltite-ir -p cobaltite-graph -p cobaltite-description'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-t1007-sql 'cargo test --locked --no-fail-fast -p cobaltite-interp'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-t1007-sql 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-t1007-sql 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test graph --test json --test lint'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-t1007-sql 'cargo test --locked -p cobaltite-rules --test manual_pages'
   Red on the base already: `returning_into_descriptor_10_17_10_18` (interp and java sql).
3. Grammar (SQL.kg, T0627):
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-t1007-sql 'KOOPA_JAVA=$HOME/koopa COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-t1007-sql 'COBALTITE_WRITE_OVERVIEW=1 cargo test --locked -p cobaltite-parser --test diagrams syntax_diagram_overview' (then copy docs/(zh/|ja/)dialects/syntax-diagrams back and commit what changed)
4. Oracle, after /run/oracle-ready:
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-t1007-sql 'export LD_LIBRARY_PATH=$HOME/oracle/instantclient; COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh _t0627'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-t1007-sql 'export LD_LIBRARY_PATH=$HOME/oracle/instantclient; COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh statements_of_pro_cobol'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-t1007-sql 'export LD_LIBRARY_PATH=$HOME/oracle/instantclient; COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start COBALTITE_ORACLE_SUITES="oracle sjis settings" bash tools/oracle-test.sh --no-fail-fast'
5. To measure with it: whether Java has a ROWID after INSERT ... SET. `CobolDatabase.wantsGeneratedKeys` asks for keys only for VALUES.

## Notes for others

### Research, 2026-12-29, 2

Rows PST-350 to 359 in design/cases/rules-to-code.tsv (t0997-mf-research, 1181c6cf5); evidence docs/evidence/sql.md#procobol-ref-data-address. The brief is right. Also wrong: REF DATA of a record of LINKAGE, then SET ADDRESS OF: the FETCH writes into the new area (PST-354); EXECUTE in the caller with an input descriptor stops too (PST-353). To refuse: an address whose storage is gone (PST-356).
