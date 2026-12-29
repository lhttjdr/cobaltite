---
id: T1014
title: OCCURS DEPENDING ON: a count below the minimum runs without a word
short: 变长表：计数低于下限未提示
state: merged
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0893-audit-tables-sort
branch: t0893-audit-tables-sort
depends: [T0979]
claims: [crates/cobaltite-interp, crates/cobaltite-llvm, crates/cobaltite-java]
progress: 100
batch: 295
---

## Brief

OCCURS 2 TO 9 DEPENDING ON N with N = 1 or 0: MOVE of the group and the JSON statements run with exit 0, and our message for a count above the maximum names 0 as the lower limit. HRLHLHPDF40F general rule 4b wants integer-1 to integer-2. Exception with an example: the tutorial of the JSON statements sets 0 for 1 TO 5. Decide per dialect and version with the pages (also what a switched off check, NOBOUND or NOODOSLIDE, changes), then stop with the right limits in run, compiled and Java, with rows below, at and above both limits. Agree with JOD-008 of T0989. This can stop programs which run today: Affected and the guide say so.

## Cases

TABLE-266 to 349 of design/cases/tables-sort.tsv (programs in apps/cobaltite-cli/tests/table_cases.txt), written before the code. JSON and XML: JOD-008, 036, 064 of T0989.

| Situation | Expected |
| --- | --- |
| MF, `2 TO 5`: 2 and 5 / -1, 0, 1 and 6 | goes on / stops, "from 2 to 5" (268 to 272) |
| MF, `1 TO 5`: 0 / -1 and 6 | goes on / stops, "from 0 to 5" (281 to 284, 288) |
| MOVE both ways, comparison, LENGTH, reference modification, STRING, INSPECT, INITIALIZE, SEARCH, SEARCH ALL, SORT, ALL, WRITE, use after READ, count below | stops (273 to 280, 285 to 290, 293 to 296) |
| one occurrence; receiver with its count inside | not checked (291, 292) |
| NOBOUND, BOUNDOPT, NOSSRANGE, ODOSLIDE, NOODOSLIDE | stops all the same (297 to 301) |
| NE-3.1, VC 6.0, VC 12.0 | as without a version (302 to 305) |
| IBM, ISO 1985, RM: below integer-1, 0 for `1 TO` / `0 TO` | stops / goes on (306 to 310) |
| GC | not looked at below, measured (311) |

### The registered point URR060

Rows of the second patch, default level in the rows above.

| Situation | default | `unguaranteed` |
| --- | --- | --- |
| below integer-1: MF, IBM, ISO | stops, with URR060 | goes on with the count, warning |
| the same in MOVE, LENGTH, INITIALIZE, SEARCH, SORT, ALL, WRITE | stops, with URR060 | goes on, warning |
| 0 for `1 TO`, IBM and ISO | stops, with URR060 | goes on with none, warning |
| below 0, above integer-2 | stops, without a code | stops the same |
| ALL with no occurrence | stops, without a code | stops the same |
| RM, below integer-1 (error 102) | stops, without a code | stops the same |

## Log

- 2026-12-29 Pages in docs/evidence/README.md#occurs-count. Every Micro Focus edition has the same rule, so nothing by release; no directive changes it.
- 2026-12-29 Rule `run.occurs-count`: `in-range` (IBM, ISO1985, RM), `zero-for-one` (MF), `up-to-maximum` (GC, PROBE66 measured with eight -std).
- 2026-12-29 `Cut.least`, `Operation::CheckOccurrences` (INITIALIZE of all, SEARCH); Java has the check in Cobol.java for every length, which also lifts its refusal of a count with a sign.
- 2026-12-29 12:48 PM: closed, in main with 8812a33b6, e328ef310.

## Time

- 2026-12-29 07:35 → 07:54 runtime-engineer (pages, measurement, rows, code, tests, docs; nothing compiled)
- 2026-12-29 07:54 → 08:11 runtime-engineer (URR060 and the answers to review 1, no machine)

