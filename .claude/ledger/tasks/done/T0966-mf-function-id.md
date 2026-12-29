---
id: T0966
title: Micro Focus - user functions, FUNCTION-ID, are refused
short: MF 自定义函数 FUNCTION-ID
state: merged
priority: high
size: L
estimate_h: 8
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0966
branch: t0966-function-id
depends: [T0913]
claims: [function calls in crates/cobaltite-ir, interp, java, llvm]
progress: 100
actual_min: 172
commits: [1450d6f6c, 8d48ee950, 167490d7f, 35a2bd201, 355f696a3, 8bd0463bb]
batch: 297
updated: 2026-12-30 05:28
---

## Brief

FUNCTION-ID programs (127OAGyIpSHVoLyIEU01sA, HRLHLHEXAM05): research first (since which release, REPOSITORY, arguments by reference, RETURNING, recursion), then a case table, then run, compiled and Java. Look at what other dialects have already. Evidence and program of each: /home/demo/.cobaltite/patches/examples/micro-focus.tsv and the task file of T0950. Try each on the newest build first (T0950 used an older one).

## Log
- 2026-12-30 PM: design passed at 35a2bd201; slice 1 to be coded. The message of MUF-290 and the guide name the way out SSRANGE"2", with one test that such a function runs. Integration review: a function with USING A B where B REDEFINES A meets neither gate nor MUF-281 -> row and gate entry added by the designer.

- 2026-12-29 08:31 manual-researcher: case table for part (a) begun in t0997-mf-research (reading and table only).
- 2026-12-29 09:12 manual-researcher: table corrected for Review 1, all 16 points, cfc7a55f5. No code.
- 09:31 manual-researcher: a page says it outright that conditions end when their value is found; added to MUF-080, 108 to 111, 9fc868cae.
- 2026-12-29 23:18 runtime-engineer: loop 1 started (design page and table for part (a), design files only).
- 2026-12-29 23:30 runtime-engineer: internal design and table ready for rules-reviewer, 1450d6f6c. No code, nothing compiled.
- 2026-12-29 23:43 runtime-engineer: design corrected for design-review-2, all points, 8d48ee950.
- 2026-12-29 23:49 runtime-engineer: design corrected for Review 3, 167490d7f.
- 2026-12-30 00:01 runtime-engineer: K1 (MUF-290 gate, 291 and 292 slice 2) and MUF-293 (slice 4), 35a2bd201; 218 rows, slices 81, 43, 72, 17, 5.
- 2026-12-30 00:07 runtime-engineer: 355f696a3, design only: MUF-294 (gate: B REDEFINES A, both parameters), 295 (slice 3, UCA067), 296 to 298 and 301 (slice 1), 299 (gate: longer view, NOBOUNDOPT), 300 (slice 2); SSRANGE"2" in the words of 290. 226 rows, slices 87, 44, 73, 17, 5.
- 2026-12-30 00:10 runtime-engineer: 8bd0463bb, design only: MUF-302 (message of 290 before 3.0) and 303 (table on the parameter) in slice 1, V REDEFINES R in 282. 228 rows, slices 89, 44, 73, 17, 5.
- 2026-12-30 00:04 runtime-engineer: loop 2 of slice 1 started; no machine, nothing is compiled.
- 2026-12-30 01:15 runtime-engineer: slice 1 written, NEVER COMPILED, no test run: patches/batch297/t0966/code-slice1.patch on 8bd0463bb, uncommitted in the worktree.
- 2026-12-30 02:00 runtime-engineer: compiled, code review 1 corrected (8 points), MUF-304 to 311 new (97 rows), unit test green; patch renewed.
- 2026-12-30 02:10 runtime-engineer: code review 2 (ENTCOBOL in is_own_function; SIGN of a group) and design-review-late-rows.md (points 1 to 4) done; MUF-029 stays `defect`. r10.txt, r11.txt; patch renewed.
  - SIGN of a group was more than the message: PIC 9(4) and PIC X(4) in such a group were refused though alike. `is_same` in prototypes.rs compares the sign of signed items only now (HRLHLHPDF40M), also for call prototypes; MUF-041, 042.
  - micro_focus_prototypes, examples of calls.md: red on the base alone too (base2.txt).
  - MUF-306 names a numeric item only, not a numeric-edited one: NUMERIC is not asked of an edited item.
- 2026-12-30 02:12 runtime-engineer: test of a CALL with a prototype and SIGN of a group (micro_focus_prototypes), signed item in the groups of MUF-042, page in MUF-041; r12.txt; patch and commit-message.txt beside it.

## Time

