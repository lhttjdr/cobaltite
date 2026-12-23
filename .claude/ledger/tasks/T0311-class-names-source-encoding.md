---
id: T0311
title: "className / description / display give the class file name in the source encoding (interp, native, then Java)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0311-class-names-encoding
branch: t0311-class-names-encoding
depends: T0306
claims: crates/cobaltite-interp/src/objects.rs (name_for_people and class-name results), native equivalent, Java Cobol.java className/description/display after T0306, tests, docs
evidence: T0306 Result/Open (tasks/T0306-java-names-other-generators.md): in a Shift_JIS/EUC-JP program, className, description and display return the class file name as UTF-8 bytes (interp name_for_people -> new_characters(name.into_bytes())); Java mirrors it, so cross-check passes but both are wrong
updated: 2026-12-23
---

## Brief

Class-library methods that return a class name to the program (className, description, display, and any other) must give it in the source encoding, as every other name since T0261. Fix interp and native first, then Java to match; Shift_JIS and EUC-JP tests compared across run/compile/java; cite the class-library pages (cl*.htm). Docs en/zh/ja.

## Time
- 2026-12-23 10:03 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created from T0306 Open.

## Result

## Notes for others
- 2026-12-23 10:02 pm: dispatched from t0306-java-names-rest 8ff1a554f (in review).
