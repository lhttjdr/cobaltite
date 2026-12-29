---
id: T0885
title: CALL - valid code refused: parameters in WORKING-STORAGE, COMMON programs, PROGRAM-ID AS, ADDRESS OF, OMITTED, ENTRY
short: CALL 正确写法被拒绝
batch: 296
state: merged
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0885-call-refused
branch: t0885-call-refused
depends: [T0869]
claims: [PROCEDURE DIVISION USING, finding of programs, CALL arguments ADDRESS OF and OMITTED, SET TO ENTRY]
size: L
estimate_h: 4
actual_min: 417
progress: 100
started: 2026-12-29 01:20
updated: 2026-12-29 18:51
---

## Brief

Defects 11 to 16 of T0869 (`tasks/T0869-audit-calls.md`, "## Defects": program, output, expected result and page of each).

- Run, compiled and Java alike; check, lint and graph know the forms too. T0866 changes the lowering of GIVING of GOBACK, EXIT PROGRAM and STOP RUN: stay out of it.
- Done for a defect: its rows of design/cases/calls.tsv are `ok` and its programs in apps/cobaltite-cli/tests/call_cases.txt run (`wrong` becomes `yes`), with the neighbour cases added; docs in three languages where they say something of it.
- One commit for each defect.

## Cases

design/cases/calls.tsv; new rows there.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 01:20 → 02:43 runtime-engineer (83 min)
- 2026-12-29 03:09 → 04:37 runtime-engineer (88 min)
- 2026-12-29 04:38 → 06:10 runtime-engineer (92 min)
- 2026-12-29 06:12 → 06:51 runtime-engineer (39 min)
- 2026-12-29 16:59 → 17:19 runtime-engineer (20 min)
- 2026-12-29 17:24 → 17:53 runtime-engineer (29 min)
- 2026-12-29 17:57 → 18:46 runtime-engineer (49 min)
- 2026-12-29 18:46 → 18:51 runtime-engineer (5 min)

## Log
- 2026-12-29 01:20 runtime-engineer: started
- 2026-12-29 01:35 runtime-engineer: table commit 949efc0a3 (first review of T0869, for T0882, T0884, T0886 too): 260 rows, each with its program; wrong ones are marked and the test fails when one becomes right; new: design/calls.md. calls-161, 090, 172, 177, 104, 112, 175 unsettled; calls-012 a defect.
  New defects found by its rows, none of them mine: calls-254 (Java: the first program uses a parameter it did not get, and goes on), calls-260 (RETURN-CODE as an argument has the bytes of COMP-5, the page says COMP), calls-251 (CASE, T0896). Mine: calls-238, 193, 250 (SET TO ENTRY of a missing program), 240 to 242.

- 2026-12-29 02:03 runtime-engineer: a copy of my target filled the disk of i-062e733718aeab4a7 (168 MB free for about a minute, 17:02 UTC); stopped and removed. "No space left" in runs of others around 17:02 to 17:12 UTC comes from the full disk, not from their code. My target is now built without debug information (about 5 GB instead of 9).
- 2026-12-29 02:30 runtime-engineer: defects 11 to 16 committed, one commit each; second worktree ../koopa-rs-t0885-next (detached, same tip) used for the later ones, to be removed.

- 2026-12-29 02:41 runtime-engineer: the disk of i-062e733718aeab4a7 was full again (0 free at 02:41:43 JST; 98 % half a minute before, while my Java tests were building, among others). My folders are removed, 5 GB free at 02:42. Failures of others with "No space left" around 17:41 UTC come from it.
- 2026-12-29 02:42 runtime-engineer: stopped, as the machine goes down at 02:48. Second worktree removed.

- 2026-12-29 03:12 runtime-engineer: machine i-0df59ad9d056aa3b5. Batch 291 merged, corrections on top. rustc of the shared machine crashed at 03:27 (SIGSEGV of several processes at once, also of others, gone on the second try).
- 2026-12-29 03:42 runtime-engineer: the 4 failures of files_and_calls were the full disk: green now. nested_and_shared failed, a defect of mine in d4cf1bef9: Java did not find programs within a program of a second file ("there is no program"), as is_in_scope went by the number within the file. Corrected, with row 308. calls-009 and 010 are right by batch 291.
- 2026-12-29 03:45 runtime-engineer: 247fa695b merged, the 308 rows in the new form (ids CALLS-001 to 308, same numbers); row 247 now tests its refusal by its message.

