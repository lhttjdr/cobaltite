---
id: T0686
title: Pro*COBOL - elements of a host table that a block only gives values: Oracle gives NULL, our PL/SQL interpreter and the description answers keep them
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.6
depends: [T0656]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0686-given-tables
started: 2026-12-26 17:31
updated: 2026-12-26 19:49
progress: 100
actual_min: 96
commits: [0a4b9362e]
claims:
  - crates/cobaltite-plsql/src/run.rs
  - crates/cobaltite-plsql/tests/sessions.rs
  - crates/cobaltite-description/src/sql.rs
  - crates/cobaltite-description/src/sql/database.rs
  - crates/cobaltite-description/src/sql/to_database.rs
  - crates/cobaltite-interp/tests/sql/cases.rs
  - crates/cobaltite-java/src/CobolDatabase.java
  - crates/cobaltite-java/src/{lib,sql,plsql}.rs
  - crates/cobaltite-runtime/src/sql.rs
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
- 2026-12-26 17:55 → 18:00 (5 min) procobol-engineer
- 2026-12-26 18:02 → 18:03 (1 min) procobol-engineer
- 2026-12-26 18:37 → 19:49 (72 min) procobol-engineer

## Log

- 2026-12-26 16:15 pm: created from T0662.
4. onlyIn (CobolDatabase.java:2202) returns false for any compile error, not only PLS-00363: at JA16SJIS P(:E(1)) with IN in a block that does not compile that way gives NULL for a blank E(1) silently; refuse when the error is not PLS-00363. 5. At JA16SJIS a loop over blank elements is refused after the block though main ran it right when the loop covers all of them. 6. java.md (en/zh/ja): name the case IF ... THEN P(:E(1)) where the call does not run (NULL instead of the empty text, on main too).
- 2026-12-26 17:27 pm: dispatched, batch 282, code first without the box.
- 2026-12-26 17:31 procobol-engineer: started
- 2026-12-26 17:49 procobol-engineer: code, tests and docs written, nothing compiled or run (box off). Uncommitted in the worktree; patch C:/Users/lhttjdr/.cobaltite/patches/T0686.patch (base bcccd3e02, no new files). Progress 75: only the EC2 round, its corrections and the commit are left; estimate 15 to 30 min with the box, as earlier rounds of this kind in ec2.md took 12 to 26 min.
- 2026-12-26 18:00 procobol-engineer: the five points of the review written, nothing compiled or run (box off). Patch updated, with the new file crates/cobaltite-java/src/plsql.rs. Progress stays 75: the EC2 round is left. State blocked: needs EC2.
- 2026-12-26 18:03 procobol-engineer: second review done: the note only for a number as subscript (plsql.rs, java.md en/zh/ja, the test lists), CHARZ beside STRING (sql.rs) with tests of VARRAW, STRING, CHARZ and a fixed RAW. Patch updated. Not compiled or run. State blocked: needs EC2.
- 2026-12-26 19:20 procobol-engineer: passed: t0686, t0656, cases_of_plsql at Oracle, interp sql, plsql sessions; t0662 has one expectation of a new case (element-in-same-call, Java at AL32UTF8, a visible refusal with another text), corrected.
- 2026-12-26 19:20 procobol-engineer: running: workspace check, the suites without a database, then the whole oracle-test.sh once; commit expected about 19:45.
- 2026-12-26 19:49 procobol-engineer: committed 0a4b9362e. A first final run at 19:20 tested plain HEAD (ec2.sh hides a failing git add; drive C nearly full) and was thrown away.

## Result

Tested and measured on Oracle Database Free 23.26.4, AL32UTF8 and JA16SJIS: workspace check 0 warnings; plsql 23+1+19+4, description lib 81, interp sql 291, java sql 325 and descriptions 5, rules 3+29; whole oracle-test.sh 101+13+54+8, no failure.

For re-review (changed beyond compile fixes):

