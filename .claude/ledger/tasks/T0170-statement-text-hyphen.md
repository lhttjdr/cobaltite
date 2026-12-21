---
id: T0170
title: "Graph follow-ups: statement text G- 1, Definitions id collisions across programs, stability wording, test gaps"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.2
actual_min: 37
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0170-graph-followups
branch: t0170-graph-followups
depends: [T0166]
claims: [statement text rendering in cobaltite-graph/backend]
evidence: [tasks/T0166-graph-format-10-definitions.md Needs]
commits: [33f92eb56, 9af234460, c4207fdfb]
started: 2026-12-22 05:07
finished: 2026-12-22 05:44
updated: 2026-12-22 05:44
---

## Brief

A statement's `text` in the graph renders `DISPLAY G-1` as `DISPLAY G- 1` (token join inserts a space inside a hyphenated name followed by a digit). The indexer reads this text. Fix at the source (join by original source spans), test with names like G-1, A-1B, numeric literals with signs; regenerate expected files.

## Time

- 2026-12-22 05:07 → 05:30 runtime-engineer (23 min)
- 2026-12-22 05:30 → 05:36 reviewer (6 min)
- 2026-12-22 05:41 → 05:46 reviewer (5 min)
- 2026-12-22 05:35 → 05:41 runtime-engineer (6 min, fix round)
- 2026-12-22 05:42 → 05:44 runtime-engineer (2 min, spaced literal test)

## Log

- 2026-12-22 pm: created from T0166 Needs
- 2026-12-22 05:07 runtime-engineer: started; worktree on 0f708df39 (main 5e2c3fcc1 + ledger); reading graph/backend code
- 2026-12-22 05:14 runtime-engineer: code: cobaltite-graph lib.rs source_words (tokens adjacent by position_in_file and same resource stay one word; each gap one space) for Statement text and FileDescription assign; verb/ends keep token words. data.rs: Sets shared across the programs of a unit (id -> item+writes), claim() salts a different set, reuses the same set without writing its vertex twice; unit test set_ids_unique_across_programs. graph.rs: reaches_expanded fails on duplicate Definitions ids; new tests definitions_ids_with_any_jobs_and_after_an_edit, statement_text_as_written (new fixture tests/graph/text, fixed format, cobc -fsyntax-only ok), definitions_of_a_global_item_in_two_programs. Docs graph-export en/zh/ja (text as written; stability reworded); stale REACHES wording in backend lib.rs, analyze.rs, ai-loop README, drill.py. progress 60 (all 5 items coded + docs; EC2 tests pending)
- 2026-12-22 05:27 runtime-engineer: EC2 cli --test graph: first run 3 failed (set_ids helper took DEFINES_INTO edges, whose end has labels Definitions: fixed; text fixture showed a second pre-existing defect: the sequence number and indicator of a comment line inside a statement were in text, "DISPLAY \"A-1\" G-1 002300* 002400 A-1B"): added is_program_text (no COMMENT, SKIPPED, directives, sequence/indicator/identification areas, as backend convert.rs:126) for words and source_words. Rerun: graph 33/33 (2 ArcadeDB ignored). Expected changes: only text values in 4 fixtures (cics 8, data 4, embedded 1, sql 9 lines), e.g. "S 1" -> "S1", "T 3" -> "T3", ": WS-ID" -> ":WS-ID", "( 'RATES' )" -> "('RATES')"; no id and no Definitions line changed. progress 80
- 2026-12-22 05:29 runtime-engineer: EC2 -p cobaltite-graph -p cobaltite-backend all ok (graph 21, backend 48), check --locked --workspace --tests 0 warnings, drill.py py_compile ok; committed 33f92eb56 on t0170-graph-followups; EC2 target/tmp and release removed, ec2.md line removed (box left up). progress 100 (5 brief items done, tests green, docs en/zh/ja). Earlier log times 05:25/05:45 were guesses, corrected to measured bounds (05:14/05:27).
- 2026-12-22 05:35 reviewer: review of 33f92eb56, verdict FIX (2 wrong results in `text`, both in the brief's focus). (A) cobaltite-graph lib.rs:267 source_words joins by position adjacency, which splits text the parser reads as one. (A1) continuation: a continued word `ABC-` / `-    DEFGHIJ` gives "ABC- DEFGHIJ"; a continued literal `"HELLO` / `-  " WORLD"` (and the floating `"HELLO"-`) gives `"HELLO  WORLD"` with an extra space inside the literal; the pieces are separate tokens with only SKIPPED tokens between (crates/cobaltite-cobol/tests/golden/continuation_all.txt lines 14-18, 42-48, 57-62). (A2) pseudo-text REPLACING/REPLACE: replacement tokens keep the positions of the BY text (cobaltite-parser preprocessing/replacing.rs:472 clones by.tokens()), so the common MF idiom `COPY X REPLACING ==(TAG)== BY ==PAYROLL==` on `MOVE (TAG)-WEEK ...` gives "PAYROLL -WEEK" (other resource) and REPLACE in the same file gives "WS -A" (not adjacent); the parser reads PAYROLL-WEEK (cobaltite-parser tests/issues.rs:521). Fix: build text from the token stream, not positions: concatenate program-text tokens (PROGRAM_TEXT_AREA, not COMMENT/SKIPPED), each run of whitespace/END_OF_LINE separator tokens one space (like Tree::program_text, trees.rs:316, plus collapsing); continuation skips then join, comment lines and areas stay a gap. Add to tests/graph/text: continued word and literal (fixed), floating continuation, free format, COPY REPLACING ==(TAG)==, REPLACE, a tab between tokens; reword "tokens that touch in the source" in graph-export.md en/zh/ja. Checked OK: positions count characters (line_splitter.rs:177), so tabs and T0157 byte columns (Position::column) do not affect adjacency; Sets across programs deterministic (program order, BTreeMap of reads), same set reuses id and writes its vertex once, unit test forces the collision; reaches_expanded asserts no duplicate ids; no format bump needed (unit key holds the executable hash, graph-export.md:505, so every unit is rewritten); stability wording accurate; zh/ja CJK spacing ok; no stolen #[test]; no vendor comparison. Doubts: tokens with no resource in two in-memory files could join falsely by position (moot after the fix); the cross-program same-set branch cannot occur in practice (a set's writes are statements of one program), harmless.