- 2026-12-29 08:31 → 08:41 manual-researcher
- 2026-12-29 08:55 → 09:12 manual-researcher
- (in the time of T1003)
- 2026-12-29 23:18 → 23:30 runtime-engineer (12 min)
- 2026-12-29 23:36 → 23:43 runtime-engineer (7 min)
- 2026-12-29 23:45 → 23:49 runtime-engineer (4 min)
- 2026-12-29 23:59 → 2026-12-30 00:01 runtime-engineer (2 min)
- 2026-12-30 00:04 → 01:15 runtime-engineer (code, slice 1; 64 min without the stop by the limit)
- 2026-12-30 01:14 → 02:00 runtime-engineer (compile, code review 1, unit test, slice 1; 46 min)
- 2026-12-30 02:00 → 02:10 runtime-engineer (code review 2 and the design review of the changed rows; 10 min)

## Result

### Code of slice 1 (on 8bd0463bb, uncommitted; compiled and tested)

Patch `/home/demo/.cobaltite/patches/batch297/t0966/code-slice1.patch`. The base b2e5eb195 does not compile without the PM's four fixes: they are in the worktree, not in the patch (`base-fixes-used.patch` beside it).

- Tests in the pool, logs in `~/.cobaltite/scratch-moved/t0966/logs`: r6.txt (interp, runtime, ir, call, strings, coverage, flow) and r7.txt (last state). `user_function_cases`: 21 passed, 1 ignored (MUF-298, waits for UCA072 of T1009). three_ways of its programs: 0 differ. `cargo check --workspace --tests`: no warning.
- Red, and red with the same words on the base alone (base1.txt): linkage_part_cases 4, call_cases 2 (calls-1043, 947, Java), jacoco_report_maps_to_the_cobol, the_graph_has_what_the_runs_show, UCA066 in unspecified, parts_beyond_a_parameter_hrlhlhexam04, options dump, design_cases (calls, LKP-079, PHV-405), dialect_questions, UAR020. Unspecified.java differs from the registry only at UAR020 and UAR027 (corrected in unit297, 4a5cc9129); its rows of UCA079 to 081 are those of the generator.
- results_of_run against the base: 2 programs, only the message (types.rs, functions_of_the_user_named_as_intrinsic_ones, TRIM and REVERSE); both refused before and now. The commit names them in `Changed-results:`.
- Code review 1: 1 numbers of functions by the rule of the intrinsic ones (MUF-304 to 307); 2 STRING (308, 309); 3 line in not_yet.tsv; 4 forms added to 274, 280, 281, 129; 5 MUF-310; 6 MUF-311; 7 line of the error in 029, the warning of UCA081 in run and compile; 8 each message names its way out.
- Found by the tests and corrected: SIGN was taken as written where it is only the default (nearly every program was refused); a paragraph with the name of a function was not refused; the graph had no `user-function` and `any` in place of `update`; without REPOSITORY the check of the argument of TRIM took the function of the user (now the intrinsic one, MUF-015; the older test in types.rs expected the other and is changed).
- Rules in place of questions for the release: `user-functions`, `user-functions-with-entcobol`, `ssrange-2-checks-parts`. Native meta VERSION 51. Graph FORMAT 25 (main has 24).
- For the designer: `FUNCTION F ()` (part of MUF-281) is not in the grammar, the message is "not understood"; the row says so now, as MUF-021 does for "Incomplete parse". MUF-029 is `defect`: the error names file and line, but not the function, which the row wants "as for a called program"; decide which of the two is meant.
- MUF-008: only a reference to a function which is not there is refused.

### After Review 3 (167490d7f)

214 rows, MUF-276 to 289 new; slices 80, 41, 72, 16, 5. Of the 80 of slice 1, 11 are gate rows and 8 test what is refused or found today or needs no code of its own (093 to 096, 140, 148, 241, 113).

- 1: RETURN-CODE before STOP RUN is MUF-276, slice 2. 2: the page has the list of what slice 1 takes, and a table which gate row refuses each later row (script: 132 rows, each once; 108 and 109 have no function). 3: reach is `can_share`; MUF-278 operands, 279 receivers. 4: 043 in slice 3, its comparison marked as new; edited pictures are refused in slice 1.
- Small: 274 is cut into 274 and 277 to 284, each form with its words and a program of its own. 287 (EVALUATE, object which is no condition) is a point; 288 UNSTRING apart; 289 the clock.
- Exception to "only what the run meets": 287, as the run cannot look at a function which it does not activate.

### After design-review-2 (8d48ee950; replaces the two steps, 231, 083, 249 and the needs from T1126 below)

200 rows, MUF-252 to 275 new. Five slices, listed with their rows in the page: 1 core (63), 2 order (41), 3 forms (76), 4 conditions (15), 5 receivers (5, needs T1126).

