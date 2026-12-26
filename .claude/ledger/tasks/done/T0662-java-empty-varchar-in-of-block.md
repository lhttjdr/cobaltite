---
id: T0662
title: Java - an empty VARCHAR given IN to a PL/SQL block comes back NULL
state: merged
worktree: ../koopa-rs-t0526-plsql-binds
branch: t0526-plsql-binds
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.3
depends: [T0526]
started: 2026-12-26 14:33
updated: 2026-12-26 17:03
progress: 100
actual_min: 109
commits: e91c17a99 e28405ca3 887102646
---

## Brief

A text VARCHAR host variable of length 0, only read by the block, comes back NULL in Java (SQLCODE -1405 or indicator -1), while run keeps it. Older than batch 281; T0526 fixed the same for VARRAW (rawKept, CobolSql.java). Do it for text the same way; Oracle test on both databases, run and Java.

## Time

- 2026-12-26 11:44 → 2026-12-26 11:48 procobol-engineer (4 min)

- 2026-12-26 11:48 → 2026-12-26 11:49 reviewer (1 min)
- 2026-12-26 11:50 → 2026-12-26 11:51 procobol-engineer (2 min)

- 2026-12-26 11:52 → 2026-12-26 11:52 reviewer (1 min)
- 2026-12-26 11:53 → 2026-12-26 11:53 procobol-engineer (0 min)
- 2026-12-26 14:33 → 2026-12-26 16:12 procobol-engineer (99 min)

- 2026-12-26 16:12 → 2026-12-26 16:14 reviewer (2 min, EC2-round.patch of six tasks)

## Log

- 2026-12-26 11:39 pm: created from T0526.
- 2026-12-26 11:44 pm: dispatched, same worktree (batch 281).
- 2026-12-26 11:48 procobol-engineer: written, snapshot T0662.patch; nothing compiled
- 2026-12-26 11:51 procobol-engineer: review fixes written, snapshot T0662-review.patch; nothing compiled
- 2026-12-26 11:53 procobol-engineer: last touches, snapshot T0662-touch.patch; combined EC2 list for the six tasks in Result; nothing compiled
- 2026-12-26 16:12 procobol-engineer: EC2 round done, all related tests green (Oracle AL32UTF8 and JA16SJIS too), committed e91c17a99; behaviour changes since the review in Result, to be reviewed again
- 2026-12-26 16:41 procobol-engineer: MUST-FIX done, e28405ca3
- 2026-12-26 16:58 procobol-engineer: 16:58 deadline: keepEmpty fix written, NOT committed (worktree koopa-rs-t0526-plsql-binds, message C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/plsql-281/w/msg3.txt); first run failed with a NullPointerException for scalars (b.kind null), fixed; rerun of t0662, t0656, t0626, java, check goes to C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/plsql-281/w/last3.log
- 2026-12-26 17:03 procobol-engineer: 887102646 committed, green; details in the Result of T0656

## Result

Written, not compiled, uncommitted: `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/plsql-281/T0662.patch` (on T0656.patch; it also has the two small points of the T0656 review).

- Java only (`keepEmpty`, `readsEmpty` in CobolDatabase.java): an empty text or national text which came back NULL is set to empty again where the block only reads it, so that the program goes the way of run. Elements of a host table which the block only reads too.
- Wider than the brief: a PIC X of blanks with PICX=VARCHAR2 is sent empty as well and had the same wrong result.
- An argument of a call: the database compiles the block with '' in its place, after the block and only where NULL came back for an empty text. PLS-00363: NULL is right. Any other failure, or a host table in the block: refused in Java after the block, run keeps the value.
- Not in the database log, as run asks nothing. CALL unchanged: refused as before.

What only Oracle can tell:
| Answer | Then |
| --- | --- |
| `an_empty_text_which_a_block_only_reads_t0662` passes at both databases | done |
| run: "in" or "read" gives NULL | OCI does not keep it: then Java was right, take the task back |
| Java "elements" at AL32UTF8: NegativeArraySizeException | the driver cannot give back a table which is only read: expect that refusal, as docs/translation/java.md has it |
| Java "out" is refused | the message has no PLS-00363: look at it |

