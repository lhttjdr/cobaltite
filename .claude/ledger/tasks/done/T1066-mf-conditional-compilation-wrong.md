---
id: T1066
title: Conditional compilation - silent wrong results
short: 条件编译：无提示的错误结果
state: merged
priority: high
size: S
estimate_h: 5
owner: grammar-engineer
worktree: ../koopa-rs-t1066-conditional
branch: t1066-conditional
depends: [T0895, T0996]
claims: [crates/cobaltite-cobol (conditional compilation, constants)]
progress: 100
batch: 296
updated: 2026-12-29
---

## Brief

From the audit T0895 (tasks/T0895-*.md, defects by severity; its case table in the worktree koopa-rs-t0895-audit-copy-replace). $IF ignores CONSTANT(n), level 78 and <directive> SET; a condition not understood keeps all branches; >>DEFINE V AS 10 * 2 stays text; digits in quotes are compared as numbers; a missing $END drops the rest of the source. What is not understood must stop with a message, never keep all branches.

## Cases

The MIF, ISC and CPR rows of design/cases/copy-replace.tsv of the branch.

## Log

- 2026-12-29 10:22 All code, docs and tests are written; the version before the change of USR012 passed (70 result lines, 1907 passed, golden full and three_ways with it). After it: $ELSE or $END without $IF is ignored with COBCH0650, USR012 is retired, and conditions are told without preprocessing too (cobaltite-backend). Not tested yet, not committed (HEAD is cf6c13f8f, the commit of T0895). Src/Unspecified.java has to be generated again. Next: scratchpad t1066/run6.sh <machine>, commit, precheck.sh 6392beb6e. Batch 295, no run before 11:40.

- 2026-12-29 10:55 ISC-036 settled by release: levels 11 and 12 cut each quotient (lrcomp, lhcomp06), later pages are silent and the web has nothing more, so USR014 refuses a quotient which is no integer. The four rows of the review are refused (ISC-040 to 044). Committed.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 09:15 → runtime-engineer, together with T1067

## Result

- Commit e6b050d55 on cf6c13f8f (T0895), branch t1066-conditional. precheck.sh 6392beb6e passed.
- Tests: related run 54 result lines, 676 passed, 4 failed (three expectations and a page ID in a table); after the correction these three targets and the rules tests 8 lines, 46 passed, 0 failed. Workspace check without warnings.
- Not run after USR012 and USR014 changed: golden full, three_ways, Java micro_focus. The version before passed them (1907 passed).
- Affected: docs/using/directives.md, "Conditions of $IF and >>IF" (en, zh, ja).

- Review of 10:55: corrected in 103031575 on e6b050d55 (symbols of Pro*COBOL apart, AS PARAMETER without a value, the sentence of the guide; rows ISC-045, ISC-046, MIF-035 to MIF-038). Tests: 23 result lines, 396 passed, 0 failed; workspace check without warnings. precheck not run on 103031575 (no machine after 11:10).

## Notes for others


The corrected rows count: last review of tasks/T0895-*.md (points 1 to 7, 13 to 17, 21 add or change defects).

## Review 1 (RETURN)

T1066 and T1067, read on 2026-12-29 around 10:55.
- **State:** both are uncommitted, and T1067 was still being edited while I read. No run covers either present state, so these verdicts are by reading only.
- **Trials:** I tried a few programs on main's older binary, only for behaviour that the diffs do not change.

T1066 (koopa-rs-t1066-conditional): RETURN, three small points

**Must fix**
1. **`EXEC ORACLE DEFINE X` makes `$IF X DEFINED` true** (`conditional_compilation.rs`, `constant()` and `variable()`).
   - Both fall back to `self.variables`, where `saw_oracle` puts the symbols of Pro\*COBOL.
   - HRLHLHCOMP0N: a name is defined only by level 78 or CONSTANT. The wrong branch is compiled without a word.
   - The older binary does the same (`g.cbl` shows `defd`). `>>IF` has the same fallback. Keep the two kinds apart and add a row with IFDEF, `$IF` and `>>IF`.