1. 231 and 083 look in the run: input and output are noted when done, by channel; 249 is settled (not activated). Rows 252 to 255, 270.
2. 229: the caller compares nothing of another unit. The run notes which units are entered, with what each keeps (known for the unit): refused at the second entry. Row 256 for the first execution, 257 for the limit of the simple rule.
3. Table "Functions this design uses": exists with file and line, or new, and the answer when not known.
4. Arguments have a role of their own; ends, blocks and `known` are in the needs from T1126.
5. Functions in a receiver's subscript are slice 5; until then MUF-271 refuses them. Rows 271 to 273.
6. 225: the bytes of the operands are held; in slice 5, as it is a receiver.
7. Rows 259 to 269. The sent function beside a receiver's subscript in STRING, UNSTRING and INSPECT is the point (268).
8. Column check corrected for 17 rows. 9. MUF-251 has the subject of EVALUATE and the subscript in a combined condition.

Small points: 239, 124, 028, 084, 089, 103, 104 corrected.

Found outside the task: `PERFORM FUNCTION INTEGER (2.5) TIMES` runs for MF, though xgo1742952254119 (VC 12.0) wants an item of the Data Division (MUF-118 refuses the user function there); `STOP RUN RETURNING 3` is refused for MF, though qki1742952401931 has RETURNING. Both seen with the main binary of 2026-12-29 00:53.

### First hand-over (1450d6f6c)

Loop 1, for review: `design/mf-user-functions.md` (241 lines), `design/cases/mf-user-functions.tsv` (176 rows, MUF-223 to 251 new; 150 to 222 stay reserved for T1047 and T1048, commit b0567461e), three points in `docs/evidence/micro-focus.md#mf-user-functions`. The reviewer also has to read the answers to Review 1, below.

- **Two steps of code.** Step 1 (definition, references in statements, IF with one simple condition) can be coded alone. Step 2: AND/OR/NOT, EVALUATE, UNTIL, SEARCH WHEN, coverage of conditions (MUF-071, 080, 083, 108 to 111, 119, 234, 235, 248 to 250). Until then MUF-251 refuses them.
- **Changed against the answers to Review 1:** 131 is settled by the pages of ADD and Multiple Results (10); 083 is a point, as vir1742952952903 says "derived separately for each WHEN clause"; 112 is refused at the end of the run by default, as MLB-051; 033 is a point; 021 and 027 are "not yet", as no page excludes them; 081 is compared in the run, so it stops only where the bytes really differ.
- **Points to register with the code:** eight, in the table "Refusals" of the page.
- **Weak spots for the reviewer:** 231 (two functions which can both do input or output) refuses before the run also where the DISPLAY is never reached; 235 reads the list "relation, class, condition-name …" of pbj1742953047391 as binding, not as time.
- **Needed from T1126** (section "What is needed from the design of operands"): `operands` answers for a block end; the check of the finished list goes over the blocks of a statement; `Received` is a turn between two receivers. Its page is not on this branch, so it is named without a link.
- **Not run:** `design_cases`, `manual_pages`, `every_form`; a script checked columns, ids, page IDs against `editions.tsv`, files and links.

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

### Answers to Review 1 (manual-researcher, 2026-12-29 09:12, cfc7a55f5)

147 rows, MUF-001 to 149 without 101 and 102 (now rules for the tests in the design page); 8 unsettled: 016, 032, 056, 072, 073, 079, 081, 131. Not run: `design_cases`, `manual_pages`.

1. 093 is a `check` row; run stops there for its storage rules unless `--rules` is given.
2. Main rows cite VC 2.3 U2 ja and run at 2.3 and 12.0. That manual has no HRLHLHCLANU013 and only one page for conformance.
3. 084 before the run; 104 for a ring through other functions; 103 at the second activation.
4. 105 to 107. The releases differ: 2.3 takes COMP-1 and COMP-2 and has only the limit of 8 bytes.
5. Settled, so no registered point: 080, 108 to 111. Pages vir1742952952903 (VC 12.0), HHPFCHPERF0H (ED 7.0), pbj1742953047391. It follows from the pages, no page has it as one sentence. The silent run of the subscript is right for IF and UNTIL.
6. 112 to 114. To confirm by the PM: 112 takes the RETURN-CODE from before the reference as exit status, with a warning. MLB-051 of T1022 refuses at that place by default.
7. 081 has EXTERNAL and called programs.
8. 115 to 125. PERFORM TIMES and VARYING exclude a function by "described in the Data Division"; SET, SEARCH ALL and RETURNING are "not yet".
9. 130 to 133. ADD F (X) TO X (131) belongs to the point of 081.
10. 069 split into 126 to 128, and 129 for every phrase without a row.
11. 134 to 139.
12. 140 to 143.
13. Values and messages are in 037, 039, 064, 078, 095; 021 says that the page names no contained unit.
14. 097 to 099, 144 to 146. The point of 080 is settled, so the `unknown` row is that of 081.
15. 147, 148; 089 stays.
16. 149: `docs/using/functions.md`, three languages, written with the code.

