---
id: T0595
title: "Call convention 1024: RETURNING as first parameter (R2)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3
actual_min: 59
progress: 100
state: merged
worktree: ../koopa-rs-t0595-callconv-1024
branch: t0595-callconv-1024
depends: T0594
claims: crates/cobaltite-rules/{src/options.rs,unspecified/calls.toml,tests/mf_directives.rs}, crates/cobaltite-ir/src/{conventions,calls,lib,lower,objects,show,sql,statements}.rs, crates/cobaltite-description/src/{services,lib}.rs, crates/cobaltite-interp/{src/{lib,objects,opentp1}.rs,tests/{micro_focus_conventions,micro_focus_dialects,sql/cases}.rs}, crates/cobaltite-native/src/{lib,programs}.rs, crates/cobaltite-llvm/src/{emit,emit/entries}.rs, crates/cobaltite-java/{src/{lib.rs,Unspecified.java},tests/micro_focus.rs}, apps/cobaltite-cli/tests/{compile.rs,opentp1.rs,compile/call-convention-1024*}, docs (en, zh, ja), reference/{README.md,SHA256SUMS}
started: 2026-12-26 10:35
updated: 2026-12-26 15:00
commits: 6cc78a7ec, 89665d51c
---

## Brief

Bit 10 of the call convention (HHMXCHMIXL19, rmz1742952253454); DEFAULTCALLS"1024" from DIALECT"RM". Evidence and the proposed split are in tasks/T0592-mf-dialect-rm-bs2000.md (Result) and docs/evidence/micro-focus.md#mf-dialect-rm-bs2000. Tests name the page IDs; docs in en/zh/ja; compatibility table.

## Time
- 2026-12-26 14:33 → 2026-12-26 15:00 runtime-engineer (EC2, both tasks together 27 min; 8 min here)
- 2026-12-26 10:35 → 2026-12-26 11:04 runtime-engineer (31 min)
- 2026-12-26 11:12 → 2026-12-26 11:18 runtime-engineer (review fixes, 6 min)
- 2026-12-26 11:22 → 2026-12-26 11:29 runtime-engineer (headers with convention 0, 7 min)
- 2026-12-26 11:05 → 2026-12-26 11:11 reviewer (6 min)
- 2026-12-26 11:30 → 2026-12-26 11:31 reviewer (re-review, 1 min)

## Log

- 2026-12-26 15:00 runtime-engineer: compiled and tested on EC2, committed 6cc78a7ec (one commit for T0595 and T0661); details in Result.
- 2026-12-26 pm: created from T0592's split.

- 2026-12-26 10:35 runtime-engineer: started; code first, no box.

- 2026-12-26 10:44 runtime-engineer: pages read; HHMXCHMIXL19 of ED 2.1 to 2.3 fetched (bit 10 from 2.1 on: "with RM (GIVING)"), web searched (Google 429, DuckDuckGo challenge, Bing nothing, Yahoo! JAPAN only the known pages). Design: as run.by-value of RM (GIVING one more argument), but first. progress 20% = evidence done.

- 2026-12-26 11:04 runtime-engineer: code, tests and docs written, nothing compiled or run, nothing committed. Points UCA018 to UCA021 (383 → 387), inventory 637 → 641 rows with the shifted line numbers. Eight copies of HHMXCHMIXL19 (ED 2.1 to 3.0, VC 2.3 U2, 4.0) put into reference/ of the main checkout, with sources.tsv, README and SHA256SUMS lines. progress 80% = all but the build, the tests and their fixes, which need the box.

- 2026-12-26 11:18 runtime-engineer: review answered, 3 MUST-FIX and the NICE items but 9 (T0658); not compiled, not committed. progress 80% as before.

- 2026-12-26 11:29 runtime-engineer: manuals read on the class of the returning item; with convention 0 the header is as on main again, the refusal is for 1024 only. Not compiled, not committed.

## Result

State (2026-12-26 15:00): review. Commit 6cc78a7ec holds T0595 and T0661, as T0661 rewrote lines of T0595. The text below is from before anything was compiled.

