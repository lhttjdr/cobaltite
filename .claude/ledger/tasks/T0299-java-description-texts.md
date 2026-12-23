---
id: T0299
title: "Java: parm and parameters of the description in the source encoding"
owner: java-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0299-java-description-texts
branch: t0299-java-description-texts
depends: T0295, T0291
claims: crates/cobaltite-java/src/procedures.rs, crates/cobaltite-java/src/CobolSql.java (parm/parameters), java tests
evidence: see T0295 Result
commits:
updated: 2026-12-23
---

## Brief

From T0295 Open: Java still puts parm and parameters of the description in UTF-8, while the interpreter and native write them in the source encoding (T0295). Make Java equal: source encoding, refuse characters with no code or two codes, same messages byte for byte, and add a cross-check test. The code is in CobolSql.java, so wait for the T0271 chain (T0291 S4a) to finish with that file.

## Time

## Log

- 2026-12-23 pm: created from T0295 Open.

## Result

## Notes for others
- 2026-12-23 09:03 pm: from the T0295 review M2: Java CobolDescription.java:917 counts the parm in UTF-8 bytes at parse time; Rust now counts characters at parse time and bytes of the source encoding at start. Make Java equal.
- 2026-12-23 10:15 pm: dispatched from t0301-sql-text 88fa4f5cd (contains T0291). CobolSql.java is shared with T0292 (binds/fetch/log) and T0301 (textInNlsLang): edit only your own region.