- 2026-12-22 05:40 runtime-engineer: fix round (review 05:35): source_words now from the token stream: SKIPPED tokens (what continuation leaves) are nothing; whitespace/EOL, comments, directives, fixed-format areas are one gap; the rest joined. No positions. Fixture tests/graph/text extended: continued word, continued literal, floating continued literal, tab, COPY STEP REPLACING ==(TAG)== (copy/STEP.cpy), REPLACE ==(P)== on (P)-A, src/free.cbl (override format free) with inline comment; dialect mf; cobc -std=mf -fsyntax-only ok on both. EC2: cli --test graph 33/33 first run (2 ignored), graph 21, backend 48, workspace check 0 warnings. Text values: new fixture gives "MOVE G-1 TO ABC-DEFGHIJ", "DISPLAY \"HELLO WORLD\"" (x2), "DISPLAY A-1B G-1", "MOVE 1 TO PAYROLL-WEEK", "MOVE \"Q\" TO WS-A", free "MOVE G-1(1:2) TO A-1B"; no text of the other 12 fixtures changed against 33f92eb56. Docs en/zh/ja reworded. Commit 9af234460. EC2 tmp/release removed, ec2.md line removed. progress 100

- 2026-12-22 05:45 reviewer: re-review of 9af234460, verdict PASS (one small test add). source_words now skips SKIPPED tokens (nothing), and every run of whitespace, line ends, comments and fixed areas is one gap; this is the parser's own view (cobaltite-grammars base.rs:172/269 skip SKIPPED while building words and pictures), so text shows what the parser reads. Checked: continued word and literal pieces have only SKIPPED tokens between them (continuation_of_lines.rs shift_all_and_skip; the continued line's identification area is SKIPPED too); floating `"-` and the leading quote are SKIPPED; REPLACING/REPLACE BY tokens are put where the match was with no whitespace token unless the BY text has one (preprocessing/replacing.rs:462-472), which the parser then also reads as a gap; STRING tokens are pushed whole (only whitespace-only tokens are gaps, and a literal token always holds its quote), so spaces inside a literal are kept; fixture covers continued word, continued and floating literal, tab, COPY REPLACING ==(TAG)==, REPLACE ==(P)==, comment line, free format with an inline comment; expected texts right; only tests/graph/text/expected.jsonl changed among fixtures (git diff 33f92eb56 9af234460), so no other text regressed; docs en/zh/ja agree, CJK spacing ok. Fix (small): no case pins a literal with several spaces inside (e.g. DISPLAY "A  B" -> text keeps both spaces), which the coordinator asked about; add it to names.cbl and free.cbl. Not checked by run (read-only).

