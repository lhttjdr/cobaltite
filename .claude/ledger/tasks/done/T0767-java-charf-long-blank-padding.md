---
id: T0767
title: Java: CHARF over 4000 bytes compared in a statement that builds a longer text
state: merged
priority: high
owner: procobol-engineer
size: M
estimate_h: 2.0
actual_min: 63
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r284-sql
branch: r284-sql
depends: [T0765]
claims: [CobolDatabase.java (widened, direct)]
commits: [4ea287cda]
---

## Brief

By reading only: such a value becomes NVL(Q1, :e) or a direct bind; NVL of character data is a VARCHAR2, so a comparison with a CHAR may not be blank-padded, unlike run. Measure first at Oracle (statement: doubt 1 of the review in T0765), both character sets; prepare the probe now. Fix only if the measurement shows a difference; else record the conclusion with a test.

## Time

- 2026-12-26 20:57 → 20:59 procobol-engineer (probe)

- 2026-12-27 00:46 → 02:43 procobol-engineer (12 min, share of one session, set by the pm)

- 2026-12-27 03:14 → 03:26 procobol-engineer (9 min, share of one session with T0784)

- 2026-12-27 03:33 → 03:43 procobol-engineer (8 min, share of one session with T0784)

- 2026-12-27 03:45 → 03:47 procobol-engineer (2 min)

- 2026-12-27 04:16 → 04:41 procobol-engineer (20 min, share of one session with T0784)

- 2026-12-27 08:01 → 08:02 procobol-engineer (4 min, share of one session with T0784)

- 2026-12-27 08:02 → 08:10 procobol-engineer (5 min, share of one session with T0783, T0784, T0795)


## Log

- 2026-12-26 20:52 pm: created and sent to the author of T0757/T0765 (code first, no box).
- 2026-12-26 20:59 procobol-engineer: probe written, not compiled or run; no fix. Blocked: needs EC2 with both Oracle containers.
- 2026-12-27 02:42 procobol-engineer: measured at Oracle Free 23.26.4, both sets: over 4000 bytes, in a statement of SQL in a block which makes a longer text, run compares blank-padded and Java does not (0 for 1, no message; also UPDATE, IN, CASE, USING). Up to 4000 the same, ORA-01489 included. Cause: NVL(Q1, :e) is a VARCHAR2. `CASE WHEN :e IS NULL THEN Q1 END` compares padded, but does not widen a text of 4000 bytes: use it, or the plain variable, in the comparison and NVL only in the longer text. No fix in this round: not small.
- 2026-12-27 02:47 pm: measurement done, the fix is what is left (wrong result, stays high); next round.

- 2026-12-27 03:13 pm: dispatched, code first (box off).

- 2026-12-27 03:26 procobol-engineer: fix written, not compiled or run: `patches/T0767.patch`, on 51d8efcdb. A CHARF is in an NVL only as an operand of the longer text; compared, it is the plain local CHAR; over 4000 bytes that CHAR widens the statement itself, also in USING; up to 4000 (NLS_LANG of another set) USING binds a fixed CHAR. Blocked: needs EC2 and both Oracle containers.

- 2026-12-27 03:43 procobol-engineer: review findings 1 to 5 written, not compiled or run; both patches refreshed on 51d8efcdb. Blocked: needs EC2 and both Oracle containers.

- 2026-12-27 03:47 procobol-engineer: the three points of the second review written, not compiled or run; both patches refreshed. Blocked: needs EC2.

- 2026-12-27 03:48 procobol-engineer: a function with a dot in its name (PKG.UPPER) is refused as not listed, with a unit case; both patches refreshed.

- 2026-12-27 03:48 pm: last three points of the review done and spot-checked; waits for the EC2 round, probe first.

- 2026-12-27 04:16 pm: box up; test and commit.

- 2026-12-27 04:35 procobol-engineer: probe run at both databases (table in Result). The list corrected: UNION, INTERSECT, MINUS, DISTINCT, GROUP BY and ORDER BY of a longer text are taken again; the other refusals stay.

- 2026-12-27 08:02 procobol-engineer: runs written down; two new Oracle tests are red, their output is only on the disk of the box. Blocked: needs EC2, about 30 min.

- 2026-12-27 08:10 procobol-engineer: cause of the red test found by reading, test corrected and split, not compiled or run; `patches/T0767-T0784-r284.patch` refreshed. Blocked: needs EC2.

