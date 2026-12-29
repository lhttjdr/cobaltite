---
id: T0935
title: GnuCOBOL - a PERFORM left by GO TO stays active, as cobc does
short: GnuCOBOL 未结束的 PERFORM
batch: 295
state: merged
priority: medium
size: S
estimate_h: 1
actual_min: 7
commits: [ca5b7b30b, 5f945fb3b, 28b8e5d73]
owner: procobol-engineer
worktree: ../koopa-rs-t0910-dam-small
branch: detached 28b8e5d73 on b294-fix-rest f8c6d4dc7
depends: [T0927]
progress: 100
---

## Brief

cobc 3.2 keeps a PERFORM active which was left by GO TO, by default and with `-std=mf`; ours forgets it for the GC dialects. T0927 does it for Micro Focus (rows 147, 148 of design/cases/control-flow.tsv): use the same for GC, in run, compiled and Java, with the values measured on cobc.

## Time

- 2026-12-29 11:05 → 11:10 procobol-engineer (code)
- 2026-12-29 11:26 → 11:28 procobol-engineer

## Log
- 2026-12-29 11:30 pm: the four points of the review are written (5f945fb3b); waits for the common run with T0910 and T1101.

- 2026-12-29 11:10 procobol-engineer: f16b1e252 (on T0910), detached, not compiled. Waits for a machine.
- 2026-12-29 11:22 procobol-engineer: ca5b7b30b replaces f16b1e252 (red without the options dump; hashes.tsv is in it). Run: check without warnings, rules with options::dump, control_cases, 0 failed. Not run: cobaltite-interp, cobaltite-java, cobaltite-ir.
- 2026-12-29 11:28 procobol-engineer: review 1 answered in 5f945fb3b, not compiled. ISO:1985 in the guide and CTL-197; the two pages; GC+IBM and GC+MVS with the value of GC, all nine programs for each (CTL-198 to CTL-206, CTL-208 to CTL-216), measured again with cobc 3.2; the SORT program is CTL-196. With -std=ibm and mvs cobc gives `p1 p2 out sorted back` for it, which the old value had right and the new one has not: CTL-207 and CTL-217, defects beside 188 and 194 of each. To run: cobaltite-rules (options::dump too), cobaltite-ir, cobaltite-interp, cobaltite-java, cobaltite-cli control_cases, NIST for GC and ISO:1985 in the three ways.
- 2026-12-29 13:18 procobol-engineer: 28b8e5d73, one commit with T0910, T0935 and T1101 on f8c6d4dc7. Common run: check without warnings, named tests, control-flow table (247), opentp1 106, two_runs 92, three_ways 11 (1 ignored) green; precheck ok. Not run: NIST.

## Result

Measured with cobc 3.2, all values of -std: every one but ibm, ibm-strict, mvs and mvs-strict keeps the PERFORM active as Micro Focus does, but TIMES has one count for all executions. ibm and mvs come back at the end of any active range and end those after it. Room for 253: with -debug the run ends at the next, without it the memory is overwritten.
Rule `run.performs-left = "stay-active-with-one-count"` for GC (ISO1985 takes it over, evidence open); CTL-187 to CTL-195, whose results cobc gives.
Before a commit is batched: `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test -p cobaltite-rules --lib options::dump` and commit the files, else that test is red.
To run: cobaltite-rules, cobaltite-ir, cobaltite-interp, cobaltite-java, cobaltite-cli control_cases.

## Notes for others

- T0982 is the same task: close it as a duplicate.
- Not yet: GC+IBM and GC+MVS as cobc does (first end reached). In Java a PERFORM is a method, which cannot come back past another one.

## Review 1 (RETURN)

**T0910 (bf049e5f4): PASS. T0935 (f16b1e252): RETURN** (the code reads right; the docs and rows are incomplete).

I read both diffs in koopa-rs-t0910-dam-small on cc1a57c89. None of the new code was compiled or run. I ran cobc 3.2 for T0935. Where I say "our old build", I mean `target/debug/cobaltite` of the main checkout (Dec 29 00:53), which has neither commit.

T0935: must fix

1. **`--dialect ISO:1985` changes too, and nothing tells the user.**
   - `ISO1985.toml` extends `GC` and does not set `performs-left`, so it takes the new value.
   - CTL-188 under `ISO:1985` shows `ppeo/` in our old build. By reading, it now shows `ppeox`.
   - The table in `docs/using/control-flow.md:24-27` (en, zh, ja) says only `MF, GC`, and there is no row for ISO. The task file says ISO takes it over; the guide has to say so too.
   - Needed: `ISO:1985` in the guide and at least one row (CTL-188 with that dialect).
