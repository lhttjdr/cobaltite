---
id: T0269
title: "Audit: COPY REPLACING partial words, section-start statements, MOVE/EVALUATE subject forms, LINKAGE without caller"
owner: runtime-engineer
priority: high
size: XS
estimate_h: 0.3
actual_min: 6
progress: 100
state: merged
worktree: none (read-only on main)
branch: none
depends: []
claims: []
evidence: []
updated: 2026-12-23
---

## Brief

Read-only audit of main. For each item say whether Cobaltite has the defect, with file:line and a concrete failing program (a few lines of COBOL), and what the manual says (page IDs) where behaviour is in question:
1. COPY ... REPLACING ==(TAG)== BY ==X== where the copybook writes (TAG)-ERR-NO, i.e. the parenthesised-tag partial-word convention. Does the preprocessor replace it (giving X-ERR-NO), for MF and IBM dialects? What do the MF and IBM manuals say (pseudo-text matching, separators, LEADING/TRAILING)? cobc -std=mf/-std=ibm may be run locally as evidence for GC only.
2. A SECTION with statements before its first paragraph, or with no paragraphs at all: are those statements kept in the IR, CFG/DFD JSON, interpreter, Java and native, and does PERFORM of the section run them?
3. MOVE of an identifier (not a literal) TO several items: handled everywhere (IR, data-flow JSON)?
4. EVALUATE x WHEN <single data-name>: compared for equality with the subject, not treated as a condition (unless it is a condition-name and the subject is TRUE/FALSE)?
5. PROCEDURE DIVISION USING A run as the main program (no caller): what happens, and what do the manuals say?
Write the result into Result; no code changes, no commits.

## Time

- 2026-12-23 05:33 → 05:39 runtime-engineer (6 min)

## Log

- 2026-12-23 pm: created from a user-shown list of defects found in another tool; dispatched.
- 2026-12-23 05:33 started; read-only on main, no cargo.
- 2026-12-23 05:34 item 1: replacing.rs text-word splitting is dialect-independent; MF test exists (issues.rs:499); IBM LR 6.4 pp. 693-694 read (rule "(TAG)", Example 3); cobc 3.2 -std=mf/ibm/default all give X-ERR-NO (scratch program, `0012 ABC`).
- 2026-12-23 05:35 item 2: grammar Cobol.kg:4145 (sentences before paragraphs), IR statements.rs:289-342, flow.rs:566-583, graph lib.rs:303-307, Java procedures.rs:167-189 all keep them; tests found (graph.rs:519, interp options.rs:76, micro_focus.rs:2969, java micro_focus.rs:908).
- 2026-12-23 05:36 item 3: IR statements.rs:558-628 / 878-955, interp lib.rs:1275-1333, llvm emit.rs:1732-1749, uses.rs:662-663; IBM LR 6.4 p. 401 rule matches.
- 2026-12-23 05:37 item 4: conditions.rs:324-391 (is_value, line 367 Relation::Equal); NIST NC225A 63/0 in GC/IBM/ISO1985 tsv; IBM LR 6.4 pp. 340-342.
- 2026-12-23 05:38 item 5: interp lib.rs:244-252 + area_of lib.rs:658-666, ir calls.rs:145-161, llvm emit.rs:506-517 and 1427-1445, java calls.rs:236-247; cobc 3.2 measured; IBM PG 6.4 p. 576.

## Result

No defect found in any of the five items. Two test gaps (items 1 and 4) worth a small follow-up; none needed for correctness.

