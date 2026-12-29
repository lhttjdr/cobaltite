---
id: T1101
title: GnuCOBOL - GC+IBM and GC+MVS come back at the end of any active PERFORM range, as cobc -std=ibm and -std=mvs do
short: GC+IBM 的活动 PERFORM
state: merged
priority: medium
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0910-dam-small
branch: detached fbbbf2381 on b294-fix-rest f8c6d4dc7
commits: [4babf4999, 383d6adb8, 28b8e5d73, fbbbf2381]
actual_min: 73
updated: 2026-12-29 13:26
depends: [T0935]
claims: []
progress: 100
batch: 295
---

## Brief

Measured with cobc 3.2 (T0935). In Java a PERFORM is a method call and cannot come back past another one. The docs say not yet.

T0935 (5f945fb3b) gives GC+IBM and GC+MVS the value of GC. Left for this task: 188, 194 and a PERFORM left inside an INPUT PROCEDURE (CTL-207, CTL-217; cobc -std=ibm and mvs: `p1 p2 out sorted back`).

## Log
- 2026-12-29 11:50 procobol-engineer: 4babf4999 on 5f945fb3b, detached. Not compiled and not run: no machine. javac of the Java runtime is clean, the generated `perform` was tried by hand with CTL-207 (right result), precheck text without findings.
- 2026-12-29 12:26 procobol-engineer: 383d6adb8 answers review 1, in Java the EXIT SECTION refusal is replaced by the right result. Not compiled, not run: no machine.
- 2026-12-29 13:18 procobol-engineer: 28b8e5d73, one commit with T0910, T0935 and T1101 on f8c6d4dc7. Common run: check without warnings, named tests, control-flow table (247), opentp1 106, two_runs 92, three_ways 11 (1 ignored) green; precheck ok. Not run: NIST.
- 2026-12-29 13:18 procobol-engineer: CTL-248 corrected (`Program::declared_counts`: the counts of TIMES are kept for the call of a GLOBAL declarative). CTL-239 and 240 were wrong rows: they come to the refusal of CTL-229 in all three ways; now `refused`, with what cobc shows.
- 2026-12-29 13:26 procobol-engineer: fbbbf2381 on 28b8e5d73: Java keeps the counts of TIMES around a GLOBAL declarative also where the PERFORM can come to itself (CTL-249, CTL-250). Control-flow table (249) green in the three ways, 2 tests of declaratives in Java, design_cases.

## Time

- 2026-12-29 11:29 → 11:50 procobol-engineer (code)
- 2026-12-29 12:04 → 12:26 procobol-engineer (review 1)
- 2026-12-29 12:29 → 12:40 procobol-engineer (join on f8c6d4dc7, CTL-248)
- 2026-12-29 13:08 → 13:18 procobol-engineer (results; between them only waiting)
- 2026-12-29 13:20 → 13:26 procobol-engineer (counts in Java)

## Result

Rule of cobc 3.2 -std=ibm and -std=mvs, one for all ten results: at the end of a procedure the innermost active PERFORM which ends there comes back, and it and all executed after it are ended. The end of a last paragraph comes before that of its section, as a place of its own; EXIT SECTION goes behind the first. SORT procedures, XML PARSE and declaratives are entries like others; TIMES has one count per statement; each call of a recursive program has its own entries.

Checked against a model with random programs: ibm about 1,040 and mvs 150. All agree but 3 of ibm, where cobc ends abnormally: a SORT executed again after it was left.

- Rule `run.performs-left = "any-end-comes-back"` for GC+IBM and GC+MVS, evidence measured; URR058 left the inventory.
- run and compiled: `Ends` of cobaltite-runtime. Java: `Cobol.Performs` and `Cobol.CameBack`, only in programs which can come to another end.
- Refused: a SORT executed again after it was left (CTL-229; cobc goes on and shows `oioi/`). A GLOBAL declarative for a contained program has PERFORMs of its own (CTL-242 to CTL-245), as measured with -std=default, ibm and mvs.
- Rows: 199, 205, 207, 209, 215, 217 to ok; 218 to 248 new. 222, 223, 226, 227, 228 and 230 are refused for GnuCOBOL with any rules; the rows have the message and what cobc shows. 248 is a defect of run and compiled, see Notes.

### Cases

The table is design/cases/control-flow.tsv, CTL-198 to CTL-248.

### One common run for T0910, T0935 and T1101

Tree: 383d6adb8 in the worktree (it holds T0910, T0935 and T1101). `M` is the machine, `W=/home/demo/Workspaces/koopa-rs-t0910-dam-small`, `P=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh`.

1. Check, and the options dump, whose files change if the hashes do:

