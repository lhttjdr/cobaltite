---
id: T1276
title: "Micro Focus, level 01 with a longer redefinition: run has X'00' behind the first description where DEFAULTBYTE asks for spaces"
short: "Micro Focus：较长的重定义尾部填成 X"00" 而不是空格"
state: doing
priority: high
size: S
estimate_h: 2
actual_min: 214
sprint: 306
depends: [T1257]
claims: []
progress: 90
updated: 2026-12-31 20:42
kind: code
phases: [study, design, code, unit]
---

## Brief

SHS-150 in design/shared-storage.md (t1257-java edba63e37). run gives X'00', compiled only read. Which bytes does the page name for storage behind the first description?

## Time

- 2026-12-31 13:17 → 13:26 task-investigator (9 min)
- 2026-12-31 13:28 → 13:38 feasibility-checker (10 min)
- 2026-12-31 13:39 → 14:01 internal-designer (22 min)
- 2026-12-31 14:15 → 14:41 internal-designer (26 min)
- 2026-12-31 14:41 → 14:47 internal-designer (6 min)
- 2026-12-31 18:17 → 2026-12-31 19:38 runtime-engineer (81 min)
- 2026-12-31 19:42 → 2026-12-31 20:42 runtime-engineer (60 min)

## Log

- 2026-12-31 13:26 task-investigator: Study written (studies/T1276.md, 81 lines); pages HRCDRHCDIR2L (VC 11.0 ja etc.) and cyadir read; root `crates/cobaltite-ir/src/lower.rs:2162-2164` `cleared()` fills only `layout.total()`, `extents` at 1965-1969 has the reserved size; `run` and compiled reproduced `zeros` for `a.cbl`, `f.cbl`, `g.cbl`, `DEFAULTBYTE 0/64/65`; NOBOUND `h.cbl`, parameter `k.cbl`, inner group `e.cbl`, `n2.cbl` tried; Java state after T1257 read (existing binary predates it). Decisions D1-D5, open point A7 `first_of_external`. Study submitted at gate; 20% (loop 0).
- 2026-12-31 18:38 runtime-engineer: main (delivery 306, 928382ae6) merged into t1276: dbd3461b0 (one conflict, SHS rows, union kept). Code written: ir/places.rs (moved from java data.rs/markup.rs), ir/behind.rs, Block.debugging; 34 cases, guide BEHIND en/zh/ja, compatibility row. First run 31 of 34. Three rows of the design were not as the program is: SHS-177 Java refuses RM/COBOL; SHS-183 the ODO table itself does not slide, so X"00" (all three ways) and a second program with ODOSLIDE added; SHS-186 bit VALUE in a redefinition is refused by delivery 306 (forbidden.rs), so the bit spans fell away. Rows and design corrected, design-reviewer has to read them. Machine i-07c2677050b3d7e4c did not answer, disks of the other three 93-100 % full; now on i-04903a733a23e9725.
- 2026-12-31 18:46 runtime-engineer: Finding against decision D2: cobc 3.2 has X"00" behind the first description with -std=default, mf, acu, rm and ibm, though data without a VALUE is spaces (design/probes/shared-storage/behind-3.2.txt). For GC rules a measurement counts (rules/evidence.md), so the fill leaves GnuCOBOL out in run and compiled, and Java (spaces since T1257) goes to X"00" too; rows 178-180, 184, 186, 190, guide and design corrected. Design-reviewer has to read it. Beside it: cobc -std=mf ignores a VALUE in a redefinition, run and Java with GC+MF take it (not touched).
- 2026-12-31 19:38 runtime-engineer: code 43d3d80ab, guide a01c878b6; precheck of a01c878b6 against 928382ae6 ok (7 steps); suites 18 binaries green; controls in one build; progress 85 % (code handed over; reviews of design changes and code are left).
- 2026-12-31 19:42 design-reviewer-c: what the code did beyond d29772f84, read at a01c878b6: RETURN design.
  - Right: GnuCOBOL left out (behind-3.2.txt, five -std; same test in lower.rs and areas.rs); SHS-177; SHS-183 (E begins at G, so CNT does not move it; the sliding one needs ODOSLIDE); SHS-181-debug; 181-three, 189-own, 190-param (controls.log: each the only red one, or one of the red ones, for its condition).
  - (1) wrong result, kind `claim`/`when`: "only Micro Focus has bits, and it refuses each VALUE in a redefinition" is not so. `is_for` (crates/cobaltite-semantics/src/forbidden.rs:40) leaves out `$SET ACU` and the data of classes and objects. `given` has no bits any more and behind.rs fills after put_bit_values, so the bits are overwritten. Program: `$SET ACU`, 01 A PIC X(4) VALUE, 01 R REDEFINES A with R1 PIC X(4), B PIC 1(8) USAGE BIT VALUE B"10101010", R3 PIC X(2); the main binary of 2026-12-30 shows AA (tried); on the branch it would be X"20" (by reading, not run). Bring the bit spans back (as passed in f35256c03), with that program as a case and one for the data of a class, or the reason why it cannot be there.
  - (2) open point (b), kind `told`: spaces are right by the page (HRCDRHCDIR2L: each undefined byte), no `defect`. But the guide (en, zh, ja) and design say that X"00" stays where a subscript can reach, and with E(I) only in DISPLAY AT or ACCEPT AT it does not (main shows zeros, tried). Say it there and add a row with a case, java no.
  - (3) kind `claim`: selfcheck/T1276-matrix.tsv still has the old answers: bit VALUE "XAA stays" (lines 110 to 112), SHS-183 "is_checked, fills" for the ODO table itself, SHS-177 Java without the refusal; no cells for ODOSLIDE, ACU, class data and screen statements.
  - Outside the task: D1 (X"00" where a subscript reaches) has no page (study, line 16) and is against the words of HRCDRHCDIR2L; it only kept what the storage had. The PM decides whether it goes; then (2) falls away.