2. **Two pages now say something false about GC (en, zh, ja).**
   - `docs/dialects/compatibility/README.md:1163-1165` (zh 885, ja 911): Java can differ from `run` in a PERFORM executed again "for dialects other than Micro Focus", and a note tells of it. For GC and ISO:1985 they are now the same, and there is no note (`java/tests/programs.rs` checks that for GC).
   - `docs/translation/java.md:674-676` (zh and ja 281): "The interpreter does as Enterprise COBOL does." That now holds only for dialects with `end-when-repeated`.
3. **The gap in `GC+IBM` and `GC+MVS` has no `defect` row, and the value kept is the worse one.** All nine programs, cobc `-std=ibm` against our old build with `--rules GC,GC+IBM` (its value there is unchanged):

| Row | cobc `-std=ibm` and `mvs` | ours, `end-when-repeated` |
| --- | --- | --- |
| 187 | `ppempempeq` | `ppempeq`, wrong |
| 188 | `ppeo/` | `ppeo/` |
| 189, 195 | as the row | the same |
| 190 | `pqpqpqrrr/` | `pqpqpqrr/`, wrong |
| 191 | `sssttt/` | `ssstt/`, wrong |
| 192 | `aaaababbbb/05` | `aaaababb/05`, wrong |
| 193 | `aaababbb/0404` | `aaababb/0403`, wrong |
| 194 | `abc/` | `abcdrbc/`, wrong |

   - The new GC value would be right in seven of the nine (all but 188 and 194), the kept one in three.
   - The wrong results are not new, but they are now known. Needed: `defect` rows for them. I suggest the new value for both rule files, with 188 and 194 as the defects.

T0935: checked, and notes

- **Values confirmed:** cobc 3.2 gives the expected result of all nine rows (CTL-187 to 195) with default, mf, cobol85, cobol2002, cobol2014, acu, rm, bs2000 and realia. I renamed the program and wrote `UPON SYSOUT NO ADVANCING`, as some of these refuse the rows as written.
- **Row titles:** "all values of -std but ibm and mvs" reads as if those two differ in every row. They differ only in 188 and 194.
- **SORT:** its procedures keep `again: false` (`ir/src/sorting.rs:193`). I found no wrong result: a SORT executed again before its end is refused. A PERFORM left inside an INPUT PROCEDURE has no row. cobc shows `p1 p2 out p3 out sorted back`, our old build `p1 p2 out sorted back`; by reading, the new code gives cobc's result. Worth a row (my program: `/tmp/claude-1000/s/124976812947/scratchpad/rev0910/sortp.cbl`).
- **More than 253 PERFORMs left:** without `-debug` cobc crashed at 1,000 (segmentation fault); with `-debug` it stops with "stack overflow". Ours goes on to 10,000,000. The guide could say so for GC; now only a comment in `GC-run.toml` does.
- **`hashes.tsv`** is regenerated in the worktree but not committed. It has to be in the same commit.
- **To run, missing in the author's list:** NIST for `GC` and `ISO1985` in run, compiled and Java, as both change.

T0910: the five points

| Point | State |
| --- | --- |
| 1 UFI037 names the right holder | Answered. The holder is reset at each look (`record_locks.rs`), and Java has the same rule. Tests: RLP-031 (process first, then a separate run) and RKL-018 in the three ways |
| 2 step 2 of the design | Answered. The order agrees with `data.rs`; OFR-035 covers 01600, 01604, 01605, 01611 and 01641 |
| 3 second count | Answered. The first lock for updates reads the file again. The run has no changes of its own in that file yet, so none is lost. OFR-036 |
| 4 mode of `.new` | Answered. The file is made new, with the mode set before the content. OFR-037 |
| 5 inventory | Answered. I repeated the test's search in a script: 41 places, equal on both sides |

Notes, not holding up:
- `copy_beside` (`data.rs:596`) writes the copy of the old table through the same `.new` name with `std::fs::copy`, which does not remove a file left there. Whoever has that left file open can read the old records. `write_as` closes this only for the new content, and the test covers only that. Removing the left file first would close both.
- To run: the author's list is right (runtime, description, rules, cli `opentp1` and `two_runs`, java).

**Line for cases.md:** (Rules) A value in a rule file changes: which rule files extend it (`ISO1985` and the `GC+` layers), and does each have a row and a place in the guide?

## Review 2 (PASS)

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
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
