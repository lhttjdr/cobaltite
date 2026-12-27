---
id: T0765
title: Pro*COBOL Java - a read-only CHARF that ends in half a character is a VARCHAR2 in the block, so PL/SQL does not compare it blank-padded as run does
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.6
actual_min: 22
progress: 100
commits: [51d8efcdb]
depends: [T0757]
---

## Brief

From T0752 (Open). A silently different result. Pass it as an IN CHAR parameter (measured: the bytes stay). Tests at both character sets, against run. Worktree koopa-rs-t0686-given-tables, patch T0765.patch.

## Time

- 2026-12-26 20:43 → 20:47 procobol-engineer
- 2026-12-26 20:47 → 20:49 procobol-engineer (T0757, the point of the review; counted there)

- 2026-12-27 00:46 → 02:43 procobol-engineer (18 min, share of one session, set by the pm)

## Log

- 2026-12-26 20:43 pm: created from the report of T0752.
- 2026-12-26 20:47 procobol-engineer: code, tests and docs written, nothing compiled or run; progress 80 (code first, tests in the next round).
- 2026-12-27 02:42 procobol-engineer: one commit 51d8efcdb for T0752 T0737 T0711 T0757 T0765 T0766 T0769 T0776: only the whole tree was tested, not each task alone. Unit suites 173 binaries, golden full 3/3, NIST samples (run, Java), check 0 warnings (with the feature oracle too). Oracle at both sets: whole suite, then 14 affected tests again after the last fix. after the review: CobolSql refused half a character in a block before the code of this task; now it lets it through, and at JA16SJIS it goes in as RAW (InBytes).

- 2026-12-27 02:55 pm: reviewed PASS and joined in branch batch283 (44211597d); Spot took the box 4 minutes into the full test. Waits for the full test of the next round (batch 284).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Patch `C:/Users/lhttjdr/.cobaltite/patches/T0765.patch`, on bb79e92c7 + T0752.patch + T0757.patch (the three give the worktree exactly).

- CobolDatabase.java: a CHARF host variable which the block only reads and which ends with an incomplete character is a parameter `IN CHAR` of the local procedure COBALTITE_RB (`isParameter` of `wrapped`); the variable outside stays a VARCHAR2 and gives the bytes back.
- Such a block has one line more in FORMAT_CALL_STACK, as one with RETURN; ORA-06512 of the call is taken out. In java.md.
- No page cited for the first point says that a parameter keeps the bytes: it rests on the probe of T0752.

To run in the next round (not compiled, not run):

1. `cargo test --locked --no-fail-fast -p cobaltite-java --test sql raw_route_host_tables_of_blocks_t0358`
2. `tools/oracle-test.sh`, both databases, by name: `a_charf_which_ends_with_an_incomplete_character_in_a_block_guid_c6e97cc3` (new cases compared, compared-varchar2, compared-sql, compared-return, raise), `a_block_without_return_has_the_call_stack_of_run`.

Not measured before: the comparison itself, in PL/SQL and in SQL (compared-sql), and the call stack of the wrap as it is now.
- 2026-12-26 20:50 pm: patch in review.

### Review

2026-12-26 20:52 cobaltite-reviewer, by reading only, nothing compiled or run. **PASS**, on condition that the runs of the Result pass at both databases.

- Right as read: the parameter hides the outer variable of the same name, is there only where `gives` is NOT, and takes its length from the value, so no limit of 2000 or 4000 bytes is written into the block. Tables are filled inside the procedure and copied back outside. RETURN and the parameter share one procedure. ORA-06512 of the call is taken out, and the prefix of the columns has the parameter list.
- The tests tell the two comparisons apart: without blank padding, compared and compared-return give 2 for 1, and compared-sql 0 for 1; compared-varchar2 is the opposite case.
- Doubts, no defect shown:
  1. A CHARF of more than 4000 bytes in a statement of SQL which makes a longer text (`widened`, CobolDatabase.java) is `NVL(Q1, :e)` there, and with `direct` a bind of the client. NVL of character data is a VARCHAR2, so a comparison with a CHAR in the same statement may not be blank-padded, unlike run. It concerns every such CHARF, not only one with half a character, and the NVL is not from this patch. To measure: `SELECT COUNT(*) INTO :N FROM DUAL WHERE :NM = C AND LENGTH(:NM || 'X') > 0`, NM of 4001 bytes.
  2. No Oracle case has a value of more than 2000 bytes (in SQL) with half a character, two such variables, or one with a host table; only the unit test has two parameters, and it compares the text.
- 2026-12-26 20:52 pm: review PASS; waits for the EC2 round. Author adds one Oracle case with two variables, one value over 2000 bytes, and a host table; doubt 1 is T0767.
- 2026-12-26 20:59 procobol-engineer: Oracle cases "two" (PL/SQL) and "two-sql" added to `a_charf_which_ends_with_an_incomplete_character_in_a_block_guid_c6e97cc3`: two PIC X(2500) with half a character at the end and a host table which the block reads and gives. T0765.patch refreshed, after the new T0757.patch; nothing compiled or run. To run: the plan of the Result. Not measured: whether SQL compares a CHAR of more than 2000 bytes at all ("two-sql"); if not, the case shows it at run too and the expected text has to change.

### Review, the Oracle cases "two" and "two-sql"

2026-12-26 21:02 cobaltite-reviewer, T0765.patch of 20:55, by reading only. **PASS**, on condition that the runs pass at both databases.

- "two" has two such variables, one of 2500 bytes, and a host table which goes in and comes back; the expected N 2507, T1 0007, T2 0001 are right. Without blank padding T2 would be 0000.
- "two-sql" rests on what is not measured. The manual gives only sizes: a CHAR has at most 32,767 bytes in PL/SQL and 2,000 in SQL (PL/SQL Language Reference 19, 3, the table of maximum sizes); it does not say how SQL compares a longer one. If the case fails: with the same output in run and Java, only the expected text is wrong; with different outputs, Java is. `:NM = C` alone is in "compared-sql", so a failure of "two-sql" points to the length.
- 2026-12-27 00:45 pm: box up; compile, test, commit.

### Review, the delta 33936d570..51d8efcdb (2026-12-27 02:45, by reading): PASS

Nothing compiled or run.
The values which CobolSql lets through are those which `wrapped` sends as RAW (`InBytes`) or executeBlock refuses before the block (`incomplete`, elements of CHARF tables); those of a table which is only given values are not sent. No finding.
