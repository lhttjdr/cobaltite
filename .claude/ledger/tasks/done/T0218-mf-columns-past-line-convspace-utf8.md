---
id: T0218
title: MF byte columns: Position::column past line end, CONVSPACE U+3000 in UTF-8
owner: grammar-engineer
priority: 2
size: S
estimate_h: 0.4
actual_min: 53
progress: 100
state: merged
worktree: ../koopa-rs-t0218-mf-columns-edges
branch: t0218-mf-columns-edges
depends: [T0215]
claims: [crates/cobaltite-core/src/data.rs (Position::column), crates/cobaltite-semantics/src/syntax.rs (~78 spaces_after), CONVSPACE handling]
evidence: [T0215 reviewer line 2026-12-22]
commits: [274ea0d10, 6065c6abc]
updated: 2026-12-22
---

## Brief
Pre-existing, found in the T0215 review (tasks/T0215-mf-tab-after-multibyte-columns.md):
1. Past the last place of a line `Position::column` falls back to the character position; `spaces_after` (cobaltite-semantics syntax.rs:78, offset_by(1)) is then wrong on MF lines with tabs/multibyte characters.
2. CONVSPACE counts U+3000 as 2 columns in UTF-8, where it is 3 bytes (MF columns are bytes, HRCDRHCDIRCH).
Fix at the source, tests with pages, docs en/zh/ja if behaviour is documented. Core change: golden full at test time.

## Time
- 2026-12-22 17:45 → 17:57 grammar-engineer (12 min)
- 2026-12-22 17:57 → 18:04 grammar-engineer (7 min, PM decision: refuse)
- 2026-12-22 18:04 → 18:10 grammar-engineer (6 min, PM narrowing)
- 2026-12-22 18:14 → 18:20 grammar-engineer (6 min, review fixes)
- 2026-12-22 19:16 → 19:30 grammar-engineer (14 min, EC2 tests, subtoken fix, commit)
- 2026-12-22 19:33 → 19:41 grammar-engineer (8 min, delta review fixes)

