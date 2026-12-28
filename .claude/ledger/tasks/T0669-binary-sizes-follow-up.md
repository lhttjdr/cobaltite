---
id: T0669
title: Binary sizes - rule file sizes kept under P64, large CICS literals, SQL host variables over 8 bytes
short: 二进制大小
state: planned
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
depends: [T0660]
---

## Brief

From "Review 2" of tasks/T0660-*.md (the details are there):

1. crates/cobaltite-rules/src/options.rs, about 4904: P64 overwrites sizes that a user's rule file sets, although lib.rs:710 says they are kept (MF:SX5.1: S9(5) COMP goes silently from 4 bytes to 3). Change only sizes equal to the built-in ones; look at IBMCOMP, which overwrites the same way.
2. lint.md, PRT003: "changes no number" is not always true ($SET INTLEVEL"2" after P64). Correct it in en/zh/ja.
3. A CICS literal over 8 bytes, such as LENGTH(18446744073709551616), is refused before the run.
4. crates/cobaltite-ir/src/sql.rs, about 2673: SQL that is neither Oracle nor OpenESQL takes a binary host variable over 8 bytes silently. Refuse it or show that it is right.

Each with a test where it happens.

## Log

- 2026-12-26 12:09 pm: created from the review of T0660.
