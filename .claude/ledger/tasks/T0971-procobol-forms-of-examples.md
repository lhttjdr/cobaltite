---
id: T0971
title: Pro*COBOL - forms which the guide shows and we refuse: PREPARE FROM without colon or quotes, GRANT ON DIRECTORY, DESCRIBE BIND lengths
short: Pro*COBOL 示例写法被拒绝
state: planned
priority: high
size: S
estimate_h: 4
owner: procobol-engineer
worktree:
branch:
depends: [T0954]
claims: [PREPARE, DESCRIBE, GRANT in the SQL crates]
progress: 0
batch: 294
---

## Brief

NEW-PREPARE-BARE (10.2, 9-14), NEW-PREPARE-UNQUOTED (10.2, E-55), NEW-DESCRIBE-REST (10.2, 11-11, Figure 11-5: type and name length 0 for all SQLDNUM elements), NEW-GRANT-DIRECTORY (10.2, ch. 13); SQLWARN after PREPARE of an UPDATE without WHERE (10.2, 9-5, USQ115). NEW-USING-MIXED (9-11, tables and single items mixed in USING): the text allows two readings, so it becomes a registered point, refused by default, one record with unguaranteed. Evidence and rows: /home/demo/.cobaltite/patches/examples/procobol.tsv (T0951), one test for each NEW- row, naming its page.

## Log

## Time

## Result

## Notes for others
