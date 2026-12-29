---
id: T0910
title: OpenTP1 - four small points left from the review of two runs on one file
short: OpenTP1 双进程文件收尾
state: review
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0910-dam-small
branch: t0910-dam-small
depends: [T0670, T0675]
claims: [crates/cobaltite-description/src/opentp1/data.rs, crates/cobaltite-interp/src/files.rs, crates/cobaltite-runtime/src/keyed.rs, design/opentp1-files.md]
size: S
estimate_h: 2
actual_min: 8
commits: [2c0ce5f78, 1d051d3fa]
progress: 95
---

## Brief
From the second review of e44882aa6 (passed):
1. UFI037 can name the wrong holder: `IS_ELSEWHERE` (interp files.rs:206, runtime keyed.rs:1936) is not reset when the lock found belongs to another run. Case: 9/068 from another process first, then READ NEXT meets a record locked by a separate run. Test for both messages.
2. design/opentp1-files.md step 2: for DAM the lock comes before 01600 (outside a transaction), 01604, 01605, 01641. Correct the sentence, add a row (READ with a short E beside an updating run).
3. data.rs:1181 `has_blocks`: the second count check cannot fire, `has_file` does not count again when it strengthens a lock. Remove it, or count again there.
4. data.rs:489: `.new` gets the permissions of the table only after it is written; create it with them (data of a 0600 table is readable for a moment). Test of the mode.
5. The data.rs line numbers in docs/unspecified-inventory.tsv no longer point at their refusals: correct them, and see whether a test can hold them.
Done: tests, precheck, committed.

## Time

- 2026-12-29 11:01 → 11:05 procobol-engineer (code)
- 2026-12-29 11:27 → 11:28 procobol-engineer

## Log

- 2026-12-29 11:05 procobol-engineer: code of all five points in bf049e5f4, detached in the worktree, not compiled (javac of the runtime and precheck text pass). Waits for a machine.
- 2026-12-29 11:22 procobol-engineer: 2c0ce5f78 replaces bf049e5f4, whose test of UFI037 made a program while the file was held (red). Run at the tip ca5b7b30b: rules, runtime, description, opentp1, two_runs, two_runs_sequences, 0 failed (of two_runs the corrected test again). Not run: cobaltite-java, cobaltite-interp.
- 2026-12-29 11:28 procobol-engineer: 1d051d3fa, the note of review 1: `copy_beside` removes a left .new first, with a test. Not compiled: to run cobaltite-description files_beside_a_table_have_its_mode, cobaltite-cli opentp1.

## Result

1. `record_locks.rs`: who has the lock found last (file, run unit, run) is reset at each look; UFI037 names a separate run, in Java too. interp/src/files.rs is unchanged.
2. The sentence of step 2 is corrected (01611 of WRIT comes after the lock too); OFR-035.
3. The first lock for updates counts the blocks again, and reads a TAM table again if the file has something else; OFR-036.
4. `.new` is made new with the mode of the table before a record is in it; OFR-037.
5. The UTP rows name functions; `the_inventory_names_the_functions_of_opentp1` holds them.

To run: cobaltite-runtime, cobaltite-description, cobaltite-rules; cobaltite-cli opentp1, two_runs; cobaltite-java.

## Review 1 (PASS)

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
