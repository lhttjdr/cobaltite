---
id: T0800
title: Micro Focus strict mode - >>IF and >>EVALUATE are flagged below level 20 although the books of levels 11 and 12 document them; REPOSITORY UPDATE, PICTURE SYMBOL, THREAD-LOCAL
state: merged
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.9
actual_min: 19
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0487-mf-gaps
branch: t0487-mf-gaps
depends: [T0487, T0491]
claims: [Directives.kg, dialects.rs, SPECIAL-NAMES and FD specs]
commits: [14488511d]
---

## Brief

The four items in the Result of T0491 with page IDs. Decision of the pm: not flagged for the products whose books document them (NE 3.0 to 4.0, SX 1.0 to 4.0 SP2 Japanese, MFE) and for plain MF:11 and MF:12; for a named product whose book lacks them (NE 5.0/5.1, SX 5.0/5.1) flagged, if the grammar can tell products apart, else not flagged. >>DEFINE stays flagged.

## Time

- 2026-12-27 08:03 → 08:09 grammar-engineer (7 min)
- 2026-12-27 09:32 → 2026-12-27 10:22 grammar-engineer (box: T0800, T0488, T0806, T0811 together, 50 min, 12 to 14 counted in each)

## Log

- 2026-12-27 10:22 grammar-engineer: tested and committed as 14488511d (branch t0487-mf-gaps).
- 2026-12-27 08:09 grammar-engineer: code, tests, docs written, not compiled (box off). Patch patches/T0800.patch, on a82af35a5. Needs EC2.

- 2026-12-27 04:33 pm: created from the report of T0491.

- 2026-12-27 08:02 pm: dispatched, code first.

- 2026-12-27 08:20 pm: review PASS; waits for the box.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Tests on EC2, 2026-12-27: each commit green with kg, grammars, parser, semantics, interp, graph and cli analyze_sources + graph; at the last of the four also check --workspace --tests without warnings, cli coverage, project, settings, rules manual_pages + docs_contents, golden full (cobol85 510/510, cobol85_pp 459/459). NIST not run (batch).

- Levels 11 and 12 take >>IF, >>ELSE, >>END-IF, >>EVALUATE, >>WHEN, >>END-EVALUATE and >>REPOSITORY; >>DEFINE stays reported before 20.
- MF:NE5.0 and MF:SX5.0 report them. MF:NE5.1 cannot be told from MF:12 (releases/MF.toml: 12 stands for NE5.1), so it takes them, by the decision "else not flagged". SX5.1 and Mainframe Express are no versions here.
- >>REPOSITORY is now reported from level 13 on (was from 19) and below 11: its page is in no other book.
- WITH PICTURE SYMBOL and FD THREAD-LOCAL at level 12: accepted already, right by lhpdf204 and lhpdf301; pinned by a test, no change.
- The .kg reader takes product names that start with letters (MF=NE5.0); the message for such a mark names the next level that has the syntax ("which came again with 20").
- patches/T0800-evidence.patch: one sentence in the evidence note of T0491 (en, zh, ja) becomes wrong with this task. Apply it after T0491 is merged (checked against the prep284 worktree).

Tests on EC2: cobaltite-kg; parser and grammars all (new: micro_focus_conditional_compilation_of_levels_11_and_12_…, micro_focus_picture_symbol_and_thread_local_files_…; kg smoke marks_name_a_whole_product); overview regenerated (marks of directives may show); rules manual_pages; semantics, interp; golden full.

### Review

2026-12-27 08:19 reviewer (by reading; nothing built or run): PASS.

- Books: a text search of all Net Express, Server Express, Object COBOL and Mainframe Express folders in reference/ finds >>IF, >>EVALUATE and >>REPOSITORY in lrcomp.htm of NE 3.0, 3.1, 4.0 and SX 1.0, 2.0, 2.2, 4.0, 4.0 SP2 and in lhcomp04, lhcomp0a, lhcomp0b of SX 4.0 SP1; none in Object COBOL 4.1, NE 5.0, 5.1, SX 5.0, 5.1, ED 2.1 and 3.0; >>IF again in ED 5.0. >>DEFINE is in none before 5.0. The marks say the same.
- MF=NE5.0 and MF=SX5.0 compare the product name (Term::covers), so they do not reach SX4.0. MF:NE5.1 is MF:12 and takes the directives: lenient, as decided, and the notes say so.
- Each directive and REPOSITORY is tested at all named products, at 13 to 19 and at 20; docs in three languages.

## Notes for others
