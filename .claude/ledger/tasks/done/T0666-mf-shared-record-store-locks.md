---
id: T0666
title: Micro Focus - one record store per path for indexed files (split piece 2; holds the research for T0666 to T0676)
state: merged
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.6
started: 2026-12-26 12:25
updated: 2026-12-27 02:36
actual_min: 20
progress: 100
depends: [T0667]
---

## Brief

Two opens of one path with AUTOLOCK, FILESHARE or MS LOCKING are refused today (T0641, T0628): valid Micro Focus code. Design and split: tasks/T0628-*.md, Result, pieces B and C.

- First fetch and read BKFHFHSHAFS003 and the record lock pages.
- B: one record store per path (indexed and relative files are held in memory and rewritten at CLOSE today). Alone it lifts no refusal.
- C: record locks with status 9/068, between programs of a run unit and between processes. Then lift the refusals with tests.
- No change of result or speed for a file opened once. Split into two tasks before dispatch if the research shows more than about 3 hours.

## Time
- 2026-12-26 12:25 → 2026-12-26 12:38 manual-researcher (13 min, T0666 and T0667 together)
- 2026-12-26 20:26 → 2026-12-26 20:32 runtime-engineer
- 2026-12-26 20:42 → 2026-12-26 20:43 runtime-engineer (test asked for by the review)

## Log

- 2026-12-26 11:58 pm: created from T0628.
- 2026-12-26 12:25 pm: research dispatched (no box needed).
- 2026-12-26 12:25 manual-researcher: started; research of the manual pages (T0666 and T0667 together).
- 2026-12-26 12:38 manual-researcher: research done, Result written (rules, statement table, 14 open points, split into 7 tasks, evidence text). progress 100 is of the research only; no code written. state review.
- 2026-12-26 20:26 runtime-engineer: started the code (code first, no box), on t0666-record-store with c94e240f4 of T0667.
- 2026-12-26 20:32 runtime-engineer: code, tests, docs written; nothing compiled or run. state blocked: needs EC2. See "Result of the code".

- 2026-12-27 02:55 pm: reviewed PASS and joined in branch batch283 (44211597d); Spot took the box 4 minutes into the full test. Waits for the full test of the next round (batch 284).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Research of the manuals only; no code, build or test was run. Page IDs without a prefix are Visual COBOL 2.3 Update 2 (VC 2.3 U2). Short names: S0nn = BKFHFHSHAFS0nn, CPRO = HRLHLHCPRO01U019 (Sharing Mode), PDFxx = HRLHLHPDFxx (A07 OPEN, B03 READ, B06 ROLLBACK, B07 REWRITE, C05 START, C0A UNLOCK, C0E WRITE), PDF209 file control entry, PDF611 sharing files on multi-user systems, PDF807 CLOSE, PDF808 COMMIT, PDF80B DELETE.

**Conclusion.** The pages settle nearly all of it for VC 2.3 U2 with the default settings. Record locks belong to the opening (file connector), work the same between two programs of a run unit and two run units, and give 9/068; sharing conflicts give 9/065 at OPEN. Fourteen points stay open (section 6).

**Correction to the design in T0628.** It says that WRITELOCK and FILESHARE keep several locks. They do not: AUTOLOCK or FILESHARE alone give one automatic lock; WRITELOCK acts only with LOCK ON MULTIPLE RECORDS (HRCDRHCDIR7C, HRCDRHCDIR36).

### 1. Sharing of an OPEN

The first line that applies decides (S002, CPRO, PDFA07, PDF209, PDF611 tables 10-5 to 10-7):

| Order | Condition | Sharing mode |
| --- | --- | --- |
| 1 | OUTPUT; EXTEND of a relative or indexed file | NO OTHER (always exclusive; see open point 7) |
| 2 | SHARING phrase of OPEN | as written |
| 3 | SHARING clause of SELECT | as written |
| 4 | OPEN WITH LOCK | NO OTHER |
| 5 | LOCK MODE IS EXCLUSIVE | NO OTHER, INPUT too |
| 6 | LOCK MODE IS MANUAL or AUTOMATIC, or AUTOLOCK / FILESHARE | ALL OTHER |
| 7 | none: INPUT | READ ONLY (OPENINPUTSHARED OFF, the default) |
| 8 | none: I-O, EXTEND | NO OTHER |

