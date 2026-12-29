---
id: T0872
title: Audit of finished work - plan of the other areas
short: 补查总计划
state: dropped
priority: high
owner: pm
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
depends: []
claims: [design/cases/plan.tsv]
updated: 2026-12-30 04:28
---

## Brief

Asked by the user on 2026-12-29: finished work was reviewed without a list of cases, so defects may be left; all other areas are audited too ("肯定需要"), and it must not happen again. Areas: T0891 to T0904. Tools against a repetition: T0887 (three ways compared), T0888 (graph against a run), T0889 (every form has a row).

## How an audit is done

1. The table from the manual, not from the code: `design/cases/<area>.tsv` and a page `design/<area>.md` (format: design/README.md). Dimensions: .claude/skills/task-work/cases.md. Rows whose failure is silent first (wrong value, data, status).
2. Each expected result has its page ID, opened and read; or "measured" with the file (Oracle Database Free, cobc for GnuCOBOL dialects); or `unsettled`. Never the output of our own program.
3. Every row is run as a small program: run, compiled, Java, and check, lint, graph where they read the form. Output, messages, exit status and files are compared.
4. One test file runs all rows. A row marked `defect` which holds fails it, and so do a missing program and a row without an expectation. Two rows with the same statement expect the same.
5. Defects under "## Defects" of the task file: program, output, expected result, page; by severity (silent wrong result; valid code refused; wrong message), and where else the same mistake is likely. They are not corrected in the audit.
6. A reviewer checks the expected results before a correction begins.

## Result

Yield so far: T0869 232 rows, 17 defects; T0871 261 rows, 25 defects.

## Forms (T0889)

7,134 forms of the syntax diagrams (Micro Focus 6,339, Pro*COBOL 431, OpenESQL 364) stand in 18 lists, design/open-forms/*.txt; none is named by a row yet. "Open" means not shown by a row, not that it does not work. An audit takes the list of its area with it: rows that exist get their `forms` first. The estimates of the audits still to come (2 h each) do not hold this yet: set them again after the first list.
- 2026-12-29 17:33 pm: nobody works on it; planned.
- 2026-12-30 04:28 pm: a plan whose areas are all given out: T0898, T0900, T0902, T0904, T0918