## Result

Written, **nothing compiled or tested**. Uncommitted in the worktree together with the corrections of T0979; both as one patch on a632f396f: ~/.cobaltite/logs/t0893/t0979-t1014-on-a632f396f.patch. Text part of the precheck: clean. With the older program only the rows which do not change could be confirmed.

**On the machine:** as T0979 (hashes.tsv and Unspecified.java first), and the whole of cobaltite-rules (probe, releases, options_dump), cobaltite-interp, cobaltite-java, file_cases, table_cases, the compile tests of cobaltite-cli, design_cases, docs_contents, manual_pages, precheck.

**Affected** (docs/using/occurs-count.md, en, zh, ja)
- A count below the first number of OCCURS ran and now ends the run: MF (not 0 for `1 TO`), IBM, ISO:1985, RM, also 0 for `1 TO` in the last three.
- SEARCH with a count above the second number ends at once; it could find something before.
- Java: a count outside the range was not checked at all in the length of a group; now as run. Translate again.
- To do: `0 TO` or the least number really used in OCCURS, a condition, or a rule file with `occurs-count = "up-to-maximum"`.

## Notes for others

- T0989: its `min` in cobaltite-ir/src/markup.rs has the same limits for MF, by its own code. At the merge it should come from `rules.occurs_count.least(..)`; for the others it has 0 so far. Where the table is the last item of the group, the check of the group comes first: "in G is 1, and has to be from 2 to 4" in place of "of T is 1 …". Its test has an item behind the table and is not touched. Both change CobolMarkup.java and markup.rs of cobaltite-java.
- A count from 0 to below integer-1 is the point URR060 for MF, IBM and ISO 1985; RM (error 102), a negative count and one above integer-2 stay plain stops.

### Decisions (PM, 2026-12-29)

- IBM calls a count outside the limits undefined, so it is a registered point: refused by default, at `unguaranteed` it runs with a warning as today. The same wherever the page does not say that the run stops. Programs with `1 TO n` and a count of 0 are common, and one setting has to be enough for them.
- The limits come from one place: T0989 uses `rules.occurs_count.least(..)`; whoever is merged second does it.

## Review 1 (RETURN)

Round 2 of T0979, T0893 and T1014. I read the uncommitted worktree /home/demo/Workspaces/koopa-rs-t0893-audit-tables-sort. The new code is not compiled. The runs below used the older main binary, on code paths the patch does not change.

**T0979: PASS by reading** (still to be compiled and tested). Points 1 to 7 and 10 to 12 are answered. The IBM refusal follows LR p. 360 with the Glossary p. 864, and the guides say the same in en, zh and ja.
**T0893: RETURN**, for one small point (4). Point 8 is answered.
**T1014: RETURN**, for 1, 2, 3, 5 and 6. URR060 is not in the tree yet, so I did not review it.

Must fix

1. **T1014: CALL BY REFERENCE stops a program that is right by IBM's page, and Java differs.**
   - Page: LR 6.5 p. 210 (4.2 p. 199). If nothing follows the group, CALL ... BY REFERENCE uses the maximum length, so the count "does not need to be set".
   - Code: `argument_of` (cobaltite-ir/src/calls.rs, near line 886) keeps the cut. `argument_range` then evaluates it (cobaltite-interp/src/lib.rs:1356, cobaltite-llvm/src/emit.rs:4218).
   - Input: `CALL "FILLS" USING N T`, where the called program sets N, or a group with its own count.
   - Run: with a count of 9, IBM, MF and GC all stop at the CALL. By the new code IBM also stops at 0 for `1 TO`, the usual state before such a call. MF stops at 0 or 1 for `2 TO`.
   - Java drops the cut (cobaltite-java/src/calls.rs:1141). Its generated code has no check, so it goes on.
   - Fix: no cut for this argument where nothing follows the group. Add rows for the count outside and inside, for IBM and MF, in all three ways. I did not look up what the MF pages say of CALL.