- 2026-12-27 10:03 procobol-engineer: committed 4ea287cda in r284-sql. Runs: the CHARF test ok (735 s, both databases, --nocapture; after two corrections of the test only: `:SP || 'X' IS NOT NULL` as dynamic SQL, as SQL.kg refuses it with a host variable; MERGE, JOIN-USING and ANY-VALUE are USQ051 with NLS_LANG US7ASCII, in run too), java sql 340/340, manual_pages 3/3, check without warnings, ODBC 65/65. The whole cli --test oracle waits for the Oracle slot (log ~/logs/r284-oracle.log); its last run, with the same code outside tests and docs, was 62/64 with only the two tests red which are ok now.

- 2026-12-27 11:35 procobol-engineer: the full `cli --test oracle` on 4ea287cda: 64/64.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Measured 2026-12-27, Oracle Database Free 23.26.4, AL32UTF8 and JA16SJIS alike (probe: `patches/T0767-probe`). Run and Java, with the fix, gave the same in all ten programs (2000, 2001, 4000, 4001 and 32000 bytes, two sets).

| Form, with a longer text | bind of the client (run) | local CHAR | NVL | In Java |
| --- | --- | --- | --- | --- |
| compared itself, also by CONCAT, UPPER, CASE, a literal | padded | the same; ORA-01489 at 4000 bytes | not padded | refused |
| FROM, LATERAL, APPLY, compared outside | padded | the same; ORA-01489 at 4000 | not padded | refused |
| MERGE USING, RPAD to 32100 | 4000 | 4000 | 32100 with 10 bytes, 0 with more | refused |
| JOIN USING, NATURAL JOIN | padded | the same; ORA-01489 at 4000 | not padded | refused |
| MAX, ANY_VALUE compared | padded | the same; ORA-01489 at 4000 | not padded | refused |
| DUMP of the longer text | 96 | 96 | 1 | refused |
| COALESCE(:A, 'Z') compared | not padded | the same | the same | refused: two of one length may still be a CHAR, not measured |
| UNION, DISTINCT, GROUP BY, ORDER BY | not padded | the same | the same | taken again |
| NULL in RPAD of a CASE, 9000 | 9000 | 4000 | 9000 | NVL, as run |

With 32000 bytes the bind of the client in FROM, LATERAL, APPLY and MERGE gave ORA-00900 through JDBC.

### Runs of the round, 2026-12-27 04:20 to 05:04

Worktree `koopa-rs-r284-sql` (branch r284-sql, on 51d8efcdb, T0767 and T0784 together, uncommitted); copy: `patches/T0767-T0784-r284.patch`, which replaces T0767.patch and T0784.patch. After these runs only the wording of interpreters.md (en, zh, ja) changed.

Green on the present code:
- `cargo check --locked --workspace --tests`: 0 warnings; the build with `--features oracle` too.
- cobaltite-interp `--test sql` 305/305, cobaltite-ir and cobaltite-description (83, 14, 4). They ran before the list was corrected, which touches only cobaltite-java and tests of cobaltite-cli.
- cobaltite-java `--test sql`: 340/340 before the correction; after it the filter `block fetch` 23/24, and the one left (`…stays_a_char_where_it_is_compared`, a wrong expectation) 1/1 once corrected.
- tools/odbc-test.sh: 30 and 65/65 in three runs, `fetch_without_into_through_odbc_hrdbrhesql0i` among them. The first run was 64/65: `set_connection_through_odbc_yfj1742952516683` (cases.rs:11563), cause not found.
- Oracle: description 103/103 and 14/14, oracle_sjis 8/8, cli oracle 62/64.

Red, both new, causes not known yet:
- `a_charf_in_a_block_which_makes_a_longer_text_is_compared_blank_padded`: panic at oracle.rs:6552, so the Java program was not translated or not compiled by javac; nothing of its cases is confirmed yet.
- `an_element_which_is_null_after_a_block_with_a_handler_in_java` (oracle.rs:6950): at least one case of run or Java is not as expected.

Next start:
1. `grep -n -A40 "panicked at apps" ~/standard-85/w/r284-sql/oracle.log` on the box: the whole output of both, if the disk kept it.
2. Correct, then these two tests alone, with `--nocapture`.
3. cobaltite-java `--test sql`, cobaltite-rules `--test manual_pages`, the check; then cobaltite-cli `--test oracle` once. Commit.

