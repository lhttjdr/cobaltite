---
id: T1021
title: Micro Focus library: CBL_TOUPPER, CBL_TOLOWER and the logic routines
short: MF 库例程：大小写与位运算
state: merged
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: ../koopa-rs-join-library-294
branch: join-library-294
depends: [T1020]
claims: [crates/cobaltite-runtime, crates/cobaltite-java, crates/cobaltite-rules, crates/cobaltite-ir, crates/cobaltite-interp, crates/cobaltite-native, crates/cobaltite-llvm, crates/cobaltite-semantics, crates/cobaltite-description, crates/cobaltite-graph, apps/cobaltite-cli]
progress: 100
actual_min: 64
batch: 295
commits: [57a1e0f24, 6d62cb777, 474d46e4b, 1bbd7d955]
---

## Brief

CBL_TOUPPER, CBL_TOLOWER, CBL_AND, CBL_OR, CBL_XOR, CBL_NOT, CBL_EQ, CBL_IMP, CBL_NIMP, CBL_NOR, and what else of this group the list in tasks/T1009-*.md has with a full page. Research, case table, then run, compiled and Java; data flow knows which parameters are written; compatibility tables.

## Log

- 2026-12-29 08:17 runtime-engineer: started; worktree has T1020 staged. Rows taken from the researcher's table of 08:15 (57 rows, all points of the review answered).
- 2026-12-29 09:03 runtime-engineer: code for run, compiled and Java, check, data flow and graph, points UCA042 to UCA044, 76 case programs, docs in three languages, table (66 rows) and page with the six corrections of review 2. Nothing compiled and no cargo test run; the syntax was checked with rustfmt, the programs of the cases with the binary of 00:53 (they parse and lower, but for SIZE after LENGTH OF, which is new), the table with a script against the page list of c9150b6f8. Blocked: needs a pool machine.
- 2026-12-29 09:06 runtime-engineer: joined with T1020 on 6392beb6e in /home/demo/Workspaces/koopa-rs-join-library-294, patches and tests.txt in ~/.cobaltite/patches/batch294/join-library/. Conflicts only in docs/README.md (three languages) and reference/. MLT-051 has its test, MLT-068 (call convention 1024) is new: 78 case programs, 68 rows. Not compiled. Blocked: waits for a machine.
- 2026-12-29 09:13 runtime-engineer: the nine points of review 3 written in the joined worktree (95 case programs, check, guide in three languages, table and page). `cargo check --workspace --tests` was clean before most of them; the tests run now on i-07b21e4471a5edd82.
- 2026-12-29 09:22 runtime-engineer: tests of the routines, semantics calls and all of cobaltite-rules green (209 case programs in run, compiled and Java); `cargo check --workspace --tests` clean. Found by them and corrected: ACUCOBOL-GT got the library of Micro Focus in check, whose rules stand in for it (`Rules::stands_in_for`); check was silent for a character literal as length. LIB-060 changed: a test case which reaches the CALL ends `cobaltite test` with 42, as all that is not supported. The rest of tests.txt runs.
- 2026-12-29 09:42 runtime-engineer: committed, precheck ok, folders of the machine removed.
- 2026-12-29 10:14 runtime-engineer: 474d46e4b on 6d62cb777 (join-library-294): UCA042 only for a character of two bytes whose second byte is a letter that would change, UCA043 retired, a longer length changes the bytes behind the item (BKPPPPLIBRS092). Rows MLT-007, 009, 035 to 037, 075, 076; rules, runtime, Java and library_routines(_java) green.
- 2026-12-29 10:28 runtime-engineer: 1bbd7d955 on 474d46e4b: no encoding set (or UTF-8) and bytes which are not UTF-8: UCA042 for each letter that would change behind a byte above 127. Rows MLT-077 (default and unguaranteed), MLT-078. Check of the workspace 0 warnings; library_routines 10, library_routines_java 3, runtime 219 + 7, rules 148 (lib) and 22 test files, Java unspecified 2 passed, 0 failed. Precheck of 474d46e4b was stopped on order (commit, text, check, clippy, rules ok; tests not finished); none was run for 1bbd7d955.
- 2026-12-29 12:48 PM: closed, in main with 6d62cb777, 474d46e4b, 1bbd7d955. Left: RETURN-CODE in the data flow: T1059.

## Time

- 2026-12-29 08:17 → 08:20 runtime-engineer (then T1020, second return)
- 2026-12-29 08:36 → 09:03 runtime-engineer
- 2026-12-29 09:05 → 2026-12-29 09:06 runtime-engineer (joined tree of T1020 and T1021)
- 2026-12-29 09:09 → 2026-12-29 09:42 runtime-engineer (corrections of the review of the code, tests)

