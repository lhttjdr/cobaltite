---
id: T0656
title: Pro*COBOL - host tables of RAW in a PL/SQL block are refused (valid code)
state: blocked
worktree: ../koopa-rs-t0526-plsql-binds
branch: t0526-plsql-binds
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.7
depends: [T0526]
started: 2026-12-26 11:28
updated: 2026-12-26 11:48
progress: 80
actual_min: 12
---

## Brief

Left by T0526: scalars of RAW, LONG RAW, VARRAW and LONG VARRAW work in blocks and CALL; host tables of them are refused, though Table 6-1 of the Pro*COBOL guide allows them. Do them as T0569 does text elements (size, refusals before the block), run, compiled, Java; Oracle test on both databases; docs en/zh/ja, compatibility table.

## Time

- 2026-12-26 11:28 → 2026-12-26 11:39 procobol-engineer (11 min)

- 2026-12-26 11:40 → 2026-12-26 11:43 reviewer (1 min of a re-review of five tasks)

## Log

- 2026-12-26 11:10 pm: created from T0526.
- 2026-12-26 11:16 pm: dispatched after the fixes of T0526 (batch 281).
- 2026-12-26 11:39 procobol-engineer: host tables of RAW written (run, interpreter, Java, tests, docs en/zh/ja), snapshot T0656.patch; the six patches apply in order to 70a5b4c28; nothing compiled or run
- 2026-12-26 11:48 procobol-engineer: the two minor points of the review (per table, NULL by elements in Java) are in T0662.patch: sql.md en/zh/ja, cases other and null of the Oracle test

## Result

Written, not compiled, uncommitted: `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/plsql-281/T0656.patch` (on T0526-review.patch).

- Host tables of RAW, VARRAW and LONG VARRAW in a block are PL/SQL tables of RAW: `TableKind::Raw` (run, compiled, the interpreter of PL/SQL), a local `TABLE OF RAW(32767)` with hexadecimal tables in Java (`RawTable` of `wrapped`).
- Elements are bound with 32767 bytes; a longer one is refused before the block by both. After it: USQ070, USQ078, USQ096 and the refusal of a cut, as for scalars. A table which the block only reads keeps the rest of its elements.
- LONG RAW host tables stay refused: Table 6-1 (10.2, 19, 23, 26) has no row for them. The brief named all four.
- Java alone refuses a table used whole (argument of a procedure): JDBC Java API Reference 19, setPlsqlIndexTable, "the values can be only numeric or string". Page saved in reference/oracle/jdbc-19-developers-guide (main checkout), with its README and SHA256SUMS rows in the patch.
- CALL with a host table is refused for every kind, before and after this task; not changed.
- No new point. docs/unspecified-inventory.tsv: line numbers shift, to regenerate.

What only Oracle can tell:
| Answer | Then |
| --- | --- |
| `a_host_table_of_raw_in_a_block_t0656` and `rawtable` pass at both databases | done |
| run: an error for an array bind of RAW(32767) | bind by the longest element and the size of the host element |
| Java "kept": an error for an element with length 0 | UTL_RAW.CONCAT or LENGTH does not take NULL: put IS NOT NULL round it in `hexTable` (this would hit T0569 too) |
| run "null": other indicators | `table_sets` with NULL elements |

EC2 (needs EC2):
1. `ec2.sh t0526-plsql-binds 'cargo check --locked --workspace --tests'`
2. `ec2.sh t0526-plsql-binds 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql'`, the same with `-p cobaltite-plsql --test sessions`, `-p cobaltite-description --lib`, `-p cobaltite-interp --test sql`, `-p cobaltite-rules --test manual_pages`
3. `ec2.sh t0526-plsql-binds 'export COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start; tools/oracle-test.sh t0656'`
4. The whole `tools/oracle-test.sh` once, with T0626, T0569 and T0526 (rawtable, rawblock and tests/oracle-refused run only there)

- 2026-12-26 11:39 pm: written (fixes, T0656); sent to re-review.

## Review

- 2026-12-26 11:43 reviewer (read-only, not compiled): **PASS**; the array bind of RAW(32767) and the NULL elements of `hexTable` rest on the Oracle run, as the Result says.
- Checked: LONG RAW refused before the block, at its place; Java refuses a whole table in `wrapped`, before prepareCall; more than 32767 bytes refused before the block with the same words; NULL and "" equal; ARRAYLEN; bytes of both hexadecimal tables joined; indexes of `columns` in `table_sets` and `tableSets`; every match on TableKind has Raw; the CALL path in Java is an internal error with a comment.
- vendor/oracle: `array_elements_bytes` gives the bytes of a RAW, which was an error before; other types unchanged; README entry; tested only by the Oracle tests.
- reference: SHA256 of the javadoc page and the quotation are right.
- Minor, docs and test: whether a block only reads is told for the table as a whole. `MOVE 2 TO V-LEN(1). ... BEGIN :V(2) := HEXTORAW('31323334'); END;` with VARRAW(4) gives USQ078 for V(1), after the block ran, though the block does not name V(1); with V-LEN(1) = 0 and no indicator V(1) comes back NULL, ORA-01405. The refusal is defensible, as the whole PL/SQL table comes back, but "refused or kept as above" does not tell it, and rawtable.cbl steps round it (`MOVE 4 TO RV-LEN(2)`). Say it in sql.md (en, zh, ja) and add the case to `a_host_table_of_raw_in_a_block_t0656`.
- Minor: "null" is tested in run with a whole table only; by its elements with an indicator table Java can do it too, and no test has it.
- 2026-12-26 11:44 pm: re-review PASS; ready for the EC2 round (batch 281).
