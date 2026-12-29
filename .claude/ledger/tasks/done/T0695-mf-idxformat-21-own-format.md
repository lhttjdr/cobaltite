---
id: T0695
title: Micro Focus - indexed files of IDXFORMAT"21" in our own format, with a warning (split d)
short: IDXFORMAT"21"
state: merged
worktree: ../koopa-rs-t0695-idxformat-21
branch: t0695-idxformat-21
priority: high
owner: runtime-engineer
size: M
estimate_h: 8
actual_min: 72
progress: 100
depends: [T0693]
---

## Brief

As IDXFORMAT 0 and 8 do now. The warning says that files of a real RM/COBOL or Visual COBOL cannot be read or written; such a file is told by its content and refused, never overwritten.

Evidence: tasks/T0687-rm-file-formats-research.md, Result. Tests name the page IDs; docs in three languages.

## Time

- 2026-12-29 06:49 → 07:18 runtime-engineer (part of it for T0794)
- 2026-12-29 07:18 → 07:21 runtime-engineer: evidence search
- 2026-12-29 07:24 → 08:00 runtime-engineer: corrections of the table, code, docs
- 2026-12-29 08:05 → 08:14 runtime-engineer: points of review 2
- 2026-12-29 08:14 → 08:17 runtime-engineer: review 4 and the end of UFI048

## Log

- 2026-12-26 17:26 pm: created from the split of T0598.
- 2026-12-29 07:18 runtime-engineer: case table and design page written, handed over for a review; no code since the draft.
- 2026-12-29 08:00 runtime-engineer: table corrected (132 rows), code, tests and docs written; nothing compiled, nothing committed. Waits for a machine.
- 2026-12-29 08:14 runtime-engineer: the five points and the minor ones of review 2 written; not compiled, no test run, nothing committed. Patch on 3c50d95ab: ~/.cobaltite/patches/batch294/t0695.patch.
- 2026-12-29 08:17 runtime-engineer: UFI048 taken out (code, registry, docs, rows; IXF-119 is 00 at OPEN), IXF-133 and 133b by `fb-c`, OUTPUT cases for IXF-137. rhcdir3z and mgdirs of Net Express 5.1 WrapPack 1 found and cited. t0695.patch renewed. Not compiled, not committed; waits for a machine.
- At the merge: 35 new pages lie in ~/.cobaltite/patches/batch294/reference/micro-focus and have to go to `reference/` of the main checkout, then to S3; their README row and checksums are in the patch.
- 2026-12-29 12:48 PM: closed, in main with 478e91b04. Left: none (check that its new reference pages are in S3; the stale marks MDR-220, 330, 353, 354 are corrected in batch 295).

## Added (pm, 2026-12-29 06:51)
KEYCHECK and NOKEYCHECK (MDR-353, 354; tasks/T0967 defects 4 and 25): READ or START by a key the file does not have gives 39, not 00. For this the file must know its keys. Decide it with the format: a header of its own, or a file beside it; existing files without it are read as now, and the guide says so.

## Cases (2026-12-29 07:18, for a review before the code)

- `design/indexed-file-format.md` and `design/cases/indexed-file-format.tsv` (IXF-001 to 114) in the worktree, not committed. No row has a test yet.
- The code in the worktree is the older draft for IDXFORMAT"21" only, not compiled. It accepts 21 in every release; the table refuses it before 2.2 Update 2.
- To decide: the record in the data file (chosen) or in a file beside it; no record added to existing files; NOKEYCHECK done instead of refused, in Java too.
- Tests on main which change: FILES-040 to 042, 284, 285; FBR-044 (one SELECT names fewer keys: 39 when the file has the record); every test that compares the bytes of an indexed file.
- Found beside it: in Server Express 4.0 the entry IDXFORMAT of extfh.cfg wins over the directive (mgdirs); `Handler::refused_open` lets the directive win in each release (IXF row, defect by reading).
- With KEYCHECK the work is larger than size S.

## Evidence (2026-12-29 07:21)

