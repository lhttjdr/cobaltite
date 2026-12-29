---
id: T1055
title: Strings and functions - valid forms refused or wrong
short: 字符串与函数：合法写法被拒
state: blocked
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t0892-audit-strings-functions
branch: t0892-audit-strings-functions
depends: [T0892]
claims: [crates/cobaltite-interp (UNSTRING, functions), crates/cobaltite-java (functions)]
progress: 80
batch: 294
---

## Brief

From the audit T0892 (tasks/T0892-*.md, section Defects, with causes and lines; rows in design/cases/strings-functions.tsv of koopa-rs-t0892-audit-strings-functions). NUMVAL-F('1.5E3') gives 1500 though the page wants a sign in the exponent (STF-196). Refused though valid: a fraction as start or length (STF-112), UNSTRING into COMP, COMP-3, COMP-5, NUMVAL and NUMVAL-C with DECIMAL-POINT IS COMMA, functions E and PI (their pages give the value). UAR012 gets the level unguaranteed that runs SQRT and the like for MF (the policy: every registered point has it); refused stays the default.

## Log

## Time

- 2026-12-29 08:48 → 08:55 runtime-engineer (reading, probes)
- 2026-12-29 09:02 → 09:06 runtime-engineer (reading, code written as a script, not applied)
- 2026-12-29 09:15 → 09:31 runtime-engineer (code, rows, tests, docs)

## Result

Code in run, compiled and Java, cases STF-283 to 292, tests, docs in three languages. Patch batch294/t1055.patch, on top of t0892-review1.patch. Never compiled. To run: strings_cases (COBALTITE_WRITE_CASES=1 writes the ways), design_cases, every_form, manual_pages, docs_contents, json, unspecified; packages cobaltite-rules, -runtime, -semantics, -ir, -interp, -java, -llvm, -native; parser diagrams; clippy; precheck. Generated there: crates/cobaltite-java/src/Unspecified.java (COBALTITE_WRITE_UNSPECIFIED=1), crates/cobaltite-rules/tests/options_dump/hashes.tsv (COBALTITE_WRITE_OPTIONS_DUMP=1).
Not done: a mantissa of more than 16 digits with an exponent in NUMVAL-F.

## Notes for others