## Result

- Commits 57a1e0f24 (reference lists, by itself green in cobaltite-rules) and 6d62cb777 (T1020 and T1021 together, as T1020 alone is red: its corrections are in the patch of T1021) in `join-library-294`, on 6392beb6e.
- Tests on i-07b21e4471a5edd82: `cargo check --workspace --tests` 0 warnings; 209 case programs in run, compiled and Java; rules, ir, graph, lint, native, llvm, description, runtime, semantics, interp, java and the CLI tests of tests.txt: 3597 passed, 3 failed (graph format in a test, a JVM flag of a new test, an old message of CBL_THREAD_CREATE), corrected and green in the second run. Precheck against 6392beb6e: ok, all six steps.
- Not yet: Java with the name in an item, with OCCURS DEPENDING ON, and with a length over the end of a LINKAGE item (refused); RETURN-CODE in the data flow (MLT-067, T1059).
- With join-graph: both have graph format 23; one table "22 | 23" in docs/ai/graph-export/README.md (en, zh, ja), and one sentence in the comment of `old_base_format_is_refused`.

## Notes for others

- 2026-12-29 (manual-researcher): cases ready in `design/cases/mf-library-text-logic.tsv` (34, 8 unsettled), page `design/mf-library-text-logic.md`, evidence `#mf-library-text-logic`; commit 19e36d712 in `t0997-mf-research`. X"F4" and X"F5" are included. CBL_NOR and CBL_NIMP are no Micro Focus routines: take them out of the brief. Logic routines leave RETURN-CODE as it is.

### Decisions (PM, 2026-12-29)

CBL_NOR and CBL_NIMP are out: in no Micro Focus manual. The table is reviewed before the code.

## Review 1 (RETURN)

Reviewed with T1022: the text and the decisions are in tasks/T1022-*.md.

- 2026-12-29 (manual-researcher), after review 1: table redone by the pages of ED 7.0 and VC 12.0, 57 rows, 10 unsettled; commit c9150b6f8. The rules for the CALL of every routine are in `design/mf-library-text-logic.md`, "The CALL of a routine". The lower-case example is HRCLRHCALL79, not 3J; the default call convention disregards the case (HHMXCHMIXL19).

## Review 2 (RETURN)

T1021, T1022, T1023, second look, by reading only. **All three: RETURN, small.** The points of my first look are answered. T1021's code can start on every row not named here.

**T1021**
1. **MLT-049 (also MLB-065, MLF-088)** contradicts T1020 (LIB-019 to 021, your decision): there the user's program wins, here it is refused by default. That would stop programs which run today with their own `CBL_TOUPPER`. Take T1020's rule.
2. **MLT-054** is wrong for COMP-X, and design step 2 ("taken by its bytes") is wrong for BY VALUE. HRLHLHPDF804 (ED 7.0) passes BINARY, COMP-4, COMP-5 and COMP-X by value as COMP-5 with the same contents. So 4 bytes of COMP-X, COMP or 9(9) COMP-5 must run with the right length. DISPLAY and shorter items stay refused.
3. **MLT-030:** `CBL_NOR` is on no Micro Focus list, so by T1020 (LIB-010) it is a missing program and ON EXCEPTION is taken, not "refused as a routine".
4. **MLT-006** is no point: `directives/MF.toml` refuses NLS itself, so no CALL is reached. Expect that refusal and drop the code.
5. **MLT-031:** HHMXCHMIXL19 speaks of bit 9 for litlinking only, and says CASE can still make case count. Rest the row on HRCLRHCALL79 as `ours:`; add a row with CASE.
6. **Add:** source as a literal (`CBL_OR using x"20" t by value 1`) and as a number (32-bit COMP-X, HRLHLHPDF804); `BY VALUE LENGTH OF s SIZE 4`; a length running from one 01 item into the next (between MLT-020 and 021: no page tells what is there).
The other unsettled rows (007, 009, 021, 024, 035 to 037, 039) are really open.

**T1022**
7. **MLB-024 and 026 against 030:** 024 expects a file extended to 20 bytes, and 026 a write that leaves a gap; 030 refuses both by default. HRCLRHCALL57 settles that count 0 extends, so that must run; only the content of the new bytes is open. Say what each row gives at the default.
8. **MLB-053:** "a CALL" is too wide. A logic routine, or a CALL with RETURNING, leaves RETURN-CODE, so the untold number is still there. Name the CALL and add the opposite row.
**MLB-036 is right:** by hand, four ">" copy 0, 4096 and 5000 bytes. A fifth "=" (`in-buff-ptr = 2`, get-previous-byte) is never performed: say so. The 19 unsettled rows are open, apart from 065 (point 1).

