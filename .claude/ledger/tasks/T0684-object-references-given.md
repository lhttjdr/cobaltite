---
id: T0684
title: Micro Focus - object references after RETURNING and in the description of the input
state: running
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.3
actual_min: 18
depends: [T0661]
started: 2026-12-26 17:31
progress: 75
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0663-routines-returning
branch: t0663-routines-returning
updated: 2026-12-26 18:37
---

## Brief

From "Fifth review" of tasks/T0661-*.md:

1. crates/cobaltite-description/src/given.rs:83: add `Kind::Object`, so that a non-ASCII text for an object reference is refused with a Shift_JIS or EUC-JP source too; test with `returning = '日'` (Rust and Java).
2. The class of a typed reference is not checked after RETURNING of CALL and INVOKE, though SET checks it (HRLHLHPDF620S008).
3. `rest = "spaces"` and `"initialized"` fill a reference with spaces, not NULL.

## Time

- 2026-12-26 17:31 → 2026-12-26 18:04 runtime-engineer, together with T0663: 8 of 33 min booked here (split by estimate)
- 2026-12-26 18:10 → 2026-12-26 18:20 runtime-engineer: rework after the review, with T0663: 4 min booked here (split by estimate)
- 2026-12-26 18:23 → 2026-12-26 18:32 runtime-engineer: second rework, with T0663: 6 min booked here (split by estimate)
- 2026-12-26 18:37 → (open) runtime-engineer

## Log

- 2026-12-26 15:03 pm: created from the review of T0661.
- 2026-12-26 17:27 pm: dispatched, batch 282, code first without the box.
- 2026-12-26 18:04 runtime-engineer: written, not compiled. (1) given.rs and CobolSql.java: an object reference gets no text in Shift_JIS or EUC-JP either. (2) Micro Focus: a typed reference is checked after RETURNING of INVOKE (run, compiled, Java) and CALL (run, compiled; Java refuses an object reference there), before NOT ON EXCEPTION, with the text of SET. (3) `rest` "spaces" and "initialized": pointers and object references are NULL, in each occurrence (Rust and Java).
- 2026-12-26 18:04 runtime-engineer: a check at every typed reference would have stopped programs which run right with references for classes of the class library, whose hierarchy is not held; so a class which is not among the sources is skipped (`returned` of Operation::SetObject).
- 2026-12-26 18:04 runtime-engineer: estimate of the rest: 0.2 h with the box. Progress 75 %, as in T0663.
- 2026-12-26 18:20 runtime-engineer: review 3: the check looks where the CALL or INVOKE put the object, and reads no subscript again. run: `leave` keeps the place which `place_returning` found (`returned_at`). Compiled: `@returned_at`, stored just before the statement goes on. Java: the place of `give_returning`, whose subscripts are in local variables, checked right after the call. Where nothing was settled before the call (the class library, a program without RETURNING in its header) run and Java take the place at the moment when the value is put.
- 2026-12-26 18:20 runtime-engineer: tests for a subscript changed to out of the table and to another occurrence, for CALL and INVOKE: objects.rs of cobaltite-interp and cobaltite-java, fixtures returned-object-settled-{call,invoke}-mf.

- 2026-12-26 18:32 runtime-engineer: finding 7, written, not compiled. With the call convention 1024 the object is checked in the first argument. run: the place is settled before the program is entered and kept in its frame. Compiled: the pointer of the first argument goes to `@returned_at`; if it is null (an omitted parameter passed on), the check takes the item itself, which ends the run as in run. UCA018 accepted (run only): the place of the item at the CALL.
- 2026-12-26 18:32 runtime-engineer: tests: fixtures returned-object-1024-mf (NULL before any INVOKE, right class, wrong class, changed subscript, by literal and by name) and returned-object-1024-omitted-mf; `returned_object_is_checked_in_the_first_argument_…` in micro_focus_conventions.rs of cobaltite-interp.

## Result

Uncommitted, in the same worktree and patch as T0663 (C:/Users/lhttjdr/.cobaltite/patches/T0663.patch). blocked: needs EC2; the tests to run are listed in T0663.

- Does it stop programs which run on main? Only those which put an object of another class into a typed reference by RETURNING, which SET refuses already.
- Not checked: references for class library classes, and those with FACTORY or ACTIVE-CLASS.
- Tests: objects.rs, described.rs and description_texts_in_source_encoding.rs of cobaltite-interp; objects.rs and sql.rs of cobaltite-java; the fixtures returned-object-class-{invoke,call}-mf and returned-object-settled-{invoke,call}-mf of cobaltite-cli (run against compiled).

## Notes for others

- To watch on EC2: no test of Java had an object reference in a table before `returned_object_is_checked_where_the_invoke_put_it_…`, so that form is unproven there.
- PM, possible task (read, not measured): SET of an object of the class library into a reference typed for a class of the library or Base is refused by the interpreter with a misleading text ("does not inherit from it"), as `is_of` does not hold that hierarchy; Java takes BASE.
