---
id: T0966
title: Micro Focus - user functions, FUNCTION-ID, are refused
short: MF 自定义函数 FUNCTION-ID
state: planned
priority: high
size: S
estimate_h: 8
owner: runtime-engineer
worktree:
branch:
depends: [T0913]
claims: [function calls in crates/cobaltite-ir, interp, java, llvm]
progress: 0
batch: 294
---

## Brief

FUNCTION-ID programs (127OAGyIpSHVoLyIEU01sA, HRLHLHEXAM05): research first (since which release, REPOSITORY, arguments by reference, RETURNING, recursion), then a case table, then run, compiled and Java. Look at what other dialects have already. Evidence and program of each: /home/demo/.cobaltite/patches/examples/micro-focus.tsv and the task file of T0950. Try each on the newest build first (T0950 used an older one).

## Log

- 2026-12-29 08:31 manual-researcher: case table for part (a) begun in t0997-mf-research (reading and table only).

## Time

- 2026-12-29 08:31 → 08:41 manual-researcher

## Result

## Notes for others

### Found so far (manual-researcher, 2026-12-29; no table yet)

- Pages: HRLHLHPDFX08 (FUNCTION-ID, format 2 is a prototype, AS is the external name), HRLHLHCLANU045F004 (function-identifier), HRLHLHPDF206 (REPOSITORY), HRLHLHDPF602 (header, RETURNING required, up to 62 parameters), HRLHLHPDF620 S001 to S008 (conformance), HRLHLHPDF907 and 908 (EXIT FUNCTION, GOBACK), HRLHLHPDF60L (OMITTED), HRLHLHCPRO01U052 and 955 (states), HRCDRHCDIR5N and 5G (REPOSITORY directive, RDFPATH). Most are mirrored in enterprise-developer-7.0-en (2fe904e94). The chapter of VC 11.0 and 12.0: f5QV2fAvkq29Q5t5AeVglg ("always recursive"), hlJGdGbr~uenw1Gl5sdMhw, Ehn1gUEqjdQf84jTkDdiRg, axXAAYM6~Zv1OrN~swfERA, 127OAGyIpSHVoLyIEU01sA (example), pGuK4yNfxUV0fMzdUZq4Cw.
- Rules: the word FUNCTION unless the name is in REPOSITORY or it is the function itself; arguments left to right, BY REFERENCE if the argument is a receiving identifier, else BY CONTENT, BY VALUE if the parameter says so; OMITTED needs OPTIONAL, a look at an omitted one is run-time error 203; more arguments than parameters are ignored; a user function overrides the intrinsic one unless INTRINSIC names it; WORKING-STORAGE keeps its state, LOCAL-STORAGE is new each time, several instances can be active.
- Releases: Net Express 3.1, Server Express 2.0 (level 11), Mainframe Express 2.5 on; not Net Express 3.0 or Object COBOL 4.1. ENTCOBOL from 9.0, ENTRY-NAME and ENTRY-INTERFACE from 10.0.
- Examples: HRLHLHEXAM05 (factorial, recursive; 10! = 3628800; the caller has misprints), 127OAG (`usedef(10 9.99)` "Current balance = 000.010", though DISPLAY of 999V999 has no point: a contradiction to settle).
- Today: "USEDEF is not a program", "FACTORIAL is not a program"; no dialect has user functions. To use again: `prototypes.rs` and `prototypes/called_as.rs` of cobaltite-semantics, `calls.rs` of cobaltite-ir. run refuses a recursive call of a program with pointers or BASED items.
- Candidates to stay refused: the external repository (.rdf, REPOSITORY UPDATE and CHECKING), a function in another source without a prototype, ANY LENGTH, object references, MANAGED-FNC-PARAM-BY, the returning item before it is set.
- Split, as it is more than 6 hours: (a) definition and call in one source, run and compiled; (b) recursion, LOCAL-STORAGE, Java; (c) prototypes, OMITTED, REPOSITORY AS.

### Table for part (a) (manual-researcher, 2026-12-29 08:41)

`design/cases/mf-user-functions.tsv` (102 rows, MUF-, 8 unsettled), `design/mf-user-functions.md`, evidence `#mf-user-functions`; branch t0997-mf-research, 73b428859, 435a6409b and the commit after it. Not run: `design_cases`, `manual_pages`.

- Without REPOSITORY the name is refused in the default dialect, also behind FUNCTION; ENTCOBOL takes it with the word. The example of the chapter is one of ENTCOBOL.
- Part (b): recursion, LOCAL-STORAGE, Java (MUF-084, 085, 089, 091). Part (c): prototypes, a function in another source, AS in REPOSITORY, OPTIONAL and OMITTED (MUF-059, 086).
- REPOSITORY"UPDATE ON" stays taken, without a file (MUF-087).