- 2026-12-31 20:42 runtime-engineer: return done, D1 withdrawn: fd1b8bb52 (code, rows, design), 3f67f81cc (guide, COMP-6); main cfbcded96 merged. precheck of 3f67f81cc ok; suites 16 binaries green; three_ways of the task's files 306 programs, 1 differs in its message only (listed in messages.tsv, in a test of starting_values.rs which the task did not change; which one was not looked up).
- 2026-12-31 20:44 design-reviewer-c: design at 3f67f81cc: RETURN, for the COMP-6"1" rule alone.
  - Right: D1 withdrawn; the three points of 19:42 are answered (186-acu and 186-class, 181-screen, matrix); cleared fills to extents and VALUE and bits go over it.
  - (1) kind `control`, new in this round: a table in the redefinition. The loop in `cleared` (lower.rs:2268-2279) compares only the first occurrence with the end of what is redefined, and then leaves out all. 01 A PIC X(4), 01 R REDEFINES A, 05 T OCCURS 3, 10 C PIC 9(14) COMP-6: null bytes at 1, 8, 15; the first is in A, so 8 and 15 get spaces (by reading). The main binary has X"00" there (tried), so the branch makes it worse. Decide by each address of `everywhere`; add the case.
  - (2) kind `reader`: `null_bytes_of` (lower.rs:2178) answers the same question and still leaves out every redefinition, so an EXTERNAL record (and what else asks it) has no null byte there. One function for both, a row for EXTERNAL.
  - (3) kind `claim`: the page is cut. It says the padding byte is "included in any redefinition of group fields which contain the converted field": that is about redefining a group which has the item, not an item in a redefinition. X"00" here rests on its other sentence, "pads the space with a byte containing a zero", said of any COMP-6 item; that it holds in a redefinition behind the first description is ours. Design, comment, SHS-185 and guide (en, zh, ja) say it so.
  - (4) small, kind `told`: matrix lines 212 to 226 still name the post-pass, and `none` for CHARSET"EBCDIC", which shs-171-ebcdic answers.
  - Left open, right: EXTERNAL (only Micro Focus takes a longer redefinition there, lower.rs:2154, and has the byte); the record area of a file (HRCDRHCDIR2L is for the Working-Storage Section, HRLHLHCPRO01U052 for Micro Focus alone). Name RM/COBOL there in the design as not settled.

