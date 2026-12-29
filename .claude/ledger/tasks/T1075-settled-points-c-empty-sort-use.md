---
id: T1075
title: Micro Focus: two points settled by the web search - c"" is one space (UDT063), SORT goes on after a USE procedure (UFI043)
short: MF：两处已查明的行为
state: blocked
priority: high
size: S
estimate_h: 2
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1075-settled-points, /home/demo/Workspaces/koopa-rs-t1075-sort-goes-on
branch: t1075-mf-settled-points, t1075-sort-goes-on
depends: [T0965]
claims: [crates/cobaltite-ir, crates/cobaltite-rules (unspecified), crates/cobaltite-java]
progress: 90 (waits for a machine: the joined tree is not compiled and no test has run)
batch: 295
---

## Brief

Evidence: docs/evidence/micro-focus.md#mf-web-search-of-points (1cd72680a). UDT063: c"" is one space in native code (COBCH1178 son1742953227627, COBCH1010 qbf1742953214218): run it, retire the code. UFI043: SORT goes on after the USE procedure unless SORT-RETURN is set to 16 (HRLHLHPDFC04); the file with the error and MERGE stay open. Same in run, compiled, Java; rows, tests, guide.

## Cases

LIT-011, LIT-029, LIT-031 to 035, NUM-282 (part 1); FILES-683, 684, 686, 687, 860 to 870, 872 (part 2).

## Log

- 2026-12-29 12:03 review of part 2 answered: rows FILES-860 to 870 and 872 (741 to 744 and 796 were taken). Not compiled.

- 2026-12-29 11:41 part 1 ("" and c"") written and joined; part 2 (SORT) written on T0921 b4ca09afb, as UFI043 is only there. Nothing compiled.

## Time


- 11:21 to 11:41, with other tasks between

## Result


- Part 1: "" and c"" are one space, remark DAT014, UDT063 retired; in /home/demo/Workspaces/koopa-rs-t1065-joined (branch t1065-t1078-t1075-joined on batch294 569d9b11d, uncommitted; patch ~/.cobaltite/patches/batch295/T1065-T1080-T1099-T1078-T1075a-joined.patch). Alone: T1075-part1.patch. In batch294 MOVE "" to a number moves zero (NUM-282).
- Part 2: T1075-part2-on-T0921.patch: SORT goes on after OPEN or CLOSE; 16 in SORT-RETURN ends it at the next RELEASE or RETURN, also one the SORT does itself; none left is the new point UFI060; SORT-RETURN is 0 after a file left out (FILES-867, guide); native VERSION 47; READ, WRITE and MERGE stay UFI043. T0921's Unspecified.java has no rows for UFI043, UFI044 and UFI060: write it anew with COBALTITE_WRITE_UNSPECIFIED=1.

## Notes for others


- Not done: G"" and N"" (message 1011: one DBCS space).

## Review 1 (RETURN)

**T1099: PASS. The two join changes: PASS, with 2 rows to add. T1075 part 1 (`""`, `c""`): PASS. T1075 part 2 (SORT): RETURN.**
By reading only. I saw no compile error, but nothing is compiled and no test has run. All of it still needs a commit with test counts.

**T1075 part 2** (/home/demo/.cobaltite/patches/batch295/T1075-part2-on-T0921.patch)

Going on after a failed OPEN or CLOSE is a fair reading of HRLHLHPDFC04, since 16 in SORT-RETURN is how a sort is ended. The guide says in en, zh and ja that the output can lack records.

1. **How 16 ends the SORT is not what the page says.** The sentence after the one quoted in the evidence is left out: "The operation is terminated on the next RETURN or RELEASE statement" (HRLHLHPDFC04, ED 2.1 en). The patch ends it at once (`can_stop` in `sort_declares`, crates/cobaltite-ir/src/sorting.rs).
   - FILES-742, `GIVING h g`: the page opens g for OUTPUT before records are returned. So g.dat would exist and be empty, but the row expects `g 35`.
   - FILES-741, `USING f h`: h would be opened and one record read before the first RELEASE. So the status would be 00, but the row expects `next 35`. If h is missing too, its USE procedure would also run.
   - After the last file of GIVING there is no next RETURN, and the page is silent. For 16 set in an INPUT PROCEDURE before GIVING, main's binary refuses with "it is not known what SORT does with 16 in SORT-RETURN and GIVING". Here the SORT would end without a word.
   - To do: end at the next implicit RELEASE or RETURN, and refuse or register the case with none left. If you read "RETURN or RELEASE statement" as the written statements only, 16 with USING/GIVING is a registered point. Quote the sentence in the evidence, and correct the guide ("nothing more is read or written") in three languages.
2. **SORT-RETURN is 0 after a SORT which left a file out.** `sort_end` sets it to 0, which the page calls "successful". So `IF SORT-RETURN NOT = 0` after the SORT does not notice the missing records. No row and no guide line says so. Add a case, and either a guide line or a point if the page does not settle it.
3. **Join**
   - FILES-741 to 744 are also rows of T0990 (740 to 762): renumber.
   - `VERSION` in crates/cobaltite-native/src/meta.rs goes 42 to 43 here, but the joined tree has 46: it must become 47.
   - Unspecified.java has to be written anew, as the task file says.

**T1075 part 1**
- COBCH1178 and COBCH1010 say it plainly for native code.
- The operand, VALUE, ALL, `&`, LENGTH OF, the picture from VALUE, prototypes and the currency sign all follow it. SQL literals are not touched.
- UDT063 is retired in the registry, Java, the inventory and the docs in three languages. `""` was refused before, so no running program changes.

**T1099: all five points are answered**
1. EXTERNAL files have the DEFAULTBYTE byte (FILES-738), and the evidence gives the reason.
2. FILES-733 names three_ways.
3. The SD record is FILES-737.
4. The guide has LINE SEQUENTIAL and AT END in three languages (FILES-735, 736).
5. The comment in MF-run.toml is corrected.

CALLS-624 has `no`, and CALLS-600 kept T1065's text.

**Join changes**
- **`check_occurrence`** (crates/cobaltite-java/src/calls.rs): the signatures fit. For one argument the order is that of run: subscripts, count, part.
  - Doubt: the counts of all BY REFERENCE arguments are checked before any subscript. With `USING E(I) G` and both out of range, Java should name G's count where run names the subscript of E. The run ends at the CALL either way.
- **Null byte of COMP-6"1"** (crates/cobaltite-ir/src/lower.rs): right for one record. Two rows are missing:
  - A WORKING-STORAGE EXTERNAL record. design/mf-directives.md claims it, but FILES-739 tests only files.
  - An FD with two records: `01 R1 PIC X(7). 01 R2. 02 X PIC X. 02 A PIC 9(11) COMP-6.` R1 then starts with X"00" in its second byte, and a partly set R1 is written with it. Decide that and pin it.

**Proposed line for cases.md:** "A sentence quoted from a page: read the one after it. It often says when or where the effect happens."