### What (c) costs: functions in a source of their own

- **Needed:** the outside name of a function (its name, or AS); FUNCTION-ID ... IS PROTOTYPE; the entry in REPOSITORY with AS; finding the function in the other sources of the command line, as a called program is found; OPTIONAL and OMITTED with the omitted-argument condition and run-time error 203.
- **There already:** the comparison with a prototype (`prototypes.rs`, `prototypes/called_as.rs`), the finding of programs in other sources (`calls.rs`), and everything of (a).
- **Not needed:** several activations at once, LOCAL-STORAGE, an .rdf file. Without a prototype the vendor needs the external repository; ours: the definition in another source of the command line takes its place, with a message when neither is there.
- **Risk:** the rule for that last case is ours. OPTIONAL and OMITTED can be split off as a step of their own.
- **Against (b):** (b) changes how storage and PERFORM ranges are held in run and compiled programs, and adds a second implementation in Java; (c) adds names and checks on top of (a). (c) looks smaller, and is what real programs with shared functions need; (b) is what `factorial` needs. Recommended: (c) before (b).

### Point 5, a direct source (2026-12-29 09:31)

The feature table of the Compatibility Guide (compatibility-guide-97, HP MPE/iX 5.0, since LEVEL II COBOL): "Conditional expressions evaluated left-to-right", "Conditional exps: evaluation ends when value found". The answer above, that no page has it as one sentence, is replaced by this.
- 2026-12-29 16:00 pm: no agent works on it; back to planned for batch 296, what is written stays as recorded above.
- 2026-12-29 23:29 pm: MUF-112 confirmed: refused by default at the end of the run, only where the function really left RETURN-CODE different; a point like MLB-051

## Review 2 (RETURN)

T0966 part (a), design loop 1, 1450d6f6c: **RETURN**

I read the design, all 176 rows, the answers to Review 1, `evaluate-when.md` (3d50e85df) and the main cited pages of VC 12.0 and ED 7.0. I did not open every cited page or the 2.3 U2 Japanese pages. Small programs were tried with `run` of the main binary; no compiled or Java trials.

**Must change (1 to 6 before any code)**

1. **Programs with a certain result are refused (MUF-231, 083, 249).**
   - "If both can show, read or write something outside" is a possibility. It refuses `f(1) + f(2)` where the DISPLAY is only on an error path. It also refuses two functions that read different files, where no order is visible.
   - A function with a `CALL` by an item "can" do anything, so it falls under 231 too. That contradicts MUF-233 ("not refused for a possibility").
   - Look in the run, as for 081: did the first activation really do output or input, and does the second one too? The subject in 083 has the same fault: if the first `WHEN` matches, both readings give one activation.
   - Rows needed: DISPLAY not reached, two different files, `CALL` by an item in both, first `WHEN` matches.
2. **MUF-229 cannot be built as described.** The caller is to hold and compare bytes of the function's own `WORKING-STORAGE`.
   - `Place` and `Area` (`cobaltite-ir/src/lib.rs:1175`) reach own, parameter, external, outer and based storage, never that of another unit.
   - Before the first activation those items do not have their `VALUE` yet (step 3 of "At an activation"). The comparison would then differ although the function changed nothing: a false refusal at the first execution.
   - Say who compares, where, and what counts as "before" at the first activation. Add the row: item with `VALUE`, function leaves it unchanged, first execution.
3. **The analysis behind 081, 229 and 231 does not exist, and the design presents it as there.** `Effect` (`semantics/src/calls.rs:188`) is "what a program does with a parameter". I found nothing in it on `EXTERNAL` items, own `WORKING-STORAGE` or input and output. List these as new parts, with what is assumed when unknown.
4. **The check across blocks would stop MUF-228 with an internal error.**
   - In `MOVE addup (X change (X)) TO Z`, the activation of `addup` is sent X, which `change` has changed. `evaluate-when.md` has only `Role::Sent` and `Role::Received`, and `Sent` in a MOVE is `Once`, so step 6 there reports a gap. The page wants 12.
   - Arguments need a role of their own. `operands` takes an `Operation`, not an `End`.
   - `known` takes one list of operations, so it cannot see an activation either. Java will need that for WHN-168; add it to "What is needed".
5. **A sender beside a function in the receiver's subscript has no row, and the general rule makes it a point.**
   - `MOVE X TO T (change (X))` and `MOVE T (I) TO A (next (I))` are settled by the MOVE page: "MOVE a(b) TO temp", then the receivers. So the old X is sent.
   - `ADD X TO T (change (X))` is settled by `uuc1742953047803` in the same way. Add rows, and name the sender in the table "Order of evaluation".
   - Splitting a MOVE into one operation for each receiver also needs its sender held. That is T1126's work and is not among the "first three" that `activations.rs` would do alone. So step 1 either depends on T1126 or refuses this form; T1126 is not in `depends`.
