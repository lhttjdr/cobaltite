---
id: T0215
title: MF tab stops counted in bytes after multibyte characters (with_tab_stops)
owner: grammar-engineer
priority: 1
size: S
estimate_h: 0.6
actual_min: 24
progress: 100
started: 2026-12-22 15:47
state: merged
worktree: ../koopa-rs-t0215-mf-tab-bytes
branch: t0215-mf-tab-bytes
depends: []
claims: [crates/cobaltite-core/src/data.rs (with_tab_stops ~822), tests of it, docs input.md/compatibility.md tab paragraph]
evidence: [HRCDRHCDIRCH (columns are bytes, FLAGEUC), HRCDRHCDIRCE (SOURCETABSTOP), T0208 Notes]
commits: [ff7065dc4]
updated: 2026-12-22
finished: 2026-12-22 16:59
---

## Brief
From T0208 (tasks/T0208-mf-sourcetabstop-everywhere.md, Open): `with_tab_stops` (crates/cobaltite-core/src/data.rs:822) counts every non-tab character as one column. With MF the columns of fixed/variable format are bytes of the source code page (HRCDRHCDIRCH; docs/compatibility.md "The columns of fixed and variable format count bytes"), so a tab after a Shift JIS/EUC character stops at the wrong column and ProgramArea cuts areas wrongly. Check SOURCETABSTOP's page (HRCDRHCDIRCE) for whether tab stops count bytes; if a page settles it, count in bytes of the --encoding code page; if not, refuse a tab after a multibyte character on the same line with the pages searched (record in docs/evidence.md). Same question for IBM/GC where columns are bytes (input.md "The encoding of the source"). Tests name pages; docs en/zh/ja. Golden full + -p cobaltite-semantics -p cobaltite-interp needed at test time (core change). Downstream production sources are Japanese MF on UNIX, so this matters.

## Time
- 2026-12-22 15:47 → 16:02 grammar-engineer (15 min)
- 2026-12-22 16:50 → 16:59 grammar-engineer (9 min)

