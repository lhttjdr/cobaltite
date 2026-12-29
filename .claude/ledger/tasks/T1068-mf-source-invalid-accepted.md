---
id: T1068
title: COPY, REPLACE and directives - invalid code accepted, check silent
short: COPY/REPLACE：非法写法未报
state: blocked
priority: high
size: S
estimate_h: 4
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1068-invalid-forms
branch: t1068-invalid-forms
depends: [T0895]
claims: [crates/cobaltite-cobol, crates/cobaltite-semantics]
progress: 70
batch: 295
---

## Brief

From the audit T0895 (tasks/T0895-*.md, defects by severity; its case table in the worktree koopa-rs-t0895-audit-copy-replace). About 15 rows of invalid code accepted, and 4 things which run refuses while check is silent. Do the 4 of check first.

## Cases

`design/cases/copy-replace.tsv` in the worktree (programs in `apps/cobaltite-cli/tests/source_cases.json`): 21 defect rows now expected to hold, about 26 new rows. The table is written in the state expected from the run; no row has run yet.

## Log

- 2026-12-29: code, tests, design page, guides (en, zh, ja) and compatibility rows written on c0e4fd871, uncommitted. Nothing built or tested: no machine; only the syntax check of rustfmt.
- Order done: `GOBACK. END PROGRAM X.` on one line (places.rs), what run refuses and check did not tell (parser.rs), then the invalid forms.
- `crates/cobaltite-parser/tests/micro_focus.rs`: the test of the `$` lines expected no message; it now expects the text of `$DISPLAY`, which is told (HRLHLHCOMP0K).

From the reviews of T1066/T1067: MIF-037 ($IF in a copybook, $END in the source) is accepted without a word (unsettled); `at_dummy_operand` (replacing.rs, the colon of `(1:2)`) is not limited to MF: GC by cobc 3.2, others by golden; RPL-019 to 021 and SRF-043 to 045 are defects.

## Time

- 2026-12-29 11:11 to 11:26

## Result

Not finished. To do on a machine: build; tests of cobol, parser, grammars, rules (manual_pages, design_cases), semantics, backend, interp; cli source_cases, conditions, guide_replace, guide_directives, input; golden full (parser change); workspace check for warnings; correct the table from the run; commit; precheck. Then T1073 and T1096, on top.

## Notes for others

- Not done: a text-word over 322 characters in pseudo-text of REPLACE is taken (known limit in design/copy-replace.md); the limit of 250 characters of a line of release 2.1 is not looked at.
- MIF-037 ($IF in a copybook, $END in the source) stays unsettled.


The corrected rows count: last review of tasks/T0895-*.md (points 1 to 7, 13 to 17, 21 add or change defects).
