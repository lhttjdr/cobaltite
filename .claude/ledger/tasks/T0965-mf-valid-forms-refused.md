---
id: T0965
title: Micro Focus - valid literals and operators which are refused
short: MF 有效的字面量和运算符被拒绝
state: blocked
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0965-mf-literals
branch: t0965-mf-literals
depends: []
claims: [Cobol.kg, crates/cobaltite-ir]
progress: 70
batch: 294
---

## Brief

Control literal `c"\n…"` (8kfo6_Dgq24rHRNIhKKfRg, 12.0); SUPPRESS WHEN ALL (fhmisc, SE 4.0 SP2); EXIT PROGRAM RETURNING a pointer (HRLHLHEXAM04); EXHIBIT NAMED (HRLHLHPDF906); `< >` with a space (fhfsha). TIME-OUT AFTER is in screens.md as not yet. Split it if one of them is large. PIC 999v999 shown as `000.010` (127OAG…): look for a second example before anything is changed. Evidence and program of each: /home/demo/.cobaltite/patches/examples/micro-focus.tsv and the task file of T0950. Try each on the newest build first (T0950 used an older one).

## Log

- 2026-12-29 06:55 Written, not compiled, not committed; waits for a machine. Case table design/cases/mf-literals.tsv (MFL-001 to 026).
- X"0": HRLHLHCLANU014F001 itself allows an odd number for MF ("may be odd", box MF); message 1080 gives the zero before the digits. The warning is DAT012 of check and lint, not of run. DIALECT"ACU": zero after the digits (BKRFRFSTRCRF2.1.2.2).
- o"52": refused; the pages on literals have none, only those on managed COBOL. The web was not searched (no browser in this session).
- To run: core; parser (micro_focus, diagrams); semantics; interp; ir; lint; cli compile, lint; java micro_focus; rules (design_cases, every_form, manual_pages, docs_contents); golden full; NIST; diagram overview; precheck.

## Time

- 2026-12-29 06:47 → 2026-12-29 06:55 grammar-engineer/runtime-engineer

## Result

## Notes for others

## Notes for others (pm, 2026-12-29 05:39)
Second round of T0950: all rows in ~/.cobaltite/patches/examples/micro-focus.tsv (column 7 = expected result); list of the 12.0 pages in visual-cobol-12.0-pages.lst beside it. Pages cited by a test must be mirrored to reference/ first. Added: JSON with items after OCCURS DEPENDING ON; x"0" with warning 1080; EXHIBIT NAMED qualified; CURRENCY SIGN with PICTURE SYMBOL Q; JSON WITH DETAIL; ASSIGN TO DISK FROM data-name.

## Split (pm, 2026-12-29 06:47)
T0965 keeps literals and operators: c"\n…", x"0" with warning 1080, `< >`, o"52". Statements: T0988. JSON after OCCURS DEPENDING ON: T0989. SUPPRESS WHEN ALL: T0990. TIME-OUT AFTER: T0991.
- 2026-12-29 07:05 pm: web searched for o"52": no page of native COBOL has it; the refusal stands (docs/evidence/micro-focus.md, 45f639019, now in batch 293).