6. **MUF-225 rests on a wrong reason.** The value needs no description: the bytes of the operands (I) can be held before the activation, as 081 already does. Build it, or say "not yet" without that reason. The same question for ADD, SUBTRACT, MULTIPLY and DIVIDE has no answer.
7. **Forms without a row:**
   - A user function inside an intrinsic one: `FUNCTION MAX (addup (1 2) 3)`, `NUMVAL (addup-text (X))`, `LENGTH`. Only the reverse is there (035).
   - An operand whose place changes: `T (I) + change (I)`. Which bytes are compared, and what if the new I is out of range? The comparison itself must not raise the subscript error.
   - `COMPUTE T (I) = F (I)`, `ADD F (I) TO T (I)`, `GIVING` with several receivers, `REMAINDER`.
   - Receivers of STRING, UNSTRING and INSPECT with a function in the subscript, or a subscript which the sent function changes. The UNSTRING page has its own times (`bwn1767610611286`).
   - `CALL "SUB" USING T (addup (1 2))`: the argument is a data item, only its subscript has the function. 126 to 128 do not cover it.
   - A size error in an argument (037) when the statement has `ON SIZE ERROR`: is that phrase taken?
   - `REPOSITORY` with one name both with and without `INTRINSIC` (must be identical), and `FUNCTION ALL INTRINSIC` beside a user function with an intrinsic name (`ekk1775816624444` forbids it).
   - `EVALUATE` with `THRU`, `ALSO` and several `WHEN` before one statement; `addup (T (ALL))`; `seven ()`.
8. **The column `check` contradicts the page.** The page says `check --for` tells every "not yet" and every point that the source alone decides. These rows have `n/a`: 016, 032 (literal), 056, 059, 061, 062, 083, 085, 086, 088, 092, 122, 124, 129, 225, 231. Put `no` where the refusal stays before the run, so that a test is owed.
9. **MUF-251 omits the subject of EVALUATE** ("WHEN of SEARCH and EVALUATE") and a function in a subscript inside a combined condition, `A = 1 AND T (addup (1 2)) = 3`. Both would pass step 1 unrefused by the row.

**Small points**
- 239 leaves out 083, 112, 231, 237, 245, 246 and 249: each point needs its test at `unguaranteed` in both ways.
- 124: the STOP page says more than size and type. Identifier-1 "must not be a function-identifier" if it is a POINTER, which suggests that others may be. `qve1742953075164` has "in most places that intrinsic functions may be invoked". "Not yet" stays right; correct the source text.
- 118: the page supports the refusal, but `PERFORM FUNCTION INTEGER (2.5) TIMES` runs today. Say why the two differ, or report it to the PM as an open point.
- 028 gives no status: write the number, also for `STOP RUN` after the function set RETURN-CODE.
- 089 and 084 give no words of the message. Write them, so that a syntax error cannot pass as the refusal.

**What holds**
- Arguments by reference, by content and by value, their order, `RETURNING`, state between calls, conditions that stop early, 130 to 133, and 056 as a point all agree with the pages.
- 083 is rightly a point: HRLHLHPDF903 and `vir1742952952903` differ. Only the place of its refusal is wrong.
- 112 follows the PM's decision and refuses only where the register really differs.
- 081 compares in the run, which is right.
- Trials agree with 037, 064 (`00150-`) and 065.
- An end of its own, `End::Activate`, and the hidden item for each result are sound. `sections.rs` already does the same for sections.
- Java refuses before it writes, and 147 and 148 cover it.

**Can step 1 be coded and tested alone?** Yes in its cut, once 1 to 6 and 9 are settled; 231 and 229 belong to step 1. With 5 it needs T1126 first, or a refusal of functions in receiver subscripts until then.

**Line for `cases.md`:** "Bytes compared before and after a call: can the code that compares reach that storage, and has it its first value yet at the first execution?"

## Review 3 (RETURN)

T0966 design, second correction, 8d48ee950: **RETURN**. Four points, all in slice 1; each is short. The five slices, the common rules and the rest of slice 1 are right.

I read the diff, the whole design page and the changed rows. I looked up each "exists" line in the code and counted the slices by script: 63 + 41 + 76 + 15 + 5 = 200, each row in one slice. Nothing was compiled.

**Must change (slice 1)**

