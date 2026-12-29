---
id: T0921
title: Micro Focus - USE ON INPUT/OUTPUT/I-O/EXTEND, WRITE ADVANCING of line sequential files, status of OPEN OUTPUT of a folder, compiled RELATIVE KEY without VALUE
short: MF 文件声明部分与写入
batch: 296
state: merged
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1065-t1105-joined
branch: t1065-t1105-joined
depends: [T0894, T0920]
claims: []
size: M
estimate_h: 6
progress: 100
started: 2026-12-29 04:17
updated: 2026-12-29 14:26
commits: [c2f7b4ab8, 02ff8ca15, 65bfe80e8]
actual_min: 149
---

## Brief
Defects of the audit T0894, by number in its task file ("## Defects": pages, causes, likely neighbours); rows in design/cases/files.tsv, programs in apps/cobaltite-cli/tests/file_cases.txt. Defects 5, 6, 8 and 9.
Every corrected row changes from `defect` to `ok` in the three ways, with neighbour rows; design/files.md and the docs that claim or limit it change too.

## Cases

Rows of design/cases/files.tsv (programs: apps/cobaltite-cli/tests/file_cases.txt).

| Defect | Rows | Result |
| --- | --- | --- |
| 5, OPEN OUTPUT and folders | 037, 039, 336-343 | 9/021, 9/009; four organizations, with and without FILE STATUS |
| 6, RELATIVE KEY in sequential access, compiled | 088, 241 | as run |
| 8, USE for a mode | 179-184, 344-352 | X3.23-1985 VII-51 and X-34: modes, two files, folder, nested programs |
| 9, WRITE ADVANCING of line sequential | 210, 353-360 | BEFORE n executed; an item which is 0 ends the run |
| 9, the same, not told | 209, 211, 361-365 | point UFI042, refused by default |
| 9, the same, accepted | 366-369 | UFI042=unguaranteed: bytes of a line advancing file |

Claims to correct with the code: design/files.md, compatibility (README, execution), semantic-rules, unspecified-behaviour, inventory; new guide docs/using/files.md.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 04:17 → 2026-12-29 04:20 runtime-engineer (paused for T0920)
- 2026-12-29 04:35 → 2026-12-29 04:46 runtime-engineer (mostly on T0920)
- 2026-12-29 04:47 → 2026-12-29 06:44 runtime-engineer
- 2026-12-29 06:50 → 2026-12-29 07:08 runtime-engineer (review 1, written, not compiled)
- 2026-12-29 10:50 → 2026-12-29 10:56 runtime-engineer (code; T1079 and T1064 merged into this)
- 2026-12-29 11:15 → 2026-12-29 11:19 runtime-engineer (review 2, written, not compiled)

## Log

- 2026-12-29 11:29 runtime-engineer: states of the rows 705 and 706 are `unsettled`, as `every_row_has_its_program` wants for `status any`; in the worktree, throwaway 0837c2af9.

- 2026-12-29 04:46 runtime-engineer: branch at e195c1028; 8d9ca8c77 is still to be merged in. L2 switch read (Visual COBOL Hub 7.0, Visual Studio 2019 7.0, Server Express 5.1 WP2): files "written using a WRITE ... AFTER ADVANCING statement" are read rightly with +L2, whose terminator is x"0A" on UNIX and x"0D0A" on Windows; the bytes written are not given. Examples: no program with WRITE ... AFTER or BEFORE in the kept pages, in personal-cobol-1.1 (95 files) or in oracle/procobol-samples (searched as text). Still to read: public samples of the vendor, COBSOFT. Then rows and code.

- 2026-12-29 04:20 runtime-engineer: read only, no code yet. USE for a mode: X3.23-1985 VII-51 GR 5 b to e settles it (URR014 value "no"). WRITE ADVANCING of line sequential: BEFORE n (n >= 1) is settled by HRLHLHPDFC0E (record, then n line ends); the bytes of AFTER, PAGE and 0 are not told in reference/ (search script scratchpad/t0921/find.py). Next: the L2 run-time switch page (docs.rocketsoftware.com, "files written using a WRITE ... AFTER ADVANCING statement"), not yet read. Searched: docs.rocketsoftware.com (en, ja), Yahoo! JAPAN: nothing on the bytes; Bing and DuckDuckGo gave no readable results.

