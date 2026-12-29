---
id: T1065
title: Start bytes of EXTERNAL records are a point
short: EXTERNAL 初值未定义
state: merged
priority: high
size: S
estimate_h: 2
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1065-t1105-joined
branch: t1065-t1105-joined
depends: [T1034]
claims: [crates/cobaltite-runtime (external), crates/cobaltite-java]
progress: 100
batch: 296
commits: [65bfe80e8]
---

## Brief

HRLHLHPDF40R says the start value of an EXTERNAL record is undefined; run gives bytes 0 without a word. Register a point: raised when such an item is read before anything was stored in it, if that can be told; unguaranteed gives today's value.

## Cases

CALLS-619 to 622: start with DEFAULTBYTE"32", also in a called program and after CANCEL; DEFAULTBYTE"0"; INIT-BY-TYPE; zoned numbers. CALLS-600 is IBM only now.

CALLS-623 to 625: object references and pointers of an EXTERNAL record; EXTINDEX; two programs with another DEFAULTBYTE.

## Log

- 2026-12-29 pm: takes over T1080 (brief: tasks/done/T1080-external-start-bytes.md); its points are part of this task.

- 2026-12-29 12:03 review of the joined tree answered: CALLS-649 (null byte in a WORKING-STORAGE EXTERNAL record), FILES-871 (null byte in both records of an FD: settled by HRLHLHPDF40K and compatibility-guide-32), CALLS-652 (Java checks the arguments in their order). Not compiled.
- 2026-12-29 11:20 Review 1 answered: object references of EXTERNAL records are null in the three ways (`External::nulls`, `ExternalStart` in cobaltite-native, format 41 of the compiled programs; `Cobol.external(…, nulls...)`), kept rather than refused; guide says it for pointers; java.md and national-dbcs.md corrected; `but X"202020"` back; design/calls.md says that the first program decides. Patch ~/.cobaltite/patches/batch295/T1065-T1080-T1099-v2.patch (whole, on 01b71fc74; replaces T1065-T1080.patch and T1099-on-T1065-T1080.patch).

- 2026-12-29 11:05 The search changed the task: for Micro Focus it is no point. DEFAULTBYTE sets "each otherwise undefined byte of the Working-Storage Section" (xjs1742953131426 of VC 12.0), normally "all data items" (wal1742951264133), and EXTERNAL data are as at first when the run unit is activated (HRLHLHCPRO01U961). So bytes 0 were a wrong value; it is the byte of DEFAULTBYTE, 32 by default. `External::first` in cobaltite-ir, used by run, compiled programs and Java. Not compiled, no test run. Patch ~/.cobaltite/patches/batch295/T1065-T1080.patch, on 01b71fc74.
- 2026-12-29 11:41 CALLS-624 java `no`; joined, CALLS-600 has the text of T1065, native VERSION 46.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 11:11 → 11:20 grammar-engineer

- 2026-12-29 10:45 → 11:05 grammar-engineer

## Result

- 2026-12-29 14:05 Committed as 65bfe80e8 on t1065-t1105-joined (base f8c6d4dc7), with T0921, T1065, T1075, T1078, T1080, T1099, T1105, T1106, T1119. Pool runs: cargo check without warnings; every named test and changed table green (file_cases, table_cases, call_cases, arithmetic_cases, compile, interp, java and rules whole once and then what was red, lint, three_ways for the changed programs).

cargo check --workspace --tests: finished, no warnings. No test run.

Waits for a machine: check, cobaltite-java, cobaltite-interp, call_cases, file_cases, compile, three_ways, rules, precheck. The texts of external-numbers-without-value-mf.shows are expected from the rule and were not seen from a run.
- Joined tree: /home/demo/Workspaces/koopa-rs-t1065-joined (branch t1065-t1078-t1075-joined on batch294 569d9b11d, uncommitted; patch ~/.cobaltite/patches/batch295/T1065-T1080-T1099-T1078-T1075a-joined.patch)

## Notes for others