- 2026-12-29 04:37 runtime-engineer: precheck of 0f5ed5b1a against aa4e40a60 ok; in review.

- 2026-12-29 05:28 runtime-engineer: batch292 merged (rows CALLS-378 to 385), the four points of the review and the small ones in 1115d9c97. 1: Java knows what an entryCallback can call; the same root in a method which cancels the program that sent it the message (row 389). 2: docs/using/program-names.md in three languages, each example and row tested. 3: `refused_calls` refuses a name of several programs in CALL, CANCEL and SET TO ENTRY with a literal; a name in an item stops the run there (row 392). 4: row 394, test in cics.rs.
- 2026-12-29 05:30 runtime-engineer: the finished batch292 (94d0b1adb) is merged on top; it adds a run rule too, so 71 in tests/files.rs and in semantic-rules.md, and `files.into-with-varying` was missing in the list of rules the probe does not measure. i-08c0835d41f384824 has a load of 200 to 350, so the tests of compiled programs take long.
- 2026-12-29 06:10 runtime-engineer: precheck of 6408a0c6c against 94d0b1adb ok; in review.
- 2026-12-29 07:04 runtime-engineer: points 1 to 6 of review 3 written without a machine, uncommitted and never compiled; needs a machine (see "Fourth round").

## Result

Commits, in order: 949efc0a3 table of T0869; 07b5e194c defect 11; d362c1673 defect 13; d4cf1bef9 defect 12; 013633155 defect 14; 267a71081 defect 15; e90be7579 defect 16.

- 11: a parameter of the WORKING-STORAGE or FILE SECTION is a copy, in all three. Also right by it: calls-254. Refused: STICKY-LINKAGE"2" (calls-247), CICS.
- 13: found by the program-name and the literal after AS; check, lint, project index and graph too. GnuCOBOL: only the literal (cobc 3.2).
- 12: one scope rule for all (`is_in_scope`). GnuCOBOL as before for COMMON (cobc 3.2).
- 14: run and compiled. Java refuses these rows, as it has no records of the linkage section which get an address.
- 15: run and compiled. Java refuses every OMITTED.
- 16: all three. SET TO ENTRY of a missing program does not stop any more.

Then: 1c43e388e merge of batch 291, f36459964 merge of 247fa695b, e09653407 corrections (rule `run.finding-programs`; Java finds nested programs of a second file; Java CANCEL of the main program; rows), 0f5ed5b1a merge of T0882 (aa4e40a60; goes in before this one). The commits before 0f5ed5b1a were not tested singly, and d4cf1bef9 to 1c43e388e are red by themselves.

Tests at 0f5ed5b1a: check without warnings; rules, runtime, semantics 44 result lines; CLI call_cases (366 programs), analyze_sources, graph, calls; interp programs, micro_focus, micro_focus_probes; all of cobaltite-java 29 result lines; no failure. At the tree with batch 291 also ir, graph, native, llvm, backend, project and all of interp, no failure.

Two defects of mine from d4cf1bef9, found by the tests and corrected: Java left out CANCEL of the active main program without a word (calls-032, 307 now 376); Java did not find programs in a program of a second file (row 377).

My rows 301 to 308 are 370 to 377 since the merge, as T0882 has 301 to 369. call_cases.txt runs programs of several files (`*>file`), and row 247 tests its refusal by its message. The rows 089, 161, 170, 171 and 176 are left to T0884, whose branch has the table in the old form: convert it first.

Notes for others:
- The graph joins a CALL with every program of the name in the project; it does not know the scope of contained programs (a private T of one program and a separate T are both joined, `ambiguous`).
- calls-260: RETURN-CODE as an argument has the bytes of COMP-5, the page says COMP (T0886).
- A PASSES edge into the WORKING-STORAGE of an INITIAL program is there although its VALUE overwrites the copy.

## Review 1 (RETURN)

T0885 RETURN: 4 points must change. I read all code hunks of the 7 commits, not every case program. "main" = the built binary of the main checkout. The branch was not run: its behaviour below is from its code.

