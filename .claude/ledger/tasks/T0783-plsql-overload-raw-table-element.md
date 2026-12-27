---
id: T0783
title: PL/SQL interpreter - a call of an overloaded procedure with an element of a RAW table gives a false PLS-00306
state: running
priority: medium
owner: procobol-engineer
size: S
estimate_h: 1.0
actual_min: 70
progress: 95
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: [T0752]
claims: [PL/SQL interpreter overload resolution]
commits: [a07a38591]
---

## Brief

The PL/SQL interpreter refuses the call (PLS-00306), Oracle Database takes it. The t0656 Oracle test pins the interpreter's answer as a known gap (commit 51d8efcdb). Settle the rule from the PL/SQL Language Reference (overloading, conversion of the element's type), fix it, and change that expectation to Oracle's answer.

## Time

- 2026-12-27 04:05 → 04:10 procobol-engineer (5 min)

- 2026-12-27 04:11 → 04:41, 08:02 → 08:10 procobol-engineer (10 min, share of one session with T0795)

- 2026-12-27 08:14 → 08:24 procobol-engineer (2 min, share of one session with T0795)

- 2026-12-27 08:27 → 08:28 procobol-engineer (3 min)

- 2026-12-27 09:31 → 11:35 procobol-engineer (50 min, share of one session with T0767, T0784, T0795, T0808)

## Log

- 2026-12-27 02:46 pm: created from the report of T0752.

- 2026-12-27 04:05 pm: dispatched, code first (box off).

- 2026-12-27 04:10 procobol-engineer: written, not compiled or run: `patches/T0783.patch`, after T0767 and T0784. Blocked: needs EC2.

- 2026-12-27 08:10 procobol-engineer: the review findings written, not compiled or run; `patches/T0783.patch` replaced, after T0767-T0784-r284.patch (checked). Blocked: needs EC2.

- 2026-12-27 08:24 procobol-engineer: NULL for an OUT RAW or IN OUT ROWID gives PLS-00363 only, with a case; not compiled or run; patch replaced. Blocked: needs EC2.

- 2026-12-27 08:28 procobol-engineer: `target_text` gives NULL; both patches refreshed and checked in order; not compiled or run. Blocked: needs EC2.

- 2026-12-27 11:35 procobol-engineer: measured at both databases, the choice of overloads rewritten by it, committed (a07a38591); green, Oracle included.

## Result