## Log
- 2026-12-22 15:47 grammar-engineer: started; read brief, T0208 notes/claims (T0208 owns parser/tokens.rs, dialects.rs, compatibility SOURCETABSTOP bullet after line 3651); box down, code only.
- 2026-12-22 15:50 grammar-engineer: evidence. HRCDRHCDIRCE (VC 11.0/8.0 ja local; VC 8.0 en fetched from docs-be API, saved reference/micro-focus/t0215/vc80-en-HRCDRHCDIRCE.html): "advances n spaces to ... the next specified tab position", no unit. Columns are bytes (HRCDRHCDIRCH, HRLHLHINTR01U999); tabs expanded before areas (Upgrading VC for VS 10.0 p.15, GUID-66D06BD6). No page says bytes of tabs outright -> indirect (◐), same grade as the column unit itself. Local search SE 4.0 SP2, OC 4.1, NX 5.1 WS1, VC 11/12 en for tab stop/position/character: nothing on tabs after DBCS. IBM 6.4 LR/PG and Linux x86 1.2 LR/PG: no tab rule (only code page tables).
- 2026-12-22 15:53 grammar-engineer: GC measured, cobc 3.2 -std=default/mf/ibm: DISPLAY "あ"(UTF-8)+40 sp+TAB+"B" -> B ignored (stop 72 by bytes, 64 by chars); "ああ" Shift_JIS same; ASCII control "a" -> aB. GC/IBM already count bytes in ProgramArea (column_after with encoding); only the MF path (SourceCharacters -> with_tab_stops) counted chars.
- 2026-12-22 15:58 grammar-engineer: fix: with_tab_stops(line, every, columns_of: impl Fn(char)->usize); stops and the columns of the places advance by columns_of for non-tabs; start column = first place's column(). Caller SourceCharacters (crates/cobaltite-cobol/src/sources/source_characters.rs, unclaimed by others) passes util::source_columns with byte_encoding(). Tests: core unit tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce; cli input.rs tab_stops_count_bytes_of_the_encoding (MF/IBM/GC x Shift_JIS/EUC-JP/UTF-8; old code puts DISPLAY 'B' across 72 for MF).
- 2026-12-22 16:02 grammar-engineer: docs en/zh/ja: compatibility.md (state row "Columns ... more than one byte", SOURCETABSTOP bullet after line 3649, away from T0208's hunk), input.md (encoding list), evidence.md (#mf-tab-stops-in-bytes); reference/README.md row + SHA256SUMS line. progress 80 = code+tests+docs done; EC2 run and commit left. Not built (box down).

- 2026-12-22 16:12 reviewer: pre-build review OK to build. Only caller of with_tab_stops is SourceCharacters (MF-only Tabs::Stops); byte widths via encoded_length (SJIS kana 1, EUC kana 2, UTF-8 len_utf8); IBM/GC unchanged and pinned; unit and cli tests fail on old code (MF DISPLAY 'B' at 64-74); cobc cited only for GC; docs en/zh/ja, CJK spacing, evidence anchor, README row ok, SHA256 matches. Doubts, pre-existing: Position::column falls back to position_in_line past the last place (syntax.rs spaces_after offset_by(1)); CONVSPACE counts U+3000 as 2 in UTF-8.

- 2026-12-22 16:59 grammar-engineer: EC2 green (PM decided bytes ◐): core lib 26/26 (incl. new test), cobol, cli input 46/46 + mf_tabs 3/3 + format 35/35, parser micro_focus 20/20, lsp, manual_pages 2/2, golden full 4 tsv 0 differ (cobol85 510/510, cobol85_pp 459/459), semantics+interp 43/43 binaries ok, check --workspace --tests 0 warnings. Committed ff7065dc4; target/tmp and target/release deleted. progress 100.

## Result
Committed ff7065dc4 in t0215-mf-tab-bytes (all tests green, see last log line). Earlier notes below are from before the run.
Not built, not committed (box down, not approved). Worktree C:/Users/lhttjdr/Workspace/koopa-rs-t0215-mf-tab-bytes, uncommitted files:
- crates/cobaltite-core/src/data.rs: tokens::with_tab_stops takes `columns_of`; unit test tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce.
- crates/cobaltite-cobol/src/sources/source_characters.rs: passes bytes of --encoding (util::source_columns + byte_encoding); Tabs::Stops doc.
- apps/cobaltite-cli/tests/input.rs: tab_stops_count_bytes_of_the_encoding.
- docs/{,zh/,ja/}{compatibility,input,evidence}.md; reference/README.md, reference/SHA256SUMS (page saved in main checkout reference/micro-focus/t0215/, gitignored as usual).
Decision taken: bytes, on indirect evidence (◐), not a refusal: the tab position is a column and MF columns are bytes; counting chars would put stops on another scale than the areas. PM may overrule (then refuse instead).
EC2 (worktree t0215-mf-tab-bytes), all --locked --no-fail-fast, grep "test result|FAILED|panicked|error:|overflow|signal":
  ec2.sh t0215-mf-tab-bytes 'cargo test --locked --no-fail-fast -p cobaltite-core --lib tab_stops -p cobaltite-cobol'
  ec2.sh t0215-mf-tab-bytes 'cargo test --locked --no-fail-fast -p cobaltite-cli --test input --test mf_tabs --test format -p cobaltite-parser --test micro_focus -p cobaltite-lsp'
  ec2.sh t0215-mf-tab-bytes 'COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden'
  ec2.sh t0215-mf-tab-bytes 'cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-interp'
  ec2.sh t0215-mf-tab-bytes 'cargo test --locked -p cobaltite-rules --test manual_pages'
  ec2.sh t0215-mf-tab-bytes 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" -A5 | head -60'
Then commit, trailer Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>.

## Notes for others
- PM: decision point: bytes on indirect evidence (◐) vs refusal; see Result. Merge with T0208: no shared files; both touch the SOURCETABSTOP list of compatibility.md (T0215 after line 3649, T0208 after 3651), should merge cleanly.

- 2026-12-22 16:03 pm: decision: count bytes (tab position = column; MF columns are bytes, HRCDRHCDIRCH), graded ◐ as written. Pre-build review dispatched. blocked: EC2.

- 2026-12-22 16:06 pm: pre-build review OK. Two pre-existing doubts -> T0218.

- 2026-12-22 16:50 pm: box up (approved); EC2 tests + commit, target 17:40.

- 2026-12-22 16:59 pm: ff7065dc4 verified, tests green incl. golden full; pre-review covered -> ready-to-merge.

- 2026-12-22 17:50 pm: merged in batch 200 (main 6b0d4db83, pushed).