## Result

Commits on t1276: dbd3461b0, 43d3d80ab, a01c878b6 (first hand-over), 88c2d57e6 (merge of main cfbcded96), fd1b8bb52, 3f67f81cc.

- Code: `cleared` (cobaltite-ir lower.rs) fills a record of data as far as its longest description; GnuCOBOL not (cobc 3.2). VALUE and bits are put over it as in any record. Java copies the storage and lost its own rule. behind.rs, places.rs and Block.debugging are gone; Java's scan is as on main.
- Without exception for a subscript (D1 withdrawn), a sliding table or a statement for the screen.
- COMP-6"1": the null byte is there in a redefinition too, behind what is redefined, at level 01 and in a group (compatibility-guide-32). In a group that corrects main as well.
- 49 cases for SHS-150, 171 to 190: with ACU, class, object, method, function, LOCAL-STORAGE, INIT-BY-TYPE, EBCDIC, EXTERNAL, screen. Matrix renewed. Each condition of the change has a case which turns red without it.
- Java refuses, as before: RM/COBOL, EBCDIC data, functions of the user, the screen, bits (compiled programs too), a place behind an OCCURS DEPENDING ON.

Open: cobc 3.2 -std=mf ignores a VALUE in a redefinition; run and Java with GC+MF take it. EXTERNAL records under rules with spaces (D3) and the record area of a file under them have X"00", not looked into.