**Must change**
1. **Java leaves out CANCEL without a word (regression, d4cf1bef9, kept in e09653407)**, `cobaltite-java/src/calls.rs`, `cancel()`: `if !self.world.is_called(id) { continue; }`. `is_called` knows only CALL statements, not a program which the class library calls (entryCallback).
   - Program: `INVOKE entryCallback "new" USING N RETURNING C`, `INVOKE C "invoke"` twice, `CANCEL "S"`, `invoke`; S counts in WORKING-STORAGE. Main: run and Java both show `S1 S2 S1`. Branch: no code for the CANCEL, no note, so `S1 S2 S3`.
   - Same root, wrong on main already: `CANCEL N` by item (Java `S3`, run `S1`), and S cancelling the active main program (run stops "M is cancelled before it came back", Java goes on). Correct or refuse all three when `calls_back` is set, with rows.
   - Files: `/tmp/claude-1000/s/124976812947/scratchpad/t0885-review/p/cb.cbl`, `cb2.cbl`, `cb3.cbl`.
2. **The guide is missing.** No file in `docs/using` changed in any language; `calls.md` there is only about prototypes. These need who is affected, old and new result, and what to do (old = run on main):
   - MF, program T (not COMMON) in a recursive program calls "T", with a separate T: old `in1 out`, new T itself (`a.cbl`). No message.
   - GC, `S2 AS "EXTY"`, CALL "S2": old ran; new not found, or ON EXCEPTION is taken (`b.cbl`; cobc 3.2 agrees with the new result).
   - GC, T (not COMMON) calls "T", with a separate T: old `in sep`, new stops as a recursive call (`e2.cbl`; cobc -std=ibm and mf stop too, -std=default recurses).
   - AS in a contained program (MF, IBM): old ran, new refused (`c.cbl`). AS with a name MAPNAME changes: now refused.
   - MF, `S2 AS "EXTY"` beside a program EXTY, CALL "EXTY": old called EXTY, new stops (`d.cbl`).
   - MF and IBM, COMMON T calls "T": old stopped, new calls the separate T (`e.cbl`). MF, SET TO ENTRY of a missing program: old stopped at SET, new goes on (`f.cbl`).
3. **A name clash through AS is refused only at the CALL, after the program has begun**, `cobaltite-runtime/src/programs.rs`, `find_program`: "there are several programs". CALLS-289 hides it, as its CALL is the first statement. Two programs of one name do this on main already (`i.cbl` shows `before`, then stops; `check --for run,compile` reports nothing). For AS it is new and stops programs that ran, so refuse it before the run, with a DISPLAY before the CALL in the row.
4. **One refusal has no test**: a parameter outside the LINKAGE SECTION in a program for CICS (`cobaltite-ir/src/lower.rs`, "which gives it DFHEIBLK and DFHCOMMAREA"). No test or case has its message, and the table has no row.

**May follow**
- AS in a contained program is refused for IBM, ISO and RM too, with the Micro Focus page HRLHLHPDFX02 in the message; the IBM, ISO and RM comments on `run.finding-programs` give pages for COMMON only.
- GC-run.toml and `run.rs` say only a COMMON program is found inside itself; by the code and cobc also one which is not COMMON. No GC test has that case.
- Doubt: `is_seen_inside` in semantics takes RECURSIVE of an outer program in every dialect, the lowering only for MF. With IBM, check and graph could name another program than run calls.
- Doubt: SET TO ENTRY of a routine run serves by name (MQ..., CBLTDLI), then CALL: the message says "there was no program".

**In order**: the pages (2.1 en) support parameters outside the LINKAGE SECTION, COMMON scope, ADDRESS OF, OMITTED and SET TO ENTRY as built. LOCAL-STORAGE, level 05, STICKY-LINKAGE"2", MAPNAME and contained AS are refused with their message in a row. Java refuses every OMITTED, and the docs say so. The compatibility notes agree in en, zh and ja, except that I did not compare the zh and ja text on AS.
**Note**: the worktree has a merge in progress (staged, uncommitted); I read 0f5ed5b1a only.

## Review 2 (RETURN)

