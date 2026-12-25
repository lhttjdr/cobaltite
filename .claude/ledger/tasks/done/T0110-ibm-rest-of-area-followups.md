---
id: T0110
title: "IBM rest of record area: refusal names the search; RL207A use-check false positive; examine the other NIST stops"
owner: runtime-engineer
state: merged
priority: medium
size: M
estimate_h: 2
actual_min: 31
progress: 100
started: 2026-12-22 01:27
finished: 2026-12-22 01:52
worktree: ../koopa-rs-t0110-ibm-rest-of-area
branch: t0110-ibm-rest-of-area
depends: [T0107]
claims: [crates/cobaltite-ir/src/undefined.rs, refusal message of the IBM rest-of-area, apps/cobaltite-cli/tests/nist.rs expectations, compatibility.md ~1487 paragraph, todo.md IBM rest-of-area item]
  - crates/cobaltite-ir/src/undefined.rs
  - crates/cobaltite-rules/rules/IBM-run.toml (message only)
  - apps/cobaltite-cli/tests/nist.rs (expected lists)
  - docs/{,zh/,ja/}compatibility.md: rest-of-area paragraph
  - docs/todo.md: The COBOL 85 test suite
evidence: [IBM Enterprise COBOL 6.4 Language Reference p. 403 "Elementary moves", p. 405 "Group moves", p. 188 RECORD clause format 3, "READ statement notes"]
commits: [b9e66a3f8]
updated: 2026-12-22 01:58
---

## Brief

From T0107 (tasks/T0107-ibm-rest-of-area-research.md, Result and Notes): no IBM source defines the bytes, so the refusal stays. (1) Make the refusal message name the search and link docs/evidence.md#ibm-rest-of-area; link it from todo.md and compatibility.md (~line 1487). (2) RL207A looks like a false positive of the use check: a group MOVE of 140 bytes into 120 truncates bytes 121–140 (6.4 LR p.405, p.403) and REWRITE writes WRK-SIZE = 120 bytes (p.188); check `uses` in crates/cobaltite-ir/src/undefined.rs, fix with a test naming the pages; RL208A follows. (3) Examine RL209A, IX105A, IX121A, IX217A, RL106A, SQ224A the same way and report which really read undefined bytes. SQ107A and SQ218A–SQ223A really read them inside INFO tests (a user decision is pending: do not change them). EC2 needed (approved for the round). Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 01:27 → 01:52 runtime-engineer (25 min)
- 2026-12-22 01:52 → 01:58 reviewer (6 min)

## Log

- 2026-12-22 00:48 pm: created

- 2026-12-22 01:25 pm: dispatched; EC2 approved by the user for this round; worktree from main
- 2026-12-22 01:28 runtime-engineer: started; read brief, T0107
- 2026-12-22 01:41 runtime-engineer: (time corrected, was mis-typed 01:58) baseline NIST IBM (EC2): stops at RL207A:444 and RL209A:435 MOVE of the 140-byte record to FILE-RECORD-INFO-P1-120 (false positive); IX105A:547, RL106A:578 IF REC-NUMBER-xB in INFO tests (genuine reads); IX217A:657 and SQ224A:485 MOVE of the whole record to a WS item as long (copy only, never examined later); IX121A:740 REWRITE of the 280-byte record after a shorter READ (genuinely writes undefined bytes, last test)
- 2026-12-22 01:41 runtime-engineer: (time corrected, was mis-typed 01:58) code: ir undefined::used (MOVE Text->Text not JUSTIFIED cuts the sender to the longest receiver, pp. 403/405), callers in interp lib.rs, java undefined.rs, llvm emit/undefined.rs switched (outside claims, unclaimed by running tasks); message in runtime undefined.rs + Cobol.java names the search and docs/evidence.md#ibm-rest-of-area; tests options.rs ibm_rest_of_area_truncating_move, java files_and_calls USHORT/DSHORT, compile/undefined-ibm.cbl. progress 50 (code+tests written; EC2 run, NIST, docs pending)

- 2026-12-22 01:46 runtime-engineer: EC2: cargo check --workspace --tests clean (no warnings); ir+runtime, interp options/gnucobol/programs, java files_and_calls undefined, cli compile compiled_programs_do_what_run_does all green; NIST IBM: RL207A ended 20, RL208A ended 11 (REL-TEST-012 passes, removed from failures.tsv), RL209A ended 1; COBALTITE_NIST_COMPILE and COBALTITE_NIST_JAVA for RL206A-RL209A 4/4 green
- 2026-12-22 01:51 runtime-engineer: full -p cobaltite-interp 28 binaries ok; NIST RL206A-RL209A, IX105A, IX121A, IX217A, RL106A, SQ224A 4/4 green with new IBM.tsv; commit b9e66a3f8; progress 100 (all 3 brief steps done)

