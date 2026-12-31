---
id: T1316
title: Java refuses a program which includes the same member twice; wrong or empty copy of INCLUDE text in run --json
short: Java：同一成员 INCLUDE 两次被误拒；run 的位置缺 copy
state: merge-queue
updated: 2027-01-01 01:06
priority: high
size: S
estimate_h: 3
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1316
branch: t1316
depends: []
claims: []
progress: 100
batch: 309
---

## Brief

studies/T1306.md section 9 (A8): with a member with a statement taken in twice by EXEC SQL INCLUDE, cobaltite java refuses a valid program ('two statements at the same place of the source'), run prints both; run --json gives an empty or wrong copy for text of an INCLUDE, against docs/using/json.md; compiled not tried. One shared function for the chain of copies, with slice 1 of T1306 (graph).

## Log

- 2026-12-31 19:01 internal-designer: study is that of T1306 (section 9, A8). Design 5eaca8d4a3: design/copied-text.md, CPT-001 to 035, with the `copy` of the graph. 150 programs x settings before and after: only the nine kinds of program which Java refused change. Compiled programs were right already and print no chain.
- 2026-12-31 19:25 internal-designer: return of 19:08 answered, e638ea4a70. The rule of coverage records asks all four lists and the conditions; a second copy of it in cobaltite-native was found by running (a compiled program onto an old file), so one function for both. Search of what is read back: table in the design. Flow trace run.
- Found: Java took the WRONG BRANCH without a word where one WHEN comes in twice by INCLUDE in two EVALUATE (K7, K10): cured by this slice (CPT-041, 042). By REPLACE it stays wrong (K11, CPT-043): belongs to the task of CPT-020, as a wrong result, not a refusal.

- 2026-12-31 19:54 runtime-engineer: main merged (b1afb920f3); code, tests and pages 65b9ef11c2; precheck whole on it: ok. Controls in one build (controls.log), three of the comparison by the unit test (controls-unit.log).
- 2026-12-31 20:05 386f6e2e92: coverage.md (merge), java.md, design/coverage.md told only COPY.
- 2026-12-31 20:30 suites of tests-for.py on 386f6e2e92: 3457 passed, 1 red: three_ways, which found the refusal of CPT-020 and the wrong branch of CPT-044 without a line. Lines added in d3dbe89d18, green.
- CPT-029 as designed (REPLACING in both COPY) is refused by Micro Focus (HRLHLHCOMP02): the row and its test are for GnuCOBOL. CPT-043 is run and compiled, CPT-044 the same in Java, `defect` (T1324).

- 2026-12-31 21:55 runtime-engineer: return P18: 8efe30f6bd. Tokens which are joined or cut are made in one place, Token::from_pieces, and each range keeps by which statement it was copied in. CPT-045 to 049, core test. main with 307 merged: 3b51166e50 (conflicts only in other-results.md: both sides kept).
- 2026-12-31 23:55 COPY alone compared (copy-alone.log): graphs of nine folders in two formats and three dialects and of the programs of the review byte for byte the same on 4ffd045c7a and on the branch; coverage the same and joined into one record; each token of 3355 programs with COPY the same as by the old rule, but for one copybook deleted before its analysis. Design e7bfa91b9c.

- 2027-01-01 00:51 runtime-engineer: on e7bfa91b9c precheck against main 4ffd045c7a ok, suites 1595 passed, three_ways for the programs of the row tests, golden full 0 differ. Submitted, design and code.

- 2027-01-01 01:04 runtime-engineer: P19 as a known limit, procobol-copybooks.md corrected (59a67c99be). batch308 merged, unit tests on it green (unit.log). gate.py does not take the code from runtime-engineer, as the design words of round 3 were submitted under that name: the PM decides.

## Time

- 2026-12-31 18:13 → 2026-12-31 19:01 internal-designer
- 2026-12-31 19:08 → 2026-12-31 19:25 internal-designer (with T1306)
- 2026-12-31 19:31 → 2026-12-31 20:40 runtime-engineer (code)
- 2026-12-31 20:47 → 2027-01-01 00:51 runtime-engineer (return P18; mostly waiting for the pool)

## Result
Design: e638ea4a70. Code: 65b9ef11c2, 386f6e2e92, d3dbe89d18, 8efe30f6bd, 3b51166e50, e7bfa91b9c on t1316 (main 4ffd045c7a with 307 merged; the branch also has the first design of T1306, fd36a476ee, which it was cut from).

- `Token::inclusions` (core) is the one answer; `source_place` of the IR, Java `position`, the graph, json, lint and backend ask it. `Copies` of the IR, the cache of Java and `Places::chain` of the graph are gone.
- `cobaltite_runtime::coverage_records` joins the records of coverage for run and compiled programs, and asks for the statements which copied the text in, over the four lists and the conditions.
- Every CPT row (47) has its test but CPT-044 (Java, `WHEN` by REPLACE, T1324), which has its line in three_ways/differences.tsv.
- Golden full, cobaltite-semantics and the NIST sample ran; NIST in full is for the batch.

Affected: docs/using/other-results.md, "A file which EXEC SQL INCLUDE copies in" (en, zh, ja; test `the_guide_on_included_files`).

## Notes for others

- Join: the branch has fd36a476ee, the first round of the design of T1306: bring T1316 as one commit and take design/graph-inclusions.md and its table from 0be8ea259c (the passed one).
- 2027-01-01 00:04 pm: seen: its tests waited for the pool since about 22:10; large machine since 00:03.
- 2027-01-01 00:31 pm: its tests run in the pool.
- 2027-01-01 00:53 pm: code review of e7bfa91b9c: PASS by reading (report of rules-reviewer, recorded at the gate after the submission with P19).
