---
id: T0310
title: "GOBACK GIVING/RETURNING: arithmeticExpression too wide (cobc 3.2 refuses 1 + 2); per-dialect rule"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 0.8
actual_min: 25
progress: 100
state: merged
worktree: ../koopa-rs-t0310-goback-width
branch: t0310-goback-width
depends: T0017, T0307 (both edit Cobol.kg)
claims: crates/cobaltite-grammars/kg/Cobol.kg (gobackStatement ~6194), parser tests/dialects.rs, docs if a note is needed
evidence: T0017 Log 10:01 (tasks/T0017-fujitsu-literal-separator.md): gobackStatement = (addressOf | identifier | integer) %not moreArithmeticOp | %except(MF) arithmeticExpression; cobc 3.2 accepts GOBACK RETURNING 1.5 but refuses 1 + 2
commits: [6b3bfa6ce, 4953a335b]
updated: 2026-12-23 11:07
---

## Brief

Find what each dialect allows after GOBACK GIVING/RETURNING (IBM LRM, ISO 2002, GC by cobc 3.2, Fujitsu, MF already integer/identifier) and narrow `arithmeticExpression` to what the manuals and cobc allow. Tests per dialect naming the pages; golden full and NIST unchanged.

## Time
- 2026-12-23 10:40 → 11:02 grammar-engineer (22 min)
- 2026-12-23 11:05 → 11:07 grammar-engineer (3 min)

## Log

- 2026-12-23 pm: created from T0017 (batch 218 red analysis).
- 2026-12-23 10:45 grammar-engineer: evidence. IBM, ILE, ISO already have no GIVING/RETURNING (phrase mark). MF HRLHLHPDF908 integer|identifier|ADDRESS OF (already). ACU 8.1.3 p. 6-229: numeric literal or data item, keyword optional, no RAISING. RM 12 p. 328: GOBACK alone. Fujitsu NetCOBOL V11.1 LR B1WD-3304-05ENZ0 6.4: no GOBACK statement (only in the reserved-word list). Hitachi: only 3021-3-605 extensions volume, no GOBACK format -> stays unmarked. cobc 3.2 -std=default (GIVING and RETURNING alike): takes 1, 1.5, -1, +1, "1", ZERO, A, A(1:1), FUNCTION LENGTH(A), LENGTH OF A; refuses 1 + 2, A + 1, A * 2, -A, (1) (syntax error); ADDRESS OF A and a pointer parse but fail as MOVE; GOBACK 1 refused also with -std=acu; RAISING LAST taken (-Wpending).
- 2026-12-23 10:47 grammar-engineer: Cobol.kg gobackStatement: phrase mark + RM FUJITSU; operand = (%except(ACU) addressOf|identifier|integer) | %except(MF) numericLiteral | %only(GC) literal | %except(MF GC ACU) arithmeticExpression (parse unchanged for no dialect); ACU keyword-less %at numericLiteral; raisingPhrase + ACU RM FUJITSU. Test goback_gives_one_operand (dialects.rs). Koopa stage GobackStatement.stage: GIVING/RETURNING "foo" now + (GC takes it, cobc measured; outside claims but the stage pins the parse). Docs: Note 24 in compatibility-notes en/zh/ja. No version-table change (strict-mode cells unchanged). progress 60% (code+docs done, tests pending).
- 2026-12-23 10:53 grammar-engineer: box at its 3-hour end at 10:51; waiting for the new one.
- 2026-12-23 11:00 grammar-engineer: new box. parser dialects 130/130 (goback_gives_one_operand, a_decimal_after_goback ok); grammars stages 10/10; rules manual_pages 3/3; semantics+interp 56 binaries, 1204 passed 0 failed; COBALTITE_GOLDEN=full golden --release 3/3 (cobol85 510/510, cobol85_pp 459/459, koopa 1/1, koopa_free 1/1, 0 differ); cargo check --workspace --tests: 0 warnings. NIST not run (not in brief; batch). Committed 6b3bfa6ce. progress 100%.

- 2026-12-23 11:07 grammar-engineer: review fix: literal alternative %only(GC) -> %except(MF ACU) (unmarked dialects such as HITACHI were reported for GIVING ZERO / X"01"). cobc 3.2 takes GOBACK GIVING X"01". Asserts: HITACHI takes 1, 1.5, "1", ZERO, X"01"; GC takes X"01". Note 24 en/zh/ja: GIVING "foo" parses without a dialect. dialects 130/130, stages 10/10, manual_pages 3/3, golden full 3/3 (cobol85 510, pp 459, 0 differ), check 0 warnings. Commit 4953a335b.

## Result

- Review fix 4953a335b: literal alternative is %except(MF ACU), so unmarked dialects (Hitachi) are not reported.
- Commit 6b3bfa6ce on t0310-goback-width (on top of T0307 10d79a448).
- gobackStatement: GIVING/RETURNING take one operand; arithmeticExpression is flagged for MF GC ACU (still parsed without a dialect, as Koopa); phrase flagged for RM FUJITSU; RAISING flagged for ACU RM FUJITSU; ACU operand = numeric literal or identifier (no ADDRESS OF, no alnum literal, no figurative), keyword-less form takes a numeric literal; GC takes literal of any class and figurative constant.
- Parse change without a dialect: GOBACK GIVING/RETURNING "foo" (and ZERO) now parse (GC valid); Koopa stage GobackStatement.stage switched from - to + with a comment (file outside claims; needed because the stage pins the parse). Golden full unchanged.
- Docs: Note 24 in docs/{,zh/,ja/}compatibility-notes.md. No version-table change (cells unchanged). No diagram spec/list touched, so no overview regeneration.
- Evidence: ACU 8.1.3 p. 6-229; RM 12 LR p. 328; NetCOBOL V11.1 LR B1WD-3304-05ENZ0 6.4; MF HRLHLHPDF908; cobc 3.2 measurements in Log 10:45.

## Notes for others
- 2026-12-23 10:39 pm: dispatched from t0307-separator-rest 10d79a448.
- 2026-12-23 11:02 grammar-engineer: follow-ups for the PM: (1) NetCOBOL has no GOBACK statement at all (V11.1 LR 6.4), but gobackStatement does not mark FUJITSU; strict mode should report GOBACK itself for FUJITSU (separate task, changes strict output for all Fujitsu programs with GOBACK). (2) Hitachi GOBACK phrases need the 標準仕様編 of the COBOL2002 language manual, not in reference/. (3) NIST not run here (batch).
- 2026-12-23 11:03 pm: 6b3bfa6ce verified; GobackStatement.stage line - -> + accepted (cobc 3.2 accepts "foo"; precedent T0017). Review dispatched. Follow-ups: T0318 (FUJITSU strict: GOBACK itself), Hitachi standard volume search added to T0318 research.
- 2026-12-23 11:05 pm: review (~8 min): %only(GC) literal branch before arithmeticExpression marks HITACHI for GIVING ZERO / X"01"; sent back.
- 2026-12-23 11:08 pm: 4953a335b verified (fix as the reviewer proposed, tests ran 11:06 on the new box: old box was terminated 10:51); ready-to-merge, batch 221.
- 2026-12-23 11:21 pm: merged in batch 221 (main 281986121, 2947/0).
