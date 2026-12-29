---
id: T1099
title: Micro Focus - record areas of the FILE SECTION start with the byte of DEFAULTBYTE
short: MF 文件记录区初始值
state: merged
priority: high
size: S
estimate_h: 2
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1065-t1105-joined
branch: t1065-t1105-joined
depends: [T1065]
claims: [crates/cobaltite-ir/src/lower.rs]
progress: 100
batch: 296
commits: [65bfe80e8]
---

## Brief

The record area of a file of the program starts with bytes 0 without a word. HRLHLHCPRO01U052 gives internal data items in the File Section the byte of DEFAULTBYTE (`cleared` in ir/src/lower.rs leaves files out). Check the page and the other versions, whether OPEN or READ AT END says anything of the area, then change it in run, compiled and Java with rows, tests and the guide (as T1065 does).

## Cases

FILES-708 to 711 in design/cases/files.tsv: DEFAULTBYTE"32" with a called program and CANCEL; DEFAULTBYTE"0"; INIT-BY-TYPE (WORKING-STORAGE only, so the byte of DEFAULTBYTE); WRITE of a record set only in part.
Not affected: EXTERNAL files (no page), other dialects (cobc -std=mf has LOW-VALUES there), HOSTFD (UFI039 and UFI040 stay; `unguaranteed` shows the bytes as without HOSTFD, now spaces).

The rows are FILES-730 to 734 now (T0921 has 700 to 712). FILES-734: object reference null, pointer has the byte of DEFAULTBYTE.

## Log

- 2026-12-29 11:20 Object references in the record area of a file are null at first (HRLHLHPDF40R); pointers as own ones. Patch ~/.cobaltite/patches/batch295/T1065-T1080-T1099-v2.patch (whole, on 01b71fc74; replaces T1065-T1080.patch and T1099-on-T1065-T1080.patch).

- 2026-12-29 11:09 Page checked: the sentence is in HRLHLHCPRO01U052 of ED 2.1 and 3.0 to 11.0, hii1742953030835 of VC 12.0 and lhcpro of SE 4.0 SP2; cyadir of OC 4.1 and SE 2.0 has DEFAULTBYTE for the whole Data Division. READ which fails leaves the area undefined, OPEN tells nothing. One change in `cleared` (cobaltite-ir/src/lower.rs): run, compiled programs and Java all start from that memory. Not compiled, no test run. Patch ~/.cobaltite/patches/batch295/T1099-on-T1065-T1080.patch.
- 2026-12-29 11:41 the five points of review 1 done in v3 (EXTERNAL files, FILES-733 names three_ways, SD row, status.md, comment in MF-run.toml); joined on batch294. Found at the join: batch294 sets the null byte of COMP-6"1" only outside files; with record areas of spaces it was a space there. Now set in file and EXTERNAL records, FILES-739.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 11:11 → 11:20 grammar-engineer

- 2026-12-29 11:06 → 11:09 grammar-engineer
- 11:26 to 11:41 (with the join)

## Result

- 2026-12-29 14:05 Committed as 65bfe80e8 on t1065-t1105-joined (base f8c6d4dc7), with T0921, T1065, T1075, T1078, T1080, T1099, T1105, T1106, T1119. Pool runs: cargo check without warnings; every named test and changed table green (file_cases, table_cases, call_cases, arithmetic_cases, compile, interp, java and rules whole once and then what was red, lint, three_ways for the changed programs). DISPLAY of PIC 9(4) COMP-5 with spaces is 08224.

cargo check: as T1065. No test run.

Waits for a machine: check, cobaltite-interp, cobaltite-java, file_cases, call_cases, compile, three_ways, rules, precheck. Expect other tests of Micro Focus files to show spaces where they showed X"00": each is to be explained, not only changed.
- FILES-730 to 739. Joined tree: /home/demo/Workspaces/koopa-rs-t1065-joined (branch t1065-t1078-t1075-joined on batch294 569d9b11d, uncommitted; patch ~/.cobaltite/patches/batch295/T1065-T1080-T1099-T1078-T1075a-joined.patch)

## Notes for others

## Review 1 (RETURN)

