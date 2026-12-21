---
id: T0169
title: "Source columns: refuse a character across 6-8 / 72-73 outside EXEC SQL and characters of unknown byte count (MF/IBM/GC); tests for variable format, copybook, SQL INCLUDE"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 63
progress: 100
started: 2026-12-22 05:07
finished: 2026-12-22 06:31
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0169-straddle-bytes
branch: t0169-straddle-bytes
depends: [T0157]
claims: [crates/cobaltite-cobol/src/{util,sources/program_area,sources/compiler_directives,sources/mod}.rs, crates/cobaltite-parser/src/tokens.rs, crates/cobaltite-parser/src/parser.rs and crates/cobaltite-backend/src/parser.rs (reporting ProgramArea problems), apps/cobaltite-cli/tests/input.rs (new tests), docs/{,zh/,ja/}{input,compatibility,evidence}.md encoding paragraphs]
evidence: [tasks/T0157-euc-kana-count-bytes.md Log 04:42 review findings 1-3, 5]
commits: [b4c4d3869, 82e2ed2da, a9f3bcb35, f02a8cd6b]
updated: 2026-12-22 06:31
---

## Brief

From the T0157 review: (1) a multi-byte character across column 72/73 or 6-8 outside EXEC SQL is silently put in the earlier area (util.rs:172, program_area.rs extract) — refuse it (or find what the manuals say) with a test; (2) characters with unknown byte count (EUC-JP JIS X 0212, U+FFFD) fall back to display width for MF/IBM/GC (util.rs:156-163) — refuse; (3) tests for variable format, byte columns in a copybook and in SQL INCLUDE, a display-width dialect end to end; (5) UTF-16 --encoding: byte_encoding returns Some but counts neither bytes nor docs (util.rs:147) — decide and test. Also list in docs which GC -std values were measured (reviewer measured cobol85, cobol2002, cobol2014, rm, mvs, bs2000, xopen, ibm-strict, mf-strict, rm-strict: all bytes). Golden full at merge.

## Time
- 2026-12-22 05:07 → 05:39 runtime-engineer (32 min)
- 2026-12-22 05:43 → 06:00 runtime-engineer (17 min)
- 2026-12-22 06:14 → 06:22 runtime-engineer (8 min; 06:00-06:14 waiting for the researcher, not counted)
- 2026-12-22 06:25 → 06:31 runtime-engineer (6 min)
- 2026-12-22 05:39 → 05:46 reviewer (7 min, read-only review)
- 2026-12-22 06:23 → 06:32 reviewer (9 min, re-review)
- 2026-12-22 06:31 → 06:37 reviewer (6 min, last check)
- 2026-12-22 05:52 → 06:13 researcher (21 min, MF search extension)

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

- 2026-12-22 06:13 researcher: MF search extension done (see "## MF search extension"): MF silent on straddle/unknown bytes/UTF-16 columns across SE 4.0 SP2, VC 10-12 en, ED 2.1 en, VC/ED ja, NX 4.0, VC 12 messages; IBM SC27-8713-03 p. 48/117/12/58 forbid DBCS strings leaving a line. 3 message JSON added to reference/micro-focus/t0169 (main checkout, uncommitted).

- 2026-12-22 06:22 runtime-engineer: fix round done. 82e2ed2da (review fixes) and a9f3bcb35 (MF search folded into evidence/input en/zh/ja, messages and test comments cite HRLHLHDBCS01S015, lhdbcs01.htm, COBCH0570 qfg1742953180060 for MF, SC27-8713-03 pp. 12/48/58/117 for IBM, qEqyn_rdUHZxTI1S~ofKyA, ErOIdWdzdhiEX9h8JCbgXw; reference registration patch applied). EC2: check 0 warnings; cli input 27/27; -p cobol/semantics/interp/parser/backend/grammars 77 result lines ok; golden full --release 3/3; manual_pages 2/2. target/tmp, release removed; ec2.md line removed. State review.