```
$P $M $W 'cargo check --locked --workspace --tests && COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options::dump; echo ==DIFF; git diff -- crates/cobaltite-rules'
```

   If there is a diff after `==DIFF`, apply it in the worktree and commit it before the next step.

2. The crates:

```
$P $M $W 'cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-runtime -p cobaltite-description -p cobaltite-ir -p cobaltite-interp -p cobaltite-java -p cobaltite-native'
```

3. The programs, in run, compiled and Java (no line may say `Skipped`):

```
$P $M $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test control_cases --test opentp1 --test two_runs --test two_runs_sequences --test three_ways -- --nocapture'
```

4. NIST, as T0935 changes the default of PERFORM for GC and ISO:1985:

```
$P $M $W 'export COBALTITE_GOLDEN=full; for v in X=1 COBALTITE_NIST_COMPILE=1 COBALTITE_NIST_JAVA=1; do env $v cargo test --locked --release --no-fail-fast -p cobaltite-cli --test nist -- --nocapture; done'
```

Tests to look at by name: `ends_of_active_performs` (runtime), `performs_which_were_left` (rules), `examples_of_the_user_guide_by_the_rules_of_ibm_and_mvs` (interp), `files_beside_a_table_have_its_mode` (description, T0910), `control_cases` and `rows_and_programs` (cli).

## Notes for others

- Java, all dialects, found by reading and not run: EXIT SECTION in a last paragraph which is itself performed comes back from that PERFORM, while run goes on behind the section (`ends_section` in procedures.rs). With GC+IBM and GC+MVS it is right here (CTL-218). Needs a task.
- The layer GC+MVS also stands for -std=bs2000 and realia, which do as -std=default with PERFORM. No layer of their own.

- WRONG RESULT, run and compiled, GnuCOBOL with any rules (CTL-248): a PERFORM TIMES which is active when a contained program needs a GLOBAL declarative that executes the same PERFORM ends too early: `dgdgggfhscf/` for `dgdgggfhscggf/`. The count lies in the memory of the program and has to be kept for the call of the declarative. The old binary of Dec 29 00:53 does so too, so it is older than this task. Java is right.
- `D ` in column 1 of free format: cobc 3.2 -std=default and ibm take it as program text, also with -fdebugging-line, and -std=mf as a debugging line. We take it as one for all dialects (program_area.rs `tokenize_line`). Not small: it needs a switch by dialect as `with_pipe_comments`, for each reader of sources, and golden full. The rows use `DD SECTION`.
- Six Java marks were wrong, also of T0935 (CTL-203, 204, 207, 213, 214, 217): Java refuses DISPLAY of a number with `display-numbers = "digits-and-sign"`. Their programs now show the number through a PIC X; measured again.
- PERFORM of a whole declarative section which is then needed inside of it is refused ("is needed again before it has come to its end"), in run; cobc 3.2 goes on (`d1 d2 e s c e back`). All dialects, older.
- cobc 3.2 hangs when the same contained program is called a second time and needs the declarative again; nothing rests on that.

## Review 1 (RETURN)

Read only, nothing built. "Measured" = cobc 3.2 run here by me. "Old binary" = target/debug/cobaltite of the main checkout, Dec 29 00:53, older than this tree. Worktree: /home/demo/Workspaces/koopa-rs-t0910-dam-small.

**T0910, 1d051d3fa: PASS.** My note is answered: the left `.new` file is removed before the copy, with a test of mode and content.

**T0935, 5f945fb3b: PASS.** The three earlier points are answered (ISO:1985 in the guide en/zh/ja, row CTL-197, Java programs for Iso1985). Not known by reading: whether hashes.tsv from ca5b7b30b still fits the later rule changes. That is step 1 of the author's run list.

**T1101, 4babf4999: RETURN**

By reading, the PERFORM rule is the same in run, compiled and Java, the other dialects keep their old paths, and I found no compile error. I measured CTL-187 to 228 and 231 to 241: every expected output is right. What holds it up:

1. **False statement about cobc, and valid programs refused (GLOBAL declarative).**
   - The claim: "programs with such a declarative do not end" / "not measured". It stands in crates/cobaltite-runtime/src/performs.rs:41, row CTL-230, design/control-flow.md:58 and docs/using/control-flow.md:162 (zh, ja :164).
   - Measured: the program of CTL-230 itself ends with `on`, rc 0, with -std=default, ibm and mvs. Three variants of it end too. Others do hang (`PERFORM P1` with P1 the last paragraph), so the claim is true only of some.
   - The measured programs fit one rule: the declarative has PERFORMs of its own, and the outer PERFORM does not come back there.
   - **Run and compiled** refuse at crates/cobaltite-interp/src/lib.rs:1490 and crates/cobaltite-native/src/lib.rs:2207. By reading, this valid program is now refused: `/tmp/claude-1000/s/124976812947/scratchpad/t1101/z1.cbl` (main does `PERFORM D1`; D1 calls S; S does `CLOSE F`, which starts the GLOBAL declarative D1/D2). cobc -std=ibm and the old binary both give `d1 d2 e s c back`.
   - **Java** refuses far more, at crates/cobaltite-java/src/procedures.rs:467-475: any program with a used GLOBAL declarative plus any GO TO or overlapping range. `/tmp/claude-1000/s/124976812947/scratchpad/t1101/k.f` gives `d e back` in cobc and the old binary, and the old binary translates it.
   - Remedy: give the declarative its own stack (`saved`/`restore` exist in Java), go on where only an outer PERFORM ends, and drop both refusals. z1 and CTL-230 then become rows with their output.

