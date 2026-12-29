---
id: T0990
title: Micro Focus - SUPPRESS WHEN ALL
short: MF：SUPPRESS WHEN ALL
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t0990-sparse-keys
branch: t0990-sparse-keys
depends: [T0921]
claims: [crates/cobaltite-ir files, runtime files]
progress: 100
batch: 296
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
- 2026-12-29 12:26 T1110 taken in: one character repeated over the whole key is executed (FILES-890, 891), UFI058 has no `unguaranteed` value any more (FILES-754). Copy to read: 3b02f400b (T0921 with it), text precheck clean, not compiled.
- 2026-12-29 14:26 **Joined tree of T0921, T0990, T1104 and T0669, for batch 296.** Worktree /home/demo/Workspaces/koopa-rs-join-t0990-t1104-t0669, detached at 2b7951927: a throwaway commit, NOT GREEN. Branch join-t0990-t1104-t0669 is not moved (f8c6d4dc7). It contains t0928-on-java 6be3fab3b (in place of java-values-294) and main 07211f812.
  - Run on i-0b8a0116242c19232: `cargo check --workspace --tests` of the state before the last corrections, no warnings. The 9 test binaries that were red: green now are rules `unspecified` 23, java `unspecified` 2, `files_and_calls` 32, `mf_record_locks` 48, and `three_ways` with the two programs selected (15 passed, 1 ignored). Red: 6 tests, one each in rules `design_cases` and `dialect_questions`, cli `arithmetic_cases` and `file_cases`, interp `cics`, java `error_positions`.
  - Corrected by reading, not compiled: FILES-761 names the page HRLHLHPDF209 (VC 6.0 ja; the GUID is its picture); new value `run.remainder = "signed-quotient"` for REMAINDER"2" in place of asking `is_exact`; state of NUM-539 and 540; words of the refusal in FILES-209, 211 and 661 to 665; a `/` in a number of EXEC CICS is refused, and docs, LBI-003 and the test say so; OPEN OUTPUT for GIVING tells 9/009 for MF in `error_positions`.
  - `file_cases` stopped at the words of FILES-209, before any case ran: its cases are not judged since the merge.
  - To run, in this order, scripts in ~/.cobaltite/scratch-moved/join (the machine id is in them): `bash gen.sh` (check; writes Unspecified.java and options_dump/hashes.tsv again, as the new value changes them; its two java `unspecified` tests are red in that run), `git add -A` and amend, `bash red.sh 3`, `bash test.sh 2` (named tests, whole changed tables, three_ways, precheck).
  - When green: `git commit-tree HEAD^{tree} -p f8c6d4dc7 -p 6be3fab3b -p 02ff8ca15 -p 07211f812` with a message naming the four tasks and t0928-on-java, then move the branch.
  - T1075 part 2 (worktree koopa-rs-t1075-sort-goes-on, on b4ca09afb) changes the same SORT code: it has to be put on the joined one.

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

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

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

## Review 2 (PASS)

**T0990 (9c0eb30a3): PASS on the code, with one search step still open. T1104 (d1079a7b9): RETURN, small. `ARITHMETIC` alone is carried by the pages; `REMAINDER"2"` is not.**
By reading only, plus small programs with main's older binary. Neither commit is compiled or tested, so both still need test counts.

T0990: my points
1. **NOKEYCHECK: answered.** UFI059 and `tells_status` are gone from the runtime, IR and Java, so the two can no longer differ there. FILES-763 (key without `SUPPRESS`) and 764 (key left out) run in all three ways.
2. **UFI059 retired, 00: answered.**
   - HRLHLPDF613U903 has 02 only for a write that "created a duplicate key value", and fhmisc says the value is not stored.
   - It is marked as an inference in the evidence. Registry, inventory and the docs in en, zh and ja agree.
   - The vendor's program is FILES-742, and FBR-106 is changed.
3. **Missing cases: answered.** READ PREVIOUS is 765, files without the key record are 766 and 767, a DBCS key is 768 and a numeric literal is 769.
4. **Doubt on "every version": answered** with the COBOL/2 1.2 change list.

**Still open:** UFI057 and UFI058 stay registered points, but the evidence says no browser was there and docs.rocketsoftware.com was not read. The evidence rule wants that search before a point is registered. It needs no code: do it before the push, or give it a task.

T1104: does it carry a changed result without a point?

**`ARITHMETIC` with the default `REMAINDER"1"`: yes, 534 is right.**
- HRLHLHPDF80E defines the remainder by "the quotient (identifier-3)", and that item holds 100.
- HRLHLPDF603S005 applies `ARITHMETIC` to intermediate results "as the expression is evaluated".
- GC26-3857-3 p. 419 also fits for OSVS: a single pair of operands gives no intermediate result, except with TRUNC for COMPUTATIONAL items. It is worth adding to the evidence.

