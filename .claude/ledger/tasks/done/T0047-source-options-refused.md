---
id: T0047
title: "Options in the source still refused (NUMCHECK, ARITH(EXTEND), SSRANGE(ZLEN) in Java, CALLFH, REMOVE)"
owner: runtime-engineer
state: merged
priority: low
size: M
estimate_h: 2.0
actual_min: 33
progress: 100
started:
finished: 2026-12-23 14:46
worktree: ../koopa-rs-t0047-source-options
branch: t0047-source-options
depends: []
claims: [crates/cobaltite-interp (numeric checks), crates/cobaltite-java (SSRANGE refmod), crates/cobaltite-rules options for NUMCHECK/ARITH/SSRANGE, docs]
  - crates/cobaltite-rules/**
evidence:
  - Enterprise COBOL 6.4 Programming Guide SC27-8714-03 pp. 388-392, 794-800
  - Enterprise COBOL 6.4 Migration Guide GC27-8715-03 pp. lviii, 172
  - cobc 3.2 measured (CALLFH -C, REMOVE aborts)
commits: [7888b4773, 57fb28aba]
updated: 2026-12-23 15:02
---

## Brief

todo.md "Execute more of COBOL": IBM NUMCHECK with ABD (binary; zoned/packed), floating point with ARITH(EXTEND), SSRANGE(ZLEN) reference modification in Java; GnuCOBOL CALLFH and REMOVE. Each needs what the manual tells; refuse with pages if it stays silent.

## Time
- 2026-12-23 14:20 → 14:46 runtime-engineer (26 min)
- 2026-12-23 14:55 → 15:02 runtime-engineer (7 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-23 14:46 runtime-engineer: committed 7888b4773; tests green (see Result); state review
- 2026-12-23 15:02 runtime-engineer: review fixes in 57fb28aba: (1) bypass only with IBM syntax, MF ENTCOBOL/OS390 test; (2) float ** refused before folding, tests F ** 1 + G, G - F ** 2; (3) Migration Guide p. xl (PH08642 p. xli) in code/tests/docs en zh ja; (4) p. 801 for comparisons; (c) MF SSRANGE"3" Java cross-check; (d) Java refuses empty-able part as CALL argument (BY REFERENCE/CONTENT), tested. EC2: check 0 warnings; rules lib options 43/43, manual_pages 3/3, interp options 37/37, semantics options 10/10, java programs 31/31.

## Result

Review fixes: commit 57fb28aba (see log 2026-12-23 15:02).

Commit 7888b4773 on t0047-source-options.
- Java: SSRANGE(ZLEN) zero-length refmod executed where read/moved to (Cobol.partOrNone/replaceOrNone); cross-check ibm_parts_of_length_0 (java programs). Still refused: ODO groups, part passed as area (CALL).
- ARITH(EXTEND): statements with only COMP-1/COMP-2 receivers+operands, no * or **, computed as ARITH(COMPAT) (PG 6.4 p. 800); test ibm_extended_floats_sc27_8714_03_p800 compares both options. Other floats (incl. float literals, comparisons with them, newly refused) refused naming pp. 794-800.
- NUMCHECK ABD (binary, zoned/packed): kept refused; messages name PG pp. 388-392 and Migration Guide GC27-8715-03 pp. lviii, 172 (checks removed at compile time).
- GC: CALLFH alone / CALLFH"EXTFH" accepted (cobc 3.2 -C same code); other handlers refused; REMOVE refused (cobc 3.2 aborts: 127 Windows, SIGFPE Linux).
- Tests (EC2): check workspace --tests 0 warnings; rules lib options 43/43; interp options 36/36; semantics options 10/10; java programs 31/31; rules manual_pages 3/3; ir lib 0 tests.
- Docs: compatibility/evidence en zh ja; todo item removed.
- Note: T0049 touches run.rs/interp MOVE/native; this task does not touch those spots.

## Notes for others
- 2026-12-23 14:19 pm: dispatched from main 10d348720 (free slot after T0013).
- 2026-12-23 14:46 pm: 7888b4773 verified; to rules-reviewer.
- 2026-12-23 14:55 pm: review findings 1-4 + doubts c,d sent back.
- 2026-12-23 15:02 pm: 57fb28aba verified; review fixed (targeted); ready-to-merge.
- 2026-12-23 15:29 pm: merged in batch 229 (main f1aab82c1, 3025/0, oracle 45+10+6).
