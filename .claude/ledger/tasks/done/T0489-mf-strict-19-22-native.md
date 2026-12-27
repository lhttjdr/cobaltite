---
id: T0489
title: "MF strict gaps at 19-22, native statements (T0464-g)"
owner: grammar-engineer
priority: high
size: M
estimate_h: 3
actual_min: 32
progress: 100
state: merged
commits: [60f7b9816, 77e243a73]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0487-mf-gaps
branch: t0487-mf-gaps
depends: T0488
claims: Cobol.kg, diagrams.rs, mf specs
---

## Brief

Subtask T04890 of the split in tasks/T0464-mf-grammar-strict-gaps.md (Result, "Proposed split", 2026-12-25 11:49). Read that section for the gaps, files and tests of this subtask. Priority by the 2026-12-25 rule (.claude/rules/priorities.md).

## Time

- 2026-12-27 10:05 → 10:27 grammar-engineer (beside the last runs of T0488 and T0806)
- 2026-12-27 10:35 → 10:37 grammar-engineer (review)

## Log

- 2026-12-27 10:37 grammar-engineer: review answered in 77e243a73 (docs and one known: line): 11.0 is ◐ in the table and note 4, strict-mode.md agrees, ADD example 9.0/11.0/12.0, INSPECT OR not reported at 6.0. rules manual_pages and docs_contents 3/3 each, parser diagrams 13/13. Marks by product (11.0/12.0, 6.0/7.0) go into T0490.

- 2026-12-27 10:27 grammar-engineer: done, tested, committed as 60f7b9816.

- 2026-12-26 16:57 pm: raised to high by the user (Micro Focus strict mode and differences between versions).

- 2026-12-25 pm: created from the T0464 split.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

- Marks (Cobol.kg), test micro_focus_syntax_of_levels_20_and_21: from 20 NOT ON SIZE ERROR first in COMPUTE, GOBACK GIVING ADDRESS without OF, STATIC and VOLATILE of an FD, SUPPRESS identifier-8 without WHEN; from 21 OR after BEFORE and AFTER of INSPECT. Level 12 reports them too.
- No gap but sourced, pages in the known: lines: EXHIBIT without NAMED (HRLHLHPDF906 of 2.1 to 4.0), numeric functions in COMPUTE (HRLHLHPDF792), boolean literals in EVALUATE (HRLHLHPDF40G of the English 2.1 and of 4.0), ADD without TO (HRLHLHNOTN of 5.0 to 11.0: all of X3.23-1985; example in GUID-5F718DAC of 9.0).
- Gaps of strict mode, before → after: MF:16 58 → 19, MF:17 62 → 23, MF:18 67 → 25, MF:19 72 → 30, MF:20 69 → 32, MF:21 41 → 32, MF:22 31 → 22, MF 9 → 0. By the rule of note 4 strict mode is ✔ for 11.0 and 12.0; 10.0 stays ◐ (level 23 is not measured).
- Left of the native statements: COMPUTE EQUALS before an arithmetic expression at 18 and 19 (its pages have it before a boolean one). The other gaps are managed syntax (T0490).
- Tests on EC2: check --workspace --tests without warnings; kg, grammars, parser 34 ok; semantics, interp, graph, cli analyze_sources + graph 75 ok; rules manual_pages, docs_contents; golden full 510/510 and 459/459; 0 failed. Not run: NIST, java, the other cli tests (batch).

### Review

2026-12-27, commit 60f7b9816, by reading: **RETURNED** for the ✔ of 11.0 only (docs; the grammar and tests are fine).

1. Confirmed: strict ✔ for 11.0 is not carried. 11.0 and 12.0 share level 24, only `MF` is measured, no mark in Cobol.kg tells the two products apart, and strict-mode.md:71 says the level "takes what either draws". So at `MF:11.0` syntax that 12.0 added passes without a report and no gap counts it: `ULENGTH` with argument-2 and argument-3 (GUID-089C6A29@12.0, "12.0 adds"), `TYPE TO` (GUID-BAE7479C@12.0), `CONSTANT` after BY REFERENCE in ENTRY (HRLHLHPDF902IMG@12.0). Set 11.0 to ◐ with that reason, or mark these by product and measure `MF:11.0`. The ✔ of 12.0 is carried (gaps 0 at `MF`, pinned by `diagrams_of_micro_focus`); COMPUTE EQUALS (18, 19) and the managed gaps of T0490 (up to 22) do not touch it.
2. Confirmed: strict-mode.md still says the opposite of the table, in en :23 ("none is ✔ yet") and :71 ("Its strict mode is ◐"), zh and ja :25 and :73.
3. Minor: "an example of 9.0 to 12.0" for ADD without TO: I found the example in 9.0, 11.0 and 12.0, not in 10.0.
4. Doubt: MF:21 is 6.0 and 7.0, so `INSPECT ... OR` is not reported at 6.0, whose pages lack it; 6.0 is ◐, so only worth a word in the docs.

Checked without finding: the marks against the text of older versions (no false report found) and the pictures 816, 912 and 301 of 4.0; four families of reclassified exceptions (EXHIBIT, COMPUTE with FUNCTION, EVALUATE B"1", ADD), not ten lines; the four earlier commits against the patches passed (T0806: whether each returned point is in was not checked line by line). No tests run.

## Notes for others
