---
id: T0979
title: Tables: SEARCH before the first paragraph in Java, INITIALIZE of a group with OCCURS DEPENDING ON
short: 表：3 处静默错误结果
state: merged
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t0893-audit-tables-sort
branch: t0893-audit-tables-sort
depends: [T0893]
claims: [crates/cobaltite-java, crates/cobaltite-interp, crates/cobaltite-llvm (INITIALIZE)]
progress: 100
commits: [a632f396f]
actual_min: 83
updated: 2026-12-29 12:48
started: 2026-12-29 06:11
batch: 295
---

## Brief

Rows TABLE-073, 088, 043, 054 of design/cases/tables-sort.tsv (branch t0893-audit-tables-sort): the page and the expected result are there. 043 depends on the version (from 7.0 the maximum, 2.1 to 6.0 the older rule), so it goes through the rule files.

## Log
- 2026-12-29 12:48 PM: closed, in main with 6ab851ce1.

## Cases

TABLE-043, 054, 073, 088, 224 to 228, 247 to 249 of design/cases/tables-sort.tsv.

## Time

- 2026-12-29 07:10 → 07:34 runtime-engineer (Review 1 corrected; nothing compiled)
- 2026-12-29 06:18 → 07:10 runtime-engineer (the rule key, tests on i-02ce7c4a7bf3fb690)
- 2026-12-29 06:11 → 06:18 runtime-engineer (code, tests and docs written, nothing compiled)

## Result

- Java: `flow_of` (procedures.rs) takes the statements of every phrase, not only of those in a list, which lacked WHEN of SEARCH.
- INITIALIZE: the key `run.initialize-depending`, `as-receiver` or `all`. Micro Focus has `all` from VC-7.0 on (`since`), GnuCOBOL is measured (PROBE65, cobc 3.2, eight values of -std), RM/COBOL has it from its manual (LRM p. 335), IBM and ISO 1985 have `open` with what was done before. A rule file can set it back.
- Guide: docs/using/initialize-depending.md, with a test.

- Precheck of a632f396f against bbe682b59: ok (708 s), all six steps; 40, 6, 21, 4, 6, 176 passed, 0 failed.
- The whole suites ran on d4b165909, which differs from a632f396f only in one test: java 951 passed, 0 failed; interp 1701 passed, 1 failed (`initialize_hrlhlhpdf90b`, which expected the older refusal; corrected, passes in the precheck).
- INITIALIZE of a group of variable length with bit items runs from 7.0 on; up to 6.0 it stays refused.
- `check` does not tell the refusal with ODOSLIDE (TABLE-054, 226, 248: `no`).

## Notes for others

## Review 1 (RETURN)

**T0979: RETURN. T0893: RETURN.**

I read the diff and the pages, and ran programs with the older main binary (`run`, `check`, `java`). Nothing was built, and a632f396f itself was not run. I trust the reported counts.

**Correct**
- 7.0 is the first release with "maximum number" and with the ODOSLIDE sentence; 6.0 is the last without them. All VC and ED ja pages agree.
- RM LRM p. 335 rule 7 supports its value.
- The en, zh and ja guides say the same.
- In the older binary, Java keeps a GO TO out of IF, EVALUATE, inline PERFORM, SIZE ERROR and ON OVERFLOW, and that code is unchanged. For the other phrases I only read the new general branch.

Must fix, T0979

1. **Java still loses a jump: CALL of a literal** (`crates/cobaltite-java/src/procedures.rs`, `is_needed` in `flow_of`).
   - Input: `call "NOPE" on exception go to p1 end-call display "NOT HERE" stop run. p1. display "P" stop run.`
   - `run` shows `P`. The translated `run()` ends after the CALL, and `p1` is marked "Nothing performs this". It is the same silent end as TABLE-073.
   - It also happens in a section after DECLARATIVES, so not only before the first paragraph.
   - Confirmed in the Java text of the older binary; the new code keeps this exclusion. `calls.rs:557` does run ON EXCEPTION for a literal whose program is not given. There is no row for it.

2. **The Micro Focus base value has no page for the releases before 4.0** (`MF-run.toml:140` and its `manual` evidence).
   - The receiver rule is in Net Express 4.0, Server Express 4.0 SP1, Mainframe Express 3.0 and later.
   - `lrpdf9.htm` of Object COBOL 4.1, Net Express 3.0 and 3.1, Server Express 1.0 to 2.2 SP1 and Mainframe Express 2.5 SP1 does not have it. The Net Express 3.1 page forbids DEPENDING and says "including all occurrences of table items in the group".
   - `as-receiver` still applies to them, as `manual`. The table in `docs/evidence/micro-focus.md` leaves these releases out.