- 2026-12-22 06:31 reviewer: re-review of 82e2ed2da, a9f3bcb35 (read-only). Items 1-6 of 05:45 done: starred MF lines skip check_columns (test `*`+U+3000+処理); per-dialect evidence via with_dialect, cobc only for GC (test asserts it); MF search folded into evidence.md/input.md en/zh/ja; display-width convention stated in docs and message; tests VARIABLE 6|7 7|8, TANDEM 1|2, D line, copybook (file prefix), `check` warning; Pro*COBOL single message via precompiler_refused_lines/problems_but (keyed resource+line+kind; oracle.rs kind `bytes` exists at line 317). Reference: README row + 3 SHA256SUMS lines match the files in the main checkout's reference/micro-focus/t0169 (gitignored, as usual). zh/ja anchors to COMP5 headings resolve. Bound for unknown-length char: `start + 4 <= last` is right (char ends at column start+n, n<=4); a literal with such a char is refused elsewhere (util.rs source_columns doc), so the trailing blanks of a continued literal are not at stake.
  - BUG (wrong result) program_area.rs, U+3000 exemption at 72 ("blank on both sides"): false inside an open alphanumeric or national literal continued on a `-` line. Fixed format takes the literal up to column 72, so with bytes the compiler would keep one byte of the DBCS space (X'A1' in EUC, X'81' in Shift_JIS) or neither; Cobaltite puts all of U+3000 in the literal and executes. Example: `MOVE 'ＡＢ` padded so U+3000 is at 72-73, next line `-    'ＣＤ'.`. Fix: exempt only when no literal is open at column 72 (no odd quote in the program text and not a continuation line), else refuse; add the literal case to the test.
  - Minor: dedup only when executing, so `check` still prints both warnings for a Pro*COBOL EXEC SQL line; the 4-byte bound has no test at its edge (start = 68 vs 69).

- 2026-12-22 06:31 runtime-engineer: last fix f02a8cd6b: U+3000 across 72 exempt only with no literal open (quote tracking in program text up to *>, not on a '-' continuation line); check prints Pro*COBOL's message instead of the generic one (RefusedLine.text, problems_but(refused, executing)); tests: open literal + continuation line, unknown char at column 69 taken / 70 refused, check of the Pro*COBOL line. EC2: check 0 warnings, -p cobaltite-cobol ok, cli input 27/27, parser+backend ok. Golden not rerun (only this check changed). State review.

- 2026-12-22 06:36 reviewer: check of f02a8cd6b (read-only). Pass. Quote tracking (program_area.rs check_columns) cannot exempt wrongly: the other quote inside a literal is ignored (open = Some(d) closes only on d); doubled quotes toggle twice, so the state after `'IT''S'` is right; a literal from an earlier line can only go on via a `-` line, which never exempts, and a line leaving one open refuses; `*>` counts only outside a literal; a closing quote past 72 is not seen, so the literal stays open and it refuses (conservative); trail bytes of Shift_JIS, EUC, GBK are never X'22'/X'27'. Apostrophes in comment-entries refuse, never exempt. `check`: precompiler_problems are printed only when executing (parser.rs:544, backend parser.rs:245), so check gets exactly r.text once (deduplicated in problems_but); test asserts the generic text is absent. Minor: RefusedLine.text is `line n:` without the copybook name, unlike AreaProblem. Bound test: edge(69) taken, edge(70) refused, matches `start + 4 <= 72`.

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