- Two openings are compared by table 14-3 of PDFA07; a conflict is 9/065 (S012), wherever the other connector is (CPRO).
- T0651, LOCK MODE part: with LOCK MODE IS EXCLUSIVE a second INPUT gets 9/065 (line 5). The MS LOCKING part is open point 6.
- With AUTOLOCK, by organization (PDF611):

| Organization | INPUT | I-O | EXTEND | OUTPUT |
| --- | --- | --- | --- | --- |
| record sequential | shared, no locks | shared, one automatic lock | shared, no locks | exclusive |
| line sequential | shared, no locks | shared, no locks | shared, no locks | exclusive |
| relative, indexed | shared, no locks | shared, one automatic lock | exclusive | exclusive |

### 2. Settings and their defaults

| Setting | Default | Page | Meaning |
| --- | --- | --- | --- |
| AUTOLOCK | off | HRCDRHCDIR1F | automatic locking instead of exclusive |
| FILESHARE | off (DIALECT"RM" sets it) | HRCDRHCDIR36 | AUTOLOCK + WRITELOCK |
| WRITELOCK | off | HRCDRHCDIR7C | WRITE/REWRITE lock too, only while locking multiple records |
| DETECT-LOCK | on | HRCDRHCDIR2N | READ without a lock reports a locked record |
| RETRYLOCK | off (RM sets it) | HRCDRHCDIR5P | READ waits for the lock |
| LOCKTYPE | 0 | HRCDRHCDIR4A | only with CALLFH |
| RM | off | HRCDRHCDIR5R, HRLHLHDRMF01U924 | files without locking syntax are LOCK MODE IS AUTOMATIC |
| MS LOCKING | see page | HRLHLHDMSO01U913 to U916 | relative/indexed AUTOMATIC (one lock) by default; MANUAL several; sequential EXCLUSIVE; NO LOCKING = EXCLUSIVE |
| DG | off | HRLHLHDDGI01 | relative/indexed MANUAL WITH LOCK ON MULTIPLE RECORDS |
| File handler: IGNORELOCK, LOCKTYPE, NFSFILELOCK, OPENINPUTSHARED, RETRYLOCK, RETRYOPEN, RETRYTIME, SKIPLOCK, STARTUNLOCK, COMMITFLUSH | OFF or 0 | HRFLRHEXFH17, 1F, 1L, 1O, 1T, 1U, 1V, 1Y, 20, 0R | most are taken only with their defaults today, so only the defaults need work |
| RUNITLOCKDETECT | ON | HRFLRHEXFH1W | locks seen inside the run unit |
| intra_process_record_locking, strict_file_locking | TRUE | HRRTRHRTCF0S, GUID-0DC41FD2 | same, and sharing enforced |

RUNITLOCKDETECT is OFF by default in Net Express 3.x and Server Express 1.0, 2.0 and 4.0 SP2, and ON from Server Express 5.0 on.

### 3. When a lock is taken and released

Taken, only on files open I-O and shareable (PDFA07, S003, PDFB03):

| Mode | Statement that locks |
| --- | --- |
| AUTOMATIC | every READ except WITH NO LOCK |
| MANUAL, one lock | READ WITH LOCK |
| MANUAL, multiple | READ WITH KEPT LOCK (WITH LOCK: open point 1) |
| multiple + WRITELOCK | also WRITE and REWRITE (S009, PDFB07, PDFC0E) |
| INPUT, line sequential, SHARING NO OTHER | none |

- LOCK ON RECORD, or no LOCK ON phrase, is one lock; LOCK ON MULTIPLE RECORDS and the ROLLBACK clause give several (PDF209).

Released:

| Event | One lock | Several |
| --- | --- | --- |
| next I/O on the file except START | yes (S008, S011, PDF611); REWRITE of the record just read too (KB 4038) | no |
| START | no (S008, STARTUNLOCK OFF) | no |
| DELETE | yes | that record only (PDF80B) |
| UNLOCK | yes | all of the file (PDFC0A) |
| COMMIT, ROLLBACK statement | all files of the run unit (PDF808, PDFB06) | same |
| CLOSE, explicit or implicit; STOP RUN | those of that opening (CPRO, HRRTRHRTCF0S) | same |
| EXIT PROGRAM with the file left open | no | no |

