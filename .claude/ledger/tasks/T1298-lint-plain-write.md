---
id: T1298
title: Lint (MF): WRITE without ADVANCING beside WRITE ... ADVANCING
short: 提醒：MF 报表中不带 ADVANCING 的 WRITE 会连成一行
state: doing
priority: high
size: S
estimate_h: 2
owner: -
worktree:
branch:
depends: []
claims: []
progress: 0
---

## Brief

Proposed by the code review of T1217 (2026-12-31): the bytes of such files change without a message. A lint rule of group FIL, Micro Focus, default warning, at each WRITE without the phrase where the file has fixed format, is no printer, and also has a WRITE with the phrase. The text names the remedy: AFTER ADVANCING 1 LINE, or LINE ADVANCING FILE (docs/using/files.md). Same window as T1217. Pages: HRLHLHPDFC0E, system-reference-2-54.

## Log

- 2026-12-31 16:32: study in studies/T1298.md: FIL003, a remark of semantics as FIL002 is; decisions D1 to D4; A3 and A6 not proved. No build, no worktree made.
- 2026-12-31 16:54: design d8d05114d on t1298 (base t1217-plain-write d37fbf161): design/files.md "The remark FIL003", FILES-1360 to 1380, a line in design/format-lint.md. Programs selfcheck/T1298-programs.txt, matrix, rule run against 139 programs and with each condition dropped (selfcheck/T1298-logs), guide texts in en, zh, ja as selfcheck/T1298-logs/guide.patch. No code.
- 2026-12-31 17:04: design round 2, 1427bab44: the five points of the return and P16 to P18; 143 programs, none with exit code 2.

## Time

- 2026-12-31 16:27 → 16:32 task-investigator: study
- 2026-12-31 16:38 feasibility-checker: check of the study done
- 2026-12-31 16:39 → 2026-12-31 16:54 internal-designer: design
- 2026-12-31 16:59 → 2026-12-31 17:04 internal-designer: design, round 2 (from the return)
- 2026-12-31 17:05 → (open) engineer: code

## Result

## Notes for others
- 2026-12-31 16:32 pm: decisions: D1 the condition in semantics, called by ir, with the comparing test (A3); D2 check tells it too; D3 programs of one source, the rest named as a limit; D4 silent for literal /dev/..., LPT1 and LPT2, as T1217 does not change them; a name known only at run time is reported with the words 'if the file is on disk'. The text says that AFTER ADVANCING 1 LINE keeps the bytes of before and LINE ADVANCING FILE gives others. Code FIL003, lint.file.plain-write.
- 2026-12-31 16:55 pm: the designer's two differences confirmed (all AFTER or all BEFORE; names with > < | told where they are files on disk). lib.rs of semantics: four places, agreed; T1268 joins first.
- 2026-12-31 17:05 pm: design PASSED (1427bab44); code dispatched.
