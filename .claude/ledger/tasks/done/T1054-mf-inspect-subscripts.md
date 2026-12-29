---
id: T1054
title: INSPECT - subscripts once and before, TRAILING, functions
short: INSPECT 下标求值与 TRAILING
state: merged
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-strings-296
branch: strings-296
depends: [T0892, T1046]
claims: [crates/cobaltite-interp (INSPECT), crates/cobaltite-ir, crates/cobaltite-java (INSPECT)]
progress: 100
batch: 296
---

## Brief

From the audit T0892 (tasks/T0892-*.md, section Defects, with causes and lines; rows in design/cases/strings-functions.tsv of koopa-rs-t0892-audit-strings-functions). INSPECT evaluates subscripts late, so TALLYING I ... REPLACING of T(I) and TALLYING I ... N(I) change or count in the wrong element (STF-242..244, silent wrong result). INSPECT TRAILING and INSPECT TALLYING of a function are refused though valid. Same rule and same place as T1046. Run, compiled and Java alike.

## Log

- 2026-12-29 10:33 runtime-engineer: code, tests, docs (en, zh, ja), design/inspect.md with INS-001 to 013 and evidence written. Compiles without warnings on the machine; no test run. Unstaged in ../koopa-rs-t1046-string-subscripts, patch ~/.cobaltite/patches/batch295/t1054-on-t1046.patch.
  - Format 3 (STF-242, STF-244) unchanged. Settled for ISO 1985 by X3.23-1985, VI-99, rule 15: once, before the format 1 statement.
- 2026-12-29 10:50 runtime-engineer: review 1 corrected, not compiled: the refusal of GC asks `shares`, with a LINKAGE row and one by ADDRESS OF (SSC-024, 026); INS-008, 009, 010, 013 are `refused`. Patch 2 made anew.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 09:10 → 2026-12-29 10:33 runtime-engineer (between T0963 and T0983)

## Result

2026-12-29 14:23 INSPECT evaluates subscripts once; TRAILING by the new rule `types.inspect-trailing`; TALLYING of a function runs (it was refused in the joined tree until run 2). STF-096, 098, 099, 106 are right.

Tree koopa-rs-t1046-joined, all staged, NOT committed: after the last run three points were corrected by reading only (ISO1985.toml has no TRAILING, CTL-211 a program of its own, hashes.tsv to be regenerated for ISO). Copy: ~/.cobaltite/patches/batch296/strings-tree.patch on f8c6d4dc7.
Still to run: ~/.cobaltite/scratch-moved/t1086/run4.sh (check, options dump written anew, rules, ir, runtime, interp, native, llvm, java, 8 test files of cli), then commit, then precheck.sh. Golden full was green in run 2; the grammar did not change after it.

## Notes for others

- 2026-12-29 09:06 runtime-engineer: from the coordinator: only STF-243 (format 1, TALLYING ... N(I)) is a sound defect of late subscripts. Format 3 (STF-242, STF-244) stays as it is until the search of the page (once at the start, against two successive INSPECT statements) settles it.

## Review 1 (PASS)

**T1046: RETURN (3 points, small). T1054: PASS by reading. T1084: PASS by reading.** Both passes hold only once the stack has compiled and its tests are green; nothing of it is compiled yet.

I read the three patches made at 10:50 on 48bfc4923. I ran one program with main's older binary. cobc 3.2 is also on this machine; it gave one syntax fact (T1084 below).

T1046
1. **A valid program with ordinary LINKAGE items is still refused: the last place of point 1 of the first review.**
   - `hold_value` in `held.rs` (patch 1, line 853) asks `can_share`, not `shares`, before it refuses "a function which can have decimals ...".
   - Program: `PROCEDURE DIVISION USING LS LA.` / `UNSTRING LS DELIMITED BY "," INTO LA L(FUNCTION NUMVAL(X):1)`, where X and L are in WORKING-STORAGE.
   - X is not LA, so nothing changes it. By reading, IBM, ISO:1985 and MF now refuse it. Main's binary runs it with all three and shows `-b--3`.
   - Wanted: `shares` for this refusal, and a LINKAGE row. Where the two only might be the same, leave the expression as it is.
2. **Patch 1 does not compile its tests alone.**
   - `string_subscripts.rs` in patch 1 calls `program(..)` (lines 473, 485, 497) and `f.show_without_java(..)` (line 440). Both are defined only in patch 2.
   - As a commit of its own, T1046 would be red. Move the two helpers to patch 1, or commit T1046 and T1054 as one.
3. **A new refusal of Java has no test, row or line in the design.**
   - `after_held` in `crates/cobaltite-java/src/strings.rs`: "... of this PICTURE, which the statement changes".
   - A program should reach it with a scaled item: `01 I PIC 9P`, then `UNSTRING ... INTO I L(I:1)` with MF.
   - It is missing from "Refusals" in `design/string-subscripts.md` and from "What is refused" in the guide (en, zh, ja).

**The points of the first review**
- Point 1: the three refusals named there now ask `shares`, with SSC-024 to 026. Only the place above is left.
- Point 2: the items are held with their decimals. I worked out the expected values of SSC-027 and 028, and they are right.
- Point 3: GC refuses a function before which several items stand (SSC-031, 032).
- SSC-015: Java no longer counts a function's arguments with `once`.
- The guide has the subscript 0 with its message, and the source of STRING for MF.

T1054
- The refusal of GC asks `shares`, with a LINKAGE row and one by ADDRESS OF. INS-008, 009, 010 and 013 are `refused`.
- **Note (missed before):** GC programs such as `INSPECT S TALLYING I FOR ALL "A" M FOR ALL P(I)` ran in older versions and now stop. The guide lists the case under "What is refused", but not that it ran before, nor the message. The same goes for the STRING refusal of GC and the RM refusal in T1046. Add one line each, in en, zh and ja.

T1084
- The holds come before the counting, for the item, the pattern, BEFORE, AFTER and BY. The contents are those after it. I worked out all eight lines for `once` and for GC, and they are right.
- The refusal of a function which depends on a counter is tested in run, compile and Java. cobc 3.2 has no function after `BY` at all (syntax error), so GC needs no row.
- **Note:** the source table of the guide names only VI-96, rule 4, for ISO. The REPLACING part rests on VI-99, rule 15: add it.
- **Note:** for IBM and MF, `once` across both parts is a conclusion from the general sentence, as `design/string-subscripts.md` says. The guide should say so too, as it does for STRING of MF.

For the run
- All of `string_subscripts`, `compile`, `three_ways`, `flow_trace` and the Java tests, on the whole stack.
- If the patches become separate commits, run each one's tests at its own commit.
- Watch SSC-027 in Java: it is the only case with a held item that has decimals (`R PIC 9V9`).

**Proposed for cases.md:** "A stack of patches which becomes several commits: each one compiles with its tests alone; a test helper is in the first patch which uses it."

- 2026-12-29 12:33 pm: takes the rows STF-096, 098, 099, 106 and 251 left by T0892.

2026-12-29 16:03 Brought onto main 71a5ff7b3 in koopa-rs-strings-296, staged, not committed, nothing compiled. Patch `~/.cobaltite/patches/batch296/strings-tree-on-71a5ff7b3.patch` replaces strings-tree.patch. Our cases CTL-200 to 217 are now CTL-320 to 337 (main has 200 to 300), our PROBE69 is PROBE70. To run: `~/.cobaltite/scratch-moved/t1086/run4.sh` (writes hashes.tsv and Unspecified.java anew), then golden full, NIST and what `tools/dev/tests-for.py main` names.
