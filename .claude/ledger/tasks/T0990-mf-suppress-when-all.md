---
id: T0990
title: Micro Focus - SUPPRESS WHEN ALL
short: MF：SUPPRESS WHEN ALL
state: blocked
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t0990-sparse-keys
branch: t0990-sparse-keys
depends: [T0921]
claims: [crates/cobaltite-ir files, runtime files]
progress: 80
batch: 295
---

## Brief

SUPPRESS WHEN ALL of ALTERNATE RECORD KEY (fhmisc, Server Express 4.0 SP2). Evidence and expected result: ~/.cobaltite/patches/examples/micro-focus.tsv (column 7) and tasks/T0965. Try it on the newest build first. Pages cited by a test are mirrored to reference/ first.

## Cases

Rows of design/cases/files.tsv (programs: apps/cobaltite-cli/tests/file_cases.txt), each in the three ways.

| Case | Rows | Result |
| --- | --- | --- |
| Stored, not found by the key, two suppressed records | 166, 740 | 00, not found by the key |
| Status of a second suppressed record: WRITE, REWRITE, EXTERNAL, the vendor's ten records; the record itself; another key gives 02; GIVING | 741-744, 755-757 | 00 (HRLHLPDF613U903); 02 only by the other key |
| NOKEYCHECK, the key without SUPPRESS and left out | 763, 764 | the keys of the file count |
| READ PREVIOUS; old file, plain and with orders; UFI057 for DBCS and `WHEN 0` | 765-769 | passed over; as a new one; 39; refused |
| READ KEY, START, READ NEXT, REWRITE to and from, DELETE, key with the character in part | 745-748 | follow from fhmisc |
| Words of the clause, COMP-X key | 749, 750 | ZEROS, ZEROES, SPACES, literal with and without ALL and WHEN, before DUPLICATES |
| Value not one character, national key | 751, 752 | UFI057, every level |
| No DUPLICATES | 753, 754 | UFI058 |
| File: other program without SUPPRESS, bytes, orders | 758-760 | 39; header number 3; read back |
| RECORD KEY, GnuCOBOL | 761, 762 | refused |
| Two runs, every way beside every way: open before and after the change, killed run, second record (00), a run without SUPPRESS (39) | FBR-105 to 107 (`two_runs.rs`) | through the changes beside the data |

## Log

- 2026-12-29 11:32 runtime-engineer: test `a_suppressed_key_of_two_runs_...` in two_runs.rs, rows FBR-105 to 107; not compiled. Newest copy: d71e71e8d. batch294 not merged, as told.

- 2026-12-29 11:29 runtime-engineer: written on top of the uncompiled T0921 (b4ca09afb), nothing compiled. Copy: throwaway commit in ~/.cobaltite/scratch-moved/t0990/temp.id. Also corrected: DUPLICATES was not seen where SUPPRESS follows it. On a machine: Unspecified.java and hashes.tsv regenerated, then the tests of T0921 plus java --test run_records; then onto the real commit of T0921.
- 11:43: Review 1 answered, not compiled: UFI059 retired (00), its Rust and Java parts out; rows 166, 741-743, 755-757 and FBR-106 changed, 763-769 new; web search by Yahoo! JAPAN and Bing with plain requests (no WebSearch and no browser here). The variable length note is of COBOL/2 1.2.0, so 3.2 and 4.0.5 have it: no refusal. Copy to read: 9c0eb30a3 (its parent copy d71e71e8d).

## Commands of the common run (T0921 and T0990)

The worktree of T0990 has both, so one run is enough, and one commit: what is committed is the tree which was tested. Not run yet.

Before the machine starts, once batch294 is on main:

```
WT=/home/demo/Workspaces/koopa-rs-t0990-sparse-keys; S=~/.cobaltite/scratch-moved/t0990; R=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh
cd $WT && git switch --detach && git add -A && git commit -qm "Throwaway: uncompiled" && git merge main
```

Conflicts: the tables with `~/.cobaltite/scratch-moved/t0921/merge2.py`; then compare the `fn` names, and grep for the retired `URR014` and `URR015` and for `Description::new` and `Key {` without `sparse`.