- The EXIT PROGRAM row, and STOP RUN as an implicit CLOSE, are my reading of CPRO, not a sentence of their own.
- COMMIT and ROLLBACK do not release a file lock (exclusive OPEN). Without Fileshare, ROLLBACK undoes nothing.

### 4. Statement by lock state (ready for tests)

The record is locked by another opening, default settings:

| Statement | Status | Record area | Position | Page |
| --- | --- | --- | --- | --- |
| READ that takes a lock | 9/068, no lock gained, also with NODETECT-LOCK | holds the record; INTO not moved | stays: next READ NEXT gives the same record | S010, S012, PDFB03, HRCDRHCDIR2N |
| READ that takes no lock (MANUAL plain, WITH NO LOCK, INPUT) | 9/068 | holds the record | stays | HRCDRHCDIR2N, S010; INPUT: IGNORELOCK OFF (HRFLRHEXFH17) and the RM locking page of VC 12.0 |
| the same with NODETECT-LOCK | 00 | filled | goes on | HRCDRHCDIR2N; fhmusr 6.4 (Object COBOL 4.1) |
| READ IGNORE LOCK | 00 | filled | goes on | PDFB03, HRCDRHCDIR2N |
| READ WITH WAIT, or RETRYLOCK | waits, then 00 | filled | goes on | PDFB03, HRCDRHCDIR5P |
| REWRITE | 9/068, file unchanged | - | - | PDFB07, S012 |
| DELETE | 9/068, record stays | - | - | PDF80B, S012 |
| WRITE of a new key | not affected (an existing key: its usual status) | - | - | PDFC0E |
| START | 00, never checks, takes or frees locks | - | set | PDFC05, S010 |
| OPEN | by section 1 only | - | - | PDFA07 |
| UNLOCK, COMMIT, ROLLBACK, CLOSE | own locks only | - | - | PDFC0A, PDF808 |

- Unlocked, or locked by the opening itself: the normal result.
- 9/068 is neither AT END nor INVALID KEY: those phrases and the NOT phrases do not run. USE AFTER EXCEPTION runs (PDFB03). With no FILE STATUS and no declarative the run ends, as for other 9/nnn.
- Status 51 is named by no Micro Focus page read. 9/213 (too many locks) depends on the operating system; proposed: never given here.
- After a READ with 9/068, sequential-access REWRITE and DELETE behave as after any unsuccessful READ (PDFB07, PDF80B).
- No Micro Focus syntax diagram of `cobaltite-parser/tests/diagrams/mf` has a RETRY phrase: it stays refused.
- EXTEND by several openings (record sequential): allowed, the order of the records is not specified. A reader that reached end of file does not see records added later (PDFB03).

Compile-time errors: COBCH0349 LOCK expected, COBCH0350 NO LOCK not allowed here, COBCH0351 LOCK on an EXCLUSIVE file, COBCH0352 KEPT on a file with one lock (HRERRHSERR9U to 9X); COBCH0138 (HRERRHSERR49).

### 5. Contradictions between pages, and what I chose

- OPENINPUTSHARED: HRFLRHEXFH1O of 2.3 U2 against S002 and CPRO. Chosen: OFF = READ ONLY, ON = ALL OTHER, as the same page of Enterprise Developer 6.0 and later says.
- Record area after a failed READ: "undefined" in the general rule of PDFB03, filled in S010 for a locked record. Chosen: S010, the special rule.
- What frees a single lock: S011 "another record", S008 and PDF611 "any operation". Chosen: any operation; KB 4038 says so for REWRITE.

### 6. Open points (searched, not settled)

Refuse or register only where the result depends on it, for example by marking a lock "uncertain" and refusing when another opening reaches that record.

