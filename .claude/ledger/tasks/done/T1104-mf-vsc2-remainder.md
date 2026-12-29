---
id: T1104
title: MF: DIVIDE REMAINDER with P under ARITHMETIC VSC2 is accepted without a word
short: VSC2 remainder not told
state: merged
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1104-vsc2-remainder
branch: t1104-mf-vsc2-remainder
depends: [T0942]
claims: []
progress: 100
batch: 296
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
- 2026-12-29 12:26 Second return answered: point UAR026 (IBM, P in the quotient with ROUNDED or an edited quotient: refused, `unguaranteed` = 534), rows NUM-538 to 542, IBM-run.toml and option-effects.md corrected. Copy to read: 263b7c2f9, text precheck clean against 8b440b694, not compiled.
- 2026-12-29 14:26 Part of the joined tree for batch 296: a throwaway commit 2b7951927, not green. What ran, what was corrected and what still has to run: Log of tasks/T0990-mf-suppress-when-all.md.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 11:33 to 11:48
- 2026-12-29 11:55 to 12:01

## Result

The remainder is that of the quotient as the item has it: for IBM, and for Micro Focus whatever ARITHMETIC is, in run, compiled and Java. REMAINDER"2" with P is the point UAR025. Uncommitted and untested.

## Notes for others

- With IBM at 534 the two models which HRCDRHCDIR96 names no longer differ for P in this repository. The point stays, as the page itself does not tell the place of the last digit.
- NUM-354 to 356 are of T0942 and still clash with batch 294.

### Web search for UAR025 and UAR026 (manual-researcher, 2026-12-29)

Both points stay. No page found has `P` in the quotient of a DIVIDE with REMAINDER. Searched with WebSearch/WebFetch, no browser, in English, Japanese and Chinese. www.microfocus.com answers 403, so Micro Focus pages were read in `reference/` only.

