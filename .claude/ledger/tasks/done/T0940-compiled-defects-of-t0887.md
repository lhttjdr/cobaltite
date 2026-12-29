---
id: T0940
title: Compiled programs differ from run: panic of CALL ON EXCEPTION, recursion, NULL argument, EXTERNAL file, EXEC without description
short: 编译版与运行不一致 6 项
state: merged
priority: high
size: M
estimate_h: 6
owner: runtime-engineer
depends: [T0887]
claims: [crates/cobaltite-native, crates/cobaltite-llvm, crates/cobaltite-interp]
worktree: /home/demo/Workspaces/koopa-rs-t0940-compiled-as-run
branch: join-calls-294
progress: 100
actual_min: 13
batch: 295
---

## Brief

Defects 28 to 33 of the list "## Defects" in `tasks/T0887-*.md` (programs, dialect, both outputs; the number after # finds the program). 28 first: `CALL` of a missing program with ON EXCEPTION aborts (native/src/described.rs:450) and is easy to reach.

Done: each has a row in the case table of its area (form: design/README.md) with a program run in every way that supports it; the line of T0887's list of known differences is removed with each correction; docs in en, zh and ja where they say otherwise.

## Time

- 2026-12-29 07:59 → 2026-12-29 08:03 grammar-engineer (paused for the return of T1025)
- 2026-12-29 08:12 → 08:18 grammar-engineer
- 2026-12-29 08:25 → 08:29 grammar-engineer (review 1)
- 2026-12-29 08:29 → 10:20 grammar-engineer (the joined tree of nine tasks, together; here a share of it)

## Log

- 2026-12-29 07:59: worktree from batch293 (ec3a4f9c3); rows first.
- 2026-12-29 08:03: causes found by reading and with main's binary; no code yet.
  - 28: done by T0953 (c95a9c49c), in batch293. Left: rows.
  - 29: `forget_local` (native/src/pointers.rs:77) always marks the locals of the first call as gone; it has to take those of the call which came back (`activations[id].last()` while `active[id] > 1`). Also without a contained program: `BACK K` is X'00' too, once the run has frames.
  - 30: `Gen::argument` (llvm/src/emit.rs) leaves out Based and OuterBased for GnuCOBOL; the interpreter's `parameters_for` has them (address 0 in the record). cobc 3.2 measured: L and its first item are passed as null, a later item is not.
  - 31: `cbl_write_begin` (native/src/lib.rs) takes the organization of the shared shape; it needs that of the file of the program which writes, and its `writes_without_line`.
  - 32: `sql_needs` in the metadata exists for SQL only; CICS and then DL/I come first in `run`. A program with DFHCOMMAREA and no EXEC CICS: `eib()` at the start (`cbl_parameters`).
  - 33: `cbl_calls` checks "called again" before the arguments; the interpreter after them (`enter_program_at`). Split the note and the check.
  - Added point (GC, RETURNING T(I) from the description): T0884's patch finds the item after the call; needs only a look there.
- 2026-12-29 08:18: written, **not compiled, not tested, not committed** (no machine). Patch ~/.cobaltite/patches/batch294/t0940-on-batch293.patch, on ec3a4f9c3. The expected outputs of the new programs were shown by `run` of the old binary; the compiled side is by reading.

- 08:29 Review 1 answered. Guide row 1: also a program which never reaches its EXEC (CALLS-534, needs-description-unreached-ibm). EXTERNAL with ADVANCING: IBM and MF apart in the guide, MF "not supported yet" with its own reason (FILES-422); the search in the MF manuals is the researcher's, no answer so far. Remedies tested: FILES-423, CALLS-536. Two tests in compile.rs: the guide in 3 languages has the tested programs; Java refuses the EXTERNAL programs, IBM and MF. Patch renewed: ebfbc5845a69. Nothing compiled; the new programs were run with main's old binary, their compiled form only for needs-description-given-ibm.
- At the merge with T1025: metadata version 39.

- 2026-12-29 09:06 Joined (04). Point 1 done for Micro Focus: UFI052 (refused by default at the WRITE, in Java before the run; `unguaranteed` writes as AFTER ADVANCING 1 LINE); ASSIGN TO PRINTER is written. Rows FILES-422, 424, 425. Open: ADVANCING for LINE SEQUENTIAL is refused in any program, though HRLHLHPDFC0E tells it; the evidence section mf-external-advancing is also in t0997-mf-research (same text). worktree koopa-rs-join-calls-294, patches in ~/.cobaltite/patches/batch294/join-calls/joined/; not compiled.
- 2026-12-29 12:48 PM: closed, in main with ddba32c7a. Left: ADVANCING of line sequential files: T0921.

## Result

- 28: done by T0953 (tests call-missing-ibm, -gc, -mf); nothing left.
- 29: `forget_local` takes the storage of the call which came back. CALLS-530.
- 30: GnuCOBOL passes a record without an address, or its first item, as null. CALLS-531.
- 31: `cbl_write_begin` goes by the file as the program which writes describes it. IBM LR 6.4 p. 474 has the rule. FILES-420, 421.
- 32: `needs` of the metadata for EXEC CICS, EXEC DLI, EXEC SQL in the order of `run`; `first_needs_cics` for DFHCOMMAREA without EXEC CICS. CALLS-534, 535. The check for the communication module now comes before it, as in `run`.
- 33: `cbl_called_again` after the arguments; its line in messages.tsv is gone. CALLS-533.
- 9 lines less in differences.tsv, 1 in messages.tsv. Metadata version 37 (T1025's tree has 38: take the next one when both are merged).

Affected: compiled programs only, docs/using/compiled.md (en, zh, ja): CICS or DL/I without a description, and an EXTERNAL file with ADVANCING in one program only, now end the run; recursion and a null address give the result of `run`.

Open: Java, IBM: a record without an address passed to a program which does not use its parameter goes on, `run` ends (CALLS-532, defect, seen by hand).

In the joined tree (branch join-calls-294, commit ddba32c7a): Joined, with the point UFI052 (ADVANCING in one program only of an EXTERNAL file, HRLHLHPDFC0E). The evidence section mf-external-advancing is also in t0997-mf-research: keep one at the merge.

## Notes for others

## Added (pm, 2026-12-29 07:09)
From T0884, by reading: GnuCOBOL dialects, a program known only from the input description, CALL ... RETURNING T(I) where the call changes I: compiled programs find the element before the CALL, run after it. Measure cobc, then one of the two.

## Review 1 (RETURN)

By reading; nothing compiled. "(run)" = main's old binary, run or compiled.

**T1025: PASS by reading. Both must-fix points are met.**
1. The item is held once per INVOKE. `run` keeps it in the frame that waits (`Frame::invoke_held`; every re-entry goes through `invoke_again`), compiled finds it before the label `again`, Java before `send`. The nested INVOKE in "hash", "hash", class initialization, whole items, parts, numbers and objects are tested in all three ways (GIV-109 to 111). "equal" is only defined in the test and changes nothing; it uses the same path.
2. `UCA022`: the text is right in 3 languages, and the CALL is tested at the default, `unguaranteed` and `measured`. My minor points are done. Still open: compile, pcw, Java objects.

**T0940: RETURN, 2 must-fix (docs, row, test; I found no code defect).**
1. **EXTERNAL with ADVANCING is not only IBM.** The reading of LR 6.4 p. 474 is right for IBM (without LINAGE; `run` refuses LINAGE on EXTERNAL files). But code and guide also stop Micro Focus, and the guide gives the IBM page as the reason.
   - I found no such rule in the ED 2.1 (en) Language Reference. HRLHLHPDFC0E says only what a WRITE without the phrase does.
   - (run) For MF, `run` refuses the example (with a literal in ASSIGN). The old compiled program writes exactly the bytes that the remedy gives.
   - To do: search the evidence for MF. Then either allow it, or keep "not supported" with that reason. Add an MF row and test, and correct the guide in 3 languages.
2. **`docs/using/compiled.md`, row 1 (en, zh, ja): "ran up to the first `EXEC`" misses who is hit hardest.** A program that never reaches its EXEC ran to the end. (run) A shows "A" and stops, B with EXEC CICS is never called: compiled earlier `A`, status 0; now it ends with 3 before anything. Say so, and add it as a case to CALLS-534.

**Checked, right**
3. `run` gives the expected output for all 10 new programs (run). 29: p. 165 is cited, I did not reread it; 30: cobc, as recorded; 32 and 33 are our own rules, marked "ours".
4. EXEC without a description: it ends in `cbl_start`, for `DFHCOMMAREA` in `cbl_parameters`, both before the first statement. Texts, order (CICS, DL/I, SQL) and exit code 3 are those of `run`.
5. The 9 lines of `differences.tsv` (3 CICS names, 1 file, 3 null, 2 recursion) and the 1 of `messages.tsv` match the corrections. Only a `three_ways` run with these programs proves it.

**Minor**
6. The guide is in the index in 3 languages. Its example is the program of `external-advancing-ibm`, but the test does not name the guide, and neither remedy (`AFTER ADVANCING 1 LINE`, `COBALTITE_INPUT` with `[cics]`) is tested.
7. Merge with T1025: both change `call_found_to` and `cbl_described_call`; metadata version must be 39, as 37 and 38 are taken.
