---
id: T0178
title: Pro*COBOL: EXEC SQL INCLUDE inside a COBOL COPY member is expanded by Cobaltite, though Pro*COBOL never sees it
owner: procobol-engineer
priority: high
size: S
estimate_h: 1
actual_min: 48
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0178-include-in-copy
branch: t0178-include-in-copy
depends: [T0176]
claims: [crates/cobaltite-cobol/src/sources/compiler_directives.rs, crates/cobaltite-rules/src/oracle.rs, crates/cobaltite-grammars/src/dialects.rs, crates/cobaltite-grammars/src/pro_cobol.rs, apps/cobaltite-cli/tests/input.rs, crates/cobaltite-core/src/data.rs, crates/cobaltite-parser/src/preprocessing/sql_include.rs, crates/cobaltite-semantics/src/lib.rs, crates/cobaltite-semantics/src/pro_cobol.rs, docs/input.md, docs/compatibility.md (+zh/ja)]
evidence: [tasks/T0176-procobol-line-rules-include.md Result/Open; Pro*COBOL Programmer's Guide GUID-0499C071 (COPY members are not processed by the precompiler), GUID-807D6563 (INCLUDE)]
commits: [28e0316c6, 8659c5227, efa8d6cbf, 5e02ca3e3 (merge main 6b9ae43a3), 3360f6c20]
updated: 2026-12-22
---

## Brief

Found by T0176 (pre-existing): an `EXEC SQL INCLUDE` written inside a COBOL COPY member is expanded by Cobaltite and its lines are not checked, while Pro*COBOL processes COPY members only at COBOL compile time, after precompilation, so it never sees the INCLUDE (and the EXEC SQL would reach the COBOL compiler unprecompiled). First confirm with the Programmer's Guide (each version in reference/) what happens to EXEC SQL in a COPY member; then refuse it with that page, or execute exactly. Edge inputs: EXEC SQL INCLUDE in COPY, other EXEC SQL in COPY, COPY inside INCLUDE (allowed), nested, COBSQL (MF) where the rules may differ.

## Time

- 2026-12-22 09:48 → 10:02 procobol-engineer (14 min)
- 2026-12-22 10:02 → 10:16 procobol-engineer (14 min, host variables round)
- 2026-12-22 10:18 → 10:25 procobol-engineer (7 min, review fixes)
- 2026-12-22 11:39 → 11:52 procobol-engineer (13 min, scan snapshot round)
- 2026-12-22 10:05 → 10:18 reviewer (13 min, review)

## Log

- 2026-12-22 09:50 guides checked: 9.0 to 26 "Copy statements are not parsed by Pro*COBOL. Therefore, files included with the COPY command should not contain ... embedded SQL statements" (26 2.2.8 GUID-0499C071; 9.0/9.2 2-14; 10.2/11.1 2-10; 12.2 2-11; 19 2-12); 8.1.5/8.1.6 "Copy statements are not supported" (2-14); 8.0.5 "only INCLUDEd files are precompiled" (2-12). No version allows it.
- 2026-12-22 09:52 design: CompilerDirectives::check_precompiler_line now hands over a copybook line (not all-member chain) where an EXEC block starts, with PrecompilerLine/InputLine.in_copybook; rules::oracle::input_line_problems returns EXEC_IN_COPYBOOK for it (refused for run/compile/java/sql/ir, file and line in the message). Token flow unchanged, so no golden. COBSQL: programs refused as a whole today (COBSQL_NOT_YET), out of scope.
- 2026-12-22 09:56 EC2: workspace check 0 warnings; rules oracle 9/9; cli input 31/32 (mock had no answer for COMMIT in the member case; switched to WHENEVER) → 9/9 pro_cobol.
- 2026-12-22 10:00 EC2: check 0 warnings; rules lib 36/36, manual_pages 2/2, cobol lib 12/12, grammars pro_cobol 1/1, cli input 32/32, interp sql 116/116. Commit 28e0316c6.

- 2026-12-22 10:03 PM asked to close the host-variable open point. Versions: same sentence 9.0-26; 8.1.x "not supported"; 8.0.5 "only INCLUDEd files are precompiled"; DECLARE_SECTION does not change it (the precompiler never reads the entry).
- 2026-12-22 10:13 EC2: check 0 warnings; core+parser+semantics+interp 64 binaries 1300/0; cli input 33/33; copybooks 5/5; manual_pages 2/2; golden full release 3/3. Commit 8659c5227.
- 2026-12-22 10:24 review fixes: pages 2-11 for 12.2 to 23 (footers checked); EXEC in an inactive $IF branch of a copybook no longer refused (conditions.is_active in check_precompiler_line), tested both branches with --dialect MF; host-variable positives assert output; docs wording of "copybooks not checked" (en/zh/ja). EC2: workspace check 0 warnings, cli input 33/33, rules lib 36, manual_pages 2, cobol lib 12. Commit efa8d6cbf.

- 2026-12-22 10:18 review (reviewer, read-only, eb6356e71...8659c5227): wording verified in reference/oracle PDFs (26 GUID-0499C071; 9.0/9.2 2-14; 10.2/11.1 2-10; 12.2 2-11; 8.1.5/8.1.6 2-14; 8.0.5 2-12). Fix: 19 is 2-11, not 2-12 (oracle.rs:262, docs/input.md:1248, zh/ja input.md:923). Minor: EXEC SQL in an inactive $IF branch of a copybook is refused (check runs before conditions; the compiler would drop it). in_copybook, Replaced::copybook, host-variable check (resolved refs only, up/down chain), constructors, no-oracle path OK. Verdict: pass after the page fix.

- 2026-12-22 11:50 scan round: merged 6b9ae43a3 (conflict in input.rs, both sides kept; first resolution left a ======= line because $| was read as a Perl variable, amended before any push); corpus members variant; check.txt diff +16 refusal lines only. EC2: workspace check 0 warnings; cli scan 3/3, input 39/39, copybooks 5/5, format_corpus 1/1; interp sql 116/116; rules all green; semantics 198/0; parser 298/0; core 35/0. Commits 5e02ca3e3, 3360f6c20.

## Result

- Commit 28e0316c6 in t0178-include-in-copy (on eb6356e71): EXEC SQL/ORACLE/TOOLS/IAF in a copybook of COPY (also COPY in an INCLUDE member, EXEC and SQL on two lines) refused with "<copybook>: line n: not supported: EXEC SQL in a copybook of COPY, which Pro*COBOL does not read ... GUID-0499C071 ..."; comment/literal mentions and EXEC SQL in INCLUDE members still run; without --sql oracle unchanged.
- Tests: rules `exec_sql_in_a_copybook_of_copy`, cli input `pro_cobol_exec_sql_in_a_copybook_of_copy`.
- Docs: input.md (anchor procobol-exec-sql-in-copy) and compatibility.md note ¹⁷, en/zh/ja. Version cell stays ◐ ¹⁷.
- Round 2 (PM 10:01), commit 8659c5227: host variables used in SQL (also indicators, groups with a COPY sub-item, copybook in an INCLUDE member, DECLARE_SECTION=YES/NO) whose entry is in a COPY copybook refused with copybook path and line (semantics pro_cobol::refuse_host_variables_in_copybooks; core Replaced.by_precompiler set by SqlInclude). Items of a copybook not used in SQL and declarations in INCLUDE members stay accepted. Test cli input `pro_cobol_host_variables_in_a_copybook_of_copy`.
- Review fixes, commit efa8d6cbf: inactive $IF branches of copybooks not refused; pages corrected; positives assert output.
- Scan round (batch 197 had dropped T0178: 8659c5227 added refusals to tests/scan/check.txt): merged main 6b9ae43a3 (5e02ca3e3; input.rs conflict resolved as the union of both sides, fn-name lists compared). corpus.rs got write_corpus_with(.., members): records as members Rnn<tag>.cob of EXEC SQL INCLUDE, one COPY kept (PGM0000 T0, REC04); write_corpus unchanged, so format_corpus/parse_speed corpora unchanged. check.txt: +16 lines, all host-variable refusals of PGM0000, nothing else; scan.rs pins one of them (3360f6c20).
- INCLUDE vs COPY is now told twice: Replaced.by_precompiler / Replaced::copybook (T0178, token chain, also COPY nested in an INCLUDE member) and T0163 semantics/cobsql.rs copybooks() via Tree::copybook paths (file paths of applied COPY). Not unified: it would change T0163 behaviour for a file both COPYed and INCLUDEd and for nesting; a follow-up could switch cobsql.rs copied() to token.replaced().and_then(Replaced::copybook).
- Open: check/lint do not report the refusal (as for the other line rules); COBSQL when it is supported.

## Notes for others

- 2026-12-22 11:10 PM: dropped from batch 197: the host-variable refusal (8659c5227) adds 1073 refusal lines to apps/cobaltite-cli/tests/scan/check.txt (check_of_a_repository_is_the_same_with_any_number_of_threads). PM decision: change the scan corpus generator to declare host variables via EXEC SQL INCLUDE (the corpus should be valid Pro*COBOL per GUID-0499C071), keep one COPY case to pin the refusal; then rerun scan. Red merge kept on EC2-side branch merge-197-with-t0178 for reference. Next round, merged with T0181.