- As expected: gap, fewer, fewer-read, limit-raw, the loops, element-out-whole, -loop-first, -loop-if, -not-run.
- Different: `element-out-same-call` is NULL in Java, not refused: Oracle names the OUT argument (PLS-00363) beside the wrong type of the table. The IN side, new case `element-in-same-call`, is refused. java.md corrected; "Refused now, right on main" under 4 below no longer holds for it.
- `limit-text` in Java at AL32UTF8: the driver threw nothing and gave other bytes. CobolDatabase.java now refuses a table which the text only reads and which comes back changed (`onlyReadTable`, `sameElements`).
- Interpreter: LIMIT TO_NUMBER(...) was a false PLS-00438; `family_of` knows TO_NUMBER (run.rs, a case in cursors.toml).
- The interpreter refuses q'...' and P(A IN RAW) with an element of a RAW table; the tests expect these refusals.

What the code does:

- 1: interpreter (run.rs `bind_use`, `executed`): a table which the block only gives values goes in empty and gives back 1 to its last element, one only read is left. Answers (sql.rs `elements_before`, CobolSql `elementsBefore`): NULL before the last element of `sets` where the text only gives values. For arguments of a call the text does not tell, so the answer has to (docs, sql.md).
- 2: LIMIT ends INTO in `gives` (Rust and Java), but not as the name of a target (after INTO or a comma).
- 3: q'...' and nq'...' are read as Oracle has them in every quote reader of bind variables (`literal_end`, `quoteEnd`); it matters for dynamic SQL only, static is refused (`q_quotes_of_pro_cobol`). `words_at`, `wordsAt` and `withoutComments` are not changed. `:V.COUNT` left: refused visibly, and `:X.Y` is a qualified host variable. JDBC text tables at AL32UTF8: own task proposed. The line numbers of docs/unspecified-inventory.tsv are to be regenerated at the merge.
- 4: `onlyIn` is null for every error but PLS-00363, and `keepEmpty` refuses then.
  - **Refused now, right on main**: an empty element (RAW; texts at JA16SJIS) as an OUT or IN OUT argument where compiling fails without PLS-00363, as in `P(:E(1), :T)` with T whole of a package type (`element-out-same-call`). NULL was right there; for an IN parameter it was a silent wrong value.
  - Told by the error itself: with the whole table in another call, the errors should have PLS-00363 for the OUT argument beside that of the other call, and NULL stays (`element-out-whole`, to be checked). In the same call the error is only that the arguments are wrong, at the place of the call, which is the same for IN and OUT, so nothing tells.
- 5: `named` knows the elements of a loop which surely runs over them; those are not refused.
- 6: java.md names `IF ... THEN P(:E(1))` in three languages, with the case `element-out-not-run` of the t0662 test, and every other place where a call may not run. The translation prints a note for a static block (Translator::sql, plsql.rs; test `notes_an_element_of_a_call_which_may_not_run_6_10`), only for a number as subscript, and only for a table whose elements can be empty: no numbers, no RAW of a fixed length, no CHARF.
- Review 1: a LOOP after the END of a CASE is no END LOOP in `named`. Rust had no such reading; the new plsql.rs has the right one, with the text in its test.
- Review 5: both messages end with "refused after the block ran", checked in t0656 and t0662.
- The lists of functions which only read and of words which are no call moved from to_database.rs to cobaltite_runtime::sql, as the translation needs them too.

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
- t0656: `gap`, the element between two which get a value (NULL is inferred; also in GIVEN_TABLES 3 and sessions.rs); the interpreter beside the database for each block; the loops `2 .. 2` and with IF.
- t0662: `element-in-whole` and `element-out-same-call` (whether compiling gives PLS-00306), `element-out-whole` (whether PLS-00363 is among the errors), `element-out-loop-first`, `element-out-loop-if`, `element-out-not-run` (kept in run and at AL32UTF8, NULL in Java at JA16SJIS).

### Open

- Java at AL32UTF8, on main too: a text table which is only an IN argument, P(:T(1)), can come back from the driver as other bytes. Seen as U+FFFD and refused (`element-in-same-call`); bytes which happen to be characters would be taken silently. Not checked, as it needs a compilation for each such call; the proposed local table for such tables would remove it.

- Point 6 stays a silent difference of Java (local tables: RAW, texts at JA16SJIS), with a note at the translation (PM decision). Dynamic SQL gets no note, as its text is not known then.

## Notes for others

- PM: proposed tasks: text tables only read or named twice in Java at AL32UTF8 through a local table; the interpreter gives NULL (-1405) for a scalar empty text which the block only reads, where Oracle keeps it (T0662 case `read`); the interpreter refuses an element of a host table as an OUT or IN OUT argument of a procedure; an answer cannot set a placeholder of dynamic SQL by its name after one which is there twice (`set_by_dynamic_call`, visible refusal).