docs/evidence/micro-focus.md#mf-keys-of-an-indexed-file in the worktree, not committed. For the rows after the review:
- IXF-029: 00 by the pages (one kind of key without IXNUMKEY); none names the status.
- IXF-049: settled, 46.
- IXF-058: 39 with the default settings; Server Express 1.0 by taking its ON/OFF text as a misprint. NOKEYCHECK with the configuration at its default there: not settled.
- IXF-111 is T1015: row changed to `defect`, not yet, with its reason. No other row changed.

## Review 1 (RETURN)

T0695, look at the case table and design page before the code

**Verdict: RETURN the table.** The architecture (header in the data file, old files untouched, NOKEYCHECK executed) is right. Ten points must be corrected before code. The state I read is the table of 07:21; docs/evidence/micro-focus.md was gaining a section "mf-keys-of-an-indexed-file" meanwhile.

Must fix
1. **IXF-068 cannot be met as written (confirmed by a run).** READ NEXT by the record key, then WRITE, does not keep the order of duplicates. I wrote keys 2, then 1, with one alternate value. By that key the old file reads 2, 1 and the copy reads 1, 2. Duplicates come in the order written (WRITE, HRLHLHPDFC0E, VC 11.0). Reading by the alternate key keeps the order for that key only; with two alternates no single order may exist (IXF-004). The way to get the record needs another method, or the guide must state the loss.
2. **NOKEYCHECK is not one rule for all releases (IXF-038 to 048, 057).**
   - Server Express 2.0: 39 already at OPEN (fhcnfg), as in 057.
   - Server Express 2.0.11 SP1 and 2.2 SP1: opened without checks, 39 at READ/START with KEY (cyadir).
   - Server Express 4.0 SP2: mgfile says that with OFF the handler "still checks that the keys … are a subset". classic/fhcnfg of the same release says no check at OPEN. This is a contradiction, so it needs an `unsettled` row.
   - mgfile is cited as support in 041, 042, 046, 082 and 085, but its sentence on the check is not mentioned.
   - Object COBOL 4.1, OCDS 4.1.40/4.2 and Server Express 1.0: the directive drops only the check of the number. 058 covers KEYCHECK only; NOKEYCHECK with a moved key has no row.
3. **IXF-026 (same alternates, other order: 39) is not supported.** HRLHLHPDF209 asks for data description, place and number, not order. HRCDRHCDIR3Z asks that all keys are given and match, which they do. The "ordinal position" in fhexfh 7.2.4 tells how a call names a key. 046 matches the same keys by place, so the two rows use different readings. Such a program runs today with the right result (tried: 00 and the right record). Mark it `unsettled` and search; do not give 39 as `ours`.
4. **IXF-035 contradicts the page that 034 cites.** HRLHLHGLOS01 lists the smallest and largest record size among the fixed file attributes. OPEN (HRLHLHPDFA07) leaves to the system which are checked. So 00 is not settled. The header also has no smallest size, so it could not be compared later.
5. **IXF-049 is settled: 46.** READ (HRLHLHPDFB02) sets the position to "no next record"; HRLHLPDF613U908 gives 46. The new evidence section says so, the row does not. The same after START.
6. **IXF-039: "the record area is left" is wrong for READ.** HRLHLHPDFB02 says its contents are unknown after a failed READ. Take it out.
7. **IXF-029 and 058 say "00 as today until settled".** An unsettled point must be refused or registered, not accepted silently. The new evidence settles 058 for Object COBOL 4.1: fhexfh KeyCheck, "All key position and attributes must match" = 39. 029 still has HRLHLHPDF209 ("same data description") against it, so it needs a registered point or the argument in the row. 028 (group for its items) has the same problem.
8. **A half-written header is read as records.** I cut the header to 18 bytes with record length 6: the binary of today opens it with 00 and gives "cobalt". Step 4 has no rule for a file shorter than the header that begins with part of its text. IXF-010 promises the result without a mechanism. Refuse any proper beginning of the text.
9. **IXF-090 and the decision "replaced in one step" are not always true.** If the folder is closed to the run, `write_in_place` (keyed.rs, about line 469) writes over the file; its comment says a break leaves "some of both contents". Split the row.
10. **The mark `RMKF` at offset 6 has no source for its place.** rm_cobol.rs and the design refer to docs/evidence/README.md#rm-cobol-file-formats. That section names the mark once, as "also of Fujitsu … cited only", without an offset. Record the source, or say that it is an assumption. Also, "never written over" in the design is false with IDXFORMAT"0" OUTPUT; 108 lacks that mode.