- **UAR025** (`REMAINDER"2"`): an article of the vendor (12621, https://community.rocketsoftware.com/rocket-net-express-server-express-30/unexpected-results-in-remainder-target-in-divide-statement-without-on-size-12621) has a quotient too small for its item and repeats the page of the directive: signed, "of sufficient size to hold any valid value". Nothing on the last digit.
  - The basis of `places-of-item` is confirmed in both drafts of ISO/IEC 1989: FCD 2001 (PDF page 469) and FCD 2010 (PDF page 498), DIVIDE, 6c: "derived from the quotient by truncation of digits at the least significant end and that has the same number of digits and the same decimal point location as the data item referenced by identifier-3".
  - It is only a basis: "the same number of digits" there does not agree with "of sufficient size" of HRCDRHCDIR96, so Micro Focus does not follow that sentence as a whole.
- **UAR026** (IBM, ROUNDED or edited quotient): DIVIDE in the results for Enterprise COBOL 6.3 and 6.5 has the sentence already cited, "truncated rather than rounded". The APARs on wrong remainders (PI97620 read; PH14291, PI90580, PH51837, PH53320 from the results) are about overlapping items, ARCH and OPT, with no `P` and no word on the places.

## Review 1 (RETURN)

T1104 (second round) and T0669, by reading only; nothing compiled or run. I read the code, tables and manual pages, and the main docs passages in en, zh and ja, not every docs hunk.

**T1104: RETURN (one decision, the rest small).** Java, run and compiled now share one scale. VSC2, OSVS, ENTCOBOL and OS390 at 534 follow HRLHLHPDF80E. UAR025 is tested at both levels in three ways.

1. **IBM 534 with ROUNDED is an inference that changes a result, and no user is told.**
   - p. 338 says only that the quotient is "in an intermediate field … truncated rather than rounded", without its places. GC26-3857-3 p. 170 says the same.
   - The places come only from X3.23-1985 VI-81, linked by p. 785 ("All required modules are supported at the highest level"). That field also has "the same number of digits" and the sign of identifier-3. IBM here takes neither: `IBM-run.toml:12` is `whole-quotient`, so -7 / 2 into `PIC 9` gives R -1, not -13. One sentence is used for the point and set aside for digits and sign.
   - HRCDRHCDIR96 sets the IBM compilers (`"2"`) apart from the ANSI 85 algorithm (`"1"`), which weakens the link further.
   - `docs/evidence/micro-focus.md` calls it an inference. `docs/using/other-results.md:201` (zh and ja :203), NUM-351 (`ok`) and the comment in `limited_division` state it as fact.
   - My advice: a registered point for IBM with ROUNDED and P, refused by default. Failing that, a warning, plus "inferred" in the guide and the row.
2. **IBM without ROUNDED: 534 is supported by p. 338** ("identifier-3, the quotient"), but two places still say the opposite about that page. `IBM-run.toml:9-11` says it "does not tell which quotient"; `option-effects.md:308-311` says the whole one "is open there" (ja :114, zh to check). Correct them, and say why the page settles P but not the sign.
3. **UAR025 and NUM-536 disagree.** The point says HRCDRHCDIR96 does not tell the place of the last digit. NUM-536 cites that same page for `9(3)V9` giving 0.1, which depends on that place. Either cite what settles decimals and say why P differs, or widen the point.
4. **Lifted OSVS refusal** (`os_vs.rs`, `os_vs_single_pair` now "06 020"): right with `REMAINDER"1"`. The check is gone for `REMAINDER"2"` too, where HRLHLHPDF80E's stored quotient is not used; I saw no test of `"2"` with OSVS and a COMP quotient. No row in `design/cases` names this test: add one.
5. Small:
   - The guide's "(p. 338)" names no manual, in all three languages.
   - An edited quotient with P has a row only for MF (NUM-537). Add IBM, whose page speaks of the "unedited quotient", and UAR025.
   - NUM-351 to 356 are other cases in the batch 294 worktrees: renumber at the join.

**T0669: RETURN (small).** The P64/INTLEVEL sizes and the CICS check read correctly.

**Your question on plain EXEC SQL:** refusing is right by the page for Db2. SC27-8845-02 p. 328 gives S9(4), S9(9) and S9(18) as the only integer forms, and p. 326 says a declaration that is not valid may give UNDECLARED HOST VARIABLE. These are better citations than the type table on p. 354. OpenESQL and Pro*COBOL have the same 8-byte limit by their own pages. Only MF programs are affected: the IBM, GC, Fujitsu and Hitachi rules stop at 18 digits, and GC refuses to run COMP-X (tried with main's older binary).

1. **The reason in the message is wrong for some programs** (`crates/cobaltite-ir/src/sql.rs:2935`).
   - The branch is every case without Pro*COBOL and OpenESQL, so `--sql hirdb` with MF is also told its SQL is Db2's. No HiRDB page is cited.
   - For MF without a precompiler, `docs/using/input/openesql.md:446` takes `VARBINARY` as OpenESQL's, not Db2's.
   - Suggested: say that no precompiler looked at has a longer integer, naming Db2, OpenESQL and Pro*COBOL with their pages. Handle HiRDB apart, from its manual. Then correct `design/mf-long-binary-items.md` (Decisions), LBI-006 and the guide in three languages.
2. **The guide does not say that these programs ran before.** `docs/using/input/sql.md:338` gives who, the message and what to do, but not old against new, and `other-results.md` has no line.
3. **`docs/execution/cics.md` claims too much** (en, ja; zh to check): "refused before the run if it is made of literals and constants". `known_integer` leaves out division, powers, decimals and anything beyond i128, so `LENGTH(18446744073709551616 / 1)` is left to the run. Cover division or narrow the sentence, with a case.
4. **LBI rows:** Java has no EXEC CICS (`crates/cobaltite-java/src/lib.rs:469`), so LBI-001 to 003 should be `no` for Java, not `not looked at` or `yes`. Compiled does run EXEC CICS (`cbl_cics`), so LBI-001 and 002 need a compiled test, or `read`; the Parts table gives `count` to run only.
5. **RAD numbers, for the author:** T0691 has RAD-045 to 048. The rows here are already RAD-060 and 061, and I found no clash in the worktrees on this machine.

**Still to run:** T1104: `arithmetic_cases`, `the_guide_on_other_results`, `os_vs_single_pair`. T0669: the interp `sql` and `cics` tests, the rules and semantics `options` tests, and every test with plain EXEC SQL and MF items over 8 bytes.

**Proposed line for cases.md:** "A page used for one property of a value (its point) is used for the others it names (digits, sign) too, or the row says why not."

### 2026-12-29 16:07

On main for batch 296, not compiled: see the last entry of T0990.