3. **An unsettled point is executed without a word.**
   - `design/tables-sort.md` and TABLE-225 and 227 call 2.1 to 6.0 unsettled. `MF-run.toml` says `manual`, and the guide and `semantic-rules.md` state it as the page's rule.
   - The user gets no warning, there is no registered point, and the guide does not say that the page also forbids the form.

4. **IBM: "does not tell" is wrong** (`IBM-run.toml:55`, `semantic-rules.md` in three languages).
   - Enterprise COBOL 6.5 Language Reference p. 210: with the object outside the group, only the part given by the object is used.
   - Same book p. 360: identifier-1 can contain DEPENDING, but a variable-length item cannot be initialized.
   - Programming Guide 6.4 p. 74: INITIALIZE "cannot assign values to a variable-length table".
   - So pages exist, and they partly conflict. I found no IBM search in `docs/evidence`.
   - **`open` is a silent choice:** `run` with IBM shows `00345` without a warning, and `semantic-rules.md` says that `run` does not name `open` rules. The same holds for ISO 1985, where the form is forbidden.

5. **The guide and two rows rely on contents the page calls unpredictable.**
   - HRLHLHPDF40F (11.0, and 2.3 U2 in like words): when the count is lowered, what is above it cannot be foretold.
   - Affected: `00345` for `MF:VC-2.3-U2`, the advice "To keep what is behind the count … same result with every version", and TABLE-225 and 227.
   - The guide must say that this is what Cobaltite does, not what the compiler guarantees.

6. **Forms without a row.**
   - **Refusals that are lifted:** FASTINIT (the default) of a variable table with FILLER, and REPLACING of pointers and object references. The older binary refuses the first ("INITIALIZE with FASTINIT of T, which is of variable length"). By the code all of them now run from 7.0 on. Only bits and REPLACING by an item have a test.
   - **Asked for in the brief:** nested tables, a group with an item behind the table, `TO VALUE`, `THEN TO DEFAULT`, `WITH FILLER`, a count out of range. In the older binary the first five are refused with a message, though the 11.0 page has the VALUE, DEFAULT and FILLER phrases.

7. **"Affected" is missing in the Result, and no guide tells of the Java change.** Translated programs that ended silently now go on.

Must fix, T0893

8. **26 rows that stop have no `told`, so any refusal or stop passes** (`table_cases.rs`, `fits`).
   - Rows: 007, 008, 045, 056, 143, 144, 196, 197, 203 to 207, 209 to 212, 215, 217 to 221, 223, 232, 244.
   - Messages about something else, by a run:
     - **215** ("the directive is refused"): `Incomplete parse` at USING. BS2000 is never named.
     - **196, 197:** `OF is not defined`; OF is read as a name.
     - **217 to 221:** `the length of X is not known`; .NET arrays are not named. The Result knows this, but the rows are `refused`, not `defect`.

9. **A count below the minimum is not stopped, and no row has it.**
   - `occurs 2 to 9 depending on n` with n = 1 and n = 0: `move t to u` runs with exit 0. For `1 to 9` our own message says "from 0 to 9".
   - `design/tables-sort.md` says that a count outside the limits stops the run. The page forbids it.

10. **Rows that cannot fail.**
    - **TABLE-121:** SORT-RETURN is 0 before the SORT too. Set it to 16 first.
    - **TABLE-036:** shows only `r(1:3)`, which is `ABC` also if all 9 are filled.
    - **TABLE-180, 198:** the same output if FILE-ID is ignored, which the Result reports for ordinary files.

Minor

11. TABLE-143, 144 and 244 are `ok`, but their pages only forbid the statement and do not say that the run stops. They should be `refused` with "ours:", as TABLE-136.
12. TABLE-168 to 178 and 195 (clauses of SD) show only that the clause is accepted. The title should say so.

**Sample:** I read the programs of about 80 `ok` rows. I compared those on SEARCH, SORT, OCCURS, RETURN and RELEASE with the 11.0 ja pages, and the others only for plausibility. Apart from points 10 to 12 I found no wrong value.

Proposed lines for `.claude/skills/task-work/cases.md`

- A row that stops has words of its message (`told`); without them a syntax error passes as the refusal.
- A count with limits: one below the minimum as well as one above the maximum.
- "The manual does not tell" about one statement: read the page of the clause (OCCURS) and the Programming Guide too.
- A list of phrases that hold statements: each exception in it is tried with a jump as its only way out (CALL of a literal whose program is missing).
- A register expected to be 0 or spaces after a statement gets another value before it.

