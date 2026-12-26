---
id: T0656
title: Pro*COBOL - host tables of RAW in a PL/SQL block are refused (valid code)
state: merged
worktree: ../koopa-rs-t0526-plsql-binds
branch: t0526-plsql-binds
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.7
depends: [T0526]
started: 2026-12-26 16:16
updated: 2026-12-26 17:03
progress: 100
actual_min: 39
commits: e91c17a99 e28405ca3 887102646
---

## Brief

Left by T0526: scalars of RAW, LONG RAW, VARRAW and LONG VARRAW work in blocks and CALL; host tables of them are refused, though Table 6-1 of the Pro*COBOL guide allows them. Do them as T0569 does text elements (size, refusals before the block), run, compiled, Java; Oracle test on both databases; docs en/zh/ja, compatibility table.

## Time

- 2026-12-26 11:28 → 2026-12-26 11:39 procobol-engineer (11 min)

- 2026-12-26 11:40 → 2026-12-26 11:43 reviewer (1 min of a re-review of five tasks)
- 2026-12-26 16:16 → 2026-12-26 16:41 procobol-engineer (25 min)

- 2026-12-26 16:41 → 2026-12-26 16:42 reviewer (1 min)

- 2026-12-26 17:01 → 2026-12-26 17:01 reviewer (1 min)

## Log

- 2026-12-26 11:10 pm: created from T0526.
- 2026-12-26 11:16 pm: dispatched after the fixes of T0526 (batch 281).
- 2026-12-26 11:39 procobol-engineer: host tables of RAW written (run, interpreter, Java, tests, docs en/zh/ja), snapshot T0656.patch; the six patches apply in order to 70a5b4c28; nothing compiled or run
- 2026-12-26 11:48 procobol-engineer: the two minor points of the review (per table, NULL by elements in Java) are in T0662.patch: sql.md en/zh/ja, cases other and null of the Oracle test
- 2026-12-26 16:12 procobol-engineer: EC2 round done, all related tests green (Oracle AL32UTF8 and JA16SJIS too), committed e91c17a99; behaviour changes since the review in Result, to be reviewed again
- 2026-12-26 16:41 procobol-engineer: MUST-FIX done, e28405ca3; java 294/294 and 5/5, Oracle t0656 2/2, t0662 1/1, with_the_database 6/6, sjis 1/1 at both sets
- 2026-12-26 17:03 procobol-engineer: MUST-FIX of 16:42 done, 887102646; Oracle t0662 1/1, t0656 2/2 and 1/1, t0626 2/2, java 294/294 and 5/5, manual_pages 3/3, check 0 warnings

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
### EC2 round of batch 281 (2026-12-26)

Changed since the review, patch `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/plsql-281/EC2-round.patch` (tree 6208c7a4 to the commit). In `crates/cobaltite-java/src/CobolDatabase.java`:
- `tableUse` (4558), `wrapped` (3966 ff.): a host table whose elements the block only gives values is OUT: nothing goes in, elements before the last which gets a value come back NULL (measured on Oracle Free 23.26.4, run does it by OCI). Texts at JA16SJIS too.
- `refuseTableArguments` (2145), `onlyIn`: elements only as arguments of a call: IN is told by compiling, else refused after the block where an element came back unchanged.
- `hexTable` (4074), `tableHex` (4790): third hexadecimal table for byte 32767 of a RAW.
- `givenBack` (5493): no bytes of a RAW from the driver are NULL; a short VARRAW given IN to CALL is refused with "what CALL leaves in".
- rawtable.cbl: `:RA.COUNT` cannot be used in a program (`:X.Y` is a qualified host variable); the case reads elements instead, the docs no longer name COUNT there.

Tests on EC2: `cargo check --locked --workspace --tests` clean; Oracle suite at AL32UTF8 and JA16SJIS 93/93, 13/13, 53/53, 8/8; without a database java 5/5 and 294/294, description 73/73, plsql 18/18, interp 263, 66, 12, manual_pages 3/3, compile 1/1. Not run: golden, NIST, workspace.
- MUST-FIX of 16:14 (e28405ca3): `refuseTableArguments` looks only at elements before the largest subscript (`lastElement`); loops stay refused (sql.md, java.md). The same bound in `keepEmpty` was tried and is wrong: `P(:E(1))` with IN OUT gives E(2), empty, back as NULL in run (OUT leaves it), so it stays refused; cases element-out, element-in-out. `direct` unchanged: the length of the item does not decide it, RPAD(:1, 9000) in the statement is cut to 4000 for a short item too.
- MUST-FIX of 16:42 (887102646), `keepEmpty`: at AL32UTF8 an element which the driver gives back as NULL is NULL, no refusal; a local table (RAW, texts at JA16SJIS) keeps it for IN (`onlyIn`), has NULL up to the largest subscript, and is refused only after it or where a subscript is no number.
- Remaining limit with a local table, as on main: `IF ... THEN P(:E(1))` with an OUT parameter where the call does not run gives NULL for an empty E(1); by the measured rule run keeps it. Not tested.

## Review