## Review

Reviewer, 2026-12-26, uncommitted diff on bcccd3e02, read only, nothing compiled. **RETURN** (small).

Confirmed, to fix:

1. CobolDatabase.java:3617 (`named`): `END` followed by `LOOP` is always read as END LOOP, but a CASE expression can end right before the LOOP of a header. `BEGIN WHILE X = CASE WHEN Y THEN 1 ELSE 2 END LOOP P(:V(1)); END LOOP; P(:V(3)); END;` with P OUT: the LOOP is not pushed, so P(:V(1)) counts as right in the block and 1 is in `sure`. Where the loop does not run, Oracle gives NULL for V(1), and Java keeps the old value silently; main refuses it. Rare, but it is a new silent wrong value. Fix: take the word after END as its own only if the construct which END closes is of that word; add the text to the `named` list of tests/sql.rs.
2. Point 6, decided: the note at translation time is missing. Place: `Translator::sql`, crates/cobaltite-java/src/sql.rs (after `s.map`), with `self.note(...)`, which has the position and is printed as `note:` by apps/cobaltite-cli/src/java.rs:107. Condition: Pro*COBOL, a static block, an element of a host table (`occurs`) as an argument of a call which does not surely run. Text: RAW at any database, texts at one in JA16SJIS (the set is not known at translation). cobaltite-java does not depend on cobaltite-description, so `gives` cannot be reused there. The text of dynamic SQL is not known then; java.md stays the only place for it. Needs a test of the note, and one that a call which surely runs gives none.
3. java.md (en 487, zh, ja) names only `IF ... THEN P(:E(1))`. `keepEmpty` (2130) does the same for every call which may not run: CASE, a WHILE loop with a number as subscript, a call after one which raises in a block with a handler, and an empty E(2) in `P(:E(1)); IF X THEN P(:E(3)); END IF`. Say "a call which does not run, as in IF".
4. New refusal of programs which run right on main, not said in Result or java.md: point 4 refuses, after the block, an empty element (RAW; texts at JA16SJIS) as an OUT or IN OUT argument where compiling gives another error than PLS-00363, e.g. `P(:E(1), :T)` with T whole of a package type. NULL was right there. As the brief asks, but the PM has to know, and only the IN side has a test (`element-in-whole`).
5. sql.rs `elements_before`, CobolSql `elementsBefore` and to_database.rs (test comment) say "measured ... T0686". Nothing of T0686 is measured yet: cite T0656 until the EC2 round.

Asked:

- Same rule in Rust and Java: yes. `only_given`/`onlyGiven`, LIMIT, q'...' and `elements_before` agree line by line, and the 13 texts are the same in both tests.
- "NULL before the last given element": measured for `:=`, INTO, USING OUT and an OUT parameter (docs/evidence/sql.md:1015, t0656). Only inferred for BULK COLLECT (in "To be checked") and for a gap between two given elements (`:V(3)` and `:V(1)`, GIVEN_TABLES 3), which is not in that list: add a block to t0656.
- Refused now, right on main: item 4 only. A description answer for a table without an indicator now ends with -1405 where it kept the value; that is Oracle's result.
- Refusal after the block told apart from one before it: only by the wording "what the block of PL/SQL leaves in". Neither message (CobolDatabase.java:2191, 2219) says that the block has run; the docs do. Suggested: "after the block ran" in both, checked in t0656 and t0662.

Compile errors: none found by reading (Rust and Java). Counts of `lines[..]` in tests/sql.rs (24, 26..31, 31..44, 19) are right.

Doubts:

- docs/unspecified-inventory.tsv line numbers are left for the merge; not checked whether a test reads them.
- FETCH Statement and "Text Literals" are cited by title, without a page ID.

No vendor compiler comparison, no dependency change, en/zh/ja changed together, no `#[test]` taken. No row of the compatibility tables was found that this changes.

### Second review (2026-12-26 18:02, reviewer, uncommitted, read only, nothing compiled)

**RETURN** (two small changes in the note). The five points of the first review are done: the CASE before LOOP with its text in the `named` test, the note, java.md in three languages, the refusal in Result and java.md with `element-out-same-call`, the comments cite T0656. `gap` and "refused after the block ran" are in too.

