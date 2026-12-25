---
id: T0451
title: "docs/todo.md cleanup: move non-item sections into docs, fix duplicate numbering, tag every open item with its ledger task id"
owner: docs-writer
priority: medium
size: S
estimate_h: 1.0
actual_min: 18
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0451-todo-cleanup
branch: t0451-todo-cleanup
depends: []
claims: [docs/todo.md, docs/translation notes target, docs/execution/nist (target of the COBOL 85 section)]
started: 2026-12-25 08:08
finished: 2026-12-25 08:32
commits: [c6491b6dd, 2925ca21e, bb4e89d89]
updated: 2026-12-25 08:32
---

## Brief

From docs/todo.md (section whole file). Sections 'Translations of the documentation' and 'The COBOL 85 test suite' hold no open items: move their text into the proper docs (en/zh/ja). Pro*COBOL has two items numbered 41. Add (Tnnnn) to each open item; list items without a task in Result for the PM.

## Time
- 2026-12-25 08:08 → 08:21 docs-writer (13 min)
- 2026-12-25 08:22 → 08:25 docs-writer (3 min)
- 2026-12-25 08:30 → 08:32 docs-writer (2 min)

## Log

- 2026-12-25 pm: created from todo items without a task (user: 必须做).
- 2026-12-25 08:15 docs-writer: read todo.md (910 lines) and all 424 task titles; mapped items to tasks; targets: COBOL 85 section -> compatibility/README.md 'What it was compared with', translations -> docs/README.md; resolved: Small gaps (gui-features 'Not planned'), EBCDIC question (T0120, cics.md), MF word directives (dialect-versions.md), MFUnit remainder (mfunit.md Not yet). progress 30 (steps of brief)
- 2026-12-25 08:17 docs-writer: moved the COBOL 85 section (en/zh/ja, anchors #the-cobol-85-test-suite, #cobol-85-测试套件, #cobol-85-テストスイート; 9 links repointed) and the translation procedure (docs/README.md ## Translations, zh ## 翻译, ja ## 翻訳); renumbered Pro*COBOL 41-45 and fixed unspecified-behaviour.md item 44 -> 45 (en/zh/ja); tagged items. Outside the listed claims (no running task claims them): README{,.zh,.ja}.md, compatibility/README.md, semantic-rules.md, dialect-versions.md, unspecified-behaviour.md, all en/zh/ja.
- 2026-12-25 08:19 docs-writer: link check (own script, files + GitHub anchors) of the 16 touched docs: 0 bad. EC2 (ec2.sh t0451-todo-cleanup): cobaltite-rules --test manual_pages --test docs_contents -> 2 result lines, 3/3 + 3/3 passed. Removed ~/standard-85/w/t0451-todo-cleanup.
- 2026-12-25 08:21 docs-writer: commit c6491b6dd on t0451-todo-cleanup. progress 100 (all 4 steps of the brief).
- 2026-12-25 08:25 docs-writer: follow-up from PM: tagged todo.md with T0452-T0470 (group map of the PM) and the missed T0449, T0450; zUnit left untagged (T0027 merged). Stale todo numbers removed from comments: oracle.rs:1478, plsql parser.rs:1663, blocks.toml:55 (case name), parser tests/dialects.rs:5976/6031. Link check 0 bad. EC2: cargo check --tests description/plsql/parser 0 warnings; plsql --test cases 1/1. Commit 2925ca21e.
- 2026-12-25 08:32 docs-writer: review fixes: tags T0472 (MQCNO/MQOD/MQPMO), T0473 (SQLERRD(1)), T0474 (GC suite bullets 1-2), new item 40 Later q-literals T0475 + parser.rs comment; oops conclusion -> oo-micro-focus.md ## Run-time routines of the class library (en/zh/ja); SUPPRESS warning already in execution.md XML and JSON, deleted; stale (T0103) and java.md todo item 5 (en/zh/ja) removed; header on untagged items. Link check 0 bad. No EC2 (one comment line). Commit bb4e89d89.

## Result

Review fixes (commit bb4e89d89): see the last log line. Missing test: no test pins the refusal of the class library oops routines (a CALL "oops..." refused with the reason now in oo-micro-focus.md); suggested in cobaltite-interp tests/pcw or a small program test.

Follow-up (commit 2925ca21e): todo.md tags T0452-T0470 per the PM map, plus T0449 and T0450 which the first commit missed; stale todo numbers out of 5 code comments (one test case name). cargo check 0 warnings, plsql cases 1/1. todo.md exists in English only, so there is no zh/ja to change.

Commit c6491b6dd (branch t0451-todo-cleanup), docs only, en/zh/ja.
- Moved: "The COBOL 85 test suite" -> docs/dialects/compatibility/README.md "### The COBOL 85 test suite" (under "What it was compared with"); "Translations of the documentation" -> docs/README.md "## Translations". Links from README{,.zh,.ja}.md, semantic-rules.md and the compatibility table repointed.
- Resolved and removed: "Small gaps" (debug window, log levels: gui-features.md says "Not planned"); the EBCDIC question (T0120; cics.md CHARSET"EBCDIC"), bullet rewritten to the open rest; MF word-directives paragraph (already in dialect-versions.md; its test names added there); MFUnit remainder (mfunit.md), bullet cut to zUnit.
- Pro*COBOL renumbered: 41 lint (T0446), 42 VAR length byte order (T0445), 43, 44, 45. unspecified-behaviour.md "item 44" -> "item 45 of Pro*COBOL". Stale numbers left in code comments (not claimed): crates/cobaltite-description/src/sql/oracle.rs:1478 "todo 45", crates/cobaltite-plsql/src/parser.rs:1663 and tests/cases/blocks.toml:55 "item 41", crates/cobaltite-parser/tests/dialects.rs:5976/6031 "former todo item 41".
- Tests: EC2 cobaltite-rules manual_pages 3/3, docs_contents 3/3; own link/anchor check 0 bad. No claim added without a test (moved text only; the NIST counts are pinned by apps/cobaltite-cli/tests/nist.rs and tests/nist/failures.tsv).

Open items without an open task (for the PM; merged task in brackets where the item is its remainder):
1. PCW 1.1 class library: the 98 refusals by cause (class initialization code 25, REMAINDER 12, RETURNING address 15, ...) [T0006]
2. Pro*COBOL 43: JA16SJIS lead byte before sent trailing blanks [T0335/T0337]
3. Pro*COBOL 44: decode_shown (Rust) vs decode (Java) shown text [T0342]
4. Pro*COBOL 45: PL/SQL interpreter counts CHAR bytes in AL32UTF8 only [T0391]
5. COBSQL: LSP/GUI take P(cobsql) from the saved file, not the editor text (test cobsql_of_unsaved_text) [T0162]
6. GnuCOBOL: indented $ directive lines in free format refused [T0182]
7. GnuCOBOL: STRING into edited/JUSTIFIED/binary receivers as cobc does [T0410]
8. Calls: Hitachi BY VALUE receiving items (no run.by-value) [T0339]
9. Calls: container put into its own current channel compared with no program; a program linked to first that puts the container again [T0340]
10. Language server: whole-file steps after a change (tokens, tree, index, model); red-green tree is a user decision
11. Coverage: zUnit and other dialects' unit tests [T0027]; DAP debugger (only if the user asks)
12. Java: --input programs (CM, DB205A); program without EXEC SQL does not read the description; STOP literal in a separately translated program; NC214M note [T0029]; EXTFH in Java [T0416]
13. Before publishing: copybook licence decision, Koopa attribution, trademarks, git history clean-up (user/legal checklist)
14. Separators of literals: 4 items [T0321/T0341]
15. Syntax of MF: refusals at lowering (BINARY(n), level 78 NEXT/START OF/LENGTH OF, COPY PREFIXING ADDRESS); ELSE/WHEN OTHER without statements, THEN for THAN (only INVOKED AS has T0450)
16. MF grammar gaps vs diagrams 3.0-8.0 (2 items); BASIS mechanism; strict-mode gaps 3.0-12.0 (5 items); ED 2.1-2.3 completion sub-items [T0037/T0103]; Server Express 4.0 SP1 and Object COBOL 4.1 diagrams (T0393/T0394 touch nearby rows only)
17. RM group R: run.arithmetic, comp-5, display-numbers, accept, pointers, EXTERNAL fill, five file rules, program-names, storage [T0040]
18. COBOL2002 national space and EUC PIC N; DYNAMIC LENGTH execution [T0347]
19. Description answers cannot depend on host variables; CICS refusals list (ED 11.0 commands, container CCSID conversion) [T0044 dropped, T0054]
20. IBM record area: bytes a called program puts there [T0155/T0181]
21. GnuCOBOL MOVE of non-digit DISPLAY numbers, rest [T0049]
22. Subsystems: T-SQL interpreter [T0068, shelved]; DL/I abend DH to HANDLE ABEND [T0368]; CBL XOPTS without CICS not checked [T0119]; EXEC CICS/DLI under CHARSET"EBCDIC" rest [T0120]; OpenTP1 execution [T0066 research]

## Notes for others
- 2026-12-25 08:22 pm: created T0452-T0470 for the open groups; author asked to tag them in todo.md and fix stale comment numbers.
- 2026-12-25 08:30 pm: docs review returned (see review report relayed by PM); fixes sent to author.
- 2026-12-25 08:45 pm: delta re-check passed; ready-to-merge.
- 2026-12-25 10:00 pm: merged in batch 252 (main c5c3ee058).
