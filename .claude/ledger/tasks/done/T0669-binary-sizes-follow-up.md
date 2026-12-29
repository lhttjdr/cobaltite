---
id: T0669
title: Binary sizes - rule file sizes kept under P64, large CICS literals, SQL host variables over 8 bytes
short: 二进制大小
batch: 296
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
worktree: /home/demo/Workspaces/koopa-rs-t0669-binary-sizes
branch: t0669-binary-sizes
progress: 100
depends: [T0660]
---

## Brief

From "Review 2" of tasks/T0660-*.md (the details are there):

1. crates/cobaltite-rules/src/options.rs, about 4904: P64 overwrites sizes that a user's rule file sets, although lib.rs:710 says they are kept (MF:SX5.1: S9(5) COMP goes silently from 4 bytes to 3). Change only sizes equal to the built-in ones; look at IBMCOMP, which overwrites the same way.
2. lint.md, PRT003: "changes no number" is not always true ($SET INTLEVEL"2" after P64). Correct it in en/zh/ja.
3. A CICS literal over 8 bytes, such as LENGTH(18446744073709551616), is refused before the run.
4. crates/cobaltite-ir/src/sql.rs, about 2673: SQL that is neither Oracle nor OpenESQL takes a binary host variable over 8 bytes silently. Refuse it or show that it is right.

Each with a test where it happens.

## Log

- 2026-12-26 12:09 pm: created from the review of T0660.
- 2026-12-29 11:48 am to 12:05 pm (without 11:55 to 12:01 for T1104): code, tests, docs and cases written, nothing compiled; blocked: waits for a pool machine.
- 2026-12-29 12:26 Return answered: the message names Db2, OpenESQL and Pro*COBOL, HiRDB has its own (LBI-009; its manual could not be read, evidence sql.md#hirdb-binary-host-variables); old and new in the guide; exact division in a CICS literal; Java `no` for LBI-001 to 003, programs cics-long-length-mf and cics-long-length-beyond-mf. Copy to read: 912dfe59f, text precheck clean against 569d9b11d, not compiled. At the join: a line in docs/using/other-results.md, which this base does not have.
- 2026-12-29 14:26 Part of the joined tree for batch 296: a throwaway commit 2b7951927, not green. What ran, what was corrected and what still has to run: Log of tasks/T0990-mf-suppress-when-all.md.

## Result

Uncommitted in the worktree, base 569d9b11d; copy 4a73f59fb (`precheck.py text`: no finding; rustfmt: no syntax error).

1. P64, NOP64 and INTLEVEL keep the sizes of a rule file which are not the built-in ones (RAD-060). IBMCOMP and NOIBMCOMP go on to replace them: they tell the bytes, and an option counts before the files (docs/using/rule-files.md).
2. PRT003: lint.md and option-effects.md say that a low INTLEVEL after P64 lowers the digits (RAD-061).
3. A CICS number of literals beyond 8 bytes is refused before the run (LBI-003); an item ends the program at the command (LBI-002).
4. Plain EXEC SQL is taken as Db2's and refuses a binary host variable of more than 8 bytes (SC27-8845-02, p. 354 to 356; LBI-006 to 008).

New page design/mf-long-binary-items.md with its table.

Commands for the machine:

- `cargo check --locked --workspace --tests`
- `cargo test --locked --no-fail-fast -p cobaltite-rules`
- `cargo test --locked --no-fail-fast -p cobaltite-semantics --test options`
- `cargo test --locked --no-fail-fast -p cobaltite-interp -p cobaltite-description -p cobaltite-lint`
- `cargo test --locked --no-fail-fast -p cobaltite-java` and `-p cobaltite-cli --test compile`
- `tools/dev/precheck.sh 569d9b11d`

To look at in that run: tests which use `EXEC SQL` without Pro*COBOL and OpenESQL with items of more than 8 bytes, now refused.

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

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).
