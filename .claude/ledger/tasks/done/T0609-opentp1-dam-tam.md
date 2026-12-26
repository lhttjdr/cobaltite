---
id: T0609
title: "OpenTP1: DAM/TAM"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.5
started: 2026-12-26 11:21
actual_min: 55
progress: 100
state: merged
worktree: ../koopa-rs-t0609-opentp1-files
branch: t0609-opentp1-files
depends: T0589
updated: 2026-12-26 14:47
commits: 0496d56f1
claims: OpenTP1 runtime (DAM, TAM)
---

## Brief

Piece of the OpenTP1 split: tasks/T0589-opentp1-impl.md (Notes for others, sizes and pages) and tasks/done/T0066-*.md (Result). Builds on T0589 piece 1. Tests name the PCBL pages; docs en/zh/ja (docs/using/input/README.md#opentp1, compatibility row "Hitachi OpenTP1").

## Time
- 2026-12-26 11:21 → 2026-12-26 11:54 runtime-engineer (33 min)
- 2026-12-26 12:03 → 2026-12-26 12:11 runtime-engineer (8 min; the small tests of T0611 and T0628 included)
- 2026-12-26 14:33 → 2026-12-26 14:47 runtime-engineer (14 min; tests of T0611 and T0628 included)

## Log

- 2026-12-26 pm: created from T0589's split.
- 2026-12-26 11:21 runtime-engineer: started; pages of DAM and TAM read (PCBL).
- 2026-12-26 11:54 runtime-engineer: written without the box, uncommitted; patch 2-T0609.patch. progress 80% = code, tests and docs written, nothing compiled or tested. needs EC2.
- 2026-12-26 12:11 runtime-engineer: the 3 must-fix points and the doubts of the review written; patch 4-review.patch; nothing compiled or tested. progress 85% = all written, tests not run. needs EC2.
- 2026-12-26 14:47 runtime-engineer: committed 0496d56f1; workspace check 0 warnings; related tests 1926/1926 in 81 results (cli opentp1 45 and input; description, rules, runtime, interp whole; java unspecified, descriptions, two_files_on_one_path): DAM and TAM tests; the read-only .tam test ran (no Skipped). Since the review only tests, the sentence on separate runs, and a renamed method (point to decide in data.rs, so that the registry test finds the codes). Golden and NIST not run.

## Result

Committed 0496d56f1 and tested on EC2; where the text below says uncommitted or untested, it is of before.

**After the review (4-review.patch, on top of patches 1 to 3; it wins where the text below differs):**

- EXEC SQL: refused at the first change of a recoverable DAM file or a TAM table. Not before the run, as the request code is data. What happened before it stays, and the docs say so. The check at the end is an internal error.
- Commit: every file is opened for writing, and new tables are written beside the old ones, before the first change; a rename replaces a table with deletions. A later failure puts back what was changed. The docs say what a kill can leave.
- UTP014 retired: STAT gives 01612. UTP016 retired too: the reviewer's row is there, so REWT gives 01605 and WRIT is possible. Totals are therefore 393 points and 647 rows, not 394 and 648.
- UTP015 names `dam-update-block`. FNXR for a tree stays 01729; the contradiction of PCBL0134 is recorded, with the guide and the C reference, which have NEXT for hash tables only.
- New tests: changes_of_files_with_exec_sql_…, a_commit_changes_all_files_or_none_… (prints `Skipped:` if the user can write read-only files, as root can), dam_updates_after_a_read_for_reference_…, and the unit test a_commit_which_fails_is_taken_back.

Uncommitted in the worktree; patch `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/opentp1-281/2-T0609.patch` (on top of 1-T0611.patch, base 70a5b4c28). Needs EC2: nothing is compiled or tested; rustfmt only parsed the changed files.

- CBLDCDAM and CBLDCTAM run on files named in `[opentp1]`: `crates/cobaltite-description/src/opentp1/data.rs`, hooks in opentp1.rs and in the interpreter. Locks between branches, recoverable and non-recoverable files, commit and rollback are included.
- Points UTP012 to UTP023 are new: refused at every level, except UTP018 (order of a hash table), which `unguaranteed` accepts in the order of the keys. Totals: 395 points, 649 inventory rows.
- New refusal: a run with EXEC SQL that ends with an open transaction which changed DAM or TAM.
- Java and native still refuse `[opentp1]` whole before they start.
- Manual 3000-3-D53-C0 added: rows in reference/README.md and SHA256SUMS; the PDF itself (gitignored) was copied to the main checkout's reference/hitachi/.
- Search: docs/evidence/README.md `#hitachi-opentp1-file-points`. Google and DuckDuckGo answered with a captcha, Bing gave only product overviews, Yahoo! JAPAN worked.
- Tests: about 14 new ones in apps/cobaltite-cli/tests/opentp1.rs.

EC2, once for T0611, T0609 and T0628 (`ec2.sh t0609-opentp1-files '<command>'`):
1. `cargo check --locked --workspace --tests`
2. `cargo test --locked --no-fail-fast -p cobaltite-cli --test opentp1`
3. `cargo test --locked --no-fail-fast -p cobaltite-description`
4. `cargo test --locked --no-fail-fast -p cobaltite-rules`
5. `cargo test --locked --no-fail-fast -p cobaltite-java --test unspecified` (if only the generated table differs: once more with COBALTITE_WRITE_UNSPECIFIED=1 and copy the file back)
Filter: `test result|FAILED|panicked|error:|overflow|signal|Skipped`.

## Notes for others
- 2026-12-26 01:29 pm: user put OpenTP1 first; dispatch as soon as T0589 passes review (branch from the T0589 tip; same file opentp1.rs: at most two pieces in parallel).
- 2026-12-26 11:15 pm: dispatched, code first without the box (batch 281).
- 2026-12-26 11:58 pm: written; sent to review.

## Review
- 2026-12-26 12:03 reviewer: **MUST-FIX**, 3 points (read only, nothing compiled). Paths: data.rs = crates/cobaltite-description/src/opentp1/data.rs.
  1. crates/cobaltite-interp/src/opentp1.rs:105, EXEC SQL refused only at the end of the run. It can be told earlier: CBLDCTRN already refuses every end of a transaction with EXEC SQL, so the first change of a recoverable DAM block or TAM record in such a run can never be committed. Program: BEGIN, EXEC SQL INSERT, EXEC SQL COMMIT, DAM WRIT, STOP RUN: the row is in the database, the output is shown, then the run is refused and the block is not written. Refuse at the first WRIT, REWT 'U', MFY, STR, ERS (has_sql is in Around); keep the check at the end as an internal error or remove it. The test ends-sql then changes its place.
  2. data.rs commit (Files::commit, write_parts, std::fs::write): a commit can be left half done. DAM files are written before the TAM files are opened for writing, and Files::new only reads them. Program: DAM WRIT and TAM MFY in one transaction, the .tam file read-only: DAM is changed, then "cannot write", the run fails. docs/using/input/README.md:459 (and zh, ja) says a run which fails leaves the files as they were. A TAM commit with a deletion truncates the file first (std::fs::write), so a kill or a full disk there loses the table; keyed.rs:748 already writes a new file and renames it. Open all files for writing before the first write (or check it before the run), use the rename for the rewrite, say in the docs what a kill during the commit can leave, and add a test with a read-only file.
  3. data.rs:1114, UTP014 is settled by PCBL0046: 01612 is for a returned data name whose value is wrong "or in which spaces are not set", so either way for one which is not spaces. Usual program: STAT twice without MOVE SPACES between: the second stops the run, where the page gives 01612. Return 01612, drop UTP014 (counts 394 / 648, tests, docs, evidence).
- Doubts, not blocking:
  - UTP016: tables 4-1 and 4-3 (PROG0143, PROG0147) go by the function called last and do have the row READ for reference: REWT 01605, WRIT allowed. The evidence note says the tables do not have it. Settle it, or say why the row does not apply.
  - UTP015: a control block read for update and rewritten 9 times in one transaction is refused with the default limit 8 (1 block or 9). dam-update-block gets around it; say so in the message.
  - FNXR of a tree gives 01729 by table 2-3, but the list of request codes on the same page (PCBL0134) has "hash, tree" for FNXR. Record the conflict in the evidence.
- Right as far as read: layouts, other status codes, locks by branch, transaction and process, waits refused (so no deadlock), reads of own changes, UTP018, 395 points and 649 rows, en/zh/ja, SHA256 of 3000-3-D53-C0, Java refusal. No compile error found by reading.
- 2026-12-26 12:03 pm: review: 3 MUST-FIX; back to the author.
- 2026-12-26 12:12 pm: fixes written; second review started.
- 2026-12-26 12:13 reviewer, second review (4-review.patch): **PASS** (read only, nothing compiled; no compile error found by reading).
  - EXEC SQL: WRIT and REWT 'U' go through dam_store, all TAM changes through the one check before the store; both before data or locks change. Reading, cancel and files which are not recoverable stay accepted, with a test.
  - Commit: prepared and opened before the first change, taken back in reverse order, a failed undo is told by path. A file left by a kill has the process id in its name and is never read. UTP014 and UTP016 are retired; 393 points, 647 rows, line numbers of the inventory right.
  - Notes, not blocking: two runs of cobaltite at once on the same files are not kept apart (TAM is held in memory, the later commit wins or writes at a wrong place); the docs do not say so. The read-only test prints Skipped and passes as root: grep for it. The undo of a renamed table which then fails deletes the copy of the old table with the temporary file.
- 2026-12-26 12:13 pm: second review PASS; needs EC2 (batch 281). In that session the author also adds one sentence to docs/using/input (en/zh/ja): two separate runs on the same DAM or TAM files are not kept apart, and a commit can overwrite the other (T0670). Grep the test output for Skipped (read-only .tam).
- 2026-12-26 14:32 pm: EC2 approved; tests of batch 281 start.
- 2026-12-26 14:47 pm: committed 0496d56f1, green on EC2; to batch 281.
- 2026-12-26 17:20 pm: merged with batch 281, main 100506891.
