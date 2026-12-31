---
id: T1302
title: "Relative or indexed file opened alone with another record length (longer or shorter): 00 when it divides the size, and REWRITE spoils it"
short: "相对或索引文件：用不同的记录长度打开却不报 39，写坏文件"
state: todo
priority: medium
size: S
estimate_h: 3
owner: -
worktree:
branch:
depends: [T0702]
claims: []
progress: 0
---

## Brief

Found by the code review of T0702 (2026-12-31), on main too, IBM, ISO 1985 and GnuCOBOL: a file without a record of its attributes, opened alone with a longer record whose length divides the size of the file, gives 00; READ gives parts of two records and REWRITE spoils it. Programs: /home/demo/.cobaltite/scratch-moved/T0702-review4 (b.py). Question of the study: can the length be known (index, a record of the attributes beside the file), and what does Micro Focus do here.

## Log

## Time

## Result

## Notes for others
- 2026-12-31 pm: from T0702: relative files too: one with a single record, opened alone with a longer record, gets 00 and REWRITE spoils it.
- 2026-12-31 pm: from T0702: a shorter record opened alone spoils an indexed file too (2 records of 12 opened with 8: 00, after REWRITE both are gone).