2. **Rows marked `yes` which this tree refuses** (confirmed in its source):
   - CTL-222, 223, 230: `GO TO` out of the DECLARATIVES is refused for every dialect, crates/cobaltite-ir/src/statements.rs:2200. CTL-230 therefore never reaches its refusal, and its `told` text is not in that message, so GLOBAL_DECLARATIVE_ENDS has no test at its place. z1 reaches it.
   - CTL-226, 227: `RR RECURSIVE` is refused, `recursion = "not-supported"` in crates/cobaltite-rules/rules/GC-run.toml:65, crates/cobaltite-ir/src/objects.rs:382.
   - CTL-228: XML PARSE is refused for GC, crates/cobaltite-ir/src/markup.rs:282.
   - CTL-220 to 223 and 230 also do not parse: the test runs with `--format FREE`, and `D SECTION.` in column 1 is taken as a debugging line (crates/cobaltite-cobol/src/sources/program_area.rs:1038). With `DD SECTION` CTL-220 parses.
   - Either support these forms or mark the rows as refused with their message. Their measured outputs are right and can stay as the target.

3. **Refusal without a test:** `EXIT SECTION before an empty paragraph at the end of the section which is performed, …`, procedures.rs:332. No test, case row or guide text names it.

Notes, not holding:
- CTL-229: measured, this program ends normally with `oioi/`, rc 0. The row says "some such programs end abnormally"; it should say what this one gives.
- cobc accepts `D SECTION.` in column 1 of free format; we do not parse it. Valid GC code, older than this commit, needs its own task.
- Java `Performs.last` searches all active PERFORMs at each paragraph end; run and compiled use an index. Slow for programs which leave a PERFORM by GO TO many thousand times.
- The author's own finding needs a task: in Java, all dialects, EXIT SECTION in a last performed paragraph comes back there, while run goes on.

Proposed lines for cases.md:
- "'Could not be measured' names the program tried and what it did; the program of the row itself is run."
- "A row marked `yes` without a run: does the front end take every form in it (section `D` in column 1 of free format, GO TO out of DECLARATIVES, RECURSIVE, XML PARSE)?"

Still to do: T0993, then T0758 and T1087. This report ends my run, so please call me again for them.

## Review 2 (PASS)

T1101, commit 383d6adb8, second round: **PASS**. It holds only once the common run in the task file has compiled and its tests are green. I read the diff, and compiled and ran nothing of this tree.

**Measured:** I extracted the programs of CTL-203 to CTL-248 and ran all 46 with cobc 3.2 (`-std=ibm`, `mvs`, or `default` for CTL-248). Every output equals the expected one. For the refused rows it equals what the row says cobc shows.

**The three points of review 1**
1. **GLOBAL declarative: answered.**
   - Both refusals and the statement that such programs do not end are gone from code, design and guide (en, zh, ja).
   - In run and compiled programs the PERFORMs of the outer call are no longer looked at.
   - Java puts them aside while the declarative runs for a contained program (`apart`, with `saved` and `restore`).
   - My z1 form is now CTL-242 and 243 (`ddesc/`). CTL-244 has a PERFORM of its own within the declarative, CTL-245 a program with a GO TO.
2. **Rows marked `yes` which the tree refuses: answered.**
   - CTL-222, 223, 226, 227, 228 and 230 now say refused, with the message and what cobc shows. The main checkout's build of Dec 29 00:53 refuses all six with exactly those words and shows nothing before.
   - CTL-220 and 221 parse with `DD SECTION`.
   - CTL-229 says what its program gives in cobc (`oioi/`).
3. **EXIT SECTION before an empty last paragraph in Java: answered.** The refusal is replaced by the right result: control goes to the last paragraph with the mark that its end is passed. CTL-246 and 247 test it (`as/+`); the older build gave `asx` with `run`.

