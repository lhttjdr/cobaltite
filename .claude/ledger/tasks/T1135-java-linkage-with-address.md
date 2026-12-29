---
id: T1135
title: Java - a called program whose LINKAGE record gets an address (SET ADDRESS OF, memory routines)
short: Java：被调用程序中的地址项
state: planned
priority: high
size: S
estimate_h: 4
owner: java-engineer
worktree:
branch:
depends: [T1009, T1017]
claims: []
progress: 0
batch: 299
---

## Brief

Java refuses every called program of Micro Focus with a LINKAGE record that gets an address (crates/cobaltite-java/src/lib.rs, 'each call of Micro Focus unlinks'), so the example HRLHLHEXAM04 does not run there. Run and compiled carry it out. Case table first; the rows on Java of design/cases/mf-library-memory.tsv (T1009) name the programs. Done: these programs run in Java as with run, or are refused with a reason; guide in three languages.

## Log

## Time

## Result

## Notes for others
