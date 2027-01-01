---
id: T1340
title: "Micro Focus: an item of LOCAL-STORAGE without VALUE is shown as blanks without a word"
short: "Micro Focus：LOCAL-STORAGE 项未赋值就使用时悄悄当成空格"
state: running
updated: 2027-01-01 11:48
priority: high
size: L
estimate_h: 4
owner: internal-designer
worktree: koopa-rs-t1340
branch:
parent: T1047
depends: [T1228]
after: [T1228]
claims:
  - crates/cobaltite-runtime/src/undefined.rs
  - crates/cobaltite-native/src/undefined.rs
  - crates/cobaltite-ir/src/undefined.rs
  - crates/cobaltite-ir/src/lower.rs
  - crates/cobaltite-java/src/
  - crates/cobaltite-rules/unspecified/
  - docs/unspecified-inventory.tsv
  - docs/unspecified-behaviour.md
  - docs/zh/unspecified-behaviour.md
  - docs/ja/unspecified-behaviour.md
progress: 0
batch: -
kind: code
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

Root 2 of studies/T1047.md (assumption A9), for programs; no function is needed. The value is "undefined" by the page; `run` and Java print blanks and end with 0. The marks exist; a new point is needed. **UCA083 is taken on main, the next free code is to be looked up.** Run, compiled and Java. Programs which run today stop by default: Affected and the guide are the larger part.

- **Rows:** MUF-157 and rows for programs (table chosen by the design).
- **Pages:** HRLHLHPDF306, HRLHLHCPRO01U052 (ED 7.0 en); hii1742953030835, oph1742953037165 (VC 12.0 en)
- **Left out:** LOCAL-STORAGE in a function: T1344. T1228 and T1273 (doing) work on marks: the study says who goes first. Other dialects with LOCAL-STORAGE: told, not built, unless the same place decides it. Confirm the trial with a current binary first.
- Ground: main after delivery 308. Guide in three languages.

## Log

- 2027-01-01 03:51 pm: study passed for a first slice of 4 h. D1 turned round: go on and be told (as P16 of T1228), no refusal; UDT080 and D3 go. Slice: MF, run and compiled, LOCAL-STORAGE bytes without VALUE marked at each activation; Java not yet; no methods. The design measures the run time (308 was held up by 6 to 14 %). Java, methods and DAT002/DAT003 for groups: later, only if wanted

- 2026-12-31 22:08 task-investigator: study written, `studies/T1340.md`; trials confirmed on the binary of 12-31 21:52 (run, Java); compiled not tried; no web search (no browser). New estimate 15 h in four slices, not 4 h.
- 2027-01-01 03:51 feasibility-checker: study checked (studies/T1340.md, Checked; points written): PASS for slice 1 (3-4 h after T1228: MF programs, run and compiled, warning run.data.undefined-bytes, bytes unchanged) if D1 becomes a warning; with refuse no 4 h slice. Zoned/packed already stop today; DAT003 already tells direct uses. PM to decide D1.
- 2027-01-01 10:52 internal-designer: design in t1340 at 0850b6acee, based on delivery 311 tip 12c03f7067 (T1228 is joined there): `design/mf-local-storage.md`, rows LCS-001 to 036, `design/unknown-contents.md`; selfcheck/T1340-design.tsv `whole`, T1340-matrix.tsv, T1340-guide.md (en, zh, ja), logs: sweep 149 of 149 run and compiled, counts.log, guide-example.log, existing-tests.log (84 test binaries, 0 failed), speed.log (max +3.8 %, nothing without the section); the prototype is 12c03f7067 + trial.patch. Design prose: the run structure is the precomputed `Program::unset_uses` with `is_quiet_for` in the block loop; `take` tells and consumes `unset`, so a MOVE does not hand it to its receiver, while `kept`/`carry`/`reorder` keep it for KeptMarks and SORT. Case LCS-036 added for a MOVE in a program with other marks (HOSTFD). This hand-over was returned by design-reviewer (Log 11:07).

