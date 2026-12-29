---
id: T0895
title: Audit of finished work - COPY, REPLACE, conditional compilation, source formats
short: 补查：COPY、REPLACE
state: review
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0895-audit-copy-replace
branch: t0895-audit-copy-replace
depends: []
claims: [design/cases/copy-replace.tsv]
size: M
estimate_h: 2
actual_min: 0
progress: 100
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

## Review 1 (RETURN)

T0895 review by reading: **RETURN**. I read all 151 rows with their programs against the cited pages. I tried about 45 small programs with the old binary. Nothing was changed. The defect rows not named below agree with their pages.

**Wrong or unsupported expected results**
1. **ISC-018**: the program uses `>>IF`, but "different length = not equal" stands only on the `>>EVALUATE` page (GUID-6AF0F900). `>>IF` follows the relation-condition rules (GUID-EA3F430A), which pad the shorter operand with spaces (HRLHLHPDF60C). So "a" = "a " is true and the row is a `defect` (it prints false today). Add an EVALUATE row for the length rule. ISC-019 keeps its result, but its reason and page are wrong in the same way.
2. **SRF-009**: "a hexadecimal literal is on one line" is not on HRLHLHCPRO01U070. It says the characters `X"` must be on the same line (English: ED 2.1, VC 12.0). This program is refusable only because the spaces up to column 72 enter the literal. A hex literal filled to column 72 and continued runs today. Split the row.
3. **SRF-016**: "right after its period" is a comment only if a separator space stands before `*>` (HRLHLHCPRO01U990). `"d".*>x` has none. No page supports the expected result; it is accepted today.
4. **SRF-007** is not unsettled. The quotation-mark rule is only for a literal without its closing mark. Otherwise the next character follows "without any intervening space", so `"abc"` + `"def"` is `"abc""def"`, value `abc"def`. Today it prints `abcdef`: a silent `defect`.
5. **MIF-023**: no page refuses a second `$ELSE`. HRLHLHCOMP0L says the most recent `$IF` condition is reversed; read literally that gives "2", which is what my trial prints. An `$END` too many is also not called an error (HRLHLHCOMP0M). Make it two rows, both `unsettled` until searched.
6. **ISC-016**: the English page of 11.0 and 12.0 (YG_KLQcp4_rj44fxtt1Gug, kof1742953057980) says BINLIT"BOOLEAN" must be in effect. The default is NUMERIC (GUID-9B910ADC). The Japanese 11.0 page lacks the sentence. Row for each edition, with and without the directive.
7. **PCS-004, PCS-005**: GUID-0499C071 speaks only of COPY, not of REPLACE, so `defect` rests on an inference. HRPPRHPREP0F (VC 11.0 ja) says the CP preprocessor passes the effects of REPLACE and REPLACING to the preprocessor above it, for example `P(COBSQL) END-COBSQL P(CP)`. Make both `unsettled`, or `ours:` with the reason. PCS-006 also needs its limit: Pro\*COBOL without CP.

**Wrong page ids (expected result can stay)**
8. SRF-032 and SRF-034 cite HRLHLHDBCS0ZU902, which is "Relation conditions" in every edition here that has it. The split DBCS character is HRLHLHDBCS01S015. That columns are bytes is an inference (`docs/evidence/micro-focus.md`, about line 405).
9. HRLHLHINTR01U904 has only the column table. SRF-012 and SRF-015 need HRLHLHINTR01U906 (indicators). The control character of SRF-012 and any character in columns 1 to 6 (SRF-014) need HRLHLHINTR01U905.

**Programs that prove less than their row says**
10. SRF-010, SRF-019 and PCS-010 hold with `told` empty, so any syntax error passes. 18 defect rows have it empty too, and would pass later on any failure. Give each the words of its message.
11. MIF-004 and MIF-014 hold only because the condition is always false today. Say so in the row.
12. CPR-036 leaves out KEY IS and REDEFINES at level 01 (the page excepts it). CPR-037 has no REDEFINES.

**Missing cases (result today)**
13. COPY in a comment-entry: a comment for ANS85, processed for OSVS (HRLHLHCOMP02). Today it is expanded under MF: a likely defect, sister of RPL-010.
14. `$IF MF SET` with `--dialect MF` is false. So is `$IF ibmcomp SET` with `--directives ibmcomp`, and `$IF P64 SET` takes the else branch. Settings from outside the source have no row; high, same cause as MIF-013.
15. `__unix`, `__windows`, `__native`, `__dotnet`, `__jvm` (F_OHIvRdNqw_07PRG8U6Yw, VC 11.0 en): no row. `__unix` is refused without a platform.
16. `>>IF` with operands of two categories (V AS 10, `V = "10"`), `<` on alphanumeric values, and `V = 1 OR 5`: all forbidden by GUID-EA3F430A, all accepted. `"a" THRU "c"` in `>>WHEN` is forbidden by GUID-6AF0F900 and accepted.
17. `>>IF` in a copybook with its `>>END-IF` in the source: forbidden (GUID-FA468BC8). Today the text between is dropped without a word.
18. DEFINE option without `>>DEFINE … AS PARAMETER`: IS DEFINED is false (GUID-55BBB7F9). It holds, but has no row.
19. Releases: `>>DEFINE` is documented only from 5.0. The older books (levels 11 and 12) have `>>IF` and `>>EVALUATE` on constants, with truncation after each operation (lhcomp06, SE 4.0 SP1). All ISC rows are 11.0 only.
20. SOURCEFORMAT"TERMINAL" (HRCDRHCDIR63, GUID-69AC447D): refused today, no row. Also no row: a comment-entry over two lines in free format (HRLHLHINTR01U008), and pseudo-text-1 of spaces only (HRLHLHCOMP02; accepted today).
21. `$DISPLAY` (HRLHLHCOMP0K) needs a `defect` row, not only a note. MIF-001 replaces the page's `$display` by DISPLAY, so it is not "the example of the page".

**Doubt**
22. CPR-027: the glossary excludes only the word COPY from text-words, so the inner text-name may count as one and be replaced. Check before leaving it `unsettled`.

Not checked: the test file was not compiled, and the English VC 12.0 COPY page was not compared line by line with 7.0.
Trials: /tmp/claude-1000/s/124976812947/scratchpad/t0895-review/try (run.py to run4.py).
Proposed line for cases.md: "a rule cited from one directive's page (`>>EVALUATE`) is tried with that directive, not with its neighbour (`>>IF`), and the English and Japanese pages of one release are compared."

## Answer to the last review (22 points)

Commit cf6c13f8f (on 6392beb6e): 178 rows, 169 programs in `apps/cobaltite-cli/tests/source_cases.json`; 107 hold, 62 give another result and are `defect` rows. All 22 points are in the rows. Rows: 89 ok, 18 refused, 63 defect, 8 unsettled. precheck ok. `forms`, `check` and `graph` were not looked at for all rows and say so.
