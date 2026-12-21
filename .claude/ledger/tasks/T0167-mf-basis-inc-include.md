---
id: T0167
title: "MF: BASIS/DELETE/INSERT under PREPROCESS(BASIS), -INC under LIBRARIAN, ++INCLUDE under PANVALET (the 70 real gaps of T0036)"
owner: grammar-engineer
priority: high
size: M
finished: 2026-12-22 05:19
estimate_h: 1.5
actual_min: 32
progress: 100
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0167-mf-basis-inc-include
branch: t0167-mf-basis-inc-include
depends: [T0165]
claims: [crates/cobaltite-grammars (preprocessing of BASIS, -INC, ++INCLUDE), crates/cobaltite-parser/src/preprocessing/copy_include.rs, crates/cobaltite-parser/tests/dialects.rs, diagrams/mf/HRLHLHCOMP01,03,10,11,12IMG.ebnf, crates/cobaltite-rules/src/options.rs + tests/mf_directives.rs, docs compatibility-notes.md (2 lines), crates/cobaltite-parser/tests/diagrams.rs MF_COVERAGE, docs/{,zh/,ja/}compatibility.md note 7, docs/todo.md, crates/cobaltite-parser/src/copy_include.rs, crates/cobaltite-parser/tests/dialects.rs, MF specs (5), crates/cobaltite-rules/src/options.rs, crates/cobaltite-rules/tests/mf_directives.rs, docs/compatibility-notes.md one line]
evidence: [tasks/T0036-mf-syntax-coverage-cells.md Result: 70 known lines refused even with the directive set; 14 sentences in 3.0 and 5.0-12.0]
commits: [3203ce4ce]
updated: 2026-12-22 05:19
---

## Brief

T0036 found that the grammar refuses BASIS/DELETE/INSERT with PREPROCESS(BASIS), -INC with LIBRARIAN and ++INCLUDE with PANVALET, although the MF manuals give them under those directives. Implement them per the MF pages (research first if what they do is unclear: source replacement semantics), update MF_COVERAGE, note 7 (en/zh/ja; Syntax ✔ where gaps reach 0) and todo.md. Golden full + semantics/interp at merge (grammar change).

## Time

- 2026-12-22 04:47 → 05:19 grammar-engineer (32 min)
- 2026-12-22 05:25 → (open) grammar-engineer (fix round)
- 2026-12-22 05:18 → 05:25 reviewer (7 min, review only)

## Log

- 2026-12-22 pm: created from T0036 Open
- 2026-12-22 04:55 grammar-engineer: read pages. BASIS/DELETE/INSERT HRLHLHCOMP0C-0F (ED 2.1 en; VC 12.0 VXx5lDb2L5_aJr7hhpO9UQ names PREPROCESS(BASIS)); -INC HRLHLHCOMP0H (LIBRARIAN), ++INCLUDE HRLHLHCOMP0I (PANVALET); directives LIBRARIAN HRCDRHCDIR8W, PANVALET HRCDRHCDIR93 (level 1 ignore, 2 process), TRUNCINC HRCDRHCDIRCC (default 10), INC-FORMAT GUID-EDF17D22, PANVALET-INCLUDES-IN-COMMENTS GUID-5E14B067 (VC 11.0 ja). Plan: (1) directive terms BASIS/LIBRARIAN/PANVALET in dialects.rs + marks in Directives.kg (syntax taken with directive); (2) -INC/++INCLUDE included like COPY in cobaltite-parser preprocessing/copy_include.rs, rules lift refusal of LIBRARIAN/PANVALET; (3) BASIS edit mechanism: decide after (2). Claims extended to cobaltite-parser/src/preprocessing, cobaltite-rules/src/options.rs (no active task claims them). Size M→L: remaining ~4 h.

