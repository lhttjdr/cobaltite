---
id: T1061
title: Data descriptions - silent wrong results
short: 数据描述：无提示的错误结果
state: review
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-join-t1002
branch:
depends: [T0917]
claims: [crates/cobaltite-semantics (layout), crates/cobaltite-ir, crates/cobaltite-java]
progress: 85
batch: 294
---

## Brief

From the audit T0917 (tasks/T0917-*.md, defects with pages; rows in design/cases/data-descriptions.tsv of its worktree). PIC **** BLANK WHEN ZERO shows blanks where the page says asterisks (DAT-108); a pointer without VALUE is not NULL (DAT-054, page marks it ISO2002); PICTURE of a group dropped without a word; analyze --dialect MF without a project gives wrong COMP lengths: find the cause first.

## Log
- 11:40 Review 1 answered in the joined tree; waits for a machine.
- 11:22 i-07b21e4471a5edd82: `cargo check --locked --workspace --tests` ends without errors or warnings. No test was run. Two compile errors corrected before (build.rs, tests/options.rs).
- 11:09 base 13602f916 (T0917 goes onto it too). Scope: DAT-108, DAT-054, DAT-186, analyze without a project, and from the second half of T0917 STR-015, STR-016 (PROGRAM-ID ... AS). DAT-324 is ok in the tree of T0917 already.

## Time
- 2026-12-29 11:19 → 11:23 runtime-engineer (check on the machine)
- 2026-12-29 11:09 → 11:18 runtime-engineer (code only)

## Result

Blocked: waits for a machine. Uncommitted in ../koopa-rs-t1061-data (detached, 13602f916); patch ~/.cobaltite/patches/batch295/t1061-uncommitted.patch. Compiled (workspace check without warnings), NO test run; the old binary shows the defects of the new cases.

- No defect, behaviour kept, evidence written: DAT-108 (HRCDRHCDIR1L, about this case alone, says BLANK WHEN ZERO is effective with BWZSTAR, the default; HRLHLHPDF404 says the asterisk overrides: the page of the directive is followed, as options.md and the test no_bwz_star had it). DAT-054 (NULL is what ISO2002"2" adds, HRCDRHCDIR3V; the default is DEFAULTBYTE).
- Corrected: PICTURE of a group is an error in every dialect (DAT-186); PROGRAM-ID ... AS: CALL and CANCEL find the outside name only (STR-015, STR-016, CALLS-135, CALLS-192), in run, compiled, Java, check, graph and index; analyze, export and find refuse sources and options such as --dialect. That was the cause of the COMP lengths: analyze dropped both without a word and read the folder with the default dialect.
- New rows CALLS-615 to 618.

To run: semantics; ir; interp (micro_focus, micro_focus_prototypes); java; graph; cli (call_cases, project, graph_cases, analyze_output, json, copybooks, line_endings, arithmetic_cases); design_cases, docs_contents, manual_pages; golden full, as PICTURE of a group is a new error; precheck.

## Notes for others

**Result.** Blocked, waits for a machine; joined tree /home/demo/Workspaces/koopa-rs-join-t1002, run list in T1002's Result. Never compiled there. Review 1: (1) callers and tables of the index have the name after AS (`called` in backend/src/index.rs), the test's AS program calls another one and uses a table; (2) the Java class `S` in `S.java` becomes `Other` in `Other.java`: told in docs/using/calls.md (en, zh, ja) with an example tested in cli/tests/unspecified.rs.

**Affected.** Told in docs/using/calls.md: programs called by the name before AS; Java code that uses the class of the old name. A PICTURE of a group is an error now.

**At the merge.** DAT-186, DAT-054, DAT-108, STR-015 and STR-016 are in T0917's tree and need their update there. CALLS-615 to 618 are now CALLS-660 to 663.

- T0917: DAT-054 is settled (shown: F), DAT-108 is not a defect (expected: spaces, HRCDRHCDIR1L); DAT-186, STR-015, STR-016 become ok with this task.
- T1002 changes the same places of PROGRAM-ID in lower.rs and calls.rs: a name after AS is a literal and is not cut.
- New finding: BWZSTAR has the default NOBWZSTAR in Object COBOL 4.1 and Server Express 1.0 to 5.1 (cyadir); ours is on for every release.

## Review 1 (RETURN)

T0929 PASS, T1002 RETURN, T1061 RETURN. All by reading; T1002 and T1061 are uncommitted and no test run is recorded for either, so nothing below says that their tests pass.

