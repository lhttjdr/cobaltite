---
id: T1021
title: Micro Focus library: CBL_TOUPPER, CBL_TOLOWER and the logic routines
short: MF 库例程：大小写与位运算
state: review
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: ../koopa-rs-t1021-library-text-logic
branch: t1021-library-text-logic
depends: [T1020]
claims: [crates/cobaltite-runtime, crates/cobaltite-java, crates/cobaltite-rules, crates/cobaltite-ir, crates/cobaltite-interp, crates/cobaltite-native, crates/cobaltite-llvm, crates/cobaltite-semantics, crates/cobaltite-description, crates/cobaltite-graph, apps/cobaltite-cli]
progress: 70
actual_min: 30
batch: 294
---

## Brief

CBL_TOUPPER, CBL_TOLOWER, CBL_AND, CBL_OR, CBL_XOR, CBL_NOT, CBL_EQ, CBL_IMP, CBL_NIMP, CBL_NOR, and what else of this group the list in tasks/T1009-*.md has with a full page. Research, case table, then run, compiled and Java; data flow knows which parameters are written; compatibility tables.

## Log

- 2026-12-29 08:17 runtime-engineer: started; worktree has T1020 staged. Rows taken from the researcher's table of 08:15 (57 rows, all points of the review answered).
- 2026-12-29 09:03 runtime-engineer: code for run, compiled and Java, check, data flow and graph, points UCA042 to UCA044, 76 case programs, docs in three languages, table (66 rows) and page with the six corrections of review 2. Nothing compiled and no cargo test run; the syntax was checked with rustfmt, the programs of the cases with the binary of 00:53 (they parse and lower, but for SIZE after LENGTH OF, which is new), the table with a script against the page list of c9150b6f8. Blocked: needs a pool machine.
- 2026-12-29 09:06 runtime-engineer: joined with T1020 on 6392beb6e in /home/demo/Workspaces/koopa-rs-join-library-294, patches and tests.txt in ~/.cobaltite/patches/batch294/join-library/. Conflicts only in docs/README.md (three languages) and reference/. MLT-051 has its test, MLT-068 (call convention 1024) is new: 78 case programs, 68 rows. Not compiled. Blocked: waits for a machine.

## Time

- 2026-12-29 08:17 → 08:20 runtime-engineer (then T1020, second return)
- 2026-12-29 08:36 → 09:03 runtime-engineer
- 2026-12-29 09:05 → 2026-12-29 09:06 runtime-engineer (joined tree of T1020 and T1021)

## Result

- Patch: `~/.cobaltite/patches/batch294/t1021.patch`, on 6297cc619 with `patches/T1020/main.patch` and `java-calls.patch`. Uncommitted in the worktree (T1020 staged, T1021 on top).
- Needs commit 2fe904e94 (branch `t0997-mf-research`) before it: `editions.tsv` with the pages of ED 7.0 and VC 12.0, else `design_cases` fails. The patch has its own copy of the table, the page and the evidence section of c9150b6f8: at a conflict take those of the patch.
- To run first: `cobaltite-rules`, `-runtime`, `-ir`, `-semantics --test calls`, `-interp`, `-java`, then `cobaltite-cli --test library_routines --test library_routines_java`.
- Not yet: Java with the name in an item, with OCCURS DEPENDING ON, and with a length over the end of a LINKAGE item (refused); RETURN-CODE in the data flow of a CALL (MLT-067); a test of its own for convention 4 (MLT-051).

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
