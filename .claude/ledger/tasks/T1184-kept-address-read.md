---
id: T1184
title: "IBM: a kept address stops at the READ which leaves bytes undefined; a recursive caller shows them in silence"
short: "IBM：READ 后保留地址里的未定义字节"
state: blocked
wait_reason: "T1232 已全部通过，可以在 batch311 上开始；等空出人手"
priority: high
size: S
estimate_h: 3
sprint: 306
depends: [T1125, T1232]
claims: []
progress: 100
updated: 2026-12-31 20:01
parent: T0048
kind: code
phases: [study, design, code, unit]
---

## Brief

Slice 3 of studies/T0048.md and the defect of a RECURSIVE caller (~/.cobaltite/scratch-moved/T0048-feas/g/rec.cbl: wrong result in run and compiled, Java not tried).

## Time
- 2026-12-31 13:44 → 13:58 task-investigator (14 min)

## Where it stands
- Study written: studies/T1184.md (base origin/main 7a03fae4f merged into t1184).
- No product code changed; scratch programs in ~/.cobaltite/scratch-moved/T1184/.
- Next: gate submit study; feasibility-checker proves assumptions 1, 2, 7 and judges the cut (A 1.5 h, B 1.5–2 h).

## Log

- 2026-12-31 20:01 pm: study returned by the feasibility-checker; my decisions 2 to 4 are replaced: no stop at the READ (it would stop four valid programs); the check stands at the use in the called program, in the words of today, one slice (A and B), 3 h; USE GLOBAL declaratives count too. Coded after T1125 and T1232. The investigator corrects the study by section 9; no new research.
- 2026-12-31 13:45 task-investigator: merged origin/main 7a03fae4f into t1184; read T0048 study, design/unknown-contents.md, undefined.rs, one_storage.rs, interp/llvm/native/java READ and refusal paths; ran 20 IBM programs with target/debug/cobaltite of 12-30 12:41 (run and Java): locala/keepvar/keep2/ptrtake/keptshort3/kept_later refused before run; rec/rec_chain/rec_subnonrec show [GHI   ] in silence (Java too); rec_copy/rec_r3/rec_w/control keep running; shortarg stops at CALL; NIST has 0 RECURSIVE/ADDRESS OF files.
- 2026-12-31 13:58 task-investigator: study written in studies/T1184.md: pages LR 6.4 pp. 17–19, 102, 264, 318, 320, 426–429, 443 and PG 6.4 p. 16; code places in ir, interp, runtime, llvm, native, java, check, graph; neighbours T0048/T0181/UKC-026/UKC-125; affected; 8 assumptions; cut A (1.5 h) + B (1.5–2 h), estimate 2 h looks low (3–3.5 h); 4 decisions. progress 100 (study complete, awaiting feasibility pass).
- 2026-12-31 14:05 pm: study PM decisions: (1) SET ADDRESS OF L TO NULL is NOT a kept address; (2) stop on any short READ of a keepable record (no reach comparison); (3) stop at the READ, not at a later use (unused active parameter still stops); (4) refusal words 'not supported: ...' at READ; estimate 2 -> 3.5 h one task (slice A kept address + slice B recursive active parameter); row ids allocated at design.
- 2026-12-31 16:02 pm: study decided at 14:05; next: feasibility. Not given out now: more than 5 tasks wait for their push (README, Convergence).
- 2026-12-31 19:57 feasibility-checker: study RETURN (studies/T1184.md section 9): the stop at the READ would stop four valid programs, RECURSIVE is not the condition (declar, silent wrong result); trial build: the check at the use in the program called is right in the three ways; one slice, 3 h, after T1125.