- 2026-12-29 05:09 runtime-engineer: batch292 merged (1692256d4). Vendor samples on GitHub and X-COBOL read: no evidence of the bytes of AFTER, PAGE and 0 -> point UFI042, search in docs/evidence/README.md#mf-line-sequential-advancing. URR014 and URR015 retired: X3.23-1985 VII-51 and X-34 settle them (X-34 read in the PDF). Code, 34 new rows, docs in three languages and the guide page written; first tests run on i-08c0835d41f384824.

- 2026-12-29 06:41 runtime-engineer: c2f7b4ab8 (code, tests, docs) and 02ff8ca15 (merge of batch292 at 3f53c385f). On i-08c0835d41f384824, merged tree: rules, interp and java whole, cli file_cases, compile, unspecified, rules: 3059 passed, 0 failed; runtime 221 passed. `cargo check --workspace --tests` without warnings. Precheck of 02ff8ca15 against 3f53c385f: ok (all six steps).

- 2026-12-29 07:08 Review 1: all eight points written in the worktree, uncommitted, never compiled. Next, on a pool machine: regenerate Unspecified.java (COBALTITE_WRITE_UNSPECIFIED=1, cobaltite-java --test unspecified) and hashes.tsv (COBALTITE_WRITE_OPTIONS_DUMP=1, cobaltite-rules --lib options::dump); check --workspace --tests; rules, runtime, interp, java whole; cli file_cases, compile, unspecified, rules; commit; precheck 3f53c385f.
- 2026-12-29 14:26 Part of the joined tree for batch 296: a throwaway commit 2b7951927, not green. What ran, what was corrected and what still has to run: Log of tasks/T0990-mf-suppress-when-all.md.

## Result

- 2026-12-29 14:05 Committed as 65bfe80e8 on t1065-t1105-joined (base f8c6d4dc7), with T0921, T1065, T1075, T1078, T1080, T1099, T1105, T1106, T1119. Pool runs: cargo check without warnings; every named test and changed table green (file_cases, table_cases, call_cases, arithmetic_cases, compile, interp, java and rules whole once and then what was red, lint, three_ways for the changed programs). Joined because part 2 of T1075 needs it. Java now says "opening G for SORT failed", as run does.

- Defect 5: OPEN OUTPUT of a Micro Focus program in a folder which is not there gives 9/009 (before: 30), of a folder 9/021 (before: 37); run, compiled, Java. OPEN I-O and EXTEND in a missing folder are rows 282 and 283 (T0947).
- Defect 6: compiled programs do not read the RELATIVE KEY item in sequential access.
- Defect 8: USE for INPUT, OUTPUT, I-O, EXTEND by X3.23-1985 VII-51 and X-34. URR014 and URR015 are retired; a setting which names one stops with a message.
- Defect 9: WRITE BEFORE ADVANCING n of a line sequential file (HRLHLHPDFC0E). AFTER, PAGE and 0 lines: point UFI042, refused by default, `unguaranteed` writes them as a line advancing file. Search: docs/evidence/README.md#mf-line-sequential-advancing.
- Guide: docs/using/files.md (en, zh, ja), its examples run by `files_as_the_guide_tells`. Rows FILES-336 to 369 are new.
- Open: the books disagree on error 021: recoverable in the Japanese contents of Enterprise Developer 6.0 to 11.0, fatal in the English ones (7.0, 8.0, 12.0) and in Server Express. 9/021 rests on emrunt; the docs state the conflict.

Review 1 (written, not tested; HRLHLHPDFC04, HRLHLHPDFA01, VII-51):

- 1: USE procedures of the files of SORT and MERGE run, by name and by mode, in run, compiled and Java, for Micro Focus. After a WRITE beyond the boundaries SORT goes on (settled); after other errors a procedure which comes back asks for UFI043.
- 2: the mode of an OPEN is set before the name is looked up; 38, 41 and 9/065 come after that already.
- 3: the six old long names of retired points are told as their codes are.
- 4: OPEN of a file open in another mode: one USE for either mode runs; with one for each UFI044. Search: docs/evidence/README.md#mf-use-second-open.
- 5, 6: guide, with a tested program for SORT and tests of its messages. 7: the `no` rows want UFI042. 8: rows 400-403, 404. New rows FILES-370 to 404.
- Open: IBM and ISO have the same rule for SORT (XI-11, XI-19), not executed; Java refuses the file mapping of COBOL 3.2 (rows 390-393).

Second round (written, not compiled, waits for a machine):