### Decisions (PM, 2026-12-29)

- Point 2 and 3: where the page of a release has the receiver rule, it stays `manual`. Where the page forbids the form, it is refused with that page. Where the pages leave the result open, it is a registered point, refused by default, with a warning at `unguaranteed`. Nothing unsettled runs without a word.
- Point 4: IBM, group that contains the table and the count outside it: LR p. 210 settles it (only the part given by the count). The variable table itself as receiver: refused with p. 360. What is still open after both pages is a registered point.
- Point 5: the guide says what Cobaltite does and that the page gives no guarantee.
- Point 9 is T1014.

## Answer to review 1 (written, not compiled, waits for a machine)

Uncommitted in the worktree on a632f396f; the same as a patch: ~/.cobaltite/logs/t0893/t0979-return1-on-a632f396f.patch. Only the text part of the precheck ran on it (clean). Values of new rows were tried with the older program of the main checkout where it can do them.

1. Java: `can_miss_program` (calls.rs) in place of `is_call_by_item`. TABLE-250, 251.
2. Micro Focus before Net Express 4.0 / Server Express 4.0 SP1: refused, `forbidden` (lrpdf9). TABLE-252.
3. Net Express 4.0 to 6.0: `as-receiver`, manual. With ODOSLIDE the new point URR059, refused by default. TABLE-225, 227, 253.
4. IBM: `forbidden-for-groups`. **This differs from the decision** "group with the count outside it: p. 210 settles it": p. 360 (6.4 p. 351) excludes a variable-length item, and the Glossary (6.5 p. 864, 6.4 p. 843) defines that as "a group item that contains a table described with the DEPENDING phrase"; the Programming Guide p. 74 says the same. One word in IBM-run.toml if the PM decides otherwise, and then the guide, semantic-rules, compatibility, the search record and three tests. ISO 1985: `forbidden` (VI-91).
5. The guide says that `345` is not promised. The rows for 6.0 and TABLE-036 no longer lower the count.
6. TABLE-254 to 267. Defects among them: nested ODO (260), an item behind the table (261), VALUE, DEFAULT, WITH FILLER (263 to 265), a count above (266) or below (267) the limits.
7. Below, and docs/using/java-go-to.md (new) with a test.
8. All 26 rows have `told`. TABLE-217 to 221: the message now names arrays of managed COBOL. TABLE-196, 197, 215: `defect`.
10. to 12. As the review says; TABLE-180 and 198 say only that the clause is accepted.

**On the machine, first:** `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test -p cobaltite-rules --lib options::dump` (hashes.tsv) and `COBALTITE_WRITE_UNSPECIFIED=1 cargo test -p cobaltite-java --test unspecified` (Unspecified.java), both copied back. Then cobaltite-rules; cobaltite-interp, cobaltite-java whole; cobaltite-cli file_cases, table_cases; precheck against bbe682b59.

**TABLE-266 and 267:** settled by T1014 on this branch (INITIALIZE of all occurrences checks the count). The patch with both is ~/.cobaltite/logs/t0893/t0979-t1014-on-a632f396f.patch; it replaces t0979-return1-on-a632f396f.patch.

**Affected**
- INITIALIZE of a group with OCCURS DEPENDING ON, docs/using/initialize-depending.md:
  - MF without a version and from 7.0 on: `00345` becomes `00000`; with ODOSLIDE refused.
  - MF from Net Express 4.0 to 6.0 with ODOSLIDE: refused (URR059).
  - MF up to Net Express 3.1 / Server Express 2.2, IBM (groups) and ISO:1985: ran, now refused.
  - To do: set the occurrences one by one, name the version, accept URR059, or a rule file.
- Java, docs/using/java-go-to.md: translated programs which ended without a word at GO TO out of WHEN of SEARCH, AT END-OF-PAGE or ON EXCEPTION of CALL now go on. To do: translate again.

### Decision (PM, 2026-12-29)

IBM: the refusal of the group stays (LR 6.5 p. 360 with the Glossary p. 864, PG 6.4 p. 74); my earlier reading of p. 210 is withdrawn. T1014 is done on this branch and merged together with it, so that TABLE-266 is no step back.

## Review 2 (PASS)

By reading, with T1014: points 1 to 7 and 10 to 12 are answered. Text: last review in tasks/T1014-*.md.
