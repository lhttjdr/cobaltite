---
id: T1178
title: check does not name a mistake in a data entry that comes from a copybook
short: check：COPY 进来的条目写错只报“不确定”
state: merge-queue
batch: 309
priority: high
size: M
estimate_h: 2
sprint: 306
depends: [T1171]
claims: []
commits: [f8d7ae099, 0011a5e10, 62a4f9c89, 1189e12ea, def944a0d, dd252245e, 81c7597b2, 24aa9f8f5, 7ac1a16e8]
progress: 100
actual_min: 358
updated: 2026-12-31 23:05
kind: code
phases: [study, design, code, unit]
---

## Brief

`01 N` / `COPY PART.` with PART.cpy `PIC X(20) VALU "A".` (also `PIX X(20).`, `PIC X(20) OCURS 5.`): `check` of the program says only `uncertain: the length of N is not known`, status 0, at the line of the program. `run` refuses with the place in the copybook (`PART.cpy:1:16: not understood: "A"`). Goal: `check` and `lint` tell the same as `run`, an error at the copybook's line, with the program beside it; the same for a mistake written in the program itself. The AI loop reads `check --json`: today it learns nothing of the mistake.

Study first: where run gets its message, which entries are only unknown to our grammar (they must not become errors), what the open projects then show.
Evidence: studies/T1171-points-1.md, point 3.

## Time

- 2026-12-31 14:02 → 14:36 task-investigator (34 min)
- 2026-12-31 14:37 → 14:45 feasibility-checker (8 min)
- 2026-12-31 14:46 → 14:51 internal-designer (5 min)
- 2026-12-31 15:47 → 16:03 internal-designer (16 min)
- 2026-12-31 16:09 → 16:16 internal-designer (7 min)
- 2026-12-31 16:22 → 16:25 internal-designer (3 min)
- 2026-12-31 18:05 → 19:19 runtime-engineer (74 min)
- 2026-12-31 19:24 → 20:12 runtime-engineer (48 min)
- 2026-12-31 20:17 → 21:10 runtime-engineer (53 min)
- 2026-12-31 21:11 → 23:01 runtime-engineer (110 min, of it about 60 waiting for the pool)

## Log

