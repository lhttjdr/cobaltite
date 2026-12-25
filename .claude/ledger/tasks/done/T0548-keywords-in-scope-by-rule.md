---
id: T0548
title: "Core: keywords in scope keyed by rule, with the grammar fixes it needs"
owner: grammar-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 82
started: 2026-12-25 19:12
updated: 2026-12-25 21:33
commits: [6a101d22a, 4bc504dce, 99183bd31, 8d23c3b5c]
finished: 2026-12-25 21:29
progress: 100
state: merged
worktree: ../koopa-rs-t0548-keywords-by-rule
branch: t0548-keywords-by-rule
depends: T0530 T0505 T0536
claims: crates/cobaltite-core/src/grammar.rs (keywords in scope), crates/cobaltite-grammars/kg/Cobol.kg (ACU DISPLAY format 4, SCREEN phrases, CLASS-CONTROL marking)
---

## Brief

Item (1) of T0530. Key the keywords in scope by rule, not by name. The two-hunk patch for grammar.rs is in the Result of tasks/T0530-core-keywords-in-scope.md.

Applying it breaks four things, each of which must be fixed at its source:
- 20 ACUCOBOL diagram sentences: DISPLAY SCREEN 80/SIZE and WINDOW SCREEN LINE/COLUMN. They need ACU DISPLAY format 4 (ACUCOBOL-GT 8.1.3 manual p. 6-152) and the SCREEN phrases.
- dialects test words_which_are_names_elsewhere: CLASS-CONTROL needs dialect marking.
- issues test accept_and_display #29.
- golden SM103A without preprocessing: the error place moves from 484:20 to 48:62, because COPY is no longer taken as a computer name. Find out which place is right per Koopa's rule (an error points at the word that is not the keyword). Report the finding to the PM before changing the expectation.

Done means:
- -p cobaltite-core, grammars, kg, parser, semantics and interp tests pass.
- COBALTITE_GOLDEN=full golden passes, plus NIST samples.
- 0 warnings.
- Docs in en/zh/ja if behaviour changes; overview regenerated if a diagram spec changes.
- T0485's workarounds removed if they are no longer needed.

Estimate: raw 4 h × factor about 0.37 ≈ 1.5 h.

## Time
- 2026-12-25 19:12 → 19:38 grammar-engineer (26 min)
- 2026-12-25 19:39 → 19:40 grammar-engineer (2 min)
- 2026-12-25 19:49 → 20:04 grammar-engineer (15 min)
- 2026-12-25 20:11 → 20:25 grammar-engineer (14 min)
- 2026-12-25 21:15 → 21:29 grammar-engineer (14 min)
- 2026-12-25 19:41 → 19:48 reviewer (7 min)
- 2026-12-25 20:05 → 20:11 reviewer (6 min)
- 2026-12-25 20:25 → 20:29 reviewer (4 min)
- 2026-12-25 21:29 → 21:33 reviewer (4 min)

## Log

