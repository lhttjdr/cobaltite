---
id: T1146
title: Micro Focus: external floating-point items (valid, refused today)
short: MF：外部浮点数据
state: merged
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1146
branch: t1146
started: 2026-12-31 07:19
finished: 2026-12-31 12:41
batch: 306
depends: []
claims:
  - crates/cobaltite-runtime/src
  - crates/cobaltite-ir/src
  - crates/cobaltite-java/src
  - crates/cobaltite-native/src
  - crates/cobaltite-llvm/src/emit.rs
  - crates/cobaltite-semantics/src/ids.rs
  - crates/cobaltite-semantics/src/number_clauses.rs
  - crates/cobaltite-description/src
  - crates/cobaltite-interp/src
  - apps/cobaltite-cli/tests
  - docs/using
  - docs/zh/using
  - docs/ja/using
  - docs/dialects/compatibility
  - docs/zh/dialects/compatibility
  - docs/ja/dialects/compatibility
  - design
actual_min: 406
progress: 100
updated: 2026-12-31 18:02
kind: code
phases: [study, design, code, unit]
---

## Brief

Cause E of studies/T1108.md (DAT-152, 153).

## Where it stands
- Committed: 05411d8c2 on t1146 (parent b5ad29a49; base 4b88f8613): slice 1a code, tests, docs, design; return 1 and return 2 fixes (MF-gated comma point, reverted semantics integer change, START WITH SIZE design, IBM/GC comma cases, plain check test).
- Uncommitted: none (worktree clean).
- Done tests: full precheck of 05411d8c2 against d1f24ca23 (merge-base with main) ok (1171 s, arithmetic_cases 21, all changed crate libs 486, rules 46, results 52446 programs); explicit unit-tests.log 5 float/guide/check tests + data_cases 1 passed; local docs 5+3+3 and rules 426; distinct unit logs saved.
- Next: unit gate submit (handed over 14:06).
- Blocked: none.

## Log

