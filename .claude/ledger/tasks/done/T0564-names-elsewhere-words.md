---
id: T0564
title: "Words a dialect does not reserve but the grammar treats as keywords (names_elsewhere.tsv), MF first"
owner: grammar-engineer
priority: high
size: M
estimate_h: 2
actual_min: 67
progress: 100
state: merged
finished: 2026-12-26 02:22
commits: [8e6739c05, 5dc05ce37]
updated: 2026-12-26 02:22
worktree: ../koopa-rs-t0564-names-elsewhere
branch: t0564-names-elsewhere
depends: T0548
claims: crates/cobaltite-grammars/kg/Cobol.kg, crates/cobaltite-parser/tests/names_elsewhere.tsv, dialects.rs
---

## Brief

T0548 (tasks/T0548-keywords-in-scope-by-rule.md, Result) made words_which_are_names_elsewhere try every Cobol.kg word a dialect does not reserve, in data-name places, for IBM, ILE, MF (default, 2.3U2, SX4.0SP2, 5, 9.0), GC, RM, Fujitsu, TANDEM. Words that already failed before T0548 (identical on main 9aeef6825) are pinned in crates/cobaltite-parser/tests/names_elsewhere.tsv, e.g. MF COLOR, BLINK, BOLD, SCROLL. Each is valid code refused or misparsed (a data name the dialect allows), so MF and Fujitsu entries are high.
Fix each at its source (word matched by text in its clause, dialect/version marking as T0548 did), removing it from the tsv; MF (2.3U2 first) and Fujitsu first, then the others. If a word cannot be freed without breaking a clause, keep it pinned with the reason in the tsv and report it.
Done: tsv shrinks, -p core/grammars/kg/parser/semantics/interp, COBALTITE_GOLDEN=full golden, NIST samples, 0 warnings, overview regenerated if a spec changes, committed green (git show --stat). Split into several commits by dialect if large.

## Time
- 2026-12-26 00:50 → 01:28 grammar-engineer (38 min)
- 2026-12-26 01:44 → 02:06 grammar-engineer (22 min)
- 2026-12-26 02:15 → 02:22 grammar-engineer (7 min)

## Log

- 2026-12-25 pm: created from T0548 report.
- 2026-12-26 00:53 grammar-engineer: started; read T0548 Result, names_elsewhere.tsv, MF 2.3U2 HRLHLHARES04 (context-sensitive: BLINK etc. only in screen description entry and SET attribute), lrpdf822/lrpdf805 (DISPLAY/ACCEPT format 3/5: WITH underlined, required).
- 2026-12-26 01:01 grammar-engineer: DISPLAY/ACCEPT screen phrases only after WITH in MF (private rules displayWithPhrases/acceptWithPhrases, WITH-less alternative %except(MF)); names_elsewhere.tsv 16698->10142 bytes, MF 31->10 words (21 screen words freed in every MF version), no other dialect changed. progress 35 (MF screen group done of MF groups: screen, managed, others).
- 2026-12-26 01:19 grammar-engineer: END-EXEC %except(MF) in the two marker lists; SCREEN SECTION with MS>=2; window1 keeps WITH-less ACCEPT phrases; RM-chapter specs GUID-279929B9/HRLHLHDRMF07IMG: 36 WITH-less sentences now known refused (old FLAG known lines for them removed), MF_COVERAGE sentences -36 per version + note 7 (en/zh/ja); overview regenerated (mf.md only). -p parser all green (dialects 170/170, diagrams 12/12). Next: check, golden full, semantics/interp. progress 60.
- 2026-12-26 01:28 grammar-engineer: golden full 3/3, NIST sample 5/5, check 0 warnings, semantics/interp/core/grammars/kg green (before VALIDATE). Then VALIDATE verb %except(MF) as validateStatement: freed in every MF row. tsv header records the rest (managed MGD words, ISO2002 I2 words, levels 1-9). Final batch running. progress 85.
- 2026-12-26 01:44 grammar-engineer: resumed from the working tree; full test batch started, reading the diff.
- 2026-12-26 01:49 grammar-engineer: tree of 01:28 green (93 test results before I stopped it: core/grammars/kg/parser/semantics/interp, java partly). The brief also asks for Fujitsu and the others, untouched so far: WITH now required for Fujitsu (V12.2 pp. 492, 495, underlined) and ILE (7.3 pp. 267, 312); RM not (its examples leave WITH out); verb list given the marks of its statements; END-EXEC, EXECUTE (cobc 3.2 measured: names), POS, NESTED, FROM ESCAPE KEY marked. Testing.
- 2026-12-26 01:57 grammar-engineer: parser suite green; Fujitsu 29 -> 1 word (ESCAPE), ILE 29 -> 1 (EXEC), RM, TANDEM and MF fewer, GC END-EXEC and EXECUTE freed; docs strict-mode en/zh/ja; final batch on this tree running. progress 90.

## Result