- 2026-12-25 17:30 pm: created from T0530's report (item 1 held back for Cobol.kg, owned by T0505/T0536).
- 2026-12-25 19:13 grammar-engineer: started; read brief and T0530 Result.
- 2026-12-25 19:26 grammar-engineer: applied core patch (seen keyed by P), moved reach_furthest doc; ACU format 4 rule displayScreenSize (p. 6-152); CLASS-CONTROL %only(MF ICONMF) in objectSection body; 12 SCREEN LINE/COLUMN sentences of acu6-164a/183a found accepted only by misparse (SCREEN as a data item; formats 11/12 are already known gaps) -> known lines; issues #29 sample dropped (rule 20 p. 6-187); new core test tests/scope.rs. SM103A: 48:62 judged right (COPY reserved, not a computer name). progress 40 by brief items (4 of 6 started).
- 2026-12-25 19:30 grammar-engineer: EC2 run1 (all uncommitted changes): check --workspace --tests 0 warnings; -p core/grammars/kg/parser/semantics/interp all ok except interp objects micro_focus_filename/micro_focus_text_pages (test template used FD, a reserved word, as a data name; now a keyword in program scope through dataDivision body -> renamed FM, 94/94 after) and diagrams overview (regenerated: acucobol.md known 64->70, 60->66, en/zh/ja); golden full: cobol85 1 diff SM103A only (484:20 -> 48:62, land 2291 -> 22), cobol85_pp and koopa ok; NIST samples 5/5.
- 2026-12-25 19:38 grammar-engineer: stopped before changing the SM103A expectation, as the brief asks; nothing committed (all green otherwise, see Result). progress 85 by brief items (all done but SM103A expectation and commit).
- 2026-12-25 19:40 grammar-engineer: PM approved SM103A 48:62, known lines, #29 drop, FM rename, paths. corrected.tsv row + golden.rs corrections line; golden full 3/3 ok; check cli 0 warnings; commit 6a101d22a. progress 100.
- 2026-12-25 19:48 reviewer: verdict MUST-FIX. Probe on EC2 (temporary test, removed; branch vs branch with the grammar.rs hunks reverted): words of Cobol.kg which a dialect does not reserve, used as data names (contexts of words_which_are_names_elsewhere). New failures with 6a101d22a only: MF (default, 2.3U2, SX4.0SP2, 5.0, 9.0) and FUJITSU (default, 10.2): CONSTRAINTS, CLASS-ATTRIBUTES, ASSEMBLY-ATTRIBUTES; TANDEM: LOCAL-STORAGE, REPOSITORY. IBM, ILE, GC, RM unchanged. Cause: configurationSection$body (Cobol.kg:1134-1144, constraints/classAttributes/assemblyAttributesParagraph %only(MF FUJITSU); repositoryParagraph not excluded for TANDEM) and localStorageSection now add their first words to programDefinition's scope. Example MF: 01 CONSTRAINTS PIC X. ... DISPLAY 'X' CONSTRAINTS 'Y'. -> valid=false; DISPLAY CONSTRAINTS. -> statement skipped. None of the words is in words/MF-*.txt or FUJITSU.txt. words_which_are_names_elsewhere checks IBM only, so it missed this. Rest OK: FD rename (FD reserved everywhere, not in any free list), known lines (same reason as siblings, honest), #29 drop (rule 20 p. 6-187, as the acu6-183a note), displayScreenSize matches acu6-152a spec, scope.rs fails without the fix, SM103A 48:62 right, overview consistent.
- 2026-12-25 19:57 grammar-engineer: review fix: CONSTRAINTS/CLASS-ATTRIBUTES/ASSEMBLY-ATTRIBUTES headers compared by text (no reserved words of MF/Fujitsu); repositoryParagraph and LOCAL-STORAGE header %except TANDEM (NonStop 862332-003 p. 833: 2002 words only, no such syntax); all-dialect probe also found MF:5 CLASS-CONTROL/OBJECT-STORAGE new -> %only(MF>=11) (reserved from level 11, words/mf). words_which_are_names_elsewhere now covers IBM ILE MF MF:2.3U2 MF:SX4.0SP2 MF:5 MF:9.0 GC RM FUJITSU TANDEM against tests/names_elsewhere.tsv (pre-existing words; computed on EC2 for main 9aeef6825 and for the branch: identical, none new, none gone).
- 2026-12-25 20:04 grammar-engineer: EC2 run2: check --workspace --tests 0 warnings; -p core/grammars/kg/parser/semantics/interp 101 binaries ok, 0 FAILED; golden full 3/3; NIST samples 5/5. Commit 4bc504dce (3 files, no LF/CRLF-only). Open (pre-existing, not from T0548): tests/names_elsewhere.tsv lists words of 10 dialect levels still taken as keywords though not reserved (e.g. MF: COLOR, BLINK, BOLD...), a follow-up task.
- 2026-12-25 20:20 grammar-engineer: re-review fix: MF>=11 dropped; CLASS-CONTROL and OBJECT-STORAGE headers compared by text (NE3.0/3.1/4.0 tables reserve them only with MF-OO, which the grammar cannot see), so names as on main; the test now tries every MF version (47 levels/products) + IBM ILE GC RM FUJITSU TANDEM; that found MF:1/MF:2 SCREEN new -> screenSection %except(MF<3) (SCREEN reserved from level 3 in all words/mf tables). Baseline computed on EC2 for main 9aeef6825 core+kg and for the branch: identical.
- 2026-12-25 20:25 grammar-engineer: EC2 run3: check 0 warnings; -p core/grammars/kg/parser/semantics/interp 0 FAILED (104 ok results incl. golden/nist); golden full 3/3; NIST samples 5/5. Commit 99183bd31 (3 files).
- 2026-12-25 21:29 grammar-engineer: batch 271 fix: the failing programs used SD, REPORT (PROGRAM-ID, section, data item) as names; MF and IBM reserve them (MF from level 1, HRLHLHARES01U005), and program-, section- and data-names are user-defined words, so the grammar is right to refuse them; main took them only through keying by name. Not made names in the grammar (that would accept invalid code); test programs renamed (DECL, sx, PRINTOUT, SDS), new test reserved_words_are_no_names_hrlhlhares01u005. EC2 run4: check 0 warnings; -p core/grammars/kg/parser/semantics/interp/java 0 FAILED; cli mq_mode 6/6; cli compile 18/18; golden full 3/3; NIST samples 5/5. Commit 8d23c3b5c (4 files).
- 2026-12-25 20:11 reviewer: re-review 4bc504dce MUST-FIX. Confirmed: words_which_are_names_elsewhere passes on the tip; names_elsewhere.tsv equals the failures of main 9aeef6825 exactly for all 11 dialects tried (probe with main's Cobol.kg + grammar.rs), so it hides no new regression; quoted headers only change keywords in scope (all three uses are followed by a period, %only(MF FUJITSU) unchanged); TANDEM exclusions OK. Must-fix: %only(MF>=11) on classControlParagraph (Cobol.kg:2213) and objectStorageSection (Cobol.kg:2458) does not match the tables of NE3.0, NE3.1 (= SX2.0, SX2.2), NE4.0, which reserve CLASS-CONTROL and OBJECT-STORAGE only with MF-OO (OO mark in words/mf/NE3.0, NE3.1, NE4.0.txt), not at level 11. Probe tip vs main: MF:NE3.0, MF:NE3.1, MF:SX2.2, MF:NE4.0, MF:11 newly fail both words as data names (OC4.1, SX4.0SP1, 12, 2.3 fine). The test's dialect list has none of these products, so it misses them; add at least MF:SX2.2 and MF:NE4.0.
- 2026-12-25 20:29 reviewer: re-review 99183bd31 PASS. words_which_are_names_elsewhere 1/1 on tip (48 dialects); names_elsewhere.tsv (47 rows) equals the failures of main 9aeef6825 for all 48 (probe with main's Cobol.kg + grammar.rs, 0 differing), so no regression hidden. Text headers: dialect marks unchanged (classControlParagraph %except(ICONMF), objectSection body %only(MF ICONMF), objectStorageSection %only(MF FLAG.. ICONMF)), so strict mode still reports them elsewhere; quoting only drops them from keywords in scope; each is followed by . or SECTION. SCREEN MF<3: SCREEN is level 3 in all 18 words/mf tables. Doubt, not blocking: words/MF-MS.txt has SCREEN 2 (DIALECT MS at level 2 would reserve SCREEN but SCREEN SECTION is now cut there); ancient corner.
- 2026-12-25 21:33 reviewer: re-review 8d23c3b5c PASS. (1) SD, FD, REPORT are in every words list (IBM, ILE, GC, RM, FUJITSU, TANDEM, ISO*, MF-* dialect lists, all 18 words/mf tables at level 1); only gnucobol/acu.txt (cobc -std=acu, not a dialect here) lacks REPORT and MF-WINDOW1.txt is an add-on list. The renamed tests run MF (mq_mode --dialect MF, java micro_focus Dialect::MicroFocus) or the default dialect (files_and_calls, REPORT reserved in IBM.txt); none runs ACU. (2) A data-name definition of any reserved word parses non-strict, MOVE too (probe: 01 SD/FD/REPORT/MOVE PIC X. valid, strict gives 'X is a reserved word of Micro Focus ... 12.0 (MFLEVEL 24)'); the data description entry takes any word by design and strict mode is the reserved-word check, so this is no T0548 inconsistency; program-name and section-name refuse through keywords in scope, which the new test pins. (3) Only renames, expected Java follows (case PRINTOUT / Printout); no expectation loosened, no golden change.

## Result

Re-review fix 99183bd31: CLASS-CONTROL and OBJECT-STORAGE by text (NE3.0/3.1/4.0 reserve them only with MF-OO), SCREEN SECTION not before MF level 3; names check over every MF version. Review fix 4bc504dce: CONSTRAINTS/CLASS-ATTRIBUTES/ASSEMBLY-ATTRIBUTES by text (MF, Fujitsu), REPOSITORY and LOCAL-STORAGE not TANDEM, CLASS-CONTROL/OBJECT-STORAGE MF>=11; words_which_are_names_elsewhere over 11 dialect levels with baseline tests/names_elsewhere.tsv (= main). Open: that baseline, pre-existing, for a follow-up.

Committed 6a101d22a on t0548-keywords-by-rule (PM approved SM103A 48:62 and the rest). golden.rs corrections line added; golden full rerun 3/3.

Changes (uncommitted, worktree koopa-rs-t0548-keywords-by-rule):
- crates/cobaltite-core/src/grammar.rs: add_all_keywords_in_scope / add_all_leading_keywords key `seen` by rule (P), not by short name. Test crates/cobaltite-core/tests/scope.rs (two nested `body` rules each add their first keyword).
- parse.rs: doc line "What the rules in a unit reached, seen from outside." back on reach_furthest (T0530 review nit).
- Cobol.kg: [ACU] DISPLAY format 4 `%only(ACU) displayScreenSize : (SCREEN [SIZE] (80 | 132))` (ACUCOBOL-GT 8.1.3 p. 6-152); test dialects.rs acu_display_screen_size_p6_152 (node, no complaint in ACU, all other dialects report it). objectSection body: `%only(MF ICONMF) classControlParagraph` (HRLHLHOOXT04, as classBody); words_which_are_names_elsewhere passes. headlessDataDivision comments updated (keyword reason gone; the copied body stays so messages keep `body < dataDivision`).
- acu6-164a/acu6-183a.ebnf: 6 + 6 SCREEN LINE/SCREEN COLUMN sentences added as known, with the reason their siblings already have (formats 11 and 12 are gaps of the grammar; the existing known reason even names SCREEN LINE/COLUMN). They were taken only with SCREEN parsed as a data item; no partial SCREEN phrase was added to the generic DISPLAY, which would keep FLOATING/INDEPENDENT WINDOW as identifiers.
- issues.rs #29: sample `DISPLAY INDEPENDENT WINDOW SCREEN LINE 5 HANDLE h` dropped with a comment: SCREEN LINE needs SCREEN COLUMN (syntax rule 20, p. 6-187; rule 23, p. 6-168 for format 11) and format 12 is a known gap.
- interp tests/objects.rs: the MF template's data item FD (a reserved word) renamed FM; it is now a keyword in program scope (dataDivision body leads with fileSection's FD).
- Overview regenerated: docs/{,zh/,ja/}dialects/syntax-diagrams/acucobol.md (known 64->70, 60->66); the other pages were LF/CRLF noise only, reverted.

SM103A (golden cobol85, no preprocessing) finding: 48:62 is right.
- Line 48 is `SOURCE-COMPUTER.  COPY K3SCA.`; col 62 is COPY. COPY is a reserved word (COBOL 85), so it cannot be the computer-name; the old parse took it as one only because keywords in scope were keyed by name (Java Koopa has the same defect, hence Java's 484:20).
- New message: `E@48:62 Incomplete parse. Last successful match: cobolWord < justAName < computerName < sourceComputerParagraph < body < configurationSection < body < environmentDivision < programDefinition < sourceUnit < compilationGroup.` It points at COPY, the word which is not the keyword, as Koopa's rule wants; without preprocessing the grammar has no COPY there. cobol85_pp (with preprocessing) is unchanged and passes.
- Proposed change: cobol85.corrected.tsv row SM103A: land 2291 -> 22, final 484:20 -> 48:62, xml_sha256 -> 40b5e6ea4a4dfe2136006aa1a6867e03fedd9e8db0fdb511e88ef930445073ca, message as above; plus a line in golden.rs corrections doc.

Tests (EC2, all with the changes): check --workspace --tests 0 warnings; -p cobaltite-core, -grammars, -kg, -parser, -semantics, -interp all pass (interp objects 94/94 after the FM rename; diagrams overview current after regeneration); COBALTITE_GOLDEN=full golden: only SM103A differs (510 files); NIST samples 5/5. Not run: Java NIST/compiled (batch).
Docs: overview pages only; compatibility tables unchanged (ACU parsing stays ◐).

## Notes for others
- 2026-12-25 17:35 pm: T0505/T0536 ready-to-merge; still waits for T0530 and the batch.
- 2026-12-25 18:15 pm: note from T0530 review: move the reach_furthest doc line back (parse.rs:2300, now on seen_from_here).
- 2026-12-25 19:12 pm: dispatched from main 9aeef6825 (T0530 merged). T0540 claims the EXEC SQL part of kg; keep to the ACU/SCREEN/CLASS-CONTROL rules.
- 2026-12-25 19:38 grammar-engineer (for PM): need OK to set SM103A to 48:62 in tools/golden-parser/cobol85.corrected.tsv (finding in Result). Paths touched outside claims (no running task claims them): crates/cobaltite-core/src/parse.rs (doc nit), core/tests/scope.rs (new), parser/tests/{dialects,issues}.rs, parser/tests/diagrams/acucobol/acu6-1{64,83}a.ebnf, interp/tests/objects.rs, overview pages; and cobol85.corrected.tsv once approved.
- 2026-12-25 19:39 pm: SM103A 48:62 approved (COPY reserved, Koopa error-place rule); SCREEN phrases as known lines OK; outside paths approved. Commit requested.
- 2026-12-25 19:41 pm: 6a101d22a verified; review dispatched.
- 2026-12-25 19:48 pm: review must-fix: MF/Fujitsu/TANDEM words wrongly reserved by rule keying; fix at source + permanent all-dialect data-name test. Sent back.
- 2026-12-25 20:04 pm: 4bc504dce verified; re-review sent. Pre-existing wrong keywords (names_elsewhere.tsv) -> T0564.
- 2026-12-25 20:11 pm: re-review must-fix (CLASS-CONTROL/OBJECT-STORAGE OO-only in NE3.0/3.1/SX2.2/NE4.0) sent back.
- 2026-12-25 20:25 pm: 99183bd31 verified; re-review sent to a9ddb74d5e7530714. Follow-up for the names_elsewhere words is T0564 (exists).
- 2026-12-25 20:29 pm: re-review PASS (a9ddb74d5e7530714); ready-to-merge at 99183bd31.
- 2026-12-25 21:15 pm: batch 271 red: SD/REPORT as names (Java micro_focus, files_and_calls/keyed_and_sorted, cli mq_mode) - sent back to author; must also run -p cobaltite-java and cli mq_mode.
- 2026-12-25 21:29 pm: 8d23c3b5c verified: failing test programs used reserved words (SD, REPORT; HRLHLHARES01U005) as names; renamed, new test reserved_words_are_no_names_hrlhlhares01u005; PM accepts the manual-based fix; re-review sent to a9ddb74d5e7530714.
- 2026-12-25 21:32 pm: re-review PASS; ready-to-merge at 8d23c3b5c (next batch).
- 2026-12-25 23:15 pm: merged in batch 272 (main ea4d11447).
