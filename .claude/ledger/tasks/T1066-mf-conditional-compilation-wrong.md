---
id: T1066
title: Conditional compilation - silent wrong results
short: 条件编译：无提示的错误结果
state: review
priority: high
size: S
estimate_h: 5
owner: grammar-engineer
worktree: ../koopa-rs-t1066-conditional
branch: t1066-conditional
depends: [T0895, T0996]
claims: [crates/cobaltite-cobol (conditional compilation, constants)]
progress: 100
batch: 295
updated: 2026-12-29
---

## Brief

From the audit T0895 (tasks/T0895-*.md, defects by severity; its case table in the worktree koopa-rs-t0895-audit-copy-replace). $IF ignores CONSTANT(n), level 78 and <directive> SET; a condition not understood keeps all branches; >>DEFINE V AS 10 * 2 stays text; digits in quotes are compared as numbers; a missing $END drops the rest of the source. What is not understood must stop with a message, never keep all branches.

## Cases

The MIF, ISC and CPR rows of design/cases/copy-replace.tsv of the branch.

## Log

- 2026-12-29 10:22 All code, docs and tests are written; the version before the change of USR012 passed (70 result lines, 1907 passed, golden full and three_ways with it). After it: $ELSE or $END without $IF is ignored with COBCH0650, USR012 is retired, and conditions are told without preprocessing too (cobaltite-backend). Not tested yet, not committed (HEAD is cf6c13f8f, the commit of T0895). Src/Unspecified.java has to be generated again. Next: scratchpad t1066/run6.sh <machine>, commit, precheck.sh 6392beb6e. Batch 295, no run before 11:40.

- 2026-12-29 10:55 ISC-036 settled by release: levels 11 and 12 cut each quotient (lrcomp, lhcomp06), later pages are silent and the web has nothing more, so USR014 refuses a quotient which is no integer. The four rows of the review are refused (ISC-040 to 044). Committed.

## Time

- 2026-12-29 09:15 → runtime-engineer, together with T1067

## Result

- Commit e6b050d55 on cf6c13f8f (T0895), branch t1066-conditional. precheck.sh 6392beb6e passed.
- Tests: related run 54 result lines, 676 passed, 4 failed (three expectations and a page ID in a table); after the correction these three targets and the rules tests 8 lines, 46 passed, 0 failed. Workspace check without warnings.
- Not run after USR012 and USR014 changed: golden full, three_ways, Java micro_focus. The version before passed them (1907 passed).
- Affected: docs/using/directives.md, "Conditions of $IF and >>IF" (en, zh, ja).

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