T0885 review (batch 293); T0886 evidence only, no code yet
Commit: 6408a0c6c in t0885-call-refused. It has batch292 up to 94d0b1adb; batch292 has moved on since (f7cdd7a45). My eight rows are CALLS-378 to 385. Corrections are in 1115d9c97.
1. Java CANCEL: cb.cbl and cb2.cbl now give S1 S2 S1 as `run` does. cb3.cbl is refused in the translation. Same root, also corrected: a method that cancels the program which sent it the message. Rows CALLS-386 to 389.
2. New page docs/using/program-names.md (en, zh, ja) covers all your cases: who is affected, earlier and new result, what to do. The earlier results come from the binary of main. Its examples and table rows are tested in guide_program_names.rs.
3. A literal that names several programs or entry points is refused before the run, in CALL, CANCEL and SET TO ENTRY. A name in an item still stops the run at that statement. CALLS-289 has its DISPLAY; new rows CALLS-390 to 393.
4. The CICS refusal has row CALLS-394 and a test in cics.rs.
Small points: all three done. The message for AS in a contained program names no page now. Contained self-call measured again with cobc 3.2.
Also changed: a rule file without `run.finding-programs` is now refused only for sources with AS or a contained program (in the guide).
Tests: precheck of 6408a0c6c against 94d0b1adb ok (all six steps). On the merged tree also green: CLI compile, calls, graph, check_for; Java objects, nested_and_shared, files_and_calls, unspecified. Before the last merge: all of interp, llvm, native, graph, ir. All of Java then failed only in `unspecified` (stale Unspecified.java from batch292, green after the merge). Not run: golden, NIST.
Docs: also the compatibility README, translation/java.md, semantic-rules.md (71 run rules) and design/calls.md.
Time: 92 min this session, progress 100 %.
Open: Java refuses two programs that share a name through AS even if nothing calls that name (CALLS-393); `run` accepts them.
T0886: its worktree is at 6408a0c6c. The pages allow a name twice in the header and a parameter with REDEFINES, but do not say which argument a repeated name gets. PDF books and the web are still to be searched. Notes are in the task file.
Needs: review of T0885, then start me on T0886.

## Third round (points of review 2)

Commits: a2cde51ea merge of main (70eb14635), b7c16292f corrections.

Tests, all green:
- On the committed files: call_cases, json, guide_program_names and all of cobaltite-java.
- Before the last corrections (Java, its tests and rows 410 and 411 only): check_for, calls, all of cobaltite-rules and cobaltite-semantics.
- precheck of b7c16292f against main: commit, text, check, clippy and rules ok. Its last step, tests, had no result when the machine ended (06:51).

Not reached: that last step; compile and graph of the CLI, cobaltite-ir, cobaltite-interp; golden, NIST.

Found by the tests and corrected:
- calls-399: an INITIAL program that an entryCallback enters kept its data in Java. It starts anew now, also a contained one (rows 410, 411).
- `test --java` did not compile: Cobol.java used CobolSql. The code is in Cobol.java now.

1. Java CANCEL: a program marks itself while it is executed (`Cobol.entered`, `left`, `isActive`; `marks_active` in procedures.rs), and `cancel_one` asks in the run. `can_be_active` only selects which programs mark themselves. Nothing is refused in the translation any more: rows 032, 033, 388, 389 are `yes` for Java. IBM: CANCEL of the main program does nothing, as with run. Rows 395 to 402.
2. Same name without AS: the run ends at the CALL, CANCEL or SET, as on main (`shared_names`, `is_shared_by_as` in cobaltite-ir). `check --for run,compile` warns: ID run.program.shared-name, kind not-executable, severity warning, page HRLHLHCLANU008, HRLHLHPDF902 for entry points. Rows 403 to 409. Guide, json.md, compatibility README (en, zh, ja), java.md, design/calls.md changed. HRLHLHCLANU008 in the guide and in rows 390 to 393, reason in 393.
3. "there are several entry points": rows 408 (CALL) and 409 (SET TO ENTRY), and check_for.rs.

The binary of main gives the expected output for the `run` side of rows 395 to 409; 409 stops there with another message, as main does not look for entry points in SET.

## Review 3 (RETURN)

T0885 third review (a2cde51ea, b7c16292f): **RETURN**, 3 must-fix, 3 minor.
Basis: I read the code. "On main" below means a run of the older binary in the main checkout. The branch itself was not run.
The ledger's "Review 2" section holds the author's report, not that review's findings, so I took its points from "Third round".

**Must fix**

1. **Two copies of one program that has AS are refused before the run.** This is the case the commit wants to leave to the run.
   - Place: `crates/cobaltite-ir/src/programs.rs`, `is_shared_by_as`, used by `refused_calls` in `conventions.rs`.
   - Input (MF): `PROGRAM-ID. DATEUTIL AS "DU".` twice, and `IF F = "Y" CALL "DU"` that is never reached.
   - Main shows `a b`, exit 0. On the branch, "DU" finds nothing without AS, so the clash counts as made by AS and the run is refused.
   - `CALL "DATEUTIL"` for the same two copies only warns.
   - The guide's table and section only cover `S2 AS "EXTY"` beside a program `EXTY`. No row has this case.
   - Fix: treat it as a shared name without AS, or tell it in the guide in en, zh and ja. Either way add a row.