1. READ WITH LOCK on MANUAL MULTIPLE: PDF611 says it locks, PDFB03 and PDF209 name only KEPT LOCK.
2. READ IGNORE LOCK on an AUTOMATIC file: does it lock a free record?
3. UNLOCK file-name: does it free locks of another SELECT of the run unit on the same path?
4. Does a failed I/O (10, 23, 9/068) free the single lock held?
5. LOCK MODE of line sequential files: "documentary" (PDF209, table of PDF611) against "can be made shareable" (text of PDF611, S002).
6. MS LOCKING EXCLUSIVE, two INPUTs (rest of T0651).
7. SHARING ALL with OUTPUT and a second INPUT: table 14-3 allows it, the general rule says exclusive.
8. SHARING ALL in SELECT, I-O or EXTEND, without LOCK MODE: which record locks?
9. RELATIVE KEY and the record length item after READ with 9/068.
10. SORT/MERGE USING over a file with a locked record.
11. EXTERNAL file whose programs differ in LOCK MODE or directives (refused already, T0641).
12. Levels with RUNITLOCKDETECT OFF (to Server Express 4.0 SP2), and those of UFI024: what is seen inside a run unit.
13. KB 7274: 9/068 on plain MANUAL READs in Server Express, a timing effect; not to be reproduced.
14. WAIT or RETRYLOCK when the holder cannot run meanwhile (same run unit; OpenTP1 processes, which share one thread here): it would hang. Proposed: refuse at the READ.

### 7. Proposed split

Hours are raw guesses, not multiplied by a factor of estimates.md. T0667's clause part comes first: it lifts the most valid code and needs no store.

| # | Task | h | Main files under crates/ | Refusals lifted |
| --- | --- | --- | --- | --- |
| 1 | LOCK MODE, SHARING, OPEN WITH LOCK, READ lock phrases, COMMIT/ROLLBACK, for a file opened once; sharing mode by clause; COBCH0350 to 0352 | 2.5 | cobaltite-ir/src/files.rs, statements.rs; runtime one_path.rs, connection.rs; interp files.rs; java CobolFile.java, files.rs; llvm emit.rs, native meta.rs | these clauses and phrases before the run; T0651 for LOCK MODE. A second opening the table allows stays refused at OPEN |
| 2 | One record store per path for indexed files (relative files have one) | 2.5-3 | runtime keyed.rs, one_path.rs; java KeyedFile.java, CobolFile.java | none alone |
| 3 | Record locks per opening, relative and indexed, runtime and interpreter; effects for WRITELOCK, NODETECTLOCK, RETRYLOCK | 3 | runtime: new lock table, keyed.rs, connection.rs; interp files.rs; rules options.rs | T0641 for AUTOLOCK, FILESHARE, MS, LOCK MODE inside a run unit (interpreter) |
| 4 | The same in Java and compiled programs, cross-check tests | 2-2.5 | java CobolFile.java, KeyedFile.java; llvm emit.rs; native lib.rs | the same for Java and native |
| 5 | Record sequential shared (I-O locks, several EXTEND), line sequential shared | 2.5-3 | runtime files.rs; interp files.rs; java CobolFile.java | sequential files with AUTOLOCK (rest of T0667) |
| 6 | OpenTP1 processes on the same store and locks (after T0628 piece A) | 1 | interp files.rs; apps/cobaltite-cli/tests/opentp1.rs | AUTOLOCK etc. between client and SPP |
| 7 | Register the open points, each with a test at its place (may be spread over 1, 3, 5) | 1 | rules (unspecified registry) | none |

**PM decision needed:** separate operating system processes. From reading the code (not run): each `cobaltite run` holds a relative or indexed file in memory and rewrites it at CLOSE, so two processes that update one file would lose updates silently. The OpenTP1 "processes" are in one process and one thread, so tasks 2 to 6 cover them, but not two separate runs. This needs its own task (operating system locks, or a refusal).

### 8. Tests to pin (each names the pages)

- Sharing by clause and mode: S002, CPRO, PDFA07. AUTOLOCK by organization: PDF611.
- The table of section 4, one case a row: pages in its last column.
- Release: one lock after REWRITE (S008), several (S009, PDF209), WRITELOCK (HRCDRHCDIR7C), START (PDFC05), UNLOCK (PDFC0A), COMMIT (PDF808), ROLLBACK (PDFB06), CLOSE (PDF807).
- NODETECT-LOCK: HRCDRHCDIR2N. Two programs of a run unit: HRRTRHRTCF0S, HRFLRHEXFH1W.
- COBCH0350 to 0352: HRERRHSERR9V to 9X.