Study: studies/T1276.md. No product code changed.
- 2026-12-31 13:26 pm: study PM decisions: D1 NOBOUND keeps X"00"; D2 all rule sets by run.data-without-value; D3 EXTERNAL open point out of T1276; D4 guide row wording as studied; D5 rows SHS 171-190 registered.
- 2026-12-31 13:38 feasibility-checker: base worktree t1276 bf24e61ef (product identical to local main 45881a6e7, 7 ledger-only commits ahead). Proved by reading + main binary trials: A1 (cleared 2164 fills layout.total; extents 1965-1969), A2 (fill extent for Own data records), A4 (emit embeds p.memory; no native fill), A6 (order cleared then initial_values, 879-881; GC+MF VALUE behind test), A7 (first_of_external 2108-2119 MF only; RM/GC surroundings), A8 (raw Byte in run.rs:362-368 and areas.rs:846). A3 corrected: memory is assembled at lower.rs:976 after blocks are lowered (909), so cleared()/initial_values() can move below statements; NOBOUND reaching already in semantics `leaves_its_table` + `self.program.uses` (Use.program holds nested uses), no new helper needed. Caveats design must handle: Java `find_reaching` needs IR Within.reach==Record, while `leaves_its_table` is also true where `is_checked` (slides Some for ODO with bytes after, or is_bits) and for non-literal arithmetic subscripts folded to a literal; replicate `slides`/`is_bits` in the detector or scan blocks via `unknown::places`/`end_places`. A5: ir.memory readers are areas.rs 777/794/867, data.rs 1258, assigned.rs 118, pointers.rs 595; existing `starting_values behind*` 3/3 pass in pool (17.9 s, i-0093dd7053ef96046 baseline), numeric item in tail follows new bytes as a normal MF record (needs case). Nested GLOBAL NOBOUND trial gives ZERO (main binary); level 77 trial ZERO, layout R=6. Size: 1.5 h tight, 2 h realistic. Verdict PASS.
- 2026-12-31 13:39 internal-designer: cannot begin design: selfcheck/T1276-points.md is missing (task-work: ask the PM for it and do not begin; gate.py proof refuses a design without P1.. lines). Also gates.tsv has no `pass study` for T1276 (only submit 13:26 and 13:38). Blocked on PM.
- 2026-12-31 14:01 internal-designer: PM fixed study pass and points; points bullets normalized to lines starting P# for gate.py proof (content unchanged). Design a3cc4c21d on t1276 (base origin/main a6219fb66, merged --ff-only; product same as bf24e61ef): design/shared-storage.md new section "The bytes behind the first description in run and compiled programs" + slice 9; design/cases/shared-storage.tsv SHS-150 updated (state ok) and SHS-171..190 added; matrix selfcheck/T1276-matrix.tsv 193 lines; proof selfcheck/T1276-design.tsv 45 lines, gate.py proof whole; rule-against-rows log selfcheck/T1276-logs/rule-against-rows.log 22 row programs tried today + 7 controls. Design uses post-pass after all programs lowered with note_reaching hook in placed/whole_table mirroring Java find_reaching via shared cobaltite_ir::reaches_record (no sem leaves_its_table), recorded values spans; cleared/initial_values stay at 879-880. Rows need call_cases harness to pass --rules for non-called cases (GC+MF/ACU/RM rows). Submitted design at gate; progress 50% (design loop handed over).
- 2026-12-31 14:41 internal-designer: design return 7 findings addressed in design f35256c03 on t1276: (1) bit_spans recorded in put_bit_values before take, skipped by fill; SHS-186-bit case/control; (2) shared IR places module ported from Java data.rs:203-422 and markup helpers, Java wrappers + find_reaching + IR post-pass use it; shares reaches_record; Block.debugging flags debug section blocks and debug() start/back, shared scan skips them so run debugs=true and Java debugs=false see same places; shs-181-debug case; (3) real searches fixed (apps/cobaltite-cli/src, cobaltite-lint, cobaltite-graph; design/files.md:126 checked, mf-names/names-in-items none); log rewritten 32 row trials + 6 controls + Java/compiled trials, no truncation; (4) guide new BEHIND program/output named in design, test updates in arithmetic_cases the_guide_on_other_results destructuring+all and data_cases shows_as_the_page, old clause kept; (5) post-pass mechanics: written spans of values, bit_spans, fill_byte, inverse places out<->Lowerer, fill inside errors.is_empty before Ok, owner mapping Outer/External/OuterParameter, reaches_record before insert; (6) added cases/rows SHS-150 called param, SHS-181 debug, SHS-182 lit/const/add (E(1+1) stays Binary and reaches; E(1)/E(K) fill), SHS-185 num/txt/ptr, SHS-186 bit, SHS-188 called/IS INITIAL/CANCEL; matrix 241 lines; (7) Java trials normal record numeric '  ' is not a number vs run X2020 (common told error 163, COBRT163), pointer 538976288L, text "", tail old nArea \\000\\000; docs tests design_cases/docs_contents/manual_pages pass (11/11); proof whole; resubmitted design at gate (returns=1); progress 55%.
- 2026-12-31 14:47 internal-designer: round-2 return fixed in design d29772f84 on t1276: one placement for BEHIND (after MINUSES text block / UAR022 sentence, before the "The first value of an index-name" heading in en/zh/ja; code block 27, text block 28, IBM/GC sentence after; destructuring behind_first,_ before first); escaped NUL in pointer trial text fixed; cause line added in selfcheck/T1276-design.tsv; docs tests 11/11 pass (design_cases 5, docs_contents 3, manual_pages 3); proof whole; resubmitted design at gate (returns=2); progress 58%.
- 2026-12-31 17:01 pm: design passed (d29772f84); the code is new work of the next sprint and waits for the push of delivery 306, which changes the same places (T1287, shared storage).
