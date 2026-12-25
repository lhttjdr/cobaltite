---
id: T0049
title: "GnuCOBOL: MOVE of non-digit DISPLAY numbers as cobc does"
owner: runtime-engineer
state: merged
priority: medium
size: S
estimate_h: 1.5
actual_min: 80
progress: 100
started: 2026-12-23 13:48
finished: 2026-12-23 15:38
worktree: ../koopa-rs-t0049-gc-move-nondigit
branch: t0049-gc-move-nondigit
depends: []
claims:
  - crates/cobaltite-rules/src/run.rs
  - crates/cobaltite-runtime/**
  - crates/cobaltite-java/**
evidence: []
commits: [d1a8d25c0, 325cca8a1, 15122e15f]
updated: 2026-12-23 15:38
---

## Brief

todo.md "Execute more of COBOL": cobc 3.2 copies the characters by the point, space → zero ('12A' → 012A / 2A; ' 1 ' → 0010; trailing sign kept or 0; separate sign '-' only for '-'), measured with all -std values. Needs a rule of its own, in the interpreter and in Java (cross-check). Measure with cobc only, never read libcob.

## Time

- 2026-12-23 14:30 → 14:36 rules-reviewer (review, 6 min)
- 2026-12-23 13:48 → 14:29 runtime-engineer, 41 min
- 2026-12-23 14:37 → 15:00 runtime-engineer (review fixes), 23 min
- 2026-12-23 15:22 → 15:38 runtime-engineer (red fix after batch 229), 16 min

## Log

- 2026-12-21 pm: entered from docs/todo.md

- 2026-12-23 13:48 runtime-engineer: started; measuring with cobc 3.2

- 2026-12-23 14:10 runtime-engineer: measured with local cobc 3.2, all -std (acu needs a terminal): rules in docs/compatibility.md "MOVE of DISPLAY numbers which are not digits". New findings beyond the brief: same description = bytes copied; negative sign sets bit x40 of any char; an invalid sign is rewritten in the SOURCE (0 / +), also for alnum targets; edited targets keep spaces/odd floating; packed last digit depends on -std; binary/float targets = low-four-bits value.
- 2026-12-23 14:18 runtime-engineer: implemented run.zoned-moves (by-value | by-characters; GC by-characters, IBM/ISO open, MF manual); runtime Number::moved_by_characters, zoned_source_after_move (interp + native write the source back); refusals (edited, packed, alnum with invalid sign, P); Java: run-time guard (refuses zoned/edited/packed/alnum-invalid-sign). Claims extended (no conflicts): cobaltite-interp src/lib.rs + tests/gnucobol.rs, cobaltite-native src/lib.rs, rules/*.toml, rules tests (missing-rule counts), cli tests/compile/zoned-moves-gc.*, docs. progress 70 (code+docs done, EC2 tests pending). Estimate exceeded: ~1 h left.

- 2026-12-23 14:27 runtime-engineer: EC2 tests: rules + runtime all green; interp all binaries green (incl. gnucobol 76, micro_focus 164, micro_focus_probes after adding run.zoned-moves to OTHERS); java --test gnucobol 36/36 (after Java refuses a space sign to alnum: Java gave 120, cobc/run 12 ); cli --test compile 14/14 (zoned-moves-gc); NIST sample 5/5; cargo check --workspace --tests 0 warnings. Committed d1a8d25c0.

- 2026-12-23 14:36 rules-reviewer: reviewed d1a8d25c0 (read-only; cobc 3.2 reruns of zoned-moves-gc.cbl under 15 -std incl. acu/acu-strict with -fno-console-is-crt: zoned output identical, only BINARY width differs). Findings 1-4 in the handback: alnum-edited/national targets with invalid sign not refused (cobc 1 20 + source rewritten); interp source write-back re-evaluates subscripts (lib.rs:1352); Java moves -000 by value (likely 000 vs 00p); acu was measurable. Verdict: changes requested.

- 2026-12-23 14:50 runtime-engineer: review fixes applied (not committed yet). Measured with cobc 3.2 (default, mf, ibm, cobol85, acu -fno-console-is-crt, all equal): alnum-edited targets get decoded digits and rewrite the source (12: -> XBXXX `1 20 `, src 120; LSEP *1: -> `1 :  `, src +1:); group target raw bytes, no rewrite; ref-mod X5(2:3) ` 120 `; single subscripted source rewritten in place (12:45:78: I=2 -> A4 0450, TB 12:45078:); MOVE ZS(I) TO I A4 no rewrite visible -> refused; overlap by REDEFINES irregular even with digits (S999 -123 -> 999 over it 00p, 123 -> 9999 0000, 999 -> XBXX `1   `, S999 -> XXX `12s`) -> refused unless same description; national: cobc unfinished -> refused; -000 LSEP -> S999 00p.
- 2026-12-23 14:50 runtime-engineer: code: runtime takes_characters/zoned_moves_by_characters/zoned_overlap_refused, ZONED_OVERLAP/ZONED_MOVED_SOURCE, national/DBCS refusal; interp source location computed once (source_at, fixed), overlap and moved-source refusals; native Ctx.moved_rewrites + cbl_move_rewrites (llvm emit.rs Operation::Move only, as interp); Java guard: own texts for alnum invalid sign/space, negative zero (Cobol.zonedNegativeZero), overlap (ZONED_OVERLAP when known, own text when subscripted); tests interp zoned_moves_to_characters + refused list, java zoned_moves (5 cross-checked, 9 refused), compile .shows pins all 25 cobc lines; docs en/zh/ja + todo.
- 2026-12-23 14:52 runtime-engineer: EC2 cargo check --workspace --tests: 0 warnings.
- 2026-12-23 14:56 runtime-engineer: EC2 run 1: runtime, rules, interp all binaries ok except interp gnucobol zoned_moves_refused (PIC N refused at declaration for GC: case dropped, runtime refusal kept); java gnucobol zoned_moves (Java gives 1 12 for signed 1A2 to XBXXX: Java now refuses any non-digit to items of characters); cli compile 14/14 (native incl. zoned-moves-gc). Run 2 after fix: check 0 warnings, interp gnucobol 77/77, java gnucobol 36/36. target/tmp removed; ec2 line removed (box left up).
- 2026-12-23 15:00 runtime-engineer: committed 325cca8a1; progress 100 (all 5 findings + doubt handled).
- 2026-12-23 15:38 runtime-engineer: batch 229 found 325cca8a1 red (java random nested javac mNText()/mG.tText(1); NIST Java GC javac SM205A ST101A ST119A; can-share-bytes refusals SQ108A SQ122A SQ136A-138A). Cause: zoned_move_guard used text_of_number without areas.tested (as tested_text checks) and refused overlap on any subscript in the same area. Fix: guard uses tested_text (untested items hold a value, cannot have non-digits), overlap by known addresses or can_overlap extents. Merged main f1aab82c1 (no conflicts) with the fix in the merge commit 15122e15f. EC2: check 0 warnings; java random 10/10; java gnucobol 36/36; interp gnucobol 77/77; cli compile 14/14; NIST Java GC full: 403 programs, 383 translated, 383 same, 0 different, 0 javac failures. target/tmp and target/release removed.

## Result

New run rule `zoned-moves` (by-value | by-characters), GC = by-characters (measured cobc 3.2, all -std but acu), IBM/ISO by-value (open), MF by-value (manual, = invalid-zoned). Runtime `Number::moved_by_characters`, `zoned_source_after_move` (interp and native write the rewritten source sign back); refusals `Fault::ZonedMove` / `zoned_move_text` for numeric edited, packed, alnum with invalid source sign, P items. Binary/float targets keep the invalid-zoned value (measured equal). Java: run-time guard (`zoned_move_guard`): moves value for digits; refuses zoned targets (own text), the runtime refusals (same text), and a space sign to alnum (own text).
- Tests: interp gnucobol `zoned_moves`, `zoned_moves_refused` (expected output = cobc run of the same program); java gnucobol `zoned_moves`; cli tests/compile/zoned-moves-gc.{cbl,args,shows}; rule counts (files.rs 68, rm_cobol, probe NOT_MEASURED, micro_focus_probes OTHERS).
- Docs: compatibility.md "MOVE of DISPLAY numbers which are not digits" (en/zh/ja, table + rules + refusals); semantic-rules.md rule counts 68 (en/zh/ja); todo.md item replaced by the still-open refused part. Version tables unchanged (no dialect/version support change).
- Open (in todo.md): edited/packed/alnum-invalid-sign/P rules of cobc not followed; Java zoned targets with non-digits; the source rewrite is done only for MOVE statements (not READ INTO etc., not measured).
- Claims used beyond the brief (no conflicts with running tasks): cobaltite-interp src/lib.rs + tests, cobaltite-native src/lib.rs, cobaltite-rules rules/*.toml + tests, cli tests/compile/zoned-moves-gc.*, docs.

- Review round (325cca8a1): 1) alnum-edited targets now follow cobc (decoded digits + source rewrite), group raw, national/DBCS refused; 2) source location computed once (interp source_at; native Ctx.moved_rewrites via new cbl_move_rewrites emitted by llvm for MOVE statements only); a subscripted/ref-mod/ODO source with invalid sign and >1 target refused (ZONED_MOVED_SOURCE, cobc does not rewrite); 3) Java refuses negative zero to signed zoned (Cobol.zonedNegativeZero) and any non-digit to items of characters (own text); 4) acu wording fixed (docs, test comment); 5) zoned-moves-gc.shows pins all 25 cobc lines (2 new: XBXXX, subscripted source). Doubt: overlap by REDEFINES refused unless same description (ZONED_OVERLAP; cobc irregular even with digits).
- Tests: interp zoned_moves_to_characters (new, = cobc), zoned_moves_refused (overlap, moved source); java zoned_moves 5 cross-checked + 9 refused.
- Docs: compatibility.md en/zh/ja table rows, rules, refusals, Java list; todo.md open part updated.
- Claims beyond the brief this round: cobaltite-llvm src/emit.rs (one call + declare in Operation::Move), cobaltite-native, cobaltite-interp src/lib.rs (move code only).

## Notes for others
- 2026-12-23 13:48 pm: dispatched from main 589a9d66b (parallelism raised; box has 128 vCPU, load ~10).
- 2026-12-23 14:30 pm: d1a8d25c0 verified; to rules-reviewer.
- 2026-12-23 14:37 pm: review findings 1-5 sent back to the author; overlap note sent to T0047.
- 2026-12-23 15:03 pm: 325cca8a1 verified (trailer, clean); review round fixed per Result; ready-to-merge (llvm emit touched: batch NIST compiled covers it).
- 2026-12-23 15:29 pm: dropped from batch 229 red: java random nested javac (zoned_move_guard uses untested xText accessors) and NIST Java GC (SM205A ST101A ST119A javac; SQ1xx refusals). Sent back.
- 2026-12-23 16:29 pm: 15122e15f verified (clean, trailer; red fix: java random 10/10, NIST Java GC 383 same, 0 javac); ready-to-merge (batch 232).
- 2026-12-23 17:01 pm: in batch 232.
- 2026-12-23 17:16 pm: merged in batch 232 (main 46873e273, pushed).