### 9. Pages to add to reference/ (task 1, with README row and SHA256SUMS)

Read from the web, not in `reference/` yet. Copies are in `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/` (shaf, vc12, vc12b, more, ed, web), which may be cleared; the URLs are the source.

- `https://www.amc.rocketsoftware.co.jp/manuals/VC23U2/Eclipse/<page>.html`: BKFHFHSHAF, BKFHFHSHAFS003 to S011, HRLHLHDMSO01U915, HRERRHSERR49, HRERRHSERR9U, 9V, 9W, 9X, HRFLRHEXFH0C, 0E, 0F, HRRTRHRTCF0C.
- The same site at `/manuals/ED60/Eclipse/`, `ED80`, `ED110`, `VC110`: HRFLRHEXFH17, 1O, 1W, BKFHFHSHAFS003, 010, 011.
- `/manuals/SE50/`, `/manuals/SE51/`: fhshaf.htm, cyconf.htm, rhexfh1w.htm. `/manuals/SE40SP2/fhshaf.htm`.
- Visual COBOL 12.0, English: `https://docs.rocketsoftware.com/api/khub/maps/kqSEc7PNreRDjTSXypD2pg/topics/<id>/content`, ids: yk_O19lZcsvIb6GZNktSzg (Sharing Files), 6Oiqxe_BWWwaG~zbL0aOqw (Sharing mode), Q18PwMVdnuKeHuYOgyzPcw (Record Locking), JhUr7WYp94ojcjB8fJ0CXA (single), 3A28S2EU~bJDRDgy8S2GVA (multiple), q1aEdKi9WfGVyEVhAMcsFA (handling), gWI~Khp_W7zhFk~w32Vx9w (releasing), yTp4fv5Vgxg6z4vn46pbtA (status codes), 7P9isLbJRz_o11PkxENoqQ, 0tstaRuLhoAbjYOFyRTKFw, QQTME9wy0w08DWvgfKjEDQ (Language Reference: single, multiple, default), CzPBMJJvoKavuonxh0T32g (REWRITE), BOL_TEFJ0lacBkRZXxTyNQ (UNLOCK), zuF1RdlJAH1kxTOQom1vLw (B switches), YdLFnw7k0ye3EsYv7DUDVA (Fileshare transactions), zjj3lEvHYivUF60aZ9blSA (RM locking).

### 10. Text for docs/evidence/README.md (translate for zh and ja)