**T1023**
9. **MLF-012** (copy onto an existing file) is nearly settled, and it is the everyday use. fhdire (OC 4.1): on UNIX the routine "emulates the equivalent operating system call"; mgcblr (SE 4.0 SP2) gives 9/37 only for a read-only target. I would run it: 0, replaced, as `ours:` with both pages. Your decision.
10. **Add:** `BY VALUE LENGTH OF d SIZE 4` for `CBL_GET_CURRENT_DIR`, the form HRCLRHCALL2C recommends. **MLF-074:** say whether the joined name gets its quotation marks back; the page does not.

## Review 3 (RETURN)

**T1021: RETURN, small** (no wrong result found; check/guide mismatch and missing tests). **T1020: PASS**, its six points are done. By reading only: nothing compiled, no new test run. Paths are in /home/demo/Workspaces/koopa-rs-t1021-library-text-logic.

**T1021, must fix**
1. **The guide says `check` tells what it does not** (docs/using/library-routines.md, en/zh/ja, "Refused before the run, and told by `check`"). `misused` in crates/cobaltite-semantics/src/calls.rs:406 lacks two of the cases:
   - `CHARSET"EBCDIC"` with a text routine: no such test there; the table itself says check "no" (MLT-045), the compatibility table says ✔.
   - Length BY VALUE in a `PIC X(4)` item or a group: `a.number` is `None`, so `is_length` is `None` and there is no finding, while `refused_call` refuses it. Only DISPLAY and short binary items are tested.
   Tell both in check, with tests. design/mf-library-text-logic.md ("before the run, and check") also lists MLT-063 (RETURNING of a non-number), which check does not tell.
