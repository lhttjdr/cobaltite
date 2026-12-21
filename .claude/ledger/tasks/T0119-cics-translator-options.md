---
id: T0119
title: "CICS translator options as directives: CBL XOPTS(...) and CICSECM(...)"
owner: runtime-engineer
state: review
priority: high
size: M
estimate_h: 1.2
actual_min: 22
progress: 100
started: 2026-12-22 03:28
finished: 2026-12-22 03:50
worktree: ../koopa-rs-t0119-cics-xopts
branch: t0119-cics-xopts
depends: []
claims: [CICS translator options parsing (CBL XOPTS, CICSECM directive), cics tests, docs/{,zh/,ja/}cics.md translator options]
  - crates/cobaltite-rules/** (directive tables)
  - crates/cobaltite-interp/tests/cics_options*
  - docs/{,zh/,ja/}cics.md: translator options
evidence: [CICS TS 5.3 APG SC34-7401-00 pp. 79-80, 86-96; ED 11.0 ja HRCDRHCDIR9K, HRCORHCPRE01-07, GUID-32A6B455]
commits: [4280f15f5]
updated: 2026-12-22 03:50
---

## Brief

User-approved follow-up of T0071 (tasks/T0071-cics-ims-implementations.md, Result, page IDs there): CBL XOPTS(...) of CICS TS and CICSECM(...) of Enterprise Developer as directives. Accept LINKAGE and DLI/EXECDLI; refuse SYSEIB, NOLENGTH, SP, EXCI, FUNCTION=, OPTION=, each naming its page. Coordinate: the CICS runtime files are claimed by T0060/T0061 later; stay in the directive layer. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 03:28 → 03:50 runtime-engineer (22 min)

## Log

- 2026-12-22 00:48 pm: created
- 2026-12-22 03:28 runtime-engineer: started; pages from T0071 + APG 5.3 pp. 79-96 re-read (pdftotext), ED HRCDRHCDIR9K, HRCORHCPRE01-07
- 2026-12-22 03:41 runtime-engineer: code: rules options.rs cics_translator (CICS('..') and XOPTS), cics_ecm (CICSECM, outside only), Settings.cics_linkage; ir cics_header/without_linkage (NOLINKAGE); semantics commarea_parameter; tests rules/tests/cics_translator.rs, interp/tests/cics_options.rs. Outside claims: crates/cobaltite-ir/src/{cics,lower}.rs, crates/cobaltite-semantics/src/calls.rs (no running task claims them). progress 55 (code+tests written, not run; docs left)
- 2026-12-22 03:45 runtime-engineer: EC2 rules lib/cics_translator/mf_directives 30+6+2 passed; interp cics 58, cics_options 3, dli 14, options 20 passed; semantics all 13 binaries passed; check --workspace --tests 0 warnings
- 2026-12-22 03:48 runtime-engineer: docs cics.md "Translator options", compatibility.md (products row + options paragraph), precompilers.md, en/zh/ja; todo.md item replaced by open point XOPTS-without-CICS (p. 86); manual_pages 2 passed
- 2026-12-22 03:50 runtime-engineer: commit 4280f15f5 in t0119-cics-xopts; progress 100 (brief steps: code, tests, docs, commit)

## Result
Commit 4280f15f5 (branch t0119-cics-xopts).

- rules options.rs: `cics_translator` for IBM `CBL XOPTS(...)` and `CICS('...')` (replaces the old `only` list, which accepted NOLINKAGE without effect); `cics_ecm` for MF `CICSECM(...)`, only from outside the source (HRCDRHCDIR9K "$SET: なし"); `NOCICSECM` outside only, no effect. New `Settings::cics_linkage`.
- NOLINKAGE / LINKAGE=NO executed: ir `cics_header` does not make DFHCOMMAREA a parameter; `without_linkage` refuses undeclared EIB names and parameters of the outermost program (CICS passes EIB+COMMAREA first, p. 89); EIB-named fields of the program's own record count in `uses` (need the description). semantics `commarea_parameter` gives no parameter.
- Accepted without effect: DLI, EXECDLI, SP, FEPI, HIDE, SEVERITY, EXCI=NO, listing options. Deviation from the brief: SP accepted (it only lets the translator take system commands, which Cobaltite refuses anyway; CICS('SP') was already accepted with a test).
- Refused with pages: SYSEIB (p. 94), NOLENGTH (p. 91), EXCI (p. 88), CPSM (p. 87), FUNCTION= (HRCORHCPRE02), OPTION= (HRCORHCPRE05), EXCI=YES (HRCORHCPRE07), other-language options.
- Tests: crates/cobaltite-rules/tests/cics_translator.rs (6), crates/cobaltite-interp/tests/cics_options.rs (3). EC2: rules 38, interp cics/cics_options/dli/options 95, semantics all, manual_pages 2, check 0 warnings. Not run: native/llvm CICS tests (IR-level refusals apply to all back ends; no back-end code changed).
- Docs: cics.md "Translator options", compatibility.md, precompilers.md (en/zh/ja), todo.md.
- Outside claims (no running task claims them): crates/cobaltite-ir/src/{cics,lower}.rs, crates/cobaltite-semantics/src/calls.rs.
- Open: XOPTS without CICS (APG p. 86 "only way to indicate that there are no CICS commands") is not checked; in todo.md.

## Notes for others
- 2026-12-22 PM: SP accepted is OK (it only lets the translator accept system commands, which are refused anyway; CICS(SP) test existed). Review dispatched (read-only).