1. **MUF-028 and the gate contradict each other.** 028 is in slice 1 and has `MOVE 5 TO RETURN-CODE` in the function. MUF-274 refuses a function with RETURN-CODE in slice 1. Move the second half of 028 to slice 2.
2. **The gate does not name every form left out.**
   - The page says it is "a list of what is taken", but covers only place, arguments, neighbours and the statements of the function. The list itself is not given. Write it: statements, kinds of argument, kinds of result, clauses of FUNCTION-ID, forms of REPOSITORY.
   - No gate row has these forms of definition and name, whose rows are in slice 3: 009, 014 (`INTRINSIC`), 016 (ENTCOBOL with an intrinsic name), 017 (`AS`), 018, 019 (another name behind END FUNCTION), 023, 060 (63 parameters), 142, 263, 265, 266. Without a refusal, 019 or 060 could run without a word.
   - Say also that a receiver counts as reached if it, or its subscript, is an argument by reference: `ADD F (X) TO X`, `MOVE F (I) TO T (I)`, `COMPUTE T (I) = F (I)` (131, 132, 260 are slice 2). "Only a receiver" is exempt in the text, so the gate would let the last two through.
3. **"An own item of the caller that is no argument is out of its reach" is wrong.** In `COMPUTE Z = Y + f (X)` with Y REDEFINES X, or with a group around X, or `T (J) + f (T (I))`, the function changes the operand. The test has to be `can_share` with each argument by reference, not "is it an argument". Correct the sentence and the table line, and add these forms to 274.
4. **MUF-043 has no code to rest on.** `has_same_definition` is listed as existing, with only a new call. Its `is_same` (`prototypes.rs:1119`) compares the text of edited pictures and never asks for DECIMAL-POINT IS COMMA or the currency sign. `ZZ9.99` in two units of which one has the clause would pass as alike. List that comparison as new, or move 043 to slice 3 and let the gate refuse it.

**Your questions**

- **Review 2:** points 1 to 9 and the small points are answered, except 118 (below).
- **"Exists / new":** the other lines are right: `effect` 1702, `Effect` 190, `targets` 2107, `can_share` 26, `shares` 176, `hold` 210, `keeps_addresses` 189, `mark_point` 72, `enter_program_at` 1333, `place_returning` 1308, `is_called_again` 938, `call_found_to` 4183, `section_functions` 281. `watched` is in `cobaltite-ir/src/undefined.rs`, line 864; the table says only "in the IR". `can_share` and `hold` are private to `held.rs`.
- **229:** the simple rule is sound and can be built. It needs no bytes of another unit and gives no false refusal at the first execution (256). It still refuses programs with a certain result (257); that is told as a limit, with a remedy that works.
- **Slice 1 alone:** yes, after 1 to 4. It needs nothing from T1126. A ring of functions without CALL cannot arise there, as each must stand in front of its user.

**Only slices 2 to 5 (no reason for the return)**

- **249 (slice 4):** the first form, `WHEN f (X) = 2`, is settled by `pbj1742953047391`, which speaks of conditions. The second, `EVALUATE A WHEN f (X)`, is an object and no condition. The page uses "as if each selection subject and selection object were evaluated" as evidence for the subject (083) and sets it aside for the object. Keep the second form as a point, or give a page for it.
- **268 (slice 3):** "both are evaluated once at the start" is not what the UNSTRING page says. `bwn1767610611286` has the subscripts of identifier-2 to -6 "immediately before the transfer of data into the respective data item", and in another sentence INTO "once, immediately before the examination of the sending fields". Cite both and decide UNSTRING apart from STRING and INSPECT.
- **Channels (slice 2):** say whether `ACCEPT ... FROM DATE` or `TIME` counts as the terminal. It should not.
- **118 (slice 3):** `PERFORM FUNCTION INTEGER (2.5) TIMES` runs today, although the same sentence of the page would exclude it. Still not told; the PM may want a task.

**Small point (slice 1)**

- 274 joins about ten forms with the words "not supported yet: " only. Give each form its words and a program of its own, as 251 and 271 do.

**Line for `cases.md`:** "A feature built in slices: does each row of a later slice have its refusal in the earlier one, also those about names and definitions, and does no row of the slice use what its gate refuses?"

## Review 4 (PASS)

T0966 design, 167490d7f against 8d48ee950: **PASS** for slice 1 (80 rows) and the common rules

I read the diff, all changed rows and the 80 rows of slice 1 against the list of what is taken. By script: 80 + 41 + 72 + 16 + 5 = 214, each row in one slice. Each row of slices 2 to 5 is in exactly one line of "Which row refuses what", except 108 and 109, which have no function and are named under the table. Nothing was compiled.

**The four points are settled**
1. **028 and 276:** RETURN-CODE is out of slice 1. 028 has the status 0, and 276 is in slice 2 behind 274.
2. **Gate:** it is now a list of what is taken, for definition, header, data, statements, parameters, arguments, result, place, neighbours and unit. I found no row of slice 1 that needs something the list refuses. Rows 274 and 277 to 284 have one program and its own words for each form.
3. **Reach:** it is asked by `can_share` with each argument by reference, and an operand in LINKAGE always counts. 278 has REDEFINES, the group around the argument and `T (J)` beside `T (I)`; 279 has the receivers and their subscripts. The arguments of the function itself are rightly left out.
4. **043:** it is in slice 3, with the comparison of DECIMAL-POINT and currency sign listed as new. Slice 1 takes no edited picture (281), so `has_same_definition` is enough there.

