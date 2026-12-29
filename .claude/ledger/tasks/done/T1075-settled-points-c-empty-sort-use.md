---
id: T1075
title: Micro Focus: two points settled by the web search - c"" is one space (UDT063), SORT goes on after a USE procedure (UFI043)
short: MF：两处已查明的行为
state: merged
priority: high
size: S
estimate_h: 2
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1065-t1105-joined
branch: t1065-t1105-joined
depends: [T0965]
claims: [crates/cobaltite-ir, crates/cobaltite-rules (unspecified), crates/cobaltite-java]
progress: 100
batch: 296
commits: [65bfe80e8]
---

## Brief

Evidence: docs/evidence/micro-focus.md#mf-web-search-of-points (1cd72680a). UDT063: c"" is one space in native code (COBCH1178 son1742953227627, COBCH1010 qbf1742953214218): run it, retire the code. UFI043: SORT goes on after the USE procedure unless SORT-RETURN is set to 16 (HRLHLHPDFC04); the file with the error and MERGE stay open. Same in run, compiled, Java; rows, tests, guide.

## Cases

LIT-011, LIT-029, LIT-031 to 035, NUM-282 (part 1); FILES-683, 684, 686, 687, 860 to 870, 872 (part 2).

## Log

- 2026-12-29 12:03 review of part 2 answered: rows FILES-860 to 870 and 872 (741 to 744 and 796 were taken). Not compiled.

- 2026-12-29 11:41 part 1 ("" and c"") written and joined; part 2 (SORT) written on T0921 b4ca09afb, as UFI043 is only there. Nothing compiled.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time


- 11:21 to 11:41, with other tasks between

## Result

- 2026-12-29 14:05 Committed as 65bfe80e8 on t1065-t1105-joined (base f8c6d4dc7), with T0921, T1065, T1075, T1078, T1080, T1099, T1105, T1106, T1119. Pool runs: cargo check without warnings; every named test and changed table green (file_cases, table_cases, call_cases, arithmetic_cases, compile, interp, java and rules whole once and then what was red, lint, three_ways for the changed programs). LIT-033 (an item without PICTURE, with VALUE) stays a defect here: it needs the rule picture-from-value of T1062.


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

## Review 2 (PASS)

Batch 295, four patches (/home/demo/.cobaltite/patches/batch295/). **PASS on the code: T1065 (rest), T1099, T1075 (parts 1 and 2), T1106. RETURN: T1105, guide and one test only.**
By reading, plus small programs with main's old binary. Nothing is compiled and no test has run, so each PASS still needs a commit with test counts.

**T1105: RETURN (the code is right)**
1. **The guide says the opposite of what the code does, for a program that ran before.** docs/using/json-tables.md:46 (en, zh, ja): "A group which ends with the table ends with its last occurrence, and the storage behind can be used."
   - Failing program: `01 n pic 9 value 1. 01 rr. 03 g. 05 t pic x(40) occurs 1 to 3 depending on n. 03 k pic x. 01 r redefines rr. 05 pic x(80). 05 d pic x(40).` with `json generate d from g`.
   - Main's binary shows `{"g":{"t":["v"]}}`.
   - In the new tree `slides` (`is_whole`, `has_more_behind`, crates/cobaltite-ir/src/lower.rs) gives `g` all of its room, because `k` follows it in the record. So the run ends with "D overlaps another item of the same statement". HRLHLHPDF40F supports that ("all group items containing the table").
   - The table there tells users that older versions refused this. For this shape they ran it.
   - To do: say "record" instead of "group" in the three languages, add old and new for this shape, and add the shape to JOD-014 and its test. The evidence and design pages already say "record".
2. Same page, line 42: with URR060 accepted, "a number below 0 or above the upper one still ends the run". `XML GENERATE` with 0 also ends (UXJ002). Say so, there and in row JOD-073.

What I checked and found right:
- UXJ031 retired: HRLHLHPDF40F settles it, and the registry, Java, inventory and docs (three languages) agree.
- URR060: run, compiled and Java use the same range and texts. -1 and 5 stop at every level. The default, `measured` and `unguaranteed` are tested for JSON GENERATE, XML GENERATE and JSON PARSE.

**T1106: PASS**
- The page of the directive decides which number of occurrences HRLHLHPDF40I means, so writing the whole record is right. By hand, FILES-873 and 874 give the expected lengths. The old binary gives the same output for 874, also with spaces in the count first.
- The guide is right that older versions refused 873: the old binary does.
- Note: in FILES-873 the second record relies on `Z` staying in the area after WRITE. Move it again before the second WRITE.

**T1075 part 2: PASS**
- All three points of review 1 are answered. 16 now ends the SORT at the next RELEASE or RETURN, its own included, as HRLHLHPDFC04 says. The guide has the 0 in SORT-RETURN. The rows and VERSION 47 are changed.
- **UFI060 is reached.** At the default: FILES-864 (last file of GIVING), 866 (OUTPUT PROCEDURE), 872 (MERGE). At `unguaranteed`: FILES-865. Each in run and compiled. Java refuses SORT-RETURN as a whole, and the guide says so.
- Java passes `is_merge` too, so SORT goes on and MERGE stays UFI043 there (FILES-683 to 687, 869).
- Notes:
  - MERGE with 16 before GIVING (FILES-870) ends with "it is not known what SORT does with 16 ...". That is an unregistered refusal and names the wrong statement. It is older than this patch; make it a task.
  - docs/dialects/compatibility/README.md:153 names UFI043 but not UFI060.
  - Unspecified.java must be written anew, as the task file says.

**T1075 part 1 (in the joined patch): PASS.** New since my last review is NUM-282: `MOVE ""` to a number moves zero. That follows from message 1010 (one space) and HRLHLHPDFA02 (a literal that is no integer gives an error and zero).

**T1099: PASS.** Nothing new in it beyond FILES-871, below.

**T1065, the rest: PASS**
- CALLS-649: the null byte in an EXTERNAL record is set through `nulls_of`.
- FILES-871: HRLHLHPDF40K says the records of an FD are implicit redefinitions, and compatibility-guide-32 includes the byte in any redefinition of the group. The expected 7 bytes are right.
- CALLS-652: with an OCCURS DEPENDING ON among the arguments, Java now checks them in their order, as `parameters_for` does in run.
- Notes:
  - Row CALLS-652 says "IBM and MF", but both of its tests are MF only. Add IBM or correct the row.
  - Two bad subscripts and no OCCURS DEPENDING ON: if the program reads the first argument and not the second, Java reports the second and run the first. Both end at the CALL.
  - Doubt: FDCLEAR fills the whole area after each WRITE, so the null byte of COMP-6"1" may be gone from the second record on. I did not follow it; no case has the two together.

**Proposed line for cases.md:** "A rule about 'something behind the table': behind it in the group, and behind the group in the record. Both in the guide and in a test."

Program for T1105: /tmp/claude-1000/s/124976812947/scratchpad/b295/g.cbl