1. **COPY REPLACING ==(TAG)== on (TAG)-ERR-NO: no defect.**
   - The text-word splitter `non_blank_program_text` (crates/cobaltite-parser/src/preprocessing/replacing.rs:280-338) has no dialect gate: `(` and `)` are separators, so `(TAG)` is three text-words that pseudo-text matches; the hyphen after `)` starts the next word, so `X` + `-ERR-NO` joins into `X-ERR-NO`.
   - Tests: `micro_focus_replaces_parts_of_words_between_separators` (crates/cobaltite-parser/tests/issues.rs:499; `(TAG)-WEEK`, `(AB1234)-NAME`, `DZACAG1-(AX1090)-PGM`, fixed and free format); `:TAG:` in `issue_66_and_54_replacing` (issues.rs:429) and `placeholder_paragraph_names` (issues.rs:469); CFG text of `MOVE 1 TO (TAG)-WEEK` in apps/cobaltite-cli/tests/graph.rs:358.
   - MF: HRLHLHCOMP02 (COPY, partial word in parentheses or colons), HRLHLHEXAM07, "Separators" of the LR.
   - IBM: Enterprise COBOL 6.4 LR (SC27-8713-03) pp. 693-694: "parenthesis can also be used as delimiters, as in (TAG)"; Example 3 (":TAG:" and "(TAG)" are the only valid delimiters); Example 4 `==(01)==`. LEADING/TRAILING partial-word-1 is one text word (p. 690ff).
   - GnuCOBOL 3.2 measured (`-std=mf`, `-std=ibm`, default): `(TAG)-ERR-NO` and `:TAG:-MSG` with REPLACING ==(TAG)== / ==:TAG:== BY ==X== give X-ERR-NO / X-MSG.
   - Gap: no test runs it under the IBM dialect, and docs/compatibility.md:1143-1150 cite only the MF example. Fix size XS: one IBM-dialect check in issues.rs citing IBM LR 6.4 p. 694, one doc sentence (en/zh/ja).

2. **Statements before the first paragraph of a SECTION, or a section without paragraphs: no defect.**
   - Grammar: `section` takes `(sentence)+` before `(paragraph)*` (crates/cobaltite-grammars/kg/Cobol.kg:4145-4155; MF HRLHLHPDF601/602).
   - IR: `contents` lowers the section's sentences into its own procedure block before its paragraphs; PERFORM jumps to `starts[i]` (crates/cobaltite-ir/src/statements.rs:289-342). Interpreter and native run that IR.
   - CFG/DFD: flow.rs `contents` runs the sentences before the paragraphs (crates/cobaltite-semantics/src/flow.rs:566-583); graph ids put them in the section, `statement:PROG/SECTION/#n` (crates/cobaltite-graph/src/lib.rs:303-307), tested at apps/cobaltite-cli/tests/graph.rs:519 (`statement:MAIN/FIRST-SECTION/#1`).
   - Java: `add_unit` makes a unit of the section's own sentences (crates/cobaltite-java/src/procedures.rs:167-189).
   - Tests: section without paragraphs performed, crates/cobaltite-interp/tests/options.rs:76; MF sections with leading statements, cobaltite-interp/tests/micro_focus.rs:2969, cobaltite-java/tests/micro_focus.rs:908.

3. **MOVE identifier TO several receivers: no defect.**
   - Grammar `sending: identifier ... TO (identifier)+` (Cobol.kg:6558-6561); IR `move_statement` (crates/cobaltite-ir/src/statements.rs:558-628) and `move_to` (878-955) build one `Operation::Move { from, to: Vec<Place> }`.
   - Sender evaluated once: interpreter copies it before the first store (crates/cobaltite-interp/src/lib.rs:1281-1287); each receiver's range is computed just before its store (lib.rs:1305-1306); native the same via `cbl_move_from` then `cbl_move_to` per target (crates/cobaltite-llvm/src/emit.rs:1732-1749). Matches IBM LR 6.4 p. 401 (sender evaluated once; each receiver immediately before its move) and MF HRLHLHPDFA02.
   - Overlap of sender with a receiver in the same record when the Move must be split is refused (statements.rs:944-950). Java refuses `MOVE T(I) TO I B` ("setting I can change what is moved"), test crates/cobaltite-java/tests/nested_and_shared.rs:155.
   - Data flow: uses.rs maps `moveStatement/sending` to Read and each receiving `identifier` to Write (crates/cobaltite-semantics/src/uses.rs:662-663), so every receiver gets a definition. Run by apps/cobaltite-cli/tests/compile/undefined-accept-ibm.cbl:27 (`MOVE R TO W V`).

