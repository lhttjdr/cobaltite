---
id: T0764
title: A sequential REWRITE or DELETE of a record that another description of the file deleted after the READ crashes run; Java is wrong too
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 16
progress: 100
updated: 2026-12-27 02:36
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0667-record-locks
branch: t0666-record-store
depends: [T0666]
---

## Brief

Found in T0666 (tasks/T0666-mf-shared-record-store-locks.md), a defect of main. A crash is a wrong result. Status by the manuals per dialect; GnuCOBOL measured with cobc (on Linux; on Windows the second OPEN I-O gives 61). Run, compiled and Java.

## Time

- 2026-12-26 20:32 → 2026-12-26 20:35 runtime-engineer (manuals, cobc)
- 2026-12-26 20:43 → 2026-12-26 20:48 runtime-engineer
- 2026-12-26 20:49 → 2026-12-26 20:55 runtime-engineer (codes, web search)
- 2026-12-26 20:55 → 2026-12-26 20:55 runtime-engineer (UFI030)
- 2026-12-26 21:11 → 2026-12-26 21:11 runtime-engineer (evidence, user guide)
- 2026-12-26 21:20 → 2026-12-26 21:20 runtime-engineer (guide paragraph under its own heading, patch refreshed)

## Log

- 2026-12-26 20:32 pm: created from the report of T0666.
- 2026-12-26 20:48 runtime-engineer: code, tests, docs written; nothing compiled or run. state blocked: needs EC2.
- 2026-12-26 20:55 runtime-engineer: point renamed to UFI028, second point UFI030 for GnuCOBOL, web search finished, patch refreshed; still not compiled or run.
- 2026-12-26 20:55 runtime-engineer: second code is UFI030 (UFI029 is of T0762), patch refreshed.

- 2026-12-27 02:55 pm: reviewed PASS and joined in branch batch283 (44211597d); Spot took the box 4 minutes into the full test. Waits for the full test of the next round (batch 284).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Patch C:/Users/lhttjdr/.cobaltite/patches/T0764.patch, on c94e240f4 + T0667b.patch + T0666.patch. Uncommitted, not compiled or run.

- GnuCOBOL: point UFI030 (scope GC): refused by default, measured gives 00 with a warning and changes nothing. A second code, as the registry allows a cobc value only in scope GC. Measured with cobc 3.2 on EC2 (relative file, REWRITE and DELETE, with and without SHARING).
- Others: no manual tells the status. 43 is for a last READ which failed, 23 for a record named by a key (ISO FCD 2010; SC27-8713-03 pp. 300-302, 332; SC09-2539-09 p. 586; HRLHLHPDFB07, HRLHLHPDF80B). Point UFI028 (scope ISO): refused by default and with measured; unguaranteed gives 23 and changes nothing. In place of a crash the run ends with exit 3 and the text of the point.
- Micro Focus reaches it only with UFI024=unguaranteed (COBOL 3.2, OC4.1, levels up to 10) until T0672; IBM and ISO with two relative files on one path.
- The web: Yahoo! JAPAN, Bing, Google and DuckDuckGo tell nothing; recorded in docs/evidence/README.md#change-of-a-deleted-record.
- Tests: keyed.rs (indexed, one store), unspecified_files.rs, mf_one_path.rs (GnuCOBOL, IBM, ISO 1985, MF:OC4.1, three levels), Java micro_focus.rs, compile/deleted-record-ufi028-ibm, compile/deleted-record-ufi030-gc and compile/deleted-record-refused-ibm.
- Not in the patch: `crates/cobaltite-java/src/Unspecified.java` is generated and has no UFI028 and UFI030 yet; its test is red until step 2.

EC2, for the three patches together:

1. `cargo check --locked --workspace --tests`
2. `COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -p cobaltite-java --test unspecified`, copy `crates/cobaltite-java/src/Unspecified.java` back, then again without the variable
3. `cargo test --locked --no-fail-fast -p cobaltite-runtime`
4. `cargo test --locked --no-fail-fast -p cobaltite-rules`
5. `cargo test --locked --no-fail-fast -p cobaltite-interp`
6. `cargo test --locked --no-fail-fast -p cobaltite-java`
7. `cargo test --locked --no-fail-fast -p cobaltite-cli --test two_runs --test compile --test opentp1 --test unspecified --test json -- --nocapture` (grep `Skipped`; the new cases of compile are deleted-record-ufi028-ibm, deleted-record-ufi030-gc and deleted-record-refused-ibm)

If each patch is committed on its own, step 2 belongs to T0764.
- 2026-12-26 20:49 pm: patch in review; tests in the next EC2 round (batch 283).
- 2026-12-26 20:49 pm: its point is UFI028 (UFI026 T0755, UFI027 T0759).
- 2026-12-26 20:55 pm: UFI029 belongs to T0762; the second point here is UFI030 (next free UFI031). In review. At the merge: count the inventory anew (666 rows by count, docs say 658).

### Review

Patch of 20:55 with UFI028 and UFI030 (2026-12-26, by reading only): **PASS** for the box.

- Refused in `current()` (`crates/cobaltite-runtime/src/keyed.rs:1199`) before anything changes. UFI028: refused at the default and `measured`, 23 at `unguaranteed`. UFI030 (GnuCOBOL): 00 at `measured` only. Run, compiled and Java have the same rule, with tests at the place for the default and other levels.
- Panics: both `expect("the record exists")` in `keyed.rs` are now behind `contains_key`. No other path for a deleted record was found.
- Search: enough to call the COBOL status silent. I also searched the text of RM/COBOL, NonStop, Fujitsu, Hitachi and ACUCOBOL manuals in `reference/` for a record deleted meanwhile: no status found (word search, not a full reading).
- To add to the evidence (not blocking): `object-cobol-4.1/fhutil.htm` has ENOCURR, "no current record", also when "the current record has been deleted". It is an error of the file handler utilities, not a COBOL status, but it leans to 43, not 23. CICS TS 5.2 (SC34-7267) has NOTFND for the same case, which leans to 23. The `why` of UFI028 should not read as if 23 were the only candidate.
- `Unspecified.java` has to be regenerated (step 2 of the EC2 list) or its test is red.
- 2026-12-26 21:04 pm: review PASS; two sources to add to the evidence; waits for the EC2 round.
- Added (user guide rule of the skill `task-work`), not a defect of the code: `docs/using/` does not name UFI028 or UFI030. A program that meets them ended in a crash before, so nothing that worked stops. A sentence with the message and `--unspecified UFI028=unguaranteed` or `UFI030=measured` belongs there, en, zh and ja.
- 2026-12-26 21:11 runtime-engineer: evidence and `searched` of UFI028 name ENOCURR (fhutil, Object COBOL 4.1) and NOTFND (pp. 152, 445, 550 of SC34-7267), 23 is no longer the only candidate; user guide has the message and both options. T0764.patch is new, not compiled or run.

### Review

Changed evidence and guide text, patch of 21:11 (2026-12-26, by reading only): **PASS**.

- ENOCURR and NOTFND are told as neighbours that do not agree, in three languages, and `searched` of UFI028 names both. Pages 152, 445 and 550 of SC34-7267 checked.
- The guide has the message and both options as the code has them. It stands under "Files which another run has open (Micro Focus)", though it is about one run and any dialect: a heading of its own would be better. Not blocking.
- Review: the guide paragraph has its own heading in en, zh and ja (patch of 2026-12-26 21:20). PASS stands.
- 2026-12-27 00:45 pm: box up; compile, test, commit.
- 2026-12-27 02:36 runtime-engineer: committed 043b96487 with T0667 and T0666; tests in the file of T0667.
- 2026-12-27 02:36 pm: committed, tests green; short look at what changed; queued.