The small ones are settled too: the place of `watched`, `can_share` and `hold` as private, the words of 274, ACCEPT FROM DATE and TIME (289), and UNSTRING on its own (288). 288 agrees with `string-subscripts.md`.

**MUF-287 (slice 4): the exception is right, but its test is incomplete.** The run cannot look at a function that it does not activate, so deciding by what the function has is correct. But "input or output, or something it keeps" leaves out what it can change for the caller. In `EVALUATE A WHEN 1 ... WHEN change (X)` with A 1, X has another value by one reading only. The same holds for an EXTERNAL item and RETURN-CODE. As written this would run without a word. Add these and a row before slice 4 is coded.

**Notes, no change needed before the code of slice 1**
- The page says that the one gate is in `user_functions.rs`, but reach needs `can_share` in `cobaltite-ir`, which semantics cannot use. The table "Functions this design uses" has it rightly in `activations.rs`. In the code, the refusals of 278 and 279 come from the lowering, still before the run, and `check --for` has to tell them (column `check` is `no`, so a test is owed).
- 284: "in a unit test" and "with coverage" depend on the command, so `check` cannot tell those two. Their tests are of `cobaltite test` and of `run` and `compile` with coverage.
- 118 stays open for the PM: `PERFORM FUNCTION INTEGER (2.5) TIMES` runs today, against the same sentence of the page.

## Review 5 (RETURN)

T0966 slice 1, code review 1 (code-slice1.patch on 8bd0463bb): **RETURN**. Read only. I ran the main binary for intrinsic functions only, and did not compare zh/ja sentence by sentence.

Must change:
1. **A numeric result goes to places its page excludes (wrong result, no message).** `MOVE F (X) TO C` with R `PIC 9(4)` and C `PIC X(5)` runs. HRLHLHPDFA02: "If identifier-1 is a numeric function-identifier, then identifier-2 must be either a numeric or numeric-edited item". `activated_place` (ir/src/activations.rs:130, used at operands.rs `value`) returns a plain item, so only the general MOVE check applies. MUF-064 passes only because its R has decimals. By reading, `IF F (X) = "0006"` and `IF F (X) NUMERIC` run too (HRLHLHCLANU045F004: "only ... in an arithmetic expression"). Main refuses all three forms for `FUNCTION INTEGER (7)`. Needs refusals, plus rows with an integer result.
2. **`STRING ... INTO R` in a function is falsely refused with UCA081.** `STRING "abc" "de" DELIMITED BY SIZE INTO R` as first use of R `PIC X(5)`: checks.rs:260 counts `into` as used, so the run stops with "nothing has given it a value" although all 5 bytes are filled. UNSTRING got an exemption (`is_returning`, ir/src/undefined.rs), STRING did not. No row. The design wants marks per byte: filled bytes known, the rest marked.
3. **three_ways will go red.** Java's new refusal "not supported yet: the user function ... in Java" has no line in three_ways/not_yet.tsv, and three_ways.rs:492 fails on a refusal without one. The corpus collects the programs of the new test file.
4. **Refusals without a test at their place** (user_functions.rs): defined twice; section with parameters; a POINTER or OBJECT REFERENCE item without ADDRESS OF; SET of anything else; DISPLAY UPON another device; STOP RUN with a value; LENGTH OF as argument; CORRESPONDING; a table, alphabetic, boolean or BLANK WHEN ZERO parameter; modifier without arguments; argument "of this program"; function name equal to a constant, paragraph or file. `every_statement_is_decided` only compares lists.
5. **Statements taken in a function but never run in a test:** STRING, UNSTRING, INSPECT, SEARCH, SET, EVALUATE, SUBTRACT, MULTIPLY, DIVIDE. Point 2 is hidden by this.
6. **`$SET DEFAULTCALLS"1024"` in front of a function has no gate entry and no row.** `Lowerer::header` makes R the first parameter, so `callee.returning` is `None` and activations.rs:91 gives a bare "not supported: F (X)" without cause or remedy.
7. **Tests weaker than their rows or docs:** MUF-029 wants line and function in the error, but only the subscript text is checked. The guide says UCA081=unguaranteed gives "a warning"; no test checks it, in run or compile.
8. **The guide (en, zh, ja) says each "not yet" message "names the way out".** ADDRESS OF, pointer items, CONTENT-OF and "defined twice" have an empty remedy. Add the remedies or correct the sentence.
Note: the worktree now also changes `sum_of` (statements.rs) and `unused_half.rs` (ir, java), which are not in the patch or this task. They need their own reason or commit.
No fault found in: activation and state (WORKING-STORAGE kept, PERFORM and ALTER reset, CANCEL), order and count of evaluations, reach by `can_share`, reordering behind the programs, CALL/CANCEL by item, Java's refusal before writing, graph `user-function`.
Line for cases.md: "A value put into a hidden item: do the rules for what it was (function, expression) still apply, or only those for an item?"