Fix round (82e2ed2da, a9f3bcb35 on top of b4c4d3869):
- MF whole-line comments (`*`/control char in column 1, GUID-66D06BD6) skip the check; U+3000 across 72 taken; an unknown-byte char followed only by blanks and ending (at most 4 bytes) before the last area taken.
- Messages per dialect (ProgramArea::with_dialect, set in parser tokens.rs and backend parser.rs): MF HRLHLHDBCS01S015 + lhdbcs01.htm + COBCH0570 and the silence; IBM SC27-8713-03 pp. 12, 48, 58, 117; cobc only for GC; display-width cases say they rest on Cobaltite's convention.
- Pro*COBOL: CompilerDirectives::precompiler_refused_lines + ProgramArea::problems_but drop the generic message on a line Pro*COBOL refuses (kinds multibyte/bytes, same file and line, when executing).
- Tests: characters_across_the_end_of_an_area (VARIABLE 6|7 7|8, D line at 72, MF `*` line, U+3000 at 72, per-dialect evidence, no cobc for MF/IBM), characters_across_in_copybooks_and_warnings (copybook prefix, `check` warning, TANDEM 1|2), pro_cobol_refuses_a_character_across_an_area_once, characters_of_unknown_bytes_in_the_areas (last on a short line taken).
- Docs en/zh/ja: input.md (convention for display-width dialects, exemptions, one Pro*COBOL message, MF/IBM pages), evidence.md (MF search record from the researcher, IBM pages); reference/README.md row + 3 SHA256SUMS lines for reference/micro-focus/t0169.
- Tests: check 0 warnings; cli input 27/27; cobol/semantics/interp/parser/backend/grammars 77 ok; golden full 3/3; manual_pages 2/2.
Open: UTF-8 byte columns in MF/IBM/GC -> T0172 (not this task).
- Last fix f02a8cd6b: U+3000 at 72 only outside an open literal and not on a continuation line; check gives Pro*COBOL's message for those lines; 4-byte edge test (69 taken, 70 refused).

## Notes for others

## MF search extension

2026-12-22 05:52-06:12, researcher (read-only for code/docs; reference/ rows added in the main checkout, uncommitted). Searched no vendor compiler.

### Conclusion

