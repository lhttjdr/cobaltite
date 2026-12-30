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
progress: 25
---

## Brief

Java refuses every called program of Micro Focus with a LINKAGE record that gets an address (crates/cobaltite-java/src/lib.rs, 'each call of Micro Focus unlinks'), so the example HRLHLHEXAM04 does not run there. Run and compiled carry it out. Case table first; the rows on Java of design/cases/mf-library-memory.tsv (T1009) name the programs. Done: these programs run in Java as with run, or are refused with a reason; guide in three languages.

## Log

- 2026-12-31 08:18 study started: read refusals (cobaltite-java/src/lib.rs:626), ir/pointers.rs, interp/llvm tell_addresses, java calls.rs/pointers.rs/places.rs; ran lkp-001, MLM-001/003/055, sticky example, keep.cbl with run/compile/java; found second Java gap: the special register ADDRESS OF X as RETURNING/GIVING target (and as BY REFERENCE argument) fails in places.rs path.
- 2026-12-31 08:28 studies/T1135.md written (78 lines); gate: `python3 -I gate.py submit T1135 study task-investigator ...` → T1135 study submit (returns of study: 0). Cut S1+S2 = 5-6 h; S3 separate 1-2 h. Waiting for feasibility-checker.
- 2026-12-31 08:22 PM decisions applied to studies/T1135.md: T1135 = S1+S2 (5-6 h, M); S3 own task later (1-2 h); no-address message names the item as run (three_ways/messages.tsv:13 check); three_ways rows note; new rows CALLS 1811-1824, LKP 205-208, MLM 180-184, MDR 643-644 registered in row-ids.md; duplicate retry line removed from gates.tsv; study resubmitted.

## Time

- 2026-12-31 08:18 → 08:22 (4 min) task-investigator, loop 0 study

## Result

## Notes for others