- Merged with batch294 at 0c0a57342. The worktree is detached at b4ca09afb, a throwaway commit that was never compiled and is on no branch; t0921-mf-file-declaratives is still 02ff8ca15. When green: `git commit-tree` of the tree with the parents 02ff8ca15 and the last tip of batch294, and move the branch there. Copies: ~/.cobaltite/scratch-moved/t0921/temp.id, the stash T0921-review1.
- Row numbers: FILES-336 to 404 of the text above are now FILES-636 to 704, as batch 294 has 336 to 344 and others use up to 507. New: FILES-705 to 707.
- UFI042: COBOL for UNIX 5.0 (system-reference-2-54) has a delimiter after every record and control characters in addition for every ADVANCING but BEFORE 1. The point stays; its accepted form is now `with-line-ends` instead of `as-printer` (rows 666 to 669).
- COBOL 3.2 and before: every ADVANCING of a line sequential file is refused (file.1); BEFORE n runs from Object COBOL 4.1 on. Rows 705 to 707. The versions before 3.2 have no page and are taken as 3.2.
- Review 2, point 1: BEFORE n (n of 2 or more) on Windows asks for UFI042, a literal before the run and an item at the WRITE, in the three ways; `unguaranteed` keeps x"0D0A" n times. Rows FILES-708 to 712, unit tests, evidence, execution.md, unspecified-behaviour.md, guide with an example (records of spaces). Point 2: Unspecified.java still has to be regenerated on a machine, before the commit. Notes: the versions before 3.2 are named in execution.md, and zh and ja have "from Object COBOL 4.1 on".
- mf_indd.rs of batch 294 set URR014, which is retired here: the setting is taken out of that test.
- The points 18, 19, 12 and 9 "Added by the PM" are in T0947 (rows 065, 282, 283, 287).
- To run: regenerate Unspecified.java and hashes.tsv, check --workspace --tests, rules, runtime, interp and java whole, cli file_cases, compile, unspecified, rules, three_ways, mf_indd, mf_outdd; then precheck.

## Added by the PM

From "Review 1" of T0894: points 18 (REWRITE of a line sequential record by a shorter one is stopped, HRLHLHPDFB05 format 1 and U908 call it successful: a valid program), 19 (by a longer one), 12 (065: a part record at the end of the file is 9/018, not 04), 9 (037: editions; OPEN INPUT, I-O, EXTEND in a folder which is not there).

## Review 1 (RETURN)

T0921 review 1 of c2f7b4ab8 / 02ff8ca15 against 3f53c385f: **RETURN** (2 must-fix, 6 minor)

How checked: by reading the whole diff. Where marked "run", I ran the older main binary with `URR014` and `URR015` = unguaranteed. The declarative and sort code there is unchanged by this branch, and those levels give the values the branch now makes the default. I did not run the branch itself. Compiled programs were checked by reading only.

**Must fix**

1. **`USE ON OUTPUT` / `ON INPUT` is not executed for the files of `SORT`/`MERGE` `GIVING` and `USING`, and this is now reached by default.**
   - Places: `crates/cobaltite-interp/src/sorting.rs:100` (`sort_file_done`), native `lib.rs:2342`, `CobolSort.java` (`isOpened`, no `declaring`).
   - Input: `use after error procedure on output`, `select f assign to "no/f.dat" file status is s`, `sort w ... input procedure inp giving f`.
   - Result: shows `start`, then the run ends with "opening F for SORT failed with the status ...". The USE procedure does not run. Confirmed by a run in `run` and Java. `USE ON f` does the same.
   - Page: HRLHLHPDFC04 (ED 2.1 en) says `GIVING` is "as if an OPEN statement with the OUTPUT phrase", and "any associated USE AFTER EXCEPTION procedures are executed".
   - On main the mode form was refused before anything ran (`URR014`). Now the program does its work and then stops at the `SORT`.
   - `execution.md:1759` says "not for the files of USING and GIVING", but there is no row, and nothing in `design/files.md` "Not yet" or in the guide.
   - Needed: execute it, or refuse the combination before the run. At the least, add `defect` rows (GIVING, USING, MERGE; by name and by mode) with this page, and list it under "Not yet".

