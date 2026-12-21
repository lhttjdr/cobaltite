---
id: T0169
title: "Source columns: refuse a character across 6-8 / 72-73 outside EXEC SQL and characters of unknown byte count (MF/IBM/GC); tests for variable format, copybook, SQL INCLUDE"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 32
progress: 75
started: 2026-12-22 05:07
finished:
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0169-straddle-bytes
branch: t0169-straddle-bytes
depends: [T0157]
claims: [crates/cobaltite-cobol/src/{util,sources/program_area,sources/compiler_directives,sources/mod}.rs, crates/cobaltite-parser/src/tokens.rs, crates/cobaltite-parser/src/parser.rs and crates/cobaltite-backend/src/parser.rs (reporting ProgramArea problems), apps/cobaltite-cli/tests/input.rs (new tests), docs/{,zh/,ja/}{input,compatibility,evidence}.md encoding paragraphs]
evidence: [tasks/T0157-euc-kana-count-bytes.md Log 04:42 review findings 1-3, 5]
commits: [b4c4d3869]
updated: 2026-12-22 05:39
---

## Brief

From the T0157 review: (1) a multi-byte character across column 72/73 or 6-8 outside EXEC SQL is silently put in the earlier area (util.rs:172, program_area.rs extract) — refuse it (or find what the manuals say) with a test; (2) characters with unknown byte count (EUC-JP JIS X 0212, U+FFFD) fall back to display width for MF/IBM/GC (util.rs:156-163) — refuse; (3) tests for variable format, byte columns in a copybook and in SQL INCLUDE, a display-width dialect end to end; (5) UTF-16 --encoding: byte_encoding returns Some but counts neither bytes nor docs (util.rs:147) — decide and test. Also list in docs which GC -std values were measured (reviewer measured cobol85, cobol2002, cobol2014, rm, mvs, bs2000, xopen, ibm-strict, mf-strict, rm-strict: all bytes). Golden full at merge.

## Time
- 2026-12-22 05:07 → 05:39 runtime-engineer (32 min)
- 2026-12-22 05:43 → (open) runtime-engineer
- 2026-12-22 05:39 → 05:46 reviewer (7 min, read-only review)
- 2026-12-22 05:52 → (open) researcher (MF search extension)

## Log

- 2026-12-22 pm: created from the T0157 review

- 2026-12-22 05:22 runtime-engineer: started (worktree at 0f708df39 = main 5e2c3fcc1 + ledger commit). Evidence: GC measured (cobc 3.2, -std=default/mf/ibm, local MSYS2): EUC テ split at 72/73 in program text -> cobc error ('X is not defined' / 'continuation character expected'); split at 6/7 -> 'invalid indicator at column 7'; in a comment line at 72/73 -> compiles and runs; -fformat=variable counts bytes too (EUC ｱｱｱ* is a comment line, Shift_JIS not). IBM 6.4 LR SC27-8713-03 p. 58 (Continuation lines): DBCS words and literals with DBCS characters cannot be continued; no page on a character split at 72. MF: HRLHLHDBCS01S015, OC 4.1 prnals (editor only); SOURCE-ENCODING UTF16 (GUID-8D8BB85B) silent on columns. Design: ProgramArea::problems() reported like SourceCharacters problems (error and not executed when executing, else warning): (1) non-blank char across 6|7, 7|8, 72|73 (72 not in comment lines), any dialect; (2) char of unknown byte count before the last area end in a byte dialect; (5) UTF-16 + fixed/variable in a byte dialect refused. Claims extended (both parser.rs for reporting, input.rs tests, docs encoding paragraphs; no running task claims them). Progress 15% (evidence done; code, tests, docs open).

- 2026-12-22 05:29 runtime-engineer: code: ProgramArea::problems/check_columns, util::is_utf16, both parser.rs report them like SourceCharacters problems; tests input.rs byte_columns_in_copybooks_includes_and_variable_format, characters_across_the_end_of_an_area, characters_of_unknown_bytes_in_the_areas, fixed_format_in_utf_16, util utf_16_of_either_byte_order. EC2: check --workspace --tests 0 warnings; -p cobaltite-cobol ok; cli --test input 25/25 (after fixes: COPY/SQL INCLUDE need -I ., RM has no run rules so RM is checked by layout). Progress 55% (code+tests done; wider tests, docs open).

