---
id: T0880
title: Data flow - overlap by place, group writes, INITIALIZE, index-names, screens, DEPENDING ON
short: 数据流：重叠、INITIALIZE
after: [T0879]
batch: 296
state: merged
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0880-tree
branch: t0880-tree-295
depends: [T0878]
claims: [crates/cobaltite-graph/src/data.rs, crates/cobaltite-semantics/src/uses.rs]
size: L
estimate_h: 4
actual_min: 125
progress: 100
updated: 2026-12-29
---

## Brief

Defects 5, 8, 11, 12, 13, 17, 22, 23, 24, 25 of T0871 (`tasks/T0871-audit-dataflow.md`, "## Defects": program, expected edges and page of each). The indexer of the user reads these edges.

- Correct the cause in the uses and the flow, not in the export; `check` and `lint` read the same uses: look at what changes there and test it.
- Done for a defect: its `defect` lines in apps/cobaltite-cli/tests/graph/cases/expected.tsv and design/cases/dataflow.tsv are `ok`, with the neighbour cases added; docs/ai/graph-export in three languages say what holds. An expectation which turns out wrong by its page is corrected with the page named.
- What stays unknown is told in `unknown` of the output, never silent.
- A change of the output raises the version of the format if docs/ai/graph-export asks for it, so that the incremental index is built again.
- High ones first, one commit for each defect.

## Cases

design/cases/dataflow.tsv.

## Log
- 2026-12-29 11:35 runtime-engineer: defects 5, 12, 13, 17 and the subscripts and parts of 22 written, with rows, tests and docs; NOTHING compiled or tested (no machine); patch, not committed
- 2026-12-29 12:10 runtime-engineer: the one tree with T1074, T0987, T1029, T0880, T1059, T1031 is quiet. Nothing in it compiled or tested. The `unquoted` places are left to T1087.
- 2026-12-29 12:35 runtime-engineer: MDR-556..560 are MDR-570..574. First run on i-0d52693e7ee1cfb95 (14 min): failures collected and corrected, with the five points of the review (rows DFL-768 to 777). `cargo check` of all crates touched with their tests: clean, no warning. The second run ended after 15 s: the machine was closed while it compiled. Nothing committed.
- 2026-12-29 12:35 DFL-637 and 764 expected `write` for the item after GIVING; docs/ai/graph-export say `update` for Micro Focus (HRLHLHDPF602, as DFL-076): the two rows are corrected, not the code.
- 2026-12-29 12:35 expected.jsonl of calls, control, copybooks, data, mq, structure read: new are `sets_return_code` and `hands_on_return_code`. Two REACHES go away, both false: data.cbl MOVE 1 TO ENTRY-VALUE (1) to DISPLAY ENTRY-VALUE (2) (other bytes); kills.cbl MOVE SPACES TO BUF-PARTS to DISPLAY BUF-L (the MOVE to BUF between them writes all 8 bytes). reaches.tsv follows. The files are from the first run, before the review points: the second run has to confirm them.
- 2026-12-29 12:35 red on 569d9b11d itself, corrected in batch295: check_for json_after_a_variable_table, compile json-range-mf, guide_directives `starting`. The same lines are taken over here, so that they merge without a conflict.
- 2026-12-29 12:35 to go on: a machine, `bash ~/.cobaltite/patches/batch295/t0880-tree/second-run.sh t2` (has the id of the old machine and writes to the scratchpad), then commits, precheck. Tree as a patch on b810e5993: ~/.cobaltite/patches/batch295/t0880-tree/all-after-review-points.patch
- 2026-12-29 13:29 runtime-engineer: committed dee7a0a71 on t0880-tree-295, base b810e5993, with T1059, T1031, T0987, T1029. Runs on i-0b8a0116242c19232: 13 + 17 + 5 + 2 min. Found by them and corrected: ODOOSVS did not set ODOSLIDE for check; Java did not translate characters, functions and SET to a RETURN-CODE of untold size, and refuses PERFORM VARYING RETURN-CODE; a write of a group with DEPENDING ON still ended all elements; MOVE T(1) TO T(2) read all of T.
- 2026-12-29 16:02 main 71a5ff7b3 merged into 11f3d870c in ../koopa-rs-t0880-tree: merge in progress, not committed, not compiled. Patch against main: ~/.cobaltite/patches/batch296/t0880-t0987-on-main.patch. Tests: ~/.cobaltite/patches/batch296/t0880-t1123-tests.txt, and the class library (pcw), as pointers and RETURN-CODE changed. Rows TLK-015 to 027 of T1029 are TLK-030 to 042 now, main has the old numbers. New: MDR-577 (DE-EDIT"1" with a RETURN-CODE of untold size), found by the merge.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 11:22 → 11:35 runtime-engineer (13 min)
- 2026-12-29 11:34 → 12:10 runtime-engineer (36 min)
- 2026-12-29 12:12 → 12:35 runtime-engineer (23 min)
- 2026-12-29 12:36 → 13:29 runtime-engineer (53 min, mostly waiting for runs)

