---
id: T0966
title: Micro Focus - user functions, FUNCTION-ID, are refused
short: MF 自定义函数 FUNCTION-ID
state: running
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

## Review 1 (RETURN)

**T0966 part (a), case table: RETURN.** The rules on names, ENTCOBOL, arguments and state agree with the pages. Points 1 to 6 must be settled before the code. I read the pages and ran the older main binary on scratch programs; nothing was built.

1. **MUF-093 cannot pass.** `run` knows the storage rules only for VC 2.1 to 2.3 U2, 11.0 and 12.0; at NE-3.1 and SX-2.0 it stops with "storage rules … not known". Make it a `check` row, or run with `--rules`. The dialect is `MF:SX-2.0`; `SE-2.0` is unknown.
2. **Releases:** the rows cite ED 7.0 and VC 12.0 only, and none cites VC 2.3. The 2.3 U2 page of HRLHLHCLANU045F004 has the same REPOSITORY rule and the same rule for arguments, as far as I read. Cite it, and run the main rows at VC 2.3 too.
3. **MUF-084 refuses too late.** A function that names itself is known before the run, so refuse it there with nothing executed. Only recursion through a CALL by item may wait for the second activation. Two rows.
4. **BY VALUE is incomplete (MUF-055, 056).** The argument must be numeric, object or pointer (HRLHLHCLANU045F004). The parameter is at most 4 bytes (32-bit) or 8 (64-bit), and not COMP-1 or COMP-2 (HRLHLHDPF602). Each needs a refusal row.
5. **MUF-080 omits half of its page, and contradicts today.** The page also says that evaluation goes on "until the final truth value is determined", and negated conditions "if and when it is necessary". That supports not activating, but does not settle it. Today `IF N = 1 AND E (N + 9) = 1` with N = 2 runs for MF without a warning, although the subscript is out of range. Decide one rule for both, or say why functions differ.
6. **MUF-079: the exit status is a look at RETURN-CODE too.** Add: the function sets it, and the program then ends by GOBACK or STOP RUN without naming it. Say whether such a program stops by default.
7. **The other unsettled rows are really open:** 016, 032, 056, 072, 073 and 081. In 081, also cover a change through an EXTERNAL item, not only through the parameter.
8. **Statements missing:** subscript, reference modifier, PERFORM TIMES, VARYING FROM and BY, SEARCH WHEN, INSPECT, UNSTRING, STRING delimiter, SET, WRITE FROM, RETURNING of GOBACK and STOP RUN, level 88. "A numeric function must not be specified where an integer operand is required" (same page) needs its own row, for `PIC 9V9` and for an integer result.
9. **Receivers missing:** `COMPUTE X = F (X)`, `ADD F (X) TO X`, and `MOVE F (I) TO T (I)` where F changes I. The MOVE page evaluates the receiver's subscript "immediately before the data is moved".
10. **MUF-069 is too broad.** HRLHLHPDF804 excludes identifier-7 to -10 only. Name the phrase of each; for the forms the page does not exclude, a refusal is "not yet".
11. **Result types missing:** COMP-3, COMP-5, COMP-1 and COMP-2, PIC N, edited, signed with SIGN SEPARATE, and a group with OCCURS DEPENDING ON (maximum length, HRLHLHPDF620S007).
12. **State missing:** CANCEL of the program that refers to the function (its state stays), a function reached from a declarative or a SORT procedure, EXIT FUNCTION in a GLOBAL declarative (forbidden, HRLHLHPDF907), and a file still open at the end of the run.
13. **Expected results to write out:** 037, 039, 064 and 078 say "as MOVE", "as COMPUTE" or "as from a program"; 095 says "as today". Give values and messages. MUF-101 and 102 are rules for the tests, not cases. MUF-021 rests on a drawing that I could not read as text.
14. **Graph (097 to 099):** add recursion, a function changing an EXTERNAL item, and the point of 080 as `unknown`. Name the edge type, and give a row for `find callers`.
15. **The split works.** (a) alone runs the vendor's `usedef`; `factorial` needs (b). Functions in a source of their own need (c), so I would weigh (c) before (b) for real programs. For Java, 089 is right: a refusal before anything is written, naming the function. Add `check --for java`, and a source whose function is never referenced.
16. **Guide:** no row names a page in docs/using. The user needs the REPOSITORY paragraph to write, the points with their settings, and the limits of (a), with a tested example.