The five choices
- **a. Header in the data file: agree.** It travels with copies and is replaced with the records. For the planned layout with fixed records I built a file: the indexed OPEN of today's binary gives 39, as 072 says. But **an older sequential program gets 00 and reads the header as records** (tried). 072 and the guide must say so. Crash cases: points 8 and 9.
- **b. Old files never get the record: agree**, as the first writer need not name all keys. But 063 lets KEYCHECK go unchecked without a word. "Something that the run cannot know: is it told?" is in cases.md. Decide openly: a warning once for each file, or a stated reason against it.
- **c. 39 for number, place, length: agree** (HRCDRHCDIR3Z, HRLHLHPDF209, HRLHLPDF613U907). **DUPLICATES: agree**, more weakly: it is a flag of the key definition (fhexfh 7.2.4), and Object COBOL 4.1 says "attributes". **Order: do not agree** (point 3).
- **d. NOKEYCHECK executed: agree for Server Express 2.0.11 on and VC/ED 2.1 to 11.0** (the page is the same in the editions I read), not for the releases in point 2. Refusing the other record key at the statement (048) is right. 044 is a reasonable reading, but the text of URR055 says that no page tells this. Its `what` and `searched`, the inventory and unspecified-behaviour.md must change in the same commit.
- **e. 21 from 2.2 Update 2: agree.** I checked the pages: FILETYPE has 21 = RM from ED 2.2 U2 and sets IDXFORMAT; IDXFORMAT has 16 to 255 reserved up to 2.3 and names 21 from ED 2.3 U1 and VC 2.3 U2. The draft code accepts 21 in every release.

Affected: yes, and not told yet
The task file lists tests that change, not users; no docs/using page is changed or named. All of this begins only **after a file is made anew**, not at the upgrade, and the guide must say that.
- Stop with 39: a reader that names fewer keys (037; 080, which reverses the `ok` row FBR-044), other alternates, another fixed length that happens to divide the file (034), sequential and relative readers (073).
- Refused: LINE SEQUENTIAL (074), other dialects with other keys (077), COBOL 3.2 at its default FALSE (060).
- NOKEYCHECK with another record key: now stops after OPEN, so output can come before the refusal.
- Two runs with other keys: 39 in place of exit code 3 (084); docs/using/input/README.md quotes the old message.
- Byte comparisons, external tools, older Cobaltite and Java classes translated earlier. The help text of `run` says "Indexed files are kept as sequential ones".

Missing rows
- NOKEYCHECK: READ KEY and START KEY that name a record key the file does not have: 39 (048 has only the forms without KEY)
- NOKEYCHECK: START without KEY, and READ NEXT after a failed START (46)
- NOKEYCHECK: SORT and MERGE USING with an alternate, and with the record key, that does not match (URR055 is tested there today)
- NOKEYCHECK: REWRITE that changes an unnamed alternate; sequential WRITE out of order (21)
- MERGE USING with other keys (033 has SORT only)
- KEYCHECK and NOKEYCHECK, one row for each release group of point 2, OCDS 4.1.40/4.2 included
- FILETYPE"21" before 2.2 Update 2 (095 has only IDXFORMAT)
- IDXFORMAT"21" in Server Express 4.0 to 6.0 and Net Express (the design says no page; the table has no result), and in VC/ED 12.0 and 13.0 (12.0: the DIALECT"RM" page sets 21)
- INTEROP against IDXFORMAT: HRCDRHCDIR3N of VC 11.0 says INTEROP wins; INTEROP is refused today
- A file with part of the header; a file whose folder is closed to the run; a hard link to a file with the header
- A sequential program of an older version on a file with the header
- OUTPUT with IDXFORMAT"0" on a file with `RMKF`
- URR054, URR055 and each new point also at a non-default level