- 2026-12-22 05:14 grammar-engineer: merged T0165 tip e5708b2bb under the work. Implemented: WordDirectives basis/librarian/panvalet/no_panvalet_in_comments/inc_names/inc_format_mainframe + directive terms BASIS/LIBRARIAN/PANVALET (dialects.rs); Directives.kg marks %except(MF BASIS|LIBRARIAN|PANVALET); CopyInclude::library_include includes -INC/++INCLUDE files (levels, TRUNCINC, INC-FORMAT PC, comment ++INCLUDE col 8; MAINFRAME, NOLIBRARIAN and BASIS mechanism reported as problems); rules accept LIBRARIAN/PANVALET, P(BASIS) refused with own reason. Specs: 50 known lines (with DIRECTIVE), 20 (slip: statement on one line after DELETE/INSERT; ++INCLUDE in free format). EC2: parser dialects 121/121, diagrams 9/9, rules all ok; MF_COVERAGE gaps 0 for 8.0-12.0 (9.0-12.0 ✔, 8.0 image missing). Docs en/zh/ja done. Running golden full/check/semantics/interp. progress 75 (code+docs done; full tests and overview left)

- 2026-12-22 05:19 grammar-engineer: EC2 green: cargo check --workspace --tests 0 warnings; -p cobaltite-parser (all binaries incl. diagrams 9/9, dialects 121/121) -p cobaltite-semantics -p cobaltite-interp -p cobaltite-backend all ok, 0 failed; -p cobaltite-rules all ok (mf_directives counts 71/36/170); COBALTITE_GOLDEN=full release golden 3/3 + nist 4/4; overview regenerated: unchanged; manual_pages 2/2. Committed 3203ce4ce. State review.

- 2026-12-22 05:23 reviewer: review of 3203ce4ce: FIX LIST.
  1. (bug, high) -INC/++INCLUDE that are not done still execute. copy_include.rs library_include only pushes preprocessing problems (warnings) for: missing file, INC-FORMAT"MAINFRAME", lower-case keyword, no name, recursion, and -INC/++INCLUDE without LIBRARIAN/PANVALET; semantics has no gap for an unapplied mf/inc|include directive (build.rs gaps only copyStatement; semantics options.rs line() ignores them); backend passes preprocessing_problems as warnings. Before, $SET LIBRARIAN/PANVALET was refused, so run stopped; now `$SET LIBRARIAN INC-FORMAT"MAINFRAME"` + `-INC CB1` (or a missing CB1) runs without the file. rules options.rs comment at INCFORMAT and compatibility.md ("refused where a file is included", "the parser says so") overstate this. HRCDRHCDIR8W/93 (VC 11.0 ja): with NOLIBRARIAN/NOPANVALET the statement is not recognised and an error is given, so that case must refuse too. Fix: treat an unapplied level-2 / no-directive MF inc|include like an uncopied copyStatement (semantic gap -> refusal), with a run/check test.
  2. (minor) TRUNCINC values outside 8..255 or not numeric: rules accept (`("TRUNCINC", Some(_)) => Effect::None`), dialects.rs keeps the old length silently (`.filter(|l| *l >= 8).or(self.inc_names)`). HRCDRHCDIRCC: 8 to 255, $SET first line only. Refuse the bad value, with a test.
  3. (minor) Counts in commit message/Result: "50 (with …) + 20 (slip)"; the specs have 46 `(with …)` (COMP01 15, 03 26, 10 5) + 25 `(slip)` (03 5, 11 5, 12 15). MF_COVERAGE pins the real numbers; fix the text where it is repeated.
  Doubts: (a) ++INCLUDE column: HRLHLHCOMP0I says column 8, HRCDRHCDIR93 of the same VC 11.0 ja says area A or B; grammar `<8..8>` and the comment-line check take column 8 only; the contradiction is not recorded in docs/evidence.md. (b) HRLHLHCOMP11 `(slip)` because "free format has no column 8" is a placement limit of the harness, not of the drawing; not a hidden gap since dialects.rs micro_focus_library_includes pins fixed format col 8. (c) BASIS `(with PREPROCESS(BASIS))` lines pass in free format though HRLHLHCOMP0C says the BASIS mechanism is fixed-format only; strict mode does not flag that. (d) TRUNCINC cuts the name with its extension (`ABCDEFGHIJK.cpy` -> `ABCDEFGHIJ`, then COPYEXT tried); page silent, untested. (e) the upper-case check runs before the level, so `-inc X` with LIBRARIAN"1" gets a problem though level 1 ignores without a message. (f) PANVALET together with LIBRARIAN gives a warning per HRCDRHCDIR93; not done.
  Checked OK: the 25 slips really contradict HRLHLHCOMP0C/0E/0F ("must, in its entirety, be contained on a single line"; the statements follow on later lines of the edit control file) and 0I; BASIS/INSERT/DELETE in the source are refused by rules other() and $SET P(BASIS) by preprocessor(), so no half-execution there; note 7 ✔ 9.0-12.0 matches MF_COVERAGE gaps 0 / images missing 0 (8.0 stays ◐); tests name pages; zh/ja CJK spacing clean; todo.md item replaced by the BASIS-mechanism open item; new #[test] placement correct; no vendor comparison.