2. **The new warning gives a wrong reason for contained programs.**
   - Place: `apps/cobaltite-cli/src/refusals.rs`, `shared_names`, the `why` text.
   - Input: M contains two programs S and has `CALL "S"`. Main's run stops with "there are several programs S".
   - The branch's check will say "two programs of a run which are not in others cannot have the same name (HRLHLHCLANU008)". Both S are in M.
   - The page for this case is HRLHLHPDFX02: a contained program must not have the name of any other program contained in the same compilation unit.
   - No row and no `check_for` test has this case.

3. **Java does not stop at the statement; it refuses the translation.** Your criterion "in all three ways, with the same message" is not met.
   - Places: `crates/cobaltite-java/src/calls.rs:132` for programs; `Err(text) => return self.no(text)` in the CALL code and in `program_address` for entry points.
   - Rows CALLS-403 to 409 all have `no` for Java. 403 and 407 end with status 0 in run and compiled.
   - Main's `java` refuses two programs of one name too, so for programs this is not a regression.
   - The docs do not say so. `docs/using/program-names.md` (en, zh, ja) names Java only for the AS case. Its text without AS, "treated in the same way" for ENTRY, the compatibility README and `design/calls.md` ("In the run…") read as if they held for Java.
   - Fix: throw at the statement, or decide "not yet" and write it in those places.

**Minor**

4. **Shared names without AS are tested only with literals and separate programs.** There is no row for CALL, CANCEL or SET by identifier (392 is with AS), nor for contained or COMMON namesakes. By reading, run and compiled share `find_program` and stop there; main's run does so for `CALL N`.
5. **`crates/cobaltite-semantics/src/ids.rs:153`:** `RUN_SHARED_NAME` stands under "Of run and test only", but only `check --for` gives it.
6. **State of rows 403 to 409:** `ok` with `no` for Java follows `design/README.md` and 58 rows in total, but `cases.md` calls that a defect. The PM should settle which one holds.

**In order**
- **Review 2, point 1 (CANCEL in Java):** done. A program marks itself in `run` and `enterAt`, and `finally` removes the mark; recursion is counted. The message is the interpreter's. Rows 032, 033, 388, 389 and 395 to 402 fit the code.
- **Point 2 (names without AS):** done for run and compiled, except findings 1 and 2. **Point 3 (several entry points):** done, rows 408 and 409 and `check_for.rs`.
- **Merge:** only the three `docs/README.md` files conflicted, and both sides' lines are there. The `fn` lists of the 49 Rust files that differ between the merge and either parent are complete, except `is_common` in `prototypes/called_as.rs`. Only main's side has it, and that file was not changed on both sides, so the branch had removed it before.
- **INITIAL program entered by an entryCallback:** rows 410 and 411 would show other output without the correction (`12`; a second OPEN of an open file).
- **`test --java`:** no new test, but the existing `--java` runs in `tests/json.rs` compile `Cobol.java` and fail without the correction. The `CobolSql` reference was the branch's own; main has none.
- **Pages:** I read HRLHLHCLANU008, HRLHLHPDFX02, HRLHLHPDF902 and p. 355 of the IBM 6.4 Language Reference. They support rows 402 to 404, 407, 408, 410 and 411. I did not reread HRLHLHPDF805 or HRLHLHPDFC03.
- **Docs:** the changed passages say the same in en, zh and ja. The guide has who, old, new and what to do, except for findings 1 and 3.
- **A program found as a file:** a short search for a lookup by file name in run found none, so I checked only several source files given together.

**For cases.md (Common)**
- A clash of names: also two copies of the same program with the same AS name, called by each of its names, reached and not reached.
- A message that gives a reason: try it on contained programs too; the rule for separate programs has another page than the one for contained programs.
- "The run stops there" in a guide: say for Java too whether it is the run or the translation.

My test programs are in `/tmp/claude-1000/s/124976812947/scratchpad/t0885-r3/` (`du.cbl`, `dup-in.cbl`, `dupitem.cbl`). I first wrote two work files, `p` and `files`, into the shared scratchpad root and then moved them there. If another agent had files of those names, they were overwritten.

