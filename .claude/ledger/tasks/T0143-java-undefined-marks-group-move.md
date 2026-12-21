---
id: T0143
title: "Java: undefined marks through WRITE/REWRITE FROM; group MOVE to a numeric item copies bytes"
owner: java-engineer
priority: 2
size: M
estimate_h: 0.5
actual_min: 44
progress: 100
started: 2026-12-22 02:49
finished: 2026-12-22 03:51
state: ready-to-merge
worktree: ../koopa-rs-t0143-java-marks-group-move
branch: t0143-java-marks-group-move
depends: [T0134]
claims: [crates/cobaltite-java MOVE/WRITE FROM translation and runtime marks]
evidence: [Enterprise COBOL 6.4 LR p.405 (group move), pp.174, 198, 403; FROM phrase pp.304, 432, 473; INITIALIZE p.352; T0134 d8342fb7e, ed8c6c403, 6b133bd3c]
commits: [5307d8b03, a5ec4e0c0, 78afbc3a6, 83ca1fe74]
updated: 2026-12-22 03:55
---
## Brief

From T0134 (tasks/T0134-undefined-marks-follow-move.md, Open 1-2): (1) Java carries undefined-byte marks only in MOVE; WRITE/REWRITE FROM and similar still check the sender as a read, so Java can refuse where run does not. (2) Pre-existing: Java converts a group moved to a numeric item ("'ABC   ' is not a number") where run copies bytes (6.4 LR p.405); that case was left out of the cross-check. Fix both, add the case to the Java cross-check, byte for byte equal to run. Branch from d8342fb7e.

## Time
- 2026-12-22 02:49 → 03:08 java-engineer (19 min)
- 2026-12-22 03:13 → 03:17 java-engineer (4 min)
- 2026-12-22 03:29 → 03:32 java-engineer (4 min)
- 2026-12-22 03:47 → 03:51 java-engineer (4 min)
- 2026-12-22 03:42 → 03:55 reviewer (13 min)

