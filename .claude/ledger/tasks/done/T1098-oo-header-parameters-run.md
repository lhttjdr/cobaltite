---
id: T1098
title: run, compile and java: parameters described with AS in the header of a method are refused as not supported
short: MF 类：方法头里描述的参数还不能执行
state: dropped
priority: high
size: S
estimate_h: 4
owner: java-engineer
worktree:
branch:
depends: [T1077, T1097]
claims: [crates/cobaltite-ir/src/lower.rs, crates/cobaltite-interp, crates/cobaltite-java, crates/cobaltite-llvm]
progress: 10
batch: 295
---

## Brief

Valid code (HRLHLHDPF602): method-id M (I AS BINARY-LONG) returning ...; T1077 lets check know the names, the three ways still refuse. Execute them: USING, RETURNING, YIELDING, parentheses; BY REFERENCE and BY VALUE; arrays; page and version first, rows, tests, guide.

## Log

- 2026-12-29 11:08 Page and version first, no code. AS is only in format 3 of the header, with the icons NET and JVM, in each version read: HRLHLHDPF602 of ED 2.1 en, 10.0 ja and 11.0 ja, and nAvcVc2Zj5NoLBO1rRkdHg of VC 12.0 ("Type-name-1 must be a .NET native type"). Formats 1 and 2, of native code, have no AS. So it is no valid native code, and the refusal (MFC-016) is right.
  - The class around such a method does not run either (old binary): `class-id C.` without CLASS-CONTROL and `invoke type C::M` are refused. Executing the header alone would make no managed class run.

## Time

- 2026-12-29 11:07 → 11:08 java-engineer
- closed by the coordinator: the refusal stays

## Result

Proposed: close, the refusal stays. Executing managed COBOL would be a project of its own, which the user decides.

## Notes for others
- 2026-12-29 11:10 pm: dropped: AS in a method header is only in format 3 (NET/JVM), so it is no native code; the refusal MFC-016 stays.