## Fourth round (points of review 3)

Uncommitted in the worktree, on top of b7c16292f. Not compiled, not tested.

1. `is_shared_by_as`: copies with the same name after AS and the same own name share it without AS. Rows 412 to 415; 416 is a third program with the name after AS, still refused before the run.
2. `SharedName::is_contained`; the warning names HRLHLHPDFX02 for contained programs, HRLHLHCLANU008 for separate ones (`check_for.rs`).
3. Java throws at the statement: `lookup`, `ends_here`, `may_end_here`, `case_of_several`, `names_shared` in `calls.rs`; also WHENEVER DO CALL and entryCallback. It uses `programs_named` of the runtime, like run. Still refused in the translation: what run refuses before the run (by AS), and classes or methods with the same name.
4. Rows 417 to 436: contained, COMMON and separate namesakes and entry points; CALL, CANCEL and SET by literal and by item; ON EXCEPTION; IBM modules.
5. `RUN_SHARED_NAME` stands under "Of check --for only", and in the same order in json.md (en, zh, ja).
6. Rows 392, 393 and 403 to 409 have `yes` for Java. 390, 391 and 416 keep `no`: refused before the run in all three.

To run: check, clippy; call_cases, check_for, json, guide_program_names; all of cobaltite-java, cobaltite-interp, cobaltite-ir, cobaltite-runtime, cobaltite-semantics; compile and graph of the CLI; precheck.
- 2026-12-29 16:52 pm: overlooked since batch 293 (written, never compiled); goes onto the joined tree of 296 as patch 26.
- 2026-12-29 17:19 runtime-engineer: T0885 with the fourth round on refs/join296/24-fixes (2ba8f3a0a): `~/.cobaltite/patches/batch296/t0885-on-join296.patch`, tests beside it; worktree koopa-rs-t0885-296, uncommitted. Never compiled or tested.
  - Rows 401 to 436 are 759 to 794 (412 dropped, 770 unused); 243, 244, 285, 288 dropped, the tree has them (750 to 752); new 795 (`X AS z"SUB"`). The numbers in the sections above are the old ones.
  - AS: the rule of T1061 is taken (the literal is the only name for others). HRLHLHPDF804 and HRLHLHPDF805 speak of the program-name of the PROGRAM-ID paragraph, HRLHLHPDFX02 of literal-1 as the externalized name: to be decided if both count.
  - Open: CALL "S2" beside `S2 AS "EXTY"` makes a second graph node with the id `program:S2` and `found: false` (`links` in crates/cobaltite-graph/src/calls.rs), read, not run.

- 2026-12-29 17:20 pm: decided: a program with AS is found by the literal only (HRLHLHPDFX02, general rule of formats 1 and 2), as T1061. Goes into the joined tree as patch 26.
- 2026-12-29 17:21 runtime-engineer: on the joined tree as refs/join296/26 (staged in koopa-rs-join296, never compiled). AS: the literal only, decided by the coordinator. CALLS-684, 685, 694, 695 have Java `yes`. Worktree koopa-rs-t0885-296 removed.
- 2026-12-29 17:49 runtime-engineer: refs/join296/27 (staged, never compiled): a missing program whose name is the id of a program which is there is `missing:<name>`; graph tests, rows GRF-090 to 093, docs in three languages.
- 2026-12-29 17:53 runtime-engineer: also in 27: paragraphs and sections of one name had one id in the graph and the coverage file (STR-156, STR-157); the later one is NAME~2, row GRF-094.
- 2026-12-29 18:00 runtime-engineer: corrections of the first full test, and the ids, in refs/join296/30. The refusal of `analyze --dialect` came with ref 21 and is meant.
- 2026-12-29 18:46 runtime-engineer: ~/.cobaltite/patches/batch296/t0885-rows-probe-parameters-on-31.patch: rows STR-015 to 017, 158, 195, DAT-186, 242; PROBE57 tells `ibm` of run.reports from cobol-85; Java marks only copied parameters as not given; user_rules. Red and not of this patch: calls-260, 460, 594, 754 to 756, in the report.
- 2026-12-29 18:51 runtime-engineer: on refs/join296/38 call_cases 4/4; t0885-not-yet-on-38.patch (two lines of not_yet.tsv, calls-289, 774); PROBE57 with cobc 3.2 (default, ibm): `gnucobol`, the same report bytes as our GC run.
