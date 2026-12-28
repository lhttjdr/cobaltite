---
id: T0892
title: Audit of finished work - STRING, UNSTRING, INSPECT, reference modification, intrinsic functions
short: 补查：字符串和函数
state: review
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0892-audit-strings-functions
branch: t0892-audit-strings-functions
depends: []
claims: [design/cases/strings-functions.tsv]
size: M
estimate_h: 2
actual_min: 31
progress: 85
updated: 2026-12-29
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: STRING, UNSTRING, INSPECT in all forms, with overflow, pointers and overlapping items; reference modification at its limits; intrinsic functions, national data included.

## Cases

`design/cases/strings-functions.tsv`, 248 rows (STF-001 to STF-248), pages of VC 11.0 ja: 204 ok, 18 refused, 16 defect, 10 unsettled. Programs: `apps/cobaltite-cli/tests/strings_cases.txt`, driver `strings_cases.rs` (form of arithmetic_cases). Design page: `design/strings-functions.md`.
Run with `run` of the main checkout's binary (00:53) only. Never compiled or run: the driver, the compiled programs, Java, check, lint, graph. The columns `compiled` and `java` are taken from `run` and, for what Java does not have, from the compatibility tables; the first pool run decides them. Not committed for this reason.

## Defects

Seen with `run` of the older binary. Between it and batch293 (6392beb6e) the diff of the files concerned (ir `strings.rs`, `functions.rs`, `operands.rs`, interp `strings.rs`, runtime `functions.rs`) has nothing on these points; the causes named were read in batch293. S = silent wrong result, V = valid code refused or stopped, A = what the page forbids is accepted, M = message.

1. **S, INSPECT evaluates subscripts late** (STF-242, 243, 244; HRLHLHPDF90C: "once, at the start of the statement"). `INSPECT T(I) TALLYING I FOR ALL "A" REPLACING ALL "A" BY "x"` on ABAAZZ, I = 1: gives ABxxZZ, page xBAAZZ. `TALLYING I ... N(I) ...` adds to the wrong counter (002 for 200), and so does BY T(I)(2:1). Cause: `Tally` and `Replace` are two operations, each evaluates its places itself (`ir/src/strings.rs` inspect, `interp/src/strings.rs` tally, replace). The same order is likely in native and Java.
2. **S, NUMVAL-F takes an exponent without a sign** (STF-196; GUID-5166B535, HRLHLHPDF790): `NUMVAL-F("1.5E3")` gives 1500, while TEST-NUMVAL-F of the same text gives 5, not conforming.
3. **V, a fraction as start or length stops the run** (STF-112; HRLHLHCLANU045F005: a fixed-point result is cut). `A(5 / 2:1)` ends with `A(0:1) is not within its 6 characters`; page: A(2:1). The message shows a 0 which the program does not have. Cause: `to_integer().unwrap_or(0)` in `interp/src/lib.rs:2207`, `native/src/lib.rs:969` and `native/src/calls.rs:333`; Java not looked at.
4. **V, UNSTRING into COMP, COMP-3, COMP-5** (STF-041; HRLHLHPDFC0B, rule marked MF: any numeric usage which MOVE takes): "has to have USAGE DISPLAY here" (`ir/src/strings.rs`, `receiver`).
5. **V, INSPECT ... TRAILING**, TALLYING and REPLACING (STF-098, 099; HRLHLHPDF90C, format 5): "not supported".
6. **V, NUMVAL and NUMVAL-C with DECIMAL-POINT IS COMMA** (STF-162; HRLHLHPDF710, 711): "not supported".
7. **V, E and PI refused as UAR012** (STF-136, 137; HRLHLHPDF70F, 715): the pages give the value to 18 digits, so the text of UAR012 ("none of which tells their digits") is wrong for these two.
8. **V, INSPECT TALLYING of a function** (STF-096; HRLHLHPDF90C: identifier-1 is a sending item, and function identifiers are named in the general rules): "not supported".
9. **A, STRING into a group** (STF-220; HRLHLHPDFC07: elementary).
10. **A, UNSTRING with COUNT IN or DELIMITER IN without DELIMITED BY** (STF-067; HRLHLHPDFC0B).
11. **A, REVERSE of a number** (STF-198; HRLHLHPDF71A: alphabetic, alphanumeric or national).
12. **A, POINTER too small for the size of the receiver and 1** (STF-034; HRLHLHPDFC07; UNSTRING has the same rule, not tried).

Points for a decision, `unsettled` in the table:
- Items which share storage in STRING, UNSTRING, INSPECT: undefined by the pages, run without a word (STF-036, 070, 107, 108).
- UNSTRING rule 21 against rule 22 (MF) on when subscripts are evaluated (STF-071, 248): ours is rule 21.
- STRING with the pointer as subscript (STF-246, 247), and with a pointer of 0 where nothing is moved (STF-037): no page.
- UAR012 also refuses MEAN, MEDIAN and MIDRANGE where the result is exact (STF-146), and `--unspecified UAR012=unguaranteed` changes nothing, so SQRT and the like have no way at all for MF.

Not covered: rows do not name `forms`, so `design/open-forms/strings-functions.txt` still has its 682 lines; ANSI85 and OSVS restrictions on reference modification; dynamic-length items; CHAR-NATIONAL; the pages of JVM, BS2000 and ACU.

## Time

- 2026-12-29 08:16 → 08:47 runtime-engineer

## Log

- 2026-12-29 08:47 runtime-engineer: pages read, 248 programs written and run with `run`, table, page and driver written.

## Result