The text below is that of the version before the round.


Code first, second version: `patches/T0767.patch`. Nothing compiled or run.

A CHARF which run binds as more than 4000 bytes goes only in the forms listed in `CobolDatabase.inText`, each with a case in the Oracle test; every other form of a statement which makes a longer text is refused in one place (`inNvl`; `wideChars` for SQL outside of blocks) with its name and the way out. Values which fit are not touched.

1. OWN needs a value which is not NULL and which the block does not give; otherwise the NVL.
2. A value which a subquery gives on is refused: MERGE USING, FROM, LATERAL, APPLY, JOIN USING, NATURAL JOIN, WITH.
3. A function which is not listed is refused by its name.
4. and 5. The refusal is wide on purpose; interpreters.md (en, zh, ja) says who, the message, the lists, the way out with an example.

Stops programs in Java which ran before, some of them right (`FROM (SELECT :A || 'X' …)`, COALESCE or MAX beside a `||`), also with NLS_LANG of the database.

A longer text compared by DISTINCT, GROUP BY or ORDER BY is refused as with UNION (`rowsCompared`); this also stops a longer text in the select list of any query with one of them. To allow it again: the lines COUNT-DISTINCT, GROUP and ORDER of `Forms.java` (two rows; padded 1, 1, 2, else 2, 2, 1) must agree between the bind of the client and the NVL.
The variable of the block is the way out only over 4000 bytes; else `cobaltite run` or NLS_LANG of the database (message and guide).

To run (with T0784.patch on top):
1. `cargo check --locked --workspace --tests`, and with `--features oracle` for cobaltite-cli and cobaltite-description.
2. `-p cobaltite-java --test sql`; `-p cobaltite-rules --test manual_pages`.
3. The probe (below); `Forms.java` now ends with `compared` and `others`: each refused form with the bind of the client (as run), a local CHAR, and an NVL. A form may be taken where they agree at all sizes and both sets.
4. Oracle, both sets: `a_charf_in_a_block_which_makes_a_longer_text_is_compared_blank_padded` with `--nocapture` (it prints what run gives for the refused forms), `a_text_bind_in_sql_of_a_block_t0626`, `the_declared_size_of_a_text_bind_t0623`, `the_column_of_an_error_in_sql_of_a_block_t0626`, the tests of T0765, then the whole suite once.

Not measured: a compared `||`, the other refused forms, NULL by indicator, RPAD of a CASE, each listed function over 4000 bytes, all with US7ASCII and 1500 bytes. A listed form where run and Java differ has to leave the list.

## Result of the probe

Probe only: `C:/Users/lhttjdr/.cobaltite/patches/T0767-probe/`. First in the next round; it needs the binary with the feature `oracle` from the worktree (T0752 to T0766) and both databases.

1. Copy the folder to the box. The jars `ojdbc11` and `orai18n` are in `target/tmp` after any Oracle test, else from tools/oracle-test.sh.
2. In the folder: `flock /tmp/cobaltite-oracle-task.lock bash run.sh <cobaltite> <ojdbc11.jar> <orai18n.jar> | tee out.txt`

- `long{u,s}{2000,2001,4000,4001,32000}.cbl` (made by gen.js): 18 cases each, through run and through Java, shown side by side where they differ. 03 is the statement of the doubt; 02 is the same without the longer text; 04 and 07 are the opposite, VARCHAR2; 05 to 12 a short value against a column, IN, another host variable, a literal, CASE; 13 and 14 USING (`direct`); 15 UPDATE; 16 the type by DUMP; 17 and 18 half a character.
- `Forms.java`: the same comparison with NVL, COALESCE, CASE and a bind of the client, each alone and beside a longer text. It also tries the way out: the plain variable in the comparison and NVL only in the text which gets longer.

How to read it: a difference between run and Java in 03, 06 or 08 to 13 is the defect; Forms.java then shows which form compares blank-padded. If nothing differs, the conclusion is recorded with an Oracle test of 03 and 06.

### Review

2026-12-27 03:33 cobaltite-reviewer, both patches by reading only; nothing compiled or run. **RETURNED**. Lines of CobolDatabase.java are those of the worktree with both patches.

