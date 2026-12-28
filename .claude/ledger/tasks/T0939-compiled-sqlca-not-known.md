---
id: T0939
title: Compiled programs stop at a failing statement if they look anywhere at a field of the SQLCA that is not known
short: 编译版 SQLCA 其余字段
state: running
priority: high
size: M
estimate_h: 3
owner: docs-writer
worktree: ../koopa-rs-t0939-compiled-sqlca
branch: t0939-compiled-sqlca
depends: [T0909, T0911]
claims: []
progress: 45
---

## Brief

A compiled program that looks anywhere at SQLSTATE, SQLWARN, SQLERRD(5), SQLERRM or a field of the ORACA stops at the first statement which leaves that field unknown, although it may look only after `IF SQLCODE = 0`; `run` stops where it looks. T0909 did it right for SQLERRD(3) (a mark, checked at the look): the same for these fields, with the rows T0909 has. Also UKC-051: STRING, UNSTRING, INSPECT and functions on bytes not known end a compiled program, where `run` moves them on.

## Cases

G = Pro*COBOL Programmer's Guide 10.2. "Goes on / ends" is for run, compiled and Java alike, unless said.

- C01 A block cuts a text (G 26, 6.1.3.2); the program looks at SQLSTATE or SQLWARN only in a branch it does not take | goes on (compiled: stopped at the block)
- C02 The same, and it looks | ends at the look, what was displayed before it stays
- C03 SQLERRD(5) after COMMIT (USQ076; G 19, 8.3.3.4) | C01 and C02; 0 at `unguaranteed`
- C04 SQLERRMC, SQLERRML after ORA-01405 with a release whose text is not known (USQ017) | C01 and C02
- C05 ORASTXTL/C, ORASFNML/C (G 8-20, 19, 8.4.5.8) not known; ORAHOC ... ORANEX after COMMIT (G 8-20) | C01 and C02
- C06 OpenESQL -19701, no SQLSTATE (hqm1742952528237) | C01 and C02
- C07 The SQLCA is moved or passed, then the field of the copy is looked at | ends there (compiled: went on with the old value, silent)
- C08 The next statement sets the field, or the program does | goes on
- C09 MOVE of SQLERRD(5), SQLERRML, ORASTXTL, ORASFNML, ORASLNR or a statistic, by its own name, to a number, edited item or text | carried as SQLERRD(3) is (UKC-056); ends at the look
- C10 WHENEVER SQLWARNING after C01 | ends with the text of run (compiled: "internal error")
- C11 STRING without delimiter, UNSTRING, INSPECT CONVERTING, TRIM, UPPER-CASE, LOWER-CASE, REVERSE of characters not known | moved on (compiled: stopped, UKC-051)
- C12 The same where a delimiter, a phrase or the end of TRIM has to compare one of them; UNSTRING into a number | ends, with the same words
- C13 INSPECT REPLACING CHARACTERS over them | known after it
- C14 Db2, a field not told by the answer, SQLCA moved | as C07
- C15 The program names a field and the answer does not tell it (`sqlstate`, `row-count`, `parse-offset`) | stays an error of the description at the statement: no change
- C16 Host variables not known (UNSAFE_NULL, USQ034, VARRAW rest) in compiled programs | stay refused at the statement: not this task
- C17 Flags of SQLWARN in doubt one by one (USQ115) | T0911; same marks, at the merge

## Time
- 2026-12-29 07:29 → 2026-12-29 07:35 docs-writer: 6 min (interrupted by the return of T0909)

- 2026-12-29 07:42 → (open) docs-writer

## Log
- 2026-12-29 07:41 docs-writer: half written, NOT compiled, NOT committed; the worktree has it, copy: /tmp/claude-1000/s/124976812947/scratchpad/t0939/t0939-wip.patch. There: rules (`cobaltite_ir::unknown`), runtime, interpreter, Java, sql.rs, native and LLVM for the SQLCA, ORACA, STRING, UNSTRING, INSPECT and functions. Missing: Java `sqlcaNotKnown` (still `marksUnknown`), the text of `copied` in sqlca.rs of cobaltite-semantics, comments, all tests, docs (en, zh, ja), design pages and rows.

## Result

## Notes for others
