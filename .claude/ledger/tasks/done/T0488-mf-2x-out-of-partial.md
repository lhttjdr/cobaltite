---
id: T0488
title: "MF diagrams: take 2.x out of partial (T0464-f)"
owner: grammar-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 39
progress: 100
state: merged
commits: [1f3813486]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0487-mf-gaps
branch: t0487-mf-gaps
depends: T0487
claims: diagrams.rs, mf specs
---

## Brief

Subtask T04880 of the split in tasks/T0464-mf-grammar-strict-gaps.md (Result, "Proposed split", 2026-12-25 11:49). Read that section for the gaps, files and tests of this subtask. Priority by the 2026-12-25 rule (.claude/rules/priorities.md).

## Time

- 2026-12-27 08:09 to 08:16 grammar-engineer: code first, box off.

- 2026-12-27 08:20 to 08:26 grammar-engineer: review points.

## Log

- 2026-12-27 10:22 grammar-engineer: tested and committed as 1f3813486 (branch t0487-mf-gaps).
- 2026-12-26 16:57 pm: raised to high by the user (Micro Focus strict mode and differences between versions).

- 2026-12-25 pm: created from the T0464 split.

- 2026-12-27 08:02 pm: dispatched, code first.

- 2026-12-27 08:16 grammar-engineer: code, specs and docs written; blocked: needs EC2 (nothing compiled or run).

- 2026-12-27 08:26 grammar-engineer: review points done, T0488.patch refreshed; still needs EC2, now with golden full, semantics, interp (Cobol.kg changed).

- 2026-12-27 08:38 grammar-engineer: review passed; graph test of BY OUTPUT without AS and the docs of the ids added, T0488.patch refreshed; blocked: needs EC2.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Tests on EC2, 2026-12-27: each commit green with kg, grammars, parser, semantics, interp, graph and cli analyze_sources + graph; at the last of the four also check --workspace --tests without warnings, cli coverage, project, settings, rules manual_pages + docs_contents, golden full (cobol85 510/510, cobol85_pp 459/459). NIST not run (batch). The box gave 257/58 and 270/62 at MF:16 and MF:17, not 260/61 and 274/65: CONSTANT and VOLATILE are no reserved words there, so `01 CONSTANT .` and `05 VOLATILE` are names (known: lines corrected), and FD FN1 VOLATILE is reported at 16 and 17.

After the pass: `overloads_by_output_without_as_have_their_mode_hrlhlhdpf602` (apps/cobaltite-cli/tests/analyze_sources.rs) pins the ids of overloads with BY OUTPUT without AS (`O:`); docs/ai/graph-export/README.md says so (en, zh, ja). Run list, added: `-p cobaltite-graph` and `-p cobaltite-cli --test analyze_sources --test graph`. Seen, not changed: `signature` in cobaltite-graph/src/ids.rs looks for `asTypeName` inside `arg`, but the grammar has it beside `arg`, so by reading a parameter with AS gets the type `?`, and two overloads which differ only there would be `?` and `?~2`; to be confirmed by a run.

After the review:

- Point 1. CUSTOM-ATTRIBUTE without AS: the grammar never took the clause, it took CUSTOM-ATTRIBUTE, IS and CA1 as three parameters. Closed: the clause without AS is read as such from level 24 and reported before (Cobol.kg, header of the procedure division; test micro_focus_attribute_of_a_parameter_without_as_hrlhlhdpf602). OUTPUT DN5 without AS, which was read as BY REFERENCE after an empty OUTPUT, is now in byOutput. The 28 known: lines at 16 to 22 and 3 of FLAG are gone.
- Point 1, not followed for "= 1": it is sourced. Cumulative Changes 12.0 p. 92 (2.2, level 16): "Optional parameters are parameters defined with a default value in the procedure division header"; HRLHLHDPF602 of 5.0 to 11.0 has "= default-expression" in its rules for format 3. The lines name them.
- Point 2. The other lines name HRLHLHDPF602 (rule for format 3) and, for METHOD-ID with its period, HRLHLHPDF40H (2.1 to 9.0); METHOD-ID . M1 is no gap any more, at 16 to 22.
- Point 3. Done.
- Strict numbers at 16 to 22: 7 more reported, 5 exceptions and 2 gaps fewer at each level; MF_STRICT and note 4 changed in three languages. Note 7 does not change (no sentence of the coverage is touched).
- Left: GUID-39FA2022@12.0 counts "= 1" in a method signature as a gap; p. 92 speaks of the procedure division header only.

First version:

Uncommitted in the worktree, on a82af35a5 + T0800; patch C:/Users/lhttjdr/.cobaltite/patches/T0488.patch (apply T0800.patch first; the pair applies to a82af35a5).