2. **`USE` for a mode does not run when the name gives a status before the file is opened.**
   - Places: interp `files.rs:359`, native `lib.rs:1735` (`Err(status) => status`). `connection.open` is never called, so `connection.mode` stays `None`.
   - Input: `--dialect MF:COBOL-3.2`, `assign to "$file1"` with no `dd_file1`, `USE ON INPUT`, `OPEN INPUT F`.
   - Result: only `next 35`. With `assign to "none.dat"`, or with `USE ON f`, it is `use 35 / next 35`. Confirmed by a run.
   - X3.23-1985 VII-51 GR 5 has "in the process of being opened", so the procedure has to run. Without `FILE STATUS` the run ends although there is a USE procedure (by reading).
   - Compiled has the same code. Java refuses this mapping, so it is not affected.
   - The docs claim USE for a mode "in every version". Set the mode before the path is looked up, and add a row.

**Minor**

3. **A retired point set by its long name gets no help.** `code_of` in `crates/cobaltite-rules/src/unspecified.rs` looks up `retired` by code only. `unspecified.run.declaratives-after-close-mf = "unguaranteed"` was valid; now it gives "is no code, prefix, name or class ...". The guide promises "is no longer a point, so remove this setting". Keep the old names with the retired codes, and test it. (By reading.)

4. **`OPEN OUTPUT` of a file already open `INPUT` (41), with a USE for each mode, has no row.** The code runs the INPUT one (`in 41`, run and Java). By GR 5 both conditions hold: open in input mode, and being opened in output mode. Add an `unsettled` row or a point, not a silent choice.

5. **Guide, `docs/using/files.md` (en, zh, ja), who is affected:**
   - `SORT`/`MERGE GIVING` into a missing folder or onto a folder also changes its message, from 30/37 to 9/009 and 9/021. It is not named.
   - Defect 6 is not told: compiled programs with a RELATIVE KEY item without a value, in sequential access, now give another result.
   - The ADVANCING section does not say that older versions refused every ADVANCING of a line sequential file, so only `BEFORE n` changed.

6. **Guide, line 67: "This gives the same file with every version" is wrong as written.** On this page "older versions" means Cobaltite, and those refuse `BEFORE ADVANCING` here. Say "every version of Micro Focus", in zh and ja too.

7. **The `no` rows FILES-209, 211 and 361 to 365 do not check their message.** `refused()` in `file_cases.rs:110` only wants exit 1 and `m.cbl:`, so a parse error would pass in compiled and Java. The interp test checks the UFI042 text for four phrases, but not for an item after `AFTER` or for `C01`. Let these rows require `UFI042`.

8. **Missing rows, correct by reading:** `SELECT OPTIONAL` with `OPEN OUTPUT` in a missing folder (9/009 in all organizations), and USE for a mode with an EXTERNAL file opened in a called program.

**Your questions**

- **Does UFI042 stop anything that ran?** No. Main refused every `ADVANCING` of a line sequential file (`ir/src/files.rs`, "not supported: ADVANCING for a file which is LINE SEQUENTIAL"). The branch only lifts `BEFORE n`. The refusal is justified: the page gives no bytes.
- **UFI042 levels:** reached at the default before the run and at the statement (FILES-359), and at `unguaranteed` (FILES-366 to 369).
- **Three ways:** equal by reading for status, bytes, the 48 check before the zero check, and the message without `FILE STATUS`. Points 1 and 2 are wrong rather than unequal.
- **Other dialects:** unchanged. The new statuses depend on the Micro Focus mapping, and other dialects still refuse ADVANCING (tested in `programs.rs`).
- **Pages:** VII-51 GR 5 b to e, X-34 GR 1, HRLHLHPDFC0E (format 1 for line sequential; "usually as if ... BEFORE ADVANCING 1 LINE") and emrunt 009, 021 and 4.2.2 say what is cited.
- **`ok` rows FILES-336 to 369:** each has a program that checks its result in the three ways, and `every_row_has_its_program` ties the ids.
- **en, zh, ja:** the same content; spacing is fine; no history or task ids. No vendor comparison. Trailers are present.

**Lines for cases.md**

- (Files) A USE procedure, by name and by mode: also for the files of SORT and MERGE (USING, GIVING), whose page says that it runs.
- (Files) A status that is given before the file is opened (name not mapped, locked, already open): does the USE for the mode of that OPEN run?
- (Rules) A point is retired: its long name in a setting gets the same message as its code.
- (Common) A refusal is lifted: what else did it keep from running (here SORT GIVING with USE for a mode)?

## Review 2 (RETURN)

T0921, second round (06bba9aa7 against cc1a57c89): **RETURN**. One must-fix (BEFORE n on Windows) and one step that was already on your list. All eight points of review 1 are answered. I only read; nothing was compiled or run.