2. **T1014: WRITE FROM does not treat the record as a receiver.** The data loss is older and was missed before; the new stop makes it worse.
   - Code: `record_of` (cobaltite-ir/src/files.rs:1458-1474) moves into `self.place`, not `target()`. RELEASE FROM uses the same function; check REWRITE FROM too.
   - Page: LR 6.5 p. 210 names WRITE, REWRITE and RELEASE `identifier FROM`. HRLHLHPDF40F, rule 4b, gives a receiver with its own count the maximum length.
   - Run: `VN` = 1, `VE OCCURS 1 TO 5 DEPENDING ON VN`, `WRITE VR FROM "3ABC"`. The record is `3A` and two X'00' under IBM, MF and GC. `MOVE` then `WRITE` gives `3ABC`.
   - With 9 in `VN` it stops, though the source brings the right count. By the new code, 0 before the first WRITE FROM also stops (IBM `1 TO`, MF `2 TO`).
   - Java has the same loss: `vr.part(1, 1 + vr.vn()).set(w)`.
   - Rows 294 to 296 have no FROM. Add WRITE, REWRITE and RELEASE FROM, READ and RETURN INTO, and STRING and UNSTRING INTO, with a wrong count before the statement.

3. **T1014: `SET P TO ADDRESS OF T` stops for a wrong count.** The address does not depend on the length.
   - Code: `Address::Of` calls `within` (cobaltite-interp/src/pointers.rs:157), and `place` in LLVM.
   - Run: it stops at 9 under IBM, MF and GC. By the new code it also stops below integer-1. Java refuses the statement. There is no row.

4. **T0893: four `ok` rows expect contents above a lowered count**, the same fault as my point 5.
   - TABLE-255 (FILLER `c`), 256 and 258 (`a(3)` = 3), and 262 (third occurrence `3`).
   - HRLHLHPDF40F calls these contents unpredictable.
   - design/tables-sort.md:49 says such rows do not lower the count, which is not true of these. Set the bytes through the REDEFINES after lowering the count, or do not show them.

5. **T1014: Java is raised to ✔ too early** (docs/dialects/compatibility/README.md:1044, also zh and ja).
   - Still refused: comparing such a group with a figurative constant (`what_is_refused` in cobaltite-java/tests/programs.rs keeps that test), ADDRESS OF it, and CALL with a part of it.
   - Keep ◐ and name these. The sign restriction is lifted.

6. **T1014: guide and "Affected" are incomplete.**
   - docs/using/occurs-count.md (en, zh, ja) does not mention CALL, READ and RETURN INTO, WRITE and RELEASE FROM, UNSTRING, JSON and XML, or ADDRESS OF.
   - Add what holds after 1 to 3, with a tested example of a count that the called program or the FROM item sets.

For URR060

- LR p. 210 wants the count in range also when an item **subordinate** to the table is referenced. So `E(1)` with a count of 0 is undefined for IBM too, and runs without a word. TABLE-291 covers MF only. Your decision: include it in the point, or state it in the guide and add an IBM row.
- /home/demo/Workspaces/koopa-rs/.claude/ledger/tasks/T1014-*.md still says "not a registered point" under Notes, against your decision.
- The IBM comment and `"run.occurs-count" = "manual"` in IBM-run.toml must then change too.

Minor

- design/tables-sort.md:527 says each table in JSON and XML is checked in the same way. In this tree the interpreter passes only `t.max` for them (cobaltite-interp/src/markup.rs:72), so a low count of a table that is not last goes unnoticed until T0989 is merged.
- TABLE-045 is `refused`, while 266, 267 and 269 to 280, with the same behaviour, are `ok`. Use one state.
- No row has an MF group with an item behind the table (NOODOSLIDE) and a low count.

Checked, nothing found (by reading)

- MOVE both ways, READ INTO, STRING and UNSTRING INTO: the receiver goes through `target()`, except where GnuCOBOL's rule differs.
- READ itself does not look at the count, and FD records of different lengths are read whole. SEARCH and `ALL` pass `least` in run, compiled and Java.
- FUJITSU and HITACHI programs were not executed before either, so the missing rule stops nothing new.