4. **EVALUATE x WHEN data-name: no defect.**
   - crates/cobaltite-ir/src/conditions.rs:324-341: a subject that parses as a bare `conditionNameCondition` but is not a condition-name or switch is a value (`is_value`). conditions.rs:367: an object that is such a bare name is compared with `Relation::Equal`; `NOT name` with NotEqual (368-370). A real condition-name object goes to `is(...)`, which with a value subject is refused ("a condition cannot be compared with a value", line 349); with TRUE/FALSE subject it is the truth comparison.
   - Matches IBM LR 6.4 pp. 340-342 (identifier-3 object gets the value and class of the item; values compared for equality, truth values for identity) and MF HRLHLHPDF903.
   - Evidence it runs: NIST NC225A (`EVALUATE WRK-XN-00001-1 WHEN WRK-XN-00001-2`, lines 433-434) is `ended 63 0 0 0` in apps/cobaltite-cli/tests/nist/{GC,IBM,ISO1985}.tsv.
   - Gap: no unit test of its own in cobaltite-interp naming HRLHLHPDF903 (only NIST and pointer tests). Fix size XS if wanted.

5. **PROCEDURE DIVISION USING A as the main program: no defect; refused at the use of A.**
   - `cobaltite run` starts it. A has storage only from `parm`/`parameters` of `--input` or COMMAND-LINE-LINKAGE (crates/cobaltite-interp/src/described.rs:260-291). Using A without storage fails with "A is used, but the program was called without it" (crates/cobaltite-interp/src/lib.rs:658-666, crates/cobaltite-runtime/src/statements.rs:416). Statements before the first use have run; this is the documented rule of docs/input.md:63 ("using a parameter is an error").
   - MF NOPARAMCOUNTCHECK: refused before the run starts when parameters get no storage (crates/cobaltite-ir/src/calls.rs:145-161, called at interp lib.rs:248-252); native refuses NOPARAMCOUNTCHECK with parameters at compile time (crates/cobaltite-llvm/src/emit.rs:509-517); native missing parameter at use: `cbl_missing_parameter` (emit.rs:1427-1445, crates/cobaltite-native/src/lib.rs:941). RETURNING in the main program is refused (interp lib.rs:244-247, emit.rs:506-508).
   - Java: the first program with USING still gets `main` (crates/cobaltite-java/src/calls.rs:236-247); NOPARAMCOUNTCHECK with parameters refused (crates/cobaltite-java/src/lib.rs:351-358).
   - Tests: crates/cobaltite-interp/tests/described.rs:142 (main program USING P, no `parameters`, DISPLAY P → the message).
   - Manuals: MF PARAMCOUNTCHECK (HRCDRHCDIR51): the default, allows fewer parameters and a main program with a LINKAGE SECTION; COMMAND-LINE-LINKAGE (GUID-5C6BEF2F, HRRTRHRTCF05). IBM PG 6.4 (SC27-8714-03) p. 576 "Accessing main program parameters under z/OS": the main program gets the PARM string with a halfword length, which `parm` of the description models.
   - GnuCOBOL 3.2 measured: `cobc -x` (default, -std=mf, -std=ibm) refuses at compile time ("executable program requested but PROCEDURE/ENTRY has USING clause"); as a module via `cobcrun` it prints START and then dies ("attempt to reference invalid memory address") at `DISPLAY A`. Cobaltite's refusal at the use is the safe side of both.

## Notes for others
- 2026-12-23 05:39 pm: closed: no defect in any item; two test gaps -> T0272.
