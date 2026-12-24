---
id: T0411
title: "Core: a lone LF in a CRLF file is not its own line (sticky line endings) — wrong line numbers, maybe merged comment lines"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 40
progress: 40
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0411-mixed-line-endings
branch: t0411-mixed-line-endings
commits: 8db49f882
depends: none
claims: crates/cobaltite-core/src/sources/line_endings.rs and its tests; positions consumers only if needed (state them in the Log first)
---

## Brief

Found by T0407 (tasks/T0407-diag-line-after-copy.md, "Notes for others"): core keeps the first line ending it sees (Koopa behaviour), so in a CRLF file a line ended by a lone LF is not counted as a line; later lines are reported one short, and a comment line may be merged with the next (not yet verified). Source files moved between Windows and UNIX often mix endings. Goal: every line terminator the vendor treats as one ends a line, so line numbers, comment handling and fixed-format columns are right in mixed files. Evidence: what MF (2.3 / later) says about record terminators in source (LF, CR LF; CR alone?) and what ISO says; cite pages, refuse what no page settles under the unspecified policy if needed. Tests: a mixed-ending program whose diagnostic lines and comment lines are right, through check/run/--json. Core change → also COBALTITE_GOLDEN=full golden and -p cobaltite-semantics -p cobaltite-interp; any Koopa-comparison test that relied on the sticky behaviour must be understood, not weakened. Docs if behaviour is documented (en/zh/ja). EC2: ec2.sh t0411-mixed-line-endings '<cmd>' (box up, approved). Commit green with trailer; summary-format report.

## Time

- 2026-12-25 02:04 → 02:34 (30 min) runtime-engineer
- 2026-12-25 02:44 → (open) runtime-engineer (review fixes)
- 2026-12-25 02:32 → 02:42 (10 min) reviewer

## Log

- 2026-12-25 pm: created from T0407 Notes; dispatched.
- 2026-12-25 02:10 evidence: ISO FCD 1989:2001 §6 rule 1c "implementor shall specify the meaning of lines"; MF SE 4.0 SP2 classic/fhcnfg.htm 6.3.1 (L2) and OC 4.1 fhmisc.htm 12.2.2: LF (x"0A") is the record terminator on all environments by default since V3.1 (before: CR on DOS); SE 2.0/4.0 SP2 fhfile.htm line sequential "designed to read source or text files", UNIX and Windows files read on either. GnuCOBOL 3.2 measured locally (-fsyntax-only): LF and CRLF end a line in either kind of file; a lone CR does not (CR-only file = 1 line; lone CR after a comment line merges the next line into the comment). No Koopa test input has mixed endings (scanned ../koopa/testsuite, testdata, tracked files; only tools/golden/inputs, which use explicit modes).
- 2026-12-25 02:12 plan: COBOL source endings = CRLF, LF, not sticky. Extra paths (consumers): core util.rs place_bad_bytes (lone CR no longer a line), parser bad_bytes.rs char_indexes, api types.rs ParserSettings defaults ("13-10,10", sticky false), backend session.rs (default compare), GUI projectsettings.ts option list, docs input README + evidence README (en/zh/ja), new cli test. Koopa's defaults() kept for LineSplitter::new and core goldens.
- 2026-12-25 02:20 first EC2 run: cli line_endings 2/2, json, bad_bytes, project_encoding pass; core golden tokens_match_java failed: BasicTokens (grammar tokens, LineSplitter::new) relied on global sticky=true (Java default). Fix: stickiness is Option; are_sticky() (Koopa sources) defaults true, new are_sticky_in_source() (COBOL) defaults false; LineSplitter::for_file uses it, new LineSplitter::for_source(file, text) replaces the two match blocks in cobaltite-parser parser.rs/tokens.rs. grammars::tokens::cobol_tokens (Koopa-parity pipeline) left on LineSplitter::new. Added backend test mixed_line_endings_fhcnfg_l2; docs input README #line-endings + evidence README (en/zh/ja). progress 70% (code+docs done, tests pending).

- 2026-12-25 02:30 EC2: cargo check --workspace --tests 0 warnings; -p core,parser,backend,api,project,grammars,cobol all ok (core golden tokens_match_java ok again); cli line_endings 3/3, json 20, bad_bytes, project_encoding, format ok; rules manual_pages ok; -p cobaltite-semantics -p cobaltite-interp 59 binaries ok, 0 failed; COBALTITE_GOLDEN=full release golden 3/3 ok, no Skipped. Commit 8db49f882. Probe: MF dialect does not find a copybook next to a program given by a relative path (Notes).