- 2026-12-31 18:02 pushed with delivery 306 (main 73113778d).
- 2026-12-31 14:06 runtime-engineer: unit loop on 05411d8c2 complete: full precheck against d1f24ca23 (merge-base with main) ok (1171 s, pool i-0093): commit/text/check/clippy/rules 46/results 52446 programs 1441 changed no new Changed-results/tests 687 s including arithmetic_cases 21, description 109, interp 2, ir 24, java 10, llvm 2, native 0, runtime 294, semantics 45; first attempt on i-0508 lost at results step (exit 75) and rerun ok. Explicit pool run unit-tests.log: check_and_graph_external_float_slice1a (incl IBM/GC comma, plain check), external_float_refusals (77), floating_moves, both guide tests 5 passed (22.92 s); data_cases 1 passed (132.31 s, includes DAT-151..153). Local docs 5+3+3 (unit-docs.log) and rules 426 (unit-rules.log) green. Distinct logs in selfcheck/T1146-logs/unit-*.log (unit-precheck.log, unit-tests.log, unit-docs.log, unit-rules.log). Ready for unit gate.
- 2026-12-31 12:46 runtime-engineer: return 2 (round 3) fixes committed in 05411d8c2 on t1146: comma_point gated on rules.surroundings == MicroFocus (IBM XEF-076 and GC XEF-077 keep `A has the picture +9,9(3)E+99`; check test checks both); semantics/types.rs integer() reverted so plain check keeps `a is floating point, but has to be an integer` (check test PERFORM A TIMES); guide en/zh/ja and compatibility qualify comma refusal Micro Focus only; design lines 30/step 4/Refusals fix START WITH SIZE keeps C05 refusal, semantics unchanged, audit lines refreshed. external_float_refusals (77 cases) green, check test green, floating_moves+guide green, local docs 5+3+3 green; precheck of 05411d8c2 against b5ad29a49 running.
- 2026-12-31 07:19 task-investigator: started loop 0; read T1108 cause E, task file, pages HRLHLHPDF40G/40R/A02/60H/90C/C04, existing binary tried on DAT-152/153, NUM-096/097.
- 2026-12-31 07:30 task-investigator: studies/T1146.md written (121 lines); gate study submitted to feasibility-checker; progress 10% = loop 0 of 4 (study file and gate).
- 2026-12-31 07:32 task-investigator: PM decisions applied to studies/T1146.md (120 lines): 40R later wins VALUE allowed; unsettled stays refused "not yet" (guide); MF-only gate; JUSTIFIED refused; distinct ItemKind external float; cut slice 1 core 4 h M only, slice 2 separate; row ids MFL 035-055; gate resubmitted.
- 2026-12-31 07:45 feasibility-checker: study RETURNED; Checked in studies/T1146.md §9: A1/A3/A4/A6/A7 proved, A8 proved for valid used items; A2 refuted as stated (151 Kind::Floating lines in 49 files/9 crates incl. 35 in cobaltite-description unnamed; wildcard arms not found by compiler; Java second implementation; missing kind_by_picture callers ir/reports.rs:832, prototypes.rs:199,310, screens.rs:1032); A5 refuted as stated (Pairs 13x13; files.rs:673 requires IBM/GC pairs Some; probe.rs picture; options dump hashes); A9 open (evidence search not done; every unsettled/unhandled statement needs a refusal place); A02 move-table merged header question; 4 h M too low, split 1a/1b or L 6-8 h.
- 2026-12-31 08:01 feasibility-checker: round 2 study PASSED (studies/T1146.md §10): return points fixed - A2 site map/audit table, A5 moved to 1b (1a keeps floating-point mapping, check/lint unchanged), A9 evidence search recorded (c5925f95b, docs/evidence/README.md#mf-external-floating-point), A02 merged column -> elementary alphanumeric/edited <-> external float refused not yet in 1a, cut 1a core 4-5 h M / 1b / slice 2 separate; minor design notes: CALL BY CONTENT page, Today DAT-152 place 6:8 vs binary 6:1. selfcheck/T1146-points.md P1-P15 for slice 1a design.
- 2026-12-31 08:19 feasibility-checker: round 3 study PASSED (studies/T1146.md §10 end): citations only - verified ED 2.1 en 40B (JUSTIFIED), 40F (OCCURS), 40K (REDEFINES), 802/C08/A03/80E/B01 ([OSVS][VSC2][MF] floating-point allowed as numeric operands; 80E formats 1-3 only; B01 not where integer required), 903 EVALUATE ([VSC2][MF] identifiers and literals). No behaviour change (arithmetic/comparison/EVALUATE stay refused not yet in 1a); citation precision noted for design (903 tag/wording; DIVIDE formats 4-5).
- 2026-12-31 07:59 task-investigator: study revised on return (145 lines incl. §9): split 1a (this task, 4-5 h M) / 1b (INSPECT, SORT/MERGE, ItemKind, 2-3 h) / 2; A2 site map 151 lines/49 files/9 crates + callers + description; A5 Pairs 13x13/files.rs:673/14th kind/options hashes for 1b; A9 evidence search done and recorded in docs/evidence/README.md (commit c5925f95b in t1146); A02 merged column -> elementary MOVE alphanumeric<->external refused not yet, group runs bytes; audit table of every statement/condition in 1a; messages COBCH0635/0636 found; gate resubmitted.
- 2026-12-31 08:07 task-investigator: after the 08:01 pass added pages 40B/40F/40K and arithmetic/condition pages 802/C08/A03/80E/B01/903 to §2 (floating-point items allowed as numeric operands, precision untold), fixed the two feasibility notes (DAT-152/153 place 6:8 fixed / 6:1 free; CALL BY CONTENT page to cite in design); study 159 lines; evidence commit 2877997e5; gate resubmitted.

- 2026-12-31 09:10 runtime-engineer: implementation in progress: runtime external_float + Kind/Fault; IR kind/VALUE/MOVE/guards (arithmetic, conditions, class, search, string/unstring/inspect/initialize, functions, markup, sql external_float_host, screens, reports, calls, files); semantics JUSTIFIED; description arms; interp/native/llvm; Java Format/ExternalFloat + Cobol.java; test programs MFL-035..055, DAT/NUM updated; pool test running.
- 2026-12-31 09:30 runtime-engineer: docs guide en/zh/ja + compat + stale design sentences + guide/check tests written; external_float_refusals.txt (61 programs) and tests added; pool machine queue busy, waiting to run floating_moves.
- 2026-12-31 09:54 runtime-engineer: pool i-07 only machine up and busy; floating_moves 21 cases + DAT/NUM tests green (floating5/data/arith runs); fixed COMP-1 0.00125 (design model only COMP-2 runs; MFL-046 uses COMP-2), MFL-045 assumed-V picture, MFL-035 2-digit values, arithmetic targets guard, Java parameter passthrough; MFL-051 design row 0012 conflicts with elementary text MOVE (error 163, NUM-220) - program stops with error 163 after showing bytes/1.2, noted for design; guide/check/XEF rerun waiting for pool place.
- 2026-12-31 10:22 runtime-engineer: all targeted tests green individually: floating_moves 21, DAT-151..153, NUM-096/097, XEF 61 (after fixes for condition-name item names, DIVIDE REMAINDER, Java overflow, SEARCH/SORT/REPORT programs), guide test (12 blocks in 3 languages, messages), check/lint/IBM/GC/SQL test; final full rerun and results_of_run queued on pool.
- 2026-12-31 10:33 runtime-engineer: commit 7b70f987d on t1146 (merged origin/next d1f24ca23 at start); full XEF 61, floating_moves 21, guide 12 blocks, DAT/NUM, check/lint/IBM/GC/SQL tests green; results_of_run 52425 programs 1443 changed vs batch301 list (unrelated pending list; precheck to tell); precheck.sh d1f24ca23 started on pool i-0508.

- 2026-12-31 10:44 runtime-engineer: amended commit 27c3d58a9: INITIALIZE guard lighter tree walk (no elementary MOST_MOVES/layout), SET FALSE guard computes condition item kind before conditional_variable, SQL host scan checks picture category; precheck3 waiting for pool place.

- 2026-12-31 10:45 runtime-engineer: amended 2a203b85b: SET check_move target name unchanged for non-external; precheck rerun queued (previous machine went away).

- 2026-12-31 11:38 runtime-engineer: precheck of 4b88f8613 against 2a203b85b ok (174 s: commit/text/check/clippy ok, rules 46 passed, tests 0); full precheck of 2a203b85b had check/text/clippy/results ok, lib tests ok, arithmetic_cases 20/21 (the_table fixed by 4b88f8613); logs written; result and Affected filled; ready for code gate.

## Log
- 2026-12-31 12:38 runtime-engineer: DAT-151 graph mark/items fixed in b5ad29a49 after data_cases::rows_and_programs found graph n/a with status 0; precheck b5ad29a49 vs 9b1dec5a7 ok (95 s); logs renewed; proof whole; code resubmitted.
- 2026-12-31 12:10 runtime-engineer: return 1 fixes committed in 9b1dec5a7 on t1146: compile old has-picture refusals for numeric operands outside arithmetic (number_of/integer_of/integer_receiver/changed_number, files.rs number_of_bytes for LINAGE, semantics integer() for GO TO DEPENDING/subscripts), DECIMAL-POINT IS COMMA actual point refused not yet (assumed point runs), Java externalToComp1/2 finite overflow and plainDecimal labels, MFL-051 row error 163 stop, MFL-054 wording LINKAGE only, XEF-050 shows target before stop, XEF-062..075 added, guide en/zh/ja rewritten and compatibility paragraphs updated, audit lines refreshed. Pool: external_float_refusals 75 cases green (20.61 s), guide/external floating tests green; precheck of 9b1dec5a7 against 4b88f8613 running on pool.

## Time
- 2026-12-31 08:36 → 11:38 runtime-engineer (182 min)
- 2026-12-31 11:38 → 12:59 runtime-engineer (81 min)
- 2026-12-31 13:00 → 14:06 runtime-engineer (66 min)
- 2026-12-31 08:05 → 08:22 internal-designer (17 min)
- 2026-12-31 07:19 → 07:32 task-investigator (13 min)
- 2026-12-31 07:33 → 07:45 feasibility-checker (12 min)
- 2026-12-31 07:59 → 08:01 feasibility-checker (2 min)
- 2026-12-31 08:18 → 08:19 feasibility-checker (1 min)
- 2026-12-31 07:45 → 07:59 task-investigator (14 min)
- 2026-12-31 07:59 → 08:07 task-investigator (8 min)

- 2026-12-31 08:16 internal-designer: slice 1a design written (design/mf-external-floating.md, 347 lines; rows MFL-035..055 appended, DAT-151..153/NUM-096/097/MFL-022 updated); matrix 36 cells; proof whole; docs tests passed 5+3+3; design commit 061337289 on t1146; added study pages 40B/40F/40K/802/C08/A03/80E/B01/903; gate design submitted; progress 25% = loop 0 + design submitted.

- 2026-12-31 08:21 internal-designer: study revision passed 08:19; design updated for citation precision (903 [VSC2][MF] own wording; DIVIDE formats 4-5 REMAINDER page refusal per 80E), commit 0de805880 on t1146; docs tests 5+3+3 passed; gate design submitted.

- 2026-12-31 08:32 internal-designer: design returned 08:28 and fixed all 7 findings: half-away round + strict cut!=round (model log regenerated, tie 125 and 16-digit copy cases); EXEC SQL place no_host_variable sql.rs:4058; intrinsic place function_with_arguments + characters_of arm; stale sentences listed (design/move-arithmetic.md:171, data-descriptions.md:625/632, mf-move-floating.md limits, compat README en999/zh793/ja793); rows/matrix add MOVE CORRESPONDING, SET cond TRUE/FALSE, MOVE SPACES, INITIALIZE group/table, EXEC SQL group, JSON/XML group, TRIM/UPPER-CASE/SUM, CALL SQLADR; audit moves.rs:203/operands.rs:452/functions.rs:813 corrected; MFL-041 message matched; commit 0ff14fc76 on t1146; docs 5+3+3 passed; gate design resubmitted.

- 2026-12-31 08:35 internal-designer: design returned round 2 (2 findings) and fixed: exact test cut==round with half-away round (tail below half runs: 1.2341, 124 to 2 digits, COMP-1/2 0.00125; tail >= half refuses: 1.2345, 125, 12345; MFL-043 look-alike rows, model log rewritten); EXEC SQL new backend-independent guard external_float_host independent of self.oracle, names item for Oracle/OpenESQL/DB2/HiRDB/none (no_host_variable only under oracle 2170/3422, returns no name); rows/matrix 49 cells; cause line in proof; commit ae94bc1ee on t1146; docs 5+3+3 passed; gate design resubmitted.

## Result
Loop 0 study revised after return: `studies/T1146.md` (159 lines incl. §9 and §10); feasibility round 2 PASSED at 08:01; after that pass added clause pages 40B/40F/40K and arithmetic/condition pages 802/C08/A03/80E/B01/903 (floating-point items allowed as numeric operands, precision untold) and fixed both minor notes (DAT-152/153 place 6:8 fixed / 6:1 free; CALL BY CONTENT page to cite in design). Evidence search recorded in `docs/evidence/README.md#mf-external-floating-point`, commits `c5925f95b` and `2877997e5` in t1146 (docs only, no product code). Slice 1a is this task (core data item, layout, MOVE between external float and its alphanumeric/numeric formats per pages, run/compiled/Java parity; rows DAT-151/152/153, NUM-096/097, MFL-022; 4-5 h M); slice 1b (INSPECT 90C, SORT/MERGE keys C04/A01, distinct ItemKind with rule tables, ~2-3 h) is a separate task later; slice 2 numeric use later. Site map: 151 Kind::Floating lines in 49 files of 9 crates (ir 81, description 35, runtime 15, java 12, rules 3, native 2, semantics/llvm/interp 1 each) plus kind_by_picture callers (lower.rs:3302,3324,3357, prototypes.rs:199,310, reports.rs:832, screens.rs:1032); audit table of every statement/condition in 1a. A5: 14th ItemKind forces IBM/GC pairs in rules/tests/files.rs:673 or rule work and options-dump hashes, for 1b. Evidence search found no MF page for the unsettled cases; COBCH0635/0636 (VC 11/12 messages) conflict with 40R and are noted; 40R wins per PM. Rows MFL 035-055. Review points: `selfcheck/T1146-points.md` P1-P15.

## Result
Slice 1a of Micro Focus external floating-point items is implemented in commit 2a203b85b (amended base 27c3d58a9 -> 2a203b85b; parent of 4b88f8613). Runtime: crates/cobaltite-runtime/src/external_float.rs (ExternalFloat, SignChar, PointChar, exact conversion half-away/cut==round, f32/f64 agreement, exponent range, overflow/underflow, parse/encode, Fault::ExternalFloat) and Kind::ExternalFloat; moves.rs sender/receiver branches, DISPLAY stored bytes, group bytes, comp overflow; strings/screen/sorting/statements guards. IR: kind_by_picture MF gate, VALUE exact text only, check_move text refusals both ways, helpers external_float.rs (refuse_external_float, expression/place scanning), guards for arithmetic (ADD/SUB/MUL/DIV formats 1-3/COMPUTE/PERFORM, DIVIDE REMAINDER page HRLHLHPDF80E), comparison/EVALUATE/88 test/class condition, ACCEPT, INSPECT, SORT/MERGE key, INITIALIZE elementary/group/table/REPLACING, STRING/UNSTRING, SEARCH, intrinsic functions, CALL BY VALUE, JSON/XML, EXEC SQL external_float_host for every precompiler and group element, screen and report items. Semantics: check.data.justified JUSTIFIED refusal MF only. Description arms in given/markup/sql/to_odbc. Interp value_of arm and move names; native cbl_move_to target name, cbl_n_item/floating_decimal arms; LLVM emit name argument. Java second implementation: Format::ExternalFloat (String field), Cobol.java ExtFloat/extParse/externalFromNumber/externalFromFloat32/64/externalFromExternal/externalToNumber/externalToComp1/2 with identical texts, texts.rs moved routing with sent_text copy, parameter passthrough, sorting/calls/assigned/data arms. Tests: floating_moves.txt MFL-035..055, external_float_refusals.txt 61 programs (run/compiled/Java), DAT-151..153, NUM-096/097, check/lint/IBM/GC/SQL test, guide test with 12 blocks in en/zh/ja. Docs: docs/{,zh/,ja/}using/floating-moves.md new section, compatibility tables en/zh/ja, stale design sentences fixed, design/cases rows/test names updated. Amended second commit 4b88f8613 restores form mf/HRLHLHPDF401IMG:E - on DAT-152 and fixes NUM-096/097 row expected text (removes design's erroneous "status 0, " prefix).
Affected: programs with JUSTIFIED on an external floating-point item that ran before now stop at compile with "A cannot have JUSTIFIED, as its picture +9.9(3)E+99 is an external floating-point item: leave the clause out" (HRLHLHPDF40G/40B; remedy: leave the clause out; docs/using/floating-moves.md en/zh/ja); programs that used external floating-point items now run (MOVE/VALUE/DISPLAY/CALL) with the slice 1a not-yet refusals documented in the guide and compatibility tables.
Open: MFL-051 expected text ("0012") conflicts with HRLHLHPDFA02/NUM-220 (error 163); needs design row correction. INSPECT/SORT/MERGE keys/ItemKind are slice 1b; arithmetic/comparison/88/EXEC SQL/JSON/XML/etc are slice 2 (refused not yet). Acts of CALL SQLADR with A unchanged and covered by audit (not refused, as sqladr_indicator leaves non-numbers alone).

## Result after code return 1 (commit 9b1dec5a7)
Commit 9b1dec5a7 on t1146 (base 4b88f8613) addresses the code review return and PM rulings:
- Compiled refusals as before slice 1a for statements outside arithmetic taking a numeric operand: `number_of`, `integer_of`, `integer_receiver`, `changed_number` (operands.rs) give `not supported: A has the picture <picture>`; `files.rs::number_of_bytes` gives it for LINAGE/keys; `semantics/types.rs::integer` gives it for GO TO DEPENDING ON, subscripts and pointer string arguments (XEF-062..069). Arithmetic keeps its not-yet messages and DIVIDE REMAINDER its page refusal.
- DECIMAL-POINT IS COMMA with an actual decimal point is refused `not yet` before the run (XEF-070); an assumed point (`V`) runs (XEF-071). The guard is `external_float::comma_point`/`comma_point_refusal` in lower.rs + kind_by_picture fallback.
- Java `externalToComp1`/`externalToComp2` call `finite` so COMP-1 overflow gives `a number is too large for COMP-1 or COMP-2` status 3 like run/compiled (XEF-072); `plainDecimal` turns Java E notation into Rust Display plain decimal in refusal labels (XEF-073, XEF-074).
- MFL-051 design row corrected to status 3, shown before stop `[ 1.250E 02] / 1.2`, error 163 message, sources add HRLHLHPDFA02; MFL-054 wording is LINKAGE only (no untested prototype claim); XEF-050 displays target 4321 before the stop; XEF-075 adds 16-digit 1234567890123456 (MFL-044); XEF-048 already covers COMP-2 1.234 (MFL-046).
- Guide en/zh/ja sentence at line 163 rewritten (same words/exit status for the program list; not-yet vs page wording), history phrase removed, new paragraph on the old picture refusals and DECIMAL-POINT IS COMMA; compatibility paragraphs en/zh/ja updated; design audit lines refreshed (markup.rs:1196 includes ExternalFloat; runtime moves/strings/statements, lower, operands, semantics, description, interp); runtime statements.rs:39 spaces fixed.
Tests: pool external_float_refusals 75 cases green (20.61 s), floating_moves and the two guide tests 3 passed (33.14 s), check_and_graph_external_float_slice1a passed, rows_and_programs 1 passed and data_cases 1 passed (120.38 s) after b5ad29a49; local docs 5+3+3 and rules 426 passed; precheck of 9b1dec5a7 against 4b88f8613 ok (766 s: rules 46/results 52439 programs no new Changed-results/tests lib 24+10+294+45) and of b5ad29a49 against 9b1dec5a7 ok (95 s); logs renewed.
Affected: programs using an external floating-point item in PERFORM n TIMES, GO TO ... DEPENDING ON, SET UP BY, WRITE/SEND ADVANCING, pointer UP BY, ALLOCATE size or LINAGE now stop at compile with the old `not supported: A has the picture ...` (guide section and compatibility tables); programs with DECIMAL-POINT IS COMMA and an external floating-point item with an actual point now stop at compile with `not yet: A is an external floating-point item with an actual decimal point, and the program has DECIMAL-POINT IS COMMA: no page tells whether its point byte is a comma (HRLHLHPDF40G)` (assumed point runs); Java external-to-COMP-1 overflow now stops with the run message instead of Infinity; refusal labels of COMP-1/2 values use plain decimal.
Open: slice 1b (INSPECT/SORT/MERGE keys/ItemKind) and slice 2 numeric use remain later tasks; formal picture in a call prototype has no program (claim removed from MFL-054/design).

## Result after code return 2 (commit 05411d8c2)
- `lower.rs:3298` comma_point check is gated on `rules.surroundings == MicroFocus`; IBM and GnuCOBOL with DECIMAL-POINT IS COMMA and an actual-point picture now refuse with the old `not supported: A has the picture +9,9(3)E+99` (XEF-076 IBM, XEF-077 GC; check test checks IBM and GC too).
- `crates/cobaltite-semantics/src/types.rs::integer()` reverted to the original message `A is floating point, but has to be an integer`; plain check keeps it (assertion in check_and_graph_external_float_slice1a on PERFORM A TIMES), while run/compile/java refuse through IR number_of/integer_of (XEF-062..069). Claim on types.rs removed; check/lint mapping unchanged (slice 1b).
- Design lines 30, step 4 and the Refusals row no longer list START WITH SIZE under the has-picture refusal; files.rs:2167 keeps its existing HRLHLHPDFC05 not-elementary-integer refusal first. Design semantics section and audit row updated; guide/compatibility en/zh/ja say the comma-point refusal is Micro Focus only and IBM/GnuCOBOL keep their picture refusal.
- Tests: check_and_graph_external_float_slice1a ok including the plain check text, IBM/GC comma checks; external_float_refusals 77 cases ok; floating_moves and guide tests ok; precheck of 05411d8c2 against b5ad29a49 ok (797 s): commit/text/check/clippy/rules 46/results 52446 programs no new Changed-results/tests 345 s (arithmetic_cases 21, lib ir 24, java 10, runtime 294, semantics 45); logs renewed; proof whole with cause line for the second return.
Affected: unchanged from return 1; IBM and GnuCOBOL keep their old picture refusal with DECIMAL-POINT IS COMMA, and plain check keeps its old "is floating point, but has to be an integer" text for external float in integer contexts.
Open: slice 1b and slice 2 as before; formal call prototype has no program.

## Result after unit test (05411d8c2)
Unit loop on 05411d8c2, pool i-0093/i-0b8 and local docs/rules: distinct logs added in selfcheck/T1146-logs: unit-precheck.log (full precheck vs d1f24ca23, 1171 s, ok: commit/text/check/clippy/rules 46/results 52446 programs 1441 changed no new Changed-results/tests 687 s: arithmetic_cases 21, description 109, interp 2, ir 24, java 10, llvm 2, native 0, runtime 294, semantics 45), unit-tests.log (pool: check_and_graph_external_float_slice1a, external_float_refusals 77, floating_moves, the_guide_on_floating_moves_hrlhlhpdfa02, the_guide_on_external_floating 5 passed 22.92 s; data_cases 1 passed 132.31 s incl DAT-151..153), unit-docs.log (design_cases 5, docs_contents 3, manual_pages 3), unit-rules.log (27 binaries 426 passed). First precheck attempt on i-0508 was lost when the Spot machine went away at results step (exit 75); rerun on i-0093 ok. No code change in unit loop.
Affected: none new; same as return 2.
Open: slice 1b and slice 2 as before; formal call prototype has no program.

## Notes for others
- Design defect found during coding: `design/cases/mf-move-floating.tsv` MFL-051 expects `MOVE A(2:3)` (A bytes ` 1.250E 02`, refmod text `1.2`) to PIC 9(4) to give `0012` at status 0. Under HRLHLHPDFA02 an elementary alphanumeric MOVE to a number treats the characters as an unsigned numeric integer; `1.2` is not one, and existing NUM-220 pins the same MOVE of `1.5` as stopping with error 163 (both run/compiled and Java differ in wording). The program in floating_moves.txt shows `[ 1.250E 02]`, `1.2` and then stops with error 163; row expected text needs a design correction (or a different receiver; no page gives 0012).
- Design submitted at gate (0de805880 on t1146); design review follows.
- Claims left empty for the study; slice 1 owner to claim the touched paths (running tasks T1145/T1202, T1268, T1188/T0007 touch some of them).
- 2026-12-31 14:20 pm: T1146 unit PASSED; ready to merge into next.