## Log
- 2026-12-22 17:46 started; read Position::column, spaces_after, with_single_byte_spaces, with_tab_stops, LineSplitter::columns_of, ProgramArea area cutting.
- 2026-12-22 17:48 analysis 1: LineSplitter's column table already ends with the column after the last char; only tokens::with_tab_stops (SOURCETABSTOP/NO-SOURCETABSTOP, MF) built a table without it, so offset_by(1) of the last char fell back to position_in_line (e.g. `\t\t    DISPLAY "[AB` continued: 54 spaces instead of 40). Also: with_tab_stops overwrote a shared place's column with its last char (CONVSPACE spaces before a tab put U+3000 in its last column) and reset columns before the token to identity.
- 2026-12-22 17:49 analysis 2: the defect is not only the count. ProgramArea cuts the areas by the text width (width_in_columns/character_index_for_column), so 2 spaces for a 3-byte U+3000 moved the rest of the line one column left (text in bytes 73-75 into column 72). Decision: as many spaces as source columns of U+3000 (util::source_columns with byte_encoding): 2 in SJIS/EUC (x"2020", HRCDRHCDIR2J), 3 in UTF-8; ◐ since no MF page speaks of UTF-8 for CONVSPACE/DBSPACE (checked HRCDRHCDIR26 and 2J, VC 11.0 ja, local). Not refused: the existing decision converts U+3000 in UTF-8; only its width was wrong.
- 2026-12-22 17:53 code: core data.rs Position::column extrapolates past the table (last entry + 1 per place); with_tab_stops keeps the line's columns before the token, sets a place's column once (first char), pushes the column after the last char; with_single_byte_spaces(line, spaces). cobol source_characters.rs passes source_columns('\u{3000}', byte_encoding). Docs en/zh/ja compatibility.md (CONVSPACE bullet, SOURCETABSTOP section).
- 2026-12-22 17:55 tests written (not run, box down): core columns_past_the_end_of_the_line_hrcdrhcdirce, double_byte_spaces_keep_their_columns_hrcdrhcdir26; interp micro_focus.rs literals_continued_after_tabs_hrcdrhcdirce (new), double_byte_spaces_of_the_source (UTF-8 expectations "A  B" -> "A   B": intended, 3 bytes; SJIS still 2; margin case "B" in bytes 73-75).
- 2026-12-22 17:57 blocked: EC2 down, not approved. Nothing built or committed.
- 2026-12-22 18:00 PM decision: refuse instead of 3 spaces. SourceCharacters::refuse_spaces_in_utf8: with CONVSPACE+NODBSPACE in a UTF-8 source U+3000 is kept and a problem is recorded (error when executing, warning otherwise; once per line, comment lines too since it runs before the areas); SJIS/EUC (and UTF-16) stay 2 spaces. Core with_single_byte_spaces back to fixed 2 (no param); the first-place fix in with_tab_stops and the past-end column fix stay. Searched: HRCDRHCDIR26 (VC 8.0/11.0 ja), 2J (VC 11.0 ja), cyadir (OC 4.1, SE 2.0/4.0 SP2/5.1 ja), ED 12.0 en flt1742953116941_1 + scz1742953135728_1 (fetched, not saved), SOURCE-ENCODING VC 12.0: nothing on UTF-8. Recorded in docs/{,zh/,ja/}evidence.md#convspace-utf8.
- 2026-12-22 18:03 tests adjusted: double_byte_spaces_of_the_source converts in Shift_JIS (2 spaces), refuses in UTF-8 (MF+NODBSPACE, NODBSPACE CONVSPACE, MF:7 default) with one error each, warns and keeps U+3000 when not executing, accepts DBSPACE/NOCONVSPACE/MF:8; core double_byte_spaces_keep_their_columns_hrcdrhcdir26 with 2 spaces. Still not built (box down).
- 2026-12-22 18:09 PM narrowing applied: SourceCharacters no longer refuses; it keeps U+3000 and tags the line with the new Tag::KEPT_DOUBLE_BYTE_SPACES (core data.rs). ProgramArea::check_kept_spaces (kind `convspace`) refuses only where the count matters: columns 1-7 (fixed/variable, comment lines too), inside a literal (any format), or before the first following non-blank that is program text or sits in the 2 columns after the program text (73-74 / 251-252). Not refused: comment lines (`*`, `/`), after `*>`, ID area, only blanks/`*>`/far ID text after it. Tests added to double_byte_spaces_of_the_source (6 accepted cases incl. comment line, 4 refused with column and place, comment+floating program runs). Docs compatibility/evidence en/zh/ja narrowed. Note: program_area.rs, source_characters.rs, micro_focus.rs are now LF in the working tree (git autocrlf normalizes; warnings only).
- 2026-12-22 18:13 reviewer: pre-build review (read only): changes requested, small. Position::column, with_tab_stops, check_kept_spaces on normal lines, tests and docs are correct and the tests can fail. Bug: on $SET/>> directive lines only the leading areas reach tokenize_line (program_area.rs:786-807), so U+3000 in a directive literal ($SET CONSTANT X "A<U+3000>B", NODBSPACE, UTF-8) is now kept silently, where before it became 2 spaces: no refusal. Process: ED 12.0 pages flt1742953116941_1/scz1742953135728_1 cited but not saved in reference/ (evidence rule 3).
- 2026-12-22 18:19 review fixes: (1) ProgramArea::check_kept_spaces_in_directive runs on directive trees before strip_leading_areas (by tokens and their columns; quotes in the token = literal; text after it = refused; trailing/`*>` = not); test: MF:7 `$SET CONSTANT GREETING "A<U+3000>B"` refused at column 32, `"AB"<U+3000>` not. (2) check_kept_spaces skips only when a `convspace` problem is already noted, so a block line with `across` (dropped by problems_but in a precompiler block) still gets `convspace`; unit test program_area::tests::kept_spaces_across_an_area_in_a_block_hrcdrhcdir26. Outside blocks such a line now has two messages (across + convspace). (3) SourceCharacters computes byte_encoding once in new() (Option<Rc<str>>, in_utf8). (4) ED 12.0 pages saved as JSON to reference/micro-focus/t0218/ (main checkout, gitignored), README row and 2 SHA256SUMS lines in the worktree; evidence.md en/zh/ja note it.

- 2026-12-22 19:17 box up (approved round); ff-merged main (ledger only). cargo check --workspace --tests: 0 warnings.
- 2026-12-22 19:20 core lib: double_byte_spaces_keep_their_columns_hrcdrhcdir26 failed: tokens::subtoken (ported from Java Koopa Tokens.subtoken, `begin > length`) takes the place after range k for a cut starting exactly at its end, so the 2nd single-byte space of a converted U+3000 got the tab's place (also wrong with_tab_stops places after CONVSPACE). Fixed at the source in data.rs: such a cut starts in the next range (`b > length || (b == length && e > b)`); differs from Java only for non-adjacent ranges.
- 2026-12-22 19:24 after fix: -p core,cobol,semantics,interp,lsp 57/57 binaries ok; parser --test micro_focus 20/20; cli input 46, mf_tabs/format ok; manual_pages 2/2. Golden full running; then -p cobaltite-parser (Koopa comparisons, subtoken change).
- 2026-12-22 19:30 COBALTITE_GOLDEN=full golden (release) 3/3 ok; -p cobaltite-parser 16/16 binaries ok. Committed 274ea0d10 (12 files). target/tmp and target/release deleted on EC2; ec2.md updated, box left up.

