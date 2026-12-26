---
id: T0682
title: Micro Focus - directive PROTOTYPE and IS PROTOTYPE with CALL ... AS (pieces F and G)
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 1.2
actual_min: 56
progress: 100
commits: [b517bde34, 53b2341ab]
updated: 2026-12-27 01:33
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0681-prototype-rest
depends: [T0679]
---

## Brief

Pieces F and G: PROTOTYPE RELAXED, NORMAL, STRICT (REQUIRED and the severity from 6.0 on, HRCDRHCDIR7K); IS PROTOTYPE from level 12 through REPOSITORY and CALL ... AS (HRLHLHPDFX02, HRLHLHPDF206).

Evidence, files and page IDs: tasks/T0657-mf-program-prototypes-callconv.md, Result. Points P1 to P8 are registered with a code and tested where they occur. Docs in three languages.

## Time

- 2026-12-26 20:04 → 20:41 runtime-engineer (one session for T0756, T0681 and T0682; 22 min of it here)
- 2026-12-26 20:51 → 21:01 runtime-engineer (one session for T0681 and T0682; 8 min of it here)
- 2026-12-26 21:05 → 21:12 runtime-engineer (one session for T0681 and T0682; 4 min of it here)

- 2026-12-26 21:15 → 21:17 runtime-engineer (review 3, both tasks; 3 min of it here)
- 2026-12-27 00:46 → 01:33 runtime-engineer (EC2, one session for T0756, T0681, T0682, T0770; 19 min of it here)

## Log

- 2026-12-27 01:33 runtime-engineer: tested on EC2, committed b517bde34.
- 2026-12-26 21:17 runtime-engineer: review 3 done (wording of docs/using/calls.md; its settings and commands run in cobaltite-cli tests/unspecified.rs); T0681.patch renewed, nothing compiled; blocked: needs EC2.
- 2026-12-26 21:12 runtime-engineer: review 2 done: docs and guide; patch renewed, nothing compiled; blocked: needs EC2.
- 2026-12-26 21:01 runtime-engineer: five review points done; patch renewed, nothing compiled; blocked: needs EC2.
- 2026-12-26 20:41 runtime-engineer: code, tests and docs written, nothing compiled; blocked: needs EC2.
- 2026-12-26 12:42 pm: created from the split of T0657.

- 2026-12-27 02:55 pm: merged with batch 283, main d97682a06.

## Result

PROTOTYPE: all values are taken (HRCDRHCDIR7K), REQUIRED, OPTIONAL and the severity from level 21. SEVERE is refused at every level of the policy; a missing prototype with REQUIRED is UCA030. DELIMITED with STRICT is refused, as the page is silent on the copy.

CALL ... AS, CALL of a program prototype and AS NESTED (new `crates/cobaltite-semantics/src/prototypes/called_as.rs`): from level 12. BY CONTENT an argument of another description is converted (run and compiled; Java refuses the copy). UCA031 also counts for program prototypes. Not supported: listed in execution.md, "Call prototypes of Micro Focus".

Tests: options.rs `micro_focus_prototype_hrcdrhcdir7k`, mf_directives, ten new tests in micro_focus_prototypes.rs, `call_as_before_level_12_...`, semantics `what_call_as_takes_...`, Java `call_as_...`, `call-prototypes-as-mf` (compiled).

Patch and EC2 commands: T0681, Result.
- 2026-12-26 20:43 pm: review started; tests in the next EC2 round (batch 283).

After the review:

1. Another number of arguments is executed (HRLHLHPDF620S001). A missing parameter which is used ends the run with "B is used, but the program was called without it" (run, compiled); Java refuses the CALL when it translates, if the program names the parameter at all. Tests: `another_number_of_arguments_of_call_as_...`, Java `call_as_...`, `call-prototypes-as-mf` and the new `call-prototypes-missing-mf` (compiled).
2. RETURNING of object references by SET (HRLHLHPDFC03; new `prototypes/classes.rs`): superclass, FACTORY, ONLY, interface; classes are the same by their CLASS-CONTROL file. If the source does not have the classes between, the CALL is taken and the object is checked when it comes back, as SET does. Refused as not followed: ACTIVE-CLASS, another interface, FACTORY with an unknown superclass. Tests: semantics `object_references_after_returning_of_call_as_...`, interp `returning_of_call_as_...`.
3. BY CONTENT uses the check of the MOVE statement (`types::why_not_moved`), before the run; also for level 78 and LENGTH OF to PIC A, which MOVE itself does not check.
4. SEVERE decides UCA030 only; UCA034 and UCA035 follow their level, as no page tells whether they are errors. Docs and test say so.
5. NESTED cites lhpdf602 of Server Express 4.0 SP2.

