---
id: T0686
title: Pro*COBOL - elements of a host table that a block only gives values: Oracle gives NULL, our PL/SQL interpreter and the description answers keep them
state: blocked
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.6
depends: [T0656]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0686-given-tables
started: 2026-12-26 17:31
updated: 2026-12-26 17:49
progress: 75
actual_min: 18
commits: []
claims:
  - crates/cobaltite-plsql/src/run.rs
  - crates/cobaltite-plsql/tests/sessions.rs
  - crates/cobaltite-description/src/sql.rs
  - crates/cobaltite-description/src/sql/database.rs
  - crates/cobaltite-description/src/sql/to_database.rs
  - crates/cobaltite-interp/tests/sql/cases.rs
  - crates/cobaltite-java/src/CobolDatabase.java
  - crates/cobaltite-java/src/CobolSql.java
  - crates/cobaltite-java/tests/sql.rs
  - apps/cobaltite-cli/tests/oracle.rs
  - docs/{,zh/,ja/}using/input/{sql,interpreters}.md
  - docs/{,zh/,ja/}translation/java.md
---

## Brief

From the Result of tasks/T0662-*.md (measured on Oracle Database Free) and its review; on main too for texts and numbers:

1. The PL/SQL interpreter and the answers of a description file keep the old elements where Oracle returns NULL. Make them equal, with tests against Oracle.
2. `BULK COLLECT INTO x LIMIT :V(1)`: V is taken as OUT and a text or RAW element loses its value. Add LIMIT to END_INTO, in Java and Rust.
3. The other candidates in the Result of T0662.

## Time

- 2026-12-26 17:31 → 17:49 (18 min) procobol-engineer

## Log

- 2026-12-26 16:15 pm: created from T0662.
4. onlyIn (CobolDatabase.java:2202) returns false for any compile error, not only PLS-00363: at JA16SJIS P(:E(1)) with IN in a block that does not compile that way gives NULL for a blank E(1) silently; refuse when the error is not PLS-00363. 5. At JA16SJIS a loop over blank elements is refused after the block though main ran it right when the loop covers all of them. 6. java.md (en/zh/ja): name the case IF ... THEN P(:E(1)) where the call does not run (NULL instead of the empty text, on main too).
- 2026-12-26 17:27 pm: dispatched, batch 282, code first without the box.
- 2026-12-26 17:31 procobol-engineer: started
- 2026-12-26 17:49 procobol-engineer: code, tests and docs written, nothing compiled or run (box off). Uncommitted in the worktree; patch C:/Users/lhttjdr/.cobaltite/patches/T0686.patch (base bcccd3e02, no new files). Progress 75: only the EC2 round, its corrections and the commit are left; estimate 15 to 30 min with the box, as earlier rounds of this kind in ec2.md took 12 to 26 min.

## Result

Not tested yet. What the code does:

- 1: interpreter (run.rs `bind_use`, `executed`): a table which the block only gives values goes in empty and gives back 1 to its last element, one only read is left. Answers (sql.rs `elements_before`, CobolSql `elementsBefore`): NULL before the last element of `sets` where the text only gives values. For arguments of a call the text does not tell, so the answer has to (docs, sql.md).
- 2: LIMIT ends INTO in `gives` (Rust and Java), but not as the name of a target (after INTO or a comma).
- 3: q'...' and nq'...' are read as Oracle has them in every quote reader of bind variables (`literal_end`, `quoteEnd`); it matters for dynamic SQL only, static is refused (`q_quotes_of_pro_cobol`). `words_at`, `wordsAt` and `withoutComments` are not changed. `:V.COUNT` left: refused visibly, and `:X.Y` is a qualified host variable. JDBC text tables at AL32UTF8: own task proposed. The line numbers of docs/unspecified-inventory.tsv are to be regenerated at the merge.
- 4: `onlyIn` is null for every error but PLS-00363, and `keepEmpty` refuses then.
- 5: `named` knows the elements of a loop which surely runs over them; those are not refused.
- 6: java.md names `IF ... THEN P(:E(1))` in three languages, with the case `element-out-not-run` of the t0662 test.

### To run on EC2

1. `ec2.sh t0686-given-tables 'cargo check --locked --workspace --tests'`
2. `cargo test --locked --no-fail-fast -p cobaltite-plsql --test sessions --test cases`
3. `cargo test --locked --no-fail-fast -p cobaltite-description --lib`
4. `cargo test --locked --no-fail-fast -p cobaltite-interp --test sql`
5. `cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test descriptions`
6. `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages`
7. With COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start: `tools/oracle-test.sh t0656`, `t0662`, `t0686`; then `tools/oracle-test.sh --no-fail-fast` once.

### To be checked on Oracle Database Free (expectations not measured)

- `host_tables_of_limit_and_bulk_collect_t0686`: BULK COLLECT of fewer rows than the table leaves the elements after them, OUT (`fewer`) and IN OUT (`fewer-read`); `limit-raw`, `limit-text`; the ORA-17041 refusal of Java for `fewer-read`; `quotes`.
- t0656: the interpreter beside the database for each block; the loops `2 .. 2` and with IF.
- t0662: `element-in-whole` (whether compiling gives PLS-00306), `element-out-loop-first`, `element-out-loop-if`, `element-out-not-run` (kept in run and at AL32UTF8, NULL in Java at JA16SJIS).

### Open

- Point 6 stays a silent difference of Java (local tables: RAW, texts at JA16SJIS), documented as the brief asks. It could be refused where no call surely ran (`named().sure()`), but that also refuses blocks whose call does run.

## Notes for others

- PM: proposed tasks: text tables only read or named twice in Java at AL32UTF8 through a local table; the interpreter gives NULL (-1405) for a scalar empty text which the block only reads, where Oracle keeps it (T0662 case `read`); the interpreter refuses an element of a host table as an OUT or IN OUT argument of a procedure; an answer cannot set a placeholder of dynamic SQL by its name after one which is there twice (`set_by_dynamic_call`, visible refusal).