**What else the commit changed**
- No compile error seen, in Rust or in the generated Java. The new lambda uses `performs`, which is declared before the declaratives, so there is no illegal forward reference.
- The numbers shown through a `PIC X` redefinition change no expected output.
- CTL-248 is marked `wrong` for run and compiled and `defect` in the table, as `rows_and_programs` wants. It is in the design as not yet corrected.

**For `found.md`:** I found nothing older that is new. I did not write to the file, as my role does not edit files. "Notes for others" of T1101 has four older findings which are not in `found.md` yet, besides CTL-248. Please copy them, or make them tasks:
- Java, all dialects: EXIT SECTION in a last performed paragraph comes back there, while run goes on behind the section (`ends_section` in `crates/cobaltite-java/src/procedures.rs`).
- `D ` in column 1 of free format is taken as a debugging line for every dialect; cobc 3.2 with `-std=default` and `ibm` takes it as program text (`program_area.rs`, `tokenize_line`).
- PERFORM of a whole declarative section which is needed again inside it is refused in run; cobc 3.2 goes on.
- GC+MVS also stands for `-std=bs2000` and `realia`, which do as `-std=default` with PERFORM.

## Review 3 (RETURN)

28b8e5d73 (T0910, T0935, T1101): RETURN, for one point in Java. `declared_counts` is right in run and compiled programs, and nothing from f8c6d4dc7 is lost.
By marks the point is low (30), so you can also take the batch as it is and record the point.
I read the code and measured with cobc 3.2. I did not build or run the new commit. The author did not run NIST.

**1. `Program::declared_counts`**

Point 1: Java loses the count when the PERFORM TIMES can also come to itself within the program.
- **Place:** /home/demo/Workspaces/koopa-rs-t0910-dam-small/crates/cobaltite-java/src/statements.rs:1937 and procedures.rs, the `apart` lambda (about line 858).
- **Cause:** such a loop counts in a field, `remaining`. `apart` puts aside only `Cobol.Performs`, not `self.counters`. It is also made only for `any-end-comes-back`, so GC default, ISO:1985, IBM and RM have nothing that saves the field.
- **Program:** CTL-248 with `IF I = 90 GO TO D1.` added at the end of D3. The GO TO is never taken, but it makes `is_again` true.
- **Results:** cobc 3.2 with -std=default, ibm and mvs shows `dgdgggfhscggf/`. By reading, run and compiled now give the same, and Java gives `dgdgggfhscf/`, as the outer rounds are lost. An older build does write `for (remaining = 3; ...)` for this program with GC; that code is unchanged for all dialects with a value other than `stay-active`.
- **New with this commit:** before it, run lost the rounds too, so run and Java now differ. A note in the Java code speaks of the shared count, but not of this case.
- **Correction:** save and give back the fields of `self.counters` around a declarative for a contained program, in every dialect whose value is not `stay-active`. Add this program as a row next to CTL-248, for GC and GC+IBM.
- **Marks:** C 8 (wrong result, found by reading), M 0, R 2 (special form of other dialects), G 0, U 2 = 30.

No fault found in the rest:
- **Run:** the counts are kept in the frame of the declarative and given back before it is left. GOBACK or EXIT PROGRAM inside is refused (interp/src/lib.rs:1522), and the same declarative needed again is refused (:1797).
- **Compiled:** saved after `cbl_declaring` and restored before `cbl_performs_end`, on the same `%perf` and memory as the other frames.
- **Nested:** each call for a declarative has its own frame, so declaratives of several outer programs do not mix.
- **Recursive in Java:** `saveFrame` already has the counters and the PERFORMs. I tried no recursive program.
- **Dialects:** the save has no limit by dialect. For MF it fits "for that execution" (HRLHLHPDFB01), and Java has a local count there. For IBM and RM the only basis is the cobc measurement; CTL-248 is a GC row, so no row covers them.

**2. Merge conflicts: nothing lost**

The task log does not name the seven files, so I compared all 65 changed files with f8c6d4dc7.
- No `fn` name in any `.rs` file is missing, tests included.
- No case id in `design/cases` is missing or there twice.
- I went through the lines that are gone, up to 25 per file. They are replaced by the new rule (`performs_stay` became `performs_left`), the new text of UFI037 / RKL-018, the `.new` and lock changes of T0910, or moved line numbers in the inventory. In `docs/unspecified-inventory.tsv` 30 lines changed and I saw 25.
- In `opentp1/data.rs` I read the changes to the code: the old steps are all still there, in `write_as` and `read_again`.

Proposed line for cases.md: "State put aside for a call or a declarative: list every field Java keeps for it (PERFORMs, counts of loops, locals), and try the form where the loop can also come to itself."

No older defects for found.md. I changed no project file.

## Review 4

PM: the point of review 3 is corrected in fbbbf2381 (CTL-249, CTL-250; the whole table green). Not read again by a reviewer.
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