Programs which run on main and stop: see T0681, Result.

### Review

2026-12-26 20:50 reviewer, T0681.patch on 2189b8564 (by reading, nothing compiled): **RETURN**, three points. Levels are right (REQUIRED, OPTIONAL, severity: absent from the pages of 2.1 to 5.0, present from 6.0; CALL ... AS from 12).

1. crates/cobaltite-semantics/src/prototypes/called_as.rs:138: another number of arguments is an error at every level, citing HRLHLHPDF620S001. That page has a Micro Focus extension which allows it: more arguments "are ignored", more parameters "must not be referenced"; HRLHLHPDF804: "The number of operands need not be identical". Same text in lhpdf620 of Server Express 4.0 SP2. CALL PX USING A for a header with two parameters is valid and refused with a wrong reason. Execute it, or say "not supported" and list it in execution.md.
2. called_as.rs:412-418 (returning_as): an object reference fits only if universal or of the same class. HRLHLHPDF620S008 has the rules of SET, so a header returning Dog fits an item of its superclass Animal. Refused as "does not conform". No test.
3. called_as.rs:357 (converted): the rules of MOVE are not checked (HRLHLHPDF620S005: "the same as for a MOVE statement"). BY CONTENT 7 for PIC A(3), or a PIC A item for PIC ZZ9, runs, while the MOVE is refused (rules/common.toml, moves). check_move in ir/statements.rs does not know these classes.

Doubt: with SEVERE, UCA034 and UCA035 still follow the policy, while execution.md says what does not fit is refused at every level.

Fine: STRICT and NORMAL, SEVERE before the policy, Java refuses the converted copies when translating, UCA030 and UCA031 texts equal in calls.toml, Unspecified.java and the docs, NESTED converts (lhpdf602 of Server Express 4.0 SP2 names it; HRLHLHDPF602 of 2.1 and 11.0 leaves it out, so cite lhpdf602).
- 2026-12-26 20:51 pm: review RETURN; decisions sent to the author.
- 2026-12-26 21:02 pm: second review started.

### Review 2

2026-12-26 21:04 reviewer, renewed T0681.patch on 2189b8564 (by reading, nothing compiled): **RETURN**, docs only; no defect found in the code. The three points and the doubt of the first review are fixed and tested at their place.

1. docs/using (en, zh, ja) has nothing on program prototypes or PROTOTYPE. Missing: who is affected (CALL ... AS, also AS NESTED, below level 12; REQUIRED, OPTIONAL or a severity in PROTOTYPE below level 21; a CALL ... AS NESTED which does not conform and ran unchecked on main), the messages, what to set (the level; the severity; that no level of `--unspecified` accepts a CALL ... AS which does not conform, so the source has to change). One example each. The list of programs that stop in T0681 lacks these.
2. docs/dialects/compatibility/execution.md:178 (and zh, ja) says a program which refers to a missing parameter ends with a message. In Java the CALL is refused at translation; the list "Not supported yet", entry "in Java", does not have it.

Questions of the PM:
- Java and fewer arguments: not from this patch. The refusal (crates/cobaltite-java/src/calls.rs:471 and 585, `needed` at 700) is the same on 2189b8564 and holds for every CALL. No translation that worked on main stops. It does block programs which test the number of arguments first, already on main: a task of its own.
- "B is used, but the program was called without it": the text and its place are of main (crates/cobaltite-runtime/src/statements.rs:427); the patch changes nothing in interp, runtime, llvm or the Java calls. OMITTED and ADDRESS OF are as on main.
- RETURNING checked when the object comes back: said. execution.md:181 refers to line 104, which says that a class not among the sources is not checked. A link instead of "as above" would help, 77 lines lie between.
- 2026-12-26 21:05 pm: second review: code right; docs, user guide and one test to add. Sent to the author.