- 2026-12-31 14:02 task-investigator: started study; read README, T1171 study and points, T1178 brief. Reproduced with `target/debug/cobaltite` (Dec 30 12:41): check/lint uncertain at CUST.cbl:5:1 status 0; run/java/compile `not understood: "A"` at PART.cpy:1:16 plus length + no-storage at use; check --json one warning check.layout.length. `check --for run` merges run's two errors and withholds uses.
- 2026-12-31 14:20 task-investigator: read code: semantics `syntax::not_understood` (syntax.rs:606) + `layout.rs:217`; IR `lower.rs:1594-1600` and `prototypes.rs:39-45` report every `NotUnderstood` (except SQL-only text) as `not understood: {text}{advice}` at the first token, positioned by token resource (the copybook). Scan of open projects (kello 2130, apac 1056) and NIST (459) running for entry-level `unknown`.
- 2026-12-31 14:26 task-investigator: compare_cobc over 36 GnuCOBOL `.at` files: skipped text in valid compiles is statements only; no data entry except programs cobc rejects (`REDEFINES X(1)`). `--names`: no `part of this entry was not understood` among 1255 programs cobc compiles. Open-project scan so far: no data-entry unknown in valid files (only fixed file read as FREE).
- 2026-12-31 14:29 task-investigator: writing `studies/T1178.md` (progress 70%, basis: question, places, affected, assumptions done).
- 2026-12-31 14:36 task-investigator: study written `studies/T1178.md` (99 lines: pages HRLHLHCOMP02, today + places, neighbours T1171/T1193/T1213, affected only check/lint/--for, assumptions 1-10, cut 1 slice 2 h, decisions 1-7). Open projects: entry-level `unknown` only in damaged/mistaken files (WS.WS, POSREB, OINV08, crp9104 `PIC 9(17 )`, utisplan/cxp020t-novo as FREE artifact); NIST only placeholders; GnuCOBOL compiles only statements. gate.py submit T1178 study. progress 30% (study submitted; waiting gate review).
- 2026-12-31 14:38 pm: study PM decisions: (1) scope entries only (dataDescriptionEntry/constantEntry); (2) reuse run's words `not understood: {text}{advice}` with new ID `check.syntax.not-understood`; (3) program-beside convention as recommended (text PART.cpy:1:16, program via JSON copy/time and consequence line); (4) keep the uncertain consequence line beside the new error (two lines, status 1); (5) unread COPY beside inline mistake: new error stays Sure; (6) entries need no is_only_text filter, keep the function where it is (no move; T1193 not affected); (7) rows STR 331-350 registered.
- 2026-12-31 14:38 feasibility-checker: merged origin/main 5655ba7df into t1178 (fast-forward; code in crates/ and apps/ identical to 46a18a489, only ledger/board). Read syntax.rs not_understood/text/advice, lib.rs doubt/skipped_clauses, layout.rs:216-219 and LAYOUT_LENGTH branches, lower.rs:1594-1606 + unread_subscript, prototypes.rs:39-49, sql.rs:247-253, trees.rs find/start_position, json.rs Paths::node/copy, refusals.rs take/follows, semantic.rs, lint.rs, main.rs, backend semantics.rs/convert.rs; trials with target/debug/cobaltite on /tmp/T1178/p1 and /tmp/T1178/fc.
- 2026-12-31 14:41 feasibility-checker: trials: check --for run,compile,java today = refused 2, withheld 2 each (study said withheld 0); after change by code reading = refused 1, withheld 3 each (study said 1/1); check --json today one warning exit 0; constantEntry unknown `78 G ?.` -> within constantEntry, text `G ?` at 5:4, check silent today; `88 F ?.` silent today; `66 C ?.` level 66 line only; `05 A ?.` level + uncertain line; parse tree confirms unknown direct child of dataDescriptionEntry; run's lowering also emits every Sure issue (lower.rs:1604) at position(node), fail dedups by position+text.
- 2026-12-31 14:43 feasibility-checker: appended §9 Checked to studies/T1178.md (assumptions 1-5,7,8,10 proved; 6 measured/open for other code; 9 refuted in counts, conclusion holds; extra place backend semantics.messages and constantEntry/88 consequence gap; cut 1 slice 2 h PASS); wrote selfcheck/T1178-points.md P1-P12; gate submit study feasibility-checker + pass feasibility-checker-b.
- 2026-12-31 16:03 internal-designer: design committed c263c8bb4 on t1178 (base main e36e5fc33, delivery 306 not in main yet); matrix, proof whole, docs tests 11/0 (selfcheck/T1178-logs). Code commit also takes selfcheck/T1178-docs.md (guide and ID table texts, test names). Beyond PM decision 5: nothing is told where the skipped words hold COPY/REPLACE/INCLUDE (else copy_left CPL-014 would turn red) or with an unread REPLACE.
- 2026-12-31 16:16 internal-designer: design return 1 answered in 239f7e166: certainty by tokens (first_not_done), PM decision 5 changed, dedup per source, rows STR-331 to 350 regrouped, texts in selfcheck/T1178-docs.md; model of every row 0 mismatches.
- 2026-12-31 16:19 internal-designer: 7ce03f206 adds the reviewer's three rows (STR-333, 345, 347; neighbours merged so that ids stay in 331-350), guide sentence without releases; model and docs tests green.
- 2026-12-31 16:25 internal-designer: 7aa5fcb47 answers design return 2 (P17, P18): comment text and IGNOREEXEC, -INC/++INCLUDE, shared functions; rows STR-351 to 356.
- 2026-12-31 18:30 engineer: main c377f0b92 merged (f8d7ae099, both sides kept). Code, tests of STR-331 to 356, guide in en/zh/ja written; source_units and guide_source_units green but one expectation, corrected. STR-346 corrected against the program: the skipped clause is one of FD (SELECT takes FROBNICATE as a name), a report group entry skips nothing but is `Incomplete parse`. progress 70 (rows green 25 of 26).
- 2026-12-31 18:30 engineer: /tmp quota of the user full for a moment (6.2 of 7.7 GB; 3.0 GB /tmp/claude-1000/s/124976812947, 938 MB session 566bdc9b); only own files removed, scratch now ~/.cobaltite/scratch-moved/T1178/code.
- 2026-12-31 19:19 runtime-engineer: code submitted (gate.py). 25 conditions tried with one build (selfcheck/T1178-logs/controls.log): two had no program at their edge, now in STR-335. progress 90 (basis: all but the reviews).
- 2026-12-31 19:55 runtime-engineer: return 1: steps of the reading listed from tokens.rs, parser.rs (`unclear`), conditional_compilation.rs, options: besides P19 also debugging lines behind WITH DEBUGGING MODE (a valid program, run prints ABCD, check would have been certain), bytes which are no character, x"1A", characters across an area, OLDCOPY refused, indented $ lines, refused directives which tell how a source is read. Noted by the parser in the tree (NotDone), asked by first_not_done.
- 2026-12-31 20:12 runtime-engineer: round 2 submitted at dd252245e. Dimension which was missing: every step of the reading which can stay undone. 23 more conditions tried with switches (controls-code-2.log).
- 2026-12-31 20:15 design-reviewer-d: design RETURN on dd252245e (steps of the reading). The table lacks the refused directives which give a condition its value: `$SET CONSTANT K 1`, `$SET CONSTANT 'K' "1"`, `$SET DEFINE K`, DEFINE in a CBL line with --dialect GC --rules IBM. `$IF K DEFINED` is then decided as false, so nothing is noted, and the entry of the $ELSE branch is told (tried with the binary of main: run says `not understood: "A"`, check status 0 with uncertain today); by reading, the branch makes it certain. is_of_reading also asks only words which begin with `the option` or `the directive`, so `PREPROCESS(cobsql)` where Pro*COBOL was not chosen, and a `$SET ... .` ending with a period, are missed though the table has preprocessors. All other steps of tokens.rs and `unclear` are there or rightly left out, their reach is right. T1306 fits: library_include, is_include and the search of words in first_not_done are as its passed design takes them; NotDone is no inclusion.
- 2026-12-31 20:47 runtime-engineer: round 3: rule turned round, no list of kinds: certain only where the reading reported nothing up to the end of the entry (Reported::note in the parser, settle_skipped_entries in semantics). Debugging lines leave only their entry open. Controls in controls-code-3.log.
- 2026-12-31 21:10 runtime-engineer: round 3 at 81c7597b2 handed to the PM: gate.py takes no code while the design is returned, and with runtime-engineer as the one who submits the design it would refuse the code of the same.
- 2026-12-31 21:12 design-reviewer-d: design RETURN, round 4, 81c7597b2: the rule turned round is right, one report is not in it: what the reading finds but check does not tell. parser.rs:831 tells the lines which Pro*COBOL reads otherwise (FORMAT, IRECLEN) only when executing. Tried with main's binary, MF, --format variable --sql oracle, 01 N PIC X(4) with 00000100 in columns 73 to 80 and VALUE "A". on the next line: check tells only the length of N, run refuses the format, and with --format fixed the program runs and prints A. By reading, the branch makes it a certain error, status 1. Note these lines too (precompiler_refused_lines), whether told or not, with a row, also for --format free. The page has to say: found by the reading, not told. The other stages which report only in one mode were looked for (every `executing` of parser.rs, tokens.rs, program_area.rs): no other. T1306 fits: library_include and is_include stay in trees.rs, the search of words in first_not_done is the same.
- 2026-12-31 21:53 runtime-engineer: 24aa9f8f5 (directives of cobol.dir which the compiler passes over: no doubt) and 7ac1a16e8 (P23: lines which Pro*COBOL reads otherwise; P24: reports with their file and line, no String per token). Rows STR-359, 362, 367. Controls 9, 24, 25 red alone (controls-code-4.log). Precheck, tests, suites, golden full running on 7ac1a16e8.
- 2026-12-31 23:02 design-reviewer-d: design PASS, round 5, 7ac1a16e8, only what changed since 81c7597b2: the exception of cobol.dir holds: apply_cobol_dir passes over only a directive which the books of the release do not have, and only where its page has the compiler go on; refused ones, wrong values and one beside it leave it uncertain, STR-362 has each. P23: lines_not_told has every line which Pro*COBOL reads otherwise, told or not; STR-367 variable, free and fixed. Words: found, not told, in the page and in the guide en, zh, ja. Reports have their lines, STR-359. By reading and tests.log; nothing run.