- `cargo check --workspace --tests`: 0 warnings. rules, ir, description, semantics, llvm, native, interp, java (all tests of each): 2612 passed, 0 failed, 6 ignored. cobaltite-cli compile, unspecified, graph, opentp1: 125 passed, 0 failed, 2 ignored. No golden, NIST or real database run.
- The first run had 8 failures in 7 tests, and 2 compile errors (the names `view` and `held` in Java's calls.rs existed already; now `shared_view`, `held_place`).
- Fixed for T0595, tests only: the refusal of an entryCallback names the program as SHOW (2 tests); the test of WHENEVER DO CALL needs the rules of Micro Focus, and is in NOT_YET of java/tests/sql.rs, as Java refuses 1024.

State: blocked, needs EC2 (code first). Patch: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/mf-281/T0595.patch (all; also uncommitted in the worktree; new files are `git add -N`). The review fixes alone, on top of T0595-before-review.patch in the same folder: T0595-review.patch.

Review fixes:

- 1: with UCA018 accepted a CALL by an item, a pointer or an entry point is decided at the CALL in compiled programs; only one by a literal is not compiled. Test: compile.rs `call_convention_1024_decided_when_executed_…`, with call-convention-1024-mf.cbl at `unguaranteed`.
- 2: the same test has UCA021 for "invoke" of an entryCallback, UCA018 and UCA019 by pointer and by entry point, compiled and with `run`, at the default and another level.
- 3: with 1024, by DEFAULTCALLS or by name, a header whose RETURNING item is not a number is refused before the run without DIALECT"RM" (sjz1742952238557). With convention 0 it stays as on main: the Language Reference has no class for the item (HRLHLHDPF602, only for BY VALUE), has rules for groups after RETURNING (HRLHLHPDF620S007), and a sample returns a table (GUID-96D1FF11). Search in docs/evidence/README.md. Tests: micro_focus_conventions.rs `nonnumeric_returning_in_a_header_with_1024_…` and `…_with_the_standard_convention_…`. Patch on top of T0595-after-review.patch: T0595-convention-0.patch.
- NICE: the item of the CALL can be used to the end of its record, as one of USING; versions, HRLHLHPDF804 and CALL "SYSTEM" in the docs and the point.

- 1024 by DEFAULTCALLS (HRCDRHCDIR2M; bare = the convention of the header; NODEFAULTCALLS = 0) and by CALL-CONVENTION names in a CALL or header (HRLHLHPDF205, 804, HRLHLHDPF602): the item of RETURNING, in the CALL of any type, is the first parameter (HHMXCHMIXL19). `run` and compiled programs do it; Java refuses every use of 1024. Of the 16 bits only 0 and 1024 are taken, 1024 from level 16 (2.1) on.
- Points: UCA018 RETURNING on one side only (unknown; refuse, unguaranteed = as RM/COBOL); UCA019 different conventions (undefined; no level); UCA020 RETURNING ADDRESS OF with 1024 (unknown; no level); UCA021 1024 and the run-time system: routines, INVOKE RETURNING, methods, CICS, entryCallback (unknown; no level).
- A literal CALL is refused before the run, one by an item or pointer at the CALL. With UCA018 accepted a CALL by a literal is not compiled (no warning can be given), one by an item or pointer ends the compiled program at the CALL.
- DIALECT"RM" is now refused first by FILETYPE"21"; the CALL flag which T0596 left is done by the 1024 of its list.

EC2 commands (`ec2.sh t0595-callconv-1024 '…'`, each filtered with `test result|FAILED|panicked|error:|overflow|signal|warning: unused`):

1. `cargo check --locked --workspace --tests`
2. `cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-ir -p cobaltite-description -p cobaltite-semantics`
3. `cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_conventions --test micro_focus --test micro_focus_dialects --test rm_cobol --test entries --test programs --test pointers --test described --test cics --test objects --test sql`
4. `cargo test --locked --no-fail-fast -p cobaltite-java --test micro_focus --test rm_cobol --test unspecified`
5. `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test unspecified --test graph --test opentp1`

No grammar or parser change, so no golden run for the task.

## Notes for others
- 2026-12-26 00:46 pm: note (T0594 review): the RM tests pin exact refusal messages; when you clear a refused directive of the list, do not just update the expected text: implement or refuse the IBMCOMP subset / CALL flag effects first.
- 2026-12-26 03:19 pm: T0596 left the CALL flag of DIALECT"RM" for GIVING/RETURNING to this task (T0596 Result/Open).
- 2026-12-26 10:34 pm: dispatched from main 70a5b4c28 in t0595-callconv-1024, code first without the box (batch 281).
- 2026-12-26 11:05 pm: written; sent to review.

## Review

- 2026-12-26 11:11 reviewer: read-only, nothing compiled. Result: 3 MUST-FIX, 7 NICE. Line numbers are of the worktree.

MUST-FIX

1. crates/cobaltite-llvm/src/emit.rs:3633 (`returning_first`): with UCA018 accepted the whole program is refused for each program which a CALL by an item or pointer *might* reach. The candidates are all programs of the run (`0..programs.len()`, emit.rs:3142 and 3175), the main program too, which can never have RETURNING. So every `CALL item ... RETURNING` with 1024 is refused, also when each CALL matches. Failing program: apps/cobaltite-cli/tests/compile/call-convention-1024-mf.cbl with `--unspecified unguaranteed`: compiles by default, but not at that level, with a message about "a CALL of MAIN1024" which never happens. Fix: for an item or pointer, `self.fail(..)` in the branch of that program (run time); `refuse` only for a literal. Test: that program at the level compiles and runs; one which reaches a mismatch ends at the CALL. docs/unspecified-behaviour.md (UCA018, three languages) follows.
2. crates/cobaltite-llvm/src/emit.rs:3595: the refusal UCA021 of "invoke" of an entryCallback in compiled programs has no test at its place. The only test is of the interpreter (micro_focus_conventions.rs, entry_callback_of_a_program_with_1024_uca021_clentr08); the compile tests cover UCA021 only for SQLADR. Failing program: the one of that interpreter test, compiled. Add it to tests/compile, at the default and at a level.
3. sjz1742952238557 is cited for "the item can be of any type", but only its sentence on CALL is used. The same page says: "Procedure Division headers that specify a nonnumeric returning or giving data item are not permitted unless there is a prototype that specifies the RM call-convention (1024)" (page: without DIALECT"RM"). Program: `$SET DEFAULTCALLS"1024"`, SUB with `PROCEDURE DIVISION RETURNING LR`, LR PIC X(5), no prototype: runs with no word on it, and so do most tests of the task; a source with a prototype is refused whole ("PROTO is not a program"). Decide: refuse, or accept with the reason. Record the sentence in docs/evidence/README.md and execution.md (en, zh, ja), with a test.

NICE

4. docs execution.md and evidence: HHMXCHMIXL19 of 2.1, 2.2, 2.2 Update 2 and 2.3 has a condition, "RM(GIVING) を使用するとき" (when RM(GIVING) is used); the unconditional text is from 2.3 Update 1 on. execution.md quotes the unconditional sentence for "2.1 to 11.0". Say that levels 16 to 18 before 2.3 Update 1 are read so, and why.
5. "1024 only from level 16 on" is partly inferred: bit 10 is documented from 2.1 on, and as reserved in prenvi of Object COBOL 4.1 and Server Express 2.0 (levels 10, 11). For level 12 (Net Express 4.0 to 5.1, Server Express 4.0, 5.0) no page was found (404). Message and docs say "the books before have it as reserved"; say that level 12 is inferred.
6. crates/cobaltite-ir/src/conventions.rs:62: the argument has `end: None`, so the called program can use only the item itself; an argument of USING can be used to the end of its record (`end_of`, lower.rs:2409). R PIC X(5) in a group of 10 bytes with LR PIC X(10): works after USING, not after RETURNING. HRLHLHDPF602 calls a longer description "unpredictable", so not wrong, but the two differ.
7. UCA018, CALL with RETURNING and header without: HRLHLHPDF804 says "It is an error to specify the GIVING phrase for a called program that does not return a value". unguaranteed accepts it as RM/COBOL (pp. 190-191 checked: "not an error" there). Defensible, but say it in the point's docs.
8. UCA021: sjz1742952238557 also names CALL "SYSTEM" as compatible with RM/COBOL only with 1024; docs and calls.toml say that only the XML Extensions and the compatible routines are named (iik1742952253329).
9. crates/cobaltite-semantics/src/uses.rs:679: the item after GIVING of a CALL is only Write. With 1024 the called program reads it, so data flow and "never read" findings are wrong for `MOVE 'first' TO R. CALL 'SUB' RETURNING R`. Outside the claims: a follow-up task.
10. No compile test of a CALL by pointer or of an entry point which is refused (UCA018, UCA019).

Checked, no finding

- Other conventions (0, 2, 8, 16, 66, 74): a CALL or header which names one was refused before as well (`unsupported`), so nothing which ran stops; a CALL-CONVENTION clause which nothing names is still accepted; a named 0 is new.
- UCA019: "may become corrupt" is in both pages; undefined is right. UCA020: open. RETURN-CODE stays with GIVING (HRLHLHPDF804).
- Refusals of the interpreter: each at its place, default and another level, literal before the run and item at the CALL; ON EXCEPTION does not catch them. CICS LINK of a program without CICS is refused already.
- Java refuses header, CALL and DEFAULTCALLS at each level, tested, in java.md. Counts 387, 641 and the classes 54/7/580 add up. en, zh and ja have the same content. No vendor comparison, nothing in todo.md, no dependency change.
- No compile error found by reading.
- 2026-12-26 11:12 pm: 3 MUST-FIX sent back; decision: nonnumeric RETURNING in a header without DIALECT"RM" is refused by sjz1742952238557.
- 2026-12-26 11:22 pm: review answered; the header refusal with convention 0 goes back for evidence (regression on one RM migration page).
- 2026-12-26 11:30 pm: convention 0 as on main again (language reference forbids nothing); sent for re-review.

### Re-review (2026-12-26 11:31, reviewer)

PASS by reading T0595-review.patch and T0595-convention-0.patch; nothing compiled or run.

- MUST-FIX 1: done. For an item, pointer or entry point the branch of that program fails at the CALL (emit.rs `returning_first`, `is_literal` false); only a literal is refused at compile time. Refusals use the text of the shared `cobaltite_ir::returning_first`, so equal to run. With UCA018 accepted run goes on with the warning and the compiled program ends at the CALL: a difference, documented (UCA018, three languages) and tested. Tests at the default and another level: pointer and entry point for UCA018 and UCA019; an item for the accepted level; call-convention-1024-mf at unguaranteed.
- MUST-FIX 2: done, "invoke" of an entryCallback compiled, both levels.
- MUST-FIX 3: done. With 1024 refused before the run, tested by name and by DEFAULTCALLS, at the default and unguaranteed; with 0 the check is not reached, as on main, tested. Pages read again: HRLHLHPDF620S007 (groups), GUID-96D1FF11 (RETURNING LTABLE2, int[]), GUID-DE0AF376 (文字データ項目). The contradiction is in docs/evidence/README.md.
- NICE 4 to 8 and 10 done; 9 is T0658.
- Regression: the only new refusals need 1024, which main refused in every form. None found for a program which ran on main.

NICE, not blocking: execution.md (en 101, zh 60, ja 60) quotes sjz1742952238557 for 1024 only. The sentence itself covers headers of every convention; that it is not followed for 0, and why, is only in docs/evidence. One clause with a link would say so.
- 2026-12-26 11:31 pm: re-review PASS; ready for the EC2 round (batch 281).
- 2026-12-26 14:32 pm: EC2 approved; tests of batch 281 start.
- 2026-12-26 15:01 pm: committed 6cc78a7ec and 89665d51c, green on EC2; two late changes reviewed again, the merge goes on in parallel.
- 2026-12-26 15:03 pm: re-review of 89665d51c PASS; to batch 281. Follow-ups are T0684.
- 2026-12-26 17:20 pm: merged with batch 281, main 100506891.
