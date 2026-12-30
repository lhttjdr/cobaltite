---
id: T1135
title: Java - a called program whose LINKAGE record gets an address (SET ADDRESS OF, memory routines)
short: Java：被调用程序中的地址项
state: running
priority: high
size: S
estimate_h: 4
owner: java-engineer
worktree:
branch:
depends: [T1009, T1017]
claims: []
progress: 10
---

## Brief

Java refuses every called program of Micro Focus with a LINKAGE record that gets an address (crates/cobaltite-java/src/lib.rs, 'each call of Micro Focus unlinks'), so the example HRLHLHEXAM04 does not run there. Run and compiled carry it out. Case table first; the rows on Java of design/cases/mf-library-memory.tsv (T1009) name the programs. Done: these programs run in Java as with run, or are refused with a reason; guide in three languages.

## Log

- 2026-12-31 08:18 study started: read refusals (cobaltite-java/src/lib.rs:626), ir/pointers.rs, interp/llvm tell_addresses, java calls.rs/pointers.rs/places.rs; ran lkp-001, MLM-001/003/055, sticky example, keep.cbl with run/compile/java; found second Java gap: the special register ADDRESS OF X as RETURNING/GIVING target (and as BY REFERENCE argument) fails in places.rs path.

## Time

- 2026-12-31 08:18 → (open) task-investigator

## Result

## Notes for others
