---
id: T0132
title: Koopa grammar test sample All.NC215A.sample out of the repo, read from the NIST suite at test time
owner: grammar-engineer
priority: 1
size: S
estimate_h: 0.4
actual_min: 20
progress: 100
state: merged
worktree: ../koopa-rs-t0132-nc215a-sample
branch: t0132-nc215a-sample
depends: []
claims: [testdata/koopa/test/cobol/koopa/cobol/sources/test/All.NC215A.sample, the Koopa sample test harness that reads it]
evidence: [docs/evidence.md#nist-suite-and-copybooks-licence (branch t0111-nist-licence)]
commits: [e3ab4c3b9, 00074ef86, 1166ec122]
updated: 2026-12-22 02:08
---

## Brief

User decision 2026-12-22: move testdata/koopa/test/cobol/koopa/cobol/sources/test/All.NC215A.sample out of the repo and read it at test time. The sample is an excerpt of NIST NC215A, and its licence is unknown (T0111). Do it the way T0112 did for the two cobaltite-cobol programs (tasks/T0112-nist-data-fetched-at-test-time.md; branch t0112-nist-fetch c333069d4): find the suite as nist.rs does (KOOPA_JAVA, or a koopa folder next to a parent directory); rebuild the excerpt from NC215A.CBL at test time (same lines and line ends) and keep the comparison exactly as strong as before; print Skipped and pass when the suite is absent. Extend the licence test of T0112 (crates/cobaltite-cobol/tests/licence.rs or a sibling) to cover testdata/koopa too, if it fits. Keep the Koopa attribution. EC2 approved for the round. Estimate: raw 1.5 h × 0.26.

## Time
- 2026-12-22 01:42 → 01:57 grammar-engineer (15 min)
- 2026-12-22 01:58 → 02:01 grammar-engineer (3 min)
- 2026-12-22 02:02 → 02:04 grammar-engineer (2 min)
- 2026-12-22 01:57 → 01:59 reviewer (2 min, read-only review)
- 2026-12-22 02:05 → 02:10 reviewer (5 min, read-only re-review)

## Log


- 2026-12-22 01:42 pm: created and dispatched (user decision)
- 2026-12-22 01:43 grammar-engineer: started; worktree ../koopa-rs-t0132-nc215a-sample from main 32e6d1643
- 2026-12-22 01:50 grammar-engineer (time corrected from a guessed 01:55): finding: no Rust test reads testdata/koopa/.../sources/test/*.sample (grep of crates, apps, tools; git log -S; grammars stages.rs reads only .stage dirs, parser preprocessing.rs only .ppsample). The sources samples are run only by upstream Java CobolSourcesValidationTest, which is not in this repo (../koopa has the identical file, cmp). So there is no comparison to rebuild; plan: git rm the file, testdata/koopa/README.md row, licence test crates/cobaltite-grammars/tests/licence.rs over testdata/koopa. Also found: ContinuationOfLines.sample holds 2 lines of NC205A (004500/004600, ident NC2054.2): pinned as known, left for a decision. Progress 30 (finding; 3 steps left)

- 2026-12-22 01:56 grammar-engineer: EC2 cargo test --locked --no-fail-fast -p cobaltite-grammars 23/23 (5 binaries; licence 2/2, stages 10/10, directives 10/10); cargo check --locked --workspace --tests 0 warnings. Commit e3ab4c3b9. Progress 100 (4/4 steps: finding, removal, README, licence test)

- 2026-12-22 01:57 pm: e3ab4c3b9; sent to review. NC205A fragment in ContinuationOfLines.sample → asked the user

- 2026-12-22 01:58 reviewer: e3ab4c3b9 PASS, no confirmed bug. Checked: no Rust/tools test reads sources/test/*.sample (grammars and kg stages.rs take only .stage, parser preprocessing.rs only .ppsample, semantics model.rs only grammar/test; golden/format/backend/nist read the ../koopa testsuite, not testdata); anchor nist-suite-and-copybooks-licence exists on t0112-nist-fetch (en/zh/ja), not on main, so merge with T0111/T0112 in one batch; Koopa attribution kept (LICENSE.md, README heading); the 2 KNOWN lines equal ../koopa testsuite NC205A.CBL lines 46-47 and are read by no test (ContinuationOfLines.sample is a sources sample), so dropping them loses nothing. Doubts: (1) licence.rs doc and README claim "no text of the suite beyond the lines listed", but the test only catches lines with NOT FOR DISTRIBUTION, CCVS or an ident area: Conditions.stage:163-221 holds condition fragments from NC211A ("NAUGHT EQUAL TO ONE", "THREE-SEVENTHS", "SIGN-1 ZERO"; NC211A.CBL lines 1404, 1462, 1765) and NC238A ("2288LLLLKKKKJJJJIIII", line 400), run by stages.rs; narrow the claim or list them for the user's decision. (2) t0112 todo.md history-cleanup list names All.NC215A.sample but not the NC205A lines; add them if they are dropped. Warnings not rechecked (no cargo here); author reports 0 on EC2.

- 2026-12-22 01:59 pm: review passed; claim narrowing + list of known NIST fragments sent back; user asked about NC205A (ContinuationOfLines.sample) and NC211A/NC238A (Conditions.stage) fragments. Merge with T0111/T0112

- 2026-12-22 02:01 grammar-engineer: review fix: licence.rs doc comments and README narrowed to what the test checks (marks: NOT FOR DISTRIBUTION, CCVS, ident area); README table of known NIST fragments pending decision: NC205A 004500/004600 (ContinuationOfLines.sample), NC211A 1404/1462/1765 and NC238A 400 (Conditions.stage 163-221). Commit 00074ef86. Comments and docs only: no EC2 run.

- 2026-12-22 02:01 pm: user decision — replace the NIST fragments (NC205A in ContinuationOfLines.sample, NC211A/NC238A in Conditions.stage) with own text keeping coverage; sent to the author

- 2026-12-22 02:04 grammar-engineer: replacement done. ContinuationOfLines.sample: NC205A 004500/004600 -> own 001500/001600 (PIC S9( + 4)V9(2)., ident SPLITPIC; same tokens, columns, expected rows). Conditions.stage: the 8 NC211A/NC238A conditions -> 8 own conditions, same shapes (nested/negated parens, condition-names, class + sign in combined conditions, parenthesized operand after NOT over lines, digit-initial subscripted name vs literal), headings without program names. licence.rs: KNOWN dropped; also flags suite program names (NC211A) and comments naming a program (# Errors in NC211); self-test with made-up lines; IF401 and COPY KP004 not flagged. README: rows for both replacements. EC2 -p cobaltite-grammars -p cobaltite-kg 29/29 (licence 3/3, grammars stages 10/10, kg stages 2/2); workspace check 0 warnings. Readers of Conditions.stage: only grammars stages.rs (kg stages reads ../koopa; golden/NIST read the suite), so no golden full. Commit 1166ec122. Progress 100.


- 2026-12-22 02:09 reviewer: 00074ef86 + 1166ec122 PASS, no confirmed bug. ContinuationOfLines.sample: 001500/001600 differ from 004500/004600 only in digits and the 8-char ident (SPLITPIC for NC2054.2); both 80 columns, LF kept, marker rows unchanged, so tokens and columns match (file read by no Rust test anyway). Conditions.stage: the 8 conditions map 1:1 with the same operators, parentheses, NOT positions, EQUAL TO forms, class (ALPHABETIC) and sign (ZERO, NUMERIC) conditions, single-letter condition-name (F -> G), multi-line NOT ( X ) EQUAL TO, digit-initial subscripted name vs a 20-char literal; none weaker. grep NC[0-9]/NAUGHT/SEVENTHS/2288 under testdata/koopa/test: empty. licence.rs: sound as a mark check, the doc states what it cannot find; the self-test hits each new branch (ident, CCVS, comment 5/6-char name, .CBL, 6-char name in test text) and the non-hits. README keeps the Koopa heading and upstream sync note. Doubts (minor): (1) the self-test has no NOT FOR DISTRIBUTION line, so that branch is unproven; (2) an ident glued to column-72 text or a lowercase name is missed (documented limit); (3) the originals' CLASS-1, SIGN-1, ON-WRK-SWITCH-1 began with reserved words, the new BALANCE-1 does not (CODE-1, IS-OPEN-FLAG do); hyphenated words are single tokens, so no coverage loss expected, and SIGN-1 needed no replacing. Not rerun (no cargo here); author reports EC2 29/29, 0 warnings. Merge with T0111/T0112.

- 2026-12-22 02:08 pm: re-review passed (02:09); ready-to-merge, offered to batch 190

## Result

Commit e3ab4c3b9 (branch t0132-nc215a-sample).
- Finding: no Rust test read testdata/koopa/.../sources/test/All.NC215A.sample (nor any sources/test/*.sample); upstream runs them only in its Java CobolSourcesValidationTest, not in this repo. So the comparison was none: nothing to rebuild at test time, no Skipped path needed; the file is just removed (git rm). Koopa attribution unchanged (README "Test data of upstream Koopa", LICENSE).
- testdata/koopa/README.md: which test runs which files; row for the removal; section on CCVS85 text.
- crates/cobaltite-grammars/tests/licence.rs (cites docs/evidence.md#nist-suite-and-copybooks-licence, from T0111): testdata/koopa/test holds no "NOT FOR DISTRIBUTION", "CCVS" or CCVS identification area (NC2154.2 style) beyond a KNOWN list; the excerpt is not kept.
- Tests: EC2 -p cobaltite-grammars 23/23; workspace check 0 warnings. Not run: golden full / semantics / interp / NIST (no grammar, parser or core change; the removed file was read by no test). "Suite absent" run not applicable (the test reads no suite).
- Superseded by 00074ef86 (claim narrowed) and 1166ec122 (user decision: fragments replaced): ContinuationOfLines.sample NC205A lines and Conditions.stage NC211A/NC238A conditions replaced by own text of the same shapes; licence.rs has no KNOWN list, also flags suite program names and comments naming a program; README rows for both. Tests: EC2 -p cobaltite-grammars -p cobaltite-kg 29/29, workspace check 0 warnings. Golden full not run: no golden/parser binary reads these files.
- Open: merge with T0111/T0112 in one batch (anchor). The removed text stays in git history (see Notes).

## Notes for others

- For the t0112 todo.md history-cleanup item (PM): besides All.NC215A.sample, the history also holds NC205A lines 004500/004600 (ContinuationOfLines.sample) and NC211A/NC238A conditions (Conditions.stage, before 1166ec122).

- 2026-12-22 02:45 pm: merged in batch 190 (main ef4ee06f5).