- 2027-01-01 11:07 design-reviewer: RETURN design (chain: gate.py return). Findings, most severe first: (1) told: ProgramMeta gains `unset` (postcard in @meta) and native gains `cbl_used_unset`/`cbl_sets`/`cbl_passed_on`; `cobaltite_native::VERSION` (meta.rs:12, 60) must go up and the assert at native/src/lib.rs:3399 changes; design Parts and trial.patch omit it, so old compiled programs would be deserialized wrongly; @meta also changes for every program (ws.ll identical compares MUT=off/on of the same patched build, not main), so 'the same code' is instructions only. (2) question/when: matrix lacks the state dimension 'program with other marks (has_tracked)'; only LCS-036 tests it. Code splits on it (is_quiet only has_only_unset; compiled check_used/takes_unset two branches; without_filled !has_tracked): in a program with HOSTFD/READ, STRING INTO an unset LOCAL-STORAGE item is in uses, so the warning is told at the STRING and consumes the item's mark (later DISPLAY of the rest is silent); UNSTRING INTO a plain unset item warns at the UNSTRING; Decision 'STRING INTO is no use' vs Parts 'in a program with no other marks' contradict; no row. (3) claim: set_at_first prose counts 'INITIALIZE to a whole item' as stored; INITIALIZE leaves FILLER (HRLHLHPDF90B) and only its pieces count (prototype adds pieces only); the text would silence FILLER after a first-statement INITIALIZE, against LCS-011. (4) claim/evidence: trial.patch (named the prototype) implements take=kept incl. Cause::Unset and carry moves unset to the receiver via mark_unset, so a MOVE in a tracked-mark program does not tell the sender and marks the receiver; design and move-carried.log/LCS-036 need take tells+consumes and no unset handoff - a later build not in trial.patch; update the patch or name the log's build. (5) question/reader: matrix cell 'number | subscript | LCS-009' is wrong; LCS-009 and sweep n-subscript only cover a subscript in a branch not taken; no row tests an unset item actually evaluated as a subscript (e.g. DISPLAY E(C) / MOVE x TO E(C)), which must be told. (6) told/claim: selfcheck refusal line says remedies VALUE, MOVE, INITIALIZE WITH FILLER were tried in guide-example.log, but that log has no MOVE SPACES TO LINE-OUT (TOTINI uses INITIALIZE LINE-OUT WITH FILLER and INITIALIZE COUNTER; the MOVE is only sweep g-all-spaces); LCS-035 says 'told once' but TOTALS logs two warnings (LINE-OUT, COUNTER); existing-tests.log has 84 test binaries (84 test result summaries), not 88; guide draft cites T1340-logs/results.log (does not exist) and puts ledger path T1340-logs/speed.log in docs prose. (7) told: EXTERNAL records are also left out (global_storage and unset() drop external), but guide 'Not looked at' and Decisions list only GLOBAL and address-taken; add EXTERNAL. (8) question: untried receivers: LINAGE items (page_uses) in LCS-026 missing; SORT-RETURN missing; EXEC CICS ... INTO and INVOKE only 'read, not tried' (matrix reason 'ask for the bytes where they take them' does not hold for INVOKE BY REFERENCE); RETURNING of a failed CALL (ON EXCEPTION) not in LCS-018 though design keeps its mark. (9) words/codability: other-results.md top table has 4 columns, the draft row has 3; quoted warning omits ' (reached 1 times)' that the output prints; reader line 'is_watched ... asked by ir, interp, llvm/native and runtime only' is inaccurate (Java calls is_watched/carries; safe only because translate_into clears unset); LCS-006/Decision 'byte of DEFAULTBYTE' for 8225 is Cobaltite's first byte, spaces; unknown-contents Cases line lacks cases/mf-local-storage.tsv; given list is built before describe_debugging/describe_screens values; +5.1 % variant has no log.
- 2027-01-01 11:47 internal-designer: design returned by design-reviewer (Log 11:07), corrected in 50ae681c74 on t1340 (after 0850b6acee). (1) VERSION: ProgramMeta::unset in @meta, Meta::VERSION 60 to 61, check_meta_version and old_meta_version_is_refused, emit writes meta.version; old compiled programs refused; @meta changes for every program, instructions unchanged. (2) has_tracked dimension in matrix and LCS-037: in a program with other marks (HOSTFD) STRING/UNSTRING receivers are filled (unset_filled, check_without_unset, cbl_used_marks); h-string-first tells nothing at STRING, h-string-all tells the rest once, h-unstring nothing; r-string-accept still stops at STRING for the ACCEPT mark. (3) set_at_first prose: MOVE to a whole item and the pieces of INITIALIZE; q-initialize tells G, q-initialize-filler nothing. (4) trial.patch regenerated from the final tree, with take consuming unset before kept and its comment; kept/carry/reorder keep unset for KeptMarks and SORT; move-carried.log: U told once, V and W not. (5) subscript evaluated: n-subscript-display, n-subscript-move, h-subscript; LCS-038. (6) refusal line remedies TOTVAL, TOTINI, TOTMOVE in guide-example.log; LCS-035 two warnings; existing-tests.log 84 test binaries; guide has the code block, the warning with `(reached 1 times)`, no ledger paths; unknown-contents Cases link; other-results row four columns. (7) EXTERNAL in the section refused (HRLHLHPDF402, external-refused.log), design and guide say so. (8) f-linage tells LG, f-sort-return nothing, c-retrieve-into nothing, k-returning-fail tells C4, k-invoke-ref/content/value for INVOKE BY REFERENCE, CONTENT, VALUE. (9) Java reader line, DEFAULTBYTE/spaces 8225, given after describe_debugging and describe_screens. Logs: sweep 174+174, counts, guide-example, move-carried, speed max +3.8 % (noquiet 7 to 22 %), native-version, external-refused; proof whole.