- 2026-12-22 05:44 runtime-engineer: added DISPLAY "A  B" to names.cbl and free.cbl of tests/graph/text and to statement_text_as_written; expected.jsonl regenerated (text "DISPLAY \"A  B\"" in both, spaces kept); EC2 cli --test graph 33/33 (2 ignored), workspace check 0 warnings; commit c4207fdfb; ec2.md line removed. progress 100

## Result

- Fix round: commit 9af234460 (text from the token stream; see Log 05:40). Points below about adjacency by position are superseded.

- Commit 33f92eb56 (branch t0170-graph-followups, on 0f708df39).
- (text) cobaltite-graph lib.rs `source_words`: tokens touching by source position (same file) stay one word, each gap one space; `is_program_text` drops comments, directives, skipped text and fixed-format areas (a comment line inside a statement put "002300*" in text before). Used for Statement `text` and FileDescription `assign`. Real defects fixed in existing fixtures: "S 1"/"T 3"/": WS-ID"/"( 'RATES' )" -> "S1"/"T3"/":WS-ID"/"('RATES')".
- (1) data.rs `Sets` kept across all programs of a unit; `claim` salts a different set with the same id, reuses the id of the same set (vertex written once). Unit test set_ids_unique_across_programs (forced collision).
- (2) graph-export.md en/zh/ja: stability reworded (upper layer rewrites the unit; statement ids positional; what keeps/changes set ids). Statement `text` described as written.
- (3) reaches_expanded asserts no Definitions id twice.
- (4) definitions_ids_with_any_jobs_and_after_an_edit: base and upper with --jobs 1/4 same Definitions lines; one statement inserted: sets before it keep ids, sets after it get new ids, other unit not rewritten. Plus definitions_of_a_global_item_in_two_programs, statement_text_as_written (fixture tests/graph/text).
- (5) stale "REACHES edges" wording: backend lib.rs, cli analyze.rs, tools/ai-loop/README.md, drill.py header. tools/ai-loop/report/report.md left as the recorded run (old header).
- Format number: no change needed. Ids, schema and Definitions lines are unchanged; only `text`/`assign` values change. The unit key holds the executable hash, so an upper layer by a new cobaltite recomputes every unit (no mixed old/new text in one database).
- Tests: cli --test graph 33/33 (2 ArcadeDB ignored), cobaltite-graph 21, cobaltite-backend 48, workspace check 0 warnings. Not run: ArcadeDB tests (tools/arcadedb-test.sh), ai-loop drill run (only a header string changed; py_compile ok).

## Notes for others

- From the T0166 review (tasks/T0166-graph-format-10-definitions.md Log): (1) collision check of Definitions ids only per program (data.rs:633); GLOBAL items get sets from several programs: check across all programs of a unit or carry a full key; (2) graph-export.md:330 (en/zh/ja) overstates stability: apply.sql rewrites the whole unit and PARA#n numbering renumbers later writes; reword; (3) reaches_expanded (graph.rs:153) silently overwrites duplicate Definitions lines: fail on duplicates; (4) pin same ids with a different -j and an upper layer after a one-statement edit; (5) stale "REACHES edges" wording in backend lib.rs:261, tools/ai-loop/README.md:19, drill.py:1535.
