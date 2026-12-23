---
id: T0049
title: "GnuCOBOL: MOVE of non-digit DISPLAY numbers as cobc does"
owner: runtime-engineer
state: review
priority: medium
size: S
estimate_h: 1.5
actual_min: 41
progress: 100
started: 2026-12-23 13:48
finished: 2026-12-23 14:29
worktree: ../koopa-rs-t0049-gc-move-nondigit
branch: t0049-gc-move-nondigit
depends: []
claims:
  - crates/cobaltite-rules/src/run.rs
  - crates/cobaltite-runtime/**
  - crates/cobaltite-java/**
evidence: []
commits: [d1a8d25c0]
updated: 2026-12-23 14:29
---

## Brief

todo.md "Execute more of COBOL": cobc 3.2 copies the characters by the point, space → zero ('12A' → 012A / 2A; ' 1 ' → 0010; trailing sign kept or 0; separate sign '-' only for '-'), measured with all -std values. Needs a rule of its own, in the interpreter and in Java (cross-check). Measure with cobc only, never read libcob.

## Time

- 2026-12-23 13:48 → 14:29 runtime-engineer, 41 min

## Log

- 2026-12-21 pm: entered from docs/todo.md

- 2026-12-23 13:48 runtime-engineer: started; measuring with cobc 3.2

- 2026-12-23 14:10 runtime-engineer: measured with local cobc 3.2, all -std (acu needs a terminal): rules in docs/compatibility.md "MOVE of DISPLAY numbers which are not digits". New findings beyond the brief: same description = bytes copied; negative sign sets bit x40 of any char; an invalid sign is rewritten in the SOURCE (0 / +), also for alnum targets; edited targets keep spaces/odd floating; packed last digit depends on -std; binary/float targets = low-four-bits value.
- 2026-12-23 14:18 runtime-engineer: implemented run.zoned-moves (by-value | by-characters; GC by-characters, IBM/ISO open, MF manual); runtime Number::moved_by_characters, zoned_source_after_move (interp + native write the source back); refusals (edited, packed, alnum with invalid sign, P); Java: run-time guard (refuses zoned/edited/packed/alnum-invalid-sign). Claims extended (no conflicts): cobaltite-interp src/lib.rs + tests/gnucobol.rs, cobaltite-native src/lib.rs, rules/*.toml, rules tests (missing-rule counts), cli tests/compile/zoned-moves-gc.*, docs. progress 70 (code+docs done, EC2 tests pending). Estimate exceeded: ~1 h left.

- 2026-12-23 14:27 runtime-engineer: EC2 tests: rules + runtime all green; interp all binaries green (incl. gnucobol 76, micro_focus 164, micro_focus_probes after adding run.zoned-moves to OTHERS); java --test gnucobol 36/36 (after Java refuses a space sign to alnum: Java gave 120, cobc/run 12 ); cli --test compile 14/14 (zoned-moves-gc); NIST sample 5/5; cargo check --workspace --tests 0 warnings. Committed d1a8d25c0.

## Result

New run rule `zoned-moves` (by-value | by-characters), GC = by-characters (measured cobc 3.2, all -std but acu), IBM/ISO by-value (open), MF by-value (manual, = invalid-zoned). Runtime `Number::moved_by_characters`, `zoned_source_after_move` (interp and native write the rewritten source sign back); refusals `Fault::ZonedMove` / `zoned_move_text` for numeric edited, packed, alnum with invalid source sign, P items. Binary/float targets keep the invalid-zoned value (measured equal). Java: run-time guard (`zoned_move_guard`): moves value for digits; refuses zoned targets (own text), the runtime refusals (same text), and a space sign to alnum (own text).
- Tests: interp gnucobol `zoned_moves`, `zoned_moves_refused` (expected output = cobc run of the same program); java gnucobol `zoned_moves`; cli tests/compile/zoned-moves-gc.{cbl,args,shows}; rule counts (files.rs 68, rm_cobol, probe NOT_MEASURED, micro_focus_probes OTHERS).
- Docs: compatibility.md "MOVE of DISPLAY numbers which are not digits" (en/zh/ja, table + rules + refusals); semantic-rules.md rule counts 68 (en/zh/ja); todo.md item replaced by the still-open refused part. Version tables unchanged (no dialect/version support change).
- Open (in todo.md): edited/packed/alnum-invalid-sign/P rules of cobc not followed; Java zoned targets with non-digits; the source rewrite is done only for MOVE statements (not READ INTO etc., not measured).
- Claims used beyond the brief (no conflicts with running tasks): cobaltite-interp src/lib.rs + tests, cobaltite-native src/lib.rs, cobaltite-rules rules/*.toml + tests, cli tests/compile/zoned-moves-gc.*, docs.

## Notes for others
- 2026-12-23 13:48 pm: dispatched from main 589a9d66b (parallelism raised; box has 128 vCPU, load ~10).
- 2026-12-23 14:30 pm: d1a8d25c0 verified; to rules-reviewer.
