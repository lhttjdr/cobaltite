---
id: T1078
title: Java: a subscript out of range in an argument of CALL that the called program does not use
short: Java：CALL 参数下标越界未检查
state: merged
priority: high
size: S
estimate_h: 1.5
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1065-t1105-joined
branch: t1065-t1105-joined
depends: [T1041]
claims: [crates/cobaltite-java]
progress: 100
batch: 296
commits: [65bfe80e8]
---

## Brief

Found in the review of T1041: whether run and compiled programs stop for a subscript out of range in an argument that the called program never touches, and Java too, was not looked at. Compare the three ways, take the page (BOUND), add rows to design/cases of the calls and tests.

## Cases

CALLS-615 to 618 in design/cases/calls.tsv: subscript out of range in an argument BY REFERENCE the program does not use or has no parameter for; reference modification (start, length); an argument the program only sets; BY CONTENT to a program which is not there, with ON EXCEPTION. CALLS-623 to 625: BY VALUE, INVOKE, WHENEVER ... DO CALL.

The rows are CALLS-640 to 646 now (615 to 618 → 640 to 643, 623 to 625 → 644 to 646); CALLS-647: OCCURS DEPENDING ON above its maximum.

## Log

- 2026-12-29 11:20 Notes of review 1 done: compile fixtures argument-part-unused-mf, argument-subscript-set-mf, argument-occurrences-mf; remedy in the guide. The doubt was right: run ends at the CALL (HRLHLHPDF40F), Java dropped the count, also for an argument which the program reads; `check_occurrence` checks it now with `Cobol.occurrences`, and a part within the occurrences which are there. This code is new since the review. Patch ~/.cobaltite/patches/batch295/T1078-v2.patch (whole, on 01b71fc74; replaces T1078.patch and T1078-more-tests-on-T1078.patch).

- 2026-12-29 11:09 Tests for BY VALUE, INVOKE and WHENEVER ... DO CALL written (CALLS-623 to 625), not compiled. Patch T1078-more-tests-on-T1078.patch, on top of T1078.patch.

- 2026-12-29 11:05 run and compiled programs end at the CALL (`parameters_for`/`argument_range`, `call_found_to`; copies are made before the program is looked for); Java checked only what it passes. `check_copied` and `check_occurrence` in crates/cobaltite-java/src/calls.rs. Not compiled, no test run. Patch ~/.cobaltite/patches/batch295/T1078.patch, on 01b71fc74.
- 2026-12-29 11:41 joined on batch294, where the number of occurrences has a least value and the point URR060: check_occurrence now uses check_counts and length_after of that tree instead of its own Cobol.occurrences. This is new since review 2.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 11:11 → 11:20 grammar-engineer

- 2026-12-29 11:08 → 11:09 grammar-engineer

- 2026-12-29 10:50 → 11:05 grammar-engineer

## Result

- 2026-12-29 14:05 Committed as 65bfe80e8 on t1065-t1105-joined (base f8c6d4dc7), with T0921, T1065, T1075, T1078, T1080, T1099, T1105, T1106, T1119. Pool runs: cargo check without warnings; every named test and changed table green (file_cases, table_cases, call_cases, arithmetic_cases, compile, interp, java and rules whole once and then what was red, lint, three_ways for the changed programs). A group BY REFERENCE with OCCURS DEPENDING ON above its maximum is not looked at (passed_whole on main, HRLHLHPDF804), so CALLS-647 and 652 are changed and 668 is new. DO CALL takes names only (8-13): a subscript is refused (CALLS-646).

cargo check --workspace --tests: finished, no warnings. No test run.

Waits for a machine: cobaltite-java, compile (argument-subscript-*), three_ways, rules design_cases/docs_contents/manual_pages, precheck. T1030 has the rows up to CALLS-614, T1065 takes 619 to 622.
- Joined tree: /home/demo/Workspaces/koopa-rs-t1065-joined (branch t1065-t1078-t1075-joined on batch294 569d9b11d, uncommitted; patch ~/.cobaltite/patches/batch295/T1065-T1080-T1099-T1078-T1075a-joined.patch)

## Notes for others

## Review 1 (PASS)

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