- Rows moved: CALLS-619 is CALLS-648, CALLS-620 to 625 are CALLS-653 to 658 (T1058, T1103 have the old ones; 650 and 651 are T1045's), LIT-031 is LIT-036 (T1068).

- IBM: what such a record starts with is undefined (6.4 PG p. 608); bytes 0 without a word stays, CALLS-600. A point for it needs marks of undefined bytes over programs and addresses, more than an S.
- Found, not changed: the record area of a file of the program starts with bytes 0, while HRLHLHCPRO01U052 gives "internal data items in the File Section" the byte of DEFAULTBYTE (`cleared` in cobaltite-ir/src/lower.rs leaves files out). A wrong value by that page; needs a task.
- The record area of an EXTERNAL file: no page settles it, bytes 0 as before.

## Review 1 (RETURN)

T1078, T1065 and T1080, by reading the patches. Nothing is compiled, so each still needs a commit with test counts. I ran only the old main binary, for today's behaviour.

**T1078: PASS on the code, once the row ids are changed**
- **To change before the join:** `CALLS-615` is also the new row in t1058-on-t1030.patch (MOVE, "keep"). Renumber one of them.
- **Right as it is:**
  - Run finds the range of every argument at the CALL (`parameters_for`, crates/cobaltite-interp/src/lib.rs:1332). Java now does so for parameters that are not used, only set, or not there.
  - A missing program with `BY REFERENCE E(I)` still reaches ON EXCEPTION in Java: only copies and addresses are checked before the lookup.
  - The check does not depend on a directive in run either.
- **Notes:**
  - CALLS-616 and 617 say "yes" for compiled, but their test runs only run and Java. Add a compile fixture, or rely on three_ways and name it.
  - BY VALUE, INVOKE and WHENEVER ... DO CALL are changed without a test of their own. The task file says so for these three.
  - The guide row in java-calls.md has old and new, but not what to do: correct the subscript before the CALL.
  - Doubt: `check_occurrence` drops `cut`. For a group whose OCCURS DEPENDING ON count is above its maximum, run ends at the CALL. Java may go on if the program does not use the parameter. Add a case.

**T1065: RETURN** (the main rule is right; two points)

The pages support DEFAULTBYTE for EXTERNAL records:
- xjs1742953131426: "each otherwise undefined byte of the Working-Storage Section".
- wal1742951264133: "all data items ... except ... VALUE". Its exclusion of EXTERNAL is only about the values by type.
- HRLHLHCPRO01U961: EXTERNAL data are in the last-used state except when the run unit is activated.
- HRLHLHCPRO01U052 says "internal" only, and the evidence note deals with that openly.

Numeric items also follow: COMP-5 PIC 9(4) is 8224, and zoned or COMP-3 spaces end the run when used. An own zoned item without VALUE does the same today (`ADD 1 TO Z` stops with X"202020").

1. **Object references in EXTERNAL records are no longer null.**
   - Program: `01 XO object reference external.` or `01 XG external. 05 OG object reference.`, then `if XO = null display "XO null" else display "XO not null"`.
   - The old binary shows null for both, and `invoke XO "foo"` gives the NilObject message.
   - After the patch the handle is X"20202020": "not null" without a word. Java reads the same bytes (`xo() == 0L` on the area).
   - Page HRLHLHPDF40R: "A data item of class object is initialized to null ... when storage for the data item is allocated." `cleared()` in lower.rs already does this for own records, but only for `Area::Own`.
   - HRLHLHPDF409 forbids EXTERNAL for class object, under the ISO icon, but we accept it. So either keep null at those places in all three ways, or refuse it with that page. It needs a case and a test.
   - Pointers become spaces, as own pointers do today. That is consistent, but name it in the guide: `IF P = NULL` changes from true to false.
2. **The docs still say something false.** docs/translation/java.md:1266, and line 509 in zh and ja, give the old signature `Cobol.external(record, name, size, program, canBeShorter)` and "the first program makes it, with bytes 0".

Notes:
- docs/dialects/compatibility/national-dbcs.md:255 (and :187 in zh and ja) says of GC+MF that EXTERNAL records are LOW-VALUES and "Whether Micro Focus itself does the same is not known". The second sentence is outdated.
- The shows line for E2 lost its bytes. Put `but X"202020"` back after the run.
- No case has an EXTERNAL index with EXTINDEX, or two programs with different DEFAULTBYTE. The code lets the first program decide; say so in design.
- The worktree has moved past the patch (record areas of files now start with DEFAULTBYTE too). I did not review that part.

**T1080: PASS for the second half; do not close the first**
- `final` for the class of a program with DECLARATIVES is sound: no generated class extends a program class. The line taken out of three_ways/differences.tsv is unproven until three_ways has run with a javac that has the this-escape lint.
- The first half (a registered point) falls away for Micro Focus only. For IBM the bytes 0 without a word stay (CALLS-600: "undefined", PG p. 608), as the task log says. Keep that open as a task of its own.

**Proposed line for cases.md:** "A new start value for storage: object references, pointers, indexes and SQL handles in it, each against the rule for own data."

Scratch programs: /tmp/claude-1000/s/124976812947/scratchpad/t1065/o.cbl, /tmp/claude-1000/s/124976812947/scratchpad/t1065/i.cbl, /tmp/claude-1000/s/124976812947/scratchpad/t1065/z.cbl

## Review 2 (PASS)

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