- diagrams.rs: `partial`, `PARTIAL_OPEN` and `carry_known` are gone. `settled` (the same seven versions) serves the assertion that each family names the version, begins later or ended, and the first version for `before:`. Coverage and strict mode are measured and pinned for 2.1 to 2.3U2 too.
- Specs: the known: lines of level 19 name 16 to 18 themselves, with the pages of 2.1 to 2.3 for the sourced ones. No grammar change.
- lists/old.tsv: the picture GUID-F6C97724 is missing in 2.3, so the Syntax cell of 2.3 in note 7 is ◐; the other six are ✔.
- Pins (MF_COVERAGE, MF_STRICT) and the tables of notes 4 and 7 are predictions of a script which models the sentences, not output of the test. Strict: MF:16 524/845, 260 exceptions, 61 gaps; MF:17 507/846, 274, 65; MF:18 329/622, 224, 69.

To run on EC2, for T0488: `-p cobaltite-parser` and `-p cobaltite-grammars` (--no-fail-fast; `--test diagrams -- --nocapture` prints the numbers: where they differ correct pins, known: lines and notes 4 and 7 in three languages, after finding why), the overview with COBALTITE_WRITE_OVERVIEW=1 and copy the pages back, `-p cobaltite-rules --test manual_pages`, check without warnings. Golden full, semantics and interp are due for T0800 (grammar).

### Review

2026-12-27 08:19 reviewer (by reading; nothing built or run): RETURNED, for the class of some known: lines.

1. Gaps written off as (sourced), GUID-A39F9673@12.0.ebnf, 8 sentences at each of MF:16, 17, 18: USING VALUE DN2 = 1 and DN2 DN2 = 1 (default expression), and CUSTOM-ATTRIBUTE without AS after REFERENCE DN1 DN1, VALUE DN2, OUTPUT DN5 (three) and GIVING DN4. Their reason is "the same" as the line above them, which is a plain gap ("the grammar takes ... at every level") and has the same form (REFERENCE DN1 CUSTOM-ATTRIBUTE). The picture of 2.1 (GUID-A39F9673 of HRLHLHDPF602) draws the attribute clause only inside AS and no default; GUID-39FA2022@12.0 counts "= 1" as a gap. So the exceptions of note 4 are too many and the gaps too few by 8 a level. The same lines at 19 to 22 are older and have the same fault.
2. Reasons without a page of 2.x, though strict-mode.md now says each line has "the page of 2.1 to 2.3 Update 2 on which an exception rests": the other sourced lines of GUID-A39F9673@12.0 (the page exists: HRLHLHDPF602 of 2.1, data-name-1, 2, 4 and 5 "must either be defined as 01 level records in the Linkage Section or be followed by the AS phrase") and the METHOD-ID . lines of GUID-E8D2C1D1@12.0 (examples "method-id. set property prop" in the pages of 2.1; METHOD-ID . M1 is then no gap either). Name the pages, or change the sentence of the docs.
3. Minor: HRLHLHPDF816IMG.ebnf, COMPUTE ID1 EQUALS at MF:18,MF:19: "the grammar takes what 5.0 to 11.0 draw at each level" is no longer so, EQUALS is reported before 2.3 Update 2.

Sampled and right against the pages of 2.1 and 2.3: THREAD-LOCAL in FD (HRLHLHPDF40O), thread-local section (HRLHLHPDF304), PICTURE SYMBOL (HRLHLHPDF205), COPY SUPPRESS (HRLHLHCOMP02), BINARY SEQUENTIAL (HRLHLHDRMF02IMG), LENGTH OF a literal (HRLHLHCLANU020, note 2), CLASS-ID header (GUID-FCE41781), end markers (HRLHLHPDFX11, X13, HRLHLHCPRO01U944 of the English 2.1), and as real gaps EXHIBIT without NAMED (lrpdf907) and GOBACK GIVING ADDRESS without OF (lrpdf912). Named as gaps, not hidden: INSPECT ... OR, FD STATIC and VOLATILE.
Cells: strict stays ◐ for all; the Syntax cells of note 7 follow the rule of the later versions (2.3 ◐ for its missing picture). The pins are for the box.

2026-12-27 08:36 reviewer, second look at the patch of 08:26 (by reading; nothing built or run): PASS.

- Points 1 to 3 closed. Checked: p. 92 of the Cumulative Changes 12.0 (optional parameters, 2.2; the quote goes on "of the invoked method"), the rule for format 3 in HRLHLHDPF602 of 2.1, 2.2 and 2.3U2, METHOD-ID. in HRLHLHPDF40H of 2.1, 2.2, 2.3U2, 3.0 and 9.0. Notes 4 and 7 have the same numbers in the three languages, and each row of note 4 adds up.
- Cobol.kg is not only strict marks. In default mode the tree changes in every dialect, for two forms of the header: (a) BY OUTPUT A without AS is in byOutput, was byReference after an empty OUTPUT; (b) CUSTOM-ATTRIBUTE IS ... without AS is an attributeClause, was more parameters. No other header is touched: IS is no data name, and USING A CUSTOM-ATTRIBUTE B stays two parameters (tested).
- Consumers at a82af35a5 read: cobaltite-ir calls.rs refuses both forms, as before; semantics calls.rs takes the arguments of any group; prototypes.rs marks them unknown; graph ids.rs now gives O: for (a), which is right, so the id of such an overloaded method changes. No test pins that id for OUTPUT without AS (minor).
- For the box: golden full, semantics, interp and also -p cobaltite-graph.

## Notes for others