2. **"Results of earlier builds and now" is incomplete.** It says only "the routine is executed". Programs with `ON EXCEPTION` that took the branch and ended 0 can now also stop: before the run for a faulty CALL (length BY REFERENCE, a missing argument), even if it is never reached; at the CALL for UCA042 to 044 or a length over the record. Add the row with the remedy (page's form, `missing = true`, `--unspecified`; in Java only the form or the level) and a tested example, in three languages.
3. **Refusals without a test at their place:**
   - Java, java/src/library.rs:54 (length over the end of a LINKAGE item; constant and variable are two paths) and :140 (OCCURS DEPENDING ON). The compatibility page claims both.
   - UCA044 for `X"F4"`/`X"F5"`: only `CBL_OR` is tested, and Java has its own code in `pack`/`unpack`. Both levels.
   - `X"F4"`/`X"F5"` with a part shorter than 8 bytes whose length is known only at the CALL (`t(1:n)`): MLT-062 covers only the refusal before the run.
   - UCA021 with convention 1024 for an executed routine, new in cobaltite-description/src/services.rs: MLT-051 is `no-test`, and `routines_of_the_run_time_system_with_1024_...` names none of the ten. Add one there, literal and item. Convention 4 needs its test too.
4. **MLT-049 claims more than its case.** "In the same source and in another one": only the same source, by literal, is run. Add another file, an ENTRY of the name, and the name in an item (Java too: the user's program must win there).

**T1021, missing rows**
5. In a called program: a length over the LINKAGE item but inside the caller's record (runs in run and compiled, refused in Java); two parameters given overlapping or identical storage by the caller (`CALL "SUB" USING g(1:2) g(2:2)`, then `CBL_OR`). `sharing.rs` looks right for the second, but nothing pins it.
6. `X"F4"` with its byte in an item, also in a Shift_JIS source; `[[calls]]` for a name in an item.

**T1021, minor**
7. Too many arguments: run refuses, but check gives only a remark, so check can pass a program that cannot start. Make it certain for these routines.
8. The guide's TEXTS example and its `missing = true` are tested in `run` only; add compiled, and the program in Java.
9. The general row "`CALL` of a routine with `ON EXCEPTION`" now overlaps the new one: say "which Cobaltite does not have" (three languages). In zh the new rows come after it, in en and ja before.

**T1021, checked and good:** all ten results against their pages; length 0; RETURN-CODE and RETURNING; order of checks and texts equal in Rust and Java; overlap from the left; programs and `[[calls]]` before the routine; faults by literal refused before the run; read/write in data flow and graph. All six points of Review 2 are answered.

**T1020:** (1) cobc named only where its routine comes first; LIB-022, LIB-143 (item) and LIB-147. (2) `name_in` uses the running program; `programs_of_two_dialects`, run and compiled. (3) All listed rows have cases. (4) LIB-069 and LIB-129 are in T1042. (5) Guide compiled and in Java. (6) SET ... TO ENTRY no longer speaks of ON EXCEPTION.

**Not checked:** the joined patches in batch294/join-library, `cited_pages_are_tested`, warnings.
**For cases.md:** "A sentence 'told by check' needs a check test for each item it lists."

## Review 4 (RETURN)

Batch 294, four reviews by reading only (nothing compiled or run): **2 PASS, 2 RETURN**, both returns small.

**T0983, c36179a1a: PASS.** The three points of review 1 are answered: RESET inside the exit program in run and compiled (CHA-016, 017), the docs, and the used exit around a contained program (CHA-019). Tests named: 564 passed, 0 failed.

**T0963, 5b4bffc11: RETURN.** The eight points of review 1 are answered. The task file names no test counts for this commit; please add them.
1. **False once merged with T1021.** `docs/using/strict.md` (en, zh, ja) says `cobaltite run` does not have CBL_AND, CBL_OR, CBL_XOR and CBL_NOT and stops with `there is no program "CBL_AND"`. 6d62cb777 of join-library-294 executes all four (`crates/cobaltite-rules/src/libraries.rs`, `EXECUTED`). The test `the_routines_for_bits_are_not_there_hrlhlpdf603s002` (`apps/cobaltite-cli/tests/guide_strict.rs`) pins the old message and will fail in the merged tree. Fix at the merge: drop the sentence, and let the test run the four CALLs.
2. **An unsettled result without a word (missed before).** `crates/cobaltite-ir/src/bitwise.rs`, `bitwise`/`is_beyond`, looks only at literals.
   - Program: `01 N PIC XX COMP-5 VALUE 2. COMPUTE R = N B-OR (N + 70000)` gives 70002 silently, while `N B-OR 70000` is refused as UAR017.
   - HRLHLPDF603S002 gives the result "the size of the largest item used", here 2 bytes. `design/move-arithmetic.md` itself says no page tells what happens to the high bits.
   - The guide's row for computed operands says to change "nothing, if it is never negative".
   - Needed: UAR017 at the statement when a computed operand of B-OR or B-XOR does not fit the largest item, in run, compiled and Java, with a row and the guide. The page's own `N2 B-XOR N3 + 1` must still run.

**T1043, 229070ae9 and 563a19c93: PASS.** UDT065 is tested at its place, at the default, `measured` and `unguaranteed`, in run, compiled and Java. The FDCLEAR correction agrees with HRLHLHPDFC0E. Tests named: 1076 passed, 0 failed. Notes:
- `docs/dialects/compatibility/oo-micro-focus.md` (en, zh, ja): the STATIC bullet was put between UDT058 and its "Test …" line, so that line now stands under STATIC. Move it at the merge.
- The graph's `static` is tested for LOCAL-STORAGE only (DFL-580), not for OBJECT or INITIAL.

**T1021, 474d46e4b: RETURN.** BKPPPPLIBRS092 supports both new rules: only characters 0-128 change, and "No size checking is done". Retiring UCA043 is right. The task file calls the tests green but gives no counts for this commit.
1. **A changed character without a word.** `leads(encoding)` (`libraries.rs`) gets the encoding of the source. With no `--encoding` that is `None`, so UTF-8, and no byte counts as the first of two.
   - Program: ASCII source, no `--encoding`, item with X"8341" ("ア", for example read from a Shift_JIS file), `CALL "CBL_TOLOWER"`. It becomes X"8361" ("ヂ"), with no UCA042. 6d62cb777 refused it.
   - `docs/using/library-routines.md` (en, zh, ja) says such a character stops the run.
   - The rows cover Shift_JIS (MLT-035) and ISO-8859-1 (MLT-076), not the default.
   - Proposal: with no encoding set, ask UCA042 where a letter that would change follows a byte above 127 and the bytes are not valid UTF-8. "é" in UTF-8 then still runs. Rust and Java alike, one row at the default and at `unguaranteed`, and one sentence in the guide on `--encoding`.
2. What stays open for DBCS (a second byte that is a letter which would change) is otherwise drawn correctly. The point is asked before anything is stored, in Rust and Java.

**Proposed for cases.md:**
- "A rule that depends on the encoding of the source: also with no encoding set, and data in another encoding than the source."
- "A limit on a literal operand: the same value computed."

No comparison with vendor compilers was added.