EC2: `cargo test --locked -p cobaltite-java --test sql`, then `tools/oracle-test.sh t0662` and `t0656` with COBALTITE_ORACLE_JA16SJIS=start.

- 2026-12-26 11:48 pm: written; sent to review.
After the review (not compiled): `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/plsql-281/T0662-review.patch` (on T0662.patch).
1. `gives`, Rust and Java: a quoted name before "(" is a call, and so is the last piece of a name joined by a dot or @, whatever it is called ("S".LENGTH, P@REPLACE). Comments and line breaks make no difference. The range `..` joins no name. Seven texts more in both `guid_edb24807` tests; "quoted" and "quoted-lines" at the database.
2. An empty element of a host table as an argument is refused in Java after the block ("element-in"). A table passed whole is not: the driver fails for an IN parameter, so what comes back is from OUT or IN OUT.
3. Found on the way: an empty RAW as an argument in a block with a host table gave -1405 in Java, USQ078 in run: now refused too (case R, 0, "table" of `a_raw_in_a_block_or_call_t0526`).
4. `:V:I(1)` is the form of the grammar: `plsqlHostParameter ::= hostParameterSpecification ( '.' identifier | plsqlArguments )*` (SQL.kg:2058), whose specification has the indicator; `bound` makes `:1(1)` of it.

EC2: also `-p cobaltite-description --lib guid_edb24807`, and `tools/oracle-test.sh t0526`.
Last touches: `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/plsql-281/T0662-touch.patch` (on T0662-review.patch): "elements" and "element-in" accept the driver's refusal at AL32UTF8 (printed with --nocapture); docs on a VARRAW of length 0.

### EC2, all six tasks (T0653, T0626, T0569, T0526, T0656, T0662), in this order

`E='C:/Users/lhttjdr/.cobaltite/ec2/ec2.sh t0526-plsql-binds'`. Wait for /run/oracle-ready before 3. Read the output for `FAILED|panicked|error:|overflow|signal`.

1. Compiles, no new warnings: `$E 'cargo check --locked --workspace --tests'`
2. The Java runtime and the rules of binds: `$E 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql; cargo test --locked --no-fail-fast -p cobaltite-description --lib'`
3. The open Oracle questions, one filter at a time (tools/oracle-test.sh takes the lock itself), each with `export COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start RUST_TEST_NOCAPTURE=1;` before it (the last one shows what the probes print):
   1. `tools/oracle-test.sh t0662`: does run keep an empty text? If not, T0662 is taken back
   2. `tools/oracle-test.sh t0656`: array bind of RAW(32767), NULL elements in Java's wrap (also T0569)
   3. `tools/oracle-test.sh t0526`: the probe of the bind size (T0659), IN asked by DBMS_SQL.PARSE
   4. `tools/oracle-test.sh t0569`, then `t0626`: bytes of an element for the driver, binds in SQL of a block
4. The other tests without a database: `$E 'cargo test --locked --no-fail-fast -p cobaltite-plsql --test sessions; cargo test --locked --no-fail-fast -p cobaltite-interp --test sql --test described --test cics; cargo test --locked --no-fail-fast -p cobaltite-java --test descriptions; cargo test --locked -p cobaltite-rules --test manual_pages'` and `$E 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile compiled_programs_do_what_run_does -- --nocapture'` (T0653)
5. Once all is settled: the whole `tools/oracle-test.sh --no-fail-fast` with `COBALTITE_ORACLE_JA16SJIS=start`, with oracle_sjis (rawblock, rawtable, blocktable-long and tests/oracle-refused run only there)
6. Regenerate docs/unspecified-inventory.tsv (line numbers only; still 383 points, 637 rows)
### EC2 round of batch 281 (2026-12-26)

No change of its own since the review; the changes in the same file are in the Results of T0656, T0626 and T0569.