- 2026-12-26 11:43 reviewer (read-only, not compiled): **PASS**; the array bind of RAW(32767) and the NULL elements of `hexTable` rest on the Oracle run, as the Result says.
- Checked: LONG RAW refused before the block, at its place; Java refuses a whole table in `wrapped`, before prepareCall; more than 32767 bytes refused before the block with the same words; NULL and "" equal; ARRAYLEN; bytes of both hexadecimal tables joined; indexes of `columns` in `table_sets` and `tableSets`; every match on TableKind has Raw; the CALL path in Java is an internal error with a comment.
- vendor/oracle: `array_elements_bytes` gives the bytes of a RAW, which was an error before; other types unchanged; README entry; tested only by the Oracle tests.
- reference: SHA256 of the javadoc page and the quotation are right.
- Minor, docs and test: whether a block only reads is told for the table as a whole. `MOVE 2 TO V-LEN(1). ... BEGIN :V(2) := HEXTORAW('31323334'); END;` with VARRAW(4) gives USQ078 for V(1), after the block ran, though the block does not name V(1); with V-LEN(1) = 0 and no indicator V(1) comes back NULL, ORA-01405. The refusal is defensible, as the whole PL/SQL table comes back, but "refused or kept as above" does not tell it, and rawtable.cbl steps round it (`MOVE 4 TO RV-LEN(2)`). Say it in sql.md (en, zh, ja) and add the case to `a_host_table_of_raw_in_a_block_t0656`.
- Minor: "null" is tested in run with a whole table only; by its elements with an indicator table Java can do it too, and no test has it.
- 2026-12-26 11:44 pm: re-review PASS; ready for the EC2 round (batch 281).
- 2026-12-26 14:32 pm: EC2 approved; tests of batch 281 start.
- 2026-12-26 16:12 pm: committed e91c17a99, green on EC2; the late Java changes are reviewed again while the full test runs.
- 2026-12-26 16:15 pm: re-review of e91c17a99: 1 MUST-FIX (refuseTableArguments); fix commit follows.
- 2026-12-26 16:41 pm: fix e28405ca3 committed; re-review and second full test in parallel.
- 2026-12-26 16:42 reviewer, e28405ca3 on e91c17a99 (read, nothing run by me): **MUST-FIX**, one item, in `keepEmpty` (CobolDatabase.java:2110-2118). My review of T0662 asked for this refusal and passed it; it is too wide.
  - Failing program: Java, AL32UTF8, PICX=VARCHAR2, `05 E PIC X(4) OCCURS 3 VALUE SPACES` with an indicator table I, `BEGIN FOR J IN 1 .. 3 LOOP GETNAME(J, :E:I(J)); END LOOP; END;`, the parameter OUT, and the second name NULL. E(2) went in empty and comes back NULL, so it is refused after the block. run and main give I(2) = -1. The same for `P(:E:I(1))` with P setting NULL, and for IN OUT with a blank E(2) (the case element-in-out: run NULL, main too).
  - AL32UTF8, where the driver binds the table: NULL is right whenever an element comes back NULL. With OUT only elements up to the last given one come back; with IN OUT an empty one is NULL in run too; for IN the driver fails. So no refusal is needed there.
  - JA16SJIS (local table): ask `onlyIn` first: IN keeps the empty text. Else an element up to `lastElement` is NULL with numeric subscripts, as on main; only a later one, or any with a subscript which is no number, is unknown. For those main gave NULL, which is wrong for OUT after the last given element, so refusing them is right.
  - Tests: an OUT parameter which gives NULL to a blank element with an indicator, by number and in a loop, in both sets; element-in-out at AL32UTF8 is then NULL.
  - `refuseTableArguments` with `lastElement`: **right**. Several arguments: the largest counts. A host variable, an expression or a sign as subscript: no bound, as before. Also given by := in the block: all places count for the bound. Also read in the block: IN OUT, not refused. The refusals are named in java.md and sql.md (en, zh, ja).
- 2026-12-26 16:42 pm: re-review of e28405ca3: keepEmpty refuses blank elements that main ran right; last fix due 16:58.
- 2026-12-26 17:01 reviewer, uncommitted fix on e28405ca3 (git diff HEAD, five files; read, nothing run by me): **PASS**.
  - The failing program gives -1 at AL32UTF8 again, by number and in a loop, OUT and IN OUT (element-null, element-in-out-null, element-loop, element-in-out-loop). At JA16SJIS by number too; in a loop it stays refused after the block, tested. Main ran that loop right where it reaches each blank element, and wrong (NULL for OUT) after its last one: refusing what is not known, as my last review had it, but a loss for a loop over the whole table.
  - Bound: j from 0 below `last` from 1 is right. An IN argument at JA16SJIS now keeps the empty text (element-in), which main gave as NULL.
  - Only `keepEmpty`, its tests and the row of java.md (en, zh, ja, same content) changed.
  - Follow-up, no worse than main: `onlyIn` is false for every compile error, not only PLS-00363. An IN argument in a block which does not compile that way (more than 32767 bytes; another host table passed whole) then gives NULL for an empty element up to the last one, silently, where it was refused in e28405ca3. Refuse it where the error is not PLS-00363.
  - The known `IF ... THEN P(:E(1))` at JA16SJIS: as on main, but in no doc; put it in java.md with the follow-up.
- 2026-12-26 17:01 pm: re-review of the keepEmpty fix PASS; follow-ups are in T0686.
- 2026-12-26 17:03 pm: 887102646 committed, green, re-review PASS; to batch 281.
- 2026-12-26 17:20 pm: merged with batch 281, main 100506891.