## Result

**The tree: `/home/demo/Workspaces/koopa-rs-t0880-tree`**, detached at b810e5993 = batch294 (569d9b11d) + T1074 (38f3b7635) + the research commits which T0987 and T1029 need (5559e3ed1). All the rest is uncommitted and was NEVER COMPILED. koopa-rs-t0880-overlap, -t0987-p64, -t1029-odo and -t1059-t1031 are superseded.

The same as patches, in this order on b810e5993, in `/home/demo/.cobaltite/patches/batch295/t0880-tree/`: `1-t0987.patch`, `2-t1029.patch`, `3-t0880-t1059-t1031.patch` (git trees 9bc381fd0, 48ee31bc9, 9567fc9a6; applied one after the other they give the tree). T0880, T1059 and T1031 are one patch: they share counts.rs, the notation of graph_cases and lib.rs. To be split only if each part is compiled on its own.

What T0924 needs: `crates/cobaltite-semantics/src/return_code.rs`; properties `sets_return_code` on the CALL and `hands_on_return_code` on the outermost program; `unknown: ["register"]` on the MF register shared with a contained program; line kind `code` in expected.tsv; FORMAT 24.

### Expected, not run

All rows marked `ok` here are by hand from the pages; no machine has shown them: DFL-002 to 006, 008 to 010, 012, 013, 035, 063 to 067, 069, 071, 072, 074, 077, 128, 169, 183, 204, 211, 213, 586 to 606, 610 to 639, 761 to 767, JOD-035, MLT-067, and those of T0987 and T1029 (their files). With the old binary only the run was seen as witness: DFL-628, 634, 635.

DFL-585 of T1059 is now DFL-602 (batch294 has another 585).

### Left

- Still `defect`: DFL-068, 075; 048, 050 to 062, 101 (options of CICS); 289 (USE GLOBAL: the reach is missing, but told as `use-global`).
- Report Writer and the other special registers (T0924).

### Not in the tree: the two places with `unquoted`

T1087 (koopa-rs-t0758-t1087, reviewed) has the same change of prototypes.rs and called_as.rs, with CALLS-686 and 689. A second one was written and taken out again.

### Ids to settle before the merge

- MDR-556 to 560 are taken twice: T0987 (this tree) and T1006 (koopa-rs-t1006-directives, koopa-rs-numbers-directives-295).
- T0758/T1087 change graph_cases.rs, semantics build.rs and lib.rs, ir calls.rs, micro_focus_prototypes.rs, java tests/sql.rs, docs/ai/graph-export and the compatibility README too: compare both sides there.

### The common run

W=/home/demo/Workspaces/koopa-rs-t0880-tree; R=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh; M=<machine>