Lines for .claude/skills/task-work/cases.md

- A check added to a length: list each statement that needs only the address or the maximum length (CALL BY REFERENCE, ADDRESS OF, every INTO and FROM), with a wrong value before it that the statement itself or the called program corrects.
- A receiver rule: every implicit MOVE (WRITE, REWRITE and RELEASE FROM; READ and RETURN INTO) gives the same bytes as the written MOVE.

### Decisions on the review (PM, 2026-12-29)

- The older loss of bytes in WRITE, REWRITE and RELEASE FROM (point 2) is corrected here.
- An item inside the table used while the count is outside its limits (IBM LR p. 210) is not refused: filling E(I) before the count is raised is common. The guide states it as a known limit, with an IBM row.

## Answer to review 1

Worktree /home/demo/Workspaces/koopa-rs-t1014-point, on the snapshot 91538ed70 which was reviewed; nothing compiled or tested. Patches: ~/.cobaltite/logs/t0893/t1014-review-and-urr060-on-91538ed70.patch (only the new part), all-on-a632f396f.patch (all three tasks).

- Point 1: `passed_whole` (operands.rs): no count at CALL and INVOKE BY REFERENCE, nor BY REFERENCE to a section, where nothing follows the group. Micro Focus: HRLHLHPDF804, the called program has the same storage area. Storage of a LINKAGE SECTION can be shorter than all occurrences, so there the group counts with none; a program like that runs today and would have stopped (TABLE-335). TABLE-329 to 335.
- Point 2: `received` for the record of WRITE, REWRITE and RELEASE FROM (HRLHLHPDFC0E, FB05, FB03). TABLE-340 to 349, with READ and RETURN INTO, STRING and UNSTRING INTO. The older program shows the loss in 340, 342, 344 and 349.
- Point 3: `without_counts` in `address_of`; Java drops the count too, so it should now take ADDRESS OF such a group. TABLE-336, 337: if Java still refuses them on the machine, name it in the README row and in JAVA_NO of the generator.
- Point 4: the bytes are set after lowering (255, 262), or a(3) is not shown (256, 258).
- Point 5: ◐ with the comparison with a figurative constant, STRING INTO and ACCEPT with the count outside, CALL with a part.
- Point 6: guide with all named statements, a second example with CALL and one with FROM, both in its test; an occurrence used with a wrong count is a known limit there, TABLE-338 for IBM.
- Minor: the JSON sentence in the design and the guide; one state for the stops; TABLE-339 (NOODOSLIDE, item behind, low count) is a defect until T0980. `"run.occurs-count" = "manual"` stays in IBM-run.toml, as the limits are of the manual; its comment names URR060.
- URR060: `run.occurs-count` has the new value `in-range-or-ends` for RM; the rest in design/tables-sort.md.

**Affected, in addition:** WRITE, REWRITE and RELEASE FROM write all of the FROM item; before, the record was cut at its earlier count. CALL BY REFERENCE and ADDRESS OF no longer stop with a count above integer-2.

## Review 2 (RETURN)

**T1014: RETURN (two small points, no code change needed). T0893 point 4: PASS.**
By reading only: nothing of the new code was compiled or run. The only runs were cobc 3.2 and the older main binary, on scratch programs.

**T1014, to correct before the commit**
1. **The guide is wrong for two standards of GnuCOBOL.** docs/using/occurs-count.md (en, zh, ja) says without limit that WRITE, REWRITE and RELEASE FROM "now write all of what follows FROM".
   - `received` (crates/cobaltite-ir/src/operands.rs) returns early for `MovesAsGnuCobol`, so `-std=ibm` and `mvs` still cut. The code is right; name the exception.
   - Measured with cobc: count inside the record and 2 before, `WRITE R FROM "5ABCDE"`. `default`, `mf`, `rm` and `cobol85` write `5ABCDE`; `ibm` and `mvs` write `5AB` and three X'00'. The written MOVE plus WRITE gives the same bytes in all six.
