---
id: T1298
title: Lint (MF): WRITE without ADVANCING beside WRITE ... ADVANCING
short: 提醒：MF 报表中不带 ADVANCING 的 WRITE 会连成一行
batch: 308
state: merge-queue
priority: high
size: S
estimate_h: 2
owner: -
worktree:
branch:
depends: []
claims: []
progress: 100
---

## Brief

Proposed by the code review of T1217 (2026-12-31): the bytes of such files change without a message. A lint rule of group FIL, Micro Focus, default warning, at each WRITE without the phrase where the file has fixed format, is no printer, and also has a WRITE with the phrase. The text names the remedy: AFTER ADVANCING 1 LINE, or LINE ADVANCING FILE (docs/using/files.md). Same window as T1217. Pages: HRLHLHPDFC0E, system-reference-2-54.

## Log

- 2026-12-31 16:32: study in studies/T1298.md: FIL003, a remark of semantics as FIL002 is; decisions D1 to D4; A3 and A6 not proved. No build, no worktree made.
- 2026-12-31 16:54: design d8d05114d on t1298 (base t1217-plain-write d37fbf161): design/files.md "The remark FIL003", FILES-1360 to 1380, a line in design/format-lint.md. Programs selfcheck/T1298-programs.txt, matrix, rule run against 139 programs and with each condition dropped (selfcheck/T1298-logs), guide texts in en, zh, ja as selfcheck/T1298-logs/guide.patch. No code.
- 2026-12-31 17:04: design round 2, 1427bab44: the five points of the return and P16 to P18; 143 programs, none with exit code 2.
- 2026-12-31 17:58: code ba82241d0 (one commit on 1427bab44): plain_write.rs, device_names.rs, the lint rule, 151 programs, FILES-1378 to 1380, FML-148, guide. FILES-1380 found one difference between check and run: FILES-1090, RECORD CONTAINS with a level 78 constant, a defect of the lowering from before (see Result). First precheck: all ok but the tests, as the disk of the machine was full; run again.
- 2026-12-31 18:21: e04cd556f on top: the tests read the case files when they run, as three_ways took them as programs of its own. Precheck ok on both commits, three_ways of these programs 0 differ, 40 of 41 conditions with a red row.
- 2026-12-31 19:02: return 1 of the code answered, f4b95eedc: rows FILES-1381 to 1385, table "Forms which only run refuses" in design/files.md; precheck against e04cd556f ok, three_ways of these programs 0 differ. RECORDING MODE S: a page was found, language-reference-37, for COBOL 3.2; dun of Object COBOL 4.1 takes S out.
- 2026-12-31 19:20: return 2 of the code answered, a42f9715c: true reason for PRINTER?, lines for directives and records in the table, ANY LENGTH silent (FILES-1386, 1387).

## Time

- 2026-12-31 16:27 → 16:32 task-investigator: study
- 2026-12-31 16:38 feasibility-checker: check of the study done
- 2026-12-31 16:39 → 2026-12-31 16:54 internal-designer: design
- 2026-12-31 16:59 → 2026-12-31 17:04 internal-designer: design, round 2 (from the return)
- 2026-12-31 17:05 → 2026-12-31 18:21 engineer: code (76 min)
- 2026-12-31 18:25 → 2026-12-31 19:02 engineer: code, round 2 (37 min)
- 2026-12-31 19:05 → 2026-12-31 19:20 engineer: code, round 3 (15 min)

## Result

- FIL003 as designed; run, compiled and Java unchanged: the changed run results are all told by commits before this branch.
- Compared: 84 programs of a table with expected values, and 899 files of 727 programs of file_cases.txt (409 with the record area alone).
- Differences to the design, for the review:
  - One known difference is asserted (`KNOWN` in crates/cobaltite-interp/tests/mf_plain_write.rs, and Known limits): FILES-1090.
  - `is_below_dev` reads the text of the path, not its components, so check gives the same on Windows.
  - Programs of the lowering and of semantics are paired by their order, as a method has no name in semantics.
  - Rows 1371, 1373, 1375, 1376, 1378 have a few programs more; `/dev/../tmp/a` is `/dev/../no-folder/a`, `>rep` is `>cat`.
- Found, not corrected: Micro Focus, `FD F RECORD CONTAINS L CHARACTERS` with `78 L VALUE 4`: `record_lengths` (crates/cobaltite-ir/src/files.rs:128) reads numbers only, so the file is written with variable length and headers (144 bytes for two records, 8 with the number 4). HRLHLHPDFB02.
- Found, not corrected: Java does not take spaces or a null off the end of a file name in a literal: `ASSIGN TO "stdout "` writes a file of that name, and z"stdout" stops at OPEN, where run writes to the standard output (FILES-1371q, 1371u).

## Affected

- No program runs otherwise. `lint` ends with 1 where FIL003 is the only warning of a source; `check` prints a line more: docs/using/files.md "Which WRITE it is" (en, zh, ja).

## Notes for others
- 2026-12-31 16:32 pm: decisions: D1 the condition in semantics, called by ir, with the comparing test (A3); D2 check tells it too; D3 programs of one source, the rest named as a limit; D4 silent for literal /dev/..., LPT1 and LPT2, as T1217 does not change them; a name known only at run time is reported with the words 'if the file is on disk'. The text says that AFTER ADVANCING 1 LINE keeps the bytes of before and LINE ADVANCING FILE gives others. Code FIL003, lint.file.plain-write.
- 2026-12-31 16:55 pm: the designer's two differences confirmed (all AFTER or all BEFORE; names with > < | told where they are files on disk). lib.rs of semantics: four places, agreed; T1268 joins first.
- 2026-12-31 17:05 pm: design PASSED (1427bab44); code dispatched.