1. **Silent difference, new with this patch: a CHARF which is NULL while the statement runs is taken as OWN** (2628-2630). OWN rests on "the value has more than 4000 bytes there", but with `gives != NOT` the value may be NULL (indicator -1 before the block, or the block sets it to NULL). `inNvl` then gives no NVL for WITHIN and COMPARED, so the statement has the limit of 4000. Example, SP PIC X(32000), SI = -1: `BEGIN SELECT LENGTH(RPAD(CASE WHEN K = 'AB' THEN :SP:SI END || K, 9000)) INTO :N FROM T; :SP:SI := 'X'; END;`: by the measured rule run has 9000 (size of the bind), Java 4000 (RPAD cuts without an error); `||` gives ORA-01489. Before the patch the NVL gave the size. OWN only where the value is not NULL and the block cannot make it NULL; else NVL or a refusal.
2. **Silent difference: a query in USING of MERGE is not seen as one in FROM** (`lengthens`, 4330: only FROM, `,`, JOIN, AS).
   - `MERGE INTO T USING (SELECT :SP C FROM DUAL) S ON (T.K = S.C) WHEN MATCHED THEN UPDATE SET N = LENGTH(RPAD(S.C, 5000))`, NLS_LANG US7ASCII, 1500 bytes: NOT, so no NVL and the limit of 4000: 4000 for 5000. The NVL of before gave the size. The same query in FROM is refused.
   - `USING (SELECT :SP || 'X' C FROM DUAL) S ON (T.K = S.C)`: OPERAND, so an NVL and a VARCHAR2 in ON; in FROM it is COMPARED. This one also in SQL outside of blocks (`wideChars`).
   - The same gap: `LATERAL (` and `APPLY (`. And `T JOIN (SELECT :SP || 'X' K FROM DUAL) X USING (K)` and NATURAL JOIN compare without a sign of `COMPARING`, so OPERAND.
3. **Functions which give back the value of their argument are missing in KEEPING** (4099): ANY_VALUE, FIRST_VALUE, LAST_VALUE, NTH_VALUE, LAG, LEAD. `HAVING MAX(K) = ANY_VALUE(:SP || 'X')` is OPERAND, with MAX in its place COMPARED. Safer the other way round: a function which is not known to give a VARCHAR2 or no text keeps the type.
4. **The refusal is wider than the docs say.** With NLS_LANG in another set, a CHARF in a query in FROM is refused if the statement compares anything outside of that query: `FROM (SELECT :A || 'X' C FROM DUAL) WHERE ROWNUM = 1` was right before; so is one without `||` in the query, if the statement has one elsewhere. interpreters.md says only "itself compared". Narrow it, or say it (en, zh, ja).
5. **The user guide lacks the message and the way out** for this refusal, which stops programs that ran right (rule of the skill task-work): who, the text, what to set (such as NLS_LANG of the database, or `run`). java.md has only a link to interpreters.md; that is enough if the text is there.

Tests to add: 1 and 2 at Oracle (32000 with an indicator; US7ASCII with 1500 bytes), 2 and 3 in the unit test, the accepted neighbour of 4.

Doubts: whether run compares `:SP || 'X'` padded is not measured (SQL Language Reference 23, Table 4-4: CHAR || CHAR is a CHAR "limited to 2000 characters"), so for the COMPARED forms of 2 and 3 the difference is by the premise of the patch. The case COMPARED of the new test only asks that run and Java are equal: record what run gives. `DUMP(:SP || 'X')` shows the type and gets the NVL.

Found right: `=` of SET and `=>`, NULLIF, BETWEEN, simple CASE, ANY/SOME/ALL, nested CASE; IN, UPDATE, DELETE, INSERT; USING of EXECUTE IMMEDIATE (CHAR binds setFixedCHAR, OWN stays local, one which the block may give is refused before); GROUP BY as before; no compile error seen.

### Review, second round

2026-12-27 03:45 cobaltite-reviewer, the rework only, by reading; nothing compiled or run. **RETURNED**, for three small points. Findings 1 to 5 of the first round are settled in the code.