2. **The FROM change has no test or evidence for GC, and none for RM.** Rows 340-349 are MF and IBM; the guide test runs FROM for MF, IBM and ISO. Older main cuts under GC (`5AB`), so the result changes there. Add rows for GC (whole), GC `-std=ibm` (cut) and RM (whole), and put the measurement in docs/evidence/README.md. I measured WRITE only, so REWRITE and RELEASE are still to be measured.

**T1014, your questions**
3. Earlier points 1 to 6 are answered in code, rows and guide. LINKAGE and BASED storage passed on is safe: interpreter and LLVM both take the length from the real end of the area (TABLE-335).
4. URR060 pages are right. MF HRLHLHPDF40F 4b and ISO VI-27 give only the range; IBM says "undefined". RM names error 102, so a plain stop is right. It is also right below 0 and above integer-2, where the table has no such occurrences. Default and `unguaranteed` are both tested at the place, in run, compiled and Java.
5. FROM pages: FC0E and FB05 say MOVE, and that the earlier contents have "no effect". FB03 says only MOVE, which is enough. IBM LR 6.5 p. 210 names all three statements, and the RM manual has the same MOVE rule. For ISO I did not look up the page.
6. The guide has who, old and new, the changed file contents and the remedy, equal in en, zh and ja. Its examples are tested.

**T1014, minor**
7. TABLE-344 claims "contents before have no effect" for FB03, which does not say it. TABLE-345 calls the INTO group "the record".
8. TABLE-267 is `ok` and does not name URR060, but 269, the same kind of stop, is `refused` and does.
9. Doubt: MF with ODOSLIDE and an item after the group still checks the count at CALL BY REFERENCE. HRLHLHPDF804 says only "same storage". The guide states the limit, but only IBM's page supports it.
10. On the machine, look first at Java for TABLE-336 and 337 (ADDRESS OF). I did not confirm that Java supports it.

**T0893 point 4**
11. TABLE-255 to 262 now set the bytes after the count is lowered, or show only the occurrences up to it (`Q1Q2Q.`). They no longer rest on what HRLHLHPDF40F leaves open.

**For cases.md:** "A rule shared by all dialects is changed: a row for each dialect that takes the path, GnuCOBOL by `-std` where its rule differs, and the guide names the exceptions."

### PM decision, 2026-12-29

ODOSLIDE and CALL BY REFERENCE of a group with an item behind it: Micro Focus does not check the count (HRLHLHPDF804: the same storage); only an argument that itself lies behind the table needs it. IBM stays as it is.

## Answer to review 2

Same worktree; nothing compiled. Patches renewed in ~/.cobaltite/patches/batch294/: t1014-review-and-urr060-on-91538ed70.patch, all-on-a632f396f.patch.

- Points 1 and 2: measured with cobc 3.2 for WRITE, REWRITE and RELEASE FROM: default, mf, rm, acu, cobol85 and cobol2014 move all; ibm, mvs and `-fodoslide` (also `$SET ODOSLIDE`) move only as much as the number says before, and the rest of the record stays. Guide in three languages, docs/evidence/README.md, rows TABLE-353 to 355 (GC), 356 to 358 (GC with the rules of ibm; the harness takes `GC+IBM`), 359 to 361 (RM, LR pp. 121, 390, 395, 438), 362 (GC with ODOSLIDE). The older binary cuts in the rows of GC and RM.
- Decision on ODOSLIDE: `passed_whole` has no condition for Micro Focus; IBM as before. TABLE-350 (the group), 351 (an item behind the table stops), 352 (IBM stops). Java has not yet the places of ODOSLIDE, so 351 and 352 are `no` there.
- Minor: 344 and 345 worded by their pages; 267 is `refused` and names URR060.

**Affected, in addition:** WRITE, REWRITE and RELEASE FROM write all of the item under GC and RM too, but not under GC with ibm, mvs or ODOSLIDE.