- 2026-12-22 01:52 pm: b9e66a3f8; edits outside claims accepted (interp lib.rs, java undefined.rs/Cobol.java, llvm emit/undefined.rs, runtime undefined.rs); sent to review. Mark propagation → T0134

- 2026-12-22 01:58 reviewer: VERDICT approve b9e66a3f8, no confirmed bugs. Checked: used()/moved_bytes cut only Text->Text with every target Kind::Text (JUSTIFIED is Kind::RightText, so excluded), no part/slides on either side, no cut (ODO) on the sender; a target with ODO counts at its max = checks more, never less; several targets use the longest; subscripts kept; the cut place found by ptr::eq on the operand. Pages verified in reference/ibm/enterprise-cobol-6.4-language-reference.pdf: "excess characters on the right are truncated" p.403, "Group moves" p.405. Interp, Java (per statement; whole() strips the added part before matching `set`) and LLVM all call used(); cross-checks: java files_and_calls USHORT/DSHORT vs interp, compile/undefined-ibm.cbl run vs compiled. No other check caller of uses() for MOVE (java statements.rs:1694 is Compute only). failures.tsv/IBM.tsv consistent. Docs en/zh/ja match, CJK spacing ok, todo keeps only open stops; no version-table cell change needed. Doubts (not blocking): (a) a group sender to a numeric/edited/JUSTIFIED elementary target is also a group move treated as alnum-to-alnum (p.405) but is not cut -> remaining false refusals, conservative; (b) the p.188 REWRITE claim in the options.rs doc comment is covered by the older UWRITE/DWRITE cases, not the new test; (c) manual_pages unaffected (scans MF/GUID ids only).

- 2026-12-22 01:58 pm: review approved; ready-to-merge (batch 190). Doubt (a) → T0134

## Result
Commit b9e66a3f8 (branch t0110-ibm-rest-of-area).
- Fix: cobaltite_ir::undefined::used (new) cuts the sending item of a MOVE Text->Text (no JUSTIFIED, no reference modification/ODO) to the longest receiver (6.4 LR p. 403, p. 405). Callers switched: interp lib.rs, java undefined.rs, llvm emit/undefined.rs (outside the listed claims; no running task claims them). `uses` unchanged (unknown.rs keeps it).
- Message: runtime undefined::text and Cobol.java name the search ("no IBM manual from OS/VS COBOL of 1983 to Enterprise COBOL 6.4 ...") and docs/evidence.md#ibm-rest-of-area. IBM-run.toml not changed (the message is not in it).
- Tests: interp options.rs ibm_rest_of_area_truncating_move (pp. 403, 405, 188); java files_and_calls USHORT/DSHORT; compile/undefined-ibm.cbl; gnucobol.rs/options.rs message text. NIST IBM.tsv RL207A/RL208A/RL209A, failures.tsv RL208A removed.
- Docs: compatibility.md en/zh/ja (search bullet with link; truncating MOVE bullet); todo.md NIST paragraph (12 stops, three kinds).
- Examination (step 3): IX105A (IF REC-NUMBER-1B, line 547) and RL106A (IF REC-NUMBER-4B) read undefined bytes in INFO tests, like SQ107A/SQ218A-SQ223A. IX217A (line 657) and SQ224A (line 485) only copy the whole record to a WS item as long as the area and never examine the copied rest. IX121A (line 740) REWRITEs its 280-byte record after a shorter READ: writes undefined bytes to the file (last test, accepts 00 or 44).

## Notes for others
- PM: IX217A and SQ224A could run if undefined marks moved with a MOVE to its target and only a later examination were an error (as cobaltite_runtime::unknown does); that is a rule change for interpreter, Java and native, worth a task if wanted. Decision on INFO tests (IX105A, RL106A, SQ107A, SQ218A-SQ223A) still with the user.
- PM: touched outside listed claims (unclaimed): crates/cobaltite-interp/src/lib.rs (1 line), crates/cobaltite-java/src/undefined.rs, crates/cobaltite-llvm/src/emit/undefined.rs (1 line), crates/cobaltite-runtime/src/undefined.rs (message), crates/cobaltite-java/src/Cobol.java (message), tests options.rs/gnucobol.rs/files_and_calls.rs, apps/cobaltite-cli/tests/compile/undefined-ibm.cbl.

- 2026-12-22 02:45 pm: merged in batch 190 (main ef4ee06f5).