1. **The new Oracle test fails at every refused form** (tests/oracle.rs, `statements` of `a_charf_in_a_block_which_makes_a_longer_text_is_compared_blank_padded`): it adds `DISPLAY "BEFORE"`, but `t0535_program` (2184) already has it, so stdout is `BEFORE\nBEFORE\n` and `o.stdout != b"BEFORE\n"` is always true. Take the added line out.
2. **The way out can cut a result without a message.** For a host variable of 1334 to 4000 bytes with NLS_LANG in another set, V "as long as the host variable" is bound by its value, so the longer text has the limit of 4000 again: `RPAD(COALESCE(V, K), 9000)` gives 4000, in run too, where the program had 9000 (case VAR of `a_text_bind_in_sql_of_a_block_t0626` pins 4000). With the V CHAR(5000) of the message such a value gets more blanks, which LENGTH and `||` show. Say in the guide (en, zh, ja) that the variable is for more than 4000 bytes, and that for shorter ones the way out is `cobaltite run` or NLS_LANG of the database. The message: V as long as the host variable.
3. **A form past the list: a longer text compared by DISTINCT, GROUP BY or ORDER BY.** `COUNT(DISTINCT CASE WHEN A = 1 THEN :SP || 'X' ELSE K || 'X' END)` is WITHIN and gets the NVL; UNION is refused for the same reason. The cases DISTINCT and ORDER have one row, so they cannot show a difference. Whether there is one only the round tells: add a case with two rows which are equal only blank-padded, for each of the three, or refuse them as UNION.

Not blocking:
- Outside of blocks the message should end with "or run the program with `cobaltite run`" too; the variable is no way out there.
- The list of the guide lacks DUMP of the variable itself, which is taken. All other names agree with the code, in the three languages.
- `PKG.UPPER(:A)` or `DBMS_LOB.SUBSTR(:A, …)` is taken by the last name as the function of SQL. No wrong result found, as such a function has the types which it declares; but it is not "every other function".

Looked for and not found: values of at most 4000 bytes as run counts them, or statements without a longer text, being touched (SHORT, `lengthening`, `fixed[i] == 0`); a subquery, function or row which slips by (IN, ANY, rows in parentheses, VALUES of several rows, OVER, KEEP, WITHIN GROUP, TABLE, PRIOR are compared or refused). NULL and OWN right. No compile error seen.

For the round to measure, no reason to return: a compared `||`, NULL by indicator, each listed function over 4000 bytes, US7ASCII with 1500 bytes; point 3.

### The red test, by reading

`a_charf_in_a_block_which_makes_a_longer_text_is_compared_blank_padded`: not a limit of javac. The grammar (SQL.kg, `tableReferenceList`) has no LATERAL, no APPLY, and no NATURAL after an alias, so their text is unknown; with a host variable in it `lower.rs` ("not understood", `is_only_text`) refuses the whole program, run and Java alike. The panic of the helper hid the message.

- The three forms are taken out of the Oracle test; they stay in the unit test of cobaltite-java, as a text of dynamic SQL can still have them.
- Programs of at most 12 blocks; an error of the translator or javac goes into the list of what is wrong and no longer stops the test.
- Gap for the pm: LATERAL, CROSS and OUTER APPLY and NATURAL JOIN with a host variable are valid SQL (SQL Language Reference 12.1) and refused. A change of the grammar, golden full.

Next start, first and alone, log to ~/logs: the two tests with `--nocapture`. Then java `sql`, `manual_pages`, check, cli `--test oracle` once, one commit.

### Review, third round

2026-12-27 08:14 cobaltite-reviewer, only what changed in `T0767-T0784-r284.patch` since the last round, by reading; nothing compiled or run. **PASS**, on condition of the runs under "Next start".

- UNION, INTERSECT, MINUS, DISTINCT, GROUP BY and ORDER BY: taken again on the ground of the measured table, and nothing else is opened: the comparison, subquery, function and COLLATE refusals stay. A GROUP BY, or ORDER BY with DISTINCT, whose variable is elsewhere too keeps its own refusal (ORA-00979). The new cases have two rows which only padding makes equal, with the number expected of run, so a wrong premise shows. INTERSECT and MINUS are not in the table of the probe: the Oracle test is their first measurement.
- The split: 12 blocks for each program, and an error of the translator or javac counts as wrong, so no form is lost without a message. LATERAL, APPLY and NATURAL JOIN are only in the unit test, with the reason; the refusal is tested there at its place.
- The lists of interpreters.md agree with the code.

Until the test is green the forms are not confirmed at a database: commit only then.

## Notes for others
- 2026-12-27 00:45 pm: box up; compile, test, commit.
