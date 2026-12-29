---
id: T0928
title: Micro Focus - NUMERIC of binary and packed items, class conditions in WHEN, SET TO FALSE, 88 of BLANK WHEN ZERO; EXIT SECTION and GO TO without a name in Java
short: MF 被拒绝的条件写法
state: blocked
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0928-on-java
branch: t0928-on-java
depends: [T0927, T0915]
claims: []
size: M
estimate_h: 5
progress: 80
---

## Brief
Defects of the audit T0899, by number in its task file ("## Defects", with pages and programs); rows in design/cases/control-flow.tsv. Defects 7, 8, 9, 10 and 12; the 7 rows which only Java refuses. Defect 6 is in T0915.
Every corrected row changes from `defect` to `ok` in run, compiled programs and Java, with neighbour rows. Micro Focus only, unless another dialect's manual says the same.

## Cases
control-flow.tsv: all former `defect` rows corrected (none left); new rows CTL-187 to CTL-201. mf-perform-type.tsv: Java marks, MPT-024 changed, MPT-025 new.

## Time
- 2026-12-29 12:27 → 12:36 runtime-engineer (Review 2, join; within the time of T0942)
- 2026-12-29 12:03 → 12:14 runtime-engineer (corrections after Review 1)
- 2026-12-29 11:33 → 11:45 runtime-engineer
- 2026-12-29 11:22 → 11:27 runtime-engineer

## Log
- 12:36: Review 2 answered, on top of java-values-294 in ../koopa-rs-t0928-on-java. DBCS and KANJI in the `%at` list are `%only(MF>=VC-2.3-U1)`; rows CTL-276 to 279 (GC and RM, NOT KANJI and NOT DBCS; GC measured with cobc 3.2), parser and interpreter tests, a guide line (en, zh, ja) for MF items with these names (reserved, HRLHLHARES01U005). `is_alphabetic` was there twice after the join, renamed here. Compiles without warnings; no test of it has run. Open and commands: T0942, "Log".
- 12:14: Review 1 answered, still NOTHING compiled or run; patch ~/.cobaltite/patches/batch295/t0928.patch renewed (on a7707779f). precheck.py text: nothing found.
  - 1: parameterized sections are in `perform_type_hrcdrhcdir53`. 2: a function after EVALUATE says "not supported" (CTL-265). 3: DBCS, KANJI, JAPANESE in the `%at` list with the limits of `classType` (CTL-266, parser test `class_condition_after_when_…`); they and a class condition of a function are in the list of refusals of the compatibility README.
  - Found on the way: the marks of the grammar do not filter, so the patch before would have run `WHEN NUMERIC` for IBM and GC. Now refused outside Micro Focus (CTL-267); an IBM item named JAPANESE stays the item (CTL-268). GC: T1111.
  - SET TO FALSE: RM/COBOL 12 Language Reference pp. 406, 408, CTL-269. ISO1985 has only TO TRUE; the phrase is new in 2002 (FCD 2001, item 142): it runs there, `strict` reports it.
  - UDT068: Java test at `unguaranteed`; web searched with a browser, only Yahoo! JAPAN answered usefully, nothing settles it. The `.replace` chain asserts each pattern.
  - Rows CTL-187 to 201 are CTL-250 to 264, new ones 265 to 269; MPT-025 is MPT-026, as T0929 has 025.
- 11:45: code, tests and docs written; NOTHING compiled or run (no machine), so not committed. Patch ~/.cobaltite/patches/batch295/t0928.patch on a7707779f.
- UDT068 (NUMERIC of a binary item beyond its PICTURE) registered; the browser search of the web is not done, evidence `mf-numeric-class-of-binary` says so.

## Result
Commands for the machine (M), through tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-t0928-mf-conditions '<command>':
1. `cargo check --locked --workspace --tests` (0 warnings)
2. `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified` and copy back Unspecified.java (three rows of UDT068 were written by hand)
3. `cargo test --locked --no-fail-fast -p cobaltite-cli --test control_cases --test unspecified`
4. `cargo test --locked --no-fail-fast -p cobaltite-parser -p cobaltite-java -p cobaltite-interp -p cobaltite-semantics -p cobaltite-ir -p cobaltite-rules`
5. `COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden` (grammar changed)
6. `cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways` in full: decides not_yet.tsv (EXIT SECTION and GO TO taken out, PERFORM-TYPE narrowed) and whether differences.tsv needs a line for "left within another"
7. cobc 3.2: scratch t0928/{a,b,c}.cob (`WHEN NUMERIC`, `SET … TO FALSE`, `COMP NUMERIC`)
8. commit, then `tools/dev/precheck.sh a7707779f`
At the merge: the Java marks `no` of the MPT programs of T0929 in directive_cases.txt become wrong; T0941/T0942 change procedures.rs and statements.rs too.

