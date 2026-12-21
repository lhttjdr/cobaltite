---
id: T0119
title: "CICS translator options as directives: CBL XOPTS(...) and CICSECM(...)"
owner: runtime-engineer
state: running
priority: high
size: M
estimate_h: 1.2
actual_min: 0
progress: 55
started: 2026-12-22 03:28
finished:
worktree: ../koopa-rs-t0119-cics-xopts
branch: t0119-cics-xopts
depends: []
claims: [CICS translator options parsing (CBL XOPTS, CICSECM directive), cics tests, docs/{,zh/,ja/}cics.md translator options]
  - crates/cobaltite-rules/** (directive tables)
  - crates/cobaltite-interp/tests/cics_options*
  - docs/{,zh/,ja/}cics.md: translator options
evidence: []
commits: []
updated: 2026-12-22 03:41
---

## Brief

User-approved follow-up of T0071 (tasks/T0071-cics-ims-implementations.md, Result, page IDs there): CBL XOPTS(...) of CICS TS and CICSECM(...) of Enterprise Developer as directives. Accept LINKAGE and DLI/EXECDLI; refuse SYSEIB, NOLENGTH, SP, EXCI, FUNCTION=, OPTION=, each naming its page. Coordinate: the CICS runtime files are claimed by T0060/T0061 later; stay in the directive layer. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 03:28 → (open) runtime-engineer

## Log

- 2026-12-22 00:48 pm: created
- 2026-12-22 03:28 runtime-engineer: started; pages from T0071 + APG 5.3 pp. 79-96 re-read (pdftotext), ED HRCDRHCDIR9K, HRCORHCPRE01-07
- 2026-12-22 03:41 runtime-engineer: code: rules options.rs cics_translator (CICS('..') and XOPTS), cics_ecm (CICSECM, outside only), Settings.cics_linkage; ir cics_header/without_linkage (NOLINKAGE); semantics commarea_parameter; tests rules/tests/cics_translator.rs, interp/tests/cics_options.rs. Outside claims: crates/cobaltite-ir/src/{cics,lower}.rs, crates/cobaltite-semantics/src/calls.rs (no running task claims them). progress 55 (code+tests written, not run; docs left)

## Result

## Notes for others