Minor
- "No page tells" for a broken header (069): run-time error 041, "index file is corrupt" (emfsta, Server Express 4.0 SP2), speaks for 9/041. Look at it before 39.
- 077 says its manual "is not looked at yet": look first. GnuCOBOL can be measured.
- 011 and 012 cite OPEN for 05; the status is on HRLHLPDF613U903 and U904.
- 010 and 051 ("as today", "refused or taken as today") name no result, so they cannot fail.
- 009 is the same file as 067. 005, 006 and 072 need an older reader: say how they are tested.
- 019 passes without any code; tie it to 020.
- 074 and 077 are refused because a page is silent, but have code "none": register them.
- Design, Known limits: the directive of Server Express 2.0 also compares the number only.

Proposed for cases.md
- A program that copies a file to a new format: duplicates of two alternate keys, written in another order than the record key.
- A new file header: a file cut inside it, and what the older version does with it in each organization.
- A page cited for one half of a rule: does another page of the same release say the opposite?
- "As today" is not an expected result: write the status or the message.

Not checked
Nothing was built. I did not compile or review the draft code. Not read: the EXTERNAL pages, the pages of COBOL 3.2 (059 to 062), GUID-8F9ACEE9, BKCGCGRMSCS003 and HRFLRHEXFH26. Rows 083 to 091 (several runs) were judged by reading only. The binary I used is older than the branch.

### Decisions (PM, 2026-12-29)

- Header in the data file, old files never changed, NOKEYCHECK executed by release: yes.
- IXF-026 (other order of the same keys): 00. HRCDRHCDIR3Z asks that all keys are given and match. Search once more for a page that says the opposite; only then 39.
- IXF-028, 029 (group for its items, another class at the same place): 00, since a key counts as alphanumeric without IXNUMKEY (HRLHLHPDF209) and the file handler has one type of key (fhbtrv). With IXNUMKEY and another class: a registered point.
- IXF-035 (smallest record size): the header holds it, so nothing is lost; the difference alone is a registered point.
- IXF-049: 46. IXF-058: 39 with KEYCHECK; NOKEYCHECK in the oldest products by the pages of each release, a contradiction inside one release is a registered point.
- IXF-063 (old file without the record): a warning once for each file when KEYCHECK is written by the user; with the default only the guide says it.
- A file cut inside its header is refused; look at run-time error 041 (9/041) first.
- IXF-068: the guide gives no way that changes the order of duplicates without saying so.

## Written, not compiled (runtime-engineer, 2026-12-29 08:00)

- All of it is uncommitted in the worktree; a copy with the new files is `target/t0695/t0695.patch` there (base 3c50d95ab).
- Table: 91 ok, 20 refused, 20 no-test, 1 defect (IXF-111, T1015). `target/t0695/table2.py` writes the table and `apps/cobaltite-cli/tests/indexed_cases.txt` (175 programs). The states are what the tests are to show; none has run.
- All ten points are done, one in another way than asked: a file cut in its header gives 9/041 from its 9th byte on; a shorter one is read as records, as `cobaltit` can be some.
- New points: UFI045 (sizes of varying records), UFI046 (LINE SEQUENTIAL), UFI047 (GnuCOBOL), UFI048 (NOKEYCHECK of Server Express 4.0). IXNUMKEY has no point: it is refused wherever it is given (IXF-131).
- Corrected on the way: SX-2.2 counted as Server Express 2.0 for NOKEYCHECK; READ without KEY where the record key of the program is an alternate key of the file is refused too (URR055), in Rust and Java.
- Guide: `docs/using/indexed-files.md` (en, zh, ja).

To run on a machine:
1. `cargo check --locked --workspace --tests`; javac by the Java tests.
2. `-p cobaltite-runtime`, `-p cobaltite-rules` (design_cases, manual_pages, docs_contents, unspecified_files, options_dump: regenerate its four files), `-p cobaltite-java --test unspecified --test micro_focus`, `-p cobaltite-interp --test mf_run_time_directives --test micro_focus_3_2_files`.
3. `-p cobaltite-cli --test file_cases --test two_runs --test compile`.
4. `tools/dev/precheck.sh` after the commit.

