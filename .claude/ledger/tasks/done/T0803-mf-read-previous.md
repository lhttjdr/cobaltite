---
id: T0803
title: Micro Focus - READ PREVIOUS is valid code, but run, Java and compiled programs refuse it
state: merged
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.2
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0667-record-locks
branch: t0666-record-store
depends: [T0672, T0793]
claims: [cobaltite-ir files.rs READ, keyed.rs, KeyedFile.java]
actual_min: 35
updated: 2026-12-27
commits: [f47e259ea]
---

## Brief

HRLHLHPDFB03 draws READ ... PREVIOUS; `cobaltite-ir/src/files.rs` takes it only for GnuCOBOL. Carry it out for Micro Focus, indexed and relative files: position after OPEN, START and READ, change of direction, AT END at the first record, status, duplicates of alternate keys, locks (T0672) and IGNORE LOCK, RELATIVE KEY, releases which have it. What no page settles is a point (next free UFI038). run, Java and compiled equal. UFI037 names PREVIOUS already: then rightly.

## Time

- 2026-12-27 10:03 → 10:21 runtime-engineer (EC2)
- 2026-12-27 08:22 → 08:29 runtime-engineer (together with T0673)

- 2026-12-27 08:05 → 08:17 runtime-engineer

## Log

- 2026-12-27 08:03 pm: created from the review of T0672.

- 2026-12-27 08:17 runtime-engineer: blocked, needs EC2. Patch C:/Users/lhttjdr/.cobaltite/patches/T0803.patch on 999b60675 + T0793.patch + T0673.patch (23 files). Nothing compiled.
- 2026-12-27 08:29 runtime-engineer: review answered. UFI038 registered: refused by default, `unguaranteed` reads the first record; asked at the READ NEXT only if the file has a record. After a 46 the position is lost, so every READ in sequence after it has 46 (run, compiled: keyed.rs; Java: KeyedFile.java). The mirrored case, NEXT 10, NEXT 46, PREVIOUS, was right already and has a test. The two tests are corrected. Web search done and recorded. Guide: a part "Reading a file backwards", whose example a test runs. Patch rebuilt (T0803.patch, 34 files), trees equal. Nothing compiled.
- 2026-12-27 08:32 runtime-engineer: directions worded without ambiguity in the zh and ja guide, link in the zh execution.md; T0803.patch rebuilt. Blocked, needs EC2.
- 2026-12-27 10:21 runtime-engineer: committed as f47e259ea. EC2: one compile error corrected (`refused` missing in tests/gnucobol.rs). Workspace check 0 warnings; interp all binaries, runtime, ir, rules green (but `dialect_questions`, as on the base); java mf_record_locks, keyed_and_sorted, unspecified, micro_focus; cli two_runs, compile green. The rest of cobaltite-java was not run again after T0673.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

- READ PREVIOUS is executed for relative and indexed files of Micro Focus, sequential and dynamic access, every version, in run, Java and compiled programs. The page has the number HRLHLHPDFB03 in Enterprise Developer 2.1 to 4.0 in Japanese, HRLHLHPDFB02 in 2.1 English and 6.0 to 11.0.
- Rules: after OPEN AT END; after START the record found; after READ the one before; 9/068 stays at the record; after AT END at the start only READ NEXT (UFI038); a second PREVIOUS has 46, and all after it; after the end 46. Sequential files and ACCESS RANDOM: error at compile time.
- UFI038: which record READ NEXT reads after READ PREVIOUS found none before the first one. Status 02 looks at the next record for PREVIOUS too (HRLHLPDF613U904). Both in docs/evidence/README.md#mf-read-previous.
- GnuCOBOL unchanged (indexed only).
- To run: `cargo check --locked --workspace --tests`; `cargo test --locked --no-fail-fast -p cobaltite-runtime backwards`; `-p cobaltite-interp --test mf_record_locks --test gnucobol`; `-p cobaltite-java --test mf_record_locks --test keyed_and_sorted`; `-p cobaltite-cli --test compile locks_for`; `-p cobaltite-rules` (manual_pages, unspecified_files, unspecified_sql; the hashes of options_dump should not change); `-p cobaltite-java --test unspecified` (the rows of UFI038 in Unspecified.java were written without the generator: if they differ, run it with COBALTITE_WRITE_UNSPECIFIED=1).

## Notes for others

### Review

- 2026-12-27 08:21 reviewer, by reading only: **RETURNED**. No compile error found by reading; nothing was compiled.
- Reading 1 (READ NEXT after AT END at the start) is **not settled**: it must be a registered point, UFI038, refused by default, `unguaranteed`: the first record. The page demands READ NEXT and names no record. Its other rules pull apart: after an unsuccessful READ "no next record has been established"; after a READ the indicator goes to the next record, which after a READ of record 1 would be record 2. Ask it at the READ NEXT, in run, Java and compiled, with tests at the default and at `unguaranteed`; correct execution.md, the evidence record and the inventory (three languages).
- Reading 2 (status 02 looks at the next record for PREVIOUS too) is **settled** by HRLHLPDF613U904: "For a READ statement ... in the next record within the current key of reference", without an exception. No point needed.
- Bug, keyed.rs:1219 and KeyedFile.java:1218: a second READ PREVIOUS at the start has 46, but the state stays, so a READ NEXT after it reads the first record. HRLHLPDF613U908 gives 46 where "the preceding READ statement was unsuccessful but did not cause an at end condition". For Micro Focus the 46 has to lose the position (LOST). The wrong result is pinned in cases.rs, `read_previous_at_both_ends` ("[-] [-] [+] [-] [+]"), and in keyed.rs, `backwards_for_micro_focus` ("< < > < >").
- In order: after OPEN, START, READ and 9/068, direction change, duplicates, RELATIVE KEY, the compile-time errors, GnuCOBOL unchanged, Rust and Java equal.

- 2026-12-27 08:31 reviewer, second look, by reading only: **PASS**, with one wording to correct before the commit. Nothing was compiled or run.
- UFI038: refused by default, `unguaranteed` reads the first record; both levels in run and Java (cases.rs) and compiled ("ufi038" in compile.rs). Asked only when a record is there is right: in an empty file READ NEXT has AT END whichever record is meant.
- PREVIOUS 10, PREVIOUS 46, NEXT 46 and the mirrored case are right in keyed.rs and KeyedFile.java, and pinned. The refusal comes before the state, the record area and the status change.
- To correct: docs/zh/using/input/README.md, "向后读取" and "向前读" can be read as the opposite direction. Write "从后往前读取文件（逆序）" and "从前往后读", and change the link to the heading in zh execution.md. English and Japanese are clear.