Cause: the overload resolution took the type of an element from its family, in which a RAW and a ROWID are texts, a PLS_INTEGER a NUMBER, a TIMESTAMP a DATE. Now by the declaration (LR 19, ch. 8, "Overloaded Subprograms"), also for fields of records and values of functions, HEXTORAW and UTL_RAW.
- PLS_INTEGER and TIMESTAMP elements chose the overload of NUMBER and DATE without a message: wrong results, now right.
- RAW and ROWID convert to a text and back (User's Guide 10.2, Table 3-1); cursor variables choose their overload.
- A name with one subprogram is not resolved by ranks at run time: P(A RAW) and P(A VARCHAR2) with a RAW were refused.
- A parameter or a function value of RAW had a length of 1 byte (ORA-06502 for more); now 32767.
- An IN parameter whose argument is converted is a copy of its own type, no alias of the argument.

The t0656 test: `in` of RAW gives what Oracle gives; the overloaded OUT and IN OUT stop at "an OUT or IN OUT argument which is a part of a record or a collection", as texts and numbers do. That refusal is not lifted here.

To run: `cargo check --locked --workspace --tests`; `-p cobaltite-plsql`; `-p cobaltite-interp` (sql); Oracle: the unit test of `-p cobaltite-description` (feature oracle) which runs the cases of cobaltite-plsql in src/sql/oracle.rs (the new cases of overloads.toml at the database: none is measured), `a_host_table_which_a_block_only_gives_values_t0656`, the program overload.

Open, by reading only:
- A parameter of CHAR has a length of 1: P('abc') for P(X CHAR) would be ORA-06502.
- An argument whose type the interpreter does not know (CASE) finds no overload: a false PLS-00306.
- A text with overloads of CLOB and NUMBER chooses NUMBER.

### The choice of overloads (a07a38591), for the review

1. Measured at AL32UTF8 and JA16SJIS, the same in both: 13 types of parameter with 17 arguments, each type alone, each pair, and each pair with a second parameter (1989 calls); pairs of overloads with two parameters of 6 types (30870 calls). Probes: patches/T0795-probe-3.sql and -4.sql; data: crates/cobaltite-plsql/tests/measured/overloads-one.txt and overloads-two.txt.
2. Rule (`fit`, `resolve_overload` in run.rs): the families are the numbers (PLS_INTEGER too); the texts with RAW and ROWID; DATE, TIMESTAMP, TIMESTAMP WITH TIME ZONE, the intervals, CLOB, BLOB and BOOLEAN each alone. Overloads without a conversion to another family go first. If those left differ in more than NUMBER against PLS_INTEGER: PLS-00307. Otherwise PLS_INTEGER for a PLS_INTEGER, NUMBER for all else.
3. Where it may differ from the manual (LR 19, ch. 8 says only "data type family" and that more than one match is PLS-00307): RAW and ROWID count as texts, so RAW against VARCHAR2 is PLS-00307; a DATE for a TIMESTAMP is a conversion to another family, so P(D, 1) with (TIMESTAMP, NUMBER) and (TIMESTAMP, VARCHAR2) is PLS-00307. The second replaces point 1 under "After the review" of T0795.
4. Assumed, not measured: BINARY_FLOAT and BINARY_DOUBLE as NUMBER; TIMESTAMP WITH LOCAL TIME ZONE as the other datetimes; more than two overloads or parameters.
5. Tests: tests/overloads.rs compares every measured call; 47 are listed there as not yet (CLOB to a text, RAW to BLOB and back, an interval from a text), which are refused. The cases of overloads.toml run at both databases.

The statements above that nothing is measured, and the list "Open, by reading only", are settled by this and by T0795.

### Review

2026-12-27 04:14 cobaltite-reviewer, by reading only; nothing compiled or run. **RETURNED** (line numbers of run.rs: the worktree with T0795 in it)

Confirmed by reading:
1. A real PLS-00306 is lost, and a wrong value runs. `called()` (run.rs:3118) says that the compilation has checked the types of a single subprogram. It has not for RAW and ROWID: the check in `user_call` (run.rs:3499-3508) compares families, and there both are texts. Before the patch the ranks at run time stopped these calls ("which the compilation refuses"); now they run:
   - `P(X NUMBER)` with `R RAW(4) := '12'`: P gets the number 12. `P(X DATE)` with a RAW: its hexadecimal characters are read as a date.
   - `P(X ROWID)` with a RAW: P gets the characters. `raw_rowid_mismatch` (run.rs:2146) records PLS-00382 for this as an assignment, measured; the check uses it only for cursor variables.
   - `P(X RAW)` with `P(1)` or a DATE: ORA-06502 "raw variable length too long" (run.rs:7340), which WHEN OTHERS catches, so the block goes on.
   User's Guide 10.2, Table 3-1 has no conversion of RAW to NUMBER, DATE or UROWID, nor of NUMBER or DATE to RAW. To do: tell PLS-00306 in `user_call` by the declared types, for IN and for OUT / IN OUT, so that nothing runs. The sentence "each argument is converted as in an assignment" in docs/evidence/plsql.md (en, zh, ja) then needs this limit.
2. No test for a single subprogram with a type which does not convert (the calls of 1), and none for copy against alias: "a RAW goes into a parameter of VARCHAR2" checks the value only. Needed: a subprogram which changes the outer variable and then reads its IN parameter, for one converted argument and one not converted.
3. Minor: `unconstrained` (run.rs:9416) stands between the doc comment of `call_subprogram` and that function, and has taken the comment.

In order: the order of the types and PLS-00307 against LR 19, ch. 8; INTEGER stays NUMBER; elements, fields and function values rank as variables do; the copy of a converted IN; en, zh and ja changed alike.

For the round to measure, no reason to return: the nine new cases, above all PLS-00307 for a text with RAW and NUMBER (it chose NUMBER before), and the calls of 1.

Older than the patch, not required here: BINARY_FLOAT and BINARY_DOUBLE rank as NUMBER, though LR 19 gives them an order of their own; RAW and BLOB have no rank, though Table 3-1 seems to convert them (its columns are hard to read in the extracted text).

### After the review

1. `user_call` tells PLS-00306 by the declared types for RAW and ROWID (`binary_mismatch`), IN and, in both directions, OUT and IN OUT; nothing runs. The sentence in docs/evidence/plsql.md (en, zh, ja) has the limit.
2. Four cases in overloads.toml: RAW to NUMBER, DATE, ROWID; a number, a date, a ROWID to RAW; OUT and IN OUT; copy against alias.
3. `unconstrained` stands before the doc comment of `call_subprogram`.

The three points under "Open, by reading only" are T0795. Seen, not changed: `NUMBER := raw variable` is not PLS-00382 yet; CLOB to VARCHAR2 is refused in an assignment, though Table 3-1 allows it.

### Review, second round

2026-12-27 08:14 cobaltite-reviewer, the three findings only, by reading; nothing compiled or run. **PASS**, on condition of the runs in Result.

- 1: `binary_mismatch` in `user_call` gives PLS-00306 at compile time, IN, and both directions for OUT and IN OUT; the limit is in plsql.md, equal in en, zh and ja.
- 2: the four cases reach the place, with a WHEN OTHERS which must not catch them; copy against alias is told by the value after the change of the outer variable.
- 3: the comment is back at `call_subprogram`.

Small, new, to correct with T0795: a literal NULL for an OUT or IN OUT parameter of RAW or ROWID gets a PLS-00306 besides its PLS-00363, as `match_rank(Raw, Null)` is None in the direction parameter to argument. Leave out `MatchType::Null` in `binary_mismatch`, with a case.

For the round to measure: all new cases of overloads.toml.

The small point of the second round is done: `binary_mismatch` leaves out NULL.

### Review, third round

2026-12-27 08:27 cobaltite-reviewer, only the change for NULL, by reading; nothing compiled or run. **RETURNED**, for one line.

- `binary_mismatch` leaves out NULL: right, only PLS-00363 is left.
- The new case cannot pass: it expects "expression 'NULL'", but `argument_show` gives NULL to `target_text` (run.rs:637), whose last arm is "?": the message is "expression '?' cannot be used as an assignment target". Give NULL its text there. How Oracle writes it is not measured: the case tells in the round.

PLS-00363 of NULL: the text is not measured. PLS-00438 shows NULL with a blank before it (`limit_text`, measured), so PLS-00363 may too: `patches/T0795-probe.sql` tells it at both databases, before the case is taken as right. Still `?` in the message, and in the same probe: a sign, TRUE and FALSE, NOT, a call, CASE, CAST, IS NULL, IS NAN, IS INFINITE, BETWEEN, LIKE, IN, literals of DATE, TIMESTAMP and INTERVAL, EXTRACT, SQL%ROWCOUNT and SQL%FOUND. Not in the probe: AT TIME ZONE, attributes of a named cursor, SQL%BULK_ROWCOUNT and SQL%BULK_EXCEPTIONS.

### Review of the commit

2026-12-27 11:10 cobaltite-reviewer, a07a38591, only the text ' NULL', by reading. **PASS** for it: the cases expect "expression ' NULL'", as measured, and the text is given in the same commit. Not looked at: the choice of overloads by the measured tables (tests/measured, overloads.rs), which is new since the last review.

### Review of the overload choice

2026-12-27 11:38 cobaltite-reviewer, a07a38591, by reading; nothing compiled or run. **RETURNED**, two points.

1. **What was not measured is accepted by analogy, and one case goes against the manual.** `match_type_of_type` (run.rs) takes BINARY_FLOAT and BINARY_DOUBLE as NUMBER ("Not measured in overloads of their own"). With `P(X NUMBER)` and `P(X BINARY_DOUBLE)` each call has the same types and rank, so it is PLS-00307, `P(1d)` too. LR 19, ch. 8, "Formal Parameters that Differ Only in Numeric Data Type", gives the order PLS_INTEGER, NUMBER, BINARY_FLOAT, BINARY_DOUBLE, takes the first match, and recommends such overloads. The mapping is older than this commit. Also by analogy in `fit`: TIMESTAMP WITH LOCAL TIME ZONE, INTERVAL YEAR TO MONTH (to and from a text), NCLOB. Measure them at both databases and add them to the tables, or refuse an overloaded call where one decides, with a case for each. No case has an overload with any of them.
2. **plsql.md (en, zh, ja) says of the choice that "The manual has only" the data type family and PLS-00307.** It has the order of the numeric types too (the section above). Correct it, and say what holds for types outside the thirteen; now it is silent.

In order: the tables are complete for what they name (117 rows of 17 arguments, 630 of 49, counted by the test), and described in the three languages alike; `not_yet` in tests/overloads.rs lets through only the conversions which are refused; the rule in `resolve_overload` agrees with the text. Not measured, and not said: three or more overloads.

## Notes for others
- 2026-12-27 08:01 pm: paused at 04:41 by the usage limit; begun work is in the worktree.