Tests on EC2: `cargo check --locked --workspace --tests` clean; Oracle suite at AL32UTF8 and JA16SJIS 93/93, 13/13, 53/53, 8/8; without a database java 5/5 and 294/294, description 73/73, plsql 18/18, interp 263, 66, 12, manual_pages 3/3, compile 1/1. Not run: golden, NIST, workspace.
Notes for others (new tasks to consider):
- The own PL/SQL interpreter and the answers of a description keep the elements of a host table which the block only gives values, where Oracle gives NULL (indicator -1) before the last given one.
- `:V.COUNT` of a host table cannot be used in a program: `:X.Y` is read as a qualified host variable.
- q-quoted strings such as q'[it's]' in blocks are split wrongly by `bound`/`gives` of Java and Rust.
- JDBC cannot bind a table of texts which a block only reads, or names twice, at AL32UTF8; the local-table route could lift these refusals.
- docs/unspecified-inventory.tsv: line numbers shifted, regenerate at the merge.
The time of the whole EC2 round (all six tasks) is booked on T0662.
- MUST-FIX of 16:14 (e28405ca3): `refuseTableArguments` looks only at elements before the largest subscript (`lastElement`); loops stay refused (sql.md, java.md). The same bound in `keepEmpty` was tried and is wrong: `P(:E(1))` with IN OUT gives E(2), empty, back as NULL in run (OUT leaves it), so it stays refused; cases element-out, element-in-out. `direct` unchanged: the length of the item does not decide it, RPAD(:1, 9000) in the statement is cut to 4000 for a short item too.

## Review

- 2026-12-26 11:49 reviewer (read-only, not compiled): **MUST-FIX** (1 and 2).
1. The new rule hides a NULL behind a quoted name. `gives` (CobolDatabase.java:4297-4303, 4349-4351) makes a quoted identifier the token Other, so the parenthesis after it is no call and the argument is Gives.NOT. `EXEC SQL EXECUTE BEGIN "MyProc"(:TXT:I); END; END-EXEC` with `A IN OUT VARCHAR2` and TXT-LEN 0: run gives -1 in I, Java now keeps the text empty with I = 0, and does not ask. Before this patch Java was right here. Make a quoted identifier before "(" a call (Perhaps), in Rust and Java: the Rust `gives` has the same rule, and there it can miss USQ051. Add the form to `guid_edb24807` (both) and to the Oracle test.
2. An element of a host table as an argument, `BEGIN CBL_T0662R(:E(1), :N); END;` with E(1) blanks and PICX=VARCHAR2: `keepEmpty` looks at a table only where it is Gives.NOT, so Perhaps goes on without a word: NULL, SQLCODE -1405, where run is expected to keep it. docs/translation/java.md (en, zh, ja) says that it is refused where compiling does not tell. Refuse it as for a scalar, and add the case.
- The other ways to hide a NULL, by reading: IN OUT gives PLS-00363, so NULL; read and set in different branches is Surely, as the most of all places counts; dynamic SQL in the block: OUT and IN OUT of USING are Surely, IN only reads; a local variable of the same name is no bind variable.
- The question: only for an empty text which came back NULL and is an argument of a call; after the block, not executed, no commit. The refusal after the block is documented (en, zh, ja) and tested ("table-in").
- Indicators: "indicator" and "out" test 0 and -1. run is unchanged. No compile error seen.
- T0656 points: sentence in three languages, cases "other" and "null elements" in place. Doubt: no other test writes an indicator before a subscript, `:V:I(1)`; if the parser refuses it, only the test is wrong.
- 2026-12-26 11:49 pm: 2 MUST-FIX sent back.
- 2026-12-26 11:52 pm: fixes written; re-review.
- 2026-12-26 11:52 reviewer, re-review of T0662-review.patch (read, not compiled): **PASS**. Both items fixed.
  - `gives`: Rust and Java have the same tokens and the same rule, and the same seven new texts in both unit tests. No function of the lists became a call in its usual form: `UTL_RAW.LENGTH(` is one word and still only reads. DBMS_LOB.SUBSTR is in no list; it was a call before and is one now. Newly a call besides quoted names: `UTL_RAW . LENGTH(` with blanks round the dot, and `"SYS"."UTL_RAW".LENGTH(`: only more careful. `1..LENGTH(:A)` without blanks is one word and a call, as before the patch.
  - Element as an argument: refused after the block, in rawRoute and otherwise. It also refuses where only another element of the table is empty, which is careful, not wrong.
  - Empty RAW with a host table in the block: refused as an empty text is; it was SQLCODE -1405 or indicator -1 before. Tested ("R", 0, "table").
  - Before the Oracle run: at AL32UTF8 the driver may fail with NegativeArraySizeException for a table which is only read (docs/translation/java.md:477). Then "element-in" is refused with the text "leaves in the host table of the bind variable 1", not "the element 1 of the host table", as "elements" may be (Result). Let the test take that text there.
  - Minor, docs: sql.md (en, zh, ja) says that a short VARRAW in a block with a host table is USQ078; for one of length 0 Java gives the new refusal instead. The row in java.md names texts only: add "or a VARRAW of length 0".
