---
id: T0929
title: Micro Focus - PERFORM-TYPE: the end of a section by release (2.1 to 4.0 against 5.0 and later), and the types without a row
short: MF PERFORM-TYPE 节末尾规则
batch: 296
state: merged
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0929-perform-type
branch: (detached, on 0e4cf519f)
depends: [T0927]
claims: []
size: S
estimate_h: 3
progress: 100
---

## Brief
"Review 1" of T0899, point 10. For OSVS and those like it the end of a section is "the same point" as the end of its last paragraph in Server Express 4.0 and in ED / VC 2.1 to 4.0, and "a separate point" in Server Express 4.0 SP2 and ED / VC 5.0 to 11.0. We take it as separate everywhere: `perform_type_ends_of_sections_hrcdrhcdir53` (micro_focus_dialects.rs:305) has VC 2.1, 3.0 and 4.0 so, against their Japanese pages. Read the pages of every edition again (a translation may be at fault), then the rule by release; rows for OS390, VSC2 and a third PERFORM with the same end; Java refuses every type but MF.

## Cases

## Time
- 2026-12-29 10:58 → 11:07 runtime-engineer (review 1)
- 2026-12-29 10:43 → 10:52 runtime-engineer (compile, test, commit, precheck)
- 2026-12-29 10:27 → 10:33 runtime-engineer (code only, no machine until about 11:40)

## Log
- 11:07 review 1 done: 7410454ae on cdef2dbed (worktree koopa-rs-t0929-review, detached). OS390 is taken from level 12 on (rhcdirb9 of REUZE 6.0d), row MPT-025 with three programs, evidence line corrected. i-07b21e4471a5edd82: rules lib 142/142, directive_files 8, micro_focus 206, micro_focus_dialects 31, directive_cases 2/2 (453 cases, three ways). Precheck against cdef2dbed: commit, text, check, clippy, tests ok; rules 38 passed, 2 failed, the two tests the base fails too.
- 10:52 cdef2dbed on d80541fee (cherry-pick of 23de7b54c). i-07b21e4471a5edd82: rules lib 142/142, micro_focus 206, micro_focus_dialects 31/31, directive_cases 2/2 (run, compiled, Java), java perform_type ok, workspace check without warnings. Precheck: all ok but two tests which 0e4cf519f fails too: design_cases (tables-sort.tsv:437, TABLE-436, a cell with a space at its end) and dialect_questions (environment.rs, lower.rs, strings.rs of cobaltite-ir).
- 10:32 research commit taken in (d80541fee, README conflict: only its row), code, tests and docs written, not compiled: COBOL370 from 3.0, OS390 from 2.1; MPT rows as 34 programs in directive_cases.txt (new line `--- release`). The old binary fails exactly the rows of MPT-014 to 017.

## Result

Tip 7410454ae; patch of the correction ~/.cobaltite/patches/batch295/t0929-os390-level-12.patch.

d80541fee and cdef2dbed, detached on 0e4cf519f; patch ~/.cobaltite/patches/batch294/t0929-both-commits.patch. PERFORM-TYPE"COBOL370" is taken from 3.0 on and "OS390" from 2.1 on; the ends of sections stay as they were (right by the English pages).

## Research (manual-researcher, 2026-12-29, 09:32 to 10:02 for T1000, T1001, T0929, T0947 and T0945 together)

- design/cases/mf-perform-type.tsv (MPT-001 to 024) and evidence `#mf-perform-type-section-ends`: 23de7b54c, t0997-mf-research.
- The rule of today (separate places from Server Express 4.0 SP2 on) is right by the English pages of 3.0 PU12 and 5.0.
- Defects: COBOL370 and OS390 are refused at 3.0 and 4.0 (MPT-014, 015); OS390 at 2.1 to 2.3, though DIALECT"OS390" sets it (MPT-016). The test perform_type_cob370_up_to_4_0_hrcdrhcdir53 pins the wrong refusal.

## Review 1 (RETURN)

