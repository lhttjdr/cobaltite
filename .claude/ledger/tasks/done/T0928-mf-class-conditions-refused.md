---
id: T0928
title: Micro Focus - NUMERIC of binary and packed items, class conditions in WHEN, SET TO FALSE, 88 of BLANK WHEN ZERO; EXIT SECTION and GO TO without a name in Java
short: MF 被拒绝的条件写法
batch: 295
state: merged
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0928-on-java
branch: t0928-on-java
depends: [T0927, T0915]
claims: []
size: M
estimate_h: 5
progress: 100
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

- 2026-12-29 14:02 runtime-engineer: 61de52956 = 6be3fab3b with batch295 82e4e6451 merged, ready to fast-forward. Third Java crash found by the words: DAT-355.

- 2026-12-29 13:46 runtime-engineer: 6be3fab3b on t0928-on-java answers the three points of Review 3. `--- not yet` in 7 tables, 244 cases less 3 which hold; it found two crashes of Java (MDR-217, 465) and 15 rows whose Java holds.
- 13:11: committed as dfcfa0ae2 in ../koopa-rs-t0928-on-java (branch t0928-on-java; parents 6a0678cee and main ee25a9b97), with T0960, T0941, T0942, T1076 and T0928. Named tests green on i-001a82d76178da5dc; logs ~/.cobaltite/scratch-moved/java294/joined1.log to joined4.log. Not run: golden full (Cobol.kg changed), three_ways (its three lists merged with main by lines).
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

## Review 3 (PASS)

T0928 (dfcfa0ae2): PASS. The point of Review 2 is answered, and the join lost no test. Your question about `no` finds a real gap in the harness: no reason is demanded (point 1).

I ran only trials with the older built binary and this commit's grammar (`--grammars`). By the task log the named tests are green; golden full (Cobol.kg changed) and three_ways have not run, and the three_ways lists were merged by lines. The batch run must include both.

**Point of Review 2: answered**
- Cobol.kg:9616 now has `%only(MF>=VC-2.3-U1) (DBCS | KANJI)`.
- In my trial, GC and RM take the item again in every form: `KANJI`, `NOT KANJI`, `NOT KANJI OF G`, `NOT KANJI(1:1)`, and the same with DBCS.
- CTL-276 to 279 and the parser test cover the name alone and after NOT, in GC and RM.

**Join with main: nothing lost**
- **`fn` names:** three are gone against the parents, none by the join.
  - `perform_type_is_refused_hrcdrhcdir53` became `perform_type_hrcdrhcdir53`, as Java now executes those types.
  - The helper `given_places` was already removed in 6a0678cee.
  - The helper `ends_section` went with the new Java code for EXIT SECTION.
- **Case rows:** no id is missing against either parent, and none is there twice. control_cases has 209 programs, 185 in main. Of the old ones only marks changed, all to `yes`, and CTL-044 asks for a more exact message.
- **Lines of main:** none is missing. Lines of the Java side that are gone were adapted to batch 294 (URR060 before UFI056, the USE procedure of SORT, SYSTEM of GnuCOBOL). Each still has a check in its place.

**Points, none holds it up**
1. **`no` in an `ok` or `refused` row: no reason is demanded.** apps/cobaltite-cli/tests/control_cases.rs:187 (`rows_and_programs`) and the arm `Some(Did::Refused(o)) => ("no", o)` in `control_cases`.
   - A wrong result cannot hide: a way that runs gets `yes` or `wrong`, and `wrong` is allowed only in a `defect` row.
   - Hidden are a crash of `compile` or `java`, and a refusal for another reason. Both count as `no`, and the row stays `ok`. Before this commit such a row had to be `defect`.
   - Today it concerns three rows, all Java with RM: CTL-269, 278 and 279. For an RM program of this kind the older binary gives "not supported in Java: signs in digits other than those of SIGN"ASCII"".
   - Correction: demand the words of the refusal for each `no` (a line `--- not yet <words>`) and compare them. The head of the file still calls every `no` a known defect; correct that too.
   - Marks: C 4, M 0, R 4, G 4, U 6 = 32. Ground: three rows today, and each new `no` adds one that nobody checks. It is small, so cheapest while the file is open.
