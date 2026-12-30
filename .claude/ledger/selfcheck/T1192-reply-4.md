# T1192, reply to round 4 and code review 1: written, NOT YET RUN in the pool, not committed
Worktree koopa-rs-t1192-passwords on b3038e6fc; the same as ~/.cobaltite/patches/T1192-wip.patch. It replaces reply-2 and reply-3.

## Round 4
- The unit is the whole text (`is_open` of rows.rs, `isOpen` in Java): a literal or a value with a clause, a variable of Transact-SQL with such a name, a function or procedure of the rows, any sp_... or xp_... which is not `harmless`, or a text or procedure which is executed and not known: then each literal and each host variable of the whole text is hidden. A clause (`PASSWORD = 'p'`) alone tells its value, and only that is hidden.
- Narrow form as before: one plain statement, or the query of a cursor, with nothing of this in it.
- Taken out: following a password through statements, assignments, functions, sp_ names and parameters, places of arguments in the rows. rows.rs has 494 lines (702 at b3038e6fc, 944 in round 3). Lists left: the rows (clauses, functions, 9 procedures without sp_, variables), 30 `harmless` procedures (what may be shown), the words of other statements for the narrow form.
- xp_... covered; `DBMS_SQL.BIND_VARIABLE` in another block is a limit in the guide.
- 341 texts of the reviewer: only `SELECT A FROM T AS OPEN WHERE PASSWORD = 'zzz'` is hidden without need (accepted).

## Code review 1
1. `in_values(text, executed text, values)` is the one function for values, used by the record and by `find_answer`, in Rust and Java. Executed text with a password or known in part: all hidden, also by descriptor and SQLDA. The two places which show a value are in the design page. Test: values_given_to_a_statement_with_a_password_are_not_shown.
2. One set of spaces and letters; U+0085, U+00A0, U+3000, VT, FF, a circled number and plane 2 are in the combinations. Log: rust-against-java.log.
3. One pass; depth 12, below it hidden whole. 1 MB of 30 kinds, as statement and value, in both tests.
4. Lines of T1192-code.tsv corrected; FETCH, CLOSE and cursor variables go through short / shortly. rows.txt line 2 corrected.
- Doubt (COPY, REPLACE): the whole statement has the token which is put in, so it hides it; and each literal of a part with changed words is hidden if the whole has a password. Test: a_password_which_copy_or_replace_brings_is_not_shown.

## Found beside it
- A connection string with PWD= given to a procedure of the program was shown: row `assigned PWD`.
- Whether a value has a password was asked of the shown value; now of the value as it is (`Seen::has_secret`).

## Expectations changed in tests which are on main
- core: passwords_in_host_variables_of_dynamic_statements, passwords_of_statements_of_oracle_and_what_is_none (what is joined beside a password), passwords_of_connect_bcj1764777205979 and passwords_in_host_variables_of_connect_bcj1764777205979 (`'PWD=x'` in a SELECT is hidden).
- interp: passwords_of_statements_of_oracle_are_not_shown (the user's name in a block).

## Run here
Reader alone 16 of 16; Rust against Java the same; docs tests 11 of 11; `cargo check --tests` of cobaltite-interp, -java, -semantics, -cli without warnings.

## Not run with this code
interp, Java, json, graph, precheck, golden, Oracle. Commands:
1. `cd /home/demo/Workspaces/koopa-rs-t1192-passwords && git add -A && git commit`, message "Passwords of SQL Server and Db2: in doubt a value is hidden", trailer Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
2. `/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1192-passwords 'tools/dev/precheck.sh b3038e6fc; cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test descriptions; cargo test --locked --no-fail-fast -p cobaltite-interp --test sql password; cargo test --locked --no-fail-fast -p cobaltite-cli --test graph --test json'`, output to selfcheck/T1192-logs/precheck.log
3. Green: `python3 -I gate.py submit T1192 design T1192-author "small: <sha>, round 4 and code review 1 answered (selfcheck/T1192-reply-4.md)"`. Red: amend first.
