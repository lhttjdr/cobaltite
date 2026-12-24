---
id: T0411
title: "Core: a lone LF in a CRLF file is not its own line (sticky line endings) — wrong line numbers, maybe merged comment lines"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0411-mixed-line-endings
branch: t0411-mixed-line-endings
depends: none
claims: crates/cobaltite-core/src/sources/line_endings.rs and its tests; positions consumers only if needed (state them in the Log first)
---

## Brief

Found by T0407 (tasks/T0407-diag-line-after-copy.md, "Notes for others"): core keeps the first line ending it sees (Koopa behaviour), so in a CRLF file a line ended by a lone LF is not counted as a line; later lines are reported one short, and a comment line may be merged with the next (not yet verified). Source files moved between Windows and UNIX often mix endings. Goal: every line terminator the vendor treats as one ends a line, so line numbers, comment handling and fixed-format columns are right in mixed files. Evidence: what MF (2.3 / later) says about record terminators in source (LF, CR LF; CR alone?) and what ISO says; cite pages, refuse what no page settles under the unspecified policy if needed. Tests: a mixed-ending program whose diagnostic lines and comment lines are right, through check/run/--json. Core change → also COBALTITE_GOLDEN=full golden and -p cobaltite-semantics -p cobaltite-interp; any Koopa-comparison test that relied on the sticky behaviour must be understood, not weakened. Docs if behaviour is documented (en/zh/ja). EC2: ec2.sh t0411-mixed-line-endings '<cmd>' (box up, approved). Commit green with trailer; summary-format report.

## Time

- 2026-12-25 02:04 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from T0407 Notes; dispatched.
- 2026-12-25 02:30 evidence: ISO FCD 1989:2001 §6 rule 1c "implementor shall specify the meaning of lines"; MF SE 4.0 SP2 classic/fhcnfg.htm 6.3.1 (L2) and OC 4.1 fhmisc.htm 12.2.2: LF (x"0A") is the record terminator on all environments by default since V3.1 (before: CR on DOS); SE 2.0/4.0 SP2 fhfile.htm line sequential "designed to read source or text files", UNIX and Windows files read on either. GnuCOBOL 3.2 measured locally (-fsyntax-only): LF and CRLF end a line in either kind of file; a lone CR does not (CR-only file = 1 line; lone CR after a comment line merges the next line into the comment). No Koopa test input has mixed endings (scanned ../koopa/testsuite, testdata, tracked files; only tools/golden/inputs, which use explicit modes).
- 2026-12-25 02:35 plan: COBOL source endings = CRLF, LF, not sticky. Extra paths (consumers): core util.rs place_bad_bytes (lone CR no longer a line), parser bad_bytes.rs char_indexes, api types.rs ParserSettings defaults ("13-10,10", sticky false), backend session.rs (default compare), GUI projectsettings.ts option list, docs input README + evidence README (en/zh/ja), new cli test. Koopa's defaults() kept for LineSplitter::new and core goldens.

## Result

## Notes for others