## Review 2 (RETURN)

T0695 code review, by reading only: nothing was compiled or run, by me or by the author. Paths are below /home/demo/Workspaces/koopa-rs-t0695-idxformat-21.

**Verdict: RETURN.** The design holds, and I found no way by which an existing file is changed or lost. There are five must-fix points, none large.

**Must fix**
1. **Java refuses a valid READ or START (confirmed by reading).** `crates/cobaltite-java/src/KeyedFile.java:333` and `:682`: `isUnnamed` is cleared only in `wantedInFile`, which is not reached when the file is not readable.
   - Scenario: NOKEYCHECK and FILE STATUS, file open OUTPUT, `READ F` without KEY gives 47. Then CLOSE, OPEN INPUT, `READ F KEY IS ALT`: Java stops with URR055, run and compiled read the record.
   - Rust clears it at 47 (`crates/cobaltite-runtime/src/keyed.rs:2667`, `:2804`). Clear it in Java at 47 and where `gated` fails, with a case for READ and START in the three ways.
2. **9/041 reaches programs of other dialects.** `keyed.rs:868` and `:929` (`unfit`) do not ask for the dialect, nor does Java (`KeyedFile.java:741`, `:800`). An IBM, ISO or GnuCOBOL program on a damaged file with the header gets `9` + X"29", a status only Micro Focus has. IXF-069 tests MF only. Decide per dialect (IBM and ISO 39, GnuCOBOL refused like UFI047 are candidates) and add cases.
3. **Sequential, relative and line sequential programs of other dialects on such a file: 39 without a case or a page for GnuCOBOL.** `crates/cobaltite-runtime/src/connection.rs:571-575`, `CobolFile.java:2687-2695`. IXF-073 and 074 run in MF only. The comment cites X3.23, which has no LINE SEQUENTIAL. The guide says "refused: UFI046" for LINE SEQUENTIAL without saying MF, while a GnuCOBOL program gets 39. Add rows and cases for IBM, ISO and GC; GC needs a measurement or a point.
4. **"Who is affected" misses a case (en, zh, ja).** NOKEYCHECK with an alternate key which the file does not have: before, OPEN 00 and the READ found records; now 39 at READ or START with KEY. In Object COBOL 4.1, Net Express 3 and Server Express 2.0 it is 39 at OPEN, in Server Express 4.0 UFI048. The table has only "another record key". Row 1 sends people to NOKEYCHECK, which does not help for a moved key in these releases.
5. **Broken text in `docs/evidence/micro-focus.md:1710` and `:1739`.** The new paragraphs were inserted in the middle of "Searched without more:", which leaves `Search**The same alternate keys…` and `ed without more:`.

**Minor**
- `crates/cobaltite-runtime/src/file_keys.rs:112` can panic (confirmed by reading): `content[NAME.len() + n.len()]` is out of range if the digits run to the end of what was read, for example a 32-byte file `cobaltite indexed file 123456789`. Sequential opens come here too. Use `get`; Java checks the length.
- Net Express 3.0 and 3.1: fhcnfg has only the summary "checks that the key definition … matches". It has no ON/OFF text and nothing on NOKEYCHECK. IXF-056, IXF-057, `design/indexed-file-format.md:97` and the comment of `mf_unchecked_keys` cite it for more. Write that 39 at OPEN with NOKEYCHECK is taken from Server Express 2.0.
- Guide row 1 has "DUPLICATES where the file has none"; the other way (IXF-025) gives 39 too.
- `design/indexed-file-format.md`, Known limits: the status for another class of key "is not settled", but IXF-029 is `ok` with 00. Say that 00 is the reading.
- `keyed.rs:228` and `:1005`: the comments name READ, REWRITE and DELETE; WRITE and START come here too.
- `apps/cobaltite-cli/tests/indexed_cases.txt:3601`: trailing whitespace (`git diff --check`).

**Doubt**
- Net Express 4.0 to 5.1: NOKEYCHECK is accepted as in later releases without a page of the directive. IXF-118 and the evidence say so openly, but no point is registered, while Server Express 4.0 of the same generation has one. PM to decide.

