---
id: T0669
title: Binary sizes - rule file sizes kept under P64, large CICS literals, SQL host variables over 8 bytes
short: 二进制大小
state: blocked
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
worktree: /home/demo/Workspaces/koopa-rs-t0669-binary-sizes
branch: t0669-binary-sizes
progress: 80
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
- 2026-12-29 11:48 am to 12:05 pm (without 11:55 to 12:01 for T1104): code, tests, docs and cases written, nothing compiled; blocked: waits for a pool machine.

## Result

Uncommitted in the worktree, base 569d9b11d; copy 4a73f59fb (`precheck.py text`: no finding; rustfmt: no syntax error).

1. P64, NOP64 and INTLEVEL keep the sizes of a rule file which are not the built-in ones (RAD-045). IBMCOMP and NOIBMCOMP go on to replace them: they tell the bytes, and an option counts before the files (docs/using/rule-files.md).
2. PRT003: lint.md and option-effects.md say that a low INTLEVEL after P64 lowers the digits (RAD-046).
3. A CICS number of literals beyond 8 bytes is refused before the run (LBI-003); an item ends the program at the command (LBI-002).
4. Plain EXEC SQL is taken as Db2's and refuses a binary host variable of more than 8 bytes (SC27-8845-02, p. 354 to 356; LBI-006 to 008).

New page design/mf-long-binary-items.md with its table.

Commands for the machine:

- `cargo check --locked --workspace --tests`
- `cargo test --locked --no-fail-fast -p cobaltite-rules`
- `cargo test --locked --no-fail-fast -p cobaltite-semantics --test options`
- `cargo test --locked --no-fail-fast -p cobaltite-interp -p cobaltite-description -p cobaltite-lint`
- `cargo test --locked --no-fail-fast -p cobaltite-java` and `-p cobaltite-cli --test compile`
- `tools/dev/precheck.sh 569d9b11d`

To look at in that run: tests which use `EXEC SQL` without Pro*COBOL and OpenESQL with items of more than 8 bytes, now refused.
