---
id: T0256
title: "MF SORT-RETURN as S9(4) COMP (HRLHLHCLANU020), independent of RTNCODE-SIZE"
owner: runtime-engineer
priority: high (Pro*COBOL/MF; raised 2026-12-23 after the user asked to raise similar tasks)
size: S
estimate_h: 0.5
actual_min: 0
progress: 60
state: running
worktree: ../koopa-rs-t0256-mf-sort-return
branch: t0256-mf-sort-return
depends: [T0246]
claims: [crates/cobaltite-ir/src/rules.rs (sort_return), crates/cobaltite-rules/rules/MF-run.toml, interp/Java SORT-RETURN tests]
evidence: [HRLHLHCLANU020 (special registers: SORT-RETURN PIC S9(4) COMP; note 5 is about RETURN-CODE only)]
commits: []
updated: 2026-12-23
---

## Brief

From the T0246 pre-review (tasks/T0246-…, Result > Review, item 3): HRLHLHCLANU020 lists SORT-RETURN as S9(4) COMP; Cobaltite gives it the 4-byte size of RETURN-CODE (MF-run.toml:23, ir rules.rs sort_return), and the note it cites (note 5) speaks only of RETURN-CODE. Check the page and its versions (VC/ED, SE 4.0, OC 4.1), set SORT-RETURN's size and picture per the manual in interpreter, native and Java, with tests citing the page; docs en/zh/ja.

## Time
- 2026-12-23 06:48 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created from the T0246 pre-review.
- 2026-12-23 06:48 runtime-engineer: started.
- 2026-12-23 06:53 runtime-engineer: HRLHLHCLANU020 in all 25 copies (VC 3.0-11.0, ED 2.1-11.0, SEE 6.0) and lrclan of NX 3.0-4.0, MFE 2.5/3.0, OC 4.1: SORT-RETURN S9(4) COMP; note 5 only on RETURN-CODE. Added ir rules.rs sort_return (MF: S9(4) COMP, Binary with TRUNC, WholeBinary without; others as RETURN-CODE). Call site is lower.rs `register` (T0276 claims lower.rs; its hunks are at 60/90/350/377/2168, mine at 921 only: 1 line, no overlap). Java already refuses SORT-RETURN (crates/cobaltite-java/tests/programs.rs:495). Tests: interp sort_return_is_s9_4_comp_hrlhlhclanu020, compile/sort-return-mf. Docs compatibility en/zh/ja. Progress 60% (code+tests+docs written, not run).

## Result

## Notes for others
- 2026-12-23 06:48 pm: dispatched from main 626fdc19d.
- 2026-12-23 06:54 pm: raised to high.
