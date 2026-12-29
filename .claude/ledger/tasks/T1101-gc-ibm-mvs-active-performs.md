---
id: T1101
title: GnuCOBOL - GC+IBM and GC+MVS come back at the end of any active PERFORM range, as cobc -std=ibm and -std=mvs do
short: GC+IBM 的活动 PERFORM
state: review
priority: medium
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0910-dam-small
branch: detached 4babf4999
commits: [4babf4999]
actual_min: 25
updated: 2026-12-29 11:50
depends: [T0935]
claims: []
progress: 80
batch: 295
---

## Brief

Measured with cobc 3.2 (T0935). In Java a PERFORM is a method call and cannot come back past another one. The docs say not yet.

T0935 (5f945fb3b) gives GC+IBM and GC+MVS the value of GC. Left for this task: 188, 194 and a PERFORM left inside an INPUT PROCEDURE (CTL-207, CTL-217; cobc -std=ibm and mvs: `p1 p2 out sorted back`).

## Log
- 2026-12-29 11:50 procobol-engineer: 4babf4999 on 5f945fb3b, detached. Not compiled and not run: no machine. javac of the Java runtime is clean, the generated `perform` was tried by hand with CTL-207 (right result), precheck text without findings.

## Time

- 2026-12-29 11:29 → 11:50 procobol-engineer (code)

## Result

Rule of cobc 3.2 -std=ibm and -std=mvs, one for all ten results: at the end of a procedure the innermost active PERFORM which ends there comes back, and it and all executed after it are ended. The end of a last paragraph comes before that of its section, as a place of its own; EXIT SECTION goes behind the first. SORT procedures, XML PARSE and declaratives are entries like others; TIMES has one count per statement; each call of a recursive program has its own entries.

Checked against a model with random programs: ibm about 1,040 and mvs 150. All agree but 3 of ibm, where cobc ends abnormally: a SORT executed again after it was left.

- Rule `run.performs-left = "any-end-comes-back"` for GC+IBM and GC+MVS, evidence measured; URR058 left the inventory.
- run and compiled: `Ends` of cobaltite-runtime. Java: `Cobol.Performs` and `Cobol.CameBack`, only in programs which can come to another end.
- Refused: a SORT executed again after it was left (CTL-229, as before); a GLOBAL declarative for a contained program which comes to another end (CTL-230; cobc hangs with such programs, so nothing could be measured), in Java each such program where that is possible.
- Rows: 199, 205, 207, 209, 215, 217 to ok; 218 to 241 new. CTL-228 (XML PARSE) is a defect only as Java does not translate XML PARSE.

### Cases

The table is design/cases/control-flow.tsv, CTL-198 to CTL-241.

### One common run for T0910, T0935 and T1101

Tree: 4babf4999 in the worktree (it holds T0910, T0935 and T1101). `M` is the machine, `W=/home/demo/Workspaces/koopa-rs-t0910-dam-small`, `P=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh`.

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

