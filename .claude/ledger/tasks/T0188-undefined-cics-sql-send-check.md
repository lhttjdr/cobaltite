---
id: T0188
title: Undefined bytes - check data sent by EXEC CICS / DLI / EXEC SQL before forgetting
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0188-undefined-cics-send
branch: t0188-undefined-cics-send
depends: [T0183, T0184]
claims: [crates/cobaltite-interp/src/undefined*, crates/cobaltite-interp/src/lib.rs]
evidence: SC34-7402 (CICS options), Pro*COBOL host input variables
commits: []
updated: 2026-12-22
---
## Brief
Leak found by the T0183/T0184 review (tasks/T0184-undefined-invoke-cics-link-args.md, Log 12:20): at the end of EXEC CICS blocks lib.rs next() only forget_own()s, without checking sent data. Affected: WRITEQ TS/TD FROM, START FROM, SEND FROM, PUT CONTAINER FROM, WRITE/REWRITE FILE FROM, RETURN COMMAREA, End::Dli I/O area, EXEC SQL input host variables. Example: short READ, then WRITEQ TS FROM(R), then DISPLAY R prints undefined bytes. Fix: check the sending options and SQL input hosts first (like called()), then forget only receiving options (INTO, SET). Branched from t0184 tip 9e3e05784 (contains T0181, T0183, T0184). Tests on EC2 may run alongside batch 198; box goes down right after the batch, so finish by ~13:15 or stop and leave it uncommitted-green. Tests per backend name the manual page.
## Time
- 2026-12-22 12:21 → (open) runtime-engineer
## Log
- 2026-12-22 12:21 runtime-engineer: start. Note: the rule lives in crates/cobaltite-ir/src/undefined.rs (not in the claims), also touched: interp/src/files.rs, llvm/src/emit/undefined.rs, java/src/undefined.rs, tests interp cics.rs/dli.rs/sql/cases.rs, cli tests/compile/undefined-writeq*, docs compatibility.md + native.md en/zh/ja. No other running task claims them (T0181/T0183/T0184 are in review, this branch is on their tip).
- 2026-12-22 12:34 runtime-engineer: ir undefined::end_sent (CICS non-LINK/XCTL: every data area except INTO, names and numbers in items; DLI: FROM areas of ISRT/REPL/DLET/LOAD, KEYS, WHERE values, LOG/CHKP/SYMCHKP areas; INTO/KEYFEEDBACK/XRST received) checked before; end_forgotten now Some(data areas + targets + RESP/RESP2; DLI areas + DIB) for these ends, so only those marks are forgotten. forgetting_uses(Sql) = input hosts (value, VARCHAR length+text, indicator), AT host, CONTEXT host. Interp next(), LLVM before_end, Java undefined_before use them. Pages: SC34-7402-00 p. 864 (WRITEQ TS FROM "Specifies the data to be written to temporary storage"); Pro*COBOL PG 10.2 2-5 ("You use input host variables to pass data to the database"). First EC2 run: check 0 warnings; interp cics new test 1 expectation fixed (CICS log line); cli compile compiled_programs_do_what_run_does 1/1 with the two new programs. progress 70 (code+tests+docs written; full related run pending).
## Result
## Notes for others