**Your questions**
1. My ten points: all addressed in table, design and code. The missing rows are in as IXF-115 to 132; those marked `no-test` give a reason.
2. **Cut header: I agree.** `cobaltit` can be a record, and a file cut to 8 bytes or less has lost everything anyway. IXF-069 a to h have both sides, and the design says it.
3. Existing files: I-O and EXTEND never add the header, and an unknown or broken header is left as it is. OUTPUT replaces the file, as before. Sequential, relative, line sequential, SORT and MERGE USING, two SELECTs and several runs look for the header before reading. Not checked: how `--input` places its files, and CICS files.
   - Older versions read the header as data in sequential programs; the guide says so.
4. Locks and REWRITE: right. Locks go by key and number in `.cobaltite-records`, not by offset, and CLOSE writes the whole file with its header.
5. Rust and Java: the same layout, padding rule and checks by reading. `file_cases` compares the bytes of the three ways.
6. Points: UFI045 to UFI048 and URR055 each have programs at the default and at another level, in the three ways. I worked out the header lengths of the one-, two- and three-key test files (75, 92, 109): right.
7. Guide: en, zh and ja say the same, the program is identical in all three, and my search for missing CJK spaces found none in the added lines. Point 4 and the DUPLICATES row are missing in all three.

Dropped after checking: a key behind the shortest record and DUPLICATES on the record key are refused in the IR; WRITE and START do ask for URR055 in run and compiled; two runs that make an OPTIONAL file are kept apart by the gate or the file lock; cyadir of Server Express 4.0 SP2 and 5.0 does have KEYCHECK.

**For cases.md**
- A flag set before a statement (such as "no KEY given") is cleared on each early return, and the next statement is tested after a failed one.
- A status that only one vendor has is not given to programs of other dialects which read the same file.

**Before the merge:** a compiled commit with test counts, `file_cases` and `two_runs` in the three ways, and `manual_pages`.

### PM decision, 2026-12-29 (after the review of the code)

- Damaged header in other dialects: IBM and ISO get 39; GnuCOBOL is refused as at UFI047.
- Sequential, relative and line sequential programs on a file with the header: IBM and ISO 39 with a row each; GnuCOBOL refused until measured; the guide names the dialect of each statement.
- NOKEYCHECK in Net Express 4.0 to 5.1: no page of the directive, so it joins the point of Server Express 4.0 (UFI048), with a program at the default and at another level.

## Review 2 answered (runtime-engineer, 2026-12-29 08:14; by reading, not compiled)

1. Java clears `isUnnamed` at the end of each statement (`gated`), so at 47 and where the gate fails. Rust left it set where the gate fails, too: corrected. IXF-133 (READ and START, three ways); IXF-134 has no test, as a lock which the system refuses is not made by one.
2. 9/041 only for Micro Focus: IXF-135 (IBM, X3.23-1985: 39), IXF-136 (GnuCOBOL: UFI047).
3. IXF-137, 138 (IBM, X3.23-1985: 39), IXF-139, 140 (GnuCOBOL). GnuCOBOL is measured now with cobc 3.2 on a file with our header: a sequential or line sequential program opens it with 00 and reads the bytes. That is the new point UFI049: refused by default, `measured` does the same. A relative one is refused at each level (UFI047), as cobc has another layout.
4. Guide: the row on NOKEYCHECK with an alternate key which the file does not have, and what helps by release; the dialect of each statement; DUPLICATES both ways.
5. The broken text of the evidence is whole again.
- UFI048 has Net Express 4.0 to 5.1 (IXF-119), and so LEVEL-12, which stands for 5.1. The two names of points are now `mf-indexed-file-gc` and `nokeycheck-other-keys-se40-ne`.
- Panic: `get` in file_keys.rs, a unit test and IXF-141 with the file of 32 bytes. The other minor points are done.
- `VERSION` of crates/cobaltite-native/src/meta.rs is 37: the description of a file has new fields.

