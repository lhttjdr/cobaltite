---
id: T0189
title: Feedback: Pro*COBOL multibyte/tab in EXEC SQL lines, ambiguous host name, WHENEVER DO PERFORM undefined section
owner: manual-researcher
priority: high (user feedback 2026-12-22)
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: running
worktree: none (research; records go to docs/evidence.md via a later docs commit)
branch: none
depends: []
claims: []
evidence: user feedback 2026-12-22 (screenshot of downstream report: 263 programs, 217 accepted, ~40 refused on purpose; run with --sql oracle:19 --directives "DBCS 3" NOEOF-1A --precompiler-option IRECLEN=200 ORECLEN=200)
commits: []
updated: 2026-12-22 12:31
---
## Brief
Three downstream refusals:
(1) ~20 programs: Japanese comments/literals in EXEC SQL text. Cobaltite refuses 'a character of more than one byte in a line of EXEC SQL of Pro*COBOL in columns 11 to 12 counted in bytes of Shift_JIS, across the end of an area ... as no guide tells in which area Pro*COBOL takes it' and 'a tab in a line of EXEC SQL ... as no guide tells in which column the text after it is'. Find how Pro*COBOL (19c and other versions, NLS/multibyte, source format, FORMAT=ANSI/TERMINAL, margins) treats a multibyte char straddling an area boundary (col 7/8, 11/12, 72) and tabs. Downstream offers to run the real precompiler on a sample and send the output (that is evidence from the user's own environment, not a probe by us; note whether it would help).
(2) 1 program: host name KEIYK-CD has 3 definitions; Cobaltite refuses as ambiguous (PCB-00224), but the production precompile succeeds. Check DECLARE_SECTION option, which items are host variables, qualification and search order rules.
(3) EXEC SQL WHENEVER ... DO PERFORM <section> where the section does not exist (test doubles): Cobaltite errors 'there is no section or paragraph ...'. Find what Pro*COBOL and the COBOL compiler do / say; whether a warning-level path is grounded.
Research only: find what the manuals say (page IDs), what was searched, and propose the exact behaviour Cobaltite could implement (or a user-declared option, if manuals are silent). No code. Write findings in Result; search records as a draft for docs/evidence.md in Notes.
## Time
- 2026-12-22 12:31 → (open) manual-researcher
## Log
- 2026-12-22 12:31 manual-researcher: started; reading reference/README, docs/input.md, evidence.md
## Result
## Notes for others