## Review 6 (RETURN)

T0966 slice 1, code review round 2 (saved patch, 76 files): **RETURN**, one point. I read the patch; the test counts are yours, I did not run the new tests.

1. **The TRIM change is right for MF as it comes, but wrong for DIALECT"ENTCOBOL".** HRLHLHCLANU013 supports the new default: without REPOSITORY the name is the intrinsic one (MUF-015). In ENTCOBOL a reference with the word needs no entry (qve1742953075164), and MUF-016 says it is not told which function is taken. `is_own_function` (semantics/src/types.rs:1656) asks only `user_functions`, not `mf_dialect`.
   - Case: ENTCOBOL, own `FUNCTION-ID. TRIM` with a `PIC 9(3)` parameter, `COMPUTE Z = FUNCTION TRIM (N)`, no REPOSITORY. Main's `check` has no finding on it. By the patch it gets the sure error "N is a number, but the argument of TRIM has to be of letters", and run shows that beside the gate's "has the name of an intrinsic function".
   - Fix: in ENTCOBOL a definition in the source counts as before, so only the gate speaks. Add an ENTCOBOL line to the test in types.rs.

Round 1: points 1 to 6 and 8 are settled. Point 7 is settled but for MUF-029: its row is `defect`, as the message has file and line but not the function. Its source says "as for a called program", so I would correct the row; that is the designer's decision and does not hold this patch.
The other corrections (default sign, paragraph named like a function, `user-function` on the step) are right. No new fault found in the STRING marks of run and compiled.
Doubt, not checked (missed before): an argument whose SIGN comes from its group may be refused with two equal descriptions in the message, as `description` shows only a SIGN written on the item.
Outside the task: nothing.

## Review 7 (RETURN)

T0966 slice 1, changed design rows (`git diff 8bd0463bb -- design/`): **RETURN** (points 1 to 3). Trials were with the main binary, whose grammar this tree does not change; the tree's own binary was not run.
1. **MUF-281, `seven ()`: the new expected result comes from the program and is wrong for the form the row names.** `SEVEN ()` without FUNCTION does parse (`functionWithoutKeyword`, Cobol.kg:9185): main says "not supported: SEVEN ()" in MOVE, COMPUTE, IF and DISPLAY, so by reading the gate says "with a bracket, as it has no parameters; write the name alone". Only `FUNCTION SEVEN ()` fails: "not understood" in MOVE, "Incomplete parse" in COMPUTE. The test has only `MOVE FUNCTION F ()`. Write the three forms apart, each with its words and a program.
2. **`design/mf-user-functions.md` now contradicts 021 and 281.** Line 83 says the grammar parses "all forms of a reference | unchanged", line 23 that the gate names function, form and remedy, line 336 that "a syntax error cannot pass" for a refusal. Name the two exceptions there. `docs/using/functions.md` mentions neither a contained program nor `()`; as these messages name no cause, the guide has to (line 359 promises it).
3. **The remedy fails for MUF-064 ("as in 304") and is loose in 304 to 306.** "MOVE its result to an item ... and use the item" with PIC S9(3)V99 and then `MOVE Z TO C` (PIC X(5)) is refused again: "C cannot receive a number with decimals"; the same for a comparison with characters. Say "numeric item", and for decimals a numeric-edited one; put the words into the rows.
4. **From a page or rule, correct:** 304 (HRLHLHPDFA02, literally, also VC 2.3 U2 ja), 305 (HRLHLHPDF60C with HRLHLHCLANU045F004), 306 (HRLHLHPDF60H is even more direct: a function "must reference an alphanumeric or national function"; quote it), 307, 308 and 309 (HRLHLHPDFC07), 310, 311 (bit 10, HHMXCHMIXL19). 015 follows the REPOSITORY rule; small: it lacks the TRIM page its test names (GUID-9DE0BF67), and `check` is `n/a` although it now has a refusal.
5. **From the program:** 021 (PM decision; honest as "not yet", no page excludes it) and 281 (point 1). 029 is right as `defect`: the expected result was kept, not bent. The three dialect rules change no expected result; I did not recheck their pages. Slice 1 has 97 rows, as stated.
Outside the changed rows (does not count): the page says "Slice 1 is built", but MUF-298 of slice 1 is still `no-test`.

- 2026-12-30 02:13 PM: design rows changed with the code: reviewer acc22b81c345f1f09, all settled but MUF-042, corrected as he asked (signed item in both groups).
- 2026-12-30 05:28 pm: pushed with the second part of batch 297 (cd678f834).
