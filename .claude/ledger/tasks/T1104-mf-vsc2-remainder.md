---
id: T1104
title: MF: DIVIDE REMAINDER with P under ARITHMETIC VSC2 is accepted without a word
short: VSC2 remainder not told
state: running
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1104-vsc2-remainder
branch: t1104-mf-vsc2-remainder
depends: [T0942]
claims: []
progress: 80
batch: 295
---

## Brief

NUM-354: with ARITHMETIC"VSC2" the remainder of an operand with P gives 002, and no page tells it. Found in the review of T0942. Search (pages of the directive, examples, other editions, web); then settle it or register a point, refused by default, in run, compiled and Java, with row, tests and guide.

## Log

- 11:33 Start. Base is java-values-295 (8b440b694, T0942), not main: NUM-354 and the Java lines exist only there.
- Settled by HRCDRHCDIR96 (directive REMAINDER): 534, not 002. No point registered. Search in docs/evidence/micro-focus.md.
- 11:48 Code, cases, guide and docs written; not compiled, no machine. Copy d1079a7b9; text precheck clean.

- 11:55 Returned by the review. 12:01 answered, newest copy beac6da10 (before it d1079a7b9), text precheck clean against 8b440b694, not compiled.
  - REMAINDER"2" with P: point UAR025, refuse by default, `unguaranteed` = 534.
  - IBM settled as 534 (6.4 p. 338 and 785, X3.23-1985 p. VI-81; GC26-3857-3 p. 170), an inference for ROUNDED. NUM-351 and the guide changed. The rule method of the first round is gone: one scale for every dialect.
  - ARITHMETIC"OSVS": the refusal of a remainder whose intermediate result has other places is removed (HRLHLHPDF80E, p. 170); test os_vs_single_pair.
  - Found on the way: `run` and compiled took an edited quotient with P (ZZ9PP) without its places; now with them (NUM-537). Java refuses that form, as before.

Cases: NUM-351 IBM, 354 VSC2, 530 OSVS, 534 ENTCOBOL, 535 OS390 (all 534); 531 and 532 REMAINDER"2" (UAR025, both levels); 533 signs; 536 REMAINDER"2" without P after the digits; 537 edited quotient. Guide test `the_guide_on_other_results`.

Run when a machine is there (also cargo check --workspace --tests):
- cargo test --locked --no-fail-fast -p cobaltite-cli --test arithmetic_cases
- cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus os_vs
- cargo test --locked --no-fail-fast -p cobaltite-java --test unspecified
- cargo test --locked --no-fail-fast -p cobaltite-runtime -p cobaltite-rules -p cobaltite-native
- cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages
- tools/dev/precheck.sh

## Time

- 2026-12-29 11:33 to 11:48
- 2026-12-29 11:55 to 12:01

## Result

The remainder is that of the quotient as the item has it: for IBM, and for Micro Focus whatever ARITHMETIC is, in run, compiled and Java. REMAINDER"2" with P is the point UAR025. Uncommitted and untested.

## Notes for others

- With IBM at 534 the two models which HRCDRHCDIR96 names no longer differ for P in this repository. The point stays, as the page itself does not tell the place of the last digit.
- NUM-354 to 356 are of T0942 and still clash with batch 294.