## Result

- Round 3 (81c7597b2), in place of the mechanism of round 2: `Report` (cobaltite-core data.rs), `Reported::note` (cobaltite-parser preprocessing/reports.rs), `settle_skipped_entries` and `Order` (cobaltite-semantics lib.rs). Precheck green, tests 158/158, suites 3377/3377 (7 ignored, interp included), golden full 3/3 (510 and 459 files, 0 differ).
- Tip 7ac1a16e8: tests 158/158, suites with golden full 3811/3811 (7 ignored), 0 files differ. Precheck: commit, text, check, clippy, rules, results ok; its last step stopped at 4 of its targets as the disk of the machine was full (lsp server, --lib of parser, rules, semantics): these passed on the same commit in tests.log and suites.log. A second precheck waited 25 minutes at place 8 to 12 of the pool and was taken back.
- Found, not of this task: `>>IF __unix DEFINED` of Micro Focus with an unknown platform leaves both branches and nobody tells it (`platform_condition` in build.rs asks only `$` directives); run then executes the text of both.

- Code (2026-12-31, t1178 at 1189e12ea): `skipped_entries`, `Order`, `first_not_done` in crates/cobaltite-semantics/src/lib.rs; `is_include`, `library_include`, `is_block` in crates/cobaltite-core/src/trees.rs; `is_comment_text` and the retain in number_signs.rs; ID `check.syntax.not-understood`. run, compile and java unchanged.
- Tests: tests.log 137/137 (one stop for lack of disk in it, followed by the rerun), suites.log 3175/3175 (7 ignored), precheck green on 62a4f9c89; behind it only paths of Windows in two tests and the check column of STR-338, rerun green.
- Rows changed against the passed design, by what the program shows, no change of behaviour: STR-346 (clause of FD in place of SELECT; a report group entry is `Incomplete parse`), more programs at the edges in STR-335, 343, 349.
- Affected: no program stops in run, compile or java. `check` and `lint` end with 1, not 0, for sources with text not understood in a data entry, valid forms not taken yet included (docs/using/source-units.md, "A copybook which is a part of an entry").

