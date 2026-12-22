---
id: T0268
title: "Names in the source encoding (Java follow-up): class-library names, dd_ set by the program, interpreter cross-checks"
owner: java-engineer
priority: high (Japanese names)
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0268-java-names-followup
branch: t0268-java-names-followup
depends: [T0264, T0266]
claims: [crates/cobaltite-java (runtime class library, file mapping), crates/cobaltite-java/tests]
evidence: [T0266 Result Open, T0264 Result test names]
updated: 2026-12-23
---

## Brief

After batch 212 (T0261, T0264, T0265, T0266) is merged:
1. Names the Java class library takes from data (respondsTo, implements, entryCallback) are still compared as raw bytes: decode strictly in the source encoding, as the interpreter does.
2. A dd_ variable the program sets (DISPLAY ... UPON ENVIRONMENT-NAME/VALUE) is not seen by Java's file mapping, which reads only the real environment: make it see program-set values, as the interpreter does.
3. Turn T0266's names tests into check_groups cross-checks against the interpreter (T0264's run_time_names_* tests), including the DBCS-literal CALL variant.
Tests name the manual pages; docs java.md and compatibility.md en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created from T0266 Open.

## Result

## Notes for others
- 2026-12-23 pm note (from batch 212): docs/compatibility.md:708 row "Names which literals give" still says ◐ as Java does not yet; T0266 covers Java (row ~5283). Fix the row in en/zh/ja here.
- 2026-12-23 06:13 pm: dispatched from main 626fdc19d (box up).
