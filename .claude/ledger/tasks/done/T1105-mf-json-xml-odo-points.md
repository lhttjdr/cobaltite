---
id: T1105
title: MF JSON and XML: URR060 at unguaranteed, and what UXJ031 rests on
short: JSON/XML 与可变表的未定点
state: merged
priority: medium
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1065-t1105-joined
branch: t1065-t1105-joined
depends: [T1078]
claims: []
progress: 100
batch: 296
commits: [65bfe80e8]
---

## Brief

1. URR060=unguaranteed does not help JSON and XML: their own check of each table still ends the run (interpreter, native, Java). Shall it follow the point? 2. UXJ031 cites two rules of HRLHLHPDF40F, but the rule of NOODOSLIDE now decides the length elsewhere (af483a839): read again whether it is settled. Rows in design/cases/json-after-odo.tsv, tests in the three ways, guide json-tables.md.

## Cases

design/cases/json-after-odo.tsv: JOD-008, 014, 068, 069 changed, JOD-073 new (URR060 accepted: count 0, 1, -1, 5; item behind the table or none; GENERATE, SUPPRESS, XML, PARSE).

## Log

- 2026-12-29 12:18 written on b294-fix-rest (f206bc639); rustfmt syntax and javac clean, not compiled, no test run.
- 2026-12-29 14:24 the two lines of found.md (subscript outside its table in JSON and XML under NOBOUND and NOBOUNDOPT) written by reading, NOT compiled and not in the commit: ~/.cobaltite/patches/batch296/json-xml-subscripts-outside.patch (TABLE-618 to 622; also under BOUND for a table of tables, run and compiled). The clippy finding of the precheck of 65bfe80e8 (`_` in hostfd.rs and unknown.rs) is corrected in ir-named-variants.patch there, not compiled either. Both lie uncommitted in the worktree. To run: check, precheck, cobaltite-ir, table_cases, compile, interp markup, mf_hostfd.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- up to 2026-12-29 12:18 runtime-engineer, together with T1106

## Result

- 2026-12-29 14:05 Committed as 65bfe80e8 on t1065-t1105-joined (base f8c6d4dc7), with T0921, T1065, T1075, T1078, T1080, T1099, T1105, T1106, T1119. Pool runs: cargo check without warnings; every named test and changed table green (file_cases, table_cases, call_cases, arithmetic_cases, compile, interp, java and rules whole once and then what was red, lint, three_ways for the changed programs). Review points 1 and 2 and the small notes done.

1. JSON and XML follow URR060: one check, `statements::occurrences_of_table`, for run, compiled programs and Java.
2. UXJ031 is settled and retired: with NOODOSLIDE a group with something behind the table has all of its room (HRLHLHPDF40F), so an item there overlaps it: the message for overlapping items.

Patch: /home/demo/.cobaltite/patches/batch295/T1105-on-b294-fix-rest.patch. Native VERSION is 48 (joined tree 46, T1075 part 2 47). Waits for a machine: check, interp, java (Unspecified.java compared), rules, compile, three_ways, precheck.

## Notes for others

## Review 1 (RETURN)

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

## Review 2 (PASS)

Batch 296, worktree /home/demo/Workspaces/koopa-rs-t1120-recursion-limit: **T1120 RETURN (one line of code and the guide). T1119 PASS. T1105 PASS. Both patches PASS by reading.** I built nothing. The patches are not compiled, and precheck has not run on 8fc13aec2. I did not write review-T1120.md, as I may not write report files; all details are here.
**T1120, 8fc13aec2**
1. crates/cobaltite-interp/src/lib.rs:914 stops valid programs which run on main. It counts `callers.len() * (Frame + memory of the program now called)`, so every open call of any program is charged with this one's memory, WORKING-STORAGE included.
   - Program: /tmp/claude-1000/s/124976812947/scratchpad/t1120/deep.cbl. A (LOCAL-STORAGE) calls itself 1000 deep, then A and B call each other 3 times; B has 2 MB of WORKING-STORAGE and a LOCAL-STORAGE SECTION. Main's binary ends it right in run and compiled.
   - By reading, the new run stops at the second call of B: about 1000 x 2 MB = 2 GB is counted, about 6 MB is used. Compiled counts only B's own open calls (cobaltite-native/src/programs.rs:359) and goes on.
   - prlimi 4.1.2 limits by the space really taken. Count that (what `activation` added, plus the frames), and add this program as a case. C6 M0 R6 G0 U6 = 36.
2. docs/using/control-flow.md:47 (en, zh, ja) gives only `ulimit -s` for compiled programs. They also stop at 1 GiB of LOCAL-STORAGE per program, and at 1 GiB of stack with `ulimit -s unlimited` (runtime/src/performs.rs:55), so raising it does not help there. In Java the heap (`-Xmx`) counts too: running out of memory gives the same message. C4 M0 R6 G0 U6 = 30.
Right: 60000 calls deep still run compiled with 8 MB of stack (main's binary; the new check keeps back 256 KiB). Files are closed on this end in compiled and Java, and output shown before stays. Java's extra thread hands errors and STOP RUN on as before.
Notes: Java gives no file:line and, with A and B calling each other, names the first in its list, not the one which found no room. A full Java stack can strike inside a WRITE, while run and compiled stop only at a CALL. Any OutOfMemoryError with two open calls of one program in the trace is told as "called again". Very large environments (over 256 KiB) use up the compiled reserve.
**T1119, part of 65bfe80e8:** HRLHLHPDF409 rule 2 and HRLHLHPDF40K support the longest redefinition for MF; CALLS-659 to 663 fit, and the guide has old, new and remedy in three languages. Note: the refusal holds for every dialect but MF, while the guide names only IBM, ISO and GC.
**T1105:** answered. json-tables.md says "record", and has the shape with the item behind the group, old and new, in three languages, with tests (micro_focus.rs:583, 629). -1, 5 and `UXJ002` are told too.
**ir-named-variants.patch:** only names the variants; the compiler proves it complete.
**json-xml-subscripts-outside.patch:** TABLE-618 to 622 are right by hand (e(5) is the 8 of z, e(0) the 6 of a, e(1 4) the 4, PARSE gives 719) and follow HRCDRHCDIR1H and 1I. Java still ends the run, not silently; docs/using/table-bounds.md:11 says so for every such subscript, and the cases have `java wrong`. That is an older gap and does not hold this up.