- 2026-12-22 19:36 reviewer: delta review of 274ea0d10: CHANGES (minor). subtoken boundary fix OK (old code pushed an inverted range [end+1, end]; new matches subtoken_from; single-range path unchanged). Pre-review fixes in, pages+SHA256 match, docs en/zh/ja, trailer ok. (1) program_area.rs:617 directive pending check `column < last + 2` is 1-based, so column 74 is missed (line 529, 0-based, takes 73 and 74); should be `<= last + 2`, plus a test. (2) program_area.rs:594-611 directive variant refuses 'before other text' in free format too (no `areas` guard), unlike check_kept_spaces (free: literal only) and the docs.
- 2026-12-22 19:40 delta fixes: `<= last + 2` (1-based) and `areas` guard in the directive check. A probe showed the rest of a $SET line after the directive tree (blanks, then the identification area) comes as separate tokens, so a kept space at the end of a directive is carried over (ProgramArea::kept_after_directive, check_kept_after_directive) to the rest of its line. Tests in double_byte_spaces_of_the_source: MF:7 fixed $SET, X in column 74 refused (column 34), 75 not; free-format $SET with U+3000 between words not refused, in a literal refused. Core unit test subtoken_at_the_end_of_a_range (non-adjacent ranges). EC2: check 0 warnings; -p core,cobol 12 binaries + interp --test micro_focus + cli input/mf_tabs: 13/13 ok. Committed 6065c6abc on top. Golden not rerun (core: test only).

## Result
Committed 274ea0d10 and 6065c6abc in t0218-mf-columns-edges, all listed tests green (see log 19:24/19:30/19:40). Also includes the tokens::subtoken range-boundary fix (core). NIST: in the batch.
Files (in the worktree, before the commit): C:/Users/lhttjdr/Workspace/koopa-rs-t0218-mf-columns-edges (12 files, + reference/README.md, reference/SHA256SUMS): crates/cobaltite-core/src/data.rs (Position::column past the end; with_tab_stops keeps line columns, first place, column after last char; Tag::KEPT_DOUBLE_BYTE_SPACES), crates/cobaltite-cobol/src/sources/source_characters.rs (UTF-8: keep and tag), crates/cobaltite-cobol/src/sources/program_area.rs (check_kept_spaces), crates/cobaltite-interp/tests/micro_focus.rs, docs/{,zh/,ja/}{compatibility,evidence}.md. syntax.rs unchanged (fixed at the source).
Behaviour change to note in the merge: MF:7 and below (NODBSPACE default) now refuse, when executing, a UTF-8 source with U+3000 in columns 1-7, in a literal, or before other text of the line; before it was 2 spaces. Comment lines, after `*>`, ID area, trailing: accepted, U+3000 kept. No golden/NIST file expected to change (no U+3000 in the COBOL 85 suite); any golden diff must be explained.
EC2 (worktree t0218-mf-columns-edges), all --locked --no-fail-fast, grep "test result|FAILED|panicked|error:|overflow|signal":
  ec2.sh t0218-mf-columns-edges 'cargo test --locked --no-fail-fast -p cobaltite-core --lib -p cobaltite-cobol'
  ec2.sh t0218-mf-columns-edges 'cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-interp'
  ec2.sh t0218-mf-columns-edges 'cargo test --locked --no-fail-fast -p cobaltite-cli --test input --test mf_tabs --test format -p cobaltite-parser --test micro_focus -p cobaltite-lsp'
  ec2.sh t0218-mf-columns-edges 'COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden'
  ec2.sh t0218-mf-columns-edges 'cargo test --locked -p cobaltite-rules --test manual_pages'
  ec2.sh t0218-mf-columns-edges 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" -A5 | head -60'
NIST in the batch. Then commit, trailer Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>.

## Notes for others

- 2026-12-22 17:45 pm: dispatched (code only, box down).
- 2026-12-22 17:57 grammar-engineer: PM decision point: CONVSPACE in UTF-8 now 3 spaces (one per byte, ◐) instead of 2; alternative would be refusing U+3000 under NODBSPACE in UTF-8 sources. Remaining ~0.3 h: EC2 run + commit.
- 2026-12-22 18:04 grammar-engineer: decision applied (refuse in UTF-8). Remaining ~0.3 h: EC2 run + commit.

- 2026-12-22 17:56 pm: decision: U+3000 under CONVSPACE in UTF-8 refused (no page gives the count); SJIS/EUC stay 2. Past-end column fix kept.

- 2026-12-22 18:09 pm: narrowed (decided in ProgramArea). Pre-build review dispatched. blocked: EC2.

- 2026-12-22 18:14 pm: pre-review: directive-line literal not checked (bug), EXEC SQL col 6 gap, per-line alloc, pages not saved. Sent back.

- 2026-12-22 18:19 pm: four review fixes written (directive lines, EXEC SQL col 6, encoding once, pages saved). blocked: EC2.
- 2026-12-22 19:31 pm: 274ea0d10 verified; delta review dispatched (late core subtoken change).
- 2026-12-22 19:40 pm: 6065c6abc verified (both delta fixes with tests, subtoken boundary test); ready-to-merge for batch 201.
- 2026-12-22 20:33 pm: merged in batch 201, main ba4843f4d pushed.