On the machine, M being its id. Each line is one run; the output goes into a file.

```
# 1. Compiles, without warnings
$R $M $WT 'cargo check --locked --workspace --tests' > $S/1.log 2>&1
# 2. The two generated files, fetched in the same run (the next one sends the worktree again)
$R $M $WT '{ COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified; COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -p cobaltite-rules --lib options::dump; } >&2; tar cf - crates/cobaltite-java/src/Unspecified.java crates/cobaltite-rules/tests/options_dump/hashes.tsv' > $S/2.tar 2> $S/2.log
tar xf $S/2.tar -C $WT && git -C $WT diff --stat
# 3. The narrow tests first: what is new
$R $M $WT 'cargo test --locked --no-fail-fast -p cobaltite-runtime -p cobaltite-rules; cargo test --locked --no-fail-fast -p cobaltite-cli --test file_cases --test two_runs -- --nocapture' > $S/3.log 2>&1
# 4. The rest which the two tasks touch
$R $M $WT 'cargo test --locked --no-fail-fast -p cobaltite-ir -p cobaltite-interp -p cobaltite-java; cargo test --locked --no-fail-fast -p cobaltite-cli --test two_runs_sequences --test compile --test unspecified --test rules --test policy_of_file --test three_ways --test mf_indd --test mf_outdd --test written_files' > $S/4.log 2>&1
grep -hE "^test result|FAILED|panicked|error(\[|:)|overflow|signal|Skipped" $S/3.log $S/4.log
```

When all is green: one commit with the parents 02ff8ca15 (branch of T0921) and main, trailer Opus 5.5, both branches moved to it; then `$R $M $WT 'tools/dev/precheck.sh --no-tests'`, and `$R --clean $M t0990-sparse-keys`.

Runs 1 and 2 replace those which each task would need for itself. No golden and no NIST: neither the grammar nor the core is changed.

## Time

- 2026-12-29 11:19 → 2026-12-29 11:29 runtime-engineer (written, not compiled)
- 2026-12-29 11:30 → 2026-12-29 11:32 runtime-engineer (test of two runs, commands; not compiled)

## Result

## Notes for others

- 2026-12-29 07:35 manual-researcher: evidence is in commit 5f67747b4 in t0997-mf-research (worktree koopa-rs-t0997-mf-research), docs/evidence/micro-focus.md#mf-sparse-keys.
  Cases to pin:
  - WRITE with the suppressed value: status 0, READ by the prime key finds the record (fhmisc; FILES-166 has it).
  - READ KEY IS and START KEY = with the suppressed value: INVALID KEY, 23 (HRLHLHPDFB02, HRLHLHPDFC05; follows from fhmisc).
  - READ NEXT along the alternate key passes over these records (follows from fhmisc).
  - REWRITE to the value takes the entry away, REWRITE from it adds one (HRLHLHPDFB05; follows from fhmisc).
  - ZEROS, ZEROES, SPACES, a literal without ALL, without WHEN (diagram of HRLHLHPDF209).
  - a key with the character in some positions only is not suppressed (fhexfh, offset 6).
  Not told, for a registered point: a literal of more than one character; SUPPRESS without DUPLICATES; status 02 for a second suppressed record.

### PM, 2026-12-29

Research accepted (5f67747b4). What no page tells becomes a registered point; the inferences are marked as such in the docs.

## Review 1 (RETURN)

**T0921 second round (0837c2af9): PASS. T0990 (d71e71e8d): RETURN.** By reading only. I found no compile error in either; nothing was compiled or run.

T0921: PASS
- Every point of Review 2 is answered: the literal is refused before the run and the item at the WRITE, in run, compiled and Java. Rows 708 to 712 cover the default and `unguaranteed`. Evidence, guide and en/zh/ja agree.
- Still to do on a machine: regenerate `Unspecified.java`. Line 612 still has the value `as-printer` and the old text of UFI042.
- Note: FILES-705, 706 (and 761) are settled by a page, but their state is `unsettled`. `every_row_has_its_program` (`file_cases.rs:287`) forces this for every `status any` case. This belongs in a task of its own.