- Feasibility: **PASS (go)**. Base in worktree t1178: origin/main 5655ba7df (code = 46a18a489). Nothing built in the pool (no build needed; cited functions unchanged since the 2026-12-30 binary).
- Proved: A1 (Sure issue -> check/lint error text + JSON + status 1), A2 (position via within.find(first token) leaf; copy chain via token replaced; same as run), A3 (text `not understood: {text}{advice}`, unread_subscript None for entries), A4 (is_only_text needs sqlStatement; entries never in SQL; no filter, no move), A5 (pass on not_understood leaves valid uncertain lengths; empty unknown ignored; constantEntry/88 have no uncertain length line, 66/05 keep theirs), A7 (doubt keeps Sure), A8 (gaps keep Sure), A10 (main = old binary for these paths). Measured: A6 (corpora, investigator).
- Refuted: A9 counts. Today `check --for run,compile,java` = refused 2, withheld 2 each (measured); after change = refused 1, withheld 3 each (run length withheld + 2 no-storage uses). Study §3/§5 corrected in §9 Checked.
- Extra for design: backend semantics.messages shows the new error in API/LSP/desktop (leaf token start/end None, line/column right; copybook error at COPY with link); GUI i18n unchanged; lowering's Sure-issue loop dedups with not_understood (one error); constantEntry/88 examples `78 G ?.`, `88 F ?.` give one line; STR-282/283 unaffected; rows STR 331-350.
- Cut: 1 slice, 2 h still holds; design may start. Review points selfcheck/T1178-points.md P1-P12.
- 2026-12-31 16:26 pm: design PASSED (7aa5fcb47). Code waits for the push of delivery 306 (same case table; carry-over has the machines first). For the engineer: first_not_done asks library_include before it passes over comment tokens (STR-354); library_include is a method name in copy_include.rs already.
