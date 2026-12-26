---
id: T0768
title: User guide - how copybooks are found and how to set it (letters, folders, extensions)
state: blocked
priority: high
owner: docs-writer
size: S
estimate_h: 0.8
actual_min: 11
started: 2026-12-26 21:00
updated: 2026-12-26 21:19
progress: 95
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0768-copybook-guide
branch: t0768-copybook-guide
depends: [T0703, T0760, T0761]
claims: [docs/using/copybooks.md, docs/README.md, link lines in docs/using/input/README.md]
commits: []
---

## Brief

Asked by the user: the manual must say this clearly, so that users know what to set. docs/using says nothing about it now.

A new page docs/using/copybooks.md (en, zh, ja), for a user with an existing project who has never read the vendor manual; linked from docs/README.md and docs/using/input/README.md.

1. Start with the problem: "a copybook is not found". A table: what you see (the real message) / why / what to set.
2. Micro Focus, name without quotation marks: looked for in upper case, on which platform setting; who is affected (lower-case files; platform unix; no platform, on Windows too); not affected: platform windows.
3. The remedies with examples that can be copied: FOLDCOPYNAME"LOWER" for a whole project, in every place where Cobaltite takes directives (command line, project file, directives file, $SET); quotation marks for single files. Say which to choose.
4. Folders searched and their order, COBCPY, COPYEXT, names with a folder, by version where it differs. Link to docs/dialects/compatibility/sources.md for the evidence, do not repeat it.
5. The same settings hold for check, run, java and the JSON output (verify in the code).

Behaviour comes from the code of T0703/T0760/T0761 in C:/Users/lhttjdr/Workspace/koopa-rs-t0703-windows (read only; T0760 still changes), Results in their task files. Every setting shown must exist in the code; every claim needs an existing test, else name the missing test in the report.

Second part, read only: list where T0746 (pcbcfg.cfg under ORACLE_HOME), T0759 (ASSIGN names) and T0667 (record locks) change what existing programs do and docs/using does not tell the user what to set. Report the gaps, change nothing.

## Time

- 2026-12-26 21:00 → 2026-12-26 21:08 docs-writer (8 min)
- 2026-12-26 21:17 → 2026-12-26 21:19 docs-writer (3 min, start estimated from the request)

## Log

- 2026-12-26 21:00 pm: created and dispatched.
- 2026-12-26 21:00 docs-writer: started; reading the code of T0703, T0760, T0761.
- 2026-12-26 21:08 docs-writer: pages and links written in three languages, patch saved, second part reported. Blocked: needs EC2 (missing tests, manual_pages) and the merge of T0703 and T0760. Progress 90: the tests are left.

## Result

Pages docs/using/copybooks.md, docs/zh/…, docs/ja/… with links in the three docs/README.md and docs/using/input/README.md. Uncommitted; patch C:/Users/lhttjdr/.cobaltite/patches/T0768.patch, to be merged after T0703 and T0760. Written from the code of koopa-rs-t0703-windows as of 20:38. Links, anchors, CJK spacing and equal code blocks checked by script; no cargo test, no example of the page was run.

The page follows the staged T0760. zh and ja name no commit of the English, as sources.md does not: it is known only after the merge.

Settings by command: check, lint, run, java, compile use one parser with the same dialect and directives (main.rs, session.rs); export, find and analyze take the project settings (cobaltite-project). Verified by reading.

### Missing tests (all in apps/cobaltite-cli/tests/copybooks.rs unless named)

1. FOLDCOPYNAME"LOWER" with `COPY custrec` and custrec.cpy from each place: --directives, also as FOLDCOPYNAME(LOWER); `directives` of cobaltite.toml; cobol.dir in the folder of the project and in the current one; $SET. Tested today only in the parser: $SET, and "UPPER" from outside.
2. The same project through check, check --json (check.preprocessing.problem without the directive), lint, run, java, compile, export, find, analyze.
3. FOLDCOPYNAME"LOWER" without a platform (cobaltite-parser issues.rs has unix and windows).
4. FOLDCOPYNAME converts the folder and the extension in a literal: `COPY "SUB/Book.CPY"`.
5. FOLDCOPYNAME without a value changes nothing.
6. `COPY X OF LIB`: LIB below a copybook path, for Micro Focus.
7. A copybook only in a subfolder of a copybook path is not found; -I with a folder which is not there is an error.
8. `extensions` of [copybooks] does not count for MF; EXEC SQL INCLUDE of Pro*COBOL is not changed by FOLDCOPYNAME.
9. run without --preprocess: "something is missing here: COPY …".

### Second part: gaps in docs/using (read only)

- T0746, ORACLE_HOME: procobol-options.md of the patch says it all, but only there. Missing: (a) docs/using/input/README.md and databases.md do not say that a set ORACLE_HOME now changes the options of every Pro*COBOL program; (b) what a user with the pcbcfg.cfg of Windows sees and does (message of COMP-5=, remove the line or unset ORACLE_HOME) as an example to copy; (c) how to see which options count, and that a build server and a workstation can differ.
- T0759, ASSIGN TO WORD: docs/using has only the row PRT004 of lint.md; the rest is in dialects/compatibility/execution.md. Missing: a user page "a file is not opened, or refused with UFI027": message, then the remedies `ASSIGN"EXTERNAL"` in `directives` for a project, `EXTERNAL` before the word, `UFI027=unguaranteed` in [unspecified]; that a word which is used elsewhere is an item to be set before OPEN; how this goes with `[files]` of the input. PRT004 is not shown by run.
- T0667, record locks: docs/using has only the OpenTP1 line. Missing: (a) which programs now stop or get 9/065 when two runs use one file, above all RM on a common sequential log, and what to do (run them one after the other, separate files, UFI024 and UFI025 where they apply); (b) the files <name>.cobaltite-lock, -shared, -writes, -reads beside the data: what they are, that they may be deleted when no run is active, .gitignore; (c) that files without a clause are not kept apart from each other.
- One user page for (T0759, T0667) such as docs/using/files.md would cover both.

## Notes for others

- T0760/T0761 (copy_include.rs, `folded`): the message ends "or set FOLDCOPYNAME", without the value. A user who does just that changes nothing: `FOLDCOPYNAME` alone is accepted and ignored without a word (dialects.rs, WordDirectives::set; mf_directives.rs lists FOLD-COPY-NAME as Accepted), though the syntax of HRCDRHCDIR3G needs "case". Proposed: the message says FOLDCOPYNAME"LOWER", and the directive without a value is refused or told.
- README.md of the root, "Command line" (`-I`): says GnuCOBOL looks in the folder of the program and names compatibility/README.md; the code and sources.md have the current folder, and the section is in sources.md. Not in my claims.
- docs/README.md, "7. Evidence", explains task ids in the docs ("a T with four digits"), against the rule of no task ids.
- 2026-12-26 21:08 pm: read; good. Missing tests and the message without a value went to the author of T0760/T0761; adjust the page to the final T0760. Merge after T0703.
- 2026-12-26 21:18 pm: page being adjusted to the final T0760.
- 2026-12-26 21:19 docs-writer: page adjusted to the final T0760 in three languages (messages, FOLDCOPYNAME without a value refused, name with a folder by version, example copy/SUB/BOOK.cpy); T0768.patch refreshed. Blocked: merge after T0703 and T0760, tests on EC2.
- 2026-12-26 21:19 pm: page final; no English commit in zh and ja; merge after T0703/T0760. The example SUB/BOOK needs a test in the round.
