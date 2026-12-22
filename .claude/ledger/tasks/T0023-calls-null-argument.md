---
id: T0023
title: "CALL ... USING NULL without BY VALUE: which dialects, what is passed"
owner: procobol-engineer
state: running
priority: high (Pro*COBOL/MF; raised 2026-12-23 after the user asked to raise similar tasks)
size: M
estimate_h: 1.5
actual_min: 0
progress: 75
started: 2026-12-23 06:54
finished:
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0023-call-using-null
branch: t0023-call-using-null
depends: []
claims:
  - docs/evidence.md (+zh, ja)
  - crates/cobaltite-ir/src/calls.rs
  - SQLROWIDGET runtime routine (description sql.rs rowid_get/context_in, interp sql.rs call_oracle, native sql.rs cbl_oracle_call, llvm emit/sql.rs oracle_call)
  - tests for CALL USING NULL (interp pointers.rs, sql/cases.rs; java tests sql.rs, pointers.rs; cli tests compile/sql-oracle-rowid-*, oracle/rowidget-default, oracle.rs REFUSED_IN_JAVA)
  - docs input.md, compatibility.md, compatibility-notes.md, java.md, todo.md (+zh, ja)
  - cobaltite-java src/calls.rs (OMITTED message), src/sql.rs (sqllib refusal)
evidence:
  - Pro*COBOL Programmer's Guide 10.2, 4-26/4-27; 26ai 4.8.1
  - MF HRLHLHPDF804 (VC/ED 4.0-11.0; ED 2.1, SE 6.0), HRLHLHCLANU014F004
  - IBM Enterprise COBOL 6.4 LR, CALL statement pp. 318-322; COBOL for Linux x86 1.2
  - Fujitsu NetCOBOL 12.2 LR 6.4.6
  - ISO/IEC 1989 CD 1.2 (2009) 8.4.2.10.2
  - cobc 3.2 measured 2026-12-23
commits: []
updated: 2026-12-23 07:25
---

## Brief

todo.md "Calls": `CALL "SQLROWIDGET" USING NULL rowid` (Pro*COBOL Guide 10.2, 4-27) is refused (passed_pointer in crates/cobaltite-ir/src/calls.rs). Find which dialects allow NULL without BY VALUE and what the callee gets (null address or address of a null pointer). The IBM and Micro Focus CALL pages are not here: find them. Then hand over to runtime-engineer.

## Time
- 2026-12-23 06:54 → (open) procobol-engineer

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-23 06:54 procobol-engineer: started in worktree koopa-rs-t0023-call-using-null (at 07300ab95, main 626fdc19d + ledger)
- 2026-12-23 07:00 research: Pro*COBOL 10.2 4-27 / 26ai 4.8.1: NULL for default context, and "if your compiler does not allow NULL" BY VALUE S9(9) COMP 0 => callee gets a null address. MF HRLHLHPDF804 (VC/ED 4.0-11.0 ja; ED 2.1/SE 6.0 en): literal-3/4/5 not figurative; NULL is figurative (HRLHLHCLANU014F004); OMITTED = null address. IBM 6.4 LR CALL: BY CONTENT literal except NULL, BY VALUE literal list without NULL. Fujitsu 12.2 6.4.6: none. ISO CD 2009 8.4.2.10.2: only prototype-format CALL. The MF CALL pages ARE in reference/ (todo said not).
- 2026-12-23 07:05 cobc 3.2 measured (-std default/mf/ibm/cobol2014/rm): NULL, NULLS, BY REFERENCE NULL, BY CONTENT NULL -> callee ADDRESS OF param = NULL; BY VALUE NULL -> C compile error (except -std=rm).
- 2026-12-23 07:15 implemented: IR null_argument (GC: Passing::Omitted null address; GC BY VALUE, MF, IBM-pointer dialects refused with pages); SQLROWIDGET default context: null address (OMITTED/NULL) or 0 BY VALUE in interp + native (cbl_oracle_call gets a `passing` bitmask); rowid_get(Option<u64>); Java refuses (translation) with reason; CobolSql.java: only the context_in message text aligned (lines ~4442-4445, far from T0286's ~6310 hunk).
- 2026-12-23 07:17 docs en/zh/ja: compatibility (new section + footnote 17), compatibility-notes, input (#sqlrowidget), java.md, evidence.md; todo item removed. Size grew from research to implementation across interp/native/java: new estimate of the remaining work 1 h (total ~2.5 h).
- 2026-12-23 07:25 EC2: cargo check --locked --workspace --tests: 0 warnings, 0 errors. Progress 75% (code+docs written, check green; related tests left).

## Result

## Notes for others
- 2026-12-23 06:54 pm: raised to high.
- 2026-12-23 06:54 pm: dispatched from main 626fdc19d.
- 2026-12-23 07:18 T0023 -> T0286/PM: I changed one message string (and its javadoc) in crates/cobaltite-java/src/CobolSql.java `sqllibContext` (~lines 4442-4445) so that Java stays byte-equal with Rust's `context_in`; no other CobolSql change. Follow-up (not done): Java default context for SQLROWIDGET needs `CobolSql.sqllib` to learn how an argument is passed (BY VALUE / OMITTED).