T1078-v2: **PASS**. T1065: **PASS on the code** (one word in a row fails a test). T1080: **PASS**. T1099: **RETURN**, small: the page supports the main rule; the EXTERNAL file is the open point.
By reading, plus 2 small programs with main's binary of 00:53. No test of either patch has run, so all four still need a commit with test counts.

**T1099: the page and the results**
- HRLHLHCPRO01U052 (ED 2.1) says it plainly: "internal data items in the File Section are initialized in accordance with the setting of the DEFAULTBYTE Compiler directive". This holds at the first call and after CANCEL. INIT-BY-TYPE is for Working-Storage only. So spaces by default are right and bytes 0 were wrong.
- OPEN: no page says that it changes the area, and the patch does not change it there.
- READ at end: the area is undefined after it, and it stays as it was. After AT END on an empty file it now shows spaces, not X"00".
- WRITE of a partly set record: the unset rest is written as spaces (FILES-733).

1. **EXTERNAL files keep bytes 0 without a word, and the reason given does not hold.** Program: `FD F EXTERNAL. 01 R PIC X(4).`, then `IF R = LOW-VALUES`. It is true today, and the patch leaves `first: 0` for `of_file: true` in lower.rs.
   - The evidence calls this "not settled". But cyadir of Object COBOL 4.1 and Server Express 2.0, cited in the same section, says "each otherwise undefined byte of the **Data Division**". That includes the File Section, EXTERNAL or not.
   - An older book counts where the current ones are silent. So use the DEFAULTBYTE byte there too, with a row and a test. If you read the pages otherwise, it needs a registered point; a silent 0 is neither.
2. **FILES-733 has `java` = `yes`, but the only test named is compile.rs, which runs run and compiled.** Add the fixture to a Java test, or name three_ways.
3. **No row for an SD record.** Main shows LOW-VALUES there, and by the code it becomes spaces. The page says "File Section", so that is right, but it needs a case.
4. **Guide, docs/using/status.md (en, zh, ja):**
   - The WRITE row says "`REST` is spaces in the file". Its test is ORGANIZATION SEQUENTIAL only. Say what a LINE SEQUENTIAL file gets, where trailing spaces and X"00" are treated differently, and test it.
   - Add the test `IF R = LOW-VALUES` after AT END on an empty file: true before, false now.
5. MF-run.toml, comment at `data-without-value`: it still says "It is for WORKING-STORAGE, with its EXTERNAL records". Add the record areas and HRLHLHCPRO01U052.

**T1065**
1. **design/cases/calls.tsv, CALLS-624: `java` is `refused`.** That word is not allowed there (`WAYS` in design_cases.rs: yes, read, no, n/a, not looked at), so `design_cases` fails. Write `no`; Java refuses EXTINDEX in places.rs:48.
2. The points of review 1 are done:
   - Object references are null in run, compiled and Java, also in tables and at level 01, with a test in each way.
   - Pointers are in the guide with old, new and what to do.
   - java.md and national-dbcs.md are corrected in three languages, and `X"202020"` is back.
   - design/calls.md says that the first program decides.
3. ISO2002"2" would make pointers null (HRCDRHCDIR3V), but the directive is refused, so nothing is missing.

**T1080**: the line taken out of three_ways/differences.tsv stays unproven until three_ways runs with a javac that has the this-escape lint. The IBM half is T1100.

**T1078: `check_occurrence`**
- It now checks the subscripts, then the OCCURS DEPENDING ON count, then the part against the occurrences which are there. That is the order of `within` in run (interp lib.rs), with the same text.
- It also covers an argument which the program reads. My doubt of review 1 is settled, with a compile fixture and Java cases for IBM and MF.
- An OCCURS DEPENDING ON inside another table is not checked by it, but Java refuses such a group at translation (tried with IBM, and with MF and ODOSLIDE). So nothing is silent there.
- BY VALUE, INVOKE and WHENEVER ... DO CALL have tests now, and the guide says what to do in three languages.

**For the join:** T1065 rewrites row CALLS-600, and T1078 adds its rows directly behind the old one. Expect a conflict there; keep T1065's text ("IBM: ...").

Proposed line for cases.md: "A new start value or rule for record areas: FD, SD, EXTERNAL file, SAME RECORD AREA, and what each organization writes of it."

## Review 2 (PASS)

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

## Review 3 (PASS)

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