**Must fix**

1. **`WRITE BEFORE ADVANCING n` with n >= 2 on Windows writes bytes that no page settles, without a word.**
   - Places: `crates/cobaltite-runtime/src/files.rs`, `advanced_line` (`end.repeat(n)`); `CobolFile.java`, `writeBefore`. `docs/evidence/README.md#mf-line-sequential-advancing`, `execution.md`, `unspecified-behaviour.md` and the guide call it settled for every platform.
   - Program: rules for Windows, `organization line sequential`, `write r before advancing 2 lines`, then `write r`. It now gives `ab 0D0A 0D0A cd 0D0A`.
   - The pages:
     - system-reference-2-54 (COBOL for UNIX 5.0): every phrase except BEFORE 1 writes "control characters in addition to the delimiter". That includes BEFORE 2, so it is as open as `AFTER`.
     - For x"0D0A": the DOS/Windows part of the same page calls the line feed of print records x"0D0A".
     - For x"0A": fhorgs of Net Express 3.0 (a later book) gives x"0A" for printer files.
     - HRLHLHPDFC0E settles only that no phrase is usually as BEFORE 1.
   - A program can see the difference. For DOS/Windows, 2-54 says that only x"0D" ends a record on input and that an additional x"0A" is discarded. So `0D0A 0A` reads back without an empty record, and `0D0A 0D0A` with one.
   - On UNIX both readings give `0A 0A`, so rows 210 and 654 to 658 stand. BEFORE 1 is settled on both platforms.
   - Needed:
     - On Windows, n >= 2 asks for `UFI042` (or a point of its own), for a literal and for an item, in the three ways. The present bytes can stay as the `unguaranteed` value.
     - Rows with rules for Windows, at the default and at `unguaranteed`. Today only the runtime unit test `advanced_lines_of_micro_focus` has Windows, and its bytes come from our own output.
     - "Settled" limited to UNIX in the evidence and docs, and both pages named there.
     - The guide recommends `BEFORE ADVANCING 2`. For Windows it should say: write a record of spaces, which gives a certain x"0D0A".

2. **`crates/cobaltite-java/src/Unspecified.java` is not regenerated (known, on the author's list).** It has the old text of UFI042 with `as-printer`, and neither UFI043 nor UFI044. It has to be in the same commit.

**The eight points of review 1**

| Point | State | Where |
| --- | --- | --- |
| 1 USE for files of SORT and MERGE | answered; same logic in run, compiled and Java | rows 670 to 689: by name, by mode, MERGE, GLOBAL, boundary 24, UFI043 at both levels |
| 2 mode set before the name is looked up | answered; also 38 and 41 | rows 690 to 696; Java refuses the 3.2 mapping (690 to 693, `defect`) |
| 3 long names of retired points | answered; six names | `old_names_of_retired_points_are_told`, and the guide test |
| 4 second OPEN with a USE for each mode | answered, UFI044 at both levels | rows 695 to 699 |
| 5 guide, who is affected | answered in en, zh, ja | GIVING, RELATIVE KEY, older versions refused every ADVANCING |
| 6 "every version" | answered; the sentence is gone | "from Object COBOL 4.1 on" |
| 7 `no` rows check their message | answered | 209, 211, 661 to 665 want `(UFI042 ` |
| 8 missing rows | answered | 700 to 703 (OPTIONAL), 704 (EXTERNAL) |

**The merge, by reading:** no duplicate row ids and no row lost (three titles reworded). No test function is lost; two in `rules/tests/unspecified.rs` are renamed. No conflict markers.

**Notes, not holding up**
- `ir/src/files.rs:1695` and the docs say "in COBOL 3.2 and earlier" with file.1. That page is of 3.2 only, and the evidence admits there is none for earlier versions. The message should say they are taken as 3.2. Rows 705 and 706 test only 3.2.
- `docs/zh` and `docs/ja` `execution.md`: the first sentence on ADVANCING lacks "from Object COBOL 4.1 on", which English has.

**Still to run after the fix:** the author's list in the task file. `hashes.tsv` already has the new rows, but still has to be regenerated and compared.

**Line for cases.md:** (Files) Bytes that depend on the platform: does the page settle them for Windows as well as UNIX, and is there a row with rules for Windows? Compare what a READ gives back under each reading.

## Review 3 (PASS)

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

### 2026-12-29 16:07

On main for batch 296, not compiled: see the last entry of T0990.