For the PM to decide: UFI048 for Server Express 4.0. rhcdir3z of 4.0, 4.0 SP2, 5.0 and 5.1 (mirror amc.rocketsoftware.co.jp) has the directive open "without any checks". The sentence on a subset is in mgfile of 2.0.x to 5.1 alike and is about the entry KEYCHECK of the configuration file. So the point may not be needed there; it is kept as decided.

### PM decision on NOKEYCHECK, 2026-12-29 (replaces the one on UFI048)

rhcdir3z of Server Express 4.0 to 5.1 is the page of the directive and is clear: the file is opened without any checks. The sentence of mgfile is about the entry of the configuration file. So Server Express 4.0 gives 00, and Net Express 4.0 to 5.1 follows the page of the same generation, as 3.x follows Server Express 2.0; the evidence says so. UFI048 falls away (it was never in main); its number stays free.

## Review 4 (RETURN)

T0695, second look by reading (tree of t0695.patch on 3c50d95ab; nothing compiled or run; UFI048 left out). **RETURN for one thing: the test of point 1 is wrong. The product code passes. With this corrected I need no third look.**

**Must fix:** IXF-133 and IXF-133b in `/home/demo/Workspaces/koopa-rs-t0695-idxformat-21/apps/cobaltite-cli/tests/indexed_cases.txt` expect a result which their data cannot give. The alternate key is `fb-b` (byte 3), which is `x` in both records; `q` is in `fb-c` (byte 4). So READ and START by `q` give 23, not 00 and `22xqBB`. Make the alternate key `fb-c` in the SELECT, the MOVE and the KEY phrase of both.

1. `isUnnamed`: right. Java clears it in the `finally` of `gated`, so at 47 and where the gate fails. Rust clears it at 47 and at both failures of the gate. IXF-134 without a test is acceptable, with the reason it gives.
2. Other dialects: right, and Rust and Java agree; run and compiled share the runtime. IBM and X3.23-1985 get 39 for damaged, sequential, relative and line sequential. GnuCOBOL gets UFI047 for damaged and relative, UFI049 for sequential and line sequential. UFI049 has cases at the default, `measured` and `unguaranteed`, and for SORT USING.
3. Guide: en, zh and ja say the same, and the missing rows are there.

**Minor:** IXF-137 also says "OUTPUT replaces the file", but its programs open only INPUT, I-O and EXTEND: add an OUTPUT case or drop the words.
**When UFI048 goes:** besides code, registry and IXF-119, change row 27 and the third point under `NOKEYCHECK` of the guide (en, zh, ja), and the two UFI048 lines under "`NOKEYCHECK`, by release" in `docs/evidence/micro-focus.md`.
**Before the merge:** a compiled commit with counts of `file_cases` and `two_runs` in the three ways.

## Joined on batch293 (runtime-engineer, 2026-12-29 09:00; not compiled)

- Step `02-t0695.patch` in `~/.cobaltite/patches/batch294/join-files/`, all steps uncommitted in `../koopa-rs-join-files-294`; tests in `commands.txt` there.
- URR054, URR055, UFI045 to UFI047 and UFI049 take the policy at run time of batch293, in Rust and Java; test in `policy_of_file.rs`, row PRT-021.
- `three_ways`: six lines of `differences.tsv` and one of `not_yet.tsv` are gone with the test and the refusal they were for.
- 35 pages of `~/.cobaltite/patches/batch294/reference/micro-focus/` go into `reference/` with this step.

## Compiled and tested in the joined tree (runtime-engineer, 2026-12-29 09:04 to 10:45)

- Commit 478e91b04 on `join-files-294` (`../koopa-rs-join-files-294`), base 6392beb6e; corrections of tests in cfb8702f1, the tip.
- Corrected after the first compile: `Keyed` carries what the release says (`unchecked_as`); status after the declarative of a failed OPEN and CLOSE is 42 (IXF-030); level 10 alone is Object COBOL 4.1, 39 (IXF-062); files of COBOL 3.2 are `no` in Java. `Edition::Level10` and its texts are reached by library tests only, as the command takes LEVEL-10 for OC-4.1.
- Tests: the tip of `join-files-294`, counts in the report to the PM.