2. **`>>DEFINE V AS 3`, then `>>DEFINE V AS PARAMETER` without a DEFINE option, keeps 3** (`define_of_micro_focus`, the `parameter` branch, only extends).
   - GUID-1A4F8633: without the option V is not defined. The new code takes the wrong branch without a word.
   - Without OVERRIDE it could also be refused as a second definition. There is no row and no test.
3. **The guide is false for `$IF`** (`docs/using/directives.md`, en, zh, ja, last table). It says that a block with one part in a copybook and one in the source is refused, and names `$END` with it.
   - `check_block` refuses this only for `>>IF` and `>>EVALUATE` (`kind != Kind::Dollar`), and GUID-FA468BC8 speaks only of those.
   - Limit the sentence. Add a row for `$IF` in a copybook with its `$END` in the source: no page read here settles it, and it is accepted silently.

**Notes**
- The points of T0895 part B that concern T1066 are answered: MIF-004, 014, 033, ISC-032, 036, and 038 to 044. The table and `source_cases.json` agree on every state (178 cases, 157 hold).
- After a level 78 in a copybook with REPLACING, every undefined name in `$IF X DEFINED` is refused (`mf.any`). That is honest, but neither the guide nor a row says so.
- A number compared with a text in `$IF` is refused with GUID-EA3F430A, which is a page of `>>IF`.
- Older message, not from this diff: `$SET CONSTANT(N(3))` is refused with "which no page shows". HRCDRHCDIR24 does allow name and value together in parentheses. This needs a task of its own.

T1067 (koopa-rs-t1067-replace): RETURN, two points

**Must fix**
1. **USR013 is missed when the match starts at EXEC, or when REPLACE produces the EXEC SQL** (`replacing.rs`, `nxt1` and `follow`).
   - `follow` sees only text that was not replaced, and `in_sql` is filled only when the match starts after `EXEC SQL`.
   - `REPLACE ==EXEC SQL COMMIT== BY ==EXEC SQL ROLLBACK==` and `REPLACE ==DO-COMMIT== BY ==EXEC SQL COMMIT END-EXEC==` are therefore accepted at the default level without a word. It is the same open question: does Pro\*COBOL see the text before or after REPLACE?
   - After such a match `within` is wrong for the rest of the statement too. Add both forms as rows.
2. **The guide says more than its page** (`docs/using/replace.md`, en, zh, ja: "with the CP preprocessor before it, it reads the replaced text (HRPPRHPREP0F)").
   - The page says that CP expands copybooks and returns additional information on the effects of REPLACE and REPLACING to the preprocessor above. It does not say that the text arrives replaced.
   - Correct also the `why` of `[USR013.unguaranteed]` and the last bullet of `mf-replace-in-exec-sql` in the evidence.

**Notes**
- **COPY REPLACING is not tested for the new rules.** CPR-004, 005, 007 and 008 cite the COPY page (HRLHLHCOMP02) but still run REPLACE, and `copy_include.rs` passes the new flag separately. Add the COPY form (point 6 of T0895 part B, still open; CPR-015 and 019 too). `<=` and `<>` have no case.
- PCS-007, 008, 009 and 011 are still `refused` although the statement is valid; they stop only for lack of a database description (point 5 of part B).
- `GOBACK. END PROGRAM X.` on one line does not end REPLACE, as `places.rs` wants END first on its line.
- `Unspecified.java` has USR011 and USR014 but not USR013 yet: generate it again, as your log says.
- Read and found right: comment-entries with and without OSVS, nested programs, `:TAG:` next to `(1:2)`, the closed literal with a hyphen line (HRLHLHCPRO01U070), `/* it's */`. The remedies `==>=== BY ==<===` and `"it" & "s"` work on the older binary, but no test runs them.

Not checked: the full `SETS` list of `in_effect.rs`. I compared SSRANGE, XREF, XOPEN, SEQCHK, LIST, ECHOALL, CHECK, P64, AMODE, RM, WB and SAA with their pages; they agree or are refused.
Trials: /tmp/claude-1000/s/124976812947/scratchpad/rev1066/t

