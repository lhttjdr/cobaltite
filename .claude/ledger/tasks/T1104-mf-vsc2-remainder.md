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

## Review 1 (RETURN)

**T0990 (9c0eb30a3): PASS on the code, with one search step still open. T1104 (d1079a7b9): RETURN, small. `ARITHMETIC` alone is carried by the pages; `REMAINDER"2"` is not.**
By reading only, plus small programs with main's older binary. Neither commit is compiled or tested, so both still need test counts.

T0990: my points
1. **NOKEYCHECK: answered.** UFI059 and `tells_status` are gone from the runtime, IR and Java, so the two can no longer differ there. FILES-763 (key without `SUPPRESS`) and 764 (key left out) run in all three ways.
2. **UFI059 retired, 00: answered.**
   - HRLHLPDF613U903 has 02 only for a write that "created a duplicate key value", and fhmisc says the value is not stored.
   - It is marked as an inference in the evidence. Registry, inventory and the docs in en, zh and ja agree.
   - The vendor's program is FILES-742, and FBR-106 is changed.
3. **Missing cases: answered.** READ PREVIOUS is 765, files without the key record are 766 and 767, a DBCS key is 768 and a numeric literal is 769.
4. **Doubt on "every version": answered** with the COBOL/2 1.2 change list.

**Still open:** UFI057 and UFI058 stay registered points, but the evidence says no browser was there and docs.rocketsoftware.com was not read. The evidence rule wants that search before a point is registered. It needs no code: do it before the push, or give it a task.

T1104: does it carry a changed result without a point?

**`ARITHMETIC` with the default `REMAINDER"1"`: yes, 534 is right.**
- HRLHLHPDF80E defines the remainder by "the quotient (identifier-3)", and that item holds 100.
- HRLHLPDF603S005 applies `ARITHMETIC` to intermediate results "as the expression is evaluated".
- GC26-3857-3 p. 419 also fits for OSVS: a single pair of operands gives no intermediate result, except with TRUNC for COMPUTATIONAL items. It is worth adding to the evidence.

1. **`REMAINDER"2"` is not settled (NUM-358, NUM-359).** HRCDRHCDIR96 calls that method compatible with all IBM compilers **and** with ANSI 2002. For `P` this repository has two different answers for those two:
   - IBM gives 002 (NUM-351), and IBM-run.toml bases `whole-quotient` on this same Micro Focus page.
   - The standard gives 534 (FCD 2001, DIVIDE, rule 6c).
   - The FCD is also used only in part. Its quotient has the same number of digits as identifier-3, while our `"2"` keeps all digits (100 / 3 into `PIC 9` gives 1).
   - The evidence names only the limit "no example with P", not this conflict.
   - **Program:** `$SET ARITHMETIC"VSC2" REMAINDER"2"`, `T PIC 9(3)PP`, `DIVIDE 1234 BY 7 GIVING T REMAINDER R`. Main gives 002, the commit gives 534 without a word. `REMAINDER"2"` alone gives 534 on main already, also without a word.
   - **To do, one of two:**
     - Register a point for `REMAINDER"2"` with `P` in the quotient, whatever `ARITHMETIC` is. Refuse by default, with 534 as `unguaranteed`, in run, compiled and Java. It needs tests at both levels, the guide, and the browser search, which the evidence says was not possible.
     - Or settle IBM first. Page 338 has an intermediate field only for ROUNDED and for an edited item, and otherwise says "identifier-3, the quotient". If IBM becomes 534 without ROUNDED, the conflict is gone for that form. ROUNDED still has to be decided.
2. **`ENTCOBOL` and `OS390` have no case**, though the guide says in three languages that their result changes. Each value of a directive needs a test.
3. **The reason in NUM-358 cannot be run.** It says "as `DIALECT"VSC2"` sets both", but main refuses `DIALECT"VSC2"`, `"OSVS"`, `"ENTCOBOL"` and `"OS390"`. So only programs that set the directives themselves are affected; say so in the row.
4. **Row ids:** NUM-354 to 360 are taken in batch 294, as the task file says.

**Checked, no fault:** the new scale is applied before the digits are cut to the item, and the IBM path is unchanged. Run, compiled and Java ask the same rule. I found no caller left with the old signature. The guide says the same in en, zh and ja.

**Proposed line for cases.md:** "A page that names two models for one rule (IBM and the standard): compare what we have for each of them in the case at hand. If they differ, the page does not settle it."