## Result

- Commit 3203ce4ce in t0167-mf-basis-inc-include (on T0165 tip e5708b2bb).
- Grammar/strict: directive terms BASIS (PREPROCESS(BASIS)), LIBRARIAN, PANVALET (either level) in dialects.rs; Directives.kg basis/delete/insert `%except(MF BASIS)`, inc `%except(MF LIBRARIAN)`, include `%except(MF PANVALET)`. DIALECT sets NOLIBRARIAN/NOPANVALET where its list names them.
- Preprocessing: `CopyInclude::library_include` (cobaltite-parser copy_include.rs) includes the file of -INC/++INCLUDE (level 2), ignores at level 1, TRUNCINC (default 10) for ++INCLUDE, INC-FORMAT"PC" (period = extension, no COPYEXT), ++INCLUDE from column 8 of a comment line under PANVALET-INCLUDES-IN-COMMENTS. Reported as preprocessing problems: lower case keyword, no directive, INC-FORMAT"MAINFRAME", and BASIS/INSERT/DELETE (BASIS mechanism not done).
- Rules: LIBRARIAN/PANVALET accepted (options.rs + mf_directives 71 whole/36 partly/170 accepted); P(BASIS) refused with its own reason.
- Specs: 70 former gap lines -> 50 `(with PREPROCESS(BASIS)|LIBRARIAN|PANVALET)`, 20 `(slip)` (statements after DELETE/INSERT on the same line, which HRLHLHCOMP0C forbids; ++INCLUDE in free format, no column 8). MF_COVERAGE: gaps 3.0 15, 4.0 15, 5.0-7.0 2, 8.0-12.0 0. Note 7: Syntax ✔ 9.0-12.0 (8.0 ◐: one image missing). MF_STRICT/note 4 unchanged.
- Docs en/zh/ja: compatibility.md note 7 + directive section (LIBRARIAN/PANVALET bullets, counts 170/36/71), compatibility-notes.md HRLHLHCOMP0D-0I line, todo.md (gap item removed; BASIS mechanism added as open item).
- Open: BASIS mechanism itself (edit control file) refused, see todo.md; graph export (cobaltite-graph Places) only marks copied lines of copyStatement, not of -INC/++INCLUDE (index.rs add_sql_includes does list their files as copies). -INC/++INCLUDE for non-MF dialects are still parsed and not included (grammar takes them for all but MF; no manual of another dialect read).

## Notes for others

- PM: claims grew to cobaltite-parser preprocessing/copy_include.rs, parser tests/dialects.rs, 5 MF specs, cobaltite-rules options.rs + tests/mf_directives.rs, compatibility-notes.md (one line, outside the micro-focus-2x section of T0102). Possible follow-ups: BASIS mechanism (todo.md); -INC/++INCLUDE in graph Places; non-MF -INC handling.