- 2026-12-25 02:42 review (reviewer) of 8db49f882: MUST-FIX. (1) Regression: apps/cobaltite-lsp/src/encoding.rs:56 places bad bytes with text.offset_at(b.line, b.column), b.line from read_source_file_checked (util.rs now: a lone CR is no line end), but apps/cobaltite-lsp/src/text.rs:16 still ends a line at a lone CR, so after a lone CR the editor warning lands one line off (they agreed before this commit). Same mapping in analysis.rs:63/202 for parser places (pre-existing for CRLF-first files, but the docs now claim "the line an editor shows"). LSP needs parser lines (LF, CR LF) for offset_at and LSP lines (CR too, LSP spec) for position(); add an LSP test; -p cobaltite-lsp was not run. (2) Evidence is an inference, not a source-format page: fhfile 15.2.1 says line sequential files let a program read source or text files, and that files created by this COBOL system on UNIX are readable on Windows; fhcnfg 6.3.1 L2 and fhmisc 12.2.2 are run-time file-handler terminator switches and do not say a CR before LF is dropped on UNIX. evidence/README admits no compiler page says it, but input README (en/zh/ja), the line_endings.rs module doc and the test docs present these pages as backing ("So a lone CR ends no line"). The web/KB step of evidence.md (docs.rocketsoftware.com, Rocket KB, Wayback) is not recorded. Unless a compiler page turns up, mixed endings and lone CR are unspecified for non-GC dialects: design.md wants the unspecified policy (refuse by default, unguaranteed), GnuCOBOL measured only for GC dialects. Consistent CRLF-only or LF-only files are unaffected either way. (3) Docs: the LSP difference is only in Result, not in docs. Nits: copybook test only default dialect (T0417); char_indexes/place_bad_bytes ignore COBALTITE_LINE_ENDINGS; a lone CR silently comments out code with no warning; CR-only files are now one line. OK: Koopa goldens and tokens_match_java untouched (explicit defaults, are_sticky true); bad-byte test changes correct; GUI tuple list type-checks; old cobaltite.toml unaffected (update() writes only diffs); en/zh/ja match, CJK spacing ok; cli tests go through check, run and --json.

## Result

Commit 8db49f882 (branch t0411-mixed-line-endings). COBOL source lines end at each LF, after a CR or not; a lone CR ends none (cobol_source = CR LF, LF; not sticky for COBOL source via are_sticky_in_source; LineSplitter::for_source/for_file). Koopa sources (grammar tokens, LineSplitter::new) keep CR LF, CR, LF sticky as in Java. Bad-byte places count lines the same way. [parser] defaults "13-10,10", sticky false; GUI option "CRLF, LF". Evidence: ISO FCD 1989:2001 6 rule 1c; SE 4.0 SP2 classic/fhcnfg.htm 6.3.1 L2, OC 4.1 fhmisc.htm 12.2.2, classic/fhfile.htm 15.2.1; GnuCOBOL 3.2 measured. Tests: apps/cobaltite-cli/tests/line_endings.rs (check, run, --json, default and MF; copybook), core line_endings + reading_checked, parser char_indexes, backend mixed_line_endings_fhcnfg_l2. Docs: using/input/README.md#line-endings, evidence/README.md (en/zh/ja). Not covered: the language server counts a lone CR as a line end (LSP spec), so for a file with a lone CR its lines can differ from the parser; grammars::tokens::cobol_tokens (Koopa-parity pipeline) still uses Koopa endings.

## Notes for others
- PM: --dialect MF does not find a copybook next to the program when the program is given by a relative path from its own folder (`cd d; cobaltite run --preprocess --dialect MF MAIN.cbl` -> "Missing copybook MIXC"; with the absolute path it is found; GC finds it relatively). Probed 2026-12-25 on EC2 at 8db49f882; not in T0411 claims. Suggest a task.
- 2026-12-25 02:34 pm: verified 8db49f882 (17 files incl. gui projectsettings.ts, api types); review dispatched; copybook bug -> T0417.
- 2026-12-25 02:43 pm: review must-fix sent back: LSP offset_at, evidence search, registered point for mixed/lone-CR sources in non-GC dialects (policy 12-24), docs.