```markdown
<a id="mf-record-locks-t0666"></a>

## Micro Focus: shared files and record locks (T0666, T0667, 2026-12-26)

The manuals settle sharing modes, record locks and the statuses 9/065 and 9/068 for Visual COBOL 2.3 Update 2 with the default settings. The points they leave open are listed below.

- Pages that settle it:
  - Sharing and locking: BKFHFHSHAFS002 to BKFHFHSHAFS012 of Visual COBOL 2.3 Update 2 (fhshaf of Server Express 4.0 SP2, 5.0 and 5.1), HRLHLHCPRO01U019, HRLHLHPDF209, HRLHLHPDF611.
  - Statements: HRLHLHPDFA07, HRLHLHPDFB03, HRLHLHPDFB06, HRLHLHPDFB07, HRLHLHPDFC05, HRLHLHPDFC0A, HRLHLHPDFC0E, HRLHLHPDF807, HRLHLHPDF808, HRLHLHPDF80B.
  - Directives: HRCDRHCDIR1F, HRCDRHCDIR2N, HRCDRHCDIR36, HRCDRHCDIR5P, HRCDRHCDIR7C; HRLHLHDMSO01U913 to HRLHLHDMSO01U916.
  - Settings: HRFLRHEXFH17, HRFLRHEXFH1O, HRFLRHEXFH1W, HRFLRHEXFH1Y, HRFLRHEXFH20, HRRTRHRTCF0S, GUID-0DC41FD2.
- Knowledge base (community.rocketsoftware.com): KB 4038 (REWRITE frees the lock of the record just read), KB 4543 and KB 7229 (9/068 inside one run unit), KB 7274 (unexpected 9/068).
- Also read: these chapters of Enterprise Developer 6.0, 8.0 and 11.0, Visual COBOL 11.0 and 12.0; Net Express 3.1, Server Express 2.0 and 5.1 WP2; fhmusr of Object COBOL 4.1; the MPE COBOL 5.0 system reference.
- Not settled by any of them: READ WITH LOCK with multiple manual locks; whether READ IGNORE LOCK locks a free record; UNLOCK and the locks of another SELECT of the run unit; whether a failed operation frees the single lock; LOCK MODE of line sequential files; MS LOCKING IS EXCLUSIVE with two INPUTs; SHARING ALL with OUTPUT; SHARING ALL without LOCK MODE; RELATIVE KEY after 9/068; SORT USING over a locked record.
- The web, 2026-12-26:
  - WebSearch, in English, Japanese and Chinese: `9/068 READ WITH LOCK LOCK MODE IS MANUAL REWRITE releases`, `RUNITLOCKDETECT same run unit`, `レコードロック 9/068 REWRITE ロック解除`, `文件共享 记录锁 9/068`, `COBCH KEPT LOCK`. Nothing for `UNLOCK file opened twice same run unit`, `WITH LOCK versus WITH KEPT LOCK`, `IGNORE LOCK AUTOMATIC`, `line sequential LOCK MODE strict_file_locking`.
  - Yahoo! JAPAN: one KB article and cyadir of Server Express 5.0. Bing: no useful hits.
  - Google answered with a CAPTCHA (429) and DuckDuckGo with a bot challenge. Neither was gone round.
  - 404 at amc.rocketsoftware.co.jp: the how-to pages HHFLCHSHAF00 to 06 (VC23U2, VC110, ED60) and NX50/rhexfh1w.htm. The copies on microfocus.com deny access.
- Not searched: the Level II manuals (PDF); `reference/microsoft` in depth.
```
- 2026-12-26 12:38 pm: research accepted (13 min). This task is now piece 2 of section 7; piece 1 is T0667, 3 to 6 are T0672 to T0675, separate processes T0676. Open points (piece 7) are registered in the task where they occur.
- 2026-12-26 16:53 pm: progress set to 0: the 100 % was the research, the code is not begun.
- 2026-12-26 17:26 pm: the downloads are kept in C:/Users/lhttjdr/.cobaltite/pending-reference/T0666 until they go into reference/ with the first code task.

## Result of the code (runtime-engineer, 2026-12-26 20:32)

Worktree koopa-rs-t0667-record-locks, branch t0666-record-store at c94e240f4, uncommitted; patch C:/Users/lhttjdr/.cobaltite/patches/T0666.patch. Nothing was compiled or run.

- `keyed.rs`: `Store` (one per path, held by `Rc`, list `STORES` of `Weak`) replaces `SHARED`. Relative files as before, in every dialect. Indexed files join only for versions which look at one path (`OnePath.is_told`, passed by `connection.rs` with `with_one_store`). GnuCOBOL, the others and the versions of UFI024 keep "as it was when opened".
- `KeyedFile.java`: the same through `Content`, `withStore`, `isDescribedAs`.
- A store whose file was changed on the disk by something else (device and inode, length, time) is not joined: the next OPEN reads the file.
- Other keys, organization or record length: for INPUT only, each has its own store, as before. If one of the two can write: 39 (HRLHLHPDFA07, HRLHLPDF613U907; HRCDRHCDIR3Z), refused with NOKEYCHECK.
- No refusal is lifted. By a program only INPUT with INPUT reaches a common store today; that one sees the changes of another, and the 39, are reached only by the unit tests of keyed.rs until T0672 lifts the refusals. In Java these two paths have no test yet.
- A file opened once: OPEN has one more stat (indexed, Micro Focus), I/O moves the maps in and out of the store without a hash. Not measured.