## Added by the PM

"Review 1" of T0899, points 7, 8, 13, 14: rows which only Java refuses are defects; COBCH0379 and COBCH0658; programs which run today and would stop with defect 12 are named in the guide.

### Web search for UDT068 (manual-researcher, 2026-12-29)

The point stays, with `numeric` for `unguaranteed`. Searched with WebSearch/WebFetch, no browser, in English, Japanese and Chinese. www.microfocus.com answers 403, so Micro Focus pages were read in `reference/` only.

- The queries (NUMERIC, class condition, COMP, COMP-5, COMP-X, beyond the PICTURE) gave the pages on truncation (HRLHLHCLANU939, 940), on TRUNC, and pages of IBM and TIBCO on COMP-5. None speaks of the class condition of a binary item. No post of the vendor on it in community.rocketsoftware.com.
- Truncation (HRLHLHCLANU939, Enterprise Developer 2.1) says that such a value can be there: "The storage allocated for an item can have space for larger numbers than specified by the PICTURE clause". It does not say whether it is NUMERIC.
- `language-reference-44` of COBOL for UNIX (HP MPE/iX 5.0) has the same list of usages, without a sentence for binary numbers.

## Review 1 (RETURN)

**T0928: RETURN, short (points 1 to 3). I found no wrong result.** Read on t0928.patch; the author says it was never compiled or run. I saw no compile error in the parts I read (see the end).

**The two new refusals are right by the page (HRLHLHPDF60H, ED 2.1 en)**
- NUMERIC of an alphabetic item: "cannot be used". COBCH0658 has the same subject; its severity is not published.
  - Only elementary `PIC A` items are refused. Groups, RENAMES, alphanumeric-edited items and parts such as `N(1:2)` still run. For groups with signs the page has two sentences, one against and one for; they still run, as today.
- Class-name of a numeric item: "must not be used". Groups, edited items and parts of a numeric item are not refused by it.
- National items were refused for Micro Focus before, and still are.
- The guide tells both changes (en, zh, ja) with old result, new result and remedy.

**IBM and GC keep what they have.** Both refusals and the new WHEN form are for Micro Focus only (`Surroundings::MicroFocus`, `%only(MF)`). Main's older binary runs `PIC A NUMERIC` (F) and a class-name of `PIC 99` (T) for IBM and GC; cobc 3.2 gives the same with default, mf and ibm.

**To correct**
1. **A refusal without a test.** `crates/cobaltite-java/src/lib.rs` refuses PERFORM-TYPE other than "MF" with DECLARATIVES, ENTRY and parameterized sections. `perform_type_hrcdrhcdir53` tests only the first two, but MPT-024 claims all three. Add the third.
2. **A false message.** `EVALUATE FUNCTION TRIM(X) WHEN NUMERIC`: by reading, it gets "the subject of this WHEN is no identifier, and cannot have a class condition (HRLHLHPDF60H)". That page allows a function-identifier if the function is alphanumeric or national. Say "not supported" there, as `IF FUNCTION TRIM(X) NUMERIC` does today, and add a row.
3. **Valid forms still refused and not told.** `WHEN DBCS`, `WHEN KANJI` and `WHEN JAPANESE` without IS: the `%at` list of `abbreviatedClassCondition` (Cobol.kg) has only NUMERIC and the ALPHABETIC words, so these are taken for names. With IS they parse. Add them with the version limits of `classType`, or list them beside `WHEN NUMERIC OR = SPACES` in the README of compatibility.

**Notes (do not hold it up)**
- SET TO FALSE is opened for every dialect but GC, while the comment names only MF and IBM. RM runs too and will now execute it. Its Language References (7.5 to 12) have "TO FALSE"; I only counted the hits. Cite one and add an RM row. For ISO1985 say whether the phrase is valid.
- cobc 3.2 (default, mf, ibm) measured for GC: `SET YES TO FALSE` gives N, `WHEN NUMERIC` gives T, `COMP-5 NUMERIC` gives T, also with 20000 in `PIC S9(4)`. Cobaltite refuses SET TO FALSE and NUMERIC of a binary item for GC, before and after the patch, and the new WHEN rule is for MF only: a follow-up task. This is no evidence for UDT068.
- UDT068 is rightly a point: the page names COMP, COMP-X and COMP-5 and has no sentence on values beyond the PICTURE. Its record says that the web was not searched with a browser; the rule asks for that before a point is final.
- UDT068 at `unguaranteed` is tested in the interpreter only. Add one Java run at that level, as its three rows in Unspecified.java were written by hand.
- The Java text for PERFORM-TYPE is made by `.replace` on the template in `procedures.rs`. The patterns match today, but one that stops matching is passed over silently. An assertion would catch it.

