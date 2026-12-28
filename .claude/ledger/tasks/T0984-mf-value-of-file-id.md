---
id: T0984
title: Micro Focus: VALUE OF FILE-ID with a literal in ASSIGN is ignored, the wrong file is written
short: MF：VALUE OF FILE-ID 被忽略，写错文件
state: blocked
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t0984-value-of-file-id
branch: t0984-value-of-file-id
depends: [T0979]
claims: [crates/cobaltite-semantics (files), crates/cobaltite-interp, crates/cobaltite-java]
progress: 70
started: 2026-12-29 06:35
batch: 294
---

## Brief

Silent wrong result: VALUE OF FILE-ID of an ordinary file with a literal in ASSIGN is ignored and the file named in ASSIGN is written. HRLHLHPDF40S says that FILE-ID counts (message COBCH1658-E, overrides). Rows TABLE-180, 198, 199 touch it. Run, compiled, Java; guide: who is affected (another file is written).

## Log

- 2026-12-29 08:39 Rebased onto T0980 (snapshot d7a5fd05d), uncommitted in the worktree; patch ~/.cobaltite/patches/batch294/t0984-on-t0980.patch, stash "T0984c". Not compiled.

## Time

- 2026-12-29 06:35 → 07:10 runtime-engineer (code, cases, docs; beside the runs of T0979)

## Result

- `Program::named_by_file_id` (cobaltite-semantics, assigned.rs) is the one rule for lowering, data flow and graph. Run, compiled and Java share the lowering.
- Micro Focus: FILE-ID over a name in ASSIGN, and DISK alone. RM/COBOL (p. 107): only beside a device alone. GnuCOBOL measured (cobc 3.2, default, mf, ibm, acu, rm): ASSIGN counts, as before.
- Refused: PRINTER alone, an item outside WORKING-STORAGE or not declared, a number.
- Grammar: the data-name can be qualified (TABLE-199).
- Cases FILES-225 and FILES-336 to 353; guide docs/using/file-id.md with a test.
- Nothing is compiled or committed yet: the changes stand in the worktree, on d7a5fd05d (see Log).
- To run: file_cases, table_cases, graph (cobaltite-cli), uses (cobaltite-semantics), design_cases, docs_contents, manual_pages; then golden full, semantics and interp, as Cobol.kg changed; then precheck against the T0980 snapshot.

## Notes for others