1. **`REMAINDER"2"` is not settled (NUM-358, NUM-359).** HRCDRHCDIR96 calls that method compatible with all IBM compilers **and** with ANSI 2002. For `P` this repository has two different answers for those two:
   - IBM gives 002 (NUM-351), and IBM-run.toml bases `whole-quotient` on this same Micro Focus page.
   - The standard gives 534 (FCD 2001, DIVIDE, rule 6c).
   - The FCD is also used only in part. Its quotient has the same number of digits as identifier-3, while our `"2"` keeps all digits (100 / 3 into `PIC 9` gives 1).
   - The evidence names only the limit "no example with P", not this conflict.
   - **Program:** `$SET ARITHMETIC"VSC2" REMAINDER"2"`, `T PIC 9(3)PP`, `DIVIDE 1234 BY 7 GIVING T REMAINDER R`. Main gives 002, the commit gives 534 without a word. `REMAINDER"2"` alone gives 534 on main already, also without a word.
   - **To do, one of two:**
     - Register a point for `REMAINDER"2"` with `P` in the quotient, whatever `ARITHMETIC` is. Refuse by default, with 534 as `unguaranteed`, in run, compiled and Java. It needs tests at both levels, the guide, and the browser search, which the evidence says was not possible.
     - Or settle IBM first. Page 338 has an intermediate field only for ROUNDED and for an edited item, and otherwise says "identifier-3, the quotient". If IBM becomes 534 without ROUNDED, the conflict is gone for that form. ROUNDED still has to be decided.
2. **`ENTCOBOL` and `OS390` have no case**, though the guide says in three languages that their result changes. Each value of a directive needs a test.
3. **The reason in NUM-358 cannot be run.** It says "as `DIALECT"VSC2"` sets both", but main refuses `DIALECT"VSC2"`, `"OSVS"`, `"ENTCOBOL"` and `"OS390"`. So only programs that set the directives themselves are affected; say so in the row.
4. **Row ids:** NUM-354 to 360 are taken in batch 294, as the task file says.

**Checked, no fault:** the new scale is applied before the digits are cut to the item, and the IBM path is unchanged. Run, compiled and Java ask the same rule. I found no caller left with the old signature. The guide says the same in en, zh and ja.

**Proposed line for cases.md:** "A page that names two models for one rule (IBM and the standard): compare what we have for each of them in the case at hand. If they differ, the page does not settle it."

### 2026-12-29 16:07, on main for batch 296 (no build)

T0990, T1104 and T0669 on main e7eb9f5c9, after T1129 and the merge of T1120 (`joined-296-on-main-71a5ff7b3.patch`): `~/.cobaltite/patches/batch296/``files-t0990-t1104-t0669-after-t1129-and-joined-296.patch` (106 files), tag `keep-files-296-merged`. The three patches in this order apply cleanly, and the result is the tree which was checked. **Not compiled.** Text precheck 0, syntax of the changed Rust files 0 errors, no case id twice, no case lost.

- T0921 and SORT/USE: the version of T1120 stands whole; the one of the old joined tree (`keep-join-files-296`) is dropped.
- Case lists and tables: merged by id. The words of the refusal in FILES-209 are those of `MF` (`WRITE AFTER ADVANCING for the file`); T1120 had those of the other dialects.
- `USE AFTER ERROR` in execution.md (en, zh, ja) and design/files.md: "not yet for the other dialects" contradicted `sort_performs_use`; now every dialect but GnuCOBOL.
- First on a machine: `M=<machine> bash ~/.cobaltite/scratch-moved/join/gen.sh`, which writes Unspecified.java and options_dump/hashes.tsv anew. Until then their two tests are red. Then `~/.cobaltite/patches/batch296/``files-t0990-t1104-t0669-tests.txt`.

- 2026-12-29 18:27 First full test of batch 296, file tests: patch ~/.cobaltite/patches/batch296/files-tests-296-on-30.patch on refs/join296/30 (worktree koopa-rs-files-296, uncommitted). 7 cases of file_cases, json, two_runs (2), mf_indd corrected; Java ACCEPT with INDD told a part record as UDI078, now 9/018 as run. The named tests pass on i-096d382107f05f1da; design_cases is red by MDV-137, 145, 186 (not of this task).

- 2026-12-29 18:53 FILETYPE"21" with 9/009, 9/018, 9/021 (three_ways, 6 programs): patch ~/.cobaltite/patches/batch296/files-filetype21-296-on-36.patch on refs/join296/36 (worktree koopa-rs-filetype21-296, uncommitted). Java gave the raw status instead of UFI061; with UFI061=unguaranteed both runtimes did, now 35, 98 and 30 (RM/COBOL User's Guide 12, pp. 424, 436). Cases FILES-951 to 964. The named tests pass on i-08a30b14b024c59bf.