For T0672:
- Locks can go into `Store` and `Content`; an opening has `Open` in Rust and the `KeyedFile` in Java.
- The same alternate keys in another order count as different keys.
- Hard links inside a run unit: `one_path` sees one file, the store goes by the path, so they are two stores.
- Defect on the base, not fixed: a sequential REWRITE or DELETE of a record which another description deleted after the READ panics in Rust (`expect("the record exists")`); Java puts the record back, or fails with a null. Reachable for relative files with GnuCOBOL, and with UFI024 at unguaranteed. cobc on Windows gives 61 to the second OPEN I-O, also with SHARING ALL OTHER, so the status could not be measured here; to try with cobc on EC2.

EC2, in this order:

1. `cargo check --locked --workspace --tests`
2. `cargo test --locked --no-fail-fast -p cobaltite-runtime`
3. `cargo test --locked --no-fail-fast -p cobaltite-interp`
4. `cargo test --locked --no-fail-fast -p cobaltite-java` (more than 5 minutes when the box is full)
5. `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages --test unspecified_files --test unspecified`
6. `cargo test --locked --no-fail-fast -p cobaltite-cli --test two_runs --test compile --test opentp1 -- --nocapture`

New tests: `one_store_of_an_indexed_file_...`, `a_reader_was_first_...`, `other_attributes_...`, `indexed_files_each_as_it_was_ufi024`, `gone_without_close` in keyed.rs; `readers_of_one_indexed_file_...` in two_runs.rs (run, compiled, Java).
- 2026-12-26 20:32 pm: written, not compiled; review of the patch started.

### Review

2026-12-26, reviewer, patch T0666.patch on c94e240f4 (the same as the worktree), by reading only; nothing compiled. Verdict: PASS for the box, on condition that the listed tests are green.

- Compile: no error found in Rust or Java. `Drop for Open` moves no field out, `Stamp` is `Copy`, the borrows of `store` end before `self.take`, and no use of `SHARED`, `is_shared` or `leave` is left.
- Every public operation which reads the records goes through `sharing`, and `open`, `close` and `Drop` fetch or lend, so none finds an indexed file empty while its records are in the store.
- Run and Java agree: same condition for joining (path without links, stamp, version), same attributes, same order (own description first, 39 where one can write), OUTPUT never joins, CLOSE sets the stamp again. NOKEYCHECK is refused by Java before the translation.
- Versions: indexed files only for Micro Focus versions which look at one path (`is_told`, `looksAtOnePath`). GnuCOBOL, the other dialects and the versions of UFI024 stay each on its own. Relative files join as before.
- A file opened once: same statuses and bytes; one more stat for Micro Focus indexed files.
- The expected output of `readers_of_one_indexed_file_...` agrees with my trace.

Tests of a common store in Java
- Joining is reached today: in `readers_of_one_indexed_file_...` F and G have one `Content` in Java.
- Possible today by a program, and missing: `OPEN INPUT F`, the file on the disk is replaced (`CALL "SYSTEM"` or a file routine), `OPEN INPUT G`: G has the new records, F the old ones. It tests `Stamp` and `withStore`, and belongs into this commit for run and Java (small).
- Not possible by a program: seeing the changes of another opening, and the 39, as `isLockedAt` comes first with 9/065 or a refusal. Only reflection or a hook would reach them. They have to be in the tests of T0672, which should not be accepted without them.

For T0672: the panic `expect("the record exists")` (`keyed.rs`, `rewrite_in` and `delete_here`) becomes reachable for indexed files too once the refusals are lifted. It must be fixed there first.
- 2026-12-26 20:35 pm: review PASS for the box; one more test asked for.
- 2026-12-26 20:48 runtime-engineer: test `a_file_replaced_between_two_readers_hrlhlhcpro01u019` added (two_runs.rs; run, compiled, Java). T0666.patch is new and goes on c94e240f4 + T0667b.patch. Not compiled or run; needs EC2.

### Review

New test `a_file_replaced_between_two_readers_hrlhlhcpro01u019` (T0666.patch, 2026-12-26, by reading only): **PASS**. It covers what was asked, in run, compiled and Java; the expected output follows from the code.
- 2026-12-26 21:04 pm: review PASS; waits for the EC2 round.
- 2026-12-27 00:45 pm: box up; compile, test, commit.
- 2026-12-27 02:36 runtime-engineer: committed 043b96487 with T0667 and T0764; tests in the file of T0667.
- 2026-12-27 02:36 pm: committed, tests green; short look at what changed; queued.