### After review 2

execution.md says that Java refuses a CALL with fewer arguments than the program names (to go again with T0770), and links to the rule on objects that come back. The user guide docs/using/calls.md has CALL ... AS, the version and PROTOTYPE: see T0681, After review 2.
- 2026-12-26 21:13 pm: last look at docs, guide and tests started.

### Review 3

2026-12-26 21:14 reviewer, patch of 21:12 (by reading, nothing compiled): **RETURN**, wording of docs/using/calls.md (en, zh, ja) only; no new review needed after it.

1. "The directive PROTOTYPE": the example for cobaltite.toml has `[source]` and `directives` without `dialect = "mf"`. Copied as it is into a new file it is an error, "directives are only for the dialect mf" (crates/cobaltite-project/src/config.rs:584). Add the line. No test reads the TOML and command examples of the guide.
2. "The version": both messages are said to come with a version "as in MF:2.3U2". That is Visual COBOL 2.3, above level 12, so only the message on PROTOTYPE comes there; the one on CALL ... AS needs a level below 12, as MF:10.
3. "before the first line of one program" does not name `$SET`. Add the line to copy: `$SET PROTOTYPE"REQUIRED WARNING"`.
4. "Another number of arguments than parameters is allowed" does not say that the translation to Java refuses fewer; drop this if T0770 is in the same batch.

The rest agrees with the code: values and defaults of PROTOTYPE, each directive sets all three parts, levels 12 and 21, SEVERE, no level for CALL ... AS.
- 2026-12-26 21:15 pm: PASS after the wording of calls.md; no new review.
- 2026-12-26 21:21 pm: paused by the user (token limit); agent stopped, work uncommitted in the worktree, may be ahead of the saved patch. Resume here.
- 2026-12-27 00:32 pm: resumed.
- 2026-12-27 00:36 pm: complete; waits for the EC2 round.
- 2026-12-27 00:45 pm: box up; compile, test, commit.

### EC2, 2026-12-27 01:33

Committed in b517bde34 (with T0756 and T0681). Changed on EC2 after the review:
- Grammar: `CALL identifier AS X` took `AS X` as an object view, so an item before AS (HRLHLHPDF804) was refused. `nameBeforeAs` in Cobol.kg. So FLAG now reports `CALL ID1 AS NESTED` and `CALL PP1 AS NESTED` for the dialects without the format: eight `known:` gaps of lrpdf829.ebnf are gone, overview regenerated.
- The guide's command line is `--directives 'PROTOTYPE"REQUIRED WARNING"'`: in parentheses a parameter cannot have spaces (HHBUCHCOMP08), which is refused as before.

Tests on the final tree: check 0 warnings; rules, ir, native, parser, java, cli, interp sql and micro_focus_prototypes: 0 failed. Before the last docs and spec changes: grammars, semantics, all of interp, golden full with NIST: 0 failed (NIST Java and compiled skipped, for the merge batch).
- 2026-12-27 01:33 pm: committed, tests green; short review of the grammar point.

### Review 4

2026-12-27 01:34 reviewer, b517bde34, only what changed after Review 3 (by reading): **PASS**.

- Grammar: `nameBeforeAs` is used only in format 3 of CALL. INVOKE, `objectView` and `identifier` are unchanged. The dialects and FLAG values which format 3 excludes read as before; in the others an object view exists only for MF, so only MF reads differently. There `CALL x AS class` was an object view, which is no name of a program, and is now a program prototype: refused either way, with another message. The eight `known:` gaps which went are right: FLAG now sees the box of the format.
- calls.md: `dialect`, `$SET` and the text of UCA031 are right.
- Small: `--directives 'PROTOTYPE"REQUIRED WARNING"'` works in a POSIX shell. In cmd.exe the single quotes do not quote, and Windows PowerShell 5.1 drops the inner quotation marks. For cmd.exe: `--directives "PROTOTYPE\"REQUIRED WARNING\""`. docs/using/input/README.md has the same form, so better one task for both.
- 2026-12-27 01:34 pm: PASS.
