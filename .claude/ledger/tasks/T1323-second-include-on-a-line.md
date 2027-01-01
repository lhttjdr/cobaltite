---
id: T1323
title: "A second REPLACE on one line is refused though valid; INCLUDE behind one not done is lost"
short: "同一行第二个 REPLACE 被误拒"
state: ready-to-merge
priority: high
size: S
estimate_h: 1.5
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1323
branch: t1323
depends: []
claims: []
progress: 100
batch: 310
sprint: 2027-01-01
---

## Brief

Found by the design of T1306. Pro*COBOL and OpenESQL: two EXEC SQL INCLUDE ... END-EXEC on one line: the second is not done and the file does not parse. Search the page first (may two statements stand on a line).

## Log

- 2026-12-31 22:15 task-investigator: study in studies/T1323.md. The brief is refuted: two INCLUDE on one line are both done; SAMEL of T1306 ran past column 72. Real defects of the same root: REPLACE behind REPLACE on a line is refused (MF, IBM, GC), INCLUDE behind one which was not done is lost. Size S, 1 h.
- 2026-12-31 23:18 internal-designer: ff1c117c07: design in design/copy-replace.md (two sections), rows RPL-059 to 089, CPR-091, PCS-020 to 024; one rule: the rest of a line goes back to the source of its stage. Wider than the study: a comment-entry behind REPLACE on one line runs in IBM and GnuCOBOL today only as it is unseen, so REPLACE in a comment-entry is a word of the comment in every dialect; and REPLACE ends with the program in all but GnuCOBOL (cobc) and ISO 2002. docs tests green.
- 2026-12-31 23:38 internal-designer: 1d13c9f7da: round 2, points 1 to 5 of the return, P15, P16; rows RPL-059, 060, 069, 070, 072 changed, RPL-090 to 093 new; Hitachi search recorded.
- 2026-12-31 23:42 grammar-engineer: batch308 merged (01ad274d5d); a gap of the design found, see Notes for others.
- 2026-12-31 23:50 grammar-engineer: code, 92 programs of 37 rows, check and graph tests, guide in en, zh, ja written, nothing compiled yet (pool full, first run queued). cobc 3.2 run on all programs of RPL and CPR: 59 as the row, 19 other, each as its row says.
- 2027-01-01 00:16 grammar-engineer: first run in the pool: source_cases (92 new programs, also compiled and Java for RPL-059, 060, 069, 070), copy_left, debugging_lines green; 4 tests of mine red by their own faults, corrected, run again. The gap is confirmed with the new build: g1 and g2 give `zzzz` with MF, IBM and GC; g1 was right with IBM and GC before.
- 2027-01-01 01:07 grammar-engineer: d512986c0a: code, rows, tests, guide. Green: source_cases, copy_left, debugging_lines (run1), guide_replace, all of parser, cobol, grammars, semantics, interp, docs tests (run2), conditions 15/15, design_cases 5/5 (run3); check of the workspace without warnings. Not submitted: the gap has no design.
- 2027-01-01 01:12 grammar-engineer: 1bad1e687d (difference to d512986c0a): `Places::begins_line` also ends an open comment-entry; design step 1, RPL-094 (g1) and RPL-095 (g2) in MF, IBM, GC, guide in en, zh, ja. Rows RPL-*, PCS-02x, guide_replace, conditions, docs tests green (run4.log). Design submitted; golden full, semantics, interp, results_of_run under way.
- 2027-01-01 01:51 grammar-engineer: bf8c1cd79f submitted. batch308 e7adb9f6de merged (a6ba58bfdc). RPL-096 new, a guard: a comment-entry with EXEC SQL behind a REPLACE on the line of PROGRAM-ID. Without --dialect REPLACE ends as with IBM, the default. golden full 0 differ, results_of_run 1 changed and told, precheck ok (first one red for the form of the Changed-results line).
- 2027-01-01 01:59 grammar-engineer: return answered: cd81262216, words in three languages, RPL-097, no code; submitted.

## Time

- 2026-12-31 21:17 → 2026-12-31 22:15 task-investigator (58 min for both tasks together, about 40 of them waiting for the build and a loaded machine)
- 2026-12-31 22:24 → 2026-12-31 23:18 internal-designer (T1323 and T1331 together)
- 2026-12-31 23:24 → 2026-12-31 23:38 internal-designer (T1323 and T1331 together)
- 2026-12-31 23:40 → 2027-01-01 00:36 grammar-engineer (code; 56 min, most of it waiting for a machine; then stopped by the usage limit)
- 2027-01-01 01:07 → 2027-01-01 01:51 grammar-engineer (code, 44 min)
- 2027-01-01 01:57 → 2027-01-01 01:59 grammar-engineer (return of the code, 2 min)

## Result

Commits d512986c0a, 1bad1e687d, a6ba58bfdc (join), bf8c1cd79f, cd81262216 on t1323; first submitted 2027-01-01 01:51, waits for the code review. Logs in selfcheck/T1323-logs.

Affected: programs which relied on a REPLACE beyond END PROGRAM (IBM, ISO 1985, Fujitsu, RM, ACUCOBOL-GT, NonStop; Micro Focus with both on one line) or in a comment-entry (every dialect): docs/using/replace.md#end-of-replace and other-results.md, with the way out and a tested example.

## Notes for others
- 2026-12-31 22:15 pm: D1: the task is now: a second REPLACE (or REPLACE OFF) on a line is refused though valid (Micro Focus, IBM, GnuCOBOL), and INCLUDE behind one which was not done is lost. D2: text behind END-EXEC stays as it is.
- 2026-12-31 23:42 grammar-engineer to PM (design, needed before the code is handed over): `Places` never sees the words of a REPLACE, so a comment-entry which a REPLACE in area A ends stays open for what follows. `AUTHOR. ME.`, then in area A `REPLACE =="abcd"== BY =="zzzz"==.`, then `REPLACE OFF.` (g1) in area B of the next line or (g2) behind it on the line; DISPLAY of a VALUE "abcd". Main: g1 MF `zzzz`, IBM and GC `abcd`; g2 `zzzz` in all three. By the design g1 becomes `zzzz` for IBM and GC too, without a word, and g2 stays. cobc 3.2 (measured): `abcd` for both. Proposed: `Places::begins_line` also sets `comment_entry` to `No`, since a REPLACE is only found outside a comment-entry; a row each for g1 and g2 (MF, IBM, GC). Programs: scratchpad T1323/gap. I write the rest meanwhile and do not fill this.
