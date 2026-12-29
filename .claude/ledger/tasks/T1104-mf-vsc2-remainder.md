---
id: T1104
title: MF: DIVIDE REMAINDER with P under ARITHMETIC VSC2 is accepted without a word
short: VSC2 remainder not told
state: blocked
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

Cases: NUM-354 VSC2 (534), 357 OSVS, 358 VSC2 with REMAINDER"2", 359 REMAINDER"2" alone, 360 signs; guide test `the_guide_on_other_results`. ENTCOBOL and OS390 share the rule of VSC2 and have no case of their own.

Run when a machine is there (also cargo check --workspace --tests):
- cargo test --locked --no-fail-fast -p cobaltite-cli --test arithmetic_cases
- cargo test --locked --no-fail-fast -p cobaltite-runtime -p cobaltite-rules -p cobaltite-native
- cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages
- tools/dev/precheck.sh

## Time

- 2026-12-29 11:33 to 11:48

## Result

With Micro Focus the remainder is that of the quotient as the item has it, whatever ARITHMETIC is, in run, compiled and Java. Uncommitted and untested.

## Notes for others

- IBM keeps 002 (NUM-351, Language Reference 6.4 p. 338). GC26-3857 p. 170 has the quotient cut to its receiver, so that value deserves a check.
- The refusals `Either::Remainder` in crates/cobaltite-ir/src/os_vs.rs may be settled for Micro Focus by HRCDRHCDIR96.
- Row numbers NUM-354 to 367 are also used in batch 294: renumber at the merge.
