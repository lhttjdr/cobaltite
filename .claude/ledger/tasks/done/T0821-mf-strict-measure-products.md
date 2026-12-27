---
id: T0821
title: Micro Focus strict mode - measure 2.1, 2.2U2, 2.3, 2.3U1, 3.0, 6.0, 8.0 and 10.0 by themselves; PROPERTY with AS under NOPRESERVECASE
state: merged
priority: high
owner: grammar-engineer
size: M
estimate_h: 1.2
actual_min: 44
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0487-mf-gaps
branch: t0487-mf-gaps
depends: [T0490]
claims: [strict marks of Micro Focus, tests/diagrams]
commits: [af5a276e7, d90a81abe]
---

## Brief

These versions share a level with a newer product and may take what it added without a report. Measure each by itself, mark by product version with the page, then set ✔ in the table where the pinned measurement carries it. Second: NOPRESERVECASE refuses PROPERTY even if AS gives the external name; settle by the page.

## Time

- 2026-12-27 11:09 → 11:19 grammar-engineer (interrupted by T0490)
- 2026-12-27 11:36 → 11:50 grammar-engineer (code first)
- 2026-12-27 13:04 → 13:09 grammar-engineer (return of the review)
- 2026-12-27 13:19 → 13:34 grammar-engineer (runs)

## Log

- 2026-12-27 11:03 pm: created from the report of T0490 and dispatched.

- 2026-12-27 11:36 grammar-engineer: interrupted by the return of T0490 at 11:19. The work is in git stash@{0} of the worktree and in C:/Users/lhttjdr/.cobaltite/patches/T0821-wip.patch (base 55e0d872c; Cobol.kg will conflict at varyingThrough, iteratorIdParagraph and locationPhrase: keep 3ba52b6b3). Done: marks by product (about 45), VERSIONS of diagrams.rs, NOPRESERVECASE with AS, resolve.rs. Left: the known: lines of the new products (measurement m2.txt, an2.json and scripts an.js, low.js, cov.js beside the patch), 17 pins, tests by product, docs in three languages, overview, full tests with one golden full. Nothing of it is committed.

- 2026-12-27 11:50 grammar-engineer: blocked, needs EC2. Everything is written; nothing since the measurement of 11:38 is compiled or run. Uncommitted in the worktree on 3ba52b6b3, and in C:/Users/lhttjdr/.cobaltite/patches/T0821.patch (stash@{0} is the older state and can be dropped after the commit).
  - Corrected against the older pages: ATTACH, DETACH, RUN and combined delegates stay from 2.1 (HRLHLHCPRO01U944 of the English 2.1); READ of a collection keeps INVALID KEY and END-READ after a literal key (example of GUID-07B98262 of 2.1); DATE-AND-TIME and DAY-AND-TIME from level 17 (HRLHLHARES01U005 of 2.3U1 to 3.0).
  - PREDICTED, not measured: the 17 pins of MF_STRICT, their copies in note 4 (en/zh/ja), and so the ✔ of 2.1, 2.2U2, 2.3, 2.3U1, 3.0, 6.0, 8.0, 10.0. If a version keeps a gap, its ✔ goes back to ◐. Guessed sentence texts: the known: lines of GUID-129A6E5F (READ, 3 sentences) and GUID-2C833D31 (DATE-AND-TIME, 2).
  - Runs, in this order:
    1. `cargo test --locked --no-fail-fast -p cobaltite-parser --test diagrams diagrams_of_micro_focus -- --nocapture`; leftovers with patches/ext.js <output> [write] (hand.js must not be run again), then pins and docs.
    2. `COBALTITE_WRITE_OVERVIEW=1 cargo test --locked -p cobaltite-parser --test diagrams syntax_diagram_overview`, copy the pages back.
    3. `cargo test --locked --no-fail-fast -p cobaltite-grammars -p cobaltite-kg -p cobaltite-parser -p cobaltite-semantics -p cobaltite-interp -p cobaltite-graph`; `-p cobaltite-rules --test manual_pages --test docs_contents`.
    4. `cargo check --locked --workspace --tests`, 0 warnings.
    5. `COBALTITE_GOLDEN=full cargo test --locked --no-fail-fast --release -p cobaltite-cli --test golden -- --nocapture`.
  - Then two commits: PROPERTY with AS under NOPRESERVECASE; the products.

- 2026-12-27 13:09 grammar-engineer: the three points of the review are done, code first; blocked, needs EC2 (the same five runs as above). Not compiled.
  - Constructor: the rules constructorBody and constructorStart are gone, a constructor has methodBody (GUID-AD6B1202); 2 known: lines in GUID-123C80FB at 2.1, 16, 17, 2.2U2 (their text is by the generator, to confirm).
  - COUNT IN after OCCURS: PREXML in the mark; test at 12, 16, 5.0, 8.0, 9.0 and MF, and reported without it at 5.0 and 8.0.
  - DATE-AND-TIME, DAY-AND-TIME: MF>=2.3U1; known: only MF:2.3U1, MF:18, MF:3.0.
  - Pins predicted anew: 2.1 850/262, 16 846/273, 2.3 660/253, the others as before.
  - main 91fe02e7a is in by fast-forward, no conflict; branch t0487-mf-gaps is at 91fe02e7a with the work uncommitted. The patch is against 91fe02e7a. Its text on SHARING WITH READ ONLY follows: not from 4.0 on.
  - Stashes of this task, to drop after the commit: "T0821 before main 91fe02e7a" (stash@{0}) and "WIP on t0487-mf-gaps: 55e0d872c".

