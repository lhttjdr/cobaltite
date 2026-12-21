---
id: T0112
title: "Tests: fetch the two NIST programs of cobaltite-cobol at test time instead of shipping them"
owner: grammar-engineer
state: merged
priority: high
size: M
estimate_h: 1.5
actual_min: 25
progress: 100
started: 2026-12-22 01:27
finished: 2026-12-22 01:39
worktree: ../koopa-rs-t0112-nist-fetch
branch: t0112-nist-fetch
depends: []
claims: [crates/cobaltite-cobol/tests (NIST programs fetched at test time), crates/cobaltite-copybooks/Cargo.toml license, new licence tests]
  - crates/cobaltite-cobol/tests/**
  - crates/cobaltite-cobol/tests/data/** (removal of the two NIST programs)
  - docs/{,zh/,ja/}* where the test data is described
evidence: []
commits: [c333069d4, ac9af0966, d419b7331, 5552720af, 479202cd6, b3e769e3f]
updated: 2026-12-22 02:05
---

## Brief

User decision 2026-12-22 (relayed): do not ship the two NIST programs ("NOT FOR DISTRIBUTION") in crates/cobaltite-cobol/tests/data. Their tests fetch them at test time from outside, as the other NIST programs are (see how apps/cobaltite-cli/tests/nist.rs gets them), and skip with a printed 'Skipped' when unavailable. Remove the files from the repo (git rm). Keep the Koopa attribution. Whether they come back depends on T0111. EC2 needed (approved for the round). Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

Added 2026-12-22 01:23 from T0111 (tasks/T0111-nist-copybooks-licence-research.md, Result; docs/evidence.md#nist-suite-and-copybooks-licence): CCVS85 is not a US Government work and has no licence; the programs say NOT FOR DISTRIBUTION. Pin it with tests citing that anchor: tests/data holds no CCVS85 program (no file containing "NOT FOR DISTRIBUTION"); every builtin copybook header names its source; the set allowed for publishing is exactly the 6 own-text copybooks plus mq/CMQV.cpy with LICENSE-APACHE present. Also set crates/cobaltite-copybooks/Cargo.toml license to "BSD-3-Clause AND Apache-2.0" (CMQV.cpy).

## Time
- 2026-12-22 01:27 → 01:39 grammar-engineer (12 min)
- 2026-12-22 01:40 → 01:45 reviewer (5 min, review)
- 2026-12-22 01:45 → 01:48 grammar-engineer (4 min, review fixes)
- 2026-12-22 01:54 → 01:56 grammar-engineer (2 min, todo item)

## Log

- 2026-12-22 00:48 pm: created

- 2026-12-22 01:25 pm: dispatched; EC2 approved by the user for this round; worktree from main

- 2026-12-22 01:27 grammar-engineer: started
- 2026-12-22 01:35 grammar-engineer: plan (time corrected from a guessed 01:40): git rm NC215A.CBL, SQ101M.CBL and their golden outputs nc215a_all.txt, sq101m_all.txt (token dumps hold the full program text, also "NOT FOR DISTRIBUTION"); new test reads them from the suite folder (KOOPA_JAVA or ../koopa, testsuite/cobol85, files identical to the shipped ones) and compares FNV-1a 64 of the pipeline output with that of the Java golden (0x16bede4fa3256399 / 0x3357034a4a6f72e7); drop their 2 lines from tools/golden-cobol/cases.txt (read by golden.rs). Licence tests: cobaltite-cobol tests/licence.rs, cobaltite-copybooks tests/licence.rs (table of 43 files with source phrase and class). Progress by brief steps (5).

- 2026-12-22 01:39 grammar-engineer: golden hashes first taken from the CRLF checkout (wrong by one byte per line); retaken from the LF blobs (0x9308a364a3913b73 / 399974, 0x5c5aace00e078e19 / 1368010), equal to the Rust output on EC2. EC2: cargo test -p cobaltite-cobol -p cobaltite-copybooks 26/26 ok (9 binaries); KOOPA_JAVA=/nonexistent prints "Skipped:" and passes; cargo check --workspace --tests 0 warnings. Commit c333069d4. Progress 100 (5/5 brief steps).

- 2026-12-22 01:40 pm: c333069d4; sent to review. Must merge with T0111 (anchor). testdata/koopa All.NC215A.sample (excerpt of NC215A) → user decision

- 2026-12-22 01:45 reviewer: VERDICT approve, no confirmed bug. Checked: removed blobs were CR LF (tests/data has * -text), suite files identical modulo CR (485/1883 CR); golden blobs have no CR, so old test (expected CRLF->LF) == new; FNV-1a of the blobs recomputed = 0x9308a364a3913b73/399974, 0x5c5aace00e078e19/1368010 (exact-equality strength kept, only the first-difference diagnostic lost). Merge box has the suite: setup.sh clones krisds/koopa to ~/koopa, ec2.sh sets KOOPA_JAVA, box.sh run finds /home/ubuntu/koopa via ancestors; a missing suite would also panic nist.rs (expect), so the skip cannot hide a regression in a batch. #[test] placement ok; Cargo.lock untouched (license field not in lock). Nothing else reads the removed files (generate.sh only via cases.txt). Anchor present in t0111-nist-licence 5bbe1b985 docs/evidence.md:1294 -> merge together. Doubts for the batch: (1) T0111 evidence.md:1299 and :1333 (en/zh/ja) become stale after this merge ("two programs in tests/data", "license field says only BSD-3-Clause"); (2) T0111 evidence says the 6 own-text copybooks are part of the same open legal question, while todo.md and copybooks licence.rs call them publishable and narrow the open item to the 36: align; (3) todo.md sentence "no longer in the repository" is a done note in todo and not fully true while testdata/koopa .../All.NC215A.sample remains; (4) "Skipped:" is println without --nocapture, invisible in full-merge3 logs (harmless given (nist.rs panics), but could print to stderr/eprintln is equally captured; minor).

- 2026-12-22 01:48 grammar-engineer: review fixes. Merged t0111-nist-licence 5bbe1b985 (ac9af0966); evidence.md en/zh/ja: stale lines on tests/data and the licence field updated; copybooks licence.rs pins classes: 1 cleared (CMQV), 6 own-text + 36 vendor pending; todo.md item covers the 36 + 6, removed-programs note dropped; "Skipped:" via eprintln. EC2: -p cobaltite-cobol -p cobaltite-copybooks 26/26 ok, KOOPA_JAVA=/nonexistent passes, workspace check 0 warnings. Commit d419b7331.

- 2026-12-22 01:49 pm: review approved; consistency fixes d419b7331 checked (contains T0111 via merge ac9af0966); ready-to-merge (batch 190)

- 2026-12-22 01:56 grammar-engineer: todo.md "Before publishing": new item, clean git history (NIST programs + golden dumps, All.NC215A.sample, uncleared copybooks; git filter-repo or fresh repo); no trademark item in todo.md to place it next to. Docs only.

- 2026-12-22 01:55 grammar-engineer: todo.md trademark check item (TMview, J-PlatPat) next to the history item; commit 479202cd6 (1 min).

- 2026-12-22 02:05 grammar-engineer: todo.md history item names the NC205A (ContinuationOfLines.sample) and NC211A/NC238A (Conditions.stage) fragments; commit b3e769e3f (1 min).

## Result

Update 01:48: branch now also holds T0111 (merge ac9af0966) and the review fixes d419b7331 (see log).

Commit c333069d4 (branch t0112-nist-fetch).
- git rm crates/cobaltite-cobol/tests/data/{NC215A,SQ101M}.CBL and tests/golden/{nc215a,sq101m}_all.txt (the golden token dumps also held the full program text).
- golden.rs `nist_programs_match_java`: reads the programs from the suite (KOOPA_JAVA or ../koopa, testsuite/cobol85, as nist.rs), forced to CR LF as the Java outputs were made from, compares length + FNV-1a 64 of the output with those of the Java outputs; prints "Skipped:" when the suite is absent. tools/golden-cobol/cases.txt: the two lines removed (outside the listed claims, but read by golden.rs; no other task claims it).
- Licence tests citing docs/evidence.md#nist-suite-and-copybooks-licence: crates/cobaltite-cobol/tests/licence.rs (no "NOT FOR DISTRIBUTION"/"CCVS85" in tests/data, tests/golden); crates/cobaltite-copybooks/tests/licence.rs (43-copybook table: class + source words in the header; publishable = 6 own + CMQV; LICENSE-APACHE present; CARGO_PKG_LICENSE).
- crates/cobaltite-copybooks/Cargo.toml license = "BSD-3-Clause AND Apache-2.0"; Cargo.lock unchanged.
- docs/todo.md "Before publishing": item narrowed to the 36 vendor-derived copybooks (todo.md has no zh/ja).
- Tests: EC2 cargo test --locked --no-fail-fast -p cobaltite-cobol -p cobaltite-copybooks 26/26; workspace check 0 warnings. Not run: golden full / NIST / semantics / interp (no grammar, parser or core change).
- Open: the anchor docs/evidence.md#nist-suite-and-copybooks-licence comes with T0111 (a4f18c6a1), not on main yet: merge both in the same batch. testdata/koopa/.../All.NC215A.sample (Koopa grammar test, excerpt of NC215A without the NOT FOR DISTRIBUTION line) is still in the repo: outside the claims, needs a decision.

## Notes for others

- 2026-12-22 02:45 pm: merged in batch 190 (main ef4ee06f5).
