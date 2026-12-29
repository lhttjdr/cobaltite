---
id: T1076
title: Java: PROGRAM-ID SHORT, STRING and the like give Java that javac refuses
short: Java：程序名与 java.lang 类同名
state: running
priority: high
size: S
estimate_h: 1
owner: java-engineer
worktree: ../koopa-rs-t0942-java-values
branch: t0942-java-values
depends: [T0942]
claims: [crates/cobaltite-java]
progress: 70
batch: 295
---

## Brief

A program whose class name is one of java.lang (Short, String, Integer, Object, System ...) hides it in the translation; javac refuses. Name the class otherwise or write the java.lang names in full; decide by what CALL and the class library need. Tests for each name used by the generated code; the guide if the class name changes.

## Log
- 2026-12-29 10:32: decided: the class gets a number, `Short2`, as `String2` had it already; CALL, CANCEL and the messages go by the COBOL name. The names which need it are those of java.lang which the runtime uses by simple names (43) and the 5 which the translation imports (`names.rs`, `JAVA_LANG`, `IMPORTED`); also for the classes of groups. `Process` is written in full in CobolFile.java, so a program PROCESS keeps its class. An item JAVA hid the packages (`java.util.stream` of a subscript ALL): its field is `java2`. Before: 3694 errors of javac for the 50 programs of the test.
- Written, not compiled, not committed (no machine). Tests: `apps/cobaltite-cli/tests/java_names.rs` (2), `names::tests::the_runtime_uses_these_of_java_lang`. Patch ~/.cobaltite/patches/batch295/t1076.patch on t0942.patch there (commit objects refs/copies/t0942-patch and refs/copies/t1076-patch).

## Time
- 2026-12-29 10:27 → 10:32 java-engineer

## Result

## Notes for others
