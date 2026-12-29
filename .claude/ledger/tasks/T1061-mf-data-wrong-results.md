---
id: T1061
title: Data descriptions - silent wrong results
short: 数据描述：无提示的错误结果
state: blocked
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1061-data
branch:
depends: [T0917]
claims: [crates/cobaltite-semantics (layout), crates/cobaltite-ir, crates/cobaltite-java]
progress: 75
batch: 294
---

## Brief

From the audit T0917 (tasks/T0917-*.md, defects with pages; rows in design/cases/data-descriptions.tsv of its worktree). PIC **** BLANK WHEN ZERO shows blanks where the page says asterisks (DAT-108); a pointer without VALUE is not NULL (DAT-054, page marks it ISO2002); PICTURE of a group dropped without a word; analyze --dialect MF without a project gives wrong COMP lengths: find the cause first.

## Log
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

- T0917: DAT-054 is settled (shown: F), DAT-108 is not a defect (expected: spaces, HRCDRHCDIR1L); DAT-186, STR-015, STR-016 become ok with this task.
- T1002 changes the same places of PROGRAM-ID in lower.rs and calls.rs: a name after AS is a literal and is not cut.
- New finding: BWZSTAR has the default NOBWZSTAR in Object COBOL 4.1 and Server Express 1.0 to 5.1 (cyadir); ours is on for every release.
