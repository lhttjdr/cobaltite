---
id: T0889
title: Every form of a syntax diagram has a row in the case tables
short: 语法形式全覆盖
state: review
priority: high
owner: docs-writer
worktree: ../koopa-rs-t0889-every-form
branch: t0889-every-form
depends: [T0873]
claims: [design/open-forms, design/README.md, crates/cobaltite-rules/tests/every_form.rs and design_cases.rs, crates/cobaltite-parser/tests/diagrams.rs, common/diagram.rs, diagrams/procobol, tools/dev/precheck.py]
size: M
estimate_h: 3
actual_min: 20
progress: 100
updated: 2026-12-29 02:22
commits: [ea62e4c7d]
---

## Brief

Cases were missed because the author lists them from memory. The forms are in the repository already: crates/cobaltite-parser/tests/diagrams (specs of the manuals' syntax diagrams).

- A test lists the forms of each statement and clause (each alternative, each optional phrase present and absent, each class of operand) and looks for a row in design/cases which names it. Missing ones stand in a list by area with a count that may only go down.
- Micro Focus and Pro*COBOL first.
- Each row says how it goes in run, compiled, Java, check and graph; `not looked at` is a state which counts as open, never as right.
- When an area has been audited, its forms leave the list; from then on a new form without a row fails.

## Design

- **Key**: `<book>/<diagram>:<shortest text of the part>`, in a column `forms` of a table (with `check` and `graph`), several with `; `.
- **One form**: the shortest text of the diagram; each other alternative; each optional part present (absent is in the shortest text); a repetition; each class of an operand (qualified, subscripted, reference-modified; in SQL host variable, with indicator, group, table). No products of these. Noise words are none. Types, sizes, rules in the text of a page and directives are not in the diagrams and not in the forms.
- **Answered**: rows which name it say for all of run, compiled, Java, check, graph how it goes; `not looked at` and `no-test` answer nothing, `defect` and `refused` do.
- **Lists**: design/open-forms/<area>.txt, `open: N` and the keys. The test fails for a form on neither, for an answered one still listed, and for a wrong count. That a list does not grow is checked by precheck.sh against main (a test cannot see main).
- **Pro*COBOL**: no diagram specs so far. Its forms are the 60 diagrams of appendix E of the guide (12.2 to 26, CONNECT in three versions), transcribed into diagrams/procobol. The statements of SQL and PL/SQL themselves are in the books of Oracle Database: T0898.
- **Size**: 7134 forms: Micro Focus 6339, Pro*COBOL 431, OpenESQL 364.

## Time
- 2026-12-29 01:45 → 2026-12-29 01:54 docs-writer: 9 min (then T0873, return)
- 2026-12-29 02:12 → 2026-12-29 02:22 docs-writer: 11 min

## Cases

In the unit tests of every_form.rs and precheck_test.py.

## Log
- 2026-12-29 docs-writer: ea62e4c7d on top of T0873 (01434891b). Pool i-039d74b59e1fcab2b was full (96 GB) at 02:15; removed the build folder of T0873 there. every_form, design_cases, manual_pages, docs_contents, diagrams: 0 failed; precheck.sh ok (195 s).

## Result

| List | Open | List | Open |
| --- | --- | --- | --- |
| calls | 336 | control-flow | 521 |
| copy-replace | 88 | data-description | 311 |
| files | 710 | jvm-cobol | 1135 |
| move-arithmetic | 431 | objects | 394 |
| openesql | 364 | other-dialects | 315 |
| procobol-statements | 431 | program-structure | 335 |
| reports | 227 | screens | 410 |
| strings-functions | 436 | tables-sort | 238 |
| threads | 74 | xml-json | 378 |

No row names a form yet: every audit fills the column for its area and takes the forms from its list (design/README.md, "Forms").

- The lists were split by the titles of the pages; a form in the wrong list can be moved by hand.
- No audit task has data-description, program-structure, threads, xml-json and jvm-cobol.
- The specs of Pro*COBOL are read for the forms only: the grammar is not checked with them yet. SYSBACKUP in CONNECT (from 21 on) was not looked at in the product.