Proposed lines for cases.md:
- "Two mechanisms with names of their own (EXEC ORACLE DEFINE, CONSTANT, >>DEFINE): try a name of one in the condition of the other."
- "A check on replaced text: try a match that starts before the place, and a replacement that creates the place."

## Review 2 (PASS)

Second round, by reading; I built and ran nothing.

**T0912, 610d76537 on 251feb905: RETURN, one point.** It was not visible in round one: the rule is new in this commit.
1. Confirmed: the new rule of USQ132 is contradicted by the task's own probe. I compared the FLOAT 8 lines of the probes with the nearest double by script.
   - design/probes/procobol-sqlca/oci-9.txt:153, `block FLOAT 8 1.9`, gives `67 66 66 66 66 66 fe 3f`. The nearest double is `66 66 66 66 66 66 fe 3f`. So a number of 2 digits is one unit off.
   - We give the nearest one there without a word.
   - False statements: "Each number of the probes in this range is so" (crates/cobaltite-description/src/sql.rs:1051-1053), the refusal message (sql.rs:6676, CobolSql.java:11456), docs/using/input/sqlca.md:152 (zh and ja :154), the USQ132 text in docs/unspecified-behaviour.md (zh, ja) and sql.toml:993, and the comment of the test at `a_number_of_more_than_15_digits_…_usq132_4_5`.
   - Doubt: 1.9 was measured from a block only, not by a fetch. `190 * 0.01` in double gives exactly the measured bytes. If the client works that way (my guess, from one value), 13929 of the 99999 numbers 0.01 to 999.99 are not the nearest, for example 0.35, 0.57, 0.7 and 1.13.
   - To do: measure 1.9, 0.35, 0.57, 0.7, 1.13, 1.1 and 123.45 at Oracle Free, by fetch, CALL and block. Then correct the rule, or tell and register what stays open. Refusing every short decimal by default would stop many valid programs, so that choice should follow the measurement.

The first-round points are corrected: the table of changed results, NULL from a block or CALL, a number below 0 by RETURNING, and the ORA-01426 row.

Notes:
- `null_into` fills blanks by the local charset, but the SQLDA buffer (`oracle_put_row`) still uses ASCII, so they differ with CHARSET"EBCDIC".
- By its log the commit was not compiled with cargo or run: workspace check, rules, interp and Java `sql`, guide_sqlerrd, the Oracle suites and precheck are all open. It cannot be merged before that.
- The worktree now has an uncommitted change in crates/cobaltite-interp/tests/sql/cases.rs, which I did not review.
- I did not compare the zh and ja docs or the Java code with their counterparts line by line.

**T1066, e6b050d55 + 103031575: PASS.** All three points are corrected and have rows and tests: separate symbols (MIF-035, 036), `AS PARAMETER` (ISC-045, 046), and the guide limited to `>>IF` and `>>EVALUATE`.
- Note: MIF-037 (`$IF` in a copybook, `$END` in the source) is `unsettled` and is still accepted without a word. It needs a task.
- Note: the comment of `symbols` says that `--define` counts for IFDEF only, but `with_defines` sets both.

**T1067, c0e4fd871: PASS.** Both points are corrected: USR013 finds replacements which change, make or remove EXEC SQL (PCS-012 to 016, at the default and `unguaranteed`), and the guide and evidence no longer claim more than the page.
- Doubt: `at_dummy_operand` (preprocessing/replacing.rs, the colon of `(1:2)` as its own text-word) is not limited to MF, while the guide and the rows speak of MF only. Read the golden full output for other dialects. For GC, cobc 3.2 can settle it.
- Not run by its Result: interp, golden full, three_ways, Java micro_focus, precheck. The batch test must cover them.
- Open work for the PM: rows RPL-019 to 021 and SRF-043 to 045 are marked `defect`. `GOBACK. END PROGRAM X.` on one line is still a known gap.

Proposed line for cases.md: "A claim 'each measured number is so' is checked by a script over every line of the probe files: query, CALL and block."
