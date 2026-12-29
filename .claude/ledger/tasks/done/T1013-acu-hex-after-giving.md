---
id: T1013
title: ACUCOBOL-GT: may strict mode report H"nn" after GIVING
short: ACU strict mode and hex literals
state: merged
priority: medium
size: S
estimate_h: 1
owner: manual-researcher
worktree:
branch:
depends: []
claims: []
progress: 100
batch: 294
---

## Brief

A review doubt, not verified: an ACUCOBOL-GT manual has H"0A" in a VALUE clause, so strict mode may wrongly report H"nn" after GIVING for ACU. Find the page on numeric hexadecimal literals and where they are allowed, then correct strict mode or keep it with the page.

## Log
- 2026-12-29 12:48 PM: closed, in main with 5ab2444ee. Left: the correction of strict mode is T1018.

## Time
- 2026-12-29 07:16 → 2026-12-29 07:22 manual-researcher

## Result

- Strict mode is right to report H"nn" after GIVING or RETURNING: it is a nonnumeric literal in ACUCOBOL-GT (BKRFRFSTRCRF2.1.2.2), and return-value is "a numeric literal or data item" (S146, S147, S216). VALUE H"0A" is a text.
- H#nn, X#nn, B#nn, O#nn are numeric and allowed. commit 5ab2444ee in t0997-mf-research (worktree koopa-rs-t0997-mf-research), docs/evidence/README.md.
- Tried with target/debug/cobaltite of 2026-12-29 00:53, check --dialect ACU --strict: GOBACK GIVING H"07" is not reported; STOP RUN and EXIT PROGRAM do not parse H#07 and 1.5. On main the grammar of EXIT PROGRAM has changed since; that of STOP RUN still has only an integer (read, not run).
- Cases to pin, for each of the three statements: H"07" and X"07" reported; H#07, X#07, B#11, 1.5, -1 and an item accepted.

## Notes for others

### PM, 2026-12-29

Research accepted: strict mode is right to report H"nn". The fix it found is T1018. Ends as merged with evidence 5ab2444ee.
