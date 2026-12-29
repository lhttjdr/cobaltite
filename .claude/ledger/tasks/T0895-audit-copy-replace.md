---
id: T0895
title: Audit of finished work - COPY, REPLACE, conditional compilation, source formats
short: 补查：COPY、REPLACE
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0895-audit-copy-replace
branch: t0895-audit-copy-replace
depends: []
claims: [design/cases/copy-replace.tsv]
size: M
estimate_h: 2
actual_min: 0
progress: 80
updated: 2026-12-29
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: COPY REPLACING with partial words and nested copybooks, REPLACE, $IF and $SET, fixed, free and variable format, continuation, tabs, Shift_JIS.

## Cases

`design/cases/copy-replace.tsv`: 151 rows (CPR 42, RPL 12, MIF 24, ISC 27, SRF 35, PCS 11). Expected results from the pages. In the worktree, not committed.

How far each is known: every row was run by hand with `run` (binary of main 1b656d435a; `crates/cobaltite-cobol/src/sources` and `Directives.kg` are the same in batch293) and with `check`. Rows which hold are `no-test`, as no cargo test has run; compiled and Java are `read`, not tried for these programs. No form is answered yet; the forms which the programs have are in the scratch file forms.json (t0895).

CPR-002: the expected third line was first misread (12); by the page `A B` matches first, so 15, which is what came when run again.

## Defects

Silent wrong result (high):
1. `$IF` does not know constants of `$SET CONSTANT N(3)`: MIF-001, 002, 003, 005, 006. Cause: the grammar gives node `constant` (Directives.kg:476), `define_constants` in conditional_compilation.rs reads only `setting`.
2. Level 78 is no constant of `$IF`: MIF-007 to 010.
3. `$IF <directive> SET` is always false; with a parameter both branches run: MIF-013, 015 to 018.
4. Conditions not understood keep all branches without a word (calculations, names with a digit first): ISC-001, 002, 007, 008. `check` and `lint` say nothing either.
5. `>>DEFINE V AS 10 * 2` is kept as text: ISC-004, 005, 006.
6. Alphanumeric values of digits compared as numbers; X"41" is not "A": ISC-019, 020.
7. REPLACE goes on into the next separately compiled program: RPL-002.
8. `:` in pseudo-text: `==(1:2)==`, `==W(1:==` do not match: CPR-004, 005. Cause: `non_blank_program_text`, preprocessing/replacing.rs.
9. `==>==` replaces inside `>=`, `==*==` inside `**`: CPR-007.
10. REPLACE in a comment-entry takes effect: RPL-010.
11. Pro*COBOL: REPLACE changes SQL text and host variables: PCS-004, 005. Drawn from the order of precompiler and compiler (GUID-0499C071); no page of the guide names REPLACE.
12. `$IF`, `>>IF`, IFDEF without their end: the rest of the source is dropped without a word: MIF-022, ISC-026, PCS-003.

Valid code refused:
13. An apostrophe in `/* it's */` in EXEC SQL: PCS-009.

Told by run, not by check:
14. CPR-042 (programs of RPL-007, RPL-008, SRF-009, PCS-006).

Invalid code accepted (low): CPR-020 to 023, 026; RPL-012; MIF-012, 023; ISC-009, 012, 013, 027; SRF-008, 021; PCS-002.

Unsettled (the full evidence-search is not done): CPR-027, SRF-007, SRF-015.

To check: `$DISPLAY` (HRLHLHCOMP0K) shows nothing and the docs do not say so; no row.

## Log

- 2026-12-29: table, page, programs and test (`apps/cobaltite-cli/tests/source_cases.rs`, `source_cases.json`) written; the test is not compiled and has not run (rustfmt syntax check only).
- A first script for the table was blocked by the check of auto mode: it would have written `ok`, `yes` for all three ways and a test name for rows no test had run. Not done; the table says what was seen.
- With a machine: cargo check --tests; `-p cobaltite-cli --test source_cases`; then rows which hold become `ok` or `refused` with the test's name and their forms; `design_cases`, `every_form`, `manual_pages`; commit; precheck.

## Time

- Started 2026-12-29 08:16; interrupted 08:48 to 09:10 and for T0999 and T0996.

## Result

Written, waits for a machine.