**T0929, cdef2dbed (branch t0929-perform-type): RETURN, one small point on releases and one stale evidence line.** The rest is right.

Reviewed by reading. Nothing was built or run by me; the counts in the task file are yours. That file names two failing tests, `design_cases` (TABLE-436) and `dialect_questions`, and says base 0e4cf519f fails them too. I did not check that.

**Must fix**
1. **`PERFORM-TYPE"OS390"` is still refused at levels 12 to 15, on the same evidence by which it is now taken at 2.1** (`directives/MF.toml:104` and 3865 to 3871).
   - MPT-016 takes it from 2.1 on because `DIALECT"OS390"` sets it (HRCDRHCDIRB9), although HRCDRHCDIR53 of 2.1 does not list it.
   - `rhcdirb9` of REUZE Developer 6.0d has the same: `... OS390 NOPANVALET NOPC1 PERFORM-TYPE"OS390" ...` (`reference/micro-focus/reuze-developer-6.0d/t0424/rhcdirb9.htm`). `directive-sets/MF.toml` (lines 43 to 45, 59) uses the lists of that product for levels 12 to 15 and calls them word for word those of 2.1.
   - So the message "which came with Visual COBOL and Enterprise Developer 2.1" is false there.
   - Either take it from level 12 on, or keep the refusal with a true reason. The reason must also say why 2.1 differs.
   - Add a row for level 12 to 15. `options.rs` (before-list `LEVEL-12`, `SX-4.0-SP2`, `LEVEL-15`), `directive_files.rs` (`VC-2.1`) and `perform_type_cob370_up_to_4_0_hrcdrhcdir53` pin today's refusal.
   - `docs/dialects/dialect-versions.md:311` (check zh and ja too) lists `OS390` among the values "taken at levels 12 to 15" in a sentence on RECMODE and PERFORM-TYPE. For PERFORM-TYPE that is false today; taking the value at these levels makes it true.
2. **`docs/evidence/micro-focus.md:1005` still says "COB370 in 2.1 to 4.0, COBOL370 and OS390 from 5.0. Both are followed by product (T0401)".** This contradicts line 575 of the same file and the new code. Correct it and drop the task id.

**Checked and right**
- **COBOL370 from 3.0:** HRCDRHCDIR53 of Visual COBOL 3.0 (English) lists `COBOL370, ENTCOBOL, OS390, OSVS, VSC2`. The Japanese DIALECT pages of 3.0 and 4.0 already set `"COBOL370"`, and those of 2.1 to 2.3 Update 2 set `"COB370"`. That second source supports the boundary at 3.0 and could go into the evidence.
- **OS390 at 2.1 to 2.3 Update 2:** the DIALECT pages of every edition here from 2.1 to 2.3 Update 2 set it.
- **Ends of sections:** the English pages of 3.0 and of the Remote Development Option say "a separate point", the Japanese ones of 2.3 and 4.0 "the same". The decision for the English text is recorded with its reason.
- **The 34 programs:** I read them all and traced MPT-003, 004, 008, 010, 011 and 013 by hand; their outputs follow from the pages. The refusals carry their words in `told`. `--- release` reaches `--dialect MF:<release>`.
- **Effect:** the only change is that values refused before are taken now. No program that ran before gives another result.

**Notes**
- MPT-006 (RM, ends of sections) and MPT-001 and 002 are tested only in the interpreter, not compiled. The commit message says the rows run in three ways; for types other than `MF`, Java is `no` (refused, MPT-024).
- The comment above `perform_type_ends_of_sections_hrcdrhcdir53` still names Visual COBOL 5.0 to 11.0 only; `lib.rs` now names 3.0 too.

Proposed line for cases.md: "A value taken because another directive sets it: look at the lists of all releases, also those before the first product named, and treat equal evidence equally."

## Review 2 (PASS)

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
- 2026-12-29 16:55 pm: reviewed; missing in the list of 296, added to the join as patch 21/23.
- 2026-12-29 17:00 pm: found in main at the join of 296 (PERFORM-TYPE, with Java); closed.