- Commit 8e6739c05. Tests on that tree (EC2): core/grammars/kg/parser/semantics/interp/java 2592 passed, 0 failed, 6 ignored (128 results); cli mq_mode 6/6; rules manual_pages 3/3; COBALTITE_GOLDEN=full golden 3/3 (cobol85 510/510, pp 459/459, 0 differ); NIST sample 5/5; check --workspace --tests 0 warnings. Overview: no spec changed after its last regeneration, diagrams 12/12.
- Words left in names_elsewhere.tsv, before -> after: MF 31 -> 8, FUJITSU 29 -> 1, ILE 29 -> 1, GC 26 -> 24, RM 56 -> 39, TANDEM 29 -> 14. Reasons are in the header of the file.
- Newly refused in strict mode: screen phrases without WITH (MF, Fujitsu, ILE), and in dialects without them EXECUTE for EXEC, AS NESTED, FROM ESCAPE KEY, ON ESCAPE (ILE), POS, SELF, EJECT, TITLE. Tests: micro_focus_screen_phrases_after_with_hrlhlhpdf80d, fujitsu_and_ile_screen_phrases_after_with, words_of_syntax_which_a_dialect_does_not_have.
- SCREEN SECTION with MS"2" below level 3: done.
- Open: (1) MF managed-code words (NEW, DECIMAL, CREATE, RAISE, ...) stay keywords in native programs: the grammar does not tell managed from native. (2) MF levels 1-9 and products before 2.1, and the rest of RM and TANDEM: not looked at one by one. (3) RM/COBOL needs no WITH by the examples of its manual (pp. 311, 400), so its screen words stay.

- Review fix 5dc05ce37 (2026-12-26 02:22): MUST-FIX and doubts 1, 2, 4 done. Rules acceptPhrasesWithoutWith, screenPhraseWithoutWith, timePhraseWithoutWith (window1), displayPhraseWithoutWith; message "... without WITH"; INVOKE verb MF<11 (freed on MF levels 1-9, 3.2, OC4.1). Tests: core/grammars/kg/parser/semantics/interp 1963 passed, 0 failed; manual_pages 3/3; golden full 3/3 (510/510, 459/459, 0 differ); check 0 warnings. Not rerun: java, mq_mode, NIST.

## Notes for others
- 2026-12-26 02:06 grammar-engineer: seen, not changed: Fujitsu ACCEPT format 2 allows the phrases after identifier-1 in any order (rule 3, p. 493 of V12.2), but acceptScreenFormat has any order only for MF and RM.
- 2026-12-25 20:29 pm: note from T0548 re-review (tasks/T0548-keywords-in-scope-by-rule.md Log 20:29): words/MF-MS.txt reserves SCREEN from level 2, but SCREEN SECTION is now accepted only from MF level 3, so DIALECT"MS" at level 2 refuses SCREEN SECTION. Fix together with the names_elsewhere words (same Cobol.kg area).
- 2026-12-26 00:49 pm: dispatched from origin/main.
- 2026-12-26 01:41 pm: agent interrupted when its session ended (last log line kept as end). Changes are uncommitted in the worktree; what is left is the final test run and commit. Waits for the EC2 box (stopped).
- 2026-12-26 01:43 pm: box up (user approved); re-dispatched to finish: continue from the working tree.
- 2026-12-26 02:05 pm: 8e6739c05 verified; review dispatched. Open -> T0619 (managed/native), T0620 (Fujitsu ACCEPT order).

## Review

- 2026-12-26 02:15 rules-reviewer: 8e6739c05 MUST-FIX (1). WITH is rightly required (lrpdf822/805, HRLHLHPDF822IMG/805IMG, Fujitsu pp. 492/495, ILE pp. 267/312); without --strict nothing is dropped; the 36 RM sentences are rightly gone (HRLHLHDRMF01U915/U916: only under DIALECT"RM").
  1. crates/cobaltite-grammars/kg/Cobol.kg:5025, 5030, 5038: %except(MF FUJITSU ILE WINDOW1) (screenEntryPhrase)+. explain (crates/cobaltite-grammars/src/dialects.rs:2317) then advises PREPROCESS"window1" for ACCEPT A AUTO, which is false; and with window1 set ACCEPT A AUTO/SECURE pass without WITH, though BKUIUIWNSYS003F001 adds only BEFORE TIME (BKUIUIWNSYS004). Drop WINDOW1 from these marks, add an alternative for timePhrase alone with WINDOW1. Tests: the message for ACCEPT A AUTO; window1 with AUTO still reported. DISPLAY A BLINK should mention WITH.
  Doubts: (1) strict-mode.md "Without WITH the word is another operand" holds only for a declared item (3 languages); (2) Cobol.kg:4757 verb INVOKE lacks MF<11 of invokeStatement (6391); (3) BOLD, BLINKING, UNDERLINED, COLOR, SCROLL after WITH have no MF mark -> T0621; (4) no test declares BLINK or AUTO and also uses WITH BLINK / WITH AUTO.
- 2026-12-26 02:15 pm: sent back to the author with doubts 1, 2, 4.
- 2026-12-26 02:22 pm: 5dc05ce37 verified; re-review dispatched.
- 2026-12-26 02:23 rules-reviewer: 5dc05ce37 PASS. pm: ready-to-merge (batch 277).
- 2026-12-26 02:40 pm: merged in batch 277 (main c89bf5c76).
