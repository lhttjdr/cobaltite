---
id: T0184
title: "IBM rest of area: INVOKE … USING and EXEC CICS LINK COMMAREA arguments are not checked at the call (call_uses handles only End::Call)"
owner: runtime-engineer
priority: 2
size: S
estimate_h: 0.5
actual_min: 15
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0184-undefined-invoke-args
branch: t0184-undefined-invoke-args
depends: [T0181]
claims: [crates/cobaltite-ir/src/undefined.rs call_uses/refused_call, interp/native/java]
evidence: [tasks/T0181-undefined-reads-through-pointer-global.md Log 10:55 review: pre-existing]
commits: [9e3e05784]
updated: 2026-12-22
---

## Brief

Found in the T0181 review (pre-existing): arguments of INVOKE … USING and EXEC CICS LINK COMMAREA carrying undefined bytes of a short record are not checked at the call, and undefined::refused_call does not see them. Treat them like CALL (check at the call, forget per mode, include in refused_call), interp/native/Java, tests citing the IBM pages of T0155/T0181; NIST unchanged.

## Time

- 2026-12-22 12:01 → 12:16 runtime-engineer (15 min)
- 2026-12-22 12:17 → 12:20 reviewer (3 min, review, not in actual_min)

## Log

- 2026-12-22 12:02 runtime-engineer: start; branch from T0183 tip 2fe2e24f9. Pages: 6.4 LR INVOKE "BY VALUE phrase" p.363 ("Arguments specified in an INVOKE statement must be passed BY VALUE"); CICS TS 5.3 APR SC34-7402 LINK COMMAREA option p.391 ("the data area is passed, and you must give it the name DFHCOMMAREA").
- 2026-12-22 12:16 runtime-engineer: undefined::called(end) (CALL; INVOKE BY VALUE, or MF cobol args as CALL; CICS LINK/XCTL COMMAREA as BY REFERENCE); call_uses (GLOBAL record check only for CALL), call_forgotten, refused_call use it; interp next(), LLVM before_end and Java ends_known treat every called() end like CALL (no more forget_own at INVOKE/LINK). Tests: interp objects.rs undefined_bytes_passed_by_invoke (BY VALUE RN refused; marks stay after INVOKE "print"), cics.rs undefined_bytes_passed_by_link (LINK and XCTL COMMAREA(R) refused, marks stay after LINK COMMAREA(W)); compile undefined-link-ibm, undefined-link-kept-ibm (run output checked by hand on EC2: the undefined message at the LINK and at DISPLAY R). No Java test: Java refuses IBM classes ("not supported in Java: INVOKE and object references") and EXEC CICS; a Java test was tried and removed. Docs compatibility.md, native.md en/zh/ja. EC2: check 0 warnings; interp objects 86/86, cics 60/60, options 31/31, cics_options 18/18; cli compile 8/8; java files_and_calls 19/19, objects 76/76; manual_pages 2/2; NIST 79 plain ok, Java 78 same / 1 refused / 0 different x3, compiled 79 x3. Commit 9e3e05784. progress 100

- 2026-12-22 12:20 reviewer: review 9e3e05784 pass for its scope; one confirmed pre-existing leak for a follow-up. INVOKE args (BY VALUE, p.363) and LINK/XCTL COMMAREA (SC34-7402 p.391) are checked at the call in interp/LLVM/Java alike through called(); not forgetting what INVOKE passes BY VALUE and keeping other marks only adds refusals; COMMAREA checked as its whole item, and its whole record through the BY REFERENCE rule, so a LENGTH shorter than the area refuses more and a longer one is covered; XCTL is checked and never returns; refused_call sees COMMAREA. MF INVOKE without cobol arguments is taken as BY VALUE (MF passes BY REFERENCE by default): marks not forgotten there = refusal side only. Java: IBM INVOKE (objects.rs:333 needs invoke.cobol) and EXEC CICS (lib.rs:262) are refused, so no Java group is possible; MF INVOKE with cobol arguments now goes through call_uses in Java too but has no test (only ACCEPT FROM ENVIRONMENT marks in MF; small). Confirmed leak, pre-existing: other EXEC CICS commands (WRITEQ TS/TD FROM, START FROM, SEND FROM, PUT CONTAINER FROM, WRITE/REWRITE FILE FROM, RETURN COMMAREA) and End::Dli I/O areas pass bytes out without any check and then forget the program's own marks: READ short; EXEC CICS WRITEQ TS QUEUE('Q') FROM(R) END-EXEC; DISPLAY R prints in run (lib.rs next(): forget_own without uses). Same class: EXEC SQL host variables used as input (not followed, forgetting_uses empty). Fix: check the sending data options (and SQL input host variables) at these ends before forgetting, forget only the receiving ones (INTO, SET); new task.
## Result

- Commit 9e3e05784 on t0184-undefined-invoke-args (on T0183 2fe2e24f9). INVOKE arguments (BY VALUE) and the COMMAREA of EXEC CICS LINK/XCTL are checked at the call like CALL arguments; after them only BY REFERENCE arguments (the COMMAREA) and RETURNING lose their marks; the COMMAREA counts for refused_call. Open: other CICS options which use storage (FROM of WRITEQ, START, RETURN COMMAREA, ...) still forget all own marks and are not checked; Java has no test because it translates neither IBM classes nor CICS.

## Notes for others