## Log
- 2026-12-22 02:49 java-engineer: started; worktree ../koopa-rs-t0143-java-marks-group-move at d8342fb7e
- 2026-12-22 02:58 java-engineer: causes found. (1) undefined_before/after take/carry only for moveStatement; IR statements with followed carrying Moves: WRITE/REWRITE FROM, INITIALIZE REPLACING (RELEASE is not followed: forgets; READ/RETURN INTO send only what was read, cut by length_read, so no marks). WRITE needs the carry between the move and checking(); records of non-tracked files with FROM were passing records (never stored). (2) texts.rs moved(): group->unsigned zoned integer of same size took the is_plain path (Cobol.number) and ignored areas.tested. Pages checked in reference/ibm 6.4 LR: FROM phrase p.304 (common), REWRITE p.432, WRITE p.473, INITIALIZE p.352.
- 2026-12-22 03:00 java-engineer: coordinator note: T0134 is narrowing `forgetting` (and Java DACCEPT/DSTRING); I left those lines/cases untouched, merge pending its new sha.
- 2026-12-22 03:03 java-engineer: EC2 java files_and_calls undefined_rest_of_area: first run javac error in UINIT (INITIALIZE TB REPLACING ... BY W with TE OCCURS 2 in an area: `tb.setTe(w())` without index), pre-existing INITIALIZE REPLACING translation gap, not marks code; case changed to a JUSTIFIED item; rerun 1/1 ok.
- 2026-12-22 03:06 java-engineer: cargo check --workspace --tests: no warnings; cargo test -p cobaltite-java: 18 binaries all ok (files_and_calls 16/16); NIST Java 16 programs (T0134 list) IBM/GC/ISO1985 16/16 same, 0 refused; rules manual_pages 2/2.
- 2026-12-22 03:08 java-engineer: commit 5307d8b03 (code, tests, compatibility en/zh/ja). progress 95 (all brief steps; merge of T0134's new sha pending)

- 2026-12-22 03:17 java-engineer: merged T0134 6f03c7047 (merge a5ec4e0c0): conflicts in java undefined.rs (kept carries_in with T0134 Cow places) and compatibility.md en/zh/ja (kept FROM/INITIALIZE bullets + narrowed forgetting). EC2: check workspace no warnings; java files_and_calls 16/16 (undefined_rest_of_area incl. UACCEPT/USTRING and mine); NIST Java 16 programs IBM/GC/ISO1985 16/16 same. T0134 6f03c7047 contains two stray empty files (crates/cobaltite-interp/tests/options.rs.n, crates/cobaltite-java/src/undefined.rs.new). Coordinator: hold; T0134 6f03c7047 failed re-review, next tip to merge on top. state blocked (waiting for T0134 sha).

- 2026-12-22 03:32 java-engineer: merged T0134 ed8c6c403 (merge 78afbc3a6): conflicts only in compatibility.md en/zh/ja (kept my FROM/INITIALIZE bullets + T0134 rules). Java carrying (MOVE, INITIALIZE, WRITE/REWRITE FROM via Translator::carry) goes through undefined::carries(ir, ..), so no marks into LINKAGE/EXTERNAL/GLOBAL and none in programs with unfollowed statements; new case UWEXT (WRITE FROM to EXTERNAL record uses the sender). EC2: check no warnings; java files_and_calls 16/16; NIST Java 16 programs x IBM/GC/ISO1985 same, 0 refused. state review; progress 100.

- 2026-12-22 03:51 java-engineer: merged T0134 6b133bd3c (merge 83ca1fe74), no conflicts; Java carrying goes through undefined::carries so it follows "only the first program carries". EC2: check no warnings; java files_and_calls 16/16; NIST Java 16 programs x IBM/GC/ISO1985 same, 0 refused. EC2 target/tmp and target/release removed; ec2.md line removed. INITIALIZE REPLACING OCCURS gap is T0152 (PM).

## Result
Commit 5307d8b03 on branch t0143-java-marks-group-move (base d8342fb7e).
- undefined.rs: take/carry for MOVE, INITIALIZE and WRITE/REWRITE statements (`carries_in`); new `Translator::carry` used by write() right after the FROM move, before `checking`; other statements still check the sender as used (stricter, refusal).
- files.rs: records which can get marks (watched targets of FROM moves) are not passing records; write() carries after the move.
- texts.rs: a group moved to a number in `areas.tested` puts the bytes (put_bytes), not Cobol.number.
- Tests (files_and_calls undefined_rest_of_area, cross-check with run): UNUMBER, DNUMBERG (p.405), UFROM, DFROM (pp.304, 432), UINIT (p.352), UWFROM, DWFROM (p.473, second fixed-length file).
- Tests run: check workspace clean; -p cobaltite-java all ok; NIST Java 16 programs x3 dialects same; manual_pages ok. Interp not changed, not rerun.
- Docs: compatibility.md en/zh/ja (rest-of-area bullet on Java).
- Open: (a) merge T0134's new sha when it comes (coordinator); possible conflict in undefined.rs undefined_before (forget branch untouched by me). (b) Pre-existing Java gap: INITIALIZE REPLACING of a table element in an area emits `setTe(value)` without the index (javac error, not a refusal); found with INITIALIZE TB REPLACING ALPHANUMERIC BY W, TE OCCURS 2. Worth a task.

## Notes for others
- PM: T0134 6f03c7047 adds empty stray files options.rs.n and java src/undefined.rs.new; remove in T0134.
- PM: pre-existing Java gap, INITIALIZE REPLACING of OCCURS items in an area translates to a setter without index (javac error) — see Result Open (b); not in this task's claims.

- 2026-12-22 05:10 pm: 5307d8b03 at 95%; waits for T0134 new sha to merge, then review. Gap (b) went to T0152.

- 2026-12-22 05:45 pm: blocked on T0134 next tip (merged 6f03c7047 as a5ec4e0c0; tests green). Resume: merge T0134 new tip, rerun, then review.
- 2026-12-22 PM: held in review until T0134 is re-reviewed; then merge its final tip and review together.
- 2026-12-22 PM: stray files note is stale: neither 6b133bd3c nor 83ca1fe74 contains options.rs.n or undefined.rs.new (git ls-tree).
- 2026-12-22 03:55 reviewer: VERDICT approve (83ca1fe74). Read-only, no cargo. Checked: carry order in WRITE/REWRITE FROM (take in undefined_before, Cobol.carry right after the FROM move, before checking()), INITIALIZE (only Moves with BY identifier; FASTINIT/pointer cases refuse or do not carry, as in run), group->number (all group-move number targets are in areas.tested, so put_bytes covers every size/sign; text pad/cut = alphanumeric move), carries() gate for LINKAGE/EXTERNAL/GLOBAL and not_first, RELEASE never carries (Release unfollowed -> carries_marks false). Merges: diff 6b133bd3c..83ca1fe74 is only the task's 7 files (5307d8b03 + UWEXT); compatibility en/zh/ja consistent. Minor: no D case for INITIALIZE (only UINIT); T0134 docs line "such programs: MOVE carries no marks" could say WRITE FROM/INITIALIZE too.
- 2026-12-22 PM: review approved (03:55). Merge only together with T0134 final tip (Java leak fix pending); if T0134 changes java/src, re-merge and rerun java files_and_calls. Optional next round: INITIALIZE success case (files_and_calls.rs:575); compatibility.md T0134 paragraph to mention WRITE/REWRITE FROM and INITIALIZE.
