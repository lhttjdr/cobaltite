---
id: T0563
title: "Java with parameters not known: screen, message, command-line, XML/JSON statements unchecked"
owner: java-engineer
priority: medium
size: S
estimate_h: 3
actual_min: 0
progress: 0
state: dropped
worktree:
branch:
depends: T0556
claims: crates/cobaltite-java/src/unknown.rs, cobaltite-ir unknown::places for those statements
---

## Brief

From T0556 (tasks/T0556-open-after-unknown-mark.md, Open): unknown::places gives no places for screen (ACCEPT/DISPLAY screen), message, command-line/environment and XML/JSON statements. The interpreter refuses them while anything is not known; Java with parameters not known does not check them, so Java can run past a not-known value where run stops. Give these statements their real places (as T0556 did for file statements) so run and Java decide the same, or make Java refuse them as run does. Cross-check tests run and Java.
Done: tests, docs en/zh/ja if a documented limit changes, 0 warnings, committed green (git show --stat).

## Time

## Log

- 2026-12-29 pm: dropped: joined to T1125, the same cause.

- 2026-12-25 pm: created from T0556 report.

## Result

## Notes for others
- 2026-12-25 20:25 pm: note from T0556 review (tasks/T0556-open-after-unknown-mark.md Log 20:31): (1) Java names the marked item (SQLERRD) where run names the item read (ERRD5), via Area.text() -> checkUnknown (Cobol.java:3361-3365, 3788); make Java name the item read and drop the two OTHER_WORDS entries in crates/cobaltite-java/tests/sql.rs. (2) Java checks the whole MOVE source of WRITE ... FROM; when the FROM item is longer than the record and the not-known bytes are only in the cut-off part, Java ends but run goes on: check only the moved part.
- 2026-12-25 21:02 pm: note from T0461 review: Java CALL by item naming an Oracle or MQ routine says "there is no program" where run handles the routine (pre-existing, with or without a description).