## Time

- 2026-12-31 21:53 → 2026-12-31 22:08 task-investigator (study)
- 2027-01-01 10:04 → 2027-01-01 10:52 internal-designer (design slice 1, continuing the earlier designer's files)
- 2027-01-01 11:08 → 2027-01-01 11:47 internal-designer (design, correction after the return)

## Result

Design ready for design-reviewer: 50ae681c74 on t1340 (base 12c03f7067, after 0850b6acee); `tools/dev/local-run.sh ... docs` green; `gate.py proof T1340 design` whole; selfcheck/T1340-matrix.tsv has the has_tracked and evaluated-subscript dimensions.

## Notes for others
- 2026-12-31 22:08 pm: blocked: waits for T1228 (marks which statements lose today; without it they would be silent blanks here). Decisions on the study: D1 refuse by default, as the other points of undefined values, code UDT080; D2 CALL BY REFERENCE of an unset item passes, the exact check is T1184's; D3, D4 as the existing points do; D5 no order may make Java refuse programs which run there today. To be cut into four tasks after T1228's study; the web search comes before the point is registered.
- 2027-01-01 10:52 internal-designer: code of slice 1 starts at delivery 311 tip 12c03f7067 (T1228 joined there); t1340 was moved there and the design commit is on it. Java tells nothing yet; later slice. Affected: no program stops or changes output or exit status; Micro Focus programs with a LOCAL-STORAGE SECTION which use bytes without VALUE now get the warning run.data.undefined-bytes (guide section "LOCAL-STORAGE without a value", en/zh/ja); compiled programs must be compiled again (Meta::VERSION 60 to 61).
- 2027-01-01 11:47 internal-designer: return of design-reviewer (Log 11:07) answered in 50ae681c74: VERSION 61 and @meta for every program; STRING/UNSTRING receivers are filled in a program with other marks too (unset_filled, check_without_unset, cbl_used_marks), h-* cases; set_at_first counts the pieces of INITIALIZE; trial.patch regenerated with take consuming unset before kept and the clarifying comment; subscript evaluated LCS-038; LINAGE, SORT-RETURN, CICS RETRIEVE INTO, failed-CALL RETURNING and INVOKE cases; EXTERNAL in the section refused (HRLHLHPDF402); guide and proof words corrected; logs {sweep 174+174, counts, guide-example incl. TOTMOVE, move-carried, speed max +3.8 %, native-version, external-refused}. traceable prototype = 12c03f7067 + selfcheck/T1340-logs/trial.patch.