- 2026-12-22 05:35 runtime-engineer: EC2: -p semantics/interp/parser/backend/grammars 70 result lines, 1 failed: parser issues github_30_full_width_characters (Koopa issue 30: U+3000 across 7|8 now gives the straddle warning). Changed that test to expect exactly that warning on the two straddling lines and nothing else (parse still valid, no errors, nothing skipped). Golden full --release 3/3 ok. check 0 warnings; manual_pages 2/2. Docs en/zh/ja: input.md (GC -std list, copybooks/INCLUDE/variable, the three refusals), compatibility.md row, evidence.md#characters-across-the-end-of-an-area. Progress 85%; running -p cobaltite-cli/lsp/backend.

- 2026-12-22 05:39 runtime-engineer: EC2 cli/lsp/backend 42 result lines, 0 failed. Committed b4c4d3869 on t0169-straddle-bytes. target/tmp and release removed, ec2.md line removed. State review. Progress 100% (brief items 1, 2, 3, 5 and the GC -std list done).

- 2026-12-22 05:45 reviewer: review of b4c4d3869 (read-only, no build). Verdict: fix list.
  - BUG program_area.rs:443-444: MF whole-line comments by `*` (or a control char) in column 1 (with_comments_by_sequence_numbers, on for MF by default, GUID-66D06BD6) still get the 6/7 check (ends = [6,7] when comment). A Japanese MF comment `*` + U+3000 + 処 + 理 puts 理 in columns 6-7 and `run` refuses the program though the whole line is comment. When is_starred, skip check_columns. Add a test.
  - Evidence wording (message in check_columns, doc comment of problems): "cobc 3.2 of GnuCOBOL rejects such a line" is given in MF and IBM refusals too; GnuCOBOL is evidence for GC only (rules/evidence.md). Name cobc only for GC dialects; for MF/IBM the refusal stands on the silence of HRLHLHDBCS01S015 / SC27-8713-03 p. 58 plus evidence.md#characters-across-the-end-of-an-area. The MF search covered only VC 11.0 ja and OC 4.1 prnals: record other versions too (SE 4.0 SP2 on amc, VC en), rules/evidence.md steps 1-2.
  - "Every dialect": where Cobaltite uses Koopa widths (ILE, ACU, RM, ..., and UTF-8 sources in MF/IBM/GC) a crossing is one of Cobaltite's own convention; the cited evidence is all about byte-split DBCS codes. Refusing is consistent with "refuse unknown", but docs should say it rests on the convention, not the cited pages. Doubt (pre-existing, outside T0169): MF glossary (column = storage of one DISPLAY char) and IBM p. 809 (byte position) suggest UTF-8 sources count bytes too; today they keep Koopa widths, so a line crossing 72 in bytes runs silently. Suggest a task.
  - Issue-30 test (issues.rs:1259): both changed lines now warn; they put U+3000 in the indicator, whose meaning is unknown, so the warning is defensible. U+3000 across 72|73 (blank either side, same meaning) is refused needlessly: exempt it or record the decision.
  - Tests missing for values: crossing in VARIABLE (6|7, 7|8), TANDEM (1|2), a D line across 72, the warning of a non-executing CLI command, a crossing inside a copybook (file prefix). Doubt: the unknown-byte rule also refuses a char that is last on a short line (`*>` comment, input.rs:983), where no area can change; accepted as strict.
  - Pro*COBOL EXEC SQL: oracle.rs:359 and ProgramArea both refuse the same line of a FIXED block. Make it one message (skip the generic one where Pro*COBOL refuses, the precompiler comments those lines out). Noise in JSON diagnostics, not a wrong result.
  - OK: ASCII sources cannot hit it (is_plain early return, tabs skipped, only width>=2 chars cross), so no golden/NIST false refusals; golden full 3/3 reported. 72 exemption for `*`/`/`/`|`, D and `$` lines checked: right. UTF-16 only in byte dialects, not FREE: right. Docs en/zh/ja, compatibility row (◐ with reason), evidence anchor, CJK spacing, page citations in tests: fine. No vendor-compiler comparison, no Cargo/Java change.