T0990: RETURN
1. **Run and Java differ without a word, with NOKEYCHECK** (found by reading, not run).
   - Program: `NOKEYCHECK`, a `FILE STATUS`, and the alternate key without `SUPPRESS` or left out. It opens a file made with `SUPPRESS` for I-O and WRITEs a second record with the suppressed value.
   - run and compiled take the keys of the file (`keyed.rs`, `take_keys`), and `tells_status` is set for every file with a status (`ir/rules.rs:142`). So they stop with UFI059.
   - Java takes the file's keys too (`KeyedFile.java:839`), but `.tellsStatus()` and the point are emitted only if the program's own key has `SUPPRESS` (`java/keyed.rs`, `has_untold_status`). So it writes the record and gives 00.
   - No row has NOKEYCHECK with a sparse file. Add one for the key without `SUPPRESS` and one for the key left out, in three ways.

2. **UFI059 should be settled as 00, not refused by default.** No page states it in one sentence, so this is my judgment, but the pages carry it as well as they carry the other inferences:
   - Status 02 is "the record just written created a duplicate key value for at least one alternate record key" (HRLHLPDF613U903/U904, ED 2.1 en). fhmisc 12.7.1: for the sparse value "the key is not stored".
   - The 23 of READ and START and the effect of REWRITE are derived from that same sentence and are executed. Only the WRITE status is refused.
   - The vendor's own example (fhmisc 12.7.1.1, system-reference-1-30) has `FILE STATUS`, writes ten records of all "A", and only has `INVALID KEY` on the WRITE. Here it stops at its second WRITE by default.
   - Proposed: give 00, marked in docs and evidence as an inference like the others, and retire UFI059 with its Java and `tells_status` parts. That also removes point 1. Make the fhmisc program a test case.
   - If the PM keeps the point: correct point 1, and do the search with a real browser. `micro-focus.md#mf-sparse-keys` says "no browser", which the evidence rule does not accept before registering. That also applies to UFI057 and UFI058.

3. **Claims and branches without a case:**
   - `READ PREVIOUS` passes over suppressed records (`sparse-keys.md`, three languages): no row.
   - A file without the record of its keys (made by an older version), opened with `SUPPRESS`: no row for the plain file or for one with orders (`cobaltite indexed file 1`). By the code, a suppressed record that has a place there gives 39 at OPEN.
   - UFI057 for a DBCS key and for a numeric literal (`SUPPRESS WHEN 0`): the code refuses both, and only `ALL "AB"` and a national key are tested.

**Your three questions**
- (1) Inferences: READ, START, READ NEXT/PREVIOUS and REWRITE are told as inferences in the guide (en/zh/ja) and the evidence ("no page writes them out"). That is enough. The compatibility pages state only the rule of the manual.
- (2) UFI059: see point 2.
- (3) Header 3 and two runs: no fault found.
  - Rust and Java write and read the same layout. The number and the keys have to agree, else the file is taken as damaged. Builds that know only number 2 refuse it as a later version.
  - A program without `SUPPRESS` gets 39. The side file carries the character, so two descriptions do not match.
  - FBR-105 to 107 cover open before, open after, and a killed run, for every pair of ways. FBR-106 has to change if UFI059 goes.

**Doubt, not a must-fix:** the docs say "executed in every version". The change lists of COBOL 3.2 (Sun) and 4.0.5 (DG/UX) say the file handler "now supports sparse keys for variable record length files", so before that release such files did not have them. Name this limit or refuse it there.

**Checked, no fault:** C-ISAM (fhmisc excludes it on UNIX) cannot be reached, as `IDXFORMAT` other than 0, 8 and 21 is refused at OPEN. Orders with place 0, SORT GIVING, and EXTERNAL files whose programs differ in `SUPPRESS` also hold.

**On a machine:** regenerate `Unspecified.java` (it lacks UFI057 to 059; `KeyedFile` asks for UFI059), then run `file_cases`, `two_runs`, `run_records`, `unspecified_files`, `design_cases` and `manual_pages`.

**Proposed line for `cases.md`:** "A flag set from the program's own description, while the run uses the description recorded in the file (NOKEYCHECK, EXTERNAL): test a program whose description lacks the clause."
