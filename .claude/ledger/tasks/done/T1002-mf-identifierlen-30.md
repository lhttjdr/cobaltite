---
id: T1002
title: Micro Focus - IDENTIFIERLEN 30: longer names are cut
short: MF：IDENTIFIERLEN 名字截断
state: merged
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree: ../koopa-rs-join-t1002
branch:
depends: [T0993]
claims: [names in cobaltite-semantics, preprocessing]
progress: 100
batch: 296
---

## Brief

The rows are in design/cases/mf-directive-values.tsv (worktree koopa-rs-t0993-mf-points), corrected by the review in tasks/T0993. Evidence: docs/evidence/micro-focus.md in 9e6393163. Bytes in a UTF-8 source, characters otherwise (GUID-E0DE015B); names in CALL, PROGRAM-ID, EXTERNAL are a registered point.

## Log
- 11:40 Review 1 answered in the joined tree; saved as a patch; waits for a machine. A brace lost when the test files were joined (semantics tests/options.rs) was found by the syntax check and put back.
- 11:22 i-07b21e4471a5edd82: `cargo check --locked --workspace --tests` ends without errors or warnings. No test was run.
- 10:53 plan changed by MDV-175 to 185: the words themselves are cut in the word stage, literals never; so program names, tags and file names follow. PICTURE strings, comment entries, SQL words and copybook names are left.
- 10:43 runtime-engineer: read only, no code. Plan: cut in the word stage after COPY and REPLACE (crates/cobaltite-grammars/src/reserved.rs, where ACU-UNDERSCORE changes words): a later word with the same first part gets the spelling of the first one, so all name lookups stay as they are. Not to be cut: PICTURE strings, numbers, words of EXEC SQL other than host variables and WHENEVER targets, names after PROGRAM-ID. A cut within a character has to be refused there. The refusal in lower.rs `check` stays for releases before 2.1. MDV-151 would then say: the message has the first written spelling.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 11:32 → 11:40 runtime-engineer (code only; join of five tasks and answers to review 1)
- 2026-12-29 10:53 → 11:09 runtime-engineer (code only; about 9 min of it were T0929)

## Result

**Joined tree (replaces the single patches): /home/demo/Workspaces/koopa-rs-join-t1002**, on batch294 569d9b11d, T0929 + T1002 + T1061 + T1103 + T0992, uncommitted (all staged), patch ~/.cobaltite/patches/batch295/join-t0929-t1002-t1061-t1103-t0992.patch. NEVER COMPILED: only rustfmt's syntax check and `precheck.py text` were run.

Review 1 answered there: UDI080 is asked after the join of all sources too (`check_classes`, ir/src/objects.rs), cases mdv-187-* with two files, MDV-187 and 188; levels refuse, measured, unguaranteed in guide_directives.rs, one file and two; METHOD-ID and INVOKE in mdv-189-* and in the guide; programs with AS are not in `cut_programs`. CALLS-615 to 623 are now CALLS-660 to 668.

#### The common run (M = machine id; from the main checkout)

```
R="tools/dev/pool-run.sh $M /home/demo/Workspaces/koopa-rs-join-t1002"
# 1. compile, then write the two generated files
$R 'cargo check --locked --workspace --tests'
$R 'COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified; COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options::dump'
#    fetch both from ~/src-join-t1002 on the machine into the tree, BEFORE the next pool-run (it sends the tree again):
#    crates/cobaltite-java/src/Unspecified.java and crates/cobaltite-rules/tests/options_dump/hashes.tsv; read their diffs
# 2. the libraries
$R 'cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-core -p cobaltite-grammars -p cobaltite-parser -p cobaltite-semantics -p cobaltite-backend -p cobaltite-graph -p cobaltite-ir -p cobaltite-interp'
$R 'cargo test --locked --no-fail-fast -p cobaltite-java --test unspecified --test micro_focus --test markup --test names_in_source_encoding --test objects --test files_and_calls'
# 3. the command
$R 'cargo test --locked --no-fail-fast -p cobaltite-cli --test directive_cases --test call_cases --test guide_directives --test unspecified --test check_for --test project --test arithmetic_cases --test graph --test graph_cases --test lint --test lint_names --test compile --test three_ways'
# 4. golden (core and the word stage changed)
$R 'COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden'
# 5. after the commit
$R 'tools/dev/precheck.sh 569d9b11d'
```

Read each output for `test result|FAILED|panicked|error:|overflow|signal|Skipped`. Counts of points in the unspecified tests may need one more (UDI080).

State before the review (single tree):

Blocked: waits for a machine. Code, tests, docs and design written, compiled (workspace check without warnings), NO test run. Uncommitted in ../koopa-rs-t0929-perform-type on cdef2dbed; patch ~/.cobaltite/patches/batch294/t1002-uncommitted.patch (36 files). It goes on top of 7410454ae.

To run: Unspecified.java anew (new point UDI080) and the counts of the unspecified tests; options hashes; rules, grammars, parser (reserved), semantics, interp (micro_focus, mf_assign_printer), java (unspecified, micro_focus), cli (directive_cases, guide_directives), design_cases, docs_contents, manual_pages; golden full (core and word stage changed); precheck.

At the merge: MDV-175 to 185 go out of design/cases/rules-to-code.tsv of t0997-mf-research (moved into mf-directive-values.tsv).

Affected: names longer than the limit were refused, now they are cut with a warning; new refusals are CALL, CANCEL, SET TO ENTRY with the whole name (UDI080), two EXTERNAL records made the same, and names over the limit in ISO-2022-JP. Told in docs/using/directives.md (en, zh, ja).

## Notes for others

### Research, 2026-12-29

Rows: `design/cases/rules-to-code.tsv`, page `design/rules-to-code.md` (branch t0997-mf-research, 85765e506). A row moves with its id into the table of its area, with its case program, when it is coded. MDV-175 to 185; evidence `#mf-names-cut`. Words are cut also in PROGRAM-ID, EXTERNAL, ASSIGN and XML/JSON tags (COBCH1006), literals are not; that it holds for outside names follows, no page says it of them by name. MDV-040 and MDV-150 are too wide and are replaced. New point: only CALL or CANCEL with the whole name of a cut PROGRAM-ID (MDV-177).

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