- 2026-12-27 13:34 grammar-engineer: the five runs are green on 91fe02e7a (logs ~/logs/T0821-*.log). Diagrams: 0 gaps in all 17 versions; two predicted check counts corrected (2.1 and 2.2: 845). Overview regenerated. grammars, kg, parser, semantics, graph, rules manual_pages and docs_contents: 55/55 binaries; interp all ok; workspace check 0 warnings; golden full 0 of 971 files differ. NIST and java not run (batch). target/tmp and target/release removed; the two stashes of the task dropped.

- 2026-12-27 14:56 pm: merged with batch 287, main 2e8aa757f.

## Result

Each version from 2.1 to 12.0 is its own dialect in the measurement and has no gap, so strict mode is ✔ from 2.1 on (note 4). PROPERTY with AS is taken with NOPRESERVECASE.

### Review

2026-12-27, T0821.patch (uncommitted on 3ba52b6b3), by reading, nothing compiled: **RETURNED** for two false reports, both small.

1. Confirmed: statements of a constructor without the header of the procedure division are not "from 2.3". The example of GUID-AD6B1202 in 2.1, 2.2, 2.2 Update 1 and 2.2 Update 2 has them: `method-id new static. set s to "Hello world" end method.` `constructorBody` (`%except(MF<2.3)`) reports it at all four; for 2.1 to 2.2 Update 1 the old mark `MF<18` did so too, 2.2 Update 2 is new. Drop the mark (sourced lines at MF:2.1, MF:16, MF:17, MF:2.2U2) and correct the test case `METHOD-ID NEW.` ("from 2.3"), the comments and strict-mode.md in three languages.
2. Confirmed by reading: `OCCURS ... COUNT IN` with PREXML. The example of BKDIDIXMLES007 (5.0 to 11.0, with `$set preprocess(prexml)`) has `occurs 10 times count in library-book-count`, and HRLHLHXMLS03 of 8.0 allows COUNT IN in an entry with OCCURS. `occursClause` takes COUNT IN before the PREXML clause of the entry can, and its mark `MF>=9.0` has no PREXML, so MF:8.0 newly reports it; 5.0 to 7.0 did before. Add PREXML to that mark, and a test with the directive at 5.0 and 8.0; without it the report before 9.0 stays.
3. Doubt, a missed report and no false one: DATE-AND-TIME and DAY-AND-TIME at 2.2 Update 1, 2.2 Update 2 and 2.3. The tables of these three (HRLHLHARES01U005 of each) do not have the words, and their pictures do not draw them; only the tables from 2.3 Update 1 on have them, with MF17. By the product the mark is `MF>=2.3U1`. If level 17 stays, the `known:` reason must say that the tables of 2.2 Update 1 to 2.3 lack them.

The five guessed sentences are right as written, by the generator (`sentences`, and the names `imperative-statement-N` = `DISPLAY "SN"`, `identifier` = `ID1`) and by the lines of WRITE, which have the same form:
- `READ COL1 INTO ID1 KEY "LIT1" INVALID KEY DISPLAY "S1"`, `READ COL1 INTO ID1 KEY "LIT1" NOT INVALID KEY DISPLAY "S2"`, `READ COL1 INTO ID1 KEY "LIT1" END-READ`
- `ACCEPT ID1 FROM DATE-AND-TIME`, `ACCEPT ID1 FROM DAY-AND-TIME` (with point 3 only `MF:2.3U1,MF:18,MF:3.0` stay in the list)

Sampled by a text search over the HTML pages of the excluded products, no other false report found: SERIALIZABLE, ATTRIBUTE-ID, NUMERIC SIGN TRAILING, BINARY(n), COMP(n), the phrases of DELETE, `=` in SET, [ANY], PARAM, default values, PERFORM USING at 2.1, VOLATILE, ITERATOR-ID USING, ACCEPT FROM ENVIRONMENT, CHAIN, SET ADDRESS UP, SET CONTENT, POSITION NUMBER, DYNAMIC LENGTH, SET LENGTH OF, the TEST functions, CONTENT-OF, parameterized sections. A search finds examples, not every wording of a rule. READ ONLY: the table of OPEN (HRLHLHPDFA07) has it in 4.0 to 11.0, and the phrase of OPEN is not marked, so only the clause of SELECT is reported. PROPERTY with AS under NOPRESERVECASE: right by HRCDRHCDIRC9. The pins and the ✔ were not judged.

## Notes for others
