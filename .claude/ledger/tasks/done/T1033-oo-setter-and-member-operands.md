---
id: T1033
title: Micro Focus: a SETTER after a GETTER with its own PROCEDURE DIVISION, and x(1)::y(2) in some statements, do not parse
short: MF：SETTER 与成员操作数不能解析
state: merged
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree: ../koopa-rs-t1033-setter
branch: t1033-setter-members
depends: [T0965]
claims: [crates/cobaltite-grammars/kg]
progress: 100
batch: 296
---

## Brief

Found by T1026: a SETTER after a GETTER with a PROCEDURE DIVISION of its own does not parse; x(1)::y(2) does not parse in ACCEPT FROM DATE, INSPECT TALLYING, MULTIPLY BY, DIVIDE INTO GIVING and READ INTO. Check the pages (which operands may be a member reference), then every statement with an identifier operand. Diagram spec, golden full.

## Cases

- Pages: format 5 of qualification has subscripts from 10.0 on (MINrWe_o30Xc_kMAiR6GUg, `x0(2)::x1(2)`), so it stands wherever a data name may; GETTER and SETTER have only a statement block (GUID-DC9A6B61, GUID-3148BD21), so a PROCEDURE DIVISION of their own is read, not documented.
- design/cases/tables-sort.tsv TABLE-560 to 572, design/cases/mf-classes.tsv MFC-030.
- How the list of statements was found: 151 forms of statements with `E(1 2)` and with `TT(1)::E(2)`, compared with `run` of the old binary (the statement behind a GOBACK). Different: ACCEPT FROM (date, mnemonic, others), ADD CORR, MULTIPLY, DIVIDE, INSPECT TALLYING, READ INTO, ALLOCATE RETURNING, FREE, and COMPUTE, which parsed and was refused by run. Left: KEY of READ, DELETE and SORT, no subscripts there.

## Log
- 11:57 Written, not compiled, not committed: ~/.cobaltite/patches/batch295/t1033-uncommitted.patch on 569d9b11d. The expected results of TABLE-560 to 567 and 570 were seen with the same programs written `E(1 2)`, by the old binary with run.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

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

## Review 1 (PASS)

**T1033: PASS. T0992 corrections: PASS. T1068: RETURN, two small points.**
None of the three trees has been compiled or run. I read the diffs and made small trials with the old `cobaltite` binary (T1033's grammar loaded with `--grammars`) and with cobc 3.2.

**T1068: RETURN** (/home/demo/Workspaces/koopa-rs-t1068-invalid-forms)

1. **`TRAILING ==:TAG:==` no longer replaces in RM, ACU, ISO and FUJITSU, and nothing tells it.**
   - Place: crates/cobaltite-parser/src/preprocessing/replacing.rs:845 (`ReplaceTrailing`). It reads one text-word, now only `:`, and `rest_of_word` adds text only after a hyphen, so `:TAG:` never matches. `ReplaceLeading` (line 758) collects several text-words and still matches.
   - Program: `REPLACE TRAILING ==:TAG:== BY ==AB==.`, `01 WS-:TAG: PIC X VALUE "t".`, `DISPLAY WS-AB`. The old binary shows `t` with `--dialect RM`. ACU, ISO and FUJITSU also replace it, tried with `--rules MF`.
   - By reading, the new code leaves `WS-:TAG:` in the text. The old binary, given that text, says only "WS-AB is not defined", which does not name the cause.
   - The table in docs/dialects/compatibility/execution.md:265 names only GnuCOBOL, IBM and Micro Focus as changed. The task file says the other dialects have no such rule.
   - Correct it either way: let `ReplaceTrailing` match several text-words as `ReplaceLeading` does, or refuse both for these dialects with a source and put them in the table. Add an RM test for LEADING and TRAILING; there is none now.

2. **The guide contradicts itself about `:TAG:`.** docs/dialects/compatibility/execution.md:250-254 still says "it is part of the word". The paragraph right after it says a colon is a text-word of its own. zh and ja say the same, both at line 197. Correct all three.

**Your question about the common `:TAG:` forms: same result in every dialect, by reading.**
- `==:TAG:==` and `==TAG==` against `:TAG:-X`, `WS-:TAG:`, `WS-:TAG:-X` and `:TAG:_X` replace as before. Empty text after BY and `:N1-T:` do too. cobc gives the same for the forms I ran; I did not run `:N1-T:`.
- What changes is `==:TAG==`, `==TAG:==`, `==:==`, and LEADING or TRAILING with colons. The guide tells these except for point 1.
- Refusing `LEADING ==:TAG:==` is right for MF (HRLHLHCOMP02: one text-word), IBM 6.5 and GC (cobc: syntax error).
- My two earlier points are answered: `_` for GC and IBM has tests and docs, and `check` takes odd hexadecimal digits as `run` does (LIT-031).
- Note: `==:TAG:==` now also matches `: TAG :` with spaces, as in cobc. No row shows it.
- I read the replacing part, its callers, the `check` change and the related docs and rows. I did not read the rest of the 13,896-line patch again.

**T1033: PASS** (/home/demo/Workspaces/koopa-rs-t1033-setter)
- **Old programs:** 900 COBOL files give the same `batch` results with the old and the new grammar, for MF, IBM and GC.
- **SETTER:** after a GETTER with its own PROCEDURE DIVISION it now parses, with and without the last period.
- **Colons with subscripts:** `TT(1)::E(2)` and `G::E(1 2)` now parse in all the statements you listed, and `E(1 2)` parses as before.
- **Versions:** the test has 13 forms taken at level 23 and refused at 22 (MINrWe_o30Xc_kMAiR6GUg).
- **run, compiled, Java:** equal by reading, as all three use the same IR.
- **Notes:**
  - That level test has no ADD CORR, ALLOCATE or FREE.
  - `check` without `--for run` does not look at the type of such an operand in COMPUTE and INSPECT TALLYING; the author says so.
  - The diagram overview may need regenerating.

**T0992 corrections: PASS** (/home/demo/Workspaces/koopa-rs-join-t1002)
- Comment entries, NOTE and picture strings are left out of the `#` rule. The guides tell `a#` apart in en, zh and ja. The IDENTIFIERLEN reason is given only where the cut makes the difference, with six tests.
- Note: NOTE has no test of its own; for MF, `run` refuses the statement anyway.

**Proposed line for cases.md:** "A change of how text-words are split: try matching, LEADING and TRAILING each, in a dialect without an operand rule too (RM)."
