---
id: T0795
title: PL/SQL interpreter - CHAR parameters of length 1, CASE as an argument of an overloaded name, a text with CLOB and NUMBER overloads
state: merged
priority: medium
owner: procobol-engineer
size: S
estimate_h: 0.8
actual_min: 94
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: [T0783]
claims: [PL/SQL interpreter argument types]
commits: [4b7880064, 57f0f7121]
---

## Brief

By reading only: (1) a CHAR parameter has length 1, so P('abc') would be ORA-06502; (2) a CASE as argument of an overloaded name gives a false PLS-00306; (3) a text with overloads of CLOB and NUMBER silently chooses NUMBER. Settle each from the PL/SQL Language Reference, fix, cases in overloads.toml.

## Time

- 2026-12-27 04:11 → 04:41 (usage limit) procobol-engineer

- 2026-12-27 08:02 → 08:10 procobol-engineer (share of one session with T0783; actual_min is an estimate of the share)

- 2026-12-27 08:14 → 08:24 procobol-engineer (share of one session with T0783)

- 2026-12-27 09:31 → 11:35 procobol-engineer (50 min, share of one session with T0767, T0783, T0784, T0808)

## Log

- 2026-12-27 04:11 pm: created from the report of T0783 and dispatched, code first.

- 2026-12-27 08:10 procobol-engineer: written, not compiled or run: `patches/T0795.patch`, after T0783.patch (checked, in both worktrees' order). Blocked: needs EC2.

- 2026-12-27 08:24 procobol-engineer: review findings 1 to 6 written, not compiled or run; `patches/T0795.patch` replaced (applies after T0767-T0784-r284.patch and T0783.patch, checked). Blocked: needs EC2.

- 2026-12-27 11:35 procobol-engineer: the three points of the review of UPL001 done, tip 57f0f7121; green, Oracle included.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

- CHAR and NCHAR parameters and function values have no length of their own (LR 19, ch. 14, "Formal Parameter Declaration"): IN and RETURN that of the value, OUT and IN OUT that of the argument. An OUT or IN OUT argument of another type is refused before anything runs, as no manual tells the length.
- A CASE has the type of its results, NULL aside; with different types, as an argument of an overloaded name, it is refused instead of a false PLS-00306.
- A text converts to CLOB: with CLOB and NUMBER PLS-00307, with CLOB and VARCHAR2 VARCHAR2, with CLOB and BLOB CLOB.
- Example 8-34 of LR 19: where the best overload converts to another family and another one matches, PLS-00307 (`P('1', '2')`).

Programs which ran and now stop: the calls of the last two points, and OUT CHAR with another type.

To run, for T0783 too: check of the workspace; `-p cobaltite-plsql`; `-p cobaltite-interp` (sql); `manual_pages`; Oracle: the unit test of cobaltite-description which runs the cases of overloads.toml (none of the new ones is measured; the `refused` ones do not go to Oracle), `a_host_table_which_a_block_only_gives_values_t0656`.

### Review

2026-12-27 08:14 cobaltite-reviewer, by reading only; nothing compiled or run. **RETURNED**

1. **Valid calls may stop: a conversion within the datetimes counts as one to another family** (`resolve_overload`, `converts`). Only PLS_INTEGER and NUMBER are excepted, so a DATE for a TIMESTAMP sets `best_converts`. `P(X TIMESTAMP, Y NUMBER)` and `P(X TIMESTAMP, Y VARCHAR2)` with `P(D, 1)`, D a DATE: before, the first (sums 2 and 3); now PLS-00307. The rule in the comment and in plsql.md is "converts an argument to another family", and plsql.md has DATE to TIMESTAMP as within its family. Except the datetimes, or measure this call and write the rule as measured. No case has it.
2. **CHAR and VARCHAR2 parameters which are an alias keep the type of the argument: a silent wrong result** (`same` in `call_subprogram_at`; older than the patch, but this task is about CHAR parameters, and an expression as argument now gives the other answer). `V VARCHAR2(5) := 'a'; P(X CHAR)` with `IF X = 'a  '`: X is V, a VARCHAR2, not padded; `P('a')` or `P(V || '')` is padded. The other way round, a CHAR variable for `P(X VARCHAR2)` is compared padded. A copy where one is CHAR/NCHAR and the other is not; cases for both.
3. **What is measured is said in two ways**: the comment of `passed` says that IN CHAR is measured, plsql.md (en, zh, ja) "by the manual, not measured yet". The test which the comment names has not been green yet.
4. **The refusal of OUT CHAR with another type says "no manual tells", but no search is recorded**; docs/evidence/README.md needs it, or the entry in plsql.md the places searched. It stops programs which ran (a VARCHAR2 variable, or a host variable with PICX=VARCHAR2, for a local or stored `X OUT CHAR`): the user guide has to say who, the message and the way out. A CHARF host variable is not hit.
5. **Wrong chapter**: "Formal Parameter Declaration" is in chapter 13 of LR 19 (E96448-09), not 14 (that is LR 23): run.rs comments, the cases, plsql.md in three languages.
6. Test missing: `P('1', 2)`, the fourth call of Example 8-34, also PLS-00307; it chose (NUMBER, NUMBER) before.

Not blocking: `Unknown` is given also where only one overload takes the number of arguments, so `P(X NUMBER)`, `P(X NUMBER, Y NUMBER)` with a CASE of two types is refused though only one can be meant (before a false PLS-00306, so nothing is lost). After another compile error the same call still adds a PLS-00306 which is not known to be right.

In order: Example 8-34 as the four calls of the manual have it, `('1', '2')` and `('1', 2)` ambiguous; the choices measured before (1, 1.5, '1' with PLS_INTEGER and NUMBER, a DATE with VARCHAR2) unchanged; a CASE by its results; CLOB; the length by the value for IN and RETURN, by the argument for OUT and IN OUT; en, zh and ja equal.

For the round to measure, no reason to return: every new case except the two `refused`.

### After the review

1. Datetimes are one family, as the numbers are (`converts`); case P(D, 1) and P(D, 'a').
2. An IN argument of VARCHAR2 for CHAR, or the reverse, is a copy; a case for each.
3. The comment of `passed` and plsql.md both say "by the manual, not measured yet".
4. OUT CHAR: searched in the manuals and on the web, no page tells the length. Record in docs/evidence/plsql.md, section plsql-char-parameters; the guide (interpreters.md) has who is hit, the message, two examples and what to do, each en, zh, ja. Test `a_char_out_parameter_of_another_type_in_the_guide` (cobaltite-interp) runs the examples of the three guides; in NOT_YET of Java.
5. Chapter 13. 6. `P('1', 2)` is in the case of Example 8-34.

Left as the review has them (not blocking): a CASE of two types where only one overload takes the number of arguments; PLS-00306 after another error.

Next start, besides the list above: `patches/T0795-probe.sql` at both databases (one minute; the command is in it). It measures the length of OUT CHAR and IN OUT CHAR, so that the refusal could become `measured`: a decision for the pm.

### Review, second round

2026-12-27 08:27 cobaltite-reviewer, the rework only, by reading; nothing compiled or run. **PASS**, on condition of the runs in Result, after T0783 has its one line.

- 1: the datetimes are one family in `converts`, as the numbers; `P(D, 1)` and `P(D, 'a')` are a case.
- 2: an IN argument is an alias only where both or neither are CHAR or NCHAR; a case for each direction, which tells padded from nonpadded.
- 3, 5, 6: "not measured yet" in both places, chapter 13, `P('1', 2)`.
- 4: the search is recorded, and the guide has who, the message and the way out in three languages; its test runs both examples of each guide with both PICX, checks the quoted message, and CALL of a stored procedure. The plain refusal is right until UTP030.

### Review of the commits, UPL001

2026-12-27 11:10 cobaltite-reviewer, 4b7880064 to 404384680 and 7932f294f, only UPL001, by reading; nothing compiled or run. **RETURNED** for point 2; point 1 is about which commit is taken.

1. **7932f294f does not compile**: in FORALL of run.rs the line `let mut total = 0u64;` is lost, and `total` is used below; the same in 161caf4e3 and 5da5701e2. The branch tip 404384680 (4b7880064, bcc5b87cf) has the line and is otherwise equal. Batch the tip, not 7932f294f.
2. **`measured` gives an unmeasured length where the argument is itself a parameter without a length.** `V VARCHAR2(10); PROCEDURE GIVE(X OUT CHAR) IS BEGIN X := 'AB'; END; PROCEDURE O(Y OUT VARCHAR2) IS BEGIN GIVE(Y); END; BEGIN O(V); END;`: Y has the size 32767 here (`data_type` without a size), so X is padded to 32767, and giving Y back to V raises ORA-06502. No probe has this call, and the notice says that the value is the one of Oracle. The same for NVARCHAR2 and IN OUT. Measure it at both databases and do as measured, or refuse such an argument at `measured` too, with a case. The docs then need the row or the limit.
3. Small, with point 2: no test has a value longer than the argument (`X := 'abcdef'` for a VARCHAR2(5), ORA-06502 at the assignment by the code). `T0795-probe.sql` asks it; take its answer as a case.

In order, by reading:
- The level goes from the policy of the source over `sql_levels` (USQ and UPL) to `Database::out_char` before each statement, through `Logged`, to the options of the interpreter; without it the default refuses. In Java the database decides, and a program with `plsql = "interpreter"` is not translated; `Unspecified.java` has the three rows, and the test is in NOT_YET with its reason.
- Default and `measured` are tested at the place (block, CALL of a stored procedure, host variable, VARCHAR2 of the block), an argument which is no text at both levels; `unguaranteed` in the registry only, where it refuses.
- Shorter values, OUT as NULL at first, IN OUT padded on entry, bytes and characters: tested, and compared with both databases.
- Registry, inventory (666 rows: 58, 7 and 601), counts (177, 14 points) and the guide agree in en, zh and ja. That `plsql = "database"` is no way out for a host variable is now right in the guide.

### After the review of the commits

1. 7932f294f, 161caf4e3 and 5da5701e2 are not on the branch: it is a07a38591, 4b7880064, bcc5b87cf, 57f0f7121, and each of the four compiles and is green. The tip 404384680 is replaced by 57f0f7121, which has points 2 and 3.
2. Measured at both databases (patches/T0795-probe-5.sql, -6.sql, -7.sql): a parameter OUT or IN OUT of a text without a length, VARCHAR2 and NVARCHAR2 too, has the length of its argument; an argument which is such a parameter itself passes on the length of its own argument, also between stored procedures. In the example of the review X is 10 long, no ORA-06502. For VARCHAR2 and NVARCHAR2 this holds at the default, as nothing is padded; OUT CHAR for another text stays UPL001.
3. A longer value is ORA-06502 at the assignment in the subprogram, which its handler can take.

Tests: two cases in overloads.toml; `the_length_of_a_char_parameter_out` in sessions.rs, both levels; `the_length_of_a_char_parameter_out_upl001` compares 144 blocks (4 arguments, 3 types between, CHAR and NCHAR, OUT and IN OUT, 3 values) with each database. Docs: docs/evidence/plsql.md and docs/unspecified-behaviour.md, en, zh, ja.

Runs: on 57f0f7121, check of the workspace 0 warnings, plsql, rules, description, interp sql 306/306, the cases and UPL001 at both databases, cli oracle upl001 and t0656. The whole cli oracle file (65/65) and the whole description suite with Oracle (104 and 14) ran on 404384680, before points 2 and 3.

### Review of the reworked commits

2026-12-27 11:38 cobaltite-reviewer, 4b7880064 and 57f0f7121, by reading; nothing compiled or run. **PASS**, on condition of the runs of the round.

- The three returned points are closed: the commits which failed are not on the branch; a parameter OUT or IN OUT of a text without a length takes the length of its own argument and passes it on (code, cases, sessions.rs at both levels, 144 blocks compared with each database in oracle.rs); the longer value has a case and is in the docs, alike in en, zh and ja.

Small, no reason to return:
- "also between stored subprograms" was measured (T0795-probe-5.sql), but no test passes such a parameter from one stored subprogram to another.
- A CASE with results of different types as an argument of an overloaded name: where the block has another error before it, `user_call` adds a PLS-00306 for this call, which may be valid (`Err(ResolveError::NoMatch | ResolveError::Unknown)`). Better no message of its own there.

## Notes for others
- 2026-12-27 08:01 pm: paused at 04:41 by the usage limit; begun work is in the worktree.
- 2026-12-27 08:24 pm: decided: after T0795-probe.sql ran at both databases, the OUT CHAR length becomes UTP030 (refuse by default, measured = the length of the probe if both agree), run and Java, tests at both levels.