**T0929, 7410454ae: PASS.** Review 1 is answered. `PERFORM-TYPE"OS390"` is taken from level 12 on and refused below, with tests on both sides and the guide in en, zh and ja. Affected: only a value that was refused before. The two failing tests in its log (`design_cases` TABLE-436, `dialect_questions`) fail on the base too, according to the log.

**T1002, uncommitted in /home/demo/Workspaces/koopa-rs-t0929-perform-type: RETURN**
1. **UDI080 is asked only within one source** (by reading, not run). `cut_programs` comes from `model.programs` of that source (`crates/cobaltite-ir/src/lower.rs:457`), and `run` lowers each file separately, then joins them (`apps/cobaltite-cli/src/run.rs` ~340-385).
   - Failing case: both files have `$SET IDENTIFIERLEN"30"`. SUB.cbl has `PROGRAM-ID. CUSTOMER-BALANCE-OF-LAST-MONTH-2024`, MAIN.cbl has `CALL "CUSTOMER-BALANCE-OF-LAST-MONTH-2024" ON EXCEPTION ...`. `cobaltite run MAIN.cbl SUB.cbl` executes ON EXCEPTION (without it: "there is no program") and never tells UDI080. In one file it is refused.
   - The guide, `docs/unspecified-behaviour.md:723` and MDV-177 say it is refused before the run (HRCDRHCDIR99, HRLHLHPDF902).
   - Ask it after the join too, or limit the three texts to one source; add a case with two files either way.
2. **UDI080 has no test at a non-default level.** Its place is reached only at the default (`apps/cobaltite-cli/tests/directive_cases.txt:9961`, `guide_directives.rs:888`). Add one with `unguaranteed`, which must still refuse.
- Doubt: METHOD-ID words are cut too, but the literal of `INVOKE obj "whole-long-name"` is not, so the method would not be found. No row and nothing in the guide. Add a case.
- Note: `$IF`/CONSTANT names and host variables in EXEC HTML seem not to be treated (rare, not proved).

**T1061, uncommitted in /home/demo/Workspaces/koopa-rs-t1061-data: RETURN**

Compile: I found no error by reading. Its log says the check was not cut in the end: the workspace check of 11:22 finished without errors or warnings, after two corrections.
1. **The index loses what a program with AS calls** (confirmed in the code). `crates/cobaltite-backend/src/index.rs:45` names the program by its outside name, but `Owners::program_of` (:126) still gives the name before AS as `caller` and as the program of a table.
   - Failing case: A calls "OTHER"; `PROGRAM-ID. S AS "OTHER"` calls "C". `find path A C` finds no chain and `find callees OTHER` is empty (`apps/cobaltite-cli/src/project.rs:271`, `:327`). In `export`, the callers in the calls and graph tables, and the program of a table, match no row of the programs table.
   - The test `programs_with_a_name_after_as_hrlhlhpdfx02` does not see it, as its AS program only has CONTINUE. Use the outside name in `program_of`, and let the test's AS program call another one and use a table.
2. **The Java class changes its name and nobody is told.** `Program.name` is now the outside name (`crates/cobaltite-ir/src/lower.rs` ~757).
   - `PROGRAM-ID. S AS "OTHER"` gave `S.java` (run with the old binary). By reading it now gives `Other.java`, so `java S` and Java code using class S stop.
   - "Who is affected" in `docs/using/calls.md:219` (and zh, ja) names only CALL by the old name. Add the class, old and new, and a tested example; I found no guide test for this section.
- Checked right: HRLHLHPDFX02 supports the outside name. cobc 3.2 refuses PICTURE of a group with all nine `-std` values tried. `FUNCTION MODULE-ID` gives `OTHER` in cobc too, as the new name does by reading.

**For the merge**
- T1002 with T1061: `cut_programs` must leave out programs with an `outside_name`. Otherwise CALL of the whole word of `PROGRAM-ID. long-word AS "EXT"` is told "cut to ...", which is false.
- CALLS-615 to 618 of T1061 are also used by T1058 and T1078: renumber.
- T1061's rows DAT-186, DAT-054, DAT-108, STR-015 and STR-016 are in T0917's tree and need their update there.
- MDV-175 to 185 leave `rules-to-code.tsv`.
- T1002 still has the machine list in its task file open (Unspecified.java, options hashes, golden full, design_cases).

**Needs a task** (found by T1061's author): NOBWZSTAR is the default in Object COBOL 4.1 and Server Express 1.0 to 5.1; ours has BWZSTAR on for every release. It may already be T1103; I did not open that file.

**Proposed for cases.md**
- A refusal that looks at the programs of one source: the same programs in two files of one run.
- A program whose outside name changes: callers in the index, the Java class, MODULE-ID and messages, not only CALL.