To fix:

1. The note appears for ordinary blocks where nothing is silently wrong. `FOR J IN 1 .. :N LOOP P(:E(J)); END LOOP` gets it (sql.rs test, plsql.rs `counts`). With an index as subscript `named` either knows that the loop runs over all of them, bounds in host variables too, and the result is right, or gives "not known", and `keepEmpty` (CobolDatabase.java:2130) refuses. The same for the EXIT case and every other subscript which is no number. The silent NULL needs a number as subscript. Fix: note only a place `:E(<number>)`. Move the two loop texts with `:E(J)` to the list without a note, and add one with `:E(1)` in such a loop to the list with one. java.md (en, zh, ja) has the same mistake: it lists every loop as a place of the unrefused difference; say "with a number as subscript".
2. The note misses CHARZ: `elements_which_may_become_null` (cobaltite-java/src/sql.rs) has STRING but not `ExternalType::CharZ`. Both end at the first LOW-VALUE (cobaltite-description/src/sql.rs:4126), so an element which begins with one is empty, and both go as a table of CHAR. Add it, with a test.

Checked:

- Missed calls: none found among IF, ELSIF, CASE, WHILE, handlers, subprograms, RETURN, GOTO, AND/OR, named arguments (`A => :E(1)`), functions in expressions, indicators. Not seen: a static block which begins with a label (`<<L>> BEGIN`) or a comment; rare.
- Notes which are too many but rare, no change needed: a plain `LOOP` whose first statement is the call, a call before the only RETURN. A block with a handler is common, but there the note is right: if P raises, Java gives NULL.
- Texts at AL32UTF8 get the note though nothing is wrong there; the set is not known at translation, and the text says JA16SJIS.
- Moved lists: the words of PLSQL_READ_ONLY and PLSQL_NO_CALL are the same as before in to_database.rs and as in CobolDatabase.java (compared sorted). No test keeps Java and Rust equal word for word; that was so before.
- Compile errors: none found by reading. Array sizes 20 and 27, and 20 lines of `named`, are right.

Follow-up, only a proposal (the refusal of `P(:E(1), :T)`):

- The direction can be asked: the column IN_OUT of the view ALL_ARGUMENTS, or DBMS_DESCRIBE.DESCRIBE_PROCEDURE. One query, only where compiling did not tell, so cheap at run time.
- It also tells OUT from IN OUT, which compiling cannot, so it could remove the refusals of T0656 for stored routines as well.
- Limits: stored routines only (the mode of a subprogram of the block is in its text); overloads, synonyms, the current schema and P@LINK have to be resolved, or stay refused.
- From memory, not from a page: no manual for the view or the package was found in reference/oracle (only precompiler guides name them). Fetch the Database Reference and PL/SQL Packages and Types Reference pages first.

### Final review (2026-12-26 19:50, reviewer, commit 0a4b9362e, only the changes since the second review)

**PASS**. The number as subscript and CHARZ of the second review are in (plsql.rs, sql.rs).

1. `P(:E(1), :T)`: OUT is NULL, IN is refused, by PLS-00363 in `onlyIn` (CobolDatabase.java:2199-2215); java.md says so in three languages, both cases are in t0662.
2. `onlyReadTable`, `sameElements` (CobolDatabase.java:2218-2236, called at 2531): no right program found which it refuses. It runs only where the text cannot give the table a value; there run leaves the elements, so another value is always wrong. Empty text and NULL count as equal, numbers are compared by value.
3. `family_of` for TO_NUMBER (run.rs:2023): right. A user function or a variable of that name comes first. TO_NUMBER is now also known in the other type checks, where Oracle has a NUMBER too; only the LIMIT case has a test.

Not blocking:

- `onlyReadTable` refuses after the block ran, and does not say it as the two other messages do.
- Result, "What the code does" 4, still says that `element-out-same-call` is refused; the re-review part above it corrects that.
- Open point of the author, on main too: a text table as an IN argument at AL32UTF8 can come back as other characters without a sign. `sameElements` does not see it (PERHAPS, not NOT). A silent wrong value: needs a task of high priority.
- 2026-12-26 20:39 pm: merged with batch 282, main bb79e92c7.