- 2026-12-26 11:53 pm: re-review PASS; two small touches, then ready for the EC2 round (batch 281).
- 2026-12-26 14:32 pm: EC2 approved; tests of batch 281 start.
- 2026-12-26 16:12 pm: committed e91c17a99, green on EC2; the late Java changes are reviewed again while the full test runs.
- 2026-12-26 16:14 reviewer, EC2-round.patch (e91c17a99; read, nothing run by me): **MUST-FIX**, one item (T0656).
  1. CobolDatabase.java:2145 `refuseTableArguments` refuses a case which is known, and which main runs right. Java at JA16SJIS, PICX=VARCHAR2, `05 V PIC X(4) OCCURS 3 VALUE "****"`, `EXEC SQL EXECUTE BEGIN P(:V(1)); END; END-EXEC` with `P(A OUT VARCHAR2)` or IN OUT. V(2) and V(3) come back as they were, so it is refused after the block. By the measured rule elements after the last which gets a value stay with OUT and with IN OUT, so nothing is unknown. On main the local table goes in and comes back whole, which is right here. Fix: where every subscript is a number, look only at the elements before the largest one. The same bound for `keepEmpty` (:2110, blanks in V(2)). Test: "out" and "in-out" with :V:I(1).
     Still refused after that: `FOR I IN 1 .. 3 LOOP P(:V(I)); END LOOP` with more elements than 3. Main has it right too, but with a first index above 1 and OUT main keeps elements which Oracle makes NULL. Tell it in the docs, or find the last given element another way.
  - OUT by mistake (input lost): no usual form found. GIVEN needs every place to be :=, INTO or OUT; a read anywhere, a subscript, IN OUT and an argument of a call prevent it; INTO of INSERT and MERGE ends at VALUES, SELECT and USING before a value. Only `BULK COLLECT INTO x LIMIT :V(1)` counts as given: LIMIT is not in END_INTO. A table of numbers does not take the local route, so only LIMIT with a text or RAW element loses its value. Follow-up: add LIMIT, in Rust too.
  - Refused after the block: the program ends, and no code commits or closes the connection, so that the database should roll back what the block did, except what it committed itself. Not run. The message says neither, like the other refusals after a block (USQ078).
  - `direct` (:3778): binds as the slots In do, and at JA16SJIS texts whose characters would change are refused before. Follow-up, a decision: a VARCHAR which the block also gives a value, in USING of a statement which is no plain literal, is refused before anything runs; main ran it, right up to 4000 bytes. `SELECT N INTO :NM ...; EXECUTE IMMEDIATE 'UPDATE ' || :TAB || ' SET N = :1' USING :NM;`. The message and the docs tell it.
  - Byte 32767, no bytes as NULL, `driverElement`, the BYTE tables, LISTAGG and SYS_CONNECT_BY_PATH (Rust and Java equal), `sqlColumn` (only the text of an error): right by reading. Blocks without host tables or such a USING get the text they had.
  - Minor: `wholeRawTable` still offers :k.COUNT, which a program cannot write.
  - The open item (interpreter and answers keep elements of an only-given table): on main too for texts and numbers; the branch adds only the kind Raw to it. No regression, a task of its own.
- 2026-12-26 16:15 pm: re-review of e91c17a99: nothing against this task; to batch 281.
- 2026-12-26 17:03 pm: 887102646 committed, green, re-review PASS; to batch 281.
- 2026-12-26 17:20 pm: merged with batch 281, main 100506891.
