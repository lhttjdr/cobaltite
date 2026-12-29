---
id: T1033
title: Micro Focus: a SETTER after a GETTER with its own PROCEDURE DIVISION, and x(1)::y(2) in some statements, do not parse
short: MF：SETTER 与成员操作数不能解析
state: review
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree: ../koopa-rs-t1033-setter
branch: t1033-setter-members
depends: [T0965]
claims: [crates/cobaltite-grammars/kg]
progress: 70
batch: 295
---

## Brief

Found by T1026: a SETTER after a GETTER with a PROCEDURE DIVISION of its own does not parse; x(1)::y(2) does not parse in ACCEPT FROM DATE, INSPECT TALLYING, MULTIPLY BY, DIVIDE INTO GIVING and READ INTO. Check the pages (which operands may be a member reference), then every statement with an identifier operand. Diagram spec, golden full.

## Cases

- Pages: format 5 of qualification has subscripts from 10.0 on (MINrWe_o30Xc_kMAiR6GUg, `x0(2)::x1(2)`), so it stands wherever a data name may; GETTER and SETTER have only a statement block (GUID-DC9A6B61, GUID-3148BD21), so a PROCEDURE DIVISION of their own is read, not documented.
- design/cases/tables-sort.tsv TABLE-560 to 572, design/cases/mf-classes.tsv MFC-030.
- How the list of statements was found: 151 forms of statements with `E(1 2)` and with `TT(1)::E(2)`, compared with `run` of the old binary (the statement behind a GOBACK). Different: ACCEPT FROM (date, mnemonic, others), ADD CORR, MULTIPLY, DIVIDE, INSPECT TALLYING, READ INTO, ALLOCATE RETURNING, FREE, and COMPUTE, which parsed and was refused by run. Left: KEY of READ, DELETE and SORT, no subscripts there.

## Log
- 11:57 Written, not compiled, not committed: ~/.cobaltite/patches/batch295/t1033-uncommitted.patch on 569d9b11d. The expected results of TABLE-560 to 567 and 570 were seen with the same programs written `E(1 2)`, by the old binary with run.

## Time
- 2026-12-29 11:41 → 11:57 runtime-engineer (code only; about 6 min of it were T0992)

## Result

Grammar: `qualifiedByColons` before each `qualifiedDataName` of these statements; `accessorDivision` ends at the next accessor. ir: COMPUTE, INSPECT TALLYING and READ INTO take the new nodes. semantics uses.rs the same.

To run (M: machine, from the main checkout, R="tools/dev/pool-run.sh $M ../koopa-rs-t1033-setter"):

```
$R 'cargo check --locked --workspace --tests'
$R 'cargo test --locked --no-fail-fast -p cobaltite-grammars -p cobaltite-parser -p cobaltite-semantics -p cobaltite-ir -p cobaltite-interp -p cobaltite-graph'
$R 'cargo test --locked --no-fail-fast -p cobaltite-rules --test design_cases --test docs_contents --test manual_pages'
$R 'cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus'
$R 'cargo test --locked --no-fail-fast -p cobaltite-cli --test table_cases --test graph --test graph_cases --test analyze_sources --test with_data --test three_ways'
$R 'COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden --test nist'
$R 'COBALTITE_WRITE_OVERVIEW=1 cargo test --locked -p cobaltite-parser --test diagrams syntax_diagram_overview'   # fetch docs/{,zh/,ja/}dialects/syntax-diagrams* if they differ
$R 'tools/dev/precheck.sh 569d9b11d'   # after the commit
```

Affected: none. These programs did not parse, or were refused by run (COMPUTE).

## Notes for others

- `EXIT PROGRAM RETURNING E(1 2)` does not parse in main, but does in batch 294 (15f75671a, T0858); see T1113, TABLE-572.
- `check` without `--for run` says nothing where the parser skipped text: `ADD CORR GB::TB(1) TO GA::TA(1)` was `not understood` in run only.
- Type checks of `check` (types.rs `target`) do not look at `T(1)::E(2)`: `MULTIPLY K BY U(1)::X(2)` with X alphanumeric is told by run and `check --for run` alone.