2. **The guide leaves out IBM.** docs/using/control-flow.md:44 (and zh, ja) names only MF for `WHEN KANJI` and `WHEN DBCS` with an item of that name. In my trial the item was compared with main's grammar under IBM too, and is now refused ("not supported: KANJI"). Both words are in words/IBM.txt, so the refusal is right; only the row is incomplete.
   - Marks: C 2, M 0, R 2, G 0, U 2 = 12.
3. **A comment is half wrong.** Cobol.kg, above `abbreviatedClassCondition`, says the marks let an item "of another dialect or release" have the name. In my trial MF:VC-2.3 and MF:LEVEL-16 still refuse KANJI and DBCS as a class. That does no harm, as KANJI is reserved there from level 8; I did not look up DBCS.
   - Marks: C 0, M 0, R 0, G 0, U 2 = 2.

**found.md:** if point 1 is not corrected in this batch:
`| <class> | 2026-12-29 | control_cases.rs:187 | a way with "no" in an ok row: the reason of the refusal is not compared, so a crash of compile or java passes | design/README.md, columns run, compiled, java | T0928 review 3 |`

## Review 4 (PASS)

By reading, plus trials with the old `target/debug` binary (Dec 29 00:53). I compiled and ran nothing of 61de52956 itself. No line holds up part 1.

**1. 6be3fab3b and 61de52956: PASS.**
- **calls-080, 178 to 181: they really stop, not only the row.** `java/src/calls.rs:1308` writes a `throw` with the words of `cobaltite_ir::passed` (47fb7e196, already in the base). The `yes` way compares status not 0, output and `--- told` (`call_cases.rs`, `fits`). The old binary still refused them as "not supported in Java", so the former `no` was stale.
- **MDR-217, MDR-465: true reason.** A literal subscript outside its table gets there only as 0 with RDW (`types.rs:1280`, `check_record_word`).
- **DAT-355: refused, and the crash is reproduced on the old binary** (DISPLAY, MOVE, INSPECT, STRING, ACCEPT, CALL, ADD). All reach the new refusal in `places.rs:76`.
- Note, one word false, `places.rs:77`: `01 A PIC X(2). 66 R RENAMES A.` crashed at the same place and is now told "an item of level 77". HRLHLHPDF40L allows level 01 too. Write "level 01 or 77" and add a case. C2 M1 R1 G0 U1. Next commit is enough.
- Note, no case: `T(Z)` with Z = 0 and RDW. `mf-directives.md:75` says Java stops; mdr-450 stops earlier, at `C(1, I)` with I = 3. Its words "has to be from 1 to 2" are not true with RDW (HRCDRHCDIR95). C3 M2 R1 G1 U2.

**2. T1125, 567e48f39: RETURN, small.** One list is the right cure for a forgotten check, but these are missing:
- `checks-of-operations.md:41-51`: no `Check` for the end of the storage (`beyond_parameter`, `beyond_address`; calls-061), nor for the composite subscript (`Within`: BOUND, NOBOUND, RDW). `Subscript(place, n)` "is in its table" is wrong for Micro Focus there (HRCDRHCDIR1H), and T1116 is to join. C6 M6 R5 G5 U5.
- Section 5 step 1 against CHK-007 to 009: `before` checks `Defined` for all places, so an undefined subscript of an UNSTRING target which is not reached stops the run, while a missing argument there does not. Say which is meant, with the page, and add a row. C4 M3 R2 G3 U4.
- `?` cells: section 9 does not name them and no CHK row has them. Unknown for `READ INTO`, `Switch`, `Call`/`Invoke`, `Leave`/`Stop` decides whether Java gives a wrong result without a word. Look at these before slice 2. `Allocate` and `Markup` can wait. C6 M4 R4 G3 U5.
- Section 4 has no line for CICS, DL/I, `XmlEvent`, SORT USING/GIVING, `Perform`, `Close`, though the match without `_` needs them all. C3 M4 R3 G4 U4.
- **Slices** (only in the task file): 1 to 4 are useful alone, 5 closes little. 6, the proof, comes last, so 1 to 5 rest on an unproved list: compare run's recorder and llvm's notes with the list in each slice, for its check. C3 M6 R3 G5 U5.
- Section 6: a program whose list does not match, or with a check left over in Java, is refused. Count over three_ways which programs run today and would stop, and name them in docs/using. For compiled programs a mismatch is our defect: say "internal error", not "not supported". C5 M3 R4 G3 U4.
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
