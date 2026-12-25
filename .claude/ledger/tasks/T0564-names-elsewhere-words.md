---
id: T0564
title: "Words a dialect does not reserve but the grammar treats as keywords (names_elsewhere.tsv), MF first"
owner: grammar-engineer
priority: high
size: M
estimate_h: 2
actual_min: 0
progress: 35
state: running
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
- 2026-12-26 00:50 → (open) grammar-engineer

## Log

- 2026-12-25 pm: created from T0548 report.
- 2026-12-26 00:53 grammar-engineer: started; read T0548 Result, names_elsewhere.tsv, MF 2.3U2 HRLHLHARES04 (context-sensitive: BLINK etc. only in screen description entry and SET attribute), lrpdf822/lrpdf805 (DISPLAY/ACCEPT format 3/5: WITH underlined, required).
- 2026-12-26 01:01 grammar-engineer: DISPLAY/ACCEPT screen phrases only after WITH in MF (private rules displayWithPhrases/acceptWithPhrases, WITH-less alternative %except(MF)); names_elsewhere.tsv 16698->10142 bytes, MF 31->10 words (21 screen words freed in every MF version), no other dialect changed. progress 35 (MF screen group done of MF groups: screen, managed, others).

## Result

## Notes for others
- 2026-12-25 20:29 pm: note from T0548 re-review (tasks/T0548-keywords-in-scope-by-rule.md Log 20:29): words/MF-MS.txt reserves SCREEN from level 2, but SCREEN SECTION is now accepted only from MF level 3, so DIALECT"MS" at level 2 refuses SCREEN SECTION. Fix together with the names_elsewhere words (same Cobol.kg area).
- 2026-12-26 00:49 pm: dispatched from origin/main.
