---
id: T1061
title: Data descriptions - silent wrong results
short: 数据描述：无提示的错误结果
state: merged
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-join-t1002
branch:
depends: [T0917]
claims: [crates/cobaltite-semantics (layout), crates/cobaltite-ir, crates/cobaltite-java]
progress: 100
batch: 296
---

## Brief

From the audit T0917 (tasks/T0917-*.md, defects with pages; rows in design/cases/data-descriptions.tsv of its worktree). PIC **** BLANK WHEN ZERO shows blanks where the page says asterisks (DAT-108); a pointer without VALUE is not NULL (DAT-054, page marks it ISO2002); PICTURE of a group dropped without a word; analyze --dialect MF without a project gives wrong COMP lengths: find the cause first.

## Log
- 11:40 Review 1 answered in the joined tree; waits for a machine.
- 11:22 i-07b21e4471a5edd82: `cargo check --locked --workspace --tests` ends without errors or warnings. No test was run. Two compile errors corrected before (build.rs, tests/options.rs).
- 11:09 base 13602f916 (T0917 goes onto it too). Scope: DAT-108, DAT-054, DAT-186, analyze without a project, and from the second half of T0917 STR-015, STR-016 (PROGRAM-ID ... AS). DAT-324 is ok in the tree of T0917 already.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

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

## Review 2 (PASS)

Joined tree /home/demo/Workspaces/koopa-rs-join-t1002, by reading. The new code was not run; "old binary" is the main checkout's target/debug/cobaltite.

**T0992: RETURN** (one point, small)
- crates/cobaltite-semantics/src/number_signs.rs:17-21: `is_other` does not leave out comment entries (`commentEntry`, `commentEntryAfterProgramName`). Their words are ordinary tokens in the tree (seen with `parse`): program text, not tagged as comment. `lower_as` (crates/cobaltite-ir/src/lower.rs:325) then refuses the whole program.
  - Fails: `PROGRAM-ID. T.` / `AUTHOR. J#SMITH, TICKET#42.` / `DISPLAY "OK"`. The old binary prints OK. By the new code it stops with "J#SMITH is no name". INSTALLATION, SECURITY and the like go the same way, and so does `PROGRAM-ID. T. a#1 comment.`, which also ran.
  - Page: HRLHLHPDFX01 (ED 2.1 en), "The comment-entry can be any combination of the characters from the computer's character set".
  - Fix: add both nodes to `is_other`, with a test that runs AUTHOR and the comment after PROGRAM-ID.
- Your question, `a#` with a space: not misleading enough to hold up. The old binary says `not understood: #` at the exact column and runs nothing. With it comes `A is not defined` in a statement, or `the length of A is not known` in an entry; these only follow from the first.
- Note: docs/using/json-names.md:25 (zh and ja too) says every `#` not at the start now gets "A#C is no name". That does not hold for `a#`. Say "between two characters of a name", and that `a#` gives `not understood: #`.

**T1103: PASS**
- The default and the refusal of BWZSTAR by level are tested by release in options.rs, and in all three ways by CALLS-664 to 666. Two EXTERNAL entries: CALLS-667 and 668, and semantics tests/options.rs. numbers.md and calls.md tell who is affected, old, new and remedy, in en, zh and ja.
- Note, crates/cobaltite-semantics/src/build.rs:411-415: the reason "as IDENTIFIERLEN cuts their names" depends only on whether the second name was cut.
  - If both entries have `AS "SHARED"` and the second name is a cut one, the reason given is wrong. The refusal itself is right.
  - If only the first name was cut, the reason is missing.
  - Fix: give the reason only when neither entry has a literal and either name was cut.

**T1002, corrections: PASS**
- UDI080 now also holds between sources (`check_classes`, crates/cobaltite-ir/src/objects.rs:290). `run` reaches it through `lowered_together`, Java at lib.rs:346. I did not follow `compile` to its call; the mdv-187 cases with `given SUB.cbl` have to show it.
- It is tested at refuse, measured and unguaranteed, with one file and with two. A program with AS no longer counts as cut.

**T1061, corrections: PASS**
- The index uses the called name for entries and owners, and the project test covers path, callees, callers and table.
- The Java class name (`S.java` becomes `Other.java`) is told in three languages with a tested example. The case numbers CALLS-660 to 668 have no duplicates.

**Your question, PICTURE on a group:** yes, it is told. docs/using/numbers.md:268, zh and ja :270, gives an example, old, new, "for every dialect" and the remedy. Tested by CALLS-663 (three ways) and semantics tests/options.rs:379.

**Compile errors:** none found by reading. I checked the new `Program` and `Lowerer` fields and their only literals, the derives, imports, visibility, the borrows in `external_names_differ` and `number_signs::check`, and the `Error::refused` signature. This does not replace `cargo check --tests`.

**Proposed line for cases.md:** "A check that walks all tokens of a program: comment entries (AUTHOR and the others, the text after PROGRAM-ID), embedded languages, pictures, literals and COPY/REPLACE text each need a valid look-alike that still runs."

I once ran `git add -N .` in this worktree. Everything was already staged, no file is left as intent-to-add, and I edited nothing.
