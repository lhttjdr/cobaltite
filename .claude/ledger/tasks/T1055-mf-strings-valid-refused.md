---
id: T1055
title: Strings and functions - valid forms refused or wrong
short: 字符串与函数：合法写法被拒
state: running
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

## Review 1 (RETURN)

T1055: RETURN (points 1 and 2 give a wrong character without a word). T1056: PASS BY READING, with doubts 7 and 8 to settle.
Reading only. Both task files say "Never compiled", and there is no commit or test count, so neither verdict replaces the pool run. I changed nothing.

**T1055**
1. Bug, `crates/cobaltite-ir/src/operands.rs:371-388` (`position_in_item`): MAX, MIN, SUM, RANGE and REM with a result that is no integer are in floating point by their pages (HRLHLHPDF70T, 70X, 71F, 718, 719; `design/strings-functions.md:73` says so too). They are handled as fixed point: `A(FUNCTION MAX(2.6 1):1)` is cut to 2, but HRLHLHCLANU045F005 rounds it to 3. Design rule 3 (line 59) omits them, and I found no row for them.
2. Bug, `operands.rs:1208` and `1215`: `is_numval` includes NUMVAL-F, but its result is always a floating-point approximation (GUID-5166B535), also when it is an integer. `A(FUNCTION NUMVAL-F("5") / 2:1)` is cut to 2; by the page it is rounded to 3. The decision at design line 77 names only NUMVAL. Alone, NUMVAL-F is rounded correctly. A row is needed.
3. `crates/cobaltite-ir/src/strings.rs:652` (STF-283): the refusal "the page does not tell how many characters" (COMP, COMP-3, COMP-5 without DELIMITED BY) is a point no manual settles. It has no registered code, and I found no search record in `docs/evidence/README.md`. Register it, or record the search.
4. NUMVAL-F takes over 16 digits before an exponent, which its page forbids, without a word. Only design line 100 says "not yet refused"; the guide and the table do not. Refuse it, or make it a task.
5. Right by reading: decimal comma, exponent sign and original text in messages agree in Rust and Java. UAR012 is refused at `refuse` and `measured`, with one warning at `unguaranteed`. Edited, COMP, COMP-3 and COMP-5 receivers go through the general move in Java too (`texts.rs:603`). Literals with decimals are cut, COMP-1 items rounded. The guide has old and new for NUMVAL-F.
6. Not verified: equal results of run, compiled and Java (the rows still have `?` for the last two); a lone COMP-1 start in native and Java; UNSTRING of national or DBCS items after the change to `characters(from, 0)`.

**T1056**
7. Doubt, "at every release": I found the rules for the STRING receiver, the STRING POINTER and COUNT IN in Net Express 3.0, 3.1, 4.0 and 5.0, Server Express 1.0 and 2.0, Object COBOL 4.1, Enterprise Developer 2.1 and Visual COBOL 12.0. My search had no hit in Server Express 4.0 SP2 and 5.1, COBOL 3.2.20, Object COBOL 4.1.10 and Visual COBOL 2.0 (perhaps only another file format). It gave nothing in any edition for the argument class of REVERSE, and I did not search UPPER-CASE, LOWER-CASE, TRIM or the UNSTRING POINTER. Name the editions read, or limit the claim.
8. Doubt, `crates/cobaltite-semantics/src/types.rs:1357`: `function()` goes by name only, also for `functionWithoutKeyword`. A user-defined function named TRIM or REVERSE with a numeric argument could be refused wrongly. Not tried; a test should settle it.
9. Right by reading: the four errors are only for Micro Focus. Tests show IBM and GnuCOBOL unaffected for STRING, POINTER and COUNT, but only GnuCOBOL for the functions: add IBM. Part of a group is accepted, varying lengths are not measured, and COMP-5, COMP-X and NOTRUNC go by bytes. The guide has who, old, new and a corrected example in en, zh and ja; `AB12C3044321` is right by hand.
10. Minor: "Until now they were accepted" in the guide is history wording. The "Result before" column already says it.

**Table T0892:** my 21 points are answered, by reading the new rows. Not re-read: whether the UNSTRING rule I named is now marked [ANS85] in the design page. Points 1 and 2 need new rows.
