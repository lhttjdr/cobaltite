---
id: T0915
title: Micro Focus - size error with NOTRUNC, COMP-X to PIC X, comparison of binary and packed items with text, 38 digits
short: MF 数值错误结果和比较
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0915-mf-numeric
branch: t0915-mf-numeric
depends: [T0891]
claims: [crates/cobaltite-runtime/src/number.rs, crates/cobaltite-runtime/src/statements.rs, crates/cobaltite-ir/src/conditions.rs, crates/cobaltite-java/src/texts.rs, crates/cobaltite-java/src/Cobol.java, design/cases/move-arithmetic.tsv]
size: M
estimate_h: 5
progress: 70
started: 2026-12-29 02:21
updated: 2026-12-29 02:21
---

## Brief
Defects of the audit T0891, by number in its task file ("Defects", with pages and places in the code); rows in design/cases/move-arithmetic.tsv. Defects 1, 2, 3, 8 and 10. 3 also in EVALUATE, SEARCH, PERFORM UNTIL and level 88. 8 also in a release build: is the result silently wrong there?
Every corrected row changes from `defect` to `ok`, in run, compiled programs and Java, with neighbour rows. Other dialects share the code: Micro Focus only, unless their manuals say the same.

## Cases
Rows of design/cases/move-arithmetic.tsv, all in run, compiled and Java (NOTRUNC: Java refuses):
- defect 1: num-199 to 201, 243 to 246, 273 to 275, 277
- defect 2: num-024, 205, 247 to 250, 266 to 268, 272, 276
- defect 3: num-174, 175, 206 to 210, 251 to 261, 269 to 271, 276
- defect 8: num-263, 264
- defect 10: num-194, 195, 262, 265

## Time
- 2026-12-29 02:21 → (open) runtime-engineer

## Log
- 2026-12-29 02:21 runtime-engineer: started; reading the code places of defects 1, 2, 3, 8, 10.

- 2026-12-29 02:38 runtime-engineer: point 1 of the review is no registered point: the vendor's forum gives the result (thread 20793, X(5) COMP-X 1099511627775 to PIC X is 099511627775), docs/evidence/micro-focus.md#mf-binary-beyond-picture. All 47 rows right but num-276 (Java, parentheses), corrected. Machine ends 02:48.

## Result