**Not checked**
- Not run: the workspace check; control_cases, java, interp, semantics and rules tests; three_ways in full (it decides not_yet.tsv); golden full (Cobol.kg changed); precheck.
- Not read: the text of the zh and ja pages (only that they have as many added lines as the English ones), and the last part of the diff of java/tests/micro_focus.rs.
- The author's own note on T0929, T0941 and T0942 stands: they touch the same Java files and the marks of the MPT programs.

**Proposed line for cases.md:** "A refusal with a list of causes (DECLARATIVES, ENTRY, sections): one test for each cause in the list, not for the message."

## Review 2 (RETURN)

**T0928: RETURN, one small point.** The three points of Review 1 are answered. CTL-267 stops nothing that ran, but the same grammar rule stops one valid form in GC and RM.

This tree has not been compiled or run. I read the corrections and ran the old `cobaltite` binary with the grammar of a7707779f and with the patched one (`--grammars`), plus cobc 3.2.

**To correct: `WHEN NOT DBCS` and `WHEN NOT KANJI` with an item of that name now stop in GC and RM**
- **Place:** /home/demo/Workspaces/koopa-rs-t0928-mf-conditions/crates/cobaltite-grammars/kg/Cobol.kg:9610, `%except(MF<VC-2.3-U1) (DBCS | KANJI)` in the `%at` list. That mark excludes only old Micro Focus, so the words also count as classes in GC and RM. `'JAPANESE'` on the next line has `%only(MF>=10)` and is not affected.
- **Program:** `01 X PIC X(2) VALUE "13".`, `01 KANJI PIC X(2) VALUE "12".`, `EVALUATE X WHEN NOT KANJI DISPLAY "T" WHEN OTHER DISPLAY "F" END-EVALUATE`.
- **Result:** with the old grammar GC shows `T`. With the new one it says "not supported: NOT KANJI". RM changes the same way for `NOT KANJI` and `NOT DBCS`. In GC, `NOT KANJI OF G` and `NOT KANJI(1:1)` give "Incomplete parse".
- **It is valid:** cobc 3.2 compiles and runs `NOT KANJI` and `NOT DBCS` with its default and with `-std=rm`. Neither word is reserved in GC.
- **Correction:** limit DBCS and KANJI to Micro Focus from 2.3 Update 1, as JAPANESE is limited. Add rows for GC and RM with `NOT KANJI` and `NOT DBCS`. CTL-268 tests only IBM, JAPANESE, and no NOT.

**Your question: does any form that ran for IBM, GC or RM now stop?**
- **Class words without an operand: no.** `WHEN NUMERIC`, `NOT NUMERIC`, `IS NUMERIC`, `ALPHABETIC`, `IS CC` and `IS NOT CC` (CC is a CLASS name) were already refused in all three, as "is not defined" or "Incomplete parse". Only the message changes.
- **Same result as before:** `TRUE WHEN X NUMERIC`, the same with `AND` and with `ALSO`, `X IS CC`, `N WHEN POSITIVE`, and an item named JAPANESE in each form tried.
- **IBM:** items named DBCS or KANJI after WHEN ran and now stop. Both words are in our IBM reserved list (words/IBM.txt), so those programs were not valid.
- **GC, not certain:** an item named BOOLEAN after WHEN also stops, but cobc reserves that word, so this is no loss.
- **Corpus:** 900 COBOL files give the same `batch` results with both grammars for MF, IBM, GC and RM.

**Points of Review 1**
1. **Parameterized sections:** `perform_type_hrcdrhcdir53` now tests DECLARATIVES, ENTRY and parameterized sections, each with its own message.
2. **Function as subject:** it now says "not supported: a class condition for the function which is the subject of this WHEN" (CTL-265). The guide has the message and the remedy in en, zh and ja.
3. **DBCS, KANJI, JAPANESE after WHEN:** they are read as classes and refused as after IF. CTL-266 has DBCS; the interpreter test has all three. The compatibility README lists them.

The notes are answered too: RM has its page and a row for SET TO FALSE (CTL-269), ISO1985 is explained in the design, UDT068 has a Java test at `unguaranteed` and a browser search, and the `.replace` chain asserts each pattern.

**Notes, not holding up**
- Micro Focus: an item named DBCS, KANJI or JAPANESE after WHEN ran before and is now refused as a class. JAPANESE is in the reserved word list (HRLHLHARES01U005, column MF1). I did not check DBCS and KANJI there. The guide does not mention this change.
- I read the Java part only for the points above, not again in full.

**Proposed line for cases.md:** "A new keyword in a grammar place: an item with that name there, alone, after NOT, qualified and with a reference modifier, in each dialect which does not reserve the word."