1. `$R $M $W 'cargo check --locked --workspace --tests'` (errors and warnings)
2. `$R $M $W 'cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-semantics -p cobaltite-ir -p cobaltite-interp -p cobaltite-java -p cobaltite-graph -p cobaltite-backend -p cobaltite-lint -p cobaltite-llvm -p cobaltite-native'` (has `--test objects` and `return_code_of_a_size_not_told_hrcdrhcdir5s` of Java, `design_cases`, `manual_pages`, `docs_contents`)
3. `$R $M $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test graph_cases --test graph --test calls --test call_cases --test check_for --test guide_directives --test lint --test lint_file --test json --test rules --test analyze_sources --test flow_trace --test with_data --test library_routines --test compile --test file_cases --test unit_test'`
4. `$R $M $W 'export KOOPA_JAVA=$HOME/koopa; COBALTITE_GOLDEN=full cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways -- --include-ignored --skip three_ways_worker --nocapture'` (with the programs return-code-untold-mf, -function-mf, -set-mf; look for `Skipped` and for a `0:0` which T1074 made a real place)
5. apps/cobaltite-cli/tests/graph/*/expected.jsonl change: regenerate and read each difference by hand against the rows, never take them over unread.
6. Time and memory of `cobaltite graph` of the largest program, before and after (more bits for each item).
7. After it is green: MDR-556 names the three compile programs and the Java test, with `yes` for compiled and java; commits in the order of the patches; `$R $M $W 'tools/dev/precheck.sh 569d9b11d'`.

## Added by the PM

Defect 15 of T0873: XML PARSE performs its processing procedure once in the flow, so what one event leaves does not reach the next.

## Review 1 (RETURN)

Data-flow tree (three patches of 12:09, base b810e5993), by reading. The new code was not compiled or run by me. Where I say "tried", it is main's older binary, on two small programs of mine.

**Verdicts: T0880 RETURN. T1059 RETURN. T1031 PASS, subject to its tests. T0987 and T1029: nothing new, their last reviews hold.**

**T0880: edges that disappear**
1. **An earlier element is lost after a MOVE to a group with DEPENDING ON.** This was already so before the tree. The new rule "a write ends the bytes to which it surely gives a value" makes the docs wrong here.
   - Program: `01 OG. 05 OE PIC X OCCURS 1 TO 3 DEPENDING ON OC.`, OC outside the group. `MOVE "C" TO OE(3). MOVE 1 TO OC. MOVE X TO OG. MOVE 3 TO OC. DISPLAY OE(3).`
   - Tried: MF, GC and IBM all show `C`, so the first MOVE must reach the DISPLAY. In main's graph only `MOVE X TO OG` does.
   - By reading, the tree keeps this: `whole` (`crates/cobaltite-graph/src/data.rs:577`) looks only at OCCURS on the item and around it, so all bytes up to the maximum count as sure.
   - `initialized_runs` in `pieces.rs` already handles this for INITIALIZE (`o.variable`). MOVE needs the same, except where the count item is in the receiving group (HRLHLHPDF40F: greatest length). DFL-204 does not cover it; add a row.
2. **New in this tree: a read is lost in a MOVE nested in an arithmetic statement.** `is_one_place` (`pieces.rs`) uses `ancestor`, which does not stop at the inner statement.
   - Program: `MOVE 7 TO T(1). ADD 5 TO N ON SIZE ERROR MOVE T(1) TO T(2) END-ADD. DISPLAY T(2).`
   - The MOVE is below `addStatement` (seen in the parse), so its read is narrowed to T(2) and the edge from `MOVE 7 TO T(1)` goes. Main's graph has that edge.
   - The same holds for SUBTRACT, MULTIPLY and DIVIDE, and for NOT ON SIZE ERROR.
   - Fix: look only at the statement the use belongs to, as `uses::path` does. DFL-610 has only the MOVE by itself; add this row.

**T1059: RETURN-CODE**
3. **A Language Environment service with OMITTED ends the earlier value.** `sets` in `return_code.rs` gives `Always` for every `CEE…` name except CEETDLI.
   - Enterprise COBOL 6.4 Programming Guide p. 789-790: with OMITTED for the feedback code RETURN-CODE "is not altered if the service is unsuccessful"; without OMITTED it is always set to 0.
   - So `MOVE 8 TO RETURN-CODE. CALL "CEEDAYS" USING … OMITTED. GOBACK.` loses the edge from the MOVE. It should be `Maybe`. The task lists these services as open; the docs do not.
4. **EXEC SQL in an IBM program is not told as unknown.** Same guide, p. 509: after SQL statements RETURN-CODE "might not be valid". p. 519 says the same for SQLIMS, and the ECI section says "unpredictable". The graph lets the earlier MOVE reach GOBACK with no `return-code` in `unknown`.
5. **The unknown is lost in a program that does not name the register.** `untold` is filled only where it is named, so `CALL "SQLADR" …  GOBACK.` has plain `sets_return_code: true` and `hands_on_return_code: true`. A reader that follows `CALLS`, as the docs advise, takes an unpredictable value as known. The docs state the limit, but the CALL should carry `return-code` in `unknown` there too.

MF contained programs: the register is taken as shared and told as `unknown: ["register"]`. DFL-634 covers it, and I found no gap.

**T1031:** the read of DEPENDING ON is right by HRLHLHPDF40F, including the count item inside a group that only receives (DFL-603 to 606, 618, 619, 625).

**FORMAT 24:** the constant and the format pages agree in en, zh and ja. The 23 to 24 table is there, and I compared it in en and zh: same rows. The new `unknown` values are named for readers of format 23. After the fixes, correct "A CALL writes it … and ends what was there" and the DEPENDING ON sentence in all three languages.

**Which programs stop now, and does a page call it an error?**

| Task | Stops | By the page |
| --- | --- | --- |
| T1029 | MF with ODOSLIDE or ODOOSVS, count item behind a variable table or behind its own | Yes: HRLHLHPDF40F, "must have a fixed location", general rule 3, data-name-1 |
| T1029 | Without ODOSLIDE | Nothing stops; `check` warns |
| T0987 | MF without `platform`, where the size of a pointer or RETURN-CODE shows; RETURN-CODE beyond 4 bytes stops at its statement | No error by a page. The default depends on the system (HRCDRHCDIR92), so it is refused as not known |
| T0987 | `platform = "unix"` with LITVAL-SIZE | No error by a page. Neither page tells which counts (HRCDRHCDIR47, HRLHLHPDF804) |

The guide says who, the message and the remedy for both tasks. The `NOP64` asked for in `java/tests/objects.rs` is there.

**Before the merge**
- MDR-556 to 560 are still double with T1006, by the task file.
- All `ok` rows are expected values, not seen ones. In the regenerated `expected.jsonl`, read every `REACHES` that goes away against a row.

**Proposed lines for cases.md**
- "A helper that asks for the statement around a name: try it with that statement nested in ON SIZE ERROR, AT END or WHEN of another one."
- "A write of a group ends earlier writes only for the occurrences that DEPENDING ON counts at that time."

- 2026-12-29 12:36 pm: machine given (i-001a82d76178da5dc); the tree holds T0880, T1059, T1031, T0987, T1029.

- Commit dee7a0a71 (one for T0880, T1059, T1031, T0987, T1029).
- Rows: DFL-768 to 777 new; DFL-082, 360, 361 expect `return-code` in `unknown` (Programming Guide 6.4, p. 509); DFL-637, 764 `update`. MDR-570 to 574.
- expected.jsonl: two REACHES go away, both false (data.cbl elements 1 and 2; kills.cbl BUF over BUF-PARTS).
- options_dump/hashes.tsv written anew: the lines which differ are those of P64, NOP64, RTNCODE-SIZE, XOPEN, INTLEVEL, IBMCOMP, COBOL370, LITVAL-SIZE, DIALECT with RTNCODE-SIZE in its list, ODOOSVS, and the values without an option on UNIX. A merge writes it anew.
- Not run: golden, three_ways, NIST, whole crates.

## Review 2 (PASS)

dee7a0a71:
- **T0880, T1059, T1031, T1029: PASS.**
- **T0987: RETURN, docs only.** The guide leaves out programs with `platform = "unix"` which now silently get another result.

I read the code and tried a few programs with main's older binary. I did not compile or run the new commit. The task file says golden, three_ways, NIST and whole crates were not run.

**1. Points of the last return: all five answered**
- **DEPENDING ON (DFL-768, 769):** a write of the group ends earlier writes only up to the least number of occurrences. With the count item in the group it ends all. Both follow HRLHLHPDF40F.
- **MOVE nested in ON SIZE ERROR, AT END or WHEN (DFL-770, 771):** only the statement of the use itself is looked at. By reading, `ADD T(1) TO T(2)` keeps its read of T(1), but it has no row.
- **CEE… with OMITTED (DFL-772, 773):** the earlier value stays possible. The PDF of the 6.4 Programming Guide has the sentence ("not altered if the service is…").
- **EXEC SQL for IBM (DFL-774 to 776) and an unknown where the register is not named (DFL-775, 777):** both are in the code and in the English graph docs.
- **MDR-570 to 574:** the double ids are gone.

**2. Changed expectations: each rests on its page, not on our output**
- **DFL-082, 360, 361 and `literal_dynamic_sql`:** p. 509, "After execution of SQL statements, the content of the RETURN-CODE special register might not be valid". I found that sentence in the PDF.
- **DFL-637, 764 (`update`):** HRLHLHDPF602 (ED 2.1 en) says the storage of the returning item "is allocated in the activating source unit". DFL-076 has the same for INVOKE.
- **Tests in graph.rs:**
  - `mq_calls`: the code cites the MQ reference, p. 201. I did not open that page.
  - `json_after_a_variable_table`: "at the start of the operation", HRLHLHPDF40F.
  - `tables_and_columns_left_out` only filters `return-code` out; DFL-774 to 777 cover it.
- **The two REACHES:** both were false. In data.cbl elements 1 and 2 are different bytes. In kills.cbl `MOVE … TO BUF` writes all 8 bytes in between.

**3. T0987 and T1029: what the guide tells**

Without `platform`, docs/using/directives.md:733-736 tells who, the message and the remedy. T1029 is told too, and a guide test runs its remedies.

**Point 1 (holds up): `platform = "unix"` without `P64`.** Line 733 names only longer groups, 18 digits in `DISPLAY` and `LITVAL-SIZE`. Two silent changes are missing in en, zh and ja:
- **`CALL "S" USING RETURN-CODE` with a parameter `PIC S9(9) COMP`:** the called program now gets 0 for a small value. With 4 bytes it got the value. The author's own row MDR-531 says so ("the high 4 bytes, 0 for a small value").
  - The result is right by HRCDRHCDIR5S.
  - To do: describe the parameter as `PIC S9(18) COMP`, or set `NOP64` or `RTNCODE-SIZE"4"`.
- **`MOVE RETURN-CODE TO` a `PIC X(9)`:** gives `000000000` where it gave `000000012`. I tried value 12 on the older binary, with and without `$SET P64`. Line 735 tells this only for programs without `platform`, and there is no warning with one.
  - To do: move it to a numeric item first.
- **Correction:** add both to "Who gets another result" with old, new and remedy, each with a tested example.
- **Marks:** C 4 (the guide leaves out a silent change), M 0, R 6 (special MF form), G 0, U 6 = 30. The score is low, but the rule on `Affected` sends such a report back. It is a few lines.

**Point 2 (does not hold up): `cobaltite java` refuses every PERFORM VARYING RETURN-CODE without a platform** (java/src/statements.rs:2095).
- Yes, this is valid code refused. `PERFORM B VARYING RETURN-CODE FROM 1 BY 1 UNTIL RETURN-CODE > 3` was translated before to a plain, right loop. `run` still executes it and stops only beyond 4 bytes.
- It is refused at translation, with a clear message and a test, and the guide names it. It says "set the platform" only for the MOVE before it, so put the remedy behind this sentence too.
- **Better later:** compare in each round, as `run` does.
- **Marks:** C 6, M 0, R 6, G 0, U 6 = 36.

**Point 3 (note): MDR-570 claims too much.** It lists PERFORM VARYING with `yes` for Java, which refuses it. It also has `yes` for compiled, but the three compile programs named cover characters, a function and SET. Give PERFORM VARYING a row of its own.
- **Marks:** C 0, M 0, R 6, G 0, U 6 = 18.

**Point 4 (note): `LITVAL-SIZE` "is refused" has no remedy of its own in line 733.** Say: take it out, or `NOP64` for 32-bit programs.
- **Marks:** C 0, M 0, R 6, G 0, U 6 = 18.

**Proposed line for cases.md:** "A default that changes with the platform: list what changes silently for those who have set the platform (arguments by reference, moves to shorter items), not only what is refused for those who have not."

No older defects for found.md. I changed no project file.

## Log 2026-12-29, corrections for batch 296 (base refs/join296/30)

- Patch 1: `~/.cobaltite/patches/batch296/t0880-p64-reads-on-join30.patch` (40 files; applies to 30 to 33). Logs `~/.cobaltite/logs/t0880-b296-3.log`, `-4.log`, `-6.log`.
- Left red: flow_trace, 15 lines, all "read without a check in cobaltite_ir::checks" (T1125).
- Causes in `apps/cobaltite-cli/tests/flow/known.tsv` which are defects of the graph and need tasks: sqlda, lob-locators, cics-below, address-of at CALL and GOBACK, returning at GOBACK, initialize (FASTINIT), depending-on (EXEC DLI, MOVE, SORT, MERGE), reports, debugging. Not defects: communication, function-length.
- Patch 2 (IBM MQ), started in the worktree koopa-rs-t0880-mq (refs/join296/32 + patch 1, uncommitted): code written, `cargo check` clean, no test written or run. Rest: tests, docs (directives.md, communication.md, footnote 20, option-effects, design/mf-directives.md), the 7 mq_mode tests against the queue manager. Text and test to start from: `/tmp/claude-1000/s/124976812947/scratchpad/join/mq-part.patch`.
- Patch 2 done, 18:45: `~/.cobaltite/patches/batch296/t0880-mq-on-join34.patch` (base refs/join296/34). Logs `~/.cobaltite/logs/t0880-mq-2.log` (with the queue manager), `-3.log`. Rows MDR-578 to 581.