1. **Micro Focus is silent** on a character across 6|7, 7|8 or 72|73 in program text, on characters of unknown byte length there, and on the columns of a UTF-16 source. Searched: SE 4.0 SP2 (English LR and DBCS chapters, Japanese LR/Additional Topics/Programmer's Guide/Error Messages/directives), VC 10-12 and ED 2.1 in English, VC/ED 3.0-11.0 in Japanese, NX 4.0 (Wayback), OC 4.1 and SE 2.0, and the VC/ED 12.0 message bundle (1939 COBCH titles). The refusal stays a refusal for MF; cite the silence, not cobc.
2. **What MF does say** (only partial; usable as support, not as the answer):
   - A DBCS character is two bytes = two character positions, so fixed-format columns are byte columns: SE 4.0 SP2 LR `lhintr.htm` (Free Format) "250 single-byte or 125 double-byte characters"; VC 11.0 en Variable Format `ErOIdWdzdhiEX9h8JCbgXw` same sentence; COBCH1008 (`kqb1742953214043`) "All Double Byte Character Set (DBCS) symbols are two bytes (two characters) long."
   - Keeping the two bytes together is the programmer's job, for data and literals: SE 4.0 SP2 `lhdbcs01.htm` and `lhedbc01.htm` (Mixed Data Items / Mixed Literals), ED 2.1 en `HRLHLHDBCS01S011`/`S015`, ja `HRLHLHDBCS01S015` (VC/ED 3.0-11.0): "It is the programmer's responsibility to ensure that the two halves of a DBCS code do not get separated."
   - DBCS literals and N literals cannot be continued: ED 2.1 en `HRLHLHDBCS01S013` "It cannot be continued across lines."; `HRLHLHDBCS01S012` "can not be split over two lines"; SE 4.0 SP2 `lhdbcs01.htm` same.
   - The compiler checks DBCS room in area B: COBCH0570 (`qfg1742953180060`; SE 4.0 SP2 ja `classic/emsynt.htm` 0570) "You do not have sufficient space in area B for SO/SI characters to be inserted for the DBCS items. If the source program is ported to an environment requiring SO/SI characters the source line might become corrupted." Shows area B is counted in bytes up to column 72; says nothing about a character crossing it.
   - Column 7: COBCH1001 (`soh1742953213426`; SE 4.0 SP2 ja emsynt 1001) "Your COBOL system cannot interpret the character in column 7, and has treated it as a space." This is about a whole character in column 7; it does not say what a half character is. Do not use it to accept a straddle.
   - Editor only: OC 4.1 and SE 2.0 `prnals.htm` "Editor - You cannot split DBCS characters across margin boundaries."; SE 4.0 SP2 ja `classic/prnals.htm` "Editor − 2 バイト文字を行末を挟んで分割することはできません。" (the editor, not the compiler).
   - UTF-16 / UTF-8: VC 11.0 and 12.0 en Free Format (`XXEVosWDQ2d60fSqs5d3mw`, `qEqyn_rdUHZxTI1S~ofKyA`) "restricts the maximum length of a source line to 256 bytes of source when represented in UTF8 encoding". This is the only MF statement that measures a Unicode source line, and it measures UTF-8 bytes, for FREE format only. Fixed/variable columns of a UTF-16 source: no page (SOURCE-ENCODING GUID-8D8BB85B VC 3.0-11.0 silent). Keeps T0169 item 3 (refuse UTF-16 + fixed/variable); it would also support the reviewer's doubt that UTF-8 sources count bytes (separate task).
   - Glossary VC 12.0 en `UlZubuEfG3a7MzmmzMWEYg`: "fixed format source A source format in which each COBOL source line consists of 80 characters"; "character position The amount of physical storage required to store a single standard data format character described as USAGE IS DISPLAY." (byte reading).
3. **IBM Enterprise COBOL 6.4 LR SC27-8713-03** forbids a DBCS string from leaving its line, which covers column 72 (the line's program text ends there), but gives no message or behaviour:
   - p. 48 (Comments): "The embedding of DBCS characters in a comment line must be done on a line-by-line basis. Words containing those characters cannot be continued to a following line."
   - p. 117 (Comment-entries): "When a comment-entry that is contained on multiple lines uses DBCS characters, shift-out and shift-in characters must be paired on a line."
   - p. 12 (DBCS user-defined words): "Words formed with DBCS characters cannot be continued across lines."; p. 40/44: a literal with DBCS characters cannot be continued; p. 58 (Continuation of alphanumeric and national literals) "can be continued only when there are no DBCS characters in the content of the literal."
   - Programming Guide 6.4 and 4.2: only data-level splitting ("Avoid operations that might split a multibyte character"; XML parser segments), nothing on source columns.
   - So for IBM a DBCS string crossing column 72 breaks a stated rule (SO/SI not paired within the line, or a DBCS word/literal continued): refusing is grounded on p. 48, 117, 12, 58; what the compiler does is unstated.

### Tests that should pin this

- `characters_across_the_end_of_an_area` (input.rs): its comment should name, for MF: HRLHLHDBCS01S015 (two halves) + SE 4.0 SP2 lhdbcs01.htm + COBCH0570 `qfg1742953180060` and "no page on a character across a column: evidence.md#characters-across-the-end-of-an-area"; for IBM: SC27-8713-03 p. 48, p. 117, p. 58; cobc only in the GC case.
- `fixed_format_in_utf_16`: GUID-8D8BB85B (silent) and VC 12.0 Free Format `qEqyn_rdUHZxTI1S~ofKyA` (UTF-8 byte measure, FREE only), FREE still runs.
- A byte-column test for MF variable format may name `ErOIdWdzdhiEX9h8JCbgXw` (125 double-byte characters).
- `manual_pages` needs a test naming every new page ID cited in docs (qfg1742953180060, soh1742953213426 only if cited, ErOIdWdzdhiEX9h8JCbgXw, qEqyn_rdUHZxTI1S~ofKyA).

### Search record (for docs/evidence.md), 2026-12-22

- Local `reference/micro-focus/`: grep of all 43927 .html + 9193 .htm for DBCS/double-byte/multi-byte/UTF near column 72/73/7/8, margin R, area B; for split/straddle/cross + column/margin; Japanese 2 バイト/DBCS/全角/日本語 near 72 桁/7 桁目/カラム/列/領域 B. Only hits: the editor note (OC 4.1, SE 2.0 prnals.htm) and the line-length sentences above.
- SE 4.0 SP2 (local copy of the amc mirror `https://www.amc.rocketsoftware.co.jp/manuals/SE40SP2/`): English `lhintr.htm`, `lhdbcs01.htm`, `lhedbc01.htm`, `lhglos01.htm`: silent on straddling. Japanese (CP932) `classic/` 895 pages converted and grepped: `atdbcs.htm`, `atedbc.htm` (two halves), `prnals.htm` (editor), `emsynt.htm` (messages 0004, 0570, 0717, 0718, 1001, 1008, 1048: no split message), `cyadir.htm` (DBCS, DBCSSOSI, DBCHECK, NCHAR, SOURCEFORMAT entries: silent on columns).
- VC 12.0 / 11.0 / 10.0 en, ED 12.0 en (local): Source Format pages `VRvo1vP6nBgcvQF_SDO65A`, `hDrIghe8eoQbbYdkD352SA`, `Z51KXvriH2AzFlWb1sNDDg`, `D6XoYVyaifhU7kvFj5Ke4Q`, `Ktk3TfS4OK2hff5Kl6M0Iw`, `ErOIdWdzdhiEX9h8JCbgXw`, `XXEVosWDQ2d60fSqs5d3mw`, Continuation of Lines `T7mCy8tjreKqZeLecgKgUg`, glossary, UTF-8 Literals `embiVkXp2eYHNBn35gOp7w`: silent on straddling; no page on UTF-16 source columns.
- ED 2.1 en `HRLHLHDBCS01*.html` (16 pages): two halves, no continuation; nothing on columns.
- VC/ED 3.0-11.0 ja: `HRLHLHDBCS01*`, SOURCE-ENCODING `GUID-8D8BB85B`, RUNTIME-ENCODING `GUID-12D27CD2`, directive pages with 7 桁/72 列 (HRCDRHCDIR0X, 2S, 9J), `HRLHLHINTR01U904`: silent.
- VC/ED 12.0 messages (`docs-be.rocketsoftware.com/api/bundle/vcedmessages_rg_120/page/<id>.html`, toc.json 1939 COBCH titles plus all other titles grepped for split/column/half/encoding/UTF): fetched COBCH0004 `hyj1742953140619`, 0010 `fon1742953140962`, 0570 `qfg1742953180060`, 0706 `wve1742953190211`, 0717 `gbs1742953190993`, 0797 `fis1742953196469`, 1001 `soh1742953213426`, 1008 `kqb1742953214043`, 1048 `oki1742953217538`: none about a character split by a column.
- NX 4.0 `atdbcs.htm` via Wayback (`https://web.archive.org/web/20041119164413id_/http://supportline.microfocus.com:80/documentation/books/nx40/atdbcs.htm`, 200): same text as SE 4.0 SP2 lhdbcs01. `www.microfocus.com/documentation/net-express/nx31books/atdbcs.htm` and `atedbc.htm`: 404 (2026-12-22). CDX lists atdbcs.htm also for mx25sp1, mx30, nx31sp1, ocds4140, ocds42, sx2011sp1, sx22sp1 (same chapter; not fetched).
- VC 9.0 "Specifying character encoding" `GUID-B456C3FA-E471-4D9F-94BA-FB98E7737669`: microfocus.com 444, Wayback 404, amc VC80/VC90/VC110 404 (IDE project setting page; not expected to define columns).
- Web search (2026-12-22): "Visual COBOL SOURCE-ENCODING directive UTF16 source fixed format columns", "Micro Focus COBOL DBCS character column 72 split fixed format source", "docs.rocketsoftware.com Visual COBOL 12.0 SOURCE-ENCODING UTF16": only the pages above plus a community thread (not a manual).
- IBM: Enterprise COBOL 6.4 LR SC27-8713-03, 6.4 Programming Guide, 4.2 Programming Guide (local PDFs, pdftotext): quoted above; no rule naming column 72 for a DBCS character, no message.

### Downloaded

- `reference/micro-focus/t0169/msg12-qfg1742953180060.json` (COBCH0570), `msg12-soh1742953213426.json` (COBCH1001), `msg12-kqb1742953214043.json` (COBCH1008); README row after the t0154 messages row; 3 SHA256SUMS lines (file kept sorted). In the main checkout, uncommitted.