- 2026-12-22 05:51 runtime-engineer: fix round: (1) is_starred lines skip check_columns; (2) messages cite per dialect (ProgramArea::with_dialect from parser tokens.rs/backend parser.rs): MF HRLHLHDBCS01S015, IBM SC27-8713-03 p. 58, GC cobc; Koopa-width cases say 'Cobaltite's own convention'; (5) tests characters_across_* extended (VARIABLE 6|7 7|8, D line, MF starred, U+3000 at 72) + new characters_across_in_copybooks_and_warnings (copybook prefix, check warning, TANDEM 1|2), unknown-bytes last-on-line taken; (6) CompilerDirectives::precompiler_refused_lines + ProgramArea::problems_but: no generic message where Pro*COBOL refuses (multibyte/bytes kinds, same file+line, executing only), test pro_cobol_refuses_a_character_across_an_area_once. Claims extended to compiler_directives.rs, sources/mod.rs, parser tokens.rs. EC2: check (1 unused-mut warning, fixed), cobol ok, cli input 27/27. Docs en/zh/ja input.md + evidence.md updated (convention, exemptions, one message); waiting for researcher's MF search extension. Progress 75%.

## Result

b4c4d3869 on t0169-straddle-bytes (from main 5e2c3fcc1 + ledger commit 0f708df39):
- ProgramArea::problems (crates/cobaltite-cobol/src/sources/program_area.rs, check_columns), reported by both parser.rs like SourceCharacters problems: refused when executing (run/ir/java/compile), a warning otherwise.
  1. A non-blank character (not space/tab; U+3000 counts) across the end of column 6, 7 or 72 in fixed format (72 not in `*`/`/`/`|` comment lines; D lines still checked), 6 or 7 in variable, 1 in TANDEM; every dialect, in the columns Cobaltite counts there. Evidence: MF HRLHLHDBCS01S015, IBM SC27-8713-03 p. 58, cobc 3.2 measured (rejects; compiles as comment line). No page tells the area -> refusal.
  2. Byte dialects: a char of unknown byte count (U+FFFD, JIS X 0212 in EUC-JP, mixed-length duplicates) before the end of the last area (72; 7 in variable and comment lines).
  3. Byte dialects + UTF-16 (util::is_utf16) + fixed/variable: refused once; GUID-8D8BB85B silent on columns; FREE runs.
- Tests: input.rs byte_columns_in_copybooks_includes_and_variable_format (COPY with -I ., Db2 EXEC SQL INCLUDE, VARIABLE for MF/GC, RM by `layout` since RM has no run rules), characters_across_the_end_of_an_area, characters_of_unknown_bytes_in_the_areas, fixed_format_in_utf_16; util.rs utf_16_of_either_byte_order; parser issues github_30_full_width_characters changed to expect exactly the new warning on its two lines where U+3000 crosses column 7 (parse still valid, no errors/skips).
- EC2: check --workspace --tests 0 warnings; -p cobaltite-cobol ok; cli input 25/25; semantics/interp/parser/backend/grammars 70 result lines ok after the issue-30 change; golden full --release 3/3; cli/lsp/backend 42 ok; rules manual_pages 2/2.
- Docs en/zh/ja: input.md (encoding section: GC -std values measured, copybooks/INCLUDE/variable, the three refusals), compatibility.md (row under Source formats), evidence.md#characters-across-the-end-of-an-area.
Open: inside EXEC SQL of Pro*COBOL a straddling character now gets both the Pro*COBOL refusal (oracle.rs) and this one (two messages, both refuse). Pro*COBOL comments out EXEC SQL lines for the compiler, so the second is arguably redundant there; not deduplicated. Merge needs golden full (done on the branch).

## Notes for others
